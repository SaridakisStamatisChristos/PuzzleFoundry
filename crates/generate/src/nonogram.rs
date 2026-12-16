//! Seeded, procedural silhouette generator and proof-gated editorial selection.
use crate::Rng;
use solver::{nonogram as logic,picture::Picture};
use serde::{Serialize,Deserialize};
use std::collections::{BTreeMap,HashSet};
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Tier{Beginner,Easy,Medium,Hard,Expert}
impl Tier{
    pub const ALL:[Self;5]=[Self::Beginner,Self::Easy,Self::Medium,Self::Hard,Self::Expert];
    pub fn parse(s:&str)->Result<Self,String>{match s{"beginner"=>Ok(Self::Beginner),"easy"=>Ok(Self::Easy),"medium"=>Ok(Self::Medium),"hard"=>Ok(Self::Hard),"expert"=>Ok(Self::Expert),_=>Err("unknown Nonogram tier".into())}}
    pub fn name(self)->&'static str{match self{Self::Beginner=>"beginner",Self::Easy=>"easy",Self::Medium=>"medium",Self::Hard=>"hard",Self::Expert=>"expert"}}
}
// Two search-discovered abstract artwork seeds. These are explicit
// curated starting images, not a pre-generated catalogue or a hidden fallback.
// Each varied candidate must independently satisfy the same expert gates.
pub const EXPERT_THEMES:[&str;2]=["abstract-orb","abstract-mosaic"];
const ORB:&str=concat!("0000010000","1001110000","0110111100","0111111100","0111111000","0111110100","0111111100","0011111000","0000000010","0000000010");
const MOSAIC:&str=concat!("0010100000","0011110010","0111001110","0111001110","1110111100","0011111100","0011110010","0011110010","0111001110","0001000000");
fn expert_theme(theme:&str)->bool{EXPERT_THEMES.contains(&theme)}
pub const THEMES:[&str;12]=["cat","fish","butterfly","sailboat","rocket","car","house","tree","mountain","heart","diamond","mushroom"];
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Art{pub theme:String,pub template:Vec<u8>,pub changed_pixels:usize}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Quality{
    pub tier:Tier,pub filled:usize,pub density_per_mille:usize,pub components:usize,pub isolated_pixels:usize,
    pub largest_component:usize,pub bounding_box:[usize;4],pub mirror_agreement_per_mille:usize,
    pub template_agreement_per_mille:usize,pub waves:usize,pub probes:usize,
    pub techniques:BTreeMap<String,usize>,pub score:u32,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct PuzzleRecord{pub genre:String,pub clues:Picture}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Premium{
    pub schema:String,pub seed:u64,pub puzzle:PuzzleRecord,pub proof_format:String,
    pub proof:logic::Trace,pub art:Art,pub quality:Quality,pub canonical:String,
    // Preserve independent SAT/RUP evidence where the original solver's
    // dimension budget applies. Larger boards use the checked deduction proof.
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub sat_proof:Option<solver::sat::UniqueProof>,
}
fn inside_ellipse(x:f64,y:f64,cx:f64,cy:f64,rx:f64,ry:f64)->bool{
    ((x-cx)/rx).powi(2)+((y-cy)/ry).powi(2)<=1.0
}
fn rect(x:f64,y:f64,a:f64,b:f64,c:f64,d:f64)->bool{x>=a&&x<=c&&y>=b&&y<=d}
fn tri(x:f64,y:f64,a:(f64,f64),b:(f64,f64),c:(f64,f64))->bool{
    let cross=|p:(f64,f64),q:(f64,f64)|(q.0-p.0)*(y-p.1)-(q.1-p.1)*(x-p.0);
    let(u,v,w)=(cross(a,b),cross(b,c),cross(c,a));(u>=0.0&&v>=0.0&&w>=0.0)||(u<=0.0&&v<=0.0&&w<=0.0)
}
fn shape(theme:&str,x:f64,y:f64)->bool{
    let e=|a,b,c,d|inside_ellipse(x,y,a,b,c,d);
    let r=|a,b,c,d|rect(x,y,a,b,c,d);
    let t=|a,b,c|tri(x,y,a,b,c);
    match theme{
        "cat"=>e(0.50,0.53,0.34,0.29)||t((0.18,0.43),(0.20,0.10),(0.45,0.35))||t((0.55,0.35),(0.80,0.10),(0.82,0.43)),
        "fish"=>e(0.44,0.50,0.29,0.26)||t((0.62,0.50),(0.89,0.22),(0.89,0.78)),
        "butterfly"=>e(0.30,0.34,0.20,0.25)||e(0.70,0.34,0.20,0.25)||e(0.32,0.68,0.18,0.19)||e(0.68,0.68,0.18,0.19)||r(0.46,0.20,0.54,0.88),
        "sailboat"=>t((0.47,0.10),(0.12,0.67),(0.47,0.67))||t((0.53,0.22),(0.53,0.67),(0.85,0.67))||r(0.48,0.12,0.52,0.76)||t((0.08,0.72),(0.92,0.72),(0.75,0.91))||t((0.08,0.72),(0.75,0.91),(0.25,0.91)),
        "rocket"=>e(0.50,0.40,0.19,0.32)||r(0.33,0.31,0.67,0.67)||t((0.34,0.53),(0.12,0.79),(0.34,0.79))||t((0.66,0.53),(0.88,0.79),(0.66,0.79))||t((0.40,0.73),(0.60,0.73),(0.50,0.94)),
        "car"=>r(0.10,0.48,0.90,0.70)||t((0.24,0.48),(0.38,0.25),(0.68,0.48))||t((0.38,0.25),(0.60,0.25),(0.68,0.48))||e(0.27,0.74,0.12,0.12)||e(0.73,0.74,0.12,0.12),
        "house"=>r(0.23,0.44,0.77,0.87)||t((0.10,0.47),(0.50,0.08),(0.90,0.47))||r(0.66,0.14,0.76,0.35),
        "tree"=>t((0.50,0.06),(0.17,0.48),(0.83,0.48))||t((0.50,0.25),(0.10,0.70),(0.90,0.70))||r(0.43,0.68,0.57,0.91),
        "mountain"=>t((0.04,0.85),(0.36,0.20),(0.66,0.85))||t((0.38,0.85),(0.69,0.09),(0.96,0.85)),
        "heart"=>(e(0.33,0.35,0.23,0.23)||e(0.67,0.35,0.23,0.23)||t((0.10,0.36),(0.90,0.36),(0.50,0.92))),
        "diamond"=>(x-0.50).abs()+(y-0.50).abs()<=0.43,
        "mushroom"=>e(0.50,0.36,0.38,0.27)||r(0.37,0.45,0.63,0.88),
        _=>false,
    }
}
pub fn artwork(theme:&str,h:usize,w:usize,seed:u64)->Result<Vec<u8>,String>{
    if expert_theme(theme){
        if h!=10||w!=10{return Err("abstract expert seeds require 10x10".into());}
        let source=if theme=="abstract-orb"{ORB}else{MOSAIC};
        return Ok(source.bytes().map(|b|b-b'0').collect());
    }
    if !THEMES.contains(&theme)||!(5..=50).contains(&h)||!(5..=50).contains(&w){return Err("invalid artwork theme or dimensions".into());}
    let mut rng=Rng::new(seed);
    let dx=(rng.next_u64()%9)as f64/100.0-0.04;let dy=(rng.next_u64()%9)as f64/100.0-0.04;
    let sx=0.84+(rng.next_u64()%19)as f64/100.0;let sy=0.84+(rng.next_u64()%19)as f64/100.0;
    let flip=rng.next_u64()%2==0;
    Ok((0..h*w).map(|i|{
        let mut x=((i%w)as f64+0.5)/w as f64;let y=((i/w)as f64+0.5)/h as f64;
        if flip{x=1.0-x;}
        u8::from(shape(theme,(x-0.5-dx)/sx+0.5,(y-0.5-dy)/sy+0.5))
    }).collect())
}
fn metrics(h:usize,w:usize,bits:&[u8])->(usize,usize,usize,[usize;4],usize){
    let mut seen=vec![false;bits.len()];let mut components=0;let mut isolated=0;let mut largest=0;
    let(mut left,mut top,mut right,mut bottom)=(w,h,0,0);let mut agreement=0;
    for i in 0..bits.len(){
        let(r,c)=(i/w,i%w);if bits[i]==bits[r*w+w-1-c]{agreement+=1;}
        if bits[i]==0{continue;}
        left=left.min(c);right=right.max(c);top=top.min(r);bottom=bottom.max(r);
        if seen[i]{continue;}
        components+=1;let mut q=vec![i];seen[i]=true;let mut k=0;
        while k<q.len(){
            let j=q[k];k+=1;let(r,c)=(j/w,j%w);
            for z in [(r>0).then(||j-w),(r+1<h).then(||j+w),(c>0).then(||j-1),(c+1<w).then(||j+1)].into_iter().flatten(){
                if bits[z]==1&&!seen[z]{seen[z]=true;q.push(z);}
            }
        }
        largest=largest.max(q.len());if q.len()==1{isolated+=1;}
    }
    (components,isolated,largest,[left,top,right,bottom],agreement)
}
pub fn canonical(h:usize,w:usize,bits:&[u8])->String{
    let mut keys=vec![];
    for transpose in [false,true]{
        let(hh,ww)=if transpose{(w,h)}else{(h,w)};
        for flip_y in [false,true]{for flip_x in [false,true]{
            let mut s=format!("nonogram-v1:{hh}:{ww}:");
            for r in 0..hh{for c in 0..ww{
                let a=if flip_y{hh-1-r}else{r};let b=if flip_x{ww-1-c}else{c};
                let(y,x)=if transpose{(b,a)}else{(a,b)};
                s.push(char::from(b'0'+bits[y*w+x]));
            }}keys.push(s);
        }}
    }keys.into_iter().min().unwrap()
}
fn orbit_distance(h:usize,w:usize,a:&[u8],b:&[u8])->usize{
    let mut best=h*w;
    for transpose in [false,true]{
        if transpose&&h!=w{continue;}
        for fy in [false,true]{for fx in [false,true]{
            let mut dist=0;
            for r in 0..h{for c in 0..w{
                let y=if fy{h-1-r}else{r};let x=if fx{w-1-c}else{c};
                let(y,x)=if transpose{(x,y)}else{(y,x)};
                dist+=usize::from(a[r*w+c]!=b[y*w+x]);
            }}
            best=best.min(dist);
        }}
    }best
}
fn tier(t:&logic::Trace)->Option<Tier>{
    if !t.solved{return None;}
    if t.steps.iter().any(|s|matches!(s.method,logic::Method::Consensus|logic::Method::NestedContradiction)||s.method==logic::Method::Contradiction&&s.conditional_rounds>logic::HARD_ROUNDS){Some(Tier::Expert)}
    else if t.steps.iter().any(|s|s.method==logic::Method::Contradiction){Some(Tier::Hard)}
    else if t.waves<=2{Some(Tier::Beginner)}
    else if t.waves<=4{Some(Tier::Easy)}
    else{Some(Tier::Medium)}
}
fn quality(h:usize,w:usize,art:&Art,t:&logic::Trace)->Result<Quality,String>{
    let bits=&t.solution;let n=h*w;
    if bits.len()!=n||art.template.len()!=n{return Err("invalid art".into());}
    let filled=bits.iter().filter(|&&v|v==1).count();
    let (components,isolated_pixels,largest_component,bounding_box,mirror)=metrics(h,w,bits);
    let agreement=bits.iter().zip(&art.template).filter(|(a,b)|a==b).count();
    if art.changed_pixels!=n-agreement{return Err("art change count mismatch".into());}
    let mut techniques=BTreeMap::new();
    for s in &t.steps{
        let method=match s.method{logic::Method::Line=>"line",logic::Method::Contradiction=>"contradiction",logic::Method::Consensus=>"consensus",logic::Method::NestedContradiction=>"nested_contradiction"};
        *techniques.entry(method.into()).or_insert(0)+=s.assignments.len();
    }
    let score=(t.waves*10+t.probes+techniques.get("contradiction").copied().unwrap_or(0)*15+techniques.get("consensus").copied().unwrap_or(0)*25+techniques.get("nested_contradiction").copied().unwrap_or(0)*40+t.nested_probes)as u32;
    Ok(Quality{tier:tier(t).ok_or("unfinished deductions")?,filled,density_per_mille:filled*1000/n,components,isolated_pixels,largest_component,bounding_box,mirror_agreement_per_mille:mirror*1000/n,template_agreement_per_mille:agreement*1000/n,waves:t.waves,probes:t.probes,techniques,score})
}
fn shape_ok(h:usize,w:usize,bits:&[u8],template:&[u8])->bool{
    let n=h*w;let filled=bits.iter().filter(|&&v|v==1).count();if filled*100<n*15||filled*100>n*75{return false;}
    let (c,i,l,b,_)=metrics(h,w,bits);
    c<=3&&i<=1&&l*100>=filled*80&&b[2]-b[0]+1>=w/2&&b[3]-b[1]+1>=h/2&&bits.iter().zip(template).filter(|(a,b)|a!=b).count()*100<=n*12
}
fn perturb(h:usize,w:usize,template:&[u8],seed:u64,strength:usize)->Vec<u8>{
    let mut rng=Rng::new(seed^0x517cc1b727220a95);let mut out=template.to_vec();
    for _ in 0..strength{
        let mut border=vec![];
        for i in 0..out.len(){
            let(r,c)=(i/w,i%w);
            if r==0||c==0||r+1==h||c+1==w{continue;}
            if [i-1,i+1,i-w,i+w].iter().any(|&j|out[j]!=out[i]){border.push(i);}
        }
        if border.is_empty(){break;}
        let i=border[(rng.next_u64()%border.len()as u64)as usize];out[i]^=1;
    }out
}
fn candidate(theme:&str,h:usize,w:usize,seed:u64,target:Option<Tier>)->Result<Option<Premium>,String>{
    let template=artwork(theme,h,w,seed)?;
    let max=(h*w*12/100).max(1);
    let strength=match target{Some(Tier::Beginner)=>0,Some(Tier::Easy)=>seed as usize%(max/3+1),_=>seed as usize%(max+1)};
    let bits=if expert_theme(theme){
        // Vary interior and boundary pixels around a structurally difficult
        // seed, unlike the boundary-only silhouette mutation. The zero-edit
        // case is allowed, but duplicate keys are always rejected.
        let mut rng=Rng::new(seed^0x2d358dccaa6c78a5);let mut out=template.clone();
        let edits=(seed/2%7)as usize;
        let mut ids:Vec<_>=(0..h*w).collect();rng.shuffle(&mut ids);
        for i in ids.into_iter().take(edits){out[i]^=1;}
        out
    }else{perturb(h,w,&template,seed,strength)};
    if !shape_ok(h,w,&bits,&template){return Ok(None);}
    let p=logic::from_cells(h,w,&bits)?;
    let level=match target{Some(Tier::Beginner|Tier::Easy|Tier::Medium)=>0,Some(Tier::Hard)=>1,_=>2};
    let t=logic::deduce(&p,level)?;
    if !t.solved||t.solution!=bits||target.is_some_and(|x|tier(&t)!=Some(x)){return Ok(None);}
    // Higher difficulty cannot be obtained just by selecting a different
    // deduction order: re-run the lower capability and require a stall.
    if tier(&t)==Some(Tier::Expert)&&logic::deduce(&p,1)?.solved{return Ok(None);}
    logic::verify(&p,&t)?;
    let art=Art{theme:theme.into(),changed_pixels:bits.iter().zip(&template).filter(|(a,b)|a!=b).count(),template};
    let q=quality(h,w,&art,&t)?;
    let sat_proof=if h<=12&&w<=12{
        let f=solver::sat::picture_block(&p,&bits)?;
        match solver::sat::prove_blocked_cdcl(&f,bits.clone()){
            Ok(pr)=>Some(pr),
            Err(e) if e.contains("budget")=>return Ok(None),
            Err(e)=>return Err(e),
        }
    }else{None};
    Ok(Some(Premium{schema:"puzzlefoundry-nonogram-premium-v1".into(),seed,puzzle:PuzzleRecord{genre:"picture_grid".into(),clues:p},proof_format:"independent-run-deduction-v1".into(),proof:t,art,quality:q,canonical:canonical(h,w,&bits),sat_proof}))
}
pub fn verify(e:&Premium)->Result<(),String>{
    if e.schema!="puzzlefoundry-nonogram-premium-v1"||e.proof_format!="independent-run-deduction-v1"||e.puzzle.genre!="picture_grid"{return Err("unknown premium schema".into());}
    let p=&e.puzzle.clues;let(h,w)=(p.rows.len(),p.cols.len());
    logic::verify(p,&e.proof)?;
    if e.art.template!=artwork(&e.art.theme,h,w,e.seed)?||!shape_ok(h,w,&e.proof.solution,&e.art.template){return Err("art quality gate failed".into());}
    let q=quality(h,w,&e.art,&e.proof)?;
    let level=match q.tier{Tier::Beginner|Tier::Easy|Tier::Medium=>0,Tier::Hard=>1,Tier::Expert=>2};
    if q!=e.quality||logic::deduce(p,level)?!=e.proof||canonical(h,w,&e.proof.solution)!=e.canonical{return Err("quality or deduction mismatch".into());}
    if q.tier==Tier::Expert&&logic::deduce(p,1)?.solved{return Err("expert solvable by lower level".into());}
    if h<=12&&w<=12{
        let pr=e.sat_proof.as_ref().ok_or("missing small-board SAT proof")?;
        if pr.solution!=e.proof.solution{return Err("SAT witness mismatch".into());}
        solver::sat::verify_unique(&solver::sat::picture_block(p,&pr.solution)?,pr)?;
    }else if e.sat_proof.is_some(){return Err("unsupported large SAT proof".into());}
    Ok(())
}
#[derive(Debug,Serialize)]
pub struct Report{pub attempted:usize,pub rejected:usize,pub duplicates:usize,pub accepted:usize}
pub fn batch(theme:&str,h:usize,w:usize,seed:u64,target:Option<Tier>,count:usize,budget:usize)->Result<(Vec<Premium>,Report),String>{
    if (theme!="mixed"&&!THEMES.contains(&theme)&&!expert_theme(theme))||expert_theme(theme)&&(h!=10||w!=10)||!(5..=50).contains(&h)||!(5..=50).contains(&w)||!(1..=1000).contains(&count)||!(count..=100_000).contains(&budget){return Err("invalid Nonogram generation request".into());}
    let mut r=Report{attempted:0,rejected:0,duplicates:0,accepted:0};let mut out=vec![];let mut seen=HashSet::new();
    for i in 0..budget{
        r.attempted+=1;let s=seed.wrapping_add(i as u64);
        let motif=if theme=="mixed"{
            if target==Some(Tier::Expert)&&h==10&&w==10&&i%4!=3{EXPERT_THEMES[(s%2)as usize]}
            else{THEMES[(s%THEMES.len()as u64)as usize]}
        }else{theme};
        let Some(e)=candidate(motif,h,w,s,target)?else{r.rejected+=1;continue;};
        if !seen.insert(e.canonical.clone()){r.duplicates+=1;continue;}
        // For expert editions, reject near copies even when their exact D4
        // keys differ. Compare in all orientations, not just stored layout.
        if target==Some(Tier::Expert)&&out.iter().any(|old:&Premium|orbit_distance(h,w,&old.proof.solution,&e.proof.solution)<3){
            r.duplicates+=1;continue;
        }
        verify(&e)?;out.push(e);r.accepted+=1;
        if out.len()==count{return Ok((out,r));}
    }
    Err(format!("only {} of {} accepted after {} candidates for {}",out.len(),count,budget,target.map(Tier::name).unwrap_or("any")))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn expert_seed_regressions(){
        for theme in EXPERT_THEMES{
            let bits=artwork(theme,10,10,0).unwrap();
            let p=logic::from_cells(10,10,&bits).unwrap();
            assert!(shape_ok(10,10,&bits,&bits));
            assert!(!logic::deduce(&p,1).unwrap().solved);
            let trace=logic::deduce(&p,2).unwrap();
            assert_eq!(trace.solution,bits);assert_eq!(tier(&trace),Some(Tier::Expert));
            logic::verify(&p,&trace).unwrap();
        }
    }
    #[test]fn procedural_and_replay(){
        for n in [5,15,50]{for theme in THEMES{
            let a=artwork(theme,n,n,7).unwrap();assert_eq!(a,artwork(theme,n,n,7).unwrap());assert_eq!(a.len(),n*n);
            assert!(a.contains(&1)&&a.contains(&0));
        }}
        let(mut p,_)=batch("mixed",10,10,7,None,2,128).unwrap();
        verify(&p[0]).unwrap();p[0].quality.score+=1;assert!(verify(&p[0]).is_err());
    }
}

