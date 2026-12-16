//! Small edge-selection puzzle models. Edge variables have value 1 (absent)
//! or 2 (present); degree constraints plus connectivity define the topology.
use crate::{Model,Rule};
#[derive(Clone,Debug)]
pub struct Layout{pub width:usize,pub height:usize,pub edges:Vec<[usize;2]>,pub start:Option<usize>,pub end:Option<usize>}
pub fn layout(name:&str)->Option<Layout>{
    let (w,h,start,end):(usize,usize,Option<usize>,Option<usize>)=match name{
        "loop-3"=>(3,3,None,None),
        "knight-path"=>(4,3,Some(0),Some(11)),
        "king-path"=>(3,3,Some(0),Some(8)),
        _=>return None,
    };
    let mut edges=vec![];
    for a in 0..w*h{for b in a+1..w*h{
        let dx=(a%w).abs_diff(b%w);let dy=(a/w).abs_diff(b/w);
        let allowed=match name{
            "loop-3"=>dx+dy==1,
            "knight-path"=>dx.min(dy)==1&&dx.max(dy)==2,
            _=>dx.max(dy)==1,
        };
        if allowed{edges.push([a,b]);}
    }}
    Some(Layout{width:w,height:h,edges,start,end})
}
pub fn model(name:&str)->Option<Model>{
    let l=layout(name)?;let n=l.edges.len();let mut rules=vec![];
    for v in 0..l.width*l.height{
        let cells:Vec<_>=(0..n).filter(|&i|l.edges[i].contains(&v)).collect();
        let mut tuples=vec![];
        for mask in 0..(1usize<<cells.len()){
            let degree=mask.count_ones();
            let valid=if l.start.is_none(){degree==0||degree==2}
                else if l.start==Some(v)||l.end==Some(v){degree==1}else{degree==2};
            if valid{tuples.push((0..cells.len()).map(|i|if mask&(1<<i)==0{1}else{2}).collect());}
        }
        rules.push(Rule::Table{cells,tuples});
    }
    let mut edges=vec![];
    for a in 0..n{for b in a+1..n{if l.edges[a].iter().any(|v|l.edges[b].contains(v)){edges.push([a,b]);}}}
    rules.push(Rule::Connected{cells:(0..n).collect(),edges,value:2});
    if l.start.is_none(){rules.push(Rule::Sum{cells:(0..n).collect(),target:n as u32+8});}
    Some(Model{order:2,cells:n,rules})
}
/// Return a layout only if the stored rule model exactly matches its definition.
pub fn recognized(name:&str,m:&Model)->Option<Layout>{
    let expected=model(name)?;
    if m.order==expected.order&&m.cells==expected.cells&&m.rules==expected.rules{layout(name)}else{None}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn known_paths(){
        for (name,path) in [("loop-3",vec![0,1,2,5,8,7,6,3,0]),("knight-path",vec![0,6,8,1,7,9,2,4,10,3,5,11]),("king-path",vec![0,1,2,4,3,6,7,5,8])]{
            let l=layout(name).unwrap();let m=model(name).unwrap();m.validate().unwrap();
            let mut values=vec![1;m.cells];
            for w in path.windows(2){let i=l.edges.iter().position(|e|e.contains(&w[0])&&e.contains(&w[1])).unwrap();values[i]=2;}
            assert!(m.accepts(&values));values[0]=if values[0]==1{2}else{1};assert!(!m.accepts(&values));
        }
    }
}
