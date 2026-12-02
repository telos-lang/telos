import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync,existsSync} from 'node:fs';
import {resolve} from 'node:path';

const snapshot=JSON.parse(readFileSync('.generated/book.json','utf8'));
const book='apps/telos-homepage/content/book/';
const pages=new Map(snapshot.pages.map(p=>[p.id,p]));
const all=snapshot.pages.flatMap(page=>Object.entries(page.links).filter(([,link])=>link.diagram).map(([href,link])=>({page,href,link})));
const models=new Map(all.map(({link})=>[link.diagram.id,link.diagram]));
test('all nineteen native diagram views are represented in the documentation',()=>{
 assert.deepEqual([...new Set([...models.values()].map(m=>m.kind))].sort(),['anatomy','authority-boundary','composition','coordinate-map','declaration-map','derivation','dispatch-resolution','evaluation-phases','hierarchy','matrix','organization-map','parallel-hierarchy','pipeline','relation-graph','sequence','state-machine','storage-graph','structural-lanes','type-lattice']);
 assert(models.size>=89);
});
test('each pattern family has a validated embedded semantic diagram',()=>{
 for(const f of snapshot.catalogue.families){
  const page=pages.get(book+'patterns/'+f.path);
  assert(page,f.id);
  assert(Object.entries(page.links).some(([href,link])=>link.diagram&&page.body.includes(']('+href+')')&&page.body.includes('![')),f.id);
 }
});
test('native diagram models, provenance and portable SVG remain available',()=>{
 for(const {page,href,link} of all){
  assert.equal(link.kind,'asset');
  assert(existsSync(resolve('public/generated',link.path)));
  assert(link.modelPath&&pages.has(link.modelPath));
  assert.deepEqual(link.diagram,JSON.parse(pages.get(link.modelPath).body));
  assert(link.diagram.description.trim());
  assert(link.diagram.sources.length);
  for(const source of link.diagram.sources)assert(existsSync(resolve('../..',source)),source);
  for(const source of link.sourcePages)assert(pages.has(source),source);
  assert(page.body.includes(href));
 }
});
test('one source model may be reused without duplicating its identity',()=>{
 for(const {link} of all)assert.deepEqual(link.diagram,models.get(link.diagram.id));
 assert(all.length>models.size);
});

test('element-linked source excerpts match actual repository lines',()=>{
 let count=0;
 for(const m of models.values()){
  for(const link of m.source_links??[]){
   assert(m.sources.includes(link.path));
   assert.equal(readFileSync(resolve('../..',link.path),'utf8').split(/\r?\n/)[link.line-1].trim(),link.text);
   count++;
  }
 }
 assert(count>=101);
});
