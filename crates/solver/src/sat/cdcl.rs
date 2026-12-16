//! Append-only incremental CDCL with first-UIP learning, nonchronological
//! backtracking and independently replayable RUP proofs. Two-watched-literal propagation;
//! branching still uses a full-clause reference heuristic.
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
        if self.learned.len()>=MAX_PROOF{return Err("CDCL proof count budget exhausted; no verdict".into());}
        if c.len()>MAX_DEPTH{return Err(format!("CDCL learned clause width {} exceeds proof bound {}; no verdict",c.len(),MAX_DEPTH));}
        self.db.add(c.clone())?;self.learned.push(c);Ok(())
    }
    pub fn solve(&mut self)->Result<Outcome,String>{
        let mut s=State::new(self.db.vars);
        let mut work=0;
        let mut watches=Watch::new(self.db.vars);
        for id in 0..self.db.clauses.len(){watches.attach(&self.db,id);}
        let mut conflict=watches.initial_units(&self.db,&mut s)?;
        loop {
            if let Some(conflict_id)=match conflict.take(){Some(id)=>Some(id),None=>watches.propagate(&self.db,&mut s,&mut work)?}{
                if s.level==0{
                    if self.learned.last().map_or(true,|c|!c.is_empty()){self.learn(vec![])?;}
                    let proof=RupProof{clauses:self.learned.clone()};
                    super::verify(&self.base,&proof)?;
                    return Ok(Outcome::Unsat(proof));
                }
                let (learned,back)=s.analyze(&self.db,conflict_id,&mut work)?;
                let asserting=learned[0];
                // Attach using the asserting literal and a highest-level other literal.
                let second=learned.iter().copied().skip(1).max_by_key(|&l|s.levels[var(l)]);
                self.learn(learned)?;
                let id=self.db.clauses.len()-1;
                s.backtrack(back);
                watches.attach_asserting(&self.db,id,asserting,second)?;
                watches.qhead=watches.qhead.min(s.trail.len());
                s.assign(asserting,Some(id))?;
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
/// Watches remain valid when assignments are undone. On backjump the learned
/// asserting literal is explicitly enqueued; its second watch is chosen at the
/// backjump level, not from arbitrary clause order.
struct Watch{
    lists:Vec<Vec<usize>>,positions:Vec<[usize;2]>,units:Vec<usize>,empty:Option<usize>,qhead:usize,
}
fn slot(l:i32)->usize{2*(var(l)-1)+usize::from(l<0)}
impl Watch{
    fn new(n:usize)->Self{Self{lists:vec![vec![];2*n],positions:vec![],units:vec![],empty:None,qhead:0}}
    fn attach(&mut self,db:&Cnf,id:usize){
        let c=&db.clauses[id];self.positions.push([0,if c.len()>1{1}else{0}]);
        match c.len(){
            0=>self.empty=Some(id),
            1=>self.units.push(id),
            _=>{self.lists[slot(c[0])].push(id);self.lists[slot(c[1])].push(id);}
        }
    }
    fn attach_asserting(&mut self,db:&Cnf,id:usize,asserting:i32,second:Option<i32>)->Result<(),String>{
        let c=&db.clauses[id];
        if c.len()<=1{self.attach(db,id);return Ok(());}
        let a=c.iter().position(|&l|l==asserting).ok_or("missing asserting literal")?;
        let b=c.iter().position(|&l|Some(l)==second).ok_or("missing second watch")?;
        if a==b{return Err("duplicate watch".into());}
        self.positions.push([a,b]);
        self.lists[slot(c[a])].push(id);self.lists[slot(c[b])].push(id);Ok(())
    }
    fn initial_units(&self,db:&Cnf,s:&mut State)->Result<Option<usize>,String>{
        if self.empty.is_some(){return Ok(self.empty);}
        for &id in &self.units{
            let l=db.clauses[id][0];
            match literal(&s.values,l){-1=>return Ok(Some(id)),0=>s.assign(l,Some(id))?,_=>{}}
        }Ok(None)
    }
    fn propagate(&mut self,db:&Cnf,s:&mut State,work:&mut u64)->Result<Option<usize>,String>{
        while self.qhead<s.trail.len(){
            let falsified=-s.trail[self.qhead];self.qhead+=1;
            let idx=slot(falsified);
            let pending=std::mem::take(&mut self.lists[idx]);
            let mut it=pending.into_iter();
            while let Some(id)=it.next(){
                let c=&db.clauses[id];tick(work,c.len())?;
                let [a,b]=self.positions[id];
                let (side,other)=if c[a]==falsified{(0,b)}else if c[b]==falsified{(1,a)}else{return Err("stale watch".into());};
                let l=c[other];
                if literal(&s.values,l)==1{self.lists[idx].push(id);continue;}
                let replacement=(0..c.len()).find(|&j|j!=a&&j!=b&&literal(&s.values,c[j])!=-1);
                if let Some(j)=replacement{
                    self.positions[id][side]=j;self.lists[slot(c[j])].push(id);continue;
                }
                self.lists[idx].push(id);
                match literal(&s.values,l){
                    -1=>{self.lists[idx].extend(it);return Ok(Some(id));}
                    0=>s.assign(l,Some(id))?,
                    _=>{}
                }
            }
        }
        Ok(None)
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
        // Falsified level-zero literals are redundant: root unit propagation
        // supplies their negations during independent RUP replay.
        c.retain(|&l|self.levels[var(l)]!=0);
        // Minimize propagated literals using their implication DAG. A literal
        // is removable only when its negation follows by unit propagation
        // from root assignments and the negations of the retained literals.
        // This preserves the RUP property (and the current-level UIP).
        let ordered:Vec<_>=self.trail.iter().rev().map(|&l|-l).filter(|l|c.contains(l)).collect();
        c.insert(uip);
        for l in ordered{
            if l==uip||self.reason[var(l)].is_none(){continue;}
            c.remove(&l);
            let mut memo=vec![0u8;self.values.len()];
            if !self.implied_by_clause(db,l,&c,&mut memo,work)?{c.insert(l);}
        }
        c.remove(&uip);
        let back=c.iter().map(|&l|self.levels[var(l)]).max().unwrap_or(0);
        if back>=self.level{return Err("invalid backjump".into());}
        let mut out=vec![uip];out.extend(c);Ok((out,back))
    }
    fn implied_by_clause(&self,db:&Cnf,start:i32,keep:&BTreeSet<i32>,memo:&mut[u8],work:&mut u64)->Result<bool,String>{
        // Iterative traversal avoids stack growth on large auxiliary chains.
        let mut stack=vec![(start,false)];
        while let Some((l,expanded))=stack.pop(){
            let v=var(l);tick(work,1)?;
            if self.levels[v]==0||keep.contains(&l){memo[v]=1;continue;}
            if memo[v]==1||memo[v]==2{continue;}
            let Some(reason)=self.reason[v]else{memo[v]=2;continue;};
            let rc=&db.clauses[reason];tick(work,rc.len())?;
            if expanded{
                memo[v]=if rc.iter().all(|&q|q==-l||memo[var(q)]==1){1}else{2};
            }else{
                stack.push((l,true));
                for &q in rc{if q!=-l&&memo[var(q)]==0{stack.push((q,false));}}
            }
        }
        Ok(memo[var(start)]==1)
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
    #[test]fn watched_random_formulas(){
        let mut x=912u64;
        for _ in 0..1200{
            let mut f=Cnf::new(6).unwrap();
            for _ in 0..24{
                let mut c=vec![];
                for _ in 0..3{
                    x=x.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let v=((x>>32)%6+1)as i32;
                    c.push(if x&1==0{v}else{-v});
                }
                f.add(c).unwrap();
            }
            check(&f);
        }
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
