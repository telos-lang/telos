# Rank 7 — SCN-016: Share Immutable Dependency Artifact Backing

- **Ticket:** [SCN-016](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/docs/workflow/tasks/closed/semantic-compilation-next-wave/SCN-016-shared-dependency-artifact-bytes.md)
- **Status:** Implemented & Verified

## What Changed

1. **Zero-copy shared dependency container ([package_executable.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/modules/package_executable.rs#L102-L165)):**
   - Added `SharedDependencyArtifact` wrapping `Arc<Vec<u8>>` (O(1) zero-copy move from `std::fs::read`) together with verified `(artifact_digest, interface_digest)`, and `DependencyArtifactSet` (`Arc<[SharedDependencyArtifact]>`).
   - Replaced `ResolvedPackageGraph::dependency_artifacts: Vec<Vec<u8>>` with `DependencyArtifactSet`.
   - Added `load_package_telosc_from_slices` while preserving the existing `load_package_telosc_from_bytes(..., &[Vec<u8>], ...)` wrapper for `&[]` caller type-inference compatibility.
2. **Eliminated deep clones and duplicate header parses ([execute.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/toolchain/execute.rs#L145-L170), [execute.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/toolchain/execute.rs#L480-L500)):**
   - `realize_graph` wraps `fs::read` bytes directly into `SharedDependencyArtifact::new(...)`.
   - `build_package_artifact_incremental` reads verified digests directly from `DependencyArtifactSet` (zero `TeloscContainerView::parse` per dependency) and clones `graph.dependency_artifacts` in O(1) via `Arc::clone`.

## Verification

Command:
```sh
RUSTFLAGS='' cargo test -p telos-core --lib modules::package_executable && RUSTFLAGS='' cargo test -p telos-core --test core modules::plan_parity
```
Result: Passed (`0` deep copies of dependency artifact buffers after initial `fs::read`).
