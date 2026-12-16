import {list} from "./catalogue.mjs";
const root=document.getElementById("catalogue");
function el(tag,text){const e=document.createElement(tag);e.textContent=text;return e;}
for(const p of list()){
  const card=el("article","");card.className="product";
  const label=el("p",p.format);label.className="eyebrow";
  card.append(label,el("h3",p.title),el("p",p.description));
  if(p.checkout){
    const a=el("a","View checkout");a.href=p.checkout;a.rel="noopener noreferrer";a.className="action";card.append(a);
  }else{
    const note=el("p","Checkout not configured");note.className="disabled";card.append(note);
  }
  root.append(card);
}
