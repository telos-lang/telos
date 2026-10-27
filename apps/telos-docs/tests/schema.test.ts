import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { parseBundle, parseCollection, parseDocumentationInput, type ApiDocBundle } from "../src/schema/api-docs.ts";

const load = (name: string): ApiDocBundle => JSON.parse(readFileSync(new URL(`../fixtures/${name}/api-docs.json`, import.meta.url), "utf8")) as ApiDocBundle;

test("fixtures validate", () => {
  for (const name of ["small", "comprehensive"]) assert.ok(parseBundle(load(name)).symbols.length > 0);
});

test("declaration and member documentation directives are preserved", () => {
  const bundle = load("comprehensive");
  const symbol = bundle.symbols[0]!;
  const member = symbol.members[0]!;
  symbol.params = [{ name: "items", description: "Values to insert." }];
  symbol.typeParamDocs = [{ name: "K", description: "The key type." }];
  symbol.returns = "The new key.";
  symbol.raises = [{ label: "CapacityError", target: "slotmap.CapacityError", description: "If the map is full." }];
  symbol.seeAlso = [{ label: "CapacityError", target: "slotmap.CapacityError" }];
  member.params = [{ name: "value", description: "The value to insert." }];
  member.typeParamDocs = [{ name: "V", description: "The value type." }];
  member.returns = "The inserted key.";
  member.raises = [{ label: "CapacityError", target: "slotmap.CapacityError", description: "If the map is full." }];
  member.seeAlso = [{ label: "CapacityError", target: "slotmap.CapacityError" }];

  const parsed = parseBundle(bundle);
  const parsedSymbol = parsed.symbols[0]!;
  const parsedMember = parsedSymbol.members[0]!;
  assert.equal(parsedSymbol.raises[0]?.target, "slotmap.CapacityError");
  assert.equal(parsedSymbol.typeParamDocs[0]?.name, "K");
  assert.equal(parsedSymbol.seeAlso[0]?.target, "slotmap.CapacityError");
  assert.equal(parsedMember.params[0]?.name, "value");
  assert.equal(parsedMember.typeParamDocs[0]?.name, "V");
  assert.equal(parsedMember.raises[0]?.description, "If the map is full.");
  assert.equal(parsedMember.seeAlso[0]?.target, "slotmap.CapacityError");
});

test("schema mismatch reports both versions", () => {
  assert.throws(() => parseBundle({ ...load("small"), schema: 1 }), /expected ApiDocBundle schema 2, received schema 1/);
});

test("legacy enum declaration kinds are rejected", () => {
  const bundle = load("comprehensive");
  const color = bundle.symbols.find((symbol) => symbol.name === "Color")!;
  (color as { kind: string }).kind = "enum";
  assert.throws(() => parseBundle(bundle));
});

test("variant fields retain a typed Variant parent", () => {
  const bundle = load("comprehensive");
  const symbol = bundle.symbols.find((candidate) => candidate.shape.kind === "dataSum")!;
  const variant = symbol.members.find((candidate) => candidate.kind === "variant")!;
  const field = {
    identityKey: "variantField:Color:Red:value",
    parentEntityKey: variant.identityKey,
    id: `${symbol.id}#Red.value:variantField`,
    anchor: "Red.value:variantField",
    group: "fields" as const,
    kind: "variantField" as const,
    name: "value",
    signature: [],
    summary: "",
    body: "",
    params: [],
    typeParamDocs: [],
    raises: [],
    seeAlso: [],
    examples: [],
    flags: { abstract: false, final: false, native: false, primitive: false },
  };
  symbol.members.push(field);
  bundle.referenceIndex.push({
    id: field.identityKey,
    displayName: field.name,
    qualifiedName: `${symbol.id}#Red.value`,
    kind: "variantField",
    state: "local",
    package: bundle.package.name,
  });
  bundle.searchDocuments.push({
    id: field.id,
    kind: field.kind,
    displayName: field.name,
    qualifiedName: `${symbol.id}#Red.value`,
    module: symbol.module,
    memberOf: symbol.id,
    tokens: ["value"],
  });
  assert.ok(parseBundle(bundle));

  const invalid = structuredClone(bundle);
  invalid.symbols.find((candidate) => candidate.shape.kind === "dataSum")!.members.at(-1)!.parentEntityKey = symbol.identityKey;
  assert.throws(() => parseBundle(invalid), /variant fields require a typed Variant parent/);
});

