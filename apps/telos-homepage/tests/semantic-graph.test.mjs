import test from "node:test";
import assert from "node:assert/strict";
import {ATLAS_RELATIONS,documentRelationStyle} from "../src/lib/semantic-graph/relations.ts";
import {traceEdges,neighbourhood} from "../src/lib/semantic-graph/traversal.ts";
import {measure,exactSegmentHits,simplifyExact} from "../src/lib/semantic-graph/geometry.ts";
import {smoothLayoutRoutes} from "../src/lib/semantic-graph/splines.ts";
test("semantic styles agree across authoring vocabularies",()=>{
 for(const [doc,atlas] of Object.entries({superclass:"inherits",conformance:"conforms","class-of":"class-of",subtype:"subtype",dependency:"requires"}))assert.equal(documentRelationStyle(doc),ATLAS_RELATIONS[atlas]);
 assert.equal(documentRelationStyle("equality").head,"none");
 assert.equal(documentRelationStyle("invocation").head,"filled");
});
const edges=[{from:"a",to:"b"},{from:"b",to:"c"},{from:"c",to:"d"},{from:"x",to:"b"},{from:"d",to:"b"}];
test("exact hop counts are independent of edge order",()=>{
 assert.deepEqual([...neighbourhood(edges,"a",1)].sort(),["a","b"]);
 assert.deepEqual([...neighbourhood(edges,"a",2)].sort(),["a","b","c","d","x"]);
 assert.deepEqual([...neighbourhood([...edges].reverse(),"a",1)].sort(),["a","b"]);
});
test("directed trace is cycle safe and preserves input order",()=>{
 assert.deepEqual(traceEdges(edges,"a","upstream"),[]);
 assert.deepEqual(traceEdges(edges,"a","downstream"),[edges[0],edges[1],edges[2],edges[4]]);
 assert.deepEqual(traceEdges(edges,"c","both"),edges);
 assert.deepEqual(traceEdges(edges,"c","direct"),[edges[1],edges[2]]);
});
test("shared geometry measures intersections without counting endpoint cards",()=>{
 const cards=[{id:"x",x:30,y:0,width:30,height:30}];
 const e={from:"a",to:"b",points:[{x:0,y:15},{x:100,y:15}]};
 assert.equal(measure(cards,[e]).obstacleHits,1);
 assert.equal(exactSegmentHits({x:0,y:0},{x:100,y:0},cards[0]),false);
 assert.deepEqual(simplifyExact([{x:0,y:0},{x:1,y:0},{x:2,y:0}]),[{x:0,y:0},{x:2,y:0}]);
});
test("bounded documentation spline radius uses same geometry engine",()=>{
 const points=[{x:0,y:0},{x:100,y:0},{x:100,y:100}];
 const route=smoothLayoutRoutes({nodes:[],edges:[{id:"a",points}]},24).get("a");
 const bend=route.segments.find(s=>s.kind==="cubic");
 assert.equal(bend.a.x,76);assert.equal(bend.b.y,24);
});
