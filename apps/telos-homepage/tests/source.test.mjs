import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const s=JSON.parse(readFileSync(".generated/source.json","utf8"));
test("source catalogue package and module identities",()=>{
 const ids=new Set(s.modules.map(m=>m.id));assert.equal(ids.size,s.modules.length);
 for(const p of s.packages){assert.equal(p.moduleCount,s.modules.filter(m=>m.package===p.id).length);if(s.mode==="published")assert.equal(p.status,"ready")}
 for(const m of s.modules){assert(s.packages.some(p=>p.id===m.package));assert.equal(m.body,readFileSync(resolve("../..",m.id),"utf8"));assert(m.id.startsWith("packages/"+m.package+"/src/"))}
});
test("module map entries have valid line anchors and parents",()=>{
 for(const m of s.modules){const entries=new Map(m.outline.map(e=>[e.id,e]));assert.equal(entries.size,m.outline.length);for(const e of m.outline){assert(e.line>=1&&e.line<=m.lineCount);assert(e.id==="L"+e.line||e.kind==="variant"&&e.id==="L"+e.line+"-"+e.name);if(e.parent)assert(entries.has(e.parent));}}
});
test("actual collection source groups classes, methods and conformances",()=>{
 if(s.mode!=="preview")return;
 const m=s.modules.find(m=>m.id==="packages/universe/src/collection/list.telos");assert(m);
 const list=m.outline.find(e=>e.kind==="class"&&e.name==="List");assert(list);
 assert(m.outline.some(e=>e.parent===list.id&&e.name==="append"));
 assert(m.outline.some(e=>e.kind==="conformance"&&e.name.includes("CanonicalIterate")));
 assert(m.outline.some(e=>e.kind==="associated-type"&&e.name==="Item"));
 assert(s.modules.some(m=>m.index&&m.name==="universe.collection"));
});
