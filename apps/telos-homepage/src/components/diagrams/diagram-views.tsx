import { Fragment, useId, useState, useMemo } from "react";
import { ArrowDown, ArrowRight, Check, ChevronDown, CircleMinus, GitMerge, Minus, X } from "lucide-react";
import { relationLabels, type DiagramModel, type DiagramTree, type DiagramRankedNode } from "@/lib/diagram-model";
import { CoordinateMap,DeclarationMap,DispatchResolution,AuthorityBoundary,Derivation,EvaluationPhases,StorageGraph } from "./views/semantic-views";
import { orderedRanks,traceEdges } from "./layout/graph-layout";
import {documentRelationStyle} from "@/lib/semantic-graph/relations";
import {smoothLayoutRoutes} from "@/lib/semantic-graph/splines";
import {RelationMarker} from "../semantic-graph/relation-markers";
import {measure} from "@/lib/semantic-graph/geometry";
import {routeGraph,routePath} from "./layout/obstacle-router";
import { useDiagramSelection } from "./core/selection";
import { SemanticCard, Relation } from "./primitives";
import { SequenceDiagram, StateMachineDiagram, StructuralLanesDiagram } from "./advanced-diagram-views";

type Body<K extends DiagramModel["kind"]> = Extract<DiagramModel, { kind: K }>["body"];

export function GroupDiagram({ body, anatomy }: { body: Body<"organization-map" | "anatomy">; anatomy: boolean }) {
  return <div className={anatomy ? "doc-diagram-anatomy" : "doc-diagram-groups"}>
    {body.groups.map(group => <section key={group.label} className="doc-diagram-group" data-tone={group.kind ?? "neutral"}>
      <header><div className="doc-diagram-group-heading"><strong>{group.label}</strong>{!anatomy && <span className="doc-diagram-count">{group.members.length}</span>}</div>{group.detail && <span>{group.detail}</span>}</header>
      <div className="doc-diagram-members">{group.members.map((card,i) => <SemanticCard key={i} card={card}/>)}</div>
    </section>)}
  </div>;
}

function TreeBranch({ node }: { node: DiagramTree }) {
  const [expanded, setExpanded] = useState(true);
  const hasChildren = Boolean(node.children?.length);
  return <li data-branch={hasChildren ? "parent" : "leaf"}>
    <div className="doc-diagram-tree-row">
      {hasChildren ? <button className="doc-diagram-tree-toggle" type="button" aria-label={(expanded ? "Collapse " : "Expand ") + node.label} aria-expanded={expanded} onClick={()=>setExpanded(v=>!v)}><ChevronDown size={14} style={{transform:expanded?"none":"rotate(-90deg)"}}/></button> : <span className="doc-diagram-tree-leaf" aria-hidden="true"/>}
      <SemanticCard card={node} element={node.id}/>
      {hasChildren && !expanded && <span className="doc-diagram-count">{node.children!.length} branches</span>}
    </div>
    {hasChildren && expanded && <ul>{node.children!.map(child => <TreeBranch key={child.id} node={child}/>)}</ul>}
  </li>;
}

export function HierarchyDiagram({ body }: { body: Body<"hierarchy"> }) {
  const branches=body.root.children??[];
  return <div className="doc-diagram-hierarchy">
    <span className="doc-diagram-note">{body.edge_label}</span>
    <div className="doc-diagram-tree-root"><SemanticCard card={body.root} element={body.root.id}/></div>
    {branches.length>0 && <div className="doc-diagram-tree-branches" style={{"--branch-count":branches.length} as React.CSSProperties}>
      {branches.map(branch=><ul className="doc-diagram-tree" key={branch.id}><TreeBranch node={branch}/></ul>)}
    </div>}
  </div>;
}

export function ParallelHierarchyDiagram({ body }: { body: Body<"parallel-hierarchy"> }) {
  return <div className="doc-diagram-parallel">
    <div className="doc-diagram-pair"><strong>{body.left_label}</strong><span/><strong>{body.right_label}</strong></div>
    {body.pairs.map((pair,i) => <Fragment key={i}>
      {i > 0 && <div className="doc-diagram-pair"><Relation kind="superclass" direction="up"/><span/><Relation kind="superclass" direction="up"/></div>}
      <div className="doc-diagram-pair"><SemanticCard card={pair.left}/><Relation kind={body.horizontal_relation}/><SemanticCard card={pair.right}/></div>
    </Fragment>)}
    {body.closure && <div className="doc-diagram-closure"><span className="doc-diagram-note">Root continuation · child to parent</span><div>{body.closure.map((label,i) => <Fragment key={i}>{i>0 && <Relation kind="superclass"/>}<SemanticCard card={{label}}/></Fragment>)}</div></div>}
  </div>;
}

