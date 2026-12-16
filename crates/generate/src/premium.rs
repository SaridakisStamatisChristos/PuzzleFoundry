//! Physical puzzle generators with a conservative uniqueness certificate:
//! the local-rule relaxation must itself have exactly one solution, and
//! the witness must satisfy the full physical constraints. No topology axiom
//! is assumed in the certificate. No hidden givens are introduced.
use crate::Rng;
use rules::{premium::{self as p,Spec,Run,Cage},Model,Rule};
use genres::custom::CustomPuzzle;
use serde::{Serialize,Deserialize};
use std::collections::{BTreeMap,HashSet};
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Step{pub rule:Option<usize>,pub pivot:Option<(usize,u8)>,pub removed:Vec<(usize,u8)>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Trace{pub steps:Vec<Step>,pub solution:Vec<u8>,pub waves:usize,pub probes:usize}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Quality{pub tier:String,pub active_cells:usize,pub visible_givens:usize,pub rule_count:usize,pub deduction_steps:usize,pub conditional_steps:usize,pub waves:usize}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Entry{pub schema:String,pub seed:u64,pub spec:Spec,pub puzzle:CustomPuzzle,pub proof:solver::sat::UniqueProof,pub trace:Trace,pub canonical:String,pub quality:Quality}
pub const FAMILIES:[&str;9]=["kakuro","cross-sums","arithmetic","star-battle","battleships","bridges","slitherlink","knight-path","king-path"];
fn diff(a:&[u32],b:&[u32],order:u8)->Vec<(usize,u8)>{
    a.iter().zip(b).enumerate().flat_map(|(i,(&x,&y))|(1..=order).filter(move|&v|(x&!y)&(1<<(v-1))!=0).map(move|v|(i,v))).collect()
}
fn trace(m:&Model,g:&[u8],conditional:bool)->Option<Trace>{
    let mut d:Vec<_>=g.iter().map(|&v|if v==0{(1<<m.order)-1}else{1<<(v-1)}).collect();
    let mut steps=vec![];let mut waves=0;let mut probes=0;
    let mut local=Model{order:m.order,cells:m.cells,rules:vec![]};
    loop{
        let mut changed=false;
        for (i,r) in m.rules.iter().enumerate(){
            local.rules.clear();local.rules.push(r.clone());
            let old=d.clone();if !solver::propagate(&local,&mut d){return None;}
            let removed=diff(&old,&d,m.order);
            if !removed.is_empty(){steps.push(Step{rule:Some(i),pivot:None,removed});changed=true;}
        }
        if changed{waves+=1;continue;}
        if d.iter().all(|v|v.count_ones()==1){break;}
        if !conditional{return None;}
        'probe:for i in 0..d.len(){if d[i].count_ones()>1{for v in 1..=m.order{
            let bit=1<<(v-1);if d[i]&bit==0{continue;}
            if probes>=256{return None;}probes+=1;
            let mut trial=d.clone();trial[i]=bit;
            if !solver::propagate(m,&mut trial){d[i]&=!bit;steps.push(Step{rule:None,pivot:Some((i,v)),removed:vec![(i,v)]});changed=true;waves+=1;break 'probe;}
        }}}
        if !changed{return None;}
    }
    let solution:Vec<_>=d.iter().map(|&v|v.trailing_zeros()as u8+1).collect();
    m.accepts(&solution).then_some(Trace{steps,solution,waves,probes})
}
fn quality(s:&Spec,g:&[u8],m:&Model,t:&Trace)->Quality{
    let conditional_steps=t.steps.iter().filter(|x|x.pivot.is_some()).count();
    let tier=if conditional_steps>0{"hard"}else if t.waves>4{"medium"}else{"easy"};
    Quality{tier:tier.into(),active_cells:g.iter().filter(|&&v|v==0).count(),visible_givens:match s{Spec::Kakuro{..}|Spec::CrossSums{..}=>0,_=>g.iter().filter(|&&v|v!=0).count()},rule_count:m.rules.len(),deduction_steps:t.steps.len(),conditional_steps,waves:t.waves}
}
fn key(s:&Spec,g:&[u8])->String{
    // Canonicalize geometry, explicit clues, and unordered cage/region labels
    // under the eight board isometries. Cross-sums and Kakuro share semantics.
    let (w,h)=match s{
        Spec::Kakuro{n,..}|Spec::CrossSums{n,..}|Spec::Arithmetic{n,..}|Spec::Stars{n,..}|Spec::Ships{n,..}=>(*n,*n),
        Spec::Loop{n,..}=>(*n+1,*n+1),Spec::Bridges{side,..}=>(*side,*side),
        Spec::Path{width,height,..}=>(*width,*height),
    };
    let mut keys=vec![];
    for t in [false,true]{for fy in [false,true]{for fx in [false,true]{
        let(ww,hh)=if t{(h,w)}else{(w,h)};
        let map=|i:usize,iw:usize,ih:usize|{
            let(x,y)=(i%iw,i/iw);let(x,y,ow,oh)=if t{(y,x,ih,iw)}else{(x,y,iw,ih)};
            let x=if fx{ow-1-x}else{x};let y=if fy{oh-1-y}else{y};y*ow+x
        };
        let ids=|a:&[usize]|{let mut b:Vec<_>=a.iter().map(|&i|map(i,w,h)).collect();b.sort_unstable();b};
        let board=||{let mut out=vec![0;g.len()];for(i,&v)in g.iter().enumerate(){out[map(i,w,h)]=v;}out};
        let k=match s{
            Spec::Kakuro{white,runs,..}|Spec::CrossSums{white,runs,..}=>{
                let mut runs:Vec<_>=runs.iter().map(|r|(ids(&r.cells),r.target)).collect();runs.sort();
                format!("cross:{ww}:{hh}:{:?}:{runs:?}",ids(white))
            }
            Spec::Arithmetic{cages,..}=>{
                let mut cages:Vec<_>=cages.iter().map(|c|(ids(&c.cells),&c.op,c.target)).collect();cages.sort();
                format!("arithmetic:{ww}:{hh}:{cages:?}")
            }
            Spec::Stars{regions,stars,..}=>{
                let mut groups:Vec<_>=(0..w).map(|j|ids(&(0..w*h).filter(|&i|regions[i]==j).collect::<Vec<_>>())).collect();groups.sort();
                format!("stars:{ww}:{hh}:{stars}:{groups:?}")
            }
            Spec::Ships{rows,cols,..}=>{
                let(mut r,mut c)=if t{(cols.clone(),rows.clone())}else{(rows.clone(),cols.clone())};
                if fy{r.reverse();}if fx{c.reverse();}
                format!("ships:{ww}:{hh}:{r:?}:{c:?}:{:?}",board())
            }
            _=>{
                let(nodes,_,edges)=s.edges().unwrap();
                let mut links:Vec<_>=edges.iter().zip(g).map(|(e,&v)|{
                    let a=map(nodes[e[0]],w,h);let b=map(nodes[e[1]],w,h);(a.min(b),a.max(b),v)
                }).collect();links.sort();
                match s{
                    Spec::Bridges{degrees,..}=>{
                        let mut clues:Vec<_>=nodes.iter().zip(degrees).map(|(&i,&d)|(map(i,w,h),d)).collect();clues.sort();
                        format!("bridges:{ww}:{hh}:{clues:?}:{links:?}")
                    }
                    Spec::Loop{n,clues}=>{
                        let mut out=vec![None;n*n];for(i,&v)in clues.iter().enumerate(){out[map(i,*n,*n)]=v;}
                        format!("loop:{ww}:{hh}:{out:?}:{links:?}")
                    }
                    Spec::Path{start,end,knight,..}=>{
                        let a=map(*start,w,h);let b=map(*end,w,h);
                        format!("path:{ww}:{hh}:{knight}:{}:{}:{links:?}",a.min(b),a.max(b))
                    }
                    _=>unreachable!()
                }
            }
        };
        keys.push(k);
    }}}
    format!("physical-v2:{}",keys.into_iter().min().unwrap())
}
fn finish(s:Spec,solution:Vec<u8>,seed:u64,mut g:Vec<u8>,rng:&mut Rng,clue_limit:usize)->Result<Option<Entry>,String>{
    let(m,w,h,base)=s.model()?;
    if !s.accepts(&solution){return Ok(None);}
    if g.is_empty(){g=base.clone();}
    if g.len()!=m.cells||base.iter().zip(&g).any(|(&b,&v)|b!=0&&v!=b){return Err("invalid clue state".into());}
    // Ships/paths may have explicit, visible clues; other formats are clue-only.
    if clue_limit>0{
        g=solution.clone();
        let mut ids:Vec<_>=(0..m.cells).filter(|&i|base[i]==0).collect();rng.shuffle(&mut ids);
        for i in ids{let v=g[i];g[i]=0;if trace(&m,&g,false).is_none(){g[i]=v;}}
        if g.iter().filter(|&&v|v!=0).count()>clue_limit{return Ok(None);}
    }
    let Some(t)=trace(&m,&g,true)else{return Ok(None);};
    if t.solution!=solution||t.steps.is_empty(){return Ok(None);}
    let exact=solver::count(&m,&g,2)?;
    if exact.count!=1||exact.first.as_ref()!=Some(&solution){return Err("relaxation count disagrees with trace".into());}
    let puzzle=CustomPuzzle{name:s.name().into(),width:w,height:h,model:m,givens:g};
    let hints:Vec<_>=t.steps.iter().flat_map(|s|s.removed.iter().map(|&(i,v)|-((i*puzzle.model.order as usize+v as usize)as i32))).collect();
    let proof=match solver::sat::guided::finite_guided(&puzzle.model,&puzzle.givens,solution,&hints){
        Ok(x)=>x,Err(e) if e.contains("budget")||e.contains("proof bound")=>return Ok(None),Err(e)=>return Err(e)
    };
    puzzle.verify(&proof)?;
    let q=quality(&s,&puzzle.givens,&puzzle.model,&t);
    let canonical=key(&s,&puzzle.givens);
    Ok(Some(Entry{schema:"puzzlefoundry-physical-v1".into(),seed,spec:s,puzzle,proof,trace:t,canonical,quality:q}))
}
fn cross(seed:u64,n:usize,cross:bool,rng:&mut Rng)->Result<Option<Entry>,String>{
    // Connected staircase ribbon with alternating 2-4 cell runs.
    // Random width shifts produce irregular, nonrectangular clue layouts.
    let mut white=vec![];let mut start=1;
    for r in 1..n{
        if r>2&&r%2==1&&start+3<n{start+=1;}
        let width=if r==1||r==n-1{2}else{3};
        for c in start..(start+width).min(n){white.push(r*n+c);}
    }
    // Reject singleton/long vertical runs rather than publish malformed layout.
    let mut runs=p::runs(n,&white);
    // Use staggered two-row bands as an alternative irregular layout.
    if runs.iter().any(|r|!(2..=4).contains(&r.len())){
        white.clear();
        // Connected overlapping 2x2 blocks along a diagonal. Adjacent blocks
        // share one cell and preserve run lengths 2..3.
        for a in 1..n-1{for r in a..=a+1{for c in a..=a+1{white.push(r*n+c);}}}
        white.sort_unstable();white.dedup();runs=p::runs(n,&white);
    }
    if runs.iter().any(|r|!(2..=4).contains(&r.len())){return Ok(None);}
    let mut solution=vec![1;n*n];for &i in &white{solution[i]=0;}
    // Extreme sums sharply constrain the distinct-digit run combinations.
    // Randomly select the low or high end of the available digit set.
    let high=rng.next_u64()%2==0;
    for &i in &white{
        let mut v:Vec<_>=(1..=9).filter(|x|runs.iter().filter(|r|r.contains(&i)).all(|r|r.iter().all(|&j|solution[j]!=*x))).collect();
        if v.is_empty(){return Ok(None);}if high{v.reverse();}v.truncate(3);rng.shuffle(&mut v);solution[i]=v[0];
    }
    let runs=runs.into_iter().map(|cells|Run{target:cells.iter().map(|&i|solution[i]as u32).sum(),cells}).collect();
    let s=if cross{Spec::CrossSums{n,white,runs}}else{Spec::Kakuro{n,white,runs}};
    finish(s,solution,seed,vec![],rng,0)
}
fn arithmetic(seed:u64,n:usize,rng:&mut Rng)->Result<Option<Entry>,String>{
    let mut rows:Vec<_>=(0..n).collect();let mut cols=rows.clone();let mut digits:Vec<_>=(1..=n as u8).collect();
    rng.shuffle(&mut rows);rng.shuffle(&mut cols);rng.shuffle(&mut digits);
    let solution:Vec<_>=(0..n*n).map(|i|digits[(rows[i/n]+cols[i%n])%n]).collect();
    let mut free=vec![true;n*n];let mut cages=vec![];
    while let Some(i)=free.iter().position(|&x|x){
        free[i]=false;let mut cells=vec![i];let k=2+(rng.next_u64()%3)as usize;
        while cells.len()<k{
            let mut next:Vec<_>=(0..n*n).filter(|&j|free[j]&&cells.iter().any(|&i|p::adj(i,j,n))).collect();
            if next.is_empty(){break;}rng.shuffle(&mut next);free[next[0]]=false;cells.push(next[0]);
        }
        cells.sort_unstable();let v:Vec<_>=cells.iter().map(|&i|solution[i]).collect();
        let mut ops=vec!["+","x"];if cells.len()==2{ops.push("-");if p::arithmetic_value("/",&v).is_some(){ops.push("/");}}
        if cells.len()==1{ops=vec!["+"];}
        rng.shuffle(&mut ops);let op=ops[0];cages.push(Cage{cells,op:op.into(),target:p::arithmetic_value(op,&v).unwrap()});
    }
    if cages.iter().filter(|c|c.cells.len()==1).count()>n||!cages.iter().any(|c|c.cells.len()>=3){return Ok(None);}
    finish(Spec::Arithmetic{n,cages},solution,seed,vec![],rng,0)
}
fn stars(seed:u64,n:usize,rng:&mut Rng)->Result<Option<Entry>,String>{
    // Random row-pair backtracking, two stars in every row and column.
    fn walk(n:usize,r:usize,prev:usize,counts:&mut[usize],out:&mut Vec<usize>,rng:&mut Rng,budget:&mut usize)->bool{
        if r==n{return counts.iter().all(|&x|x==2);}
        if *budget==0{return false;}*budget-=1;
        let mut pairs=vec![];
        for a in 0..n{for b in a+2..n{let mask=(1<<a)|(1<<b);
            if counts[a]<2&&counts[b]<2&&mask&(prev|(prev<<1)|(prev>>1))==0{pairs.push((a,b,mask));}
        }}
        rng.shuffle(&mut pairs);
        for(a,b,mask)in pairs{
            counts[a]+=1;counts[b]+=1;out.extend([r*n+a,r*n+b]);
            if (0..n).all(|c|counts[c]+n-r-1>=2)&&walk(n,r+1,mask,counts,out,rng,budget){return true;}
            out.truncate(out.len()-2);counts[a]-=1;counts[b]-=1;
        }false
    }
    let mut pos=vec![];if !walk(n,0,0,&mut vec![0;n],&mut pos,rng,&mut 20_000){return Ok(None);}
    // Assign each row's two stars to a connected region through an empty
    // horizontal segment; then grow remaining cells while keeping regions.
    let mut regions=vec![usize::MAX;n*n];
    for r in 0..n{let a=pos[2*r];let b=pos[2*r+1];for i in a..=b{regions[i]=r;}}
    // Freeze some tight regions; distribute unassigned cells into others.
    let mut order:Vec<_>=(0..n).collect();rng.shuffle(&mut order);
    let frozen=&order[..n/2];
    loop{
        let mut options=vec![];
        for i in 0..n*n{if regions[i]==usize::MAX{
            for j in 0..n*n{if regions[j]!=usize::MAX&&!frozen.contains(&regions[j])&&p::adj(i,j,n){options.push((i,regions[j]));}}
        }}
        if options.is_empty(){break;}
        let(i,g)=options[(rng.next_u64()%options.len()as u64)as usize];regions[i]=g;
    }
    if regions.contains(&usize::MAX){return Ok(None);}
    let mut solution=vec![1;n*n];for i in pos{solution[i]=2;}
    finish(Spec::Stars{n,regions,stars:2},solution,seed,vec![],rng,0)
}
fn ships(seed:u64,rng:&mut Rng)->Result<Option<Entry>,String>{
    let n=10;let mut solution=vec![1;n*n];
    for len in [4,3,3,2,2,2,1,1,1,1]{
        let mut options=vec![];
        for i in 0..n*n{for horiz in [false,true]{
            if horiz&&i%n+len>n||!horiz&&i/n+len>n{continue;}
            let cells:Vec<_>=(0..len).map(|k|i+k*if horiz{1}else{n}).collect();
            if cells.iter().all(|&a|(0..n*n).all(|b|solution[b]==1||(a/n).abs_diff(b/n)>1||(a%n).abs_diff(b%n)>1)){options.push(cells);}
        }}
        if options.is_empty(){return Ok(None);}rng.shuffle(&mut options);for &i in &options[0]{solution[i]=2;}
    }
    let rows=(0..n).map(|r|solution[r*n..r*n+n].iter().filter(|&&v|v==2).count()as u32).collect();
    let cols=(0..n).map(|c|(0..n).filter(|&r|solution[r*n+c]==2).count()as u32).collect();
    finish(Spec::Ships{n,rows,cols},solution,seed,vec![],rng,20)
}
fn bridges(seed:u64,rng:&mut Rng)->Result<Option<Entry>,String>{
    let side=9;
    let mut islands:Vec<_>=(0..5).flat_map(|r|(0..5).map(move|c|2*r*side+2*c)).collect();
    rng.shuffle(&mut islands);islands.truncate(12+(rng.next_u64()%7)as usize);islands.sort_unstable();
    let edges=p::bridge_edges(side,&islands);let mut order:Vec<_>=(0..edges.len()).collect();rng.shuffle(&mut order);
    let mut comp:Vec<_>=(0..islands.len()).collect();let mut solution=vec![1;edges.len()];
    for &i in &order{let[a,b]=edges[i];if comp[a]!=comp[b]&&!(0..edges.len()).any(|j|solution[j]>1&&p::crossing(side,&islands,edges[i],edges[j])){
        let old=comp[b];let new=comp[a];for x in &mut comp{if *x==old{*x=new;}}solution[i]=2+(rng.next_u64()%2)as u8;
    }}
    if comp.iter().any(|&v|v!=comp[0]){return Ok(None);}
    for &i in &order{if solution[i]==1&&rng.next_u64()%3==0&&!(0..edges.len()).any(|j|solution[j]>1&&p::crossing(side,&islands,edges[i],edges[j])){solution[i]=2+(rng.next_u64()%2)as u8;}}
    let degrees=(0..islands.len()).map(|v|edges.iter().enumerate().filter(|(_,e)|e.contains(&v)).map(|(i,_)|(solution[i]-1)as u32).sum()).collect();
    finish(Spec::Bridges{side,islands,degrees},solution,seed,vec![],rng,0)
}
fn loop_puzzle(seed:u64,n:usize,rng:&mut Rng)->Result<Option<Entry>,String>{
    let edges=p::grid_edges(n+1,n+1,0);let mut inside=vec![false;n*n];let start=(rng.next_u64()%(n*n)as u64)as usize;inside[start]=true;
    let wanted=n*n/2+(rng.next_u64()%(n as u64))as usize;
    for _ in 1..wanted{
        let mut options:Vec<_>=(0..n*n).filter(|&i|!inside[i]&&(0..n*n).filter(|&j|inside[j]&&p::adj(i,j,n)).count()==1).collect();
        if options.is_empty(){break;}rng.shuffle(&mut options);inside[options[0]]=true;
    }
    let mut solution=vec![1;edges.len()];for i in 0..n*n{if inside[i]{for j in p::cell_edges(n,i,&edges){solution[j]=3-solution[j];}}}
    let mut clues:Vec<_>=(0..n*n).map(|i|Some(p::cell_edges(n,i,&edges).iter().filter(|&&j|solution[j]==2).count()as u32)).collect();
    // Four-clue cells are not permitted in this conventional edition.
    if clues.contains(&Some(4)){return Ok(None);}
    let mut s=Spec::Loop{n,clues:clues.clone()};if !s.accepts(&solution){return Ok(None);}
    let(m,_,_,g)=s.model()?;if trace(&m,&g,false).is_none(){return Ok(None);}
    let mut ids:Vec<_>=(0..n*n).collect();rng.shuffle(&mut ids);
    for i in ids{let old=clues[i];clues[i]=None;let trial=Spec::Loop{n,clues:clues.clone()};let(m,_,_,g)=trial.model()?;
        if trace(&m,&g,false).is_some(){s=trial;}else{clues[i]=old;}
    }
    if clues.iter().filter(|c|c.is_some()).count()*10>n*n*9{return Ok(None);}
    finish(s,solution,seed,vec![],rng,0)
}
fn path(seed:u64,knight:bool,rng:&mut Rng)->Result<Option<Entry>,String>{
    let(w,h)=(5,5);let e=p::grid_edges(w,h,if knight{1}else{2});
    let mut adj=vec![vec![];w*h];for &[a,b] in &e{adj[a].push(b);adj[b].push(a);}
    fn walk(adj:&[Vec<usize>],path:&mut Vec<usize>,rng:&mut Rng,b:&mut usize)->bool{
        if path.len()==adj.len(){return true;}if *b==0{return false;}*b-=1;
        let mut options:Vec<_>=adj[*path.last().unwrap()].iter().copied().filter(|j|!path.contains(j)).collect();
        rng.shuffle(&mut options);options.sort_by_key(|&j|adj[j].iter().filter(|k|!path.contains(k)).count());
        for j in options{path.push(j);if walk(adj,path,rng,b){return true;}path.pop();}false
    }
    let mut path=vec![(rng.next_u64()%(w*h)as u64)as usize];
    if !walk(&adj,&mut path,rng,&mut 10_000){return Ok(None);}
    let mut solution=vec![1;e.len()];for pair in path.windows(2){let i=e.iter().position(|x|x.contains(&pair[0])&&x.contains(&pair[1])).unwrap();solution[i]=2;}
    finish(Spec::Path{width:w,height:h,knight,start:path[0],end:*path.last().unwrap()},solution,seed,vec![],rng,e.len()/3)
}
pub fn verify(e:&Entry)->Result<(),String>{
    let(m,w,h,base)=e.spec.model()?;
    if e.schema!="puzzlefoundry-physical-v1"||e.puzzle.name!=e.spec.name()||e.puzzle.width!=w||e.puzzle.height!=h||e.puzzle.model.rules!=m.rules||e.puzzle.model.order!=m.order||e.puzzle.model.cells!=m.cells||e.puzzle.givens.len()!=m.cells||base.iter().zip(&e.puzzle.givens).any(|(&b,&v)|b!=0&&b!=v)||!e.spec.accepts(&e.proof.solution){return Err("physical semantics mismatch".into());}
    match e.spec{
        Spec::Ships{..} if e.puzzle.givens.iter().filter(|&&v|v!=0).count()<=20=>{},
        Spec::Path{..} if e.puzzle.givens.iter().filter(|&&v|v!=0).count()<=m.cells/3=>{},
        _ if base==e.puzzle.givens=>{},
        _=>return Err("unexpected explicit clues".into())
    }
    e.puzzle.verify(&e.proof)?;
    let t=trace(&m,&e.puzzle.givens,true).ok_or("deduction stalled")?;
    if t!=e.trace||t.solution!=e.proof.solution||quality(&e.spec,&e.puzzle.givens,&m,&t)!=e.quality||key(&e.spec,&e.puzzle.givens)!=e.canonical{return Err("trace or quality mismatch".into());}
    let count=solver::count(&m,&e.puzzle.givens,2)?;
    if count.count!=1||count.first.as_ref()!=Some(&t.solution){return Err("independent count mismatch".into());}Ok(())
}
#[derive(Debug,Serialize)]
pub struct Report{pub family:String,pub attempted:usize,pub rejected:usize,pub duplicates:usize,pub accepted:usize,pub tiers:BTreeMap<String,usize>}
pub fn batch(family:&str,seed:u64,count:usize,budget:usize)->Result<(Vec<Entry>,Report),String>{batch_tier(family,None,seed,count,budget)}
pub fn batch_tier(family:&str,target:Option<&str>,seed:u64,count:usize,budget:usize)->Result<(Vec<Entry>,Report),String>{
    if target.is_some_and(|t|!matches!(t,"easy"|"medium"|"hard")){return Err("unknown difficulty tier".into());}
    if !FAMILIES.contains(&family)||!(1..=1000).contains(&count)||!(count..=100_000).contains(&budget){return Err("invalid premium request".into());}
    let mut out=vec![];let mut seen=HashSet::new();let mut report=Report{family:family.into(),attempted:0,rejected:0,duplicates:0,accepted:0,tiers:BTreeMap::new()};
    for i in 0..budget{
        let s=seed.wrapping_add(i as u64);let mut rng=Rng::new(s);report.attempted+=1;
        let candidate=match family{
            "kakuro"=>cross(s,9,false,&mut rng),"cross-sums"=>cross(s,11,true,&mut rng),
            "arithmetic"=>arithmetic(s,6,&mut rng),"star-battle"=>stars(s,10,&mut rng),
            "battleships"=>ships(s,&mut rng),"bridges"=>bridges(s,&mut rng),
            "slitherlink"=>loop_puzzle(s,5,&mut rng),"knight-path"=>path(s,true,&mut rng),"king-path"=>path(s,false,&mut rng),_=>unreachable!()
        }?;
        let Some(e)=candidate else{report.rejected+=1;continue;};
        if target.is_some_and(|t|t!=e.quality.tier){report.rejected+=1;continue;}
        if !seen.insert(e.canonical.clone()){report.duplicates+=1;continue;}
        verify(&e)?;*report.tiers.entry(e.quality.tier.clone()).or_insert(0)+=1;out.push(e);report.accepted+=1;
        if out.len()==count{return Ok((out,report));}
    }Err(format!("{family}: only {} of {count} accepted in {budget} candidates for {}",out.len(),target.unwrap_or("any")))
}
pub fn guide(e:&Entry)->Result<String,String>{
    use std::fmt::Write as _;
    verify(e)?;let mut s=format!("# {} - {}\n\n## Deduction guide\n\nEach step removes only candidates that cannot occur in a completion.\n",e.puzzle.name,e.quality.tier);
    let graph=e.spec.edges();
    let w=e.puzzle.width;
    let coord=|i:usize,side:usize|format!("R{}C{}",i/side+1,i%side+1);
    let label=|i:usize|if let Some((nodes,side,edges))=&graph{
        let[a,b]=edges[i];format!("{}–{}",coord(nodes[a],*side),coord(nodes[b],*side))
    }else{coord(i,w)};
    let val=|v:u8|match &e.spec{
        Spec::Bridges{..}=>(v-1).to_string(),
        Spec::Loop{..}|Spec::Path{..}=>if v==2{"selected".into()}else{"excluded".into()},
        Spec::Stars{..}=>if v==2{"star".into()}else{"empty".into()},
        Spec::Ships{..}=>if v==2{"ship".into()}else{"water".into()},
        _=>v.to_string()
    };
    let cells=|ids:&[usize]|ids.iter().map(|&i|label(i)).collect::<Vec<_>>().join(", ");
    for(i,t)in e.trace.steps.iter().enumerate(){
        let reason=if let Some(r)=t.rule{
            match &e.puzzle.model.rules[r]{
                Rule::Table{cells:ids,..}=>format!("Allowed combinations for {}: eliminate values absent from every remaining combination",cells(ids)),
                Rule::AllDifferent(ids)=>format!("Distinct digits in {}: eliminate repeats and force unique positions",cells(ids)),
                Rule::Sum{cells:ids,target}=>format!("Total constraint {} for {}: eliminate values outside the remaining sum bounds",target,cells(ids)),
                Rule::Connected{cells:ids,..}=>format!("Connectivity among {}: eliminate disconnected alternatives",cells(ids)),
                Rule::Less{left,right}=>format!("Inequality {} < {}",label(*left),label(*right)),
            }
        }else{let(p,v)=t.pivot.unwrap();format!("Assume {} = {}. Repeated local deductions contradict a rule, so reject this assumption",label(p),val(v))};
        let _=writeln!(s,"\n{}. {}. Remove {}.",i+1,reason,t.removed.iter().map(|&(j,v)|format!("{} = {}",label(j),val(v))).collect::<Vec<_>>().join(", "));
    }
    out_solution(&mut s,e,&label,&val);Ok(s)
}
fn out_solution(s:&mut String,e:&Entry,label:&impl Fn(usize)->String,val:&impl Fn(u8)->String){
    use std::fmt::Write as _;
    s.push_str("\n## Completed solution\n\n");
    if e.spec.edges().is_some(){
        for(i,&v)in e.proof.solution.iter().enumerate(){if v>1{let _=writeln!(s,"- {} = {}",label(i),val(v));}}
    }else{
        for row in e.proof.solution.chunks(e.puzzle.width){let _=writeln!(s,"    {}",row.iter().map(|&v|val(v)).collect::<Vec<_>>().join(" "));}
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn canonical_path_reversal_and_reflection(){
        let a=Spec::Path{width:5,height:5,knight:true,start:0,end:24};
        let b=Spec::Path{width:5,height:5,knight:true,start:24,end:0};
        let (_,_,edges)=a.edges().unwrap();let mut g=vec![0;edges.len()];g[0]=1;
        assert_eq!(key(&a,&g),key(&b,&g));
        let c=Spec::Path{width:5,height:5,knight:true,start:4,end:20};
        let mut reflected=vec![0;edges.len()];
        for (i,&[x,y]) in edges.iter().enumerate(){
            let f=|i:usize|i/5*5+4-i%5;let(a,b)=(f(x),f(y));
            let j=edges.iter().position(|&e|e==[a.min(b),a.max(b)]).unwrap();reflected[j]=g[i];
        }
        assert_eq!(key(&a,&g),key(&c,&reflected));
    }
}
