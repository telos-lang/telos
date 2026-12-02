import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {createSourceNavigation} from "../src/lib/source-navigation.mjs";
import {projectSourceDiagrams} from "../src/lib/source-diagrams.mjs";
const catalog=JSON.parse(readFileSync(".generated/source.json","utf8"));
const nav=createSourceNavigation(catalog);
const get=(id)=>{const m=catalog.modules.find(m=>m.id===id);return {...m,outline:nav.outlineFor(m.id)}};
test("source projections preserve full signatures, bounds, selector families, and exact source lines",()=>{
 const m=get("packages/universe/src/callable/family.telos"),p=projectSourceDiagrams(m);
 const familyParts=p.diagrams.filter(d=>d.name==="Family");
 assert.equal(familyParts.length,1);
 const family=familyParts[0].model,decl=family.body.declarations[0];
 assert.equal(decl.label,"export primitive class Family<+P> is Function where P |= Protocol");
 assert.deepEqual(decl.sections.map(s=>s.label),["get · overload family","set · overload family","value · getter / setter family","Other methods"]);
 assert.deepEqual(decl.sections.slice(0,3).map(s=>s.members.length),[2,2,2]);
 const members=decl.sections.flatMap(s=>s.members);
 const restrict=members.find(m=>m.detail==="Family#restrict()");
 assert(restrict);
 assert.equal(restrict.label,"native restrict<Q>() -> Family<Q::Closed> where Q |= Protocol, P <: Q::Requirements::Open");
 assert(!decl.sections.some(s=>s.label==="Written constraints"));
 for(const r of family.source_links)assert.equal(m.body.split(/\r?\n/)[r.line-1].trim(),r.text);
 assert.deepEqual(p,projectSourceDiagrams(m));
});

test("selector families precede one unsplit singleton-method group",()=>{
 const m=get("packages/universe/src/collection/list.telos"),p=projectSourceDiagrams(m);
 const parts=p.diagrams.filter(d=>d.name==="List");
 assert.equal(parts.length,1);
 const decl=parts[0].model.body.declarations[0];
 assert.equal(decl.label,"native class List<T> is Object");
 assert.deepEqual(decl.sections.slice(0,4).map(s=>s.label),["at · overload family","get · overload family","[] · subscript family","join · overload family"]);
 assert.equal(decl.sections.at(-1).label,"Other methods");
 assert.equal(decl.sections.at(-1).members.length,27);
 assert(decl.sections[0].members.every(m=>m.label.includes("->")));
 assert(!decl.sections.flatMap(s=>s.members).some(m=>m.label.endsWith("{")));
});
test("all catalogue module projections preserve indexed members within model limits",()=>{
 const identities=new Set();let owners=0,count=0;
 for(const m of catalog.modules){
  const module={...m,outline:nav.outlineFor(m.id)},p=projectSourceDiagrams(module);
  const groups=new Map();
  for(const d of p.diagrams){
   assert(!identities.has(d.model.id));identities.add(d.model.id);count++;
   const list=groups.get(d.owner)??[];list.push(d);groups.set(d.owner,list);
   const sections=d.model.body.declarations[0].sections;
   assert(sections.length<=8);
   assert(sections.every(s=>s.members.length<=64));
   assert(d.model.source_links.length<=80);
   assert.equal(new Set(d.model.source_links.map(l=>l.element)).size,d.model.source_links.length);
   for(const link of d.model.source_links)assert.equal(module.body.split(/\r?\n/)[link.line-1].trim(),link.text);
  }
  for(const [id,parts] of groups){
   owners++;
   const expected=module.outline.filter(e=>e.parent===id&&!p.skipped.some(s=>s.entry===e.id)).length;
   const actual=parts.reduce((n,d)=>n+d.model.body.declarations[0].sections.reduce((n,s)=>n+s.members.length,0),0);
   assert.equal(actual,Math.max(1,parts[0].memberCount));
   assert(actual<=Math.max(1,expected));
   assert(parts.every(d=>d.totalParts===parts.length));
  }
 }
 assert(count>=owners);
 assert(owners>0);
});
test("source projection excludes directives and reports invalid lines",()=>{
 const module={id:"packages/example/src/test.telos",body:"from x import Y\nclass C {\n  x: Int\n}",outline:[{id:"L1",kind:"import",line:1,signature:"from x import Y",parent:null},{id:"L2",kind:"class",name:"C",line:2,signature:"class C {",parent:null},{id:"L3",kind:"field",name:"x",line:3,signature:"x: Int",parent:"L2"},{id:"L9",kind:"method",name:"unknown",line:9,signature:"unknown()",parent:"L2"}]};
 const p=projectSourceDiagrams(module);assert.equal(p.diagrams.length,1);assert.equal(p.skipped.length,1);assert.equal(p.diagrams[0].memberCount,1);
});
