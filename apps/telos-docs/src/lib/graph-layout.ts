import type { GraphView } from "~/lib/graph";

/** Where a node sits; `x` and `y` are its top-left corner. */
export interface Placed {
  x: number;
  y: number;
}

export interface Layout {
  positions: Map<string, Placed>;
  width: number;
  height: number;
  /** Node ids per layer, top to bottom, in drawing order. */
  layers: string[][];
}

export const NODE_WIDTH = 176;
export const NODE_HEIGHT = 46;
const GAP_X = 20;
const GAP_Y = 64;
const SWEEPS = 4;

/** `[upper, lower]` of an edge: a supertype, superclass or trait above its subtype, a class above its metaclass. */
function orient(edge: GraphView["edges"][number]): [string, string] {
  return edge.kind === "metaclassOf" ? [edge.source, edge.target] : [edge.target, edge.source];
}

/**
 * A layered layout: longest-path layering from the roots, then barycentre sweeps to order each
 * layer. It is deterministic (ties break on id), has no randomness to seed, and runs in time
 * linear in the edges per sweep, so the whole Universe lays out in one frame-sized step.
 * Cycles, which no published relation has, cannot hang it: layering stops after one pass per node.
 */
export function layoutLayers(view: GraphView): Layout {
  const ids = view.nodes.map((node) => node.id).sort();
  const pairs = view.edges.map(orient).filter(([upper, lower]) => upper !== lower);
  const level = new Map(ids.map((id) => [id, 0]));
  for (let pass = 0; pass < ids.length; pass++) {
    let changed = false;
    for (const [upper, lower] of pairs) {
      const wanted = (level.get(upper) ?? 0) + 1;
      if (wanted > (level.get(lower) ?? 0) && wanted <= ids.length) {
        level.set(lower, wanted);
        changed = true;
      }
    }
    if (!changed) break;
  }
  const depth = Math.max(0, ...level.values());
  const layers: string[][] = Array.from({ length: depth + 1 }, () => []);
  for (const id of ids) layers[level.get(id)!]!.push(id);

  const above = new Map<string, string[]>();
  const below = new Map<string, string[]>();
  for (const [upper, lower] of pairs) {
    above.set(lower, [...(above.get(lower) ?? []), upper]);
    below.set(upper, [...(below.get(upper) ?? []), lower]);
  }
  const order = new Map<string, number>();
  const index = () => layers.forEach((layer) => layer.forEach((id, position) => order.set(id, position)));
  index();
  const sweep = (layer: string[], neighbours: Map<string, string[]>) => {
    const centre = (id: string) => {
      const near = neighbours.get(id) ?? [];
      return near.length === 0 ? order.get(id)! : near.reduce((sum, other) => sum + order.get(other)!, 0) / near.length;
    };
    layer.sort((a, b) => centre(a) - centre(b) || (a < b ? -1 : 1));
    layer.forEach((id, position) => order.set(id, position));
  };
  for (let round = 0; round < SWEEPS; round++) {
    for (let row = 1; row < layers.length; row++) sweep(layers[row]!, above);
    for (let row = layers.length - 2; row >= 0; row--) sweep(layers[row]!, below);
  }

  const widest = Math.max(1, ...layers.map((layer) => layer.length));
  const width = widest * (NODE_WIDTH + GAP_X) - GAP_X;
  const positions = new Map<string, Placed>();
  layers.forEach((layer, row) => {
    const span = layer.length * (NODE_WIDTH + GAP_X) - GAP_X;
    const left = (width - span) / 2;
    layer.forEach((id, column) => positions.set(id, { x: left + column * (NODE_WIDTH + GAP_X), y: row * (NODE_HEIGHT + GAP_Y) }));
  });
  return { positions, width, height: layers.length * (NODE_HEIGHT + GAP_Y) - GAP_Y, layers };
}

export type Direction = "up" | "down" | "left" | "right";

/**
 * The node an arrow key moves to: left and right walk the layer, up and down follow an edge to the
 * nearest node in the adjacent layer (by horizontal distance), so the keyboard can reach every node.
 */
export function stepTo(layout: Layout, view: GraphView, from: string, direction: Direction): string | undefined {
  const row = layout.layers.findIndex((layer) => layer.includes(from));
  if (row < 0) return undefined;
  if (direction === "left" || direction === "right") {
    const layer = layout.layers[row]!;
    return layer[layer.indexOf(from) + (direction === "left" ? -1 : 1)];
  }
  const wantedRow = row + (direction === "up" ? -1 : 1);
  const here = layout.positions.get(from)!;
  const linked = view.edges
    .map(orient)
    .flatMap(([upper, lower]) => (direction === "up" && lower === from ? [upper] : direction === "down" && upper === from ? [lower] : []))
    .filter((id) => layout.layers[wantedRow]?.includes(id));
  const pool = linked.length > 0 ? linked : (layout.layers[wantedRow] ?? []);
  return [...pool].sort((a, b) => Math.abs(layout.positions.get(a)!.x - here.x) - Math.abs(layout.positions.get(b)!.x - here.x))[0];
}
