//! Printable puzzle interiors: title, instructions, numbered puzzles, answer section.
use genres::Puzzle;
use render::pdf::{self,Trim};
pub fn interior(title:&str,puzzles:&[Puzzle],trim:Trim)->Result<Vec<u8>,String>{
    if puzzles.is_empty()||puzzles.len()>1000{return Err("book must contain 1..1000 puzzles".into());}
    let mut seen=std::collections::HashSet::new();
    for p in puzzles{
        if !seen.insert(p.canonical()?){return Err("duplicate puzzle".into());}
        let grade=grade::grade(p)?;
        if !grade.solved||grade.trace.is_empty(){return Err("puzzle requires trial or has no deductions".into());}
        let cert=p.certify()?;let proof=grade::prove(p,cert.solution,&grade)?;p.verify_proof(&proof)?;
    }
    let mut pages=vec![pdf::title_page(trim,title,"Fill each grid according to its rules. Solutions follow.")?];
    pages.push(pdf::title_page(trim,"Number placement","Use digits 1-9 once per row, column and 3x3 box.")?);
    pages.push(pdf::title_page(trim,"Picture grids","Fill cells to match ordered runs; separate runs by empty cells.")?);
    for(i,p)in puzzles.iter().enumerate(){pages.push(pdf::puzzle_page(p,false,trim,i+1)?);}
    pages.push(pdf::title_page(trim,"Solutions","Check your completed puzzles here.")?);
    for(i,p)in puzzles.iter().enumerate(){pages.push(pdf::puzzle_page(p,true,trim,i+1)?);}
    pdf::document(trim,&pages)
}
