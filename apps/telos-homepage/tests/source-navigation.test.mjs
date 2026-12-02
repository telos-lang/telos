import {test} from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {createSourceNavigation} from "../src/lib/source-navigation.mjs";
import {tokenLines} from "../src/lib/telos-highlight.mjs";
const catalog=JSON.parse(readFileSync(".generated/source.json","utf8"));
const navigation=createSourceNavigation(catalog);
const moduleNamed=name=>catalog.modules.find(m=>m.name===name);
const targetsAt=(m,nav,line,spelling)=>tokenLines(m.body)[line-1].flatMap((t,i)=>t.text===spelling?(nav.links[line+":"+i]||[]).map(id=>nav.targets[id]):[]);
const lineOf=(m,part)=>m.body.split("\n").findIndex(l=>l.includes(part))+1;
test("Universe imports, aliases, module namespaces and reexports resolve to source locations",()=>{
 const m=moduleNamed("universe.collection.list"),n=navigation.navigationFor(m.id);
 const imp=lineOf(m,"from universe.iteration import Iter as");
 assert.equal(targetsAt(m,n,imp,"universe")[0].moduleName,"universe");
 assert.equal(targetsAt(m,n,imp,"iteration")[0].moduleName,"universe.iteration");
 assert.equal(targetsAt(m,n,imp,"CanonicalIter")[0].moduleName,"universe.iteration.iter");
 assert.equal(targetsAt(m,n,lineOf(m,"native rawLength -> Int"),"Int")[0].moduleName,"universe.int");
 const index=moduleNamed("universe"),ni=navigation.navigationFor(index.id);
 assert.equal(targetsAt(index,ni,lineOf(index,"expose .collection"),"collection")[0].moduleName,"universe.collection");
 const collection=moduleNamed("universe.collection"),nc=navigation.navigationFor(collection.id);
 assert.equal(targetsAt(collection,nc,lineOf(collection,"export List from .list"),"List")[0].moduleName,m.name);
});
test("properties, methods, local references, and declaration destinations",()=>{
 const m=moduleNamed("universe.collection.list"),n=navigation.navigationFor(m.id);
 const line=lineOf(m,"size -> Int = self.rawLength");
 assert.equal(targetsAt(m,n,line,"size")[0].kind,"property");
 assert.equal(targetsAt(m,n,line,"rawLength")[0].line,lineOf(m,"internal native rawLength"));
 const call=lineOf(m,"return self.rawAt(i)");
 assert.equal(targetsAt(m,n,call,"rawAt")[0].line,lineOf(m,"internal native rawAt"));
 assert.equal(targetsAt(m,n,call,"i")[0].kind,"parameter");
 const property=lineOf(m,"if self.size == 0");
 assert.equal(targetsAt(m,n,property,"size")[0].line,line);
 const target=targetsAt(m,n,lineOf(m,"iter -> ListIter<T>"),"iter")[0];
 assert(target.doc?.prose.includes("fresh iterator"));
 assert.equal(target.moduleId,m.id);assert(target.column>0);
});
const fixture=(name,body,outline,index=false)=>({id:name+".telos",name,package:"sample",index,path:[name+".telos"],body,outline:outline.map(([line,kind,name,parent])=>({line,kind,name,parent:parent?"L"+parent:null,id:"L"+line,signature:body.split("\n")[line-1].trim()})),lineCount:body.split("\n").length});
test("receiver scope and matching overloads do not fall back to global spelling",()=>{
 const a=fixture("sample.a",[
  "export class Box {","  mut _value: Int","  get(_ n: Int) -> Int { return self._value }","  get(_ n: String) -> String { return n }","  get(_ n: Int, fallback: Int) -> Int { return fallback }","  size -> Int = self._value","}"
 ].join("\n"),[[1,"class","Box"],[2,"field","_value",1],[3,"method","get",1],[4,"method","get",1],[5,"method","get",1],[6,"property","size",1]]);
 const b=fixture("sample.b","export class Other {\n  get(_ n: Int) -> Int { return n }\n}\nexport class Box {}",[[1,"class","Other"],[2,"method","get",1],[4,"class","Box"]]);
 const c=fixture("sample.c",[
  "from .a import Box as B","export fn run(_ box: B, _ unknown: Missing) -> Int {","  let x = box.get(0)","  let y = box.get(0, fallback: 1)","  let z = unknown.get(0)","  return box.size","}"
 ].join("\n"),[[1,"import","from .a import Box as B"],[2,"fn","run"]]);
 const nav=createSourceNavigation({modules:[a,b,c]}).navigationFor(c.id);
 const get=line=>targetsAt(c,nav,line,"get");
 assert.deepEqual(get(3).map(t=>t.line),[3,4]);
 assert.deepEqual(get(4).map(t=>t.line),[5]);
 assert.equal(get(5).length,0);
 assert.equal(targetsAt(c,nav,6,"size")[0].moduleId,a.id);
 assert.equal(targetsAt(c,nav,2,"B")[0].moduleId,a.id);
 assert.equal(targetsAt(c,nav,2,"Missing").length,0);
});
test("inline product components and token column destinations",()=>{
 const a=fixture("sample.a","export data Pair(_ left: Int, _ right: Int)",[[1,"data","Pair"]]);
 const n=createSourceNavigation({modules:[a]}).navigationFor(a.id);
 const left=targetsAt(a,n,1,"left")[0],right=targetsAt(a,n,1,"right")[0];
 assert.equal(left.kind,"component");assert.equal(right.kind,"component");assert.notEqual(left.column,right.column);
 assert.equal(left.column,a.body.indexOf("left")+1);
});

