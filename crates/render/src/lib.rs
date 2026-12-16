//! Vector SVG. Coordinates are deterministic and text is restricted to integers.
use genres::Puzzle;
use std::fmt::Write;
pub fn svg(p:&Puzzle,solution:bool)->Result<String,String>{
    let cert=p.certify()?;
    let (h,w,left,top)=match p{
        Puzzle::NumberPlacement{..}=>(9,9,10,10),
        Puzzle::PictureGrid{clues}=>(clues.rows.len(),clues.cols.len(),10+18*clues.rows.iter().map(|r|r.len()).max().unwrap_or(0),10+18*clues.cols.iter().map(|r|r.len()).max().unwrap_or(0)),
    };
    let step=32;let width=left+w*step+10;let height=top+h*step+10;
    let mut s=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><rect width=\"100%\" height=\"100%\" fill=\"white\"/>");
    let text=|s:&mut String,x:usize,y:usize,v:u8|{let _=write!(s,"<text x=\"{x}\" y=\"{y}\" text-anchor=\"middle\" dominant-baseline=\"central\" font-family=\"sans-serif\" font-size=\"16\">{v}</text>");};
    for r in 0..h{for c in 0..w{
        let x=left+c*step;let y=top+r*step;
        match p{
            Puzzle::NumberPlacement{givens}=>{let v=if solution{cert.solution[r*w+c]}else{givens[r*w+c]};if v!=0{text(&mut s,x+16,y+16,v);}}
            Puzzle::PictureGrid{..}=>{if solution&&cert.solution[r*w+c]==1{let _=write!(s,"<rect x=\"{x}\" y=\"{y}\" width=\"32\" height=\"32\" fill=\"#333\"/>");}}
        }
    }}
    if let Puzzle::PictureGrid{clues}=p{
        for (r,clue) in clues.rows.iter().enumerate(){for (i,&v) in clue.iter().rev().enumerate(){text(&mut s,left-9-18*i,top+r*step+16,v);}}
        for (c,clue) in clues.cols.iter().enumerate(){for (i,&v) in clue.iter().rev().enumerate(){text(&mut s,left+c*step+16,top-9-18*i,v);}}
    }
    for r in 0..=h{let y=top+r*step;let thick=if matches!(p,Puzzle::NumberPlacement{..})&&r%3==0{3}else{1};let _=write!(s,"<path d=\"M{left} {y} H{}\" stroke=\"black\" stroke-width=\"{thick}\"/>",left+w*step);}
    for c in 0..=w{let x=left+c*step;let thick=if matches!(p,Puzzle::NumberPlacement{..})&&c%3==0{3}else{1};let _=write!(s,"<path d=\"M{x} {top} V{}\" stroke=\"black\" stroke-width=\"{thick}\"/>",top+h*step);}
    s.push_str("</svg>");Ok(s)
}

pub mod pdf;
pub mod archive;

pub mod custom;

mod notation;

mod graph;

mod formats;

pub mod premium;

pub mod nonogram;

pub mod killer;
