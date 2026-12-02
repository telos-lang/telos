import {Fragment,useId,useState,useMemo} from "react";
import {ArrowRight,ArrowDown,ChevronDown,ChevronRight,Search,Check,X,ShieldCheck,ShieldOff,GitBranch,Link2,Clock,Box} from "lucide-react";
import type {DiagramModel,IdentifiedCard,Coordinate} from "@/lib/diagram-model";
import {SemanticCard} from "../primitives";
import {TypeExpression} from "../primitives/semantic";
import {DeclarationIcon} from "@/components/declaration-icon";
import {routeGraph,routePath} from "../layout/obstacle-router";
import {useDiagramSelection} from "../core/selection";

type Body<K extends DiagramModel["kind"]>=Extract<DiagramModel,{kind:K}>["body"];

function CoordinateRow({coordinate,active,onClick,side,mapped}:{coordinate:Coordinate;active:boolean;onClick:()=>void;side:string;mapped:boolean}){
 return <button type="button" className="doc-coordinate" data-side={side} data-mapped={mapped} aria-pressed={active} onClick={onClick}><span className="doc-coordinate-label"><TypeExpression value={coordinate.label}/></span><span className="doc-coordinate-type"><TypeExpression value={coordinate.type}/></span>{coordinate.detail&&<small>{coordinate.detail}</small>}</button>;
}
export function CoordinateMap({body}:{body:Body<"coordinate-map">}){
 const {active,select}=useDiagramSelection();
 const mark=(id:string)=>select(active===id?null:id);
 const connected=new Set(body.mappings.filter(m=>m.from===active||m.to===active).flatMap(m=>[m.from,m.to]));
 if(active)connected.add(active);
 const h=Math.max(body.source.length,body.target.length)*65+45;
 const rowY=(i:number)=>76+i*65;
 const marker=useId().replace(/:/g,"");
 return <div className="doc-coordinate-map"><div className="doc-coordinate-toolbar"><span>Coordinate correspondence</span>{active&&<button className="doc-diagram-reset" type="button" onClick={()=>select(null)}>Clear focus</button>}</div>
  <div className="doc-coordinate-scroll"><div className="doc-coordinate-board" style={{minWidth:490,minHeight:h}}>
   <section className="doc-coordinate-column"><header>{body.source_label}</header>{body.source.map(c=><CoordinateRow key={c.id} coordinate={c} active={connected.has(c.id)} side="source" mapped={body.mappings.some(m=>m.from===c.id)} onClick={()=>mark(c.id)}/>)}</section>
   <svg className="doc-coordinate-edges" viewBox={"0 0 110 "+h} style={{height:h}} preserveAspectRatio="none" aria-hidden="true">
    <defs><marker id={marker} markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M1 1L7 4L1 7" fill="none" stroke="currentColor"/></marker></defs>
    {body.mappings.map((m,i)=>{const a=rowY(body.source.findIndex(c=>c.id===m.from)),b=rowY(body.target.findIndex(c=>c.id===m.to));return <g key={i} data-dimmed={!!active&&m.from!==active&&m.to!==active}><path d={`M0 ${a} C40 ${a},70 ${b},110 ${b}`} fill="none" stroke="currentColor" strokeWidth="1.5" vectorEffect="non-scaling-stroke" markerEnd={"url(#"+marker+")"}/>{m.label&&<text x="55" y={(a+b)/2-6} textAnchor="middle" className="doc-coordinate-edge-label">{m.label}</text>}</g>})}
   </svg>
   <section className="doc-coordinate-column"><header>{body.target_label}</header>{body.target.map(c=><CoordinateRow key={c.id} coordinate={c} active={connected.has(c.id)} side="target" mapped={body.mappings.some(m=>m.to===c.id)} onClick={()=>mark(c.id)}/>)}</section>
  </div></div><div className="doc-coordinate-summary"><span>{body.mappings.length} mapped coordinates</span><span>{body.source.filter(c=>!body.mappings.some(m=>m.from===c.id)).length} unmapped source coordinates</span></div><span className="doc-diagram-note">Select a coordinate to trace its authored correspondence; this is not a type-checker.</span>
 </div>;
}
function SignatureBlock({value}:{value:string}){
 const at=value.indexOf(" where "),head=at>=0?value.slice(0,at):value,bounds=at>=0?value.slice(at+7):"";
 return <span className="doc-signature-block"><span className="doc-signature-main"><TypeExpression value={head}/></span>{bounds&&<span className="doc-signature-bounds"><em>where</em><TypeExpression value={bounds}/></span>}</span>;
}
function familyHeading(label:string,count:number){
 const [selector,kind]=label.split(" · ");
 return <><span className="doc-family-selector">{selector}</span><span className="doc-family-kind">{kind||"selector family"}</span><small>{count} {count===1?"route":"routes"}</small></>;
}
export function DeclarationMap({body}:{body:Body<"declaration-map">}){
 const {active,select}=useDiagramSelection();
 const [query,setQuery]=useState("");
 const [compact,setCompact]=useState(true);
 const sections=body.declarations.flatMap(d=>d.sections.map(s=>({key:d.id+":"+s.label,...s})));
 const total=sections.reduce((n,s)=>n+s.members.length,0);
 const [closed,setClosed]=useState<Set<string>>(()=>new Set(total>24?sections.filter(s=>s.members.length>8&&s.label!=="Other methods").map(s=>s.key):[]));
 const match=(m:IdentifiedCard)=>[m.label,m.detail??"",m.kind??""].join(" ").toLowerCase().includes(query.trim().toLowerCase());
 const visible=sections.reduce((n,s)=>n+s.members.filter(match).length,0);
 const toggle=(key:string,members:IdentifiedCard[],open:boolean)=>{
  if(open&&members.some(m=>m.id===active))select(null);
  setClosed(old=>{const next=new Set(old);if(open)next.add(key);else next.delete(key);return next});
 };
 return <div className="doc-declaration-map" data-density={compact?"compact":"detailed"}>
  <div className="doc-declaration-toolbar"><label className="doc-declaration-search"><Search size={13}/><input aria-label="Filter declaration members" placeholder="Find a member…" value={query} onChange={e=>setQuery(e.target.value)}/></label><div className="doc-declaration-tools"><button type="button" aria-pressed={compact} onClick={()=>setCompact(v=>!v)}>{compact?"Compact":"Detailed"}</button><button type="button" onClick={()=>setClosed(new Set())}>Expand all</button><button type="button" onClick={()=>{select(null);setClosed(new Set(sections.map(s=>s.key)))}}>Collapse all</button><span>{visible}/{total}</span></div></div>
  <div className="doc-declarations">{body.declarations.map(decl=>{const familySections=decl.sections.filter(s=>s.label.includes("family")),singletons=decl.sections.find(s=>s.label==="Other methods")?.members.length??0;return <section className="doc-declaration" key={decl.id} data-tone={decl.kind??"neutral"}>
   <button type="button" className="doc-declaration-head" aria-pressed={active===decl.id} onClick={()=>select(active===decl.id?null:decl.id)}><span className="doc-declaration-head-kind"><DeclarationIcon kind={decl.kind??"type"}/><span>{decl.kind??"declaration"} declaration</span></span><SignatureBlock value={decl.label}/><span className="doc-declaration-summary"><span>{familySections.length} selector {familySections.length===1?"family":"families"}</span><span>{singletons} independent {singletons===1?"method":"methods"}</span></span></button>
   {decl.sections.map(section=>{
    const key=decl.id+":"+section.label,members=section.members.filter(match);
    const focused=section.members.some(m=>m.id===active);
    const open=focused||!closed.has(key)||!!query.trim();
    if(query.trim()&&!members.length&&!focused)return null;
    const family=section.label.includes("family"),singletons=section.label==="Other methods";
    return <div className="doc-declaration-section" key={key} data-selector-family={family||undefined} data-singletons={singletons||undefined}><button type="button" className="doc-declaration-section-toggle" aria-expanded={open} onClick={()=>{if(query.trim())setQuery("");toggle(key,section.members,open)}}>{open?<ChevronDown size={13}/>:<ChevronRight size={13}/>}<span className="doc-declaration-section-title">{family?familyHeading(section.label,section.members.length):<><span>{section.label}</span><small>{section.members.length} methods</small></>}</span>{!family&&<small>{members.length}/{section.members.length}</small>}</button>{open&&<div className="doc-declaration-members">{section.members.filter(m=>match(m)||m.id===active).map(member=><button key={member.id} type="button" aria-pressed={active===member.id} className="doc-declaration-member" onClick={()=>select(active===member.id?null:member.id)}>{family&&member.detail&&<small className="doc-declaration-route"><TypeExpression value={member.detail}/></small>}<SignatureBlock value={member.label}/>{!family&&member.detail&&(!compact||active===member.id)&&<small className="doc-declaration-route"><TypeExpression value={member.detail}/></small>}</button>)}</div>}</div>;
   })}
  </section>})}</div>{!visible&&<span className="doc-diagram-note">No members match this filter.</span>}
 </div>;
}
const dispatchState={selected:Check,applicable:Check,excluded:X,ambiguous:GitBranch};
export function DispatchResolution({body}:{body:Body<"dispatch-resolution">}){
 const [current,setCurrent]=useState(body.cases[0].id);
 const {active,select}=useDiagramSelection();
 const sample=body.cases.find(c=>c.id===current)!;
 const selected=sample.candidates.filter(c=>c.status==="selected");
 return <div className="doc-dispatch-resolution">
  <div className="doc-diagram-section-label">Choose an authored argument case</div>
  <div className="doc-dispatch-cases">{body.cases.map(c=><button key={c.id} type="button" aria-pressed={current===c.id} onClick={()=>{setCurrent(c.id);select(null)}}><strong>{c.label}</strong><small>{c.args.join(" × ")}</small></button>)}</div>
  <div className="doc-dispatch-axes">{body.axes.map((axis,i)=><div key={axis.label}><span>{axis.label}</span><TypeExpression value={sample.args[i]}/></div>)}</div>
  <div className="doc-diagram-section-label">Candidate route set <span>{sample.candidates.length}</span></div>
  <div className="doc-dispatch-routes">{body.routes.map(route=>{const c=sample.candidates.find(x=>x.id===route.id)!;const Icon=dispatchState[c.status];return <button className="doc-dispatch-route" type="button" key={route.id} data-status={c.status} aria-pressed={active===route.id} onClick={()=>select(active===route.id?null:route.id)}><span><TypeExpression value={route.label}/><small>{c.reason}</small></span><span className="doc-dispatch-status"><Icon size={13}/>{c.status}</span></button>})}</div>
  <div className="doc-dispatch-outcome" data-outcome={selected.length===1?"selected":"unresolved"}><strong>{selected.length===1?"Selected implementation":sample.candidates.some(c=>c.status==="ambiguous")?"Ambiguous route set":"No admitted implementation"}</strong>{selected.length===1&&<TypeExpression value={body.routes.find(r=>r.id===selected[0].id)!.label}/>}</div>
  <span className="doc-diagram-note">Authored route cases, not live compiler resolution.</span>
 </div>;
}
export function AuthorityBoundary({body}:{body:Body<"authority-boundary">}){
 const {active,select}=useDiagramSelection();
 const labels=new Map(body.boundaries.flatMap(b=>b.members.map(m=>[m.id,m.label] as const)));
 return <div className="doc-authority"><div className="doc-authority-zones">{body.boundaries.map(b=><section className="doc-authority-zone" key={b.id}><header><ShieldCheck size={16}/><strong>{b.label}</strong></header>{b.detail&&<p>{b.detail}</p>}{b.members.map(m=><button className="doc-authority-member" type="button" aria-pressed={active===m.id} onClick={()=>select(active===m.id?null:m.id)} key={m.id}><TypeExpression value={m.label}/>{m.detail&&<small>{m.detail}</small>}</button>)}</section>)}</div>
  <div className="doc-diagram-section-label">Boundary crossings</div>{body.grants.map((g,i)=><div key={i} className="doc-authority-grant" data-status={g.status} data-dimmed={!!active&&g.from!==active&&g.to!==active}><span>{labels.get(g.from)}</span><span className="doc-authority-edge">{g.status==="denied"?<ShieldOff size={15}/>:<ArrowRight size={15}/>}<small>{g.label} · {g.status}</small></span><span>{labels.get(g.to)}</span></div>)}<span className="doc-diagram-note">A surface boundary is not a complete authority or confinement proof.</span>
 </div>;
}
export function Derivation({body}:{body:Body<"derivation">}){
 return <div className="doc-derivation"><div className="doc-diagram-section-label">Premises</div><div className="doc-derivation-premises">{body.premises.map(p=><SemanticCard key={p.id} card={p} element={p.id}/>)}</div><div className="doc-derivation-rule"><span>{body.rule}</span></div><SemanticCard card={body.conclusion} element={body.conclusion.id}/>{body.obligations&&<div className="doc-derivation-obligations"><strong>Additional obligations</strong>{body.obligations.map(o=><span key={o}>{o}</span>)}</div>}<span className="doc-diagram-note">Authored judgment; validation of this diagram does not prove the premises or conclusion.</span></div>;
}
export function EvaluationPhases({body}:{body:Body<"evaluation-phases">}){
 const {active,select}=useDiagramSelection();
 const names=new Map(body.phases.flatMap(p=>p.steps.map(s=>[s.id,s.label] as const)));
 return <div className="doc-evaluation-phases">{body.phases.map((phase,i)=><Fragment key={phase.label}>{i>0&&<div className="doc-evaluation-transfer">{body.transfers.filter(t=>body.phases[i-1].steps.some(s=>s.id===t.from)&&phase.steps.some(s=>s.id===t.to)).map((t,j)=><div key={j} data-dimmed={!!active&&active!==t.from&&active!==t.to}><ArrowDown size={16}/><span>{t.label}</span><small>{names.get(t.from)} → {names.get(t.to)}</small></div>)}</div>}<section className="doc-evaluation-phase"><header><Clock size={15}/><strong>{phase.label}</strong></header><div>{phase.steps.map((s,j)=><Fragment key={s.id}>{j>0&&<ArrowRight size={15} className="doc-evaluation-arrow"/>}<button type="button" className="doc-evaluation-step" aria-pressed={active===s.id} onClick={()=>select(active===s.id?null:s.id)}><TypeExpression value={s.label}/>{s.detail&&<small>{s.detail}</small>}</button></Fragment>)}</div></section></Fragment>)}</div>;
}
export function StorageGraph({body}:{body:Body<"storage-graph">}){
 const {active,select}=useDiagramSelection();
 const marker=useId().replace(/:/g,"");
 // Rank by reachability from roots; the validator requires a DAG.
 const ranks=new Map(body.nodes.map(n=>[n.id,0]));
 for(let i=0;i<body.nodes.length;i++)for(const edge of body.references)ranks.set(edge.to,Math.max(ranks.get(edge.to)!,ranks.get(edge.from)!+1));
 const levels=Array.from({length:Math.max(...ranks.values())+1},(_,rank)=>body.nodes.filter(n=>ranks.get(n.id)===rank));
 for(let r=1;r<levels.length;r++){
  const previous=new Map(levels[r-1].map((n,i)=>[n.id,i]));
  const score=(id:string)=>{const incoming=body.references.filter(e=>e.to===id&&previous.has(e.from)).map(e=>previous.get(e.from)!);return incoming.length?incoming.reduce((a,b)=>a+b,0)/incoming.length:0};
  levels[r]=[...levels[r]].sort((a,b)=>score(a.id)-score(b.id));
 }
 const w=Math.max(...levels.map(l=>l.length))*222+84,h=levels.length*170+30;
 const positions=new Map<string,{x:number;y:number}>();
 levels.forEach((level,rank)=>level.forEach((n,i)=>positions.set(n.id,{x:(w-level.length*222)/2+i*222+29,y:42+rank*170})));
 const incoming=new Map(body.nodes.map(n=>[n.id,body.references.filter(r=>r.to===n.id).length]));
 const geometry=useMemo(()=>routeGraph(body.nodes.map(n=>({id:n.id,...positions.get(n.id)!,width:164,height:86})),body.references.map((r,i)=>({id:String(i),...r})),w,h),[body,w,h]);
 return <div className="doc-storage"><div className="doc-storage-scroll"><div className="doc-storage-board" style={{width:w,height:h}}><svg width={w} height={h} aria-hidden="true"><defs><marker id={marker} markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M1 1L7 4L1 7" stroke="currentColor" fill="none"/></marker></defs>{body.references.map((r,i)=>{const route=geometry.routes[i];return <g key={i} data-from={r.from} data-to={r.to} data-dimmed={!!active&&active!==r.from&&active!==r.to}><path d={routePath(route.points,true)} data-route={JSON.stringify(route.points)} fill="none" stroke="currentColor" markerEnd={"url(#"+marker+")"}/>{route.label&&<g transform={"translate("+route.label.x+" "+route.label.y+")"}><rect className="doc-state-edge-label" x={-route.labelWidth/2} y={-10} width={route.labelWidth} height={20} rx={5}/><text y={3.5} textAnchor="middle">{r.label}</text></g>}</g>})}</svg>{body.nodes.map(n=>{const pos=positions.get(n.id)!;return <button type="button" key={n.id} data-node-id={n.id} className="doc-storage-node" style={{left:pos.x,top:pos.y}} aria-pressed={active===n.id} data-shared={incoming.get(n.id)!>1} onClick={()=>select(active===n.id?null:n.id)}><span><Box size={13}/><TypeExpression value={n.label}/></span>{n.detail&&<small>{n.detail}</small>}{incoming.get(n.id)!>1&&<small className="doc-storage-shared"><Link2 size={11}/>Shared · {incoming.get(n.id)} references</small>}</button>})}</div></div><div className="doc-diagram-section-label">References</div><div className="doc-storage-references">{body.references.map((r,i)=><span key={i} data-dimmed={!!active&&r.from!==active&&r.to!==active}>{body.nodes.find(n=>n.id===r.from)!.label} <ArrowRight size={12}/> {body.nodes.find(n=>n.id===r.to)!.label} · {r.label}</span>)}</div><span className="doc-diagram-note">Illustrative storage identity and sharing, not an allocation trace.</span></div>;
}
