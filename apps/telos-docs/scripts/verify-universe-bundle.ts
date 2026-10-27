import assert from "node:assert/strict";
import { readFileSync, statSync } from "node:fs";
import { resolve } from "node:path";
import { apiDocBundleSchema } from "../src/schema/api-docs";

const file = process.argv[2];
if (!file) throw new Error("Usage: pnpm verify:universe <api-docs.json>");
const path = resolve(file);
const raw: unknown = JSON.parse(readFileSync(path, "utf8"));
const bundle = apiDocBundleSchema.parse(raw);
assert.ok(bundle.graph, "the Universe bundle must contain its typed graph");

const symbol = (name: string, kind: string) => {
  const found = bundle.symbols.find((candidate) => candidate.name === name && candidate.kind === kind);
  assert.ok(found, `missing Universe ${kind} ${name}`);
  return found;
};
const object = symbol("Object", "class");
const objectMeta = symbol("Object class", "metaclass");
const classClass = symbol("Class", "class");
const metaclassClass = symbol("Metaclass", "class");
const mapped = symbol("MappedIterator", "class");
const mappedMeta = symbol("MappedIterator class", "metaclass");
const iterator = symbol("Iterator", "trait");
const iterable = symbol("Iterable", "trait");

assert.equal(object.shape.kind, "class");
if (object.shape.kind === "class") {
  assert.equal(object.shape.superclassOrigin, "root");
  assert.equal(object.shape.effectiveSuperclass, null);
  assert.ok(object.relationships.some((edge) => edge.kind === "metaclassOf" && edge.targetEntityKey === objectMeta.identityKey));
}
assert.equal(objectMeta.shape.kind, "metaclass");
if (objectMeta.shape.kind === "metaclass") {
  assert.equal(objectMeta.shape.effectiveSuperclass, classClass.identityKey);
  assert.ok(objectMeta.relationships.some((edge) => edge.kind === "inherits" && edge.targetEntityKey === classClass.identityKey));
  assert.ok(objectMeta.relationships.some((edge) => edge.kind === "instanceOf" && edge.targetEntityKey === metaclassClass.identityKey));
}
assert.equal(mapped.shape.kind, "class");
if (mapped.shape.kind === "class") {
  assert.equal(mapped.shape.superclassOrigin, "implicitObject");
  assert.equal(mapped.shape.effectiveSuperclass, object.identityKey);
}
assert.equal(mappedMeta.shape.kind, "metaclass");
if (mappedMeta.shape.kind === "metaclass") assert.equal(mappedMeta.shape.instanceClass, mapped.identityKey);
assert.ok(bundle.graph.edges.some((edge) => edge.kind === "instanceOf" && edge.source === mappedMeta.id && edge.target === metaclassClass.id));
assert.equal(iterator.shape.kind, "trait");
assert.ok(!iterator.relationships.some((edge) => edge.kind === "metaclassOf"), "traits must not gain fake metaclasses");

const classSideMember = mapped.members.find((member) => member.side === "class");
assert.ok(classSideMember, "MappedIterator provides a class-side callable");
assert.ok(mappedMeta.members.some((member) => member.identityKey === classSideMember.identityKey), "metaclass view reuses the canonical member identity");
assert.ok(!classSideMember.signature.map((span) => span.text).join("").includes("@class"));

assert.ok(bundle.symbols.some((candidate) => candidate.kind === "data" && candidate.shape.kind === "dataProduct"));
assert.ok(bundle.symbols.some((candidate) => candidate.kind === "data" && candidate.shape.kind === "dataSum"));
const variantFieldOwner = bundle.symbols.find((candidate) => candidate.members.some((member) => member.kind === "variantField"));
assert.ok(variantFieldOwner, "Universe includes a typed sum-variant payload field");
const variantField = variantFieldOwner.members.find((member) => member.kind === "variantField")!;
assert.ok(variantField.parentEntityKey, "variant fields retain their typed Variant parent in the bundle");
assert.ok(variantFieldOwner.members.some((member) => member.kind === "variant" && member.identityKey === variantField.parentEntityKey));
assert.ok(variantField.signature.some((span) => span.targetEntityKey === variantField.identityKey), "variant field signatures resolve to their stable anchor");
const iteratorItem = iterator.members.find((member) => member.kind === "associatedType");
assert.ok(iteratorItem);
assert.equal(iteratorItem.name, "Item");
assert.ok(!/^\d+$/.test(iteratorItem.name), "associated members use their declared source names");
assert.ok(bundle.symbols.some((candidate) => candidate.members.some((member) => member.kind === "typeMember" && member.name.length > 0)));
const mutableField = bundle.symbols.flatMap((candidate) => candidate.members).find((member) => member.kind === "field" && member.mutability === "mutable");
assert.ok(mutableField, "Universe includes a mutable stored field");
assert.ok(["declared", "compilerInferred", "trustedNative", "generated", "unknown", "dynamic"].includes(mutableField.typeProvenance ?? ""));
assert.ok(!mutableField.signature.map((span) => span.text).join("").match(/\b(?:let|var)\b/), "stored field signatures use storage presentation rather than local-binding syntax");
assert.ok(bundle.symbols.flatMap((candidate) => candidate.members).some((member) => member.kind === "field" && member.side === "class"));

const iterableSignature = iterable.signature.map((span) => span.text).join("");
assert.ok(iterableSignature.includes("where"), "generic trait bounds remain visible in the Universe signature");
assert.ok(iterableSignature.includes("Iterator"), "generic constraints use the source trait name");
const foundation = new Map(bundle.graph.nodes.filter((node) => node.kind === "foundation").map((node) => [node.displayName, node.lattice]));
assert.equal(foundation.get("Any"), "top");
assert.equal(foundation.get("Never"), "bottom");
assert.equal(foundation.get("Dynamic"), "outside");
for (const foundationName of ["Unit", "Type"]) assert.ok(foundation.has(foundationName), `${foundationName} has a presentation identity`);
assert.ok(!bundle.graph.edges.some((edge) => edge.source === "Dynamic" || edge.target === "Dynamic"), "Dynamic has no fake subtype edge");
assert.ok(bundle.referenceIndex.some((reference) => reference.state === "local"));
assert.ok(bundle.referenceIndex.some((reference) => reference.state === "external"));
assert.ok(!bundle.symbols.some((candidate) => candidate.kind as string === "enum"));
assert.ok(!bundle.symbols.some((candidate) => candidate.signature.some((span) => span.text === "type-lambda")), "type lambdas must retain their scoped structure in presentation");

console.log(JSON.stringify({
  result: "PASS",
  bundleBytes: statSync(path).size,
  symbols: bundle.symbols.length,
  references: bundle.referenceIndex.length,
  searchDocuments: bundle.searchDocuments.length,
  graphNodes: bundle.graph.nodes.length,
  graphEdges: bundle.graph.edges.length,
}, null, 2));
