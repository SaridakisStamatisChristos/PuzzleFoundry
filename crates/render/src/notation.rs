//! Shared vector notation derived from actual constraints, not just genre names.
//! Explicit rule sheets are always retained, including for unsupported overlays.
use genres::custom::CustomPuzzle;
use rules::Rule;
use std::collections::BTreeSet;
#[derive(Clone,Debug)]
pub enum Mark{
    Line{a:(f64,f64),b:(f64,f64),width:f64,gray:f64,dashed:bool},
    Circle{center:(f64,f64),radius:f64,width:f64,gray:f64},
    Label{at:(f64,f64),text:String},
}
type Point=(f64,f64);
fn line(out:&mut Vec<Mark>,a:Point,b:Point,width:f64,gray:f64,dashed:bool){
    out.push(Mark::Line{a,b,width,gray,dashed});
}
fn xy(i:usize,w:usize)->Point{((i%w)as f64,(i/w)as f64)}
fn center(i:usize,w:usize)->Point{let(x,y)=xy(i,w);(x+0.5,y+0.5)}
fn adj(a:usize,b:usize,w:usize)->bool{(a%w).abs_diff(b%w)+(a/w).abs_diff(b/w)==1}
fn connected(c:&[usize],w:usize)->bool{
    if c.is_empty(){return false;}
    let mut found=vec![c[0]];let mut k=0;
    while k<found.len(){let a=found[k];for &b in c{if adj(a,b,w)&&!found.contains(&b){found.push(b);}}k+=1;}
    found.len()==c.len()
}
fn boundary(out:&mut Vec<Mark>,cells:&[usize],w:usize,h:usize,cage:bool){
    let inset=if cage{0.10}else{0.0};
    for &i in cells{
        let(x,y)=xy(i,w);
        let neighbors=[if i%w>0{Some(i-1)}else{None},if i%w+1<w{Some(i+1)}else{None},if i/w>0{Some(i-w)}else{None},if i/w+1<h{Some(i+w)}else{None}];
        let sides=[((x+inset,y+inset),(x+inset,y+1.0-inset)),((x+1.0-inset,y+inset),(x+1.0-inset,y+1.0-inset)),((x+inset,y+inset),(x+1.0-inset,y+inset)),((x+inset,y+1.0-inset),(x+1.0-inset,y+1.0-inset))];
        for(j,nb)in neighbors.into_iter().enumerate(){
            if nb.is_none_or(|v|!cells.contains(&v)){let(a,b)=sides[j];line(out,a,b,if cage{0.022}else{0.07},0.0,cage);}
        }
    }
}
fn pair_label(tuples:&[Vec<u8>],n:u8)->Option<String>{
    let actual:BTreeSet<_>=tuples.iter().cloned().collect();
    let first=tuples.first()?;
    if first.len()!=2{return None;}
    for mode in 0..4{
        let eval=|a:u8,b:u8|match mode{
            0=>a as u32+b as u32,1=>a as u32*b as u32,2=>a.abs_diff(b)as u32,
            _=>if a.max(b)%a.min(b)==0{(a.max(b)/a.min(b))as u32}else{0}
        };
        let target=eval(first[0],first[1]);if mode==3&&target==0{continue;}
        let expected:BTreeSet<_>=(1..=n).flat_map(|a|(1..=n).filter(move|&b|eval(a,b)==target).map(move|b|vec![a,b])).collect();
        if actual==expected{return Some(format!("{}{}",target,["+","x","-","/"][mode]));}
    }
    None
}
pub fn marks(p:&CustomPuzzle)->Vec<Mark>{
    let(w,h,n)=(p.width,p.height,p.model.order as usize);
    let mut out=vec![];
    // Identify a partition of full-size, connected non-row/non-column groups.
    let mut regions=vec![];
    if w==h&&n==w{
        for rule in &p.model.rules{
            if let Rule::AllDifferent(c)=rule{
                if c.len()==n&&c.iter().any(|&i|i/w!=c[0]/w)&&c.iter().any(|&i|i%w!=c[0]%w)&&connected(c,w){
                    let mut group=c.clone();group.sort_unstable();if !regions.contains(&group){regions.push(group);}
                }
                let d1=(0..n).map(|i|i*n+i).collect::<BTreeSet<_>>();
                let d2=(0..n).map(|i|i*n+n-1-i).collect::<BTreeSet<_>>();
                let s:BTreeSet<_>=c.iter().copied().collect();
                if s==d1{line(&mut out,(0.18,0.18),(n as f64-0.18,n as f64-0.18),0.045,0.72,false);}
                if s==d2{line(&mut out,(n as f64-0.18,0.18),(0.18,n as f64-0.18),0.045,0.72,false);}
            }
        }
        let mut membership=vec![0usize;w*h];
        for group in &regions{for &i in group{membership[i]+=1;}}
        if regions.len()==n&&membership.iter().all(|&x|x==1){for c in &regions{boundary(&mut out,c,w,h,false);}}
    }
    let mut cage_specs:Vec<(Vec<usize>,String)>=vec![];
    for rule in &p.model.rules{
        match rule{
            Rule::Sum{cells,target} if cells.len()>1&&cells.len()<=3&&connected(cells,w)=>{
                cage_specs.push((cells.clone(),target.to_string()));
            }
            Rule::Table{cells,tuples} if cells.len()==2&&adj(cells[0],cells[1],w)&&p.model.order>2=>{
                if let Some(label)=pair_label(tuples,p.model.order){cage_specs.push((cells.clone(),label));}
            }
            _=>{}
        }
    }
    let mut counts=vec![0usize;w*h];
    for (c,_) in &cage_specs{for &i in c{counts[i]+=1;}}
    for(c,label)in cage_specs{
        if c.iter().all(|&i|counts[i]==1){
            boundary(&mut out,&c,w,h,true);
            let(x,y)=xy(*c.iter().min().unwrap(),w);
            out.push(Mark::Label{at:(x+0.15,y+0.28),text:label});
        }
    }
    let mut counts=vec![0usize;w*h];let mut thermos=vec![];let mut arrows=vec![];
    for rule in &p.model.rules{
        match rule{
            Rule::Less{left,right} if adj(*left,*right,w)=>{thermos.push((*left,*right));counts[*left]+=1;counts[*right]+=1;}
            Rule::Table{cells,tuples} if cells.len()==3&&adj(cells[0],cells[1],w)&&adj(cells[1],cells[2],w)=>{
                let expected:BTreeSet<_>=(1..=p.model.order).flat_map(|a|(1..=p.model.order).filter(move|&b|a as u16+b as u16<=p.model.order as u16).map(move|b|vec![a+b,a,b])).collect();
                if tuples.iter().cloned().collect::<BTreeSet<_>>()==expected{
                    arrows.push(cells.clone());for &i in cells{counts[i]+=1;}
                }
            }
            _=>{}
        }
    }
    for(a,b)in thermos{
        if counts[a]!=1||counts[b]!=1{continue;}
        line(&mut out,center(a,w),center(b,w),0.12,0.68,false);
        out.push(Mark::Circle{center:center(a,w),radius:0.21,width:0.10,gray:0.68});
    }
    for c in arrows{
        if c.iter().any(|&i|counts[i]!=1){continue;}
        let(a,b,d)=(center(c[0],w),center(c[1],w),center(c[2],w));
        let v=(b.0-a.0,b.1-a.1);
        line(&mut out,(a.0+v.0*0.25,a.1+v.1*0.25),b,0.045,0.55,false);
        line(&mut out,b,d,0.045,0.55,false);
        let v=(d.0-b.0,d.1-b.1);
        for sign in [-1.0,1.0]{line(&mut out,d,(d.0-v.0*0.2+sign*v.1*0.12,d.1-v.1*0.2-sign*v.0*0.12),0.045,0.55,false);}
        out.push(Mark::Circle{center:a,radius:0.25,width:0.045,gray:0.55});
    }
    out
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn block_boundaries_and_sum_labels(){
        let mut m=genres::custom::block_model(2,false).unwrap();
        m.rules.push(Rule::Sum{cells:vec![0,1],target:3});
        let p=CustomPuzzle{name:"test".into(),width:4,height:4,model:m,givens:vec![0;16]};
        let marks=marks(&p);
        assert!(marks.iter().any(|m|matches!(m,Mark::Line{width,..} if *width>0.06)));
        assert!(marks.iter().any(|m|matches!(m,Mark::Label{text,..} if text=="3")));
    }
    #[test]fn exact_arithmetic_label(){
        assert_eq!(pair_label(&[vec![1,3],vec![2,2],vec![3,1]],4),Some("4+".into()));
        assert!(pair_label(&[vec![1,2],vec![3,4]],4).is_none());
    }
}
