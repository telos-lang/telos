# Status

> [T0232 — Qualify type operations and reflection across source and artifacts](../../../tasks/open/lang.type-operations-and-reflection.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


## Phase

**Planning complete enough to begin C0 implementation.**

Baseline: `feat/const-data` at `d7cde8d1c`, dirty shared worktree.

No product source was modified by creation of this planning workspace.

## Current hard blocker

The first focused verification command:

```bash
cargo test -p telos-semantic \
  static_type_intersection_lowers_and_preserves_glb_semantics \
  -- --nocapture
```

does not reach the test. Compilation fails because `LocalType::Intersection` is not covered by multiple semantic/proof consumers.

Confirmed compile failures:

1. `telos-semantic/src/artifact/export/proof.rs`
2. `telos-semantic/src/artifact/roots.rs`
3. `telos-semantic/src/checker/context.rs`
4. `telos-semantic/src/conformance_identity.rs`
5. `telos-semantic/src/types/proof.rs`

The full union-site audit also shows additional algorithms that require semantic classification before deciding whether intersection support is needed.

## Important implementation-state corrections relative to older handoffs

The repository has advanced beyond the prior implementation handoff:

- a V27 source-denied runtime-intersection test now exists at `telos-core/tests/core/modules/static_callable_artifact.rs::portable_runtime_type_intersection_executes_without_source`;
- `telos-semantic/src/static_eval/machine.rs` currently has an explicit `TypeIntersection` execution branch that writes the result into `completed_kinded_result` when `source_eval_lane == Kinded`;
- `TypeDescriptor.Intersection` projection support exists in `telos-core/src/typing/descriptor_project.rs`;
- semantic artifact validation already rejects several noncanonical intersection encodings.

Therefore the plan does not treat these capabilities as wholly missing. It treats them as implemented-but-not-yet-certified and, where applicable, architecturally incomplete.

## Near-term order

1. C0: restore exhaustive `LocalType::Intersection` support and semantic buildability.
2. Re-run the focused static intersection test and both source-denied TypeForm artifact tests.
3. Inventory all `LocalType::Union`, `TypeData::Union`, `TypeNode::Union`, and overlay union consumers and classify their intersection semantics.
4. C1: replace ad-hoc static result-lane coupling with an explicit checked operational model.
5. C2–C5: finish algebra/identity, reflection/artifact, membership, and portable certification.
6. C6: resource/performance audits and representative package verification.
7. Final Universe/native-surface regeneration and fingerprint validation.

## Verification state

| Area | Current state |
|---|---|
| semantic crate build | **BLOCKED** by missing LocalType intersection consumers |
| static intersection focused test | not reachable at current baseline |
| runtime intersection kernel tests | code/test present; fresh pass pending |
| V26 source-denied TypeForm identity | test present; fresh pass pending |
| V27 source-denied TypeForm intersection | test present; fresh pass pending |
| semantic intersection artifact validation | substantial implementation present; full matrix pending |
| descriptor intersection projection | implementation/test present; round-trip policy audit pending |
| TestOf/Narrow | substantial implementation; canonical witness remains intentionally absent in Universe source |
| full crate suites | pending after C0 |
| real-package gates | pending |

## Dirty-tree rule

Do not obtain a green state by reverting, stashing, regenerating, or overwriting unrelated work. Every implementation batch must record which files belong to this program and which are merely concurrent changes.

## Implementation checkpoint — 2026-12-02

The initial C0 compilation blocker recorded above has been resolved. Focused static/runtime and source-denied TypeForm checks are green; real SlotMap execution and all 11 parse-kernel runtime tests passed. The complete stabilization gate remains open. See [implementation checkpoint](../../../logs/planning/language/typing/journal/2026-12-02-stabilization-implementation.md) for changes, evidence, and remaining failures.

### 2026-12-02 — Three-package migration
See `../../../logs/planning/language/typing/journal/2026-12-02-three-package-migration.md`. The 128-case enum/artifact regression passes; actual parser consumer passes (Pratt precedence + typed AST, exit 0), but full parser runtime suite remains open. HTTP library and runtime target compile after lifecycle/import/superclass fixes; runtime harness migration in verification. Ecom advances to link and requires specified structural reflection API not yet supplied by Universe. Final stabilization not certified.

HTTP final runtime evidence: 3/6 pass; URL/routing/endpoint share Universe `Split(_, _)` dispatch failure. Parser probe exit 0. Ecom link blocked by structural reflection. All-three-package completion remains open.
