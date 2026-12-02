import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {createSourceNavigation} from "../src/lib/source-navigation.mjs";
import {rankSourceSearch} from "../src/lib/source-search.mjs";
const catalog=JSON.parse(readFileSync(".generated/source.json","utf8"));
const engine=createSourceNavigation(catalog);
const atlas=JSON.parse(readFileSync(".generated/book.json","utf8")).atlas;
const atlasEngine=createSourceNavigation(catalog,atlas);
const list=catalog.modules.find(m=>m.name==="universe.collection.list");
test("exact, camel-case and qualified member search uses indexed declarations",()=>{
 const symbols=engine.searchCatalogue("symbols");
 const search=q=>rankSourceSearch(symbols,q,list.id,"symbols");
 const exact=search("ListIter").items[0];assert.equal(exact.name,"ListIter");assert.equal(exact.moduleId,list.id);
 assert.equal(search("LI").items.find(x=>x.name==="ListIter")?.moduleId,list.id);
 const member=search("List.append").items[0];assert.equal(member.name,"append");assert.equal(member.owner,"List");assert(member.column>0);
 assert.equal(search("universe.collection.list.List.size").items[0].name,"size");
 assert(search("List.iter").items.some(x=>x.name==="iter"&&x.doc?.prose.includes("fresh iterator")));
 assert.equal(search("zzzxxyyNoSuchDeclaration987").total,0);
 assert.equal(search("").items[0].moduleId,list.id);
});
test("file search handles qualified paths and module export files",()=>{
 const files=engine.searchCatalogue("files");
 assert.equal(files.length,catalog.modules.length);
 const search=q=>rankSourceSearch(files,q,list.id,"files");
 assert.equal(search("list.telos").items[0].moduleId,list.id);
 assert.equal(search("universe/iteration/iter.telos").items[0].moduleName,"universe.iteration.iter");
 assert.equal(search("collection/.telos").items[0].moduleName,"universe.collection");
 assert(search("collection/list").items[0].preview.includes("Ordered growable"));
});

test('full and typed selectors distinguish named slots and preserve module qualification',()=>{
 const symbols=engine.searchCatalogue('symbols');
 const search=q=>rankSourceSearch(symbols,q,list.id,'symbols');
 const a=search('OrderedSet#insert(_, at: _)').items[0];
 assert.equal(a.qualifiedSelector,'OrderedSet#insert(_, at: _)');
 assert.equal(a.typedSelector,'insert(_: T, at: Int)');
 assert.equal(a.canonicalSelector,'insert(_, at)');
 assert.equal(search('OrderedSet#insert(_, at)').items[0].id,a.id);
 assert.equal(search('OrderedSet#insert(_: T, at: Int)').items[0].id,a.id);
 assert.equal(search('OrderedSet#insert(_, invalid: _)').total,0);
 const b=search('universe.math.float#sqrt(_)').items[0];
 assert.equal(b.qualifiedSelector,'universe.math.float#sqrt(_)');
 assert.equal(b.typedSelector,'sqrt(_: Float)');
 assert.equal(b.selectorSignature,'sqrt(_ value: Float) -> Float');
 assert(symbols.some(t=>t.qualifiedSelector==='List#size'&&t.selectorKind==='getter'));
 assert(symbols.some(t=>t.qualifiedSelector==='List.class#call()'));
 assert(symbols.some(t=>t.selectorKind==='rest route'&&t.canonicalSelector===undefined));
});

