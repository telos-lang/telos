"use client";
import Link from "next/link";
import {useEffect,useMemo,useState} from "react";
import {Braces,ChevronRight,ChevronDown,Blocks,Package,FileCode2,PanelLeftOpen,ListTree,PanelRightOpen,Code2,ArrowUpRight,Copy,Check,BookOpenText,CodeXml} from "lucide-react";
import {sourceUrl,type ModuleNav,type SourcePackage,type SourceModule,type SourceEntry,type SourceNavigation,type SourceTarget} from "@/lib/source-model";
import {selectorLabel} from "@/lib/source-selectors.mjs";
import {Button} from "@/components/ui/button";
import {DeclarationLabel,NamespaceLabel} from "./declaration-label";
import {DeclarationIcon} from "@/components/declaration-icon";
import {CodeView} from "@/components/code-view";
import {SourceDiagramBrowser} from "./source-diagram-browser";
import type {SourceDiagram} from "@/lib/source-diagrams.mjs";
import {SymbolNavigation} from "./symbol-navigation";
import {useGlobalSearch,useSearchAction} from "@/components/search/global-search-provider";

type Branch={id:string;name:string;children:Branch[];module?:ModuleNav};
function branches(pkg:SourcePackage,modules:ModuleNav[]){
 const root:Branch={id:pkg.id,name:pkg.name,children:[]};
 for(const m of modules.filter(m=>m.package===pkg.id)){
  let node=root;
  for(const part of m.path.slice(0,-1)){
   const id=node.id+"/"+part;let child=node.children.find(c=>c.id===id);
   if(!child){child={id,name:part,children:[]};node.children.push(child)}node=child;
  }
  if(m.index)node.module=m;
  else node.children.push({id:m.id,name:m.path.at(-1)!.replace(/\.telos$/,""),children:[],module:m});
 }
 function sort(n:Branch){n.children.sort((a,b)=>Number(b.children.length>0)-Number(a.children.length>0)||a.name.localeCompare(b.name));n.children.forEach(sort)}
 sort(root);return root;
}
function EntryLink({entry,id,active,local=false,onSelect}:{entry:SourceEntry;id:string;active?:number;local?:boolean;onSelect?:()=>void}){
 const title=(entry.kind==="conformance"?"Trait implementation":entry.kind==="extension"?"Inherent implementation":entry.kind)+" · "+id+":"+entry.line+"\n"+(entry.selectorSignature||entry.signature);
 const content=<><DeclarationIcon kind={entry.kind} name={entry.name} selectorKind={entry.selectorKind} isAttribute={entry.isAttribute} dataForm={entry.dataForm}/><DeclarationLabel entry={entry} title={title}/><small>{entry.line}</small></>;
 const anchor="L"+entry.line+(entry.column?"C"+entry.column:"");
 const cls="source-entry "+(active===entry.line?"selected":"");
 return local?<a href={"#"+anchor} className={cls} onClick={onSelect}>{content}</a>:<Link href={sourceUrl(id,anchor)} className={cls} data-symbol-ids={id+"#nav-"+entry.id} onClick={onSelect}>{content}</Link>
}
function Outline({module,active,onSelect,local=true}:{module:SourceModule;active:number;onSelect:()=>void;local?:boolean}){
 const groups=[{label:"Declarations",kinds:["class","data","trait","protocol","type","fn","object","measure","const","let","var"]},{label:"Conformances",kinds:["conformance"]},{label:"Extensions & implementations",kinds:["extension"]},{label:"Imports",kinds:["import"]},{label:"Exports",kinds:["export"]},{label:"Exposure",kinds:["expose"]}];
 const [closed,setClosed]=useState(new Set<string>());
 const toggle=(k:string)=>setClosed(old=>{const n=new Set(old);if(n.has(k))n.delete(k);else n.add(k);return n});
 return <div className="module-outline"><div className="outline-scroll">{groups.map(g=>{const es=module.outline.filter(e=>!e.parent&&g.kinds.includes(e.kind));if(!es.length)return null;return <section key={g.label} className="outline-group"><button className="outline-group-title" onClick={()=>toggle(g.label)} aria-expanded={!closed.has(g.label)}>{closed.has(g.label)?<ChevronRight size={13}/>:<ChevronDown size={13}/>}<span>{g.label}</span><small>{es.length}</small></button>{!closed.has(g.label)&&es.map(e=>{const kids=module.outline.filter(x=>x.parent===e.id);return <div className="outline-owner" key={e.id}><div className="outline-owner-row">{kids.length>0&&<button aria-label={"Toggle "+e.name+" members"} aria-expanded={!closed.has(e.id)} onClick={()=>toggle(e.id)}>{closed.has(e.id)?<ChevronRight size={12}/>:<ChevronDown size={12}/>}</button>}<EntryLink entry={e} id={module.id} active={active} local={local} onSelect={onSelect}/></div>{!closed.has(e.id)&&kids.length>0&&<div className="outline-members">{kids.map(k=><EntryLink key={k.id} entry={k} id={module.id} active={active} local={local} onSelect={onSelect}/>)}</div>}</div>})}</section>})}{!module.outline.length&&<p className="source-empty">No declarations identified.</p>}</div></div>
}
export function SourceBrowser({packages,modules,selected,navigation,overview,diagrams,skippedDiagrams,initialDiagramLine,initialDiagramId}:{packages:SourcePackage[];modules:ModuleNav[];selected?:SourceModule;navigation?:SourceNavigation;overview:React.ReactNode;diagrams?:SourceDiagram[];skippedDiagrams?:number;initialDiagramLine?:number;initialDiagramId?:string}){
 const {openSearch}=useGlobalSearch();const [expanded,setExpanded]=useState(new Set(["universe"]));const [active,setActive]=useState(0);const [mobile,setMobile]=useState<"nav"|"outline"|null>(null);const [renderDocs,setRenderDocs]=useState(true);const [copied,setCopied]=useState(false);
 useEffect(()=>{setMobile(null);setRenderDocs(true);setCopied(false);if(selected){setExpanded(old=>{const n=new Set(old);n.add(selected.package);for(let i=1;i<selected.path.length;i++)n.add(selected.package+"/"+selected.path.slice(0,i).join("/"));n.add(selected.id);return n})}},[selected?.id]);
 useEffect(()=>{const read=()=>setActive(Number(location.hash.match(/^#L(\d+)(?:C\d+)?$/)?.[1]||0));read();window.addEventListener("hashchange",read);return()=>window.removeEventListener("hashchange",read)},[selected?.id]);
 useSearchAction(selected?{id:"source.copy",title:"Source: Copy current module",description:"Copy the original module source",keywords:["copy","code","clipboard"],run:async()=>{await window.navigator.clipboard.writeText(selected.body);setCopied(true);setTimeout(()=>setCopied(false),1200)}}:undefined);
 useSearchAction(selected&&!diagrams?{id:"source.toggle-docs",title:"Source: Toggle rendered documentation",description:"Switch between rendered TelosDoc and raw comments",keywords:["raw","docs","documentation"],run:()=>setRenderDocs(v=>!v)}:undefined);
 useSearchAction(selected?{id:"source.diagrams",title:"Source: Open module diagrams",description:"Explore diagrams of the active module",keywords:["diagram","module"],run:()=>{window.location.assign(sourceUrl(selected.id)+"?view=diagrams"+(active?"&line="+active:""))}}:undefined);
 useSearchAction(selected?{id:"source.open",title:"Source: Open module source",description:"Open the active module code",keywords:["source","module","code"],run:()=>{window.location.assign(sourceUrl(selected.id,active||initialDiagramLine))}}:undefined);
 const toggle=(id:string)=>setExpanded(old=>{const n=new Set(old);if(n.has(id))n.delete(id);else n.add(id);return n});
 const tree=useMemo(()=>packages.map(p=>branches(p,modules)),[packages,modules]);
 function render(n:Branch,depth:number):React.ReactNode{
  const decl=(n.module?.id===selected?.id?selected?.outline.filter(e=>!e.parent&&!["import","export","expose"].includes(e.kind)):n.module?.outline)||[];const has=n.children.length>0||decl.length>0;const open=expanded.has(n.id);const isPackage=depth===0;const isNamespace=isPackage||!!n.module?.index||n.children.length>0;const isSelected=!!selected&&n.module?.id===selected.id;
  const Glyph=isNamespace?Package:Blocks;
  const name=<NamespaceLabel name={n.name} kind={isPackage?"package":isNamespace?"inner-package":"module"}/>;
  const toggleLabel=(open?"Collapse ":"Expand ")+n.name;
  return <div key={n.id} className={"source-tree-branch "+(isPackage?"source-root-branch":"")}>
   <div className={"source-tree-row "+(isPackage?"source-package-row ":isNamespace?"source-folder-row ":"source-file-row ")+(isSelected?"selected":"")} style={{paddingLeft:4+depth*15}}>
    <div className={"source-tree-pill "+(has&&open?"expanded ":"")+(isSelected?"current":"")}>
     {n.module?<>{has?<button type="button" className="source-tree-toggle" aria-label={toggleLabel} title={toggleLabel} aria-expanded={open} onClick={()=>toggle(n.id)}><Glyph size={isPackage?16:isNamespace?14:14} aria-hidden="true"/></button>:<span className="source-tree-glyph"><Glyph size={isPackage?16:isNamespace?14:14} aria-hidden="true"/></span>}
      <Link href={sourceUrl(n.module.id)} onClick={()=>setMobile(null)} data-symbol-ids={isPackage?n.id+"#package":n.module.id+"#module"} aria-current={isSelected?"page":undefined}>{name}</Link></>:<button type="button" className="source-tree-label source-tree-branch-button" aria-label={toggleLabel} data-symbol-ids={isPackage?n.id+"#package":undefined} aria-expanded={open} onClick={()=>toggle(n.id)}><Glyph size={isPackage?16:isNamespace?14:14} aria-hidden="true"/>{name}</button>}
    </div>
   </div>
   {has&&open&&<div className="source-tree-children">{n.module&&decl.map(e=><div key={e.id} className="source-tree-declaration" style={{paddingLeft:19+depth*15}}><EntryLink entry={e} id={n.module!.id} active={isSelected?active:undefined} onSelect={()=>setMobile(null)}/></div>)}{n.children.map(c=>render(c,depth+1))}</div>}
  </div>

 }
 const sidebarNavigation=useMemo<SourceNavigation>(()=>{
  const targets:Record<string,SourceTarget>={};
  for(const m of modules){
   const id=m.id+"#module";
   targets[id]={id,moduleId:m.id,moduleName:m.name,name:m.name,kind:"namespace",line:1,signature:m.name+" · "+m.lineCount+" lines"};
   for(const e of m.outline){
    const id=m.id+"#nav-"+e.id;
    targets[id]={...e,id,moduleId:m.id,moduleName:m.name};
   }
  }
  for(const p of packages){
   const m=modules.find(m=>m.package===p.id&&m.index&&m.path.length===1)||modules.find(m=>m.package===p.id);
   if(m){const id=p.id+"#package";targets[id]={id,moduleId:m.id,moduleName:m.name,name:p.name,kind:"package",line:1,signature:p.namespace+" · v"+p.version+" · "+p.moduleCount+" modules"};}
  }
  return {links:{},targets};
 },[modules,packages]);
 const pkg=packages.find(p=>p.id===selected?.package);
 return <div className="source-layout"><div className="source-mobile-tools"><Button variant="outline" onClick={()=>setMobile(v=>v==="nav"?null:"nav")}><PanelLeftOpen/> Packages</Button>{selected&&<Button variant="outline" onClick={()=>setMobile(v=>v==="outline"?null:"outline")}><PanelRightOpen/> Module map</Button>}</div><aside className={"source-nav "+(mobile==="nav"?"source-mobile-open":"")}><div className="sidebar-title source-explorer-title"><strong>Packages</strong><div className="source-explorer-actions"><button type="button" aria-label="Go to symbol" title="Go to symbol" onClick={()=>openSearch("symbols")}><Braces size={15}/></button><button type="button" aria-label="Go to file" title="Go to file" onClick={()=>openSearch("files")}><FileCode2 size={15}/></button></div></div><div className="nav-scroll"><SymbolNavigation navigation={sidebarNavigation} moduleId={selected?.id}>{tree.map(n=>render(n,0))}</SymbolNavigation></div></aside>
 <main className={"source-main "+(selected?"source-main-module":"")}>{selected?<div className="source-editor-shell"><div className="source-module-chrome"><div className="source-module-head"><div className="source-title-row"><div className="source-title-main"><Code2 size={13}/><h1>{selected.name}</h1><div className="source-meta"><span>{selected.lineCount} lines</span><span>{selected.outline.filter(e=>!e.parent&&!["import","export","expose"].includes(e.kind)).length} declarations</span><span>v{pkg?.version}</span></div></div><div className="source-module-actions">{!diagrams&&<><Button variant="ghost" size="sm" aria-label={renderDocs?"Show raw documentation":"Render documentation"} aria-pressed={renderDocs} onClick={()=>setRenderDocs(v=>!v)}>{renderDocs?<BookOpenText/>:<CodeXml/>}<span>{renderDocs?"Docs":"Raw"}</span></Button><Button variant="ghost" size="sm" aria-label="Copy source" onClick={async()=>{try{await window.navigator.clipboard.writeText(selected.body);setCopied(true);setTimeout(()=>setCopied(false),1200)}catch{setCopied(false)}}}>{copied?<Check/>:<Copy/>}<span>{copied?"Copied":"Copy"}</span></Button></>}<div className="source-view-switch" aria-label="Module view"><Link href={sourceUrl(selected.id,active||initialDiagramLine)} aria-current={!diagrams?"page":undefined}><Code2 size={13}/> Source</Link><Link href={sourceUrl(selected.id)+"?view=diagrams"+(active?"&line="+active:"")} aria-current={diagrams?"page":undefined}><ListTree size={13}/> Diagrams</Link></div></div></div></div></div><div className={"source-editor-body "+(diagrams?"source-editor-diagrams":"")}>{diagrams?<SourceDiagramBrowser key={selected.id+":"+initialDiagramLine+":"+initialDiagramId} initialId={initialDiagramId} moduleId={selected.id} diagrams={diagrams} skipped={skippedDiagrams??0} initialLine={initialDiagramLine}/>:<CodeView code={selected.body} language="telos" title={selected.path.at(-1)} numbered anchored selectedLine={active} navigation={navigation} moduleId={selected.id} toolbar={false} renderDocs={renderDocs} onRenderDocsChange={setRenderDocs}/>}</div></div>:overview}</main>
 {selected?<aside className={"source-right "+(mobile==="outline"?"source-mobile-open":"")}><Outline key={selected.id} module={selected} local={!diagrams} active={active} onSelect={()=>setMobile(null)}/></aside>:<aside className="source-right source-help"><div className="eyebrow">SOURCE EXPLORATION</div><h3>Read the actual module.</h3><p>Choose a package, expand its modules, and jump directly to a declaration. The module map organizes members, conformances, extensions, imports and exports independently of the book.</p><Link href="/reference" className="context-link">Language reference <ArrowUpRight size={13}/></Link></aside>}</div>
}
