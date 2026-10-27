import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import type { ApiSymbol, Member } from "../src/schema/api-docs.ts";
import { memberSections, shapeOf, tocEntries } from "../src/lib/sections.ts";

const small = JSON.parse(readFileSync(new URL("../fixtures/small/api-docs.json", import.meta.url), "utf8"));
const member = (name: string, group: string, extra: Record<string, unknown> = {}) => ({
  identityKey: `test:${name}`,
  id: `S#${name}`,
  anchor: name,
  group,
  kind: group === "methods" ? "method" : group === "fields" ? "field" : group === "components" ? "component" : "variant",
  flags: { abstract: false, final: false, native: false, primitive: false },
  name,
  signature: [],
  ...extra,
}) as unknown as Member;
const symbol = (kind: ApiSymbol["kind"], members: Member[]) => ({
  ...small.symbols[0],
  id: "S",
  identityKey: "test:S",
  name: "S",
  kind,
  shape: kind === "class" ? { kind: "class", effectiveSuperclass: null, superclassOrigin: "root", metaclass: "test:S:class" }
    : kind === "trait" ? { kind: "trait", refines: [] }
    : kind === "data" ? { kind: members.some((m) => m.kind === "variant") ? "dataSum" : "dataProduct" }
    : { kind: "function" },
  relationships: [],
  members,
} as ApiSymbol);

test("AT-UI-5: empty sections are not rendered and the TOC has no entry for them", () => {
  const s = symbol("class", [member("go", "methods", { side: "instance" })]);
  const sections = memberSections(s);
  assert.deepEqual(sections.map((section) => section.id), ["instanceMethods"]);
  assert.deepEqual(tocEntries(s, sections).map((entry) => entry.id), ["overview", "instanceMethods"]);
  assert.deepEqual(tocEntries(symbol("class", []), []).map((entry) => entry.id), ["overview"]);
});

test("a class lists storage, then constructors, then instance and class methods", () => {
  const s = symbol("class", [
    member("c", "methods", { side: "class" }),
    member("i", "methods", { side: "instance" }),
    member("new", "constructors"),
    member("_n", "fields"),
  ]);
  assert.deepEqual(memberSections(s).map((section) => section.title), ["Storage", "Constructors", "Instance methods", "Class methods"]);
});

test("data components and variants stay inline with the declaration while methods remain sections", () => {
  assert.equal(shapeOf(symbol("data", [member("A", "variants")])), "sum");
  assert.equal(shapeOf(symbol("data", [member("x", "components")])), "product");
  assert.deepEqual(memberSections(symbol("data", [member("go", "methods"), member("A", "variants")])).map((section) => section.id), ["instanceMethods"]);
  assert.deepEqual(memberSections(symbol("data", [member("x", "components")])).map((section) => section.id), []);
  assert.deepEqual(memberSections(symbol("trait", [member("run", "methods"), member("Item", "associatedTypes")])).map((section) => section.title), ["Associated types", "Requirements"]);
});

test("a group a shape does not name still renders, after the named ones", () => {
  const s = symbol("class", [member("x", "typeMembers"), member("go", "methods")]);
  assert.deepEqual(memberSections(s).map((section) => section.id), ["instanceMethods", "typeMembers"]);
});

test("the page renders sections from the same list as the TOC", () => {
  const page = readFileSync(new URL("../src/components/docs/symbol-page.tsx", import.meta.url), "utf8");
  assert.ok(page.includes("tocEntries(symbol, groups, links.relationships)") && page.includes("memberSections(symbol)"));
});

test("AT-DATA-4: a sum over the threshold folds the remainder and the count equals it", async () => {
  const { elide, VARIANT_ELISION_THRESHOLD } = await import("../src/lib/sections.ts");
  const variants = Array.from({ length: VARIANT_ELISION_THRESHOLD + 3 }, (_, index) => index);
  const { shown, folded } = elide(variants, VARIANT_ELISION_THRESHOLD);
  assert.equal(shown.length, VARIANT_ELISION_THRESHOLD);
  assert.equal(folded.length, 3);
  assert.equal(elide([1, 2], VARIANT_ELISION_THRESHOLD).folded.length, 0);
});

test("AT-SIDE-2: only class-side methods and constructors take a `Self.` receiver", async () => {
  const { needsSelfReceiver } = await import("../src/lib/sections.ts");
  assert.ok(needsSelfReceiver({ side: "class", kind: "constructor" }));
  assert.ok(needsSelfReceiver({ side: "class", kind: "method" }));
  assert.ok(!needsSelfReceiver({ side: "instance", kind: "method" }));
  assert.ok(!needsSelfReceiver({ kind: "variant" }));
});

test("AT-STOR-3/4: a field's hover note names its mutability and, when not authored, where its type came from", async () => {
  const { fieldNote } = await import("../src/lib/sections.ts");
  assert.equal(fieldNote({ kind: "field", side: "instance", mutability: "mutable", typeProvenance: "declared" }), "Mutable instance field");
  assert.equal(fieldNote({ kind: "field", side: "instance", mutability: "immutable", typeProvenance: "declared" }), "Immutable instance field");
  assert.equal(fieldNote({ kind: "field", side: "instance", mutability: "mutable", typeProvenance: "compilerInferred" }), "Mutable instance field · Compiler inferred");
  assert.equal(fieldNote({ kind: "method", side: "instance" }), undefined);
});
