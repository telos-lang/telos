# Telos visual documentation

Status: native website components and portable static rendering implemented. Visualizations are instructional artifacts, not independent semantic authority.

Use ASCII for compact source and terminal-friendly trees, Mermaid for unsupported process views, and semantic diagram models for ordered interactions, transitions, structural coordinates and relationship-heavy views. A semantic model states what the members and relationships mean; the renderer determines presentation.

## Authoring workflow

1. Choose the view using [diagram selection](diagram-selection.md).
2. Create a chapter-local `diagrams/<name>.diagram.json` model using the [model format](model-format.md).
3. Supply a descriptive title, scope, explanation, and repository-relative source references.
4. Render from repository root: `python3 apps/telos-homepage/content/book/visuals/tooling/render.py`.
5. Embed the resulting `<name>.diagram.svg` using ordinary Markdown image syntax with meaningful alt text. Keep a textual summary or table for readers who cannot inspect the image.
6. Run `python3 apps/telos-homepage/content/book/visuals/tooling/render.py --check` and the tests: `python3 -m unittest discover -s apps/telos-homepage/content/book/visuals/tooling -p 'test_*.py'`.

No third-party Python dependencies, frontend, or custom Markdown dialect are required for authoring. The renderer accepts explicit model paths to limit an operation. It checks model validity, source path existence, IDs within the invocation and byte-for-byte output freshness. It does not prove the language semantics of authored relationships.

See [design system](design-system.md), [gallery](gallery/README.md), and [development plan](roadmap.md).

## Supported diagram components

| Kind | Intended view |
|---|---|
| hierarchy | Compact nominal or organizational tree |
| parallel-hierarchy | Aligned superclass chains and typed cross-lane correspondence |
| relation-graph | Ranked nodes with distinct labeled semantic edges |
| organization-map | Bird's-eye grouped members; no implied inheritance |
| anatomy | Components, behavior, construction and other compartments |
| composition | Flat member expansion with explicit provenance |
| pipeline | Typed stage ports and adjacent equality/mismatch |
| matrix | Route, capability, coverage and comparison cells |
| sequence | Participants, ordered calls, returns and signals |
| state-machine | Initial state, terminal states, guarded transitions and exploratory navigation |
| type-lattice | Selected upward subtype relations, not a nominal class tree |
| structural-lanes | Distinct positional, keyed and complete-replay coordinate lanes |
| coordinate-map | Explicit correspondence between source and target coordinates |
| declaration-map | Semantic declarations with grouped members and source identities |
| dispatch-resolution | Authored argument cases and route applicability, specificity and ambiguity |
| authority-boundary | Owner, delegate and consumer compartments with admitted or denied crossings |
| derivation | Premises, rule, conclusion and remaining obligations |
| evaluation-phases | Ordered steps and explicit phase transfers |
| storage-graph | Bounded acyclic reference graph and shared targets |

These are initial bounded layouts, not a general graph drawing system. For large graphs split into overview and detail views. The homepage renders all nineteen kinds as native components; outside the homepage, Markdown uses the generated SVG.

## Native website rendering

The homepage content builder validates every diagram model, resolves references to its generated SVG, and projects the model into the page snapshot. A normal standalone Markdown image referencing a chapter-local or shared `.diagram.svg` automatically selects the native renderer. Ordinary images retain their existing behavior. No MDX or raw HTML is necessary.

The diagram frame provides theme-aware surfaces, model inspection, a portable SVG export, source provenance and an expanded keyboard-accessible dialog. Hierarchy branches can be collapsed; relationship graphs support direct-neighbor focus and reset; composition fragments can be selected to trace member provenance. Sequence messages can be inspected individually, with authored activation intervals, alternative branch selection and step playback; state transitions can be explored and reset. Guards are descriptive and are not executed. Type lattices use the shared ranked graph layout with upward subtype arrows. Structural lanes preserve declared coordinate ordering. These controls change the presentation, not the semantic model. Matrices retain row and column headings and labeled cell states. Pipeline stages adapt to the available reading-column width, and wide diagrams scroll within their own region. Use a standalone image paragraph, rather than placing a diagram inline inside prose.

Frontend implementation: `src/components/diagrams/`, `src/lib/diagram-model.ts`, and `src/app/diagrams.css` in the homepage app. Validate changes with `pnpm test` and `pnpm typecheck`. With the local site running, execute `node tests/document-diagrams-browser.mjs` for all nineteen views, expansion, keyboard focus, branch collapse, relation focus, provenance tracing, adaptive pipelines, theme and mobile checks.

Each pattern family now has a visual overview. Reuse a relevant model by referencing its SVG rather than creating another JSON copy. Add more detailed diagrams only when they clarify a distinct relationship or semantic obligation.

## Semantic workspace

