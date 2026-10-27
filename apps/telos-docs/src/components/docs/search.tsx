import { Search as SearchIcon } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { Button } from "~/components/ui/button";
import { CommandDialog, CommandEmpty, CommandInput, CommandItem, CommandList } from "~/components/ui/command";
import { hitPath, search } from "~/lib/search";
import { usePackageView } from "./package-context";
import { SymbolKind } from "./symbol-kind";

/** Command palette over the bundle-derived index. Opens with `/` or Cmd/Ctrl+K. */
export function Search() {
  const [open, setOpen] = useState(false);
  const view = usePackageView();
  const [query, setQuery] = useState("");
  const hits = useMemo(() => search(view.searchDocuments, query), [view, query]);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const typing = event.target instanceof HTMLElement && /^(INPUT|TEXTAREA)$/.test(event.target.tagName);
      if ((event.key === "k" && (event.metaKey || event.ctrlKey)) || (event.key === "/" && !typing)) {
        event.preventDefault();
        setOpen((value) => !value);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  return (
    <>
      <Button variant="outline" size="sm" className="w-9 justify-center px-0 text-muted-foreground sm:w-64 sm:justify-start sm:px-2.5" onClick={() => setOpen(true)} aria-label="Search the API">
        <SearchIcon />
        <span className="hidden flex-1 text-left font-normal sm:inline">Search API…</span>
        <kbd className="hidden rounded border bg-muted px-1.5 text-[11px] sm:inline">/</kbd>
      </Button>
      <CommandDialog open={open} onOpenChange={setOpen} shouldFilter={false}>
        <CommandInput value={query} onValueChange={setQuery} placeholder="Search symbols and members… try kind:trait, module:collections, Iterator.next" />
        <CommandList>
          {query.trim() !== "" && hits.length === 0 && <CommandEmpty>No results.</CommandEmpty>}
          {hits.map((doc) => {
            const target = hitPath(doc);
            return (
              <CommandItem
                key={doc.id}
                value={doc.id}
                onSelect={() => {
                  setOpen(false);
                  window.location.assign(`${view.basePath}/api/${encodeURIComponent(target.symbol)}${target.hash ? `#${encodeURIComponent(target.hash)}` : ""}`);
                }}
              >
                <span className="min-w-0">
                  <span className="block truncate font-medium">{doc.displayName}</span>
                  <span className="block truncate font-mono text-xs text-muted-foreground">{doc.qualifiedName}</span>
                  {doc.summary && <span className="block truncate text-xs text-muted-foreground">{doc.summary}</span>}
                </span>
                <SymbolKind kind={doc.kind} />
              </CommandItem>
            );
          })}
        </CommandList>
      </CommandDialog>
    </>
  );
}
