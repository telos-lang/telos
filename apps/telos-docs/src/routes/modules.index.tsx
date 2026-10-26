import { Link, createFileRoute } from "@tanstack/react-router";
import { moduleLabel, moduleSlug, modules, symbolsOf } from "~/lib/bundle";

export const Route = createFileRoute("/modules/")({ component: Modules });

function Modules() {
  return (
    <article>
      <h1 className="text-3xl font-semibold tracking-tight">Modules</h1>
      <ul className="mt-6 divide-y">
        {modules.map((module) => (
          <li key={moduleSlug(module.path)} className="py-3">
            <Link to="/modules/$module" params={{ module: moduleSlug(module.path) }} className="font-mono text-sm font-medium text-primary hover:underline">{moduleLabel(module.path)}</Link>
            <span className="ml-2 text-xs text-muted-foreground">{symbolsOf(module.path).length} symbols</span>
            {module.summary && <p className="text-sm text-muted-foreground">{module.summary}</p>}
          </li>
        ))}
      </ul>
    </article>
  );
}
