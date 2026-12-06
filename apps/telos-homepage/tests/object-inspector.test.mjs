import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
const snapshot=JSON.parse(fs.readFileSync(new URL("../.generated/book.json",import.meta.url),"utf8"));
const page=snapshot.pages.find(p=>p.id.endsWith("/14-inside-a-telos-object/README.md"));
const model=page.links["account.inspector.svg"].inspector;
test("inspector is projected with a finite reachable graph",()=>{
 assert.equal(model.root,"account");
 const seen=new Set(),queue=[model.root];
 while(queue.length){const id=queue.pop();if(seen.has(id))continue;seen.add(id);for(const edge of model.nodes[id].children)queue.push(edge.target);}
 assert.equal(seen.size,Object.keys(model.nodes).length);
});
test("required/closed/open projection results preserve distinct contracts",()=>{
 const n=model.nodes;
 const result=(id)=>n[id].children[0].target;
 assert.equal(result("requested-req"),"required-open");
 assert.equal(result("required-open-close"),"required-closed");
 assert.equal(result("required-closed-open"),"required-open");
 assert.equal(result("required-open-req"),"required-open");
 assert(n.requested.children.some(e=>e.target==="contract-flush"));
 assert(n["requested-closed"].children.some(e=>e.target==="contract-flush"));
 assert(!n["required-open"].children.some(e=>e.target==="contract-flush"));
 assert(!n["required-closed"].children.some(e=>e.target==="contract-flush"));
});

test("parameterized result mapping remains traversable",()=>{
 const n=model.nodes;
 assert.equal(n["requested-map"].children[0].target,"mapped-requested");
 assert.equal(n["mapped-requested"].children[0].target,"mapped-balance");
 assert.equal(n["mapped-balance"].children[0].target,"wrapped-int");
 assert.equal(n["wrapped-int"].children[1].target,"int");
 assert.equal(n["account-required"].children[0].target,"account-required-row");
});

test("tuple type packs and exact runtime Pack descriptor retain separate domains",()=>{
 const n=model.nodes;
 const target=(id,label)=>n[id].children.find(e=>e.label===label)?.target;
 assert.equal(n["tuple-value"].kind,"tuple");
 assert.equal(n["pack-value"].kind,"pack");
 assert.equal(target("tuple-positionals","Result"),"pos-types");
 assert.equal(n["pos-types"].kind,"type-pack");
 assert.equal(target("tuple-entries","Result"),"complete-types");
 assert.equal(target("tuple-at","Result"),"int");
 assert.equal(target("tuple-product-projection","Result"),"tuple-product-shape");
 assert.equal(target("pack-descriptor","shape"),"pack-shape");
 assert.equal(target("pack-element-label","label"),"sym-currency");
 assert.equal(target("pack-element-label","descriptor"),"string-descriptor");
 assert.equal(target("pack-shape","positionalTail"),"pack-closed");
 assert.equal(target("pack-shape","labeledTail"),"pack-closed");
});
test("nested values, exact variants and structural reflections are distinct",()=>{
 const n=model.nodes;
 const target=(id,label)=>n[id].children.find(e=>e.label===label)?.target;
 assert.equal(target("holder-value","address"),"address-value");
 assert.equal(target("status-of","Result"),"active-descriptor");
 assert.equal(target("active-descriptor","sum"),"status-descriptor");
 assert.equal(target("status-structural","variants"),"status-variants");
 assert.equal(target("active-structural","shape"),"active-product-shape");
 assert.equal(target("record-lookup-region","Result"),"lookup-region");
 assert.equal(target("record-lookup-missing","Result"),"lookup-missing");
 assert.equal(target("record-descriptor","row"),"record-row-descriptor");
 assert.equal(target("pattern-value","matches(#deposit(_))"),"yes");
 assert.equal(target("pattern-value","matches(#balance)"),"no");
});
test("descriptive reflection stays separate from semantic types and authority",()=>{
 const n=model.nodes;
 const target=(id,label)=>n[id].children.find(e=>e.label===label)?.target;
 assert.equal(target("account-of","Result"),target("account-reflect","Result"));
 assert.equal(n["account-form"].kind,"type-value");
 assert.equal(n["account-descriptor"].kind,"descriptor");
 assert.equal(target("account-surface-call","Result"),"account-surface-descriptor");
 assert.equal(target("account-surface-descriptor","Described surface"),"account-surface");
 assert.equal(target("method-some","payload"),"method-desc");
 assert.equal(target("method-desc","signature"),"deposit-signature");
 assert.equal(target("deposit-signature","result"),"int-descriptor");
 assert.equal(n["account-structural-call"].children[0].target,"nonstructural");
});

const extraModels=Object.fromEntries(["currency-envelope","specialized-carrier","attenuated-file"].map(name=>[name,page.links["examples/"+name+"/"+name+".inspector.svg"].inspector]));
test("all four snapshots have independent identities and finite reachable graphs",()=>{
 const models=[model,...Object.values(extraModels)];
 assert.equal(new Set(models.map(x=>x.id)).size,4);
 for(const m of models){
  const seen=new Set(),pending=[m.root];
  while(pending.length){const id=pending.pop();if(seen.has(id))continue;seen.add(id);assert(m.nodes[id]);for(const e of m.nodes[id].children)pending.push(e.target);}
  assert.equal(seen.size,Object.keys(m.nodes).length,m.id);
 }
});
test("currency-indexed data retains its static value argument as singleton descriptors",()=>{
 const n=extraModels["currency-envelope"].nodes;
 const target=(id,label)=>n[id].children.find(e=>e.label===label)?.target;
 assert.equal(target("envelope-type","Static argument C"),"usd-value");
 assert.equal(target("amount-usd-desc","arguments"),"usd-args");
 assert.equal(target("amount-eur-desc","arguments"),"eur-args");
 assert.equal(target("usd-singleton","value"),"usd-value");
 assert.equal(target("eur-singleton","value"),"eur-value");
 assert.equal(target("amount-of","Result"),target("amount-reflect","Result"));
});
test("inherited generic declaration and selected signature are distinct",()=>{
 const n=extraModels["specialized-carrier"].nodes;
 const target=(id,label)=>n[id].children.find(e=>e.label===label)?.target;
 assert.equal(target("generic-unwrap","Result type"),"dependent-item");
 assert.equal(target("effective-unwrap","Result type"),"int");
 assert.equal(target("effective-unwrap","Declaration"),"generic-unwrap");
 assert.equal(target("box-applied","T"),"carrier");
 assert.equal(target("item-projection","Result"),"int");
 assert.equal(target("selection","signature"),"signature");
 assert.equal(target("signature","result"),"int-desc");
});
test("delegated receiver keeps construction annotations separate from generated authority",()=>{
 const n=extraModels["attenuated-file"].nodes;
 const target=(id,label)=>n[id].children.find(e=>e.label===label)?.target;
 assert.equal(target("reader","Runtime class"),"generated-class");
 assert.equal(target("reader","Static type"),"reader-protocol");
 assert.equal(target("closed-projection","Result"),"reader-protocol");
 assert.equal(target("close-view","Result"),"reader-protocol");
 assert.equal(target("forward-method","Implementation kind"),"forward-kind");
 assert(!n["generated-surface"].children.some(e=>e.target==="write-route"));
 assert(!n["generated-class"].children.some(e=>e.target==="file-binding"));
 assert.equal(target("construction","Owner binding"),"file-binding");
 assert.equal(target("write-rejected","Result"),"true");
});