test('operator, subscript, setter, initializer and implementation selectors retain exact identity',()=>{
 const symbols=engine.searchCatalogue('symbols');
 const search=q=>rankSourceSearch(symbols,q,list.id,'symbols');
 for(const q of ['Any#===(_)','PartialOrd#<(_)','Quantity#*(_)','List#[_, default: _]','List#[_]=(_)','Error#kind=(_)','Response.class#redirect(_, to: _)','LayoutContext#reserve(_)','Future::call()']){
  const result=search(q).items;
  assert(result.length,q);
  assert.equal(result[0].qualifiedSelector,q);
  assert(result[0].column>0,q);
 }
 assert.equal(search('List::size').total,0);
 assert.equal(search('Response#ok').total,0);
 assert.equal(search('List#[_]=(_)').items[0].selectorKind,'subscript setter');
 assert.equal(search('Future::call()').items[0].selectorKind,'initializer');
 assert.equal(search('List#[_, default: _]').items[0].canonicalSelector,'[_, default]');
 assert.equal(new Set(symbols.map(x=>x.id)).size,symbols.length);
 for(const x of symbols.filter(x=>['method','fn','associated','property','subscript','variant','initializer'].includes(x.kind)))assert(x.selector&&/#|::/.test(x.qualifiedSelector),x.id);
});

test("attribute declarations retain nominal kind and support @-qualified search",()=>{
 const symbols=engine.searchCatalogue("symbols");
 const found=rankSourceSearch(symbols,"@retry").items;
 assert.equal(found[0].name,"retry");
 assert.equal(found[0].kind,"data");
 assert.equal(found[0].isAttribute,true);
 assert(found.every(x=>x.isAttribute));
 assert.equal(rankSourceSearch(symbols,"@").total,symbols.filter(x=>x.isAttribute).length);
 assert(!symbols.find(x=>x.name==="retryIntercept"&&x.moduleName==="weave.attributes.retry").isAttribute);
 const retry=catalog.modules.find(m=>m.name==="weave.attributes.retry");
 assert(engine.outlineFor(retry.id).find(e=>e.name==="retry").isAttribute);
});

test('data presentation distinguishes product, sum, and variant without changing nominal kind',()=>{
 const symbols=engine.searchCatalogue('symbols');
 const find=(moduleName,name)=>symbols.find(x=>x.moduleName===moduleName&&x.name===name);
 const option=find('universe.option','Option');
 assert.equal(option.kind,'data');assert.equal(option.dataForm,'sum');
 assert.equal(find('universe.option','Some').kind,'variant');
 assert.equal(find('http.model.response','Response').dataForm,'product');
 assert.equal(find('universe.attribute','ClassTarget').dataForm,'product');
 assert.equal(find('weave.attributes.retry','retry').isAttribute,true);
 assert.equal(engine.outlineFor(option.moduleId).find(x=>x.name==='Option').dataForm,'sum');
});

test('class popovers carry parallel instance and metaclass hierarchy chains',()=>{
 const symbols=engine.searchCatalogue('symbols');
 const find=(moduleName,name)=>symbols.find(x=>x.moduleName===moduleName&&x.name===name);
 const int=find('universe.int','Int');
 assert.deepEqual(int.hierarchy.instance.map(x=>x.label),['Int','Number','Value','Any']);
 assert.deepEqual(int.hierarchy.metaclass.map(x=>x.label),['Int.class','Number.class','Value.class','Any.class','Class','Behavior','Object','Any']);
 assert.equal(int.hierarchy.parallel,4);assert.equal(int.hierarchy.complete,true);
 const listType=find('universe.collection.list','List');
 assert.deepEqual(listType.hierarchy.instance.map(x=>x.label),['List','Object','Any']);
 const append=find('universe.collection.list','append');
 assert.deepEqual(append.hierarchy.instance.map(x=>x.label),['List','Object','Any']);
 const option=find('universe.option','Option');
 assert.deepEqual(option.hierarchy.instance.map(x=>x.label),['Option','SumData','Data','Value','Any']);
 assert.equal(engine.outlineFor(option.moduleId).find(x=>x.name==='Option').hierarchy.metaclass.at(-1).label,'Any');
});


test('selector family metadata groups subscript and property routes by base selector',()=>{
 const symbols=engine.searchCatalogue('symbols');
 const find=(moduleName,selector)=>symbols.find(x=>x.moduleName===moduleName&&x.selector===selector);
 const sub=find('universe.collection.list','[_, default: _]');
 assert.equal(sub.selectorFamily.base,'[]');
 assert.deepEqual(sub.selectorFamily.routes.map(x=>[x.selectorKind,x.selector]),[['subscript getter','[_]'],['subscript getter','[_, default: _]'],['subscript setter','[_]=(_)']]);
 const subSetter=find('universe.collection.list','[_]=(_)');assert.equal(subSetter.selectorFamily.base,'[]');
 const getter=find('universe.callable.family','value');const setter=find('universe.callable.family','value=(_)');
 assert.deepEqual(getter.selectorFamily.routes.map(x=>x.selector),['value','value=(_)']);
 assert.equal(setter.selectorFamily.base,'value');
});

test('type metadata preserves distinct declared trait applications and implementation provenance',()=>{
 const symbols=engine.searchCatalogue('symbols');
 const int=symbols.find(x=>x.moduleName==='universe.int'&&x.name==='Int');
 assert(int.conformances.some(x=>x.trait.label==='Add<Int>'));
 assert(int.conformances.some(x=>x.trait.label==='Add<Float>'));
 assert(int.conformances.every(x=>x.moduleId&&x.line&&x.signature));
 const list=symbols.find(x=>x.moduleName==='universe.collection.list'&&x.name==='List');
 assert(list.conformances.some(x=>x.trait.label==='CanonicalIterate'));
});


test('local type graph keeps nominal inheritance distinct from semantic subtype edges',()=>{
 const symbols=atlasEngine.searchCatalogue('symbols');
 const find=(moduleName,name)=>symbols.find(x=>x.moduleName===moduleName&&x.name===name);
 const int=find('universe.int','Int');
 assert.deepEqual(int.typeGraph.upper.map(x=>x.label),['Int | String','Number']);
 assert.deepEqual(int.typeGraph.lower.map(x=>x.label),['exact(42)']);
 assert(int.typeGraph.edges.some(x=>x.kind==='inherits'&&x.to.includes('number.telos')));
 assert(int.typeGraph.edges.some(x=>x.kind==='subtype'&&x.to==='atlas:int-string'));
 assert(int.typeGraph.edges.some(x=>x.kind==='subtype'&&x.from==='atlas:exact-42'));
 const string=find('universe.string','String');
 assert(string.typeGraph.lower.some(x=>x.label==='Never'));
 assert(string.typeGraph.edges.some(x=>x.kind==='bottom'&&x.from.includes('type/type.telos')));
});

test('local type graph falls back to resolved nominal neighborhood outside curated atlas',()=>{
 const symbols=atlasEngine.searchCatalogue('symbols');
 const list=symbols.find(x=>x.moduleName==='universe.collection.list'&&x.name==='List');
 assert.deepEqual(list.typeGraph.upper.map(x=>x.label),['Object']);
 assert.equal(list.typeGraph.edges.length,1);
 assert.equal(list.typeGraph.edges[0].kind,'inherits');
 const number=symbols.find(x=>x.moduleName==='universe.number'&&x.name==='Number');
 assert.deepEqual(number.typeGraph.lower.map(x=>x.label),['Float','Int']);
});
