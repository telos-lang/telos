// Lossless lexical tokens plus contextual Telos roles. Not a semantic resolver.
import {classifyMemberRoles} from "./telos-member-roles.mjs";
const keywords=new Set("class data trait protocol type object fn init impl extend extension measure export expose import from as is where and not or const native intrinsic primitive abstract base final internal private public module static override mut let var if else match while for in return throw try catch break continue defer do Self self super".split(" "));
const declaration=new Set(["class","data","trait","protocol","type","object","measure","fn"]);
const constants=new Set(["true","false","None","null"]);
const constraints=new Set(["|=","<:",":>","===","==","!="]);
const lex=/\/\/[^\n]*|\/\*[\s\S]*?(?:\*\/|$)|"""[\s\S]*?(?:"""|$)|"(?:\\.|[^"\\\n])*"?|'(?:\\.|[^'\\\n])*'?|@[A-Za-z_]\w*|#[A-Za-z_]\w*|(?:0[xX][0-9a-fA-F_]+|0[bB][01_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d[\d_]*)?)|[A-Za-z_]\w*|=>>|=>|->|::|\|=|<:|:>|===|==|!=|<=|>=|\*\*\*|\*\*|\.{3}|&&|\|\||~\/|\s+|[\s\S]/gy;
export function highlightTelos(source){
 const tokens=[];lex.lastIndex=0;
 for(const m of source.matchAll(lex)){
  const text=m[0];let role="plain";
  if(/^\s+$/.test(text))role="space";
  else if((text.startsWith("///")&&!text.startsWith("////"))||text.startsWith("//!"))role="doc";
  else if(text.startsWith("//")||text.startsWith("/*"))role="comment";
  else if(/^["']/.test(text))role="string";
  else if(text.startsWith("@")&&text.length>1)role="attribute";
  else if(text.startsWith("#")&&text.length>1)role="symbol";
  else if(/^\d/.test(text))role="number";
  else if(constants.has(text))role="literal";
  else if(text==="Dynamic")role="boundary";
  else if(keywords.has(text))role=text==="Self"||text==="self"||text==="super"?"receiver":"keyword";
  else if(/^[A-Za-z_]\w*$/.test(text))role=/^[A-Z]/.test(text)?"type":"identifier";
  else if(text==="=>>")role="type-lambda";
  else if(constraints.has(text))role="constraint";
  else if(/^[(){}\[\],.;:]$/.test(text))role="punctuation";
  else role="operator";
  tokens.push({text,role});
 }
 const sig=tokens.filter(t=>!["space","comment","doc"].includes(t.role));
 const bound=new Set();const assoc=new Set();let braces=0;
 const id=t=>t&&/^[A-Za-z_]\w*$/.test(t.text);
 for(let i=0;i<sig.length;i++){
  if(sig[i].text==="{")braces++;else if(sig[i].text==="}")braces=Math.max(0,braces-1);
  if(declaration.has(sig[i].text)&&id(sig[i+1])){
   sig[i+1].role=sig[i].text==="fn"?"function-decl":sig[i].text==="type"&&braces>0?"associated-decl":"type-decl";
   if(sig[i].text==="type"&&braces>0)assoc.add(sig[i+1].text);
  }
 }
 // Angle scopes are identified only at declaration heads or before =>>.
 for(let i=0;i<sig.length;i++){
  if(sig[i].text!=="<")continue;
  let depth=1,j=i+1;
  for(;j<sig.length&&j-i<180;j++){if(sig[j].text==="<")depth++;if(sig[j].text===">"&&!--depth)break;if(depth===1&&["{","}",";"].includes(sig[j].text))break}
  if(j>=sig.length||sig[j].text!==">"||depth!==0)continue;
  const before=sig[i-1],after=sig[j+1];
  const lambda=after?.text==="=>>";
  const head=before&&(["type-decl","function-decl"].includes(before.role)||before.text==="impl"||id(before)&&after?.text==="("&&sig.slice(i+1,j).some(t=>t.text===":"));
  if(!lambda&&!head){
   // Applications and qualified projections. Avoid treating ordinary lowercase comparisons as generic brackets.
   const applied=before&&["type","type-decl","generic-reference","associated-type","associated-decl"].includes(before.role);
   if(applied){sig[i].role=sig[j].role="generic-delimiter";}
   continue;
  }
  sig[i].role=sig[j].role=lambda?"type-lambda":"generic-delimiter";
  let nested=0,expect=true;
  for(let k=i+1;k<j;k++){
   const t=sig[k];
   if(expect&&["*","**","***","+","-"].includes(t.text)){t.role="generic-delimiter";continue}
   if(expect&&nested===0&&id(t)){t.role=lambda?"lambda-parameter":"generic-parameter";bound.add(t.text);expect=false}
   if(["<","(","["].includes(t.text))nested++;
   if([">",")","]"].includes(t.text))nested--;
   if(t.text==="->")t.role="kind-arrow";
   if(t.text===","&&nested===0)expect=true;
  }
 }
 for(let i=0;i<sig.length;i++){
  const t=sig[i],prev=sig[i-1],next=sig[i+1];
  if(t.text==="::"){t.role="projection-operator";continue}
  if(prev?.text==="::"&&id(t)){t.role=sig[i-2]?.text===">"||bound.has(sig[i-2]?.text)||assoc.has(t.text)||sig[i-2]?.text==="Self"?"associated-type":"qualified-member";continue}
  if(bound.has(t.text)&&["identifier","type"].includes(t.role)){t.role="generic-reference";continue}
  if(t.role==="identifier"&&next?.text===":"&&prev?.text!=="type"){t.role="label";continue}
  if(t.role==="identifier"&&next?.text==="("){t.role="selector";continue}
  if(t.role==="identifier"&&prev?.text==="."){t.role="member";continue}
 }
 // Numeric unit suffix is adjacent in the original token stream.
 for(let i=1;i<tokens.length;i++)if(tokens[i-1].role==="number"&&/^[A-Za-z_]\w*$/.test(tokens[i].text))tokens[i].role="unit";
 classifyMemberRoles(tokens);
 return tokens;
}
export function tokenLines(source,enabled=true){
 const tokens=enabled?highlightTelos(source):[{text:source,role:"plain"}];const rows=[[]];
 for(const t of tokens){const parts=t.text.split("\n");for(let i=0;i<parts.length;i++){if(i)rows.push([]);if(parts[i])rows.at(-1).push({text:parts[i],role:t.role})}}
 return rows;
}
