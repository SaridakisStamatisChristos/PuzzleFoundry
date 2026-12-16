//! Advanced human-style deductions. No recursive guess/search is used here.
//! For chains, each edge is a binary implication of a Sudoku exactly-one
//! constraint. A literal implying its complement proves the complement.
use super::{State,bit,Step};
use std::collections::VecDeque;
const NODES:usize=81*9*2;
const LIMIT:usize=16;
fn lit(i:usize,v:u8,positive:bool)->usize{2*(9*i+v as usize-1)+usize::from(!positive)}
pub(super) fn node(l:i32)->Option<usize>{
    let a=l.unsigned_abs()as usize;
    (1..=729).contains(&a).then(||2*(a-1)+usize::from(l<0))
}
fn signed(n:usize)->i32{let v=(n/2+1)as i32;if n%2==0{v}else{-v}}
impl State{
    pub(super) fn hidden(&mut self,k:u32,t:&mut Vec<Step>)->Result<bool,String>{
        let technique=match k{2=>"hidden-pair",3=>"hidden-triple",_=>"hidden-quad"};
        for g in self.groups.clone(){
            let mut used=0;for &i in &g{if self.values[i]!=0{used|=bit(self.values[i]);}}
            for digits in 1u16..512{
                if digits.count_ones()!=k||digits&used!=0{continue;}
                let chosen:Vec<_>=g.iter().copied().filter(|&i|self.values[i]==0&&self.domains[i]&digits!=0).collect();
                if chosen.len()!=k as usize{continue;}
                if (1..=9).any(|v|digits&bit(v)!=0&&!chosen.iter().any(|&i|self.domains[i]&bit(v)!=0)){continue;}
                let mut changed=false;
                for &i in &chosen{for v in 1..=9{if digits&bit(v)==0{changed|=self.remove(i,v,technique,&chosen,t)?;}}}
                if changed{return Ok(true);}
            }
        }Ok(false)
    }
    pub(super) fn fish(&mut self,k:u32,t:&mut Vec<Step>)->Result<bool,String>{
        let technique=if k==3{"swordfish"}else{"jellyfish"};
        for transpose in [false,true]{
            let cell=|r:usize,c:usize|if transpose{9*c+r}else{9*r+c};
            for v in 1..=9{
                let mut masks=[0u16;9];
                for (r,m) in masks.iter_mut().enumerate(){
                    if (0..9).any(|c|self.values[cell(r,c)]==v){continue;}
                    for c in 0..9{let i=cell(r,c);if self.values[i]==0&&self.domains[i]&bit(v)!=0{*m|=1<<c;}}
                }
                for base in 1u16..512{
                    if base.count_ones()!=k{continue;}
                    let rows:Vec<_>=(0..9).filter(|r|base&(1<<r)!=0).collect();
                    if rows.iter().any(|&r|!(2..=k).contains(&masks[r].count_ones())){continue;}
                    let cover=rows.iter().fold(0,|m,&r|m|masks[r]);
                    if cover.count_ones()!=k{continue;}
                    let mut support=vec![];
                    for &r in &rows{for c in 0..9{if masks[r]&(1<<c)!=0{support.push(cell(r,c));}}}
                    let mut changed=false;
                    for r in 0..9{if base&(1<<r)==0{for c in 0..9{if cover&(1<<c)!=0{changed|=self.remove(cell(r,c),v,technique,&support,t)?;}}}}
                    if changed{return Ok(true);}
                }
            }
        }Ok(false)
    }
    pub(super) fn wing(&mut self,xyz:bool,t:&mut Vec<Step>)->Result<bool,String>{
        let count=if xyz{3}else{2};
        for pivot in 0..81{
            let p=self.domains[pivot];
            if self.values[pivot]!=0||p.count_ones()!=count{continue;}
            let arms:Vec<_>=self.peers[pivot].iter().copied().filter(|&i|self.values[i]==0&&self.domains[i].count_ones()==2).collect();
            for (j,&a) in arms.iter().enumerate(){for &b in &arms[j+1..]{
                let x=self.domains[a];let y=self.domains[b];let z=x&y;
                if z.count_ones()!=1{continue;}
                if xyz{
                    if (x|y)!=p||(z&p)!=z{continue;}
                }else if z&p!=0||(x&p).count_ones()!=1||(y&p).count_ones()!=1||((x|y)&p)!=p{continue;}
                let v=super::value(z);let support=[pivot,a,b];
                let targets:Vec<_>=self.peers[a].iter().copied().filter(|i|*i!=pivot&&*i!=b&&self.peers[b].contains(i)&&(!xyz||self.peers[pivot].contains(i))).collect();
                let mut changed=false;
                for i in targets{changed|=self.remove(i,v,if xyz{"xyz-wing"}else{"xy-wing"},&support,t)?;}
                if changed{return Ok(true);}
            }}
        }Ok(false)
    }
    pub(super) fn implications(&self)->Vec<Vec<usize>>{
        let mut edges=vec![vec![];NODES];
        let mut add_group=|candidates:&[(usize,u8)]|{
            for (a,&(i,v)) in candidates.iter().enumerate(){
                for (b,&(j,w)) in candidates.iter().enumerate(){if a!=b{
                    edges[lit(i,v,true)].push(lit(j,w,false));
                    if candidates.len()==2{edges[lit(i,v,false)].push(lit(j,w,true));}
                }}
            }
        };
        for i in 0..81{if self.values[i]==0{
            let c:Vec<_>=(1..=9).filter(|&v|self.domains[i]&bit(v)!=0).map(|v|(i,v)).collect();
            add_group(&c);
        }}
        for g in &self.groups{for v in 1..=9{
            if g.iter().any(|&i|self.values[i]==v){continue;}
            let c:Vec<_>=g.iter().copied().filter(|&i|self.values[i]==0&&self.domains[i]&bit(v)!=0).map(|i|(i,v)).collect();
            add_group(&c);
        }}
        for e in &mut edges{e.sort_unstable();e.dedup();}
        edges
    }
    pub(super) fn alternating(&mut self,t:&mut Vec<Step>)->Result<bool,String>{
        let edges=self.implications();
        for i in 0..81{if self.values[i]==0{for v in 1..=9{if self.domains[i]&bit(v)!=0{
            for positive in [true,false]{
                let start=lit(i,v,positive);let target=start^1;
                if let Some(chain)=path(&edges,start,target){
                    let support=chain.iter().map(|n|n/18).collect::<Vec<_>>();
                    if positive{self.remove(i,v,"alternating-chain",&support,t)?;}
                    else{self.place(i,v,"alternating-chain",support,t)?;}
                    let step=t.last_mut().ok_or("missing chain step")?;
                    step.chain=chain.into_iter().map(signed).collect();
                    return Ok(true);
                }
            }
        }}}}Ok(false)
    }
}
fn path(edges:&[Vec<usize>],start:usize,target:usize)->Option<Vec<usize>>{
    let mut prev=vec![usize::MAX;NODES];let mut depth=vec![0;NODES];
    let mut queue=VecDeque::from([start]);prev[start]=start;
    while let Some(a)=queue.pop_front(){
        if a==target{
            let mut chain=vec![a];let mut p=a;
            while p!=start{p=prev[p];chain.push(p);}
            chain.reverse();return Some(chain);
        }
        if depth[a]>=LIMIT{continue;}
        for &b in &edges[a]{if prev[b]==usize::MAX{prev[b]=a;depth[b]=depth[a]+1;queue.push_back(b);}}
    }None
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn hidden_pair(){
        let mut s=State::new(&[0;81]).unwrap();let mut t=vec![];
        for i in 2..9{s.domains[i]&=!3;}
        assert!(s.hidden(2,&mut t).unwrap());assert_eq!(s.domains[0],3);assert_eq!(s.domains[1],3);
    }
    #[test]fn swordfish(){
        let mut s=State::new(&[0;81]).unwrap();let mut t=vec![];
        for(r,cols)in [(0,[1,4]),(3,[4,7]),(6,[1,7])]{for c in 0..9{if !cols.contains(&c){s.domains[r*9+c]&=!1;}}}
        assert!(s.fish(3,&mut t).unwrap());assert_eq!(s.domains[10]&1,0);assert_eq!(s.domains[1]&1,1);
    }
    #[test]fn xy_and_xyz_wings(){
        let mut s=State::new(&[0;81]).unwrap();let mut t=vec![];
        s.domains[0]=3;s.domains[3]=5;s.domains[27]=6;
        assert!(s.wing(false,&mut t).unwrap());assert_eq!(s.domains[30]&4,0);
        let mut s=State::new(&[0;81]).unwrap();let mut t=vec![];
        s.domains[0]=7;s.domains[1]=5;s.domains[9]=6;
        assert!(s.wing(true,&mut t).unwrap());assert_eq!(s.domains[10]&4,0);
    }
    #[test]fn signed_implication_paths(){
        let mut s=State::new(&[0;81]).unwrap();
        s.domains[0]=3;
        let edges=s.implications();
        assert!(edges[lit(0,1,false)].contains(&lit(0,2,true)));
        assert!(edges[lit(0,1,true)].contains(&lit(0,2,false)));
        assert!(edges[lit(0,1,true)].contains(&lit(1,1,false)));
        assert!(!edges[lit(1,1,false)].contains(&lit(0,1,true)));
        for i in 0..NODES{assert_eq!(node(signed(i)),Some(i));}
        let mut e=vec![vec![];NODES];e[0].push(4);e[4].push(7);e[7].push(1);
        assert_eq!(path(&e,0,1),Some(vec![0,4,7,1]));assert!(path(&e,1,0).is_none());
    }
}
