import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import http from "node:http";
import {chromium} from "playwright";
const root=path.resolve(process.argv[2]),fixtures=path.resolve(process.argv[3]),out=path.resolve(process.argv[4]);
await fs.mkdir(out,{recursive:true});
const mime={".html":"text/html; charset=utf-8",".css":"text/css",".mjs":"text/javascript",".json":"application/json"};
const server=http.createServer(async(req,res)=>{
  try{
    const url=new URL(req.url,"http://127.0.0.1");
    let file=path.resolve(root,"."+decodeURIComponent(url.pathname));
    if(file!==root&&!file.startsWith(root+path.sep))throw Error("path");
    if((await fs.stat(file)).isDirectory())file=path.join(file,"index.html");
    const content=await fs.readFile(file);res.writeHead(200,{"Content-Type":mime[path.extname(file)]??"application/octet-stream"});res.end(content);
  }catch{res.writeHead(404);res.end();}
});
await new Promise(r=>server.listen(0,"127.0.0.1",r));
const origin="http://127.0.0.1:"+server.address().port;
const browser=await chromium.launch({headless:true});
const results=[],errors=[],external=[];
try{
  const c=await browser.newContext({viewport:{width:1280,height:900},acceptDownloads:true});
  await c.route("**/*",route=>{const u=route.request().url();if(u.startsWith(origin+"/")||u.startsWith("blob:")||u.startsWith("data:"))return route.continue();external.push(u);return route.abort();});
  const page=await c.newPage();page.on("pageerror",e=>errors.push(e.message));
  for(const name of ["kakuro","cross-sums","arithmetic","star-battle","battleships","bridges","slitherlink","knight-path","king-path"]){
    const fixture=path.join(fixtures,"physical-"+name,"00001.json");
    const raw=JSON.parse(await fs.readFile(fixture,"utf8")),p=raw.puzzle,solution=raw.proof.solution;
    await page.goto(origin+"/player/");
    await page.locator("#file").setInputFiles(fixture);
    await page.waitForFunction(title=>document.querySelector("#title").textContent===title,p.name);
    await page.locator("#check").click();
    assert.match(await page.locator("#status").textContent(),/unfinished|not satisfied/);
    const first=p.givens.findIndex(v=>v===0);
    const cell=page.locator('#board [data-cell="'+first+'"]');
    await cell.focus();await cell.press(String(name==="bridges"?solution[first]-1:solution[first]));
    const edited=await cell.textContent();
    await page.locator("#undo").click();assert.notEqual(await cell.textContent(),edited);
    await page.locator("#hint").click();assert.match(await page.locator("#status").textContent(),/One cell revealed/);
    await page.locator("#reset").click();
    await page.screenshot({path:path.join(out,name+"-puzzle.png"),fullPage:true});
    const visible=await page.locator("#board [data-cell]").count();
    assert.equal(visible,["kakuro","cross-sums"].includes(name)?raw.spec.white.length:solution.length);
    const indices=await page.locator("#board [data-cell]").evaluateAll(nodes=>nodes.map(n=>Number(n.dataset.cell)).sort((a,b)=>a-b));
    assert.deepEqual(indices,["kakuro","cross-sums"].includes(name)?raw.spec.white:Array.from({length:solution.length},(_,i)=>i));
    for(let i=0;i<solution.length;i++){
      if(p.givens[i])continue;
      const button=page.locator('#board [data-cell="'+i+'"]');
      await button.focus();await button.press(String(name==="bridges"?solution[i]-1:solution[i]));
    }
    await page.locator("#check").click();assert.match(await page.locator("#status").textContent(),/Solved!/);
    const dl=page.waitForEvent("download");await page.locator("#export").click();const file=await dl;
    await file.saveAs(path.join(out,name+"-timing-fixture.json"));
    const timing=JSON.parse(await fs.readFile(path.join(out,name+"-timing-fixture.json"),"utf8"));
    assert.equal(timing.schema,"puzzlefoundry-local-timing-v2");assert.equal(timing.hints,0);
    await page.screenshot({path:path.join(out,name+"-solved.png"),fullPage:true});
    results.push({name,passed:true,visible});console.log("Browser PASS",name);
  }
  assert.deepEqual(errors,[]);assert.deepEqual(external,[]);
  await fs.writeFile(path.join(out,"summary.json"),JSON.stringify({results,external_requests:0,page_errors:0,timing_provenance:"automated fixture"},null,2));
}finally{await browser.close();await new Promise(r=>server.close(r));}
