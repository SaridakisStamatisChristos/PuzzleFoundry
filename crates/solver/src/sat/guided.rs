//! Deduction-guided RUP construction. Hints are untrusted; each is proved
//! from the original satisfiable formula, then the combined proof is replayed
//! independently against the original solution-blocked CNF.
use super::{Cnf,Clause,UniqueProof,RupProof,Outcome,MAX_DEPTH,MAX_PROOF,propagate,set,literal,verify,cdcl,finite,finite_block};
use rules::Model;
fn append(db:&mut Cnf,steps:&mut Vec<Clause>,mut c:Clause)->Result<(),String>{
    c.sort_unstable();c.dedup();
    if c.iter().any(|l|c.binary_search(&(-*l)).is_ok()){return Err("tautological guided proof clause".into());}
    if steps.len()>=MAX_PROOF||c.len()>MAX_DEPTH{return Err("guided proof budget exhausted; no verdict".into());}
    db.add(c.clone())?;steps.push(c);Ok(())
}
pub fn finite_guided(model:&Model,givens:&[u8],solution:Vec<u8>,hints:&[i32])->Result<UniqueProof,String>{
    let blocked=finite_block(model,givens,&solution)?;
    let mut db=finite(model,givens)?;
    if hints.len()>model.cells*model.order as usize*2{return Err("too many proof hints".into());}
    let mut steps=vec![];
    let mut root=vec![0i8;db.variables()+1];let mut work=0;
    if !propagate(&db,&mut root,&mut work)?{return Err("original formula conflicts with witness".into());}
    for &l in hints{
        if l==0||l.unsigned_abs()as usize>model.cells*model.order as usize{return Err("invalid proof hint".into());}
        let current=literal(&root,l);
        if current==1{continue;}
        if current==-1{return Err("hint contradicts root closure".into());}
        let mut trial=root.clone();set(&mut trial,-l);
        if propagate(&db,&mut trial,&mut work)?{
            // A sound deduction may need a short refutation beyond unit propagation.
            let mut assumed=db.clone();assumed.add(vec![-l])?;
            let Outcome::Unsat(p)=cdcl::Session::new(&assumed).solve()? else{return Err("invalid deduction hint: opposite has a model".into());};
            // Lift each RUP clause C proved under assumption -l to C OR l.
            // Under the negation of the lifted clause the original assumption
            // holds, and all prior lifted clauses reduce to their originals.
            for mut c in p.clauses{
                if c.contains(&-l){continue;}
                c.push(l);append(&mut db,&mut steps,c)?;
            }
        }else{append(&mut db,&mut steps,vec![l])?;}
        if !set(&mut root,l)||!propagate(&db,&mut root,&mut work)?{return Err("derived hint conflicts with witness".into());}
    }
    let mut enriched=blocked.clone();
    for c in &steps{enriched.add(c.clone())?;}
    let Outcome::Unsat(tail)=cdcl::Session::new(&enriched).solve()? else{return Err("a second solution exists".into());};
    steps.extend(tail.clauses);
    let rup=RupProof{clauses:steps};
    verify(&blocked,&rup)?;
    Ok(UniqueProof{format:"puzzlefoundry-rup-v1".into(),solution,rup})
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn rejects_unjustified_hint(){
        let m=rules::parse("domain 2 2\nall-different 0 1").unwrap();
        assert!(finite_guided(&m,&[0,0],vec![1,2],&[1]).is_err());
    }
    #[test]fn independent_replay(){
        let m=rules::parse("domain 3 2\nsum 3 0 1\nless 0 1").unwrap();
        let p=finite_guided(&m,&[0,0],vec![1,2],&[1,5]).unwrap();
        verify(&finite_block(&m,&[0,0],&p.solution).unwrap(),&p.rup).unwrap();
    }
    #[test]fn root_reduction_preserves_rup(){
        let mut f=Cnf::new(200).unwrap();
        for v in 3..=200{f.add(vec![v]).unwrap();}
        // The large guarded clauses would previously produce wide learned clauses.
        for a in [1,-1]{for b in [2,-2]{
            let mut c=vec![a,b];c.extend((3..=200).map(|v|-v));f.add(c).unwrap();
        }}
        let Outcome::Unsat(p)=cdcl::Session::new(&f).solve().unwrap()else{panic!("expected UNSAT")};
        verify(&f,&p).unwrap();assert!(p.clauses.iter().all(|c|c.len()<=2));
    }
}
