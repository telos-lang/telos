---
id: ARTF004.C1
program: ARTF004
kind: checkpoint
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# ARTF004.C1 — Telosdoc static site checkpoint

## Objective

Deliver `telos doc --format site`: a deterministic, inert, offline static
documentation site generated from `PRESENTATION` data, first as a correct
core (P1), then as a usable documentation site with navigation, search,
dependency documentation, and incremental regeneration (P2), and upgraded
to a full compiler-backed semantic API documentation system (P3).

## Plan ledger

| Plan | Status | Completion | Verification | Objective |
|---|---|---|---|---|
| [`ARTF004.C1.P1`](ARTF004.C1.P1-site-generator-core.md) | COMPLETE | IMPLEMENTED | FOCUSED_TESTED | `telos-doc-site` crate, placement and routing, inert Markdown, pages, link resolution, CLI format, safe writer, acceptance. |
| [`ARTF004.C1.P2`](ARTF004.C1.P2-navigation-search-composition.md) | SUPERSEDED | PARTIAL | FOCUSED_TESTED | Navigation, search, dependency subtrees and cross-package links. T1–T2 completed; remaining unstarted tasks superseded by P3. |
| [`ARTF004.C1.P3`](ARTF004.C1.P3-telosdoc-2.0-in-place-upgrade.md) | IN_PROGRESS | PARTIAL | FOCUSED_TESTED | In-place upgrade to compiler-backed semantic API documentation. Slices 1–5 partially landed; Slice 6 not started. See "P3 status" below. |

## P3 status (2026-10-26)

P3 is not complete. The Telosdoc 2.0 proposal has six slices. Each is listed
below with what is verified and what is missing. Gate commands and results are
recorded in [ARTF004.C1.P3-walkthrough.md](ARTF004.C1.P3-walkthrough.md).
The later implementation audit and its ongoing work ledger are recorded in
[ARTF004.C1.P3-telosdoc-2.0-audit-handoff.md](ARTF004.C1.P3-telosdoc-2.0-audit-handoff.md)
and [ARTF004.C1.P3-audit-execution-log.md](ARTF004.C1.P3-audit-execution-log.md).

| Slice | State | Verified | Missing |
|---|---|---|---|
| 1. Universe authority and manifest repair | PARTIAL | `manifest_authority_for` in `phalcom-modules` is the single authority policy for Archon and the project loader. Copies of the Universe manifest elsewhere stay `Ordinary` and are rejected. The compiler root manifest receives `CompilerBuiltin`. 7/7 tests. | `archon check packages/universe` still fails in semantic lowering (blocker 1). |
| 2. Complete semantic API surface | PARTIAL | Eligible declarations are enumerated from the semantic snapshot, independent of doc comments. Real kinds and typed signatures are exported. | No `ApiTypeExpr` tree, no generic bounds or `where` clauses, no visibility policy for `--private`. |
| 3. Relationships and artifact schema | PARTIAL | `Inherits` and `ConformsTo` edges are exported. Inverse `subclasses` and `implementedBy` are derived in the bundle, tested. | No `Overrides`, witness or member-origin edges, no endpoint validation, no `PRESENTATION` v2 (payload is still v1 with extended fields), no source-free parity test for relationships. |
| 4. Bundle v2 and semantic renderer | PARTIAL | Signature tokens render with type links. Zod schema carries the new fields with defaults, so existing bundles still parse. | Bundle is still schema 1. No Shiki Telos highlighting. Not visually checked in a browser. |
| 5. Universe and multi-package site | PARTIAL | `archon doc` includes the toolchain Universe by default. `--no-universe` opts out. | The committed `artifacts/universe.telosc` has no `PRESENTATION` section, so Universe is skipped with a warning (blocker 2). Cross-package link resolution is not verified against real Universe output. |
| 6. Completeness, performance, regression | NOT STARTED | — | Search, coverage from the semantic inventory, diagnostics (`doc.api.*`), determinism proof, incremental invalidation, perf baselines. |

### Blocker 1: semantic lowering of variadic type forms in aliases

`archon check` on `packages/universe` now gets past manifest validation and
fails with:

```text
archon: universe: portable executable validation error: semantic update failed: failed to publish canonical static program for DeclarationId { ... name: "CompletePack" }: Validation(ReferentialIntegrity("unresolved type form expression"))
```

This is not Universe-specific. A minimal ordinary package reproduces it:

```text
data Pack2<***Es>(***Es)
type CompletePackProbe<T: Type> = Pack2<***: T>
```

The same alias over an imported `Pack` (`from universe.collections.pack import Pack`)
checks cleanly, so the trigger is a variadic data type declared in the same
module as the alias. `phalcom-semantic/src/artifact/operational.rs` (the
`Expr::TypeForm` arm of the lowering) finds no recorded expression analysis for the
alias body range. The root cause is not yet identified; it is a compiler fix.

### Blocker 2: Universe artifact carries no documentation

