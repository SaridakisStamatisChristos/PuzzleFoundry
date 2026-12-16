import {list} from "./catalogue.mjs";
import {samples} from "./samples.mjs";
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

const shelf=document.getElementById("samples");
if(samples.length===0)shelf.append(el("p","Build the public sample edition to enable verified downloads."));
for(const p of samples){
  const card=el("article","");card.className="product sample";
  const picture=el("img","");picture.src="samples/"+p.id+".svg";picture.alt=p.title+" puzzle preview";picture.loading="lazy";
  const a=el("a","Download printable PDF");a.href="samples/"+p.id+".pdf";a.download=p.id+".pdf";a.className="action";
  const b=el("a","Download complete sample pack");b.href="samples/"+p.id+".zip";b.download=p.id+".zip";b.className="secondary";
  card.append(picture,el("h3",p.title),el("p","Includes a verified puzzle, answer and proof in the ZIP."),a,b);
  shelf.append(card);
}
