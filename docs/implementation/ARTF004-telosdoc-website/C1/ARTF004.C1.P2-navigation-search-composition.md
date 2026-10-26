---
id: ARTF004.C1.P2
program: ARTF004
checkpoint: ARTF004.C1
kind: plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
---

# ARTF004.C1.P2 — Navigation, search, composition, regeneration

## Objective

Turn the P1 site from a correct set of pages into a usable documentation
site: persistent navigation, client-side search, documentation for a
package's dependencies with working cross-package links, syntax-highlighted
examples, and regeneration that is incremental and safe.

**Do not start until P1's exit gate has passed.** This plan is written
against the P1 contract and may be amended by what P1 learns; amendments are
recorded in CHECKPOINT.md before P2 begins.

## Entry conditions

- P1 `COMPLETE / FOCUSED_TESTED`.
- The P1 walkthrough's measured scale numbers and link-resolution coverage
  are read, and the tasks below are re-ordered if they contradict the
  assumptions here.

## Exit gate

1. The acceptance matrix (T8) is green, including the hostile-script corpus against the new JavaScript surface.
2. Site generation for a package with two direct dependencies produces dependency subtrees, with cross-package links resolved or degraded per contract rules, from artifacts only.
3. Regeneration after a one-record change rewrites only the affected pages (observed through the manifest diff), and a second regeneration with no change writes zero files.
4. The standard gate commands of PROGRAM.md pass; legacy goldens still match.
5. Manual browser verification of search, navigation, and responsive layout is recorded with its limits.

## Task order

```text
T1 navigation ─→ T2 search index ─→ T3 search UI ─┐
T4 composition (dependency subtrees, cross-package links) ─┼→ T7 regeneration ─→ T8 acceptance
T5 highlighting ───────────────────────────────────┤
T6 accessibility, responsive, theme ───────────────┘
```

T4 is the largest and the only task that touches `telos-cli` input plumbing;
T1/T2/T5/T6 stay inside `telos-doc-site`.

---

## T1 — Persistent navigation

**Implements.** Contract amendment §9 (navigation) — add the section to
`site-generation.md` in the same commit.

**Steps.**

1. Sidebar: module tree (nested by module path) with declarations under their module, current page highlighted, rendered statically into every page (no JavaScript required). Collapsible via `<details>` with the current branch open.
2. Page-size control: the sidebar is identical across pages, so every page repeats it. Measure the cost on the P1 scale corpus. If sidebar bytes exceed 25% of total site size, move the tree to `assets/nav.json` plus a small loader and keep a static module-level list as the no-script fallback. Record the measurement and the decision.
3. Breadcrumbs (`package › module › declaration`), an "on this page" member list for declaration pages, previous/next declaration within a module in canonical order, and a "skip to content" link.
4. Kind badges and the coverage meter on the index page, derived from `DocumentationCoverageV1`.
5. Tests: sidebar entries equal the set of generated module and declaration pages; every nav `href` resolves (reuse P1 relative-link checker); nav content is independent of record order (SITE-I3/I4).

---

## T2 — Search index

**Steps.**

1. Build `assets/search-index.json` at generation time: one entry per page and per member with `{ title, kind, path, anchor, summary }`. Plain text only: the summary is rendered from Markdown to text, never HTML.
2. Deterministic order and field order; no scores baked in. Bounded: new `SiteLimits::max_search_entries` (50,000) and `max_search_summary_bytes` (240, truncated on a char boundary with an ellipsis); exceeding the entry bound is a typed error.
3. Index schema is versioned (`"schema": 1`) and documented in the contract.
4. Tests: entry set equals pages + anchored members; summary contains no `<` produced by markup; truncation is char-boundary-safe on multi-byte fixtures.

---

## T3 — Search UI

**Constraint.** CSP changes to `script-src 'self'` and `connect-src 'self'`; no inline script, no remote script. Pages remain fully usable without JavaScript (navigation and in-page anchors).

**Steps.**

1. `assets/search.js`, hand-written, no dependencies, ≤ 6 KiB unminified, embedded with `include_str!`. It loads `search-index.json` lazily on first focus of the search box, ranks exact > prefix > word-prefix > substring on `title`, then `summary`, and renders results with `textContent`/DOM construction only — never `innerHTML`. Keyboard: `/` focuses, arrows move, Enter opens, Escape closes.
2. `file://` caveat: `fetch` of a sibling JSON is blocked in some browsers for `file://` origins. Decision: generate `assets/search-index.js` (assigns `window.TELOSDOC_INDEX = …` as JSON-in-JS) instead of fetching, so search works from `file://` and any static host. Verify in the built-in browser and record the result. The JSON file stays for tooling.
3. A source-scan test asserts `search.js` contains no `innerHTML`, `outerHTML`, `document.write`, `eval`, `new Function`, or `insertAdjacentHTML`.
4. A JavaScript unit test of the ranking function through Node if present on the host (skipped with a recorded note when absent), against a fixed index: exact title beats prefix; stable tie-break by path.
5. Hostile test: a record whose title and summary are `"><img src=x onerror=alert(1)>` renders as literal text in the result list (verified in the browser pane by DOM inspection, not only by source scan).

---

## T4 — Composition: dependencies and cross-package links

**Prerequisite reading.** [artifact-loading-and-composition.md](../../../implementation-spec/telosdoc/artifact-loading-and-composition.md) and `phalcom_core::modules::load_artifact_presentation`.

**Steps.**

