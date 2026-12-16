//! Finite-domain rules. Cells are zero-based; values are 1..=order.
use serde::{Deserialize, Serialize};
pub mod graph;
pub mod formats;
pub mod fleet;
pub mod premium;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rule {
    AllDifferent(Vec<usize>),
    Sum { cells: Vec<usize>, target: u32 },
    Less { left: usize, right: usize },
    Table { cells: Vec<usize>, tuples: Vec<Vec<u8>> },
    Connected { cells: Vec<usize>, edges: Vec<[usize;2]>, value:u8 },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Model { pub order: u8, pub cells: usize, pub rules: Vec<Rule> }
impl Model {
    pub fn validate(&self) -> Result<(), String> {
        if !(1..=16).contains(&self.order) || !(1..=256).contains(&self.cells) {
            return Err("order must be 1..16 and cells 1..256".into());
        }
        if self.rules.len() > 4096 { return Err("too many rules".into()); }
        for r in &self.rules {
            let ids = match r {
                Rule::AllDifferent(ids) => {
                    if ids.len() > self.order as usize { return Err("all-different exceeds domain".into()); }
                    ids.clone()
                }
                Rule::Sum { cells, target } => {
                    if *target < cells.len() as u32 || *target > cells.len() as u32 * self.order as u32 { return Err("sum outside bounds".into()); }
                    cells.clone()
                }
                Rule::Less { left, right } => vec![*left,*right],
                Rule::Connected{cells,edges,value}=>{
                    if cells.is_empty()||cells.len()>64||*value==0||*value>self.order{return Err("invalid connectivity domain".into());}
                    let mut pairs=std::collections::BTreeSet::new();
                    for &[a,b] in edges{
                        if a==b||!cells.contains(&a)||!cells.contains(&b)||!pairs.insert((a.min(b),a.max(b))){return Err("invalid connectivity edge".into());}
                    }
                    cells.clone()
                },
                Rule::Table{cells,tuples}=>{
                    if cells.is_empty()||cells.len()>16||tuples.is_empty()||tuples.len()>4096||tuples.iter().any(|t|t.len()!=cells.len()||t.iter().any(|&v|v==0||v>self.order)){return Err("invalid table rule".into());}
                    cells.clone()
                },
            };
            let mut seen = std::collections::BTreeSet::new();
            if ids.is_empty() || ids.iter().any(|&i| i >= self.cells || !seen.insert(i)) {
                return Err("invalid or duplicate cell index".into());
            }
        }
        Ok(())
    }
    pub fn accepts(&self, values: &[u8]) -> bool {
        if self.validate().is_err() || values.len()!=self.cells || values.iter().any(|&v| v==0 || v>self.order) {return false;}
        self.rules.iter().all(|r| match r {
            Rule::AllDifferent(ids) => { let mut m=0u32; ids.iter().all(|&i| {let b=1u32<<(values[i]-1); let fresh=m&b==0; m|=b; fresh}) },
            Rule::Sum{cells,target} => cells.iter().map(|&i|values[i] as u32).sum::<u32>()==*target,
            Rule::Less{left,right} => values[*left]<values[*right],
            Rule::Connected{cells,edges,value}=>{
                let active:Vec<_>=cells.iter().copied().filter(|&i|values[i]==*value).collect();
                if active.is_empty(){return false;}
                let mut reached=vec![active[0]];let mut k=0;
                while k<reached.len(){let a=reached[k];for &[u,v] in edges{
                    let b=if u==a{v}else if v==a{u}else{continue};
                    if active.contains(&b)&&!reached.contains(&b){reached.push(b);}
                }k+=1;}
                reached.len()==active.len()
            },
            Rule::Table{cells,tuples}=>tuples.iter().any(|t|cells.iter().zip(t).all(|(&i,&v)|values[i]==v)),
        })
    }
}
/// DSL: first non-comment line "domain ORDER CELLS"; subsequent lines:
/// "all-different CELL...", "sum TARGET CELL...", "less LEFT RIGHT".
pub fn parse(input: &str) -> Result<Model,String> {
    if input.len()>1_000_000 { return Err("rule input too large".into()); }
    let mut model=None;
    for (line_no,line) in input.lines().enumerate() {
        let line=line.split('#').next().unwrap_or("").trim();
        if line.is_empty(){continue;}
        let t:Vec<_>=line.split_whitespace().collect();
        let err=||format!("invalid rule at line {}",line_no+1);
        let num=|s:&str|s.parse::<usize>().map_err(|_|err());
        if model.is_none() {
            if t.len()!=3 || t[0]!="domain" {return Err(err());}
            let order=u8::try_from(num(t[1])?).map_err(|_|err())?;
            model=Some(Model{order,cells:num(t[2])?,rules:vec![]});
            continue;
        }
        let m=model.as_mut().ok_or_else(err)?;
        let rule=match t[0] {
            "all-different" if t.len()>=2 => Rule::AllDifferent(t[1..].iter().map(|s|num(s)).collect::<Result<_,_>>()?),
            "sum" if t.len()>=3 => Rule::Sum{target:u32::try_from(num(t[1])?).map_err(|_|err())?,cells:t[2..].iter().map(|s|num(s)).collect::<Result<_,_>>()?},
            "less" if t.len()==3 => Rule::Less{left:num(t[1])?,right:num(t[2])?},
            "connected"=>{
                let split=t.iter().position(|&s|s==":").ok_or_else(err)?;
                if split<3{return Err(err());}
                let value=u8::try_from(num(t[1])?).map_err(|_|err())?;
                let cells=t[2..split].iter().map(|s|num(s)).collect::<Result<Vec<_>,_>>()?;
                let edges=t[split+1..].iter().map(|s|{
                    let(a,b)=s.split_once('-').ok_or_else(err)?;Ok::<_,String>([num(a)?,num(b)?])
                }).collect::<Result<Vec<_>,_>>()?;
                Rule::Connected{cells,edges,value}
            },
            "table"=>{
                let split=t.iter().position(|&s|s==":").ok_or_else(err)?;
                if split<2||split+1>=t.len(){return Err(err());}
                let cells=t[1..split].iter().map(|s|num(s)).collect::<Result<Vec<_>,_>>()?;
                let tuples=t[split+1..].iter().map(|s|s.split(',').map(|x|x.parse::<u8>().map_err(|_|err())).collect::<Result<Vec<_>,_>>()).collect::<Result<Vec<_>,_>>()?;
                Rule::Table{cells,tuples}
            },
            _=>return Err(err()),
        };
        m.rules.push(rule);
        if m.rules.len()>4096 {return Err("too many rules".into());}
    }
    let m=model.ok_or("missing domain")?;
    m.validate()?; Ok(m)
}
pub fn sudoku_model() -> Model {
    let mut rules=Vec::new();
    for i in 0..9 {
        rules.push(Rule::AllDifferent((0..9).map(|j|9*i+j).collect()));
        rules.push(Rule::AllDifferent((0..9).map(|j|9*j+i).collect()));
        rules.push(Rule::AllDifferent((0..9).map(|j|27*(i/3)+3*(i%3)+9*(j/3)+j%3).collect()));
    }
    Model{order:9,cells:81,rules}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn dsl() {
        let m=parse("domain 3 3\nall-different 0 1 2\nsum 6 0 1 2\nless 0 2").unwrap();
        assert!(m.accepts(&[1,2,3])); assert!(!m.accepts(&[3,2,1]));
        for bad in ["","domain 257 3","domain 3 2\nless 0 0","domain 3 2\nall-different 2","domain 3 2\nsum 9 0 1"] { assert!(parse(bad).is_err()); }
    }
}

pub mod killer;
