import test from "node:test";
import assert from "node:assert/strict";
import {highlightTelos,tokenLines} from "../src/lib/telos-highlight.mjs";
const roles=(s,token)=>highlightTelos(s).filter(t=>t.text===token).map(t=>t.role);
test("lossless tokenization and line preservation",()=>{
 const s='/// A comment\nconst data Value<T: Type>(_ value: T)\nlet x = "a \\"quoted\\" string" // x\n';
 assert.equal(highlightTelos(s).map(t=>t.text).join(""),s);
 assert.equal(tokenLines(s).map(r=>r.map(t=>t.text).join("")).join("\n"),s);
});
test("type lambdas, binders, applications and qualified projections",()=>{
 const s="type ListForm = <T: Type> =>> List<T>\ntype Payload<S: Type> = <S as Iterate>::Item\nwhere S |= Iterate";
 assert(roles(s,"ListForm").includes("type-decl"));
 assert(roles(s,"T").includes("lambda-parameter"));
 assert(roles(s,"T").includes("generic-reference"));
 assert(roles(s,"S").includes("generic-parameter"));
 assert(roles(s,"=>>").includes("type-lambda"));
 assert(roles(s,"Item").includes("associated-type"));
 assert(roles(s,"|=").includes("constraint"));
});
test("labels, selectors, literals, annotations and unit suffixes",()=>{
 const s='@test\nfn price(_ x: Int, at rate: Int) -> Int { compute(x, at: 50kg) }';
 assert(roles(s,"@test").includes("attribute"));assert(roles(s,"compute").includes("selector"));assert(roles(s,"at").includes("label"));assert(roles(s,"50").includes("number"));assert(roles(s,"kg").includes("unit"));
});
test("comments and strings do not become declarations",()=>{
 assert.deepEqual(roles('// type T = Int\n"where A |= B"',"T"),[]);
});

test("associated declarations and kind arrows are distinct",()=>{
 const s="trait MapLike<F: Type -> Type> { type Item }\ntype MapForm = <T: Type> =>> F<T>";
 assert(roles(s,"Item").includes("associated-decl"));assert(roles(s,"->").includes("kind-arrow"));assert(roles(s,"<").includes("generic-delimiter"));
});

test("member declarations, field references and contextual keyword styling",()=>{
 const s="native class Box {\n  mut _value: Int\n  size -> Int = self._value\n  get(_ index: Int) -> Int { return self.size }\n  map<U>(_ f: U) -> U { return self.get(0) }\n}";
 assert(roles(s,"native").includes("modifier"));assert(roles(s,"class").includes("declaration-keyword"));assert(roles(s,"return").includes("control-keyword"));assert(roles(s,"_value").includes("field-decl"));assert(roles(s,"_value").includes("field"));assert(roles(s,"size").includes("property-decl"));assert(roles(s,"size").includes("property-access"));assert(roles(s,"get").includes("method-decl"));assert(roles(s,"get").includes("selector"));assert(roles(s,"map").includes("method-decl"));
});
test("stored properties, raw fields, and via-backed forms have distinct member roles",()=>{
 const s="class Fields {\n  _raw: Int\n  mut field via _field: Int\n  exposed via _raw\n  mut title: String\n  status = \"ready\"\n  count via mut _count: Int = 0\n  Self.version: String = \"1\"\n  mut Self.requests via _requests\n  kind=(_) via mut _kind\n  read() -> Int { return self._field }\n}";
 assert.deepEqual(roles(s,"field"),["property-decl"]);
 assert.deepEqual(roles(s,"exposed"),["property-decl"]);
 assert.deepEqual(roles(s,"title"),["property-decl"]);
 assert.deepEqual(roles(s,"status"),["property-decl"]);
 assert.deepEqual(roles(s,"count"),["property-decl"]);
 assert.deepEqual(roles(s,"version"),["property-decl"]);
 assert.deepEqual(roles(s,"requests"),["property-decl"]);
 assert.deepEqual(roles(s,"kind"),["property-decl"]);
 assert.deepEqual(roles(s,"via"),["relation-keyword","relation-keyword","relation-keyword","relation-keyword","relation-keyword"]);
 assert(roles(s,"mut").every(r=>r==="modifier"));
 assert.deepEqual(roles(s,"_raw"),["field-decl","field"]);
 assert.deepEqual(roles(s,"_field"),["field","field"]);
 assert.deepEqual(roles(s,"_count"),["field"]);
 assert.deepEqual(roles(s,"_requests"),["field"]);
 assert.deepEqual(roles(s,"_kind"),["field"]);
});
test("product components are distinct from callable parameters",()=>{
 const s="data Pair<T>(_ value: T, _ count: Int)\nfn run(_ value: Int) -> Int { return value }";
 assert(roles(s,"value").includes("field-decl"));assert(roles(s,"count").includes("field-decl"));assert.equal(roles(s,"value").filter(r=>r==="field-decl").length,1);
});


