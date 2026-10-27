import { Badge } from "~/components/ui/badge";
import { cn } from "~/lib/utils";

const color: Record<string, string> = {
  class: "text-api-class",
  metaclass: "text-api-class",
  trait: "text-api-trait",
  data: "text-api-data",
  enum: "text-api-data",
  method: "text-api-method",
  operator: "text-api-method",
  constructor: "text-api-method",
  field: "text-api-field",
  associatedType: "text-api-type",
  alias: "text-api-type",
};

const label = (kind: string) => kind.replace(/([A-Z])/g, " $1").toLowerCase();

/** Kind badge; the text carries the identity, colour is only an accent. */
export function SymbolKind({ kind, className }: { kind: string; className?: string }) {
  return <Badge className={cn(color[kind] ?? "text-api-static", className)}>{label(kind)}</Badge>;
}
