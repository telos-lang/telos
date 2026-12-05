"use client";
import * as Dialog from "@radix-ui/react-dialog";
import {useEffect,useMemo,useRef,useState,type KeyboardEvent} from "react";
import {Search,FileCode2,Blocks,Package,Braces,BookOpen,Command,CornerDownLeft,ArrowUpDown,X,ChevronRight,LoaderCircle} from "lucide-react";
import {modes,labels,parseQuery,nameScore,type SearchMode,type SearchAction,type SearchGroup,type SearchResult,type SearchResponse,type ActionResult} from "@/lib/search/model";
import {SymbolDetails} from "@/components/source/symbol-navigation";
import {FilePreview} from "@/components/source/file-preview";
import {NamespaceLabel} from "@/components/source/declaration-label";
import {DeclarationIcon} from "@/components/declaration-icon";
const icons={all:Search,documents:BookOpen,symbols:Braces,modules:Blocks,files:FileCode2,actions:Command};
const placeholders={all:"Search documents, symbols, modules, files, actions…",documents:"Search documentation and sections…",symbols:"Search types, members, or qualified names…",modules:"Search packages and module names…",files:"Search file names or paths…",actions:"Search website actions…"};
function ResultIcon({item}:{item:SearchResult}){
 if(item.domain==="symbols"){const t=item.target;return <DeclarationIcon kind={t.kind} name={t.name} selectorKind={t.selectorKind} isAttribute={t.isAttribute} dataForm={t.dataForm}/>;}
 if(item.domain==="files")return <DeclarationIcon kind={item.target.moduleId.endsWith("/.telos")?"inner-package":"module"}/>;
 const Icon=icons[item.domain];return <Icon size={17}/>;
}
function Preview({item}:{item:SearchResult}){
 switch(item.domain){
 case "symbols":return <><SymbolDetails target={item.target}/><div className="symbol-provenance">Source index · not compiler-resolved</div></>;
 case "files":return <FilePreview item={item.target}/>;
 case "documents":return <><div className="symbol-heading"><BookOpen size={24}/><div className="symbol-title"><strong>{item.title}</strong><span>{item.subtitle}</span></div></div>{!!item.headingPath.length&&<p className="global-search-context">{item.headingPath.join(" / ")}</p>}<div className="symbol-doc">{item.excerpt||"Open the document to read more."}</div></>;
 case "modules":return <><div className="symbol-heading"><Package size={24}/><div className="symbol-title"><strong>{item.title}</strong><span>{item.kind} · {item.packageName} · {item.lineCount} lines</span></div></div>{!!item.children.length&&<div className="navigator-file-outline"><h4>Submodules</h4>{item.children.map(x=><div key={x}><Blocks size={13}/><span>{x}</span></div>)}</div>}<p className="symbol-provenance">Source catalogue · logical module names</p></>;
 case "actions":return <><div className="symbol-heading"><Command size={24}/><div className="symbol-title"><strong>{item.title}</strong><span>Website action</span></div></div><div className="symbol-doc">{item.description}</div></>;
 }
}
const empty:SearchResponse={groups:[],unavailable:[]};
export function GlobalSearchDialog({mode,setMode,close,restore,activeModule,activeDocument,actions}:{mode:SearchMode|null;setMode:(mode:SearchMode)=>void;close:()=>void;restore:()=>void;activeModule:string;activeDocument:string;actions:SearchAction[]}){
 const [query,setQuery]=useState(""),[response,setResponse]=useState<{key:string;data:SearchResponse;error?:boolean}|null>(null),[selectedId,setSelectedId]=useState<string>(),[actionError,setActionError]=useState(""),[running,setRunning]=useState(false);
 const input=useRef<HTMLInputElement>(null),list=useRef<HTMLDivElement>(null),activation=useRef(false);
 const parsed=parseQuery(query,mode||"all"),effective=parsed.mode;
 const key=JSON.stringify([effective,parsed.query,activeModule,activeDocument]);
 const server=effective!=="actions",pending=!!mode&&server&&response?.key!==key;
 const result=response?.key===key?response.data:empty;
 useEffect(()=>{if(!mode){setQuery("");setResponse(null);setSelectedId(undefined);setActionError("");setRunning(false);activation.current=false;}},[mode]);
 useEffect(()=>{
  if(!mode||!server)return;
  const controller=new AbortController();
  const timer=setTimeout(async()=>{
   try{
    const params=new URLSearchParams({mode:effective,q:parsed.query,active:activeModule,document:activeDocument});
    const r=await fetch("/api/search?"+params,{signal:controller.signal});if(!r.ok)throw new Error("Search failed");
    const data=await r.json() as SearchResponse;if(!controller.signal.aborted)setResponse({key,data});
   }catch{if(!controller.signal.aborted)setResponse({key,data:empty,error:true});}
  },parsed.query?90:0);
  return()=>{clearTimeout(timer);controller.abort()};
 },[mode,server,key,effective,parsed.query,activeModule,activeDocument]);
 const groups=useMemo(()=>{
  const groups:SearchGroup[]=[...result.groups];
  if(effective==="actions"||effective==="all"&&!pending){
   const rows:ActionResult[]=actions.flatMap<ActionResult>(a=>{
    const score=Math.max(nameScore(parsed.query,a.title),...a.keywords.map(k=>nameScore(parsed.query,k)-5),nameScore(parsed.query,a.description)-20);
    return score>0?[{domain:"actions",id:"action:"+a.id,actionId:a.id,title:a.title,subtitle:"Website action",description:a.description,score}]:[];
   }).sort((a,b)=>b.score-a.score||a.id.localeCompare(b.id));
   groups.push({domain:"actions",total:rows.length,items:rows.slice(0,effective==="all"?8:60)});
  }
  return effective==="all"?groups.filter(g=>g.items.length).sort((a,b)=>(b.items[0]?.score||0)-(a.items[0]?.score||0)):groups;
 },[result,effective,actions,parsed.query,pending]);
 const ordered=groups.flatMap(g=>g.items),selected=ordered.find(x=>x.id===selectedId)||ordered[0],active=ordered.findIndex(x=>x.id===selected?.id);
 useEffect(()=>{setSelectedId(undefined);setActionError("")},[key]);
 useEffect(()=>{list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({block:"nearest"})},[selected?.id]);
 function switchMode(next:SearchMode){setQuery(parsed.query);setMode(next);input.current?.focus();}
 async function activate(item:SearchResult){
  if(pending||activation.current||!ordered.some(x=>x.id===item.id))return;
  activation.current=true;
  if(item.domain!=="actions"){close();window.location.assign(item.href);return;}
  const action=actions.find(a=>a.id===item.actionId);if(!action){activation.current=false;return;}
  setRunning(true);
  try{await action.run();close()}catch{setActionError("Action could not complete. Try again.");}finally{activation.current=false;setRunning(false);}
 }
 function keys(e:KeyboardEvent<HTMLInputElement>){
  if(e.nativeEvent.isComposing)return;
  if(e.altKey&&(e.key==="ArrowLeft"||e.key==="ArrowRight")){e.preventDefault();switchMode(modes[(modes.indexOf(effective)+(e.key==="ArrowRight"?1:modes.length-1))%modes.length]);return;}
  if(e.key==="ArrowDown"||e.key==="ArrowUp"){e.preventDefault();const item=ordered[Math.max(0,Math.min(ordered.length-1,active+(e.key==="ArrowDown"?1:-1)))];if(item)setSelectedId(item.id);}
  else if(e.key==="Enter"&&selected&&!pending){e.preventDefault();void activate(selected);}
  else if((e.ctrlKey||e.metaKey)&&(e.key==="Home"||e.key==="End")){e.preventDefault();setSelectedId((e.key==="Home"?ordered[0]:ordered.at(-1))?.id);}
 }
 const total=groups.reduce((n,g)=>n+g.total,0);
 return <Dialog.Root open={mode!==null} onOpenChange={v=>{if(!v)close()}}>
  <Dialog.Portal><Dialog.Overlay className="dialog-overlay source-navigator-overlay"/>
   <Dialog.Content className="source-navigator global-search-dialog" onOpenAutoFocus={e=>{e.preventDefault();input.current?.focus()}} onCloseAutoFocus={e=>{e.preventDefault();restore()}}>
    <Dialog.Title className="sr-only">Search Telos</Dialog.Title><Dialog.Description className="sr-only">Search documents, declarations, modules, files and actions. Select a result to preview or open it.</Dialog.Description>
    <div className="navigator-tabs"><div className="global-search-tabs" role="group" aria-label="Search domains">{modes.map(m=>{const Icon=icons[m];return <button key={m} type="button" aria-pressed={effective===m} className={effective===m?"active":""} onClick={()=>switchMode(m)}><Icon size={15}/>{labels[m]}</button>})}</div><Dialog.Close asChild><button type="button" className="navigator-close" aria-label="Close search"><X size={17}/></button></Dialog.Close></div>
    <div className="navigator-input"><Search size={19}/><input ref={input} role="combobox" aria-label={effective==="all"?"Search Telos":"Search "+effective} aria-expanded="true" aria-controls="global-search-results" aria-activedescendant={selected?"navigator-result-"+encodeURIComponent(selected.id):undefined} autoComplete="off" spellCheck={false} placeholder={placeholders[effective]} value={query} onChange={e=>setQuery(e.target.value)} onKeyDown={keys}/>{pending&&<LoaderCircle size={16} className="navigator-spinner"/>}</div>
    <div className="navigator-body"><div className="navigator-results" id="global-search-results" role="listbox" aria-label="Search results" aria-busy={pending} ref={list}>
    {groups.map(group=><div key={group.domain} role="group" aria-label={labels[group.domain]} className="navigator-group">
      <div className="navigator-group-label">{labels[group.domain]} · {group.total}</div>
      {group.items.map((item,i)=>{
       const index=ordered.indexOf(item),t=item.domain==="symbols"||item.domain==="files"?item.target:undefined;
       const prev=group.items[i-1],previous=prev?.domain==="symbols"||prev?.domain==="files"?prev.target:undefined;
       return <div key={item.id}>{t&&t.moduleId!==previous?.moduleId&&<div className="navigator-group-label"><Blocks size={12}/><NamespaceLabel name={t.moduleName}/></div>}{item.domain==="symbols"&&t?.owner&&(t.owner!==previous?.owner||t.moduleId!==previous?.moduleId)&&<div className="navigator-owner"><ChevronRight size={12}/><span>{t.owner}</span></div>}
       <button id={"navigator-result-"+encodeURIComponent(item.id)} data-result-index={index} role="option" aria-selected={selected?.id===item.id} className={"navigator-result "+(selected?.id===item.id?"active ":"")+(t?.owner?"member":"")} type="button" tabIndex={-1} disabled={pending||running} onMouseMove={()=>setSelectedId(item.id)} onClick={()=>void activate(item)}>
       <ResultIcon item={item}/><span className="navigator-result-text"><strong title={item.title}>{item.domain==="files"?<NamespaceLabel name={item.title} kind="file"/>:item.title}</strong><small>{item.domain==="symbols"?t?.typedSelector&&t.typedSelector!==t.selector?t.typedSelector:t?.signature:item.subtitle}</small></span><span className="navigator-result-meta">{item.domain==="symbols"?t?.isAttribute?"attribute":t?.dataForm?t.dataForm+" data":t?.kind:item.domain==="files"?t?.lineCount+" lines":item.domain==="modules"?item.kind:labels[item.domain]}</span></button></div>;
      })}
    </div>)}
    {!ordered.length&&<div className="navigator-empty">{pending?"Searching…":response?.key===key&&response.error?"Search could not load. Change the query to retry.":"No matching results."}</div>}
    {!!result.unavailable.length&&<div className="navigator-empty">{result.unavailable.map(d=>labels[d]).join(", ")} unavailable</div>}
    </div><aside className="navigator-preview" aria-label="Selected result preview">{selected?<><Preview key={selected.id} item={selected}/><div className="navigator-preview-location"><span>{selected.subtitle}{selected.domain==="files"&&selected.href.includes("#L")?":"+selected.href.split("#L")[1]:selected.domain==="symbols"?":"+selected.target.line:""}</span><button type="button" disabled={pending||running} onClick={()=>void activate(selected)}><CornerDownLeft size={13}/> {selected.domain==="actions"?"Run":"Open"}</button></div></>:<div className="navigator-preview-empty"><Search size={25}/>Select a result to preview.</div>}</aside></div>
    <footer className="navigator-footer"><span role="status">{actionError|| (pending?"Searching…":ordered.length<total?ordered.length+" of "+total+" matches":total+" matches")}</span><div><ArrowUpDown size={12}/> Select <kbd>↵</kbd> Open <kbd>Alt ←/→</kbd> Tabs <kbd>Esc</kbd> Close</div></footer>
   </Dialog.Content></Dialog.Portal>
 </Dialog.Root>;
}
