import assert from "node:assert/strict";
import {normalize,check,hint,fresh,rulesText} from "./engine.mjs";
const g=Array.from("530070000600195000098000060800060003400803001700020006060000280000419005000080079",Number);
const solution=Array.from("534678912672195348198342567859761423426853791713924856961537284287419635345286179",Number);
const a=normalize({puzzle:{genre:"number_placement",givens:g},certificate:{solution}});
assert(check(a,solution));assert(!check(a,fresh(a)));assert.equal(hint(a,fresh(a)).value,4);
const bad=solution.slice();bad[0]=4;assert(!check(a,bad));
const b=normalize({puzzle:{genre:"picture_grid",clues:{rows:[[2],[1]],cols:[[2],[1]]}},certificate:{solution:[1,1,1,0]}});
assert(check(b,[2,2,2,1]));assert(!check(b,[2,2,1,2]));assert.deepEqual(hint(b,[0,0,0,0]),{cell:0,value:2});
const c=normalize({puzzle:{name:"ordered cage",width:2,height:1,givens:[0,0],model:{order:3,cells:2,rules:[{Sum:{cells:[0,1],target:3}},{Less:{left:0,right:1}},{Table:{cells:[0,1],tuples:[[1,2]]}}]}},proof:{solution:[1,2]}});
assert(check(c,[1,2]));assert(!check(c,[2,1]));assert.equal(rulesText(c).length,3);
assert.throws(()=>normalize({genre:"number_placement",givens:[1]}));
assert.throws(()=>normalize({genre:"picture_grid",clues:{rows:[[3]],cols:[[1]]}}));
assert.throws(()=>normalize({width:1,height:1,givens:[0],model:{cells:1,order:2,rules:[{Table:{cells:[9],tuples:[[1]]}}]}}));
assert.equal(normalize({puzzle:{genre:"number_placement",givens:g},certificate:{solution:bad}}).solution,undefined);
console.log("Player validation tests passed");

const graph=normalize({width:3,height:1,givens:[0,0,0],model:{order:2,cells:3,rules:[{Connected:{cells:[0,1,2],edges:[[0,1],[1,2]],value:2}}]}});
assert(check(graph,[2,2,2]));assert(!check(graph,[2,1,2]));assert(!check(graph,[1,1,1]));

import {graphLayout,layoutFor} from "./layouts.mjs";
for(const name of ["loop-3","knight-path","king-path"]){const l=graphLayout(name);const raw={name,width:l.edges.length,height:1,givens:Array(l.edges.length).fill(0),model:{order:2,cells:l.edges.length,rules:l.rules}};assert.equal(layoutFor(normalize(raw)).type,"graph");raw.model.rules.pop();assert.equal(layoutFor(normalize(raw)),null);}

import {deriveAux} from "./layouts.mjs";
assert.deepEqual(deriveAux({type:"bridges",edges:[[0,1],[1,2]]},[2,0,...Array(10).fill(0)],Array(12).fill(0)).slice(10),[2,0]);
