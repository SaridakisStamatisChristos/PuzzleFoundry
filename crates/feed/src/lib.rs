//! Local file-drop publisher. Committed delivery directories are the deduplication ledger.
//! Single shared root across customers; lock is a directory and must be cleared manually after a crash.
use std::{fs,path::{Path,PathBuf},io::Write};
use generate::Entry;
use serde::{Serialize,Deserialize};
#[derive(Serialize,Deserialize)]
struct Manifest{customer:String,date:String,keys:Vec<String>}
struct Lock(PathBuf);
impl Drop for Lock{fn drop(&mut self){let _=fs::remove_dir(&self.0);}}
fn safe(s:&str)->bool{!s.is_empty()&&s.len()<=64&&s.bytes().all(|c|c.is_ascii_alphanumeric()||matches!(c,b'-'|b'_'))}
fn date_ok(s:&str)->bool{
    let b=s.as_bytes();if b.len()!=10||b[4]!=b'-'||b[7]!=b'-'||!b.iter().enumerate().all(|(i,c)|i==4||i==7||c.is_ascii_digit()){return false;}
    let y=s[..4].parse::<u32>().unwrap_or(0);let m=s[5..7].parse::<u32>().unwrap_or(0);let d=s[8..].parse::<u32>().unwrap_or(0);
    let days=match m{1|3|5|7|8|10|12=>31,4|6|9|11=>30,2=>if y%4==0&&(y%100!=0||y%400==0){29}else{28},_=>0};
    y>=1&&d>=1&&d<=days
}
fn err(e:impl std::fmt::Display)->String{e.to_string()}
fn put(p:&Path,b:&[u8])->Result<(),String>{let mut f=fs::OpenOptions::new().create_new(true).write(true).open(p).map_err(err)?;f.write_all(b).map_err(err)?;f.sync_all().map_err(err)}
/// Compare current canonical keys across legacy base and custom records.
/// Reject unexpected ledger entries rather than silently losing deduplication.
fn check_ledger(root:&Path,key:&str)->Result<(),String>{
    for path in fs::read_dir(root).map_err(err)?{
        let path=path.map_err(err)?.path();
        if path.file_name().and_then(|s|s.to_str()).is_some_and(|s|s.starts_with('.')){continue;}
        if !fs::symlink_metadata(&path).map_err(err)?.file_type().is_dir(){return Err("unexpected feed root entry".into());}
        let manifest:Manifest=serde_json::from_slice(&fs::read(path.join("manifest.json")).map_err(err)?).map_err(err)?;
        let raw:serde_json::Value=serde_json::from_slice(&fs::read(path.join("puzzle.json")).map_err(err)?).map_err(err)?;
        let prior_key=if raw.get("puzzle").and_then(|p|p.get("genre")).is_some(){
            let prior:Entry=serde_json::from_value(raw).map_err(err)?;
            if manifest.keys!=vec![prior.canonical.clone()]{return Err("manifest key mismatch".into());}
            let current=prior.puzzle.canonical()?;
            if prior.canonical!=current&&prior.canonical!=prior.puzzle.legacy_canonical()?{return Err("historical canonical mismatch".into());}
            current
        }else{
            let prior:generate::custom::CustomEntry=serde_json::from_value(raw).map_err(err)?;
            let current=prior.puzzle.key()?;
            if current!=prior.canonical||manifest.keys!=vec![current.clone()]{return Err("custom manifest key mismatch".into());}
            current
        };
        if prior_key==key{return Err("puzzle already delivered to a customer".into());}
    }
    Ok(())
}
pub fn deliver_custom(root:&Path,customer:&str,date:&str,entry:&generate::custom::CustomEntry)->Result<PathBuf,String>{
    if !safe(customer)||!date_ok(date){return Err("invalid customer/date".into());}
    generate::custom::verify_entry(entry)?;
    fs::create_dir_all(root).map_err(err)?;
    let lock=root.join(".lock");fs::create_dir(&lock).map_err(|e|format!("feed locked: {e}"))?;let _lock=Lock(lock);
    let final_path=root.join(format!("{customer}--{date}"));
    if final_path.exists(){return Err("delivery already exists".into());}
    check_ledger(root,&entry.canonical)?;
    let stage=root.join(".staging");fs::create_dir(&stage).map_err(err)?;
    let result=(||{
        let p=&entry.puzzle;let proof=&entry.proof;let trim=render::pdf::Trim::SIX_NINE;
        put(&stage.join("puzzle.json"),&serde_json::to_vec_pretty(entry).map_err(err)?)?;
        for (suffix,sol) in [("",false),("-solution",true)]{
            put(&stage.join(format!("puzzle{suffix}.svg")),render::custom::svg(p,proof,sol)?.as_bytes())?;
            let pages=render::pdf::custom_pages(p,proof,sol,trim,1)?;
            put(&stage.join(format!("puzzle{suffix}.pdf")),&render::pdf::document(trim,&pages)?)?;
        }
        put(&stage.join("manifest.json"),&serde_json::to_vec_pretty(&Manifest{customer:customer.into(),date:date.into(),keys:vec![entry.canonical.clone()]}).map_err(err)?)?;
        fs::rename(&stage,&final_path).map_err(err)?;Ok(final_path.clone())
    })();
    if result.is_err(){let _=fs::remove_dir_all(&stage);}
    result
}
pub fn deliver(root:&Path,customer:&str,date:&str,entry:&Entry)->Result<PathBuf,String>{
    if !safe(customer)||!date_ok(date){return Err("invalid customer/date".into());}
    fs::create_dir_all(root).map_err(err)?;
    let lock=root.join(".lock");fs::create_dir(&lock).map_err(|e|format!("feed locked: {e}"))?;let _lock=Lock(lock);
    let key=entry.puzzle.canonical()?;
    let cert=entry.puzzle.certify()?;
    if (key!=entry.canonical&&entry.puzzle.legacy_canonical()?!=entry.canonical)||cert.solution!=entry.certificate.solution||entry.certificate.count!=1{return Err("entry evidence mismatch".into());}
    // Recompute grade rather than trusting supplied trace.
    let fresh_grade=grade::grade(&entry.puzzle)?;
    if !fresh_grade.solved||fresh_grade.trace.is_empty(){return Err("puzzle not logic-solvable".into());}
    let proof=grade::prove(&entry.puzzle,cert.solution.clone(),&fresh_grade)?;
    entry.puzzle.verify_proof(&proof)?;
    let verified=Entry{seed:entry.seed,puzzle:entry.puzzle.clone(),certificate:cert,grade:fresh_grade,canonical:key.clone()};
    check_ledger(root,&key)?;
    let final_path=root.join(format!("{customer}--{date}"));
    if final_path.exists(){return Err("delivery already exists".into());}
    let stage=root.join(".staging");fs::create_dir(&stage).map_err(err)?;
    let result=(||{
        let mut record=serde_json::to_value(&verified).map_err(err)?;
        record["proof"]=serde_json::to_value(&proof).map_err(err)?;
        put(&stage.join("puzzle.json"),&serde_json::to_vec_pretty(&record).map_err(err)?)?;
        put(&stage.join("puzzle.svg"),render::svg(&entry.puzzle,false)?.as_bytes())?;
        put(&stage.join("solution.svg"),render::svg(&entry.puzzle,true)?.as_bytes())?;
        put(&stage.join("puzzle.pdf"),&render::pdf::puzzle_pdf(&entry.puzzle,false)?)?;
        put(&stage.join("manifest.json"),&serde_json::to_vec_pretty(&Manifest{customer:customer.into(),date:date.into(),keys:vec![key]}).map_err(err)?)?;
        fs::rename(&stage,&final_path).map_err(err)?;
        Ok(final_path.clone())
    })();
    if result.is_err(){let _=fs::remove_dir_all(&stage);}
    result
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn duplicate_delivery(){
        let root=std::env::temp_dir().join(format!("puzzlefoundry-feed-test-{}",std::process::id()));
        fs::create_dir(&root).unwrap();
        let entry=generate::picture(17,5,5).unwrap();
        assert!(deliver(&root,"alpha","2026-12-16",&entry).is_ok());
        assert!(deliver(&root,"beta","2026-12-17",&entry).is_err());
        assert!(!root.join("beta--2026-12-17").exists());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]fn mixed_ledger(){
        let root=std::env::temp_dir().join(format!("puzzlefoundry-mixed-feed-{}",std::process::id()));
        fs::create_dir(&root).unwrap();
        let base=generate::picture(17,5,5).unwrap();
        let custom=generate::custom::preset("diagonal",7).unwrap();
        assert!(deliver(&root,"alpha","2026-12-16",&base).is_ok());
        assert!(deliver_custom(&root,"beta","2026-12-16",&custom).is_ok());
        assert!(deliver_custom(&root,"gamma","2026-12-17",&custom).is_err());
        assert!(deliver(&root,"gamma","2026-12-17",&base).is_err());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]fn dates(){assert!(date_ok("2028-02-29"));assert!(!date_ok("2027-02-29"));assert!(!date_ok("2028-13-01"));assert!(!safe("../x"));}
}
