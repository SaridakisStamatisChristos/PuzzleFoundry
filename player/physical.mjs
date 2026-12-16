// Independent physical-rule checker and presentation adapter.
// Do not use the Rust-generated relaxation as the sole completion criterion.
const int=(x,a,b)=>Number.isInteger(x)&&x>=a&&x<=b;
const range=n=>Array.from({length:n},(_,i)=>i);
const sum=a=>a.reduce((s,v)=>s+v,0);
const sorted=a=>[...a].sort((a,b)=>a-b);
const eq=(a,b)=>a.length===b.length&&a.every((v,i)=>v===b[i]);
const adj=(a,b,w)=>Math.abs(a%w-b%w)+Math.abs(Math.floor(a/w)-Math.floor(b/w))===1;
function reach(ids,adjacent){
  if(!ids.length)return 0;
  const seen=new Set([ids[0]]),q=[ids[0]];
  for(let k=0;k<q.length;k++)for(const j of ids)if(!seen.has(j)&&adjacent(q[k],j)){seen.add(j);q.push(j);}
  return seen.size;
}
function edges(w,h,mode){
  const out=[];
  for(let a=0;a<w*h;a++)for(let b=a+1;b<w*h;b++){
    const dx=Math.abs(a%w-b%w),dy=Math.abs(Math.floor(a/w)-Math.floor(b/w));
    if(mode===0?dx+dy===1:mode===1?Math.min(dx,dy)===1&&Math.max(dx,dy)===2:Math.max(dx,dy)===1)out.push([a,b]);
  }return out;
}
function bridgeEdges(n,islands){
  const e=[];
  for(let a=0;a<islands.length;a++)for(let b=a+1;b<islands.length;b++){
    const i=islands[a],j=islands[b],sameR=Math.floor(i/n)===Math.floor(j/n),sameC=i%n===j%n;
    if(sameR&&!islands.some(p=>i<p&&p<j&&Math.floor(p/n)===Math.floor(i/n))||sameC&&!islands.some(p=>i<p&&p<j&&p%n===i%n))e.push([a,b]);
  }return e;
}
function cross(n,nodes,a,b){
  const pts=e=>e.map(i=>[nodes[i]%n,Math.floor(nodes[i]/n)]);
  let h=pts(a),v=pts(b);if(h[0][1]!==h[1][1])[h,v]=[v,h];
  return h[0][1]===h[1][1]&&v[0][0]===v[1][0]&&h[0][0]<v[0][0]&&v[0][0]<h[1][0]&&v[0][1]<h[0][1]&&h[0][1]<v[1][1];
}
function cellEdges(n,i,e){
  const w=n+1,a=Math.floor(i/n)*w+i%n;
  return [[a,a+1],[a,a+w],[a+1,a+w+1],[a+w,a+w+1]].map(([u,v])=>e.findIndex(x=>x[0]===u&&x[1]===v));
}
function graph(s){
  if(s.kind==="bridges")return {nodes:s.islands,side:s.side,edges:bridgeEdges(s.side,s.islands)};
  if(s.kind==="loop")return {nodes:range((s.n+1)**2),side:s.n+1,edges:edges(s.n+1,s.n+1,0)};
  return {nodes:range(s.width*s.height),side:s.width,edges:edges(s.width,s.height,s.knight?1:2)};
}
function runs(n,white){
  const out=[];
  for(const horizontal of [true,false])for(let r=0;r<n;r++){
    let cells=[];
    for(let c=0;c<=n;c++){
      const i=horizontal?r*n+c:c*n+r;
      if(c<n&&white.includes(i))cells.push(i);
      else if(cells.length){out.push({cells,cell:cells[0]-(horizontal?1:n),horizontal});cells=[];}
    }
  }return out;
}
const arithmetic=(op,a)=>op==="+"?sum(a):op==="x"?a.reduce((p,v)=>p*v,1):op==="-"&&a.length===2?Math.abs(a[0]-a[1]):op==="/"&&a.length===2?Math.max(...a)/Math.min(...a):NaN;
const validIds=(a,n)=>Array.isArray(a)&&a.length>0&&a.every((v,i)=>int(v,0,n-1)&&(i===0||v>a[i-1]));
export function physicalLayout(p){
  const s=p.physical;if(!s)return null;
  const n=s.n;
  if(["kakuro","cross_sums"].includes(s.kind)){
    if(!int(n,5,15)||p.width!==n||p.height!==n||p.order!==9||!validIds(s.white,n*n)||s.white.some(i=>i%n===0||i<n))return null;
    const rs=runs(n,s.white);
    if(!Array.isArray(s.runs)||rs.length!==s.runs.length||rs.some((r,i)=>r.cells.length<2||r.cells.length>4||!eq(r.cells,s.runs[i].cells)||!int(s.runs[i].target,1,36))||!p.givens.every((v,i)=>v===(s.white.includes(i)?0:1)))return null;
    return {type:"kakuro",white:s.white,clues:rs,targets:s.runs.map(r=>r.target),physical:true};
  }
  if(s.kind==="arithmetic"){
    if(!int(n,4,8)||p.width!==n||p.height!==n||p.order!==n||p.givens.some(Boolean)||!Array.isArray(s.cages))return null;
    const regions=Array(n*n).fill(-1),labels={};
    for(const [j,c] of s.cages.entries()){
      if(!validIds(c.cells,n*n)||c.cells.length>4||!["+","x","-","/"].includes(c.op)||!int(c.target,0,4096)||reach(c.cells,(a,b)=>adj(a,b,n))!==c.cells.length)return null;
      for(const i of c.cells){if(regions[i]!==-1)return null;regions[i]=j;}
      labels[c.cells[0]]=String(c.target)+c.op;
    }
    if(regions.includes(-1))return null;return {type:"arithmetic",regions,labels,physical:true};
  }
  if(s.kind==="stars"){
    if(![10,12].includes(n)||p.width!==n||p.height!==n||p.order!==2||s.stars!==2||p.givens.some(Boolean)||!Array.isArray(s.regions)||s.regions.length!==n*n||!s.regions.every(v=>int(v,0,n-1)))return null;
    for(let i=0;i<n;i++){const ids=range(n*n).filter(j=>s.regions[j]===i);if(ids.length<2||reach(ids,(a,b)=>adj(a,b,n))!==ids.length)return null;}
    return {type:"star",regions:s.regions,stars:2,physical:true};
  }
  if(s.kind==="ships"){
    if(n!==10||p.width!==n||p.height!==n||p.order!==2||![s.rows,s.cols].every(a=>Array.isArray(a)&&a.length===n&&a.every(v=>int(v,0,n))&&sum(a)===20)||p.givens.filter(Boolean).length>20)return null;
    return {type:"ships",n,primary:n*n,clues:range(n).flatMap(i=>[s.rows[i],s.cols[i]]),physical:true};
  }
  if(s.kind==="bridges"){
    if(!int(s.side,5,15)||!validIds(s.islands,s.side**2)||!int(s.islands.length,10,30)||!Array.isArray(s.degrees)||s.degrees.length!==s.islands.length||s.degrees.some(v=>!int(v,1,8))||p.order!==3||p.givens.some(Boolean))return null;
  }else if(s.kind==="loop"){
    if(!int(n,4,7)||!Array.isArray(s.clues)||s.clues.length!==n*n||s.clues.some(c=>c!==null&&!int(c,0,3))||p.order!==2||p.givens.some(Boolean))return null;
  }else if(s.kind==="path"){
    if(!int(s.width,4,6)||!int(s.height,4,6)||!int(s.start,0,s.width*s.height-1)||!int(s.end,0,s.width*s.height-1)||s.start===s.end||typeof s.knight!=="boolean"||p.order!==2||p.givens.filter(Boolean).length>p.givens.length/3)return null;
  }else return null;
  const g=graph(s);if(p.width!==g.edges.length||p.height!==1)return null;
  return {...g,type:s.kind==="bridges"?"bridges":"graph",physical:true,primary:g.edges.length,width:g.side,height:Math.ceil((g.nodes.at(-1)+1)/g.side),clues:s.kind==="bridges"?s.degrees:s.clues,start:s.start??null,end:s.end??null,loop:s.kind==="loop",knight:s.knight};
}
export function checkPhysical(p,v){
  const s=p.physical,l=physicalLayout(p);if(!l)return false;
  const n=s.n,unique=a=>new Set(a).size===a.length;
  if(["kakuro","cross_sums"].includes(s.kind))return s.runs.every(r=>{const a=r.cells.map(i=>v[i]);return unique(a)&&sum(a)===r.target;});
  if(s.kind==="arithmetic")return range(n).every(i=>unique(range(n).map(j=>v[i*n+j]))&&unique(range(n).map(j=>v[j*n+i])))&&s.cages.every(c=>arithmetic(c.op,c.cells.map(i=>v[i]))===c.target);
  if(s.kind==="stars"){
    const stars=range(n*n).filter(i=>v[i]===2);
    return range(n).every(i=>stars.filter(j=>Math.floor(j/n)===i).length===2&&stars.filter(j=>j%n===i).length===2&&stars.filter(j=>s.regions[j]===i).length===2)&&stars.every((i,k)=>stars.slice(k+1).every(j=>Math.abs(i%n-j%n)>1||Math.abs(Math.floor(i/n)-Math.floor(j/n))>1));
  }
  if(s.kind==="ships"){
    const ids=range(n*n).filter(i=>v[i]===2),remaining=new Set(ids),fleet=[];
    if(!range(n).every(i=>ids.filter(j=>Math.floor(j/n)===i).length===s.rows[i]&&ids.filter(j=>j%n===i).length===s.cols[i]))return false;
    if(ids.some((i,k)=>ids.slice(k+1).some(j=>Math.abs(i%n-j%n)===1&&Math.abs(Math.floor(i/n)-Math.floor(j/n))===1)))return false;
    while(remaining.size){
      const first=remaining.values().next().value,q=[first];remaining.delete(first);
      for(let k=0;k<q.length;k++)for(const j of [...remaining])if(adj(q[k],j,n)){remaining.delete(j);q.push(j);}
      if(!q.every(j=>j%n===first%n)&&!q.every(j=>Math.floor(j/n)===Math.floor(first/n)))return false;
      fleet.push(q.length);
    }return eq(sorted(fleet),[1,1,1,1,2,2,2,3,3,4]);
  }
  const active=l.edges.filter((_,i)=>v[i]>1),nodes=[...new Set(active.flat())];
  if(!nodes.length||reach(nodes,(a,b)=>active.some(e=>e.includes(a)&&e.includes(b)))!==nodes.length)return false;
  const deg=i=>active.filter(e=>e.includes(i)).length;
  if(s.kind==="bridges")return nodes.length===s.islands.length&&s.degrees.every((k,i)=>sum(l.edges.map((e,j)=>e.includes(i)?v[j]-1:0))===k)&&active.every((a,i)=>active.slice(i+1).every(b=>!cross(s.side,s.islands,a,b)));
  if(s.kind==="loop")return nodes.every(i=>deg(i)===2)&&s.clues.every((c,i)=>c===null||cellEdges(n,i,l.edges).filter(j=>v[j]===2).length===c);
  return nodes.length===l.nodes.length&&nodes.every(i=>deg(i)===(i===s.start||i===s.end?1:2));
}
export function physicalRules(l){
  return l.type==="kakuro"?["Digits 1–9, without repeats in each run. Upper clue = right; lower = down."]:l.type==="arithmetic"?["Each digit appears once per row and column. The target and operation apply to each outlined cage."]:l.type==="star"?["Exactly two stars per row, column and outlined region. No touching, even diagonally."]:l.type==="ships"?["Place the fleet 4,3,3,2,2,2,1,1,1,1. Ships are straight and may not touch, including diagonally. Margin counts give occupied cells."]:l.type==="bridges"?["Connect every island with 0–2 straight bridges between nearest neighbors, without crossing. Each island number counts its bridges."]:l.loop?["Draw one closed loop. Numbered cells count selected sides. Mark all edges."]:["Visit every vertex exactly once from S to E by "+(l.knight?"knight":"king")+" moves. Mark all links."];
}
