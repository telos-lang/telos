import { useId, useMemo, useState } from "react";
import type { BrowserSnapshot, BrowserRelation, BrowserRelationKind } from "../lib/system-api";
import "./relation-graph.css";

type RelationMode = "class" | "metaclass" | "subtyping" | "traits" | "overrides";

type RelationView = {
  id: RelationMode;
  label: string;
  description: string;
  kinds: BrowserRelationKind[];
};

type GraphNode = {
  identityKey: string;
  label: string;
  kind: string;
  layer: number;
  x: number;
  y: number;
};

type GraphEdge = BrowserRelation & {
  label: string;
  source: GraphNode;
  target: GraphNode;
  path: string;
  labelX: number;
  labelY: number;
};

const NODE_WIDTH = 204;
const NODE_HEIGHT = 62;
const LAYER_GAP = 334;
const ROW_GAP = 100;
const GRAPH_PADDING_X = 36;
const GRAPH_PADDING_Y = 34;

const relationViews: RelationView[] = [
  {
    id: "class",
    label: "Class inheritance",
    description: "Published class inheritance edges.",
    kinds: ["classInheritance"],
  },
  {
    id: "metaclass",
    label: "Metaclass",
    description: "Published metaclass inheritance, metaclass-of, and instance-of links.",
    kinds: ["metaclassInheritance", "metaclassOf", "instanceOf"],
  },
  {
    id: "subtyping",
    label: "Proper subtyping",
    description: "Published proper-type subtype edges.",
    kinds: ["properSubtype"],
  },
  {
    id: "traits",
    label: "Traits",
    description: "Published trait conformance, refinement, requirement, and implementation edges.",
    kinds: ["traitConformance", "traitRefinement", "traitRequirement", "traitImplementation"],
  },
  {
    id: "overrides",
    label: "Member overrides",
    description: "Published member override edges.",
    kinds: ["memberOverride"],
  },
];

const relationLabels: Record<BrowserRelationKind, string> = {
  contains: "Contains",
  classInheritance: "Class inheritance",
  metaclassInheritance: "Metaclass inheritance",
  metaclassOf: "Metaclass of",
  instanceOf: "Instance of",
  properSubtype: "Proper subtype",
  traitConformance: "Trait conformance",
  traitRefinement: "Trait refinement",
  traitRequirement: "Trait requirement",
  traitImplementation: "Trait implementation",
  memberOverride: "Member override",
};

type SnapshotLabel = { label: string; kind: string };

function labelsFromSnapshot(snapshot: BrowserSnapshot): Map<string, SnapshotLabel> {
  const labels = new Map<string, SnapshotLabel>();
  for (const item of snapshot.packages) {
    labels.set(item.identityKey, { label: item.name, kind: "Package" });
  }
  for (const item of snapshot.modules) {
    labels.set(item.identityKey, {
      label: item.path.length > 0 ? item.path.join(".") : "Root module",
      kind: "Module",
    });
  }
  for (const item of snapshot.declarations) {
    labels.set(item.identityKey, { label: item.name, kind: item.kind });
  }
  for (const item of snapshot.members) {
    labels.set(item.identityKey, { label: item.name, kind: item.kind });
  }
  return labels;
}

