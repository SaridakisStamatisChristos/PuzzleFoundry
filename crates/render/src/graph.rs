//! Shared graph diagram geometry. Only exactly recognized rules receive a
//! specialized drawing. Unknown links are omitted; the complete variable grid
//! and rule sheet remain the authoritative puzzle representation.
use genres::custom::CustomPuzzle;
use solver::sat::UniqueProof;
#[derive(Clone,Debug)]
pub struct Diagram{pub width:usize,pub height:usize,pub nodes:Vec<Node>,pub edges:Vec<Edge>}
#[derive(Clone,Debug)]
pub struct Node{pub x:usize,pub y:usize,pub label:String}
#[derive(Clone,Debug)]
pub struct Edge{pub a:usize,pub b:usize,pub present:bool}
pub fn diagram(p:&CustomPuzzle,proof:&UniqueProof,solution:bool)->Option<Diagram>{
    let layout=rules::graph::recognized(&p.name,&p.model)?;
    let v=if solution{&proof.solution}else{&p.givens};
    if v.len()!=layout.edges.len(){return None;}
    let nodes=(0..layout.width*layout.height).map(|i|Node{
        x:i%layout.width,y:i/layout.width,
        label:if layout.start==Some(i){format!("S{}",i+1)}else if layout.end==Some(i){format!("E{}",i+1)}else{(i+1).to_string()},
    }).collect();
    let edges=layout.edges.iter().zip(v).filter_map(|(&[a,b],&value)|{
        if value==2||(!solution&&value==1){Some(Edge{a,b,present:value==2})}else{None}
    }).collect();
    Some(Diagram{width:layout.width,height:layout.height,nodes,edges})
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn no_hidden_edges_in_puzzle_diagram(){
        let m=rules::graph::model("loop-3").unwrap();
        let mut givens=vec![0;m.cells];givens[0]=1;givens[1]=2;
        let p=CustomPuzzle{name:"loop-3".into(),width:6,height:2,model:m,givens};
        let proof=UniqueProof{format:"test".into(),solution:vec![2;12],rup:solver::sat::RupProof{clauses:vec![]}};
        let d=diagram(&p,&proof,false).unwrap();
        assert_eq!(d.edges.len(),2);assert!(!d.edges[0].present);assert!(d.edges[1].present);
        assert_eq!(diagram(&p,&proof,true).unwrap().edges.len(),12);
        let mut bad=p;bad.model.rules.pop();assert!(diagram(&bad,&proof,false).is_none());
    }
}
