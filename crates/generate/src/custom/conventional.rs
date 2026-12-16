//! Generate from clues/regions alone: never silently add solution givens.
use super::{Rng,CustomEntry,trace};
use genres::custom::CustomPuzzle;
use rules::formats::{self,KAKURO_RUNS,KAKURO_WHITE};
fn finish(p:CustomPuzzle,solution:Vec<u8>,seed:u64)->Result<Option<CustomEntry>,String>{
    let Some(trace)=trace(&p)? else{return Ok(None);};
    if trace.is_empty(){return Ok(None);}
    let exact=solver::count(&p.model,&p.givens,2)?;
    if exact.count!=1||exact.first.as_ref()!=Some(&solution){return Err("conventional uniqueness mismatch".into());}
    let hints:Vec<_>=trace.iter().flat_map(|s|s.removed.iter().map(|&v|-((s.cell*p.model.order as usize+v as usize)as i32))).collect();
    let proof=solver::sat::guided::finite_guided(&p.model,&p.givens,solution,&hints)?;
    let canonical=p.key()?;
    let e=CustomEntry{seed,puzzle:p,proof,trace,canonical};super::verify_entry(&e)?;Ok(Some(e))
}
pub fn kakuro(seed:u64)->Result<CustomEntry,String>{
    let mut rng=Rng::new(seed);
    for attempt in 0..4096{
        let mut solution=vec![1;16];
        if attempt==4095{
            // A separately checked feasible clue-only fixture guarantees a
            // bounded fallback; digit complement preserves the puzzle rules.
            solution=vec![1,1,1,1,1,4,9,3,1,2,6,1,1,1,5,1];
            if seed%2==1{for &i in &KAKURO_WHITE{solution[i]=10-solution[i];}}
        }else{
            for &i in &KAKURO_WHITE{solution[i]=(rng.next_u64()%9+1)as u8;}
        }
        if KAKURO_RUNS.iter().any(|ids|ids.iter().map(|&i|solution[i]).collect::<std::collections::BTreeSet<_>>().len()!=ids.len()){continue;}
        let targets=std::array::from_fn(|i|KAKURO_RUNS[i].iter().map(|&j|solution[j]as u32).sum());
        let model=formats::kakuro(targets)?;
        let p=CustomPuzzle{name:"kakuro-4".into(),width:4,height:4,model,givens:formats::kakuro_givens()};
        if let Some(e)=finish(p,solution,seed)?{return Ok(e);}
    }
    Err("no clue-only Kakuro in bounded search".into())
}
pub fn star(seed:u64)->Result<CustomEntry,String>{
    let mut rng=Rng::new(seed);
    for attempt in 0..512{
        let mut perm=vec![0usize,1,2,3,4];rng.shuffle(&mut perm);
        if perm.windows(2).any(|p|p[0].abs_diff(p[1])<=1){continue;}
        let mut stars:Vec<_>=perm.iter().enumerate().map(|(r,&c)|r*5+c).collect();
        let mut regions=vec![usize::MAX;25];
        for(i,&j)in stars.iter().enumerate(){regions[j]=i;}
        let mut frozen=vec![0,1,2,3,4];rng.shuffle(&mut frozen);frozen.truncate(2);
        for _ in 0..20{
            let mut options=vec![];
            for a in 0..25usize{if regions[a]==usize::MAX{
                for b in 0..25usize{
                    if regions[b]!=usize::MAX&&!frozen.contains(&regions[b])&&(a/5).abs_diff(b/5)+(a%5).abs_diff(b%5)==1{options.push((a,regions[b]));}
                }
            }}
            if options.is_empty(){break;}
            let (a,g)=options[(rng.next_u64()%options.len()as u64)as usize];regions[a]=g;
        }
        if regions.contains(&usize::MAX){continue;}
        if attempt==511{stars=vec![0,7,14,16,23];regions=vec![0,0,1,1,1,1,1,1,1,1,4,4,4,4,2,4,3,4,4,4,4,4,4,4,4];}
        let model=formats::star_battle(&regions)?;
        let mut solution=vec![1;25];for i in stars{solution[i]=2;}
        let p=CustomPuzzle{name:"star-battle-5".into(),width:5,height:5,model,givens:vec![0;25]};
        if let Some(e)=finish(p,solution,seed)?{return Ok(e);}
    }
    // Guaranteed connected partition from independently checked fixture.
    let regions=[0,0,1,1,1,1,1,1,1,1,4,4,4,4,2,4,3,4,4,4,4,4,4,4,4];
    let mut solution=vec![1;25];for i in [0,7,14,16,23]{solution[i]=2;}
    let p=CustomPuzzle{name:"star-battle-5".into(),width:5,height:5,model:formats::star_battle(&regions)?,givens:vec![0;25]};
    finish(p,solution,seed)?.ok_or("no clue-only Star Battle".into())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn clue_only(){
        for seed in [7,42]{
            let e=kakuro(seed).unwrap();
            assert!(formats::recognize_kakuro(&e.puzzle.model,&e.puzzle.givens).is_some());
            super::super::verify_entry(&e).unwrap();
            let e=star(seed).unwrap();
            assert!(formats::recognize_star(&e.puzzle.model,&e.puzzle.givens).is_some());
            super::super::verify_entry(&e).unwrap();
        }
    }
}

