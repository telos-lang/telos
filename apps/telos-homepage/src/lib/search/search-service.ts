import "server-only";
import {getContent} from "../content";
import {getSources,getSourceSearch} from "../source-content";
import {sourceUrl,type SourceCatalog} from "../source-model";
import {selectorLabel} from "../source-selectors.mjs";
import {fileQuery,nameScore,type Domain,type SearchGroup,type SearchMode,type SearchResponse,type ModuleResult} from "./model";
import {searchDocuments} from "./document-index";
function modules(catalog:SourceCatalog,q:string,active:string,limit:number):SearchGroup{
 const rows:ModuleResult[]=[];
 for(const m of catalog.modules){
  const score=Math.max(nameScore(q,m.name),nameScore(q,m.name.split(".").at(-1)||""));
  if(!score)continue;
  rows.push({domain:"modules",id:"module:"+m.id,title:m.name,subtitle:m.package,score:score+(m.id===active?3:0),href:sourceUrl(m.id),packageName:m.package,lineCount:m.lineCount,kind:m.index?"namespace":"module",children:catalog.modules.filter(x=>x.package===m.package&&x.name.startsWith(m.name+".")&&x.name.slice(m.name.length+1).split(".").length===1).map(x=>x.name)});
 }
 for(const p of catalog.packages){
  const root=catalog.modules.find(m=>m.package===p.id&&m.index&&m.path.length===1);
  if(!root)continue;
  const score=Math.max(nameScore(q,p.name),nameScore(q,p.namespace));
  if(score)rows.push({domain:"modules",id:"package:"+p.id,title:p.namespace,subtitle:p.name+" · "+p.version,score,href:sourceUrl(root.id),packageName:p.name,lineCount:root.lineCount,kind:"package",children:catalog.modules.filter(m=>m.package===p.id&&m.name.startsWith(p.namespace+".")&&m.name.slice(p.namespace.length+1).split(".").length===1).map(m=>m.name)});
 }
 rows.sort((a,b)=>b.score-a.score||a.id.localeCompare(b.id));
 return {domain:"modules",total:rows.length,items:rows.slice(0,limit)};
}
export function globalSearch(mode:SearchMode,query:string,active:string,document:string):SearchResponse{
 const domains:Exclude<Domain,"actions">[]=mode==="all"?["documents","symbols","modules","files"]:mode==="actions"?[]:[mode];
 const groups:SearchGroup[]=[],unavailable:Domain[]=[];
 const limit=mode==="all"?8:60;
 for(const domain of domains){
  try{
   if(domain==="documents"){groups.push(searchDocuments(getContent(),query,document,limit));continue;}
   const catalog=getSources();
   if(domain==="modules"){groups.push(modules(catalog,query,active,limit));continue;}
   const parsed=domain==="files"?fileQuery(query):{query,line:undefined};
   const result=getSourceSearch(catalog,domain,parsed.query,active);
   const items=result.items.slice(0,limit).map(t=>{
    const title=domain==="symbols"?(t.isAttribute?"@":"")+selectorLabel(t,true):t.name;
    const line=domain==="files"?parsed.line?Math.min(parsed.line,t.lineCount||parsed.line):undefined:t.column?"L"+t.line+"C"+t.column:t.kind==="namespace"?undefined:t.line;
    const file=domain==="files"&&parsed.line?catalog.modules.find(m=>m.id===t.moduleId):undefined;
    const target=file&&typeof line==="number"?{...t,preview:file.body.split("\n").slice(Math.max(0,line-17),line+16).join("\n")}:t;
    return {domain,id:domain+":"+t.id,title,subtitle:t.moduleName,score:Math.max(nameScore(parsed.query,title),nameScore(parsed.query,t.name),nameScore(parsed.query,t.moduleName)-15,20),href:sourceUrl(t.moduleId,line),target};
   });
   groups.push({domain,total:result.total,items});
  }catch(error){console.error("Search provider failed",domain,error);unavailable.push(domain);}
 }
 return {groups,unavailable};
}
