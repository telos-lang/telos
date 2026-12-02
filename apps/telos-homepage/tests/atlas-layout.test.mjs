import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {autoLayout,relationId,reroute} from "../src/lib/atlas/layout.ts";

import {inAtlasRegion,UNIFIED_TOWER} from "../src/lib/atlas/regions.ts";

const atlas=JSON.parse(readFileSync("content/atlas/core.json","utf8"));
const relations=atlas.edges.map((e,i)=>({...e,id:relationId(e,i)}));
const nominal=atlas.nodes.filter(n=>n.group==="Nominal tower");
const nominalIds=new Set(nominal.map(n=>n.id));
const treeEdges=relations.filter(e=>nominalIds.has(e.from)&&nominalIds.has(e.to));
const dimensions=["DOWN","RIGHT"];
const check=(layout,nodes,edges)=>{
  assert.equal(layout.nodes.length,nodes.length);
  assert.equal(layout.edges.length,edges.length);
  const byId=new Map(layout.nodes.map(n=>[n.id,n]));
  const used=new Set();
  for(const edge of layout.edges){
    const original=edges.find(e=>e.id===edge.id);
    assert.equal(edge.from,original.from);
    assert.equal(edge.to,original.to);
    assert.equal(edge.kind,original.kind);
    assert.equal(edge.source,original.source);
    const a=byId.get(edge.from).ports.find(p=>p.id===edge.sourcePort);
    const b=byId.get(edge.to).ports.find(p=>p.id===edge.targetPort);
    assert.equal(a.role,"source");assert.equal(b.role,"target");
    for(const p of [a,b]){assert(!used.has(p.id));used.add(p.id)}
    assert(edge.points.length>=2);
    for(let i=1;i<edge.points.length;i++){
      const a=edge.points[i-1],b=edge.points[i];
      assert(Number.isFinite(a.x)&&Number.isFinite(a.y));
      assert(Math.abs(a.x-b.x)<.1||Math.abs(a.y-b.y)<.1,"non-orthogonal segment "+edge.id);
    }
  }
  for(let i=0;i<layout.nodes.length;i++){
    const a=layout.nodes[i];
    for(const b of layout.nodes.slice(i+1))assert(a.x+a.width<=b.x+.1||b.x+b.width<=a.x+.1||a.y+a.height<=b.y+.1||b.y+b.height<=a.y+.1,"overlapping cards");
  }
  assert.equal(layout.quality.overlappingPairs,0,"shared track");
  assert.equal(layout.quality.obstacleHits,0,"edge crosses unrelated card");
};
for(const direction of dimensions){
 test("nominal tower: independent ports and crossing-free "+direction,async()=>{
   const layout=await autoLayout(nominal,treeEdges,direction);
   check(layout,nominal,treeEdges);
   assert.equal(layout.quality.crossings,0);
   const nodes=new Map(layout.nodes.map(n=>[n.id,n]));
   for(const e of treeEdges)assert(direction==="DOWN"?nodes.get(e.from).y>nodes.get(e.to).y:nodes.get(e.from).x>nodes.get(e.to).x);
 });
 test("full atlas: no coincident tracks or card intersections "+direction,async()=>{
   const layout=await autoLayout(atlas.nodes,relations,direction);
   check(layout,atlas.nodes,relations);
 });
 test("dragging preserves placement and reroutes affected connections "+direction,async()=>{
   const layout=await autoLayout(nominal,treeEdges,direction);
   const moved=layout.nodes.find(n=>n.id==="data");
   const positions=new Map(layout.nodes.map(n=>[n.id,{x:n.x,y:n.y}]));
   const position={x:moved.x+77,y:moved.y+41};
   positions.set(moved.id,position);
   const next=reroute(layout,positions);
   for(const n of next.nodes){const expected=positions.get(n.id);assert.equal(n.x,expected.x);assert.equal(n.y,expected.y)}
   assert.equal(next.quality.overlappingPairs,0);
   assert.equal(next.quality.obstacleHits,0);
   assert(next.edges.some(e=>JSON.stringify(e.points)!==JSON.stringify(layout.edges.find(old=>old.id===e.id).points)));
 });
}
test("every semantic region uses its actual relation set",async()=>{
 for(const group of new Set(atlas.nodes.map(n=>n.group))){
   const ns=atlas.nodes.filter(n=>n.group===group);
   const ids=new Set(ns.map(n=>n.id));
   const edges=relations.filter(e=>ids.has(e.from)&&ids.has(e.to));
   check(await autoLayout(ns,edges,"DOWN"),ns,edges);
 }
});
test("parallel and reciprocal relationships are not collapsed",async()=>{
 const [a,b]=nominal;
 const edges=[
  {...relations[0],id:"parallel-1",from:a.id,to:b.id,kind:"conforms"},
  {...relations[0],id:"parallel-2",from:a.id,to:b.id,kind:"requires"},
  {...relations[0],id:"reciprocal",from:b.id,to:a.id,kind:"class-of"}
 ];
 const layout=await autoLayout([a,b],edges,"RIGHT");
 check(layout,[a,b],edges);
 assert.equal(new Set(layout.edges.map(e=>JSON.stringify(e.points))).size,3);
});

