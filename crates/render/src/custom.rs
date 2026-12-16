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
    if p.name=="ships-4"&&p.model.cells==40&&p.width==8{
        lines.push("Fleet encoding: variables 1-16 are the 4x4 board in row-major order.".into());
        lines.push("1 = empty, 2 = ship. One length-2 ship and two length-1 ships.".into());
        let mut k=16;
        for a in 0..16usize{for b in a+1..16usize{
            if (a/4).abs_diff(b/4)+(a%4).abs_diff(b%4)==1{
                lines.push(format!("{}: occupancy pair at board {} and {}.",coordinate(k,p.width),coordinate(a,4),coordinate(b,4)));k+=1;
            }
        }}
    }
    if p.name=="bridges-8"&&p.model.cells==20&&p.width==10{
        lines.push("Bridge encoding: top row = multiplicity plus one; bottom row = active flags.".into());
        lines.push("Eight islands numbered clockwise from upper left; links 1-8 join consecutive islands.".into());
        lines.push("Link 9 joins islands 2 and 6; link 10 joins islands 4 and 8. They cannot cross.".into());
        lines.push("Island positions: (0,0),(2,0),(4,0),(4,2),(4,4),(2,4),(0,4),(0,2).".into());
    }
    if let Some(layout)=rules::graph::recognized(&p.name,&p.model){
        lines.push("Edge selection: 1 = absent, 2 = present.".into());
        if let (Some(a),Some(b))=(layout.start,layout.end){
            lines.push(format!("Path endpoints: V{} and V{}; visit every vertex once.",a+1,b+1));
        }else{lines.push("Select a single closed loop of eight edges.".into());}
        lines.push(format!("Graph vertices: {} columns by {} rows.",layout.width,layout.height));
        for (i,[a,b]) in layout.edges.iter().copied().enumerate(){
            lines.push(format!("{}: V{} (R{}C{}) to V{} (R{}C{})",coordinate(i,p.width),a+1,a/layout.width+1,a%layout.width+1,b+1,b/layout.width+1,b%layout.width+1));
        }
    }
    for (j,rule) in p.model.rules.iter().enumerate(){
        let ids=|cells:&[usize]|cells.iter().map(|&i|coordinate(i,p.width)).collect::<Vec<_>>().join(" ");
        let text=match rule{
            Rule::AllDifferent(cells)=>format!("{}. All different: {}",j+1,ids(cells)),
            Rule::Sum{cells,target}=>format!("{}. Sum = {}: {}",j+1,target,ids(cells)),
            Rule::Less{left,right}=>format!("{}. {} < {}",j+1,coordinate(*left,p.width),coordinate(*right,p.width)),
            Rule::Connected{cells,edges,value}=>format!("{}. Nonempty connected value {} among {}. Links: {}",j+1,value,ids(cells),edges.iter().map(|&[a,b]|format!("{}-{}",coordinate(a,p.width),coordinate(b,p.width))).collect::<Vec<_>>().join(" ")),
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
    if let Some(svg)=crate::formats::svg(p,proof,solution){return Ok(svg);}
    let lines=if solution{vec![]}else{rule_lines(p,90)?};
    let step=36;let x0=45;let y0=70;
    let width=(x0+p.width*step+30).max(760);
    let graph=crate::graph::diagram(p,proof,solution);
    let extra=graph.as_ref().map_or(0,|g|70+(g.height-1)*65);
    let height=y0+p.height*step+45+extra+lines.len()*16;
    let mut s=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><rect width=\"100%\" height=\"100%\" fill=\"white\"/>");
    let _=write!(s,"<g font-family=\"monospace\" fill=\"black\"><text x=\"20\" y=\"24\" font-size=\"18\">{} - {}</text>",xml(&p.name),if solution{"Solution"}else{"Puzzle"});
    for c in 0..p.width{let _=write!(s,"<text x=\"{}\" y=\"62\" font-size=\"12\" text-anchor=\"middle\">C{}</text>",x0+c*step+step/2,c+1);}
    for r in 0..p.height{
        let _=write!(s,"<text x=\"35\" y=\"{}\" font-size=\"12\" text-anchor=\"end\">R{}</text>",y0+r*step+step/2+4,r+1);
        for c in 0..p.width{
            let x=x0+c*step;let y=y0+r*step;
            let _=write!(s,"<rect x=\"{x}\" y=\"{y}\" width=\"{step}\" height=\"{step}\" fill=\"white\" stroke=\"black\"/>");
        }
    }
    if !solution{
        use crate::notation::Mark;
        let pos=|(x,y):(f64,f64)|(x0 as f64+x*step as f64,y0 as f64+y*step as f64);
        for mark in crate::notation::marks(p){
            match mark{
                Mark::Line{a,b,width,gray,dashed}=>{
                    let (x,y)=pos(a);let (xx,yy)=pos(b);let shade=(gray*255.0)as u8;
                    let dash=if dashed{" stroke-dasharray=\"2 2\""}else{""};
                    let _=write!(s,"<path d=\"M{x:.2} {y:.2} L{xx:.2} {yy:.2}\" fill=\"none\" stroke=\"rgb({shade},{shade},{shade})\" stroke-width=\"{:.2}\"{dash}/>",width*step as f64);
                }
                Mark::Circle{center,radius,width,gray}=>{
                    let (x,y)=pos(center);let shade=(gray*255.0)as u8;
                    let _=write!(s,"<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{:.2}\" fill=\"none\" stroke=\"rgb({shade},{shade},{shade})\" stroke-width=\"{:.2}\"/>",radius*step as f64,width*step as f64);
                }
                Mark::Label{at,text}=>{let(x,y)=pos(at);let _=write!(s,"<text x=\"{x:.2}\" y=\"{y:.2}\" font-size=\"9\">{}</text>",xml(&text));}
            }
        }
    }
    for r in 0..p.height{for c in 0..p.width{
        let i=r*p.width+c;let x=x0+c*step;let y=y0+r*step;
        let v=if solution{proof.solution[i]}else{p.givens[i]};
        if v!=0{let _=write!(s,"<text x=\"{}\" y=\"{}\" font-size=\"19\" text-anchor=\"middle\">{v}</text>",x+step/2,y+step/2+6);}
    }}
    if let Some(g)=graph{
        let gx=70.0;let gy=(y0+p.height*step+55)as f64;let pitch=65.0;
        let pos=|i:usize|(gx+g.nodes[i].x as f64*pitch,gy+g.nodes[i].y as f64*pitch);
        for e in &g.edges{
            let(x,y)=pos(e.a);let(xx,yy)=pos(e.b);
            let stroke=if e.present{"stroke=\"black\" stroke-width=\"3\""}else{"stroke=\"#777\" stroke-width=\"1\" stroke-dasharray=\"4 4\""};
            let _=write!(s,"<path d=\"M{x:.1} {y:.1} L{xx:.1} {yy:.1}\" fill=\"none\" {stroke}/>");
        }
        for (i,n) in g.nodes.iter().enumerate(){
            let(x,y)=pos(i);
            let _=write!(s,"<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"12\" fill=\"white\" stroke=\"black\"/><text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"9\">{}</text>",y+3.0,n.label);
        }
        let _=write!(s,"<text x=\"20\" y=\"{}\" font-size=\"12\">Graph: solid = present, dashed = excluded, omitted = unknown in puzzle.</text>",y0+p.height*step+24);
    }
    for (i,line) in lines.iter().enumerate(){let _=write!(s,"<text x=\"20\" y=\"{}\" font-size=\"12\">{}</text>",y0+p.height*step+27+extra+i*16,xml(line));}
    s.push_str("</g></svg>");Ok(s)
}