export function PipelineDiagram({ body }: { body: Body<"pipeline"> }) {
  return <div className="doc-diagram-pipeline" data-stage-count={body.stages.length}>
    {body.stages.map((stage,i) => <Fragment key={i}>
      {i > 0 && <div className="doc-diagram-join doc-diagram-pipeline-join" data-join={body.connections[i-1].kind}>
        <ArrowDown size={18} className="doc-diagram-join-vertical" aria-hidden="true"/><ArrowRight size={18} className="doc-diagram-join-horizontal" aria-hidden="true"/>
        <span className="doc-diagram-join-label">{({ equal: "==", mismatch: "≠", illustrative: "→" })[body.connections[i-1].kind]}</span>
        <span className="doc-diagram-join-description">{({ equal: "Matching ports", mismatch: "Incompatible ports", illustrative: "Illustrative connection" })[body.connections[i-1].kind]}</span>
      </div>}
      <section className="doc-diagram-stage" data-tone={stage.kind??"neutral"}>
        <div className="doc-diagram-stage-heading"><span>Stage {String(i+1).padStart(2,"0")}</span><SemanticCard card={stage}/></div>
        <div className="doc-diagram-stage-ports"><div className="doc-diagram-port"><span><i aria-hidden="true"/> Input</span><strong>{stage.input}</strong></div><div className="doc-diagram-port"><span><i aria-hidden="true"/> Output</span><strong>{stage.output}</strong></div></div>
      </section>
    </Fragment>)}
  </div>;
}

const stateIcons = { selected: Check, rejected: X, conditional: CircleMinus, neutral: Minus };

export function MatrixDiagram({ body }: { body: Body<"matrix"> }) {
  const states=[...new Set(body.rows.flatMap(row=>row.cells.map(cell=>cell.status??"neutral")))].filter(state=>state!=="neutral");
  return <div className="doc-diagram-matrix">
    <div className="doc-diagram-matrix-axes"><span>{body.row_axis}</span><ArrowRight size={13} aria-hidden="true"/><span>{body.column_axis}</span></div>
    <div className="doc-diagram-matrix-table"><table aria-label={body.row_axis + " by " + body.column_axis}>
      <thead><tr><th scope="col">{body.row_axis}</th>{body.columns.map(col => <th scope="col" key={col}>{col}</th>)}</tr></thead>
      <tbody>{body.rows.map(row => <tr key={row.label}><th scope="row">{row.label}</th>{row.cells.map((cell,i) => {
        const state=cell.status??"neutral", Icon=stateIcons[state];
        return <td key={i} data-state={state}><div className="doc-diagram-cell" data-state={state}><span>{cell.label}</span>{state!=="neutral" && <small><Icon size={11} aria-hidden="true"/>{state}</small>}</div></td>;
      })}</tr>)}</tbody>
    </table></div>
    {states.length>0 && <div className="doc-diagram-matrix-legend" aria-label="Cell states">{states.map(state=>{const Icon=stateIcons[state];return <span key={state} data-state={state}><Icon size={12} aria-hidden="true"/>{state}</span>})}</div>}
  </div>;
}

export function CompositionDiagram({ body }: { body: Body<"composition"> }) {
  const origins = new Map(body.inputs.map((x,i)=>[x.id,{input:x,index:i}]));
  const [active,setActive]=useState<string|null>(null);
  const choose=(id:string)=>setActive(prev=>prev===id?null:id);
  return <div className="doc-diagram-composition">
    <div className="doc-diagram-section-label">Input fragments <span>{body.inputs.length}</span></div>
    <div className="doc-diagram-inputs">{body.inputs.map((input,i) => <section key={input.id} data-tone={input.kind ?? "neutral"} data-origin={i} data-dimmed={active!==null&&active!==input.id} className="doc-diagram-group">
      <header><button type="button" className="doc-diagram-origin-button" aria-pressed={active===input.id} title={"Highlight members from "+input.label} onClick={()=>choose(input.id)}><span className="doc-diagram-origin-tag">{i+1}</span><strong>{input.label}</strong></button></header>
      <div className="doc-diagram-field-list">{input.members.map(member => <span key={member}>{member}</span>)}</div>
    </section>)}</div>
    <div className="doc-diagram-join doc-diagram-merge"><GitMerge size={19} aria-hidden="true"/><span>Expand into a flat shape</span></div>
    <div className="doc-diagram-section-label">Composed result <span>{body.result.members.length} members</span></div>
    <section className="doc-diagram-group doc-diagram-result" data-tone="shape"><header><strong>{body.result.label}</strong></header><div className="doc-diagram-field-list">{body.result.members.map(member => {
      const origin=origins.get(member.from)!;
      return <div key={member.label} data-origin={origin.index} data-dimmed={active!==null&&active!==member.from}><span>{member.label}</span><button className="doc-diagram-origin-button" aria-pressed={active===member.from} type="button" onClick={()=>choose(member.from)}><span className="doc-diagram-origin-tag">{origin.index+1}</span><small>{origin.input.label}</small></button></div>;
    })}</div></section>
    <span className="doc-diagram-note">Select a fragment to trace its members through the result.</span>
  </div>;
}

