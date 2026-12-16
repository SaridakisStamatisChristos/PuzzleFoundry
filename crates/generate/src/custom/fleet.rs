//! Initial fleet-placement and bridge-network puzzles.
//! Clue-assisted edge/occupancy models, with deterministic sampling.
use super::{Rng,CustomEntry,from_solution};
use rules::{Model,Rule};
fn orth(a:usize,b:usize,n:usize)->bool{(a/n).abs_diff(b/n)+(a%n).abs_diff(b%n)==1}
fn near(a:usize,b:usize,n:usize)->bool{(a/n).abs_diff(b/n)<=1&&(a%n).abs_diff(b%n)<=1}
pub fn ships(seed:u64)->Result<CustomEntry,String>{
    let mut rng=Rng::new(seed);
    let edges:Vec<[usize;2]>=(0..16).flat_map(|a|(a+1..16).filter(move|&b|orth(a,b,4)).map(move|b|[a,b])).collect();
    let mut order=edges.clone();rng.shuffle(&mut order);
    let mut ships=None;
    'outer:for [a,b] in order{
        let mut singles:Vec<_>=(0..16).filter(|&c|!near(a,c,4)&&!near(b,c,4)).collect();
        rng.shuffle(&mut singles);
        for &c in &singles{for &d in &singles{
            if !near(c,d,4){ships=Some([a,b,c,d]);break 'outer;}
        }}
    }
    let ships=ships.ok_or("no fleet placement")?;
    let mut solution=vec![1;16+edges.len()];
    for i in ships{solution[i]=2;}
    let mut rules=vec![];
    for (j,&[a,b]) in edges.iter().enumerate(){
        let i=16+j;
        solution[i]=if solution[a]==2&&solution[b]==2{2}else{1};
        rules.push(Rule::Table{cells:vec![a,b,i],tuples:vec![vec![1,1,1],vec![1,2,1],vec![2,1,1],vec![2,2,2]]});
    }
    // Exactly four occupied squares, exactly one adjacent occupied pair.
    // Thus components are exactly a domino and two isolated singletons.
    rules.push(Rule::Sum{cells:(0..16).collect(),target:20});
    rules.push(Rule::Sum{cells:(16..16+edges.len()).collect(),target:edges.len()as u32+1});
    for a in 0..16usize{for b in a+1..16usize{
        if (a/4).abs_diff(b/4)==1&&(a%4).abs_diff(b%4)==1{
            rules.push(Rule::Table{cells:vec![a,b],tuples:vec![vec![1,1],vec![1,2],vec![2,1]]});
        }
    }}
    for i in 0..4{for cells in [(0..4).map(|j|4*i+j).collect::<Vec<_>>(),(0..4).map(|j|4*j+i).collect::<Vec<_>>() ]{
        let target=cells.iter().map(|&j|solution[j]as u32).sum();rules.push(Rule::Sum{cells,target});
    }}
    let m=Model{order:2,cells:solution.len(),rules};
    from_solution("ships-4",8,5,m,solution,seed,0,&mut rng)
}
// Eight perimeter islands. The two interior links cross and cannot coexist.
// Edge multiplicity 0,1,2 is encoded as 1,2,3. Active-link auxiliary variables
// are 1/2, and the graph rule operates on the line graph of active links.
pub const ISLANDS:[(usize,usize);8]=[(0,0),(2,0),(4,0),(4,2),(4,4),(2,4),(0,4),(0,2)];
pub const LINKS:[[usize;2];10]=[[0,1],[1,2],[2,3],[3,4],[4,5],[5,6],[6,7],[7,0],[1,5],[3,7]];
pub fn bridges(seed:u64)->Result<CustomEntry,String>{
    let mut rng=Rng::new(seed);
    let mut solution=vec![1u8;20];
    // Seven perimeter links form a spanning tree; add at most one crossing
    // interior link and vary each active bridge's multiplicity.
    let omitted=(rng.next_u64()%8)as usize;
    for i in 0..8{if i!=omitted{solution[i]=2+(rng.next_u64()%2)as u8;}}
    if rng.next_u64()%2==1{let i=8+(rng.next_u64()%2)as usize;solution[i]=2+(rng.next_u64()%2)as u8;}
    let mut rules=vec![];
    for i in 0..10{
        solution[10+i]=if solution[i]>1{2}else{1};
        rules.push(Rule::Table{cells:vec![i,10+i],tuples:vec![vec![1,1],vec![2,2],vec![3,2]]});
    }
    for v in 0..8{
        let cells:Vec<_>=(0..10).filter(|&i|LINKS[i].contains(&v)).collect();
        let target=cells.iter().map(|&i|solution[i]as u32).sum();
        rules.push(Rule::Sum{cells,target});
    }
    rules.push(Rule::Table{cells:vec![18,19],tuples:vec![vec![1,1],vec![1,2],vec![2,1]]});
    let mut edges=vec![];
    for a in 0..10{for b in a+1..10{if LINKS[a].iter().any(|v|LINKS[b].contains(v)){edges.push([10+a,10+b]);}}}
    rules.push(Rule::Connected{cells:(10..20).collect(),edges,value:2});
    let m=Model{order:3,cells:20,rules};
    from_solution("bridges-8",10,2,m,solution,seed,0,&mut rng)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn fleet_and_bridge_proofs(){
        for seed in [7,42]{
            let s=ships(seed).unwrap();super::super::verify_entry(&s).unwrap();
            assert_eq!(s.proof.solution[..16].iter().filter(|&&v|v==2).count(),4);
            assert_eq!(s.proof.solution[16..].iter().filter(|&&v|v==2).count(),1);
            let b=bridges(seed).unwrap();super::super::verify_entry(&b).unwrap();
            assert!(b.proof.solution[8]==1||b.proof.solution[9]==1);
            assert!(ISLANDS.len()==8);
        }
    }
}
