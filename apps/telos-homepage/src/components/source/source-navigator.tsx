"use client";

import * as Dialog from "@radix-ui/react-dialog";
import {useEffect,useMemo,useRef,useState,type KeyboardEvent} from "react";
import {Search,FileCode2,Blocks,Package,Braces,Code2,CornerDownLeft,ArrowUpDown,X,ChevronRight,LoaderCircle} from "lucide-react";
import {type SourceSearchItem,type SourceSearchResult,sourceUrl} from "@/lib/source-model";
import {Signature,SymbolDetails,symbolHref} from "./symbol-navigation";
import {selectorLabel} from "@/lib/source-selectors.mjs";
import {NamespaceLabel} from "./declaration-label";
import {DeclarationIcon} from "@/components/declaration-icon";
import {DocMarkdown} from "@/components/telosdoc-view";

export type NavigatorMode="symbols"|"files";
const empty:SourceSearchResult={total:0,items:[]};
function fileQuery(value:string){
 const m=value.match(/^(.*?):(\d+)$/);
 return {query:m?m[1]:value,line:m?Math.max(1,Number(m[2])):undefined};
}
function destination(item:SourceSearchItem,mode:NavigatorMode,line?:number){
 return mode==="files"?sourceUrl(item.moduleId,line?Math.min(line,item.lineCount||line):undefined):symbolHref(item);
}
function FilePreview({item}:{item:SourceSearchItem}){
 return <>
  <div className="symbol-heading"><DeclarationIcon kind={item.moduleId.endsWith("/.telos")?"inner-package":"module"} large/><div className="symbol-title"><strong><NamespaceLabel name={item.name} kind="file"/></strong><span><NamespaceLabel name={item.moduleName}/> · {item.lineCount} lines</span></div></div>
  {item.doc?.prose&&<div className="symbol-doc"><DocMarkdown text={item.doc.prose}/></div>}
  {!!item.outline?.length&&<div className="navigator-file-outline"><h4>Declarations</h4>{item.outline.map((e,i)=><div key={i}><DeclarationIcon kind={e.kind} name={e.name} selectorKind={e.selectorKind} isAttribute={e.isAttribute} dataForm={e.dataForm}/><span title={selectorLabel(e,true,true)}>{selectorLabel(e)}</span><small>{e.line}</small></div>)}</div>}
  {item.preview&&<div className="navigator-file-preview"><h4>Source preview</h4><Signature signature={item.preview}/></div>}
 </>;
}
export function SourceNavigator({mode,onChange,activeModule}:{mode:NavigatorMode|null;onChange:(mode:NavigatorMode|null)=>void;activeModule?:string}){
 const [query,setQuery]=useState("");
 const [result,setResult]=useState<SourceSearchResult>(empty);
 const [active,setActive]=useState(0);
 const [pending,setPending]=useState(false);
 const [error,setError]=useState(false);
 const input=useRef<HTMLInputElement>(null);
 const list=useRef<HTMLDivElement>(null);
 const parsed=mode==="files"?fileQuery(query):{query,line:undefined};
 const groups=useMemo(()=>{
  // Preserve rank of the highest-scoring result in each module, then group owner paths.
  const map=new Map<string,{module:string;rows:{item:SourceSearchItem;index:number}[]}>();
  for(const item of result.items){const k=item.moduleId;let group=map.get(k);if(!group){group={module:item.moduleName,rows:[]};map.set(k,group)}group.rows.push({item,index:0});}
  let n=0;
  return [...map.values()].map(group=>{
   const owners=new Map<string,typeof group.rows>();
   for(const row of group.rows){const key=row.item.owner||"";if(!owners.has(key))owners.set(key,[]);owners.get(key)!.push(row);}
   return {...group,rows:[...owners.values()].flat().map(row=>({...row,index:n++}))};
  });
 },[result]);
 const ordered=useMemo(()=>groups.flatMap(g=>g.rows.map(r=>r.item)),[groups]);
 const selected=ordered[active];
 useEffect(()=>{
  if(!mode)return;
  setQuery("");setResult(empty);setActive(0);setError(false);
  requestAnimationFrame(()=>input.current?.focus());
 },[mode]);
 useEffect(()=>{
  if(!mode)return;
  const controller=new AbortController();
  setPending(true);setError(false);
  const timer=setTimeout(async()=>{
   try{
    const params=new URLSearchParams({mode,q:parsed.query,active:activeModule||""});
    const r=await fetch("/api/source/search?"+params,{signal:controller.signal});
    if(!r.ok)throw new Error("Search failed");
    const data=await r.json() as SourceSearchResult;
    if(!controller.signal.aborted){setResult(data);setActive(0);setPending(false);}
   }catch(e){if(!controller.signal.aborted){setResult(empty);setError(true);setPending(false);}}
  },query?90:0);
  return()=>{clearTimeout(timer);controller.abort()};
 },[mode,parsed.query,activeModule]);
 useEffect(()=>{
  list.current?.querySelector('[data-result-index="'+active+'"]')?.scrollIntoView({block:"nearest"});
 },[active,result]);
 function openItem(item:SourceSearchItem){if(!mode)return;const href=destination(item,mode,parsed.line);onChange(null);window.location.assign(href);}
 function keys(e:KeyboardEvent<HTMLInputElement>){
  if(e.key==="ArrowDown"||e.key==="ArrowUp"){e.preventDefault();setActive(i=>Math.max(0,Math.min(ordered.length-1,i+(e.key==="ArrowDown"?1:-1))));}
  else if(e.key==="Enter"&&selected&&!pending){e.preventDefault();openItem(selected);}
  else if(e.key==="Home"&&(e.metaKey||e.ctrlKey)){e.preventDefault();setActive(0);}
  else if(e.key==="End"&&(e.metaKey||e.ctrlKey)){e.preventDefault();setActive(Math.max(0,ordered.length-1));}
 }
 return <Dialog.Root open={mode!==null} onOpenChange={v=>{if(!v)onChange(null)}}>
  <Dialog.Portal>
   <Dialog.Overlay className="dialog-overlay source-navigator-overlay"/>
   <Dialog.Content className="source-navigator" onOpenAutoFocus={e=>{e.preventDefault();input.current?.focus()}}>
    <Dialog.Title className="sr-only">{mode==="files"?"Go to file":"Go to symbol"}</Dialog.Title>
    <Dialog.Description className="sr-only">Search the package source catalogue. Select a result to preview and open its declaration or file.</Dialog.Description>
    <div className="navigator-tabs">
     <button type="button" className={mode==="symbols"?"active":""} onClick={()=>onChange("symbols")}><Braces size={15}/> Symbols <kbd>⌘ T</kbd></button>
     <button type="button" className={mode==="files"?"active":""} onClick={()=>onChange("files")}><FileCode2 size={15}/> Files <kbd>⌘ P</kbd></button>
     <Dialog.Close asChild><button type="button" className="navigator-close" aria-label="Close source navigator"><X size={17}/></button></Dialog.Close>
    </div>
    <div className="navigator-input"><Search size={19}/><input ref={input} role="combobox" aria-label={mode==="files"?"Search files":"Search symbols"} aria-expanded="true" aria-controls="source-navigator-results" aria-activedescendant={selected?"navigator-result-"+active:undefined} autoComplete="off" spellCheck={false} placeholder={mode==="files"?"Search file names or paths…":"Search types, members, or qualified names…"} value={query} onChange={e=>setQuery(e.target.value)} onKeyDown={keys}/>{pending&&<LoaderCircle size={16} className="navigator-spinner"/>}</div>
    <div className="navigator-body">
     <div className="navigator-results" id="source-navigator-results" role="listbox" aria-label="Search results" ref={list}>
      {!query&&<div className="navigator-result-caption">{activeModule?"Current module and nearby results":"Browse source"}</div>}
      {groups.map(group=><div key={group.module} role="group" aria-label={group.module} className="navigator-group">
       <div className="navigator-group-label">{group.rows[0]?.item.moduleId.endsWith("/.telos")?<Package size={12}/>:<Blocks size={12}/>}<NamespaceLabel name={group.module}/></div>
       {group.rows.map(({item,index},i)=><div key={item.id}>
        {item.owner&&item.owner!==group.rows[i-1]?.item.owner&&<div className="navigator-owner"><ChevronRight size={12}/><span>{item.owner}</span></div>}
        <button id={"navigator-result-"+index} data-result-index={index} role="option" aria-selected={active===index} className={"navigator-result "+(active===index?"active ":"")+(item.owner?"member":"")} type="button" onMouseMove={()=>{if(active!==index)setActive(index)}} onClick={()=>openItem(item)}>
         <DeclarationIcon kind={mode==="files"?(item.moduleId.endsWith("/.telos")?"inner-package":"module"):item.kind} name={item.name} selectorKind={item.selectorKind} isAttribute={item.isAttribute} dataForm={item.dataForm}/><span className="navigator-result-text"><strong title={selectorLabel(item,true)}>{mode==="symbols"?(item.isAttribute?"@":"")+selectorLabel(item,true):<NamespaceLabel name={item.name} kind="file"/>}</strong>{mode==="symbols"&&<small title={item.selectorSignature||item.signature}>{item.typedSelector&&item.typedSelector!==item.selector?selectorLabel(item,false,true):item.signature}</small>}</span><span className="navigator-result-meta">{mode==="files"?item.lineCount+" lines":item.isAttribute?"attribute":item.dataForm?item.dataForm+" data":item.kind}</span>
        </button>
       </div>)}
      </div>)}
      {!ordered.length&&!pending&&<div className="navigator-empty">{error?"Source search could not load. Try another query.":"No matching "+(mode==="files"?"files":"symbols")+". Try a shorter name or path."}</div>}
      {!ordered.length&&pending&&<div className="navigator-empty">Loading source index…</div>}
     </div>
     <aside className="navigator-preview" aria-label="Selected result preview">
      {selected?(mode==="files"?<FilePreview key={selected.id} item={selected}/>:<SymbolDetails key={selected.id} target={selected}/>):<div className="navigator-preview-empty"><Code2 size={25}/><span>Select a result to inspect its source.</span></div>}
      {selected&&<div className="navigator-preview-location"><span>{selected.moduleName}{mode==="symbols"?":"+selected.line:parsed.line?":"+parsed.line:""}</span><button type="button" onClick={()=>openItem(selected)}><CornerDownLeft size={13}/> Open</button></div>}
     </aside>
    </div>
    <footer className="navigator-footer"><span>{pending?"Searching…":result.total>result.items.length?result.items.length+" of "+result.total+" matches":result.total+" matches"}</span><div><ArrowUpDown size={12}/> Select <kbd>↵</kbd> Open <kbd>Esc</kbd> Close</div></footer>
   </Dialog.Content>
  </Dialog.Portal>
 </Dialog.Root>
}
