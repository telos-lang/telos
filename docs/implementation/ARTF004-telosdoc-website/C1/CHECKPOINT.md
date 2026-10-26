---
id: ARTF004.C1
program: ARTF004
kind: checkpoint
status: IN_PROGRESS
completion: NOT_STARTED
verification: UNVERIFIED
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
| [`ARTF004.C1.P1`](ARTF004.C1.P1-site-generator-core.md) | IN_PROGRESS | NOT_STARTED | UNVERIFIED | `telos-doc-site` crate, placement and routing, inert Markdown, pages, link resolution, CLI format, safe writer, acceptance. |
| [`ARTF004.C1.P2`](ARTF004.C1.P2-navigation-search-composition.md) | PROPOSED | NOT_STARTED | UNVERIFIED | Navigation, search, dependency subtrees and cross-package links, highlighting, accessibility, incremental regeneration. Starts only after P1's exit gate. |

## Run boundary

The authoring run that created this checkpoint was instructed to write the
program and both plans and to **stop at the end of P1**. P2 is planned in
detail and unstarted.

## Open items for the owner

1. **Scope interpretation.** "Telosdoc website" was read as the generated static documentation site for a package. If a hosted service or a project marketing site was meant, P1's core (model, routing, inert rendering, safe writer) still applies; P2 would change.
2. **Cross-reference quality.** `PRESENTATION` V1 stores authored references, not resolved targets. The site resolves by exact match within the section and degrades otherwise. Exact resolution would need resolved targets in the artifact (the unimplemented `PortableDocumentationLinkV1` in presentation-artifact.md §9): a Telosdoc schema decision, not made here.
3. **Dependency choice.** P1 adds `pulldown-cmark` 0.13.4 (present in the local registry cache) for Markdown events. Confirm acceptable as a workspace dependency.
4. **Base worktree.** Work is on branch `feat/artf004-telosdoc-site`, created from local `main` at `d28420746` (one commit ahead of `origin/main`).

## Baseline (recorded 2026-10-26)

```text
cargo test -p telos-doc -p telos-cli   (worktree, main d28420746)
  telos-cli tests/driver.rs   5 passed, 0 failed (148 s, loaded shared box)
  telos-cli tests/universe_edits.rs   1 ignored
  telos-doc tests/parse.rs    6 passed, 0 failed
```

No pre-existing failure in the two crates this program touches.

## Verification statement

Planning artifacts only so far; no code in this checkpoint has been written
or run beyond the baseline above.