// Readable cards and explicit ports; no graph-library runtime required.
export function RelationGraphDiagram({ body }: { body: Body<"relation-graph"> }) {
  const markerId = useId().replace(/:/g,"");
  const {active,select:setActive}=useDiagramSelection();
  const [focusMode,setFocusMode]=useState<"direct"|"upstream"|"downstream"|"both">("direct");
  const [edgeKind,setEdgeKind]=useState("all");
  const [routing,setRouting]=useState<"curved"|"orthogonal">("orthogonal");
  const levels = orderedRanks(body.nodes,body.relations);
  const cardWidth=188, gap=56, rankGap=88, pad=42;
  const maxCount=Math.max(...levels.map(l=>l.length));
  const width=maxCount*cardWidth+Math.max(0,maxCount-1)*gap+pad*2;
  const positions = new Map<string,{node:DiagramRankedNode;x:number;y:number;h:number}>();
  let y=pad;
  for(const level of levels){
    const h=Math.max(...level.map(n=>Math.max(66,46+Math.ceil(n.label.length/21)*19+(n.detail?Math.ceil(n.detail.length/25)*17+4:0))));
    const rowWidth=level.length*cardWidth+(level.length-1)*gap;
    level.forEach((node,i)=>positions.set(node.id,{node,x:(width-rowWidth)/2+i*(cardWidth+gap),y,h}));
    y+=h+rankGap;
  }
  const height=y-rankGap+pad;
  const relationKinds=[...new Set(body.relations.map(e=>e.kind))];
  const availableEdges=body.relations.filter(e=>edgeKind==="all"||e.kind===edgeKind);
  const relatedEdges=active?traceEdges(availableEdges,active,focusMode):availableEdges;
  const visibleNodes=new Set(relatedEdges.flatMap(e=>[e.from,e.to]));
  if(active)visibleNodes.add(active);
  const connected=(id:string)=>(active===null&&edgeKind==="all")||visibleNodes.has(id);
  const toggle=(id:string)=>setActive(active===id?null:id);
  const geometry=useMemo(()=>routeGraph([...positions.values()].map(p=>({id:p.node.id,x:p.x,y:p.y,width:cardWidth,height:p.h})),body.relations.map((e,i)=>({id:String(i),from:e.from,to:e.to,label:relationLabels[e.kind]})),width,height),[body,width,height]);
  const rects=useMemo(()=>[...positions.values()].map(p=>({id:p.node.id,x:p.x,y:p.y,width:cardWidth,height:p.h})),[body,width,height]);
  const splines=useMemo(()=>smoothLayoutRoutes({nodes:rects,edges:geometry.routes},24),[rects,geometry]);
  const quality=useMemo(()=>measure(rects,body.relations.map((e,i)=>({...e,points:geometry.routes[i].points}))),[rects,geometry,body]);
  return <div className="doc-diagram-graph" data-card-intersections={quality.obstacleHits} data-shared-tracks={quality.overlappingPairs} data-crossings={quality.crossings}>
    <div className="doc-graph-controls"><label>Relations <select aria-label="Filter relations" value={edgeKind} onChange={e=>setEdgeKind(e.target.value)}><option value="all">All relations</option>{relationKinds.map(kind=><option key={kind} value={kind}>{relationLabels[kind]}</option>)}</select></label><label>Trace <select aria-label="Relationship focus mode" value={focusMode} onChange={e=>setFocusMode(e.target.value as typeof focusMode)}><option value="direct">Direct</option><option value="upstream">Incoming paths</option><option value="downstream">Outgoing paths</option><option value="both">Both directions</option></select></label><label>Edges <select aria-label="Graph edge routing" value={routing} onChange={e=>setRouting(e.target.value as typeof routing)}><option value="orthogonal">Orthogonal</option><option value="curved">Rounded</option></select></label></div>
    <div className="doc-diagram-graph-viewport">
      <div className="doc-diagram-graph-canvas" style={{width,height}}>
        <svg width={width} height={height} aria-hidden="true" className="doc-diagram-edges">
          {relationKinds.filter(kind=>kind!=="equality").map(kind=><RelationMarker key={kind} id={markerId+"-"+kind} style={documentRelationStyle(kind)} background="var(--diagram-canvas)"/>)}
          {body.relations.map((edge,i)=>{
            const route=geometry.routes[i],d=routing==="curved"?splines.get(route.id)!.path:routePath(route.points);
            const style=documentRelationStyle(edge.kind);
            const label=relationLabels[edge.kind],labelWidth=route.labelWidth;
            const focus=relatedEdges.includes(edge);
            return <g key={i} data-relation={edge.kind} data-head={style.head} style={{"--diagram-accent":style.color} as React.CSSProperties} data-from={edge.from} data-to={edge.to} data-dimmed={!focus}>
              <path className="doc-diagram-edge" style={{stroke:style.color,strokeDasharray:style.dash??"none"}} data-route={JSON.stringify(route.points)} d={d} markerEnd={edge.kind==="equality"?undefined:"url(#"+markerId+"-"+edge.kind+")"}/>
              {route.label&&<g transform={"translate("+route.label.x+" "+route.label.y+")"}><rect className="doc-diagram-edge-pill" x={-labelWidth/2} y={-10} width={labelWidth} height={20} rx={5}/><text y={4} textAnchor="middle" className="doc-diagram-edge-label">{label}</text></g>}
            </g>;
          })}
        </svg>
        {[...positions.values()].map(({node,x,y,h})=><div key={node.id} data-node-id={node.id} className="doc-diagram-graph-node" style={{left:x,top:y,width:cardWidth,height:h}} data-tone={node.kind??"neutral"} data-dimmed={!connected(node.id)} data-active={active===node.id}><SemanticCard card={node}/><button type="button" aria-pressed={active===node.id} aria-label={"Focus relationships of "+node.label} onClick={()=>toggle(node.id)}/></div>)}
      </div>
    </div>
    <div className="doc-diagram-graph-footer">
      <div className="doc-diagram-section-label">{active ? positions.get(active)!.node.label : "Relationships"} <span>{relatedEdges.length}</span>{active && <button type="button" onClick={()=>setActive(null)} className="doc-diagram-reset">Clear focus <X size={12}/></button>}</div>
      <div className="doc-diagram-legend" aria-label="Relationships">{relatedEdges.map((edge,i)=><div key={i} data-relation={edge.kind}><span>{positions.get(edge.from)!.node.label}</span><span className="doc-diagram-legend-relation">{relationLabels[edge.kind]} {edge.kind==="equality"?"":"→"}</span><span>{positions.get(edge.to)!.node.label}</span></div>)}</div>
      {!active && <span className="doc-diagram-note">Select a node to trace its relationships. Choose incoming or outgoing paths for transitive exploration.</span>}
    </div>
  </div>;
}

