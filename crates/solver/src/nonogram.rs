//! Scalable binary line deductions and independent proof replay.
//! Primary: DFA forward/backward reachability. Oracle: run-placement DAG.
//! A complete forced-cell trace proves uniqueness without enumerating solutions.
use crate::picture::{Picture,runs};
use serde::{Serialize,Deserialize};
pub const MAX_SIDE:usize=50;
const MAX_PROBES:usize=512;
const MAX_NESTED:usize=128;
pub const HARD_ROUNDS:usize=2;
pub fn validate(p:&Picture)->Result<(),String>{
    let(h,w)=(p.rows.len(),p.cols.len());
    if !(1..=MAX_SIDE).contains(&h)||!(1..=MAX_SIDE).contains(&w){return Err("nonogram dimensions must be 1..50".into());}
    for(lines,n)in [(&p.rows,w),(&p.cols,h)]{
        for c in lines{if c.contains(&0)||c.iter().map(|&v|v as usize).sum::<usize>()+c.len().saturating_sub(1)>n{return Err("invalid run lengths".into());}}
    }
    if p.rows.iter().flatten().map(|&v|v as usize).sum::<usize>()!=p.cols.iter().flatten().map(|&v|v as usize).sum::<usize>(){return Err("row/column totals differ".into());}
    Ok(())
}
pub fn from_cells(h:usize,w:usize,cells:&[u8])->Result<Picture,String>{
    if !(1..=MAX_SIDE).contains(&h)||!(1..=MAX_SIDE).contains(&w)||cells.len()!=h*w||cells.iter().any(|&v|v>1){return Err("invalid binary picture".into());}
    let p=Picture{rows:cells.chunks(w).map(|r|runs(r.iter().copied())).collect(),cols:(0..w).map(|c|runs((0..h).map(|r|cells[r*w+c]))).collect()};
    validate(&p)?;Ok(p)
}
// DFA states represent each run's progress, including a required separator
// after completed nonfinal runs. State count is sum(runs)+runs.len()+1.
pub(crate) fn automaton(clue:&[u8])->(Vec<[Option<usize>;2]>,Vec<usize>){
    let mut next=vec![[None,None]];let mut gap=0;
    for (j,&len) in clue.iter().enumerate(){
        next[gap][0]=Some(gap);
        let start=next.len();next[gap][1]=Some(start);
        for k in 0..len as usize{
            let i=next.len();
            next.push([None,if k+1<len as usize{Some(i+1)}else{None}]);
        }
        let end=next.len()-1;
        if j+1==clue.len(){
            let tail=next.len();next.push([Some(tail),None]);next[end][0]=Some(tail);
            return(next,vec![end,tail]);
        }
        gap=next.len();next.push([None,None]);next[end][0]=Some(gap);
    }
    next[0][0]=Some(0);(next,vec![0])
}
fn valid_line(clue:&[u8],d:&[u8])->bool{
    d.len()<=MAX_SIDE&&!d.is_empty()&&d.iter().all(|&x|(1..=3).contains(&x))&&!clue.contains(&0)&&clue.iter().map(|&x|x as usize).sum::<usize>()+clue.len().saturating_sub(1)<=d.len()
}
/// Exact supported values per position, O(n * number of DFA states).
pub fn line(clue:&[u8],d:&[u8])->Option<Vec<u8>>{
    if !valid_line(clue,d){return None;}
    let (a,ends)=automaton(clue);let n=d.len();let m=a.len();
    let mut f=vec![vec![false;m];n+1];let mut b=f.clone();f[0][0]=true;
    for i in 0..n{for s in 0..m{if f[i][s]{for v in 0..2{if d[i]&(1<<v)!=0{if let Some(t)=a[s][v]{f[i+1][t]=true;}}}}}}
    for s in ends{b[n][s]=true;}
    for i in (0..n).rev(){for s in 0..m{for v in 0..2{if d[i]&(1<<v)!=0{if let Some(t)=a[s][v]{b[i][s]|=b[i+1][t];}}}}}
    if !b[0][0]{return None;}
    let mut out=vec![0;n];
    for i in 0..n{for s in 0..m{if f[i][s]{for v in 0..2{if d[i]&(1<<v)!=0{if let Some(t)=a[s][v]{if b[i+1][t]{out[i]|=1<<v;}}}}}}}
    Some(out)
}
/// Independent run-placement DAG. Edges consume one empty cell or a whole
/// run and its required separator. Every accepted path spells a legal line.
pub fn oracle_line(clue:&[u8],d:&[u8])->Option<Vec<u8>>{
    if !valid_line(clue,d){return None;}
    let(n,k)=(d.len(),clue.len());let idx=|i:usize,j:usize|i*(k+1)+j;
    let mut f=vec![false;(n+1)*(k+1)];let mut b=f.clone();f[0]=true;b[idx(n,k)]=true;
    let jump=|i:usize,j:usize|->Option<(usize,usize)>{
        if j>=k{return None;}
        let end=i+clue[j]as usize;let after=end+usize::from(j+1<k);
        if after>n||d[i..end].iter().any(|&x|x&2==0)||after>end&&d[end]&1==0{return None;}
        Some((end,after))
    };
    for i in 0..n{for j in 0..=k{if f[idx(i,j)]{
        if d[i]&1!=0{f[idx(i+1,j)]=true;}
        if let Some((_,a))=jump(i,j){f[idx(a,j+1)]=true;}
    }}}
    for i in (0..n).rev(){for j in (0..=k).rev(){
        b[idx(i,j)]=d[i]&1!=0&&b[idx(i+1,j)]||jump(i,j).is_some_and(|(_,a)|b[idx(a,j+1)]);
    }}
    if !b[0]{return None;}
    let mut out=vec![0;n];let mut diff=vec![0i32;n+1];
    for i in 0..n{for j in 0..=k{if f[idx(i,j)]{
        if d[i]&1!=0&&b[idx(i+1,j)]{out[i]|=1;}
        if let Some((end,a))=jump(i,j){if b[idx(a,j+1)]{
            diff[i]+=1;diff[end]-=1;if a>end{out[end]|=1;}
        }}
    }}}
    let mut active=0;for i in 0..n{active+=diff[i];if active>0{out[i]|=2;}}
    Some(out)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Method{Line,Contradiction,Consensus,NestedContradiction}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Step{
    pub method:Method,pub wave:usize,pub vertical:bool,pub line:usize,
    pub pivot:Option<usize>,pub rejected:Option<u8>,pub assignments:Vec<(usize,u8)>,
    #[serde(default)]pub conditional_rounds:usize,
    #[serde(default)]pub nested_pivot:Option<usize>,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Trace{pub solved:bool,pub waves:usize,pub probes:usize,#[serde(default)]pub nested_probes:usize,pub steps:Vec<Step>,pub solution:Vec<u8>}
type Line=fn(&[u8],&[u8])->Option<Vec<u8>>;
fn ids(p:&Picture,vertical:bool,j:usize)->Vec<usize>{
    let w=p.cols.len();
    if vertical{(0..p.rows.len()).map(|r|r*w+j).collect()}else{(0..w).map(|c|j*w+c).collect()}
}
fn closure(p:&Picture,d:&mut[u8],solve:Line,mut log:Option<&mut Vec<Step>>,wave:&mut usize)->bool{
    loop{
        let mut changed=false;
        for vertical in [false,true]{
            let clues=if vertical{&p.cols}else{&p.rows};
            for(j,c)in clues.iter().enumerate(){
                let ix=ids(p,vertical,j);let local:Vec<_>=ix.iter().map(|&i|d[i]).collect();
                let Some(next)=solve(c,&local)else{return false;};
                let mut a=vec![];
                for (&i,&v) in ix.iter().zip(&next){if d[i]!=v{d[i]=v;changed=true;a.push((i,v));}}
                if !a.is_empty(){if let Some(ref mut steps)=log{steps.push(Step{method:Method::Line,wave:*wave+1,vertical,line:j,pivot:None,rejected:None,assignments:a,conditional_rounds:0,nested_pivot:None});}}
            }
        }
        if !changed{return true;}*wave+=1;
    }
}
// Independent line-support sweeps under an explicit hypothetical value.
// A round includes the attempted sweep that finds a contradiction. A capped
// branch is merely unresolved, never declared impossible.
fn branch(p:&Picture,d:&[u8],i:usize,v:u8,solve:Line,cap:usize)->(Option<Vec<u8>>,usize){
    let mut trial=d.to_vec();trial[i]=v;let mut rounds=0;
    loop{
        if rounds>=cap{return (Some(trial),rounds);}
        rounds+=1;let mut changed=false;
        for vertical in [false,true]{
            let clues=if vertical{&p.cols}else{&p.rows};
            for(j,c)in clues.iter().enumerate(){
                let ix=ids(p,vertical,j);let local:Vec<_>=ix.iter().map(|&i|trial[i]).collect();
                let Some(next)=solve(c,&local)else{return (None,rounds);};
                for (&i,&v) in ix.iter().zip(&next){if trial[i]!=v{trial[i]=v;changed=true;}}
            }
        }
        if !changed{return (Some(trial),rounds);}
    }
}
/// Level 0: exact line deductions; 1: contradictions within two sweeps;
/// 2: full conditional closure, common consequences, or bounded two-pivot
/// refutation. The explicit assumption tree is at most two levels deep.
pub fn deduce(p:&Picture,level:u8)->Result<Trace,String>{
    validate(p)?;if level>2{return Err("invalid deduction level".into());}
    let mut d=vec![3;p.rows.len()*p.cols.len()];let mut steps=vec![];let mut waves=0;let mut probes=0;let mut nested_probes=0;
    let cap=if level==1{HARD_ROUNDS}else{usize::MAX};
    loop{
        if !closure(p,&mut d,line,Some(&mut steps),&mut waves){return Err("contradictory nonogram".into());}
        if !d.contains(&3)||level==0||probes>=MAX_PROBES{break;}
        let mut progress=false;let mut consensus=None;
        let mut branches=vec![];
        for i in 0..d.len(){if d[i]!=3{continue;}
            if probes>=MAX_PROBES{break;}probes+=1;
            let (a,ar)=branch(p,&d,i,1,line,cap);let (b,br)=branch(p,&d,i,2,line,cap);
            match(a,b){
                (None,None)=>return Err("both branches contradict".into()),
                (None,Some(_))|(Some(_),None)=>{
                    let (empty,_)=branch(p,&d,i,1,line,cap);
                    let rejected=if empty.is_none(){1}else{2};
                    let value=3-rejected;d[i]=value;
                    steps.push(Step{method:Method::Contradiction,wave:waves+1,vertical:false,line:0,pivot:Some(i),rejected:Some(rejected),assignments:vec![(i,value)],conditional_rounds:if rejected==1{ar}else{br},nested_pivot:None});
                    waves+=1;progress=true;break;
                }
                (Some(a),Some(b)) if level==2=>{
                    if consensus.is_none(){
                        let common:Vec<_>=(0..d.len()).filter(|&j|d[j]==3&&a[j]==b[j]&&a[j]!=3).map(|j|(j,a[j])).collect();
                        if !common.is_empty(){consensus=Some((i,common));}
                    }
                    if d.len()<=225&&nested_probes<MAX_NESTED{
                        branches.push((a.iter().filter(|&&v|v==3).count(),i,1,a));
                        branches.push((b.iter().filter(|&&v|v==3).count(),i,2,b));
                    }
                }
                _=>{}
            }
        }
        if !progress{if let Some((i,a))=consensus{
            for &(j,v) in &a{d[j]=v;}
            steps.push(Step{method:Method::Consensus,wave:waves+1,vertical:false,line:0,pivot:Some(i),rejected:None,assignments:a,conditional_rounds:0,nested_pivot:None});
            waves+=1;progress=true;
        }}
        if !progress&&level==2{
            branches.sort_by_key(|x|(x.0,x.1,x.2));
            'outer:for (_,i,rejected,trial) in branches{
                for j in 0..trial.len(){if trial[j]!=3{continue;}
                    if nested_probes>=MAX_NESTED{break 'outer;}nested_probes+=1;
                    if branch(p,&trial,j,1,line,usize::MAX).0.is_none()&&branch(p,&trial,j,2,line,usize::MAX).0.is_none(){
                        let value=3-rejected;d[i]=value;
                        steps.push(Step{method:Method::NestedContradiction,wave:waves+1,vertical:false,line:0,pivot:Some(i),rejected:Some(rejected),assignments:vec![(i,value)],conditional_rounds:0,nested_pivot:Some(j)});
                        waves+=1;progress=true;break 'outer;
                    }
                }
            }
        }
        if !progress{break;}
    }
    let solved=!d.contains(&3);
    Ok(Trace{solved,waves,probes,nested_probes,steps,solution:if solved{d.iter().map(|&v|v-1).collect()}else{vec![]}})
}
/// Independent certificate checker. Each recorded assignment must be forced
/// by the current line or by conditional closures of the alternative oracle.
/// All deductions preserve every solution; a completed valid grid proves exactly one.
pub fn verify(p:&Picture,t:&Trace)->Result<(),String>{
    validate(p)?;
    let n=p.rows.len()*p.cols.len();
    if !t.solved||t.solution.len()!=n||t.steps.len()>n||t.probes>MAX_PROBES||t.nested_probes>MAX_NESTED||from_cells(p.rows.len(),p.cols.len(),&t.solution)?!=*p{return Err("invalid nonogram certificate".into());}
    let mut d=vec![3;n];let mut previous_wave=0;
    for s in &t.steps{
        if s.wave<previous_wave||s.wave>previous_wave+1||s.wave==0||s.assignments.is_empty(){return Err("invalid trace order".into());}previous_wave=s.wave;
        let expected=match s.method{
            Method::Line=>{
                let clues=if s.vertical{&p.cols}else{&p.rows};
                if s.pivot.is_some()||s.rejected.is_some()||s.nested_pivot.is_some()||s.conditional_rounds!=0||s.line>=clues.len(){return Err("invalid line step".into());}
                let ix=ids(p,s.vertical,s.line);let local:Vec<_>=ix.iter().map(|&i|d[i]).collect();
                let next=oracle_line(&clues[s.line],&local).ok_or("contradictory line step")?;
                ix.into_iter().zip(next).filter(|&(i,v)|d[i]!=v).collect::<Vec<_>>()
            }
            Method::Contradiction|Method::Consensus|Method::NestedContradiction=>{
                let i=s.pivot.filter(|&i|i<n&&d[i]==3).ok_or("invalid pivot")?;
                let(a,ar)=branch(p,&d,i,1,oracle_line,usize::MAX);
                let(b,br)=branch(p,&d,i,2,oracle_line,usize::MAX);
                match(s.method,a,b,s.rejected,s.nested_pivot){
                    (Method::Contradiction,None,Some(_),Some(1),None) if ar==s.conditional_rounds=>vec![(i,2)],
                    (Method::Contradiction,Some(_),None,Some(2),None) if br==s.conditional_rounds=>vec![(i,1)],
                    (Method::Consensus,Some(a),Some(b),None,None) if s.conditional_rounds==0=>(0..n).filter(|&j|d[j]==3&&a[j]==b[j]&&a[j]!=3).map(|j|(j,a[j])).collect(),
                    (Method::NestedContradiction,Some(a),Some(b),Some(v),Some(j)) if (v==1||v==2)&&j<n&&s.conditional_rounds==0=>{
                        let trial=if v==1{a}else{b};
                        if trial[j]!=3||branch(p,&trial,j,1,oracle_line,usize::MAX).0.is_some()||branch(p,&trial,j,2,oracle_line,usize::MAX).0.is_some(){return Err("invalid nested refutation".into());}
                        vec![(i,3-v)]
                    }
                    _=>return Err("unjustified conditional deduction".into()),
                }
            }
        };
        if s.assignments!=expected{return Err("deduction evidence mismatch".into());}
        for &(i,v) in &expected{if d[i]!=3||!(1..=2).contains(&v){return Err("invalid forced cell".into());}d[i]=v;}
    }
    if d.contains(&3)||previous_wave!=t.waves||d.iter().zip(&t.solution).any(|(&d,&v)|d!=v+1){return Err("incomplete nonogram proof".into());}
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn exhaustive_line_oracle(){
        for n in 1..=6{
            let mut clues=std::collections::BTreeSet::new();
            for mask in 0..1usize<<n{clues.insert(runs((0..n).map(|i|((mask>>i)&1)as u8)));}
            for c in clues{for mut code in 0..3usize.pow(n as u32){
                let d:Vec<_>=(0..n).map(|_|{let x=(code%3+1)as u8;code/=3;x}).collect();
                let mut expected=vec![0;n];
                for mask in 0..1usize<<n{if runs((0..n).map(|i|((mask>>i)&1)as u8))==c&&(0..n).all(|i|d[i]&(1<<((mask>>i)&1))!=0){for i in 0..n{expected[i]|=1<<((mask>>i)&1);}}}
                let expected=(!expected.contains(&0)).then_some(expected);
                assert_eq!(line(&c,&d),expected);assert_eq!(oracle_line(&c,&d),expected);
            }}
        }
    }
    #[test]fn large_and_tamper(){
        let n=50;let cells:Vec<_>=(0..n*n).map(|i|u8::from(i/n%2==0)).collect();
        let p=from_cells(n,n,&cells).unwrap();let mut t=deduce(&p,0).unwrap();
        assert_eq!(t.solution,cells);verify(&p,&t).unwrap();
        t.steps[0].assignments[0].1=3-t.steps[0].assignments[0].1;assert!(verify(&p,&t).is_err());
    }
    #[test]fn ambiguous_cannot_certify(){
        let p=from_cells(2,2,&[1,0,0,1]).unwrap();let t=deduce(&p,2).unwrap();
        assert!(!t.solved);assert!(verify(&p,&t).is_err());
    }
}
