import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { parseBundle } from "../src/schema/api-docs.ts";
import { documentsFromSymbols, hitPath, parseQuery, search } from "../src/lib/search.ts";

const small = JSON.parse(readFileSync(new URL("../fixtures/small/api-docs.json", import.meta.url), "utf8"));
const sym = (id: string, kind: string, module: string[], members: unknown[] = [], summary = "") => ({ ...small.symbols[0], id, name: id.split(".").pop(), kind, module, summary, members });
const m = (name: string, summary = "") => ({ id: "x", anchor: `${name}:instance`, group: "methods", kind: "method", name, signature: [], summary });
const bundle = parseBundle({
  ...small,
  symbols: [
    sym("collections.iteration.Iterator", "trait", ["collections", "iteration"], [m("next", "Advances.")], "Produces items one at a time."),
    sym("collections.iteration.MappedIterator", "class", ["collections", "iteration"]),
    sym("collections.interval.Interval", "data", ["collections", "interval"], [], "A span of values."),
    sym("object.Object", "class", ["object"]),
  ],
});
const docs = documentsFromSymbols(bundle.symbols);
const ids = (q: string) => search(docs, q).map((doc) => doc.id);

test("the grammar separates operators, qualified lookups and words", () => {
  assert.deepEqual(parseQuery("kind:trait type:data module:Collections.iteration Iterator.next text"), {
    kinds: ["trait", "data", "enum"],
    modules: ["collections.iteration"],
    terms: ["text"],
    qualified: ["iterator.next"],
  });
  assert.deepEqual(parseQuery("kind:"), { kinds: [], modules: [], terms: [], qualified: [] });
  assert.deepEqual(parseQuery("a:b").terms, ["a:b"]);
});

test("free text ranks an exact name over a prefix over a summary match", () => {
  assert.deepEqual(ids("iterator").slice(0, 2), ["collections.iteration.Iterator", "collections.iteration.MappedIterator"]);
  assert.ok(ids("span").includes("collections.interval.Interval"), "summary words are searched");
});

test("kind: and type: restrict the kind, and type:data covers enums", () => {
  assert.deepEqual(ids("kind:trait iter"), ["collections.iteration.Iterator"]);
  assert.deepEqual(ids("type:data"), ["collections.interval.Interval"]);
});

test("module: restricts to a module path prefix", () => {
  assert.ok(ids("module:collections.iteration iter").every((id) => id.startsWith("collections.iteration.")));
  assert.deepEqual(ids("module:object"), ["object.Object"]);
});

test("a qualified lookup finds the member under its owner", () => {
  assert.deepEqual(ids("Iterator.next"), ["collections.iteration.Iterator#next:instance"]);
  assert.deepEqual(ids("Mapped.next"), []);
});

test("an empty query lists nothing and a miss lists nothing", () => {
  assert.deepEqual(ids("  "), []);
  assert.deepEqual(ids("zzzzz"), []);
});

test("a hit routes to its page, a member to its anchor", () => {
  const next = docs.find((doc) => doc.displayName === "next")!;
  assert.deepEqual(hitPath(next), { symbol: "collections.iteration.Iterator", hash: "next:instance" });
  assert.deepEqual(hitPath(docs[0]!), { symbol: "collections.iteration.Iterator" });
});
