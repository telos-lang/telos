---
id: ARTF004.C2
program: ARTF004
kind: checkpoint
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# ARTF004.C2 — Archon documentation workflow

## Objective

Make the modern `apps/telos-docs` presentation available to every valid
Archon package through an Archon-owned documentation command. Archon owns
package discovery, exact dependency resolution, toolchain selection, output
ownership, and local serving; Telos and the site crates retain ownership of
documentation extraction and rendering.

This checkpoint does not close ARTF004.C1: its static-site P2 acceptance work
remains active and is recorded in its own checkpoint.

## Plan ledger

| Plan | Status | Completion | Verification | Objective |
|---|---|---|---|---|
| [`ARTF004.C2.P1`](ARTF004.C2.P1-archon-doc-command.md) | IN_PROGRESS | PARTIAL | FOCUSED_TESTED | Archon `doc build`, `doc serve`, and `doc clean` for a resolved package world. |

## Established invariants

- Archon is the only package resolver. The renderer receives compiler-produced
  `ApiDocBundle` data and never reads `Archon.toml` or resolves packages.
- Generated documentation is package-local state: `.telos/doc/` by default,
  or `<target-dir>/doc/` when `--target-dir` is supplied.
- Serving is local-only unless the user explicitly selects another host.
- A generated documentation site remains static and deployable without an
  Archon process.

## Active plan and next action

`ARTF004.C2.P1` is active. The first slice adds the narrow command grammar,
resolved root-package extraction, package-local output, a selected-toolchain
renderer path, a loopback static server, and browser opening. Focused
`cargo check -p archon` and an end-to-end build using the checked-in renderer
completed. `archon doc --dependencies` now emits one bundle per resolved
package and passes a validated collection to the renderer. The static site
generates package/version routes, a package selector, scoped navigation, and
scoped search for every resolved package. Cross-package symbol references are
not yet encoded by `ApiDocBundle`; watching/reload and installed-renderer
packaging remain active work.
