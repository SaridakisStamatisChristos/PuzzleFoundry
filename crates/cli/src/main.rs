use std::{fs,path::Path};
use genres::Puzzle;
fn load(path:&str)->Result<Puzzle,String>{
    let raw=fs::read_to_string(path).map_err(|e|e.to_string())?;
    let v:serde_json::Value=serde_json::from_str(&raw).map_err(|e|e.to_string())?;
    serde_json::from_value(v.get("puzzle").cloned().unwrap_or(v)).map_err(|e|e.to_string())
}
fn json<T:serde::Serialize>(v:&T)->Result<String,String>{serde_json::to_string_pretty(v).map_err(|e|e.to_string())}
fn number(s:&str)->Result<u64,String>{s.parse().map_err(|_|format!("invalid integer: {s}"))}
fn write_new(path:&Path,data:&str)->Result<(),String>{
    use std::io::Write;
    let mut f=fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(|e|format!("{}: {e}",path.display()))?;
    f.write_all(data.as_bytes()).map_err(|e|e.to_string())
}
fn run(a:&[String])->Result<(),String>{
    let a:Vec<_>=a.iter().map(String::as_str).collect();
    match a.as_slice(){
        ["generate",genre,seed,count,workers,dir]=>{
            let entries=generate::batch(genre,number(seed)?,usize::try_from(number(count)?).map_err(|_|"count overflow")?,usize::try_from(number(workers)?).map_err(|_|"workers overflow")?)?;
            let dir=Path::new(dir);fs::create_dir(dir).map_err(|e|format!("output directory must be new: {e}"))?;
            for (i,e) in entries.iter().enumerate(){
                let name=format!("{:05}",i+1);
                write_new(&dir.join(format!("{name}.json")),&json(e)?)?;
                write_new(&dir.join(format!("{name}.svg")),&render::svg(&e.puzzle,false)?)?;
                write_new(&dir.join(format!("{name}-solution.svg")),&render::svg(&e.puzzle,true)?)?;
            }
            println!("generated {} independently unique logic-solvable puzzles",entries.len());
        }
        ["verify",path]=>println!("{}",json(&load(path)?.certify()?)?),
        ["grade",path]=>println!("{}",json(&grade::grade(&load(path)?)?)?),
        ["render",path,out]=>write_new(Path::new(out),&render::svg(&load(path)?,false)?)?,
        ["solve-rules",path]=>{
            let m=rules::parse(&fs::read_to_string(path).map_err(|e|e.to_string())?)?;
            println!("{}",json(&solver::count(&m,&vec![0;m.cells],2)?)?);
        }
        _=>return Err("usage: puzzlefoundry generate number|picture SEED COUNT WORKERS NEW_DIR | verify FILE | grade FILE | render FILE NEW_SVG | solve-rules FILE".into()),
    }Ok(())
}
fn main(){if let Err(e)=run(&std::env::args().skip(1).collect::<Vec<_>>()){eprintln!("{e}");std::process::exit(2);}}
