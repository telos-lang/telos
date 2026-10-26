# telos-docs

Renderer for a Telos `ApiDocBundle` (React 19, TanStack Start, shadcn/ui-style components, Tailwind 4).
It renders a finished bundle; it never inspects Telos source or resolves symbols (spec §4).

```sh
pnpm install
pnpm dev                                   # fixtures/comprehensive
TELOS_DOCS_BUNDLE=/abs/api-docs.json pnpm build   # static site in dist/client
pnpm test                                  # schema validation
```

From the compiler (bundle schema 1, projected by `telos-doc-site::generate_bundle`):

```sh
telos doc --format bundle --output DIR source …   # DIR/api-docs.json
telos doc --format web --output SITE source …     # builds this app with that bundle, copies dist/client to SITE
```

Limits of schema 1 today: PRESENTATION records retain no declaration form or types, so symbols are
`declaration`, signatures are the authored name only (no type links), and documented implementation
callables are omitted (reported as a warning). Open: Pagefind full-text search (`pnpm index`), a
`pathological` fixture, and generated (not hand-kept) TypeScript bindings.
