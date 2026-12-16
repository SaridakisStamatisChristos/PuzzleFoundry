//! Binary picture-grid rules and two exact solution counters.
use crate::Search;
use serde::{Deserialize,Serialize};
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Picture{pub rows:Vec<Vec<u8>>,pub cols:Vec<Vec<u8>>}
pub fn runs(bits:impl IntoIterator<Item=u8>)->Vec<u8>{
    let mut out=vec![];let mut n=0;
    for b in bits{if b==1{n+=1;}else if n>0{out.push(n);n=0;}}
    if n>0{out.push(n);}out
}
impl Picture{
    pub fn validate(&self)->Result<(),String>{
        let h=self.rows.len();let w=self.cols.len();
        if !(1..=12).contains(&h)||!(1..=12).contains(&w){return Err("picture dimensions must be 1..12".into());}
        for (clues,n) in [(&self.rows,w),(&self.cols,h)]{
            for c in clues{if c.contains(&0)||c.iter().map(|&x|x as usize).sum::<usize>()+c.len().saturating_sub(1)>n{return Err("invalid run lengths".into());}}
        }Ok(())
    }
    pub fn from_cells(h:usize,w:usize,cells:&[u8])->Result<Self,String>{
        if !(1..=12).contains(&h)||!(1..=12).contains(&w)||cells.len()!=h*w||cells.iter().any(|&v|v>1){return Err("invalid binary picture".into());}
        Ok(Self{rows:cells.chunks(w).map(|r|runs(r.iter().copied())).collect(),cols:(0..w).map(|c|runs((0..h).map(|r|cells[r*w+c]))).collect()})
    }
}
pub fn patterns(n:usize,clue:&[u8])->Vec<u16>{
    if n>12{return vec![];}
    (0..(1u16<<n)).filter(|&b|runs((0..n).map(|i|((b>>i)&1)as u8))==clue).collect()
}
/// For a line, filter by cell possibilities and return union of supported values.
fn line(n:usize,clue:&[u8],d:&[u8])->Option<Vec<u8>>{
    let mut result=vec![0;n];
    for p in patterns(n,clue){
        if (0..n).all(|i|d[i]&(1<<((p>>i)&1))!=0){
            for i in 0..n{result[i]|=1<<((p>>i)&1);}
        }
    }
    if result.contains(&0){None}else{Some(result)}
}
/// Domains are 1=empty, 2=filled, 3=unknown. Trace is line-induced assignments.
pub fn deduct(p:&Picture,d:&mut[u8],mut record:impl FnMut(usize,u8))->bool{
    let h=p.rows.len();let w=p.cols.len();
    loop{
        let mut changed=false;
        for (vertical,clues,n) in [(false,&p.rows,w),(true,&p.cols,h)]{
            for (j,clue) in clues.iter().enumerate(){
                let ids:Vec<_>=(0..n).map(|i|if vertical{i*w+j}else{j*w+i}).collect();
                let vals:Vec<_>=ids.iter().map(|&i|d[i]).collect();
                let Some(next)=line(n,clue,&vals)else{return false;};
                for (&i,&v) in ids.iter().zip(&next){if d[i]!=v{d[i]=v;changed=true;record(i,v-1);}}
            }
        }
        if !changed{return true;}
    }
}
pub fn count(p:&Picture,limit:u32)->Result<Search,String>{
    p.validate()?;if limit==0{return Err("zero limit".into());}
    let mut out=Search::empty();dfs(p,vec![3;p.rows.len()*p.cols.len()],limit,&mut out);Ok(out)
}
fn dfs(p:&Picture,mut d:Vec<u8>,limit:u32,out:&mut Search){
    if out.count>=limit{return;}out.nodes+=1;
    if !deduct(p,&mut d,|_,_|{}){return;}
    if let Some(i)=d.iter().position(|&x|x==3){
        for v in [1,2]{let mut next=d.clone();next[i]=v;dfs(p,next,limit,out);}
    }else{out.count+=1;if out.first.is_none(){out.first=Some(d.iter().map(|&v|v-1).collect());}}
}
/// Independent checker: enumerate row bit patterns and prune by column prefixes.
/// Column validation uses explicit run-state automata, not line-domain propagation.
pub fn independent(p:&Picture,limit:u32)->Result<Search,String>{
    p.validate()?;if limit==0{return Err("zero limit".into());}
    let rp:Vec<_>=p.rows.iter().map(|c|patterns(p.cols.len(),c)).collect();
    let mut out=Search::empty();let mut cells=Vec::new();
    visit(p,&rp,&mut cells,limit,&mut out);
    Ok(out)
}
fn prefix_ok(clue:&[u8],prefix:impl Iterator<Item=u8>,remaining:usize)->bool{
    let mut k=0usize;let mut run=0usize;
    for b in prefix{
        if b==1{if k==clue.len(){return false;}run+=1;if run>clue[k]as usize{return false;}}
        else if run>0{if run!=clue[k]as usize{return false;}k+=1;run=0;}
    }
    let need=if run>0{
        clue[k]as usize-run+clue[k+1..].iter().map(|&x|x as usize+1).sum::<usize>()
    }else{clue[k..].iter().map(|&x|x as usize).sum::<usize>()+clue.len().saturating_sub(k+1)};
    need<=remaining
}
fn visit(p:&Picture,rp:&[Vec<u16>],cells:&mut Vec<u8>,limit:u32,out:&mut Search){
    if out.count>=limit{return;}out.nodes+=1;
    let w=p.cols.len();let r=cells.len()/w;
    if r==rp.len(){
        out.count+=1;if out.first.is_none(){out.first=Some(cells.clone());}return;
    }
    for &mask in &rp[r]{
        if out.count>=limit{break;}
        cells.extend((0..w).map(|i|((mask>>i)&1)as u8));
        if (0..w).all(|c|prefix_ok(&p.cols[c],(0..=r).map(|j|cells[j*w+c]),rp.len()-r-1)){visit(p,rp,cells,limit,out);}
        cells.truncate(r*w);
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn exhaustive_3x3(){
        for mask in 0..512{
            let cells:Vec<_>=(0..9).map(|i|((mask>>i)&1)as u8).collect();
            let p=Picture::from_cells(3,3,&cells).unwrap();
            let a=count(&p,2).unwrap();let b=independent(&p,2).unwrap();
            assert_eq!(a.count,b.count);if a.count==1{assert_eq!(a.first,b.first);}
        }
    }
}
