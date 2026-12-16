use serde::{Serialize,Deserialize};
mod canonical;
use solver::{Search,picture::Picture};
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(tag="genre",rename_all="snake_case")]
pub enum Puzzle{NumberPlacement{givens:Vec<u8>},PictureGrid{clues:Picture}}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Certificate{pub primary:String,pub independent:String,pub count:u32,pub solution:Vec<u8>,pub primary_nodes:u64,pub independent_nodes:u64}
impl Puzzle{
    fn blocked(&self,solution:&[u8])->Result<solver::sat::Cnf,String>{
        match self{
            Self::NumberPlacement{givens}=>solver::sat::finite_block(&rules::sudoku_model(),givens,solution),
            Self::PictureGrid{clues}=>solver::sat::picture_block(clues,solution),
        }
    }
    pub fn prove(&self)->Result<solver::sat::UniqueProof,String>{
        let cert=self.certify()?;
        self.prove_witness(cert.solution)
    }
    pub fn prove_witness(&self,solution:Vec<u8>)->Result<solver::sat::UniqueProof,String>{
        let formula=self.blocked(&solution)?;
        solver::sat::prove_blocked_cdcl(&formula,solution)
    }
    pub fn prove_cdcl(&self)->Result<solver::sat::UniqueProof,String>{
        let cert=self.certify()?;
        solver::sat::prove_blocked_cdcl(&self.blocked(&cert.solution)?,cert.solution)
    }
    pub fn verify_proof(&self,proof:&solver::sat::UniqueProof)->Result<(),String>{
        solver::sat::verify_unique(&self.blocked(&proof.solution)?,proof)
    }
    pub fn counts(&self)->Result<(Search,Search),String>{
        match self{
            Self::NumberPlacement{givens}=>Ok((solver::count(&rules::sudoku_model(),givens,2)?,solver::cover::count(givens,2)?)),
            Self::PictureGrid{clues}=>Ok((solver::picture::count(clues,2)?,solver::picture::independent(clues,2)?)),
        }
    }
    pub fn certify(&self)->Result<Certificate,String>{
        let (a,b)=self.counts()?;
        if a.count!=1||b.count!=1||a.first!=b.first{return Err(format!("not independently unique: {} / {}",a.count,b.count));}
        let (primary,independent)=match self{Self::NumberPlacement{..}=>("finite-domain-mrv","algorithm-x"),Self::PictureGrid{..}=>("line-domain-mrv","row-prefix-automaton")};
        Ok(Certificate{primary:primary.into(),independent:independent.into(),count:1,solution:a.first.ok_or("missing witness")?,primary_nodes:a.nodes,independent_nodes:b.nodes})
    }
    /// Full standard Sudoku symmetry group; picture grids use rectangular dihedral symmetry.
    pub fn canonical(&self)->Result<String,String>{
        if let Self::NumberPlacement{givens}=self{return canonical::sudoku(givens);}
        self.legacy_canonical()
    }
    /// Historical v1 key used for validating old records during migration.
    pub fn legacy_canonical(&self)->Result<String,String>{
        let (h,w,cells)=match self{
            Self::NumberPlacement{givens}=>{
                if givens.len()!=81||givens.iter().any(|&x|x>9){return Err("invalid givens".into());}
                (9,9,givens.clone())
            }
            Self::PictureGrid{clues}=>{let cert=self.certify()?;(clues.rows.len(),clues.cols.len(),cert.solution)}
        };
        let mut variants=Vec::new();
        for transpose in [false,true]{
            let (hh,ww)=if transpose{(w,h)}else{(h,w)};
            for flip_r in [false,true]{for flip_c in [false,true]{
                let mut v=vec![0;h*w];let mut map=[0u8;10];let mut next=1;
                for r in 0..hh{for c in 0..ww{
                    let a=if flip_r{hh-1-r}else{r};let b=if flip_c{ww-1-c}else{c};
                    let (rr,cc)=if transpose{(b,a)}else{(a,b)};
                    let mut x=cells[rr*w+cc];
                    if matches!(self,Self::NumberPlacement{..})&&x!=0{if map[x as usize]==0{map[x as usize]=next;next+=1;}x=map[x as usize];}
                    v[r*ww+c]=x;
                }}
                variants.push(format!("{}:{}:{}:{}",if matches!(self,Self::NumberPlacement{..}){"number"}else{"picture"},hh,ww,v.iter().map(|&x|char::from(b'0'+x)).collect::<String>()));
            }}
        }
        variants.into_iter().min().ok_or("no variants".into())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn canonical_relabel(){
        let s="530070000600195000098000060800060003400803001700020006060000280000419005000080079";
        let a:Vec<u8>=s.bytes().map(|b|b-b'0').collect();
        let b:Vec<u8>=a.iter().rev().map(|&x|if x==0{0}else{10-x}).collect();
        assert_eq!(Puzzle::NumberPlacement{givens:a}.canonical().unwrap(),Puzzle::NumberPlacement{givens:b}.canonical().unwrap());
    }
    #[test]fn contradictory_counts(){
        let mut v=vec![0;81];v[0]=1;v[1]=1;
        let (a,b)=Puzzle::NumberPlacement{givens:v}.counts().unwrap();
        assert_eq!((a.count,b.count),(0,0));
    }
    #[test]fn sudoku_unique_and_ambiguous(){
        let s="530070000600195000098000060800060003400803001700020006060000280000419005000080079";
        let p=Puzzle::NumberPlacement{givens:s.bytes().map(|b|b-b'0').collect()};
        assert_eq!(p.certify().unwrap().solution.len(),81);
        let blank=Puzzle::NumberPlacement{givens:vec![0;81]};assert!(blank.certify().is_err());
    }
}

pub mod custom;
