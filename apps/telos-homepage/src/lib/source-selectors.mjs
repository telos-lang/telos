// Source-authored selector presentation; types do not participate in selector identity.
const callableKinds=new Set(["method","fn","associated","variant","property","subscript","initializer"]);
const rest=new Set(["*","**","***"]);
const isName=t=>!!t&&/^[A-Za-z_]\w*$/.test(t.text);
const isOperator=t=>!!t&&/^[+\-*/%<>=!~&|^]+$/.test(t.text);
export function closing(ts,i,a,b){
 let depth=0;
 for(let j=i;j<ts.length;j++){if(ts[j].text===a)depth++;else if(ts[j].text===b&&--depth===0)return j;}
 return -1;
}
function groups(ts){
 let depth=0,start=0;const out=[];
 for(let i=0;i<ts.length;i++){
  const v=ts[i].text;
  if(["(","[","{","<"].includes(v))depth++;
  else if([")","]","}",">"].includes(v))depth--;
  else if(v===","&&depth===0){out.push(ts.slice(start,i));start=i+1;}
 }
 if(start<ts.length)out.push(ts.slice(start));
 return out.filter(x=>x.length);
}
function topLevel(ts,value){
 let depth=0;
 for(let i=0;i<ts.length;i++){
  const v=ts[i].text;
  if(v===value&&depth===0)return i;
  if(["(","[","{","<"].includes(v))depth++;
  else if([")","]","}",">"].includes(v))depth--;
 }
 return -1;
}
function authored(ts,lines){
 if(!ts.length)return "";
 const a=ts[0],b=ts.at(-1);
 if(a.line===b.line)return lines[a.line-1].slice(a.col,b.col+b.text.length).trim();
 return [lines[a.line-1].slice(a.col),...lines.slice(a.line,b.line-1),lines[b.line-1].slice(0,b.col+b.text.length)].join("\n").trim();
}
function parameter(g,lines){
 const c=topLevel(g,":"),head=c<0?g:g.slice(0,c),first=head[0]?.text;
 if(!first)return null;
 const eq=c<0?-1:topLevel(g.slice(c+1),"=");
 const type=c<0?"":authored(g.slice(c+1,eq<0?undefined:c+1+eq),lines).replace(/\s+/g," ");
 if(rest.has(first)){
  const binding=head.map(t=>t.text).join("");
  return {display:binding,typed:binding+(type?": "+type:""),rest:true};
 }
 if(!isName(head[0])||head.some(t=>!isName(t))||head.length>2)return null;
 if(c<0&&head.length!==1&&first!=="_")return null;
 const label=first==="_"?"_":first;
 return {display:label==="_"?"_":label+": _",typed:label==="_"?"_"+(type?": "+type:""):label+": "+(type||"_"),canonical:label};
}
function resultSignature(ts,i,end,lines){
 let signature=authored(ts.slice(i,end+1),lines);
 if(ts[end+1]?.text!=="->")return signature;
 const result=[];let depth=0;
 for(let k=end+2;k<ts.length;k++){
  const t=ts[k],v=t.text;
  if(depth===0&&(["{","=","where",";","}"].includes(v)||result.length&&t.line>result.at(-1).line&&!["->","::","<"].includes(v)))break;
  if(depth===0&&!result.length&&t.line>ts[end].line+3)break;
  if(["(","[","<"].includes(v))depth++;
  else if([")","]",">"].includes(v))depth--;
  result.push(t);
 }
 if(result.length)signature+=" -> "+authored(result,lines).replace(/\s+/g," ");
 return signature;
}
// Find the exact source token at a declaration head, including multi-token operators.
export function declarationToken(row,entry){
 const spelling=entry.name.replace(/^Self\./,"");
 if(entry.kind==="subscript")return row.find(t=>t.text==="[");
 if(/^[+\-*/%<>=!~&|^]+$/.test(spelling)){
  for(let i=0;i<row.length;i++){
   let combined="",j=i;
   for(;j<row.length&&isOperator(row[j])&&(j===i||row[j].col===row[j-1].col+row[j-1].text.length);j++){
    combined+=row[j].text;
    if(combined===spelling&&["(","<"].includes(row[j+1]?.text))return row[i];
   }
  }
 }
 return row.find(t=>t.text===spelling);
}
export function selectorMetadata(ts,i,kind,owner,moduleName,lines,spelling){
 if(!callableKinds.has(kind)||!ts[i])return {};
 const sub=kind==="subscript",associated=kind==="associated"||kind==="variant"||kind==="initializer";
 let base=sub?"":kind==="initializer"&&ts[i].text==="Self"?"call":spelling?.replace(/^Self\./,"")||ts[i].text;
 let j=i+1;
 if(sub){if(ts[i].text!=="[")return {};j=i;}
 else if(isOperator(ts[i])){
  base=ts[i].text;
  while(isOperator(ts[j])&&ts[j].line===ts[i].line&&ts[j].col===ts[j-1].col+ts[j-1].text.length&&(!spelling||base.length<spelling.length)){base+=ts[j++].text;}
 }else if(!isName(ts[i]))return {};
 if(!sub&&ts[j]?.text==="<"){const end=closing(ts,j,"<",">");if(end<0)return {};j=end+1;}
 const qualifier=owner?(kind==="associated"?owner+".class#":associated?owner+"::":owner+"#"):kind==="fn"?moduleName+"#":"";
 let setter=false;
 if(!sub&&ts[j]?.text==="="&&ts[j+1]?.text==="("){setter=true;j++;}
 const opener=sub?"[":"(",closer=sub?"]":")";
 if(ts[j]?.text!==opener){
  if(kind==="property"||ts[j]?.text==="->"||ts[j]?.text==="via"||kind==="variant"){
   return {selector:base,typedSelector:base,qualifiedSelector:qualifier+base,canonicalSelector:base,selectorKind:"getter",selectorSignature:resultSignature(ts,i,j-1,lines)};
  }
  return {};
 }
 let end=closing(ts,j,opener,closer);if(end<0)return {};
 const args=groups(ts.slice(j+1,end)).map(g=>parameter(g,lines));
 if(args.some(a=>!a))return {};
 let suffix="",typedSuffix="",canonicalSuffix="";
 if(sub&&ts[end+1]?.text==="="&&ts[end+2]?.text==="("){
  const valueEnd=closing(ts,end+2,"(",")");if(valueEnd<0)return {};
  const value=parameter(ts.slice(end+3,valueEnd),lines);if(!value||value.rest)return {};
  setter=true;suffix="=(_)";typedSuffix="=("+value.typed+")";canonicalSuffix=suffix;end=valueEnd;
 }
 const symbolic=args.some(a=>a.rest);
 const name=base+(!sub&&setter?"=":"");
 const selector=name+opener+args.map(a=>a.display).join(", ")+closer+suffix;
 const typedSelector=name+opener+args.map(a=>a.typed).join(", ")+closer+typedSuffix;
 // The assigned value is not a selector slot, but the textual setter spelling includes (_).
 const canonicalSelector=symbolic?undefined:(!sub&&setter?name+"(_)":name+opener+args.map(a=>a.canonical).join(", ")+closer+canonicalSuffix);
 return {selector,typedSelector,qualifiedSelector:qualifier+selector,selectorKind:symbolic?"rest route":kind==="initializer"?"initializer":sub?(setter?"subscript setter":"subscript getter"):setter?"setter":"method",canonicalSelector,selectorSignature:resultSignature(ts,i,end,lines)};
}
export function selectorLabel(item,qualified=false,typed=false){
 if(["conformance","extension"].includes(item.kind))return item.name.startsWith("impl")||item.name.startsWith("extend")?item.name:item.signature.replace(/\s*\{\s*$/,"").trim();
 if(typed&&item.typedSelector){
  if(qualified&&item.qualifiedSelector&&item.selector)return item.qualifiedSelector.slice(0,-item.selector.length)+item.typedSelector;
  return item.typedSelector;
 }
 if(qualified&&item.qualifiedSelector)return item.qualifiedSelector;
 return item.selector||item.name;
}
