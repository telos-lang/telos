import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync,readdirSync} from "node:fs";
import {routeGraph,routePath,segmentHits} from "../src/components/diagrams/layout/obstacle-router.ts";
const rect=(id,x,y,width=150,height=60)=>({id,x,y,width,height});
const edge=(id,from,to,label=id)=>({id,from,to,label});
function check(nodes,links,layout){
 assert.equal(layout.routes.length,links.length);
 for(const [i,r] of layout.routes.entries()){
  const e=links[i];assert.equal(r.id,e.id);
  assert(r.points.length>=2);
  for(let k=1;k<r.points.length;k++){
   const a=r.points[k-1],b=r.points[k];assert(a.x===b.x||a.y===b.y,"orthogonal segment");
   for(const n of nodes){
    if(k===1&&n.id===e.from||k===r.points.length-1&&n.id===e.to)continue;
    assert(!segmentHits(a,b,n),e.id+" intersects "+n.id);
   }
   assert(a.x>=0&&a.x<=layout.width&&a.y>=0&&a.y<=layout.height);
  }
  assert(!routePath(r.points,true).includes("NaN"));
 }
 const labels=layout.routes.filter(r=>r.label).map(r=>({x:r.label.x-r.labelWidth/2,y:r.label.y-10,width:r.labelWidth,height:20}));
 const overlaps=(a,b)=>a.x<b.x+b.width&&a.x+a.width>b.x&&a.y<b.y+b.height&&a.y+a.height>b.y;
 for(let i=0;i<labels.length;i++){for(const n of nodes)assert(!overlaps(labels[i],n));for(let j=0;j<i;j++)assert(!overlaps(labels[i],labels[j]));}
}
test("skip-rank and reverse edges avoid intermediate cards",()=>{
 const nodes=[rect("a",150,40),rect("b",150,180),rect("c",150,320),rect("d",370,180)];
 const links=[edge("long","a","c"),edge("reverse","c","a"),edge("same-rank","b","d")];
 const l=routeGraph(nodes,links,570,425);check(nodes,links,l);
 assert(l.routes[0].points.length>2);
 assert.deepEqual(l,routeGraph(nodes,links,570,425));
});
test("self loops and parallel edges retain distinct endpoints",()=>{
 const nodes=[rect("a",80,40),rect("b",80,200),rect("c",310,200)];
 const links=[edge("loop","a","a"),edge("loop2","a","a"),edge("ab","a","b"),edge("ab2","a","b"),edge("bc","b","c"),edge("ca","c","a")];
 const l=routeGraph(nodes,links,520,320);check(nodes,links,l);
 assert.notDeepEqual(l.routes[0].points[0],l.routes[1].points[0]);assert.notDeepEqual(l.routes[2].points[0],l.routes[3].points[0]);
});
test("dense ranked graph has no card or label collisions",()=>{
 const nodes=Array.from({length:4},(_,rank)=>Array.from({length:4},(_,i)=>rect(rank+"-"+i,40+i*205,40+rank*144))).flat();
 const links=[...Array.from({length:3},(_,rank)=>Array.from({length:4},(_,i)=>edge(rank+"-"+i,rank+"-"+i,(rank+1)+"-"+(3-i),"requires"))).flat(),edge("skip","0-0","3-0"),edge("skip-back","3-2","0-2"),edge("across","1-0","1-3")];
 check(nodes,links,routeGraph(nodes,links,865,580));
});
