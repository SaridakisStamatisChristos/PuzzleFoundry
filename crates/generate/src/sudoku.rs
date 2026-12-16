//! Premium classic Sudoku: deterministic technique-targeted sampling, exact
//! uniqueness, independently checked proof and measurable clue geometry.
use crate::{Entry,Rng,sample_grid};
use grade::{SudokuTier,Grade};
use genres::Puzzle;
use serde::{Serialize,Deserialize};
use solver::sat::UniqueProof;
use std::collections::{BTreeMap,HashSet};
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Quality{
    pub schema:String,pub tier:SudokuTier,pub clues:usize,pub rotational_symmetry:bool,
    pub row_counts:[usize;9],pub column_counts:[usize;9],pub box_counts:[usize;9],
    pub redundant_single_clues:usize,pub redundant_rotational_orbits:usize,
    pub technique_counts:BTreeMap<String,usize>,pub longest_chain:usize,
    pub lower_tier_stalls:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Premium{
    #[serde(flatten)]pub entry:Entry,
    pub proof:UniqueProof,
    pub quality:Quality,
}
fn bounds(t:SudokuTier)->(usize,usize){
    match t{
        SudokuTier::Beginner=>(36,48),SudokuTier::Easy=>(30,42),SudokuTier::Medium=>(26,38),
        SudokuTier::Hard|SudokuTier::Expert=>(22,36),
    }
}
fn geometry(g:&[u8])->([usize;9],[usize;9],[usize;9]){
    let(mut rows,mut cols,mut boxes)=([0;9],[0;9],[0;9]);
    for(i,&v)in g.iter().enumerate(){if v!=0{rows[i/9]+=1;cols[i%9]+=1;boxes[3*(i/27)+(i%9)/3]+=1;}}
    (rows,cols,boxes)
}
fn balanced(g:&[u8])->bool{
    let(r,c,b)=geometry(g);
    r.iter().chain(&c).chain(&b).all(|&x|x>0)
}
pub fn quality(givens:&[u8],g:&Grade)->Result<Quality,String>{
    if givens.len()!=81||givens.iter().any(|&x|x>9){return Err("invalid Sudoku givens".into());}
    let tier=grade::sudoku_tier(g).ok_or("no solved technique tier")?;
    let clues=givens.iter().filter(|&&v|v!=0).count();
    let rotational_symmetry=(0..81).all(|i|(givens[i]==0)==(givens[80-i]==0));
    let(row_counts,column_counts,box_counts)=geometry(givens);
    let mut redundant_single_clues=0;let mut redundant_rotational_orbits=0;
    let mut work=givens.to_vec();
    for i in 0..81{if givens[i]!=0{
        work[i]=0;if solver::cover::count(&work,2)?.count==1{redundant_single_clues+=1;}work[i]=givens[i];
    }}
    for i in 0..41{
        let j=80-i;
        if givens[i]==0||givens[j]==0{continue;}
        work[i]=0;work[j]=0;
        if solver::cover::count(&work,2)?.count==1{redundant_rotational_orbits+=1;}
        work[i]=givens[i];work[j]=givens[j];
    }
    let mut technique_counts=BTreeMap::new();
    for s in &g.trace{*technique_counts.entry(s.technique.clone()).or_insert(0)+=1;}
    let longest_chain=g.trace.iter().map(|s|s.chain.len().saturating_sub(1)).max().unwrap_or(0);
    let lower_tier_stalls=match tier.previous(){Some(t)=>!grade::sudoku_solved_with_tier(givens,t)?,None=>true};
    Ok(Quality{schema:"puzzlefoundry-sudoku-quality-v1".into(),tier,clues,rotational_symmetry,row_counts,column_counts,box_counts,redundant_single_clues,redundant_rotational_orbits,technique_counts,longest_chain,lower_tier_stalls})
}
fn candidate(seed:u64,tier:SudokuTier)->Result<Option<(Puzzle,Grade)>,String>{
    let mut rng=Rng::new(seed);let mut givens=vec![0;81];
    if !sample_grid(&mut givens,&mut rng){return Err("grid sampling failed".into());}
    let(min,max)=bounds(tier);
    // Vary the target floor, rather than publishing identical clue counts.
    let floor=(min+(rng.next_u64()%5)as usize).min(max);
    let mut order:Vec<_>=(0..41).collect();rng.shuffle(&mut order);
    let mut clues=81;let mut accepted=None;
    for i in order{
        let j=80-i;let removed=if i==j{1}else{2};
        if clues-removed<floor{continue;}
        let(a,b)=(givens[i],givens[j]);givens[i]=0;givens[j]=0;
        if !balanced(&givens)||solver::cover::count(&givens,2)?.count!=1{givens[i]=a;givens[j]=b;continue;}
        let p=Puzzle::NumberPlacement{givens:givens.clone()};
        let g=grade::grade(&p)?;
        if let Some(t)=grade::sudoku_tier(&g){
            if t<=tier{
                clues-=removed;
                if t==tier&&clues<=max&&match tier.previous(){Some(low)=>!grade::sudoku_solved_with_tier(&givens,low)?,None=>true}{accepted=Some((p,g));}
                continue;
            }
        }
        givens[i]=a;givens[j]=b;
    }
    Ok(accepted)
}
fn certify(seed:u64,puzzle:Puzzle,g:Grade,tier:SudokuTier)->Result<Premium,String>{
    let cert=puzzle.certify()?;
    let Puzzle::NumberPlacement{givens}=&puzzle else{return Err("not Sudoku".into());};
    grade::verify_sudoku_trace(givens,&g,&cert.solution)?;
    let q=quality(givens,&g)?;
    if q.tier!=tier||!q.lower_tier_stalls||!q.rotational_symmetry||!balanced(givens){return Err("quality gate mismatch".into());}
    let proof=grade::prove(&puzzle,cert.solution.clone(),&g)?;
    puzzle.verify_proof(&proof)?;
    let canonical=puzzle.canonical()?;
    Ok(Premium{entry:Entry{seed,puzzle,certificate:cert,grade:g,canonical},proof,quality:q})
}
pub fn verify(p:&Premium)->Result<(),String>{
    let Puzzle::NumberPlacement{givens}=&p.entry.puzzle else{return Err("not Sudoku".into());};
    let cert=p.entry.puzzle.certify()?;
    if cert.count!=1||p.entry.certificate.count!=1||cert.solution!=p.entry.certificate.solution||cert.solution!=p.proof.solution{return Err("witness mismatch".into());}
    p.entry.puzzle.verify_proof(&p.proof)?;
    let fresh=grade::grade(&p.entry.puzzle)?;
    if fresh!=p.entry.grade{return Err("grade mismatch".into());}
    grade::verify_sudoku_trace(givens,&fresh,&cert.solution)?;
    let q=quality(givens,&fresh)?;
    let(min,max)=bounds(q.tier);
    if q!=p.quality||!q.lower_tier_stalls||!q.rotational_symmetry||!balanced(givens)||!(min..=max).contains(&q.clues)||p.entry.puzzle.canonical()?!=p.entry.canonical{return Err("premium quality mismatch".into());}
    Ok(())
}
#[derive(Debug,Serialize)]
pub struct BatchReport{
    pub tier:SudokuTier,pub attempted:usize,pub wrong_tier_or_shape:usize,pub duplicate:usize,pub proof_budget_rejected:usize,pub accepted:usize,
}
pub fn batch(tier:SudokuTier,seed:u64,count:usize,budget:usize)->Result<(Vec<Premium>,BatchReport),String>{
    if !(1..=1000).contains(&count)||!(count..=100_000).contains(&budget){return Err("invalid premium count/budget".into());}
    let mut result=vec![];let mut seen=HashSet::new();
    let mut report=BatchReport{tier,attempted:0,wrong_tier_or_shape:0,duplicate:0,proof_budget_rejected:0,accepted:0};
    for offset in 0..budget{
        report.attempted+=1;
        let s=seed.wrapping_add(offset as u64);
        let Some((p,g))=candidate(s,tier)? else{report.wrong_tier_or_shape+=1;continue;};
        let key=p.canonical()?;
        if seen.contains(&key){report.duplicate+=1;continue;}
        let premium=match certify(s,p,g,tier){
            Ok(p)=>p,
            Err(e) if e.contains("budget exhausted")||e.contains("proof budget")=>{report.proof_budget_rejected+=1;continue;},
            Err(e)=>return Err(format!("seed {s}: {e}")),
        };
        seen.insert(key);result.push(premium);report.accepted+=1;
        if result.len()==count{return Ok((result,report));}
    }
    Err(format!("target {} exhausted: {} of {} in {} candidates; {} proof-budget rejects",tier.name(),result.len(),count,budget,report.proof_budget_rejected))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn beginner_generation_and_tamper(){
        let(mut p,r)=batch(SudokuTier::Beginner,7,1,128).unwrap();
        assert_eq!(r.accepted,1);verify(&p[0]).unwrap();
        p[0].quality.clues+=1;assert!(verify(&p[0]).is_err());
    }
    #[test]fn reject_wrong_tier_and_trace(){
        let(mut p,_)=batch(SudokuTier::Easy,42,1,256).unwrap();
        verify(&p[0]).unwrap();
        p[0].entry.grade.trace[0].technique="alternating-chain".into();
        assert!(verify(&p[0]).is_err());
    }
}

