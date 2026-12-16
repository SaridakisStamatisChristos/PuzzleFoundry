//! Exact shared model constructors and recognition for the initial fleet/network
//! formats. Native views must preserve both primary and auxiliary givens.
use crate::{Model,Rule};
pub const ISLANDS:[(usize,usize);8]=[(0,0),(2,0),(4,0),(4,2),(4,4),(2,4),(0,4),(0,2)];
pub const LINKS:[[usize;2];10]=[[0,1],[1,2],[2,3],[3,4],[4,5],[5,6],[6,7],[7,0],[1,5],[3,7]];
pub fn ship_edges()->Vec<[usize;2]>{
    (0..16usize).flat_map(|a|(a+1..16usize).filter(move|&b|(a/4).abs_diff(b/4)+(a%4).abs_diff(b%4)==1).map(move|b|[a,b])).collect()
}
pub fn ships(clues:[u32;8])->Result<Model,String>{
    if clues.iter().any(|&v|v>4)||clues.iter().step_by(2).sum::<u32>()!=4||clues.iter().skip(1).step_by(2).sum::<u32>()!=4{return Err("invalid fleet clues".into());}
    let edges=ship_edges();let mut rules=vec![];
    for (j,&[a,b]) in edges.iter().enumerate(){rules.push(Rule::Table{cells:vec![a,b,16+j],tuples:vec![vec![1,1,1],vec![1,2,1],vec![2,1,1],vec![2,2,2]]});}
    rules.push(Rule::Sum{cells:(0..16).collect(),target:20});
    rules.push(Rule::Sum{cells:(16..16+edges.len()).collect(),target:edges.len()as u32+1});
    for a in 0..16usize{for b in a+1..16usize{
        if (a/4).abs_diff(b/4)==1&&(a%4).abs_diff(b%4)==1{
            rules.push(Rule::Table{cells:vec![a,b],tuples:vec![vec![1,1],vec![1,2],vec![2,1]]});
        }
    }}
    for i in 0..4{
        rules.push(Rule::Sum{cells:(0..4).map(|j|4*i+j).collect(),target:4+clues[2*i]});
        rules.push(Rule::Sum{cells:(0..4).map(|j|4*j+i).collect(),target:4+clues[2*i+1]});
    }
    let m=Model{order:2,cells:40,rules};m.validate()?;Ok(m)
}
pub fn bridges(clues:[u32;8])->Result<Model,String>{
    let mut rules=vec![];
    for i in 0..10{rules.push(Rule::Table{cells:vec![i,10+i],tuples:vec![vec![1,1],vec![2,2],vec![3,2]]});}
    for v in 0..8{
        let cells:Vec<_>=(0..10).filter(|&i|LINKS[i].contains(&v)).collect();
        if clues[v]==0||clues[v]>2*cells.len()as u32{return Err("invalid island degree".into());}
        rules.push(Rule::Sum{target:cells.len()as u32+clues[v],cells});
    }
    rules.push(Rule::Table{cells:vec![18,19],tuples:vec![vec![1,1],vec![1,2],vec![2,1]]});
    let mut edges=vec![];
    for a in 0..10{for b in a+1..10{if LINKS[a].iter().any(|v|LINKS[b].contains(v)){edges.push([10+a,10+b]);}}}
    rules.push(Rule::Connected{cells:(10..20).collect(),edges,value:2});
    let m=Model{order:3,cells:20,rules};m.validate()?;Ok(m)
}
pub fn recognize_ships(m:&Model)->Option<[u32;8]>{
    if m.order!=2||m.cells!=40{return None;}
    let mut clues=[0;8];let offset=m.rules.len().checked_sub(8)?;
    for(i,c)in clues.iter_mut().enumerate(){if let Rule::Sum{target,..}=m.rules.get(offset+i)?{*c=target.checked_sub(4)?;}else{return None;}}
    let expected=ships(clues).ok()?;(m.rules==expected.rules).then_some(clues)
}
pub fn recognize_bridges(m:&Model)->Option<[u32;8]>{
    if m.order!=3||m.cells!=20{return None;}
    let mut clues=[0;8];
    for(i,c)in clues.iter_mut().enumerate(){if let Rule::Sum{cells,target}=m.rules.get(10+i)?{*c=target.checked_sub(cells.len()as u32)?;}else{return None;}}
    let expected=bridges(clues).ok()?;(m.rules==expected.rules).then_some(clues)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn recognition(){
        let m=ships([2,1,1,2,0,0,1,1]).unwrap();assert_eq!(recognize_ships(&m),Some([2,1,1,2,0,0,1,1]));
        let m=bridges([2;8]).unwrap();assert_eq!(recognize_bridges(&m),Some([2;8]));
        let mut bad=m;bad.rules.pop();assert!(recognize_bridges(&bad).is_none());
    }
}