1. CLI: `telos doc … --with-artifact NAME@VERSION=FILE` (repeatable), reusing the exact syntax and digest checks of the existing dependency arguments in `InputArgs`. Dependency presentation is read source-free with `ArtifactPresentationPolicy::Documentation`. A dependency without a `PRESENTATION` section is listed on the index as "no documentation retained", not an error.
2. Site layout: the primary package keeps the P1 layout; each dependency is a self-contained subtree `deps/<name>-<version>/…` (escaped per contract §6) with its own index, so a dependency site is exactly a P1 site rooted lower. The generator is therefore called once per package with a `root_prefix`.
3. Cross-package resolution: extend the P1 resolver with a package-qualified candidate index. A reference resolves into a dependency only when the authored path is explicitly qualified by that dependency's module namespace, exactly one dependency matches, and the target exists in that dependency's records. Never search dependencies for an unqualified name.
4. Identity: portable owners from different projects can carry equal module paths. Place records by `(package, owner)`, never by owner alone. Test with two dependencies exporting the same module path.
5. Universe documentation is optional (`--with-universe-docs`), default off, mounted at `deps/universe-<version>/`. Rationale: it is large; the default site stays small.
6. Back-pressure: dependency subtrees count toward the same `SiteLimits.max_total_bytes`.
7. Tests: two-dependency fixture; a link into a dependency resolves to the right subtree; same-named modules across dependencies stay separate; a dependency with no presentation section; a mismatched digest is refused by existing import checks and nothing is written.

---

## T5 — Example highlighting

**Steps.**

1. Server-side, token-class spans only (`<span class="tok-kw">…`), using the language's own lexer from `phalcom-ast` so keyword sets cannot drift from the language. If the lexer cannot tokenise a snippet (examples may be fragments), fall back to un-highlighted escaped text; never fail the page.
2. Highlight only fences whose info word is `telos`, `phalcom`, or `ph`, or examples whose `language` is empty (the CLI's default is `phalcom`; reconcile and document the canonical name in the contract).
3. Class set and CSS for light/dark live in `assets/site.css`; no inline styles.
4. Tests: token classes for keywords, strings, numbers, comments; escaping inside spans (`<`/`&` in strings); lexer failure falls back; output with spans stripped equals the escaped source (lossless).

---

## T6 — Accessibility, responsive layout, theme

**Steps.**

1. Landmarks (`header`, `nav`, `main`, `footer`), one `h1` per page, heading order without skips, `aria-current="page"` in nav, visible focus, sufficient contrast in both schemes (compute and record the ratios of the palette; WCAG AA 4.5:1 for text).
2. Sidebar collapses to a top disclosure below 800px; no horizontal page scroll at 375px (code blocks scroll inside their box).
3. `prefers-reduced-motion` respected; print stylesheet hides nav and search.
4. Automated checks in tests: one `h1`, no empty links, every `img`-less page has `lang`, no duplicate ids. Manual: keyboard-only pass over a generated site, recorded.

---

## T7 — Incremental, stale-safe regeneration

Extends contract §12.

**Steps.**

1. Manifest schema 2: for each generated file, a content digest (BLAKE3; `blake3` is already in the lockfile). Schema 1 manifests are accepted and upgraded.
2. Writer: compute the file set; write only files that are new or whose digest differs; remove files that the previous manifest lists and the new set omits (and now-empty directories the generator created); never touch unlisted files. Manifest rewritten last and atomically.
3. `--explain` style summary on stderr: `site: 3 written, 41 unchanged, 1 removed`.
4. Link-integrity check `telos doc --check-site DIR`: walks the generated site, verifies every relative `href`/`src` resolves and every `#anchor` exists, using the manifest as the file list and no network. Exit status 1 with a list on failure. Shares code with the P1 test checker rather than duplicating it.
5. `--base-url` is intentionally not offered: all links are relative (contract §10), so a base URL would only add a way to be wrong. Record the decision.
6. Tests: change one record → only that page, its neighbours' prev/next, the sidebar-bearing pages (if nav is static per page), the search index, and the manifest change, and the test asserts that set exactly; no-op regeneration writes zero files; a file placed in the directory by the user survives; tampered manifest (path escaping the directory) is rejected before any write.
7. If static per-page sidebars make every page change on every record add/remove, record that cost and apply the T1.2 JSON-nav decision.

---

## T8 — Acceptance and closure

1. Acceptance matrix mapping every P2 behaviour to an invariant, in `telos-doc-site/tests/acceptance_p2.rs`.
2. Hostile surface re-run: P1 Markdown corpus plus the JavaScript surface (T3.3, T3.5).
3. Determinism soak with dependencies: shuffled records and shuffled `--with-artifact` order produce one file map.
4. Scale: re-run the P1 probe with navigation and search enabled; record regeneration time (full and incremental).
5. Browser verification on a real package with two dependencies: search, cross-package link, theme, 375px layout. Record limits.
6. `ARTF004.C1.P2-walkthrough.md`, then update PROGRAM.md, STATUS.md, CHECKPOINT.md, INDEX.md. Close `ARTF004.C1` only if both plans meet their gates.

---

## Risks

| Risk | Mitigation |
|---|---|
| Per-page static sidebar bloats the site and forces whole-site rewrites | T1.2 measured fallback to `nav.json` |
| `file://` blocks `fetch` | T3.2 JSON-in-JS index |
| JavaScript is the first executable surface and widens SITE-I2 | no `innerHTML`, source scan, DOM-level hostile test, strict CSP |
| Same module path in two dependencies | placement keyed by `(package, owner)` (T4.4) |
| Cross-package resolution over-claims | explicit-qualification rule, never unqualified search (T4.3) |
| Lexer is not built for fragments | highlight falls back to plain text (T5.1) |
