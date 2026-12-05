import {bookUrl,type Snapshot} from "../model";
import {documentHeadings,markdownTree,nodeText} from "../document-headings";
import {nameScore,type DocumentResult} from "./model";
type Entry={id:string;pageId:string;pageTitle:string;title:string;anchor?:string;headingPath:string[];text:string;code:string};
let previous:Snapshot|undefined,entries:Entry[]=[];
function index(snapshot:Snapshot){
 if(previous===snapshot)return entries;
 const eligible=new Set([...snapshot.book,...snapshot.spec]);
 entries=snapshot.pages.filter(p=>eligible.has(p.id)&&p.kind==="markdown").flatMap(p=>{
  const headings=documentHeadings(p.body),byLine=new Map(headings.map(h=>[h.line,h])),stack:typeof headings=[];
  const page:Entry={id:p.id,pageId:p.id,pageTitle:p.title,title:p.title,headingPath:[],text:"",code:""};
  const result=[page];let current=page;
  for(const n of markdownTree(p.body).children||[]){
   if(n.type==="heading"){
    const h=byLine.get(n.position!.start.line);if(!h)continue;
    while(stack.length&&stack.at(-1)!.depth>=h.depth)stack.pop();stack.push(h);
    if(h.depth===1&&result.length===1){current=page;continue;}
    current={id:p.id+"#"+h.id,pageId:p.id,pageTitle:p.title,title:h.label,anchor:h.id,headingPath:stack.map(x=>x.label),text:"",code:""};result.push(current);
   }else if(n.type==="code"){current.code+=" "+nodeText(n);}
   else current.text+=" "+nodeText(n);
  }
  return result;
 });previous=snapshot;return entries;
}
function passage(text:string,query:string){
 const clean=text.replace(/\s+/g," ").trim(),q=query.toLowerCase().trim();
 const at=q?clean.toLowerCase().indexOf(q):-1;
 const term=at<0?q.split(/\s+/).find(t=>t&&clean.toLowerCase().includes(t)):undefined;
 const hit=at>=0?at:term?clean.toLowerCase().indexOf(term):0;
 const start=Math.max(0,hit-90);return (start?"…":"")+clean.slice(start,start+340)+(clean.length>start+340?"…":"");
}
export function searchDocuments(snapshot:Snapshot,query:string,active:string,limit:number){
 const q=query.trim(),lower=q.toLowerCase(),terms=lower.split(/\s+/).filter(Boolean);
 const found:DocumentResult[]=[];
 for(const e of index(snapshot)){
  if(!q&&e.anchor)continue;
  const body=e.text.toLowerCase(),code=e.code.toLowerCase();
  const content=q&&(body.includes(lower)||terms.every(t=>body.includes(t)))?45:q&&terms.every(t=>code.includes(t))?30:0;
  const title=nameScore(q,e.title),page=nameScore(q,e.pageTitle);
  const score=Math.max(title,e.anchor?0:page,content,e.anchor?0:nameScore(q,e.pageId)-35);
  if(q&&!score)continue;
  if(q&&score<25)continue;
  found.push({domain:"documents",id:"document:"+e.id,title:e.title,subtitle:e.anchor?e.pageTitle:e.pageId,score:score+(e.pageId===active?3:0),href:bookUrl(e.pageId,e.anchor),pageId:e.pageId,headingPath:e.headingPath,excerpt:passage(content===30?e.code:e.text||e.code,q)});
 }
 found.sort((a,b)=>b.score-a.score||a.id.localeCompare(b.id));
 return {domain:"documents" as const,total:found.length,items:found.slice(0,limit)};
}