import {declarationLabelTokens} from "../src/lib/declaration-label.mjs";
test("compact navigation declarations preserve selector spelling and contextual syntax roles",()=>{
 const cases=[
  [{kind:"method",name:"**",selector:"**(_)"},"**","operator-method"],
  [{kind:"method",name:"===",selector:"===(_)"},"===","operator-method"],
  [{kind:"method",name:"insert",selector:"insert(_, at: _)"},"at","label"],
  [{kind:"method",name:"**",selector:"**(from: _)"},"from","label"],
  [{kind:"property",name:"size",selector:"size"},"size","property-decl"],
  [{kind:"method",name:"kind",selector:"kind=(_)",selectorKind:"setter"},"kind","property-decl"],
  [{kind:"class",name:"List"},"List","type-decl"],
  [{kind:"data",name:"retry",isAttribute:true},"retry","attribute"],
  [{kind:"initializer",name:"Self",selector:"call()"},"call","constructor-head"],
  [{kind:"subscript",name:"[_]",selector:"[_]=(_)"},"[","punctuation"]
 ];
 for(const [entry,text,role] of cases){
  const tokens=declarationLabelTokens(entry);
  assert.equal(tokens.map(t=>t.text).join(""),entry.selector||entry.name);
  assert(tokens.some(t=>t.text===text&&t.role===role),JSON.stringify(entry));
 }
});

test("logical keywords and operator methods",()=>{
 const s=`trait Number {
 +(_ other: Self) -> Self
 /(_ other: Self) -> Self
 - -> Self
}
fn check() { a + b and not c or d }
where T |= Number`;
 for(const word of ["and","not","or","where"])assert.deepEqual(roles(s,word),["keyword"]);
 assert.deepEqual(roles(s,"+"),["operator-method","operator"]);
 assert.deepEqual(roles(s,"/"),["operator-method"]);
 assert.deepEqual(roles(s,"-"),["operator-method"]);
});

test("constructor heads, boundary values and logical operator declarations",()=>{
 const s=`class Example {
  init Self(_ value: Dynamic) { self.value = value }
  Self() -> Self { return self }
  self() -> Self { return self }
  native and(_ other: Bool) -> Bool
  native or(_ other: Bool) -> Bool
  const native not -> Bool
  run() -> Bool { return true and not false or self.not }
 }`;
 assert.deepEqual(roles(s,"init"),["declaration-keyword"]);
 assert.deepEqual(roles(s,"Self"),["constructor-head","constructor-head","receiver","receiver"]);
 assert.deepEqual(roles(s,"self"),["receiver","receiver","constructor-head","receiver","receiver"]);
 assert.deepEqual(roles(s,"Dynamic"),["boundary"]);
 assert.deepEqual(roles(s,"and"),["word-operator-method","keyword"]);
 assert.deepEqual(roles(s,"or"),["word-operator-method","keyword"]);
 assert.deepEqual(roles(s,"not"),["word-operator-method","keyword","word-operator-method"]);
 assert.deepEqual(roles(s,"true"),["literal"]);assert.deepEqual(roles(s,"false"),["literal"]);
 assert.equal(declarationLabelTokens({kind:"method",name:"and",selector:"and(_)"} )[0].role,"word-operator-method");
 assert.equal(declarationLabelTokens({kind:"const",name:"Dynamic"})[0].role,"boundary");
});

test("triple equality is a single lossless operator token in declarations and expressions",()=>{
 const s=`trait Equality {
  ===(_ other: Self) -> Bool
  ==(_ other: Self) -> Bool
}
fn check(_ a: Any, _ b: Any) -> Bool { return a === b and a == b }`;
 const tokens=highlightTelos(s);
 assert.equal(tokens.map(t=>t.text).join(""),s);
 assert.deepEqual(roles(s,"==="),["operator-method","constraint"]);
 assert.deepEqual(roles(s,"=="),["operator-method","constraint"]);
 assert.deepEqual(roles(s,"="),[]);
 const label=declarationLabelTokens({kind:"method",name:"===",selector:"===(_)"});
 assert.deepEqual(label[0],{text:"===",role:"operator-method"});
});
