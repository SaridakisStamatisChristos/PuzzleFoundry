//! Faithful generic rule sheets for custom puzzles. Grid coordinates and the
//! full constraints are printed explicitly, without relying on genre-specific
//! artwork or undocumented conventions.
use genres::custom::CustomPuzzle;
use rules::Rule;
use solver::sat::UniqueProof;
use std::fmt::Write as _;
pub fn coordinate(i:usize,width:usize)->String{format!("R{}C{}",i/width+1,i%width+1)}
pub fn rule_lines(p:&CustomPuzzle,max_chars:usize)->Result<Vec<String>,String>{
    p.validate()?;
    if max_chars<30{return Err("rule sheet width too narrow".into());}
    let mut lines=vec![format!("Fill each cell with a number from 1 to {}.",p.model.order),
        "Use every rule below. R = row, C = column.".into()];
    for (j,rule) in p.model.rules.iter().enumerate(){
        let ids=|cells:&[usize]|cells.iter().map(|&i|coordinate(i,p.width)).collect::<Vec<_>>().join(" ");
        let text=match rule{
            Rule::AllDifferent(cells)=>format!("{}. All different: {}",j+1,ids(cells)),
            Rule::Sum{cells,target}=>format!("{}. Sum = {}: {}",j+1,target,ids(cells)),
            Rule::Less{left,right}=>format!("{}. {} < {}",j+1,coordinate(*left,p.width),coordinate(*right,p.width)),
            Rule::Table{cells,tuples}=>format!("{}. Allowed ordered tuples for {}: {}",j+1,ids(cells),
                tuples.iter().map(|t|format!("({})",t.iter().map(u8::to_string).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(" ")),
        };
        let mut line=String::new();
        for word in text.split_whitespace(){
            if !line.is_empty()&&line.len()+word.len()+1>max_chars{lines.push(std::mem::take(&mut line));}
            // Wide tuples may exceed the text width; break only at ASCII boundaries.
            if word.len()>max_chars{
                if !line.is_empty(){lines.push(std::mem::take(&mut line));}
                for part in word.as_bytes().chunks(max_chars){lines.push(String::from_utf8(part.to_vec()).map_err(|_|"non-ASCII rule text")?);}
            }else{
                if !line.is_empty(){line.push(' ');}line.push_str(word);
            }
        }
        if !line.is_empty(){lines.push(line);}
        if lines.len()>5000{return Err("rule sheet exceeds 5000 lines".into());}
    }
    Ok(lines)
}
fn xml(s:&str)->String{s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;")}
pub fn svg(p:&CustomPuzzle,proof:&UniqueProof,solution:bool)->Result<String,String>{
    p.verify(proof)?;
    let lines=if solution{vec![]}else{rule_lines(p,90)?};
    let step=36;let x0=45;let y0=70;
    let width=(x0+p.width*step+30).max(760);
    let height=y0+p.height*step+45+lines.len()*16;
    let mut s=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><rect width=\"100%\" height=\"100%\" fill=\"white\"/>");
    let _=write!(s,"<g font-family=\"monospace\" fill=\"black\"><text x=\"20\" y=\"24\" font-size=\"18\">{} - {}</text>",xml(&p.name),if solution{"Solution"}else{"Puzzle"});
    for c in 0..p.width{let _=write!(s,"<text x=\"{}\" y=\"62\" font-size=\"12\" text-anchor=\"middle\">C{}</text>",x0+c*step+step/2,c+1);}
    for r in 0..p.height{
        let _=write!(s,"<text x=\"35\" y=\"{}\" font-size=\"12\" text-anchor=\"end\">R{}</text>",y0+r*step+step/2+4,r+1);
        for c in 0..p.width{
            let i=r*p.width+c;let x=x0+c*step;let y=y0+r*step;
            let _=write!(s,"<rect x=\"{x}\" y=\"{y}\" width=\"{step}\" height=\"{step}\" fill=\"white\" stroke=\"black\"/>");
            let v=if solution{proof.solution[i]}else{p.givens[i]};
            if v!=0{let _=write!(s,"<text x=\"{}\" y=\"{}\" font-size=\"19\" text-anchor=\"middle\">{v}</text>",x+step/2,y+step/2+6);}
        }
    }
    for (i,line) in lines.iter().enumerate(){let _=write!(s,"<text x=\"20\" y=\"{}\" font-size=\"12\">{}</text>",y0+p.height*step+27+i*16,xml(line));}
    s.push_str("</g></svg>");Ok(s)
}
