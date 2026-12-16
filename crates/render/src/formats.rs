//! Shared native printable geometry for exactly recognized clue-only layouts.
use genres::custom::CustomPuzzle;
use solver::sat::UniqueProof;
use std::fmt::Write as _;
type Point=(f64,f64);
enum Mark{
    Square{at:Point,dark:bool},
    Line{a:Point,b:Point,width:f64,white:bool},
    Text{at:Point,size:f64,white:bool,value:String},
    Disc{at:Point,r:f64},
}
struct Scene{n:usize,marks:Vec<Mark>,instructions:&'static str}
fn line(v:&mut Vec<Mark>,a:Point,b:Point,width:f64,white:bool){v.push(Mark::Line{a,b,width,white});}
fn text(v:&mut Vec<Mark>,at:Point,size:f64,white:bool,value:String){v.push(Mark::Text{at,size,white,value});}
fn scene(p:&CustomPuzzle,proof:&UniqueProof,solution:bool)->Option<Scene>{
    let mut marks=vec![];
    if let Some(clues)=rules::fleet::recognize_ships(&p.model){
        if p.width!=8||p.height!=5{return None;}
        let v=if solution{&proof.solution}else{&p.givens};
        for i in 0..16{
            let(x,y)=((i%4)as f64+1.0,(i/4)as f64+1.0);
            marks.push(Mark::Square{at:(x,y),dark:v[i]==2});
            if v[i]==1{text(&mut marks,(x+0.5,y+0.62),0.38,false,"X".into());}
        }
        for i in 0..4{
            text(&mut marks,(0.68,i as f64+1.62),0.35,false,clues[2*i].to_string());
            text(&mut marks,(i as f64+1.5,0.78),0.35,false,clues[2*i+1].to_string());
        }
        if !solution{for(j,&[a,b])in rules::fleet::ship_edges().iter().enumerate(){
            if v[16+j]==0{continue;}
            let x=(a%4+b%4)as f64/2.0+1.5;let y=(a/4+b/4)as f64/2.0+1.5;
            marks.push(Mark::Disc{at:(x,y),r:0.14});
            text(&mut marks,(x,y+0.075),0.22,false,if v[16+j]==2{"+".into()}else{"-".into()});
        }}
        return Some(Scene{n:5,marks,instructions:"One 2-cell ship and two singles; no touching, even diagonally. Counts at margins. X = water; + on border = both ship; - = not both."});
    }
    if let Some(clues)=rules::fleet::recognize_bridges(&p.model){
        if p.width!=10||p.height!=2{return None;}
        let v=if solution{&proof.solution}else{&p.givens};
        let pos=|i:usize|{let(x,y)=rules::fleet::ISLANDS[i];(x as f64+0.5,y as f64+0.5)};
        for(i,&[a,b])in rules::fleet::LINKS.iter().enumerate(){
            let(x,y)=pos(a);let(xx,yy)=pos(b);let horizontal=y==yy;
            if v[i]==2{line(&mut marks,(x,y),(xx,yy),0.045,false);}
            if v[i]==3{
                for offset in [-0.065,0.065]{
                    let(dx,dy)=if horizontal{(0.0,offset)}else{(offset,0.0)};
                    line(&mut marks,(x+dx,y+dy),(xx+dx,yy+dy),0.035,false);
                }
            }
            if !solution{
                let label=if v[i]!=0{Some((v[i]-1).to_string())}else if v[10+i]!=0{Some(if v[10+i]==1{"0".into()}else{"+".into()})}else{None};
                if let Some(label)=label{
                    // Interior crossing links use separated label positions.
                    let t=if i>=8{0.30}else{0.5};
                    let(at_x,at_y)=(x+(xx-x)*t,y+(yy-y)*t);
                    marks.push(Mark::Disc{at:(at_x,at_y),r:0.15});
                    text(&mut marks,(at_x,at_y+0.08),0.23,false,label);
                }
            }
        }
        for(i,&clue)in clues.iter().enumerate(){
            let(x,y)=pos(i);marks.push(Mark::Disc{at:(x,y),r:0.25});
            text(&mut marks,(x,y+0.12),0.35,false,clue.to_string());
        }
        return Some(Scene{n:5,marks,instructions:"Join all islands with 0-2 straight bridges between nearest neighbors, without crossing. Island number = degree. Fixed link 0/1/2 = exact; + = at least one."});
    }
    if p.width!=p.height{return None;}
    let n=p.width;
    if let Some((l,targets))=rules::formats::recognize_kakuro_n(n,&p.model,&p.givens){
        for i in 0..n*n{
            let(x,y)=((i%n)as f64,(i/n)as f64);
            let white=l.white.contains(&i);
            marks.push(Mark::Square{at:(x,y),dark:!white});
            if white&&solution{text(&mut marks,(x+0.5,y+0.63),0.48,false,proof.solution[i].to_string());}
            if l.clues.iter().any(|&(j,_)|j==i){line(&mut marks,(x,y),(x+1.0,y+1.0),0.018,true);}
            for (k,&(j,horizontal)) in l.clues.iter().enumerate(){if j==i{
                let at=if horizontal{(x+0.73,y+0.34)}else{(x+0.27,y+0.78)};
                text(&mut marks,at,0.27,true,targets[k].to_string());
            }}
        }
        return Some(Scene{n,marks,instructions:"Use digits 1-9, no repeats in a run. Upper clue = right; lower = down."});
    }
    let regions=rules::formats::recognize_star_n(n,&p.model,&p.givens)?;
    for i in 0..n*n{
        let(x,y)=((i%n)as f64,(i/n)as f64);
        marks.push(Mark::Square{at:(x,y),dark:false});
    }
    for i in 0..n*n{
        let(x,y)=((i%n)as f64,(i/n)as f64);
        if i%n==0||regions[i]!=regions[i-1]{line(&mut marks,(x,y),(x,y+1.0),0.075,false);}
        if i/n==0||regions[i]!=regions[i-n]{line(&mut marks,(x,y),(x+1.0,y),0.075,false);}
        if i%n==n-1{line(&mut marks,(x+1.0,y),(x+1.0,y+1.0),0.075,false);}
        if i/n==n-1{line(&mut marks,(x,y+1.0),(x+1.0,y+1.0),0.075,false);}
        if solution&&proof.solution[i]==2{
            let points:Vec<_>=(0..10).map(|k|{
                let a=std::f64::consts::PI*(k as f64/5.0-0.5);let r=if k%2==0{0.32}else{0.14};
                (x+0.5+r*a.cos(),y+0.5+r*a.sin())
            }).collect();
            for k in 0..10{line(&mut marks,points[k],points[(k+1)%10],0.045,false);}
        }
    }
    Some(Scene{n,marks,instructions:"One star in each row, column and region. No touching, even diagonally."})
}
pub fn svg(p:&CustomPuzzle,proof:&UniqueProof,solution:bool)->Option<String>{
    let sc=scene(p,proof,solution)?;let step=54.0;let x0=30.0;let y0=90.0;
    let h=124+sc.n*54;
    let mut out=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"680\" height=\"{h}\" viewBox=\"0 0 680 {h}\"><rect width=\"100%\" height=\"100%\" fill=\"white\"/><g font-family=\"sans-serif\"><text x=\"30\" y=\"24\" font-size=\"18\">{} - {}</text>",p.name,if solution{"Solution"}else{"Puzzle"});
    let mut row=String::new();let mut ty=44;
    for word in sc.instructions.split_whitespace(){if !row.is_empty()&&row.len()+word.len()+1>85{let _=write!(out,"<text x=\"30\" y=\"{ty}\" font-size=\"12\">{row}</text>");row.clear();ty+=16;}if !row.is_empty(){row.push(' ');}row.push_str(word);}
    if !row.is_empty(){let _=write!(out,"<text x=\"30\" y=\"{ty}\" font-size=\"12\">{row}</text>");}
    let pos=|(x,y):Point|(x0+x*step,y0+y*step);
    for m in sc.marks{match m{
        Mark::Square{at,dark}=>{let(x,y)=pos(at);let fill=if dark{"#222"}else{"white"};let _=write!(out,"<rect x=\"{x:.2}\" y=\"{y:.2}\" width=\"{step}\" height=\"{step}\" fill=\"{fill}\" stroke=\"black\" stroke-width=\"0.7\"/>");}
        Mark::Line{a,b,width,white}=>{let(x,y)=pos(a);let(xx,yy)=pos(b);let c=if white{"white"}else{"black"};let _=write!(out,"<path d=\"M{x:.2} {y:.2} L{xx:.2} {yy:.2}\" stroke=\"{c}\" stroke-width=\"{:.2}\" fill=\"none\"/>",width*step);}
        Mark::Disc{at,r}=>{let(x,y)=pos(at);let _=write!(out,"<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{:.2}\" fill=\"white\" stroke=\"black\" stroke-width=\"0.9\"/>",r*step);}
        Mark::Text{at,size,white,value}=>{let(x,y)=pos(at);let c=if white{"white"}else{"black"};let _=write!(out,"<text x=\"{x:.2}\" y=\"{y:.2}\" text-anchor=\"middle\" font-size=\"{:.2}\" fill=\"{c}\">{value}</text>",size*step);}
    }}
    out.push_str("</g></svg>");Some(out)
}
pub fn pdf(p:&CustomPuzzle,proof:&UniqueProof,solution:bool,w:f64,h:f64,index:usize)->Option<String>{
    let sc=scene(p,proof,solution)?;
    let step=((w-80.0)/sc.n as f64).min((h-140.0)/sc.n as f64).min(54.0);
    let x0=(w-sc.n as f64*step)/2.0;let y0=h-105.0;
    let pos=|(x,y):Point|(x0+x*step,y0-y*step);
    let mut out=String::from("0 G 0 g\n");
    super::pdf::label(&mut out,30.0,h-30.0,12.0,&format!("{} {index} - {}",if solution{"Solution"}else{"Puzzle"},p.name));
    // Keep text inside even the 6x9 trim; split at word boundaries.
    let mut row=String::new();let mut y=h-51.0;
    for word in sc.instructions.split_whitespace(){
        if !row.is_empty()&&row.len()+word.len()+1>((w-60.0)/5.0)as usize{
            super::pdf::label(&mut out,30.0,y,9.0,&row);row.clear();y-=13.0;
        }
        if !row.is_empty(){row.push(' ');}row.push_str(word);
    }
    if !row.is_empty(){super::pdf::label(&mut out,30.0,y,9.0,&row);}
    for m in sc.marks{match m{
        Mark::Square{at,dark}=>{let(x,y)=pos(at);let gray=if dark{0.13}else{1.0};let _=writeln!(out,"q {gray:.2} g 0 G 0.6 w {x:.2} {:.2} {step:.2} {step:.2} re B Q",y-step);}
        Mark::Line{a,b,width,white}=>{let(x,y)=pos(a);let(xx,yy)=pos(b);let gray=if white{1}else{0};let _=writeln!(out,"q {gray} G {:.2} w {x:.2} {y:.2} m {xx:.2} {yy:.2} l S Q",width*step);}
        Mark::Disc{at,r}=>{
            let(x,y)=pos(at);let r=r*step;let k=r*0.5522847498;
            let _=writeln!(out,"q 1 g 0 G 0.8 w {} {y} m {} {} {} {} {x} {} c {} {} {} {} {} {y} c {} {} {} {} {x} {} c {} {} {} {} {} {y} c B Q",x+r,x+r,y+k,x+k,y+r,y+r,x-k,y+r,x-r,y+k,x-r,x-r,y-k,x-k,y-r,y-r,x+k,y-r,x+r,y-k,x+r);
        }
        Mark::Text{at,size,white,value}=>{let(x,y)=pos(at);let sz=size*step;let gray=if white{1}else{0};let _=writeln!(out,"q {gray} g");super::pdf::label(&mut out,x-sz*0.28*value.len()as f64,y,sz,&value);out.push_str("Q\n");}
    }}
    Some(out)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn no_witness_digits_in_kakuro_puzzle(){
        let m=rules::formats::kakuro([16,9,6,7,20,4]).unwrap();
        let p=CustomPuzzle{name:"kakuro-4".into(),width:4,height:4,model:m,givens:rules::formats::kakuro_givens()};
        let proof=UniqueProof{format:"test".into(),solution:vec![9;16],rup:solver::sat::RupProof{clauses:vec![]}};
        let s=scene(&p,&proof,false).unwrap();
        assert_eq!(s.marks.iter().filter(|m|matches!(m,Mark::Text{..})).count(),6);
        assert_eq!(scene(&p,&proof,true).unwrap().marks.iter().filter(|m|matches!(m,Mark::Text{..})).count(),14);
    }
}
