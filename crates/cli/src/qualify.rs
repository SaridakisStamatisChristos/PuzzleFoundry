//! Release qualification: generate, independently recount, replay deductions
//! and produce/check a RUP proof for every accepted puzzle.
use std::{fs::OpenOptions,io::{BufWriter,Write},path::Path,time::Instant};
use serde::Serialize;
#[derive(Serialize)]
struct Record{
    genre:String,seed:u64,canonical:String,score:u32,difficulty:String,
    primary_nodes:u64,independent_nodes:u64,proof_clauses:usize,
}
#[derive(Serialize)]
struct Summary{genre:String,seed:u64,requested:usize,verified:usize,workers:usize,elapsed_ms:u128}
pub fn run(genre:&str,seed:u64,n:usize,workers:usize,out:&Path)->Result<(),String>{
    let started=Instant::now();
    if out.exists(){return Err("qualification directory already exists".into());}
    let entries=generate::batch(genre,seed,n,workers)?;
    std::fs::create_dir(out).map_err(|e|e.to_string())?;
    let file=OpenOptions::new().create_new(true).write(true).open(out.join("records.ndjson")).map_err(|e|e.to_string())?;
    let mut writer=BufWriter::new(file);
    let mut seen=std::collections::HashSet::new();
    for e in &entries{
        let cert=e.puzzle.certify()?;
        let key=e.puzzle.canonical()?;
        if cert.solution!=e.certificate.solution||cert.count!=1||key!=e.canonical||!seen.insert(key.clone()){return Err("qualification certificate or canonical mismatch".into());}
        let grade=grade::grade(&e.puzzle)?;
        if !grade.solved||grade.trace.is_empty()||serde_json::to_value(&grade).map_err(|x|x.to_string())?!=serde_json::to_value(&e.grade).map_err(|x|x.to_string())?{return Err("qualification grading mismatch".into());}
        let proof=grade::prove(&e.puzzle,cert.solution.clone(),&grade).map_err(|err|format!("{} seed {}: {err}",genre,e.seed))?;
        e.puzzle.verify_proof(&proof)?;
        let record=Record{genre:genre.into(),seed:e.seed,canonical:key,score:grade.score,difficulty:grade.difficulty,primary_nodes:cert.primary_nodes,independent_nodes:cert.independent_nodes,proof_clauses:proof.rup.clauses.len()};
        serde_json::to_writer(&mut writer,&record).map_err(|x|x.to_string())?;
        writer.write_all(b"\n").map_err(|x|x.to_string())?;
    }
    writer.flush().map_err(|x|x.to_string())?;
    // Only successful completion writes the summary; partial output never counts.
    let summary=Summary{genre:genre.into(),seed,requested:n,verified:entries.len(),workers,elapsed_ms:started.elapsed().as_millis()};
    let file=OpenOptions::new().create_new(true).write(true).open(out.join("summary.json")).map_err(|e|e.to_string())?;
    serde_json::to_writer_pretty(file,&summary).map_err(|e|e.to_string())?;
    println!("qualified {} {} puzzles in {} ms",summary.verified,genre,summary.elapsed_ms);
    Ok(())
}
