//! Initial fleet-placement and bridge-network puzzles.
//! Clue-assisted edge/occupancy models, with deterministic sampling.
use super::{Rng,CustomEntry,from_solution};
use rules::fleet::{self,LINKS};
fn near(a:usize,b:usize,n:usize)->bool{(a/n).abs_diff(b/n)<=1&&(a%n).abs_diff(b%n)<=1}
pub fn ships(seed:u64)->Result<CustomEntry,String>{
    let mut rng=Rng::new(seed);
    let edges=fleet::ship_edges();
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
    for(j,&[a,b])in edges.iter().enumerate(){solution[16+j]=if solution[a]==2&&solution[b]==2{2}else{1};}
    let clues=std::array::from_fn(|i|if i%2==0{(0..4).filter(|&j|solution[(i/2)*4+j]==2).count()as u32}else{(0..4).filter(|&j|solution[j*4+i/2]==2).count()as u32});
    let m=fleet::ships(clues)?;
    from_solution("ships-4",8,5,m,solution,seed,0,&mut rng)
}
// Eight perimeter islands. The two interior links cross and cannot coexist.
// Edge multiplicity 0,1,2 is encoded as 1,2,3. Active-link auxiliary variables
// are 1/2, and the graph rule operates on the line graph of active links.
pub fn bridges(seed:u64)->Result<CustomEntry,String>{
    let mut rng=Rng::new(seed);
    let mut solution=vec![1u8;20];
    // Seven perimeter links form a spanning tree; add at most one crossing
    // interior link and vary each active bridge's multiplicity.
    let omitted=(rng.next_u64()%8)as usize;
    for i in 0..8{if i!=omitted{solution[i]=2+(rng.next_u64()%2)as u8;}}
    if rng.next_u64()%2==1{let i=8+(rng.next_u64()%2)as usize;solution[i]=2+(rng.next_u64()%2)as u8;}
    for i in 0..10{solution[10+i]=if solution[i]>1{2}else{1};}
    let clues=std::array::from_fn(|v|(0..10).filter(|&i|LINKS[i].contains(&v)).map(|i|(solution[i]-1)as u32).sum());
    let m=fleet::bridges(clues)?;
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
            assert!(fleet::recognize_ships(&s.puzzle.model).is_some());assert!(fleet::recognize_bridges(&b.puzzle.model).is_some());
        }
    }
}
