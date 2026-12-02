"use client";

import {useCallback,useEffect,useRef,useState,type ReactNode,type MouseEvent,type FocusEvent} from "react";
import {createPortal} from "react-dom";
import {ArrowUpRight,X} from "lucide-react";
import {sourceUrl,type SourceConformance,type SourceHierarchyStep,type SourceNavigation,type SourceSelectorRoute,type SourceTarget,type SourceTypeGraphEdge,type SourceTypeGraphNode} from "@/lib/source-model";
import {selectorLabel} from "@/lib/source-selectors.mjs";
import {tokenLines} from "@/lib/telos-highlight.mjs";
import {DeclarationIcon,declarationVisualKind} from "@/components/declaration-icon";
import {DocMarkdown} from "@/components/telosdoc-view";
import {bookUrl} from "@/lib/model";

export function symbolHref(target:SourceTarget){
 return sourceUrl(target.moduleId,target.column?"L"+target.line+"C"+target.column:target.kind==="namespace"?undefined:target.line);
}
const semanticDeclarationKinds=new Set(["class","object","data","product-data","sum-data","variant","component","trait","type","measure","protocol"]);
function semanticDeclarationKind(target:SourceTarget){
 const role=declarationVisualKind(target.kind,target.selectorKind,target.isAttribute,target.dataForm);
 return semanticDeclarationKinds.has(role)?role:undefined;
}
export function SymbolToken({children,ids,navigation,moduleId,line,column}:{children:ReactNode;ids:string[];navigation:SourceNavigation;moduleId?:string;line:number;column:number}){
 const target=navigation.targets[ids[0]],unique=ids.length===1;
 if(!target)return children;
 const kinds=[...new Set(ids.map(id=>{const t=navigation.targets[id];return t?semanticDeclarationKind(t):undefined}).filter(Boolean))];
 const semanticKind=kinds.length===1?kinds[0]:undefined;
 const declaration=unique&&target.moduleId===moduleId&&target.line===line&&target.column===column;
 const attrs={"data-symbol-ids":ids.join(" "),"data-symbol-name":target.name,"data-declaration-kind":semanticKind,className:"source-symbol"+(declaration?" symbol-declaration":"")+(unique?"":" symbol-ambiguous"),id:declaration?"L"+line+"C"+column:undefined,"aria-label":unique?undefined:"Choose declaration for "+target.name};
 return unique?<a {...attrs} href={symbolHref(target)}>{children}</a>:<button {...attrs} type="button" aria-haspopup="dialog">{children}</button>;
}

