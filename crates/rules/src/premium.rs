//! Physical puzzle specifications and checked finite-domain relaxations.
//! For network/ship puzzles, the solver model deliberately omits the global
//! topology/fleet condition. A unique solution of this SUPERSET, which also
//! satisfies the conventional rule, proves uniqueness of the full puzzle.
use crate::{Model,Rule};
use serde::{Serialize,Deserialize};
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Run{pub cells:Vec<usize>,pub target:u32}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Cage{pub cells:Vec<usize>,pub op:String,pub target:u32}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="snake_case")]
pub enum Spec{
    Kakuro{n:usize,white:Vec<usize>,runs:Vec<Run>},
    CrossSums{n:usize,white:Vec<usize>,runs:Vec<Run>},
    Arithmetic{n:usize,cages:Vec<Cage>},
    Stars{n:usize,regions:Vec<usize>,stars:usize},
    Ships{n:usize,rows:Vec<u32>,cols:Vec<u32>},
    Bridges{side:usize,islands:Vec<usize>,degrees:Vec<u32>},
    Loop{n:usize,clues:Vec<Option<u32>>},
    Path{width:usize,height:usize,knight:bool,start:usize,end:usize},
}
pub fn adj(a:usize,b:usize,w:usize)->bool{(a/w).abs_diff(b/w)+(a%w).abs_diff(b%w)==1}
fn connected(ids:&[usize],w:usize)->bool{
    if ids.is_empty(){return false;}let mut q=vec![ids[0]];let mut k=0;
    while k<q.len(){let a=q[k];for &b in ids{if adj(a,b,w)&&!q.contains(&b){q.push(b);}}k+=1;}q.len()==ids.len()
}
pub fn runs(n:usize,white:&[usize])->Vec<Vec<usize>>{
    let mut out=vec![];
    for horizontal in [true,false]{for r in 0..n{
        let mut line=vec![];
        for c in 0..=n{
            let i=if horizontal{r*n+c}else{c*n+r};
            if c<n&&white.contains(&i){line.push(i);}else if !line.is_empty(){out.push(std::mem::take(&mut line));}
        }
    }}out
}
fn tuples(k:usize,n:u8,accept:impl Fn(&[u8])->bool,distinct:bool)->Vec<Vec<u8>>{
    fn rec(k:usize,n:u8,a:&mut Vec<u8>,o:&mut Vec<Vec<u8>>,accept:&impl Fn(&[u8])->bool,distinct:bool){
        if a.len()==k{if accept(a){o.push(a.clone());}return;}
        for v in 1..=n{if !distinct||!a.contains(&v){a.push(v);rec(k,n,a,o,accept,distinct);a.pop();}}
    }
    let mut o=vec![];rec(k,n,&mut vec![],&mut o,&accept,distinct);o
}
fn cardinality(r:&mut Vec<Rule>,cells:Vec<usize>,k:usize){
    // Binary values 1/2, where 2 denotes occupied/selected.
    if cells.len()<=16&&k<=4{
        let ts=(0..1usize<<cells.len()).filter(|m|m.count_ones()as usize==k).map(|m|(0..cells.len()).map(|i|if m&(1<<i)!=0{2}else{1}).collect::<Vec<_>>()).collect::<Vec<_>>();
        if !ts.is_empty()&&ts.len()<=4096{r.push(Rule::Table{cells,tuples:ts});return;}
    }
    r.push(Rule::Sum{target:(cells.len()+k)as u32,cells});
}
pub fn arithmetic_value(op:&str,v:&[u8])->Option<u32>{
    match op{
        "+"=>Some(v.iter().map(|&x|x as u32).sum()),
        "x"=>Some(v.iter().map(|&x|x as u32).product()),
        "-" if v.len()==2=>Some(v[0].abs_diff(v[1])as u32),
        "/" if v.len()==2&&v[0].min(v[1])>0&&v[0].max(v[1])%v[0].min(v[1])==0=>Some((v[0].max(v[1])/v[0].min(v[1]))as u32),
        _=>None,
    }
}
pub fn grid_edges(w:usize,h:usize,mode:u8)->Vec<[usize;2]>{
    let mut e=vec![];for a in 0..w*h{for b in a+1..w*h{
        let dx=(a%w).abs_diff(b%w);let dy=(a/w).abs_diff(b/w);
        if match mode{0=>dx+dy==1,1=>dx.min(dy)==1&&dx.max(dy)==2,_=>dx.max(dy)==1}{e.push([a,b]);}
    }}e
}
pub fn bridge_edges(side:usize,islands:&[usize])->Vec<[usize;2]>{
    let mut out=vec![];
    for(a,&i)in islands.iter().enumerate(){for(b,&j)in islands.iter().enumerate().skip(a+1){
        let same_row=i/side==j/side;let same_col=i%side==j%side;
        if same_row&&!islands.iter().any(|&p|p/side==i/side&&i<p&&p<j)||same_col&&!islands.iter().any(|&p|p%side==i%side&&i<p&&p<j){out.push([a,b]);}
    }}out
}
pub fn crossing(side:usize,islands:&[usize],a:[usize;2],b:[usize;2])->bool{
    let coords=|e:[usize;2]|{let i=islands[e[0]];let j=islands[e[1]];((i%side,i/side),(j%side,j/side))};
    let (a,b)=(coords(a),coords(b));let(h,v)=if a.0.1==a.1.1{(a,b)}else{(b,a)};
    h.0.1==h.1.1&&v.0.0==v.1.0&&h.0.0<v.0.0&&v.0.0<h.1.0&&v.0.1<h.0.1&&h.0.1<v.1.1
}
pub fn cell_edges(n:usize,i:usize,edges:&[[usize;2]])->Vec<usize>{
    let w=n+1;let a=(i/n)*w+i%n;
    [[a,a+1],[a,a+w],[a+1,a+w+1],[a+w,a+w+1]].iter().map(|x|edges.iter().position(|e|e==x).unwrap()).collect()
}
fn degree(r:&mut Vec<Rule>,edges:&[[usize;2]],vertices:usize,endpoints:Option<(usize,usize)>){
    for v in 0..vertices{
        let cells:Vec<_>=(0..edges.len()).filter(|&i|edges[i].contains(&v)).collect();
        let ts=(0..1usize<<cells.len()).filter(|m|{
            let k=m.count_ones();match endpoints{None=>k==0||k==2,Some((a,b))=>k==if v==a||v==b{1}else{2}}
        }).map(|m|(0..cells.len()).map(|i|if m&(1<<i)==0{1}else{2}).collect()).collect();
        r.push(Rule::Table{cells,tuples:ts});
    }
}
impl Spec{
    pub fn name(&self)->&'static str{match self{Self::Kakuro{..}=>"kakuro-premium",Self::CrossSums{..}=>"cross-sums-premium",Self::Arithmetic{..}=>"arithmetic-premium",Self::Stars{..}=>"star-battle-premium",Self::Ships{..}=>"battleships-premium",Self::Bridges{..}=>"bridges-premium",Self::Loop{..}=>"slitherlink-premium",Self::Path{knight:true,..}=>"knight-path-premium",Self::Path{knight:false,..}=>"king-path-premium"}}
    pub fn model(&self)->Result<(Model,usize,usize,Vec<u8>),String>{
        let mut r=vec![];
        let(order,w,h,g)=match self{
            Self::Kakuro{n,white,runs:clues}|Self::CrossSums{n,white,runs:clues}=>{
                let n=*n;if !(5..=15).contains(&n)||white.is_empty()||white.windows(2).any(|p|p[0]>=p[1])||white.iter().any(|&i|i>=n*n||i/n==0||i%n==0){return Err("invalid cross-sum layout".into());}
                let expected=runs(n,white);
                if expected.len()!=clues.len()||expected.iter().zip(clues).any(|(a,b)|a!=&b.cells||!(2..=4).contains(&a.len())){return Err("invalid cross-sum runs".into());}
                for c in clues{let ts=tuples(c.cells.len(),9,|v|v.iter().map(|&x|x as u32).sum::<u32>()==c.target,true);if ts.is_empty(){return Err("impossible sum".into());}
                    r.push(Rule::Table{cells:c.cells.clone(),tuples:ts});}
                (9,n,n,(0..n*n).map(|i|if white.contains(&i){0}else{1}).collect())
            }
            Self::Arithmetic{n,cages}=>{
                let n=*n;if !(4..=8).contains(&n){return Err("arithmetic size".into());}
                for i in 0..n{for ids in [(0..n).map(|j|i*n+j).collect(),(0..n).map(|j|j*n+i).collect()]{r.push(Rule::AllDifferent(ids));}}
                let mut covered:Vec<usize>=vec![];
                for c in cages{
                    if !(1..=4).contains(&c.cells.len())||c.cells.iter().any(|&i|i>=n*n)||c.cells.windows(2).any(|p|p[0]>=p[1])||!connected(&c.cells,n){return Err("invalid arithmetic cage".into());}
                    covered.extend(&c.cells);
                    let ts=tuples(c.cells.len(),n as u8,|v|arithmetic_value(&c.op,v)==Some(c.target)&&v.iter().enumerate().all(|(i,&a)|(0..i).all(|j|a!=v[j]||(c.cells[i]/n!=c.cells[j]/n&&c.cells[i]%n!=c.cells[j]%n))),false);
                    if ts.is_empty(){return Err("impossible arithmetic cage".into());}
                    r.push(Rule::Table{cells:c.cells.clone(),tuples:ts});
                }
                covered.sort_unstable();if covered!=(0..n*n).collect::<Vec<_>>(){return Err("cages must partition board".into());}
                (n as u8,n,n,vec![0;n*n])
            }
            Self::Stars{n,regions,stars}=>{
                let(n,k)=(*n,*stars);if !matches!((n,k),(10,2)|(12,2))||regions.len()!=n*n||regions.iter().any(|&i|i>=n){return Err("invalid star layout".into());}
                for i in 0..n{
                    let ids:Vec<_>=(0..n*n).filter(|&j|regions[j]==i).collect();
                    if ids.len()<k||!connected(&ids,n){return Err("invalid star region".into());}
                    for cells in [(0..n).map(|j|i*n+j).collect(),(0..n).map(|j|j*n+i).collect(),ids]{cardinality(&mut r,cells,k);}
                }
                for a in 0..n*n{for b in a+1..n*n{if (a/n).abs_diff(b/n)<=1&&(a%n).abs_diff(b%n)<=1{r.push(Rule::Table{cells:vec![a,b],tuples:vec![vec![1,1],vec![1,2],vec![2,1]]});}}}
                (2,n,n,vec![0;n*n])
            }
            Self::Ships{n,rows,cols}=>{
                let n=*n;if n!=10||rows.len()!=n||cols.len()!=n||rows.iter().chain(cols).any(|&v|v>n as u32)||rows.iter().sum::<u32>()!=20||cols.iter().sum::<u32>()!=20{return Err("invalid fleet clues".into());}
                for i in 0..n{cardinality(&mut r,(0..n).map(|j|i*n+j).collect(),rows[i]as usize);cardinality(&mut r,(0..n).map(|j|j*n+i).collect(),cols[i]as usize);}
                for a in 0..n*n{for b in a+1..n*n{if (a/n).abs_diff(b/n)==1&&(a%n).abs_diff(b%n)==1{r.push(Rule::Table{cells:vec![a,b],tuples:vec![vec![1,1],vec![1,2],vec![2,1]]});}}}
                for horizontal in [true,false]{for i in 0..n{for j in 0..=n-5{
                    let cells=(j..j+5).map(|k|if horizontal{i*n+k}else{k*n+i}).collect();
                    r.push(Rule::Table{cells,tuples:(0..31).map(|m|(0..5).map(|i|if m&(1<<i)==0{1}else{2}).collect()).collect()});
                }}}
                (2,n,n,vec![0;n*n])
            }
            Self::Bridges{side,islands,degrees}=>{
                let n=*side;if !(5..=15).contains(&n)||!(10..=30).contains(&islands.len())||islands.windows(2).any(|p|p[0]>=p[1])||islands.iter().any(|&i|i>=n*n)||degrees.len()!=islands.len(){return Err("invalid islands".into());}
                let e=bridge_edges(n,islands);
                for i in 0..islands.len(){let cells:Vec<_>=(0..e.len()).filter(|&j|e[j].contains(&i)).collect();let k=degrees[i];if k==0||k>2*cells.len()as u32{return Err("invalid bridge degree".into());}
                    let ts=tuples(cells.len(),3,|v|v.iter().map(|&x|(x-1)as u32).sum::<u32>()==k,false);
                    r.push(Rule::Table{cells,tuples:ts});
                }
                for a in 0..e.len(){for b in a+1..e.len(){if crossing(n,islands,e[a],e[b]){
                    r.push(Rule::Table{cells:vec![a,b],tuples:vec![vec![1,1],vec![1,2],vec![1,3],vec![2,1],vec![3,1]]});
                }}}
                (3,e.len(),1,vec![0;e.len()])
            }
            Self::Loop{n,clues}=>{
                let n=*n;if !(4..=7).contains(&n)||clues.len()!=n*n||clues.iter().flatten().any(|&x|x>3){return Err("invalid loop clues".into());}
                let e=grid_edges(n+1,n+1,0);degree(&mut r,&e,(n+1)*(n+1),None);
                for(i,c)in clues.iter().enumerate(){if let Some(k)=c{cardinality(&mut r,cell_edges(n,i,&e),*k as usize);}}
                (2,e.len(),1,vec![0;e.len()])
            }
            Self::Path{width,height,knight,start,end}=>{
                let(w,h)=(*width,*height);if !(4..=6).contains(&w)||!(4..=6).contains(&h)||*start>=w*h||*end>=w*h||start==end{return Err("invalid path layout".into());}
                let e=grid_edges(w,h,if *knight{1}else{2});degree(&mut r,&e,w*h,Some((*start,*end)));
                (2,e.len(),1,vec![0;e.len()])
            }
        };
        let m=Model{order,cells:w*h,rules:r};m.validate()?;Ok((m,w,h,g))
    }
    pub fn edges(&self)->Option<(Vec<usize>,usize,Vec<[usize;2]>)>{
        match self{
            Self::Bridges{side,islands,..}=>Some((islands.clone(),*side,bridge_edges(*side,islands))),
            Self::Loop{n,..}=>Some(((0..(n+1)*(n+1)).collect(),n+1,grid_edges(n+1,n+1,0))),
            Self::Path{width,height,knight,..}=>Some(((0..width*height).collect(),*width,grid_edges(*width,*height,if *knight{1}else{2}))),
            _=>None,
        }
    }
    pub fn accepts(&self,v:&[u8])->bool{
        let Ok((m,_,_,_))=self.model()else{return false;};if !m.accepts(v){return false;}
        if let Self::Ships{n,..}=self{
            let mut seen=vec![];let mut fleet=vec![];
            for i in 0..v.len(){if v[i]==2&&!seen.contains(&i){
                let mut q=vec![i];let mut k=0;seen.push(i);
                while k<q.len(){let a=q[k];for j in 0..v.len(){if v[j]==2&&adj(a,j,*n)&&!seen.contains(&j){q.push(j);seen.push(j);}}k+=1;}
                if !q.iter().all(|&j|j/ *n==i/ *n)&&!q.iter().all(|&j|j% *n==i% *n){return false;}fleet.push(q.len());
            }}
            fleet.sort_unstable();return fleet==[1,1,1,1,2,2,2,3,3,4];
        }
        if let Some((nodes,_,edges))=self.edges(){
            let active:Vec<_>=edges.iter().zip(v).filter(|&(_,x)|*x>1).map(|(e,_)|*e).collect();
            if active.is_empty(){return false;}let mut q=vec![active[0][0]];let mut k=0;
            while k<q.len(){let a=q[k];for &[u,b] in &active{let j=if u==a{b}else if b==a{u}else{continue};if !q.contains(&j){q.push(j);}}k+=1;}
            if matches!(self,Self::Loop{..}){return active.iter().all(|e|q.contains(&e[0])&&q.contains(&e[1]));}
            return q.len()==nodes.len();
        }true
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn crossing_and_topology(){
        assert_eq!(bridge_edges(5,&[2,10,14,22]),vec![[0,3],[1,2]]);
        assert!(crossing(5,&[2,10,14,22],[0,3],[1,2]));
        let s=Spec::Loop{n:4,clues:vec![None;16]};let(_,_,e)=s.edges().unwrap();
        let mut v=vec![1;e.len()];for i in [0,15]{for j in cell_edges(4,i,&e){v[j]=2;}}
        assert!(s.model().unwrap().0.accepts(&v));assert!(!s.accepts(&v));
    }
}
