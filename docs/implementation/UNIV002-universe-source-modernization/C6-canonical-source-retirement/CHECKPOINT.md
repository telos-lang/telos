---
id: UNIV002.C6
category: UNIV002
program: UNIV002
checkpoint: UNIV002.C6
kind: checkpoint-record
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# UNIV002.C6 — canonical source retirement

## Objective and boundary

Retire the obsolete Telos package at `phalcom-core/core/universe/` and close
the builtin identity, source catalog, native/prelude, artifact, downstream
package, CI, tooling, and current-documentation requirements for
`packages/universe/`. Keep `phalcom-core/src/universe/` and the source-free
`artifacts/universe.telosc` architecture.

This checkpoint does not redesign Universe identity, runtime ownership,
ordinary package manifest rules, or the artifact format beyond diagnostics
needed to inspect and compare the two existing representations.

## Plans ledger

| Plan | Scope | Status | Completion | Verification | Outcome |
|---|---|---|---|---|---|
| `UNIV002.C6.P1` | Retire the old tree and close the canonical-source acceptance matrix. | IN_PROGRESS | PARTIAL | FOCUSED_TESTED | Core implementation is in the worktree; runtime, artifact, diagnostic, and broad gates remain. |

## Established invariants

- `packages/universe/src/` is the only authored builtin Universe source.
- `ProjectIdentity::Universe` and exact builtin stable identity remain canonical.
- Ordinary package manifests continue to reject the reserved `universe` namespace.
- `packages/universe/Archon.toml` is validated against the shared builtin descriptor.
- `artifacts/universe.telosc` remains the ordinary source-free compiler/runtime input.
- The Rust runtime substrate in `phalcom-core/src/universe/` is retained.

## Takeover map

- Shared descriptor: `phalcom-common/src/identity.rs`.
- Source catalog and manifest validation: `phalcom-modules/build.rs`.
- Source provider: `phalcom-modules/src/builtin.rs`.
- Stable builtin identity conversions: `phalcom-compiler-artifact`, `phalcom-semantic`, `phalcom-modules`, and `phalcom-core` identity consumers.
- Artifact loading and regeneration: `phalcom-core/src/modules/universe_artifact_store.rs`.
- Downstream runtime acceptance: `phalcom-core/tests/core/modules/package_acceptance.rs`.
- Legacy path guard: `tools/check-universe-source-authority.sh`.

## Verification ledger

| Gate | Evidence | State |
|---|---|---|
| G1–G4 | Legacy directory removed; generated provider stays rooted in `packages/universe/src`; catalog and source guard checks passed. | PASS |
| G5–G9 | Shared descriptor wired through stable identity and package metadata; focused module tests and native surface consistency check passed. | PASS |
| G10 | Full canonical artifact generation from source completed. | PASS |
| G11 | Byte-for-byte committed artifact freshness test. | PENDING |
| G12–G15 | Fresh source-denied process, source/artifact runtime parity, UUID, and Snowflake acceptance. | PENDING |
| G16–G18 | Canonical LSP source URI/provider, current documentation audit, and mainline workflow trigger. | PENDING |
| G19 | Structured artifact inspection and source comparison diagnostics. | PENDING |
| G20 | Workspace build, test, and clippy certification. | PENDING |

## Deferred issues

None recorded yet. Any broad-suite failures will be classified against the
focused migration surface before being assigned to this checkpoint.

## Consultations and amendments

None. This plan preserves the supplied architecture and acceptance matrix.

## Active plan and next action

- Active plan: `UNIV002.C6.P1`.
- Latest completed plan: none.
- Next action: finish focused runtime and artifact gates, implement G19, then
  run the requested broad certification and update the plan records.
