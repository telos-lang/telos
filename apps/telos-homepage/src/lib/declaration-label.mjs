import {highlightTelos} from "./telos-highlight.mjs";
import {selectorLabel} from "./source-selectors.mjs";

// Compact declaration labels omit the keywords and bodies that normally give
// the lexer its declaration context. Restore that context from the source entry.
const roles={
 class:"type-decl",data:"type-decl",trait:"type-decl",protocol:"type-decl",
 type:"type-decl",object:"type-decl",measure:"type-decl",metaclass:"type-decl",
 fn:"function-decl",method:"method-decl",associated:"method-decl",
 initializer:"method-decl",property:"property-decl",variant:"variant-decl",
 "associated-type":"associated-decl","type parameter":"generic-parameter",
 const:"field-decl",field:"field-decl",component:"field-decl",let:"field-decl",var:"field-decl",
 parameter:"label",local:"identifier"
};
const fullTextKinds=new Set(["conformance","extension","import","export","expose"]);

export function declarationLabelTokens(entry){
 const label=selectorLabel(entry);
 const tokens=highlightTelos(label);
 if(fullTextKinds.has(entry.kind))return tokens;
 const role=entry.isAttribute?"attribute":entry.selectorKind==="setter"||entry.selectorKind==="getter"&&entry.kind!=="variant"?"property-decl":roles[entry.kind];
 const head=entry.kind==="initializer"&&entry.name==="Self"?"call":entry.name.replace(/^Self\./,"");
 const wordOperator=["and","or","not"].includes(head)&&["method","associated","property"].includes(entry.kind);
 const operator=/^[+\-*/%<>=!~&|^]+$/.test(head);
 // Full selector heads, including operators split by the lexer, must retain
 // the original spelling. Do not mistake a named setter for an operator.
 if(label.startsWith(head)&&head&&role){
  let offset=0;
  for(const token of tokens){
   if(offset<head.length)token.role=operator?"operator-method":wordOperator?"word-operator-method":entry.kind==="initializer"?"constructor-head":entry.kind==="const"&&head==="Dynamic"?"boundary":role;
   offset+=token.text.length;
  }
 }
 const significant=tokens.filter(t=>t.role!=="space");
 for(let i=0;i<significant.length;i++){
  const t=significant[i];
  if(t.text==="_")t.role="punctuation";
  else if(entry.selector&&/^[A-Za-z_]\w*$/.test(t.text)&&significant[i+1]?.text===":")t.role="label";
  if(t.text==="="&&entry.selectorKind==="setter")t.role="operator";
 }
 return tokens;
}
