import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import type { ApiSymbol, Relationship } from "../src/schema/api-docs.ts";
import { ancestorChain, stripRows } from "../src/lib/relationships.ts";
import { buildTree } from "../src/lib/module-tree.ts";

const small = JSON.parse(readFileSync(new URL("../fixtures/small/api-docs.json", import.meta.url), "utf8"));
const symbol = (id: string, kind: ApiSymbol["kind"] = "class") => ({
  ...small.symbols[0],
  id,
  identityKey: `key:${id}`,
  name: id,
  kind,
  relationships: [],
  members: [],
} as ApiSymbol);
const edge = (source: string, target: string, kind: Relationship["kind"]): Relationship => ({
  source,
  target,
  sourceEntityKey: `key:${source}`,
  targetEntityKey: `key:${target}`,
  kind,
});
const source = (path: string) => readFileSync(new URL(`../src/${path}`, import.meta.url), "utf8");

test("hierarchy follows typed inheritance edges and preserves an unpublished root", () => {
  const object = symbol("Object");
  const base = symbol("Base");
  const derived = symbol("Derived");
  const edges = [edge("Base", "Object", "inherits"), edge("Derived", "Base", "inherits")];
  const table = new Map([object, base, derived].map((s) => [s.id, s]));
  assert.deepEqual(ancestorChain(derived, (id) => table.get(id), edges), ["Object", "Base", "Derived"]);
  assert.deepEqual(ancestorChain(derived, (id) => (id === "Object" ? undefined : table.get(id)), edges), ["Object", "Base", "Derived"]);
  assert.deepEqual(ancestorChain(object, (id) => table.get(id), edges), ["Object"]);
});

test("a superclass cycle terminates", () => {
  const a = symbol("A");
  const b = symbol("B");
  const edges = [edge("A", "B", "inherits"), edge("B", "A", "inherits")];
  const table = new Map([a, b].map((s) => [s.id, s]));
  assert.deepEqual(ancestorChain(a, (id) => table.get(id), edges), ["B", "A"]);
});

test("strip rows appear only when typed relationships provide data", () => {
  const plain = symbol("Plain");
  assert.deepEqual(stripRows(plain, () => undefined, []), []);
  const c = symbol("C");
  const edges = [edge("C", "Object", "inherits"), edge("C", "T", "conformsTo"), edge("C", "C:class", "metaclassOf")];
  const rows = stripRows(c, () => undefined, edges);
  assert.deepEqual(rows.map((row) => row.label), ["Conforms to", "Metaclass", "Hierarchy"]);
  assert.deepEqual(rows[1]?.ids, ["C:class"]);
});

test("a metaclass page names its instance class and its typed metaclass ancestry (AT-GRAPH-7, UI half)", () => {
  const instance = symbol("m.C");
  const parentInstance = symbol("m.B");
  const meta = symbol("m.C:class", "metaclass");
  const parent = symbol("m.B:class", "metaclass");
  const edges = [
    edge("m.C", "m.C:class", "metaclassOf"),
    edge("m.B", "m.B:class", "metaclassOf"),
    edge("m.C:class", "m.B:class", "inherits"),
    edge("m.B:class", "Object:class", "inherits"),
  ];
  const table = new Map([instance, parentInstance, meta, parent].map((s) => [s.id, s]));
  const rows = stripRows(meta, (id) => table.get(id), edges);
  assert.deepEqual(rows.map((row) => [row.label, row.ids]), [["Instance class", ["m.C"]], ["Hierarchy", ["Object:class", "m.B:class", "m.C:class"]]]);
});

test("metaclass pages stay out of module listings and the module tree", () => {
  const regular = symbol("m.C");
  const meta = symbol("m.C:class", "metaclass");
  const tree = buildTree([], [regular, meta]);
  assert.deepEqual(tree[0]!.symbols.map((s) => s.id), ["m.C"]);
});

test("AT-CLASS-2: no page text contains `Extends:`", () => {
  assert.ok(!source("components/docs/symbol-page.tsx").includes("Extends"));
});

test("AT-SIDE-6: member rows render no side or kind badge", () => {
  const list = source("components/docs/member-list.tsx");
  assert.ok(!/member\.side &&|<SymbolKind/.test(list), "member row still renders a side/kind badge");
});

test("AT-UI-6: no per-member filler; one empty-state sentence for an undocumented declaration", () => {
  assert.ok(!source("components/docs/member-list.tsx").includes("Undocumented"));
  const page = source("components/docs/symbol-page.tsx");
  assert.ok(!page.includes("Undocumented."));
  assert.ok(page.includes("No documentation has been written for this declaration."));
});
