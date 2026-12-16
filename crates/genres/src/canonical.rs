//! Exact canonical form under Sudoku's standard position and digit symmetry
//! group: band/stack permutations, permutations within bands/stacks, transpose,
//! and arbitrary bijective digit relabeling. Lexicographic prefix pruning never
//! discards a candidate that could improve the current minimum.
use std::sync::OnceLock;
const PERMS:[[usize;3];6]=[[0,1,2],[0,2,1],[1,0,2],[1,2,0],[2,0,1],[2,1,0]];
fn axes()->&'static Vec<[usize;9]>{
    static AXES:OnceLock<Vec<[usize;9]>>=OnceLock::new();
    AXES.get_or_init(||{
        let mut out=Vec::with_capacity(1296);
        for b in PERMS{for a in PERMS{for c in PERMS{for d in PERMS{
            let within=[a,c,d];let mut row=[0;9];
            for i in 0..9{row[i]=3*b[i/3]+within[i/3][i%3];}
            out.push(row);
        }}}}out
    })
}
fn normalize(v:u8,map:&mut[u8;10],next:&mut u8)->u8{
    if v==0{return 0;}
    let i=v as usize;if map[i]==0{map[i]=*next;*next+=1;}map[i]
}
fn at(g:&[u8],r:usize,c:usize,transpose:bool)->u8{if transpose{g[c*9+r]}else{g[r*9+c]}}
pub fn sudoku(g:&[u8])->Result<String,String>{
    if g.len()!=81||g.iter().any(|&v|v>9){return Err("invalid Sudoku givens".into());}
    if g.iter().all(|&x|x==0){return Ok(format!("number-v2:9:9:{}", "0".repeat(81)));}
    let axes=axes();
    let mut by_first:Vec<Vec<&[usize;9]>>=vec![vec![];9];
    for a in axes{by_first[a[0]].push(a);}
    let mut best=[10u8;81];
    for transpose in [false,true]{
        for columns in axes{
            for first in 0..9{
                let mut map=[0u8;10];let mut next=1;
                let mut prefix=[0u8;9];
                for c in 0..9{prefix[c]=normalize(at(g,first,columns[c],transpose),&mut map,&mut next);}
                if prefix.as_slice()>&best[..9]{continue;}
                for rows in &by_first[first]{
                    let mut m=map;let mut n=next;let mut v=[0u8;81];v[..9].copy_from_slice(&prefix);
                    let mut less=prefix.as_slice()<&best[..9];let mut worse=false;
                    for k in 9..81{
                        let x=normalize(at(g,rows[k/9],columns[k%9],transpose),&mut m,&mut n);v[k]=x;
                        if !less{
                            if x>best[k]{worse=true;break;}
                            if x<best[k]{less=true;}
                        }
                    }
                    if !worse&&less{best=v;}
                }
            }
        }
    }
    Ok(format!("number-v2:9:9:{}",best.iter().map(|&v|char::from(b'0'+v)).collect::<String>()))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn axes_count(){
        let a=axes();assert_eq!(a.len(),1296);
        let s:std::collections::BTreeSet<_>=a.iter().collect();assert_eq!(s.len(),1296);
    }
    #[test]fn full_orbit_invariance(){
        let g:Vec<_>="530070000600195000098000060800060003400803001700020006060000280000419005000080079".bytes().map(|v|v-b'0').collect();
        let k=sudoku(&g).unwrap();
        for (r,c,t) in [(0,111,false),(711,1234,false),(1295,914,true),(23,19,true)]{
            let mut h=vec![0;81];
            for i in 0..81{
                let v=at(&g,axes()[r][i/9],axes()[c][i%9],t);
                h[i]=if v==0{0}else{(v+2)%9+1};
            }
            assert_eq!(sudoku(&h).unwrap(),k);
        }
        let mut h=g.clone();h[0]=0;assert_ne!(sudoku(&h).unwrap(),k);
    }
    #[test]fn canonical_matches_unpruned_oracle(){
        // All 3,359,232 position transforms; normalize digits independently.
        let g:Vec<_>="530070000600195000098000060800060003400803001700020006060000280000419005000080079".bytes().map(|v|v-b'0').collect();
        let mut best=[10u8;81];
        for t in [false,true]{for r in axes(){for c in axes(){
            let mut map=[0u8;10];let mut next=1;let mut v=[0u8;81];
            for i in 0..81{v[i]=normalize(at(&g,r[i/9],c[i%9],t),&mut map,&mut next);}
            if v<best{best=v;}
        }}}
        assert_eq!(sudoku(&g).unwrap(),format!("number-v2:9:9:{}",best.iter().map(|&v|char::from(b'0'+v)).collect::<String>()));
    }
}
