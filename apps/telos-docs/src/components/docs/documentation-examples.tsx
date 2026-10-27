import { Badge } from "~/components/ui/badge";
import type { ApiSymbol } from "~/schema/api-docs";

type Example = ApiSymbol["examples"][number];

const modeLabels: Record<NonNullable<Example["mode"]>, string> = {
  run: "runs",
  noRun: "compile only",
  compileFail: "expected compile failure",
  ignore: "not checked",
};

/** Renders retained examples with their source language and checking mode. */
export function DocumentationExamples({ examples, title }: { examples: Example[]; title?: string }) {
  if (examples.length === 0) return null;

  return (
    <div className="space-y-3">
      {title && <h3 className="text-sm font-medium">{title}</h3>}
      {examples.map((example, index) => (
        <figure key={`${example.title ?? "example"}-${index}`}>
          {(example.title || example.mode) && (
            <figcaption className="mb-1 flex flex-wrap items-center gap-2 text-sm">
              {example.title && <span className="font-medium">{example.title}</span>}
              {example.mode && <Badge variant="outline">{modeLabels[example.mode]}</Badge>}
            </figcaption>
          )}
          <pre className="overflow-x-auto rounded-lg border bg-muted/50 p-4 font-mono text-[13px] leading-6">
            <code className={example.language ? `language-${example.language}` : undefined}>{example.code}</code>
          </pre>
        </figure>
      ))}
    </div>
  );
}
