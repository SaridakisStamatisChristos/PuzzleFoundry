//! Deterministic deduction-only grading. Scores are heuristic, not calibrated solve times.
use genres::Puzzle;
use serde::{Serialize,Deserialize};
mod number;
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Action{Assign,Eliminate}
impl Default for Action{fn default()->Self{Self::Assign}}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Step{
    pub technique:String,pub cell:usize,pub value:u8,pub candidates:usize,
    #[serde(default)]pub action:Action,
    #[serde(default)]pub supporting_cells:Vec<usize>,
    /// Signed candidate literals along an implication path (1-based cell*9+digit).
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    pub chain:Vec<i32>,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Grade{pub solved:bool,pub score:u32,pub difficulty:String,pub trace:Vec<Step>}
pub fn grade(p:&Puzzle)->Result<Grade,String>{
    let mut trace=vec![];
    let solved=match p{
        Puzzle::NumberPlacement{givens}=>number::deduct(givens,&mut trace)?,
        Puzzle::PictureGrid{clues}=>{
            clues.validate()?;
            let n=clues.rows.len()*clues.cols.len();let mut remaining=n*2;let mut d=vec![3;n];
            if !solver::picture::deduct(clues,&mut d,|i,v|{
                trace.push(Step{technique:"line-overlap".into(),cell:i,value:v,candidates:remaining,action:Action::Assign,supporting_cells:vec![],chain:vec![]});
                remaining=remaining.saturating_sub(2);
            }){return Err("contradictory picture".into());}
            !d.contains(&3)
        }
    };
    let score=trace.iter().map(|s|match s.technique.as_str(){
        "hidden-single"=>3,"locked-candidate"=>5,"naked-pair"=>6,"naked-triple"=>9,"x-wing"=>15,"hidden-pair"=>6,"hidden-triple"=>9,"hidden-quad"|"naked-quad"=>12,"swordfish"=>20,"jellyfish"=>26,"xy-wing"=>18,"xyz-wing"=>22,"alternating-chain"=>35,_=>1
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

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum SudokuTier{Beginner,Easy,Medium,Hard,Expert}
impl SudokuTier{
    pub const ALL:[Self;5]=[Self::Beginner,Self::Easy,Self::Medium,Self::Hard,Self::Expert];
    pub fn parse(s:&str)->Result<Self,String>{match s{"beginner"=>Ok(Self::Beginner),"easy"=>Ok(Self::Easy),"medium"=>Ok(Self::Medium),"hard"=>Ok(Self::Hard),"expert"=>Ok(Self::Expert),_=>Err("unknown Sudoku tier".into())}}
    pub fn name(self)->&'static str{match self{Self::Beginner=>"beginner",Self::Easy=>"easy",Self::Medium=>"medium",Self::Hard=>"hard",Self::Expert=>"expert"}}
}
pub fn sudoku_tier(g:&Grade)->Option<SudokuTier>{
    if !g.solved||g.trace.is_empty(){return None;}
    g.trace.iter().map(|s|Some(match s.technique.as_str(){
        "naked-single"=>SudokuTier::Beginner,
        "hidden-single"=>SudokuTier::Easy,
        "locked-candidate"|"naked-pair"|"naked-triple"|"naked-quad"|"hidden-pair"|"hidden-triple"|"hidden-quad"=>SudokuTier::Medium,
        "x-wing"|"swordfish"|"jellyfish"|"xy-wing"|"xyz-wing"=>SudokuTier::Hard,
        "alternating-chain"=>SudokuTier::Expert,
        _=>return None,
    })).collect::<Option<Vec<_>>>()?.into_iter().max()
}
/// Independent prefix replay: every elimination must preserve the unique witness;
/// every signed implication must be justified by current domains.
pub fn verify_sudoku_trace(givens:&[u8],g:&Grade,solution:&[u8])->Result<(),String>{
    number::replay(givens,g,solution)
}

/// Legacy clue-removal acceptance, preserving v0.1 seeded generation.
pub fn legacy_sudoku_solved(givens:&[u8])->Result<bool,String>{number::deduct_legacy(givens,&mut vec![])}

impl SudokuTier{
    pub fn previous(self)->Option<Self>{
        match self{Self::Beginner=>None,Self::Easy=>Some(Self::Beginner),Self::Medium=>Some(Self::Easy),Self::Hard=>Some(Self::Medium),Self::Expert=>Some(Self::Hard)}
    }
}
/// An independent deterministic technique-limited pass, with simpler sets
/// before fish. This tests lower-tier solvability, not all conceivable paths.
pub fn sudoku_solved_with_tier(givens:&[u8],tier:SudokuTier)->Result<bool,String>{number::limited(givens,tier)}
