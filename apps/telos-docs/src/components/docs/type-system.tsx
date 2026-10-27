import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent, type WheelEvent } from "react";
import { EDGE_STYLE, MODES, MODE_EDGE_KINDS, neighbourhood, pageOf, viewOf, type GraphView, type Mode } from "~/lib/graph";
import { NODE_HEIGHT, NODE_WIDTH, layoutLayers, stepTo, type Direction, type Layout } from "~/lib/graph-layout";
import type { Graph, GraphNode } from "~/schema/api-docs";
import { cn } from "~/lib/utils";

/** The explorer's URL state: what is focused, in which mode, and how far around it to show. */
export interface ExplorerState {
  mode: Mode;
  focus?: string;
  /** Edges around the focus to draw; 0 means the whole graph. */
  depth: number;
}

/** Above this many nodes an unfocused graph is too wide to read, so the explorer focuses its busiest node. */
const WHOLE_GRAPH_LIMIT = 60;
/** The 6,048-node synthetic Universe-scale probe crossed the 50 ms main-thread layout budget. */
export const WORKER_LAYOUT_THRESHOLD = 6_048;
const READABLE_SCALE = 0.45;
const EMPTY_LAYOUT: Layout = { positions: new Map(), width: 0, height: 0, layers: [] };

const MODE_LABEL: Record<Mode, string> = { object: "Object model", lattice: "Type lattice", traits: "Traits", combined: "Combined" };

const nodeClass = (node: GraphNode) =>
  cn(
    "fill-card stroke-border",
    node.kind === "metaclass" && "fill-muted",
    node.kind === "trait" && "stroke-api-trait",
    node.kind === "class" && "stroke-api-class",
    node.kind === "data" && "stroke-api-data",
    node.lattice === "top" && "stroke-foreground",
    node.lattice === "bottom" && "stroke-foreground",
  );

/** Wheel zoom and drag pan over an SVG, with the view kept as one translate and scale. */
function usePanZoom() {
  const [view, setView] = useState({ x: 16, y: 16, k: 1 });
  const drag = useRef<{ x: number; y: number } | null>(null);
  return {
    view,
    set: setView,
    handlers: {
      onWheel: (event: WheelEvent<SVGSVGElement>) => {
        const factor = event.deltaY < 0 ? 1.12 : 1 / 1.12;
        const box = event.currentTarget.getBoundingClientRect();
        const px = event.clientX - box.left;
        const py = event.clientY - box.top;
        setView((v) => {
          const k = Math.min(3, Math.max(0.05, v.k * factor));
          return { k, x: px - ((px - v.x) / v.k) * k, y: py - ((py - v.y) / v.k) * k };
        });
      },
      onPointerDown: (event: PointerEvent<SVGSVGElement>) => {
        if ((event.target as Element).closest("[data-node]")) return;
        drag.current = { x: event.clientX, y: event.clientY };
        event.currentTarget.setPointerCapture(event.pointerId);
      },
      onPointerMove: (event: PointerEvent<SVGSVGElement>) => {
        if (!drag.current) return;
        const dx = event.clientX - drag.current.x;
        const dy = event.clientY - drag.current.y;
        drag.current = { x: event.clientX, y: event.clientY };
        setView((v) => ({ ...v, x: v.x + dx, y: v.y + dy }));
      },
      onPointerUp: () => {
        drag.current = null;
      },
    },
  };
}

/**
 * The type-system explorer (spec 06): the compiler-published graph drawn as layered SVG. Small
 * graphs use deterministic local layout; large graphs load ELK lazily and run it in its worker.
 * Lattice flags come from the bundle, never from a renderer rule.
 */
