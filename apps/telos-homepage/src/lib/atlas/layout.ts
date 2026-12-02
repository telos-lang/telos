import ELK, {type ElkNode} from "elkjs/lib/elk.bundled.js";
import type {AtlasNode, AtlasEdge} from "../model";

export type Direction = "DOWN" | "RIGHT";
export type Density = "compact" | "detailed";
export type Side = "NORTH" | "SOUTH" | "WEST" | "EAST";
import type {Point} from "../semantic-graph/geometry.ts";
export type {Point} from "../semantic-graph/geometry.ts";
export type Relation = AtlasEdge & {id:string};
export type Port = Point & {id:string; side:Side; role:"source"|"target"};
export type PlacedNode = AtlasNode & Point & {width:number;height:number;ports:Port[]};
export type RoutedEdge = Relation & {sourcePort:string;targetPort:string;points:Point[]};
export type Layout = {nodes:PlacedNode[];edges:RoutedEdge[];quality:GraphQuality};
export {ATLAS_RELATIONS as RELATIONS} from "../semantic-graph/relations.ts";
export type {RelationStyle,RelationHead} from "../semantic-graph/relations.ts";
export const relationId=(edge:AtlasEdge,index:number)=>"relation:"+index+":"+edge.from+":"+edge.to+":"+edge.kind;
// Layout-space distances; layer gaps deliberately exceed lateral gaps.
export const ATLAS_SPACING = {
  compact: {siblings:140, layers:270},
  detailed: {siblings:190, layers:360},
} as const;
export const EDGE_SPACING={tracks:40, betweenLayers:48, ports:26, manualChannel:40, manualCard:32} as const;
const WIDTH=248, HEIGHT=106, PORT=8;
const elk=new ELK();
const opposite=(s:Side):Side=>({NORTH:"SOUTH",SOUTH:"NORTH",WEST:"EAST",EAST:"WEST"} as const)[s];
export {simplify,measure} from "../semantic-graph/geometry.ts";
import {close,same,simplify,segments,overlap,crossing,hits,measure,type Segment,type GraphQuality} from "../semantic-graph/geometry.ts";
async function layoutCandidate(nodes:AtlasNode[],relations:Relation[],direction:Direction,density:Density,placement:string,seed:number):Promise<Layout>{
  if(!nodes.length)return {nodes:[],edges:[],quality:measure([],[])};
  const compact=density==="compact";
  const spacing=ATLAS_SPACING[density];
  const forward:Side=direction==="DOWN"?"SOUTH":"EAST", back=opposite(forward);
  const portLists=new Map<string,Port[]>(nodes.map(n=>[n.id,[]]));
  const relationPorts=relations.map(e=>{
    // Place parents before children without changing the meaning or arrow direction.
    const reverse=["inherits","subtype","bottom","application-of","class-value","value-of"].includes(e.kind);
    const sourcePort=e.id+":from",targetPort=e.id+":to";
    portLists.get(e.from)!.push({id:sourcePort,side:reverse?back:forward,role:"source",x:0,y:0});
    portLists.get(e.to)!.push({id:targetPort,side:reverse?forward:back,role:"target",x:0,y:0});
    return {e,sourcePort,targetPort,reverse};
  });
  const graph:ElkNode={
    id:"atlas",
    layoutOptions:{
      "elk.algorithm":"layered","elk.direction":direction,"elk.edgeRouting":"ORTHOGONAL",
      "elk.separateConnectedComponents":"true",
      "elk.spacing.nodeNode":String(spacing.siblings),"elk.spacing.edgeEdge":String(EDGE_SPACING.tracks),"elk.spacing.edgeNode":String(Math.ceil(spacing.siblings/2)),
      "elk.spacing.componentComponent":String(spacing.siblings),
      "elk.spacing.portPort":String(EDGE_SPACING.ports),"elk.layered.spacing.nodeNodeBetweenLayers":String(spacing.layers),
      "elk.layered.spacing.edgeEdgeBetweenLayers":String(EDGE_SPACING.betweenLayers),"elk.layered.spacing.edgeNodeBetweenLayers":String(Math.ceil(spacing.siblings/2)),
      "elk.layered.mergeEdges":"false","elk.layered.crossingMinimization.strategy":"LAYER_SWEEP",
      "elk.layered.nodePlacement.strategy":placement,"elk.layered.cycleBreaking.strategy":"GREEDY",
      "elk.randomSeed":String(seed),"elk.layered.thoroughness":"14","elk.layered.crossingMinimization.greedySwitch.type":"TWO_SIDED",
      "elk.padding":"[top=30,left=30,bottom=30,right=30]"
    },
    children:nodes.map(n=>{
      const ports=portLists.get(n.id)!;
      const count=Math.max(0,...["NORTH","SOUTH","WEST","EAST"].map(s=>ports.filter(p=>p.side===s).length));
      const width=compact?Math.max(140,n.label.length*10+36):Math.max(WIDTH,n.label.length*10+36);
      const height=compact?62:HEIGHT;
      return {id:n.id,width:direction==="DOWN"?Math.max(width,32+count*(PORT+EDGE_SPACING.ports)):width,
        height:direction==="RIGHT"?Math.max(height,32+count*(PORT+EDGE_SPACING.ports)):height,
        layoutOptions:{"elk.portConstraints":"FIXED_SIDE","elk.portAlignment.default":"DISTRIBUTED"},
        ports:ports.map(p=>({id:p.id,width:PORT,height:PORT,layoutOptions:{"elk.port.side":p.side}}))};
    }),
    edges:relationPorts.map(({e,sourcePort,targetPort,reverse})=>({id:e.id,sources:[reverse?targetPort:sourcePort],targets:[reverse?sourcePort:targetPort]}))
  };
  const result=await elk.layout(graph);
  const base=new Map(nodes.map(n=>[n.id,n]));
  const placed:PlacedNode[]=(result.children??[]).map(n=>({
    ...base.get(n.id)!,x:n.x??0,y:n.y??0,width:n.width!,height:n.height!,
    ports:(n.ports??[]).map(p=>{
      const old=portLists.get(n.id)!.find(x=>x.id===p.id)!;
      return {...old,x:p.x!+p.width!/2,y:p.y!+p.height!/2};
    })
  }));
  const resultEdges=new Map((result.edges??[]).map(e=>[e.id,e]));
  const routed:RoutedEdge[]=relationPorts.map(({e,sourcePort,targetPort,reverse})=>{
    const sections=resultEdges.get(e.id)?.sections;
    if(!sections||sections.length!==1)throw Error("Expected one orthogonal section for "+e.id);
    const sec=sections[0];
    const points=[sec.startPoint,...(sec.bendPoints??[]),sec.endPoint];
    if(reverse)points.reverse();
    return {...e,sourcePort,targetPort,points:simplify(points)};
  });
  const quality=measure(placed,routed);
  // ELK usually separates lanes; the second pass explicitly penalizes shared segments
  // for any remaining congestion without changing the computed node arrangement.
  if(quality.overlappingPairs||quality.obstacleHits){
    const improved=reroute({nodes:placed,edges:routed,quality},new Map(placed.map(n=>[n.id,{x:n.x,y:n.y}])),true);
    if(improved.quality.obstacleHits<quality.obstacleHits||
      (improved.quality.obstacleHits===quality.obstacleHits&&improved.quality.sharedLength<quality.sharedLength))return improved;
  }
  return {nodes:placed,edges:routed,quality};
}

