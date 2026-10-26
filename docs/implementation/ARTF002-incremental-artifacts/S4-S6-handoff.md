---
id: ARTF002.S4-S6
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# S4 and S6 continuation handoff

Date: 2026-10-26. Source revision: `69df3ee46` on `main`.
Repository: `/Users/altunhasanli/dev/phalcom/phalcom`.

Read [STATUS.md](STATUS.md) first for shared state and
[S4-S6-walkthrough.md](S4-S6-walkthrough.md) for completed evidence.

## Scope and authorization

Continue ARTF002 from its existing implementation plan. The user first requested
source-only implementation, then cargo-check-driven work, then explicitly
authorized targeted tests and assigned architectural decisions to the primary
agent. Broad suites remain outside the requested verification scope. The latest
request authorizes lifecycle updates, commits, push, and a clean working tree.

The active checkout is the primary repository on `main`, not the older artifact
worktree referenced in unrelated historical memory. Preserve any new unrelated
work encountered after this delivery.

## Established takeover interfaces

### Semantic owner

- `phalcom-semantic/src/session.rs`: `PriorGeneration`, `ResumeRejected`, and
  `SemanticWorkspaceSession::resume`.
- `phalcom-semantic/src/db/mod.rs`: `from_prior_queries` installs mutable Ready
  products at revision zero with dependency edges. Seeding is not computation.
- `canonical_baseline.rs`: baseline construction can reuse a reconstructed type
  store while rebuilding current source-derived foundation products.
- `canonical_image.rs`: `rebuild_universe_formal_image` runs ordinary update,
  publication validation, freeze, and dependency aggregation over that session.
- `types/artifact.rs` and `types/store.rs`: rooted export, visible frozen counts,
  current binder selection, and immutable historical meanings.
- `db/fingerprint.rs`: declaration-surface, trait-header, and module-binding
  fingerprints require the owning store. The matching bootstrap/binding query
  APIs and `ModuleStaticBindingIndex` fingerprint methods now take it too.
  All use the existing `PortableIdentity`; equality constraints ignore direction
  and trait associated-type domains hash their kind/type meaning.

### Producer and projection owner

- `phalcom-core/src/modules/universe_artifact_store.rs` owns Universe stage
  selection and actual query/module counts. Ordinary full readers validate
  reusable input and candidate output.
- `modules/canonical_artifact.rs` separates semantic export from re-lowering over
  existing compiler sections. Do not re-export a loaded formal image through
  source-only callable-attachment validation.
- `modules/compile.rs` makes runtime binding-root keys from stable parameters.
  Source ranges and semantic owners remain the attachment identity.
- `modules/semantic_lowering.rs` accepts current parsed ASTs explicitly for
  anonymous products, trait defaults, and delegation. Source-free snapshots
  have no `sources` map.
- Cold Universe executable publication reads back its compiler sections and
  lowers that reconstructed formal generation, just as the warm path does.
  Generic evidence layouts still contain native type IDs; do not capture
  published executables directly from an unrelated source-arena allocation.
  See the walkthrough's architectural amendment for the causal evidence.
- `vm/bootstrap.rs` captures the canonical program supplied by the caller.

### State and package owner

- `incremental/engine.rs`: `PriorBuild`, `CompiledArtifact`, per-kind metrics,
  and `build_with_validated_incremental_compiler`.
- Cached validation occurs under the package lock before projection. Candidate
  failure must preserve the prior generation and published output.
- `toolchain/execute.rs`: `build_package_artifact_incremental` is the shared
  package entry point for telos and Archon. Its key covers normalized package
  graph, toolchain/configuration, selected target, realized source entry,
  documentation policy, and exact Universe/dependency identities.
- `package_image.rs` retains the projected `CompiledProgram`; package executable
  capture consumes this same analyzed generation.
- Archon uses per-package `.telos/build/debug`; custom root target directories
  remain output projections. Dependencies keep their own package-local state.