function SyntaxText({text,selector=false,declarationName,declarationKind,member=false}:{text:string;selector?:boolean;declarationName?:string;declarationKind?:string;member?:boolean}){
 const operatorHead=text.match(/^[+\-*/%<>=!~&|^]+(?=\s*(?:\(|->|$))/)?.[0];
 const rows=member?tokenLines(`class Preview {
${text}
}`).slice(1,-1):tokenLines(text);
 if(member&&selector&&/^(and|or|not)$/.test(text))rows[0][0].role="word-operator-method";
 if(operatorHead){let offset=0;for(const t of rows[0]){if(offset<operatorHead.length)t.role="operator-method";offset+=t.text.length;}}
 return <>{rows.map((row,i)=><span key={i}>{i>0?"\n":null}{row.map((t,j)=>{const semantic=t.text===declarationName?declarationKind:undefined;return <span key={j} data-declaration-kind={semantic} className={"tok-"+t.role+(selector&&t.text==="_"?" selector-placeholder":"")}>{t.text}</span>})}</span>)}</>;
}
export function Signature({signature,target}:{signature:string;target?:SourceTarget}){
 const semanticKind=target?semanticDeclarationKind(target):undefined;
 return <pre className="symbol-signature"><code><SyntaxText text={signature} declarationName={semanticKind?target?.name:undefined} declarationKind={semanticKind} member={!!target?.owner}/></code></pre>;
}
function QualifiedSelector({target,typed=false}:{target:SourceTarget;typed?:boolean}){
 const label=selectorLabel(target,true,typed),semanticKind=semanticDeclarationKind(target);
 const hash=label.lastIndexOf("#"),scope=label.lastIndexOf("::");
 const at=Math.max(hash,scope);
 if(at<0)return <code className="symbol-qualified-selector" data-declaration-kind={semanticKind}><SyntaxText text={label} selector declarationName={semanticKind?target.name:undefined} declarationKind={semanticKind}/></code>;
 const separator=at===hash?"#":"::";
 const owner=label.slice(0,at),selector=label.slice(at+separator.length);
 const classOwner=owner.endsWith(".class");
 const base=classOwner?owner.slice(0,-6):owner;
 return <code className="symbol-qualified-selector">
  <span className="symbol-selector-owner" data-declaration-kind={target.ownerKind?declarationVisualKind(target.ownerKind,undefined,false,target.ownerDataForm):undefined}><span>{base}</span>{classOwner&&<span className="symbol-selector-metaclass">.class</span>}</span>
  <span className={"symbol-selector-separator "+(separator==="#"?"symbol-selector-hash":"symbol-selector-scope")}>{separator}</span>
  <span className="symbol-selector-tail" data-declaration-kind={semanticKind}><SyntaxText text={selector} selector declarationName={semanticKind?target.name:undefined} declarationKind={semanticKind} member={!!target.owner}/></span>
 </code>;
}

type HoverState={anchor:HTMLElement;ids:string[];pinned:boolean};
type Position={left:number;top:number;maxHeight:number;ready:boolean};

function HierarchyNode({step,current=false}:{step:SourceHierarchyStep;current?:boolean}){
 const metaclass=step.role==="metaclass";
 const visualKind=metaclass?"metaclass":declarationVisualKind(step.kind,undefined,false,step.dataForm);
 const content=<><DeclarationIcon kind={metaclass?"metaclass":step.kind} dataForm={step.dataForm}/><span>{step.label}</span></>;
 const cls="symbol-hierarchy-node"+(current?" current":"");
 const attrs={"data-declaration-kind":metaclass?undefined:visualKind,"data-hierarchy-role":step.role};
 return step.moduleId&&step.line?<a {...attrs} className={cls} href={sourceUrl(step.moduleId,step.line)}>{content}</a>:<span {...attrs} className={cls}>{content}</span>;
}
function ClassHierarchy({target}:{target:SourceTarget}){
 const h=target.hierarchy;if(!h?.metaclass.length)return null;
 return <section className="symbol-hierarchy" aria-label="Class and metaclass hierarchy">
  <div className="symbol-hierarchy-head"><strong>Hierarchy</strong><div><span>Class</span><span>Metaclass</span></div></div>
  <div className="symbol-hierarchy-grid">
   {h.metaclass.map((meta,i)=>{
    const instance=h.instance[i],instanceNext=!!instance&&i<h.instance.length-1,metaNext=i<h.metaclass.length-1;
    return <div className="symbol-hierarchy-row" key={meta.role+":"+meta.label+":"+i}>
     <div className={"symbol-hierarchy-cell"+(instanceNext?" has-next":"")}>{instance&&<HierarchyNode step={instance} current={i===0}/>}</div>
     <div className="symbol-hierarchy-classof" aria-hidden="true">{instance&&<><span/><small>{i===0?"class":""}</small><span/></>}</div>
     <div className={"symbol-hierarchy-cell"+(metaNext?" has-next":"")}><HierarchyNode step={meta} current={i===0}/></div>
    </div>;
   })}
  </div>
  {!h.complete&&<div className="symbol-hierarchy-incomplete">Hierarchy continues beyond indexed source.</div>}
 </section>;
}
function setterRoute(r:{selectorKind?:string;selector?:string}){return r.selectorKind==="setter"||r.selectorKind==="subscript setter"||!!r.selector&&(/^[A-Za-z_]\w*=\(/.test(r.selector)||r.selector.startsWith("[")&&r.selector.includes("]=("));}
function SelectorFamilyDiagram({target}:{target:SourceTarget}){
 const f=target.selectorFamily;if(!f?.routes.length)return null;
 const sub=f.base==="[]",writes=f.routes.filter(setterRoute),reads=f.routes.filter(r=>!setterRoute(r));
 const setterFirst=setterRoute(target);
 const groups=(setterFirst?[["Setters",writes],[sub?"Getter overloads":"Getters / overloads",reads]]:[[sub?"Getter overloads":"Getters / overloads",reads],["Setters",writes]]) as [string,SourceSelectorRoute[]][];
 return <section className="symbol-family" aria-label="Selector family routes">
  <div className="symbol-diagram-title"><strong>Selector family</strong><small>{f.side==="class"?"class side":"instance side"}</small></div>
  <div className="symbol-family-layout"><div className="symbol-family-hub"><DeclarationIcon kind={sub?"subscript":target.kind} selectorKind={target.selectorKind}/><code>{f.base}</code></div><div className="symbol-family-branches">
   {groups.filter(([,routes])=>routes.length).map(([label,routes])=><div className="symbol-family-group" key={label}><span className="symbol-family-group-label">{label}</span>{routes.map(r=><a className={"symbol-family-route"+(r.id===target.id?" current":"")} href={sourceUrl(r.moduleId,r.line)} key={r.id}><span className="symbol-family-edge"/><DeclarationIcon kind={r.kind} name={r.name} selectorKind={r.selectorKind}/><code><SyntaxText text={r.typedSelector||r.selector} selector member/></code><small>{r.selectorKind?.replace("subscript ","")}</small></a>)}</div>)}
  </div></div>
 </section>;
}
function TypeGraphNode({node,current=false}:{node:SourceTypeGraphNode;current?:boolean}){
 const href=node.moduleId&&node.line?sourceUrl(node.moduleId,node.line):node.source?bookUrl(node.source):undefined;
 const visual=declarationVisualKind(node.kind,undefined,false,node.dataForm);
 const content=<><DeclarationIcon kind={node.kind} dataForm={node.dataForm}/><code>{node.label}</code></>;
 const cls="symbol-type-node"+(current?" current":"");
 return href&&!current?<a href={href} className={cls} data-declaration-kind={visual}>{content}</a>:<span className={cls} data-declaration-kind={visual}>{content}</span>;
}
function TypeEdge({edge,lower=false}:{edge:SourceTypeGraphEdge;lower?:boolean}){
 const label=edge.kind==="inherits"?"is":edge.kind==="bottom"?"Never <: ":"<:";
 return <div className={"symbol-type-edge "+edge.kind+(lower?" lower":"")} title={edge.kind==="inherits"?"Nominal inheritance":edge.kind==="bottom"?"Representative bottom bound":"Semantic subtype"}><span>{label}</span></div>;
}
function TypeGraphDiagram({target}:{target:SourceTarget}){
 const g=target.typeGraph;if(!g)return null;const current=g.nodes.find(n=>n.id===g.selected);if(!current)return null;
 const upperEdge=(id:string)=>g.edges.find(e=>e.from===g.selected&&e.to===id),lowerEdge=(id:string)=>g.edges.find(e=>e.from===id&&e.to===g.selected);
 return <section className="symbol-type-graph" aria-label="Local type lattice">
  <div className="symbol-diagram-title"><strong>Type graph</strong><small>local proper-type order</small></div>
  {!!g.upper.length&&<><div className="symbol-type-rank upper">{g.upper.map(n=><div className="symbol-type-branch" key={n.id}><TypeGraphNode node={n}/>{upperEdge(n.id)&&<TypeEdge edge={upperEdge(n.id)!}/>}</div>)}{g.hiddenUpper>0&&<span className="symbol-type-more">+{g.hiddenUpper}</span>}</div><div className="symbol-type-stem upper"/></>}
  <div className="symbol-type-center"><TypeGraphNode node={current} current/></div>
  {!!g.lower.length&&<><div className="symbol-type-stem lower"/><div className="symbol-type-rank lower">{g.lower.map(n=><div className="symbol-type-branch" key={n.id}>{lowerEdge(n.id)&&<TypeEdge edge={lowerEdge(n.id)!} lower/>}<TypeGraphNode node={n}/></div>)}{g.hiddenLower>0&&<span className="symbol-type-more">+{g.hiddenLower}</span>}</div></>}
  <div className="symbol-type-legend"><span><i className="inherits"/>is</span><span><i className="subtype"/>&lt;:</span>{g.edges.some(e=>e.kind==="bottom")&&<span><i className="bottom"/>bottom</span>}</div>
 </section>;
}
function ConformanceDiagram({target}:{target:SourceTarget}){
 const cs=target.conformances;if(!cs?.length)return null;
 return <section className="symbol-conformances" aria-label="Declared trait conformances">
  <div className="symbol-diagram-title"><strong>Trait conformances</strong><small>{cs.length} declared</small></div>
  <div className="symbol-conformance-layout"><div className="symbol-conformance-root" data-declaration-kind={declarationVisualKind(target.kind,target.selectorKind,target.isAttribute,target.dataForm)}><DeclarationIcon kind={target.kind} dataForm={target.dataForm}/><span>{target.name}</span></div><div className="symbol-conformance-list">{cs.map((c:SourceConformance)=><div className="symbol-conformance-row" key={c.id}><span className="symbol-conformance-edge"/><a className="symbol-conformance-trait" href={c.trait.moduleId&&c.trait.line?sourceUrl(c.trait.moduleId,c.trait.line):undefined}><DeclarationIcon kind="trait"/><code><SyntaxText text={c.trait.label}/></code></a><a className="symbol-conformance-impl" href={sourceUrl(c.moduleId,c.line)} title={c.signature}>impl</a></div>)}</div></div>
 </section>;
}
export function SymbolDetails({target}:{target:SourceTarget}){
 return <>
  <div className="symbol-heading"><DeclarationIcon kind={target.kind==="namespace"&&target.moduleId.endsWith("/.telos")?"inner-package":target.kind} name={target.name} selectorKind={target.selectorKind} isAttribute={target.isAttribute} dataForm={target.dataForm} large/><div className="symbol-title"><strong><QualifiedSelector target={target}/></strong><span>{target.isAttribute?"Attribute · "+target.kind:target.dataForm?target.dataForm==="sum"?"Sum data":"Product data":target.selectorKind==="rest route"?"Rest declaration route":target.selectorKind==="initializer"?"Initializer":target.selectorKind==="getter"?"Property getter":target.selectorKind==="setter"?"Property setter":target.selectorKind?.startsWith("subscript")?target.selectorKind:target.kind==="const"?"Constant":target.kind==="fn"?"Module function":target.kind==="associated"?"Class method":target.kind}</span></div></div>
  {target.typedSelector&&target.typedSelector!==target.selector&&<div className="symbol-typed-selector"><QualifiedSelector target={target} typed/></div>}
  <Signature signature={target.kind==="initializer"&&target.selectorSignature&&/^\s*(?:[a-z]+\s+)*init\s/.test(target.signature)?"init "+target.selectorSignature:target.selectorSignature||target.signature} target={target}/>
  <SelectorFamilyDiagram target={target}/>
  <ClassHierarchy target={target}/>
  <TypeGraphDiagram target={target}/>
  <ConformanceDiagram target={target}/>
  {target.doc?.prose&&<div className="symbol-doc"><DocMarkdown text={target.doc.prose}/></div>}
  {target.doc?.tags.length?<div className="symbol-doc-tags">{target.doc.tags.filter(t=>["typeparam","param","returns","raises"].includes(t.kind)).slice(0,8).map((tag,i)=><div key={i}><span className="symbol-tag-label">{tag.kind==="typeparam"?"Type parameter":tag.kind==="param"?"Parameter":tag.kind==="returns"?"Returns":"Raises"}</span>{tag.subject&&<code>{tag.subject.replace(/^`|`$/g,"")}</code>}<div><DocMarkdown text={tag.body}/></div></div>)}</div>:null}
 </>;
}

export function SymbolNavigation({navigation,moduleId,children}:{navigation:SourceNavigation;moduleId?:string;children:ReactNode}){
 const [hover,setHover]=useState<HoverState|null>(null);
 const [position,setPosition]=useState<Position>({left:0,top:0,maxHeight:400,ready:false});
 const timer=useRef<ReturnType<typeof setTimeout>|null>(null);
 const popup=useRef<HTMLDivElement>(null);
 const live=useRef<HoverState|null>(null);
 const suppressFocus=useRef(false);
 const clear=useCallback(()=>{if(timer.current!==null){clearTimeout(timer.current);timer.current=null}},[]);
 const close=useCallback(()=>{clear();live.current=null;setHover(null)},[clear]);
 const open=useCallback((anchor:HTMLElement,pinned=false)=>{
  clear();const ids=(anchor.dataset.symbolIds||"").split(" ").filter(id=>navigation.targets[id]);
  if(!ids.length)return;
  if(live.current?.anchor===anchor){if(pinned){const h={anchor,ids,pinned:true};live.current=h;setHover(h)}return;}
  const show=()=>{setPosition(p=>({...p,ready:false}));const h={anchor,ids,pinned};live.current=h;setHover(h);timer.current=null};
  if(pinned)show();else timer.current=setTimeout(show,240);
 },[clear,navigation]);
 const leave=useCallback(()=>{clear();if(!live.current?.pinned)timer.current=setTimeout(close,220)},[clear,close]);
 useEffect(()=>{close();return clear},[moduleId,navigation,close,clear]);
 useEffect(()=>{
  if(!hover)return;
  const place=()=>{
   if(!hover.anchor.isConnected){close();return;}
   const r=hover.anchor.getBoundingClientRect();const vw=window.innerWidth,vh=window.innerHeight;
   if(r.bottom<0||r.top>vh||r.right<0||r.left>vw){close();return;}
   const width=Math.min(410,vw-24),margin=12;
   const below=vh-r.bottom-margin-8,above=r.top-margin-8;
   const wanted=Math.min(popup.current?.scrollHeight||260,450);
   const useAbove=below<Math.min(wanted,230)&&above>below;
   const maxHeight=Math.max(100,Math.min(450,useAbove?above:below));
   const height=Math.min(wanted,maxHeight);
   setPosition({left:Math.max(margin,Math.min(r.left,vw-width-margin)),top:useAbove?Math.max(margin,r.top-8-height):r.bottom+8,maxHeight,ready:true});
  };
  place();
  if(hover.pinned)popup.current?.querySelector<HTMLElement>(".symbol-choice")?.focus({preventScroll:true});
  const onKey=(e:KeyboardEvent)=>{if(e.key==="Escape"){close();suppressFocus.current=true;hover.anchor.focus({preventScroll:true});suppressFocus.current=false;}};
  const onOutside=(e:PointerEvent)=>{if(!hover.anchor.contains(e.target as Node)&&!popup.current?.contains(e.target as Node))close();};
  document.addEventListener("keydown",onKey);document.addEventListener("pointerdown",onOutside);
  window.addEventListener("resize",place);window.addEventListener("scroll",place,true);
  const observer=typeof ResizeObserver!=="undefined"?new ResizeObserver(place):null;if(popup.current)observer?.observe(popup.current);
  return()=>{observer?.disconnect();document.removeEventListener("keydown",onKey);document.removeEventListener("pointerdown",onOutside);window.removeEventListener("resize",place);window.removeEventListener("scroll",place,true)};
 },[hover,close]);
 const anchorOf=(el:EventTarget|null)=>el instanceof Element?el.closest<HTMLElement>("[data-symbol-ids]"):null;
 const onMouseOver=(e:MouseEvent<HTMLDivElement>)=>{const a=anchorOf(e.target);if(a&&a!==anchorOf(e.relatedTarget)){if(live.current?.pinned&&live.current.anchor!==a)return;open(a)}};
 const onMouseOut=(e:MouseEvent<HTMLDivElement>)=>{const a=anchorOf(e.target);if(a&&a!==anchorOf(e.relatedTarget)&&!(e.relatedTarget instanceof Node&&popup.current?.contains(e.relatedTarget)))leave()};
 const onFocus=(e:FocusEvent<HTMLDivElement>)=>{if(suppressFocus.current)return;const a=anchorOf(e.target);if(a&&a!==anchorOf(e.relatedTarget))open(a)};
 const onBlur=(e:FocusEvent<HTMLDivElement>)=>{if(!(e.relatedTarget instanceof Node&&popup.current?.contains(e.relatedTarget)))leave()};
 const navigate=(e:MouseEvent,target:SourceTarget)=>{
  if(e.button!==0||e.metaKey||e.ctrlKey||e.shiftKey||e.altKey)return;
  close();
  // Native anchors preserve browser history and exact fragment targeting across modules.
 };
 const onClick=(e:MouseEvent<HTMLDivElement>)=>{
  const a=anchorOf(e.target);if(!a)return;
  const ids=(a.dataset.symbolIds||"").split(" ").filter(id=>navigation.targets[id]);
  if(ids.length>1){e.preventDefault();open(a,true);return;}
  if(ids.length===1)navigate(e,navigation.targets[ids[0]]);
 };
 const items=hover?.ids.map(id=>navigation.targets[id]).filter(Boolean)||[];
 return <>
  <div className="source-symbol-surface" onMouseOver={onMouseOver} onMouseOut={onMouseOut} onFocus={onFocus} onBlur={onBlur} onClick={onClick}>{children}</div>
  {hover&&items.length>0&&typeof document!=="undefined"&&createPortal(
   <div ref={popup} className="source-symbol-popover" role="dialog" aria-label={items.length===1?"Declaration preview":"Choose declaration"} style={{left:position.left,top:position.top,maxHeight:position.maxHeight,visibility:position.ready?"visible":"hidden"}} onMouseEnter={clear} onMouseLeave={leave} onFocus={clear} onBlur={e=>{if(!(e.relatedTarget instanceof Node&&popup.current?.contains(e.relatedTarget)))leave()}}>
    <div className="symbol-popover-top"><span>{items.length===1?"Declaration":"Matching declarations"}</span><button type="button" onClick={close} aria-label="Close declaration preview"><X size={14}/></button></div>
    {items.length===1?<><SymbolDetails target={items[0]}/><a className="symbol-destination" href={symbolHref(items[0])} onClick={e=>navigate(e,items[0])}><div><span>Go to declaration</span><small>{items[0].moduleName}:{items[0].line}</small></div><ArrowUpRight size={15}/></a></>:<><p className="symbol-ambiguity-note">Multiple source declarations match this reference. Choose the intended target.</p><div className="symbol-choices">{items.map(t=><a key={t.id} className="symbol-choice" href={symbolHref(t)} onClick={e=>navigate(e,t)}><span><DeclarationIcon kind={t.kind} name={t.name} selectorKind={t.selectorKind} isAttribute={t.isAttribute} dataForm={t.dataForm}/><span className="symbol-choice-name"><QualifiedSelector target={t}/></span><ArrowUpRight size={14}/></span><Signature signature={t.selectorSignature||t.signature} target={t}/><small>{t.moduleName}:{t.line}</small></a>)}</div></>}
    <div className="symbol-provenance">Source index · not compiler-resolved</div>
   </div>,document.body)}
 </>;
}
