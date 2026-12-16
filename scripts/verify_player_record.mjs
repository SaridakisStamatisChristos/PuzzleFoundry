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

import {layoutFor} from "../player/layouts.mjs";
if(["loop-3","knight-path","king-path","kakuro-4","star-battle-5","kakuro-7","star-battle-8"].includes(p.title))assert.ok(layoutFor(p),"native layout recognition failed");
