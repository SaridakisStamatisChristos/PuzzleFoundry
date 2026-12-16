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
#[derive(Clone,Debug)]
pub struct KakuroLayout{pub n:usize,pub white:Vec<usize>,pub runs:Vec<Vec<usize>>,pub clues:Vec<(usize,bool)>}
pub fn kakuro_layout(n:usize)->Option<KakuroLayout>{
    if n==4{return Some(KakuroLayout{n,white:KAKURO_WHITE.to_vec(),runs:KAKURO_RUNS.iter().map(|r|r.to_vec()).collect(),clues:KAKURO_CLUES.iter().enumerate().map(|(i,&c)|(c,i<3)).collect()});}
    if n!=7{return None;}
    let white=vec![8,9,15,16,17,23,24,25,31,32,33,39,40,41,47,48];
    let mut runs=vec![];let mut clues=vec![];
    for horizontal in [true,false]{
        for r in 1..n{
            let mut cells=vec![];
            for c in 1..=n{
                let i=if horizontal{r*n+c}else{c*n+r};
                if c<n&&white.contains(&i){cells.push(i);}
                else if !cells.is_empty(){
                    clues.push((cells[0]-if horizontal{1}else{n},horizontal));
                    runs.push(std::mem::take(&mut cells));
                }
            }
        }
    }
    Some(KakuroLayout{n,white,runs,clues})
}
pub fn kakuro_n(n:usize,targets:&[u32])->Result<Model,String>{
    let l=kakuro_layout(n).ok_or("unsupported Kakuro size")?;
    if targets.len()!=l.runs.len(){return Err("wrong number of Kakuro clues".into());}
    let mut rules=vec![];
    for (ids,&target) in l.runs.iter().zip(targets){
        let mut rows=vec![];tuples(ids.len(),target,&mut vec![],&mut rows);
        if rows.is_empty(){return Err("impossible Kakuro sum".into());}
        rules.push(Rule::Sum{cells:ids.clone(),target});
        rules.push(Rule::AllDifferent(ids.clone()));
        rules.push(Rule::Table{cells:ids.clone(),tuples:rows});
    }
    let m=Model{order:9,cells:n*n,rules};m.validate()?;Ok(m)
}
pub fn kakuro_givens_n(n:usize)->Option<Vec<u8>>{
    let l=kakuro_layout(n)?;
    Some((0..n*n).map(|i|if l.white.contains(&i){0}else{1}).collect())
}
pub fn recognize_kakuro_n(n:usize,m:&Model,g:&[u8])->Option<(KakuroLayout,Vec<u32>)>{
    let l=kakuro_layout(n)?;
    if g!=kakuro_givens_n(n)?{return None;}
    let mut targets=vec![];
    for i in 0..l.runs.len(){
        if let Rule::Sum{target,..}=m.rules.get(3*i)?{targets.push(*target);}else{return None;}
    }
    let expected=kakuro_n(n,&targets).ok()?;
    (m.order==expected.order&&m.cells==expected.cells&&m.rules==expected.rules).then_some((l,targets))
}
fn adjacent(a:usize,b:usize,n:usize)->bool{(a/n).abs_diff(b/n)+(a%n).abs_diff(b%n)==1}
pub fn star_battle(regions:&[usize])->Result<Model,String>{star_battle_n(5,regions)}
pub fn star_battle_n(n:usize,regions:&[usize])->Result<Model,String>{
    if !matches!(n,5|8)||regions.len()!=n*n||regions.iter().any(|&v|v>=n){return Err("invalid star regions".into());}
    let mut rules=vec![];
    for i in 0..n{
        let group:Vec<_>=(0..n*n).filter(|&j|regions[j]==i).collect();
        if group.is_empty(){return Err("empty region".into());}
        let mut seen=vec![group[0]];let mut k=0;
        while k<seen.len(){let a=seen[k];for &b in &group{if adjacent(a,b,n)&&!seen.contains(&b){seen.push(b);}}k+=1;}
        if seen.len()!=group.len(){return Err("disconnected star region".into());}
        for cells in [(0..n).map(|j|n*i+j).collect::<Vec<_>>(),(0..n).map(|j|n*j+i).collect::<Vec<_>>(),group]{
            rules.push(Rule::Sum{target:cells.len()as u32+1,cells});
        }
    }
    for a in 0..n*n{for b in a+1..n*n{
        if (a/n).abs_diff(b/n)<=1&&(a%n).abs_diff(b%n)<=1{
            rules.push(Rule::Table{cells:vec![a,b],tuples:vec![vec![1,1],vec![1,2],vec![2,1]]});
        }
    }}
    let m=Model{order:2,cells:n*n,rules};m.validate()?;Ok(m)
}
pub fn recognize_star(m:&Model,g:&[u8])->Option<Vec<usize>>{recognize_star_n(5,m,g)}
pub fn recognize_star_n(n:usize,m:&Model,g:&[u8])->Option<Vec<usize>>{
    if !matches!(n,5|8)||g.len()!=n*n||g.iter().any(|&v|v!=0){return None;}
    let mut regions=vec![usize::MAX;n*n];
    for i in 0..n{
        let Rule::Sum{cells,..}=m.rules.get(3*i+2)? else{return None;};
        for &c in cells{if c>=n*n||regions[c]!=usize::MAX{return None;}regions[c]=i;}
    }
    let expected=star_battle_n(n,&regions).ok()?;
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
