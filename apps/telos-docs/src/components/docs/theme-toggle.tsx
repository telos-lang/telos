import { Moon, Sun } from "lucide-react";
import { Button } from "~/components/ui/button";

/** Toggles the `dark` class; the choice is applied before paint by the inline script in the root. */
export function ThemeToggle() {
  return (
    <Button
      variant="ghost"
      size="icon"
      aria-label="Toggle theme"
      onClick={() => {
        const dark = document.documentElement.classList.toggle("dark");
        try { localStorage.setItem("telos-theme", dark ? "dark" : "light"); } catch { /* storage may be unavailable */ }
      }}
    >
      <Sun className="hidden dark:block" />
      <Moon className="dark:hidden" />
    </Button>
  );
}
