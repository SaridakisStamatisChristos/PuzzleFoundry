const $=id=>document.getElementById(id);
const token=document.querySelector('meta[name="workstation-token"]').content;
const selected=new Set();
let config,previewURL=null,refreshing=false;
async function request(path,body){
  const res=await fetch(path,{headers:{"X-Workstation-Token":token,...(body===undefined?{}:{"Content-Type":"application/json"})},method:body===undefined?"GET":"POST",...(body===undefined?{}:{body:JSON.stringify(body)})});
  if(!res.ok){const e=await res.json().catch(()=>({}));throw Error(e.error||"Request failed");}
  return res.json();
}
function el(tag,text){const e=document.createElement(tag);if(text!==undefined)e.textContent=text;return e;}
function options(id,values,preferred){const s=$(id);s.replaceChildren(...values.map(v=>{const o=el("option",v);o.value=v;return o;}));if(values.includes(preferred))s.value=preferred;}
function notify(text,bad=false){$("notice").textContent=text;$("notice").className=bad?"error":"";}
function family(){const v=$("preset").value.slice(8);return ["sudoku","nonogram","killer"].includes(v)?v:"physical";}
function updateFamily(){const k=family();options("tier",config.tiers[k],k==="sudoku"?"medium":k==="killer"?"easy":"any");$("nonogram").hidden=k!=="nonogram";}
async function artifact(jid,name,preview){
  const r=await fetch("/api/file/"+jid+"/"+name,{headers:{"X-Workstation-Token":token}});
  if(!r.ok)throw Error("Artifact unavailable");
  const url=URL.createObjectURL(await r.blob());
  if(preview){if(previewURL)URL.revokeObjectURL(previewURL);previewURL=url;$("preview").src=url;$("preview").hidden=false;$("preview-label").textContent=name;}
  else{const a=el("a");a.href=url;a.download=name.split("/").pop();document.body.append(a);a.click();a.remove();setTimeout(()=>URL.revokeObjectURL(url),60000);}
}
function action(text,fn){const b=el("button",text);b.type="button";b.className="secondary small";b.onclick=()=>Promise.resolve(fn()).catch(e=>notify(e.message,true));return b;}
function renderJobs(jobs){
  const list=$("jobs");list.replaceChildren();
  if(!jobs.length){list.append(el("p","No production jobs yet."));return;}
  for(const s of jobs){
    const row=el("article");row.className="job";row.dataset.job=s.id;
    const head=el("div");head.className="jobhead";
    if(s.request.action==="generate"&&s.status==="ready"){
      const c=el("input");c.type="checkbox";c.checked=selected.has(s.id);c.setAttribute("aria-label","Select "+s.request.preset+" batch");c.onchange=()=>c.checked?selected.add(s.id):selected.delete(s.id);head.append(c);
    }
    const label=el("strong",s.request.preset||s.request.title||s.request.action);head.append(label);
    const status=el("span",s.status);status.className="status "+s.status;head.append(status);row.append(head);
    if(s.request.action==="generate")row.append(el("p",s.request.tier+" · "+s.request.count+" puzzles · seed "+s.request.seed));
    if(s.error)row.append(el("pre",s.error));
    if(s.status==="ready"){
      const meta=el("p",Object.entries(s.result||{}).filter(([k,v])=>typeof v==="number").map(([k,v])=>k+": "+v).join(" · "));row.append(meta);
      const files=el("div");files.className="filelist";
      for(const name of s.files){
        if(name.endsWith(".svg")||name.endsWith(".png"))files.append(action("Preview "+name.split("/").pop(),()=>artifact(s.id,name,true)));
        files.append(action("Download "+name.split("/").pop(),()=>artifact(s.id,name,false)));
      }row.append(files);
    }list.append(row);
  }
}
async function refresh(){
  if(refreshing)return;refreshing=true;
  try{const [jobs,inventory]=await Promise.all([request("/api/jobs"),request("/api/inventory")]);renderJobs(jobs);
    $("inventory").replaceChildren(...Object.entries(inventory).map(([k,v])=>{const tr=el("tr");for(const x of [k,v.total,v.available,v.delivered])tr.append(el("td",String(x)));return tr;}));
  }catch(e){notify(e.message,true);}finally{refreshing=false;}
}
async function submit(data){const s=await request("/api/jobs",data);notify("Job queued: "+s.id.slice(0,8));await refresh();}
async function setup(){
  config=await request("/api/config");options("preset",config.presets,"premium-sudoku");options("art",config.themes,"mixed");options("trim",config.trims,"letter");options("paper",config.papers,"white");options("cover",config.covers,"midnight");updateFamily();$("preset").onchange=updateFamily;
  $("generate").onsubmit=e=>{e.preventDefault();const d={action:"generate",preset:$("preset").value,tier:$("tier").value,seed:$("seed").value,count:Number($("count").value),budget:Number($("budget").value)};
    if(family()==="nonogram")Object.assign(d,{theme:$("art").value,height:Number($("height").value),width:Number($("width").value)});
    submit(d).catch(e=>notify(e.message,true));};
  $("stock").onclick=()=>submit({action:"inventory",jobs:[...selected]}).catch(e=>notify(e.message,true));
  $("book").onsubmit=e=>{e.preventDefault();submit({action:"book",jobs:[...selected],title:$("title").value,subtitle:$("subtitle").value,author:$("author").value,rights:$("rights").value,trim:$("trim").value,template:$("template").value,paper:$("paper").value,theme:$("cover").value,print:$("print").checked}).catch(e=>notify(e.message,true));};
  $("refresh").onclick=refresh;await refresh();setInterval(refresh,2000);
}
setup().catch(e=>notify(e.message,true));
