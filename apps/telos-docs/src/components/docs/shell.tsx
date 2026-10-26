import { Link } from "@tanstack/react-router";
import { Menu } from "lucide-react";
import { useState } from "react";
import { Button } from "~/components/ui/button";
import { ScrollArea } from "~/components/ui/scroll-area";
import { Sheet, SheetContent, SheetDescription, SheetTitle, SheetTrigger } from "~/components/ui/sheet";
import { bundle } from "~/lib/bundle";
import { ModuleTree } from "./module-tree";
import { Search } from "./search";
import { ThemeToggle } from "./theme-toggle";

/** Three-column shell: sidebar (Sheet below lg), content, and a per-page TOC rendered by pages. */
export function Shell({ children }: { children: React.ReactNode }) {
  const [open, setOpen] = useState(false);
  return (
    <div className="min-h-screen">
      <a href="#main" className="sr-only focus:not-sr-only focus:fixed focus:left-2 focus:top-2 focus:z-50 focus:rounded-md focus:bg-background focus:px-3 focus:py-2 focus:shadow">Skip to content</a>
      <header className="sticky top-0 z-40 flex h-14 items-center gap-2 border-b bg-background/85 px-3 backdrop-blur sm:px-5">
        <Sheet open={open} onOpenChange={setOpen}>
          <SheetTrigger asChild>
            <Button variant="ghost" size="icon" className="lg:hidden" aria-label="Open navigation"><Menu /></Button>
          </SheetTrigger>
          <SheetContent>
            <SheetTitle className="border-b px-4 py-3 text-sm font-semibold">{bundle.package.name}</SheetTitle>
            <SheetDescription className="sr-only">Package navigation</SheetDescription>
            <ScrollArea className="flex-1"><ModuleTree onNavigate={() => setOpen(false)} /></ScrollArea>
          </SheetContent>
        </Sheet>
        <Link to="/" className="flex items-baseline gap-2 font-semibold tracking-tight">
          <span>Telos</span><span className="text-muted-foreground">/</span><span>{bundle.package.name}</span>
        </Link>
        <span className="rounded-md border px-1.5 py-0.5 font-mono text-[11px] text-muted-foreground">{bundle.package.version}</span>
        <div className="ml-auto flex items-center gap-1.5"><Search /><ThemeToggle /></div>
      </header>
      <div className="mx-auto grid max-w-[90rem] lg:grid-cols-[17rem_minmax(0,1fr)]">
        <aside className="sticky top-14 hidden h-[calc(100vh-3.5rem)] border-r lg:block">
          <ScrollArea className="h-full"><ModuleTree /></ScrollArea>
        </aside>
        <main id="main" className="min-w-0 px-4 py-8 sm:px-8">{children}</main>
      </div>
    </div>
  );
}
