# telos-docs

Renderer for a Telos `ApiDocBundle` (React 19, TanStack Start, shadcn/ui-style components, Tailwind 4).
It renders a finished bundle; it never inspects Telos source or resolves symbols (spec §4).

```sh
pnpm install
pnpm dev                                   # fixtures/comprehensive
TELOS_DOCS_BUNDLE=/abs/api-docs.json pnpm build   # static site in dist/client
pnpm test                                  # schema validation
```

Open items: Rust `ApiDocBundle` projection and `telos doc build` wiring, Pagefind full-text search
(`pnpm index`), a `pathological` fixture, and generated (not hand-kept) TypeScript schema bindings.
The palette indexes the bundle's own symbols and members today.