function buildGraph(
  relations: BrowserRelation[],
  labels: Map<string, SnapshotLabel>,
): { nodes: GraphNode[]; edges: GraphEdge[]; width: number; height: number } {
  const keys = [...new Set(relations.flatMap((relation) => [relation.sourceIdentityKey, relation.targetIdentityKey]).map(String))].sort();
  const adjacency = new Map<string, string[]>(keys.map((key): [string, string[]] => [key, []]));
  const indegree = new Map<string, number>(keys.map((key): [string, number] => [key, 0]));

  for (const relation of relations) {
    const children = adjacency.get(relation.sourceIdentityKey);
    if (children && !children.includes(relation.targetIdentityKey)) {
      children.push(relation.targetIdentityKey);
      indegree.set(relation.targetIdentityKey, (indegree.get(relation.targetIdentityKey) ?? 0) + 1);
    }
  }

  const layers = new Map<string, number>(keys.map((key): [string, number] => [key, 0]));
  const ready = keys.filter((key) => indegree.get(key) === 0);
  const visited = new Set<string>();
  let cursor = 0;
  while (cursor < ready.length) {
    const source = ready[cursor++]!;
    visited.add(source);
    for (const target of adjacency.get(source) ?? []) {
      layers.set(target, Math.max(layers.get(target) ?? 0, (layers.get(source) ?? 0) + 1));
      const remaining = (indegree.get(target) ?? 0) - 1;
      indegree.set(target, remaining);
      if (remaining === 0) ready.push(target);
    }
  }

  const deepestLayer = Math.max(0, ...layers.values());
  const cycleLayer = deepestLayer + 1;
  const hasCycle = keys.some((key) => !visited.has(key));
  for (const key of keys) {
    if (!visited.has(key)) layers.set(key, cycleLayer);
  }
  const layoutDeepestLayer = Math.max(0, ...layers.values());

  const grouped = new Map<number, string[]>();
  for (const key of keys) {
    const layer = layers.get(key) ?? 0;
    const values = grouped.get(layer) ?? [];
    values.push(key);
    grouped.set(layer, values);
  }
  for (const values of grouped.values()) {
    values.sort((left, right) => {
      const leftLabel = labels.get(left)?.label ?? left;
      const rightLabel = labels.get(right)?.label ?? right;
      return leftLabel.localeCompare(rightLabel) || left.localeCompare(right);
    });
  }

  const largestLayer = Math.max(1, ...[...grouped.values()].map((values) => values.length));
  const baseHeight = Math.max(170, GRAPH_PADDING_Y * 2 + NODE_HEIGHT + (largestLayer - 1) * ROW_GAP);
  const cyclePadding = hasCycle ? 48 : 0;
  const height = baseHeight + cyclePadding;
  const width = GRAPH_PADDING_X * 2 + NODE_WIDTH + layoutDeepestLayer * LAYER_GAP;
  const nodeByKey = new Map<string, GraphNode>();
  for (const [layer, values] of grouped) {
    const usedHeight = NODE_HEIGHT + (values.length - 1) * ROW_GAP;
    const firstY = cyclePadding + (baseHeight - usedHeight) / 2;
    values.forEach((identityKey, index) => {
      const item = labels.get(identityKey);
      nodeByKey.set(identityKey, {
        identityKey,
        label: item?.label ?? identityKey,
        kind: item?.kind ?? "Published identity",
        layer,
        x: GRAPH_PADDING_X + layer * LAYER_GAP,
        y: firstY + index * ROW_GAP,
      });
    });
  }

  const parallelCount = new Map<string, number>();
  const edges = relations.map((relation) => {
    const source = nodeByKey.get(relation.sourceIdentityKey)!;
    const target = nodeByKey.get(relation.targetIdentityKey)!;
    const pairKey = `${relation.sourceIdentityKey}\u0000${relation.targetIdentityKey}`;
    const parallelIndex = parallelCount.get(pairKey) ?? 0;
    parallelCount.set(pairKey, parallelIndex + 1);

    const startX = source.x + NODE_WIDTH;
    const startY = source.y + NODE_HEIGHT / 2;
    const forward = target.x > source.x;
    let endX = target.x;
    let endY = target.y + NODE_HEIGHT / 2;
    let path: string;
    let labelX: number;
    let labelY: number;

    if (forward) {
      const middleX = (startX + endX) / 2;
      const offset = parallelIndex * 13;
      path = `M ${startX} ${startY} C ${middleX} ${startY + offset}, ${middleX} ${endY + offset}, ${endX} ${endY}`;
      labelX = middleX;
      labelY = (startY + endY) / 2 + offset - 7;
    } else {
      endX = target.x + NODE_WIDTH;
      const laneY = Math.max(14, Math.min(source.y, target.y) - 22 - parallelIndex * 15);
      path = `M ${startX} ${startY} C ${startX + 38} ${laneY}, ${endX - 38} ${laneY}, ${endX} ${endY}`;
      labelX = (startX + endX) / 2;
      labelY = laneY - 5;
    }

    return {
      ...relation,
      label: relationLabels[relation.kind],
      source,
      target,
      path,
      labelX,
      labelY,
    };
  });

  return { nodes: [...nodeByKey.values()], edges, width, height };
}

function shortLabel(value: string): string {
  if (value.length <= 25) return value;
  return `${value.slice(0, 22)}…`;
}

function formatIdentity(identityKey: string): string {
  if (identityKey.length <= 31) return identityKey;
  return `${identityKey.slice(0, 13)}…${identityKey.slice(-14)}`;
}

