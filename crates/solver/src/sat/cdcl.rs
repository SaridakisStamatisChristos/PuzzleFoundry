//! Append-only incremental CDCL with first-UIP learning, nonchronological
//! backtracking and independently replayable RUP proofs. Full-clause scanning
//! is intentional for the reference implementation; watched literals are future work.
use super::{Cnf,Clause,Outcome,RupProof,MAX_PROOF,MAX_DEPTH,literal,tick};
use std::collections::BTreeSet;

pub struct Session {
    base:Cnf,
    db:Cnf,
    learned:Vec<Clause>,
}
impl Session {
    pub fn new(base:&Cnf)->Self{Self{base:base.clone(),db:base.clone(),learned:vec![]}}
    pub fn learned_count(&self)->usize{self.learned.len()}
    pub fn formula(&self)->&Cnf{&self.base}
    /// Add a permanent clause. Learned clauses remain consequences of the
    /// strengthened formula. Removing clauses and temporary assumptions are
    /// deliberately not supported by this interface.
    pub fn add_clause(&mut self,c:Clause)->Result<(),String>{
        let mut next=self.base.clone();next.add(c.clone())?;
        self.db.add(c)?;self.base=next;Ok(())
    }
    fn learn(&mut self,c:Clause)->Result<(),String>{
        if self.learned.len()>=MAX_PROOF||c.len()>MAX_DEPTH{return Err("CDCL proof budget exhausted; no verdict".into());}
        self.db.add(c.clone())?;self.learned.push(c);Ok(())
    }
    pub fn solve(&mut self)->Result<Outcome,String>{
        let mut s=State::new(self.db.vars);
        let mut work=0;
        loop {
            if let Some(conflict)=s.propagate(&self.db,&mut work)?{
                if s.level==0{
                    if self.learned.last().map_or(true,|c|!c.is_empty()){self.learn(vec![])?;}
                    let proof=RupProof{clauses:self.learned.clone()};
                    super::verify(&self.base,&proof)?;
                    return Ok(Outcome::Unsat(proof));
                }
                let (learned,back)=s.analyze(&self.db,conflict,&mut work)?;
                self.learn(learned)?;
                s.backtrack(back);
                continue;
            }
            let Some(l)=s.choose(&self.db,&mut work)? else{
                for v in s.values.iter_mut().skip(1){if *v==0{*v=-1;}}
                if !self.base.clauses.iter().all(|c|c.iter().any(|&l|literal(&s.values,l)==1)){return Err("invalid CDCL model".into());}
                return Ok(Outcome::Sat(s.values));
            };
            if s.level>=MAX_DEPTH{return Err("CDCL decision budget exhausted; no verdict".into());}
            s.level+=1;s.assign(l,None)?;
        }
    }
}
struct State{
    values:Vec<i8>,levels:Vec<usize>,reason:Vec<Option<usize>>,trail:Vec<i32>,level:usize,
}
fn var(l:i32)->usize{l.unsigned_abs()as usize}
impl State{
    fn new(n:usize)->Self{Self{values:vec![0;n+1],levels:vec![0;n+1],reason:vec![None;n+1],trail:vec![],level:0}}
    fn assign(&mut self,l:i32,reason:Option<usize>)->Result<(),String>{
        let i=var(l);let v=if l>0{1}else{-1};
        if self.values[i]!=0{return Err("CDCL double assignment".into());}
        self.values[i]=v;self.levels[i]=self.level;self.reason[i]=reason;self.trail.push(l);Ok(())
    }
    fn propagate(&mut self,db:&Cnf,work:&mut u64)->Result<Option<usize>,String>{
        loop{
            let mut changed=false;
            for (id,c) in db.clauses.iter().enumerate(){
                tick(work,c.len())?;
                if c.iter().any(|&l|literal(&self.values,l)>0){continue;}
                let mut unknown=None;let mut multiple=false;
                for &l in c{
                    if literal(&self.values,l)==0{
                        if unknown.is_some_and(|u|u!=l){multiple=true;break;}
                        unknown=Some(l);
                    }
                }
                if multiple{continue;}
                if let Some(l)=unknown{self.assign(l,Some(id))?;changed=true;}
                else{return Ok(Some(id));}
            }
            if !changed{return Ok(None);}
        }
    }
    fn choose(&self,db:&Cnf,work:&mut u64)->Result<Option<i32>,String>{
        let mut best=None;
        for c in &db.clauses{
            tick(work,c.len())?;
            if c.iter().any(|&l|literal(&self.values,l)>0){continue;}
            let n=c.iter().filter(|&&l|literal(&self.values,l)==0).count();
            let l=c.iter().copied().find(|&l|literal(&self.values,l)==0).ok_or("missed conflict")?;
            if best.map_or(true,|(k,_)|n<k){best=Some((n,l));}
        }
        Ok(best.map(|(_,l)|l))
    }
    fn analyze(&self,db:&Cnf,conflict:usize,work:&mut u64)->Result<(Clause,usize),String>{
        let mut c:BTreeSet<i32>=db.clauses[conflict].iter().copied().collect();
        loop{
            tick(work,c.len())?;
            let at_level=c.iter().filter(|&&l|self.levels[var(l)]==self.level).count();
            if at_level==1{break;}
            if at_level==0{return Err("CDCL conflict has no current-level literal".into());}
            let pivot=self.trail.iter().rev().copied().find(|&l|self.levels[var(l)]==self.level&&c.contains(&-l)).ok_or("missing UIP pivot")?;
            let reason=self.reason[var(pivot)].ok_or("decision encountered before UIP")?;
            let rc=&db.clauses[reason];tick(work,rc.len())?;
            if !rc.contains(&pivot){return Err("invalid reason".into());}
            c.remove(&-pivot);
            for &l in rc{if l!=pivot{c.insert(l);}}
            if c.iter().any(|&l|literal(&self.values,l)!=-1){return Err("nonconflicting learned clause".into());}
        }
        let uip=*c.iter().find(|&&l|self.levels[var(l)]==self.level).ok_or("missing UIP")?;
        c.remove(&uip);
        let back=c.iter().map(|&l|self.levels[var(l)]).max().unwrap_or(0);
        if back>=self.level{return Err("invalid backjump".into());}
        let mut out=vec![uip];out.extend(c);Ok((out,back))
    }
    fn backtrack(&mut self,level:usize){
        while let Some(&l)=self.trail.last(){
            let i=var(l);if self.levels[i]<=level{break;}
            self.trail.pop();self.values[i]=0;self.levels[i]=0;self.reason[i]=None;
        }
        self.level=level;
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn brute(f:&Cnf)->bool{
        (0..(1usize<<f.vars)).any(|a|f.clauses.iter().all(|c|c.iter().any(|&l|(((a>>(var(l)-1))&1)==1)==(l>0))))
    }
    fn check(f:&Cnf){
        let mut s=Session::new(f);
        match s.solve().unwrap(){
            Outcome::Sat(a)=>{assert!(brute(f));assert!(f.clauses.iter().all(|c|c.iter().any(|&l|literal(&a,l)==1)));},
            Outcome::Unsat(p)=>{assert!(!brute(f));super::super::verify(f,&p).unwrap();}
        }
    }
    #[test]fn exhaustive_three_variable_full_clauses(){
        for subset in 0..256{
            let mut f=Cnf::new(3).unwrap();
            for a in 0..8{if subset&(1<<a)!=0{
                f.add((0..3).map(|i|if a&(1<<i)==0{i+1}else{-(i+1)}).collect()).unwrap();
            }}
            check(&f);
        }
    }
    #[test]fn incremental_strengthening(){
        let mut f=Cnf::new(3).unwrap();
        f.add(vec![1,2]).unwrap();f.add(vec![-1,3]).unwrap();f.add(vec![-2,3]).unwrap();
        let mut s=Session::new(&f);assert!(matches!(s.solve().unwrap(),Outcome::Sat(_)));
        s.add_clause(vec![-3]).unwrap();
        let Outcome::Unsat(p)=s.solve().unwrap()else{panic!("expected UNSAT")};
        super::super::verify(s.formula(),&p).unwrap();
        s.add_clause(vec![1]).unwrap();
        assert!(matches!(s.solve().unwrap(),Outcome::Unsat(_)));
    }
    #[test]fn repeated_incremental_differential(){
        let mut x=7u64;
        for _ in 0..80{
            let mut s=Session::new(&Cnf::new(4).unwrap());
            for _ in 0..16{
                let mut c=vec![];
                for v in 1..=4i32{
                    x=x.wrapping_mul(6364136223846793005).wrapping_add(1);
                    match (x>>32)%3{0=>c.push(v),1=>c.push(-v),_=>{}}
                }
                s.add_clause(c).unwrap();
                assert_eq!(matches!(s.solve().unwrap(),Outcome::Sat(_)),brute(s.formula()));
            }
        }
    }
}
