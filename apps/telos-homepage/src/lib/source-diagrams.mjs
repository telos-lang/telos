// Source-inventory projection, not compiler semantic extraction.
// A model is bounded, and every displayed item retains its exact declaration line.
import {createHash} from "node:crypto";
const excluded=new Set(["import","export","expose"]);
const tones={class:"class",data:"data",trait:"trait",protocol:"protocol",type:"shape",object:"object",fn:"callable",measure:"data",let:"static",var:"object",conformance:"evidence",extension:"evidence"};
const groups={
 "associated-type":["Associated types","shape"],component:["Product coordinates","shape"],variant:["Variants","data"],field:["Fields","shape"],initializer:["Initializers","method"],associated:["Associated behavior","method"],property:["Properties","method"],subscript:["Subscripts","method"],method:["Methods","method"]
};
const safe=s=>typeof s==="string"&&s.trim()&&s.length<=900&&!/[\x00-\x1f]/.test(s);
function category(entry){
 // The lexical outline can mistake a continuation of a where-clause for a field.
 // Preserve it as written, without asserting it is a structural member.
 if(entry.kind==="field"&&/^\w+\s*(?:<:|\|=|==)/.test(entry.signature))return ["Written constraints","evidence"];
 return groups[entry.kind]??["Other source entries","neutral"];
}
export function projectSourceDiagrams(module){
 const rows=module.body.split(/\r?\n/);
 const roots=module.outline.filter(e=>!e.parent&&!excluded.has(e.kind));
 const diagrams=[],skipped=[];
 for(const root of roots){
  const entries=module.outline.filter(e=>e.parent===root.id);
  const eligible=e=>Number.isInteger(e.line)&&safe(rows[e.line-1]?.trim())&&safe(e.signature);
  if(!eligible(root)){skipped.push({entry:root.id,reason:"Unsupported declaration line"});continue;}
  const selected=entries.filter(eligible);
  for(const e of entries.filter(e=>!eligible(e)))skipped.push({entry:e.id,reason:"Unsupported member line"});
  const sections=[];
  const grouped=new Map();
  for(const e of selected){const [group,tone]=category(e);if(!grouped.has(group))grouped.set(group,[]);grouped.get(group).push({e,tone});}
  if(!selected.length)grouped.set("Declaration line",[{e:root,tone:tones[root.kind]??"neutral"}]);
  for(const [label,items] of grouped)for(let i=0;i<items.length;i+=16)sections.push({label:label+(items.length>16?" · "+(i/16+1):""),items:items.slice(i,i+16)});
  // Limit each part to four sections / 64 members, beneath the 80 source-span bound.
  for(let i=0;i<sections.length;i+=4){
   const part=i/4+1,totalParts=Math.ceil(sections.length/4);
   const identity=createHash("sha256").update(module.id+"\0"+root.id+"\0"+part).digest("hex").slice(0,20);
   const source_links=[{element:"declaration",path:module.id,line:root.line,text:rows[root.line-1].trim()}];
   let n=0;
   const chunk=sections.slice(i,i+4).map(section=>({label:section.label,members:section.items.map(({e,tone})=>{
    const id="member-"+(++n);
    source_links.push({element:id,path:module.id,line:e.line,text:rows[e.line-1].trim()});
    const label=safe(e.typedSelector)&&e.qualifiedSelector?e.qualifiedSelector: e.signature;
    const detail=e.selectorSignature&&safe(e.selectorSignature)&&e.selectorSignature!==label?e.selectorSignature:undefined;
    return {id,label:safe(label)?label:e.signature,kind:tone,...(detail?{detail}:{})};
   })}));
   const model={version:1,id:"source-declaration-"+identity,kind:"declaration-map",title:root.name+" · source declaration"+(totalParts>1?" ("+part+"/"+totalParts+")":""),description:"Automatically projected from the lexical source outline. Signatures and source lines are retained as written; membership, visibility, conformance and compiler identity are not resolved.",scope:"source-backed",sources:[module.id],source_links,body:{declarations:[{id:"declaration",label:root.signature,kind:tones[root.kind]??"neutral",sections:chunk}]}};
   diagrams.push({owner:root.id,ownerLine:root.line,name:root.name,kind:root.kind,part,totalParts,memberCount:selected.length,model});
  }
 }
 return {diagrams,skipped};
}