pub fn kakuro_large(seed:u64)->Result<CustomEntry,String>{
    let n=7;let l=formats::kakuro_layout(n).unwrap();let mut rng=Rng::new(seed);
    let fixtures=[[7,4,9,8,5,9,7,5,6,1,9,6,8,5,5,1],
                  [2,6,8,9,1,8,6,9,5,3,6,8,9,2,8,5],
                  [2,3,9,1,7,6,9,4,8,6,9,7,8,2,7,4]];
    for attempt in 0..4099{
        let mut solution=vec![1;n*n];
        if attempt>=4096{
            let row=&fixtures[((seed%3)as usize+attempt-4096)%3];
            for (&i,&v) in l.white.iter().zip(row){solution[i]=if seed%2==0{v}else{10-v};}
        }else{
            for &i in &l.white{solution[i]=0;}
            let mut good=true;
            for &i in &l.white{
                let mut options:Vec<_>=(1..=9u8).filter(|v|l.runs.iter().filter(|r|r.contains(&i)).all(|r|r.iter().all(|&j|solution[j]!=*v))).collect();
                if options.is_empty(){good=false;break;}rng.shuffle(&mut options);solution[i]=options[0];
            }
            if !good{continue;}
        }
        let targets:Vec<u32>=l.runs.iter().map(|r|r.iter().map(|&i|solution[i]as u32).sum()).collect();
        let p=CustomPuzzle{name:"kakuro-7".into(),width:n,height:n,model:formats::kakuro_n(n,&targets)?,givens:formats::kakuro_givens_n(n).unwrap()};
        if let Some(e)=finish(p,solution,seed)?{return Ok(e);}
    }
    Err("no clue-only 7x7 Kakuro in bounded search".into())
}
pub fn star_large(seed:u64)->Result<CustomEntry,String>{
    let n=8;let mut rng=Rng::new(seed);
    for attempt in 0..4098{
        let (stars,regions)=if attempt>=4096{
            let (stars,regions)=if ((seed%2)as usize+attempt-4096)%2==0{
                (vec![0,10,22,25,36,47,53,59],vec![0,0,0,4,4,4,4,4,0,0,1,4,4,4,4,4,0,4,4,4,4,4,2,5,4,3,4,4,4,4,4,5,4,4,4,4,4,4,4,5,4,4,4,4,4,4,5,5,4,4,7,4,4,6,5,5,4,4,7,7,7,5,5,5])
            }else{
                (vec![3,8,20,25,38,42,53,63],vec![1,1,1,0,2,2,2,2,1,1,1,2,2,2,2,2,1,1,2,2,2,2,7,7,1,3,5,2,2,2,7,7,1,5,5,2,2,7,4,7,5,5,5,5,7,7,7,7,5,5,5,5,5,6,7,7,5,5,5,5,5,7,7,7])
            };(stars,regions)
        }else{
            let mut perm:Vec<usize>=(0..n).collect();rng.shuffle(&mut perm);
            if perm.windows(2).any(|p|p[0].abs_diff(p[1])<=1){continue;}
            let stars:Vec<_>=perm.iter().enumerate().map(|(r,&c)|r*n+c).collect();
            let mut regions=vec![usize::MAX;n*n];
            for (i,&j) in stars.iter().enumerate(){regions[j]=i;}
            let mut frozen:Vec<_>=(0..n).collect();rng.shuffle(&mut frozen);frozen.truncate(4);
            for _ in 0..n*n-n{
                let mut options=vec![];
                for a in 0..n*n{if regions[a]==usize::MAX{
                    for b in 0..n*n{
                        if regions[b]!=usize::MAX&&!frozen.contains(&regions[b])&&(a/n).abs_diff(b/n)+(a%n).abs_diff(b%n)==1{options.push((a,regions[b]));}
                    }
                }}
                if options.is_empty(){break;}
                let(a,g)=options[(rng.next_u64()%options.len()as u64)as usize];regions[a]=g;
            }
            if regions.contains(&usize::MAX){continue;}
            (stars,regions)
        };
        let mut solution=vec![1;n*n];for i in stars{solution[i]=2;}
        let p=CustomPuzzle{name:"star-battle-8".into(),width:n,height:n,model:formats::star_battle_n(n,&regions)?,givens:vec![0;n*n]};
        if let Some(e)=finish(p,solution,seed)?{return Ok(e);}
    }
    Err("no clue-only 8x8 Star Battle in bounded search".into())
}
#[cfg(test)]
mod larger_tests{
    use super::*;
    #[test]fn larger_clue_only(){
        for seed in [7,42]{
            let k=kakuro_large(seed).unwrap();
            assert!(formats::recognize_kakuro_n(7,&k.puzzle.model,&k.puzzle.givens).is_some());
            super::super::verify_entry(&k).unwrap();
            let s=star_large(seed).unwrap();
            assert!(formats::recognize_star_n(8,&s.puzzle.model,&s.puzzle.givens).is_some());
            super::super::verify_entry(&s).unwrap();
        }
    }
}
