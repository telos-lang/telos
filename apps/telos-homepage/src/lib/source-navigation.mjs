// Source-index navigation. Never treat a spelling match as compiler-owned identity.
import {tokenLines} from "./telos-highlight.mjs";
import {selectorMetadata,declarationToken} from "./source-selectors.mjs";
import {documentationBlocks} from "./telosdoc.mjs";

const types=new Set(["class","data","trait","protocol","type","object","measure"]);
const classLike=new Set(["class","data","object"]);
const ignored=new Set(["space","comment","doc","string","number","operator","punctuation"]);
const directiveKinds=new Set(["import","export","expose"]);
const name=t=>!!t&&/^[A-Za-z_]\w*$/.test(t.text);
const unique=xs=>[...new Map(xs.map(x=>[x.id,x])).values()];
const shortName=e=>e.name.replace(/^Self\./,"");
const key=t=>t.line+":"+t.index;
function match(ts,i,a,b){
 let depth=0;for(let j=i;j<ts.length;j++){if(ts[j].text===a)depth++;else if(ts[j].text===b&&--depth===0)return j;}return -1;
}
function afterGeneric(ts,i){if(ts[i]?.text!=="<")return i;const j=match(ts,i,"<",">");return j<0?i:j+1;}
function parts(ts){
 const groups=[];let start=0,depth=0;
 for(let i=0;i<ts.length;i++){const v=ts[i].text;if(["(","[","{","<"].includes(v))depth++;else if([")","]","}",">"].includes(v))depth--;else if(v===","&&depth===0){groups.push(ts.slice(start,i));start=i+1}}
 if(start<ts.length)groups.push(ts.slice(start));return groups.filter(g=>g.length);
}
function callShape(ts,i,decl=false){
 const start=afterGeneric(ts,i+1);if(ts[start]?.text!=="(")return null;
 const end=match(ts,start,"(",")");if(end<0)return null;
 return parts(ts.slice(start+1,end)).map(g=>decl?(g[0]?.text==="_"?"_":g[1]?.text===":"||g[2]?.text===":"?g[0].text:"?"):(g[1]?.text===":"?g[0].text:"_"));
}
function compatible(a,b){return a&&b&&a.length===b.length&&a.every((x,i)=>x==="?"||b[i]==="?"||x===b[i]);}
function tokenize(m){
 const rows=tokenLines(m.body),lines=[],ts=[];
 for(let i=0;i<rows.length;i++){
  let col=0;const line=[];
  rows[i].forEach((t,index)=>{const item={...t,line:i+1,index,col,pos:ts.length};col+=t.text.length;if(!["space","comment","doc"].includes(t.role)){ts.push(item);line.push(item);}});
  lines.push(line);
 }
 return {rows,lines,ts};
}
function directiveRecords(m,lines){
 const out=[];
 for(let i=0;i<lines.length;i++){
  const row=lines[i],head=row[0]?.text;
  if(!["import","from","export","expose"].includes(head))continue;
  // Export declaration modifiers are not module directives.
  if(head==="export"&&!m.outline.some(e=>e.line===i+1&&e.kind==="export"))continue;
  if(head!=="export"&&!m.outline.some(e=>e.line===i+1&&directiveKinds.has(e.kind)))continue;
  const ts=[...row];let depth=ts.reduce((n,t)=>n+(t.text==="("?1:t.text===")"?-1:0),0);
  for(let j=i+1;depth>0&&j<lines.length;j++){ts.push(...lines[j]);depth+=lines[j].reduce((n,t)=>n+(t.text==="("?1:t.text===")"?-1:0),0);}
  const from=ts.findIndex(t=>t.text==="from"),imp=ts.findIndex(t=>t.text==="import");
  let path=[],names=[],alias=null;
  if(head==="from"&&imp>0){path=ts.slice(1,imp);names=ts.slice(imp+1);}
  else if(head==="export"){names=ts.slice(1,from>0?from:undefined);if(from>0)path=ts.slice(from+1);}
  else {const a=ts.findIndex(t=>t.text==="as");path=ts.slice(1,a>0?a:undefined);alias=a>0?ts[a+1]:null;}
  path=path.filter(t=>t.text!==";");
  names=names.filter(t=>t.text!==";");
  if(names[0]?.text==="("&&match(names,0,"(",")")===names.length-1)names=names.slice(1,-1);
  const imports=parts(names).filter(g=>name(g[0])).map(g=>{const as=g.findIndex(t=>t.text==="as");return {token:g[0],alias:as>0?g[as+1]:null,shape:callShape(g,0,true)}});
  out.push({head:head==="from"?"import":head,path,names:imports,alias,tokens:ts,line:i+1});
 }
 return out;
}
function absolutePath(m,tokens){
 const spelling=tokens.map(t=>t.text).join("");if(!spelling.startsWith("."))return spelling;
 const n=spelling.match(/^\.+/)[0].length;
 const base=m.name.split(".");if(!m.index)base.pop();
 return [...base.slice(0,Math.max(0,base.length-n+1)),spelling.slice(n)].filter(Boolean).join(".");
}