test("dangling link target is rejected", () => {
  const bundle = load("small");
  bundle.symbols[0]!.signature.push({ kind: "type", text: "X", target: "nope.X" });
  assert.throws(() => parseBundle(bundle), /unknown link target nope.X/);
});

test("signature links may target a published member route", () => {
  const bundle = load("comprehensive");
  const owner = bundle.symbols.find((symbol) => symbol.members.length > 0)!;
  const member = owner.members[0]!;
  owner.signature.push({ kind: "identifier", text: member.name, target: member.id });
  assert.ok(parseBundle(bundle));
});

test("a signature ref missing from the reference index is rejected (AT-REF-5)", () => {
  const bundle = load("small");
  bundle.symbols[0]!.signature.push({ kind: "type", text: "X", ref: "nope.X" });
  assert.throws(() => parseBundle(bundle), /unknown reference nope.X/);
});

test("external references need only an index entry, not a published target", () => {
  const bundle = load("small");
  bundle.referenceIndex.push({ id: "core.Object", displayName: "Object", qualifiedName: "core.Object", kind: "class", state: "external" });
  bundle.symbols[0]!.signature.push({ kind: "type", text: "Object", ref: "core.Object" });
  assert.ok(parseBundle(bundle));
});

test("duplicate reference ids are rejected", () => {
  const bundle = load("small");
  const reference = { id: "core.Object", displayName: "Object", qualifiedName: "core.Object", kind: "class" as const, state: "external" as const };
  bundle.referenceIndex.push(reference, reference);
  assert.throws(() => parseBundle(bundle), /duplicate reference/);
});

test("duplicate anchors are rejected", () => {
  const bundle = load("comprehensive");
  const symbol = bundle.symbols[0]!;
  symbol.members[1]!.anchor = symbol.members[0]!.anchor;
  assert.throws(() => parseBundle(bundle), /duplicate anchor/);
});

test("collection requires a present default package and unique identities", () => {
  const small = load("small");
  assert.equal(parseCollection({ schema: 2, defaultPackage: small.package, packages: [small] }).packages.length, 1);
  assert.throws(() => parseCollection({ schema: 2, defaultPackage: { name: "absent", version: "1" }, packages: [small] }), /default package absent@1 is not in the collection/);
  assert.throws(() => parseCollection({ schema: 2, defaultPackage: small.package, packages: [small, small] }), /duplicate package/);
});

test("references to another package in the collection are marked collection-local", () => {
  const source = load("small");
  const target = load("comprehensive");
  const targetSymbol = target.symbols.find((symbol) => symbol.kind === "class")!;
  const targetMember = targetSymbol.members.find((member) => member.identityKey)!;
  source.referenceIndex.push({
    id: targetSymbol.identityKey,
    displayName: targetSymbol.name,
    qualifiedName: targetSymbol.id,
    kind: targetSymbol.kind,
    state: "external",
  });
  source.referenceIndex.push({
    id: targetMember.identityKey,
    displayName: targetMember.name,
    qualifiedName: targetMember.id,
    kind: targetMember.kind,
    state: "external",
  });

  const collection = parseCollection({ schema: 2, defaultPackage: source.package, packages: [source, target] });
  const references = collection.packages[0]!.referenceIndex.filter((candidate) => [targetSymbol.identityKey, targetMember.identityKey].includes(candidate.id));
  assert.equal(references.length, 2);
  for (const reference of references) {
    assert.equal(reference.state, "collection");
    assert.equal(reference.package, target.package.name);
  }
});

test("collection rejects repeated stable API entity identities", () => {
  const small = load("small");
  const duplicate = structuredClone(small);
  duplicate.package = { ...small.package, name: "other" };
  assert.throws(
    () => parseCollection({ schema: 2, defaultPackage: small.package, packages: [small, duplicate] }),
    /duplicate API entity identity/,
  );
});

