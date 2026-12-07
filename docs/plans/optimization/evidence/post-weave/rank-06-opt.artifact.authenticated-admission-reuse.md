# Rank 6 — SCN-015: Authenticated In-Process Admission Receipt Reuse

- **Ticket:** [SCN-015](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/docs/workflow/tasks/closed/semantic-compilation-next-wave/SCN-015-authenticated-admission-reuse.md)
- **Status:** Implemented & Verified

## What Changed

1. **Non-forgeable typed in-process validation receipt ([engine.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/incremental/engine.rs#L235-L345)):**
   - Parameterized `PriorBuild<'a, P = ()>` with `pub validated: &'a P` produced exclusively by `validate_cached` inside `build_inner`, and added `build_with_typed_validated_incremental_compiler`.
2. **Single-admission package & Universe warm paths ([execute.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/toolchain/execute.rs#L165-L305), [universe_artifact_store.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/modules/universe_artifact_store.rs#L159-L230)):**
   - `execute.rs` validates once into `ValidatedPriorPackage { loaded, header }` and consumes `prior.validated` directly in `compile` (eliminating the duplicate `load_package_telosc_from_bytes` and third `TeloscContainerView::parse` on `Reassembled`).
   - `universe_artifact_store.rs` validates once into `Arc<LoadedUniverseArtifact>` and consumes `prior.validated` directly in `compile_universe_candidate`.
3. **Dependency prefix reuse ([validate.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/artifact/validate.rs#L239), [package_executable.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/modules/package_executable.rs#L170-L250)):**
   - Derived `Clone` on `ValidatedExecutableImage` and `AdmittedPackage`, recorded private `AdmissionProvenance` (Universe digest + ordered dependency digests + exact `ValidationLimits`) on `LoadedPackageArtifact`, and added `reuse_dependency_prefix` in `build_incremental_package_telosc_from_resolved_graph`.

## Verification

Command:
```sh
RUSTFLAGS='' cargo test -p telos-core --test incremental && RUSTFLAGS='' cargo test -p telos-core --test core modules::plan_parity
```
Result: Passed.
