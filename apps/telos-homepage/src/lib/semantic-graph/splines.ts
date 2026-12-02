import type {Point,GraphRect} from "./geometry.ts";
export type RouteGeometry={nodes:Pick<GraphRect,"x"|"y"|"width"|"height">[];edges:{id:string;points:Point[]}[]};

// Large, tangent-continuous bends, limited to the space reserved by the router.
export const EDGE_CORNER_RADIUS=64;
const CLEARANCE=5;
const KAPPA=0.5522847498307936;
type Bounds={left:number;right:number;top:number;bottom:number};
type Line={kind:"line";a:Point;b:Point};
type Cubic={kind:"cubic";a:Point;c1:Point;c2:Point;b:Point};
export type PathSegment=Line|Cubic;
export type SplineRoute={path:string;segments:PathSegment[];label:Point};
const at=(p:Point)=>p.x+" "+p.y;
const mix=(a:Point,b:Point,t:number):Point=>({x:a.x+(b.x-a.x)*t,y:a.y+(b.y-a.y)*t});
const dist=(a:Point,b:Point)=>Math.hypot(a.x-b.x,a.y-b.y);
function bounds(points:readonly Point[]):Bounds{
  return {left:Math.min(...points.map(p=>p.x)),right:Math.max(...points.map(p=>p.x)),top:Math.min(...points.map(p=>p.y)),bottom:Math.max(...points.map(p=>p.y))};
}
function overlaps(a:Bounds,b:Bounds,pad=0){
  return a.left<=b.right+pad&&a.right>=b.left-pad&&a.top<=b.bottom+pad&&a.bottom>=b.top-pad;
}
export function segmentBounds(s:PathSegment):Bounds{
  return bounds(s.kind==="line"?[s.a,s.b]:[s.a,s.c1,s.c2,s.b]);
}
export function pointOnSegment(s:PathSegment,t:number):Point{
  if(s.kind==="line")return mix(s.a,s.b,t);
  return mix(mix(mix(s.a,s.c1,t),mix(s.c1,s.c2,t),t),mix(mix(s.c1,s.c2,t),mix(s.c2,s.b,t),t),t);
}
function bend(a:Point,b:Point,c:Point,r:number):Cubic{
  const entry=mix(b,a,r/dist(a,b)),exit=mix(b,c,r/dist(b,c));
  return {kind:"cubic",a:entry,c1:mix(entry,b,KAPPA),c2:mix(exit,b,KAPPA),b:exit};
}
function renderRoute(points:readonly Point[],accept:(curve:Cubic)=>boolean,radius=EDGE_CORNER_RADIUS):SplineRoute{
  const segments:PathSegment[]=[];
  let cursor=points[0]??{x:0,y:0};
  const line=(b:Point)=>{if(dist(cursor,b)>1e-7)segments.push({kind:"line",a:cursor,b});cursor=b};
  for(let i=1;i<points.length-1;i++){
    const a=points[i-1],b=points[i],c=points[i+1];
    const before=dist(a,b),after=dist(b,c);
    const cross=(a.x-b.x)*(c.y-b.y)-(a.y-b.y)*(c.x-b.x);
    let r=Math.min(Math.max(0,radius),before/2,after/2);
    let curve:Cubic|undefined;
    if(Math.abs(cross)>1e-6)while(r>=2){
      const candidate=bend(a,b,c,r);
      if(accept(candidate)){curve=candidate;break}
      r*=.65;
    }
    if(!curve){line(b);continue}
    line(curve.a);segments.push(curve);cursor=curve.b;
  }
  if(points.length>1)line(points[points.length-1]);
  const path=points.length?"M "+at(points[0])+segments.map(s=>s.kind==="line"?" L "+at(s.b):" C "+at(s.c1)+" "+at(s.c2)+" "+at(s.b)).join(""):"";
  // Place labels on the actual rendered geometry, preferably a long straight track.
  const lines=segments.filter(s=>s.kind==="line");
  const horizontal=lines.filter(s=>Math.abs(s.a.y-s.b.y)<.1&&dist(s.a,s.b)>=100);
  const best=(horizontal.length?horizontal:lines.length?lines:segments).slice().sort((a,b)=>dist(b.a,b.b)-dist(a.a,a.b))[0];
  return {path,segments,label:best?pointOnSegment(best,.5):cursor};
}

// A cubic stays inside its control-point convex hull. Reserving that hull's
// bounding rectangle is conservative, but ensures smoothing does not introduce
// intersections with any other routed track, accepted bend, or node rectangle.
// Existing crossings on unchanged straight tracks are not claimed to disappear.
export function smoothLayoutRoutes(layout:RouteGeometry,radius=EDGE_CORNER_RADIUS):Map<string,SplineRoute>{
  const tracks=layout.edges.flatMap(e=>e.points.slice(1).map((p,i)=>({id:e.id,box:bounds([e.points[i],p])})));
  const cards=layout.nodes.map(n=>({left:n.x,top:n.y,right:n.x+n.width,bottom:n.y+n.height}));
  const accepted:{id:string;box:Bounds}[]=[];
  const result=new Map<string,SplineRoute>();
  for(const e of layout.edges){
    const route=renderRoute(e.points,curve=>{
      const box=segmentBounds(curve);
      if(cards.some(card=>overlaps(box,card,CLEARANCE)))return false;
      if(tracks.some(track=>track.id!==e.id&&overlaps(box,track.box,CLEARANCE)))return false;
      if(accepted.some(other=>other.id!==e.id&&overlaps(box,other.box,CLEARANCE)))return false;
      accepted.push({id:e.id,box});
      return true;
    },radius);
    result.set(e.id,route);
  }
  return result;
}

// Standalone path utility; the atlas itself uses smoothLayoutRoutes for clearance.
export function roundedRoutePath(points:readonly Point[],radius=EDGE_CORNER_RADIUS):string{
  return renderRoute(points,()=>true,radius).path;
}
