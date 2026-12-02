import {useEffect,useRef,useState,type ReactNode,type PointerEvent} from "react";
import {Minus,Plus,Scan,Hand,MousePointer2,RotateCcw,Code2,PanelRight,Presentation} from "lucide-react";
import Link from "next/link";
import {sourceUrl} from "@/lib/source-model";
import {bookUrl} from "@/lib/model";
import type {DiagramModel,DiagramNavigation} from "@/lib/diagram-model";
import {highlightTelos} from "@/lib/telos-highlight.mjs";
import {DiagramSelection,useDiagramSelection} from "./selection";

const zoomableKinds=new Set(["hierarchy","parallel-hierarchy","relation-graph","type-lattice","sequence","state-machine","coordinate-map","storage-graph","authority-boundary"]);
function SourceInspector({model,sourcePages,sourceModules,showModel=false}:{model:DiagramModel;sourcePages:string[];sourceModules:string[];showModel?:boolean}){
 const {active,select,links,navigation}=useDiagramSelection();
 const [showAll,setShowAll]=useState(true);
 const [context,setContext]=useState<{path:string;line:number;rows:{line:number;text:string}[];sourceModule:boolean}|null>(null);
 const [contextState,setContextState]=useState<"idle"|"loading"|"unavailable">("idle");
 const ref=links.find(l=>l.element===active);
 useEffect(()=>{
  setContext(null);
  if(!ref){setContextState("idle");return}
  const abort=new AbortController();setContextState("loading");
  const query=new URLSearchParams({path:ref.path,line:String(ref.line),text:ref.text});
  fetch("/api/diagram-source?"+query,{signal:abort.signal}).then(r=>{if(!r.ok)throw Error("Unavailable");return r.json()}).then(data=>{if(!abort.signal.aborted){setContext(data);setContextState("idle")}}).catch(()=>{if(!abort.signal.aborted)setContextState("unavailable")});
  return ()=>abort.abort();
 },[ref]);
 const href=(path:string,line?:number)=>sourceModules.includes(path)?sourceUrl(path,line):bookUrl(path,line?"L"+line:undefined);
 return <aside className="doc-workspace-inspector">
  <div className="doc-workspace-inspector-title"><strong>{showModel?"Semantic model":"Source inspector"}</strong>{active&&<button type="button" className="doc-diagram-reset" onClick={()=>select(null)}>Clear selection</button>}</div>
  {ref&&<div className="doc-source-context" aria-live="polite"><div className="doc-source-context-title"><strong>Source context</strong>{context&&<Link href={context.sourceModule?sourceUrl(context.path,context.line):href(context.path,context.line)}>Open source module</Link>}</div>{context?<div className="doc-source-context-code">{context.rows.map(row=><div key={row.line} data-current={row.line===context.line}><span>{row.line}</span><code>{highlightTelos(row.text).map((t,j)=><span key={j} className={"tok-"+t.role}>{t.text}</span>)}</code></div>)}</div>:<span className="doc-diagram-note">{contextState==="loading"?"Loading nearby lines…":contextState==="unavailable"?"Context unavailable or source changed. The authored line is shown below.":ref.text}</span>}</div>}
  {links.length>0?<><div className="doc-diagram-section-label">Source associations <button className="doc-diagram-reset" type="button" onClick={()=>setShowAll(v=>!v)}>{showAll?"Selected only":"Show all"}</button></div><div className="doc-source-lines">{links.filter(l=>showAll||!active||l.element===active).map((link,i)=><div key={i} className="doc-source-entry" data-selected={active===link.element}>
   <button type="button" onClick={()=>select(link.element)} aria-pressed={active===link.element}><span className="doc-source-line-number">L{link.line}</span><span>{highlightTelos(link.text).map((t,j)=><span key={j} className={"tok-"+t.role}>{t.text}</span>)}</span></button>
   <Link href={href(link.path,link.line)}>{link.path}</Link>
  </div>)}</div></>:<span className="doc-diagram-note">This model has document-level provenance; no element-specific source spans have been authored.</span>}
  {navigation.length>0&&<div className="doc-navigation-targets"><div className="doc-diagram-section-label">Related declarations</div>{navigation.filter(n=>!active||n.element===active).map((n,i)=><Link key={i} href={n.kind==="atlas"?"/atlas?focus="+encodeURIComponent(n.target):"/reference/api?package="+encodeURIComponent(n.package_id)+"&symbol="+encodeURIComponent(n.symbol_id)+(n.anchor?"#"+encodeURIComponent(n.anchor):"")}>{n.kind==="atlas"?"Open "+n.target+" in Semantic Atlas":"Open "+(n.member_id??n.symbol_id)+" in compiler API"}</Link>)}</div>}
  {showModel&&<pre className="doc-workspace-json">{JSON.stringify(model,null,2)}</pre>}
  <div className="doc-diagram-section-label">Source documents</div>
  {model.sources.map(path=>(sourcePages.includes(path)||sourceModules.includes(path))?<Link className="doc-workspace-source-link" key={path} href={href(path)}>{path}</Link>:<span className="doc-workspace-source-link" key={path}>{path}</span>)}
 </aside>;
}
function WorkspaceBody({model,sourcePages,sourceModules=[],expanded,label,children}:{model:DiagramModel;sourcePages:string[];sourceModules?:string[];expanded:boolean;label:string;children:ReactNode}){
 const {active,navigation}=useDiagramSelection();
 const [mode,setMode]=useState<"explore"|"inspect"|"source"|"presentation">(expanded?"explore":"explore");
 const [zoom,setZoom]=useState(1),[pan,setPan]=useState(false);
 const viewport=useRef<HTMLDivElement>(null),content=useRef<HTMLDivElement>(null);
 const drag=useRef<{x:number;y:number;left:number;top:number;target:HTMLElement}|null>(null);
 const canZoom=zoomableKinds.has(model.kind);
 const autoFit=["relation-graph","type-lattice","storage-graph","state-machine"].includes(model.kind);
 const [automatic,setAutomatic]=useState(autoFit);
 // Fit graph canvases to the available reading column, not the browser viewport.
 // Preserve manual zoom choices when the source inspector changes the width.
 useEffect(()=>{
  if(!automatic||!viewport.current||!content.current)return;
  const box=viewport.current,body=content.current;
  const measure=()=>{
   const board=body.querySelector<HTMLElement>(".doc-diagram-graph-canvas,.doc-state-topology,.doc-storage-board");
   if(!board)return;
   const available=box.clientWidth-48;
   if(available>0&&board.offsetWidth>0)setZoom(Math.min(1,Math.max(.3,Math.floor(available/board.offsetWidth*100)/100)));
  };
  const observer=new ResizeObserver(measure);observer.observe(box);measure();return ()=>observer.disconnect();
 },[automatic,model.id]);

 const fit=()=>{if(!viewport.current||!content.current)return;if(autoFit){setAutomatic(true);viewport.current.scrollTo(0,0);return;}const inner=Array.from(content.current.querySelectorAll<HTMLElement>(".doc-diagram-graph-canvas,.doc-coordinate-board,.doc-state-topology,.doc-sequence-board,.doc-storage-board,.doc-diagram-parallel"));const natural=Math.max(content.current.scrollWidth,content.current.offsetWidth,...inner.map(el=>el.offsetWidth));setZoom(Math.min(1,Math.max(.3,(viewport.current.clientWidth-44)/Math.max(1,natural))));viewport.current.scrollTo(0,0);};
 const updateZoom=(delta:number)=>{setAutomatic(false);setZoom(v=>Math.min(2,Math.max(.3,Math.round((v+delta)*100)/100)));};
 const start=(e:PointerEvent<HTMLDivElement>)=>{if(!pan||e.button!==0||!viewport.current)return;const nested=(e.target as HTMLElement).closest<HTMLElement>(".doc-diagram-graph-viewport,.doc-coordinate-scroll,.doc-state-topology-scroll,.doc-sequence-scroll,.doc-storage-scroll");const target=nested&&nested.scrollWidth>nested.clientWidth?nested:viewport.current;drag.current={x:e.clientX,y:e.clientY,left:target.scrollLeft,top:target.scrollTop,target};e.currentTarget.setPointerCapture(e.pointerId);e.preventDefault();};
 const move=(e:PointerEvent<HTMLDivElement>)=>{if(drag.current&&viewport.current){drag.current.target.scrollLeft=drag.current.left-(e.clientX-drag.current.x);drag.current.target.scrollTop=drag.current.top-(e.clientY-drag.current.y);}};
 const stop=()=>{drag.current=null};
 useEffect(()=>{if(active&&(model.source_links?.some(l=>l.element===active)||navigation.some(n=>n.element===active))&&!expanded)setMode("inspect");},[active,model.source_links,navigation,expanded]);
 const inspection=mode==="inspect"||mode==="source";
 return <div className="doc-workspace" data-mode={mode} data-expanded={expanded} data-detail={zoom<.65?"overview":"full"} data-auto-fit={automatic}>
  {(expanded||canZoom||model.source_links?.length||model.navigation?.length)&&<div className="doc-workspace-toolbar">
   <div className="doc-workspace-modes" aria-label="Diagram view">
    {(["explore","inspect","source","presentation"] as const).filter(m=>expanded||m!=="presentation").map(m=><button type="button" key={m} aria-pressed={mode===m} onClick={()=>{setMode(m);setPan(false)}} title={m==="explore"?"Explore diagram":m==="inspect"?"Inspect linked source":m==="source"?"View semantic model":"Distraction-free view"}>{m==="inspect"?<PanelRight size={13}/>:m==="source"?<Code2 size={13}/>:m==="presentation"?<Presentation size={13}/>:null}<span>{m[0].toUpperCase()+m.slice(1)}</span></button>)}
   </div>
   {canZoom&&<div className="doc-workspace-viewport-controls"><button type="button" title="Zoom out" aria-label="Zoom out" onClick={()=>updateZoom(-.15)} disabled={zoom<=.3}><Minus size={14}/></button><button type="button" className="doc-workspace-percent" aria-label="Reset zoom" title="Reset zoom" onClick={()=>{setAutomatic(false);setZoom(1)}}>{Math.round(zoom*100)}%</button><button type="button" title="Zoom in" aria-label="Zoom in" onClick={()=>updateZoom(.15)} disabled={zoom>=2}><Plus size={14}/></button><button type="button" title="Fit diagram" aria-label="Fit diagram" onClick={fit}><Scan size={15}/></button><button type="button" title={pan?"Select elements":"Pan canvas"} aria-label="Pan canvas" aria-pressed={pan} onClick={()=>setPan(p=>!p)}>{pan?<Hand size={14}/>:<MousePointer2 size={14}/>}</button></div>}
  </div>}
  <div className="doc-workspace-content" data-inspector={inspection}>
   <div className="doc-diagram-scroll" ref={viewport} tabIndex={0} role="region" aria-label={label} data-pan={pan} onPointerDown={start} onPointerMove={move} onPointerUp={stop} onPointerCancel={stop}>
    <div ref={content} className="doc-workspace-zoom" style={canZoom?{zoom}:undefined}>{children}</div>
   </div>
   {inspection&&<SourceInspector model={model} sourcePages={sourcePages} sourceModules={sourceModules} showModel={mode==="source"}/>}
  </div>
 </div>;
}
export function DiagramWorkspace(props:{model:DiagramModel;sourcePages:string[];sourceModules?:string[];navigation:DiagramNavigation[];expanded?:boolean;label:string;children:ReactNode}){
 return <DiagramSelection links={props.model.source_links??[]} navigation={props.navigation}><WorkspaceBody {...props} expanded={props.expanded??false}/></DiagramSelection>;
}
