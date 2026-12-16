//! Preset and user-defined finite-domain puzzle generation. Resource-bounded
//! random sampling and exact dual validation before returning a record.
use super::Rng;
mod full;
mod graph;
mod fleet;
mod conventional;
use genres::custom::{CustomPuzzle,block_model,jigsaw_model};
use rules::{Model,Rule};
use serde::{Serialize,Deserialize};
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct CustomStep{pub rule:usize,pub cell:usize,pub removed:Vec<u8>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct CustomEntry{pub seed:u64,pub puzzle:CustomPuzzle,pub proof:solver::sat::UniqueProof,pub trace:Vec<CustomStep>,pub canonical:String}
fn random_solution(m:&Model,rng:&mut Rng)->Result<Vec<u8>,String>{
    m.validate()?;
    let mut budget=100_000u64;
    let d=vec![(1u32<<m.order)-1;m.cells];
    fn visit(m:&Model,rng:&mut Rng,mut d:Vec<u32>,budget:&mut u64)->Result<Option<Vec<u8>>,String>{
        if *budget==0{return Err("randomized sampling budget exhausted".into());}*budget-=1;
        if !solver::propagate(m,&mut d){return Ok(None);}
        let mut choices:Vec<_>=d.iter().enumerate().filter(|(_,b)|b.count_ones()>1).map(|(i,b)|(i,b.count_ones())).collect();
        if choices.is_empty(){let v:Vec<_>=d.iter().map(|&b|b.trailing_zeros()as u8+1).collect();return Ok(if m.accepts(&v){Some(v)}else{None});}
        rng.shuffle(&mut choices);choices.sort_by_key(|x|x.1);let i=choices[0].0;
        let mut values:Vec<_>=(0..m.order).filter(|&v|d[i]&(1<<v)!=0).collect();rng.shuffle(&mut values);
        for v in values{let mut next=d.clone();next[i]=1<<v;if let Some(a)=visit(m,rng,next,budget)?{return Ok(Some(a));}}
        Ok(None)
    }
    visit(m,rng,d,&mut budget)?.ok_or("model has no solution".into())
}
/// Apply one rule at a time; each candidate removal is attributed to that rule.
/// This is a deduction trace, not yet calibrated human grading for new genres.
pub fn trace(p:&CustomPuzzle)->Result<Option<Vec<CustomStep>>,String>{
    p.validate()?;
    let full=(1u32<<p.model.order)-1;
    let mut d:Vec<_>=p.givens.iter().map(|&v|if v==0{full}else{1u32<<(v-1)}).collect();
    let mut trace=vec![];
    let mut single=Model{order:p.model.order,cells:p.model.cells,rules:vec![]};
    loop{
        let mut changed=false;
        for (r,rule) in p.model.rules.iter().enumerate(){
            single.rules.clear();single.rules.push(rule.clone());
            let old=d.clone();
            if !solver::propagate(&single,&mut d){return Err("contradictory custom puzzle".into());}
            for i in 0..d.len(){let removed:Vec<_>=(0..p.model.order).filter(|&v|(old[i]&!d[i])&(1<<v)!=0).map(|v|v+1).collect();if !removed.is_empty(){changed=true;trace.push(CustomStep{rule:r,cell:i,removed});}}
        }
        if !changed{break;}
    }
    if d.iter().any(|b|b.count_ones()!=1){return Ok(None);}
    let solution:Vec<_>=d.iter().map(|b|b.trailing_zeros()as u8+1).collect();
    if !p.model.accepts(&solution){return Err("invalid final deduction witness".into());}
    Ok(Some(trace))
}
fn from_solution(name:&str,width:usize,height:usize,m:Model,solution:Vec<u8>,seed:u64,min_clues:usize,rng:&mut Rng)->Result<CustomEntry,String>{
    if min_clues>=m.cells||!m.accepts(&solution){return Err("invalid clue floor or solution".into());}
    let mut p=CustomPuzzle{name:name.into(),width,height,model:m,givens:solution.clone()};p.validate()?;
    let mut order:Vec<_>=(0..p.model.cells).collect();rng.shuffle(&mut order);
    let mut clues=p.model.cells;
    for i in order{
        if clues<=min_clues{break;}
        let old=p.givens[i];p.givens[i]=0;
        // A complete sound no-guess trace implies uniqueness; only the final
        // candidate is passed to the independent proof and exact count gates.
        match trace(&p){
            Ok(Some(_))=>clues-=1,
            Ok(None)=>p.givens[i]=old,
            Err(e)=>return Err(e),
        }
    }
    let trace=trace(&p)?.ok_or("deduction did not solve puzzle")?;
    if trace.is_empty(){return Err("trivial custom puzzle".into());}
    let exact=solver::count(&p.model,&p.givens,2)?;
    if exact.count!=1||exact.first.as_ref()!=Some(&solution){return Err("custom exact verification failed".into());}
    let proof=if name=="ships-4"||p.model.rules.iter().any(|r|matches!(r,Rule::Connected{..})){
        // The exact enumerator has supplied a witness. Independent SAT proof
        // is built from checked candidate-removal hints rather than branching
        // unnecessarily over existential connectivity auxiliaries.
        let hints:Vec<_>=trace.iter().flat_map(|s|s.removed.iter().map(|&v|-((s.cell*p.model.order as usize+v as usize)as i32))).collect();
        solver::sat::guided::finite_guided(&p.model,&p.givens,solution.clone(),&hints)?
    }else{p.prove()?};
    p.verify(&proof)?;
    if proof.solution!=solution{return Err("custom SAT witness disagreement".into());}
    let canonical=p.key()?;
    Ok(CustomEntry{seed,puzzle:p,proof,trace,canonical})
}
pub fn generate(model:Model,width:usize,height:usize,name:&str,seed:u64,min_clues:usize)->Result<CustomEntry,String>{
    if width.checked_mul(height)!=Some(model.cells)||width==0||height==0{return Err("invalid layout".into());}
    let mut rng=Rng::new(seed);let solution=random_solution(&model,&mut rng)?;
    from_solution(name,width,height,model,solution,seed,min_clues,&mut rng)
}
fn latin(n:usize)->Result<Model,String>{
    let mut rules=vec![];
    for i in 0..n{
        rules.push(Rule::AllDifferent((0..n).map(|j|i*n+j).collect()));
        rules.push(Rule::AllDifferent((0..n).map(|j|j*n+i).collect()));
    }
    Ok(Model{order:if n==4{4}else{n as u8},cells:n*n,rules})
}
fn neighbors(i:usize,n:usize,diagonal:bool)->Vec<usize>{
    let (r,c)=(i/n,i%n);
    (0..n*n).filter(|&j|{
        let dr=r.abs_diff(j/n);let dc=c.abs_diff(j%n);
        j!=i&&if diagonal{dr<=1&&dc<=1}else{dr+dc==1}
    }).collect()
}
fn star_model()->Result<Model,String>{
    let n=5;let mut rules=vec![];
    // 1=empty, 2=star, so one star in a line is sum n+1.
    for i in 0..n{
        rules.push(Rule::Sum{cells:(0..n).map(|j|i*n+j).collect(),target:(n+1)as u32});
        rules.push(Rule::Sum{cells:(0..n).map(|j|j*n+i).collect(),target:(n+1)as u32});
    }
    for i in 0..n*n{for j in neighbors(i,n,true){if j>i{
        rules.push(Rule::Table{cells:vec![i,j],tuples:vec![vec![1,1],vec![1,2],vec![2,1]]});
    }}}
    Ok(Model{order:2,cells:n*n,rules})
}
/// Rule-driven initial variants. Small grids are intentionally bounded;
/// the generic block/region model constructors also support larger grids.
pub fn preset(name:&str,seed:u64)->Result<CustomEntry,String>{
    if name=="kakuro-7"{return conventional::kakuro_large(seed);}
    if name=="star-battle-8"{return conventional::star_large(seed);}
    if name=="kakuro-4"{return conventional::kakuro(seed);}
    if name=="star-battle-5"{return conventional::star(seed);}
    if name=="ships-4"{return fleet::ships(seed);}
    if name=="bridges-8"{return fleet::bridges(seed);}
    if rules::graph::layout(name).is_some(){return graph::preset(name,seed);}
    if name.ends_with("-9")||name.ends_with("-6")||name.ends_with("-8"){return full::preset(name,seed);}
    let mut rng=Rng::new(seed);
    let mut m=match name{
        "diagonal"=>block_model(2,true)?,
        "thermometer"|"killer"|"arrow"=>block_model(2,false)?,
        "cage-arithmetic"=>latin(4)?,
        "cross-sum"=>{let mut m=latin(4)?;m.order=9;m},
        "star-placement"=>star_model()?,
        "jigsaw"=>jigsaw_model(4,&[0,1,1,1,0,0,0,1,2,2,3,3,2,2,3,3])?,
        _=>return Err("unknown variant".into()),
    };
    let solution=random_solution(&m,&mut rng)?;
    if name=="arrow"{
        let mut paths=Vec::new();
        for head in 0..16{
            let near=neighbors(head,4,false);
            for (j,&a) in near.iter().enumerate(){for &b in &near[j+1..]{
                if solution[head]==solution[a]+solution[b]{paths.push(vec![head,a,b]);}
            }}
        }
        rng.shuffle(&mut paths);
        if paths.is_empty(){return Err("sample lacks arithmetic arrow".into());}
        let mut tuples=vec![];
        for a in 1..=4u8{for b in 1..=4u8{if a+b<=4{tuples.push(vec![a+b,a,b]);}}}
        for cells in paths.into_iter().take(4){m.rules.push(Rule::Table{cells,tuples:tuples.clone()});}
    }
    if name=="cross-sum"{
        for i in 0..4{
            for cells in [(0..4).map(|j|4*i+j).collect::<Vec<_>>(),(0..4).map(|j|4*j+i).collect::<Vec<_>>() ]{
                let target=cells.iter().map(|&i|solution[i]as u32).sum();
                m.rules.push(Rule::Sum{cells,target});
            }
        }
    }
    if name=="cage-arithmetic"{
        for r in 0..4{for c in [0,2]{
            let a=r*4+c;let b=a+1;let x=solution[a];let y=solution[b];
            let mode=rng.next_u64()%4;
            let eval=|p:u8,q:u8|->u32{match mode{0=>p as u32+q as u32,1=>p as u32*q as u32,2=>p.abs_diff(q)as u32,_=>{let hi=p.max(q);let lo=p.min(q);if hi%lo==0{(hi/lo)as u32}else{0}}}};
            let target=eval(x,y);
            let mode_valid=if target==0{false}else{true};
            let mut tuples=vec![];
            for p in 1..=4{for q in 1..=4{
                if (mode_valid&&eval(p,q)==target)||(!mode_valid&&p as u32*q as u32==x as u32*y as u32){tuples.push(vec![p,q]);}
            }}
            m.rules.push(Rule::Table{cells:vec![a,b],tuples});
        }}
    }
    if name=="thermometer"{
        let mut edges=Vec::new();
        for i in 0..16{
            if i%4!=3{edges.push((i,i+1));}if i/4!=3{edges.push((i,i+4));}
        }
        rng.shuffle(&mut edges);
        for (a,b) in edges.into_iter().take(6){
            let (left,right)=if solution[a]<solution[b]{(a,b)}else{(b,a)};
            m.rules.push(Rule::Less{left,right});
        }
    }
    if name=="killer"{
        // Partition into adjacent horizontal pairs; each cage has distinct digits.
        for r in 0..4{for c in [0,2]{
            let a=r*4+c;let b=a+1;
            m.rules.push(Rule::AllDifferent(vec![a,b]));
            m.rules.push(Rule::Sum{cells:vec![a,b],target:solution[a]as u32+solution[b]as u32});
        }}
    }
    let side=if name=="star-placement"{5}else{4};
    from_solution(name,side,side,m,solution,seed,2,&mut rng)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn presets(){
        for name in ["diagonal","thermometer","killer","jigsaw","arrow","cage-arithmetic","cross-sum","star-placement"]{
            let e=preset(name,7).unwrap_or_else(|e|panic!("{name}: {e}"));e.puzzle.verify(&e.proof).unwrap();
            assert!(!e.trace.is_empty());assert!(e.puzzle.model.accepts(&e.proof.solution));
        }
    }
}

pub fn verify_entry(e:&CustomEntry)->Result<(),String>{
    e.puzzle.verify(&e.proof)?;
    if e.puzzle.key()?!=e.canonical{return Err("custom key mismatch".into());}
    let fresh=trace(&e.puzzle)?.ok_or("not solved by constraint deductions")?;
    if fresh.is_empty(){return Err("empty deduction trace".into());}
    if fresh.len()!=e.trace.len()||fresh.iter().zip(&e.trace).any(|(a,b)|a.rule!=b.rule||a.cell!=b.cell||a.removed!=b.removed){return Err("custom trace mismatch".into());}
    let exact=solver::count(&e.puzzle.model,&e.puzzle.givens,2)?;
    if exact.count!=1||exact.first.as_ref()!=Some(&e.proof.solution){return Err("custom independent count mismatch".into());}
    Ok(())
}
pub fn batch(name:&str,seed:u64,n:usize)->Result<Vec<CustomEntry>,String>{
    if n==0||n>1000{return Err("variant batch must have 1..1000 puzzles".into());}
    let mut entries=vec![];let mut keys=std::collections::HashSet::new();
    for offset in 0..(n as u64*32){
        if let Ok(e)=preset(name,seed.wrapping_add(offset)){
            if keys.insert(e.canonical.clone()){verify_entry(&e)?;entries.push(e);if entries.len()==n{return Ok(entries);}}
        }
    }
    Err(format!("only {} distinct variant puzzles accepted",entries.len()))
}
