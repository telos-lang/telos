"use client";
import {useState,useEffect} from "react";
import Link from "next/link";
import {usePathname} from "next/navigation";
import {ChevronDown,ChevronRight,BookOpen,PanelLeftClose,PanelLeftOpen,FileText} from "lucide-react";
import {BOOK,bookUrl,type NavPage} from "@/lib/model";
import {Button} from "./ui/button";

type Tree={id:string;label:string;page?:NavPage;children:Tree[]};
const order=["guide","learn","philosophy","idioms","patterns","style","architecture","case-studies","reference","visuals","verification","planning"];
const labels:Record<string,string>={guide:"The Telos Guide",learn:"Learn Telos",philosophy:"Development philosophy",idioms:"Practical idioms",patterns:"The pattern book",style:"Style & engineering",architecture:"Application architecture","case-studies":"Case studies",reference:"Language reference",visuals:"Visual documentation",verification:"Verification",planning:"Editorial plans",lang:"Language specification",universe:"Universe specification",toolchain:"Toolchain",telosdoc:"Telosdoc",packages:"Package specifications"};
function tree(pages:NavPage[],prefix:string,rootLabel:string):Tree {
 const root:Tree={id:prefix,label:rootLabel,children:[]};
 for(const page of pages.filter(p=>p.id.startsWith(prefix))){
  const parts=page.id.slice(prefix.length).split("/");let n=root;
  for(const part of parts.slice(0,-1)){const id=n.id+part+"/";let child=n.children.find(c=>c.id===id);if(!child){child={id,label:labels[part]??part.replace(/-/g," "),children:[]};n.children.push(child)}n=child}
  const file=parts.at(-1)!;
  if(/^(README|INDEX|index)\.md$/.test(file)){n.page=page;if(n!==root&&!labels[parts.at(-2)??""])n.label=page.title}
  else n.children.push({id:page.id,label:page.title,page,children:[]});
 }
 function sort(n:Tree){n.children.sort((a,b)=>{const rank=(x:Tree)=>{const i=order.indexOf(x.id.slice(prefix.length).split("/")[0]);return i<0?999:i};return (n===root?rank(a)-rank(b):0)||Number(b.children.length>0)-Number(a.children.length>0)||a.label.localeCompare(b.label)});n.children.forEach(sort)}
 sort(root);return root;
}
function Branch({node,depth,active,expanded,setExpanded}:{node:Tree;depth:number;active:string;expanded:Set<string>;setExpanded:(id:string)=>void}){
 const has=node.children.length>0;const open=expanded.has(node.id);const selected=node.page?.id===active;
 return <div className="tree-node"><div className={"tree-row "+(selected?"selected":"")} style={{paddingLeft:8+depth*13}}>
 {has?<button className="tree-chevron" aria-label={(open?"Collapse ":"Expand ")+node.label} aria-expanded={open} onClick={()=>setExpanded(node.id)}>{open?<ChevronDown size={14}/>:<ChevronRight size={14}/>}</button>:<span className="tree-spacer"><FileText size={12}/></span>}
 {node.page?<Link aria-current={selected?"page":undefined} href={bookUrl(node.page.id)} title={node.label}>{node.label}</Link>:<button className="tree-label" onClick={()=>setExpanded(node.id)}>{node.label}</button>}
 </div>{has&&open&&<div className="tree-children">{node.children.map(n=><Branch key={n.id} node={n} depth={depth+1} active={active} expanded={expanded} setExpanded={setExpanded}/>)}</div>}</div>
}
export function BookNav({pages}:{pages:NavPage[]}){
 const path=usePathname();const active=path==="/book"?BOOK+"README.md":decodeURIComponent(path.slice(6));const [expanded,set]=useState(new Set([BOOK,BOOK+"guide/",BOOK+"guide/13-authority-and-capabilities/"]));const [mobile,setMobile]=useState(false);
 useEffect(()=>{setMobile(false);set(prev=>{const next=new Set(prev);const parts=active.split("/");for(let i=1;i<parts.length;i++)next.add(parts.slice(0,i).join("/")+"/");return next})},[path,active]);
 const toggle=(id:string)=>set(prev=>{const s=new Set(prev);if(s.has(id))s.delete(id);else s.add(id);return s});
 const book=tree(pages,BOOK,"Developer book");const spec=tree(pages,"docs/spec/","Specifications");
 return <><Button className="mobile-nav-toggle" variant="outline" onClick={()=>setMobile(v=>!v)}>{mobile?<PanelLeftClose/>:<PanelLeftOpen/>} Chapters</Button><aside className={"book-nav "+(mobile?"mobile-open":"")}><div className="sidebar-title"><BookOpen size={17}/><div><strong>The Telos book</strong><small>DEVELOPMENT EDITION</small></div></div><div className="nav-scroll"><div className="nav-section-title">BOOK CONTENTS</div><Branch node={book} depth={0} active={active} expanded={expanded} setExpanded={toggle}/><div className="nav-section-title mt-7">AUTHORITATIVE REFERENCE</div><Branch node={spec} depth={0} active={active} expanded={expanded} setExpanded={toggle}/></div><div className="nav-foot"><span className="status-dot"/> Living documentation</div></aside></>
}
