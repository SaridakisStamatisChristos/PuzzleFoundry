//! Sudoku techniques operate on persistent candidate masks. Every removal is
//! derived from a unit, intersection, naked subset or two-line fish.
use super::{Step,Action};
use rules::Rule;
fn bit(v:u8)->u16{1<<(v-1)}
fn value(b:u16)->u8{b.trailing_zeros()as u8+1}
struct State{values:Vec<u8>,domains:Vec<u16>,groups:Vec<Vec<usize>>,peers:Vec<Vec<usize>>}
impl State{
    fn new(givens:&[u8])->Result<Self,String>{
        if givens.len()!=81||givens.iter().any(|&v|v>9){return Err("invalid givens".into());}
        let groups:Vec<_>=rules::sudoku_model().rules.into_iter().filter_map(|r|if let Rule::AllDifferent(ids)=r{Some(ids)}else{None}).collect();
        let mut peers=vec![vec![];81];
        for i in 0..81{
            for g in &groups{if g.contains(&i){peers[i].extend(g.iter().copied().filter(|&j|j!=i));}}
            peers[i].sort_unstable();peers[i].dedup();
        }
        let mut s=Self{values:vec![0;81],domains:vec![511;81],groups,peers};
        for(i,&v)in givens.iter().enumerate(){if v!=0{s.assign(i,v)?;}}
        Ok(s)
    }
    fn total(&self)->usize{
        self.domains.iter().zip(&self.values).filter(|(_,v)|**v==0).map(|(d,_)|d.count_ones()as usize).sum()
    }
    fn assign(&mut self,i:usize,v:u8)->Result<(),String>{
        let b=bit(v);
        if self.values[i]!=0||self.domains[i]&b==0{return Err("contradictory assignment".into());}
        self.values[i]=v;self.domains[i]=b;
        for &j in &self.peers[i]{
            if self.values[j]==v{return Err("duplicate in unit".into());}
            if self.values[j]==0{self.domains[j]&=!b;if self.domains[j]==0{return Err("empty domain".into());}}
        }
        Ok(())
    }
    fn place(&mut self,i:usize,v:u8,t:&str,support:Vec<usize>,trace:&mut Vec<Step>)->Result<(),String>{
        let total=self.total();self.assign(i,v)?;
        trace.push(Step{technique:t.into(),cell:i,value:v,candidates:total,action:Action::Assign,supporting_cells:support});
        Ok(())
    }
    fn remove(&mut self,i:usize,v:u8,t:&str,support:&[usize],trace:&mut Vec<Step>)->Result<bool,String>{
        let b=bit(v);
        if self.values[i]!=0||self.domains[i]&b==0{return Ok(false);}
        let total=self.total();self.domains[i]&=!b;
        if self.domains[i]==0{return Err("deduction removed all candidates".into());}
        trace.push(Step{technique:t.into(),cell:i,value:v,candidates:total,action:Action::Eliminate,supporting_cells:support.to_vec()});
        Ok(true)
    }
    fn singles(&mut self,trace:&mut Vec<Step>)->Result<bool,String>{
        if let Some(i)=(0..81).find(|&i|self.values[i]==0&&self.domains[i].count_ones()==1){
            self.place(i,value(self.domains[i]),"naked-single",vec![],trace)?;return Ok(true);
        }
        for g in self.groups.clone(){for v in 1..=9{
            if g.iter().any(|&i|self.values[i]==v){continue;}
            let places:Vec<_>=g.iter().copied().filter(|&i|self.values[i]==0&&self.domains[i]&bit(v)!=0).collect();
            if places.is_empty(){return Err("digit has no position in unit".into());}
            if places.len()==1{self.place(places[0],v,"hidden-single",g.clone(),trace)?;return Ok(true);}
        }}
        Ok(false)
    }
    fn locked(&mut self,trace:&mut Vec<Step>)->Result<bool,String>{
        for a in 0..self.groups.len(){for b in 0..self.groups.len(){
            if a==b{continue;}
            let g=self.groups[a].clone();let h=self.groups[b].clone();
            let overlap=g.iter().filter(|i|h.contains(i)).count();
            if overlap<2||overlap==g.len(){continue;}
            for v in 1..=9{
                if g.iter().any(|&i|self.values[i]==v){continue;}
                let places:Vec<_>=g.iter().copied().filter(|&i|self.values[i]==0&&self.domains[i]&bit(v)!=0).collect();
                if places.len()<2||!places.iter().all(|i|h.contains(i)){continue;}
                let mut changed=false;
                for &i in &h{if !g.contains(&i){changed|=self.remove(i,v,"locked-candidate",&places,trace)?;}}
                if changed{return Ok(true);}
            }
        }}
        Ok(false)
    }
    fn subsets(&mut self,k:u32,trace:&mut Vec<Step>)->Result<bool,String>{
        let t=if k==2{"naked-pair"}else{"naked-triple"};
        for g in self.groups.clone(){
            let cells:Vec<_>=g.iter().copied().filter(|&i|self.values[i]==0&&self.domains[i].count_ones()<=k).collect();
            for mask in 1u16..(1u16<<cells.len()){
                if mask.count_ones()!=k{continue;}
                let chosen:Vec<_>=cells.iter().enumerate().filter(|(i,_)|mask&(1<<*i)!=0).map(|(_,&i)|i).collect();
                let union=chosen.iter().fold(0u16,|a,&i|a|self.domains[i]);
                if union.count_ones()!=k{continue;}
                let mut changed=false;
                for &i in &g{if !chosen.contains(&i){for v in 1..=9{if union&bit(v)!=0{changed|=self.remove(i,v,t,&chosen,trace)?;}}}}
                if changed{return Ok(true);}
            }
        }
        Ok(false)
    }
    fn xwing(&mut self,trace:&mut Vec<Step>)->Result<bool,String>{
        for transpose in [false,true]{
            let cell=|r:usize,c:usize|if transpose{9*c+r}else{9*r+c};
            for v in 1..=9{
                let b=bit(v);let mut masks=[0u16;9];
                for (r,m) in masks.iter_mut().enumerate(){
                    if (0..9).any(|c|self.values[cell(r,c)]==v){continue;}
                    for c in 0..9{let i=cell(r,c);if self.values[i]==0&&self.domains[i]&b!=0{*m|=1<<c;}}
                }
                for r in 0..9{if masks[r].count_ones()!=2{continue;}
                    for s in r+1..9{
                        if masks[r]!=masks[s]{continue;}
                        let cols:Vec<_>=(0..9).filter(|&c|masks[r]&(1<<c)!=0).collect();
                        let support=vec![cell(r,cols[0]),cell(r,cols[1]),cell(s,cols[0]),cell(s,cols[1])];
                        let mut changed=false;
                        for t in 0..9{if t!=r&&t!=s{for &c in &cols{changed|=self.remove(cell(t,c),v,"x-wing",&support,trace)?;}}}
                        if changed{return Ok(true);}
                    }
                }
            }
        }
        Ok(false)
    }
}
pub fn deduct(givens:&[u8],trace:&mut Vec<Step>)->Result<bool,String>{
    let mut s=State::new(givens)?;
    loop{
        if !s.values.contains(&0){return Ok(rules::sudoku_model().accepts(&s.values));}
        if s.singles(trace)?||s.locked(trace)?||s.subsets(2,trace)?||s.subsets(3,trace)?||s.xwing(trace)?{continue;}
        return Ok(false);
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn naked_pair_removes_only_other_cells(){
        let mut s=State::new(&[0;81]).unwrap();let mut t=vec![];
        s.domains[0]=3;s.domains[1]=3;
        assert!(s.subsets(2,&mut t).unwrap());
        assert_eq!(s.domains[0],3);assert_eq!(s.domains[1],3);assert_eq!(s.domains[2]&3,0);
        assert!(t.iter().all(|x|x.action==Action::Eliminate&&x.value<=2&&x.cell!=0&&x.cell!=1));
    }
    #[test]fn locked_candidates(){
        let mut s=State::new(&[0;81]).unwrap();let mut t=vec![];
        for i in [2,9,10,11,18,19,20]{s.domains[i]&=!1;}
        assert!(s.locked(&mut t).unwrap());
        assert_eq!(s.domains[3]&1,0);assert_eq!(s.domains[0]&1,1);
    }
    #[test]fn xwing(){
        let mut s=State::new(&[0;81]).unwrap();let mut t=vec![];
        for r in [0,4]{for c in 0..9{if c!=1&&c!=6{s.domains[9*r+c]&=!1;}}}
        assert!(s.xwing(&mut t).unwrap());
        assert_eq!(s.domains[9+1]&1,0);assert_eq!(s.domains[1]&1,1);
    }
    #[test]fn solution_preserved(){
        let g:Vec<_>="530070000600195000098000060800060003400803001700020006060000280000419005000080079".bytes().map(|b|b-b'0').collect();
        let exact=solver::count(&rules::sudoku_model(),&g,2).unwrap().first.unwrap();
        let mut t=vec![];assert!(deduct(&g,&mut t).unwrap());
        for s in t{match s.action{Action::Assign=>assert_eq!(s.value,exact[s.cell]),Action::Eliminate=>assert_ne!(s.value,exact[s.cell])}}
    }
}
