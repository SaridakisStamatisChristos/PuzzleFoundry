//! Conventional small Kakuro and one-star-per-region Star Battle models.
use crate::{Model,Rule};
pub const KAKURO_WHITE:[usize;8]=[5,6,7,9,10,11,13,14];
pub const KAKURO_RUNS:[&[usize];6]=[&[5,6,7],&[9,10,11],&[13,14],&[5,9,13],&[6,10,14],&[7,11]];
pub const KAKURO_CLUES:[usize;6]=[4,8,12,1,2,3];
fn tuples(k:usize,target:u32,prefix:&mut Vec<u8>,out:&mut Vec<Vec<u8>>){
    if k==0{if target==0{out.push(prefix.clone());}return;}
    for v in 1..=9u8{if v as u32<=target&&!prefix.contains(&v){
        prefix.push(v);tuples(k-1,target-v as u32,prefix,out);prefix.pop();
    }}
}
pub fn kakuro(targets:[u32;6])->Result<Model,String>{
    let mut rules=vec![];
    for (ids,target) in KAKURO_RUNS.iter().zip(targets){
        let mut rows=vec![];tuples(ids.len(),target,&mut vec![],&mut rows);
        if rows.is_empty(){return Err("impossible Kakuro sum".into());}
        rules.push(Rule::Sum{cells:ids.to_vec(),target});
        rules.push(Rule::AllDifferent(ids.to_vec()));
        rules.push(Rule::Table{cells:ids.to_vec(),tuples:rows});
    }
    let m=Model{order:9,cells:16,rules};m.validate()?;Ok(m)
}
pub fn kakuro_givens()->Vec<u8>{(0..16).map(|i|if KAKURO_WHITE.contains(&i){0}else{1}).collect()}
pub fn recognize_kakuro(m:&Model,g:&[u8])->Option<[u32;6]>{
    if g!=kakuro_givens(){return None;}
    let mut targets=[0;6];
    for (i,t) in targets.iter_mut().enumerate(){if let Rule::Sum{target,..}=m.rules.get(3*i)?{*t=*target;}else{return None;}}
    let expected=kakuro(targets).ok()?;
    (m.order==expected.order&&m.cells==expected.cells&&m.rules==expected.rules).then_some(targets)
}
fn adjacent(a:usize,b:usize)->bool{(a/5).abs_diff(b/5)+(a%5).abs_diff(b%5)==1}
pub fn star_battle(regions:&[usize])->Result<Model,String>{
    if regions.len()!=25||regions.iter().any(|&v|v>=5){return Err("invalid star regions".into());}
    let mut rules=vec![];
    for i in 0..5{
        let group:Vec<_>=(0..25).filter(|&j|regions[j]==i).collect();
        if group.is_empty(){return Err("empty region".into());}
        let mut seen=vec![group[0]];let mut k=0;
        while k<seen.len(){let a=seen[k];for &b in &group{if adjacent(a,b)&&!seen.contains(&b){seen.push(b);}}k+=1;}
        if seen.len()!=group.len(){return Err("disconnected star region".into());}
        for cells in [(0..5).map(|j|5*i+j).collect::<Vec<_>>(),(0..5).map(|j|5*j+i).collect::<Vec<_>>(),group]{
            rules.push(Rule::Sum{target:cells.len()as u32+1,cells});
        }
    }
    for a in 0..25usize{for b in a+1..25usize{
        if (a/5).abs_diff(b/5)<=1&&(a%5).abs_diff(b%5)<=1{
            rules.push(Rule::Table{cells:vec![a,b],tuples:vec![vec![1,1],vec![1,2],vec![2,1]]});
        }
    }}
    let m=Model{order:2,cells:25,rules};m.validate()?;Ok(m)
}
pub fn recognize_star(m:&Model,g:&[u8])->Option<Vec<usize>>{
    if g!=[0;25]{return None;}
    let mut regions=vec![usize::MAX;25];
    for i in 0..5{
        let Rule::Sum{cells,..}=m.rules.get(3*i+2)? else{return None;};
        for &c in cells{if c>=25||regions[c]!=usize::MAX{return None;}regions[c]=i;}
    }
    let expected=star_battle(&regions).ok()?;
    (m.order==expected.order&&m.cells==expected.cells&&m.rules==expected.rules).then_some(regions)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn recognition_and_rule_mutation(){
        let m=kakuro([16,9,6,7,20,4]).unwrap();
        assert_eq!(recognize_kakuro(&m,&kakuro_givens()),Some([16,9,6,7,20,4]));
        let mut bad=m;bad.rules.pop();assert!(recognize_kakuro(&bad,&kakuro_givens()).is_none());
        let r=[0,0,1,1,1,1,1,1,1,1,4,4,4,4,2,4,3,4,4,4,4,4,4,4,4];
        let m=star_battle(&r).unwrap();assert_eq!(recognize_star(&m,&[0;25]),Some(r.to_vec()));
    }
}
