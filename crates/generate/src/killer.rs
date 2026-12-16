//! Cage-only Killer Sudoku generation. All published clues are sums of
//! connected nonsingleton cages. The original model is independently counted
//! and SAT/RUP verified; derived arithmetic is never assumed by the checker.
use crate::{Rng,sample_grid};
use rules::{Rule,Model,killer::{self,Cage}};
use genres::custom::CustomPuzzle;
use serde::{Serialize,Deserialize};
use std::collections::{BTreeMap,HashSet};
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Tier{Easy,Medium,Hard}
impl Tier{
    pub fn parse(s:&str)->Result<Self,String>{match s{"easy"=>Ok(Self::Easy),"medium"=>Ok(Self::Medium),"hard"=>Ok(Self::Hard),_=>Err("invalid Killer tier".into())}}
    pub fn name(self)->&'static str{match self{Self::Easy=>"easy",Self::Medium=>"medium",Self::Hard=>"hard"}}
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Step{pub method:String,pub cells:Vec<usize>,pub unit:Option<usize>,pub target:Option<u32>,pub removed:Vec<(usize,u8)>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Trace{pub solved:bool,pub steps:Vec<Step>,pub solution:Vec<u8>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Quality{pub tier:Tier,pub cage_count:usize,pub sizes:BTreeMap<usize,usize>,pub bent_cages:usize,pub cross_box_cages:usize,pub techniques:BTreeMap<String,usize>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Premium{
    pub schema:String,pub seed:u64,pub puzzle:CustomPuzzle,pub cages:Vec<Cage>,
    pub proof:solver::sat::UniqueProof,pub trace:Trace,pub canonical:String,pub quality:Quality,
}
fn box_id(i:usize)->usize{(i/27)*3+(i%9)/3}
fn neighbors(i:usize)->Vec<usize>{(0..81).filter(|&j|killer::adjacent(i,j)).collect()}
fn partition(solution:&[u8],rng:&mut Rng,profile:u8)->Option<Vec<Cage>>{
    // Randomized connected partition with bounded backtracking. The most
    // constrained uncovered cell is selected first, and every candidate
    // cage consists of distinct witness digits. No singleton cages.
    fn rec(solution:&[u8],rng:&mut Rng,used:&mut[bool;81],out:&mut Vec<Cage>,budget:&mut usize,profile:u8)->bool{
        if *budget==0{return false;}*budget-=1;
        if used.iter().all(|&x|x){return true;}
        let mut free:Vec<_>=(0..81).filter(|&i|!used[i]).collect();
        rng.shuffle(&mut free);
        free.sort_by_key(|&i|neighbors(i).iter().filter(|&&j|!used[j]&&solution[i]!=solution[j]).count());
        let start=free[0];let mut options=vec![];
        fn grow(s:&[u8],used:&[bool;81],cells:&mut Vec<usize>,out:&mut Vec<Vec<usize>>,max:usize){
            if cells.len()>=2{let mut c=cells.clone();c.sort_unstable();if !out.contains(&c){out.push(c);}}
            if cells.len()==max{return;}
            let mut near=vec![];
            for &i in cells.iter(){for j in neighbors(i){
                if !used[j]&&!cells.contains(&j)&&!cells.iter().any(|&k|s[k]==s[j])&&!near.contains(&j){near.push(j);}
            }}
            for j in near{cells.push(j);grow(s,used,cells,out,max);cells.pop();}
        }
        grow(solution,used,&mut vec![start],&mut options,if profile==0{3}else{4});
        rng.shuffle(&mut options);
        // Prefer short cages for the easy and medium editions.
        if profile==0{options.sort_by_key(|c|c.len());}
        else if profile<=4{options.sort_by_key(|c|{let target=c.iter().map(|&i|solution[i] as u32).sum();let combinations=killer::tuples(c.len(),target).len();let cross=c.iter().any(|&i|box_id(i)!=box_id(c[0]));let penalty=if profile==4 && !cross{12}else{0};(combinations+penalty+if profile==2{c.len()*6}else{0})/if profile==3{8}else{3}});}
        else if profile==5{options.sort_by_key(|c|c.len().abs_diff(3));}
        for c in options{
            for &i in &c{used[i]=true;}
            let target=c.iter().map(|&i|solution[i]as u32).sum();
            out.push(Cage{cells:c.clone(),target});
            if rec(solution,rng,used,out,budget,profile){return true;}
            out.pop();for &i in &c{used[i]=false;}
        }false
    }
    let mut out=vec![];
    if !rec(solution,rng,&mut[false;81],&mut out,&mut 3000,profile){return None;}
    out.sort_by_key(|c|c.cells[0]);Some(out)
}
fn apply(d:&mut[u32],r:&Rule,method:&str,cells:&[usize],unit:Option<usize>,target:Option<u32>,steps:&mut Vec<Step>)->Result<bool,String>{
    let old=d.to_vec();
    let m=Model{order:9,cells:81,rules:vec![r.clone()]};
    if !solver::propagate(&m,d){return Err("contradictory Killer deductions".into());}
    let mut removed=vec![];
    for i in 0..81{for v in 1..=9{if (old[i]&!d[i])&(1<<(v-1))!=0{removed.push((i,v));}}}
    if removed.is_empty(){return Ok(false);}
    steps.push(Step{method:method.into(),cells:cells.to_vec(),unit,target,removed});Ok(true)
}
fn subsets(d:&mut[u32],ids:&[usize],u:usize,steps:&mut Vec<Step>)->Result<bool,String>{
    for mask in 1u32..512{let k=mask.count_ones();if !(2..=4).contains(&k){continue;}
        let chosen:Vec<_>=ids.iter().copied().filter(|&i|d[i].count_ones()>1&&d[i]&!mask==0).collect();
        if chosen.len()!=k as usize||chosen.iter().fold(0,|acc,&i|acc|d[i])!=mask{continue;}
        let mut removed=vec![];
        for &i in ids{if !chosen.contains(&i){
            for v in 1..=9{if d[i]&mask&(1<<(v-1))!=0{removed.push((i,v));}}
            d[i]&=!mask;if d[i]==0{return Err("empty subset domain".into());}
        }}
        if !removed.is_empty(){steps.push(Step{method:"naked-subset".into(),cells:chosen,unit:Some(u),target:None,removed});return Ok(true);}
    }Ok(false)
}
pub fn deduce(cages:&[Cage],level:Tier)->Result<Trace,String>{
    let m=killer::model(cages)?;let mut d=vec![511;81];let mut steps=vec![];
    let extra=if level>=Tier::Medium{killer::derived(cages)}else{vec![]};
    loop{
        let mut changed=false;
        for (u,r) in m.rules[..27].iter().enumerate(){
            let Rule::AllDifferent(ids)=r else{unreachable!()};
            changed|=apply(&mut d,r,"unit-singles",ids,Some(u),None,&mut steps)?;
        }
        for (i,c) in cages.iter().enumerate(){
            changed|=apply(&mut d,&m.rules[27+i*3+2],"cage-combinations",&c.cells,None,Some(c.target),&mut steps)?;
        }
        if changed{continue;}
        for x in &extra{
            // Exact supported sums without a distinctness restriction for outies.
            let r=if x.innie&&x.cells.len()>=2{
                Rule::Table{cells:x.cells.clone(),tuples:killer::tuples(x.cells.len(),x.target)}
            }else{Rule::Sum{cells:x.cells.clone(),target:x.target}};
            if apply(&mut d,&r,if x.innie{"45-innie"}else{"45-outie"},&x.cells,Some(x.unit),Some(x.target),&mut steps)?{changed=true;break;}
        }
        if changed{continue;}
        if level>=Tier::Hard{
            for(u,r)in m.rules[..27].iter().enumerate(){
                let Rule::AllDifferent(ids)=r else{unreachable!()};
                if subsets(&mut d,ids,u,&mut steps)?{changed=true;break;}
            }
        }
        if !changed{break;}
    }
    let solved=d.iter().all(|x|x.count_ones()==1);
    let solution=if solved{d.iter().map(|x|x.trailing_zeros()as u8+1).collect()}else{vec![]};
    if solved&&!m.accepts(&solution){return Err("deduction witness invalid".into());}
    Ok(Trace{solved,steps,solution})
}
fn tier(t:&Trace)->Tier{
    if t.steps.iter().any(|s|s.method=="naked-subset"){Tier::Hard}
    else if t.steps.iter().any(|s|s.method.starts_with("45-")){Tier::Medium}
    else{Tier::Easy}
}
fn quality(cages:&[Cage],t:&Trace)->Quality{
    let mut sizes=BTreeMap::new();let mut techniques=BTreeMap::new();let mut bent=0;let mut cross=0;
    for c in cages{
        *sizes.entry(c.cells.len()).or_insert(0)+=1;
        if c.cells.iter().any(|&i|i/9!=c.cells[0]/9)&&c.cells.iter().any(|&i|i%9!=c.cells[0]%9){bent+=1;}
        if c.cells.iter().any(|&i|box_id(i)!=box_id(c.cells[0])){cross+=1;}
    }
    for s in &t.steps{*techniques.entry(s.method.clone()).or_insert(0)+=s.removed.len();}
    Quality{tier:tier(t),cage_count:cages.len(),sizes,bent_cages:bent,cross_box_cages:cross,techniques}
}
pub fn canonical(cages:&[Cage])->String{
    let mut keys=vec![];
    // D4 board symmetries and digit complement (v -> 10-v).
    for trans in [false,true]{for fy in [false,true]{for fx in [false,true]{for complement in [false,true]{
        let mut c:Vec<_>=cages.iter().map(|c|{
            let mut ids:Vec<_>=c.cells.iter().map(|&i|{
                let(r,col)=(i/9,i%9);let(r,col)=if trans{(col,r)}else{(r,col)};
                (if fy{8-r}else{r})*9+if fx{8-col}else{col}
            }).collect();ids.sort_unstable();
            (ids,if complement{10*c.cells.len()as u32-c.target}else{c.target})
        }).collect();c.sort();
        keys.push(format!("killer-v1:{c:?}"));
    }}}}keys.into_iter().min().unwrap()
}
fn previous(t:Tier)->Option<Tier>{match t{Tier::Easy=>None,Tier::Medium=>Some(Tier::Easy),Tier::Hard=>Some(Tier::Medium)}}
fn candidate(seed:u64,target:Tier)->Result<Option<Premium>,String>{
    let mut rng=Rng::new(seed);let mut solution=vec![0;81];
    if !sample_grid(&mut solution,&mut rng){return Err("grid sampling failed".into());}
    let Some(cages)=partition(&solution,&mut rng,if target==Tier::Easy{0}else{1+(seed%7) as u8})else{return Ok(None);};
    let t=deduce(&cages,target)?;
    if !t.solved||tier(&t)!=target||t.solution!=solution{return Ok(None);}
    if let Some(low)=previous(target){if deduce(&cages,low)?.solved{return Ok(None);}}
    let q=quality(&cages,&t);
    if q.bent_cages==0||q.cross_box_cages==0{return Ok(None);}
    let puzzle=CustomPuzzle{name:"killer-premium".into(),width:9,height:9,model:killer::model(&cages)?,givens:vec![0;81]};
    let exact=solver::count(&puzzle.model,&puzzle.givens,2)?;
    if exact.count!=1||exact.first.as_ref()!=Some(&solution){return Err("independent count mismatch".into());}
    let hints:Vec<_>=t.steps.iter().flat_map(|s|s.removed.iter().map(|&(i,v)|-((i*9+v as usize)as i32))).collect();
    let proof=match solver::sat::guided::finite_guided(&puzzle.model,&puzzle.givens,solution,&hints){
        Ok(p)=>p,Err(e) if e.contains("budget")||e.contains("exceeds proof bound")=>return Ok(None),Err(e)=>return Err(e)
    };
    puzzle.verify(&proof)?;
    Ok(Some(Premium{schema:"puzzlefoundry-killer-v1".into(),seed,canonical:canonical(&cages),puzzle,cages,proof,trace:t,quality:q}))
}
pub fn verify(p:&Premium)->Result<(),String>{
    if p.schema!="puzzlefoundry-killer-v1"||p.puzzle.name!="killer-premium"||p.puzzle.width!=9||p.puzzle.height!=9||killer::recognize(&p.puzzle.model,&p.puzzle.givens).as_ref()!=Some(&p.cages){return Err("invalid cage-only record".into());}
    p.puzzle.verify(&p.proof)?;
    let t=deduce(&p.cages,p.quality.tier)?;
    if !t.solved||t.solution!=p.proof.solution||t!=p.trace||quality(&p.cages,&t)!=p.quality||canonical(&p.cages)!=p.canonical||p.quality.bent_cages==0||p.quality.cross_box_cages==0{return Err("Killer quality or trace mismatch".into());}
    if let Some(low)=previous(p.quality.tier){if deduce(&p.cages,low)?.solved{return Err("lower tier solves puzzle".into());}}
    let exact=solver::count(&p.puzzle.model,&p.puzzle.givens,2)?;
    if exact.count!=1||exact.first.as_ref()!=Some(&p.proof.solution){return Err("Killer independent count mismatch".into());}
    Ok(())
}
#[derive(Debug,Serialize)]
pub struct Report{pub tier:Tier,pub attempted:usize,pub rejected:usize,pub duplicates:usize,pub accepted:usize}
pub fn batch(tier:Tier,seed:u64,count:usize,budget:usize)->Result<(Vec<Premium>,Report),String>{
    if !(1..=1000).contains(&count)||!(count..=100_000).contains(&budget){return Err("invalid count/budget".into());}
    let mut r=Report{tier,attempted:0,rejected:0,duplicates:0,accepted:0};let mut out=vec![];let mut seen=HashSet::new();
    for i in 0..budget{
        r.attempted+=1;let s=seed.wrapping_add(i as u64);
        let Some(p)=candidate(s,tier)? else{r.rejected+=1;continue;};
        if !seen.insert(p.canonical.clone()){r.duplicates+=1;continue;}
        verify(&p)?;out.push(p);r.accepted+=1;if out.len()==count{return Ok((out,r));}
    }
    Err(format!("only {} of {} accepted for {} after {} candidates",out.len(),count,tier.name(),budget))
}
pub fn guide(p:&Premium)->Result<String,String>{
    use std::fmt::Write as _;
    verify(p)?;
    let mut out=String::from("# Killer Sudoku deduction guide\n\nEvery row, column and box totals 45. Cages have distinct digits.\n");
    let coord=|i:usize|format!("R{}C{}",i/9+1,i%9+1);
    for(i,s)in p.trace.steps.iter().enumerate(){
        let _=writeln!(out,"\n{}. **{}** — {}.",i+1,s.method,s.cells.iter().map(|&i|coord(i)).collect::<Vec<_>>().join(", "));
        if let Some(t)=s.target{let _=writeln!(out,"   Sum: {t}.");}
        let _=writeln!(out,"   Remove {}.",s.removed.iter().map(|&(i,v)|format!("{} != {}",coord(i),v)).collect::<Vec<_>>().join(", "));
    }
    out.push_str("\n## Solution\n\n");for row in p.proof.solution.chunks(9){let _=writeln!(out,"    {}",row.iter().map(u8::to_string).collect::<Vec<_>>().join(" "));}
    Ok(out)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn partition_and_derived_arithmetic(){
        let mut rng=Rng::new(7);let mut s=vec![0;81];assert!(sample_grid(&mut s,&mut rng));
        let c=partition(&s,&mut rng,6).unwrap();assert!(killer::model(&c).unwrap().accepts(&s));
        for x in killer::derived(&c){assert_eq!(x.cells.iter().map(|&i|s[i]as u32).sum::<u32>(),x.target);}
        let mut bad=c.clone();let duplicate=bad[0].cells[0];bad[0].cells.push(duplicate);assert!(killer::model(&bad).is_err());
        let mut rot=c.clone();for c in &mut rot{for i in &mut c.cells{*i=80-*i;}c.cells.sort_unstable();}rot.sort_by_key(|c|c.cells[0]);assert_eq!(canonical(&c),canonical(&rot));
    }
}
