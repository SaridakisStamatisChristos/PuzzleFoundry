import {physicalLayout,physicalRules} from "./physical.mjs";
// Recognize exact built-in models; never trust a title as a semantic contract.
const same=(a,b)=>JSON.stringify(a,(_,v)=>v&&typeof v==="object"&&!Array.isArray(v)?Object.fromEntries(Object.keys(v).sort().map(k=>[k,v[k]])):v)===JSON.stringify(b,(_,v)=>v&&typeof v==="object"&&!Array.isArray(v)?Object.fromEntries(Object.keys(v).sort().map(k=>[k,v[k]])):v);
const range=n=>Array.from({length:n},(_,i)=>i);
const sum=(cells,target)=>({Sum:{cells,target}});
const table=(cells,tuples)=>({Table:{cells,tuples}});
function tuples(k,target,p=[],out=[]){
  if(!k){if(!target)out.push(p);return out;}
  for(let v=1;v<=9;v++)if(v<=target&&!p.includes(v))tuples(k-1,target-v,[...p,v],out);
  return out;
}
export function graphLayout(name){
  const configs={"loop-3":[3,3,null,null],"knight-path":[4,3,0,11],"king-path":[3,3,0,8]};
  const cfg=Object.hasOwn(configs,name)?configs[name]:null;
  if(!cfg)return null;
  const [width,height,start,end]=cfg,n=width*height,edges=[];
  for(let a=0;a<n;a++)for(let b=a+1;b<n;b++){
    const dx=Math.abs(a%width-b%width),dy=Math.abs(Math.floor(a/width)-Math.floor(b/width));
    if(name==="loop-3"?dx+dy===1:name==="knight-path"?Math.min(dx,dy)===1&&Math.max(dx,dy)===2:Math.max(dx,dy)===1)edges.push([a,b]);
  }
  const rules=[];
  for(let v=0;v<n;v++){
    const cells=range(edges.length).filter(i=>edges[i].includes(v)),rows=[];
    for(let mask=0;mask<2**cells.length;mask++){
      const row=cells.map((_,i)=>mask&(1<<i)?2:1),d=row.filter(v=>v===2).length;
      if(start===null?d===0||d===2:v===start||v===end?d===1:d===2)rows.push(row);
    }
    rules.push(table(cells,rows));
  }
  const links=[];
  for(let a=0;a<edges.length;a++)for(let b=a+1;b<edges.length;b++)if(edges[a].some(v=>edges[b].includes(v)))links.push([a,b]);
  rules.push({Connected:{cells:range(edges.length),edges:links,value:2}});
  if(start===null)rules.push(sum(range(edges.length),edges.length+8));
  return {type:"graph",width,height,start,end,edges,rules};
}
export const ISLANDS=[[0,0],[2,0],[4,0],[4,2],[4,4],[2,4],[0,4],[0,2]];
export const LINKS=[[0,1],[1,2],[2,3],[3,4],[4,5],[5,6],[6,7],[7,0],[1,5],[3,7]];
export function fleetLayout(p){
  if(p.width===8&&p.height===5&&p.order===2){
    const edges=[],rules=[];
    for(let a=0;a<16;a++)for(let b=a+1;b<16;b++)
      if(Math.abs(Math.floor(a/4)-Math.floor(b/4))+Math.abs(a%4-b%4)===1)edges.push([a,b]);
    edges.forEach(([a,b],j)=>rules.push(table([a,b,16+j],[[1,1,1],[1,2,1],[2,1,1],[2,2,2]])));
    rules.push(sum(range(16),20),sum(range(24).map(i=>16+i),25));
    for(let a=0;a<16;a++)for(let b=a+1;b<16;b++)
      if(Math.abs(Math.floor(a/4)-Math.floor(b/4))===1&&Math.abs(a%4-b%4)===1)
        rules.push(table([a,b],[[1,1],[1,2],[2,1]]));
    const clues=[];
    for(let i=0;i<4;i++)for(const cells of [range(4).map(j=>i*4+j),range(4).map(j=>j*4+i)]){
      const target=p.rules[rules.length]?.Sum?.target;
      if(!Number.isInteger(target)||target<4||target>8)return null;
      clues.push(target-4);rules.push(sum(cells,target));
    }
    if(clues.filter((_,i)=>i%2===0).reduce((a,b)=>a+b,0)!==4||clues.filter((_,i)=>i%2===1).reduce((a,b)=>a+b,0)!==4)return null;
    if(same(p.rules,rules))return {type:"ships",width:4,height:4,primary:16,edges,clues};
  }
  if(p.width===10&&p.height===2&&p.order===3){
    const rules=range(10).map(i=>table([i,10+i],[[1,1],[2,2],[3,2]])),clues=[];
    for(let v=0;v<8;v++){
      const cells=range(10).filter(i=>LINKS[i].includes(v)),target=p.rules[10+v]?.Sum?.target,degree=target-cells.length;
      if(!Number.isInteger(degree)||degree<1||degree>2*cells.length)return null;
      clues.push(degree);rules.push(sum(cells,target));
    }
    rules.push(table([18,19],[[1,1],[1,2],[2,1]]));
    const edges=[];
    for(let a=0;a<10;a++)for(let b=a+1;b<10;b++)if(LINKS[a].some(v=>LINKS[b].includes(v)))edges.push([10+a,10+b]);
    rules.push({Connected:{cells:range(10).map(i=>10+i),edges,value:2}});
    if(same(p.rules,rules))return {type:"bridges",width:5,height:5,primary:10,edges:LINKS,clues};
  }
  return null;
}
// Derive hidden variables from visible input only, never the witness.
// Fixed auxiliary givens remain fixed so independent rule checking rejects conflicts.
export function deriveAux(l,values,givens){
  if(l?.physical)return values;
  if(l?.type==="ships")l.edges.forEach(([a,b],j)=>{
    const i=16+j;
    values[i]=givens[i]||(values[a]===1||values[b]===1?1:values[a]===2&&values[b]===2?2:0);
  });
  if(l?.type==="bridges")l.edges.forEach((_,j)=>{
    const i=10+j;values[i]=givens[i]||(values[j]===0?0:values[j]===1?1:2);
  });
  return values;
}
export function killerLayout(p){
  if(p.width!==9||p.height!==9||p.order!==9||p.givens.some(v=>v!==0)||p.rules.length<27||(p.rules.length-27)%3)return null;
  const rules=[],cages=[],membership=Array(81).fill(-1),labels={};
  for(let i=0;i<9;i++){
    for(const cells of [range(9).map(j=>9*i+j),range(9).map(j=>9*j+i),range(9).map(j=>27*Math.floor(i/3)+3*(i%3)+9*Math.floor(j/3)+j%3)])rules.push({AllDifferent:cells});
  }
  let prev=-1,total=0;
  for(let j=27;j<p.rules.length;j+=3){
    const c=p.rules[j+1]?.Sum;
    if(!c||!Array.isArray(c.cells)||c.cells.length<2||c.cells.length>4||c.cells.some((i,k)=>!Number.isInteger(i)||i<0||i>80||membership[i]!==-1||(k&&i<=c.cells[k-1]))||c.cells[0]<=prev)return null;
    const seen=new Set([c.cells[0]]),queue=[c.cells[0]];
    for(let k=0;k<queue.length;k++)for(const b of c.cells){const a=queue[k];if(Math.abs(a%9-b%9)+Math.abs(Math.floor(a/9)-Math.floor(b/9))===1&&!seen.has(b)){seen.add(b);queue.push(b);}}
    if(seen.size!==c.cells.length)return null;
    const ts=tuples(c.cells.length,c.target);
    if(!ts.length)return null;
    rules.push({AllDifferent:c.cells},sum(c.cells,c.target),table(c.cells,ts));
    prev=c.cells[0];total+=c.target;labels[prev]=c.target;
    for(const i of c.cells)membership[i]=cages.length;cages.push(c);
  }
  if(total!==405||membership.includes(-1)||!same(p.rules,rules))return null;
  return {type:"killer",membership,labels,cages};
}
export function layoutFor(p){
  if(p.kind==='custom'){const killer=killerLayout(p);if(killer)return killer;}
  if(p.kind!=="custom")return null;
  if(p.physical)return physicalLayout(p);
  const fleet=fleetLayout(p);if(fleet)return fleet;
  const graph=graphLayout(p.title);
  if(graph&&p.order===2&&p.givens.length===graph.edges.length&&same(p.rules,graph.rules))return graph;
  const n=p.width;
  if(p.order===9&&p.height===n&&[4,7].includes(n)){
    let white,runs,clues;
    if(n===4){
      white=[5,6,7,9,10,11,13,14];runs=[[5,6,7],[9,10,11],[13,14],[5,9,13],[6,10,14],[7,11]];
      clues=[4,8,12,1,2,3].map((cell,i)=>({cell,horizontal:i<3}));
    }else{
      white=[8,9,15,16,17,23,24,25,31,32,33,39,40,41,47,48];runs=[];clues=[];
      for(const horizontal of [true,false])for(let r=1;r<n;r++){
        let cells=[];
        for(let c=1;c<=n;c++){
          const i=horizontal?r*n+c:c*n+r;
          if(c<n&&white.includes(i))cells.push(i);
          else if(cells.length){clues.push({cell:cells[0]-(horizontal?1:n),horizontal});runs.push(cells);cells=[];}
        }
      }
    }
    const rules=[],targets=[];
    if(!same(p.givens,range(n*n).map(i=>white.includes(i)?0:1)))return null;
    for(let i=0;i<runs.length;i++){
      const target=p.rules[3*i]?.Sum?.target;
      if(!Number.isInteger(target)||target<1||target>27)return null;
      targets.push(target);
      rules.push(sum(runs[i],target),{AllDifferent:runs[i]},table(runs[i],tuples(runs[i].length,target)));
    }
    if(same(p.rules,rules))return {type:"kakuro",white,clues,targets};
  }
  if(p.order===2&&p.height===n&&[5,8].includes(n)&&p.givens.every(v=>v===0)){
    const regions=Array(n*n).fill(-1),rules=[];
    for(let i=0;i<n;i++){
      const group=p.rules[3*i+2]?.Sum?.cells;
      if(!Array.isArray(group)||!group.length||group.some(v=>!Number.isInteger(v)||v<0||v>=n*n||regions[v]!==-1))return null;
      for(const v of group)regions[v]=i;
      const seen=new Set([group[0]]),queue=[group[0]];
      for(let k=0;k<queue.length;k++)for(const b of group){
        const a=queue[k];if(Math.abs(a%n-b%n)+Math.abs(Math.floor(a/n)-Math.floor(b/n))===1&&!seen.has(b)){seen.add(b);queue.push(b);}
      }
      if(seen.size!==group.length)return null;
      for(const cells of [range(n).map(j=>i*n+j),range(n).map(j=>j*n+i),range(n*n).filter(j=>regions[j]===i)])rules.push(sum(cells,cells.length+1));
    }
    if(regions.includes(-1))return null;
    for(let a=0;a<n*n;a++)for(let b=a+1;b<n*n;b++)if(Math.abs(a%n-b%n)<=1&&Math.abs(Math.floor(a/n)-Math.floor(b/n))<=1)rules.push(table([a,b],[[1,1],[1,2],[2,1]]));
    if(same(p.rules,rules))return {type:"star",regions};
  }
  return null;
}
export function nativeRules(l,p){
  if(l.type==="killer")return ["Use each digit 1–9 once per row, column and 3×3 box. Each dashed cage must sum to its printed clue, with no repeated digits."];
  if(l.physical)return physicalRules(l);
  if(l.type==="ships"){
    const coord=i=>"R"+(Math.floor(i/4)+1)+"C"+(i%4+1);
    const out=["Place one two-cell ship and two single-cell ships. Ships may not touch, including diagonally. Use row and column counts. Mark all other cells water."];
    l.edges.forEach(([a,b],j)=>{if(p.givens[16+j])out.push(coord(a)+" and "+coord(b)+(p.givens[16+j]===2?" must both be ship cells.":" cannot both be ship cells."));});
    return out;
  }
  if(l.type==="bridges")return ["Join all islands with zero, one or two bridges between nearest neighbors, without crossing. Island numbers give total bridge counts. Mark all links.","Fixed link counts and active-only clues are shown on the link buttons."];

  if(l.type==="kakuro")return ["Use digits 1–9 without repetition in each run. Upper clue = sum to the right; lower clue = sum down."];
  if(l.type==="star")return ["Place one star per row, column and outlined region. Stars cannot touch even diagonally. Mark every other cell empty."];
  return [l.start===null?"Select a single closed eight-edge loop.":"Select a path visiting every vertex exactly once, from S to E.","Solid links are selected, dashed links excluded; mark all links. Fixed clues cannot be edited."];
}
