import {normalize,check,rulesText,hint,fresh} from "./engine.mjs";
import {layoutFor,nativeRules} from "./layouts.mjs";
const $=id=>document.getElementById(id);
let layout=null;
let timingKey=null,attemptId=null;
function newAttempt(){attemptId=globalThis.crypto?.randomUUID?.()??null;}
let puzzle=null,values=[],history=[],started=0,finished=null,hints=0,selected=0;
function element(tag,text){const e=document.createElement(tag);if(text!==undefined)e.textContent=text;return e;}
function message(s){$("status").textContent=s;}
function choose(i){selected=i;drawSelection();}
function drawSelection(){for(const b of $("board").querySelectorAll("[data-cell]"))b.classList.toggle("selected",Number(b.dataset.cell)===selected);}
function edit(i,v){
  if(!puzzle||puzzle.givens[i]||!Number.isInteger(v)||v<0||v>puzzle.order||values[i]===v)return;
  history.push({i,previous:values[i]});values[i]=v;finished=null;
  paint(i);message("");
}
function paint(i){
  const b=$("board").querySelector('[data-cell="'+i+'"]');if(!b)return;
  const v=values[i];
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
  if(layout?.type!=="graph")return;
  const svg=$("graph");svg.replaceChildren();
  const ns="http://www.w3.org/2000/svg";
  const add=(tag,attrs,t)=>{const a=document.createElementNS(ns,tag);for(const[k,v]of Object.entries(attrs))a.setAttribute(k,v);if(t)a.textContent=t;svg.append(a);};
  const pos=i=>[22+i%layout.width*68,22+Math.floor(i/layout.width)*68];
  svg.setAttribute("viewBox","0 0 "+(44+68*(layout.width-1))+" "+(44+68*(layout.height-1)));
  layout.edges.forEach(([a,b],i)=>{
    if(!values[i])return;
    const [x,y]=pos(a),[xx,yy]=pos(b);
    add("line",{x1:x,y1:y,x2:xx,y2:yy,stroke:values[i]===2?"#116b63":"#777","stroke-width":values[i]===2?3:1,"stroke-dasharray":values[i]===1?"4 4":"none"});
  });
  for(let i=0;i<layout.width*layout.height;i++){
    const[x,y]=pos(i);
    add("circle",{cx:x,cy:y,r:12,fill:"white",stroke:"#172a2c"});
    add("text",{x,y:y+4,"text-anchor":"middle","font-size":10,fill:"#172a2c"},(i===layout.start?"S":i===layout.end?"E":"")+(i+1));
  }
}
function render(){
  const p=puzzle;$("title").textContent=p.title;
  const board=$("board");board.replaceChildren();
  $("graph").hidden=layout?.type!=="graph";$("graph").style.display=layout?.type==="graph"?"block":"none";
  board.classList.toggle("edge-board",layout?.type==="graph");
  board.style.gridTemplateColumns=(p.kind==="picture"?"minmax(3rem,auto) ":"")+"repeat("+p.width+",minmax(2rem,1fr))";
  if(layout?.type==="graph"){
    board.style.gridTemplateColumns="repeat(2,minmax(9rem,1fr))";
    for(let i=0;i<layout.edges.length;i++){
      const b=element("button");b.type="button";b.className="edge-cell";b.dataset.cell=i;
      if(p.givens[i])b.classList.add("given");
      b.addEventListener("click",()=>{choose(i);edit(i,(values[i]+1)%3);});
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
      if(layout?.type==="star"){
        const reg=layout.regions;
        if(c===0||reg[i]!==reg[i-1])b.classList.add("block-left");
        if(r===0||reg[i]!==reg[i-p.width])b.classList.add("block-top");
        if(c===p.width-1)b.classList.add("block-right");if(r===p.height-1)b.classList.add("block-bottom");
      }
      if(p.kind==="number"){if(c%3===0)b.classList.add("block-left");if(r%3===0)b.classList.add("block-top");}
      if(p.givens[i])b.classList.add("given");
      b.addEventListener("click",()=>{choose(i);if(p.kind==="picture"||layout?.type==="star")edit(i,(values[i]+1)%3);});
      b.addEventListener("focus",()=>choose(i));
      board.append(b);paint(i);
    }
  }
  }
  $("rules").replaceChildren(...(layout?nativeRules(layout):rulesText(p)).map(t=>element("li",t)));
  const keys=$("keys");keys.replaceChildren();
  for(let v=1;v<=p.order;v++){
    const b=element("button",layout?.type==="star"?(v===1?"Empty ×":"Star ★"):layout?.type==="graph"?(v===1?"Exclude":"Select link"):p.kind==="picture"?(v===1?"Empty ×":"Fill ■"):v);
    b.type="button";b.addEventListener("click",()=>edit(selected,v));keys.append(b);
  }
  $("hint").disabled=!p.solution;drawSelection();
}
function load(raw){
  const next=normalize(raw);
  puzzle=next;timingKey=typeof raw.canonical==='string'&&raw.canonical.length<=1000000?raw.canonical:null;newAttempt();layout=layoutFor(next);values=fresh(next);history=[];selected=layout?.type==="kakuro"?layout.white[0]:0;hints=0;started=performance.now();finished=null;
  render();message("Puzzle loaded.");
}
$("file").addEventListener("change",async e=>{
  const f=e.target.files[0];if(!f)return;
  try{if(f.size>8*1024*1024)throw new Error("File exceeds 8 MiB.");load(JSON.parse(await f.text()));}catch(err){message(err.message);}
  e.target.value="";
});
$("sample").addEventListener("click",()=>load({genre:"number_placement",givens:Array.from("530070000600195000098000060800060003400803001700020006060000280000419005000080079",Number)}));
$("pictureSample").addEventListener("click",()=>load({genre:"picture_grid",clues:{rows:[[1],[3],[5],[3],[1]],cols:[[1],[3],[5],[3],[1]]}}));
$("undo").addEventListener("click",()=>{if(!puzzle||!history.length)return;const x=history.pop();values[x.i]=x.previous;finished=null;paint(x.i);message("Undone.");});
$("clear").addEventListener("click",()=>edit(selected,0));
$("reset").addEventListener("click",()=>{if(!puzzle)return;values=fresh(puzzle);history=[];hints=0;newAttempt();started=performance.now();finished=null;render();message("Restarted.");});
$("check").addEventListener("click",()=>{
  if(!puzzle)return;
  if(check(puzzle,values)){finished=performance.now();message("Solved! All rules satisfied. Hints used: "+hints+".");}
  else message(values.includes(0)?"Some cells are unfinished.":"At least one rule is not satisfied.");
});
$("hint").addEventListener("click",()=>{if(!puzzle)return;const h=hint(puzzle,values);if(h){choose(h.cell);edit(h.cell,h.value);hints++;message("One cell revealed.");}});
$("board").addEventListener("keydown",e=>{
  if(!puzzle)return;
  const w=layout?.type==="graph"?2:puzzle.width,h=layout?.type==="graph"?Math.ceil(values.length/2):puzzle.height,r=Math.floor(selected/w),c=selected%w;
  const nav={ArrowLeft:r*w+Math.max(0,c-1),ArrowRight:r*w+Math.min(w-1,c+1),ArrowUp:Math.max(0,r-1)*w+c,ArrowDown:Math.min(h-1,r+1)*w+c};
  if(Object.hasOwn(nav,e.key)){e.preventDefault();const next=nav[e.key];const b=$("board").querySelector('[data-cell="'+next+'"]');if(b){choose(next);b.focus();}}
  else if(e.key==="Backspace"||e.key==="Delete"){e.preventDefault();edit(selected,0);}
  else if(/^[1-9]$/.test(e.key)){e.preventDefault();edit(selected,Number(e.key));}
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
