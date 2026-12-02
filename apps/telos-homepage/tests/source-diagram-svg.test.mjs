import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {createSourceNavigation} from "../src/lib/source-navigation.mjs";
import {projectSourceDiagrams} from "../src/lib/source-diagrams.mjs";
import {renderSourceDiagramSvg} from "../src/lib/source-diagram-svg.mjs";
const catalog=JSON.parse(readFileSync(".generated/source.json"));
const nav=createSourceNavigation(catalog);
test("source SVG contains projected member labels, source references and line numbers",()=>{
 const m=catalog.modules.find(m=>m.id.endsWith("/callable/family.telos"));
 const d=projectSourceDiagrams({...m,outline:nav.outlineFor(m.id)}).diagrams.find(d=>d.name==="Family");
 const svg=renderSourceDiagramSvg(d.model);
 assert.match(svg,/^<svg xmlns="http:\/\/www.w3.org\/2000\/svg"/);
 assert(svg.includes("Family#restrict()"));
 assert(svg.includes("L23"));
 assert(svg.includes(m.id));
 assert(svg.includes("&lt;+P&gt;"));
 assert.equal(svg,renderSourceDiagramSvg(d.model));
 assert(!svg.includes("<script"));
});
test("SVG escapes XML and wraps long expressions without losing characters",()=>{
 const model={kind:"declaration-map",title:"<script>&",description:"Description",sources:["package/source.telos"],body:{declarations:[{id:"a",label:"X".repeat(230),kind:"class",sections:[{label:"Fields",members:[{id:"b",label:"<tag> & 'quote'"}]}]}]}};
 const svg=renderSourceDiagramSvg(model);
 assert(!svg.includes("<script>"));
 assert(svg.includes("&lt;script&gt;&amp;"));
 assert(svg.includes("&lt;tag&gt; &amp; &apos;quote&apos;"));
 assert.equal((svg.match(/>X+</g)||[]).reduce((n,s)=>n+s.length-2,0),230);
});
