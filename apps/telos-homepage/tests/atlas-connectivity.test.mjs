import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {initialAtlasLayers,DEFAULT_ATLAS_LAYERS} from "../src/lib/atlas/regions.ts";

const {nodes,edges}=JSON.parse(readFileSync("content/atlas/core.json","utf8"));
const byId=new Map(nodes.map(n=>[n.id,n]));
const find=(from,to,kind)=>edges.find(e=>e.from===from&&e.to===to&&e.kind===kind);
test("every atlas node is reachable from Any by semantic relationships",()=>{
 const adjacency=new Map(nodes.map(n=>[n.id,new Set()]));
 for(const e of edges){adjacency.get(e.from).add(e.to);adjacency.get(e.to).add(e.from)}
 for(const [id,neighbours] of adjacency)assert(neighbours.size>0,id+" has no edges");
 const seen=new Set(["any"]),pending=["any"];
 while(pending.length)for(const next of adjacency.get(pending.pop()))if(!seen.has(next)){seen.add(next);pending.push(next)}
 assert.deepEqual([...byId.keys()].filter(id=>!seen.has(id)),[]);
});
test("nominal declarations and specified callable classes have ancestry to Any",()=>{
 const nominal=new Set(["class","data","variant","metaclass","specified"]);
 for(const n of nodes.filter(n=>nominal.has(n.kind))){
   const seen=new Set(),pending=[n.id];
   while(pending.length){const id=pending.pop();if(seen.has(id))continue;seen.add(id);pending.push(...edges.filter(e=>e.from===id&&e.kind==="inherits").map(e=>e.to))}
   assert(seen.has("any"),n.id+" lacks nominal ancestry");
 }
});
test("non-proper forms never acquire invented subtype or inheritance links",()=>{
 const outside=new Set(["trait","type-family","boundary","concept"]);
 for(const e of edges.filter(e=>["inherits","subtype","bottom"].includes(e.kind))){
   assert(!outside.has(byId.get(e.from).kind),e.from);
   assert(!outside.has(byId.get(e.to).kind),e.to);
 }
 assert(find("dynamic","boundary","value-of"));
 assert(find("boundary","sumdata","inherits"));
 assert(find("any-eq","any","subtype"));
 assert(find("any-eq","eq","conforms"));
 assert(find("testof","narrow","deferred"));
 assert(!edges.some(e=>e.to==="narrow"&&e.kind==="conforms"));
 assert(find("keyeq","hash","contract"));
 assert(!edges.some(e=>e.from==="keyeq"&&["requires","conforms","inherits"].includes(e.kind)));
});
test("family protocol bounds are distinct from conformance of the family itself",()=>{
 for(const id of ["family","associatedfamily","unboundfamily","frozenfamily","unboundfrozenfamily"]){
   assert.equal(find(id,"protocol","requires")?.label,"P |= Protocol");
   assert(!find(id,"protocol","conforms"));
 }
 assert(find("unboundfrozenfamily","object","inherits"));
 assert(find("frozenfamily","function","inherits"));
 assert(find("dynamicfamily","function","inherits"));
 assert(find("unboundfrozenfamily","frozenfamily","contract"));
 assert(find("unboundfrozenfamily","dynamicmethod","contract"));
 assert(find("method","understands","requires"));
 assert(find("surface","protocol","conforms"));
 assert(find("surface","any","subtype"));
 assert(find("behavioral","protocol","requires"));
 assert(find("intercept","callsite","requires"));
});

test("initial core projection covers the tower and foundational traits without isolated nodes",()=>{
 const groups=initialAtlasLayers(nodes);
 assert.deepEqual([...groups], [...DEFAULT_ATLAS_LAYERS]);
 const shown=nodes.filter(n=>groups.has(n.group));
 const ids=new Set(shown.map(n=>n.id));
 for(const id of ["any","object","value","behavior","class","metaclass","meta-any","meta-object","meta-value","type","anyform","never","test-any","eq","hash","ord","iter","iterate","collect","narrow"])assert(ids.has(id),id);
 for(const id of ["dynamic","unboundfrozenfamily","map","descriptor","callsite"])assert(!ids.has(id),id);
 assert(shown.length<nodes.length);
 const adjacency=new Map(shown.map(n=>[n.id,new Set()]));
 for(const e of edges.filter(e=>ids.has(e.from)&&ids.has(e.to))){adjacency.get(e.from).add(e.to);adjacency.get(e.to).add(e.from)}
 const seen=new Set(["any"]),pending=["any"];
 while(pending.length)for(const next of adjacency.get(pending.pop()))if(!seen.has(next)){seen.add(next);pending.push(next)}
 assert.deepEqual([...ids].filter(id=>!seen.has(id)),[]);
});
test("deep links reveal their requested specialist layer without enabling all layers",()=>{
 const layers=initialAtlasLayers(nodes,"unboundfrozenfamily");
 assert(layers.has("Callable capabilities"));
 assert(!layers.has("Collections"));
 assert.deepEqual([...initialAtlasLayers(nodes,"not-a-node")],[...DEFAULT_ATLAS_LAYERS]);
});
