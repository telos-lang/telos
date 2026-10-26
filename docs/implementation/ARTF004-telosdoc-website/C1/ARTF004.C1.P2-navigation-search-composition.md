---
id: ARTF004.C1.P2
program: ARTF004
checkpoint: ARTF004.C1
kind: plan
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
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

## Amendments from P1 (recorded 2026-10-26, before any P2 code)

Scope confirmed by the owner: a generated static documentation site per
package via `telos doc --format site`. `pulldown-cmark` as a workspace
dependency approved. These amendments override the task text below where they
conflict.

1. **JSON navigation is the primary design, not a fallback.** P1 measured 5,500 records at 528 files and 3.5 MB (about 6.6 KB per page before navigation). A static sidebar per page would trip T1.2's 25% threshold and make every record add or remove rewrite every page. T1 therefore renders `assets/nav.json` plus a small loader, and a static module-level list per page as the no-script fallback. T1.2's measurement is still recorded, but as confirmation of the decision rather than its trigger. T7.7 is resolved the same way.
2. **Regeneration is about writes, not CPU.** Generation took about 52 ms (release) for 5,500 records. T7's acceptance and T8.4's scale record measure files written and bytes written; wall-clock numbers are not a gate and are never timed on a loaded box.
3. **Cross-package links have no real corpus.** No compiling package carries semantic links. T4 resolution is validated only on purpose-written fixtures. The two-dependency fixture is `packages/parse` plus a small purpose-written package carrying `` [`dep::Name`] `` references. `telogue`, `measure`, and `toml` do not compile at the base and are excluded. State this limit in the walkthrough.
4. **`file://` search cannot be verified in the pane.** The built-in browser renders `file://` as a static snapshot. T3.2 and T8.5 verify search, navigation, and layout over HTTP (`.claude/launch.json` entry `telosdoc-smoke`), and the walkthrough states that real `file://` behaviour is unverified.
5. **Never rebuild paths.** Navigation entries, search entries, breadcrumbs, and prev/next all take their `href` from `links::href` and the `Router`. Page anchors are `.`-joined escaped parts with zero-padded indexes; no module constructs a path or anchor itself. A test asserts that every nav and search `href` equals a Router-produced `href`.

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

**Status: DONE (focused-tested), 2026-10-26.** Outcome and deviations at the end of this section.

**Implements.** Contract amendment §9 (navigation) — add the section to
`site-generation.md` in the same commit.

**Steps.**

1. Sidebar: module tree (nested by module path) with declarations under their module, current page highlighted. Source of truth is `assets/nav.js` (JSON assigned to `window.TELOSDOC_NAV`, versioned, pure ASCII, hrefs from the Router), rendered by `assets/site.js` with DOM construction only. JSON-in-script rather than a fetched `nav.json` so the tree works from `file://`; a second `.json` copy would double the data for no reader. Each page carries a static fallback: the module-level list with the current branch open, usable without JavaScript. Collapsible via `<details>`.
2. Page-size control (amended, see Amendments 1): measure what a static full-tree sidebar per page would cost on the P1 scale corpus (5,500 records, 528 files, 3.5 MB) and record it as the evidence for the `nav.json` decision. Per-page fallback size is bounded by `SiteLimits::max_fallback_modules`, not by declaration count, and a test pins the bound.
3. Breadcrumbs (`package › module › declaration`), an "on this page" member list for declaration pages, previous/next declaration within a module in canonical order, and a "skip to content" link.
4. Kind badges and the coverage meter on the index page, derived from `DocumentationCoverageV1`.
5. Tests: sidebar entries equal the set of generated module and declaration pages; every nav `href` resolves (reuse P1 relative-link checker); nav content is independent of record order (SITE-I3/I4).

### T7 outcome

`telos-cli/src/site_writer.rs`: manifest schema 2 (BLAKE3), incremental writer with `WriteReport`, removal of omitted files, path validation before writes, `check()`; `telos doc check-site DIR` (deviation: a `doc` source, because `doc` requires a subcommand). Contract §14. Tests: unchanged rewrite writes nothing, changed/removed counts, user file survives, tampered manifest rejected, digest tamper detected. Not done: exact changed-page-set test through a one-record change, `check-site` CLI integration test, schema 1 upgrade test, `--check-site` spelled as flag.

### T6 outcome

Sidebar is a `<details open>` disclosure collapsed by `site.js` below 50rem, summary hidden above it; focus ring on inputs; reduced-motion; light-mode comment color darkened from 4.27:1 to pass AA. Test `t6_*` (lang, landmarks, unique ids, empty links, disclosure). Contrast ratios computed, recorded in the contract. Not verified: 375px layout and no-horizontal-scroll in a browser, keyboard-only pass, screen readers.

### T5 outcome

`telos-doc-site/src/highlight.rs` (lexer-driven, comments via comment capture), wired into examples and markdown fences, CSS classes, contract §12. Unit tests: classes, lossless strip, lexer failure fallback. Not verified: visual contrast, fragments the lexer accepts but mis-tokenises, an acceptance test through a full page.

### T4 outcome (partial)

`telos-doc-site::{compose.rs, generate_composed}`, `telos doc --with-artifact`, contract §11. Test `t4_dependencies_are_subtrees_and_qualified_links_cross_into_them` (two same-module-path dependencies, one without presentation, qualified link, unqualified left inert). Not done: `--with-universe-docs`, CLI-level tests (digest mismatch writes nothing), search/nav across dependencies (each subtree has its own), stale `site_writer` test expecting 6 files.

### T3 outcome

