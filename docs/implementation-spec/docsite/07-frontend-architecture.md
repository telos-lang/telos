# 07 — Frontend architecture

`apps/telos-docs` is a TanStack Start/Router application (React 19, Tailwind 4, Radix
primitives, shadcn-style components, zod, `cmdk`, `react-markdown`, Pagefind) [V:
`apps/telos-docs/package.json`]. This document specifies the component tree, route
consolidation, theming tokens, the wrapping algorithm, search, and bundle-splitting that
implement [05](05-declaration-pages.md) and [06](06-hierarchy-and-type-system-explorer.md).
It closes D8 (CSS half), D12, and D15.

## 1. Rule: the renderer is dumb about Telos

The frontend reads the bundle and renders. It does not split dotted strings, infer a
metaclass from a name, derive subclasses, decide whether a type is inferred, or choose
which relations exist (DS-I1, DS-I9). Every such decision arrives as data. Review checklist
item: a PR that adds `.split(".")` over an id, or a `kind === "class" && name.endsWith(" class")`
check, is rejected.

## 2. Component architecture

```text
apps/telos-docs/src/components/docs/
  semantic/
    semantic-signature.tsx     renders an element stream with wrapping
    semantic-token.tsx         one token: role → class, ref → <SemanticReference>
    semantic-reference.tsx     link / button + HoverCard wiring, resolution states
    symbol-hover-card.tsx      the preview content (§5.1 of 05)
    wrap.ts                    pure layout: groups + width → line breaks
  declaration/
    declaration-shell.tsx      header + body slot + chrome
    class-storage.tsx          STORAGE rows with aligned names
    data-product-shape.tsx     (header handles it; wrapper for component docs)
    data-sum-shape.tsx         variants, elision control
    relationship-strip.tsx
    metaclass-header.tsx
  members/
    member-section.tsx         titled, nonempty-only section
    callable-member.tsx        signature + docs + params/returns
    storage-member.tsx
  hierarchy/
    local-hierarchy.tsx        SVG/CSS, no graph library
  graph/                        lazy chunk
    type-system-flow.tsx
    declaration-node.tsx  (Class/Metaclass/Trait/Data/Foundation variants)
    graph-inspector.tsx
    graph-filters.tsx
    graph-legend.tsx
    elk-layout.ts
    elk.worker.ts
  symbol-page.tsx               the one symbol renderer (§3)
  module-tree.tsx               collapsible tree (§6)
  page-toc.tsx                  shape-aware
```

`api-signature.tsx` is **deleted**, not retained as an alias. Its role (a syntax-colour
loop) is superseded by `SemanticSignature`; a thin wrapper would invite the old
`target`-only mental model back.

## 3. Route consolidation (closes D12)

There are two near-identical symbol routes today: `api.$symbol.tsx` and
`packages.$package.$version.api.$symbol.tsx` [V]. Both become thin adapters over one
`SymbolPage` component. The same applies to module and overview routes where they
duplicate.

```ts
interface DocumentationView {
  basePath: string;                       // "" or "/packages/<p>/<v>"
  bundle: ApiDocBundle;
  symbolsById: Map<string, ApiSymbol>;
  referencesById: Map<string, ApiReference>;   // local ∪ collection ∪ external
  packageIdentity: { name: string; version: string };
}
```

`package-context.tsx` already provides a package view [V]; it grows `referencesById` and
becomes the single source for `DocumentationView`. Links are built by one function,
`hrefFor(view, reference)`, which handles `local`, `collection` (different package base
path), and `external` (no href). Neither route constructs URLs inline; the
`ApiBasePathContext` indirection in the current `api-signature.tsx` is removed in favour of
`hrefFor`.

## 4. Theming: syntax tokens

Syntax colours become CSS variables, defined per theme, replacing the `--api-*` set whose
`--api-type` was red (D8):

```css
:root {
  --syntax-keyword: …;      --syntax-declaration: …;   --syntax-type: …;
  --syntax-type-parameter: …; --syntax-kind: …;        --syntax-member: …;
  --syntax-receiver: …;     --syntax-mutability: …;    --syntax-operator: …;
  --syntax-punctuation: …;  --syntax-literal: …;
}
@media (prefers-color-scheme: dark) { :root:not([data-theme="light"]) { … } }
:root[data-theme="dark"] { … }
```

The two dark blocks follow whatever theme mechanism `src/styles.css` and `theme-toggle.tsx`
already use; task C1 reads them and matches rather than introducing a second mechanism.

Rules:

- **Types are never the destructive/error hue.** The `--destructive` token is reserved for
  errors; a lint-style test (AT-UI-2) asserts no `--syntax-*` variable resolves within the
  error hue range.
