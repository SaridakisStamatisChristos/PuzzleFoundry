import fs from "node:fs";
import assert from "node:assert/strict";
import {normalize,check} from "../player/engine.mjs";
const raw=JSON.parse(fs.readFileSync(process.argv[2],"utf8"));
const p=normalize(raw);
assert.ok(p.solution,"embedded solution rejected by independent browser rules");
assert.ok(check(p,p.solution),"witness not accepted");
const wrong=p.solution.slice();
wrong[0]=0;
assert.ok(!check(p,wrong),"incomplete board accepted");

import {layoutFor,deriveAux} from "../player/layouts.mjs";
if(p.title==="killer-premium")assert.ok(layoutFor(p),"Killer native layout recognition failed");
if(["loop-3","knight-path","king-path","kakuro-4","star-battle-5","kakuro-7","star-battle-8","ships-4","bridges-8"].includes(p.title))assert.ok(layoutFor(p),"native layout recognition failed");

if(["ships-4","bridges-8"].includes(p.title)){
  const layout=layoutFor(p);assert.ok(layout);
  const values=p.solution.slice();
  for(let i=layout.primary;i<values.length;i++)values[i]=0;
  deriveAux(layout,values,p.givens);
  assert.deepEqual(values,p.solution,"native auxiliary reconstruction differs from checked witness");
  assert.ok(check(p,values));
  values[0]=0;deriveAux(layout,values,p.givens);assert.ok(!check(p,values));
}

if(raw.schema==="puzzlefoundry-physical-v1"){assert.ok(layoutFor(p),"premium native layout rejected");assert.ok(check(p,p.solution));}
