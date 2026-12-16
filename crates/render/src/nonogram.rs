//! Premium Nonogram print geometry. The solution is never drawn on puzzle pages.
use solver::{nonogram::{self,Trace},picture::Picture};
use crate::pdf::{self,Trim};
use std::fmt::Write as _;
fn clue(c:&[u8])->Vec<u8>{if c.is_empty(){vec![0]}else{c.to_vec()}}
fn geometry(p:&Picture)->(usize,usize,usize,usize){
    (p.rows.len(),p.cols.len(),p.rows.iter().map(|r|r.len()).max().unwrap_or(0).max(1),p.cols.iter().map(|r|r.len()).max().unwrap_or(0).max(1))
}
pub fn svg(p:&Picture,t:&Trace,solution:bool)->Result<String,String>{
    nonogram::verify(p,t)?;
    let(h,w,l,u)=geometry(p);let step=24;let left=12+l*step;let top=12+u*step;
    let(width,height)=(left+w*step+12,top+h*step+12);
    let mut out=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><rect width=\"100%\" height=\"100%\" fill=\"white\"/><g font-family=\"sans-serif\" font-size=\"13\" text-anchor=\"middle\" dominant-baseline=\"central\">");
    for(r,c)in p.rows.iter().enumerate(){for(i,v)in clue(c).iter().rev().enumerate(){let _=write!(out,"<text x=\"{}\" y=\"{}\">{v}</text>",left-step/2-i*step,top+r*step+step/2);}}
    for(c,r)in p.cols.iter().enumerate(){for(i,v)in clue(r).iter().rev().enumerate(){let _=write!(out,"<text x=\"{}\" y=\"{}\">{v}</text>",left+c*step+step/2,top-step/2-i*step);}}
    if solution{for(i,&v)in t.solution.iter().enumerate(){if v==1{let _=write!(out,"<rect class=\"filled\" x=\"{}\" y=\"{}\" width=\"{step}\" height=\"{step}\" fill=\"#222\"/>",left+i%w*step,top+i/w*step);}}}
    for r in 0..=h{let y=top+r*step;let thick=if r%5==0||r==h{2}else{1};let _=write!(out,"<path d=\"M{left} {y} H{}\" stroke=\"#333\" stroke-width=\"{thick}\"/>",left+w*step);}
    for c in 0..=w{let x=left+c*step;let thick=if c%5==0||c==w{2}else{1};let _=write!(out,"<path d=\"M{x} {top} V{}\" stroke=\"#333\" stroke-width=\"{thick}\"/>",top+h*step);}
    out.push_str("</g></svg>");Ok(out)
}
pub fn page(p:&Picture,t:&Trace,solution:bool,trim:Trim,index:usize,tier:&str,theme:&str)->Result<String,String>{
    nonogram::verify(p,t)?;
    if !matches!(tier,"beginner"|"easy"|"medium"|"hard"|"expert")||theme.len()>30||!theme.bytes().all(|b|b.is_ascii_lowercase()||b==b'-'){return Err("invalid edition label".into());}
    let(h,w,l,u)=geometry(p);
    let(sw,sh)=(trim.width as f64,trim.height as f64);
    let step=((sw-56.0)/(w+l)as f64).min((sh-130.0)/(h+u)as f64).min(30.0);
    if step<8.0{return Err("grid too large for this print trim; use large format".into());}
    let x0=(sw-(w+l)as f64*step)/2.0+l as f64*step;
    let y0=(sh+(h+u)as f64*step)/2.0-u as f64*step;
    let mut s=String::from("0 G 0 g\n");
    pdf::label(&mut s,28.0,sh-35.0,14.0,&format!("{} {index}",if solution{"Solution"}else{"Puzzle"}));
    pdf::label(&mut s,28.0,sh-53.0,10.0,&format!("{w} x {h}  |  {tier}"));
    if solution{pdf::label(&mut s,28.0,sh-69.0,9.0,theme);}
    for(r,c)in p.rows.iter().enumerate(){for(i,&v)in clue(c).iter().rev().enumerate(){
        pdf::label(&mut s,x0-(i as f64+0.78)*step,y0-(r as f64+0.70)*step,step*0.52,&v.to_string());
    }}
    for(c,r)in p.cols.iter().enumerate(){for(i,&v)in clue(r).iter().rev().enumerate(){
        pdf::label(&mut s,x0+(c as f64+0.20)*step,y0+(i as f64+0.24)*step,step*0.52,&v.to_string());
    }}
    if solution{for(i,&v)in t.solution.iter().enumerate(){if v==1{
        let x=x0+(i%w)as f64*step;let y=y0-(i/w+1)as f64*step;
        let _=writeln!(s,"0.16 g {x:.2} {y:.2} {step:.2} {step:.2} re f 0 g");
    }}}
    for r in 0..=h{let y=y0-r as f64*step;let thick=if r%5==0||r==h{1.25}else{0.35};let _=writeln!(s,"{thick} w {x0:.2} {y:.2} m {:.2} {y:.2} l S",x0+w as f64*step);}
    for c in 0..=w{let x=x0+c as f64*step;let thick=if c%5==0||c==w{1.25}else{0.35};let _=writeln!(s,"{thick} w {x:.2} {y0:.2} m {x:.2} {:.2} l S",y0-h as f64*step);}
    pdf::label(&mut s,28.0,24.0,9.0,&index.to_string());
    Ok(s)
}
pub fn trim_for(p:&Picture)->Trim{
    let(h,w,l,u)=geometry(p);
    if w+l<=44&&h+u<=64{Trim::SIX_NINE}
    else if w+l<=68&&h+u<=82{Trim::LETTER}
    else{Trim{width:864,height:1008}}
}
pub fn instructions(trim:Trim)->String{
    let mut s=String::new();
    pdf::label(&mut s,28.0,trim.height as f64-50.0,17.0,"How to solve Nonograms");
    for(i,row)in ["Each number gives the length of a filled run.",
      "Read the runs in the printed order.",
      "Leave at least one empty square between runs.",
      "A clue of 0 means the whole line is empty.",
      "Mark empty cells with an X and fill known black cells.",
      "Thicker lines divide the grid into groups of five.",
      "Use line overlap and run-placement deductions.",
      "Harder editions use conditional deductions.",
      "The picture is revealed in the solution section."].iter().enumerate(){
        pdf::label(&mut s,28.0,trim.height as f64-86.0-i as f64*19.0,10.0,row);
    }s
}
