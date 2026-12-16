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
export function layoutFor(p){
  if(p.kind!=="custom")return null;
  const graph=graphLayout(p.title);
  if(graph&&p.order===2&&p.givens.length===graph.edges.length&&same(p.rules,graph.rules))return graph;
  if(p.order===9&&p.width===4&&p.height===4){
    const white=[5,6,7,9,10,11,13,14],runs=[[5,6,7],[9,10,11],[13,14],[5,9,13],[6,10,14],[7,11]],clues=[4,8,12,1,2,3],rules=[],targets=[];
    if(!same(p.givens,range(16).map(i=>white.includes(i)?0:1)))return null;
    for(let i=0;i<6;i++){
      const target=p.rules[3*i]?.Sum?.target;
      if(!Number.isInteger(target)||target<1||target>27)return null;
      targets.push(target);
      rules.push(sum(runs[i],target),{AllDifferent:runs[i]},table(runs[i],tuples(runs[i].length,target)));
    }
    if(same(p.rules,rules))return {type:"kakuro",white,clues,targets};
  }
  if(p.order===2&&p.width===5&&p.height===5&&p.givens.every(v=>v===0)){
    const regions=Array(25).fill(-1),rules=[];
    for(let i=0;i<5;i++){
      const group=p.rules[3*i+2]?.Sum?.cells;
      if(!Array.isArray(group)||!group.length||group.some(v=>!Number.isInteger(v)||v<0||v>=25||regions[v]!==-1))return null;
      for(const v of group)regions[v]=i;
      const seen=new Set([group[0]]),queue=[group[0]];
      for(let k=0;k<queue.length;k++)for(const b of group){
        const a=queue[k];if(Math.abs(a%5-b%5)+Math.abs(Math.floor(a/5)-Math.floor(b/5))===1&&!seen.has(b)){seen.add(b);queue.push(b);}
      }
      if(seen.size!==group.length)return null;
      for(const cells of [range(5).map(j=>i*5+j),range(5).map(j=>j*5+i),range(25).filter(j=>regions[j]===i)])rules.push(sum(cells,cells.length+1));
    }
    if(regions.includes(-1))return null;
    for(let a=0;a<25;a++)for(let b=a+1;b<25;b++)if(Math.abs(a%5-b%5)<=1&&Math.abs(Math.floor(a/5)-Math.floor(b/5))<=1)rules.push(table([a,b],[[1,1],[1,2],[2,1]]));
    if(same(p.rules,rules))return {type:"star",regions};
  }
  return null;
}
export function nativeRules(l){
  if(l.type==="kakuro")return ["Use digits 1–9 without repetition in each run. Upper clue = sum to the right; lower clue = sum down."];
  if(l.type==="star")return ["Place one star per row, column and outlined region. Stars cannot touch even diagonally. Mark every other cell empty."];
  return [l.start===null?"Select a single closed eight-edge loop.":"Select a path visiting every vertex exactly once, from S to E.","Solid links are selected, dashed links excluded; mark all links. Fixed clues cannot be edited."];
}