// Candidate selection is deterministic and lexicographic: separate tracks and
// avoid card intersections first, then minimize crossings, then bounding area.
export async function autoLayout(nodes:AtlasNode[],relations:Relation[],direction:Direction,density:Density="detailed"):Promise<Layout>{
  const area=(l:Layout)=>Math.max(0,...l.nodes.map(n=>n.x+n.width))*Math.max(0,...l.nodes.map(n=>n.y+n.height));
  const score=(l:Layout)=>[l.quality.obstacleHits,l.quality.sharedLength,l.quality.crossings,area(l)];
  const better=(a:Layout,b:Layout)=>{const x=score(a),y=score(b);for(let i=0;i<x.length;i++)if(x[i]!==y[i])return x[i]<y[i];return false};
  let best=await layoutCandidate(nodes,relations,direction,density,"NETWORK_SIMPLEX",1);
  // Larger or crossing-heavy views benefit from an alternate placement pass.
  // Do not spend extra time on small, already clean detail views.
  if(nodes.length>=20||best.quality.crossings||best.quality.overlappingPairs){
    for(const [placement,seed] of [["BRANDES_KOEPF",1],["NETWORK_SIMPLEX",7]] as const){
      const next=await layoutCandidate(nodes,relations,direction,density,placement,seed);
      if(better(next,best))best=next;
    }
  }
  return best;
}

function absolutePort(node:PlacedNode,id:string):{point:Point;side:Side}{
  const p=node.ports.find(p=>p.id===id)!;
  return {point:{x:node.x+p.x,y:node.y+p.y},side:p.side};
}
function step(p:Point,s:Side,n:number):Point{
  return {x:p.x+(s==="EAST"?n:s==="WEST"?-n:0),y:p.y+(s==="SOUTH"?n:s==="NORTH"?-n:0)};
}
// Penalize extended near-parallel runs, but not perpendicular crossings.
function parallelClearanceCost(a:Segment,b:Segment):number{
  const horizontal=close(a.a.y,a.b.y)&&close(b.a.y,b.b.y);
  const vertical=close(a.a.x,a.b.x)&&close(b.a.x,b.b.x);
  if(!horizontal&&!vertical)return 0;
  const along=horizontal?"x":"y",across=horizontal?"y":"x";
  const gap=Math.abs(a.a[across]-b.a[across]);
  if(gap>=EDGE_SPACING.tracks||gap<.1)return 0;
  const run=Math.min(Math.max(a.a[along],a.b[along]),Math.max(b.a[along],b.b[along]))-
    Math.max(Math.min(a.a[along],a.b[along]),Math.min(b.a[along],b.b[along]));
  return Math.max(0,run)*(1-gap/EDGE_SPACING.tracks)*3;
}
const manhattan=(a:Point,b:Point)=>Math.abs(a.x-b.x)+Math.abs(a.y-b.y);
const length=(p:Point[])=>segments(p).reduce((v,s)=>v+manhattan(s.a,s.b),0);