`load_artifact_presentation` returns `None` for `artifacts/universe.telosc`.
The canonical Universe build path (`build_full_universe_telosc`) does not project
a `PRESENTATION` section. `archon doc` therefore omits Universe and prints a
warning. Before this change the same omission was silent. Fixing it requires
projecting API documentation into the canonical Universe artifact and
regenerating the committed artifact (`telos universe ensure`).

## P2 progress

- **T1 navigation: done, focused-tested** (2026-10-26). `assets/nav.js` data plus `assets/site.js` loader, bounded no-script fallback, on-this-page, pager, kind badges, coverage meter; contract §9.1 and `SITE-I11`. Outcome, measurements, and deviations are in the P2 plan under "T1 outcome".
- **T2 search index: done, focused-tested** (2026-10-26). One file `assets/search-index.js` (`window.TELOSDOC_INDEX`, schema 1) instead of `search-index.json` (same file:// rationale as `nav.js`); contract §9.2; `max_search_entries`, `max_search_summary_bytes`. Index adds about 0.8 MB at 5,500 records (5.47 MB total at fallback cap 10). Not referenced by pages yet (T3).
- **Web app + bundle** (2026-10-26): `apps/telos-docs` (React/TanStack Start/Tailwind) renders `ApiDocBundle` schema 1; `telos-doc-site::generate_bundle` projects it from PRESENTATION; `telos doc --format bundle|web`. Verified on `packages/parse` (16 symbols, schema-valid, built and viewed). Schema 1 limits: kind `declaration`, name-only signatures, implementations omitted. Pagefind, artifact-equivalence gate, incremental builds not done.
- T3–T8 not started.

## Run boundary

The authoring run that created this checkpoint was instructed to write the
program and both plans and to **stop at the end of P1**. P1 is done; P2 is
planned in detail and unstarted.

## Owner decisions (2026-10-26)

- **Scope: confirmed.** "Telosdoc website" is the generated static documentation site per package (`telos doc --format site`). Not a hosted service, not a marketing site.
- **`pulldown-cmark`: approved** as a workspace dependency (requirement `0.13.4`, locked at 0.13.5, no default features).
- **P2 plan amended** with the five P1 findings below; see "Amendments from P1" in the P2 plan. No P2 code existed when the amendment was recorded.

## Open items for the owner

1. **Cross-reference quality.** `PRESENTATION` V1 stores authored references, not resolved targets. The site resolves by exact match within the section and degrades otherwise. Exact resolution would need resolved targets in the artifact (the unimplemented `PortableDocumentationLinkV1` in presentation-artifact.md §9): a Telosdoc schema decision, not made here.
2. **Base worktree.** Work is on branch `feat/artf004-telosdoc-site`, created from local `main` at `d28420746` (one commit ahead of `origin/main`). Merge or PR target not decided; branch not pushed.

## P1 findings that amend P2

- **Real-corpus links.** The one real package that compiles today with docs (`parse`, 16 declarations, 101/123 symbols documented) contains no `` [`…`] `` links, so presentation-level resolution is exercised only by synthetic and counter fixtures. P2 T4 cross-package resolution has no real corpus to validate against yet.
- **Page weight.** A synthetic 5,500-record section produced 528 files and 3.5 MB (about 6.6 KB per page before navigation). Applied to P2: `nav.json` plus loader is the primary design with a bounded static fallback (Amendments 1).
- **Generation speed.** 5,500 records generate in about 52 ms (release) / 157 ms (debug) on a loaded shared machine; generation is not the bottleneck, so P2 incremental regeneration is about avoiding writes and churn, not CPU.
- **`file://` in the built-in browser.** The pane renders `file://` pages as static snapshots without their stylesheet or navigation. P2 T3's `file://` search verification needs an HTTP server or a real browser; the JSON-in-JS index decision stands for real `file://` use but cannot be checked in the pane.
- **Compiler state.** `telogue` (prolog) and `measure` fail to compile at `d28420746` (call-shape and impl-member errors); `toml` needs `parse`. P2's two-dependency fixture must be built from `parse` plus a small purpose-written package, not from these.

## Baseline (recorded 2026-10-26)

```text
cargo test -p telos-doc -p telos-cli   (worktree, main d28420746)
  telos-cli tests/driver.rs   5 passed, 0 failed (148 s, loaded shared box)
  telos-cli tests/universe_edits.rs   1 ignored
  telos-doc tests/parse.rs    6 passed, 0 failed
```

No pre-existing failure in the two crates this program touches.

## Verification statement

The current P3 continuation state and next-agent handoff are recorded in
[ARTF004.C1.P3-continuation-handoff.md](ARTF004.C1.P3-continuation-handoff.md).

P1 is implemented and focused-tested; see
[ARTF004.C1.P1-walkthrough.md](ARTF004.C1.P1-walkthrough.md) for commands,
results, and limits. P2 is planned and unstarted. Nothing here is
release-certified; the full workspace test suite was not run.
