---
id: UNIV002
category: UNIV
kind: implementation
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# UNIV002 — Telos Universe source modernization

**Current authority update (2026-10-25):** The original staged-source premise
below is superseded. `packages/universe/src/` is the canonical builtin source,
and the legacy `phalcom-core/core/universe/` package is being retired under
`UNIV002.C6`. Earlier plans and walkthroughs remain historical evidence for
their revisions; their instructions to preserve the legacy tree no longer
apply.

This program began by modernizing the then-staged source under
`packages/universe/src/` using current Telos syntax, documentation, type
precision, and immutable data where the language and runtime contracts support
it. The original preservation boundary did not anticipate the later source
authority cutover.

The source-quality work (MOD1–MOD4) and class-to-data work (MOD5–MOD8) are
separate implementation categories with separate acceptance evidence. Native
class-to-data conversion requires an explicit host-construction, runtime, GC,
reflection, and identity path; source declarations alone cannot be reported as
runtime complete. MOD9 is the final quality audit after those increments.

## Checkpoints

| Checkpoint | Objective | Status |
|---|---|---|
| `UNIV002.C1` | Establish the shadow-source inventory and modernization contract, then verify a bounded pilot. | COMPLETE |
| `UNIV002.C2` | Modernize source by stable domain/module boundaries (MOD2–MOD4). | IN_PROGRESS |
| `UNIV002.C3` | Audit immutable-data candidates and native/runtime prerequisites (MOD5). | PROPOSED |
| `UNIV002.C4` | Implement approved data waves with canonical runtime integration (MOD6–MOD8). | PROPOSED |
| `UNIV002.C5` | Audit overall shadow-Universe quality and record remaining deferrals (MOD9). | PROPOSED |
| `UNIV002.C6` | Retire the obsolete source package and close canonical-source identity, consumer, artifact, CI, and documentation gates. | IN_PROGRESS |

## Boundaries

- Canonical source and package metadata live in `packages/universe/**`.
- `phalcom-core/core/universe/**` is retired by C6; preserve the separate
  runtime implementation in `phalcom-core/src/universe/**`.
- Do not alter builtin ownership, bootstrap, native metadata, or runtime
  representation as an incidental source-modernization change.
- Preserve public API signatures unless a separately reviewed contract change
  is approved.
- Coordinate with collection/module reorganization and avoid any active file
  ownership conflict.
