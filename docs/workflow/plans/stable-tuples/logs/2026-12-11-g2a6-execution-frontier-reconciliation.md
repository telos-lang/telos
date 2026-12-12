# G2a6 — Local static execution frontier reconciliation

## Disposition

Focused-tested continuation of G2a6 on feat/const-data at HEAD c444b3e76. Reconciles local reachable checked callable execution evidence between early constant acquisition and bulk initializer evaluation. Does not close all G2a6 requirements.

## Defect and implementation

The bulk-only regression initially reduced its Symbol successfully but recorded zero CallableBody edges. Early demand previously recorded those edges, so equivalent constants could have different incremental authority.

- static_callable.rs: shared StaticCallableFrontier carries reachable body identities and transitive constant reads. The traversal includes blocked lowerings as executable-source dependencies and follows possible assumed witnesses in the bulk phase. Root assumed dispatches are included in witness expansion. Shared merging installs transitive constant reads into checked initializer dependencies and static_constant_reads.
- static_constant_demand.rs: retains exact readiness checking and lazy source lowering; derives the final evidence closure from the shared traversal.
- session.rs: bulk discovery follows the shared reachable-program traversal; final checked initializer supplies the final local body frontier and merges executable constant reads. Only source-owned lowered entries generate local CallableBody observations. Immutable imported program evidence is not promoted into invented local query roots.
- db/query.rs: exact set equality replaces one-sided subset comparison of local execution frontiers; bulk nonrecursive publication uses the same execution-aware provider as early demand.
- static_constants.rs: bulk regression covers route replacement, removed old edge, transitive literal edit, unchanged revision, cold/warm values, unrelated constant Arc reuse.
- integration/static_callable_execution.rs: new cross-module regression uses real linked imports and registered project identity; covers module constant read through nested producer calls, constant edit, producer-route replacement, removal of obsolete read and subsequent unrelated producer-token edit. Symbol rendering now uses canonical spelling.
- tests/semantic/support/workspace.rs: opt-in project universe and reusable input construction for warm-revision fixtures. Default empty-universe behavior remains unchanged for existing callers. The two affected adjacent fixtures explicitly opt into registered authority rather than weakening production fingerprints.

## Qualification

- Baseline bulk regression failed with empty observed CallableBody set instead of the two expected producers.
- RUSTFLAGS='' cargo test -p telos-semantic --test semantic bulk_static_callable_execution_frontier_tracks_replacement_and_edits -j 2: 1 passed after correction (included in next suite).
- target/debug/deps/semantic-4d370bac0a56ce40 semantic::foundations::static_constants --test-threads=4: 39 passed, 0 failed, 42.05s.
- Initial adjacent 46-test suite aborted due to a host test-thread stack overflow in bare_trait_constant_rejection_observes_trait_header_not_nominal_shell. With RUST_MIN_STACK=16777216, 44 passed and 2 failed with missing stable-project identity. Fixed the two fixture inputs using registered authority. The new cross-module regression initially had a test rendering mismatch (Symbol arena ID vs spelling), fixed without changing production evaluation.
- RUSTFLAGS='' RUST_MIN_STACK=16777216 cargo test -p telos-semantic --test semantic semantic::integration::static_callable_execution -j 2 -- --test-threads=4: 47 passed, 0 failed, 30.45s.
- 86 distinct integration tests across the two suites; git diff --check passed. No full workspace, release, source-denied execution or new unit-suite run in this tranche.

## Remaining gates / design boundaries

- Local frontier is conservative reachable-program closure, not a dynamic execution trace. The source-delta reverse-closure invalidation from the previous tranche is retained; no dedicated executable-product fingerprint introduced.
- Early-demand assumed/generic dispatch and imported static-callable program acquisition remain open. Existing bulk witness execution passes adjacent tests; this is not proof of early-demand witness parity.
- Direct static-definition and computed annotation-key execution dependencies, family/capability activation closure, newly discovered late call targets after unknown-type discovery, and mixed recursive diagnostic products require separate qualification.
- StaticConstant remains dependency-only in portable query profile; local CallableBody edges do not change that contract. Artifact/source-denied callable execution and transitive portable evidence closure are unqualified.
- G2a7 checked Tuple construction evidence and value/residual portability remain open. Do not promote G2a6 or G2 as complete.

No staging, commit, push or reset performed. Existing dirty changes preserved.
