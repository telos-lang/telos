import { createFileRoute, notFound, useNavigate } from "@tanstack/react-router";
import { Suspense, lazy } from "react";
import { MODES, type Mode } from "~/lib/graph";
import { packageView } from "~/lib/bundle";

const Explorer = lazy(() => import("~/components/docs/type-system"));

export const Route = createFileRoute("/packages/$package/$version/type-system")({
  validateSearch: (search: Record<string, unknown>) => ({
    mode: MODES.includes(search.mode as Mode) ? (search.mode as Mode) : "object",
    focus: typeof search.focus === "string" ? search.focus : undefined,
    depth: [0, 1, 2, 3].includes(Number(search.depth)) ? Number(search.depth) : 0,
  }),
  loader: ({ params }) => { if (!packageView(params.package, params.version)?.bundle.graph) throw notFound(); },
  component: PackageTypeSystem,
});

function PackageTypeSystem() {
  const { package: name, version } = Route.useParams();
  const search = Route.useSearch();
  const navigate = useNavigate({ from: "/packages/$package/$version/type-system" });
  const view = packageView(name, version)!;
  return (
    <article>
      <h1 className="text-3xl font-semibold tracking-tight">Type system</h1>
      <Suspense fallback={<p className="text-sm text-muted-foreground">Loading the graph…</p>}>
        <Explorer graph={view.bundle.graph!} state={search} onState={(next) => navigate({ search: { ...next, focus: next.focus }, replace: true })} hrefFor={(id) => `${view.basePath}/api/${encodeURIComponent(id)}`} />
      </Suspense>
    </article>
  );
}
