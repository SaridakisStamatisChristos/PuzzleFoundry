import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import http from "node:http";
import {chromium} from "playwright";
const root=path.resolve(process.argv[2]),fixtures=path.resolve(process.argv[3]),evidence=path.resolve(process.argv[4]);
await fs.mkdir(evidence,{recursive:true});
const mime={".html":"text/html; charset=utf-8",".css":"text/css",".mjs":"text/javascript",".svg":"image/svg+xml",".pdf":"application/pdf",".zip":"application/zip",".json":"application/json"};
const server=http.createServer(async(req,res)=>{
  try{
    const url=new URL(req.url,"http://127.0.0.1");
    let file=path.resolve(root,"."+decodeURIComponent(url.pathname));
    if(file!==root&&!file.startsWith(root+path.sep))throw Error("path");
    if((await fs.stat(file)).isDirectory())file=path.join(file,"index.html");
    const content=await fs.readFile(file);
    res.writeHead(200,{"Content-Type":mime[path.extname(file)]??"application/octet-stream","Content-Length":content.length});res.end(content);
  }catch{res.writeHead(404);res.end();}
});
await new Promise(resolve=>server.listen(0,"127.0.0.1",resolve));
const origin="http://127.0.0.1:"+server.address().port;
const browser=await chromium.launch({headless:true});
const results=[];
try{
  const context=await browser.newContext({viewport:{width:1280,height:900},acceptDownloads:true});
  const external=[],errors=[];
  await context.route("**/*",route=>{
    const u=route.request().url();
    if(u.startsWith(origin+"/")||u.startsWith("blob:")||u.startsWith("data:"))return route.continue();
    external.push(u);return route.abort();
  });
  const page=await context.newPage();
  page.on("pageerror",err=>errors.push(err.message));
  await page.goto(origin+"/site/");
  assert.equal(await page.locator("#catalogue .product").count(),16);
  assert.equal(await page.locator("#samples .product").count(),17);
  assert.equal(await page.getByText("Checkout not configured",{exact:true}).count(),16);
  assert.equal(await page.locator('a[href^="https://buy.stripe.com"]').count(),0);
  await page.screenshot({path:path.join(evidence,"storefront-desktop.png"),fullPage:true});
  const download=page.waitForEvent("download");
  await page.getByRole("link",{name:"Download complete sample pack"}).first().click();
  const file=await download;
  assert.equal(file.suggestedFilename(),"number.zip");
  await file.saveAs(path.join(evidence,"number.zip"));
  assert.deepEqual(await fs.readFile(path.join(evidence,"number.zip")),await fs.readFile(path.join(root,"site/samples/number.zip")));
  await page.getByRole("link",{name:"Try a free puzzle"}).click();
  await page.waitForURL("**/player/");
  for(const name of ["number","picture","kakuro-4","kakuro-7","star-battle-5","star-battle-8","knight-path","ships-4","bridges-8"]){
    const fixture=path.join(fixtures,name+".json");
    const raw=JSON.parse(await fs.readFile(fixture,"utf8"));
    const p=raw.puzzle,solution=(raw.proof?.solution??raw.certificate?.solution).map(v=>name==="picture"?v+1:v);
    const primary=name==="ships-4"?16:name==="bridges-8"?10:solution.length;
    const givens=p.givens??Array(solution.length).fill(0);
    await page.locator("#file").setInputFiles(fixture);
    await page.waitForFunction(()=>document.querySelector("#status").textContent==="Puzzle loaded.");
    const cells=page.locator("#board [data-cell]");
    assert.equal(await cells.count(),name==="kakuro-4"?8:name==="kakuro-7"?16:primary,name+" visible editable representation");
    await page.locator("#check").click();
    assert.match(await page.locator("#status").textContent(),/unfinished|not satisfied/);
    const first=Array.from({length:primary},(_,i)=>i).find(i=>!givens[i]);
    const cell=page.locator('#board [data-cell="'+first+'"]');
    await cell.focus();
    await cell.press(String(name==="bridges-8"?solution[first]-1:solution[first]));
    const edited=await cell.textContent();
    await page.locator("#undo").click();
    assert.notEqual(await cell.textContent(),edited,name+" undo");
    await page.locator("#hint").click();
    assert.match(await page.locator("#status").textContent(),/One cell revealed/);
    await page.locator("#reset").click();
    await page.screenshot({path:path.join(evidence,name+"-puzzle.png"),fullPage:true});
    for(let i=0;i<primary;i++){
      if(givens[i])continue;
      const button=page.locator('#board [data-cell="'+i+'"]');
      await button.focus();
      await button.press(String(name==="bridges-8"?solution[i]-1:solution[i]));
    }
    await page.locator("#check").click();
    assert.match(await page.locator("#status").textContent(),/Solved!/,name);
    const timingPromise=page.waitForEvent("download");
    await page.locator("#export").click();
    const timing=await timingPromise;
    const timingPath=path.join(evidence,name+"-timing-fixture.json");
    await timing.saveAs(timingPath);
    const record=JSON.parse(await fs.readFile(timingPath,"utf8"));
    assert.equal(record.schema,"puzzlefoundry-local-timing-v2");
    assert.equal(record.hints,0);
    assert.match(record.puzzle_hash,/^[0-9a-f]{64}$/);
    await page.screenshot({path:path.join(evidence,name+"-solved.png"),fullPage:true});
    results.push({preset:name,passed:true});
    console.log("Browser PASS",name);
  }
  await page.setViewportSize({width:390,height:844});
  await page.goto(origin+"/site/");
  await page.locator("#samples .product").first().waitFor();
  assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),"mobile storefront overflows viewport");
  await page.screenshot({path:path.join(evidence,"storefront-mobile.png"),fullPage:true});
  assert.deepEqual(external,[],"unexpected external requests");
  assert.deepEqual(errors,[],"browser exceptions");
  await fs.writeFile(path.join(evidence,"browser-summary.json"),JSON.stringify({passed:results.length,results,external_requests:0,page_errors:0,timing_provenance:"automated fixture, not human data"},null,2));
}finally{await browser.close();await new Promise(resolve=>server.close(resolve));}
