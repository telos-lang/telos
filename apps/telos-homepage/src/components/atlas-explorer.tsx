"use client";

import {useEffect,useMemo,useState} from "react";
import Link from "next/link";
import {Focus,ArrowUpRight,ChevronRight,ChevronDown,MousePointer2} from "lucide-react";
import {bookUrl,type Atlas} from "@/lib/model";
import {Button} from "./ui/button";
import {Badge} from "./ui/card";
import {RegionOptions} from "./atlas/region-options";
import {FlowCanvas} from "./atlas/flow-canvas";
import {NodeSearch} from "./atlas/node-search";
import {RelationSwatch} from "./atlas/relation-markers";
import {RELATIONS,relationId,type Direction} from "@/lib/atlas/layout";
import {neighbourhood,type TraceMode} from "@/lib/semantic-graph/traversal";
import {initialAtlasLayers} from "@/lib/atlas/regions";

export function AtlasExplorer({atlas,initialFocus,diagrams=[]}:{atlas:Atlas;initialFocus?:string;diagrams?:{target:string;id:string;title:string}[]}){
  const initial=atlas.nodes.find(n=>n.id===initialFocus);
  const [regions,setRegions]=useState(()=>initialAtlasLayers(atlas.nodes,initialFocus));
  const [kind,setKind]=useState("all");
  const [selected,setSelected]=useState<string|null>(initial?.id||null);
  const [selectedEdge,setSelectedEdge]=useState<string|null>(null);
  const [focusAnchor,setFocusAnchor]=useState<string|null>(null);
  const focus=focusAnchor!==null;
  const [depth,setDepth]=useState(1);
  const [isolate,setIsolate]=useState(false);
  const [traceMode,setTraceMode]=useState<TraceMode>("direct");
  const [edgeKinds,setEdges]=useState(new Set(Object.keys(RELATIONS)));
  const [direction,setDirection]=useState<Direction>("DOWN");
  const [full,setFull]=useState(false);
  const [leftOpen,setLeftOpen]=useState(true);
  const [rightOpen,setRightOpen]=useState(true);
  useEffect(()=>{if(window.matchMedia("(max-width: 850px)").matches){setLeftOpen(false)}},[]);
  const relations=useMemo(()=>atlas.edges.map((e,i)=>({...e,id:relationId(e,i)})),[atlas.edges]);
  const groups=[...new Set(atlas.nodes.map(n=>n.group))];
  const kinds=[...new Set(atlas.nodes.map(n=>n.kind))];
  const current=atlas.nodes.find(n=>n.id===selected);
  const currentEdge=relations.find(e=>e.id===selectedEdge);
  const relatedDiagrams=[...new Map(diagrams.filter(d=>d.target===selected).map(d=>[d.id,d])).values()];
  const enabledRelations=useMemo(()=>relations.filter(e=>edgeKinds.has(e.kind)),[relations,edgeKinds]);
  const neighbours=useMemo(()=>neighbourhood(enabledRelations,focusAnchor,depth),[focusAnchor,depth,enabledRelations]);
  // Memoization keeps a selection, hover, or inspector change from recalculating
  // an otherwise identical arrangement and discarding the user's node edits.
  const shown=useMemo(()=>atlas.nodes.filter(n=>(focus?neighbours.has(n.id):regions.has(n.group))&&(kind==="all"||n.kind===kind)),
    [atlas.nodes,focus,regions,kind,focus?neighbours:null]);
  const edges=useMemo(()=>{
    const ids=new Set(shown.map(n=>n.id));return enabledRelations.filter(e=>ids.has(e.from)&&ids.has(e.to));
  },[shown,enabledRelations]);
  const resetFilters=()=>{setKind("all");setEdges(new Set(Object.keys(RELATIONS)));setIsolate(false)};
  const goTo=(id:string)=>{
    const n=atlas.nodes.find(n=>n.id===id);if(!n)return;
    setSelected(id);setSelectedEdge(null);setRegions(old=>old.has(n.group)?old:new Set([...old,n.group]));setFocusAnchor(null);setKind("all");
  };
  const selectNode=(id:string|null)=>{setSelected(id);if(!id){setIsolate(false)}else{setRightOpen(true);if(window.matchMedia("(max-width: 850px)").matches)setLeftOpen(false)}};
  const toggleFocus=()=>{if(focus){setFocusAnchor(null);return}if(!selected)return;setFocusAnchor(selected);setKind("all");setSelectedEdge(null)};
  const toggleRegion=(region:string)=>{
    setRegions(old=>{
      if(region==="all")return groups.every(g=>old.has(g))?new Set<string>():new Set(groups);
      const next=new Set(old);
      if(next.has(region))next.delete(region);else next.add(region);
      return next;
    });
    setFocusAnchor(null);setKind("all");setSelected(null);setSelectedEdge(null);
  };
  const pickSearch=(id:string)=>{
    goTo(id);setFocusAnchor(id);setDepth(1);setFull(false);setRightOpen(true);
    if(window.matchMedia("(max-width: 850px)").matches)setLeftOpen(false);
  };
  return <main aria-label="Semantic Atlas" className={"atlas-page atlas-v2 atlas-v4 atlas-v5 atlas-v6 atlas-v7 "+(full?"atlas-expanded":"")}>
    <div className={"atlas-workspace "+(full?"full-canvas ":"")+(!leftOpen?"left-hidden ":"")+(!rightOpen?"right-hidden ":"")}>
      <aside id="atlas-navigation" aria-label="Layers" className="atlas-controls atlas-glass" style={{backdropFilter:"blur(14px) saturate(1.2)"}}>
        <RegionOptions groups={groups} selected={regions} onToggle={toggleRegion}/>
      </aside>
      <section className="atlas-main">
          <FlowCanvas title={focus?"Neighbourhood · "+(atlas.nodes.find(n=>n.id===focusAnchor)?.label??""):groups.every(g=>regions.has(g))?"All layers":[...regions].join(" + ")||"No regions selected"}
            focusControls={focus&&<div className="atlas-hop-control"><select aria-label="Neighbourhood radius" value={depth} onChange={e=>setDepth(Number(e.target.value))}><option value={1}>1 hop</option><option value={2}>2 hops</option><option value={3}>3 hops</option></select><Button variant="ghost" size="sm" onClick={()=>setFocusAnchor(null)}>Exit focus</Button></div>}
            filters={{edgeKinds,kinds,kind,isolate,setEdgeKinds:setEdges,setKind,setIsolate,reset:resetFilters}} nodes={shown} relations={edges} selected={selected} selectedEdge={selectedEdge} onSelect={selectNode}
            onSelectEdge={id=>{setSelectedEdge(id);if(id){setSelected(null);setRightOpen(true);if(window.matchMedia("(max-width: 850px)").matches)setLeftOpen(false)}}} direction={direction} setDirection={setDirection} full={full} setFull={setFull} isolate={isolate} traceMode={traceMode} leftOpen={leftOpen} rightOpen={rightOpen} toggleLeft={()=>{setLeftOpen(v=>!v);if(window.matchMedia("(max-width: 850px)").matches)setRightOpen(false)}} toggleRight={()=>{setRightOpen(v=>!v);if(window.matchMedia("(max-width: 850px)").matches)setLeftOpen(false)}}/>
      </section>
      <NodeSearch nodes={atlas.nodes} onPick={pickSearch}/>
      <aside id="atlas-details" className="atlas-inspector atlas-glass" style={{backdropFilter:"blur(14px) saturate(1.2)"}}>
        <div className="atlas-inspector-title"><h2>{currentEdge?"Relationship":"Details"}</h2></div>
        {currentEdge?<>
          <div className="atlas-detail-heading"><Badge className="atlas-relation-badge" style={{color:RELATIONS[currentEdge.kind]?.color}}>{RELATIONS[currentEdge.kind]?.label||currentEdge.kind}</Badge><h3>{currentEdge.label||RELATIONS[currentEdge.kind]?.label||currentEdge.kind}</h3></div>
          <div className="atlas-relation-detail"><button onClick={()=>goTo(currentEdge.from)}><code className={"atlas-code-badge kind-"+atlas.nodes.find(n=>n.id===currentEdge.from)?.kind}>{atlas.nodes.find(n=>n.id===currentEdge.from)?.label}</code><ChevronRight size={15}/></button><span className="atlas-relation-direction"><RelationSwatch kind={currentEdge.kind}/></span><button onClick={()=>goTo(currentEdge.to)}><code className={"atlas-code-badge kind-"+atlas.nodes.find(n=>n.id===currentEdge.to)?.kind}>{atlas.nodes.find(n=>n.id===currentEdge.to)?.label}</code><ChevronRight size={15}/></button></div>
          <Link href={bookUrl(currentEdge.source)} className="atlas-source-link">Relationship provenance <ArrowUpRight size={15}/></Link>
        </>:current?<>
          <div className="atlas-detail-heading"><Badge className={"atlas-kind-badge kind-"+current.kind}>{current.kind}</Badge><h3><code className={"atlas-code-badge kind-"+current.kind}>{current.label}</code></h3><p>{current.summary}</p></div>
          <div className="inspector-actions">{!focus&&<Button variant="outline" size="sm" onClick={toggleFocus}><Focus/> Focus neighbours</Button>}<Link href={bookUrl(current.source)} className="atlas-source-link">Read source <ArrowUpRight size={15}/></Link></div>
          {relatedDiagrams.length>0&&<div className="atlas-related-diagrams"><div className="atlas-section-label">Documentation diagrams</div>{relatedDiagrams.map(d=><Link key={d.id} href={"/diagrams?id="+encodeURIComponent(d.id)}><span>{d.title}</span><ArrowUpRight size={13}/></Link>)}</div>}
          <div className="atlas-section-label">Relationships</div>
          <label className="atlas-trace-control"><span>Highlight paths</span><select aria-label="Relationship trace direction" value={traceMode} onChange={e=>setTraceMode(e.target.value as TraceMode)}><option value="direct">Direct</option><option value="upstream">Incoming</option><option value="downstream">Outgoing</option><option value="both">Both directions</option></select></label>
          <div className="atlas-relation-list">{relations.filter(e=>e.from===current.id||e.to===current.id).map(e=>{const other=atlas.nodes.find(n=>n.id===(e.from===current.id?e.to:e.from))!;return <div className="inspector-relation" key={e.id}><small style={{color:RELATIONS[e.kind]?.color}}><RelationSwatch kind={e.kind} reverse={e.to===current.id}/> {e.label||RELATIONS[e.kind]?.label||e.kind}</small><button onClick={()=>goTo(other.id)}><code className={"atlas-code-badge kind-"+other.kind}>{other.label}</code><ChevronRight size={14}/></button><Link title="Relationship source" href={bookUrl(e.source)}><ArrowUpRight size={14}/><span className="sr-only">Provenance</span></Link></div>})}</div>
        </>:<div className="atlas-inspector-empty"><span className="atlas-inspector-symbol"><MousePointer2 size={20}/></span><strong>Explore the atlas</strong><p>Select a type or relationship to inspect its details and connections.</p></div>}
        <details className="atlas-reading-guide"><summary>Reading the graph<ChevronDown size={14}/></summary><p>Arrowheads point to the semantic target. Solid hollow triangles mean nominal inheritance; dashed hollow triangles mean trait conformance. Open chevrons distinguish subtyping, bounds and requirements through their stroke patterns. Other glyphs distinguish class objects, static values, type-family applications, and derived evidence. Contract links describe bounds, operations or related proof obligations; deferred witness links do not assert a conformance. The relationship filters show the exact line styles.</p><p>The unified tower is a selected lattice projection. Any is the top and Never the bottom. Only representative bottom links are drawn. Unapplied type families and Dynamic are outside the proper-type lattice.</p></details>

      </aside>
    </div>
  </main>
}
