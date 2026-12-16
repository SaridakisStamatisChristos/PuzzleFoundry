use genres::{Puzzle,Certificate};
use grade::Grade;
use serde::{Serialize,Deserialize};
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Entry{pub seed:u64,pub puzzle:Puzzle,pub certificate:Certificate,pub grade:Grade,pub canonical:String}
pub struct Rng(u64);
impl Rng{
    pub fn new(seed:u64)->Self{Self(seed)}
    pub fn next_u64(&mut self)->u64{self.0=self.0.wrapping_add(0x9e3779b97f4a7c15);let mut z=self.0;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^(z>>31)}
    pub fn shuffle<T>(&mut self,a:&mut[T]){for i in (1..a.len()).rev(){let j=(self.next_u64()%(i as u64+1))as usize;a.swap(i,j);}}
}
fn finish(seed:u64,puzzle:Puzzle)->Result<Entry,String>{
    let certificate=puzzle.certify()?;let grade=grade::grade(&puzzle)?;
    if !grade.solved||grade.trace.is_empty(){return Err("not solved by nontrivial human deductions".into());}
    let canonical=puzzle.canonical()?;
    Ok(Entry{seed,puzzle,certificate,grade,canonical})
}
// Randomized MRV backtracking samples beyond a single completed-grid orbit.
fn sample_grid(v:&mut[u8],rng:&mut Rng)->bool{
    let mut best=None;
    let mut ties=0u64;
    for i in 0..81{
        if v[i]!=0{continue;}
        let (r,c)=(i/9,i%9);let mut used=0u16;
        for j in 0..9{
            for k in [r*9+j,j*9+c,27*(r/3)+3*(c/3)+9*(j/3)+j%3]{
                if v[k]!=0{used|=1<<(v[k]-1);}
            }
        }
        let m=511&!used;
        if m==0{return false;}
        if best.map_or(true,|(_,b): (usize,u16)|m.count_ones()<b.count_ones()){best=Some((i,m));ties=1;}
        else if best.is_some_and(|(_,b)|m.count_ones()==b.count_ones()){ties+=1;if rng.next_u64()%ties==0{best=Some((i,m));}}
    }
    let Some((i,m))=best else{return true;};
    let mut digits:Vec<u8>=(1..=9).filter(|&x|m&(1<<(x-1))!=0).collect();rng.shuffle(&mut digits);
    for x in digits{v[i]=x;if sample_grid(v,rng){return true;}v[i]=0;}
    false
}
pub fn number(seed:u64,min_clues:usize)->Result<Entry,String>{
    if !(17..=80).contains(&min_clues){return Err("minimum clues must be 17..80".into());}
    let mut rng=Rng::new(seed);
    let mut givens=vec![0;81];
    if !sample_grid(&mut givens,&mut rng){return Err("solution sampling failed".into());}
    let mut order:Vec<_>=(0..41).collect();rng.shuffle(&mut order);
    let model=rules::sudoku_model();let mut clues=81;
    for i in order{
        let j=80-i;let removed=if i==j{1}else{2};
        if clues-removed<min_clues{continue;}
        let a=givens[i];let b=givens[j];givens[i]=0;givens[j]=0;
        let p=Puzzle::NumberPlacement{givens:givens.clone()};
        if solver::count(&model,&givens,2)?.count==1&&grade::grade(&p)?.solved{clues-=removed;}else{givens[i]=a;givens[j]=b;}
    }
    finish(seed,Puzzle::NumberPlacement{givens})
}
pub fn themed(seed:u64,h:usize,w:usize,cells:&[u8])->Result<Entry,String>{
    let clues=solver::picture::Picture::from_cells(h,w,cells)?;
    finish(seed,Puzzle::PictureGrid{clues})
}
pub fn picture(seed:u64,h:usize,w:usize)->Result<Entry,String>{
    if !(2..=12).contains(&h)||!(2..=12).contains(&w){return Err("picture dimensions must be 2..12".into());}
    let mut rng=Rng::new(seed);
    for _ in 0..256{
        let mut cells=vec![0;h*w];
        for i in 0..(h*w).div_ceil(2){let v=(rng.next_u64()%2)as u8;cells[i]=v;cells[h*w-1-i]=v;}
        let filled=cells.iter().filter(|&&v|v==1).count();
        if filled==0||filled==cells.len(){continue;}
        if let Ok(e)=themed(seed,h,w,&cells){return Ok(e);}
    }Err("no acceptable picture in 256 attempts".into())
}
/// Deterministic parallel generation, independent of worker count; canonical duplicates rejected.
pub fn batch(genre:&str,seed:u64,n:usize,workers:usize)->Result<Vec<Entry>,String>{
    if n==0||n>10_000||workers==0||workers>64{return Err("invalid batch bounds".into());}
    if !matches!(genre,"number"|"picture"){return Err("unknown genre".into());}
    let mut seen=std::collections::HashSet::new();let mut out=Vec::new();let mut offset=0u64;
    let budget=(n as u64)*32;
    while out.len()<n&&offset<budget{
        let size=(workers as u64).min(budget-offset);
        let results=std::thread::scope(|s|{
            let jobs:Vec<_>=(0..size).map(|i|{let v=seed.wrapping_add(offset+i);s.spawn(move||if genre=="number"{number(v,28)}else{picture(v,8,8)})}).collect();
            jobs.into_iter().map(|j|j.join().map_err(|_|"worker panicked".to_string())).collect::<Result<Vec<_>,_>>()
        })?;
        for entry in results.into_iter().flatten(){if seen.insert(entry.canonical.clone()){out.push(entry);if out.len()==n{break;}}}
        offset+=size;
    }
    if out.len()!=n{return Err(format!("only {} distinct accepted puzzles",out.len()));}Ok(out)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn worker_independent(){
        let a=batch("picture",53,4,1).unwrap();
        let b=batch("picture",53,4,3).unwrap();
        assert_eq!(a.iter().map(|e|&e.canonical).collect::<Vec<_>>(),b.iter().map(|e|&e.canonical).collect::<Vec<_>>());
    }
    #[test]fn proof_qualification_regression(){
        for seed in [1000000,2000000,3000000,4000000,5000000]{
            for offset in 0..8{
                let e=number(seed+offset,28).unwrap();
                let proof=grade::prove(&e.puzzle,e.certificate.solution.clone(),&e.grade).unwrap_or_else(|err|panic!("seed {}: {err}",e.seed));
                e.puzzle.verify_proof(&proof).unwrap();
            }
        }
    }
    #[test]fn generation(){
        let a=number(42,32).unwrap();assert!(a.grade.solved);assert_eq!(a.certificate.count,1);
        let b=picture(42,5,5).unwrap();assert!(b.grade.solved);assert_eq!(b.certificate.count,1);
        assert_eq!(number(42,32).unwrap().canonical,a.canonical);
    }
}

pub mod custom;

pub mod premium;

pub mod sudoku;

pub mod nonogram;

pub mod killer;
