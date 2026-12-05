import {unified} from "unified";
import remarkParse from "remark-parse";
import remarkGfm from "remark-gfm";
import {headingId} from "./model";
type Node={type:string;value?:string;alt?:string;depth?:number;children?:Node[];position?:{start:{line:number;offset?:number};end:{offset?:number}}};
export function markdownTree(body:string){return unified().use(remarkParse).use(remarkGfm).parse(body) as Node;}
export function nodeText(n:Node):string{return n.type==="image"?(n.alt||""):n.value??(n.children||[]).map(nodeText).join(n.type==="paragraph"||n.type==="heading"?"":" ");}
export function documentHeadings(body:string){
 const tree=markdownTree(body),used=new Set<string>();
 return (tree.children||[]).filter(n=>n.type==="heading").map(n=>{
  const label=nodeText(n),base=headingId(label)||"section";let id=base,i=2;
  while(used.has(id))id=base+"-"+i++;
  used.add(id);
  return {id,label,depth:n.depth||1,line:n.position!.start.line,offset:n.position!.start.offset||0};
 });
}