// Bounded orthogonal channel search. Keep valid ELK routes whenever possible;
// for a manual edit, recompute incident or obstructed edges using channels around
// all cards and occupied edge tracks. This is not a general planar graph solver.
function channelRoute(source:PlacedNode,target:PlacedNode,e:RoutedEdge,nodes:PlacedNode[],occupied:Segment[]):Point[]{
  const a=absolutePort(source,e.sourcePort),b=absolutePort(target,e.targetPort);
  const start=step(a.point,a.side,EDGE_SPACING.manualCard),end=step(b.point,b.side,EDGE_SPACING.manualCard);
  const xs=new Set<number>([start.x,end.x,(start.x+end.x)/2]),ys=new Set<number>([start.y,end.y,(start.y+end.y)/2]);
  for(const n of nodes){
    xs.add(n.x-EDGE_SPACING.manualCard);xs.add(n.x+n.width+EDGE_SPACING.manualCard);ys.add(n.y-EDGE_SPACING.manualCard);ys.add(n.y+n.height+EDGE_SPACING.manualCard);
  }
  for(const s of occupied){if(close(s.a.x,s.b.x)){xs.add(s.a.x-EDGE_SPACING.manualChannel);xs.add(s.a.x+EDGE_SPACING.manualChannel)}if(close(s.a.y,s.b.y)){ys.add(s.a.y-EDGE_SPACING.manualChannel);ys.add(s.a.y+EDGE_SPACING.manualChannel)}}
  const near=(values:Set<number>,a:number,b:number)=>[...values].sort((x,y)=>Math.abs(x-a)+Math.abs(x-b)-Math.abs(y-a)-Math.abs(y-b)||Math.abs(x-(a+b)/2)-Math.abs(y-(a+b)/2)).slice(0,90);
  const X=near(xs,start.x,end.x),Y=near(ys,start.y,end.y);
  let best:Point[]|undefined,bestCost=Infinity;
  function consider(inner:Point[]){
    const points=simplify([a.point,start,...inner,end,b.point]);
    if(points.length<2)return;
    const ss=segments(points);
    let cost=length(points)+Math.max(0,points.length-2)*18;
    if(cost>=bestCost)return;
    for(let i=0;i<ss.length;i++){
      const s=ss[i];
      // The two short port stubs are allowed inside their own border only.
      for(const n of nodes){
        if((i===0&&n.id===source.id)||(i===ss.length-1&&n.id===target.id))continue;
        if(hits(s,n,5)){cost+=100000;break}
      }
      if(cost>=bestCost)return;
      for(const old of occupied){
        const shared=overlap(s,old);
        if(shared>.1)cost+=2500+shared*20;
        else if(crossing(s,old))cost+=48;
        else cost+=parallelClearanceCost(s,old);
      }
      if(cost>=bestCost)return;
    }
    best=points;bestCost=cost;
  }
  consider([{x:end.x,y:start.y}]);consider([{x:start.x,y:end.y}]);
  for(const x of X)consider([{x,y:start.y},{x,y:end.y}]);
  for(const y of Y)consider([{x:start.x,y},{x:end.x,y}]);
  // Two independent outer channels handle obstacles that block simple doglegs.
  if(bestCost>=2500)for(const x of X.slice(0,24))for(const y of Y.slice(0,24)){
    consider([{x,y:start.y},{x,y},{x:end.x,y}]);
    consider([{x:start.x,y},{x,y},{x,y:end.y}]);
  }
  return best??simplify([a.point,start,{x:end.x,y:start.y},end,b.point]);
}

export function reroute(layout:Layout,positions:Map<string,Point>,all=false):Layout{
  const moved=new Set<string>();
  const nodes=layout.nodes.map(n=>{
    const p=positions.get(n.id)??n;
    if(!same(n,p))moved.add(n.id);
    return {...n,x:p.x,y:p.y};
  });
  const lookup=new Map(nodes.map(n=>[n.id,n]));
  const changed=layout.edges.filter(e=>all||moved.has(e.from)||moved.has(e.to)||nodes.some(n=>moved.has(n.id)&&segments(e.points).some(s=>hits(s,n,5))));
  const ids=new Set(changed.map(e=>e.id));
  const kept=layout.edges.filter(e=>!ids.has(e.id));
  const occupied=kept.flatMap(e=>segments(e.points));
  const updated=new Map<string,RoutedEdge>();
  for(const e of changed){
    const points=channelRoute(lookup.get(e.from)!,lookup.get(e.to)!,e,nodes,occupied);
    updated.set(e.id,{...e,points});occupied.push(...segments(points));
  }
  const edges=layout.edges.map(e=>updated.get(e.id)??e);
  return {nodes,edges,quality:measure(nodes,edges)};
}