export function createSourceNavigation(catalog,atlas){
 const atlasNodes=atlas?.nodes||[],atlasEdges=atlas?.edges||[];
 const byName=new Map(),byId=new Map(catalog.modules.map(m=>[m.id,m])),cache=new Map(),targets=new Map(),entriesById=new Map(),hierarchyCache=new Map(),membersByOwner=new Map(),conformancesByOwner=new Map(),familyCache=new Map(),nominalChildren=new Map(),typeGraphCache=new Map(); let relationsIndexed=false;
 for(const m of catalog.modules){if(!byName.has(m.name))byName.set(m.name,[]);byName.get(m.name).push(m);}
 const moduleTarget=m=>{
  const id=m.id+"#module";if(!targets.has(id))targets.set(id,{id,moduleId:m.id,moduleName:m.name,name:m.name,kind:"namespace",line:1,signature:m.name});
  return targets.get(id);
 };
 function parse(m){
  if(cache.has(m.id))return cache.get(m.id);
  const {rows,lines,ts}=tokenize(m),directives=directiveRecords(m,lines),entries=[],decl=new Map(),owners=new Map(),roots=new Map(),implRegions=[],sourceLines=m.body.split("\n");
  const docs=documentationBlocks(rows),docAt=new Map(docs.map(d=>[d.end+1,d]));
  const data={m,rows,lines,ts,directives,entries,decl,owners,roots,implRegions,sourceLines,bindings:null,locals:null};cache.set(m.id,data);
  const docFor=line=>{let at=line;while(at>1&&lines[at-2]?.[0]?.role==="attribute")at--;const d=docAt.get(at);return d?{prose:d.prose,tags:d.tags}:undefined};
  function add(t,kind,owner=null,signature=null,spelling=null){
   if(!t)return null;
   if(decl.has(key(t)))return decl.get(key(t));
   const id=m.id+"#L"+t.line+"C"+(t.col+1);
   const target={id,moduleId:m.id,moduleName:m.name,name:kind==="initializer"&&t.text==="Self"?"call":spelling||t.text,kind,line:t.line,column:t.col+1,signature:signature||sourceLines[t.line-1]?.trim()||t.text,owner:owner?.name,doc:owner?.line===t.line?undefined:docFor(t.line),...selectorMetadata(ts,t.pos,kind,owner?.name,m.name,sourceLines,spelling)};
   if(target.selectorKind==="getter"&&kind==="method")target.kind=kind="property";
   if(["method","fn","associated","property","subscript","initializer"].includes(kind)&&!target.selector)return null;
   const item={...target,token:t,parent:owner,shape:["method","associated","fn"].includes(kind)?callShape(ts,t.pos,true):null};
   targets.set(id,target);entries.push(item);entriesById.set(id,item);decl.set(key(t),item);
   if(owner){if(!owners.has(owner.id))owners.set(owner.id,new Map());const map=owners.get(owner.id);if(!map.has(item.name))map.set(item.name,[]);map.get(item.name).push(item);}
   else{if(!roots.has(t.text))roots.set(t.text,[]);roots.get(t.text).push(item);}
   return item;
  }
  const outlineMap=new Map();
  for(const e of m.outline){
   if(directiveKinds.has(e.kind))continue;
   if(["conformance","extension"].includes(e.kind)){
    const row=lines[e.line-1]||[],start=row.find(t=>["impl","extend","extension"].includes(t.text));
    if(!start)continue;
    const first=afterGeneric(ts,start.pos+1),boundary=m.outline.find(x=>!x.parent&&x.line>e.line)?.line??Infinity;
    let at=first,depth=0,forAt=-1,body=-1;
    for(;at<ts.length&&ts[at].line<boundary;at++){
     const v=ts[at].text;
     if(v==="{"&&depth===0){body=at;break;}
     if(v==="for"&&depth===0)forAt=at;
     if(v==="where"&&depth===0&&forAt<0){/* keep scanning for body */}
     if(["<","(","["].includes(v))depth++;
     else if([">",")","]"].includes(v))depth--;
    }
    const ownerToken=ts[forAt>=0?forAt+1:first];
    if(!name(ownerToken)||body<0)continue;
    let ownerName=ownerToken.text,oi=ownerToken.pos+1;
    while(ts[oi]?.text==="."&&name(ts[oi+1])){ownerName+="."+ts[oi+1].text;oi+=2;}
    const end=match(ts,body,"{","}");if(end<0)continue;
    let traitName,traitDisplay;
    if(forAt>=0&&name(ts[first])){traitName=ts[first].text;let ti=first+1;while(ts[ti]?.text==="."&&name(ts[ti+1])){traitName+="."+ts[ti+1].text;ti+=2;}traitDisplay=ts.slice(first,forAt).map(t=>t.text).join("");}
    const region={id:m.id+"#impl-"+e.line,name:ownerName,kind:e.kind,moduleId:m.id,moduleName:m.name,line:e.line,signature:e.signature,token:ownerToken,traitToken:forAt>=0?ts[first]:undefined,traitName,traitDisplay,bodyStart:body,bodyEnd:end};
    outlineMap.set(e.id,region);implRegions.push(region);continue;
   }
   const row=lines[e.line-1]||[],spelling=shortName(e);
   const t=declarationToken(row,e);
   const parent=e.parent?outlineMap.get(e.parent):null;
   if(e.parent&&!parent)continue;
   if(e.kind==="method"&&t&&ts[t.pos+1]?.text===":")/* field kind corrected by source projection */;
   const item=add(t,e.kind,parent,e.signature,e.kind==="subscript"?undefined:spelling);
   if(item)outlineMap.set(e.id,item);
  }
  // Inline product components and fields omitted by the line-based outline.
  for(const e of entries.filter(e=>types.has(e.kind))){
   const start=afterGeneric(ts,e.token.pos+1);
   if(["class","data"].includes(e.kind)&&ts[start]?.text==="("){
    const end=match(ts,start,"(",")");if(end>=0)for(const group of parts(ts.slice(start+1,end))){
     const colon=group.findIndex(t=>t.text===":");if(colon>0&&name(group[colon-1]))add(group[colon-1],"component",e);
    }
   }
   let i=start;
   if(ts[i]?.text==="("){const j=match(ts,i,"(",")");if(j>=0)i=j+1;}
   const boundary=m.outline.find(x=>!x.parent&&x.line>e.line)?.line??Infinity;
   for(;i<ts.length&&ts[i].line<boundary&&ts[i].line<=e.line+12;i++){
    if(ts[i].text==="{"||ts[i].text==="=")break;
    if(ts[i].line>e.line&&["class","data","trait","type","export","fn","import","from","impl"].includes(ts[i].text))break;
   }
   if(ts[i]?.text==="{"&&ts[i].line<boundary&&ts[i].line<=e.line+12){const end=match(ts,i,"{","}");if(end>=0){e.bodyStart=i;e.bodyEnd=end;}}
  }
  // Members found by contextual highlighting (including component declarations).
  for(const t of ts){
   const k={"method-decl":"method","property-decl":"property","field-decl":"field","variant-decl":"variant","associated-decl":"associated-type"}[t.role];
   if(!k||decl.has(key(t)))continue;
   const owner=[...entries.filter(e=>types.has(e.kind)),...implRegions].find(e=>e.bodyStart<t.pos&&e.bodyEnd>t.pos);
   if(owner)add(t,ts[t.pos-1]?.text==="."&&ts[t.pos-2]?.text==="Self"?"associated":k,owner);
  }
  // A parenthesized data header is a product. A body containing indexed
  // variant declarations is a sum. Keep the authored nominal kind unchanged.
  for(const e of entries.filter(e=>e.kind==="data")){
   let start=afterGeneric(ts,e.token.pos+1);
   if(["private","internal","public","module","package"].includes(ts[start]?.text))start++;
   const bareCases=e.bodyStart!==undefined&&e.bodyEnd!==undefined&&ts.slice(e.bodyStart+1,e.bodyEnd).length>0&&ts.slice(e.bodyStart+1,e.bodyEnd).every(t=>/^[A-Z]\w*$/.test(t.text)||t.text===",");
   const form=ts[start]?.text==="("? "product":entries.some(v=>v.parent===e&&v.kind==="variant")||bareCases?"sum":undefined;
   if(form){e.dataForm=form;const target=targets.get(e.id);if(target)target.dataForm=form;}
  }
  // Record the semantic kind of a member's nominal owner so presentation can
  // preserve class/data/trait identity instead of falling back to generic type color.
  for(const e of entries){
   if(!e.parent)continue;
   const nominal=regionOwner(data,e.parent);
   if(nominal&&types.has(nominal.kind)){
    e.ownerKind=nominal.kind;e.ownerDataForm=nominal.dataForm;
    const target=targets.get(e.id);if(target){target.ownerKind=nominal.kind;target.ownerDataForm=nominal.dataForm;}
   }
  }
  // Track class/property and method regions for explicit receiver types and local scopes.
  for(const e of entries){
   const next=ts[e.token.pos+1];
   if(["field","component"].includes(e.kind)&&next?.text===":")e.typeToken=ts[e.token.pos+2];
   if(["method","property","associated","fn","initializer"].includes(e.kind)){
    let j=afterGeneric(ts,e.token.pos+1);
    if(ts[j]?.text==="("){const end=match(ts,j,"(",")");if(end>=0){e.params=parts(ts.slice(j+1,end));j=end+1;}}
    if(ts[j]?.text==="->")e.typeToken=ts[j+1];
    const siblings=entries.filter(x=>x.parent===e.parent&&x.token.pos>e.token.pos).sort((a,b)=>a.token.pos-b.token.pos);
    e.regionEnd=Math.min(siblings[0]?.token.pos??ts.length,e.parent?.bodyEnd??ts.length);
   }
  }
  return data;
 }
 function moduleNamed(path){const ms=byName.get(path)||[];return ms.length===1?ms[0]:null;}
 function modulePath(m,d){return moduleNamed(absolutePath(m,d.path));}
 function exported(m,spelling,seen=new Set()){
  const k=m.id+"|"+spelling;if(seen.has(k))return [];
  const next=new Set(seen);next.add(k);
  const d=parse(m),result=[];
  const own=d.roots.get(spelling)||[];
  // Inline exported declarations, or explicit local export of a declaration.
  result.push(...own.filter(e=>/^export\b/.test(e.signature)));
  for(const r of d.directives.filter(r=>r.head==="export")){
   for(const n of r.names.filter(n=>(n.alias||n.token).text===spelling)){
    const source=r.path.length?modulePath(m,r):m;
    if(!source)continue;
    let es=source===m?(d.roots.get(n.token.text)||bindings(d).get(n.token.text)||[]):exported(source,n.token.text,next);
    if(n.shape)es=es.filter(e=>compatible(e.shape,n.shape));
    result.push(...es);
   }
  }
  return unique(result);
 }
 function bindings(d){
  if(d.bindings)return d.bindings;
  const result=new Map();d.bindings=result;
  const add=(name,es)=>result.set(name,unique([...(result.get(name)||[]),...es]));
  for(const r of d.directives.filter(r=>r.head==="import")){
   const m=modulePath(d.m,r);if(!m)continue;
   if(r.names.length){for(const n of r.names){let es=exported(m,n.token.text);if(n.shape)es=es.filter(e=>compatible(e.shape,n.shape));add((n.alias||n.token).text,es);}}
   else add(r.alias?.text||m.name.split(".").at(-1),[moduleTarget(m)]);
  }
  return result;
 }
 function lookup(d,spelling){
  const own=d.roots.get(spelling);if(own?.length)return own;
  const imports=bindings(d);if(imports.has(spelling))return imports.get(spelling);
  // Only the explicitly exported Universe prelude, not global name search.
  const u=moduleNamed("universe");return u?exported(u,spelling):[];
 }
 // Boolean literal syntax names the canonical singleton variants, not a
 // same-spelled binding or the enclosing Bool type.
 function booleanLiteral(spelling){
  const m=moduleNamed("universe.bool");if(!m)return [];
  const d=parse(m),owners=(d.roots.get("Bool")||[]).filter(e=>e.kind==="data");
  if(owners.length!==1)return [];
  return (d.owners.get(owners[0].id)?.get(spelling==="true"?"True":"False")||[]).filter(e=>e.kind==="variant"&&e.selectorKind==="getter");
 }
 function regionOwner(d,region){
  if(!region||types.has(region.kind))return region;
  // Resolve lexical impl owner only via the current module or its explicit bindings.
  const es=lookup(d,region.name).filter(e=>types.has(e.kind));
  return es.length===1?es[0]:null;
 }
 function canonicalClass(spelling){
  const homes={Any:"universe.any",Object:"universe.object",Value:"universe.value",Data:"universe.data",SumData:"universe.data",Class:"universe.class",Behavior:"universe.behavior",Error:"universe.diagnostic.error"};
  const home=moduleNamed(homes[spelling]);
  const local=home?(parse(home).roots.get(spelling)||[]).filter(e=>classLike.has(e.kind)):[];
  if(local.length===1)return local[0];
  const u=moduleNamed("universe");if(!u)return null;
  const es=exported(u,spelling).filter(e=>classLike.has(e.kind));
  return es.length===1?es[0]:null;
 }
 function superclassPath(d,e){
  if(!e||!classLike.has(e.kind))return null;
  const next=d.entries.filter(x=>!x.parent&&x.token.pos>e.token.pos).sort((a,b)=>a.token.pos-b.token.pos)[0]?.token.pos??d.ts.length;
  const stop=Math.min(e.bodyStart??next,next);let depth=0,seen=false,path=[];
  for(let i=e.token.pos+1;i<stop;i++){
   const t=d.ts[i],v=t.text;
   if(depth===0&&["where","deriving","{"].includes(v))break;
   if(!seen&&depth===0&&v==="is"){seen=true;continue;}
   if(seen&&depth===0){
    if(name(t)){path.push(t.text);continue;}
    if(v==="."&&path.length){path.push(v);continue;}
    if(path.length)break;
   }
   if(["<","(","["].includes(v))depth++;
   else if([">",")","]"].includes(v))depth=Math.max(0,depth-1);
  }
  return path.length?path.join(""):null;
 }
 function resolveSuperclassPath(d,path){
  const parts=path.split(".").filter(Boolean);if(!parts.length)return null;
  if(parts.length===1){const es=lookup(d,parts[0]).filter(e=>classLike.has(e.kind));return es.length===1?es[0]:canonicalClass(parts[0]);}
  let bases=bindings(d).get(parts[0])||[];
  let module=bases.map(e=>e.kind==="namespace"?byId.get(e.moduleId):null).find(Boolean)||moduleNamed(parts[0]);
  if(!module)return null;
  for(let i=1;i<parts.length-1;i++){module=moduleNamed(module.name+"."+parts[i]);if(!module)return null;}
  const es=exported(module,parts.at(-1)).filter(e=>classLike.has(e.kind));
  return es.length===1?es[0]:null;
 }
 function directSuperclass(e){
  const any=canonicalClass("Any");if(any?.id===e.id)return null;
  const d=parse(byId.get(e.moduleId)),path=superclassPath(d,e);
  if(path)return {entry:resolveSuperclassPath(d,path),label:path};
  const fallback=e.kind==="data"?(e.dataForm==="sum"?"SumData":"Data"):"Object";
  const parent=canonicalClass(fallback);return parent?{entry:parent,label:fallback}:{entry:null,label:fallback};
 }
 const hierarchyStep=(e,role,label=e.name)=>({label,id:e.id,moduleId:e.moduleId,line:e.line,kind:e.kind,dataForm:e.dataForm,role});
 function hierarchyForEntry(owner){
  if(!owner||!classLike.has(owner.kind))return undefined;
  if(hierarchyCache.has(owner.id))return hierarchyCache.get(owner.id);
  const instance=[],seen=new Set();let current=owner,complete=false;
  for(let i=0;i<24&&current&&!seen.has(current.id);i++){
   seen.add(current.id);instance.push(hierarchyStep(current,"instance"));
   const parent=directSuperclass(current);
   if(!parent){complete=canonicalClass("Any")?.id===current.id;break;}
   if(!parent.entry){instance.push({label:parent.label,kind:"class",role:"instance"});break;}
   current=parent.entry;
  }
  const metaclass=instance.map(step=>({...step,label:step.label+".class",kind:"metaclass",role:"metaclass"}));
  if(complete){
   for(const name of ["Class","Behavior","Object","Any"]){
    const e=canonicalClass(name);if(e)metaclass.push(hierarchyStep(e,"tower"));
   }
  }
  const hierarchy={instance,metaclass,parallel:instance.length,complete};hierarchyCache.set(owner.id,hierarchy);return hierarchy;
 }
 function hierarchyOwner(target){
  const e=entriesById.get(target?.id);if(!e)return null;
  if(classLike.has(e.kind))return e;
  if(!e.parent)return null;
  const d=parse(byId.get(e.moduleId)),owner=regionOwner(d,e.parent);
  return owner&&classLike.has(owner.kind)?owner:null;
 }
 function selectorBase(e){
  const s=e?.selector||"";if(!s)return "";if(s.startsWith("["))return "[]";
  const at=s.indexOf("(");return (at>=0?s.slice(0,at):s).replace(/=$/,"");
 }
 const selectorSide=e=>e?.kind==="associated"?"class":"instance";
 function resolveTraitPath(d,path){
  const ps=(path||"").split(".").filter(Boolean);if(!ps.length)return null;
  if(ps.length===1){const es=lookup(d,ps[0]).filter(e=>e.kind==="trait");return es.length===1?es[0]:null;}
  const bases=bindings(d).get(ps[0])||[];let m=bases.map(e=>e.kind==="namespace"?byId.get(e.moduleId):null).find(Boolean)||moduleNamed(ps[0]);
  if(!m)return null;for(let i=1;i<ps.length-1;i++){m=moduleNamed(m.name+"."+ps[i]);if(!m)return null;}
  const es=exported(m,ps.at(-1)).filter(e=>e.kind==="trait");return es.length===1?es[0]:null;
 }
 function ensureRelationsIndexed(){
  if(relationsIndexed)return;relationsIndexed=true;
  for(const m of catalog.modules)parse(m);
  for(const d of cache.values()){
   for(const e of d.entries){
    if(!e.parent||!e.selector||!["method","property","subscript","associated"].includes(e.kind))continue;
    const owner=regionOwner(d,e.parent);if(!owner||!types.has(owner.kind))continue;
    if(!membersByOwner.has(owner.id))membersByOwner.set(owner.id,[]);membersByOwner.get(owner.id).push(e);
   }
   for(const region of d.implRegions){
    if(region.kind!=="conformance"||!region.traitName)continue;
    const owner=regionOwner(d,region),trait=resolveTraitPath(d,region.traitName);
    if(!owner||!classLike.has(owner.kind)||!trait)continue;
    const c={id:region.id,moduleId:region.moduleId,moduleName:region.moduleName,line:region.line,signature:region.signature,trait:{label:region.traitDisplay||trait.name,id:trait.id,moduleId:trait.moduleId,line:trait.line,kind:trait.kind,role:"trait"}};
    if(!conformancesByOwner.has(owner.id))conformancesByOwner.set(owner.id,[]);conformancesByOwner.get(owner.id).push(c);
   }
  }
  for(const [id,xs] of membersByOwner)membersByOwner.set(id,unique(xs));
  for(const e of entriesById.values()){
   if(e.parent||!classLike.has(e.kind))continue;
   const parent=directSuperclass(e)?.entry;if(!parent)continue;
   if(!nominalChildren.has(parent.id))nominalChildren.set(parent.id,[]);
   nominalChildren.get(parent.id).push(e);
  }
  for(const [id,xs] of nominalChildren)nominalChildren.set(id,unique(xs));
 }
 const latticeKinds=new Set(["class","data","object","type"]),latticeEdgeKinds=new Set(["inherits","subtype","bottom"]);
 function sourceTypeForAtlasNode(node){
  if(!node?.label||/[|&()<> ]/.test(node.label)&&!/^[A-Za-z_]\w*$/.test(node.label))return null;
  const candidates=[...entriesById.values()].filter(e=>!e.parent&&latticeKinds.has(e.kind)&&e.name===node.label);
  if(candidates.length===1)return candidates[0];
  const universe=candidates.filter(e=>e.moduleName==="universe"||e.moduleName.startsWith("universe."));
  return universe.length===1?universe[0]:null;
 }
 function atlasNodeForEntry(e){
  if(!atlasNodes.length)return null;
  const candidates=atlasNodes.filter(n=>n.label===e.name);
  return candidates.find(n=>sourceTypeForAtlasNode(n)?.id===e.id)||null;
 }
 const sourceGraphId=e=>"source:"+e.id;
 function graphNodeForEntry(e,selected=false){return {id:sourceGraphId(e),label:e.name,kind:e.kind,dataForm:e.dataForm,moduleId:e.moduleId,line:e.line,selected};}
 function graphNodeForAtlas(n){
  const e=sourceTypeForAtlasNode(n);if(e)return graphNodeForEntry(e,false);
  return {id:"atlas:"+n.id,label:n.label,kind:n.kind,group:n.group,source:n.source};
 }
 function typeGraphFor(target){
  const e=entriesById.get(target?.id);if(!e||e.parent||!latticeKinds.has(e.kind))return undefined;
  ensureRelationsIndexed();if(typeGraphCache.has(e.id))return typeGraphCache.get(e.id);
  const selected=graphNodeForEntry(e,true),upper=[],lower=[],edges=[],seenUpper=new Set(),seenLower=new Set(),seenEdges=new Set();
  const add=(node,side,edge)=>{
   if(node.id===selected.id)return;
   const seen=side==="upper"?seenUpper:seenLower,list=side==="upper"?upper:lower;
   if(!seen.has(node.id)){seen.add(node.id);list.push(node)}
   const k=edge.from+"|"+edge.to+"|"+edge.kind;if(!seenEdges.has(k)){seenEdges.add(k);edges.push(edge)}
  };
  if(classLike.has(e.kind)){
   const parent=directSuperclass(e)?.entry;if(parent)add(graphNodeForEntry(parent),"upper",{from:selected.id,to:sourceGraphId(parent),kind:"inherits"});
   for(const child of nominalChildren.get(e.id)||[])add(graphNodeForEntry(child),"lower",{from:sourceGraphId(child),to:selected.id,kind:"inherits"});
  }
  const atlasNode=atlasNodeForEntry(e);
  if(atlasNode)for(const edge of atlasEdges){
   if(!latticeEdgeKinds.has(edge.kind)||edge.from!==atlasNode.id&&edge.to!==atlasNode.id)continue;
   const otherId=edge.from===atlasNode.id?edge.to:edge.from,otherAtlas=atlasNodes.find(n=>n.id===otherId);if(!otherAtlas)continue;
   const other=graphNodeForAtlas(otherAtlas),from=edge.from===atlasNode.id?selected.id:other.id,to=edge.to===atlasNode.id?selected.id:other.id;
   add(other,edge.from===atlasNode.id?"upper":"lower",{from,to,kind:edge.kind,label:edge.label,source:edge.source});
  }
  const priority=n=>n.group==="Type lattice"?0:n.group==="Nominal tower"?1:2;
  upper.sort((a,b)=>priority(a)-priority(b)||a.label.localeCompare(b.label));lower.sort((a,b)=>priority(a)-priority(b)||a.label.localeCompare(b.label));
  const maxUpper=4,maxLower=6,shownUpper=upper.slice(0,maxUpper),shownLower=lower.slice(0,maxLower),kept=new Set([selected.id,...shownUpper.map(n=>n.id),...shownLower.map(n=>n.id)]);
  const graph={selected:selected.id,upper:shownUpper,lower:shownLower,nodes:[...shownUpper,selected,...shownLower],edges:edges.filter(x=>kept.has(x.from)&&kept.has(x.to)),hiddenUpper:Math.max(0,upper.length-maxUpper),hiddenLower:Math.max(0,lower.length-maxLower)};
  if(!graph.upper.length&&!graph.lower.length){typeGraphCache.set(e.id,undefined);return undefined}
  typeGraphCache.set(e.id,graph);return graph;
 }
 function selectorFamilyFor(target){
  const e=entriesById.get(target?.id);if(!e?.selector||!["method","property","subscript","associated"].includes(e.kind)||!e.parent)return undefined;
  ensureRelationsIndexed();const d=parse(byId.get(e.moduleId)),owner=regionOwner(d,e.parent);if(!owner)return undefined;
  const base=selectorBase(e),side=selectorSide(e),key=owner.id+"|"+side+"|"+base;if(familyCache.has(key))return familyCache.get(key);
  const routes=(membersByOwner.get(owner.id)||[]).filter(x=>selectorSide(x)===side&&selectorBase(x)===base).sort((a,b)=>a.moduleName.localeCompare(b.moduleName)||a.line-b.line).map(x=>({id:x.id,moduleId:x.moduleId,moduleName:x.moduleName,name:x.name,kind:x.kind,line:x.line,column:x.column,selector:x.selector,typedSelector:x.typedSelector,qualifiedSelector:x.qualifiedSelector,selectorKind:x.selectorKind,signature:x.selectorSignature||x.signature,owner:owner.name}));
  const family={base,side,routes};familyCache.set(key,family);return family;
 }
 function withHierarchy(target){
  if(!target)return target;
  const owner=hierarchyOwner(target);if(owner)target.hierarchy=hierarchyForEntry(owner);
  const family=selectorFamilyFor(target);if(family&&family.routes.length>1)target.selectorFamily=family;
  const e=entriesById.get(target.id);if(e&&classLike.has(e.kind)){ensureRelationsIndexed();const cs=conformancesByOwner.get(e.id)||[];if(cs.length)target.conformances=cs;}
  const typeGraph=typeGraphFor(target);if(typeGraph)target.typeGraph=typeGraph;
  return target;
 }
 // Attributes retain their nominal kind; the explicit Universe Attribute
 // conformance is an independent visual role. Resolve the trait through scope.
 let attributesIndexed=false;
 function indexAttributes(){
  if(attributesIndexed)return;
  attributesIndexed=true;
  const canonical=moduleNamed("universe.attribute");
  if(!canonical)return;
  const trait=parse(canonical).roots.get("Attribute")?.find(e=>e.kind==="trait");
  if(!trait)return;
  for(const m of catalog.modules){
   if(!m.outline.some(e=>e.kind==="conformance"||e.kind==="extension"))continue;
   const d=parse(m);
   for(const region of d.implRegions){
    if(!region.traitToken)continue;
    const evidence=lookup(d,region.traitToken.text);
    if(evidence.length!==1||evidence[0].id!==trait.id)continue;
    const owner=regionOwner(d,region);
    if(!owner||!["class","data","object"].includes(owner.kind))continue;
    owner.isAttribute=true;const target=targets.get(owner.id);if(target)target.isAttribute=true;
   }
  }
 }
 function ownerAt(d,t){
  const nominal=d.entries.find(e=>types.has(e.kind)&&e.bodyStart<t.pos&&e.bodyEnd>=t.pos);
  return nominal||regionOwner(d,d.implRegions.find(e=>e.bodyStart<t.pos&&e.bodyEnd>=t.pos));
 }
 function memberCandidates(owner,spelling,side,shape,context){
  if(!owner||!types.has(owner.kind))return [];
  const d=parse(byId.get(owner.moduleId));
  const found=[...(d.owners.get(owner.id)?.get(spelling)||[])];
  for(const scope of new Set([d,context].filter(Boolean))){
   for(const region of scope.implRegions)if(regionOwner(scope,region)?.id===owner.id)found.push(...(scope.owners.get(region.id)?.get(spelling)||[]));
  }
  let es=unique(found).filter(e=>side==="class"?["associated","variant","associated-type","initializer"].includes(e.kind):!["associated","variant","associated-type","initializer"].includes(e.kind));
  if(shape)es=es.filter(e=>compatible(e.shape,shape));
  else es=es.filter(e=>!e.shape&&e.selectorKind!=="setter"||e.kind==="associated-type");
  return es;
 }
 function typeOf(e){
  if(!e?.typeToken||!name(e.typeToken))return null;
  const d=parse(byId.get(e.moduleId));if(e.typeToken.text==="Self")return regionOwner(d,e.parent)||null;
  const es=lookup(d,e.typeToken.text).filter(e=>types.has(e.kind));
  return es.length===1?es[0]:null;
 }
 function localBindings(d){
  if(d.locals)return d.locals;
  const locals=[];d.locals=locals;
  const scope=(t)=>{for(let i=t.pos-1;i>=0;i--)if(d.ts[i].text==="{"){const end=match(d.ts,i,"{","}");if(end>=t.pos)return end;}return d.ts.length;};
  const push=(t,kind,start,end,typeToken)=>{if(!name(t)||d.decl.has(key(t)))return;
   const id=d.m.id+"#L"+t.line+"C"+(t.col+1);
   const target={id,moduleId:d.m.id,moduleName:d.m.name,name:t.text,kind,line:t.line,column:t.col+1,signature:d.m.body.split("\n")[t.line-1]?.trim()||t.text};
   targets.set(id,target);locals.push({...target,token:t,start,end,typeToken});};
  for(const e of d.entries.filter(e=>e.params))for(const g of e.params){
   const c=g.findIndex(t=>t.text===":");if(c>0)push(g[c-1],"parameter",e.token.pos,e.regionEnd,g[c+1]);
  }
  for(let i=0;i<d.ts.length;i++){
   const t=d.ts[i];if(t.text!=="let"&&t.text!=="var")continue;
   let j=i+1;if(d.ts[j]?.text==="mut")j++;
   const n=d.ts[j],after=d.ts[j+1];if(!name(n))continue;
   let typeToken=after?.text===":"?d.ts[j+2]:null;
   if(after?.text==="="&&name(d.ts[j+2])&&d.ts[afterGeneric(d.ts,j+3)]?.text==="(")typeToken=d.ts[j+2];
   push(n,"local",n.pos,scope(n),typeToken);
  }
  for(const t of d.ts.filter(t=>t.role==="generic-parameter"||t.role==="lambda-parameter")){
   const enclosing=d.entries.filter(e=>e.token.pos<t.pos&&(e.bodyEnd??e.regionEnd??e.token.pos+20)>=t.pos).sort((a,b)=>b.token.pos-a.token.pos)[0];
   if(enclosing)push(t,"type parameter",t.pos,enclosing.bodyEnd??enclosing.regionEnd??t.pos+20,null);
  }
  return locals;
 }
 function localAt(d,t){return localBindings(d).filter(e=>e.name===t.text&&e.start<=t.pos&&t.pos<=e.end).sort((a,b)=>b.start-a.start)[0];}
 function resolve(d){
  const links={},directiveTokens=new Set(),resolved=new Map();
  const put=(t,es)=>{if(!t||!es?.length)return;const a=unique(es);links[key(t)]=a.map(e=>e.id);resolved.set(t.pos,a);};
  for(const r of d.directives){
   r.tokens.forEach(t=>directiveTokens.add(t.pos));
   const m=modulePath(d.m,r),full=absolutePath(d.m,r.path),segments=r.path.filter(name);
   const parts=full.split(".");
   // Each namespace segment goes to its actual module index when present.
   for(let j=0;j<segments.length;j++){const prefix=parts.slice(0,parts.length-segments.length+j+1).join("."),pm=moduleNamed(prefix);if(pm)put(segments[j],[moduleTarget(pm)]);}
   if(m&&r.alias)put(r.alias,[moduleTarget(m)]);
   for(const n of r.names){
    const source=r.path.length?m:d.m;
    if(!source)continue;
    let es=source===d.m?(d.roots.get(n.token.text)||bindings(d).get(n.token.text)||[]):exported(source,n.token.text);
    if(n.shape)es=es.filter(e=>compatible(e.shape,n.shape));
    put(n.token,es);put(n.alias,es);
   }
  }
  const locals=localBindings(d);
  const localDecl=new Map(locals.map(e=>[key(e.token),e]));
  for(let i=0;i<d.ts.length;i++){
   const t=d.ts[i],prev=d.ts[i-1],recv=d.ts[i-2],next=d.ts[i+1];
   if(directiveTokens.has(i))continue;
   const own=d.decl.get(key(t))||localDecl.get(key(t));if(own){put(t,[own]);continue;}
   if(t.role==="attribute"){
    const es=lookup(d,t.text.slice(1)).filter(e=>e.isAttribute);
    put(t,es);continue;
   }
   if(!name(t)||ignored.has(t.role)||["modifier","keyword","declaration-keyword","control-keyword","relation-keyword","constraint","label"].includes(t.role))continue;
   if(t.role==="literal"&&["true","false"].includes(t.text)){put(t,booleanLiteral(t.text));continue;}
   const owner=ownerAt(d,t);
   if(t.text==="Self"||t.text==="self"){if(owner)put(t,[owner]);continue;}
   if([".","::"].includes(prev?.text)){
    let bases=resolved.get(i-2)||[];
    if(!bases.length&&recv?.text==="Self"&&owner)bases=[owner];
    if(!bases.length)continue;
    const results=[];
    for(const base of bases){
     if(base.kind==="namespace"){
      const m=moduleNamed(base.moduleName+"."+t.text);if(m)results.push(moduleTarget(m));
      const mod=byId.get(base.moduleId);if(mod)results.push(...exported(mod,t.text));
     }else{
      const isType=types.has(base.kind),o=isType?base:typeOf(base);
      if(!o)continue;
      const side=recv?.text==="self"||!isType?"instance":"class";
      results.push(...memberCandidates(o,t.text,side,callShape(d.ts,i),d));
     }
    }
    put(t,results);continue;
   }
   const local=localAt(d,t);
   if(local){put(t,[local]);continue;}
   if(t.role==="generic-reference"||t.role==="associated-type")continue;
   let es=lookup(d,t.text);
   const shape=callShape(d.ts,i);
   if(shape)es=es.filter(e=>types.has(e.kind)||compatible(e.shape,shape));
   if(!es.length&&owner)es=memberCandidates(owner,t.text,"instance",shape,d);
   put(t,es);
  }
  const used=new Set(Object.values(links).flat());
  return {links,targets:Object.fromEntries([...used].map(id=>[id,withHierarchy(targets.get(id))]).filter(([,v])=>!!v))};
 }
 function outlineTarget(d,e){
  const t=declarationToken(d.lines[e.line-1]||[],e);
  const existing=t&&d.decl.get(key(t));
  if(existing)return withHierarchy(targets.get(existing.id));
  const parent=d.m.outline.find(p=>p.id===e.parent);
  let owner=parent?.name;
  if(parent&&["conformance","extension"].includes(parent.kind)){
   const header=parent.signature;
   const m=header.match(/\bfor\s+([A-Za-z_]\w*)/)||header.match(/^(?:impl|extend|extension)\s*(?:<[^>]*>\s*)?([A-Za-z_]\w*)/);
   owner=m?.[1]||undefined;
  }
  return {id:d.m.id+"#outline-"+e.line+"-"+e.name,moduleId:d.m.id,moduleName:d.m.name,name:shortName(e),kind:e.kind,line:e.line,signature:e.signature,owner,...(t?selectorMetadata(d.ts,t.pos,e.kind,owner,d.m.name,d.sourceLines,shortName(e)):{})};
 }
 function outlineFor(id){
  indexAttributes();
  const m=byId.get(id);if(!m)return [];
  const d=parse(m);
  return m.outline.flatMap(e=>{
   if(directiveKinds.has(e.kind))return [e];
   const t=outlineTarget(d,e);
   if(["method","fn","associated","property","subscript","initializer"].includes(t.kind)&&!t.selector)return [];
   return [{...e,column:t.column,isAttribute:t.isAttribute,dataForm:t.dataForm,hierarchy:t.hierarchy,selectorFamily:t.selectorFamily,conformances:t.conformances,typeGraph:t.typeGraph,kind:t.selectorKind==="getter"&&e.kind==="method"?"property":t.kind,selector:t.selector,typedSelector:t.typedSelector,qualifiedSelector:t.qualifiedSelector,selectorKind:t.selectorKind,selectorSignature:t.selectorSignature}];
  });
 }
 let searchSymbols=null,searchFiles=null;
 function searchCatalogue(mode){
  indexAttributes();
  if(mode==="files"){
   if(!searchFiles)searchFiles=catalog.modules.map(m=>{
    const d=parse(m),doc=documentationBlocks(d.rows).find(b=>b.marker==="//!");
    return {...moduleTarget(m),name:m.index?m.name.split(".").at(-1)+"/.telos":m.path.at(-1),kind:"file",doc:doc?{prose:doc.prose,tags:doc.tags}:undefined,lineCount:m.lineCount,preview:m.body.split("\n").slice(0,34).join("\n"),outline:outlineFor(m.id).filter(e=>!e.parent&&!directiveKinds.has(e.kind)).slice(0,12)};
   });
   return searchFiles;
  }
  if(!searchSymbols)searchSymbols=catalog.modules.flatMap(m=>{
   const d=parse(m),result=d.entries.map(e=>withHierarchy(targets.get(e.id))),seen=new Set(result.map(e=>e.id));
   // Outline-only declarations (extensions, conformances, subscripts) retain line anchors.
   for(const e of m.outline){
    if(directiveKinds.has(e.kind))continue;
    const target=outlineTarget(d,e);if(["method","fn","associated","property","subscript","initializer"].includes(target.kind)&&!target.selector)continue;if(!seen.has(target.id)){seen.add(target.id);result.push(target);}
   }
   return result;
  });
  return searchSymbols;
 }
 return {navigationFor(id){indexAttributes();const m=byId.get(id);return m?resolve(parse(m)):{links:{},targets:{}}},searchCatalogue,outlineFor};
}
