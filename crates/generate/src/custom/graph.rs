use super::{CustomEntry,Rng,from_solution};
pub fn preset(name:&str,seed:u64)->Result<CustomEntry,String>{
    let l=rules::graph::layout(name).ok_or("unknown graph puzzle")?;
    let m=rules::graph::model(name).ok_or("unknown graph model")?;
    let mut rng=Rng::new(seed);
    let mut adj=vec![vec![];l.width*l.height];
    for &[a,b] in &l.edges{adj[a].push(b);adj[b].push(a);}
    for a in &mut adj{rng.shuffle(a);}
    fn walk(adj:&[Vec<usize>],p:&mut Vec<usize>,len:usize,end:Option<usize>)->bool{
        let current=*p.last().unwrap();
        if p.len()==len{return end.map_or_else(||adj[current].contains(&p[0]),|x|current==x);}
        if end==Some(current){return false;}
        for &v in &adj[current]{if !p.contains(&v){p.push(v);if walk(adj,p,len,end){return true;}p.pop();}}
        false
    }
    let mut starts:Vec<_>=(0..adj.len()).collect();rng.shuffle(&mut starts);
    if let Some(s)=l.start{starts=vec![s];}
    let mut path=vec![];
    for start in starts{
        path=vec![start];
        if walk(&adj,&mut path,if l.start.is_some(){adj.len()}else{8},l.end){break;}
        path.clear();
    }
    if path.is_empty(){return Err("no path found".into());}
    if l.start.is_none(){path.push(path[0]);}
    let mut solution=vec![1;m.cells];
    for w in path.windows(2){
        let i=l.edges.iter().position(|e|e.contains(&w[0])&&e.contains(&w[1])).ok_or("invalid path edge")?;
        solution[i]=2;
    }
    let width=if m.cells%2==0{m.cells/2}else{m.cells};
    let height=m.cells/width;
    from_solution(name,width,height,m,solution,seed,2,&mut rng)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn graph_presets(){
        for name in ["loop-3","knight-path","king-path"]{
            let e=preset(name,7).unwrap_or_else(|err|panic!("{name}: {err}"));
            super::super::verify_entry(&e).unwrap();
            assert!(rules::graph::recognized(name,&e.puzzle.model).is_some());
        }
    }
}
