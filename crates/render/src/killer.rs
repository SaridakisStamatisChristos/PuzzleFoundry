//! Conventional printable cage diagram, with no givens on puzzle pages.
use genres::custom::CustomPuzzle;
use solver::sat::UniqueProof;
use rules::killer::{self,Cage};
use crate::pdf::{self,Trim};
use std::fmt::Write as _;
const RULES:&str="Use digits 1-9 once per row, column and box. Each cage totals its clue.";
fn cages(p:&CustomPuzzle,proof:&UniqueProof)->Result<Vec<Cage>,String>{
    p.verify(proof)?;
    if p.width!=9||p.height!=9{return Err("not a 9x9 grid".into());}
    killer::recognize(&p.model,&p.givens).ok_or("not a conventional cage-only Killer model".into())
}
fn edges(c:&Cage)->Vec<((f64,f64),(f64,f64))>{
    let mut out=vec![];
    for &i in &c.cells{
        let(x,y)=((i%9)as f64,(i/9)as f64);
        let ns=[(i%9>0).then(||i-1),(i%9<8).then(||i+1),(i/9>0).then(||i-9),(i/9<8).then(||i+9)];
        let sides=[((x+0.09,y+0.09),(x+0.09,y+0.91)),((x+0.91,y+0.09),(x+0.91,y+0.91)),((x+0.09,y+0.09),(x+0.91,y+0.09)),((x+0.09,y+0.91),(x+0.91,y+0.91))];
        for(j,n)in ns.into_iter().enumerate(){if n.is_none_or(|v|!c.cells.contains(&v)){out.push(sides[j]);}}
    }out
}
pub fn svg(p:&CustomPuzzle,proof:&UniqueProof,solution:bool)->Result<String,String>{
    let cages=cages(p,proof)?;let step=54.0;let x0=24.0;let y0=72.0;
    let pos=|(x,y):(f64,f64)|(x0+x*step,y0+y*step);
    let mut s=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"534\" height=\"590\" viewBox=\"0 0 534 590\"><rect width=\"100%\" height=\"100%\" fill=\"white\"/><g font-family=\"sans-serif\"><text x=\"24\" y=\"23\" font-size=\"18\">Killer Sudoku - {}</text><text x=\"24\" y=\"42\" font-size=\"10\">{RULES}</text><text x=\"24\" y=\"55\" font-size=\"10\">No repeated digits inside a cage.</text>",if solution{"Solution"}else{"Puzzle"});
    for i in 0..=9{
        let(x,y)=pos((i as f64,i as f64));let stroke=if i%3==0{2.8}else{0.6};
        let _=write!(s,"<path d=\"M{x0} {y} H510 M{x} {y0} V558\" stroke=\"black\" stroke-width=\"{stroke}\" fill=\"none\"/>");
    }
    for c in cages{
        for(a,b)in edges(&c){let(x,y)=pos(a);let(xx,yy)=pos(b);let _=write!(s,"<path class=\"cage\" d=\"M{x:.2} {y:.2} L{xx:.2} {yy:.2}\" stroke=\"#333\" stroke-width=\"1.1\" stroke-dasharray=\"3 2\"/>");}
        let i=c.cells[0];let(x,y)=pos(((i%9)as f64+0.15,(i/9)as f64+0.30));
        let _=write!(s,"<text class=\"cage-sum\" x=\"{x:.2}\" y=\"{y:.2}\" font-size=\"11\">{}</text>",c.target);
    }
    if solution{for(i,&v)in proof.solution.iter().enumerate(){let(x,y)=pos(((i%9)as f64+0.5,(i/9)as f64+0.70));let _=write!(s,"<text class=\"digit\" x=\"{x:.2}\" y=\"{y:.2}\" text-anchor=\"middle\" font-size=\"24\">{v}</text>");}}
    s.push_str("</g></svg>");Ok(s)
}
pub fn page(p:&CustomPuzzle,proof:&UniqueProof,solution:bool,trim:Trim,index:usize,tier:&str)->Result<String,String>{
    let cages=cages(p,proof)?;
    if !matches!(tier,"easy"|"medium"|"hard"){return Err("invalid Killer tier".into());}
    let(w,h)=(trim.width as f64,trim.height as f64);
    let step=((w-60.0)/9.0).min((h-144.0)/9.0).min(48.0);
    if step<20.0{return Err("trim too small".into());}
    let x0=(w-9.0*step)/2.0;let y0=(h+9.0*step)/2.0-20.0;
    let pos=|(x,y):(f64,f64)|(x0+x*step,y0-y*step);
    let mut s=String::from("0 G 0 g\n");
    pdf::label(&mut s,30.0,h-34.0,15.0,&format!("Killer Sudoku - {} {index}",if solution{"Solution"}else{"Puzzle"}));
    pdf::label(&mut s,30.0,h-52.0,10.0,&format!("Difficulty: {tier}"));
    pdf::label(&mut s,30.0,h-67.0,9.0,"Rows, columns and boxes: 1-9. Cages: sum, no repeats.");
    for i in 0..=9{let(x,y)=pos((i as f64,i as f64));let stroke=if i%3==0{1.6}else{0.35};
        let _=writeln!(s,"{stroke} w {x0:.2} {y:.2} m {:.2} {y:.2} l {x:.2} {y0:.2} m {x:.2} {:.2} l S",x0+9.0*step,y0-9.0*step);}
    for c in cages{
        s.push_str("0.5 w [2 1.5] 0 d\n");
        for(a,b)in edges(&c){let(x,y)=pos(a);let(xx,yy)=pos(b);let _=writeln!(s,"{x:.2} {y:.2} m {xx:.2} {yy:.2} l S");}
        s.push_str("[] 0 d\n");
        let i=c.cells[0];let(x,y)=pos(((i%9)as f64+0.15,(i/9)as f64+0.32));pdf::label(&mut s,x,y,step*0.21,&c.target.to_string());
    }
    if solution{for(i,&v)in proof.solution.iter().enumerate(){let(x,y)=pos(((i%9)as f64+0.35,(i/9)as f64+0.75));pdf::label(&mut s,x,y,step*0.48,&v.to_string());}}
    pdf::label(&mut s,30.0,24.0,9.0,&index.to_string());Ok(s)
}
