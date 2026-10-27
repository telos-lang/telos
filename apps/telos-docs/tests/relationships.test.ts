import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { parseBundle } from "../src/schema/api-docs.ts";
import { ancestorChain, stripRows } from "../src/lib/relationships.ts";
import { buildTree } from "../src/lib/module-tree.ts";

const small = JSON.parse(readFileSync(new URL("../fixtures/small/api-docs.json", import.meta.url), "utf8"));
const symbol = (id: string, extra: Record<string, unknown> = {}) => parseBundle({ ...small, symbols: [{ ...small.symbols[0], id, name: id, members: [], ...extra }] }).symbols[0]!;
const source = (path: string) => readFileSync(new URL(`../src/${path}`, import.meta.url), "utf8");

test("hierarchy is the ancestor chain ending at the page's class, and survives an unpublished root", () => {
  const object = symbol("Object");
  const base = symbol("Base", { superclass: "Object" });
  const derived = symbol("Derived", { superclass: "Base" });
  const table = new Map([object, base, derived].map((s) => [s.id, s]));
  assert.deepEqual(ancestorChain(derived, (id) => table.get(id)), ["Object", "Base", "Derived"]);
  assert.deepEqual(ancestorChain(derived, (id) => (id === "Object" ? undefined : table.get(id))), ["Object", "Base", "Derived"]);
  assert.deepEqual(ancestorChain(object, (id) => table.get(id)), ["Object"]);
});

test("a superclass cycle terminates", () => {
  const a = symbol("A", { superclass: "B" });
  const b = symbol("B", { superclass: "A" });
  const table = new Map([a, b].map((s) => [s.id, s]));
  assert.deepEqual(ancestorChain(a, (id) => table.get(id)), ["B", "A"]);
});

test("strip rows appear only when nonempty", () => {
  assert.deepEqual(stripRows(symbol("Plain"), () => undefined), []);
  const rows = stripRows(symbol("C", { superclass: "Object", conformances: ["T"], metaclass: "C:class" }), () => undefined);
  assert.deepEqual(rows.map((row) => row.label), ["Conforms to", "Metaclass", "Hierarchy"]);
  assert.deepEqual(rows[1]?.ids, ["C:class"]);
});

test("a metaclass page names its instance class and its metaclass ancestry (AT-GRAPH-7, UI half)", () => {
  const meta = symbol("m.C:class", { kind: "metaclass", superclass: "m.B:class" });
  const parent = symbol("m.B:class", { kind: "metaclass" });
  const table = new Map([meta, parent].map((s) => [s.id, s]));
  const rows = stripRows(meta, (id) => table.get(id));
  assert.deepEqual(rows.map((row) => [row.label, row.ids]), [["Instance class", ["m.C"]], ["Hierarchy", ["m.B:class", "m.C:class"]]]);
});

test("metaclass pages stay out of module listings and the module tree", () => {
  const bundle = parseBundle({ ...small, modules: [], symbols: [{ ...small.symbols[0], id: "m.C", module: ["m"], members: [] }, { ...small.symbols[0], id: "m.C:class", name: "C class", kind: "metaclass", module: ["m"], members: [] }] });
  assert.deepEqual(buildTree(bundle.modules, bundle.symbols)[0]!.symbols.map((s) => s.id), ["m.C"]);
});

test("the graph section parses with lattice flags and the new relationship kinds", () => {
  const graph = {
    nodes: [
      { id: "foundation::Any", kind: "foundation", displayName: "Any", qualifiedName: "Any", package: "builtin", lattice: "top" },
      { id: "m.C", kind: "class", displayName: "C", qualifiedName: "m.C", module: ["m"], package: "p", counts: { classMethods: 1 }, headline: "is Object", lattice: "inside" },
    ],
    edges: [{ source: "m.C", target: "foundation::Any", kind: "subtypes" }],
    modes: ["object", "lattice"],
  };
  assert.equal(parseBundle({ ...small, graph }).graph?.nodes[0]?.lattice, "top");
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
