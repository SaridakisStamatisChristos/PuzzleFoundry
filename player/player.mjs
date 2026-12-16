import {normalize,check,rulesText,hint,fresh} from "./engine.mjs";
import {layoutFor,nativeRules,deriveAux,ISLANDS} from "./layouts.mjs";
const $=id=>document.getElementById(id);
let layout=null;
let timingKey=null,attemptId=null;
function newAttempt(){attemptId=globalThis.crypto?.randomUUID?.()??null;}
let puzzle=null,values=[],history=[],started=0,finished=null,hints=0,selected=0;
function element(tag,text){const e=document.createElement(tag);if(text!==undefined)e.textContent=text;return e;}
function message(s){$("status").textContent=s;}
function choose(i){selected=i;drawSelection();}
function drawSelection(){for(const b of $("board").querySelectorAll("[data-cell]"))b.classList.toggle("selected",Number(b.dataset.cell)===selected);}
function refreshAux(){deriveAux(layout,values,puzzle.givens);}
function edit(i,v){
  if(!puzzle||(layout?.primary!==undefined&&i>=layout.primary)||puzzle.givens[i]||!Number.isInteger(v)||v<0||v>puzzle.order||values[i]===v)return;
  history.push({i,previous:values[i]});values[i]=v;refreshAux();finished=null;
  paint(i);message("");
}
function paint(i){
  const b=$("board").querySelector('[data-cell="'+i+'"]');if(!b)return;
  const v=values[i];
  if(layout?.type==="ships"){
    b.textContent=v===2?"■":v===1?"×":"";
    b.classList.toggle("filled",v===2);b.classList.toggle("empty",v===1);
    b.setAttribute("aria-label","Row "+(Math.floor(i/(layout.n??4))+1)+", column "+(i%(layout.n??4)+1)+", "+["unknown","water","ship"][v]+(puzzle.givens[i]?" (fixed)":""));
    return;
  }
  if(layout?.type==="bridges"){
    const [a,c]=layout.edges[i],fixed=puzzle.givens[i],aux=layout.physical?0:puzzle.givens[10+i];
    const clue=fixed?" (fixed)":aux===1?" (must be zero)":aux===2?" (at least one)":"";
    b.textContent="I"+(a+1)+"–I"+(c+1)+": "+(v===0?"?":v-1)+clue;
    b.setAttribute("aria-label",b.textContent);
    b.classList.toggle("filled",v>=2);b.classList.toggle("empty",v===1);drawGraph();return;
  }
  if(layout?.type==="graph"){
    b.textContent="V"+(layout.edges[i][0]+1)+"–V"+(layout.edges[i][1]+1)+": "+(["?","Excluded","Selected"][v]);
    b.setAttribute("aria-label",b.textContent+(puzzle.givens[i]?" (fixed)":""));
    b.classList.toggle("filled",v===2);b.classList.toggle("empty",v===1);drawGraph();return;
  }
  if(layout?.type==="star"){
    b.textContent=v===2?"★":v===1?"×":"";
    b.setAttribute("aria-label","Row "+(Math.floor(i/puzzle.width)+1)+", column "+(i%puzzle.width+1)+", "+(["unknown","empty","star"][v]));
    return;
  }
  b.textContent=puzzle.kind==="picture"?(v===1?"×":v===2?"■":""):(v||"");
  b.classList.toggle("filled",puzzle.kind==="picture"&&v===2);
  b.classList.toggle("empty",puzzle.kind==="picture"&&v===1);
  b.setAttribute("aria-label","Row "+(Math.floor(i/puzzle.width)+1)+", column "+(i%puzzle.width+1)+", "+(v?(puzzle.kind==="picture"?(v===1?"empty":"filled"):v):"unknown"));
}
function drawGraph(){
  if(!["graph","bridges"].includes(layout?.type))return;
  const svg=$("graph");svg.replaceChildren();
  const ns="http://www.w3.org/2000/svg";
  const add=(tag,attrs,t)=>{const a=document.createElementNS(ns,tag);for(const[k,v]of Object.entries(attrs))a.setAttribute(k,v);if(t)a.textContent=t;svg.append(a);};
  const pos=i=>layout.physical?[22+layout.nodes[i]%layout.side*54,22+Math.floor(layout.nodes[i]/layout.side)*54]:layout.type==="bridges"?ISLANDS[i].map(v=>22+v*54):[22+i%layout.width*68,22+Math.floor(i/layout.width)*68];
  svg.setAttribute("viewBox",layout.physical?"0 0 "+(44+54*(layout.width-1))+" "+(44+54*(layout.height-1)):layout.type==="bridges"?"0 0 260 260":"0 0 "+(44+68*(layout.width-1))+" "+(44+68*(layout.height-1)));
  if(layout.type==="bridges"){
    layout.edges.forEach(([a,b],i)=>{
      const [x,y]=pos(a),[xx,yy]=pos(b),v=values[i];
      if(v===2)add("line",{x1:x,y1:y,x2:xx,y2:yy,stroke:"#116b63","stroke-width":3});
      if(v===3)for(const delta of [-3,3]){
        const dx=y===yy?0:delta,dy=y===yy?delta:0;
        add("line",{x1:x+dx,y1:y+dy,x2:xx+dx,y2:yy+dy,stroke:"#116b63","stroke-width":2});
      }
      if(v===1){
        const t=i>=8?.30:.5,mx=x+(xx-x)*t,my=y+(yy-y)*t;
        add("text",{x:mx,y:my+4,fill:"#65726e","text-anchor":"middle","font-size":10},"×");
      }
    });
    (layout.physical?layout.nodes:ISLANDS).forEach((_,i)=>{
      const[x,y]=pos(i);
      add("circle",{cx:x,cy:y,r:13,fill:"white",stroke:"#172a2c","stroke-width":1.5});
      add("text",{x,y:y+4,"text-anchor":"middle","font-size":12,fill:"#172a2c"},String(layout.clues[i]));
      add("text",{x:x+16,y:y-12,"font-size":9,fill:"#172a2c"},"I"+(i+1));
    });
    return;
  }
  layout.edges.forEach(([a,b],i)=>{
    if(!values[i])return;
    const [x,y]=pos(a),[xx,yy]=pos(b);
    add("line",{x1:x,y1:y,x2:xx,y2:yy,stroke:values[i]===2?"#116b63":"#777","stroke-width":values[i]===2?3:1,"stroke-dasharray":values[i]===1?"4 4":"none"});
  });
  for(let i=0;i<layout.width*layout.height;i++){
    const[x,y]=pos(i);
    add("circle",{cx:x,cy:y,r:layout.loop?2:12,fill:layout.loop?"#172a2c":"white",stroke:"#172a2c"});
    if(!layout.loop)add("text",{x,y:y+4,"text-anchor":"middle","font-size":10,fill:"#172a2c"},(i===layout.start?"S":i===layout.end?"E":"")+(i+1));
  }
  if(layout.loop){const n=layout.width-1;layout.clues.forEach((v,i)=>{if(v!==null)add("text",{x:49+i%n*54,y:53+Math.floor(i/n)*54,"text-anchor":"middle","font-size":14,fill:"#172a2c"},String(v));});}
}
function render(){
  const p=puzzle;$("title").textContent=p.title;
  const board=$("board");board.replaceChildren();
  const edgeView=["graph","bridges"].includes(layout?.type);
  $("graph").hidden=!edgeView;$("graph").style.display=edgeView?"block":"none";
  board.classList.toggle("edge-board",edgeView);
  board.style.gridTemplateColumns=(p.kind==="picture"?"minmax(3rem,auto) ":"")+"repeat("+p.width+",minmax(2rem,1fr))";
  if(layout?.type==="ships"){
    const n=layout.n??4;
    board.style.gridTemplateColumns="minmax(2rem,auto) repeat("+n+",minmax(2rem,1fr))";
    board.append(element("span",""));
    for(let c=0;c<n;c++){const clue=element("span",layout.clues[2*c+1]);clue.className="colclue";board.append(clue);}
    for(let r=0;r<n;r++){
      const clue=element("span",layout.clues[2*r]);clue.className="rowclue";board.append(clue);
      for(let c=0;c<n;c++){
        const i=r*n+c,b=element("button");b.type="button";b.className="cell";b.dataset.cell=i;
        if(p.givens[i])b.classList.add("given");
        b.addEventListener("click",()=>{choose(i);edit(i,(values[i]+1)%3);});
        b.addEventListener("focus",()=>choose(i));board.append(b);paint(i);
      }
    }
  }else if(edgeView){
    board.style.gridTemplateColumns="repeat(2,minmax(9rem,1fr))";
    for(let i=0;i<layout.edges.length;i++){
      const b=element("button");b.type="button";b.className="edge-cell";b.dataset.cell=i;
      if(p.givens[i])b.classList.add("given");
      b.addEventListener("click",()=>{choose(i);edit(i,(values[i]+1)%(p.order+1));});
      b.addEventListener("focus",()=>choose(i));board.append(b);paint(i);
    }
    drawGraph();
  }else{
  if(p.kind==="picture"){
    board.append(element("span",""));
    for(const c of p.cols){const a=element("span",c.join("\n")||"0");a.className="colclue";board.append(a);}
  }
  for(let r=0;r<p.height;r++){
    if(p.kind==="picture"){const a=element("span",p.rows[r].join(" ")||"0");a.className="rowclue";board.append(a);}
    for(let c=0;c<p.width;c++){
      const i=r*p.width+c,b=element("button");b.type="button";b.className="cell";b.dataset.cell=i;
      if(layout?.type==="kakuro"&&!layout.white.includes(i)){
        b.className="cell black-clue";b.disabled=true;b.removeAttribute("data-cell");
        const labels=[];
        layout.clues.forEach((clue,k)=>{if(clue.cell===i){b.classList.add("split");const label=element("span",layout.targets[k]);label.className=clue.horizontal?"right-clue":"down-clue";b.append(label);labels.push((clue.horizontal?"Right sum ":"Down sum ")+layout.targets[k]);}});
        b.setAttribute("aria-label",labels.join(", ")||"Blocked cell");board.append(b);continue;
      }
      if(layout?.type==="star"||layout?.type==="arithmetic"){
        const reg=layout.regions;
        if(layout.type==="arithmetic"){b.classList.add("arithmetic-cell");if(layout.labels[i]!==undefined)b.dataset.sum=layout.labels[i];}
        if(c===0||reg[i]!==reg[i-1])b.classList.add("block-left");
        if(r===0||reg[i]!==reg[i-p.width])b.classList.add("block-top");
        if(c===p.width-1)b.classList.add("block-right");if(r===p.height-1)b.classList.add("block-bottom");
      }
      if(p.kind==="number"||layout?.type==="killer"){if(c%3===0)b.classList.add("block-left");if(r%3===0)b.classList.add("block-top");}
      if(layout?.type==="killer"){
        const m=layout.membership;b.classList.add("killer-cell");
        if(c===0||m[i]!==m[i-1])b.classList.add("cage-left");
        if(c===8||m[i]!==m[i+1])b.classList.add("cage-right");
        if(r===0||m[i]!==m[i-9])b.classList.add("cage-top");
        if(r===8||m[i]!==m[i+9])b.classList.add("cage-bottom");
        if(layout.labels[i]!==undefined)b.dataset.sum=layout.labels[i];
      }
      if(p.kind==="picture"){if(c%5===0)b.classList.add("block-left");if(r%5===0)b.classList.add("block-top");}
      if(p.givens[i])b.classList.add("given");
      b.addEventListener("click",()=>{choose(i);if(p.kind==="picture"||layout?.type==="star")edit(i,(values[i]+1)%3);});
      b.addEventListener("focus",()=>choose(i));
      board.append(b);paint(i);
    }
  }
  }
  $("rules").replaceChildren(...(layout?nativeRules(layout,p):rulesText(p)).map(t=>element("li",t)));
  const keys=$("keys");keys.replaceChildren();
  for(let v=1;v<=p.order;v++){
    const b=element("button",layout?.type==="ships"?(v===1?"Water ×":"Ship ■"):layout?.type==="bridges"?String(v-1)+" bridges":layout?.type==="star"?(v===1?"Empty ×":"Star ★"):layout?.type==="graph"?(v===1?"Exclude":"Select link"):p.kind==="picture"?(v===1?"Empty ×":"Fill ■"):v);
    b.type="button";b.addEventListener("click",()=>edit(selected,v));keys.append(b);
  }
  $("hint").disabled=!p.solution;drawSelection();
}
function load(raw){
  const next=normalize(raw);
  puzzle=next;timingKey=typeof raw.canonical==='string'&&raw.canonical.length<=1000000?raw.canonical:null;newAttempt();layout=layoutFor(next);values=fresh(next);refreshAux();history=[];selected=layout?.type==="kakuro"?layout.white[0]:0;hints=0;started=performance.now();finished=null;
  render();message("Puzzle loaded.");
}
$("file").addEventListener("change",async e=>{
  const f=e.target.files[0];if(!f)return;
  try{if(f.size>8*1024*1024)throw new Error("File exceeds 8 MiB.");load(JSON.parse(await f.text()));}catch(err){message(err.message);}
  e.target.value="";
});
$("sample").addEventListener("click",()=>load({genre:"number_placement",givens:Array.from("530070000600195000098000060800060003400803001700020006060000280000419005000080079",Number)}));
$("pictureSample").addEventListener("click",()=>load({genre:"picture_grid",clues:{rows:[[1],[3],[5],[3],[1]],cols:[[1],[3],[5],[3],[1]]}}));
$("undo").addEventListener("click",()=>{if(!puzzle||!history.length)return;const x=history.pop();values[x.i]=x.previous;refreshAux();finished=null;paint(x.i);message("Undone.");});
$("clear").addEventListener("click",()=>edit(selected,0));
$("reset").addEventListener("click",()=>{if(!puzzle)return;values=fresh(puzzle);refreshAux();history=[];hints=0;newAttempt();started=performance.now();finished=null;render();message("Restarted.");});
$("check").addEventListener("click",()=>{
  if(!puzzle)return;
  if(check(puzzle,values)){finished??=performance.now();message("Solved! All rules satisfied. Hints used: "+hints+".");}
  else message(values.includes(0)?"Some cells are unfinished.":"At least one rule is not satisfied.");
});
$("hint").addEventListener("click",()=>{if(!puzzle)return;const h=hint(puzzle,values);if(h&&(layout?.primary===undefined||h.cell<layout.primary)){choose(h.cell);edit(h.cell,h.value);hints++;message("One cell revealed.");}});
$("board").addEventListener("keydown",e=>{
  if(!puzzle)return;
  const edgeView=["graph","bridges"].includes(layout?.type);
  const w=edgeView?2:layout?.type==="ships"?(layout.n??4):puzzle.width,h=edgeView?Math.ceil((layout?.primary??values.length)/2):layout?.type==="ships"?(layout.n??4):puzzle.height,r=Math.floor(selected/w),c=selected%w;
  const nav={ArrowLeft:r*w+Math.max(0,c-1),ArrowRight:r*w+Math.min(w-1,c+1),ArrowUp:Math.max(0,r-1)*w+c,ArrowDown:Math.min(h-1,r+1)*w+c};
  if(Object.hasOwn(nav,e.key)){e.preventDefault();const next=nav[e.key];const b=$("board").querySelector('[data-cell="'+next+'"]');if(b){choose(next);b.focus();}}
  else if(e.key==="Backspace"||e.key==="Delete"){e.preventDefault();edit(selected,0);}
  else if(/^[0-9]$/.test(e.key)){e.preventDefault();edit(selected,layout?.type==="bridges"?Number(e.key)+1:Number(e.key));}
});
$("export").addEventListener("click",async()=>{
  if(!puzzle||finished===null){message("Complete and check the puzzle first.");return;}
  const data={schema:"puzzlefoundry-local-timing-v1",genre:puzzle.kind,width:puzzle.width,height:puzzle.height,seconds:Math.round((finished-started)/1000),hints};
  if(timingKey&&attemptId&&globalThis.crypto?.subtle){
    const id=attemptId;
    const digest=await crypto.subtle.digest("SHA-256",new TextEncoder().encode(timingKey));
    if(id!==attemptId||finished===null){message("Puzzle changed during export.");return;}
    Object.assign(data,{schema:"puzzlefoundry-local-timing-v2",puzzle_hash:Array.from(new Uint8Array(digest),x=>x.toString(16).padStart(2,"0")).join(""),attempt_id:id});
  }
  const url=URL.createObjectURL(new Blob([JSON.stringify(data,null,2)],{type:"application/json"}));
  const a=element("a");a.href=url;a.download="puzzle-timing.json";a.click();URL.revokeObjectURL(url);
});
setInterval(()=>{if(started)$("timer").textContent=Math.floor(((finished??performance.now())-started)/1000)+" s";},500);
$("sample").click();
