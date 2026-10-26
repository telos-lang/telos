import { Link, createFileRoute } from "@tanstack/react-router";
import { DocumentationBody } from "~/components/docs/documentation-body";
import { bundle, collection, moduleLabel, moduleSlug, modules, packageViews } from "~/lib/bundle";

export const Route = createFileRoute("/")({ component: Overview });

function Overview() {
  const { package: pkg, coverage } = bundle;
  const percent = coverage.total === 0 ? 0 : Math.round((coverage.documented / coverage.total) * 100);
  return (
    <article>
      <p className="font-mono text-sm text-muted-foreground">{pkg.name} {pkg.version}</p>
      <h1 className="mt-1 text-3xl font-semibold tracking-tight">{pkg.name}</h1>
      {pkg.summary && <p className="mt-2 text-base text-muted-foreground">{pkg.summary}</p>}
      {coverage.total > 0 && (
        <div className="mt-5 max-w-sm">
          <div className="flex justify-between text-xs text-muted-foreground"><span>Documentation coverage</span><span>{coverage.documented} / {coverage.total} ({percent}%)</span></div>
          <div className="mt-1.5 h-1.5 rounded-full bg-muted" role="img" aria-label={`${percent}% of public symbols documented`}>
            <div className="h-full rounded-full bg-primary" style={{ width: `${percent}%` }} />
          </div>
        </div>
      )}
      <div className="mt-6"><DocumentationBody>{pkg.readme}</DocumentationBody></div>
      {collection && (
        <section className="mt-10">
          <h2 className="border-b pb-2 text-xl font-semibold tracking-tight">Packages</h2>
          <ul className="divide-y">
            {packageViews.map((view) => (
              <li key={view.basePath} className="py-3">
                <a href={`${view.basePath}/`} className="font-mono text-sm font-medium text-primary hover:underline">{view.bundle.package.name} {view.bundle.package.version}</a>
                {view.bundle.package.summary && <p className="text-sm text-muted-foreground">{view.bundle.package.summary}</p>}
              </li>
            ))}
          </ul>
        </section>
      )}
      <h2 className="mt-10 border-b pb-2 text-xl font-semibold tracking-tight">Modules</h2>
      <ul className="divide-y">
        {modules.map((module) => (
          <li key={moduleSlug(module.path)} className="py-3">
            <Link to="/modules/$module" params={{ module: moduleSlug(module.path) }} className="font-mono text-sm font-medium text-primary hover:underline">{moduleLabel(module.path)}</Link>
            {module.summary && <p className="text-sm text-muted-foreground">{module.summary}</p>}
          </li>
        ))}
      </ul>
    </article>
  );
}
