//! Minimal deterministic vector PDF 1.4 writer, using the standard Helvetica font.
//! Not PDF/X or certified for any print-on-demand vendor.
use genres::Puzzle;
use std::fmt::Write as _;
#[derive(Clone,Copy)]
pub struct Trim{pub width:u32,pub height:u32}
impl Trim{
    pub const SIX_NINE:Self=Self{width:432,height:648};
    pub const LETTER:Self=Self{width:612,height:792};
    fn valid(self)->bool{(216..=864).contains(&self.width)&&(288..=1152).contains(&self.height)}
}
fn escaped(s:&str)->String{
    s.chars().map(|c|if c.is_ascii_graphic()||c==' '{c}else{'?'}).fold(String::new(),|mut a,c|{if matches!(c,'(' | ')' | '\\'){a.push('\\');}a.push(c);a})
}
pub(crate) fn label(s:&mut String,x:f64,y:f64,size:f64,t:&str){
    let _=writeln!(s,"BT /F1 {size:.2} Tf 1 0 0 1 {x:.2} {y:.2} Tm ({}) Tj ET",escaped(t));
}
pub fn title_page(trim:Trim,title:&str,subtitle:&str)->Result<String,String>{
    if !trim.valid(){return Err("invalid trim".into());}
    if title.len()>60||subtitle.len()>80{return Err("title too long".into());}
    let mut s=String::new();
    label(&mut s,36.0,trim.height as f64-100.0,18.0,title);
    label(&mut s,36.0,trim.height as f64-140.0,10.0,subtitle);
    Ok(s)
}
pub fn puzzle_page(p:&Puzzle,solution:bool,trim:Trim,index:usize)->Result<String,String>{
    if !trim.valid(){return Err("invalid trim".into());}
    let cert=p.certify()?;
    let (h,w,lr,tc)=match p{
        Puzzle::NumberPlacement{..}=>(9,9,0,0),
        Puzzle::PictureGrid{clues}=>(clues.rows.len(),clues.cols.len(),clues.rows.iter().map(|c|c.len()).max().unwrap_or(0),clues.cols.iter().map(|c|c.len()).max().unwrap_or(0)),
    };
    let sw=trim.width as f64;let sh=trim.height as f64;
    let step=((sw-72.0)/(w+lr)as f64).min((sh-140.0)/(h+tc)as f64).min(42.0);
    if step<8.0{return Err("trim too small for puzzle".into());}
    let x0=(sw-(w+lr)as f64*step)/2.0+lr as f64*step;
    let y0=(sh+(h+tc)as f64*step)/2.0-tc as f64*step;
    let mut s=String::from("0 G 0 g\n");
    label(&mut s,36.0,sh-40.0,13.0,&format!("{} {}",if solution{"Solution"}else{"Puzzle"},index));
    label(&mut s,36.0,24.0,9.0,&format!("{}",index));
    for r in 0..h{for c in 0..w{
        let x=x0+c as f64*step;let y=y0-(r+1)as f64*step;
        match p{
            Puzzle::NumberPlacement{givens}=>{
                let v=if solution{cert.solution[r*w+c]}else{givens[r*w+c]};
                if v!=0{label(&mut s,x+step*0.36,y+step*0.28,step*0.52,&v.to_string());}
            }
            Puzzle::PictureGrid{..}=>if solution&&cert.solution[r*w+c]==1{let _=writeln!(s,"0.25 g {x:.2} {y:.2} {step:.2} {step:.2} re f 0 g");},
        }
    }}
    if let Puzzle::PictureGrid{clues}=p{
        for(r,clue)in clues.rows.iter().enumerate(){for(i,v)in clue.iter().rev().enumerate(){label(&mut s,x0-(i as f64+0.75)*step,y0-(r as f64+0.68)*step,step*0.43,&v.to_string());}}
        for(c,clue)in clues.cols.iter().enumerate(){for(i,v)in clue.iter().rev().enumerate(){label(&mut s,x0+(c as f64+0.25)*step,y0+(i as f64+0.25)*step,step*0.43,&v.to_string());}}
    }
    for r in 0..=h{
        let y=y0-r as f64*step;let thick=if matches!(p,Puzzle::NumberPlacement{..})&&r%3==0{1.6}else{0.6};
        let _=writeln!(s,"{thick} w {x0:.2} {y:.2} m {:.2} {y:.2} l S",x0+w as f64*step);
    }
    for c in 0..=w{
        let x=x0+c as f64*step;let thick=if matches!(p,Puzzle::NumberPlacement{..})&&c%3==0{1.6}else{0.6};
        let _=writeln!(s,"{thick} w {x:.2} {y0:.2} m {x:.2} {:.2} l S",y0-h as f64*step);
    }Ok(s)
}
pub fn document(trim:Trim,pages:&[String])->Result<Vec<u8>,String>{
    if !trim.valid()||pages.is_empty()||pages.len()>20_001{return Err("invalid PDF document".into());}
    let kids=(0..pages.len()).map(|i|format!("{} 0 R",4+2*i)).collect::<Vec<_>>().join(" ");
    let mut objs=vec![b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!("<< /Type /Pages /Count {} /Kids [{kids}] >>",pages.len()).into_bytes(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec()];
    for(i,p)in pages.iter().enumerate(){
        objs.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",trim.width,trim.height,5+2*i).into_bytes());
        let mut b=format!("<< /Length {} >>\nstream\n",p.len()).into_bytes();b.extend(p.as_bytes());b.extend(b"\nendstream");objs.push(b);
    }
    let mut out=b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();let mut offsets=vec![];
    for(i,b)in objs.iter().enumerate(){offsets.push(out.len());out.extend(format!("{} 0 obj\n",i+1).bytes());out.extend(b);out.extend(b"\nendobj\n");}
    let xref=out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n",objs.len()+1).bytes());
    for x in offsets{out.extend(format!("{x:010} 00000 n \n").bytes());}
    out.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",objs.len()+1).bytes());
    Ok(out)
}
pub fn puzzle_pdf(p:&Puzzle,solution:bool)->Result<Vec<u8>,String>{
    let trim=Trim::SIX_NINE;document(trim,&[puzzle_page(p,solution,trim,1)?])
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn xref(){
        let bytes=document(Trim::LETTER,&["0 0 m 100 100 l S".into()]).unwrap();
        let text=String::from_utf8_lossy(&bytes);
        let xref=text.rsplit_once("startxref\n").unwrap().1.lines().next().unwrap().parse::<usize>().unwrap();
        assert_eq!(&bytes[xref..xref+4],b"xref");
        assert!(text.contains("/MediaBox [0 0 612 792]"));
    }
}

pub fn custom_pages(p:&genres::custom::CustomPuzzle,proof:&solver::sat::UniqueProof,solution:bool,trim:Trim,index:usize)->Result<Vec<String>,String>{
    p.verify(proof)?;
    if !trim.valid(){return Err("invalid trim".into());}
    let (w,h)=(trim.width as f64,trim.height as f64);
    if let Some(page)=crate::formats::pdf(p,proof,solution,w,h,index){return Ok(vec![page]);}
    let step=((w-100.0)/p.width as f64).min((h-120.0)/p.height as f64).min(42.0);
    if step<8.0{return Err("trim too small for custom grid".into());}
    let x0=(w-p.width as f64*step)/2.0;let y0=h-75.0;
    let mut s=String::from("0 G 0 g 0.6 w\n");
    label(&mut s,30.0,h-30.0,12.0,&format!("{} {} - {}",if solution{"Solution"}else{"Puzzle"},index,p.name));
    for c in 0..p.width{label(&mut s,x0+c as f64*step+step*0.25,y0+10.0,8.0,&format!("C{}",c+1));}
    for r in 0..p.height{
        label(&mut s,x0-24.0,y0-(r as f64+0.65)*step,8.0,&format!("R{}",r+1));
        for c in 0..p.width{
            let x=x0+c as f64*step;let y=y0-(r+1)as f64*step;
            let _=writeln!(s,"{x:.2} {y:.2} {step:.2} {step:.2} re S");
        }
    }
    if !solution{
        use crate::notation::Mark;
        let pos=|(x,y):(f64,f64)|(x0+x*step,y0-y*step);
        for mark in crate::notation::marks(p){
            match mark{
                Mark::Line{a,b,width,gray,dashed}=>{
                    let(x,y)=pos(a);let(xx,yy)=pos(b);let dash=if dashed{"[2 2] 0 d"}else{"[] 0 d"};
                    let _=writeln!(s,"q {gray:.2} G {:.2} w {dash} {x:.2} {y:.2} m {xx:.2} {yy:.2} l S Q",width*step);
                }
                Mark::Circle{center,radius,width,gray}=>{
                    let(x,y)=pos(center);let r=radius*step;let k=r*0.5522847498;
                    let _=writeln!(s,"q {gray:.2} G {:.2} w {:.2} {y:.2} m {:.2} {:.2} {:.2} {:.2} {x:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {y:.2} c {:.2} {:.2} {:.2} {:.2} {x:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {y:.2} c S Q",width*step,x+r,x+r,y+k,x+k,y+r,y+r,x-k,y+r,x-r,y+k,x-r,x-r,y-k,x-k,y-r,y-r,x+k,y-r,x+r,y-k,x+r);
                }
                Mark::Label{at,text}=>{let(x,y)=pos(at);label(&mut s,x,y,step*0.23,&text);}
            }
        }
    }
    for r in 0..p.height{for c in 0..p.width{
        let i=r*p.width+c;let x=x0+c as f64*step;let y=y0-(r+1)as f64*step;
        let v=if solution{proof.solution[i]}else{p.givens[i]};
        if v!=0{label(&mut s,x+step*0.25,y+step*0.25,step*0.46,&v.to_string());}
    }}
    let mut pages=vec![s];
    if let Some(g)=crate::graph::diagram(p,proof,solution){
        let mut diagram=String::from("0 G 0 g\n");
        label(&mut diagram,30.0,h-30.0,12.0,&format!("{} {index} - graph",if solution{"Solution"}else{"Puzzle"}));
        label(&mut diagram,30.0,h-52.0,9.0,"Solid = present; dashed = excluded; omitted = unknown in puzzle.");
        let pitch=((w-100.0)/(g.width-1).max(1)as f64).min((h-160.0)/(g.height-1).max(1)as f64).min(80.0);
        let x0=(w-(g.width-1)as f64*pitch)/2.0;
        let pos=|i:usize|(x0+g.nodes[i].x as f64*pitch,h-115.0-g.nodes[i].y as f64*pitch);
        for e in &g.edges{
            let(x,y)=pos(e.a);let(xx,yy)=pos(e.b);
            let style=if e.present{"0 G 2.4 w [] 0 d"}else{"0.45 G 0.7 w [3 3] 0 d"};
            let _=writeln!(diagram,"q {style} {x:.2} {y:.2} m {xx:.2} {yy:.2} l S Q");
        }
        for(i,n)in g.nodes.iter().enumerate(){
            let(x,y)=pos(i);
            let _=writeln!(diagram,"q 1 g 0 G 0.8 w {:.2} {:.2} 20 20 re B Q",x-10.0,y-10.0);
            label(&mut diagram,x-7.0,y-3.0,8.0,&n.label);
        }
        pages.push(diagram);
    }
    if !solution{
        // Conservative character width and fixed line spacing; every rule is
        // printed on one or more following pages, never silently truncated.
        let max_chars=((w-60.0)/6.0)as usize;
        let lines=crate::custom::rule_lines(p,max_chars)?;
        let per_page=((h-95.0)/14.0)as usize;
        for (page,chunk) in lines.chunks(per_page).enumerate(){
            let mut s=String::new();
            label(&mut s,30.0,h-30.0,12.0,&format!("Puzzle {index} - rules {}",page+1));
            for(i,line)in chunk.iter().enumerate(){label(&mut s,30.0,h-55.0-14.0*i as f64,9.0,line);}
            pages.push(s);
        }
    }
    Ok(pages)
}

pub fn sudoku_edition_page(p:&Puzzle,solution:bool,trim:Trim,index:usize,tier:&str)->Result<String,String>{
    if !matches!(p,Puzzle::NumberPlacement{..})||!matches!(tier,"beginner"|"easy"|"medium"|"hard"|"expert"){return Err("invalid premium Sudoku page".into());}
    let mut page=puzzle_page(p,solution,trim,index)?;
    label(&mut page,36.0,trim.height as f64-62.0,10.0,&format!("Difficulty: {tier}"));
    if !solution{label(&mut page,36.0,48.0,9.0,"Pencil marks and notes:");}
    Ok(page)
}
pub fn sudoku_instructions(trim:Trim)->Result<String,String>{
    if !trim.valid(){return Err("invalid trim".into());}
    let mut page=String::new();
    label(&mut page,36.0,trim.height as f64-58.0,16.0,"How to solve");
    let rows=["Fill every blank with a digit from 1 to 9.",
      "Each row, column and outlined 3x3 box uses every digit once.",
      "Pencil in possible digits and eliminate them logically.",
      "Beginner: a cell has one possible digit.",
      "Easy: a digit has just one place in a unit.",
      "Medium: intersecting units or subsets exclude candidates.",
      "Hard: fish or wing patterns eliminate candidates.",
      "Expert: signed implication chains prove a candidate.",
      "The levels describe this edition's deduction method,",
      "not a guarantee of how long a human will take.",
      "Check the solutions only after attempting the puzzle."];
    let max_chars=((trim.width as f64-72.0)/5.5)as usize;
    let mut y=trim.height as f64-90.0;
    for row in rows{
        let mut line=String::new();
        for word in row.split_whitespace(){
            if !line.is_empty()&&line.len()+word.len()+1>max_chars{label(&mut page,36.0,y,10.0,&line);line.clear();y-=16.0;}
            if !line.is_empty(){line.push(' ');}line.push_str(word);
        }
        if !line.is_empty(){label(&mut page,36.0,y,10.0,&line);y-=20.0;}
    }
    if y<24.0{return Err("trim too small for Sudoku instructions".into());}
    Ok(page)
}
