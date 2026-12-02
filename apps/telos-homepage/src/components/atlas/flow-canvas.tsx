"use client";

import { memo, useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import * as Popover from "@radix-ui/react-popover";
import {
  Background, BackgroundVariant, BaseEdge, EdgeLabelRenderer, Handle,
  MiniMap, NodeToolbar, Position, ReactFlow, ReactFlowProvider, getSmoothStepPath, getViewportForBounds,
  useNodesState, useReactFlow, useViewport, useUpdateNodeInternals, type Edge, type EdgeProps, type Node, type NodeProps
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import { Expand, Focus, Maximize, Minus, Plus, RotateCcw, Shrink, PanelLeft, PanelRight, Settings2 } from "lucide-react";
import { Button } from "../ui/button";
import {
  autoLayout, reroute, RELATIONS, type Direction, type Layout, type PlacedNode,
  type Point, type Relation, type RoutedEdge, type Side, type Density
} from "@/lib/atlas/layout";
import { smoothLayoutRoutes, EDGE_CORNER_RADIUS, type SplineRoute } from "@/lib/atlas/edge-path";
import {traceEdges,type TraceMode} from "@/lib/semantic-graph/traversal";
import {TypeExpression} from "../semantic-graph/type-expression";
import type { AtlasNode } from "@/lib/model";
import {RelationMarker,useRelationMarkerId,fallbackRelation} from "./relation-markers";
import {FilterPopover,type AtlasFilters} from "./filter-popover";

type CardData = { item:PlacedNode; active:boolean; muted:boolean; density:Density };
type FlowNode = Node<CardData,"atlasCard">;
type EdgeData = { route:RoutedEdge; spline:SplineRoute; active:boolean; muted:boolean; showLabel:boolean; onPick:(id:string)=>void };
type FlowEdge = Edge<EdgeData,"atlasRelation">;
const sides:Record<Side,Position>={NORTH:Position.Top,SOUTH:Position.Bottom,WEST:Position.Left,EAST:Position.Right};
const kindColors:Record<string,string>={concept:"var(--node-trait)","type-family":"var(--node-type)",class:"var(--node-class)",metaclass:"var(--node-metaclass)",trait:"var(--node-trait)",data:"var(--node-data)",variant:"var(--node-variant)",type:"var(--node-type)",protocol:"var(--node-protocol)",specified:"var(--node-boundary)",boundary:"var(--node-boundary)"};

const AtlasCard = memo(function AtlasCard({id,data,dragging}:NodeProps<FlowNode>){
  const {item,active,muted,density}=data;
  const [hover,setHover]=useState(false);
  const updateInternals=useUpdateNodeInternals();
  useEffect(()=>{updateInternals(id)},[id,item.ports,updateInternals]);
  return <div className={"atlas-flow-card graph-node kind-"+item.kind+(active?" selected":"")+(muted?" dimmed":"")+(density==="compact"?" compact":"")}
      style={{width:item.width,height:item.height}} onMouseEnter={()=>setHover(true)} onMouseLeave={()=>setHover(false)} onFocus={()=>setHover(true)} onBlur={()=>setHover(false)} aria-label={item.label+", "+item.kind+", "+item.summary} data-atlas-id={item.id}>
    {item.ports.map(p=><Handle key={p.id} id={p.id} type={p.role} position={sides[p.side]}
      isConnectable={false} className="atlas-port" style={{left:p.x,top:p.y,transform:"translate(-50%, -50%)"}}/>)}
    <div className="atlas-card-meta"><span className="graph-kind"><span className="atlas-kind-dot"/>{item.kind.replace("-"," ")}</span></div>
    <strong><code className="atlas-code-badge"><TypeExpression value={item.label}/></code></strong>
    {density==="detailed"&&<span className="graph-summary">{item.summary}</span>}
    <NodeToolbar isVisible={hover&&!dragging} nodeId={id} position={Position.Top} offset={10} className="atlas-node-toolbar"><div className="node-popover" data-popover-for={id}><strong><code className={"atlas-code-badge kind-"+item.kind}><TypeExpression value={item.label}/></code></strong><span>{item.summary}</span></div></NodeToolbar>
  </div>;
});
const RelationEdge=memo(function RelationEdge(props:EdgeProps<FlowEdge>){
  const {id,data,sourceX,sourceY,targetX,targetY,sourcePosition,targetPosition,selected}=props;
  const [hover,setHover]=useState(false);
  const markerId=useRelationMarkerId();
  if(!data)return null;
  const {route,spline,active,muted,showLabel,onPick}=data;
  const points=route.points;
  const start=points[0],end=points.at(-1)!;
  // During a pointer drag React Flow supplies live handle coordinates. Switch
  // affected edges to a live preview until the obstacle-aware route is committed.
  const stale=Math.hypot(start.x-sourceX,start.y-sourceY)>14||Math.hypot(end.x-targetX,end.y-targetY)>14;
  let path:string,label:Point;
  if(stale){
    const [p,x,y]=getSmoothStepPath({sourceX,sourceY,targetX,targetY,sourcePosition,targetPosition,borderRadius:EDGE_CORNER_RADIUS,offset:22});
    path=p;label={x,y};
  }else{
    path=spline.path;
    label=spline.label;
  }
  const style=RELATIONS[route.kind]??{...fallbackRelation,label:route.kind};
  const hot=active||selected||hover;
  return <>
    <g className="atlas-relation-edge" data-relation-id={id} data-relation-kind={route.kind} data-route-mode={stale?"preview":"orthogonal"} data-path-style={stale?"preview":"spline"} data-head={style.head} data-traced={active}
      onMouseEnter={()=>setHover(true)} onMouseLeave={()=>setHover(false)}>
      <RelationMarker id={markerId} style={style}/>
      <BaseEdge id={id} path={path} markerEnd={"url(#"+markerId+")"} interactionWidth={18}
        style={{stroke:style.color,strokeWidth:hot?2.7:1.65,strokeDasharray:style.dash,opacity:muted&&!hot?.16:hot?1:.88,strokeLinecap:"round",strokeLinejoin:"round"}}/>
    </g>
    {(selected||hover||showLabel)&&<EdgeLabelRenderer>
      <button type="button" className={"atlas-edge-label nodrag nopan "+(hot?"hot":"")} data-label-relation={id}
        aria-label={"Inspect relationship: "+(route.label||style.label)}
        onClick={event=>{event.stopPropagation();onPick(id)}} onMouseEnter={()=>setHover(true)} onMouseLeave={()=>setHover(false)}
        style={{transform:"translate("+label.x+"px, "+label.y+"px) translate(-50%, -50%)",color:style.color,borderColor:style.color}}>
        {route.label||style.label}
      </button>
    </EdgeLabelRenderer>}
  </>;
});
const nodeTypes={atlasCard:AtlasCard};
const edgeTypes={atlasRelation:RelationEdge};

type DensityPreference = "auto" | Density;
function Toolbar({filters,title,focusControls,direction,setDirection,densityPreference,setDensityPreference,relayout,fit,focusSelection,full,setFull,busy,labels,setLabels,hasSelected,leftOpen,rightOpen,toggleLeft,toggleRight}:{filters:AtlasFilters;title:string;focusControls:ReactNode;direction:Direction;setDirection:(v:Direction)=>void;densityPreference:DensityPreference;setDensityPreference:(v:DensityPreference)=>void;relayout:()=>void;fit:()=>void;focusSelection:()=>void;full:boolean;setFull:(v:boolean)=>void;busy:boolean;labels:boolean;setLabels:(v:boolean)=>void;hasSelected:boolean;leftOpen:boolean;rightOpen:boolean;toggleLeft:()=>void;toggleRight:()=>void}){
  const rf=useReactFlow<FlowNode,FlowEdge>(),{zoom}=useViewport();
  const [settings,setSettings]=useState(false);
  return <div className="atlas-dock-stack">
    {focusControls&&<div className="atlas-focus-dock atlas-glass" style={{backdropFilter:"blur(16px)"}}><span className="atlas-focus-title">{title}</span>{focusControls}</div>}
    <div className="atlas-viewport-dock atlas-glass" style={{backdropFilter:"blur(16px) saturate(1.15)"}}>
      <Button size="icon" variant="ghost" title={leftOpen?"Hide navigation":"Show navigation"} aria-label={leftOpen?"Hide navigation panel":"Show navigation panel"} aria-controls="atlas-navigation" aria-expanded={leftOpen&&!full} onClick={toggleLeft} disabled={full}><PanelLeft/></Button>
      <Button size="icon" variant="ghost" title="Zoom out" aria-label="Zoom out" onClick={()=>rf.zoomOut({duration:160})}><Minus/></Button>
      <span className="zoom-label" aria-label="Zoom level">{Math.round(zoom*100)}%</span>
      <Button size="icon" variant="ghost" title="Zoom in" aria-label="Zoom in" onClick={()=>rf.zoomIn({duration:160})}><Plus/></Button>
      <Button size="icon" variant="ghost" title="Fit graph" aria-label="Fit graph" onClick={fit}><Maximize/></Button>
      <Button size="icon" variant="ghost" title="Center selection" aria-label="Center selection" disabled={!hasSelected} onClick={focusSelection}><Focus/></Button>
      <FilterPopover filters={filters}/>
      <Popover.Root open={settings} onOpenChange={setSettings}>
        <Popover.Trigger asChild><Button size="icon" variant="ghost" title="Layout settings" aria-label="Layout settings"><Settings2/></Button></Popover.Trigger>
        <Popover.Portal><Popover.Content className="atlas-settings-popover" side="top" align="end" sideOffset={10}>
          <h3>Layout</h3>
          <label className="atlas-setting-row"><span>Direction</span><select aria-label="Layout direction" value={direction} onChange={e=>setDirection(e.target.value as Direction)}><option value="DOWN">Top down</option><option value="RIGHT">Left to right</option></select></label>
          <label className="atlas-setting-row"><span>Cards</span><select aria-label="Card density" value={densityPreference} onChange={e=>setDensityPreference(e.target.value as DensityPreference)}><option value="auto">Auto</option><option value="compact">Compact</option><option value="detailed">Detailed</option></select></label>
          <label className="atlas-setting-row"><span>Edge labels</span><input aria-label="Edge labels" type="checkbox" checked={labels} onChange={e=>setLabels(e.target.checked)}/></label>
          <Button variant="outline" aria-label="Recalculate layout" onClick={()=>{relayout();setSettings(false)}} disabled={busy}><RotateCcw/> Recalculate layout</Button>
          <Button variant="ghost" aria-label={full?"Restore graph panels":"Expand graph canvas"} onClick={()=>{setFull(!full);setSettings(false)}}>{full?<Shrink/>:<Expand/>}{full?"Restore panels":"Expand canvas"}</Button>
        </Popover.Content></Popover.Portal>
      </Popover.Root>
      <Button size="icon" variant="ghost" title={rightOpen?"Hide inspector":"Show inspector"} aria-label={rightOpen?"Hide inspector panel":"Show inspector panel"} aria-controls="atlas-details" aria-expanded={rightOpen&&!full} onClick={toggleRight} disabled={full}><PanelRight/></Button>
    </div>
  </div>;
}

type Props={
  filters:AtlasFilters;title:string;focusControls:ReactNode;
  nodes:AtlasNode[]; relations:Relation[]; selected:string|null; selectedEdge:string|null;
  onSelect:(id:string|null)=>void; onSelectEdge:(id:string|null)=>void;
  direction:Direction; setDirection:(v:Direction)=>void; full:boolean;setFull:(v:boolean)=>void;
  isolate:boolean;traceMode:TraceMode;leftOpen:boolean;rightOpen:boolean;toggleLeft:()=>void;toggleRight:()=>void;
};

function Canvas(props:Props){
  const {filters,title,focusControls,nodes:semanticNodes,relations,selected,selectedEdge,onSelect,onSelectEdge,direction,setDirection,full,setFull,isolate,traceMode,leftOpen,rightOpen,toggleLeft,toggleRight}=props;
  const rf=useReactFlow<FlowNode,FlowEdge>();
  const [layout,setLayout]=useState<Layout|null>(null);
  const [busy,setBusy]=useState(true);
  const [error,setError]=useState<string|null>(null);
  const [labels,setLabels]=useState(true);
  const [densityPreference,setDensityPreference]=useState<DensityPreference>("detailed");
  const density:Density=densityPreference==="auto"?(semanticNodes.length>14?"compact":"detailed"):densityPreference;
  const [revision,setRevision]=useState(0);
  const [nodes,setNodes,onNodesChange]=useNodesState<FlowNode>([]);
  const layoutRef=useRef<Layout|null>(null);
  const viewportRef=useRef<HTMLDivElement>(null);
  const fitLayout=useCallback((l:Layout|null=layoutRef.current,duration=180)=>{
    const viewport=viewportRef.current;
    if(!l?.nodes.length||!viewport||!rf.viewportInitialized)return;
    const xs=l.nodes.flatMap(n=>[n.x,n.x+n.width]);const ys=l.nodes.flatMap(n=>[n.y,n.y+n.height]);
    for(const edge of l.edges)for(const point of edge.points){xs.push(point.x);ys.push(point.y)}
    const x=Math.min(...xs),y=Math.min(...ys),width=Math.max(...xs)-x,height=Math.max(...ys)-y;
    const workspace=viewport.closest(".atlas-workspace");
    const bounds=viewport.getBoundingClientRect();
    const left=workspace?.querySelector(".atlas-controls")?.getBoundingClientRect();
    const right=workspace?.querySelector(".atlas-inspector")?.getBoundingClientRect();
    const dock=workspace?.querySelector(".atlas-dock-stack")?.getBoundingClientRect();
    let lp=left?.width?Math.max(28,left.right-bounds.left+22):28;
    let rp=right?.width?Math.max(28,bounds.right-right.left+22):28;
    if(bounds.width-lp-rp<280){lp=28;rp=28;}
    const search=workspace?.querySelector(".atlas-search-trigger")?.getBoundingClientRect();
    const tp=Math.max(24,search?.height?search.bottom-bounds.top+12:24);
    const minimap=workspace?.querySelector(".react-flow__minimap")?.getBoundingClientRect();
    const bp=Math.max(32,dock?.height?bounds.bottom-dock.top+16:32,minimap?.height?bounds.bottom-minimap.top+12:32);
    const view=getViewportForBounds({x,y,width,height},viewport.clientWidth,viewport.clientHeight,.045,1,{left:lp,right:rp,top:tp,bottom:bp});
    rf.setViewport(view,{duration});
  },[rf]);
  const [manual,setManual]=useState(false);
  const version=useRef(0);
  const traced=useMemo(()=>new Set((selected?traceEdges(relations,selected,traceMode):relations.filter(e=>e.id===selectedEdge)).map(e=>e.id)),[relations,selected,selectedEdge,traceMode]);
  const connected=useMemo(()=>new Set(relations.filter(e=>traced.has(e.id)).flatMap(e=>[e.from,e.to])),[relations,traced]);

  useEffect(()=>{
    const token=++version.current;
    let cancelled=false;
    setBusy(true);setError(null);
    autoLayout(semanticNodes,relations,direction,density).then(next=>{
      if(cancelled||token!==version.current)return;
      layoutRef.current=next;setLayout(next);setManual(false);
      setNodes(next.nodes.map(n=>({id:n.id,type:"atlasCard",position:{x:n.x,y:n.y},data:{item:n,active:false,muted:false,density},width:n.width,height:n.height,draggable:true,connectable:false,selectable:true})));
      setBusy(false);
      // Fit the complete known geometry, including routed detours, rather than
      // racing React Flow measurement while the new handles mount.
      requestAnimationFrame(()=>requestAnimationFrame(()=>{if(!cancelled&&token===version.current)fitLayout(next)}));
    }).catch(err=>{if(!cancelled){setError(String(err));setBusy(false)}});
    return()=>{cancelled=true};
  },[semanticNodes,relations,direction,density,revision,fitLayout,setNodes]);

  const renderedNodes=useMemo(()=>nodes.map(n=>({...n,selected:n.id===selected,data:{...n.data,active:n.id===selected,muted:isolate&&(!!selected||!!selectedEdge)&&n.id!==selected&&!connected.has(n.id)}})),[nodes,selected,selectedEdge,isolate,connected]);
  const splines=useMemo(()=>layout?smoothLayoutRoutes(layout):new Map<string,SplineRoute>(),[layout]);
  const edges:FlowEdge[]=useMemo(()=>layout?.edges.map(e=>{
    const active=traced.has(e.id);
    return {id:e.id,source:e.from,target:e.to,sourceHandle:e.sourcePort,targetHandle:e.targetPort,type:"atlasRelation",
      data:{route:e,spline:splines.get(e.id)!,active,muted:isolate&&(!!selected||!!selectedEdge)&&!active,showLabel:labels,onPick:onSelectEdge},selected:e.id===selectedEdge,
      selectable:true,focusable:true,deletable:false,zIndex:active?10:0};
  })??[],[layout,splines,selected,selectedEdge,isolate,labels,onSelectEdge,traced]);
  const finishDrag=useCallback((_event:unknown,node:FlowNode,moved:FlowNode[])=>{
    const old=layoutRef.current;if(!old)return;
    const positions=new Map(rf.getNodes().map(n=>[n.id,n.position]));
    for(const n of moved??[])positions.set(n.id,n.position);
    positions.set(node.id,node.position);
    const next=reroute(old,positions);
    layoutRef.current=next;setLayout(next);setManual(true);
    // Synchronize model data without touching the dragged position or viewport.
    const map=new Map(next.nodes.map(n=>[n.id,n]));
    setNodes(ns=>ns.map(n=>({...n,position:positions.get(n.id)??n.position,data:{...n.data,item:map.get(n.id)!}})));
  },[rf,setNodes]);
  const center=()=>{
    const n=rf.getNode(selected??"");const viewport=viewportRef.current;
    if(!n||!viewport)return;
    const bounds=viewport.getBoundingClientRect(),workspace=viewport.closest(".atlas-workspace");
    const left=workspace?.querySelector(".atlas-controls")?.getBoundingClientRect(),right=workspace?.querySelector(".atlas-inspector")?.getBoundingClientRect();
    const l=left?.width?left.right-bounds.left:0,r=right?.width?bounds.right-right.left:0;
    const zoom=Math.max(.85,rf.getZoom());
    const offset=bounds.width-l-r>280?(l-r)/2:0;
    rf.setCenter(n.position.x+(n.width??242)/2-offset/zoom,n.position.y+(n.height??94)/2,{zoom,duration:220});
  };
  const quality=layout?.quality;

  return <>
    <Toolbar filters={filters} title={title} focusControls={focusControls} direction={direction} setDirection={setDirection} densityPreference={densityPreference} setDensityPreference={setDensityPreference} relayout={()=>setRevision(v=>v+1)} fit={()=>fitLayout(layoutRef.current,250)} focusSelection={center} full={full} setFull={setFull} busy={busy} labels={labels} setLabels={setLabels} hasSelected={!!selected&&nodes.some(n=>n.id===selected)} leftOpen={leftOpen} rightOpen={rightOpen} toggleLeft={toggleLeft} toggleRight={toggleRight}/>
    <div ref={viewportRef} className="atlas-flow-viewport" data-density={density} data-layout-status={busy?"layout":error?"error":"ready"} data-manual-layout={manual?"true":"false"} data-shared-tracks={quality?.overlappingPairs} data-crossings={quality?.crossings} data-card-intersections={quality?.obstacleHits}>
      <ReactFlow<FlowNode,FlowEdge>
        nodes={renderedNodes} edges={edges} nodeTypes={nodeTypes} edgeTypes={edgeTypes}
        onNodesChange={onNodesChange}
        onNodeClick={(_,n)=>{onSelect(n.id);onSelectEdge(null)}}
        onEdgeClick={(_,e)=>{onSelect(null);onSelectEdge(e.id)}}
        onPaneClick={()=>{onSelect(null);onSelectEdge(null)}}
        onNodeDragStop={finishDrag}
        onSelectionDragStop={(_,ns)=>{if(ns[0])finishDrag(null,ns[0],ns)}}
        nodesConnectable={false} edgesReconnectable={false} nodesDraggable
        deleteKeyCode={null} multiSelectionKeyCode={null} selectionKeyCode={null}
        minZoom={.045} maxZoom={2.5} fitViewOptions={{padding:"28px",maxZoom:1}}
        panOnDrag zoomOnScroll zoomOnPinch zoomOnDoubleClick={false}
        onlyRenderVisibleElements={false} elevateEdgesOnSelect elevateNodesOnSelect
        proOptions={{hideAttribution:false}}>
        <Background variant={BackgroundVariant.Dots} gap={22} size={1.1} color="var(--line)"/>
        {semanticNodes.length>14&&<MiniMap<FlowNode> pannable zoomable nodeColor={n=>kindColors[n.data.item.kind]??"var(--node-fn)"} nodeStrokeWidth={1} nodeBorderRadius={4}
          maskColor="color-mix(in srgb,var(--canvas) 72%,transparent)" maskStrokeColor="var(--primary)" maskStrokeWidth={1.5} ariaLabel="Graph minimap"/>}
      </ReactFlow>
      {busy&&<div className="atlas-layout-notice">Arranging graph…</div>}
      {error&&<div className="atlas-layout-notice" role="alert">Unable to arrange the graph. Try recalculating the layout.</div>}
      {!busy&&!error&&!nodes.length&&<div className="atlas-layout-notice">No nodes match the current filters.</div>}
    </div>
  </>;
}

export function FlowCanvas(props:Props){return <ReactFlowProvider><Canvas {...props}/></ReactFlowProvider>}