pub fn guide(p:&Premium)->Result<String,String>{
    use std::fmt::Write as _;
    verify(p)?;
    let mut out=String::new();
    let coord=|i:usize|format!("R{}C{}",i/9+1,i%9+1);
    let literal=|n:i32|{
        let v=n.unsigned_abs()as usize-1;
        format!("{} {} {}",coord(v/9),if n>0{"="}else{"!="},v%9+1)
    };
    let _=writeln!(out,"# Sudoku - {}\n\n{} clues. Rotational symmetry. Unique solution.\n\n## Deduction guide\n\nR = row, C = column. Follow in order, updating pencil marks.",p.quality.tier.name(),p.quality.clues);
    for(i,s)in p.entry.grade.trace.iter().enumerate(){
        let reason=match s.technique.as_str(){
            "naked-single"=>"Only one candidate remains in this cell.",
            "hidden-single"=>"This digit has only one available position in a row, column or box.",
            "locked-candidate"=>"All positions for the digit in one unit lie in its intersection with another.",
            "naked-pair"|"naked-triple"|"naked-quad"=>"The selected cells exhaust an equally sized set of digits in their shared unit.",
            "hidden-pair"|"hidden-triple"|"hidden-quad"=>"The selected digits can occur only in this equally sized set of cells in their shared unit.",
            "x-wing"|"swordfish"|"jellyfish"=>"The digit's positions in the base lines exhaust the same number of cover lines.",
            "xy-wing"=>"Either candidate of the pivot forces the shared third digit in one wing.",
            "xyz-wing"=>"Either a wing or the pivot must contain the common digit.",
            "alternating-chain"=>"Following the signed candidate implications proves the starting assertion impossible.",
            _=>return Err("unknown deduction technique".into()),
        };
        let _=writeln!(out,"\n{}. **{}**: {} {} {}. {}",i+1,s.technique,coord(s.cell),if s.action==grade::Action::Assign{"="}else{"!="},s.value,reason);
        if !s.supporting_cells.is_empty(){
            let _=writeln!(out,"   Supporting cells: {}.",s.supporting_cells.iter().map(|&i|coord(i)).collect::<Vec<_>>().join(", "));
        }
        if !s.chain.is_empty(){
            let _=writeln!(out,"   Implication path: {}.",s.chain.iter().map(|&n|literal(n)).collect::<Vec<_>>().join(" -> "));
        }
    }
    out.push_str("\n## Completed grid\n\n");
    for row in p.proof.solution.chunks(9){
        let _=writeln!(out,"    {}",row.iter().map(u8::to_string).collect::<Vec<_>>().join(" "));
    }
    Ok(out)
}
