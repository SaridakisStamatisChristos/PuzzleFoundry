//! Rule-defined puzzle interchange. Independent verification uses a blocked CNF
//! proof, not another call to the finite-domain enumerator.
use rules::{Model,Rule};
use serde::{Serialize,Deserialize};
use solver::sat::{self,UniqueProof};
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct CustomPuzzle{pub name:String,pub width:usize,pub height:usize,pub model:Model,pub givens:Vec<u8>}
impl CustomPuzzle{
    pub fn validate(&self)->Result<(),String>{
        self.model.validate()?;
        if self.name.is_empty()||self.name.len()>80||!self.name.bytes().all(|c|c.is_ascii_alphanumeric()||matches!(c,b'-'|b'_'|b' ')){return Err("invalid genre name".into());}
        if self.width.checked_mul(self.height)!=Some(self.model.cells)||self.width==0||self.height==0||self.givens.len()!=self.model.cells||self.givens.iter().any(|&v|v>self.model.order){return Err("invalid dimensions or givens".into());}
        Ok(())
    }
    pub fn prove(&self)->Result<UniqueProof,String>{
        self.validate()?;
        // Obtain the initial witness using bounded SAT; prove uniqueness with a
        // fresh formula and blocked primary variables.
        let formula=sat::finite(&self.model,&self.givens)?;
        let sat::Outcome::Sat(a)=sat::cdcl::Session::new(&formula).solve()? else{return Err("no solution".into());};
        let solution:Vec<u8>=(0..self.model.cells).map(|i|(1..=self.model.order).find(|&v|a[i*self.model.order as usize+v as usize]==1).unwrap_or(0)).collect();
        let blocked=sat::finite_block(&self.model,&self.givens,&solution)?;
        sat::prove_blocked_cdcl(&blocked,solution)
    }
    pub fn verify(&self,p:&UniqueProof)->Result<(),String>{
        self.validate()?;
        sat::verify_unique(&sat::finite_block(&self.model,&self.givens,&p.solution)?,p)
    }
    /// Exact key for this rule representation; no claim of general isomorphism.
    pub fn key(&self)->Result<String,String>{
        self.validate()?;
        let mut rules=Vec::new();
        for r in &self.model.rules{
            let s=match r{
                Rule::AllDifferent(ids)=>{let mut ids=ids.clone();ids.sort_unstable();format!("A{ids:?}")},
                Rule::Sum{cells,target}=>{let mut ids=cells.clone();ids.sort_unstable();format!("S{target}:{ids:?}")},
                Rule::Less{left,right}=>format!("L{left}:{right}"),
                Rule::Connected{cells,edges,value}=>{
                    let mut ids=cells.clone();ids.sort_unstable();
                    let mut pairs:Vec<_>=edges.iter().map(|&[a,b]|[a.min(b),a.max(b)]).collect();pairs.sort_unstable();
                    format!("C{value}:{ids:?}:{pairs:?}")
                },
                Rule::Table{cells,tuples}=>{
                    let mut order:Vec<_>=(0..cells.len()).collect();order.sort_by_key(|&j|cells[j]);
                    let ids:Vec<_>=order.iter().map(|&j|cells[j]).collect();
                    let mut rows:Vec<Vec<u8>>=tuples.iter().map(|t|order.iter().map(|&j|t[j]).collect()).collect();
                    rows.sort();rows.dedup();format!("T{ids:?}:{rows:?}")
                },
            };rules.push(s);
        }
        rules.sort();rules.dedup();
        Ok(format!("{}:{}:{}:{:?}:{}",self.width,self.height,self.model.order,self.givens,rules.join(";")))
    }
}
/// Square block grids, e.g. block=2 gives a 4x4 digit grid.
pub fn block_model(block:usize,diagonal:bool)->Result<Model,String>{
    if !(2..=4).contains(&block){return Err("block must be 2..4".into());}
    let n=block*block;let mut rules=vec![];
    for i in 0..n{
        rules.push(Rule::AllDifferent((0..n).map(|j|i*n+j).collect()));
        rules.push(Rule::AllDifferent((0..n).map(|j|j*n+i).collect()));
        rules.push(Rule::AllDifferent((0..n).map(|j|((i/block)*block+j/block)*n+(i%block)*block+j%block).collect()));
    }
    if diagonal{
        rules.push(Rule::AllDifferent((0..n).map(|i|i*n+i).collect()));
        rules.push(Rule::AllDifferent((0..n).map(|i|i*n+n-1-i).collect()));
    }
    Ok(Model{order:n as u8,cells:n*n,rules})
}
/// Construct a row/column/region model with explicitly supplied region labels.
pub fn jigsaw_model(n:usize,regions:&[usize])->Result<Model,String>{
    if !(2..=16).contains(&n)||regions.len()!=n*n||regions.iter().any(|&v|v>=n){return Err("invalid region map".into());}
    let mut rules=Vec::new();
    for i in 0..n{
        rules.push(Rule::AllDifferent((0..n).map(|j|i*n+j).collect()));
        rules.push(Rule::AllDifferent((0..n).map(|j|j*n+i).collect()));
        let group:Vec<_>=(0..n*n).filter(|&j|regions[j]==i).collect();
        if group.len()!=n{return Err("region cardinality mismatch".into());}
        let mut visited=vec![group[0]];
        let mut k=0;
        while k<visited.len(){
            let p=visited[k];let (r,c)=(p/n,p%n);
            let near=[r.checked_sub(1).map(|x|x*n+c),if r+1<n{Some((r+1)*n+c)}else{None},c.checked_sub(1).map(|x|r*n+x),if c+1<n{Some(r*n+c+1)}else{None}];
            for q in near.into_iter().flatten(){if regions[q]==i&&!visited.contains(&q){visited.push(q);}}
            k+=1;
        }
        if visited.len()!=n{return Err("disconnected region".into());}
        rules.push(Rule::AllDifferent(group));
    }
    Ok(Model{order:n as u8,cells:n*n,rules})
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn custom_proof(){
        let model=rules::parse("domain 3 2\nsum 3 0 1\nless 0 1").unwrap();
        let p=CustomPuzzle{name:"example".into(),width:2,height:1,model,givens:vec![0;2]};
        let proof=p.prove().unwrap();p.verify(&proof).unwrap();
        assert_eq!(proof.solution,vec![1,2]);
        let mut forged=proof;forged.solution.reverse();assert!(p.verify(&forged).is_err());
    }
    #[test]fn jigsaw_preset_exact_count(){
        let map=[0,1,1,1,0,0,0,1,2,2,3,3,2,2,3,3];
        let model=jigsaw_model(4,&map).unwrap();
        assert_eq!(solver::count(&model,&[0;16],577).unwrap().count,144);
        let invalid_layout=[0,0,0,1,0,2,1,1,2,2,3,1,2,3,3,3];
        let model=jigsaw_model(4,&invalid_layout).unwrap();
        assert_eq!(solver::count(&model,&[0;16],577).unwrap().count,0);
    }
    #[test]fn jigsaw_validation(){
        let valid=[0,0,1,1,0,0,1,1,2,2,3,3,2,2,3,3];
        assert!(jigsaw_model(4,&valid).is_ok());
        let invalid=[0,1,0,1,1,0,1,0,2,3,2,3,3,2,3,2];
        assert!(jigsaw_model(4,&invalid).is_err());
    }
}
