//! Exact finite-domain search and independent Sudoku / picture-grid counters.
use rules::{Model,Rule};
use serde::{Serialize,Deserialize};
pub mod picture;
pub mod nonogram;
pub mod cover;
pub mod sat;
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Search {pub count:u32,pub first:Option<Vec<u8>>,pub nodes:u64}
impl Search {pub fn empty()->Self{Self{count:0,first:None,nodes:0}}}
fn low(d:u32)->u32{d.trailing_zeros()+1}
fn high(d:u32)->u32{32-d.leading_zeros()}
fn singleton(d:u32)->bool{d.count_ones()==1}
/// Propagate only sound implications. Returns false on an impossible domain.
pub fn propagate(m:&Model,d:&mut[u32])->bool {
    loop {
        if d.contains(&0){return false;}
        let old=d.to_vec();
        for r in &m.rules {
            match r {
                Rule::AllDifferent(ids)=>{
                    let mut fixed=0;
                    for &i in ids {if singleton(d[i]){if fixed&d[i]!=0{return false;} fixed|=d[i];}}
                    for &i in ids {if !singleton(d[i]){d[i]&=!fixed;}}
                    if ids.len()==m.order as usize {
                        for v in 0..m.order {
                            let b=1u32<<v;
                            let mut places=ids.iter().copied().filter(|&i|d[i]&b!=0);
                            let Some(i)=places.next() else{return false;};
                            if places.next().is_none(){d[i]=b;}
                        }
                    }
                }
                Rule::Sum{cells,target}=>{
                    if cells.iter().any(|&i|d[i]==0){return false;}
                    let lo:u32=cells.iter().map(|&i|low(d[i])).sum();
                    let hi:u32=cells.iter().map(|&i|high(d[i])).sum();
                    if *target<lo || *target>hi{return false;}
                    for &i in cells {
                        let mut keep=0;
                        for v in 1..=m.order as u32 {
                            if d[i]&(1<<(v-1))!=0 && lo-low(d[i])+v<=*target && hi-high(d[i])+v>=*target {keep|=1<<(v-1);}
                        }
                        // Bounds were computed before any changes to other domains.
                        d[i]=keep;
                    }
                }
                Rule::Connected{cells,edges,value}=>{
                    let bit=1u32<<(*value-1);
                    let possible:Vec<_>=cells.iter().copied().filter(|&i|d[i]&bit!=0).collect();
                    if possible.is_empty(){return false;}
                    let forced:Vec<_>=possible.iter().copied().filter(|&i|d[i]==bit).collect();
                    if possible.len()==1{d[possible[0]]=bit;}
                    if let Some(&root)=forced.first(){
                        let reachable=|excluded:Option<usize>|{
                            let mut reached=vec![root];let mut k=0;
                            while k<reached.len(){let a=reached[k];for &[u,v] in edges{
                                let b=if u==a{v}else if v==a{u}else{continue};
                                if Some(b)!=excluded&&possible.contains(&b)&&!reached.contains(&b){reached.push(b);}
                            }k+=1;}reached
                        };
                        let component=reachable(None);
                        if forced.iter().any(|i|!component.contains(i)){return false;}
                        for &i in &possible{if !component.contains(&i){d[i]&=!bit;}}
                        // An optional articulation separating mandatory vertices
                        // must be active in every connected completion.
                        if forced.len()>1{
                            for &i in &component{
                                if d[i]!=bit&&forced.iter().any(|j|!reachable(Some(i)).contains(j)){d[i]=bit;}
                            }
                        }
                    }
                }
                Rule::Table{cells,tuples}=>{
                    let mut supported=vec![0u32;cells.len()];
                    for t in tuples{
                        if cells.iter().zip(t).all(|(&i,&v)|d[i]&(1u32<<(v-1))!=0){
                            for (s,&v) in supported.iter_mut().zip(t){*s|=1u32<<(v-1);}
                        }
                    }
                    if supported.contains(&0){return false;}
                    for (&i,&s) in cells.iter().zip(&supported){d[i]&=s;}
                }
                Rule::Less{left,right}=>{
                    if d[*left]==0 || d[*right]==0{return false;}
                    let upper=high(d[*right]); let lower=low(d[*left]);
                    d[*left]&=(1u32<<(upper-1))-1;
                    d[*right]&=!((1u32<<lower)-1);
                }
            }
        }
        if d.contains(&0){return false;}
        if old.as_slice()==&*d{return true;}
    }
}
pub fn count(m:&Model,givens:&[u8],limit:u32)->Result<Search,String>{
    m.validate()?;
    if givens.len()!=m.cells || givens.iter().any(|&v|v>m.order) || limit==0 {return Err("invalid givens or limit".into());}
    let full=(1u32<<m.order)-1;
    let d=givens.iter().map(|&v|if v==0{full}else{1u32<<(v-1)}).collect();
    let mut out=Search::empty();
    dfs(m,d,limit,&mut out);
    Ok(out)
}
fn dfs(m:&Model,mut d:Vec<u32>,limit:u32,out:&mut Search){
    if out.count>=limit{return;}
    out.nodes+=1;
    if !propagate(m,&mut d){return;}
    let pick=d.iter().enumerate().filter(|(_,v)|v.count_ones()>1).min_by_key(|(_,v)|v.count_ones()).map(|(i,_)|i);
    if let Some(i)=pick{
        let mut bits=d[i];
        while bits!=0 && out.count<limit {let b=bits&bits.wrapping_neg();bits^=b;let mut next=d.clone();next[i]=b;dfs(m,next,limit,out);}
    }else{
        let values:Vec<_>=d.iter().map(|&x|low(x) as u8).collect();
        if m.accepts(&values){out.count+=1;if out.first.is_none(){out.first=Some(values);}}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn exhaustive_small_differential(){
        for target in 3..=9{
            for strict in [false,true]{
                let mut rules=vec![Rule::Sum{cells:vec![0,1,2],target}];
                if strict{rules.push(Rule::Less{left:0,right:2});}
                let m=Model{order:3,cells:3,rules};
                for a in 0..=3{for b in 0..=3{for c in 0..=3{
                    let givens=[a,b,c];
                    let mut expected=0;
                    for x in 1..=3{for y in 1..=3{for z in 1..=3{
                        let vals=[x,y,z];
                        if givens.iter().zip(vals).all(|(&g,v)|g==0||g==v)&&m.accepts(&vals){expected+=1;}
                    }}}
                    assert_eq!(count(&m,&givens,100).unwrap().count,expected);
                }}}
            }
        }
    }
    #[test]fn generic_counts(){
        let m=rules::parse("domain 3 3\nall-different 0 1 2\nsum 6 0 1 2\nless 0 1").unwrap();
        assert_eq!(count(&m,&[0;3],9).unwrap().count,3);
        assert_eq!(count(&m,&[3,0,0],2).unwrap().count,0);
    }
}