`assets/search.js` (4.7 KiB) + header wiring in `page.rs` (index then reader scripts), CSS, contract §9.3, SITE-I11 extended. Search box is script-built, so no-script pages are unchanged. Test `t3_search_script_has_no_markup_sinks_and_ships_verbatim`; fixed-script allowlist extended. Not verified: browser behavior (keyboard, hostile DOM), `node --test` of ranking, scale_probe rerun.

### T2 outcome

Implemented in `telos-doc-site` (`src/search.rs`, `src/json.rs`, `markdown::plain_text`), contract §9.2. Deviation: one file `assets/search-index.js` (`window.TELOSDOC_INDEX=…`), not `search-index.json`, so it loads from `file://` like `nav.js`. Tests: `t2_*` (3 acceptance), `plain_text_*` (3 unit), limit trip for `max_search_entries`. `render` now shares `parser_options()` and the semantic broken-link callback with `plain_text`; markdown tests and legacy goldens (telos-cli) green. Scale probe, 5,500 records: 531 files, 5,474,167 bytes at cap 10.

### T1 outcome

Implemented in `telos-doc-site` (`src/nav.rs`, `src/page.rs`, `assets/site.js`, `assets/site.css`), contract §9.1 and `SITE-I11` added.

Deviations from the plan text above:

- **`assets/nav.js`, no `nav.json`.** One JSON-in-script file instead of a `.json` plus a `.js` copy. Tooling can strip the fixed `window.TELOSDOC_NAV=` prefix and `;` suffix.
- **Fallback cap default is 10 modules**, not a size-ratio trigger. Measured on the synthetic 5,500-record / 25-module site (530 files): 4.44 MB with the cap at 0, 4.56 MB at 5, 4.68 MB at 10, 4.99 MB at 25; `nav.js` 23 KB. A full static tree per page is estimated at +14 MB (525 entries × ~53 bytes × 528 pages; an estimate, not a measurement). The 25 % threshold rule is retired.
- **Page weight is up 0.9 MB over the P1 figure** (3.5 MB) even with the cap at 0, mostly the per-declaration "On this page" lists (about 10 members per page here). That is real content, not navigation overhead; it is recorded so T8's scale re-run compares like with like.
- **First executable surface.** CSP gained `script-src 'self'`; no `connect-src` because nothing is fetched. Tests assert only the two fixed `<script src defer>` elements exist, with no body, and source-scan the loader for markup sinks.
- The sidebar is not yet a top disclosure on narrow screens (T6): at 375 px it stacks above the content and pushes it down about 470 px. No horizontal scroll.

Evidence: `cargo test -p telos-doc-site` 38 lib + 27 acceptance + 7 hostile, all green; `cargo test -p telos-cli` green (the writer test now counts 5 files); clippy, rustdoc `-D warnings`, and `cargo fmt -p telos-doc-site --check` clean for the crate. Browser pane, over HTTP, on the `parse` package: tree built from `nav.js` (12 modules), branch containing the current page open, current link marked, no console errors, no horizontal scroll at 375 px.

Not verified: `file://` loading, keyboard-only navigation, screen readers, a real phone, `--no-script` rendering in a browser (the fallback markup is asserted in tests only), and nesting of modules whose parent has no page (covered by the loader logic but not exercised by a real corpus: `parse` has two-level names `core.cursor` and `source.list_source`, which do exercise it).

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
2. `file://` caveat: `fetch` of a sibling JSON is blocked in some browsers for `file://` origins. Decision: generate `assets/search-index.js` (assigns `window.TELOSDOC_INDEX = …` as JSON-in-JS) instead of fetching, so search works from `file://` and any static host. Verify over HTTP in the built-in browser and record the result; `file://` itself cannot be verified in the pane (Amendments 4). The JSON file stays for tooling.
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
7. Fixture (Amendments 3): `parse` plus a small purpose-written dependency with qualified references; no real corpus exercises cross-package links.
8. Tests: two-dependency fixture; a link into a dependency resolves to the right subtree; same-named modules across dependencies stay separate; a dependency with no presentation section; a mismatched digest is refused by existing import checks and nothing is written.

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
7. Resolved by Amendments 1: with `nav.js`, a record add or remove changes the affected page, `nav.js`, the search index, the module-level fallback lists of that module's pages, and the manifest. The test asserts that set exactly.

---

## T8 — Acceptance and closure

1. Acceptance matrix mapping every P2 behaviour to an invariant, in `telos-doc-site/tests/acceptance_p2.rs`.
2. Hostile surface re-run: P1 Markdown corpus plus the JavaScript surface (T3.3, T3.5).
3. Determinism soak with dependencies: shuffled records and shuffled `--with-artifact` order produce one file map.
4. Scale: re-run the P1 probe with navigation and search enabled; record file count, total bytes, and files written on full and incremental regeneration (counts, not wall-clock; Amendments 2).
5. Browser verification over HTTP on `parse` plus the purpose-written dependency: search, cross-package link, theme, 375px layout. Record limits, including that `file://` is unverified.
6. `ARTF004.C1.P2-walkthrough.md`, then update PROGRAM.md, STATUS.md, CHECKPOINT.md, INDEX.md. Close `ARTF004.C1` only if both plans meet their gates.

---

## Risks

| Risk | Mitigation |
|---|---|
| Per-page static sidebar bloats the site and forces whole-site rewrites | `nav.json` is the primary design; bounded static fallback per page (Amendments 1) |
| `file://` blocks `fetch` | T3.2 JSON-in-JS index |
| JavaScript is the first executable surface and widens SITE-I2 | no `innerHTML`, source scan, DOM-level hostile test, strict CSP |
| Same module path in two dependencies | placement keyed by `(package, owner)` (T4.4) |
| Cross-package resolution over-claims | explicit-qualification rule, never unqualified search (T4.3) |
| Lexer is not built for fragments | highlight falls back to plain text (T5.1) |
