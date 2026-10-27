import { createFileRoute, useNavigate } from "@tanstack/react-router";
import { Suspense, lazy } from "react";
import { MODES, type Mode } from "~/lib/graph";
import { defaultView } from "~/lib/bundle";

// The explorer is its own chunk; the entry bundle carries none of its code.
const Explorer = lazy(() => import("~/components/docs/type-system"));

interface Search {
  mode: Mode;
  focus?: string;
  depth: number;
}

export const Route = createFileRoute("/type-system")({
  validateSearch: (search: Record<string, unknown>): Search => ({
    mode: MODES.includes(search.mode as Mode) ? (search.mode as Mode) : "object",
    focus: typeof search.focus === "string" ? search.focus : undefined,
    depth: [0, 1, 2, 3].includes(Number(search.depth)) ? Number(search.depth) : 0,
  }),
  component: TypeSystem,
});

function TypeSystem() {
  const search = Route.useSearch();
  const navigate = useNavigate({ from: "/type-system" });
  const graph = defaultView.bundle.graph;
  if (!graph) return <p className="text-sm text-muted-foreground">This bundle carries no graph.</p>;
  return (
    <article>
      <h1 className="text-3xl font-semibold tracking-tight">Type system</h1>
      <p className="mt-1 mb-4 text-sm text-muted-foreground">Classes, metaclasses, traits and the proper-type lattice, as the compiler published them.</p>
      <Suspense fallback={<p className="text-sm text-muted-foreground">Loading the graph…</p>}>
        <Explorer graph={graph} state={search} onState={(next) => navigate({ search: next, replace: true })} hrefFor={(id) => `/api/${encodeURIComponent(id)}`} />
      </Suspense>
    </article>
  );
}
