//! Physical puzzle renderers: no witness is rendered on a puzzle page.
use rules::premium::{self as p,Spec};
use crate::pdf::{self,Trim};
use std::fmt::Write as _;
#[derive(Clone)]enum Mark{Line(f64,f64,f64,f64,f64),WhiteLine(f64,f64,f64,f64),Box(f64,f64,bool),Text(f64,f64,f64,String,bool),Circle(f64,f64,f64)}
struct Scene{w:f64,h:f64,marks:Vec<Mark>,rules:&'static str}
fn scene(s:&Spec,g:&[u8],sol:&[u8],answer:bool)->Result<Scene,String>{
    let(m,_,_,_)=s.model()?;if g.len()!=m.cells||!s.accepts(sol){return Err("invalid physical diagram".into());}
    let v=if answer{sol}else{g};let mut a=vec![];
    let (w,h,rule)=match s{
        Spec::Kakuro{n,white,runs}|Spec::CrossSums{n,white,runs}=>{
            let n=*n;
            for i in 0..n*n{let(x,y)=((i%n)as f64,(i/n)as f64);let white=white.contains(&i);a.push(Mark::Box(x,y,!white));
                if white&&v[i]>0{a.push(Mark::Text(x+0.5,y+0.65,0.5,v[i].to_string(),false));}
            }
            let mut split=vec![];
            for r in runs{let i=r.cells[0];let horizontal=r.cells[1]==i+1;let j=i-if horizontal{1}else{n};let(x,y)=((j%n)as f64,(j/n)as f64);
                if !split.contains(&j){a.push(Mark::WhiteLine(x,y,x+1.0,y+1.0));split.push(j);}
                let(x,y)=if horizontal{(x+0.73,y+0.33)}else{(x+0.26,y+0.78)};a.push(Mark::Text(x,y,0.24,r.target.to_string(),true));
            }(n as f64,n as f64,"Digits 1-9, no repeats in a run. Upper clue = right; lower = down.")
        }
        Spec::Arithmetic{n,cages}=>{
            let n=*n;let mut region=vec![0;n*n];
            for(j,c)in cages.iter().enumerate(){for &i in &c.cells{region[i]=j;}}
            for i in 0..n*n{let(x,y)=((i%n)as f64,(i/n)as f64);a.push(Mark::Box(x,y,false));
                if i%n==0||region[i]!=region[i-1]{a.push(Mark::Line(x,y,x,y+1.0,0.07));}
                if i/n==0||region[i]!=region[i-n]{a.push(Mark::Line(x,y,x+1.0,y,0.07));}
                if v[i]>0{a.push(Mark::Text(x+0.5,y+0.72,0.48,v[i].to_string(),false));}
            }
            for c in cages{let i=c.cells[0];a.push(Mark::Text((i%n)as f64+0.25,(i/n)as f64+0.24,0.22,format!("{}{}",c.target,c.op),false));}
            (n as f64,n as f64,"Use each digit once per row and column. Each outlined cage gives its arithmetic target.")
        }
        Spec::Stars{n,regions,..}=>{
            let n=*n;
            for i in 0..n*n{let(x,y)=((i%n)as f64,(i/n)as f64);a.push(Mark::Box(x,y,false));
                if i%n==0||regions[i]!=regions[i-1]{a.push(Mark::Line(x,y,x,y+1.0,0.07));}
                if i/n==0||regions[i]!=regions[i-n]{a.push(Mark::Line(x,y,x+1.0,y,0.07));}
                if v[i]==2{for k in 0..10{let point=|k:usize|{let t=std::f64::consts::PI*(k as f64/5.0-0.5);let r=if k%2==0{0.33}else{0.15};(x+0.5+r*t.cos(),y+0.5+r*t.sin())};let(u,z)=point(k);let(uu,zz)=point((k+1)%10);a.push(Mark::Line(u,z,uu,zz,0.045));}}
            }(n as f64,n as f64,"Place two stars per row, column and outlined region. Stars cannot touch, even diagonally.")
        }
        Spec::Ships{n,rows,cols}=>{
            let n=*n;
            for i in 0..n*n{let(x,y)=((i%n)as f64+1.0,(i/n)as f64+1.0);a.push(Mark::Box(x,y,v[i]==2));if v[i]==1{a.push(Mark::Text(x+0.5,y+0.65,0.42,"X".into(),false));}}
            for i in 0..n{a.push(Mark::Text(0.65,i as f64+1.65,0.35,rows[i].to_string(),false));a.push(Mark::Text(i as f64+1.5,0.75,0.35,cols[i].to_string(),false));}
            (n as f64+1.0,n as f64+1.0,"Fleet: 4,3,3,2,2,2,1,1,1,1. No touching, even diagonally. X = water; black = ship.")
        }
        _=>{
            let(nodes,side,edges)=s.edges().ok_or("missing graph")?;
            let pos=|i:usize|((nodes[i]%side)as f64+0.5,(nodes[i]/side)as f64+0.5);
            for (i,&[u,z])in edges.iter().enumerate(){let(x,y)=pos(u);let(xx,yy)=pos(z);
                if v[i]>1{
                    if v[i]==3{for d in [-0.08,0.08]{let(dx,dy)=if y==yy{(0.0,d)}else{(d,0.0)};a.push(Mark::Line(x+dx,y+dy,xx+dx,yy+dy,0.045));}}
                    else{a.push(Mark::Line(x,y,xx,yy,0.07));}
                }else if v[i]==1&&!answer{a.push(Mark::Text(x+(xx-x)*0.46,y+(yy-y)*0.46,0.20,"X".into(),false));}
            }
            match s{
                Spec::Bridges{degrees,..}=>{for(i,&k)in degrees.iter().enumerate(){let(x,y)=pos(i);a.push(Mark::Circle(x,y,0.24));a.push(Mark::Text(x,y+0.12,0.36,k.to_string(),false));}(side as f64,side as f64,"Join all islands with 0-2 straight bridges to nearest neighbors. No crossing; numbers count bridges.")}
                Spec::Loop{n,clues}=>{for i in 0..nodes.len(){let(x,y)=pos(i);a.push(Mark::Circle(x,y,0.045));}for(i,c)in clues.iter().enumerate(){if let Some(k)=c{a.push(Mark::Text((i% *n)as f64+1.0,(i/ *n)as f64+1.15,0.4,k.to_string(),false));}}(side as f64,side as f64,"Draw one closed loop along grid edges. A number counts selected edges around its cell.")}
                Spec::Path{width,height,start,end,knight}=>{for i in 0..nodes.len(){let(x,y)=pos(i);a.push(Mark::Circle(x,y,0.16));if i==*start||i==*end{a.push(Mark::Text(x,y+0.08,0.25,if i==*start{"S"}else{"E"}.into(),false));}}(*width as f64,*height as f64,if *knight{"Visit each vertex once by knight moves, from S to E. X excludes a link."}else{"Visit each vertex once by king moves, from S to E. X excludes a link."})}
                _=>unreachable!()
            }
        }
    };
    Ok(Scene{w,h,marks:a,rules:rule})
}
pub fn svg(s:&Spec,g:&[u8],sol:&[u8],answer:bool)->Result<String,String>{
    let sc=scene(s,g,sol,answer)?;let step=54.0;let w=(sc.w*step+48.0).max(620.0);let h=sc.h*step+98.0;
    let pos=|x:f64,y:f64|(24.0+x*step,72.0+y*step);
    let mut o=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\"><rect width=\"100%\" height=\"100%\" fill=\"white\"/><g font-family=\"sans-serif\"><text x=\"24\" y=\"24\" font-size=\"18\">{} - {}</text><text x=\"24\" y=\"46\" font-size=\"10\">{}</text>",s.name(),if answer{"Solution"}else{"Puzzle"},sc.rules);
    for m in sc.marks{match m{
        Mark::Box(x,y,d)=>{let(x,y)=pos(x,y);let _=write!(o,"<rect x=\"{x}\" y=\"{y}\" width=\"{step}\" height=\"{step}\" fill=\"{}\" stroke=\"black\" stroke-width=\"0.7\"/>",if d{"#222"}else{"white"});}
        Mark::Line(x,y,xx,yy,t)=>{let(x,y)=pos(x,y);let(xx,yy)=pos(xx,yy);let _=write!(o,"<path d=\"M{x} {y} L{xx} {yy}\" stroke=\"black\" stroke-width=\"{}\" fill=\"none\"/>",t*step);}
        Mark::WhiteLine(x,y,xx,yy)=>{let(x,y)=pos(x,y);let(xx,yy)=pos(xx,yy);let _=write!(o,"<path d=\"M{x} {y} L{xx} {yy}\" stroke=\"white\" stroke-width=\"1\"/>");}
        Mark::Text(x,y,t,v,white)=>{let(x,y)=pos(x,y);let _=write!(o,"<text x=\"{x}\" y=\"{y}\" font-size=\"{}\" text-anchor=\"middle\" fill=\"{}\">{v}</text>",t*step,if white{"white"}else{"black"});}
        Mark::Circle(x,y,r)=>{let(x,y)=pos(x,y);let _=write!(o,"<circle cx=\"{x}\" cy=\"{y}\" r=\"{}\" stroke=\"black\" fill=\"white\"/>",r*step);}
    }}o.push_str("</g></svg>");Ok(o)
}
pub fn page(s:&Spec,g:&[u8],sol:&[u8],answer:bool,trim:Trim,i:usize)->Result<String,String>{
    let sc=scene(s,g,sol,answer)?;let(w,h)=(trim.width as f64,trim.height as f64);let step=((w-60.0)/sc.w).min((h-144.0)/sc.h).min(48.0);
    if step<18.0{return Err("trim too small".into());}
    let pos=|x:f64,y:f64|((w-sc.w*step)/2.0+x*step,h-100.0-y*step);
    let mut o=String::from("0 G 0 g\n");
    pdf::label(&mut o,30.0,h-34.0,14.0,&format!("{} - {} {i}",s.name(),if answer{"Solution"}else{"Puzzle"}));
    let mut line=String::new();let mut y=h-51.0;
    for word in sc.rules.split_whitespace(){if !line.is_empty()&&line.len()+word.len()+1>((w-60.0)/5.0)as usize{pdf::label(&mut o,30.0,y,9.0,&line);line.clear();y-=13.0;}if !line.is_empty(){line.push(' ');}line.push_str(word);}
    pdf::label(&mut o,30.0,y,9.0,&line);
    for m in sc.marks{match m{
        Mark::Box(x,y,d)=>{let(x,y)=pos(x,y+1.0);let _=writeln!(o,"{} g {x:.2} {y:.2} {step:.2} {step:.2} re f 0 g 0.4 w {x:.2} {y:.2} {step:.2} {step:.2} re S",if d{"0.13"}else{"1"});}
        Mark::Line(x,y,xx,yy,t)=>{let(x,y)=pos(x,y);let(xx,yy)=pos(xx,yy);let _=writeln!(o,"{:.2} w {x:.2} {y:.2} m {xx:.2} {yy:.2} l S",t*step);}
        Mark::WhiteLine(x,y,xx,yy)=>{let(x,y)=pos(x,y);let(xx,yy)=pos(xx,yy);let _=writeln!(o,"1 G 0.6 w {x:.2} {y:.2} m {xx:.2} {yy:.2} l S 0 G");}
        Mark::Text(x,y,t,v,white)=>{let(x,y)=pos(x,y);if white{o.push_str("1 g\n");}pdf::label(&mut o,x-v.len()as f64*t*step*0.25,y,t*step,&v);o.push_str("0 g\n");}
        Mark::Circle(x,y,r)=>{let(x,y)=pos(x,y);let r=r*step;let k=r*0.55228475;let _=writeln!(o,"1 g 0.5 w {:.2} {y:.2} m {:.2} {:.2} {:.2} {:.2} {x:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {y:.2} c {:.2} {:.2} {:.2} {:.2} {x:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {y:.2} c h B 0 g",x+r,x+r,y+k,x+k,y+r,y+r,x-k,y+r,x-r,y+k,x-r,x-r,y-k,x-k,y-r,y-r,x+k,y-r,x+r,y-k,x+r);}
    }}pdf::label(&mut o,30.0,24.0,9.0,&i.to_string());Ok(o)
}
