//! Bounded CNF compilation and proof-producing DPLL with learned RUP clauses.
//! A proof is a sequence of reverse-unit-propagation additions ending in the empty clause.
//! The checker reconstructs the original formula and does not invoke search.
pub mod cdcl;
pub mod guided;
use rules::{Model,Rule};
use serde::{Serialize,Deserialize};
use std::collections::BTreeMap;
const MAX_VARS:usize=50_000;
const MAX_CLAUSES:usize=250_000;
const MAX_PROOF:usize=20_000;
const MAX_DEPTH:usize=128;
const MAX_WORK:u64=100_000_000;
pub type Clause=Vec<i32>;
#[derive(Clone,Debug)]
pub struct Cnf{vars:usize,clauses:Vec<Clause>}
impl Cnf{
    pub fn new(vars:usize)->Result<Self,String>{
        if vars>MAX_VARS{return Err("CNF variable budget exceeded".into());}
        Ok(Self{vars,clauses:vec![]})
    }
    pub fn variables(&self)->usize{self.vars}
    pub fn clauses(&self)->&[Clause]{&self.clauses}
    fn fresh(&mut self)->Result<i32,String>{
        if self.vars>=MAX_VARS{return Err("CNF variable budget exceeded".into());}
        self.vars+=1;Ok(self.vars as i32)
    }
    pub fn add(&mut self,mut c:Clause)->Result<(),String>{
        if self.clauses.len()>=MAX_CLAUSES{return Err("CNF clause budget exceeded".into());}
        if c.iter().any(|&v|v==0||v.unsigned_abs()as usize>self.vars){return Err("invalid literal".into());}
        c.sort_unstable();c.dedup();
        self.clauses.push(c);Ok(())
    }
}
fn digit(i:usize,v:u8,n:u8)->i32{(i*n as usize+v as usize)as i32}
pub fn finite(m:&Model,givens:&[u8])->Result<Cnf,String>{
    m.validate()?;
    if givens.len()!=m.cells||givens.iter().any(|&x|x>m.order){return Err("invalid givens".into());}
    let n=m.order;let mut f=Cnf::new(m.cells*n as usize)?;
    for(i,&given)in givens.iter().enumerate(){
        f.add((1..=n).map(|v|digit(i,v,n)).collect())?;
        for a in 1..=n{for b in a+1..=n{f.add(vec![-digit(i,a,n),-digit(i,b,n)])?;}}
        if given!=0{f.add(vec![digit(i,given,n)])?;}
    }
    for rule in &m.rules{
        match rule{
            Rule::AllDifferent(ids)=>{
                for v in 1..=n{
                    if ids.len()==n as usize{f.add(ids.iter().map(|&i|digit(i,v,n)).collect())?;}
                    for(a,&i)in ids.iter().enumerate(){for &j in &ids[a+1..]{f.add(vec![-digit(i,v,n),-digit(j,v,n)])?;}}
                }
            }
            Rule::Less{left,right}=>for a in 1..=n{for b in 1..=a{f.add(vec![-digit(*left,a,n),-digit(*right,b,n)])?;}},
            Rule::Connected{cells,edges,value}=>{
                // Existential reachability witnesses: one active root, at
                // most |V|-1 hops, and each active vertex reachable. No
                // disconnected active component can invent a predecessor.
                let k=cells.len();
                let mut root=Vec::with_capacity(k);
                for &i in cells{let a=f.fresh()?;f.add(vec![-a,digit(i,*value,n)])?;root.push(a);}
                f.add(root.clone())?;
                for i in 0..k{for j in i+1..k{f.add(vec![-root[i],-root[j]])?;}}
                let mut adj=vec![vec![];k];
                for &[a,b] in edges{
                    let i=cells.iter().position(|&x|x==a).ok_or("invalid graph edge")?;
                    let j=cells.iter().position(|&x|x==b).ok_or("invalid graph edge")?;
                    adj[i].push(j);adj[j].push(i);
                }
                let mut prev=root;
                for _ in 1..k{
                    let mut next=Vec::with_capacity(k);
                    for i in 0..k{
                        let a=f.fresh()?;f.add(vec![-a,digit(cells[i],*value,n)])?;
                        let mut support=vec![-a,prev[i]];
                        support.extend(adj[i].iter().map(|&j|prev[j]));f.add(support)?;
                        next.push(a);
                    }
                    prev=next;
                }
                for i in 0..k{f.add(vec![-digit(cells[i],*value,n),prev[i]])?;}
            }
            Rule::Table{cells,tuples}=>{
                let mut selectors=Vec::new();
                for t in tuples{
                    let a=f.fresh()?;selectors.push(a);
                    for (&i,&v) in cells.iter().zip(t){f.add(vec![-a,digit(i,v,n)])?;}
                }
                f.add(selectors.clone())?;
                for (j,&i) in cells.iter().enumerate(){for v in 1..=n{
                    let mut c=vec![-digit(i,v,n)];
                    c.extend(tuples.iter().zip(&selectors).filter(|(t,_)|t[j]==v).map(|(_,&a)|a));
                    f.add(c)?;
                }}
            }
            Rule::Sum{cells,target}=>{
                // Forced start and deterministic transition imply the unique actual prefix sum.
                // Extra auxiliary states cannot relax constraints. Block only primary variables.
                let k=cells.len() as u32;let n32=n as u32;
                let start=f.fresh()?;f.add(vec![start])?;
                let mut prev=BTreeMap::from([(0u32,start)]);
                for (idx,&cell) in cells.iter().enumerate(){
                    let i=idx as u32+1;let rem=k-i;
                    let lo=i.max(target.saturating_sub(rem*n32));
                    let hi=(i*n32).min(*target-rem);
                    let mut next=BTreeMap::new();
                    for sum in lo..=hi{next.insert(sum,f.fresh()?);}
                    for (&sum,&state) in &prev{for v in 1..=n{
                        let mut c=vec![-state,-digit(cell,v,n)];
                        if let Some(&t)=next.get(&(sum+v as u32)){c.push(t);}
                        f.add(c)?;
                    }}
                    prev=next;
                }
            }
        }
    }
    Ok(f)
}
pub fn picture(p:&crate::picture::Picture)->Result<Cnf,String>{
    p.validate()?;let h=p.rows.len();let w=p.cols.len();
    let mut f=Cnf::new(h*w)?;
    for (vertical,clues,n) in [(false,&p.rows,w),(true,&p.cols,h)]{
        for(j,clue)in clues.iter().enumerate(){
            let mut selectors=vec![];
            let ids:Vec<i32>=(0..n).map(|i|(if vertical{i*w+j}else{j*w+i})as i32+1).collect();
            for mask in crate::picture::patterns(n,clue){
                let a=f.fresh()?;selectors.push((a,mask));
                for (i,&v)in ids.iter().enumerate(){f.add(vec![-a,if (mask>>i)&1==1{v}else{-v}])?;}
            }
            f.add(selectors.iter().map(|&(a,_)|a).collect())?;
            // Support clauses propagate forced pixels without branching on line selectors.
            for(i,&v)in ids.iter().enumerate(){for bit in [0,1]{
                let mut c=vec![if bit==1{-v}else{v}];
                c.extend(selectors.iter().filter(|&&(_,p)|(p>>i)&1==bit).map(|&(a,_)|a));
                f.add(c)?;
            }}
        }
    }
    Ok(f)
}
fn literal(a:&[i8],l:i32)->i8{let v=a[l.unsigned_abs()as usize];if l<0{-v}else{v}}
fn set(a:&mut[i8],l:i32)->bool{
    let i=l.unsigned_abs()as usize;let v=if l<0{-1}else{1};
    if a[i]!=0&&a[i]!=v{return false;}a[i]=v;true
}
fn tick(work:&mut u64,n:usize)->Result<(),String>{
    *work=work.saturating_add(n as u64+1);
    if *work>MAX_WORK{Err("SAT work budget exhausted; no verdict".into())}else{Ok(())}
}
/// Search propagator: scans unsatisfied clauses for a sole remaining literal.
fn propagate(f:&Cnf,a:&mut[i8],work:&mut u64)->Result<bool,String>{
    loop{
        let mut changed=false;
        for c in &f.clauses{
            tick(work,c.len())?;
            let mut unknown=0;let mut last=0;let mut sat=false;
            for &l in c{
                match literal(a,l){1=>{sat=true;break;},0=>{unknown+=1;last=l;},_=>{}}
            }
            if sat{continue;}if unknown==0{return Ok(false);}
            if unknown==1{if !set(a,last){return Ok(false);}changed=true;}
        }
        if !changed{return Ok(true);}
    }
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct RupProof{pub clauses:Vec<Clause>}
#[derive(Clone,Debug)]
pub enum Outcome{Sat(Vec<i8>),Unsat(RupProof)}
pub fn solve(f:&Cnf)->Result<Outcome,String>{
    let mut s=Search{formula:f.clone(),proof:vec![],work:0};
    match s.visit(vec![0;f.vars+1],&mut vec![])?{
        Some(a)=>Ok(Outcome::Sat(a)),
        None=>Ok(Outcome::Unsat(RupProof{clauses:s.proof})),
    }
}
struct Search{formula:Cnf,proof:Vec<Clause>,work:u64}
impl Search{
    fn learn(&mut self,decisions:&[i32])->Result<(),String>{
        if self.proof.len()>=MAX_PROOF{return Err("proof budget exhausted; no verdict".into());}
        let c:Clause=decisions.iter().map(|&l|-l).collect();
        self.formula.add(c.clone())?;self.proof.push(c);Ok(())
    }
    fn visit(&mut self,mut a:Vec<i8>,decisions:&mut Vec<i32>)->Result<Option<Vec<i8>>,String>{
        if !propagate(&self.formula,&mut a,&mut self.work)?{self.learn(decisions)?;return Ok(None);}
        let mut best:Option<(usize,i32)>=None;
        for c in &self.formula.clauses{
            tick(&mut self.work,c.len())?;
            if c.iter().any(|&l|literal(&a,l)==1){continue;}
            let mut unknown=0;let mut first=0;
            for &l in c{if literal(&a,l)==0{unknown+=1;if first==0{first=l;}}}
            if unknown==0{return Err("internal propagation error".into());}
            if best.map_or(true,|(n,_)|unknown<n){best=Some((unknown,first));}
        }
        let Some((_,l))=best else{
            for x in a.iter_mut().skip(1){if *x==0{*x=-1;}}
            return Ok(Some(a));
        };
        if decisions.len()>=MAX_DEPTH{return Err("SAT depth budget exhausted; no verdict".into());}
        for branch in [l,-l]{
            let mut next=a.clone();set(&mut next,branch);decisions.push(branch);
            let result=self.visit(next,decisions)?;decisions.pop();
            if result.is_some(){return Ok(result);}
        }
        // Both children learned clauses falsified by the parent assumptions except
        // for opposite literals of this decision. The parent clause is therefore RUP.
        self.learn(decisions)?;Ok(None)
    }
}
/// Independent checker: assume the negation of the proposed clause, then replay
/// plain unit resolution. Reject malformed, tautological or over-budget proofs.
pub fn verify(f:&Cnf,p:&RupProof)->Result<(),String>{
    if p.clauses.is_empty()||p.clauses.len()>MAX_PROOF||p.clauses.last().is_some_and(|c|!c.is_empty()){
        return Err("proof must terminate with empty clause".into());
    }
    let mut db=f.clone();let mut work=0;
    for c in &p.clauses{
        if c.len()>MAX_DEPTH{return Err("proof clause exceeds depth bound".into());}
        let mut a=vec![0i8;db.vars+1];let mut seen=std::collections::BTreeSet::new();
        for &l in c{
            if l==0||l.unsigned_abs()as usize>db.vars||!seen.insert(l)||seen.contains(&-l){return Err("malformed proof clause".into());}
            if !set(&mut a,-l){return Err("tautological proof clause".into());}
        }
        loop{
            let mut changed=false;let mut conflict=false;
            for old in &db.clauses{
                tick(&mut work,old.len())?;
                if old.iter().any(|&l|literal(&a,l)>0){continue;}
                let mut unassigned=old.iter().copied().filter(|&l|literal(&a,l)==0);
                let first=unassigned.next();let second=unassigned.next();drop(unassigned);
                match (first,second){
                    (None,_)=>{conflict=true;break;},
                    (Some(l),None)=>{set(&mut a,l);changed=true;},
                    _=>{},
                }
            }
            if conflict{break;}
            if !changed{return Err("non-RUP clause".into());}
        }
        db.add(c.clone())?;
    }
    Ok(())
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct UniqueProof{pub format:String,pub solution:Vec<u8>,pub rup:RupProof}
pub fn finite_block(m:&Model,givens:&[u8],solution:&[u8])->Result<Cnf,String>{
    if !m.accepts(solution)||givens.len()!=m.cells||givens.iter().zip(solution).any(|(&g,&v)|g!=0&&g!=v){return Err("invalid finite-domain witness".into());}
    let mut f=finite(m,givens)?;
    f.add(solution.iter().enumerate().map(|(i,&v)|-digit(i,v,m.order)).collect())?;Ok(f)
}
pub fn picture_block(p:&crate::picture::Picture,solution:&[u8])->Result<Cnf,String>{
    if crate::picture::Picture::from_cells(p.rows.len(),p.cols.len(),solution)?!=*p{return Err("invalid picture witness".into());}
    let mut f=picture(p)?;
    f.add(solution.iter().enumerate().map(|(i,&v)|if v==1{-(i as i32+1)}else{i as i32+1}).collect())?;Ok(f)
}
pub fn prove_blocked(f:&Cnf,solution:Vec<u8>)->Result<UniqueProof,String>{
    match solve(f)?{
        Outcome::Sat(_)=>Err("a second solution exists".into()),
        Outcome::Unsat(rup)=>{verify(f,&rup)?;Ok(UniqueProof{format:"puzzlefoundry-rup-v1".into(),solution,rup})}
    }
}
/// Optional optimized backend. The independent proof checker remains authoritative.
pub fn prove_blocked_cdcl(f:&Cnf,solution:Vec<u8>)->Result<UniqueProof,String>{
    match cdcl::Session::new(f).solve()?{
        Outcome::Sat(_)=>Err("a second solution exists".into()),
        Outcome::Unsat(rup)=>{verify(f,&rup)?;Ok(UniqueProof{format:"puzzlefoundry-rup-v1".into(),solution,rup})}
    }
}
pub fn verify_unique(f:&Cnf,p:&UniqueProof)->Result<(),String>{
    if p.format!="puzzlefoundry-rup-v1"{return Err("unknown proof format".into());}
    verify(f,&p.rup)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn branching_unsat(){
        let mut f=Cnf::new(2).unwrap();
        for c in [vec![1,2],vec![-1,2],vec![1,-2],vec![-1,-2]]{f.add(c).unwrap();}
        let Outcome::Unsat(p)=solve(&f).unwrap()else{panic!("expected UNSAT")};
        verify(&f,&p).unwrap();assert!(p.clauses.len()>1);
        assert!(verify(&f,&RupProof{clauses:vec![vec![]]}).is_err());
    }
    #[test]fn finite_sum_differential(){
        for target in 2..=6{
            let m=rules::parse(&format!("domain 3 2\nsum {target} 0 1\nless 0 1")).unwrap();
            for a in 1..=3{for b in 1..=3{
                let f=finite(&m,&[a,b]).unwrap();
                assert_eq!(matches!(solve(&f).unwrap(),Outcome::Sat(_)),m.accepts(&[a,b]));
            }}
        }
    }
    #[test]fn block_exactly_primary(){
        let m=rules::parse("domain 3 2\nsum 3 0 1\nless 0 1").unwrap();
        let f=finite_block(&m,&[0,0],&[1,2]).unwrap();
        let p=prove_blocked(&f,vec![1,2]).unwrap();verify_unique(&f,&p).unwrap();
        let m=rules::parse("domain 3 2\nsum 3 0 1").unwrap();
        assert!(prove_blocked(&finite_block(&m,&[0,0],&[1,2]).unwrap(),vec![1,2]).is_err());
    }
    #[test]fn table_exhaustive(){
        let m=rules::parse("domain 3 3\ntable 0 1 2 : 1,1,2 1,2,3 2,1,3").unwrap();
        for a in 1..=3{for b in 1..=3{for c in 1..=3{
            let v=[a,b,c];
            let f=finite(&m,&v).unwrap();
            let expected=m.accepts(&v);
            assert_eq!(matches!(solve(&f).unwrap(),Outcome::Sat(_)),expected);
            assert_eq!(crate::count(&m,&v,2).unwrap().count==1,expected);
            assert_eq!(matches!(cdcl::Session::new(&f).solve().unwrap(),Outcome::Sat(_)),expected);
        }}}
    }
    #[test]fn connectivity_exhaustive(){
        let m=rules::parse("domain 2 4\nconnected 2 0 1 2 3 : 0-1 1-2").unwrap();
        for mask in 0..16{
            let v:Vec<_>=(0..4).map(|i|if mask&(1<<i)!=0{2}else{1}).collect();
            let expected=mask!=0&&(mask==8||(mask<8&&[1,2,3,4,6,7].contains(&mask)));
            assert_eq!(m.accepts(&v),expected);
            assert_eq!(crate::count(&m,&v,2).unwrap().count==1,expected);
            let f=finite(&m,&v).unwrap();
            assert_eq!(matches!(cdcl::Session::new(&f).solve().unwrap(),Outcome::Sat(_)),expected);
        }
        let m=rules::parse("domain 2 3\nconnected 2 0 1 2 : 0-1 1-2").unwrap();
        let mut d=vec![2,3,2];assert!(crate::propagate(&m,&mut d));assert_eq!(d,vec![2,2,2]);
        let p=prove_blocked_cdcl(&finite_block(&m,&[2,0,2],&[2,2,2]).unwrap(),vec![2,2,2]).unwrap();
        verify_unique(&finite_block(&m,&[2,0,2],&p.solution).unwrap(),&p).unwrap();
    }
    #[test]fn picture_proof(){
        let p=crate::picture::Picture::from_cells(2,2,&[1,1,1,0]).unwrap();
        let f=picture_block(&p,&[1,1,1,0]).unwrap();assert!(prove_blocked(&f,vec![1,1,1,0]).is_ok());
    }
}
