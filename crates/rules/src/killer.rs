//! Conventional cage-only 9x9 Killer Sudoku. The model contains the
//! original Sudoku units and an exact, redundant table for each cage.
use crate::{Model,Rule};
use serde::{Serialize,Deserialize};
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Cage{pub cells:Vec<usize>,pub target:u32}
pub fn adjacent(a:usize,b:usize)->bool{(a/9).abs_diff(b/9)+(a%9).abs_diff(b%9)==1}
pub fn tuples(k:usize,target:u32)->Vec<Vec<u8>>{
    fn rec(k:usize,target:u32,used:u16,row:&mut Vec<u8>,out:&mut Vec<Vec<u8>>){
        if row.len()==k{if target==0{out.push(row.clone());}return;}
        for v in 1..=9u8{if used&(1<<v)==0&&v as u32<=target{
            row.push(v);rec(k,target-v as u32,used|(1<<v),row,out);row.pop();
        }}
    }
    let mut out=vec![];
    if (2..=4).contains(&k){rec(k,target,0,&mut vec![],&mut out);}
    out
}
pub fn model(cages:&[Cage])->Result<Model,String>{
    let mut m=crate::sudoku_model();let mut seen=[false;81];let mut prev=None;
    for c in cages{
        if !(2..=4).contains(&c.cells.len())||c.cells.iter().any(|&i|i>=81)||c.cells.windows(2).any(|p|p[0]>=p[1])||prev.is_some_and(|p|p>=c.cells[0]){return Err("invalid or unsorted cage".into());}
        prev=Some(c.cells[0]);
        for &i in &c.cells{if seen[i]{return Err("overlapping cages".into());}seen[i]=true;}
        let mut q=vec![c.cells[0]];let mut k=0;
        while k<q.len(){let a=q[k];for &b in &c.cells{if adjacent(a,b)&&!q.contains(&b){q.push(b);}}k+=1;}
        if q.len()!=c.cells.len(){return Err("disconnected cage".into());}
        let ts=tuples(c.cells.len(),c.target);
        if ts.is_empty(){return Err("impossible cage sum".into());}
        m.rules.push(Rule::AllDifferent(c.cells.clone()));
        m.rules.push(Rule::Sum{cells:c.cells.clone(),target:c.target});
        m.rules.push(Rule::Table{cells:c.cells.clone(),tuples:ts});
    }
    if seen.contains(&false)||cages.iter().map(|c|c.target).sum::<u32>()!=405{return Err("incomplete cage partition or incorrect total".into());}
    m.validate()?;Ok(m)
}
pub fn recognize(m:&Model,g:&[u8])->Option<Vec<Cage>>{
    if m.cells!=81||m.order!=9||g!=[0;81]||m.rules.len()<27||(m.rules.len()-27)%3!=0{return None;}
    let mut cages=vec![];
    for group in m.rules[27..].chunks_exact(3){
        if let Rule::Sum{cells,target}=&group[1]{cages.push(Cage{cells:cells.clone(),target:*target});}else{return None;}
    }
    let expected=model(&cages).ok()?;
    (expected.rules==m.rules).then_some(cages)
}
/// Derived sum identities. Each unit contains digits 1..9, total 45.
/// Innie: subtract complete cages from a unit. Outie: subtract the unit
/// from the union of intersecting cages. Outies need not be distinct.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Derived{pub unit:usize,pub cells:Vec<usize>,pub target:u32,pub innie:bool}
pub fn derived(cages:&[Cage])->Vec<Derived>{
    let mut out=vec![];
    for(unit,r)in crate::sudoku_model().rules.iter().enumerate(){
        let Rule::AllDifferent(ids)=r else{unreachable!()};
        let mut inside=vec![];let mut sum_inside=0;let mut outside=vec![];let mut sum_union=0;
        for c in cages{
            if c.cells.iter().all(|i|ids.contains(i)){inside.extend(&c.cells);sum_inside+=c.target;}
            if c.cells.iter().any(|i|ids.contains(i)){outside.extend(c.cells.iter().copied().filter(|i|!ids.contains(i)));sum_union+=c.target;}
        }
        let innies:Vec<_>=ids.iter().copied().filter(|i|!inside.contains(i)).collect();
        outside.sort_unstable();outside.dedup();
        for(innie,cells,target)in [(true,innies,45u32.checked_sub(sum_inside)),(false,outside,sum_union.checked_sub(45))]{
            if let Some(target)=target{if !cells.is_empty()&&cells.len()<=4&&target>=cells.len()as u32&&target<=9*cells.len()as u32{
                out.push(Derived{unit,cells,target,innie});
            }}
        }
    }out
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn tuple_exactness(){
        for n in 2..=4{for target in 1..=36{
            let t=tuples(n,target);
            assert!(t.iter().all(|r|r.len()==n&&r.iter().map(|&v|v as u32).sum::<u32>()==target&&r.iter().enumerate().all(|(i,v)|!r[..i].contains(v))));
            let expected=(0..9usize.pow(n as u32)).filter(|&x|{
                let mut x=x;let mut row=vec![];
                for _ in 0..n{row.push((x%9+1)as u8);x/=9;}
                row.iter().map(|&v|v as u32).sum::<u32>()==target&&row.iter().enumerate().all(|(i,v)|!row[..i].contains(v))
            }).count();
            assert_eq!(t.len(),expected);
        }}
    }
}
