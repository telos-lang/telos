import ELK, { type ElkNode } from "elkjs/lib/elk-api.js";
import elkWorkerUrl from "elkjs/lib/elk-worker.min.js?url";
import type { GraphView } from "~/lib/graph";
import { NODE_HEIGHT, NODE_WIDTH, type Layout } from "~/lib/graph-layout";

export interface ElkLayoutMeasurement {
  /** Time to construct the worker and complete its first request. */
  workerStartupMs: number;
  /** Wall time for ELK's first or subsequent graph-layout request. */
  layoutRoundTripMs: number;
}

const elk = new ELK({
  workerUrl: elkWorkerUrl,
  defaultLayoutOptions: {
    "elk.algorithm": "layered",
    "elk.direction": "DOWN",
    "elk.spacing.nodeNode": "20",
    "elk.layered.spacing.nodeNodeBetweenLayers": "64",
  },
});

let workerStartup: Promise<number> | undefined;

async function ensureWorkerReady(): Promise<number> {
  if (!workerStartup) {
    workerStartup = (async () => {
      const started = performance.now();
      await elk.knownLayoutAlgorithms();
      return performance.now() - started;
    })();
  }
  return workerStartup;
}

/** Layout graph nodes away from the browser's main thread. Coordinates stay renderer-local. */
export async function layoutWithElkWorker(view: GraphView): Promise<{ layout: Layout; measurement: ElkLayoutMeasurement }> {
  const workerStartupMs = await ensureWorkerReady();
  const nodes = [...view.nodes].sort((a, b) => a.id.localeCompare(b.id));
  const edges = [...view.edges]
    .map((edge) => ({
      id: `${edge.source}>${edge.target}:${edge.kind}`,
      source: edge.kind === "metaclassOf" ? edge.source : edge.target,
      target: edge.kind === "metaclassOf" ? edge.target : edge.source,
    }))
    .filter((edge) => edge.source !== edge.target)
    .sort((a, b) => a.source.localeCompare(b.source) || a.target.localeCompare(b.target) || a.id.localeCompare(b.id));

  const started = performance.now();
  const input: ElkNode = {
    id: "type-system",
    layoutOptions: { "elk.algorithm": "layered", "elk.direction": "DOWN" },
    children: nodes.map((node) => ({ id: node.id, width: NODE_WIDTH, height: NODE_HEIGHT })),
    edges: edges.map((edge) => ({ id: edge.id, sources: [edge.source], targets: [edge.target] })),
  };
  const result = await elk.layout(input);
  const layoutRoundTripMs = performance.now() - started;

  const placed = (result.children ?? []).filter((node) => node.x !== undefined && node.y !== undefined).map((node) => ({
    id: node.id,
    x: node.x!,
    y: node.y!,
  }));
  if (placed.length !== nodes.length) throw new Error(`ELK placed ${placed.length} of ${nodes.length} graph nodes`);

  const positions = new Map(placed.map(({ id, x, y }) => [id, { x, y }]));
  const byLayer = new Map<number, string[]>();
  for (const { id, y } of placed) byLayer.set(y, [...(byLayer.get(y) ?? []), id]);
  const layers = [...byLayer.entries()]
    .sort(([left], [right]) => left - right)
    .map(([, ids]) => ids.sort((left, right) => {
      const leftX = positions.get(left)!.x;
      const rightX = positions.get(right)!.x;
      return leftX - rightX || left.localeCompare(right);
    }));

  return {
    layout: { positions, width: result.width ?? 0, height: result.height ?? 0, layers },
    measurement: { workerStartupMs, layoutRoundTripMs },
  };
}
