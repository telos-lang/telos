import { HeadContent, Outlet, Scripts, createRootRoute } from "@tanstack/react-router";
import { Shell } from "~/components/docs/shell";
import { bundle } from "~/lib/bundle";
import "~/styles.css";

// Applies the stored or system theme before first paint; the only inline script.
const THEME = `try{var t=localStorage.getItem("telos-theme");if(t==="dark"||(!t&&matchMedia("(prefers-color-scheme: dark)").matches))document.documentElement.classList.add("dark")}catch(e){}`;

export const Route = createRootRoute({
  head: () => ({
    meta: [
      { charSet: "utf-8" },
      { name: "viewport", content: "width=device-width, initial-scale=1" },
      { title: `${bundle.package.name} ${bundle.package.version} — Telos API` },
      { name: "description", content: bundle.package.summary || `API documentation for ${bundle.package.name}` },
    ],
  }),
  shellComponent: ({ children }) => (
    <html lang="en" suppressHydrationWarning>
      <head>
        <script dangerouslySetInnerHTML={{ __html: THEME }} />
        <HeadContent />
      </head>
      <body>
        <Shell>{children}</Shell>
        <Scripts />
      </body>
    </html>
  ),
  component: Outlet,
});
