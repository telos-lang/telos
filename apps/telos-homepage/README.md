# Telos homepage

The official book-first Telos website application. Next.js 16 App Router, React 19, TypeScript, Tailwind 4, and locally customized shadcn-style primitives (Radix, CVA, Lucide). Dark by default, with a persistent light-theme preference.

## Run locally

```sh
cd apps/telos-homepage
pnpm install
pnpm dev
```

Open http://127.0.0.1:3102. Port 3002 was occupied in the development checkout; this independent app uses 3102.

```sh
pnpm build
pnpm start
pnpm test
pnpm typecheck
```

Next.js serves static landing/reference pages and dynamic book/atlas routes. Deploy the application with its generated server snapshot; `.generated/book.json` is not a public static endpoint. This is not a pure static export yet.

## Application organization

- `content/book/`: canonical migrated developer resource, including complete examples, diagrams, plans and verification history.
- `content/atlas/core.json`: explicitly curated semantic relationships with source provenance.
- `scripts/build_content.py`: deterministic content projection, link and asset mapping, lexical Universe inventory.
- `scripts/api_projection.py`: optional adapter for existing compiler API bundles.
- `src/app/`: Next.js routes and global theme.
- `src/components/`: book shell, chapter navigation, contextual class tower, searchable reference, interactive atlas, Markdown rendering and UI primitives.
- `tests/`: snapshot integrity and browser smoke tests.

The existing `apps/telos-docs` remains the compiler-generated API renderer. Its canonical schema and semantic producer are not replaced by the homepage.

## API bundles

The homepage can render API symbols and member signatures from a real schema-v2 ApiDocBundle or documentation collection:

```sh
TELOS_API_BUNDLE=/absolute/path/api-docs.json pnpm build
```

The adapter validates the fields it consumes; complete canonical validation is owned by Telosdoc. The reference page explicitly indicates when no bundle is configured. The default snapshot uses a source declaration inventory, not a fake bundle. Compiler metadata generation, deep signature-member links, API docs directive compatibility and automatic full semantic atlas generation remain follow-on work.

## Verification

The source inventory is a bounded lexical scan, not a resolved export list or compiler API. Explicit private/internal candidates are omitted from the index; linked raw source views may include non-public implementation code. Treat the current development build as a local engineering preview until a publication visibility policy is implemented. Curated atlas relations identify their source and do not claim compilation or runtime support.

Existing Telos example digests and historical receipts were preserved during migration. The old docs/dev path is a compatibility pointer.

From the repository root:

```sh
python3 apps/telos-homepage/content/book/visuals/tooling/render.py --check
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s apps/telos-homepage/content/book/visuals/tooling -p 'test_*.py'
```

For the browser smoke test, start the production site in a separate terminal and run `node tests/browser-smoke.mjs` from this app. It uses a local Chrome installation (override CHROME_PATH). Screenshots are local ignored diagnostics under .generated.

## Direction

The semantic atlas deliberately distinguishes nominal ancestry, class-of, conformance, requirements, blanket evidence and aliases. The full Universe inventory is accessible as a separate organized card view. The initial curated graph is not exhaustive. Future work: compiler-driven coverage, interactive structural/authority diagrams, collision-aware large-graph layout, source-aware syntax highlighting, richer book search and publication/deployment infrastructure.

## Source browser and highlighting

The /source section is the package/module/declaration browser. content/source-packages.json is the explicit eligibility catalogue. Default builds are development previews; TELOS_SOURCE_MODE=published pnpm build restricts this browser to reviewed ready entries with evidence paths. No package is currently asserted ready. This gate is not a site-wide publication audit: raw sources may still be projected into the private book snapshot. The catalogue includes full src modules, including .telos module export files, but excludes tests, experiments not selected by the manifest, and non-source artifacts. The module outline and contextual syntax roles are lexical, not compiler-resolved.

JetBrains Mono is self-hosted through Fontsource. The shared CodeView renders Telos code in the book and source browser; it preserves exact source for copying, uses stable line anchors in the source browser, and distinguishes declarations, generic binders and references, projections, type-lambda binders, constraints, labels, selectors and numeric units. Other languages remain plain text.

## Documentation diagrams

Markdown image references ending in `.diagram.svg` resolve to their validated neighboring JSON model at content-build time. The documentation renderer uses the native components in `src/components/diagrams/`; the generated SVG is preserved as a portable export. See the [visual documentation guide](content/book/visuals/README.md) for model format and authoring rules. Run `node tests/document-diagrams-browser.mjs` against the local site to exercise the eight views and expansion controls.

## Semantic atlas workspace

The atlas uses React Flow (`@xyflow/react`) for card interaction and ELK (`elkjs`) for deterministic layered placement and orthogonal routing. See [atlas architecture](docs/semantic-atlas.md). The automatic view uses compact cards for more than fourteen nodes, detailed cards for smaller views, and screen-space hover details at all zoom levels. Use the layout direction and density controls to change the projection; Auto-layout discards manual positions. Dragging a card preserves other card positions and reroutes affected connections. Click a card or edge to inspect its semantic provenance; filter relation kinds or focus one to three hops around a node. The minimap, fit controls and expanded canvas provide overview navigation.

Run the focused browser regression against a running site with `TELOS_SITE_URL=http://127.0.0.1:<port> node tests/atlas-browser.mjs`. `pnpm test` includes the deterministic geometry checks.

The code viewer renders exact `///` and `//!` TelosDoc blocks inline by default. The Docs/Raw toolbar toggle restores original comment lines, and Copy source always returns the original text. Documentation uses Markdown, structured canonical tag sections, safe external links and visibly unresolved semantic references (compiler resolution is not yet wired into the website). Highlighting distinguishes syntactically recognizable fields, property methods, callable methods and keyword families; dotted accesses remain contextual when semantic identity is unknown.

Source symbols support hover previews and click-to-declaration navigation using the catalogue's scoped source index. Unique targets use line-and-column fragment anchors; matching overloads present a chooser. The index follows imports, re-exports and explicit receiver types, but is not compiler-owned semantic resolution. Unresolved references remain ordinary syntax-highlighted text.

## Global search

The header's Search Telos button and Ctrl/Command+K open the same application-wide navigator as the source workspace's Go to symbol and Go to file buttons. Tabs cover All, Documents, Symbols, Modules, Files, and Actions. Switch tabs without losing the query; use Alt+Left/Right in the search field to cycle domains, arrows to select, Enter to activate, and Escape to close. Explicit query prefixes are `doc:`, `sym:`, `mod:`, `file:` and `>` (actions). The browser's Ctrl/Command+P and Ctrl/Command+T shortcuts are not intercepted.

Document results are indexed from complete eligible Markdown pages in the book/spec snapshots, using heading identities shared with the renderer and page contents. Source, file, and module results use the existing eligible source catalogue, including its preview/published policy. Symbol results retain lexical provenance; they are not compiler-resolved. Actions run registered client commands, not server-side code. The unified server endpoint is `/api/search`; the prior source endpoint remains compatible.

Run `TELOS_SITE_URL=http://127.0.0.1:3102 node tests/global-search-browser.mjs` against a running site.