- Light and dark values are tuned independently for contrast (WCAG AA against
  `--code-background`, AT-UI-3).
- Tailwind exposes them as `text-syntax-*` utilities through `@theme`, replacing
  `text-api-*`. Non-signature uses of the old `--api-*` colours (symbol-kind badges, the
  icon set) are migrated explicitly, not left behind.

Role → class mapping lives in one object in `semantic-token.tsx`; unknown roles fail the
zod parse, so an unmapped role cannot silently render unstyled.

## 5. The wrapping algorithm (`wrap.ts`)

A pure function from the parsed element tree and a width to lines.

1. Parse the flat stream into a tree of groups with their direct `Break`s (balanced by
   decode-time validation).
2. `fits(group, width)`: flat width = sum of token texts + the `flat` text of breaks.
3. Render a group: if `fits`, flat. Otherwise break its **direct** `Break`s into newlines
   at `indent + 1`, then render each child group with the same procedure at its start
   column.
4. A `WhereClause` group, once broken, places each `Constraint` on its own line.
5. Width is measured in character cells using the monospace font (`ch`), recomputed on
   resize. No DOM measurement per token.

The function is deterministic and has golden tests over fixed widths (AT-UI-1). It is
independent of React so it can run in the test harness without a DOM.

## 6. Navigation: module tree

`module-tree.tsx` builds a tree from `bundle.modules` by splitting module `path` arrays
(already arrays in the bundle, not dotted strings) into nodes, with symbols as leaves.
State: expanded set, derived from the current route (active module and symbol expanded) and
user toggles (persisted in `localStorage`, guarded by try/catch; the tree renders correctly
without it). A filter input prunes nodes. Virtualisation uses a small windowing helper above a
measured node threshold (C4). Symbol rows show `SymbolKind` as an icon.

## 7. Search

`search.tsx` currently uses `cmdk` over bundle symbols [V]. It switches to the bundle's
`searchDocuments` ([04](04-bundle-and-reference-index.md) §9) and adds a small query
grammar parsed client-side:

```text
text                      free text over names and summaries
kind:trait text           restrict kind
module:collections.iteration
type:data Interval        alias of kind: for data
Iterator.Item             qualified member lookup
```

Results render with the same compact preview as the hover card so one vocabulary serves
links, popovers, and search. The static-site Pagefind index is unchanged
(`"index": "pagefind --site dist/client"`), because it indexes rendered text.

## 8. Dependencies and the release-age policy

New runtime dependencies:

| Package | Use | Loaded |
|---|---|---|
| `@radix-ui/react-hover-card` | hover card primitive (shadcn Hover Card) | main chunk |
| `@xyflow/react` | graph viewport and nodes | `type-system` chunk only |
| `elkjs` | layout | `type-system` chunk and worker only |

All versions are pinned exactly, at least two weeks old. The environment currently blocks
dependency installation through a configured minimum release-age policy [V: ARTF004.C1.P3
continuation handoff]; **the policy is not bypassed** (OQ-8). Until it permits the
installs, the frontend tasks that need them (B4, E1) are the ones blocked; everything
compiler-side proceeds, and the Rust site renderer remains the verification path for
bundle output.

## 9. Bundle splitting

Vite's route-level code splitting with TanStack Router lazy routes:

- `routes/type-system.tsx` (and the package-scoped variant) uses `lazyRouteComponent` for
  `graph/*`.
- `elk.worker.ts` is imported with Vite's `?worker` suffix.
- CI asserts via a build-output check that the entry chunk does not contain `@xyflow` or
  `elk` (AT-PERF-1), and records chunk sizes for the Universe fixture.

## 10. Testing in the app

The package's test script is `node --test --experimental-strip-types tests/*.test.ts` [V].
Pure logic is tested there: `wrap.ts`, `hrefFor`, query grammar, schema parsing against
regenerated fixtures, role→class completeness, tree building. React component and visual
tests need a DOM; they use the repository's existing Vite toolchain if a component test
runner is approved, otherwise they are exercised by the Rust-side acceptance harness plus
browser verification in the built-in browser. Choosing a component test runner is OQ-10;
no runner is added silently.

## 11. Removed UI

| Removed | Reason |
|---|---|
| `Extends:` block | D2 |
| per-member side/kind badges | D5, density rules |
| unconditional `Undocumented.` | D11 |
| `api-signature.tsx`, `ApiBasePathContext` | superseded (§2, §3) |
| `--api-*` syntax colours | superseded by `--syntax-*` |
| `group` on bundle members and the dependent grouping logic | derived from `kind`/`dispatchSide` |