pub fn guide(e:&Premium)->Result<String,String>{
    use std::fmt::Write as _;
    verify(e)?;
    let w=e.puzzle.clues.cols.len();let h=e.puzzle.clues.rows.len();
    let mut out=format!("# Nonogram - {} x {} - {}\n\n## Deduction guide\n\nCoordinates use row then column. Filled = black, empty = white.\n",w,h,e.quality.tier.name());
    let coord=|i:usize|format!("R{}C{}",i/w+1,i%w+1);
    for(i,s)in e.proof.steps.iter().enumerate(){
        let _=write!(out,"\n{}. Wave {}: ",i+1,s.wave);
        match s.method{
            logic::Method::Line=>{let _=write!(out,"{} {}: all legal run placements agree on",if s.vertical{"Column"}else{"Row"},s.line+1);}
            logic::Method::Contradiction=>{let _=write!(out,"Assume {} is {}. Exact line deductions create a contradiction after {} sweeps, so force",coord(s.pivot.unwrap()),if s.rejected==Some(2){"filled"}else{"empty"},s.conditional_rounds);}
            logic::Method::Consensus=>{let _=write!(out,"Both alternatives for {} imply the same cells after line deductions: ",coord(s.pivot.unwrap()));}
            logic::Method::NestedContradiction=>{let _=write!(out,"Assume {} is {}. Both alternatives for {} then contradict the clues, so force",coord(s.pivot.unwrap()),if s.rejected==Some(2){"filled"}else{"empty"},coord(s.nested_pivot.unwrap()));}
        }
        let _=writeln!(out," {}.",s.assignments.iter().map(|&(i,v)|format!("{}={}",coord(i),if v==2{"filled"}else{"empty"})).collect::<Vec<_>>().join(", "));
    }
    let _=writeln!(out,"\n## Revealed picture: {}\n",e.art.theme);
    for row in e.proof.solution.chunks(w){let _=writeln!(out,"    {}",row.iter().map(|&v|if v==1{'#'}else{'.'}).collect::<String>());}
    Ok(out)
}
