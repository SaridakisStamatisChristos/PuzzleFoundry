//! Deterministic deduction-only grading. Scores are heuristic, not calibrated solve times.
use genres::Puzzle;
use rules::Rule;
use serde::{Serialize,Deserialize};
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Step{pub technique:String,pub cell:usize,pub value:u8,pub candidates:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Grade{pub solved:bool,pub score:u32,pub difficulty:String,pub trace:Vec<Step>}
pub fn grade(p:&Puzzle)->Result<Grade,String>{
    let mut trace=vec![];
    let solved=match p{
        Puzzle::NumberPlacement{givens}=>{
            if givens.len()!=81||givens.iter().any(|&x|x>9){return Err("invalid givens".into());}
            let m=rules::sudoku_model();
            let groups:Vec<_>=m.rules.iter().filter_map(|r|if let Rule::AllDifferent(v)=r{Some(v)}else{None}).collect();
            let mut v=givens.clone();
            loop{
                let mut d=vec![511u16;81];
                for g in &groups{
                    let mut used=0u16;
                    for &i in g.iter(){if v[i]!=0{let b=1<<(v[i]-1);if used&b!=0{return Err("contradictory givens".into());}used|=b;}}
                    for &i in g.iter(){if v[i]==0{d[i]&=!used;}else{d[i]=1<<(v[i]-1);}}
                }
                if d.contains(&0){return Err("contradiction".into());}
                if !v.contains(&0){break m.accepts(&v);}
                let total=d.iter().enumerate().filter(|(i,_)|v[*i]==0).map(|(_,x)|x.count_ones() as usize).sum();
                let mut choice=None;
                if let Some(i)=(0..81).find(|&i|v[i]==0&&d[i].count_ones()==1){choice=Some((i,d[i].trailing_zeros()as u8+1,"naked-single"));}
                if choice.is_none(){
                    'groups:for g in &groups{for k in 0..9{
                        if g.iter().any(|&i|v[i]==k+1){continue;}
                        let ids:Vec<_>=g.iter().copied().filter(|&i|v[i]==0&&d[i]&(1<<k)!=0).collect();
                        if ids.len()==1{choice=Some((ids[0],k+1,"hidden-single"));break 'groups;}
                    }}
                }
                if let Some((i,x,t))=choice{v[i]=x;trace.push(Step{technique:t.into(),cell:i,value:x,candidates:total});}
                else{break false;}
            }
        }
        Puzzle::PictureGrid{clues}=>{
            clues.validate()?;
            let n=clues.rows.len()*clues.cols.len();let mut d=vec![3;n];let mut remaining=n*2;
            if !solver::picture::deduct(clues,&mut d,|i,v|{trace.push(Step{technique:"line-overlap".into(),cell:i,value:v,candidates:remaining});remaining=remaining.saturating_sub(2);}){return Err("contradictory picture".into());}
            !d.contains(&3)
        }
    };
    let score=trace.iter().map(|s|if s.technique=="hidden-single"{3}else{1}).sum();
    let difficulty=if !solved{"requires_trial"}else if score<40{"easy"}else if score<80{"medium"}else{"hard"};
    Ok(Grade{solved,score,difficulty:difficulty.into(),trace})
}