The frame owns the overview, inspect, source and presentation modes. Graph-like views add zoom, fit and pan; selection is shared with the inspector. Declaration and type-expression rendering reuse the existing Telos lexer and declaration icon system. Stable figure IDs are \`diagram-<model-id>\`.

Optional \`source_links\` identify an explicit element, repository-relative Telos path, one-based line and exact trimmed line text. Validation rejects stale text, unknown elements and undeclared provenance. The browser highlights both the element and its corresponding source line. This is authored navigation, not a resolved compiler source map.

Optional \`navigation\` entries link an element to an exact curated Atlas node or a published API symbol/member. API links are exposed only when the matching bundle identity is configured in the homepage snapshot. No matching by name is performed.

The opt-in API projector \`visuals/tooling/generate_api_diagrams.py\` accepts an existing repository-local schema-v2 bundle, repeated exact \`--symbol\` identity keys and an explicit \`--output\` directory. It preserves published symbol and member identities and signatures, partitions large declarations into bounded views, and writes JSON plus SVG. Configure the same actual bundle through \`TELOS_API_BUNDLE\` for API deep links. No fixture or synthetic compiler metadata is published by default.

Run \`node tests/semantic-workspace-browser.mjs\` against the local site to exercise coordinate selection, source linking, viewport modes, route cases, trace playback, graph filtering and topology.

### Graph routing

Relation, lattice, state topology and storage views use a shared obstacle-aware orthogonal router. The fixed semantic ranks and node identities are preserved. Distinct ports, free-space routing, congestion costs and collision-checked labels improve readability. The rounded option follows the routed polyline rather than introducing an unconstrained spline. Relationship inventories retain labels that cannot safely fit on the canvas. The SVG renderer also routes relation and storage graphs around intermediate cards; portable state machines now retain directed topology and explicit transition inventories.

See the [Universe source-linked gallery](gallery/README.md#universe-source-linked-views) for actual callable and iteration contracts, not inferred compiler metadata.

### Automatic source projection

The package source browser exposes a Diagrams view for each module in the configured source catalogue. It reuses the existing enriched lexical outline and the declaration-map component, groups source entries by declaration role, retains qualified selectors when available, and splits large declarations into bounded parts without dropping members. A selected entry shows its exact source line and nearby source context. No compiler-owned identity or visibility proof is inferred.

For curated book figures, run the explicit projection tool from the homepage directory:

\`\`\`sh
pnpm content
node scripts/generate_source_diagrams.mjs \
  --module packages/universe/src/callable/family.telos \
  --owner L11 --output content/book/patterns/behavioral/operation-capability/diagrams
python3 content/book/visuals/tooling/render.py
\`\`\`

The owner is an exact lexical outline ID, not a compiler identity; regenerate and review models when source lines move. Generated book figures have validated SVG exports. The on-demand source browser provides JSON and standalone SVG export. The lightweight client-side declaration SVG serializer preserves the same projected model, source lines and member groups; curated book diagrams retain the canonical Python renderer. Source context is served exclusively from existing catalogue/book snapshots and rejected if the recorded line text no longer matches.

### Catalogue and declaration exploration

The website's diagram catalogue (`/diagrams`) indexes the authored figures actually embedded in book chapters. Search includes model titles, descriptions, labels, source paths and chapter context; kind and provenance filters intersect with the search. Each diagram has a permanent catalogue URL and links to all known chapter placements. Related-model navigation is limited to exact shared Telos source paths or curated Atlas node identities; this is provenance navigation, not semantic inference.

Declaration-map sections can be collapsed, filtered and rendered in compact or detailed mode. Large views begin with oversized sections collapsed. Selecting a source-linked member reveals its containing section. The module browser offers exact projected diagram links through `?view=diagrams&diagram=<model-id>` (identities remain lexical and can change when declaration lines move).

The source SVG exporter runs entirely in the client from the projected model, with escaped XML and bounded text wrapping. Its layout is deliberately a portable declaration inventory rather than a pixel-for-pixel screenshot or a second general-purpose semantic renderer.

Regression checks: `node --test tests/diagram-catalogue.test.mjs tests/source-diagram-svg.test.mjs` and `node tests/diagram-catalogue-browser.mjs`.

### Shared semantic graph infrastructure

The Atlas and documentation graph components share the same relation-style vocabulary, SVG arrowhead primitives, syntax-highlighted type expressions, directed traversal, geometry measurements and collision-constrained cubic smoothing. The documentation JSON retains its established relation names (for example superclass and conformance); these are mapped to the Atlas presentation styles, without deriving additional semantic edges. Equality remains undirected in the drawing.

The Atlas still uses ELK layout and its manual drag router. Book figures use fixed semantic ranks and the lightweight obstacle-aware router. Both can consume the same geometry and spline utilities; the two placement strategies are intentionally separate because their interaction and scale requirements differ.

Atlas neighbourhood radius now means exactly the requested maximum number of undirected graph hops. The inspector can also highlight incoming, outgoing or both directed paths in the visible graph. Related documentation links are reverse-indexed from explicit Atlas navigation associations in curated diagrams. They do not infer relationships from names.

Regression tests: \`tests/semantic-graph.test.mjs\`, \`tests/semantic-graph-browser.mjs\`, the existing Atlas layout and edge-path tests, and documentation routing browser audit.
