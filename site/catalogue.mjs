// Explicit operator configuration; no invented live products or payment links.
export const products=[
  {id:"number",title:"Number placement",description:"Classic Sudoku and extended number-placement variants.",format:"Printable packs and books"},
  {id:"picture",title:"Picture logic",description:"Run-length clues and symmetrical picture puzzles.",format:"Printable packs and books"},
  {id:"variants",title:"Specialist puzzles",description:"Kakuro, Star Battle, cages, arrows, thermometers and graph puzzles.",format:"Printable packs and books"},
  {id:"daily",title:"Daily puzzle service",description:"Scheduled, independently verified deliveries with a shared duplicate ledger.",format:"Customer file delivery"}
];
// Replace entries only after configuring actual merchant payment links.
export const merchant={checkout:{}};
export function checkoutLink(value){
  if(typeof value!=="string"||!value||value.length>2048)return null;
  try{
    const u=new URL(value);
    if(u.protocol!=="https:"||u.hostname!=="buy.stripe.com"||u.port||u.username||u.password||!/^\/[A-Za-z0-9_]+$/.test(u.pathname)||u.search||u.hash)return null;
    return u.href;
  }catch{return null;}
}
export function list(config=merchant){
  return products.map(p=>({...p,checkout:checkoutLink(config.checkout?.[p.id])}));
}
