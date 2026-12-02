import {unified} from "unified";
import remarkParse from "remark-parse";
import remarkGfm from "remark-gfm";

const markdown=unified().use(remarkParse).use(remarkGfm);
export const directiveOrder=["typeparam","param","returns","raises","see"];
const aliases={return:"returns",throws:"raises"};
const subjectKinds=new Set(["param","typeparam","raises"]);
function directive(line){
 const m=line.match(/^@([A-Za-z_]\w*)(?:\s+|$)(.*)$/);
 if(!m)return null;
 const authored=m[1],kind=aliases[authored]||authored;
 if(!directiveOrder.includes(kind))return null;
 let body=m[2],subject="";
 if(subjectKinds.has(kind)){
  const s=body.match(/^(\[\x60[^\x60]+\x60\]|\x60[^\x60]+\x60|[^\s]+)(?:\s+|$)([\s\S]*)/);
  if(s){subject=s[1].replace(/:$/,"");body=s[2]}else{subject=body;body=""}
 }
 return {kind,authored,subject,body:body.replace(/^\s*(?:—|-\s|:\s)?\s*/,"")};
}
/** Recognize only top-level Markdown paragraphs, not code or list contents. */
export function parseTelosDoc(text){
 const lines=text.split("\n"),tree=markdown.parse(text),starts=new Map();
 for(const node of tree.children){
  if(node.type!=="paragraph")continue;
  const blocked=new Set();
  const walk=n=>{if(n.type==="inlineCode"&&n.position&&n.position.start.line<n.position.end.line)for(let j=n.position.start.line+1;j<=n.position.end.line;j++)blocked.add(j);for(const c of n.children||[])walk(c)};
  walk(node);
  for(let j=node.position.start.line;j<=node.position.end.line;j++){
   if(blocked.has(j))continue;
   const d=directive(lines[j-1]);if(d)starts.set(j-1,{...d,end:node.position.end.line});
  }
 }
 const prose=[],tags=[];let current=null;
 for(let i=0;i<lines.length;i++){
  const d=starts.get(i);
  if(d){current={...d,line:i+1};tags.push(current);continue;}
  if(/^@[A-Za-z_]\w*\b/.test(lines[i]))current=null;
  if(current&&i<current.end){current.body+="\n"+lines[i];continue;}
  current=null;prose.push(lines[i]);
 }
 return {prose:prose.join("\n").trim(),tags:tags.map(({end,...t})=>({...t,body:t.body.trim()}))};
}
export function documentationBlocks(rows){
 const blocks=[];let current=null;
 for(let i=0;i<rows.length;i++){
  const row=rows[i],nonspace=row.filter(t=>t.role!=="space"),t=nonspace[0];
  const match=nonspace.length===1&&t?.role==="doc"&&t.text.match(/^(\/\/!|\/\/\/(?!\/)) ?(.*)$/);
  if(!match){current=null;continue;}
  if(!current||current.marker!==match[1]||current.end!==i){
   current={start:i+1,end:i+1,marker:match[1],indent:[...(row.find(t=>t.role==="space")?.text||"")].reduce((n,c)=>c==="\t"?n+2-n%2:n+1,0),lines:[match[2]]};blocks.push(current);
  }else{current.end=i+1;current.lines.push(match[2]);}
 }
 return blocks.map(({lines,...b})=>({...b,...parseTelosDoc(lines.join("\n"))}));
}
/** Exact authored semantic-link notation; never guesses a target. */
export function remarkSemanticReferences(){
 return (tree,file)=>{
  const source=String(file.value);
  const visit=node=>{
   if(!node.children||["link","linkReference","code","inlineCode"].includes(node.type))return;
   const cs=node.children;
   for(let i=1;i<cs.length-1;i++){
    const a=cs[i-1],b=cs[i],c=cs[i+1];
    if(a.type!=="text"||b.type!=="inlineCode"||c.type!=="text"||!a.value.endsWith("[")||!c.value.startsWith("]"))continue;
    const start=b.position?.start.offset,end=b.position?.end.offset;
    if(start==null||end==null||source[start-1]!=="["||source[end]!=="]"||source[start-2]==="\\")continue;
    a.value=a.value.slice(0,-1);c.value=c.value.slice(1);
    cs[i]={type:"inlineCode",value:b.value,data:{hProperties:{className:["telosdoc-semantic-ref"],title:"Semantic reference — compiler resolution not available"}}};
   }
   node.children=cs.filter(c=>c.type!=="text"||c.value.length);
   for(const c of node.children)visit(c);
  };
  visit(tree);
 };
}