test("attribute evidence uses scoped trait identity and links authored attribute applications",()=>{
 const mod=(name,body,outline)=>({id:name+".telos",name,package:"fixture",index:false,path:[name+".telos"],body,outline:outline.map(([line,kind,name])=>({line,kind,name,id:"L"+line,parent:null,signature:body.split("\n")[line-1]})),lineCount:body.split("\n").length});
 const canonical=mod("universe.attribute","export trait Attribute {}",[[1,"trait","Attribute"]]);
 const good=mod("sample.good","from universe.attribute import Attribute as Mark\nexport data flag()\nimpl Mark for flag {}\n@flag\nexport fn run() -> Unit {}",[[1,"import","from universe.attribute import Attribute as Mark"],[2,"data","flag"],[3,"conformance","impl Mark for flag"],[5,"fn","run"]]);
 const bad=mod("sample.bad","trait Attribute {}\ndata pretend()\nimpl Attribute for pretend {}",[[1,"trait","Attribute"],[2,"data","pretend"],[3,"conformance","impl Attribute for pretend"]]);
 const index=createSourceNavigation({modules:[canonical,good,bad]});
 const all=index.searchCatalogue("symbols");
 assert.equal(all.find(e=>e.name==="flag").isAttribute,true);
 assert(!all.find(e=>e.name==="pretend").isAttribute);
 const nav=index.navigationFor(good.id);
 assert(Object.values(nav.links).some(ids=>ids.some(id=>nav.targets[id].isAttribute)));
 const occurrence=nav.links["4:0"];
 assert.equal(nav.targets[occurrence[0]].name,"flag");
 assert.equal(nav.targets[occurrence[0]].line,2);
});

test("canonical boolean literals and boundary constants resolve to actual declarations",()=>{
 const b=moduleNamed("universe.bool"),d=moduleNamed("universe.type.boundary"),s=moduleNamed("universe.string");
 const n=navigation.navigationFor(s.id);
 for(const [literal,variant] of [["true","True"],["false","False"]]){
  const ts=targetsAt(s,n,lineOf(s,"return "+literal),literal);
  assert.equal(ts.length,1);
  assert.equal(ts[0].name,variant);assert.equal(ts[0].kind,"variant");assert.equal(ts[0].owner,"Bool");
  assert.equal(ts[0].moduleId,b.id);assert.equal(ts[0].line,lineOf(b,"  "+variant));
  assert(ts[0].doc?.prose);assert(ts[0].column>0);
 }
 const dn=navigation.navigationFor(d.id);
 const declaration=lineOf(d,"export const Dynamic");
 const [constant,variant]=targetsAt(d,dn,declaration,"Dynamic");
 assert.equal(constant.kind,"const");assert.equal(constant.line,declaration);
 assert.equal(variant.kind,"variant");assert.equal(variant.owner,"Boundary");
 assert.equal(variant.line,lineOf(d,"data Boundary"));assert.notEqual(variant.id,constant.id);
 const bn=navigation.navigationFor(b.id);
 const references=targetsAt(b,bn,lineOf(b,"Self(_ value: Dynamic)"),"Dynamic");
 assert.deepEqual(references.map(t=>t.id),[constant.id]);
 const u=moduleNamed("universe"),un=navigation.navigationFor(u.id);
 assert.deepEqual(targetsAt(u,un,lineOf(u,"  Dynamic,"),"Dynamic").map(t=>t.id),[constant.id]);
});

test("triple equality declaration links cover the complete operator spelling",()=>{
 const m=fixture("sample.equality",`export trait Equality {
  ===(_ other: Self) -> Bool
  ==(_ other: Self) -> Bool
}`,[[1,"trait","Equality"],[2,"method","===",1],[3,"method","==",1]]);
 const nav=createSourceNavigation({modules:[m]}).navigationFor(m.id);
 const [triple]=targetsAt(m,nav,2,"==="),[double]=targetsAt(m,nav,3,"==");
 assert.equal(triple.name,"===");assert.equal(triple.selector,"===(_)");assert.equal(triple.column,3);
 assert.equal(double.name,"==");assert.equal(double.selector,"==(_)");assert.notEqual(triple.id,double.id);
});
