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

test("dangling link target is rejected", () => {
  const bundle = load("small");
  bundle.symbols[0]!.signature.push({ kind: "type", text: "X", target: "nope.X" });
  assert.throws(() => parseBundle(bundle), /unknown link target nope.X/);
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

test("collection rejects repeated stable API entity identities", () => {
  const small = load("small");
  const identified = {
    ...small,
    symbols: small.symbols.map((symbol, index) => ({ ...symbol, identityKey: "stable-" + index })),
  };
  const duplicate = {
    ...identified,
    package: { name: "other", version: identified.package.version },
    symbols: identified.symbols.map((symbol, index) => ({
      ...symbol,
      identityKey: index === 0 ? identified.symbols[0]!.identityKey : symbol.identityKey,
    })),
  };
  assert.throws(
    () => parseCollection({ schema: 2, defaultPackage: identified.package, packages: [identified, duplicate] }),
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
  const root = { owner: "declaration-key", role: "Superclass" as const, ordinal: 0, value: { Type: 0 } };
  bundle.symbols[0]!.identityKey = root.owner;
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
  symbol.members.push({ identityKey: owner, id: "S#f", anchor: "f", group: "methods", kind: "method", name: "f", signature: [], summary: "", body: "", params: [], typeParamDocs: [], raises: [], examples: [], seeAlso: [] });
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