export function RelationGraph({ snapshot }: { snapshot: BrowserSnapshot }) {
  const [activeMode, setActiveMode] = useState<RelationMode>("class");
  const instanceId = useId().replace(/:/g, "");
  const labels = useMemo(() => labelsFromSnapshot(snapshot), [snapshot]);
  const currentView = relationViews.find((view) => view.id === activeMode) ?? relationViews[0]!;
  const currentRelations = useMemo(
    () => snapshot.relations.filter((relation) => currentView.kinds.includes(relation.kind)),
    [currentView, snapshot.relations],
  );
  const graph = useMemo(() => buildGraph(currentRelations, labels), [currentRelations, labels]);
  const tabId = `${instanceId}-relation-tab-${activeMode}`;
  const panelId = `${instanceId}-relation-panel-${activeMode}`;

  return (
    <section className="relation-graph" aria-labelledby="relation-graph-heading">
      <div className="relation-graph-heading">
        <div>
          <span className="relation-graph-kicker">PUBLISHED RELATIONS</span>
          <h3 id="relation-graph-heading">Relationship graphs</h3>
          <p>Each graph uses only the directed relations in this browser snapshot.</p>
        </div>
        <span className="relation-graph-version">Snapshot <code>{snapshot.snapshotVersion}</code></span>
      </div>

      <div className="relation-graph-modes" role="group" aria-label="Published relation graph views">
        {relationViews.map((view) => {
          const count = snapshot.relations.filter((relation) => view.kinds.includes(relation.kind)).length;
          return (
            <button
              key={view.id}
              id={`${instanceId}-relation-tab-${view.id}`}
              type="button"
              aria-pressed={activeMode === view.id}
              aria-controls={panelId}
              className={activeMode === view.id ? "relation-graph-mode relation-graph-mode-active" : "relation-graph-mode"}
              onClick={() => setActiveMode(view.id)}
            >
              <span>{view.label}</span>
              <small>{count}</small>
            </button>
          );
        })}
      </div>

      <div className="relation-graph-panel" id={panelId} role="region" aria-labelledby={tabId}>
        <div className="relation-graph-panel-heading">
          <div>
            <strong>{currentView.label}</strong>
            <p>{currentView.description}</p>
          </div>
          <span className="relation-graph-count">{currentRelations.length} {currentRelations.length === 1 ? "edge" : "edges"}</span>
        </div>

        {currentRelations.length === 0 ? (
          <div className="relation-graph-empty" role="status">
            <span aria-hidden="true">—</span>
            <p>No {currentView.label.toLowerCase()} relations were published in this snapshot.</p>
          </div>
        ) : (
          <>
            <div className="relation-graph-canvas" role="region" aria-label={`${currentView.label} graph. A text table of the same relations follows.`} tabIndex={0}>
              <svg
                className="relation-graph-svg"
                viewBox={`0 0 ${graph.width} ${graph.height}`}
                width={graph.width}
                height={graph.height}
                role="img"
                aria-labelledby={`${panelId}-svg-title`}
                aria-describedby={`${panelId}-svg-description`}
              >
                <title id={`${panelId}-svg-title`}>{currentView.label} relation graph</title>
                <desc id={`${panelId}-svg-description`}>
                  Directed graph containing {graph.nodes.length} published identities and {currentRelations.length} published relations from snapshot {snapshot.snapshotVersion}.
                </desc>
                <defs>
                  <marker id={`${panelId}-arrow`} markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto" markerUnits="strokeWidth">
                    <path d="M0,0 L8,4 L0,8 Z" className="relation-graph-arrowhead" />
                  </marker>
                </defs>
                <g className="relation-graph-edges">
                  {graph.edges.map((edge, index) => (
                    <g key={`${edge.sourceIdentityKey}-${edge.kind}-${edge.targetIdentityKey}-${index}`} data-relation-kind={edge.kind}>
                      <path d={edge.path} className="relation-graph-edge" markerEnd={`url(#${panelId}-arrow)`} />
                      <text className="relation-graph-edge-label" x={edge.labelX} y={edge.labelY} textAnchor="middle">{edge.label}</text>
                    </g>
                  ))}
                </g>
                <g className="relation-graph-nodes">
                  {graph.nodes.map((node) => (
                    <g className="relation-graph-node" key={node.identityKey} transform={`translate(${node.x} ${node.y})`}>
                      <title>{`${node.label} · ${node.kind} · ${node.identityKey}`}</title>
                      <rect width={NODE_WIDTH} height={NODE_HEIGHT} rx="9" />
                      <text className="relation-graph-node-kind" x="13" y="19">{shortLabel(node.kind)}</text>
                      <text className="relation-graph-node-label" x="13" y="39">{shortLabel(node.label)}</text>
                      <text className="relation-graph-node-id" x="13" y="53">{formatIdentity(node.identityKey)}</text>
                    </g>
                  ))}
                </g>
              </svg>
            </div>

            <div className="relation-graph-table-wrap">
              <table className="relation-graph-table">
                <caption>{currentView.label} relations in snapshot {snapshot.snapshotVersion}</caption>
                <thead>
                  <tr><th scope="col">Source</th><th scope="col">Relation</th><th scope="col">Target</th></tr>
                </thead>
                <tbody>
                  {currentRelations.map((relation, index) => {
                    const source = labels.get(relation.sourceIdentityKey)?.label ?? relation.sourceIdentityKey;
                    const target = labels.get(relation.targetIdentityKey)?.label ?? relation.targetIdentityKey;
                    return (
                      <tr key={`${relation.sourceIdentityKey}-${relation.kind}-${relation.targetIdentityKey}-${index}`}>
                        <td><span className="relation-graph-endpoint-name">{source}</span><code>{relation.sourceIdentityKey}</code></td>
                        <td><span className={`relation-graph-tag relation-kind-${relation.kind}`}>{relationLabels[relation.kind]}</span></td>
                        <td><span className="relation-graph-endpoint-name">{target}</span><code>{relation.targetIdentityKey}</code></td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            </div>
          </>
        )}
      </div>
    </section>
  );
}

export default RelationGraph;
