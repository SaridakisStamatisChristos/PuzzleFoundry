//! Independent Sudoku verification via Algorithm X exact cover.
//! No calls to the finite-domain solver or its propagation.
use crate::Search;
pub fn count(givens:&[u8],limit:u32)->Result<Search,String>{
    if givens.len()!=81 || givens.iter().any(|&v|v>9) || limit==0{return Err("invalid Sudoku or limit".into());}
    let mut rows=Vec::<[usize;4]>::new();
    let mut labels=Vec::new();
    let mut by_col=vec![Vec::<usize>::new();324];
    for (cell,&given) in givens.iter().enumerate(){
        let r=cell/9;let c=cell%9;let boxid=r/3*3+c/3;
        for v in 0..9{
            if given!=0 && given!=v as u8+1{continue;}
            let cs=[cell,81+r*9+v,162+c*9+v,243+boxid*9+v];
            let k=rows.len();rows.push(cs);labels.push((cell,v as u8+1));
            for col in cs {by_col[col].push(k);}
        }
    }
    let mut out=Search::empty();
    let mut ctx=Ctx{rows:&rows,labels:&labels,by_col:&by_col,limit,out:&mut out};
    ctx.dfs(&mut [false;324],&mut [0;81]);
    Ok(out)
}
struct Ctx<'a>{rows:&'a[[usize;4]],labels:&'a[(usize,u8)],by_col:&'a[Vec<usize>],limit:u32,out:&'a mut Search}
impl Ctx<'_>{
    fn dfs(&mut self,used:&mut[bool;324],values:&mut[u8;81]){
        if self.out.count>=self.limit{return;}
        self.out.nodes+=1;
        let mut best:Option<Vec<usize>>=None;
        for c in 0..324{
            if used[c]{continue;}
            let candidates:Vec<_>=self.by_col[c].iter().copied().filter(|&r|self.rows[r].iter().all(|&k|!used[k])).collect();
            if candidates.is_empty(){return;}
            if best.as_ref().map_or(true,|b|candidates.len()<b.len()){best=Some(candidates);}
            if best.as_ref().is_some_and(|b|b.len()==1){break;}
        }
        if let Some(best)=best{
            for r in best{
                if self.out.count>=self.limit{break;}
                let cols=self.rows[r];let (i,v)=self.labels[r];
                for c in cols{used[c]=true;}values[i]=v;
                self.dfs(used,values);
                values[i]=0;for c in cols{used[c]=false;}
            }
        }else{
            self.out.count+=1;
            if self.out.first.is_none(){self.out.first=Some(values.to_vec());}
        }
    }
}
