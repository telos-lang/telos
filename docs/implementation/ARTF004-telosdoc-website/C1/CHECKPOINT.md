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
dependency documentation, and incremental regeneration (P2).

## Plan ledger

| Plan | Status | Completion | Verification | Objective |
|---|---|---|---|---|
| [`ARTF004.C1.P1`](ARTF004.C1.P1-site-generator-core.md) | COMPLETE | IMPLEMENTED | FOCUSED_TESTED | `telos-doc-site` crate, placement and routing, inert Markdown, pages, link resolution, CLI format, safe writer, acceptance. |
| [`ARTF004.C1.P2`](ARTF004.C1.P2-navigation-search-composition.md) | PROPOSED | NOT_STARTED | UNVERIFIED | Navigation, search, dependency subtrees and cross-package links, highlighting, accessibility, incremental regeneration. Starts only after P1's exit gate. |

## Run boundary

The authoring run that created this checkpoint was instructed to write the
program and both plans and to **stop at the end of P1**. P1 is done; P2 is
planned in detail and unstarted.

## Open items for the owner

1. **Scope interpretation.** "Telosdoc website" was read as the generated static documentation site for a package. If a hosted service or a project marketing site was meant, P1's core (model, routing, inert rendering, safe writer) still applies; P2 would change.
2. **Cross-reference quality.** `PRESENTATION` V1 stores authored references, not resolved targets. The site resolves by exact match within the section and degrades otherwise. Exact resolution would need resolved targets in the artifact (the unimplemented `PortableDocumentationLinkV1` in presentation-artifact.md §9): a Telosdoc schema decision, not made here.
3. **Dependency choice.** P1 adds `pulldown-cmark` (requirement `0.13.4`, locked at 0.13.5, resolved from the local registry cache; no features) for Markdown events. Confirm acceptable as a workspace dependency.
4. **Base worktree.** Work is on branch `feat/artf004-telosdoc-site`, created from local `main` at `d28420746` (one commit ahead of `origin/main`).

## P1 findings that amend P2

- **Real-corpus links.** The one real package that compiles today with docs (`parse`, 16 declarations, 101/123 symbols documented) contains no `` [`…`] `` links, so presentation-level resolution is exercised only by synthetic and counter fixtures. P2 T4 cross-package resolution has no real corpus to validate against yet.
- **Page weight.** A synthetic 5,500-record section produced 528 files and 3.5 MB (about 6.6 KB per page before navigation). P2 T1.2's static-sidebar-per-page cost check should use this as its baseline, and its 25% threshold is likely to trip for large packages: plan for the JSON navigation fallback from the start.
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

P1 is implemented and focused-tested; see
[ARTF004.C1.P1-walkthrough.md](ARTF004.C1.P1-walkthrough.md) for commands,
results, and limits. P2 is planned and unstarted. Nothing here is
release-certified; the full workspace test suite was not run.