export default function TypeSystemExplorer({ graph, state, onState, hrefFor }: { graph: Graph; state: ExplorerState; onState: (next: ExplorerState) => void; hrefFor: (id: string) => string }) {
  const [hidden, setHidden] = useState<ReadonlySet<string>>(new Set());
  const [selected, setSelected] = useState<string | undefined>(state.focus);
  const [query, setQuery] = useState("");
  const panZoom = usePanZoom();
  const { mode } = state;

  const full = useMemo(() => viewOf(graph, mode, MODE_EDGE_KINDS[mode].filter((kind) => !hidden.has(kind))), [graph, mode, hidden]);
  const busiest = useMemo(() => {
    const degree = new Map<string, number>();
    const foundation = new Set(graph.nodes.filter((node) => node.kind === "foundation").map((node) => node.id));
    // A foundation node touches every leaf of the lattice; focusing it would show the whole graph again.
    for (const edge of full.edges) for (const id of [edge.source, edge.target]) if (!foundation.has(id)) degree.set(id, (degree.get(id) ?? 0) + 1);
    return [...degree].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0]?.[0];
  }, [full, graph]);
  const focus = state.focus && full.nodes.some((node) => node.id === state.focus) ? state.focus : full.nodes.length > WHOLE_GRAPH_LIMIT ? busiest : undefined;
  const byId = useMemo(() => new Map(graph.nodes.map((node) => [node.id, node])), [graph]);
  const shown = useMemo(() => {
    if (!focus || (state.depth === 0 && full.nodes.length <= WHOLE_GRAPH_LIMIT)) return full;
    const near = neighbourhood(full, focus, state.depth || 1, (id) => byId.get(id)?.kind !== "foundation");
    // `Dynamic` stays visible, apart, in every lattice view.
    const outside = full.nodes.filter((node) => node.lattice === "outside" && !near.nodes.includes(node));
    return { nodes: [...near.nodes, ...outside], edges: near.edges };
  }, [full, focus, state.depth, byId]);
  const [workerLayout, setWorkerLayout] = useState<{ view: GraphView; layout: Layout }>();
  const [workerFailedView, setWorkerFailedView] = useState<GraphView>();
  const usesWorker = shown.nodes.length >= WORKER_LAYOUT_THRESHOLD;
  const localLayout = useMemo(() => usesWorker ? undefined : layoutLayers(shown), [shown, usesWorker]);
  const failedFallback = useMemo(() => workerFailedView === shown ? layoutLayers(shown) : undefined, [shown, workerFailedView]);
  const layout = localLayout ?? (workerLayout?.view === shown ? workerLayout.layout : failedFallback ?? EMPTY_LAYOUT);
  const layoutReady = !usesWorker || workerLayout?.view === shown || workerFailedView === shown;
  useEffect(() => {
    if (!usesWorker) return;
    let current = true;
    setWorkerFailedView(undefined);
    void import("~/lib/graph-layout-elk")
      .then(({ layoutWithElkWorker }) => layoutWithElkWorker(shown))
      .then(({ layout: result }) => {
        if (current) setWorkerLayout({ view: shown, layout: result });
      })
      .catch(() => {
        if (current) setWorkerFailedView(shown);
      });
    return () => { current = false; };
  }, [shown, usesWorker]);
  const frame = useRef<SVGSVGElement>(null);
  const fit = () => {
    if (layout.width === 0 || layout.height === 0) return;
    const box = frame.current?.getBoundingClientRect();
    if (!box) return;
    const whole = Math.min(1, (box.width - 32) / layout.width, (box.height - 32) / layout.height);
    // Below this scale text is unreadable, so a wide graph opens at a legible scale centred on the focus.
    const k = Math.max(READABLE_SCALE, whole);
    const at = (focus ? layout.positions.get(focus) : undefined) ?? { x: layout.width / 2 - NODE_WIDTH / 2, y: 0 };
    const centred = k > whole ? box.width / 2 - (at.x + NODE_WIDTH / 2) * k : 16 + Math.max(0, (box.width - 32 - layout.width * k) / 2);
    panZoom.set({ k, x: centred, y: k > whole ? box.height / 2 - (at.y + NODE_HEIGHT / 2) * k : 16 });
  };
  // Re-fit whenever what is drawn changes, so a new mode or focus starts fully in view.
  useEffect(fit, [layout]); // eslint-disable-line react-hooks/exhaustive-deps
  const picked = selected ? byId.get(selected) : undefined;
  const matches = query.trim() ? graph.nodes.filter((node) => node.displayName.toLowerCase().includes(query.trim().toLowerCase())).slice(0, 8) : [];

  const choose = (id: string) => {
    setSelected(id);
    onState({ ...state, focus: id, depth: state.depth === 0 ? 1 : state.depth });
  };
  const ARROWS: Record<string, Direction> = { ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right" };
  const activate = (id: string) => (event: KeyboardEvent<SVGGElement>) => {
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      setSelected(id);
    } else if (ARROWS[event.key]) {
      event.preventDefault();
      const next = stepTo(layout, shown, id, ARROWS[event.key]!);
      if (next) frame.current?.querySelector<SVGGElement>(`[data-node="${CSS.escape(next)}"]`)?.focus();
    }
  };
  const toggle = (kind: string) => setHidden((current) => (current.has(kind) ? new Set([...current].filter((k) => k !== kind)) : new Set([...current, kind])));

  return (
    <div className="space-y-4">
      {!layoutReady ? (
        <p role="status" className="text-sm text-muted-foreground">
          Preparing the large graph layout…
        </p>
      ) : null}
      {usesWorker && workerFailedView === shown ? <p role="status" className="text-sm text-muted-foreground">The graph worker is unavailable; using local layout.</p> : null}
      <div role="tablist" aria-label="Explorer mode" className="flex flex-wrap gap-2">
        {MODES.filter((candidate) => graph.modes.includes(candidate)).map((candidate) => (
          <button key={candidate} role="tab" aria-selected={candidate === mode} onClick={() => onState({ ...state, mode: candidate })} className={cn("rounded-md border px-3 py-1 text-sm", candidate === mode ? "bg-accent font-medium" : "hover:bg-accent")}>
            {MODE_LABEL[candidate]}
          </button>
        ))}
      </div>
      <div className="flex flex-wrap items-center gap-x-6 gap-y-2 text-sm">
        <fieldset className="flex flex-wrap items-center gap-3">
          <legend className="sr-only">Relations</legend>
          {MODE_EDGE_KINDS[mode].map((kind) => (
            <label key={kind} className="flex items-center gap-1.5">
              <input type="checkbox" checked={!hidden.has(kind)} onChange={() => toggle(kind)} />
              <svg width="28" height="8" aria-hidden="true"><line x1="0" y1="4" x2="28" y2="4" className="stroke-foreground" strokeWidth="1.5" strokeDasharray={EDGE_STYLE[kind]?.dash} /></svg>
              {EDGE_STYLE[kind]?.label ?? kind}
            </label>
          ))}
        </fieldset>
        <label className="flex items-center gap-1.5">
          Around focus
          <select value={state.depth} onChange={(event) => onState({ ...state, depth: Number(event.target.value) })} className="rounded border bg-background px-1 py-0.5">
            <option value={0}>whole graph</option>
            <option value={1}>1 edge</option>
            <option value={2}>2 edges</option>
            <option value={3}>3 edges</option>
          </select>
        </label>
        <div className="relative">
          <input value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Find a type…" aria-label="Find a type" className="rounded-md border bg-background px-2 py-1" />
          {matches.length > 0 && (
            <ul className="absolute z-20 mt-1 w-64 rounded-md border bg-popover p-1 shadow-md">
              {matches.map((node) => (
                <li key={node.id}>
                  <button className="w-full rounded px-2 py-1 text-left hover:bg-accent" onClick={() => { choose(node.id); setQuery(""); }}>
                    <span className="font-mono text-xs">{node.displayName}</span> <span className="text-xs text-muted-foreground">{node.kind}</span>
                  </button>
                </li>
              ))}
            </ul>
          )}
        </div>
      </div>
      <div className="flex flex-col gap-4 lg:flex-row">
        <svg ref={frame} role="group" aria-label={`${MODE_LABEL[mode]} graph, ${shown.nodes.length} nodes`} className="h-[34rem] min-w-0 flex-1 cursor-grab touch-none rounded-lg border bg-muted/30" {...panZoom.handlers}>
          <defs>
            <marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0 L10 5 L0 10 z" className="fill-foreground" /></marker>
          </defs>
          <g transform={`translate(${panZoom.view.x} ${panZoom.view.y}) scale(${panZoom.view.k})`}>
            {shown.edges.map((edge) => {
              const from = layout.positions.get(edge.source);
              const to = layout.positions.get(edge.target);
              if (!from || !to) return null;
              const upward = from.y > to.y;
              const x1 = from.x + NODE_WIDTH / 2;
              const y1 = upward ? from.y : from.y + NODE_HEIGHT;
              const x2 = to.x + NODE_WIDTH / 2;
              const y2 = upward ? to.y + NODE_HEIGHT : to.y;
              const mid = (y1 + y2) / 2;
              return <path key={`${edge.source}>${edge.target}:${edge.kind}`} d={`M${x1} ${y1} C${x1} ${mid} ${x2} ${mid} ${x2} ${y2}`} fill="none" className="stroke-muted-foreground" strokeWidth="1.2" strokeDasharray={EDGE_STYLE[edge.kind]?.dash} markerEnd="url(#arrow)" />;
            })}
            {shown.nodes.map((node) => {
              const at = layout.positions.get(node.id);
              if (!at) return null;
              return (
                <g key={node.id} data-node={node.id} transform={`translate(${at.x} ${at.y})`} tabIndex={0} role="button" aria-label={`${node.displayName}, ${node.kind}${node.lattice ? `, lattice ${node.lattice}` : ""}`} aria-pressed={node.id === selected} onClick={() => setSelected(node.id)} onKeyDown={activate(node.id)} className="cursor-pointer outline-none [&:focus-visible>rect]:stroke-primary">
                  <rect width={NODE_WIDTH} height={NODE_HEIGHT} rx="8" strokeWidth={node.id === selected || node.id === focus ? 2.5 : 1.2} strokeDasharray={node.lattice === "outside" ? "5 3" : undefined} className={nodeClass(node)} />
                  <text x="10" y="19" className="fill-foreground font-mono text-[12px] font-semibold">{node.displayName.length > 22 ? `${node.displayName.slice(0, 21)}…` : node.displayName}</text>
                  <text x="10" y="35" className="fill-muted-foreground text-[10px]">{node.lattice === "top" ? "top · Any" : node.lattice === "bottom" ? "bottom · Never" : node.lattice === "outside" ? "outside the lattice" : (node.headline ?? node.kind)}</text>
                </g>
              );
            })}
          </g>
        </svg>
        <aside aria-label="Inspector" className="w-full shrink-0 space-y-3 rounded-lg border p-4 text-sm lg:w-72">
          {picked ? (
            <>
              <p className="font-mono text-base font-semibold">{picked.displayName}</p>
              <p className="font-mono text-xs text-muted-foreground">{picked.qualifiedName}</p>
              <p className="text-xs uppercase tracking-wide text-muted-foreground">{picked.kind}{picked.lattice ? ` · lattice ${picked.lattice}` : ""}</p>
              {picked.headline && <p>{picked.headline}</p>}
              {picked.counts && <dl className="grid grid-cols-[1fr_auto] gap-x-3">{Object.entries(picked.counts).map(([key, count]) => <div key={key} className="contents"><dt className="text-muted-foreground">{key}</dt><dd className="font-mono">{count}</dd></div>)}</dl>}
              {picked.id === "foundation::Dynamic" && <p className="text-muted-foreground">Gradual boundary, not a proper type: it has no subtype edge to Any or Never.</p>}
              <div className="flex gap-3">
                {pageOf(picked) && <a href={hrefFor(picked.id)} className="text-primary hover:underline">Open page</a>}
                <button onClick={() => choose(picked.id)} className="text-primary hover:underline">Focus here</button>
              </div>
            </>
          ) : (
            <p className="text-muted-foreground">Select a node to inspect it. Drag to pan, scroll to zoom; Tab to a node, arrow keys move between nodes, Enter inspects.</p>
          )}
          <div className="flex gap-2 border-t pt-3">
            <button className="rounded border px-2 py-0.5 hover:bg-accent" onClick={() => panZoom.set((v) => ({ ...v, k: Math.min(3, v.k * 1.25) }))} aria-label="Zoom in">+</button>
            <button className="rounded border px-2 py-0.5 hover:bg-accent" onClick={() => panZoom.set((v) => ({ ...v, k: Math.max(0.05, v.k / 1.25) }))} aria-label="Zoom out">−</button>
            <button className="rounded border px-2 py-0.5 hover:bg-accent" onClick={fit}>Fit</button>
          </div>
          <p className="text-xs text-muted-foreground">{shown.nodes.length} of {full.nodes.length} nodes, {shown.edges.length} edges{mode === "lattice" ? ". Dashed outline: Dynamic, a gradual boundary and not a proper type." : "."}</p>
        </aside>
      </div>
    </div>
  );
}
