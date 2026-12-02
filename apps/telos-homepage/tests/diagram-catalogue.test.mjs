import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync,existsSync} from "node:fs";
import {diagramCatalogue,relatedDiagrams,searchDiagrams} from "../src/lib/diagram-catalogue.mjs";
const snapshot=JSON.parse(readFileSync(".generated/book.json"));
const entries=diagramCatalogue(snapshot);
test("every catalogue entry has a unique ID, portable asset and actual chapter placement",()=>{
 assert(entries.length>=93);
 assert.equal(new Set(entries.map(e=>e.id)).size,entries.length);
 assert.equal(new Set(entries.map(e=>e.model.kind)).size,19);
 for(const e of entries){
  assert(existsSync("public"+e.asset),e.asset);
  assert(e.placements.length);
  assert.equal(new Set(e.placements.map(p=>p.id)).size,e.placements.length);
  for(const p of e.placements){
   const page=snapshot.pages.find(x=>x.id===p.id);
   assert(snapshot.book.includes(p.id));
   assert(Object.values(page.links).some(l=>l.diagram?.id===e.id));
  }
 }
});
test("search intersects concept tokens, kind and provenance",()=>{
 const e=entries.find(e=>e.id==="record-coordinate-projection");
 assert(e);
 assert(searchDiagrams(entries,"InvoiceFields OrderId","coordinate-map").includes(e));
 assert(!searchDiagrams(entries,"InvoiceFields OrderId","sequence").includes(e));
 assert(!searchDiagrams(entries,"unlikely-not-a-telos-concept-123").length);
 assert(searchDiagrams(entries,"",e.model.kind,e.model.scope).every(x=>x.model.kind===e.model.kind&&x.model.scope===e.model.scope));
});
test("related diagrams require exact shared Telos source or curated Atlas target",()=>{
 const entry=entries.find(e=>e.id==="record-coordinate-projection");
 const related=relatedDiagrams(entry,entries);
 assert(related.length>0);
 assert(related.every(e=>e.id!==entry.id&&e.sharedSources.length+e.sharedAtlas.length>0));
 for(const r of related){
  const target=entries.find(e=>e.id===r.id);
  assert(r.sharedSources.every(s=>s.endsWith(".telos")&&target.model.sources.includes(s)&&entry.model.sources.includes(s)));
  assert(r.sharedAtlas.every(t=>target.navigation.some(n=>n.kind==="atlas"&&n.target===t)&&entry.navigation.some(n=>n.kind==="atlas"&&n.target===t)));
 }
});