test("compact overview: smaller footprint, same semantic relations and independent tracks",async()=>{
  for(const direction of dimensions){
    for(const [nodes,edges] of [[nominal,treeEdges],[atlas.nodes,relations]]){
      const compact=await autoLayout(nodes,edges,direction,"compact");
      const detailed=await autoLayout(nodes,edges,direction,"detailed");
      check(compact,nodes,edges);
      const area=l=>Math.max(...l.nodes.map(n=>n.x+n.width))*Math.max(...l.nodes.map(n=>n.y+n.height));
      assert(area(compact)<area(detailed));
    }
  }
});

test("unified proper-type tower connects class and reification lattices without treating type families as proper types",async()=>{
 const ns=atlas.nodes.filter(n=>inAtlasRegion(n,UNIFIED_TOWER));
 const ids=new Set(ns.map(n=>n.id));
 const es=relations.filter(e=>ids.has(e.from)&&ids.has(e.to));
 for(const id of ["any","never","object","value","data","type","anyform","test-any","subtype-number","meta-any-bound","int-string","exact-42","kind","meta-any"])assert(ids.has(id),id);
 for(const id of ["typeform","testof","subtypeof","meta","narrow","dynamic"])assert(!ids.has(id),id);
 assert(es.some(e=>e.from==="meta-any-bound"&&e.to==="object"&&e.kind==="subtype"));
 assert(es.some(e=>e.from==="meta-number-bound"&&e.to==="test-number"&&e.kind==="subtype"));
 assert(es.some(e=>e.from==="never"&&e.kind==="bottom"));
 for(const direction of dimensions){
   const layout=await autoLayout(ns,es,direction,"compact");check(layout,ns,es);
   const byId=new Map(layout.nodes.map(n=>[n.id,n]));
   const root=byId.get("any"),bottom=byId.get("never");
   assert(direction==="DOWN"?bottom.y>root.y:bottom.x>root.x);
 }
});
test("hierarchy layer spacing exceeds sibling spacing",async()=>{
 for(const direction of dimensions)for(const density of ["compact","detailed"]){
   const layout=await autoLayout(nominal,treeEdges,direction,density);
   const byId=new Map(layout.nodes.map(n=>[n.id,n]));
   for(const e of treeEdges){
     const child=byId.get(e.from),parent=byId.get(e.to);
     const gap=direction==="DOWN"?child.y-(parent.y+parent.height):child.x-(parent.x+parent.width);
     assert(gap>= (density==="compact"?270:360)-.1,e.id+" gap "+gap);
   }
 }
});

// Even disconnected cards and dense sibling groups must respect the larger spacing.
test("minimum card separation in both orientations and densities",async()=>{
 for(const direction of dimensions)for(const density of ["compact","detailed"]){
   const min=density==="compact"?140:190;
   for(const [nodes,edges] of [[atlas.nodes,relations],[nominal.slice(0,5),[]]]){
     const l=await autoLayout(nodes,edges,direction,density);
     check(l,nodes,edges);
     for(let i=0;i<l.nodes.length;i++)for(const b of l.nodes.slice(i+1)){
       const a=l.nodes[i];
       const dx=Math.max(a.x-b.x-b.width,b.x-a.x-a.width,0);
       const dy=Math.max(a.y-b.y-b.height,b.y-a.y-a.height,0);
       assert(Math.hypot(dx,dy)>=min-.1,`${a.id} / ${b.id}: insufficient separation ${dx},${dy}`);
     }
   }
 }
});

test("parallel relationships reserve separate ports and routing lanes",async()=>{
 const [a,b]=nominal;
 const edges=Array.from({length:5},(_,i)=>({...relations[0],id:"spaced-"+i,from:a.id,to:b.id,kind:"conforms"}));
 for(const direction of dimensions){
   const l=await autoLayout([a,b],edges,direction,"detailed");check(l,[a,b],edges);
   const axis=direction==="DOWN"?"x":"y";
   for(const n of l.nodes){
     const ports=n.ports.map(p=>p[axis]).sort((a,b)=>a-b);
     for(let i=1;i<ports.length;i++)assert(ports[i]-ports[i-1]>=34-.1,"port spacing");
   }
 }
});