export function DiagramView({ model }: { model: DiagramModel }) {
  switch(model.kind){
    case "coordinate-map":return <CoordinateMap body={model.body}/>;
    case "declaration-map":return <DeclarationMap body={model.body}/>;
    case "dispatch-resolution":return <DispatchResolution body={model.body}/>;
    case "authority-boundary":return <AuthorityBoundary body={model.body}/>;
    case "derivation":return <Derivation body={model.body}/>;
    case "evaluation-phases":return <EvaluationPhases body={model.body}/>;
    case "storage-graph":return <StorageGraph body={model.body}/>;
    case "organization-map": case "anatomy": return <GroupDiagram body={model.body} anatomy={model.kind==="anatomy"}/>;
    case "hierarchy": return <HierarchyDiagram body={model.body}/>;
    case "parallel-hierarchy": return <ParallelHierarchyDiagram body={model.body}/>;
    case "relation-graph": return <RelationGraphDiagram body={model.body}/>;
    case "pipeline": return <PipelineDiagram body={model.body}/>;
    case "matrix": return <MatrixDiagram body={model.body}/>;
    case "composition": return <CompositionDiagram body={model.body}/>;
    case "sequence": return <SequenceDiagram body={model.body}/>;
    case "state-machine": return <StateMachineDiagram body={model.body}/>;
    case "type-lattice": return <div className="doc-diagram-lattice"><div className="doc-diagram-lattice-key"><span>More general types ↑</span><span>More specific types ↓</span></div><RelationGraphDiagram body={model.body}/><span className="doc-diagram-note">Selected subtype relations only. Omitted edges do not imply non-subtyping.</span></div>;
    case "structural-lanes": return <StructuralLanesDiagram body={model.body}/>;
  }
}
