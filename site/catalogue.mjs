// Explicit operator configuration; no invented live products or payment links.
export const premiumProducts=[{"id":"premium-sudoku","title":"Premium Classic Sudoku","description":"Independently verified unique puzzles with deduction guides and solutions.","format":"Premium printable packs"},{"id":"premium-nonogram","title":"Premium Nonogram","description":"Independently verified unique puzzles with deduction guides and solutions.","format":"Premium printable packs"},{"id":"premium-killer","title":"Premium Killer Sudoku","description":"Independently verified unique puzzles with deduction guides and solutions.","format":"Premium printable packs"},{"id":"premium-kakuro","title":"Premium Kakuro","description":"Independently verified unique puzzles with deduction guides and solutions.","format":"Premium printable packs"},{"id":"premium-cross-sums","title":"Premium Cross Sums","description":"Independently verified unique puzzles with deduction guides and solutions.","format":"Premium printable packs"},{"id":"premium-arithmetic","title":"Premium Arithmetic cages","description":"Independently verified unique puzzles with deduction guides and solutions.","format":"Premium printable packs"},{"id":"premium-star-battle","title":"Premium Star Battle","description":"Independently verified unique puzzles with deduction guides and solutions.","format":"Premium printable packs"},{"id":"premium-battleships","title":"Premium Battleships","description":"Independently verified unique puzzles with deduction guides and solutions.","format":"Premium printable packs"},{"id":"premium-bridges","title":"Premium Bridges","description":"Independently verified unique puzzles with deduction guides and solutions.","format":"Premium printable packs"},{"id":"premium-slitherlink","title":"Premium Slitherlink","description":"Independently verified unique puzzles with deduction guides and solutions.","format":"Premium printable packs"},{"id":"premium-knight-path","title":"Premium Knight Path","description":"Independently verified unique puzzles with deduction guides and solutions.","format":"Premium printable packs"},{"id":"premium-king-path","title":"Premium King Path","description":"Independently verified unique puzzles with deduction guides and solutions.","format":"Premium printable packs"}];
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
    if(u.protocol!=="https:"||u.hostname!=="buy.stripe.com"||u.port||u.username||u.password||!/^\/test_[A-Za-z0-9_]+$/.test(u.pathname)||u.search||u.hash)return null;
    return u.href;
  }catch{return null;}
}
export function list(config=merchant){
  return [...products,...premiumProducts].map(p=>({...p,checkout:checkoutLink(config.checkout?.[p.id])}));
}
