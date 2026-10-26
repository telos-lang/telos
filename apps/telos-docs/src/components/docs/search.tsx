import { useNavigate } from "@tanstack/react-router";
import { Search as SearchIcon } from "lucide-react";
import { useEffect, useState } from "react";
import { Button } from "~/components/ui/button";
import { CommandDialog, CommandEmpty, CommandInput, CommandItem, CommandList } from "~/components/ui/command";
import { searchEntries } from "~/lib/bundle";
import { SymbolKind } from "./symbol-kind";

/** Command palette over the bundle-derived index. Opens with `/` or Cmd/Ctrl+K. */
export function Search() {
  const [open, setOpen] = useState(false);
  const navigate = useNavigate();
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
      <CommandDialog open={open} onOpenChange={setOpen}>
        <CommandInput placeholder="Search symbols and members…" />
        <CommandList>
          <CommandEmpty>No results.</CommandEmpty>
          {searchEntries.map((entry) => (
            <CommandItem
              key={`${entry.to}#${entry.hash ?? ""}`}
              value={`${entry.title} ${entry.detail} ${entry.summary}`}
              onSelect={() => {
                setOpen(false);
                void navigate({ to: "/api/$symbol", params: { symbol: entry.to }, hash: entry.hash });
              }}
            >
              <span className="min-w-0">
                <span className="block truncate font-medium">{entry.title}</span>
                <span className="block truncate font-mono text-xs text-muted-foreground">{entry.detail}</span>
              </span>
              <SymbolKind kind={entry.kind} />
            </CommandItem>
          ))}
        </CommandList>
      </CommandDialog>
    </>
  );
}
