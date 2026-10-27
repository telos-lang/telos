import type { Graph, GraphNode, Relationship } from "~/schema/api-docs";

/** The four explorer modes (spec 06 §5). */
export type Mode = Graph["modes"][number];
export const MODES: readonly Mode[] = ["object", "lattice", "traits", "combined"];

type EdgeKind = Relationship["kind"];

/** Relation kinds each mode draws; `combined` draws all of them. */
export const MODE_EDGE_KINDS: Record<Mode, readonly EdgeKind[]> = {
  object: ["inherits", "metaclassOf", "instanceOf"],
  lattice: ["subtypes"],
  traits: ["refines", "conformsTo"],
  combined: ["inherits", "metaclassOf", "instanceOf", "subtypes", "refines", "conformsTo"],
};

/** Edge styles for the legend (spec 06 §8): label and dash pattern per relation kind. */
export const EDGE_STYLE: Record<string, { label: string; dash?: string }> = {
  inherits: { label: "inherits" },
  metaclassOf: { label: "metaclass of", dash: "2 3" },
  instanceOf: { label: "instance of", dash: "6 3" },
  subtypes: { label: "subtype of" },
  refines: { label: "refines", dash: "8 3 2 3" },
  conformsTo: { label: "conforms to", dash: "4 3" },
};

/** The nodes and edges a mode draws. */
export interface GraphView {
  nodes: GraphNode[];
  edges: Relationship[];
}

/**
 * Selects what `mode` draws. A mode keeps only its own node kinds and relation kinds, and drops
 * nodes left with no edge, except the lattice's foundation nodes: `Dynamic` is always shown there,
 * on its own and flagged `outside`, so the gradual boundary is visible but never an element (DS-I8).
 */
export function viewOf(graph: Graph, mode: Mode, kinds: readonly EdgeKind[] = MODE_EDGE_KINDS[mode]): GraphView {
  const byId = new Map(graph.nodes.map((node) => [node.id, node]));
  const latticeMembers = new Set(graph.edges.filter((edge) => edge.kind === "subtypes").flatMap((edge) => [edge.source, edge.target]));
  const wanted = (node: GraphNode) => {
    switch (mode) {
      case "object":
        return node.kind === "class" || node.kind === "metaclass";
      case "lattice":
        return node.kind === "foundation" || latticeMembers.has(node.id);
      case "traits":
        return node.kind === "trait" || node.kind === "class" || node.kind === "data";
      default:
        return true;
    }
  };
  const edges = graph.edges.filter((edge) => {
    const source = byId.get(edge.source);
    const target = byId.get(edge.target);
    const properLatticeEdge = mode !== "lattice" || (source?.lattice !== "outside" && target?.lattice !== "outside");
    return kinds.includes(edge.kind) && source !== undefined && target !== undefined && properLatticeEdge && wanted(source) && wanted(target);
  });
  const used = new Set(edges.flatMap((edge) => [edge.source, edge.target]));
  const nodes = graph.nodes.filter((node) => used.has(node.id) || (mode === "lattice" && node.kind === "foundation"));
  return { nodes, edges };
}

/**
 * `focus`, plus every node within `depth` edges of it in either direction. A node `expand` rejects
 * is reached but not walked through: the lattice's `Any` and `Never` touch every type, so walking
 * through them would make every neighbourhood the whole graph.
 */
export function neighbourhood(view: GraphView, focus: string, depth: number, expand: (id: string) => boolean = () => true): GraphView {
  const adjacent = new Map<string, string[]>();
  for (const edge of view.edges) {
    adjacent.set(edge.source, [...(adjacent.get(edge.source) ?? []), edge.target]);
    adjacent.set(edge.target, [...(adjacent.get(edge.target) ?? []), edge.source]);
  }
  const reached = new Set([focus]);
  let frontier = [focus];
  for (let step = 0; step < depth; step++) {
    frontier = frontier.filter(expand).flatMap((id) => adjacent.get(id) ?? []).filter((id) => !reached.has(id));
    for (const id of frontier) reached.add(id);
  }
  return { nodes: view.nodes.filter((node) => reached.has(node.id)), edges: view.edges.filter((edge) => reached.has(edge.source) && reached.has(edge.target)) };
}

/** The doc id of a node's page, or none for a foundation node. */
export const pageOf = (node: GraphNode): string | undefined => (node.kind === "foundation" ? undefined : node.id);