- `archon clean` is selected-package-local and needs no toolchain. Workspace
  member cleanup is unavailable because Archon has no workspace manifest model.

## Fixed architectural decisions

1. Prior owned products enter the mutable lane. External artifact authority stays
   immutable and exact; disposable state cannot grant authority.
2. Canonical export follows current reachable roots, including effective current
   binder selections. Do not enumerate stale prefix inventory as live roots.
3. Normalize unordered facts after relocation to portable coordinates.
4. RuntimeMinimal/RuntimePublic omit parameter source spans; tooling/proof
   profiles retain source-use information.
5. Package changes currently rebuild cold and report that fact. Do not relabel
   cold package compilation as semantic incremental reuse.
6. S5 remains optional and deferred: roughly 99–112 seconds of semantic/projection
   work versus about 5–7.3 seconds for all encoding plus executable capture in the
   focused Universe runs. These are bounded observations, not benchmark gates.
7. If S5 resumes, replay each module at its compile point. Whole-image layout
   installation before compiling misses produces redefinition conflicts. Cache
   products must include compile-time class/layout effects, detached methods,
   and reads of foreign callable bodies compiled on demand.
8. Preserve the canonical compiler readback before Universe executable capture.
   Removing it requires an allocation-independent semantic evidence layout and
   focused source/artifact runtime parity proof. A backend-only slot reorder
   would create another layout authority.

## Remaining work, in order

1. Preserve the passing same-input Universe warm-mode comparison. Its three
   paths match every section and whole cold bytes; keep the oracle intact.
2. Edit-matrix fixture exists (`telos-cli/tests/universe_edits.rs`, ignored) and
   passes byte equivalence for body, interface, add, rename, delete, and revert.
   It exposed that resumption recomputes nearly all queries after a one-line
   body edit (9570 recomputed, `ParsedModule` 177 of 177). Diagnose by query
   kind with `telos universe build --explain`: which seeded rows fail
   validation first, and why (store identity or revision state in source-body
   input fingerprints is the leading suspect, unverified). Then tighten the
   test to assert `UIC-02`/`UIC-03` subset bounds. Do not claim a speedup
   before that.
3. Implement package-owned mutable query reconstruction. A published package
   identity includes a source-derived fingerprint, so old owned identities must
   be explicitly rebased into the current source world while dependency
   identities and loader receipts remain exact. Do not weaken normal readers.
4. Resolve warning/diagnostic replay policy before allowing affected package
   warm starts; see implementation open question Q8.
5. Complete package SlotMap/Parse acceptance. The focused Universe/SlotMap
   source-free runtime regression already passed with the new cold fixture,
   including a source-denied child; it does not close full package acceptance.
6. Reconsider S5 only if measurements show material lowering cost. S7 still owns
   CI lanes, detailed explain output, state subcommands, and hardening.

## Focused commands

Use the pinned toolchain. Run Cargo commands serially, clearing local flags:

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' cargo check -p phalcom-core -p telos-cli -p archon
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p phalcom-core --lib s4_universe_warm_modes_match_cold -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p phalcom-core --test core modules_plan_parity:: -- --test-threads=1
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p phalcom-core --test incremental engine_stage_selection_and_corrupt_object_recovery -- --exact
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p phalcom-semantic --lib artifact_owner_catalog_regressions::frozen_
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p phalcom-semantic --lib portable_unions_and_generic_constraints_ignore_native_allocation_order
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p phalcom-semantic --lib canonical_runtime_metadata_
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p phalcom-semantic --test module-static-binding-fingerprint
```

CLI/Archon fixtures can reuse a full Universe artifact through
`PHALCOM_TEST_FULL_TELOSC_PATH=/absolute/path/to/universe.telosc`. That avoids
rebuilding the fixture; it does not certify producer freshness of those bytes.
Use explicit artifact inputs in these tests. Do not expand to broad suites by
reflex. Compiler dead-code, unused-result, and deprecation warnings remain;
these focused passes do not establish a clean lint or release gate.
