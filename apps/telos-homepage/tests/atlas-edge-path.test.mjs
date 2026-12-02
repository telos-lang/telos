import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {roundedRoutePath,smoothLayoutRoutes,segmentBounds,pointOnSegment} from "../src/lib/atlas/edge-path.ts";
import {autoLayout,relationId,reroute} from "../src/lib/atlas/layout.ts";
import {inAtlasRegion,UNIFIED_TOWER} from "../src/lib/atlas/regions.ts";

const points=(...pairs)=>pairs.map(([x,y])=>({x,y}));
const edge=(id,ps)=>({id,from:id+"a",to:id+"b",points:ps});
const layout=(edges,nodes=[])=>({edges,nodes,quality:{}});
const intersects=(a,b,pad=0)=>a.left<=b.right+pad&&a.right>=b.left-pad&&a.top<=b.bottom+pad&&a.bottom>=b.top-pad;
test("smooth cubic preserves route endpoints and tangents",()=>{
 const r=smoothLayoutRoutes(layout([edge("a",points([0,0],[140,0],[140,140]))])).get("a");
 assert.match(r.path,/ C /);
 assert.deepEqual(r.segments[0].a,{x:0,y:0});
 assert.deepEqual(r.segments.at(-1).b,{x:140,y:140});
 const c=r.segments.find(s=>s.kind==="cubic");
 assert.equal(c.a.y,c.c1.y);assert.equal(c.c2.x,c.b.x);
 assert.equal(c.a.x,76);assert.equal(c.b.y,64);
});
test("short segments clamp adjacent bend radii",()=>{
 const r=smoothLayoutRoutes(layout([edge("a",points([0,0],[40,0],[40,8],[80,8]))])).get("a");
 const cs=r.segments.filter(s=>s.kind==="cubic");
 assert.equal(cs.length,2);assert.deepEqual(cs[0].b,cs[1].a);
});
test("straight or degenerate routes stay finite and unrounded",()=>{
 assert.equal(roundedRoutePath([]),"");
 assert.equal(roundedRoutePath(points([0,0],[0,0],[20,0])),"M 0 0 L 20 0");
 assert.equal(roundedRoutePath(points([0,0],[20,0])),"M 0 0 L 20 0");
});
test("a nearby independent track constrains the bend radius",()=>{
 const r=smoothLayoutRoutes(layout([edge("a",points([0,0],[100,0],[100,100])),edge("b",points([72,15],[72,85]))])).get("a");
 const c=r.segments.find(s=>s.kind==="cubic");
 assert(c);assert(c.a.x>77);assert(c.a.x<100);
});
test("a card in the bend interior prevents an unsafe shortcut",()=>{
 const card={x:60,y:12,width:36,height:42};
 const r=smoothLayoutRoutes(layout([edge("a",points([0,0],[100,0],[100,100]))],[card])).get("a");
 for(const s of r.segments.filter(s=>s.kind==="cubic"))assert(!intersects(segmentBounds(s),{left:60,right:96,top:12,bottom:54},5));
});
const atlas=JSON.parse(readFileSync("content/atlas/core.json","utf8"));
const relations=atlas.edges.map((e,i)=>({...e,id:relationId(e,i)}));
function verify(l){
 const routes=smoothLayoutRoutes(l);
 let curves=0;
 for(const e of l.edges){
  const route=routes.get(e.id);
  assert.deepEqual(route.segments[0].a,e.points[0]);
  assert.deepEqual(route.segments.at(-1).b,e.points.at(-1));
  assert(route.segments.some(s=>Array.from({length:101},(_,i)=>pointOnSegment(s,i/100)).some(p=>Math.hypot(p.x-route.label.x,p.y-route.label.y)<1e-6)),"label must be on actual path");
  for(const segment of route.segments.filter(s=>s.kind==="cubic")){
   curves++;
   const box=segmentBounds(segment);
   for(const n of l.nodes)assert(!intersects(box,{left:n.x,right:n.x+n.width,top:n.y,bottom:n.y+n.height},5),"curve hull hits card");
   for(const other of l.edges.filter(x=>x.id!==e.id))for(const s of routes.get(other.id).segments)assert(!intersects(box,segmentBounds(s),5),"curve hull intersects another rendered track");
  }
 }
 assert(curves>0);
 return curves;
}
for(const direction of ["DOWN","RIGHT"])test("curved clearance in unified and full atlas: "+direction,async()=>{
 for(const region of [UNIFIED_TOWER,"all"]){
  const ns=atlas.nodes.filter(n=>inAtlasRegion(n,region));
  const ids=new Set(ns.map(n=>n.id));
  const l=await autoLayout(ns,relations.filter(e=>ids.has(e.from)&&ids.has(e.to)),direction,"compact");
  const count=verify(l);
  console.log(region,direction,count,"safe cubic bends");
  if(region===UNIFIED_TOWER){
   const n=l.nodes.find(n=>n.id==="data");
   verify(reroute(l,new Map([[n.id,{x:n.x+77,y:n.y+41}]])));
  }
 }
});
