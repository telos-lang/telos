import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync,existsSync} from 'node:fs';
import {resolve} from 'node:path';
const snapshot=JSON.parse(readFileSync('.generated/book.json','utf8'));
const ids=new Set(snapshot.pages.map(p=>p.id));
test('book and reference identifiers resolve',()=>{
 assert.equal(ids.size,snapshot.pages.length);
 for(const id of [...snapshot.book,...snapshot.spec])assert(ids.has(id),id);
 assert.equal(snapshot.book[0],'apps/telos-homepage/content/book/README.md');
});
test('semantic graph is grounded and endpoints exist',()=>{
 const nodes=new Set(snapshot.atlas.nodes.map(n=>n.id));
 assert.equal(nodes.size,snapshot.atlas.nodes.length);
 for(const n of snapshot.atlas.nodes)assert(ids.has(n.source),n.source);
 for(const e of snapshot.atlas.edges){assert(nodes.has(e.from)&&nodes.has(e.to));assert(ids.has(e.source));}
});
test('source inventory remains marked as noncanonical',()=>{
 for(const item of snapshot.inventory){assert.equal(item.status,'source candidate');assert(ids.has(item.source));}
});
test('projected links and assets resolve',()=>{
 for(const page of snapshot.pages)for(const link of Object.values(page.links)){
  if(link.kind==='page')assert(ids.has(link.id),page.id+' '+link.id);
  if(link.kind==='asset')assert(existsSync(resolve('public/generated',link.path)),link.path);
 }
});
test('diagram assets and published snapshot are separated',()=>{
 assert(!existsSync('public/generated/book.json'));
 assert.equal(snapshot.catalogue.families.length,46);
});
test('API is optional and never silently populated with fixture symbols',()=>{
 assert(Array.isArray(snapshot.api));
 if(!process.env.TELOS_API_BUNDLE)assert.equal(snapshot.api.length,0);
});
