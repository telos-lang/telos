import assert from "node:assert/strict";
import { test } from "node:test";
import { neighbourhood, viewOf } from "../src/lib/graph.ts";
import { NODE_HEIGHT, layoutLayers } from "../src/lib/graph-layout.ts";
import { graphSchema } from "../src/schema/api-docs.ts";

const node = (id: string, kind: string, extra: Record<string, unknown> = {}) => ({ id, identityKey: `key:${id}`, kind, displayName: id, qualifiedName: id, module: [], package: "p", ...extra });
const edge = (source: string, target: string, kind: "subtypes" | "inherits" | "metaclassOf" | "conformsTo") => ({ source, target, sourceEntityKey: `key:${source}`, targetEntityKey: `key:${target}`, kind });
const graph = graphSchema.parse({
  nodes: [
    node("Any", "foundation", { lattice: "top" }),
    node("Never", "foundation", { lattice: "bottom" }),
    node("Dynamic", "foundation", { lattice: "outside" }),
    node("Base", "class"),
    node("Derived", "class"),
    node("Base:class", "metaclass"),
    node("Named", "trait"),
  ],
  edges: [
    edge("Base", "Any", "subtypes"),
    edge("Derived", "Base", "subtypes"),
    edge("Never", "Derived", "subtypes"),
    edge("Derived", "Base", "inherits"),
    edge("Base", "Base:class", "metaclassOf"),
    edge("Derived", "Named", "conformsTo"),
  ],
  modes: ["object", "lattice", "traits", "combined"],
});
const ids = (view: { nodes: { id: string }[] }) => view.nodes.map((n) => n.id).sort();

test("AT-GRAPH-4 (rendered data): the lattice has Any on top, Never on the bottom and Dynamic outside with no edge", () => {
  const view = viewOf(graph, "lattice");
  assert.deepEqual(ids(view), ["Any", "Base", "Derived", "Dynamic", "Never"]);
  assert.ok(view.edges.every((edge) => edge.kind === "subtypes" && edge.source !== "Dynamic" && edge.target !== "Dynamic"));
  const layout = layoutLayers(view);
  const row = (id: string) => layout.positions.get(id)!.y;
  assert.ok(row("Any") < row("Base") && row("Base") < row("Derived") && row("Derived") < row("Never"));
  assert.equal(graph.nodes.find((n) => n.id === "Dynamic")?.lattice, "outside");
});

test("each mode draws only its own relations and nodes", () => {
  assert.deepEqual(ids(viewOf(graph, "object")), ["Base", "Base:class", "Derived"]);
  assert.deepEqual(ids(viewOf(graph, "traits")), ["Derived", "Named"]);
  assert.equal(viewOf(graph, "combined").edges.length, graph.edges.length);
  assert.equal(viewOf(graph, "object", ["inherits"]).edges.length, 1);
});

test("a class sits above its metaclass and a superclass above its subclass", () => {
  const layout = layoutLayers(viewOf(graph, "object"));
  const row = (id: string) => layout.positions.get(id)!.y;
  assert.ok(row("Base") < row("Derived") && row("Base") < row("Base:class"));
});

test("neighbourhood keeps the focus and what is within depth", () => {
  const view = viewOf(graph, "combined");
  assert.deepEqual(ids(neighbourhood(view, "Derived", 1)), ["Base", "Derived", "Named", "Never"]);
  assert.deepEqual(ids(neighbourhood(view, "Never", 0)), ["Never"]);
});

test("AT-PERF: laying out a Universe-sized graph is deterministic and fast", () => {
  const nodes = Array.from({ length: 400 }, (_, index) => node(`n${index}`, "class"));
  const edges = nodes.slice(1).map((n, index) => edge(n.id, `n${Math.floor(index / 3)}`, "inherits"));
  const big = graphSchema.parse({ nodes, edges, modes: ["object"] });
  const view = viewOf(big, "object");
  const started = performance.now();
  const first = layoutLayers(view);
  const elapsed = performance.now() - started;
  assert.ok(elapsed < 500, `layout took ${elapsed} ms`);
  assert.deepEqual([...first.positions], [...layoutLayers(view).positions]);
  assert.ok(first.height >= NODE_HEIGHT);
  assert.equal(first.positions.size, 400);
});

test("neighbourhood stops at a node it may not expand", () => {
  const view = viewOf(graph, "combined");
  const near = neighbourhood(view, "Derived", 2, (id) => id !== "Never");
  assert.ok(ids(near).includes("Never"));
  assert.ok(!ids(near).includes("Dynamic"));
  assert.deepEqual(ids(neighbourhood(view, "Derived", 2, (id) => id !== "Never" && id !== "Any")), ["Any", "Base", "Base:class", "Derived", "Named", "Never"]);
});

test("arrow keys reach parents, children and layer neighbours", async () => {
  const { stepTo } = await import("../src/lib/graph-layout.ts");
  const view = viewOf(graph, "combined");
  const layout = layoutLayers(view);
  assert.equal(stepTo(layout, view, "Derived", "up"), "Base");
  assert.equal(stepTo(layout, view, "Never", "up"), "Derived");
  assert.equal(stepTo(layout, view, "Any", "up"), undefined);
  // Every node is reachable from the top by arrows alone.
  const seen = new Set<string>(layout.layers[0]);
  const queue = [...seen];
  while (queue.length) {
    const id = queue.pop()!;
    for (const dir of ["down", "left", "right"] as const) {
      const next = stepTo(layout, view, id, dir);
      if (next && !seen.has(next)) { seen.add(next); queue.push(next); }
    }
  }
  assert.equal(seen.size, view.nodes.length);
});
