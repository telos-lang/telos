---
id: UNIV002.C6.P1
category: UNIV002
program: UNIV002
checkpoint: UNIV002.C6
plan: UNIV002.C6.P1
kind: implementation-plan
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# UNIV002.C6.P1 — canonical source retirement

## Objective

Remove the obsolete duplicate Universe package and make
`packages/universe/` the unambiguous builtin source owner. Complete the
identity, catalog, consumer, artifact, downstream-package, tooling, CI,
documentation, and verification gates defined by the supplied requirements.

## Authority and constraints

### Fixed

- Delete only `phalcom-core/core/universe/`; preserve `phalcom-core/src/universe/`.
- Keep `ProjectIdentity::Universe`; do not create a filesystem identity for the builtin.
- Keep ordinary `universe` namespace claims rejected.
- Keep source bootstrap explicit and ordinary startup artifact-backed.
- Do not copy old source over the canonical package or rewrite historical audit evidence.
- Preserve unrelated worktree files and limit changes to the migration.

### Mechanically flexible

- Shared descriptor placement and helper names may follow existing dependency direction.
- Internal diagnostic/report structure and CLI names may adapt to current artifact APIs.
- Focused test harness details may adapt while preserving source/artifact behavior checks.

### Verify first

- Check current package source, non-source assets, identity consumers, build paths,
  test fixtures, workflow triggers, and artifact freshness against the live tree.
- Do not rely on old staged-era README or handoff claims after current source ownership changed.

## Tasks and gates

| Task | Work | Gate |
|---|---|---|
| T1 | Inventory old non-source assets, verify canonical copies or obsolete status, and remove the complete old package. | G1 |
| T2 | Validate the canonical manifest against one shared builtin descriptor; preserve reserved-root rejection and exact builtin identity. | G5–G7 |
| T3 | Harden generated module discovery and verify source/catalog exactness, native owners, prelude IDs, and absence of live legacy dependencies. | G2–G4, G8–G9 |
| T4 | Rebuild and verify the canonical artifact; exercise source-denied startup and source/artifact parity. | G10–G13 |
| T5 | Run full UUID and Snowflake conformance with ordinary dependency closure and no staged-era interface suppression. | G14–G15 |
| T6 | Verify LSP source presentation, update current authority docs and CI, and add structured artifact inspection/comparison diagnostics. | G16–G19 |
| T7 | Run the broad workspace gates once focused acceptance is green; classify any failures. | G20 |

## Acceptance matrix

| Gate | Required evidence |
|---|---|
| G1 | `phalcom-core/core/universe/` is absent and all old non-source assets were accounted for. |
| G2 | Every source provider node derives from `packages/universe/src/`. |
| G3 | Filesystem/catalog coverage is exact and normalized path collisions fail the build. |
| G4 | Active production Rust, build, and CI code has no dependency on the retired path. |
| G5 | Source and artifact identities retain `ProjectIdentity::Universe` and exact builtin identity. |
| G6 | The canonical manifest is checked against the shared descriptor. |
| G7 | Ordinary `namespace = "universe"` manifests remain invalid. |
| G8–G9 | Native associations and prelude declaration identities resolve canonically. |
| G10–G11 | Source build succeeds and committed artifact bytes match a fresh build. |
| G12–G13 | A fresh source-denied process compiles/runs and source/artifact behavior and identity agree. |
| G14–G15 | Full UUID and Snowflake conformance runs on both source and artifact VMs. |
| G16–G18 | LSP source URI/provider, current-documentation authority, and PR/main CI trigger are correct. |
| G19 | Artifact inspection reports identity, digests, capabilities, counts, and ABI; comparison emits structured, actionable stale/mismatch diagnostics. |
| G20 | Workspace build, test, and clippy gates complete successfully, or failures are classified and the verification state stays below release complete. |

## Verification commands

Run focused module tests, native consistency, package runtime tests, artifact
freshness/source-denial checks, and LSP source-text coverage before workspace
certification. Run Cargo commands serially. Do not use workspace formatting to
rewrite unrelated files.

## Completion records

At completion, update `CHECKPOINT.md`, then create:

- `UNIV002.C6.P1-walkthrough.md`
- `UNIV002.C6.P1-handoff.md`

Record only checks that completed and leave G20 as incomplete if the broad gate
does not pass.
