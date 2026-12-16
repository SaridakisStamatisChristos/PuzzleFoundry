use std::{fs,path::Path};
use genres::Puzzle;
mod qualify;
mod industrial;
fn load(path:&str)->Result<Puzzle,String>{
    let raw=fs::read_to_string(path).map_err(|e|e.to_string())?;
    let v:serde_json::Value=serde_json::from_str(&raw).map_err(|e|e.to_string())?;
    serde_json::from_value(v.get("puzzle").cloned().unwrap_or(v)).map_err(|e|e.to_string())
}
fn json<T:serde::Serialize>(v:&T)->Result<String,String>{serde_json::to_string_pretty(v).map_err(|e|e.to_string())}
fn number(s:&str)->Result<u64,String>{s.parse().map_err(|_|format!("invalid integer: {s}"))}
fn write_new(path:&Path,data:&str)->Result<(),String>{
    use std::io::Write;
    let mut f=fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(|e|format!("{}: {e}",path.display()))?;
    f.write_all(data.as_bytes()).map_err(|e|e.to_string())
}
fn write_bytes(path:&Path,data:&[u8])->Result<(),String>{
    use std::io::Write;
    let mut f=fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(|e|e.to_string())?;
    f.write_all(data).map_err(|e|e.to_string())
}
fn pack_files(dir:&str)->Result<Vec<std::path::PathBuf>,String>{
    let mut paths=Vec::new();
    for f in fs::read_dir(dir).map_err(|e|e.to_string())?{
        let f=f.map_err(|e|e.to_string())?;
        if f.file_type().map_err(|e|e.to_string())?.is_file()&&f.path().extension().is_some_and(|x|x=="json"){paths.push(f.path());}
    }
    paths.sort();if paths.is_empty()||paths.len()>1000{return Err("pack must have 1..1000 JSON files".into());}Ok(paths)
}
fn load_custom(path:&Path)->Result<generate::custom::CustomEntry,String>{
    let e=serde_json::from_slice(&fs::read(path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    generate::custom::verify_entry(&e)?;Ok(e)
}
fn load_physical(path:&Path)->Result<generate::premium::Entry,String>{
    let p=serde_json::from_slice(&fs::read(path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    generate::premium::verify(&p)?;Ok(p)
}
fn load_premium(path:&Path)->Result<generate::sudoku::Premium,String>{
    let p=serde_json::from_slice(&fs::read(path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    generate::sudoku::verify(&p)?;Ok(p)
}
fn load_nonogram(path:&Path)->Result<generate::nonogram::Premium,String>{
    let p=serde_json::from_slice(&fs::read(path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    generate::nonogram::verify(&p)?;Ok(p)
}
fn load_killer(path:&Path)->Result<generate::killer::Premium,String>{
    let p=serde_json::from_slice(&fs::read(path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    generate::killer::verify(&p)?;Ok(p)
}
fn run(a:&[String])->Result<(),String>{
    let a:Vec<_>=a.iter().map(String::as_str).collect();
    match a.as_slice(){
        ["book-industrial",dir,title,subtitle,trim,template,out]=>industrial::book(dir,title,subtitle,trim,template,Path::new(out))?,
        ["feed-premium",root,customer,date,source]=>{println!("{}",feed::deliver_premium(Path::new(root),customer,date,Path::new(source))?.display());}
        ["qualify",genre,seed,count,workers,dir]=>{
            qualify::run(genre,number(seed)?,usize::try_from(number(count)?).map_err(|_|"count overflow")?,usize::try_from(number(workers)?).map_err(|_|"workers overflow")?,Path::new(dir))?;
        }
        ["physical-premium",family,seed,count,budget,dir]|["physical-premium",family,seed,count,budget,dir,_]=>{
            let n=|s:&str|usize::try_from(number(s)?).map_err(|_|"integer overflow".to_string());
            let tier=a.get(6).copied().filter(|&t|t!="any");
            let(entries,report)=generate::premium::batch_tier(family,tier,number(seed)?,n(count)?,n(budget)?)?;
            let dir=Path::new(dir);fs::create_dir(dir).map_err(|e|e.to_string())?;
            for(i,e)in entries.iter().enumerate(){let name=format!("{:05}",i+1);
                write_new(&dir.join(format!("{name}.json")),&json(e)?)?;
                for(suffix,sol)in [("",false),("-solution",true)]{write_new(&dir.join(format!("{name}{suffix}.svg")),&render::premium::svg(&e.spec,&e.puzzle.givens,&e.proof.solution,sol)?)?;}
            }println!("{}",json(&report)?);
        }
        ["verify-physical",path]=>{load_physical(Path::new(path))?;println!("valid physical puzzle, checked proof and deduction trace");}
        ["physical-guide",path,out]=>write_new(Path::new(out),&generate::premium::guide(&load_physical(Path::new(path))?)?)?,
        ["pack-physical",dir,out]=>{
            let mut entries=vec![];let mut seen=std::collections::HashSet::new();
            for(i,path)in pack_files(dir)?.iter().enumerate(){
                let e=load_physical(path)?;if !seen.insert(e.canonical.clone()){return Err("duplicate physical puzzle".into());}
                let name=format!("{:05}",i+1);let trim=render::pdf::Trim::LETTER;
                entries.push((format!("{name}.json"),json(&e)?.into_bytes()));
                entries.push((format!("{name}-guide.md"),generate::premium::guide(&e)?.into_bytes()));
                for(suffix,sol)in [("",false),("-solution",true)]{
                    entries.push((format!("{name}{suffix}.svg"),render::premium::svg(&e.spec,&e.puzzle.givens,&e.proof.solution,sol)?.into_bytes()));
                    entries.push((format!("{name}{suffix}.pdf"),render::pdf::document(trim,&[render::premium::page(&e.spec,&e.puzzle.givens,&e.proof.solution,sol,trim,i+1)?])?));
                }
            }write_bytes(Path::new(out),&render::archive::zip(&entries)?)?;
        }
        ["book-physical",dir,title,out]=>{
            let trim=render::pdf::Trim::LETTER;let mut entries=vec![];let mut seen=std::collections::HashSet::new();
            for path in pack_files(dir)?{let e=load_physical(&path)?;if !seen.insert(e.canonical.clone()){return Err("duplicate physical puzzle".into());}entries.push(e);}
            entries.sort_by_key(|e|(e.trace.probes,e.trace.waves,e.canonical.clone()));
            let mut pages=vec![render::pdf::title_page(trim,title,"Independently checked logic puzzles.")?];
            for(i,e)in entries.iter().enumerate(){pages.push(render::premium::page(&e.spec,&e.puzzle.givens,&e.proof.solution,false,trim,i+1)?);}
            pages.push(render::pdf::title_page(trim,"Solutions","Complete verified solutions.")?);
            for(i,e)in entries.iter().enumerate(){pages.push(render::premium::page(&e.spec,&e.puzzle.givens,&e.proof.solution,true,trim,i+1)?);}
            write_bytes(Path::new(out),&render::pdf::document(trim,&pages)?)?;
        }
        ["sudoku-premium",tier,seed,count,budget,dir]=>{
            let tier=grade::SudokuTier::parse(tier)?;
            let n=|s:&str|usize::try_from(number(s)?).map_err(|_|"integer overflow".to_string());
            let (entries,report)=generate::sudoku::batch(tier,number(seed)?,n(count)?,n(budget)?)?;
            let dir=Path::new(dir);fs::create_dir(dir).map_err(|e|format!("output directory must be new: {e}"))?;
            for(i,e)in entries.iter().enumerate(){
                let name=format!("{:05}",i+1);
                write_new(&dir.join(format!("{name}.json")),&json(e)?)?;
                write_new(&dir.join(format!("{name}.svg")),&render::svg(&e.entry.puzzle,false)?)?;
                write_new(&dir.join(format!("{name}-solution.svg")),&render::svg(&e.entry.puzzle,true)?)?;
            }
            println!("{}",json(&report)?);
        }
        ["sudoku-guide",path,out]=>{
            let p=load_premium(Path::new(path))?;
            write_new(Path::new(out),&generate::sudoku::guide(&p)?)?;
        }
        ["pack-sudoku",dir,out]=>{
            let mut entries=vec![];let mut seen=std::collections::HashSet::new();
            for(i,path)in pack_files(dir)?.iter().enumerate(){
                let e=load_premium(path)?;
                if !seen.insert(e.entry.canonical.clone()){return Err("duplicate premium Sudoku".into());}
                let name=format!("{:05}",i+1);
                entries.push((format!("{name}.json"),json(&e)?.into_bytes()));
                entries.push((format!("{name}-guide.md"),generate::sudoku::guide(&e)?.into_bytes()));
                for(suffix,sol)in [("",false),("-solution",true)]{
                    entries.push((format!("{name}{suffix}.svg"),render::svg(&e.entry.puzzle,sol)?.into_bytes()));
                    let trim=render::pdf::Trim::SIX_NINE;
                    let page=render::pdf::sudoku_edition_page(&e.entry.puzzle,sol,trim,i+1,e.quality.tier.name())?;
                    entries.push((format!("{name}{suffix}.pdf"),render::pdf::document(trim,&[page])?));
                }
            }
            write_bytes(Path::new(out),&render::archive::zip(&entries)?)?;
        }
        ["book-sudoku",dir,title,trim,out]=>{
            let trim=match *trim{"6x9"=>render::pdf::Trim::SIX_NINE,"letter"=>render::pdf::Trim::LETTER,_=>return Err("unknown trim".into())};
            let mut puzzles=vec![];let mut seen=std::collections::HashSet::new();
            for path in pack_files(dir)?{
                let p=load_premium(&path)?;
                if !seen.insert(p.entry.canonical.clone()){return Err("duplicate premium Sudoku".into());}
                puzzles.push(p);
            }
            puzzles.sort_by_key(|e|(e.quality.tier,e.entry.grade.score,e.entry.canonical.clone()));
            let mut pages=vec![render::pdf::title_page(trim,title,"Classic Sudoku - five technique-based difficulty levels.")?,
                render::pdf::sudoku_instructions(trim)?];
            for(i,e)in puzzles.iter().enumerate(){pages.push(render::pdf::sudoku_edition_page(&e.entry.puzzle,false,trim,i+1,e.quality.tier.name())?);}
            pages.push(render::pdf::title_page(trim,"Solutions","All puzzles independently checked for a unique solution.")?);
            for(i,e)in puzzles.iter().enumerate(){pages.push(render::pdf::sudoku_edition_page(&e.entry.puzzle,true,trim,i+1,e.quality.tier.name())?);}
            write_bytes(Path::new(out),&render::pdf::document(trim,&pages)?)?;
        }
        ["verify-sudoku",path]=>{
            let p:generate::sudoku::Premium=serde_json::from_slice(&fs::read(path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
            generate::sudoku::verify(&p)?;println!("valid premium Sudoku, checked proof, trace and structural metrics");
        }
        ["sudoku-quality",path]=>{
            let p=load(path)?;let Puzzle::NumberPlacement{givens}=&p else{return Err("not Sudoku".into());};
            p.certify()?;println!("{}",json(&generate::sudoku::quality(givens,&grade::grade(&p)?)?)?);
        }
        ["nonogram-premium",theme,height,width,tier,seed,count,budget,dir]=>{
            let n=|s:&str|usize::try_from(number(s)?).map_err(|_|"integer overflow".to_string());
            let tier=if *tier=="any"{None}else{Some(generate::nonogram::Tier::parse(tier)?)};
            let(entries,report)=generate::nonogram::batch(theme,n(height)?,n(width)?,number(seed)?,tier,n(count)?,n(budget)?)?;
            let dir=Path::new(dir);fs::create_dir(dir).map_err(|e|format!("output directory must be new: {e}"))?;
            for(i,e)in entries.iter().enumerate(){
                let name=format!("{:05}",i+1);
                write_new(&dir.join(format!("{name}.json")),&json(e)?)?;
                for(suffix,sol)in [("",false),("-solution",true)]{
                    write_new(&dir.join(format!("{name}{suffix}.svg")),&render::nonogram::svg(&e.puzzle.clues,&e.proof,sol)?)?;
                }
            }
            println!("{}",json(&report)?);
        }
        ["verify-nonogram",path]=>{load_nonogram(Path::new(path))?;println!("valid premium Nonogram and independent deduction proof");}
        ["nonogram-guide",path,out]=>write_new(Path::new(out),&generate::nonogram::guide(&load_nonogram(Path::new(path))?)?)?,
        ["pack-nonogram",dir,out]=>{
            let mut entries=vec![];let mut seen=std::collections::HashSet::new();
            for(i,path)in pack_files(dir)?.iter().enumerate(){
                let p=load_nonogram(path)?;if !seen.insert(p.canonical.clone()){return Err("duplicate premium Nonogram".into());}
                let name=format!("{:05}",i+1);let clues=&p.puzzle.clues;let trim=render::nonogram::trim_for(clues);
                entries.push((format!("{name}.json"),json(&p)?.into_bytes()));
                entries.push((format!("{name}-guide.md"),generate::nonogram::guide(&p)?.into_bytes()));
                for(suffix,sol)in [("",false),("-solution",true)]{
                    entries.push((format!("{name}{suffix}.svg"),render::nonogram::svg(clues,&p.proof,sol)?.into_bytes()));
                    let page=render::nonogram::page(clues,&p.proof,sol,trim,i+1,p.quality.tier.name(),&p.art.theme)?;
                    entries.push((format!("{name}{suffix}.pdf"),render::pdf::document(trim,&[page])?));
                }
            }
            write_bytes(Path::new(out),&render::archive::zip(&entries)?)?;
        }
        ["book-nonogram",dir,title,trim,out]=>{
            let trim=match *trim{"6x9"=>render::pdf::Trim::SIX_NINE,"letter"=>render::pdf::Trim::LETTER,"large"=>render::pdf::Trim{width:864,height:1008},_=>return Err("unknown trim".into())};
            let mut entries=vec![];let mut seen=std::collections::HashSet::new();
            for path in pack_files(dir)?{let p=load_nonogram(&path)?;if !seen.insert(p.canonical.clone()){return Err("duplicate premium Nonogram".into());}entries.push(p);}
            entries.sort_by_key(|e|(e.quality.tier as u8,e.quality.score,e.canonical.clone()));
            let mut pages=vec![render::pdf::title_page(trim,title,"Fill the runs and reveal the hidden pictures.")?,render::nonogram::instructions(trim)];
            for(i,p)in entries.iter().enumerate(){pages.push(render::nonogram::page(&p.puzzle.clues,&p.proof,false,trim,i+1,p.quality.tier.name(),&p.art.theme)?);}
            pages.push(render::pdf::title_page(trim,"Solutions","The hidden pictures and completed grids.")?);
            for(i,p)in entries.iter().enumerate(){pages.push(render::nonogram::page(&p.puzzle.clues,&p.proof,true,trim,i+1,p.quality.tier.name(),&p.art.theme)?);}
            write_bytes(Path::new(out),&render::pdf::document(trim,&pages)?)?;
        }
        ["killer-premium",tier,seed,count,budget,dir]=>{
            let tier=generate::killer::Tier::parse(tier)?;
            let n=|s:&str|usize::try_from(number(s)?).map_err(|_|"integer overflow".to_string());
            let(entries,report)=generate::killer::batch(tier,number(seed)?,n(count)?,n(budget)?)?;
            let dir=Path::new(dir);fs::create_dir(dir).map_err(|e|format!("output directory must be new: {e}"))?;
            for(i,e)in entries.iter().enumerate(){
                let name=format!("{:05}",i+1);
                write_new(&dir.join(format!("{name}.json")),&json(e)?)?;
                for(suffix,sol)in [("",false),("-solution",true)]{write_new(&dir.join(format!("{name}{suffix}.svg")),&render::killer::svg(&e.puzzle,&e.proof,sol)?)?;}
            }println!("{}",json(&report)?);
        }
        ["verify-killer",path]=>{load_killer(Path::new(path))?;println!("valid cage-only Killer Sudoku, checked proof and deduction trace");}
        ["killer-guide",path,out]=>write_new(Path::new(out),&generate::killer::guide(&load_killer(Path::new(path))?)?)?,
        ["pack-killer",dir,out]=>{
            let mut entries=vec![];let mut seen=std::collections::HashSet::new();
            for(i,path)in pack_files(dir)?.iter().enumerate(){
                let p=load_killer(path)?;if !seen.insert(p.canonical.clone()){return Err("duplicate Killer Sudoku".into());}
                let name=format!("{:05}",i+1);let trim=render::pdf::Trim::SIX_NINE;
                entries.push((format!("{name}.json"),json(&p)?.into_bytes()));
                entries.push((format!("{name}-guide.md"),generate::killer::guide(&p)?.into_bytes()));
                for(suffix,sol)in [("",false),("-solution",true)]{
                    entries.push((format!("{name}{suffix}.svg"),render::killer::svg(&p.puzzle,&p.proof,sol)?.into_bytes()));
                    let page=render::killer::page(&p.puzzle,&p.proof,sol,trim,i+1,p.quality.tier.name())?;
                    entries.push((format!("{name}{suffix}.pdf"),render::pdf::document(trim,&[page])?));
                }
            }write_bytes(Path::new(out),&render::archive::zip(&entries)?)?;
        }
        ["book-killer",dir,title,trim,out]=>{
            let trim=match *trim{"6x9"=>render::pdf::Trim::SIX_NINE,"letter"=>render::pdf::Trim::LETTER,_=>return Err("unknown trim".into())};
            let mut entries=vec![];let mut seen=std::collections::HashSet::new();
            for path in pack_files(dir)?{let p=load_killer(&path)?;if !seen.insert(p.canonical.clone()){return Err("duplicate Killer Sudoku".into());}entries.push(p);}
            entries.sort_by_key(|e|(e.quality.tier,e.trace.steps.len(),e.canonical.clone()));
            let mut pages=vec![render::pdf::title_page(trim,title,"Cage-only Killer Sudoku. No digit givens.")?];
            for(i,p)in entries.iter().enumerate(){pages.push(render::killer::page(&p.puzzle,&p.proof,false,trim,i+1,p.quality.tier.name())?);}
            pages.push(render::pdf::title_page(trim,"Solutions","All puzzles have independently checked uniqueness proofs.")?);
            for(i,p)in entries.iter().enumerate(){pages.push(render::killer::page(&p.puzzle,&p.proof,true,trim,i+1,p.quality.tier.name())?);}
            write_bytes(Path::new(out),&render::pdf::document(trim,&pages)?)?;
        }
        ["generate",genre,seed,count,workers,dir]=>{
            let entries=generate::batch(genre,number(seed)?,usize::try_from(number(count)?).map_err(|_|"count overflow")?,usize::try_from(number(workers)?).map_err(|_|"workers overflow")?)?;
            let dir=Path::new(dir);fs::create_dir(dir).map_err(|e|format!("output directory must be new: {e}"))?;
            for (i,e) in entries.iter().enumerate(){
                let name=format!("{:05}",i+1);
                write_new(&dir.join(format!("{name}.json")),&json(e)?)?;
                write_new(&dir.join(format!("{name}.svg")),&render::svg(&e.puzzle,false)?)?;
                write_new(&dir.join(format!("{name}-solution.svg")),&render::svg(&e.puzzle,true)?)?;
            }
            println!("generated {} independently unique logic-solvable puzzles",entries.len());
        }
        ["canonical",path]=>println!("{}",load(path)?.canonical()?),
        ["verify",path]=>println!("{}",json(&load(path)?.certify()?)?),
        ["prove-cdcl",path,out]=>write_new(Path::new(out),&json(&load(path)?.prove_cdcl()?)?)?,
        ["prove",path,out]=>{
            let p=load(path)?;let cert=p.certify()?;let g=grade::grade(&p)?;
            write_new(Path::new(out),&json(&grade::prove(&p,cert.solution,&g)?)?)?;
        }
        ["check-published",path]=>{
            let record:serde_json::Value=serde_json::from_str(&fs::read_to_string(path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
            let proof:solver::sat::UniqueProof=serde_json::from_value(record.get("proof").cloned().ok_or("missing embedded proof")?).map_err(|e|e.to_string())?;
            let cert:genres::Certificate=serde_json::from_value(record.get("certificate").cloned().ok_or("missing certificate")?).map_err(|e|e.to_string())?;
            let puzzle=load(path)?;
            if cert.count!=1||cert.solution!=proof.solution{return Err("certificate/proof mismatch".into());}
            puzzle.verify_proof(&proof)?;
            if let Some(key)=record.get("canonical"){
                let key=key.as_str().ok_or("invalid canonical key")?;
                if key!=puzzle.canonical()?&&key!=puzzle.legacy_canonical()?{return Err("canonical key mismatch".into());}
            }
            let fresh=grade::grade(&puzzle)?;
            if !fresh.solved||fresh.trace.is_empty(){return Err("not logic-solvable".into());}
            if serde_json::to_value(&fresh).map_err(|e|e.to_string())?!=*record.get("grade").ok_or("missing grade")?{return Err("grading record mismatch".into());}
            println!("valid published puzzle and proof");
        }
        ["check-proof",path,proof]=>{
            let p:solver::sat::UniqueProof=serde_json::from_str(&fs::read_to_string(proof).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
            load(path)?.verify_proof(&p)?;
            println!("valid uniqueness proof");
        }
        ["grade",path]=>println!("{}",json(&grade::grade(&load(path)?)?)?),
        ["render",path,out]=>write_new(Path::new(out),&render::svg(&load(path)?,false)?)?,
        ["pdf",path,out]=>write_bytes(Path::new(out),&render::pdf::puzzle_pdf(&load(path)?,false)?)?,
        ["book",dir,title,trim,out]=>{
            let trim=match *trim{"6x9"=>render::pdf::Trim::SIX_NINE,"letter"=>render::pdf::Trim::LETTER,_=>return Err("trim must be 6x9 or letter".into())};
            let puzzles=pack_files(dir)?.iter().map(|p|load(p.to_str().ok_or("non-UTF8 path")?)).collect::<Result<Vec<_>,_>>()?;
            write_bytes(Path::new(out),&books::interior(title,&puzzles,trim)?)?;
        }
        ["pack",dir,out]=>{
            let mut entries=Vec::new();let mut seen=std::collections::HashSet::new();
            let mut verified=Vec::new();
            for p in pack_files(dir)?{
                let puzzle=load(p.to_str().ok_or("non-UTF8 path")?)?;
                let cert=puzzle.certify()?;let grade=grade::grade(&puzzle)?;let key=puzzle.canonical()?;
                if !grade.solved||grade.trace.is_empty()||!seen.insert(key.clone()){return Err("duplicate or trial-only puzzle".into());}
                let proof=grade::prove(&puzzle,cert.solution.clone(),&grade)?;
                puzzle.verify_proof(&proof)?;
                verified.push((grade.score,key,puzzle,cert,grade,proof));
            }
            verified.sort_by(|a,b|(&a.0,&a.1).cmp(&(&b.0,&b.1)));
            for(i,(_,key,puzzle,cert,grade,proof))in verified.into_iter().enumerate(){
                let name=format!("{:05}",i+1);
                entries.push((format!("{name}.json"),json(&serde_json::json!({"puzzle":puzzle,"certificate":cert,"grade":grade,"proof":proof,"canonical":key}))?.into_bytes()));
                entries.push((format!("{name}.svg"),render::svg(&puzzle,false)?.into_bytes()));
                entries.push((format!("{name}-solution.svg"),render::svg(&puzzle,true)?.into_bytes()));
                entries.push((format!("{name}.pdf"),render::pdf::puzzle_pdf(&puzzle,false)?));
                entries.push((format!("{name}-solution.pdf"),render::pdf::puzzle_pdf(&puzzle,true)?));
            }
            write_bytes(Path::new(out),&render::archive::zip(&entries)?)?;
        }
        ["reserve-purchase",root,id,records]=>{
            println!("{}",feed::reserve_purchase(Path::new(root),id,Path::new(records))?.display());
        }
        ["feed-custom",root,customer,date,path]=>{
            let e=load_custom(Path::new(path))?;
            println!("{}",feed::deliver_custom(Path::new(root),customer,date,&e)?.display());
        }
        ["feed",root,customer,date,path]=>{
            let e:generate::Entry=serde_json::from_str(&fs::read_to_string(path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
            println!("{}",feed::deliver(Path::new(root),customer,date,&e)?.display());
        }
        ["generate-variant-batch",name,seed,count,dir]=>{
            let entries=generate::custom::batch(name,number(seed)?,usize::try_from(number(count)?).map_err(|_|"count overflow")?)?;
            let dir=Path::new(dir);fs::create_dir(dir).map_err(|e|e.to_string())?;
            for(i,e)in entries.iter().enumerate(){write_new(&dir.join(format!("{:05}.json",i+1)),&json(e)?)?;}
        }
        ["render-custom",path,out]=>{
            let e=load_custom(Path::new(path))?;
            write_new(Path::new(out),&render::custom::svg(&e.puzzle,&e.proof,false)?)?;
        }
        ["pdf-custom",path,out]=>{
            let e=load_custom(Path::new(path))?;let trim=render::pdf::Trim::SIX_NINE;
            let pages=render::pdf::custom_pages(&e.puzzle,&e.proof,false,trim,1)?;
            write_bytes(Path::new(out),&render::pdf::document(trim,&pages)?)?;
        }
        ["pack-custom",dir,out]=>{
            let mut entries=Vec::new();let mut seen=std::collections::HashSet::new();
            let trim=render::pdf::Trim::SIX_NINE;
            for(i,p)in pack_files(dir)?.iter().enumerate(){
                let e=load_custom(p)?;
                if !seen.insert(e.canonical.clone()){return Err("duplicate custom puzzle".into());}
                let name=format!("{:05}",i+1);
                entries.push((format!("{name}.json"),json(&e)?.into_bytes()));
                for (suffix,sol) in [("",false),("-solution",true)]{
                    entries.push((format!("{name}{suffix}.svg"),render::custom::svg(&e.puzzle,&e.proof,sol)?.into_bytes()));
                    entries.push((format!("{name}{suffix}.pdf"),render::pdf::document(trim,&render::pdf::custom_pages(&e.puzzle,&e.proof,sol,trim,i+1)?)?));
                }
            }
            write_bytes(Path::new(out),&render::archive::zip(&entries)?)?;
        }
        ["book-custom",dir,title,trim,out]=>{
            let trim=match *trim{"6x9"=>render::pdf::Trim::SIX_NINE,"letter"=>render::pdf::Trim::LETTER,_=>return Err("unknown trim".into())};
            let mut entries=vec![];let mut seen=std::collections::HashSet::new();
            for p in pack_files(dir)?{let e=load_custom(&p)?;if !seen.insert(e.canonical.clone()){return Err("duplicate custom puzzle".into());}entries.push(e);}
            let mut pages=vec![render::pdf::title_page(trim,title,"Use the numbered grid and its accompanying rule pages.")?];
            for(i,e)in entries.iter().enumerate(){pages.extend(render::pdf::custom_pages(&e.puzzle,&e.proof,false,trim,i+1)?);}
            pages.push(render::pdf::title_page(trim,"Solutions","Check the grids against these answers.")?);
            for(i,e)in entries.iter().enumerate(){pages.extend(render::pdf::custom_pages(&e.puzzle,&e.proof,true,trim,i+1)?);}
            write_bytes(Path::new(out),&render::pdf::document(trim,&pages)?)?;
        }
        ["generate-variant",name,seed,out]=>{
            let e=generate::custom::preset(name,number(seed)?)?;
            write_new(Path::new(out),&json(&e)?)?;
        }
        ["generate-custom",path,width,height,seed,min_clues,out]=>{
            let m=rules::parse(&fs::read_to_string(path).map_err(|e|e.to_string())?)?;
            let n=|s:&str|usize::try_from(number(s)?).map_err(|_|"integer overflow".to_string());
            let e=generate::custom::generate(m,n(width)?,n(height)?,"custom",number(seed)?,n(min_clues)?)?;
            write_new(Path::new(out),&json(&e)?)?;
        }
        ["verify-custom",path]=>{
            load_custom(Path::new(path))?;
            println!("valid custom puzzle, uniqueness proof and deduction trace");
        }
        ["solve-rules",path]=>{
            let m=rules::parse(&fs::read_to_string(path).map_err(|e|e.to_string())?)?;
            println!("{}",json(&solver::count(&m,&vec![0;m.cells],2)?)?);
        }
        _=>return Err("usage: puzzlefoundry killer-premium TIER SEED COUNT BUDGET NEW_DIR | verify-killer FILE | killer-guide FILE NEW_MD | pack-killer DIR NEW_ZIP | book-killer DIR TITLE TRIM NEW_PDF | nonogram-premium THEME HEIGHT WIDTH TIER SEED COUNT BUDGET NEW_DIR | verify-nonogram FILE | nonogram-guide FILE NEW_MD | pack-nonogram DIR NEW_ZIP | book-nonogram DIR TITLE TRIM NEW_PDF | sudoku-premium TIER SEED COUNT BUDGET NEW_DIR | verify-sudoku FILE | sudoku-guide FILE NEW_MD | pack-sudoku DIR NEW_ZIP | book-sudoku DIR TITLE TRIM NEW_PDF | sudoku-quality FILE | physical-premium FAMILY SEED COUNT BUDGET NEW_DIR [TIER] | verify-physical FILE | physical-guide FILE NEW_MD | pack-physical DIR NEW_ZIP | book-physical DIR TITLE NEW_PDF | qualify number|picture SEED COUNT WORKERS NEW_DIR | generate number|picture SEED COUNT WORKERS NEW_DIR | verify FILE | prove FILE NEW_PROOF | prove-cdcl FILE NEW_PROOF | check-proof FILE PROOF | check-published FILE | grade FILE | render FILE NEW_SVG | pdf FILE NEW_PDF | book DIR TITLE 6x9|letter NEW_PDF | pack DIR NEW_ZIP | reserve-purchase ROOT ID RECORDS_DIR | feed-custom ROOT CUSTOMER YYYY-MM-DD FILE | feed ROOT CUSTOMER YYYY-MM-DD FILE | generate-variant NAME SEED NEW_JSON | generate-custom RULES WIDTH HEIGHT SEED MIN_CLUES NEW_JSON | generate-variant-batch NAME SEED COUNT NEW_DIR | render-custom FILE NEW_SVG | pdf-custom FILE NEW_PDF | pack-custom DIR NEW_ZIP | book-custom DIR TITLE TRIM NEW_PDF | verify-custom FILE | solve-rules FILE".into()),
    }Ok(())
}
fn main(){if let Err(e)=run(&std::env::args().skip(1).collect::<Vec<_>>()){eprintln!("{e}");std::process::exit(2);}}
