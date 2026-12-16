import {physicalLayout,checkPhysical} from "./physical.mjs";
// Independent browser-side validation. No network, dependencies or executable
// user-supplied rules. This checks completed boards, not uniqueness proofs.
const integer=(x,min,max)=>Number.isInteger(x)&&x>=min&&x<=max;
const array=(v,n)=>Array.isArray(v)&&v.length===n;
function fail(msg){throw new Error(msg);}
function unit(a){return new Set(a).size===a.length;}
function runs(a){const out=[];let n=0;for(const x of a){if(x===1)n++;else if(n){out.push(n);n=0;}}if(n)out.push(n);return out;}
const equal=(a,b)=>a.length===b.length&&a.every((x,i)=>x===b[i]);
function idsValid(ids,n){return Array.isArray(ids)&&ids.length>0&&ids.length<=n&&unit(ids)&&ids.every(i=>integer(i,0,n-1));}
function validateCustom(p){
  const {width:w,height:h,model:m,givens:g}=p;
  if(!integer(w,1,256)||!integer(h,1,256)||w*h>256||!m||m.cells!==w*h||!integer(m.order,1,16)||!array(g,w*h)||!g.every(x=>integer(x,0,m.order))||!Array.isArray(m.rules)||m.rules.length>4096)fail("Invalid custom puzzle.");
  for(const rule of m.rules){
    if(!rule||typeof rule!=="object"||Object.keys(rule).length!==1)fail("Invalid rule.");
    const [tag]=Object.keys(rule),v=rule[tag];
    if(tag==="AllDifferent"){if(!idsValid(v,m.cells)||v.length>m.order)fail("Invalid all-different rule.");}
    else if(tag==="Less"){if(!v||!idsValid([v.left,v.right],m.cells))fail("Invalid inequality.");}
    else if(tag==="Sum"){if(!v||!idsValid(v.cells,m.cells)||!integer(v.target,v.cells.length,v.cells.length*m.order))fail("Invalid sum.");}
    else if(tag==="Connected"){
      if(!v||!idsValid(v.cells,m.cells)||v.cells.length>64||!integer(v.value,1,m.order)||!Array.isArray(v.edges))fail("Invalid connectivity rule.");
      const pairs=new Set();
      for(const e of v.edges){if(!array(e,2)||e[0]===e[1]||!e.every(i=>v.cells.includes(i)))fail("Invalid graph edge.");const key=[...e].sort((a,b)=>a-b).join(":");if(pairs.has(key))fail("Duplicate graph edge.");pairs.add(key);}
    }
    else if(tag==="Table"){if(!v||!idsValid(v.cells,m.cells)||v.cells.length>16||!Array.isArray(v.tuples)||!integer(v.tuples.length,1,4096)||!v.tuples.every(t=>array(t,v.cells.length)&&t.every(x=>integer(x,1,m.order))))fail("Invalid tuple table.");}
    else fail("Unsupported rule.");
  }
  return {kind:"custom",width:w,height:h,order:m.order,givens:g.slice(),rules:m.rules,title:String(p.name||"Custom puzzle").slice(0,80)};
}
export function normalize(raw){
  if(!raw||typeof raw!=="object")fail("Invalid puzzle file.");
  const p=raw.puzzle??raw;let board;
  if(p.genre==="number_placement"){
    if(!array(p.givens,81)||!p.givens.every(x=>integer(x,0,9)))fail("Invalid number grid.");
    board={kind:"number",width:9,height:9,order:9,givens:p.givens.slice(),title:"Number placement"};
  }else if(p.genre==="picture_grid"){
    const rows=p.clues?.rows,cols=p.clues?.cols;
    const limit=raw.schema==="puzzlefoundry-nonogram-premium-v1"?50:12;
    if(!Array.isArray(rows)||!Array.isArray(cols)||!integer(rows.length,1,limit)||!integer(cols.length,1,limit))fail("Invalid picture dimensions.");
    for(const [lines,n] of [[rows,cols.length],[cols,rows.length]])for(const a of lines){
      if(!Array.isArray(a)||!a.every(x=>integer(x,1,n))||a.reduce((s,x)=>s+x,0)+Math.max(0,a.length-1)>n)fail("Invalid picture clues.");
    }
    board={kind:"picture",width:cols.length,height:rows.length,order:2,givens:Array(rows.length*cols.length).fill(0),rows,cols,title:"Picture logic"};
  }else board=validateCustom(p);
  if(raw.schema==="puzzlefoundry-physical-v1"){board.physical=raw.spec;if(!physicalLayout(board))fail("Invalid physical specification.");}
  // Hints are optional and only accepted if the embedded witness satisfies
  // the displayed constraints. This is not a proof verification in the browser.
  const sol=raw.proof?.solution??raw.certificate?.solution;
  if(Array.isArray(sol)){
    const candidate=board.kind==="picture"?sol.map(x=>integer(x,0,1)?x+1:0):sol.slice();
    if(check(board,candidate))board.solution=candidate;
  }
  return board;
}
export function check(p,v){
  if(!array(v,p.width*p.height)||!v.every(x=>integer(x,1,p.order))||p.givens.some((g,i)=>g!==0&&g!==v[i]))return false;
  const w=p.width,h=p.height;
  if(p.kind==="number"){
    for(let i=0;i<9;i++){
      if(!unit(v.slice(i*9,i*9+9))||!unit(Array.from({length:9},(_,j)=>v[j*9+i]))||!unit(Array.from({length:9},(_,j)=>v[27*Math.floor(i/3)+3*(i%3)+9*Math.floor(j/3)+j%3])))return false;
    }return true;
  }
  if(p.kind==="picture"){
    for(let r=0;r<h;r++)if(!equal(runs(v.slice(r*w,r*w+w).map(x=>x-1)),p.rows[r]))return false;
    for(let c=0;c<w;c++)if(!equal(runs(Array.from({length:h},(_,r)=>v[r*w+c]-1)),p.cols[c]))return false;
    return true;
  }
  if(p.physical&&!checkPhysical(p,v))return false;
  return p.rules.every(rule=>{
    if(rule.AllDifferent)return unit(rule.AllDifferent.map(i=>v[i]));
    if(rule.Less)return v[rule.Less.left]<v[rule.Less.right];
    if(rule.Sum)return rule.Sum.cells.reduce((s,i)=>s+v[i],0)===rule.Sum.target;
    if(rule.Connected){
      const c=rule.Connected,active=new Set(c.cells.filter(i=>v[i]===c.value));
      if(!active.size)return false;
      const seen=new Set(),queue=[active.values().next().value];seen.add(queue[0]);
      for(let k=0;k<queue.length;k++)for(const [a,b] of c.edges){
        const j=a===queue[k]?b:b===queue[k]?a:null;
        if(j!==null&&active.has(j)&&!seen.has(j)){seen.add(j);queue.push(j);}
      }
      return seen.size===active.size;
    }
    if(rule.Table)return rule.Table.tuples.some(t=>rule.Table.cells.every((i,j)=>v[i]===t[j]));
    return false;
  });
}
export function rulesText(p){
  const coord=i=>"R"+(Math.floor(i/p.width)+1)+"C"+(i%p.width+1);
  const ids=a=>a.map(coord).join(", ");
  if(p.kind==="number")return ["Use digits 1–9 once per row, column and 3×3 box."];
  if(p.kind==="picture")return ["Mark every cell filled or empty. Each row and column must match its ordered runs of filled cells."];
  return p.rules.map(rule=>{
    if(rule.AllDifferent)return "All different: "+ids(rule.AllDifferent);
    if(rule.Less)return coord(rule.Less.left)+" < "+coord(rule.Less.right);
    if(rule.Sum)return "Sum "+rule.Sum.target+": "+ids(rule.Sum.cells);
    if(rule.Connected){const c=rule.Connected;return "Nonempty connected value "+c.value+" among "+ids(c.cells)+". Links: "+c.edges.map(([a,b])=>coord(a)+"-"+coord(b)).join(", ");}
    if(rule.Table)return "Allowed tuples for "+ids(rule.Table.cells)+": "+rule.Table.tuples.map(t=>"("+t.join(",")+")").join(" ");
    return "";
  });
}
export function hint(p,values){
  if(!p.solution)return null;
  const i=values.findIndex((v,i)=>!p.givens[i]&&v!==p.solution[i]);
  return i<0?null:{cell:i,value:p.solution[i]};
}
export function fresh(p){return p.givens.slice();}
