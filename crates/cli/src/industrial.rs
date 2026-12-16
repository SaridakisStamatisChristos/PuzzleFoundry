//! Mixed premium editions use the native family-specific renderers.
use super::*;
pub fn book(dir:&str,title:&str,subtitle:&str,trim:&str,template:&str,out:&Path)->Result<(),String>{
    let trim=match trim{"6x9"=>render::pdf::Trim::SIX_NINE,"letter"=>render::pdf::Trim::LETTER,"8x10"=>render::pdf::Trim{width:576,height:720},_=>return Err("unknown trim".into())};
    if !matches!(template,"classic"|"gutter"){return Err("unknown book template".into());}
    let mut puzzles=vec![];let mut solutions=vec![];let mut keys=std::collections::HashSet::new();
    for (i,path) in pack_files(dir)?.iter().enumerate(){
        let raw:serde_json::Value=serde_json::from_slice(&fs::read(path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
        let key=raw["canonical"].as_str().ok_or("missing canonical")?;
        if !keys.insert(key.to_owned()){return Err("duplicate in edition".into());}
        for sol in [false,true]{
            let page=match raw["schema"].as_str(){
                Some("puzzlefoundry-nonogram-premium-v1")=>{let p=load_nonogram(path)?;render::nonogram::page(&p.puzzle.clues,&p.proof,sol,trim,i+1,p.quality.tier.name(),&p.art.theme)?},
                Some("puzzlefoundry-killer-v1")=>{let p=load_killer(path)?;render::killer::page(&p.puzzle,&p.proof,sol,trim,i+1,p.quality.tier.name())?},
                Some("puzzlefoundry-physical-v1")=>{let p=load_physical(path)?;render::premium::page(&p.spec,&p.puzzle.givens,&p.proof.solution,sol,trim,i+1)?},
                _=>{let p=load_premium(path)?;render::pdf::sudoku_edition_page(&p.entry.puzzle,sol,trim,i+1,p.quality.tier.name())?}
            };
            if sol{solutions.push(page);}else{puzzles.push(page);}
        }
    }
    let mut pages=vec![render::pdf::title_page(trim,title,subtitle)?];
    pages.extend(puzzles);
    pages.push(render::pdf::title_page(trim,"Solutions","Verified unique solutions in puzzle order.")?);
    pages.extend(solutions);
    if template=="gutter"{
        // Scale all vector marks inward, alternating the inner margin.
        for (i,p) in pages.iter_mut().enumerate(){
            let x=if i%2==0{trim.width as f64*0.055}else{trim.width as f64*0.025};
            let y=trim.height as f64*0.04;
            *p=format!("q 0.92 0 0 0.92 {x:.2} {y:.2} cm\n{p}\nQ");
        }
    }
    if pages.len()%2!=0{pages.push(String::new());}
    write_bytes(out,&render::pdf::document(trim,&pages)?)
}
