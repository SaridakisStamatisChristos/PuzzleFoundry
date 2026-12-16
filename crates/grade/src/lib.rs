//! Deterministic deduction-only grading. Scores are heuristic, not calibrated solve times.
use genres::Puzzle;
use serde::{Serialize,Deserialize};
mod number;
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Action{Assign,Eliminate}
impl Default for Action{fn default()->Self{Self::Assign}}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Step{
    pub technique:String,pub cell:usize,pub value:u8,pub candidates:usize,
    #[serde(default)]pub action:Action,
    #[serde(default)]pub supporting_cells:Vec<usize>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Grade{pub solved:bool,pub score:u32,pub difficulty:String,pub trace:Vec<Step>}
pub fn grade(p:&Puzzle)->Result<Grade,String>{
    let mut trace=vec![];
    let solved=match p{
        Puzzle::NumberPlacement{givens}=>number::deduct(givens,&mut trace)?,
        Puzzle::PictureGrid{clues}=>{
            clues.validate()?;
            let n=clues.rows.len()*clues.cols.len();let mut remaining=n*2;let mut d=vec![3;n];
            if !solver::picture::deduct(clues,&mut d,|i,v|{
                trace.push(Step{technique:"line-overlap".into(),cell:i,value:v,candidates:remaining,action:Action::Assign,supporting_cells:vec![]});
                remaining=remaining.saturating_sub(2);
            }){return Err("contradictory picture".into());}
            !d.contains(&3)
        }
    };
    let score=trace.iter().map(|s|match s.technique.as_str(){
        "hidden-single"=>3,"locked-candidate"=>5,"naked-pair"=>6,"naked-triple"=>9,"x-wing"=>15,_=>1
    }).sum::<u32>();
    let difficulty=if !solved{"requires_trial"}else if score<40{"easy"}else if score<80{"medium"}else if score<140{"hard"}else if score<220{"expert"}else{"fiendish"};
    Ok(Grade{solved,score,difficulty:difficulty.into(),trace})
}

/// Fresh grader deductions are optimization hints, never trusted proof steps.
pub fn prove(p:&Puzzle,solution:Vec<u8>,g:&Grade)->Result<solver::sat::UniqueProof,String>{
    match p{
        Puzzle::NumberPlacement{givens} if g.solved=>{
            let mut hints=Vec::with_capacity(g.trace.len());
            for s in &g.trace{
                if s.cell>=81||!(1..=9).contains(&s.value){return Err("invalid number proof hint".into());}
                let l=(9*s.cell+s.value as usize)as i32;
                hints.push(if s.action==Action::Assign{l}else{-l});
            }
            solver::sat::guided::finite_guided(&rules::sudoku_model(),givens,solution,&hints)
        }
        _=>p.prove_witness(solution),
    }
}
