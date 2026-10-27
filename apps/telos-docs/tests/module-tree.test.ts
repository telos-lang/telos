import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { parseBundle } from "../src/schema/api-docs.ts";
import { branchKeys, buildTree, filterTree, visibleRows } from "../src/lib/module-tree.ts";

const small = JSON.parse(readFileSync(new URL("../fixtures/small/api-docs.json", import.meta.url), "utf8"));
const sym = (id: string, module: string[]) => ({ ...small.symbols[0], id, name: id.split(".").pop(), module, members: [] });
const bundle = parseBundle({
  ...small,
  modules: [],
  symbols: [sym("collections.iteration.Iterator", ["collections", "iteration"]), sym("collections.array.Array", ["collections", "array"]), sym("root.Top", [])],
});
const tree = buildTree(bundle.modules, bundle.symbols);

test("modules form a hierarchy with empty intermediate branches", () => {
  assert.deepEqual(tree.map((node) => node.name), ["(root)", "collections"]);
  const collections = tree.find((node) => node.name === "collections")!;
  assert.equal(collections.real, false);
  assert.deepEqual(collections.children.map((node) => node.name), ["array", "iteration"]);
  assert.deepEqual(collections.children[1]!.symbols.map((symbol) => symbol.name), ["Iterator"]);
});

test("AT-UI-8: a collapsed tree shows only roots; the active branch opens", () => {
  assert.deepEqual(visibleRows(tree, new Set()).map((row) => row.key), ["m:", "m:collections"]);
  const open = new Set(branchKeys(["collections", "iteration"]));
  const keys = visibleRows(tree, open).map((row) => row.key);
  assert.ok(keys.includes("m:collections.iteration") && keys.includes("s:collections.iteration.Iterator"));
  assert.ok(!keys.includes("s:collections.array.Array"), "a sibling branch stays closed");
});

test("the filter keeps matches with their ancestors and the active branch", () => {
  const found = filterTree(tree, "iter");
  assert.deepEqual(found.map((node) => node.name), ["collections"]);
  assert.deepEqual(found[0]!.children.map((node) => node.name), ["iteration"]);
  const withActive = filterTree(tree, "iter", ["collections", "array"]);
  assert.deepEqual(withActive[0]!.children.map((node) => node.name), ["array", "iteration"]);
  assert.equal(filterTree(tree, "").length, tree.length);
  assert.deepEqual(filterTree(tree, "nomatch"), []);
});

test("AT-UI-8: the sidebar has no all-caps module labels", () => {
  const source = readFileSync(new URL("../src/components/docs/module-tree.tsx", import.meta.url), "utf8");
  assert.ok(!/uppercase/.test(source));
  assert.match(source, /role="tree"/);
});
