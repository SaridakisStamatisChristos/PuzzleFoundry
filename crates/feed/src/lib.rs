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
// Reservations and daily deliveries share one directory lock and key space.
// Reservation records are retained even after refunds or failed fulfillment.
#[derive(Serialize,Deserialize)]
struct Reservation{schema:String,id:String,keys:Vec<String>}
fn purchase_id(s:&str)->bool{s.len()==64&&s.bytes().all(|c|c.is_ascii_digit()||matches!(c,b'a'..=b'f'))}
fn read_record(path:&Path)->Result<serde_json::Value,String>{
    let meta=fs::symlink_metadata(path).map_err(err)?;
    if !meta.file_type().is_file()||meta.len()>16*1024*1024{return Err("invalid ledger record".into());}
    serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(err)
}
fn record_key(raw:&serde_json::Value,verify:bool)->Result<(String,String),String>{
    let stored=raw.get("canonical").and_then(|v|v.as_str()).ok_or("missing canonical key")?.to_owned();
    match raw.get("schema").and_then(|v|v.as_str()){
        Some("puzzlefoundry-nonogram-premium-v1")=>{
            let p:generate::nonogram::Premium=serde_json::from_value(raw.clone()).map_err(err)?;
            generate::nonogram::verify(&p)?;
            let current=generate::nonogram::canonical(p.puzzle.clues.rows.len(),p.puzzle.clues.cols.len(),&p.proof.solution);
            if current!=stored{return Err("nonogram canonical mismatch".into());}
            return Ok((stored,current.replacen("nonogram-v1:","picture:",1)));
        },
        Some("puzzlefoundry-killer-v1")=>{
            let p:generate::killer::Premium=serde_json::from_value(raw.clone()).map_err(err)?;
            if verify{generate::killer::verify(&p)?;}
            let current=generate::killer::canonical(&p.cages);
            if current!=stored{return Err("killer canonical mismatch".into());}
            return Ok((stored,current));
        },
        Some("puzzlefoundry-physical-v1")=>{
            let p:generate::premium::Entry=serde_json::from_value(raw.clone()).map_err(err)?;
            generate::premium::verify(&p)?;
            return Ok((stored,p.canonical));
        },
        _=>{}
    }
    if raw.get("quality").and_then(|q|q.get("schema")).and_then(|v|v.as_str())==Some("puzzlefoundry-sudoku-quality-v1"){
        let p:generate::sudoku::Premium=serde_json::from_value(raw.clone()).map_err(err)?;
        if verify{generate::sudoku::verify(&p)?;}
        let current=p.entry.puzzle.canonical()?;
        if current!=stored{return Err("premium Sudoku canonical mismatch".into());}
        return Ok((stored,current));
    }
    if raw.get("puzzle").and_then(|p|p.get("genre")).is_some(){
        let p:genres::Puzzle=serde_json::from_value(raw["puzzle"].clone()).map_err(err)?;
        let current=p.canonical()?;
        if stored!=current&&(!verify&&stored!=p.legacy_canonical()?||verify){return Err("historical canonical mismatch".into());}
        if verify{
            let proof:solver::sat::UniqueProof=serde_json::from_value(raw["proof"].clone()).map_err(err)?;
            let cert=p.certify()?;
            if cert.count!=1||cert.solution!=proof.solution{return Err("purchase witness mismatch".into());}
            p.verify_proof(&proof)?;
            let g=grade::grade(&p)?;
            if !g.solved||g.trace.is_empty()||serde_json::to_value(g).map_err(err)?!=raw["grade"]{return Err("purchase grade mismatch".into());}
        }
        Ok((stored,current))
    }else{
        let prior:generate::custom::CustomEntry=serde_json::from_value(raw.clone()).map_err(err)?;
        let current=prior.puzzle.key()?;
        if current!=stored{return Err("custom canonical mismatch".into());}
        if verify{generate::custom::verify_entry(&prior)?;}
        Ok((stored,current))
    }
}
fn ledger_keys(root:&Path)->Result<std::collections::HashSet<String>,String>{
    let mut keys=std::collections::HashSet::new();
    for path in fs::read_dir(root).map_err(err)?{
        let path=path.map_err(err)?.path();
        let name=path.file_name().and_then(|s|s.to_str()).ok_or("invalid ledger path")?;
        if name.starts_with('.') {continue;}
        if !fs::symlink_metadata(&path).map_err(err)?.file_type().is_dir(){return Err("unexpected feed root entry".into());}
        if let Some(id)=name.strip_prefix("purchase--").filter(|s|purchase_id(s)){
            let m:Reservation=serde_json::from_value(read_record(&path.join("reservation.json"))?).map_err(err)?;
            if m.schema!="puzzlefoundry-purchase-reservation-v1"||m.id!=id||m.keys.is_empty()||m.keys.len()>100{return Err("invalid reservation manifest".into());}
            let records=path.join("records");
            if !fs::symlink_metadata(&records).map_err(err)?.file_type().is_dir(){return Err("invalid reservation records directory".into());}
            for (i,key) in m.keys.iter().enumerate(){
                let raw=read_record(&records.join(format!("{:05}.json",i+1)))?;
                let (stored,current)=record_key(&raw,false)?;
                if &stored!=key||!keys.insert(current){return Err("reservation key mismatch or duplicate ledger key".into());}
            }
        }else{
            let manifest:Manifest=serde_json::from_value(read_record(&path.join("manifest.json"))?).map_err(err)?;
            if name!=format!("{}--{}",manifest.customer,manifest.date)||!safe(&manifest.customer)||!date_ok(&manifest.date){return Err("invalid delivery manifest".into());}
            let raw=read_record(&path.join("puzzle.json"))?;
            let(stored,current)=record_key(&raw,false)?;
            if manifest.keys!=vec![stored]||!keys.insert(current){return Err("manifest key mismatch or duplicate ledger key".into());}
        }
    }
    Ok(keys)
}
fn check_ledger(root:&Path,key:&str)->Result<(),String>{
    if ledger_keys(root)?.contains(key){return Err("puzzle already delivered to a customer".into());}Ok(())
}
/// Atomically reserve a batch of independently verified published records.
/// Repeated calls return the original reservation only after checking its
/// manifest and replaying the proofs, regardless of the retry's candidates.
pub fn reserve_purchase(root:&Path,id:&str,source:&Path)->Result<PathBuf,String>{
    if !purchase_id(id){return Err("invalid purchase identifier".into());}
    fs::create_dir_all(root).map_err(err)?;
    let lock=root.join(".lock");fs::create_dir(&lock).map_err(|e|format!("feed locked: {e}"))?;let _lock=Lock(lock);
    let known=ledger_keys(root)?;
    let final_path=root.join(format!("purchase--{id}"));
    if final_path.exists(){
        let m:Reservation=serde_json::from_value(read_record(&final_path.join("reservation.json"))?).map_err(err)?;
        for (i,key) in m.keys.iter().enumerate(){
            let raw=read_record(&final_path.join("records").join(format!("{:05}.json",i+1)))?;
            if &record_key(&raw,true)?.0!=key{return Err("reservation replay mismatch".into());}
        }
        return Ok(final_path);
    }
    let mut files=vec![];
    for p in fs::read_dir(source).map_err(err)?{
        let p=p.map_err(err)?;
        if p.path().extension().is_some_and(|x|x=="json"){files.push(p.path());}
    }
    files.sort();
    if files.is_empty()||files.len()>100{return Err("purchase requires 1..100 records".into());}
    let mut keys=vec![];let mut records=vec![];let mut seen=std::collections::HashSet::new();
    for file in files{
        let raw=read_record(&file)?;let(stored,key)=record_key(&raw,true)?;
        if known.contains(&key)||!seen.insert(key.clone()){return Err("puzzle already delivered to a customer".into());}
        keys.push(stored);records.push(raw);
    }
    let stage=root.join(".staging");fs::create_dir(&stage).map_err(err)?;
    let result=(||{
        fs::create_dir(stage.join("records")).map_err(err)?;
        for(i,raw)in records.iter().enumerate(){put(&stage.join("records").join(format!("{:05}.json",i+1)),&serde_json::to_vec_pretty(raw).map_err(err)?)?;}
        put(&stage.join("reservation.json"),&serde_json::to_vec_pretty(&Reservation{schema:"puzzlefoundry-purchase-reservation-v1".into(),id:id.into(),keys}).map_err(err)?)?;
        fs::rename(&stage,&final_path).map_err(err)?;Ok(final_path.clone())
    })();
    if result.is_err(){let _=fs::remove_dir_all(&stage);}
    result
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

pub fn deliver_premium(root:&Path,customer:&str,date:&str,source:&Path)->Result<PathBuf,String>{
    if !safe(customer)||!date_ok(date){return Err("invalid customer/date".into());}
    let raw=read_record(source)?;
    let(stored,key)=record_key(&raw,true)?;
    let trim=render::pdf::Trim::LETTER;
    let mut files=vec![];
    for (suffix,sol) in [("",false),("-solution",true)]{
        let (svg,page)=match raw.get("schema").and_then(|v|v.as_str()){
            Some("puzzlefoundry-nonogram-premium-v1")=>{
                let p:generate::nonogram::Premium=serde_json::from_value(raw.clone()).map_err(err)?;
                (render::nonogram::svg(&p.puzzle.clues,&p.proof,sol)?,render::nonogram::page(&p.puzzle.clues,&p.proof,sol,trim,1,p.quality.tier.name(),&p.art.theme)?)
            },
            Some("puzzlefoundry-killer-v1")=>{
                let p:generate::killer::Premium=serde_json::from_value(raw.clone()).map_err(err)?;
                (render::killer::svg(&p.puzzle,&p.proof,sol)?,render::killer::page(&p.puzzle,&p.proof,sol,trim,1,p.quality.tier.name())?)
            },
            Some("puzzlefoundry-physical-v1")=>{
                let p:generate::premium::Entry=serde_json::from_value(raw.clone()).map_err(err)?;
                (render::premium::svg(&p.spec,&p.puzzle.givens,&p.proof.solution,sol)?,render::premium::page(&p.spec,&p.puzzle.givens,&p.proof.solution,sol,trim,1)?)
            },
            _=>{
                let p:generate::sudoku::Premium=serde_json::from_value(raw.clone()).map_err(err)?;
                generate::sudoku::verify(&p)?;
                (render::svg(&p.entry.puzzle,sol)?,render::pdf::sudoku_edition_page(&p.entry.puzzle,sol,trim,1,p.quality.tier.name())?)
            }
        };
        files.push((format!("puzzle{suffix}.svg"),svg.into_bytes()));
        files.push((format!("puzzle{suffix}.pdf"),render::pdf::document(trim,&[page])?));
    }
    fs::create_dir_all(root).map_err(err)?;
    let lock=root.join(".lock");fs::create_dir(&lock).map_err(|e|format!("feed locked: {e}"))?;let _lock=Lock(lock);
    let final_path=root.join(format!("{customer}--{date}"));
    if final_path.exists(){return Err("delivery already exists".into());}
    check_ledger(root,&key)?;
    let stage=root.join(".staging");fs::create_dir(&stage).map_err(err)?;
    let result=(||{
        put(&stage.join("puzzle.json"),&serde_json::to_vec_pretty(&raw).map_err(err)?)?;
        for (name,bytes) in files{put(&stage.join(name),&bytes)?;}
        put(&stage.join("manifest.json"),&serde_json::to_vec_pretty(&Manifest{customer:customer.into(),date:date.into(),keys:vec![stored]}).map_err(err)?)?;
        fs::rename(&stage,&final_path).map_err(err)?;Ok(final_path.clone())
    })();
    if result.is_err(){let _=fs::remove_dir_all(&stage);}
    result
}
