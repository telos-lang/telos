// Catalogue authored diagram placements, rather than guessing relationships from titles.
export function diagramCatalogue(snapshot){
 const byId=new Map();
 const book=new Set(snapshot.book);
 for(const page of snapshot.pages){
  if(!book.has(page.id)||page.kind!=="markdown")continue;
  for(const [href,link] of Object.entries(page.links)){
   if(!link.diagram||!link.path||!link.modelPath)continue;
   // build_content.py registers image and ordinary links alike; catalogue only actual figures.
   if(!page.body.split("\n").some(line=>line.includes("![")&&line.includes("]("+href+")")))continue;
   const model=link.diagram;
   let entry=byId.get(model.id);
   if(!entry){entry={id:model.id,model,asset:"/generated/"+link.path,modelPath:link.modelPath,sourcePages:link.sourcePages??[],navigation:link.diagramNavigation??[],placements:[]};byId.set(model.id,entry);}
   if(!entry.placements.some(p=>p.id===page.id))entry.placements.push({id:page.id,title:page.title});
  }
 }
 return [...byId.values()].sort((a,b)=>a.model.title.localeCompare(b.model.title)||a.id.localeCompare(b.id));
}
export function relatedDiagrams(entry,entries){
 // Only common exact Telos source documents or explicit Atlas targets qualify.
 // Shared specification chapters alone are too broad to imply a useful relationship.
 const sources=new Set(entry.model.sources.filter(s=>s.endsWith(".telos")));
 const atlas=new Set(entry.navigation.filter(n=>n.kind==="atlas").map(n=>n.target));
 return entries.filter(e=>e.id!==entry.id).map(e=>{
  const sharedSources=e.model.sources.filter(s=>sources.has(s));
  const sharedAtlas=[...new Set(e.navigation.filter(n=>n.kind==="atlas"&&atlas.has(n.target)).map(n=>n.target))];
  return {id:e.id,title:e.model.title,sharedSources,sharedAtlas};
 }).filter(e=>e.sharedSources.length||e.sharedAtlas.length).sort((a,b)=>b.sharedSources.length-a.sharedSources.length||b.sharedAtlas.length-a.sharedAtlas.length||a.title.localeCompare(b.title));
}
export function searchDiagrams(entries,query,kind="all",scope="all"){
 const tokens=query.toLowerCase().trim().split(/\s+/).filter(Boolean);
 return entries.filter(e=>{
  if(kind!=="all"&&e.model.kind!==kind||scope!=="all"&&e.model.scope!==scope)return false;
  const haystack=[e.model.title,e.id,e.model.description,e.model.kind,e.model.scope,...e.model.sources,...e.placements.flatMap(p=>[p.title,p.id]),JSON.stringify(e.model.body)].join(" ").toLowerCase();
  return tokens.every(t=>haystack.includes(t));
 });
}
