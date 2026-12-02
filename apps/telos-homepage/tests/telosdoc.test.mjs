import test from "node:test";
import assert from "node:assert/strict";
import {tokenLines} from "../src/lib/telos-highlight.mjs";
import {documentationBlocks,parseTelosDoc,remarkSemanticReferences} from "../src/lib/telosdoc.mjs";
import {unified} from "unified";
import remarkParse from "remark-parse";
test("exact markers and source lines; strings and ordinary comments are inert",()=>{
 const s='//! Module\n//! Description\n//// ordinary\n/// Outer\n/// @param x — Value\nfn f(_ x: Int) {}\nlet s = "/// not documentation"\n/** not doc */';
 const blocks=documentationBlocks(tokenLines(s));assert.deepEqual(blocks.map(b=>[b.start,b.end,b.marker]),[[1,2,"//!"],[4,5,"///"]]);assert.equal(blocks[1].tags[0].subject,"x");
});
test("canonical tags, historical separator and grouped descriptions",()=>{
 const d=parseTelosDoc("A description.\n\n@param x — Value.\n  Continued.\n@typeparam T Element type.\n@returns — Result.\n@raises Error — Failed.\n@see [\x60String\x60]");
 assert.deepEqual(d.tags.map(t=>t.kind),["param","typeparam","returns","raises","see"]);assert.equal(d.tags[0].body,"Value.\n  Continued.");assert.equal(d.prose,"A description.");
});
test("fences, indented code and unknown directives remain prose",()=>{
 const d=parseTelosDoc("Example:\n\n\x60\x60\x60text\n@param x literal\n\x60\x60\x60\n\n    @param y literal\n\n@param z Real.\n@unknown Preserve.");
 assert.equal(d.tags.length,1);assert.equal(d.tags[0].subject,"z");assert(d.prose.includes("@param x literal"));assert(d.prose.includes("@param y literal"));assert(d.prose.includes("@unknown Preserve."));
});
test("semantic links are marked, not guessed; literal code remains inert",async()=>{
 const s="Use [\x60String\x60] or [\x60#append(_)\x60]. Literal: \x60\x60[\x60String\x60]\x60\x60.";
 const p=unified().use(remarkParse).use(remarkSemanticReferences);
 const tree=await p.run(p.parse(s),{value:s});
 const nodes=tree.children[0].children;assert.equal(nodes.filter(n=>n.data?.hProperties?.className?.includes("telosdoc-semantic-ref")).length,2);
 assert(nodes.some(n=>n.type==="inlineCode"&&n.value==="[\x60String\x60]"&&!n.data));
});