test("collection input selects its declared default package", () => {
  const small = load("small");
  const result = parseDocumentationInput({ schema: 2, defaultPackage: small.package, packages: [small] });
  assert.equal(result.bundle.package.name, small.package.name);
  assert.ok(result.collection);
});

test("signature graph roots require the correct graph family and index", () => {
  const bundle = load("small");
  const graph = {
    types: [{}], kinds: [], parameters: [], current_parameters: [], rows: [], families: [], variants: [],
    static_domains: [], static_constructors: [], scoped: [], lambdas: [], variance_overrides: [],
  };
  const root = { owner: bundle.symbols[0]!.identityKey, role: "Superclass" as const, ordinal: 0, value: { Type: 0 } };
  assert.ok(parseBundle({ ...bundle, signatureTypes: { graph, roots: [root], facts: [], parameters: [], constraints: [] } }));
  assert.throws(() => parseBundle({ ...bundle, signatureTypes: { graph, roots: [{ ...root, owner: "missing" }], facts: [], parameters: [], constraints: [] } }), /signature record has no retained API owner/);
  assert.throws(() => parseBundle({ ...bundle, signatureTypes: { graph: null, roots: [root], facts: [], parameters: [], constraints: [] } }), /signature root has no graph/);
  assert.throws(() => parseBundle({ ...bundle, signatureTypes: { graph, roots: [{ ...root, value: { Type: 1 } }], facts: [], parameters: [], constraints: [] } }), /signature root is out of range/);
  const constraintRoot = { ...root, role: "Constraint", ordinal: 0 };
  const constraint = { owner: root.owner, ordinal: 0, kind: { Conforms: { subject: "Inference", trait_owner: {}, arguments: [0] } } };
  assert.ok(parseBundle({ ...bundle, signatureTypes: { graph, roots: [constraintRoot], facts: [], parameters: [], constraints: [constraint] } }));
  assert.throws(() => parseBundle({ ...bundle, signatureTypes: { graph, roots: [], facts: [], parameters: [], constraints: [constraint] } }), /constraint operand root is invalid/);
});

test("signature facts preserve declared state and callable parameter contracts", () => {
  const bundle = load("small");
  const owner = "callable-key";
  const symbol = bundle.symbols[0]!;
  symbol.members.push({ identityKey: owner, id: `${symbol.id}#f`, anchor: "f", group: "methods", kind: "method", name: "f", signature: [], flags: { abstract: false, final: false, native: false, primitive: false }, summary: "", body: "", params: [], typeParamDocs: [], raises: [], examples: [], seeAlso: [] });
  bundle.referenceIndex.push({ id: owner, displayName: "f", qualifiedName: `${symbol.id}#f`, kind: "method", state: "local", package: bundle.package.name });
  bundle.searchDocuments.push({ id: `${symbol.id}#f`, kind: "method", displayName: "f", qualifiedName: `${symbol.id}#f`, module: symbol.module, memberOf: symbol.id, tokens: ["f"] });
  const graph = {
    types: [{}], kinds: [], parameters: [], current_parameters: [], rows: [], families: [], variants: [],
    static_domains: [], static_constructors: [], scoped: [], lambdas: [], variance_overrides: [],
  };
  const roots = ["ParameterDeclared", "ParameterContract"].map((role) => ({ owner, role, ordinal: 0, value: { Type: 0 } }));
  const facts = ["ParameterDeclared", "ParameterContract"].map((role) => ({ owner, role, ordinal: 0, knowledge: { Declared: { state: "Canonical", basis: "SourceAnnotation" } } }));
  const parameters = [{ owner, ordinal: 0, local_name: "value", external_label: null, rest: "None", contract: "Fixed" }];
  const parsed = parseBundle({ ...bundle, signatureTypes: { graph, roots, facts, parameters, constraints: [] } });
  assert.deepEqual(parsed.signatureTypes.facts, facts);
  assert.deepEqual(parsed.signatureTypes.parameters, parameters);
  assert.throws(() => parseBundle({ ...bundle, signatureTypes: { graph, roots, facts, parameters: [{ ...parameters[0], rest: "invalid" }], constraints: [] } }));
});
