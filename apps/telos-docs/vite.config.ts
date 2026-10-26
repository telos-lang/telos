import { tanstackStart } from "@tanstack/react-start/plugin/vite";
import tailwindcss from "@tailwindcss/vite";
import viteReact from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// The site is fully static: every route is prerendered by crawling links from `/`.
export default defineConfig({
  resolve: {
    alias: {
      "~": new URL("./src", import.meta.url).pathname,
      // The immutable build input (spec §5); fixtures drive frontend work without the compiler.
      "@bundle": process.env.TELOS_DOCS_BUNDLE ?? new URL("./fixtures/comprehensive/api-docs.json", import.meta.url).pathname,
    },
  },
  plugins: [
    tailwindcss(),
    tanstackStart({
      prerender: { enabled: true, crawlLinks: true },
    }),
    viteReact(),
  ],
});
