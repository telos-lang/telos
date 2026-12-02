// Source-inventory projection, not compiler semantic extraction.
// A model is bounded, and every displayed item retains its exact declaration line.
import {createHash} from "node:crypto";
const excluded=new Set(["import","export","expose"]);
const tones={class:"class",data:"data",trait:"trait",protocol:"protocol",type:"shape",object:"object",fn:"callable",measure:"data",let:"static",var:"object",conformance:"evidence",extension:"evidence"};
const groups={
 "associated-type":["Associated types","shape"],component:["Product coordinates","shape"],variant:["Variants","data"],field:["Fields","shape"],initializer:["Initializers","method"],associated:["Associated behavior","method"],property:["Properties","method"],subscript:["Subscripts","method"],method:["Methods","method"]
};
const safe=s=>typeof s==="string"&&s.trim()&&s.length<=900&&!/[\x00-\x1f]/.test(s);
const selectorKinds=new Set(["method","property","subscript","associated","initializer"]);
function category(entry){
 // The lexical outline can mistake a continuation of a where-clause for a field.
 // Preserve it as written, without asserting it is a structural member.
 if(entry.kind==="field"&&/^\w+\s*(?:<:|\|=|==)/.test(entry.signature))return ["Written constraints","evidence"];
 return groups[entry.kind]??["Other source entries","neutral"];
}
function signatureSpan(rows,entry){
 const first=(rows[entry.line-1]?.trim()||entry.signature).replace(/\s*\{\s*$/,"");
 const parts=[first];
 let i=entry.line,where=false,endLine=entry.line;
 while(i<rows.length){
  const text=rows[i]?.trim()||"";
  if(!text||text==="{"||text.startsWith("///")||text.startsWith("//!"))break;
  if(text.startsWith("where ")){where=true;parts.push(text);endLine=i+1;i++;continue;}
  if(where){parts.push(text);endLine=i+1;i++;continue;}
  break;
 }
 // A declaration card is compact prose, not a source listing. Preserve every
 // authored type/bound token while folding continuation indentation to spaces.
 return {text:parts.join(" "),endLine};
}
const fullSignature=(rows,entry)=>signatureSpan(rows,entry).text;
function selectorFamilyKey(entry){
 const f=entry.selectorFamily;if(!f)return null;
 const distinct=new Set((f.routes||[]).map(r=>r.selector));
 return distinct.size>1?f.side+"|"+f.base:null;
}
function selectorFamilyLabel(items){
 const f=items[0].e.selectorFamily,base=f?.base||items[0].e.name;
 const kinds=new Set(items.map(({e})=>e.selectorKind));
 if(base==="[]")return "[] · subscript family";
 if(kinds.has("setter")||kinds.has("subscript setter"))return base+" · getter / setter family";
 return base+" · overload family";
}
export function projectSourceDiagrams(module){
 const rows=module.body.split(/\r?\n/);
 const roots=module.outline.filter(e=>!e.parent&&!excluded.has(e.kind));
 const diagrams=[],skipped=[];
 for(const root of roots){
  const entries=module.outline.filter(e=>e.parent===root.id);
  const eligible=e=>Number.isInteger(e.line)&&safe(rows[e.line-1]?.trim())&&safe(e.signature);
  if(!eligible(root)){skipped.push({entry:root.id,reason:"Unsupported declaration line"});continue;}
  const candidates=entries.filter(eligible);
  const absorbedConstraintLines=new Set();
  for(const e of [root,...candidates.filter(e=>selectorKinds.has(e.kind))]){
   const span=signatureSpan(rows,e);for(let line=e.line+1;line<=span.endLine;line++)absorbedConstraintLines.add(line);
  }
  const selected=candidates.filter(e=>!(category(e)[0]==="Written constraints"&&absorbedConstraintLines.has(e.line)));
  for(const e of entries.filter(e=>!eligible(e)))skipped.push({entry:e.id,reason:"Unsupported member line"});
  const sections=[];
  const families=new Map(),singleSelectors=[],structural=new Map();
  for(const e of selected){
   const tone=category(e)[1];
   if(selectorKinds.has(e.kind)){
    const key=selectorFamilyKey(e);
    if(key){if(!families.has(key))families.set(key,[]);families.get(key).push({e,tone});}
    else singleSelectors.push({e,tone});
   }else{
    const [group]=category(e);if(!structural.has(group))structural.set(group,[]);structural.get(group).push({e,tone});
   }
  }
  if(!selected.length)structural.set("Declaration line",[{e:root,tone:tones[root.kind]??"neutral"}]);
  const orderedFamilies=[...families.values()].sort((a,b)=>Math.min(...a.map(x=>x.e.line))-Math.min(...b.map(x=>x.e.line)));
  for(const items of orderedFamilies)sections.push({label:selectorFamilyLabel(items),items});
  if(singleSelectors.length)sections.push({label:"Other methods",items:singleSelectors});
  for(const [label,items] of structural)sections.push({label,items});
  // Keep semantic groups intact. Only split a single pathological group beyond
  // 64 members; then pack up to eight groups / 64 members per model part.
  const bounded=[];
  for(const section of sections){
   for(let i=0;i<section.items.length;i+=64)bounded.push({label:section.label+(section.items.length>64?" · "+(i/64+1):""),items:section.items.slice(i,i+64)});
  }
  const parts=[];let current=[],memberTotal=0;
  for(const section of bounded){
   if(current.length&&(current.length>=8||memberTotal+section.items.length>64)){parts.push(current);current=[];memberTotal=0;}
   current.push(section);memberTotal+=section.items.length;
  }
  if(current.length)parts.push(current);
  for(let i=0;i<parts.length;i++){
   const part=i+1,totalParts=parts.length;
   const identity=createHash("sha256").update(module.id+"\0"+root.id+"\0"+part).digest("hex").slice(0,20);
   const source_links=[{element:"declaration",path:module.id,line:root.line,text:rows[root.line-1].trim()}];
   let n=0;
   const chunk=parts[i].map(section=>({label:section.label,members:section.items.map(({e,tone})=>{
    const id="member-"+(++n);
    source_links.push({element:id,path:module.id,line:e.line,text:rows[e.line-1].trim()});
    const label=selectorKinds.has(e.kind)?fullSignature(rows,e):e.signature;
    const detail=selectorKinds.has(e.kind)&&safe(e.qualifiedSelector)?e.qualifiedSelector:undefined;
    return {id,label:safe(label)?label:e.signature,kind:tone,...(detail&&detail!==label?{detail}:{})};
   })}));
   const model={version:1,id:"source-declaration-"+identity,kind:"declaration-map",title:root.name+" · source declaration"+(totalParts>1?" ("+part+"/"+totalParts+")":""),description:"Automatically projected from the lexical source outline. Signatures and source lines are retained as written; membership, visibility, conformance and compiler identity are not resolved.",scope:"source-backed",sources:[module.id],source_links,body:{declarations:[{id:"declaration",label:fullSignature(rows,root),kind:tones[root.kind]??"neutral",sections:chunk}]}};
   diagrams.push({owner:root.id,ownerLine:root.line,name:root.name,kind:root.kind,part,totalParts,memberCount:selected.length,model});
  }
 }
 return {diagrams,skipped};
}
