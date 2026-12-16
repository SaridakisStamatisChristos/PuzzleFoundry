//! Larger variants, retaining exact proof and no-guess acceptance gates.
use super::{CustomEntry,Rng,random_solution,from_solution,latin,neighbors};
use genres::custom::{block_model,jigsaw_model};
use rules::{Model,Rule};

const JIGSAW:[usize;81]=[
1,1,1,1,1,1,2,2,2,
0,0,0,1,1,1,2,2,2,
0,0,0,0,0,0,2,2,2,
4,4,4,4,4,4,5,5,5,
3,3,3,4,4,4,5,5,5,
3,3,3,3,3,3,5,5,5,
6,6,6,8,8,8,8,8,8,
6,6,6,7,7,7,8,8,8,
6,6,6,7,7,7,7,7,7];
fn orthogonal_pairs(n:usize)->Vec<(usize,usize)>{
    (0..n*n).flat_map(|i|neighbors(i,n,false).into_iter().filter(move|&j|j>i).map(move|j|(i,j))).collect()
}
fn cages(n:usize,rng:&mut Rng)->Vec<Vec<usize>>{
    // Randomized connected partition with 2/3-cell horizontal or vertical cages.
    let mut out=vec![];let mut sizes=vec![];let mut rest=n;
    while rest>0{let k=if rest==3{3}else{2};sizes.push(k);rest-=k;}
    for r in 0..n{
        let mut sizes=sizes.clone();rng.shuffle(&mut sizes);let mut c=0;
        for k in sizes{out.push((c..c+k).map(|j|r*n+j).collect::<Vec<_>>());c+=k;}
    }
    if rng.next_u64()%2==1{for cage in &mut out{for i in cage{*i=(*i%n)*n+*i/n;}}}
    out
}
fn star(n:usize)->Model{
    let mut rules=vec![];
    for i in 0..n{
        rules.push(Rule::Sum{cells:(0..n).map(|j|i*n+j).collect(),target:(n+1)as u32});
        rules.push(Rule::Sum{cells:(0..n).map(|j|j*n+i).collect(),target:(n+1)as u32});
        // Row strips are not added as redundant regions: the initial larger
        // version remains one star per row/column without region clues.
    }
    for i in 0..n*n{for j in neighbors(i,n,true){if j>i{rules.push(Rule::Table{cells:vec![i,j],tuples:vec![vec![1,1],vec![1,2],vec![2,1]]});}}}
    Model{order:2,cells:n*n,rules}
}
pub fn preset(name:&str,seed:u64)->Result<CustomEntry,String>{
    let mut rng=Rng::new(seed);
    let (n,mut model)=match name{
        "diagonal-9"=>(9,block_model(3,true)?),
        "thermometer-9"|"killer-9"|"arrow-9"=>(9,block_model(3,false)?),
        "jigsaw-9"=>(9,jigsaw_model(9,&JIGSAW)?),
        "cage-arithmetic-6"=>(6,latin(6)?),
        "cross-sum-6"=>{let mut m=latin(6)?;m.order=9;(6,m)},
        "star-placement-8"=>(8,star(8)),
        _=>return Err("unknown large variant".into()),
    };
    let solution=if name=="jigsaw-9"{
        let mut digits:Vec<u8>=(1..=9).collect();rng.shuffle(&mut digits);
        let v:Vec<_>=(0..81).map(|i|digits[((i/9)*3+i/27+i%9)%9]).collect();
        if !model.accepts(&v){return Err("invalid jigsaw template".into());}v
    }else{random_solution(&model,&mut rng)?};
    match name{
        "thermometer-9"=>{
            let mut edges=orthogonal_pairs(n);rng.shuffle(&mut edges);
            let mut used=vec![false;n*n];
            for(a,b)in edges{
                if used[a]||used[b]{continue;}
                let (left,right)=if solution[a]<solution[b]{(a,b)}else{(b,a)};
                model.rules.push(Rule::Less{left,right});used[a]=true;used[b]=true;
                if used.iter().filter(|&&b|b).count()>=24{break;}
            }
        }
        "killer-9"=>{
            for cells in cages(n,&mut rng){
                let target=cells.iter().map(|&i|solution[i]as u32).sum();
                model.rules.push(Rule::AllDifferent(cells.clone()));model.rules.push(Rule::Sum{cells,target});
            }
        }
        "arrow-9"=>{
            let mut paths=vec![];
            for head in 0..n*n{
                for a in neighbors(head,n,false){for b in neighbors(a,n,false){
                    if b!=head&&solution[head]==solution[a]+solution[b]{paths.push(vec![head,a,b]);}
                }}
            }
            rng.shuffle(&mut paths);let mut used=vec![false;n*n];let mut k=0;
            let tuples:Vec<_>=(1..=9u8).flat_map(|a|(1..=9u8).filter(move|&b|a+b<=9).map(move|b|vec![a+b,a,b])).collect();
            for cells in paths{
                if cells.iter().any(|&i|used[i]){continue;}
                for &i in &cells{used[i]=true;}
                model.rules.push(Rule::Table{cells,tuples:tuples.clone()});k+=1;if k==8{break;}
            }
            if k==0{return Err("no suitable arrows".into());}
        }
        "cage-arithmetic-6"=>{
            for cells in cages(n,&mut rng){
                // Even side => two-cell cages, with exact sum or product relation.
                let a=solution[cells[0]]as u32;let b=solution[cells[1]]as u32;
                let product=rng.next_u64()%2==1;let target=if product{a*b}else{a+b};
                let mut tuples=vec![];
                for x in 1..=n as u8{for y in 1..=n as u8{
                    let v=if product{x as u32*y as u32}else{x as u32+y as u32};
                    if v==target{tuples.push(vec![x,y]);}
                }}
                model.rules.push(Rule::Table{cells,tuples});
            }
        }
        "cross-sum-6"=>{
            for i in 0..n{for cells in [(0..n).map(|j|n*i+j).collect::<Vec<_>>(),(0..n).map(|j|n*j+i).collect::<Vec<_>>() ]{
                let target=cells.iter().map(|&j|solution[j]as u32).sum();model.rules.push(Rule::Sum{cells,target});
            }}
        }
        _=>{}
    }
    from_solution(name,n,n,model,solution,seed,if n==9{30}else{n},&mut rng)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn larger_variants(){
        for name in ["diagonal-9","thermometer-9","killer-9","arrow-9","jigsaw-9","cage-arithmetic-6","cross-sum-6","star-placement-8"]{
            let e=preset(name,7).unwrap_or_else(|e|panic!("{name}: {e}"));
            super::super::verify_entry(&e).unwrap();
            assert!(e.puzzle.width>=6);
        }
    }
}
