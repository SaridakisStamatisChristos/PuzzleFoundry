import assert from "node:assert/strict";
import {checkoutLink,list,premiumProducts} from "./catalogue.mjs";
assert.equal(premiumProducts.length,12);
assert.equal(new Set(list().map(p=>p.id)).size,16);
assert.equal(checkoutLink("https://buy.stripe.com/live_example"),null);
assert.ok(list().every(p=>p.checkout===null));
assert.equal(checkoutLink("https://buy.stripe.com/test_example"),"https://buy.stripe.com/test_example");
for(const url of ["javascript:alert(1)","https://buy.stripe.com.attacker.test/x","https://buy.stripe.com@evil.test/x","http://buy.stripe.com/x","https://buy.stripe.com:8443/x","https://buy.stripe.com/x?redirect=evil","https://buy.stripe.com/x#bad",null]){
  assert.equal(checkoutLink(url),null);
}
assert.equal(list({checkout:{number:"https://buy.stripe.com/test_example"}}).filter(p=>p.checkout).length,1);
console.log("Storefront configuration tests passed");
