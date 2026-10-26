import { createFileRoute, notFound } from "@tanstack/react-router";
import { moduleLabel, moduleSlug, packageView, symbolsOf } from "~/lib/bundle";

export const Route = createFileRoute("/packages/$package/$version/modules/")({
  loader: ({ params }) => { if (!packageView(params.package, params.version)) throw notFound(); },
  component: Modules,
});

function Modules() {
  const { package: name, version } = Route.useParams();
  const view = packageView(name, version)!;
  return <article><h1 className="text-3xl font-semibold tracking-tight">Modules</h1><ul className="mt-6 divide-y">{view.modules.map((module) => <li key={moduleSlug(module.path)} className="py-3"><a href={`${view.basePath}/modules/${encodeURIComponent(moduleSlug(module.path))}`} className="font-mono text-sm font-medium text-primary hover:underline">{moduleLabel(module.path)}</a><span className="ml-2 text-xs text-muted-foreground">{symbolsOf(view, module.path).length} symbols</span>{module.summary && <p className="text-sm text-muted-foreground">{module.summary}</p>}</li>)}</ul></article>;
}
