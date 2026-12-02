// Syntactic roles, not a semantic resolver.
const modifiers=new Set("export native intrinsic primitive abstract base final const internal private public module static override mut async".split(" "));
const owners=new Set(["class","data","trait","protocol","object","measure","impl","extend","extension"]);
const declarations=new Set([...owners,"type","fn","init","let","var","import","expose"]);
const controls=new Set("if else match while for in return throw try catch break continue defer do".split(" "));
const wordOperators=new Set(["and","or","not"]);
const relations=new Set(["as","is","from"]);
const id=t=>!!t&&/^[A-Za-z_]\w*$/.test(t.text);
const operator=t=>!!t&&/^[+\-*/%<>=!~&|^]+$/.test(t.text);
const skip=t=>["space","comment","doc"].includes(t.role);
function matching(line,i,left,right){
 let depth=0;
 for(let j=i;j<line.length;j++){if(line[j].text===left)depth++;else if(line[j].text===right&&--depth===0)return j;}
 return -1;
}
export function classifyMemberRoles(tokens){
 const lines=[[]];for(const t of tokens){if(!skip(t))lines.at(-1).push(t);for(const _ of t.text.matchAll(/\n/g))lines.push([]);}
 let depth=0,paren=0,square=0,owner=null,pending=null,productDepth=null;
 const contexts=new Map(),fields=new Map();
 const rememberField=(t,o,role="field-decl")=>{if(!id(t)||!o)return;t.role=role;if(!fields.has(o))fields.set(o,new Set());fields.get(o).add(t.text)};
 const markField=(t,o)=>rememberField(t,o,"field-decl");
 const markBacking=(t,o)=>{if(t?.text==="_"){t.role="punctuation";return}rememberField(t,o,"field")};
 for(const line of lines){
  if(!line.length)continue;
  let h=0;while(modifiers.has(line[h]?.text))h++;
  const first=line[h],direct=owner&&depth===1&&paren===0&&square===0;
  if(depth===0&&paren===0&&square===0&&owners.has(first?.text)){
   pending={kind:first.text,name:line[h+1]?.text};
   if(["class","data"].includes(first.text)){
    let k=h+2;
    if(line[k]?.text==="<"){const j=matching(line,k,"<",">");if(j>=0)k=j+1;}
    while(modifiers.has(line[k]?.text))k++;
    if(line[k]?.text==="(")productDepth=1;
   }
  }else if(depth===0&&paren===0&&square===0&&!["where","is","{",")",",",">"].includes(first?.text)){pending=null;productDepth=null;}
  if(direct&&first){
   let i=h;if(["let","var","fn","init"].includes(first.text))i++;
   const receiver=line[i];
   if(["Self","self"].includes(receiver?.text)){
    let j=i+1;
    if(line[j]?.text==="<"){const end=matching(line,j,"<",">");if(end>=0)j=end+1;}
    if(line[j]?.text==="("||first.text==="init"&&line[j]?.text===".")receiver.role="constructor-head";
   }
   if(line[i]?.text==="Self"&&line[i+1]?.text===".")i+=2;
   const t=line[i];
   if(operator(t)){
    let j=i+1;
    while(operator(line[j])&&line[j].text!=="->")j++;
    if(["(","->","via"].includes(line[j]?.text))for(let k=i;k<j;k++)line[k].role="operator-method";
   }
   if(wordOperators.has(t?.text)&&["(","->","via"].includes(line[i+1]?.text))t.role="word-operator-method";
   if(t?.role!=="constructor-head"&&id(t)&&!declarations.has(t.text)&&!controls.has(t.text)&&!relations.has(t.text)&&!wordOperators.has(t.text)&&t.text!=="where"){
    let j=i+1;if(line[j]?.text==="<"){const end=matching(line,j,"<",">");if(end>=0)j=end+1;}
    const raw=t.text.startsWith("_")&&t.text!=="_";
    if(line[j]?.text==="(")t.role=owner.kind==="data"&&/^[A-Z]/.test(t.text)&&!line.some(x=>x.text==="->")?"variant-decl":"method-decl";
    else if(line[j]?.text==="="&&line[j+1]?.text==="(")t.role="property-decl";
    else if(line[j]?.text==="->"||line[j]?.text==="via"||line[j]?.text==="=")t.role="property-decl";
    else if(line[j]?.text===":"){if(raw)markField(t,owner);else t.role="property-decl";}
   }
   const via=line.findIndex((x,n)=>n>=i&&x.text==="via");
   if(via>=0){
    line[via].role="relation-keyword";
    let k=via+1;
    if(line[k]?.text==="mut"){line[k].role="modifier";k++;}
    markBacking(line[k],owner);
   }
  }
  for(let i=0;i<line.length;i++){
   const t=line[i],v=t.text;contexts.set(t,owner||pending);
   if(productDepth!==null&&pending&&paren===productDepth&&square===0&&id(t)&&line[i+1]?.text===":")markField(t,pending);
   if(v==="(")paren++;
   else if(v===")"){paren=Math.max(0,paren-1);if(productDepth!==null&&paren<productDepth)productDepth=null;}
   else if(v==="[")square++;
   else if(v==="]")square=Math.max(0,square-1);
   else if(v==="{"){if(depth===0&&paren===0&&square===0){owner=pending;pending=null;}depth++;}
   else if(v==="}"){depth=Math.max(0,depth-1);if(depth===0)owner=null;}
  }
 }
 const sig=tokens.filter(t=>!skip(t));
 for(let i=0;i<sig.length;i++){
  const t=sig[i],prev=sig[i-1],next=sig[i+1];
  if(["constructor-head","word-operator-method","method-decl","property-decl","field-decl","variant-decl","type-decl","function-decl","associated-decl","generic-parameter","generic-reference","lambda-parameter"].includes(t.role))continue;
  if(prev?.text==="."&&wordOperators.has(t.text)){t.role="word-operator-method";continue;}
  if(prev?.text==="."&&id(t)&&t.role!=="type"&&t.role!=="boundary"){
   let call=next?.text==="(";
   if(next?.text==="<"){const j=matching(sig,i+1,"<",">");call=j>=0&&sig[j+1]?.text==="(";}
   if(call)t.role="selector";
   else if(sig[i-2]?.text==="self"&&fields.get(contexts.get(t))?.has(t.text))t.role="field";
   else t.role="property-access";
   continue;
  }
  if(t.role==="keyword"){
   if(modifiers.has(t.text))t.role="modifier";
   else if(controls.has(t.text))t.role="control-keyword";
   else if(relations.has(t.text))t.role="relation-keyword";
   else if(declarations.has(t.text))t.role="declaration-keyword";
  }
 }
}
