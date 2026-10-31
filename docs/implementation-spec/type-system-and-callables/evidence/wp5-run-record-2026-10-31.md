# WP-5 run record, 2026-10-31

Purpose: the next agent fixes failures from this record and does not rerun suites to rediscover them.
Every name list is a file next to this one. Provenance and trust level are stated per section.

Tree: `HEAD` 556f16736 plus uncommitted edits. Cargo used `-j 2`, `RUST_TEST_THREADS=2`, `RUSTFLAGS=''`.
Universe artifact: regenerated with the WP-5 schema-16 changes before the `telos-core` run (it differs from the committed one).

## Contamination warning

Another session edited `telos-compiler-artifact` (new `StaticArgumentV1::Value`, `world.rs`, `type_store.rs`, `container.rs`, `payload.rs`) and `telos-semantic/src/types/artifact.rs`, `artifact/type_import.rs`, `static_value/{artifact,store}.rs` while these runs were in progress. At the end of the session `telos-compiler-artifact` did not compile (`world.rs:2580` non-exhaustive match on `StaticArgumentV1::Value`). Treat the semantic and core results below as taken against a moving tree. Anything marked "baseline" or "mine" is a classification by name or by clean-HEAD run, not a guarantee.

## 1. Targeted semantic runs (trusted: ran before the other session's artifact edits landed)

Command shape: `cargo test -j 2 -p telos-semantic --test semantic -- <filters>`; one binary, substring filters.

### 1a. Section 4.1 cluster after value-argument export
File: [semantic-4.1-after-value-export-2026-10-31.txt](semantic-4.1-after-value-export-2026-10-31.txt) (11 names).
Filters: `semantic::foundations::static_constants`, `semantic::incremental::coll006_c1_p3_publication`, `semantic::foundations::coll006_c1_p3_publication`, `semantic::foundations::coll006_c1_p4`, `symbolic_vector_identity_spread`. Result: 48 passed, 11 failed.
- The `non-exportable internal form` panic is gone (0 matches in the output).
- All 11 are in the baseline (`semantic-full-failures-2026-10-31.txt`). New cause now visible:
  - 3 fixtures panic at `support/fixture.rs:400` and 2 more report `GenericInferenceUnderconstrained`: "Vector spread cardinality is not statically established; use a closed positional product or Vector" (spans on spread expressions). This is a separate P2/P4 static-spread feature gap the export refusal used to hide.
  - Assertion failures: `static_sequence_meaning(...).is_none()` (`coll006_c1_p3_publication.rs:301`), `sequence_literals.is_empty()` (`static_constants.rs:429`), `left == right` "generation 3" (`coll006_c1_p3_publication.rs:181`), `coll006_c1_p4_correctness.rs:69`, `coll006_c1_p3_publication.rs:263`, `:368`, `static_constants.rs:613`, `coll006_c1_p4_cutover.rs:97`.
  - Not fixed. Start at the diagnostic's origin: grep `Vector spread cardinality`.

### 1b. Handoff target groups
File: [semantic-targeted-wp5-groups-2026-10-31.txt](semantic-targeted-wp5-groups-2026-10-31.txt) (39 names).
Filters: `semantic::foundations::{kinds,exact_static_int,type_members}`, `semantic::incremental::type_members`, `semantic::integration::{metadata,imported_resolution,static_definition_bodies,static_recursive_evaluation,static_value_metadata}`.
Result: 125 passed, 39 failed. Diffed against `semantic-full-failures-2026-10-31.txt`: 0 names outside the baseline.

### 1c. New tests (both pass)
`semantic::integration::static_value_metadata::value_type_argument_round_trips_through_metadata`, `...::value_type_argument_validation_fails_closed`.

## 2. Smaller crates

| Command | Result | Classification |
|---|---|---|
| `cargo test -p telos-type-meta` | `stable_hash::tests::golden_digests_are_pinned` fails (`left: 12740647031983775432`, `right: 1213326416428110680`, `stable_hash.rs:249`) | Fails identically on a clean `HEAD` worktree. Not WP-5. File untouched. |
| `cargo test -p telos-compiler-artifact` (first run, before the schema dispatch fix) | 9 failures in `hostile_matrix_test`, `unreachable!("version range checked above")` at `validate.rs:934` | Mine; fixed by extending the match to `8..=16`. |
| `cargo test -p telos-type-meta -p telos-compiler-artifact --no-fail-fast` (after the fix) | `semantic_world_enum_requirements_test::enum_requirement_rows_round_trip_all_statuses_and_source_order` (`Allocation(UnaccountedBoundary)`, line 372) and `semantic_world_callable_analysis_test::associated_denotation_rejects_member_without_primary_owner_authority` (line 1414) fail | Both fail identically on a clean `HEAD` worktree. Not WP-5. |

The compiler-artifact crate was not rerun after the other session's edits.

## 3. `telos-core` (untrusted: contaminated and incomplete)

Command: `cargo test -j 2 -p telos-core --no-fail-fast` (log not kept in the repo; this section is the record).
File: [core-run-wp5-value-args-2026-10-31.txt](core-run-wp5-value-args-2026-10-31.txt) (114 names: 3 from `--lib`, 111 from `tests/core`).

- `--lib` (318 tests): 315 passed, 3 failed, 281 s.
  - `modules::canonical_artifact::temporary_loaded_publication_allocation_census::temporary_current_loaded_publication_allocation_census`: "query census allocator boundary must be zero" (a temporary census test).
  - `modules::compile_session::tests::retained_random_fixture_replacement_publishes_current_source`: `GenericEvidenceLayout("missing runtime conformance recipe for semantic slot 0 (key=GenericEvidenceSlotKey { conformance: ... SelfType ... module random.generator ...")` at `compile_session.rs:361`.
  - `vm::bootstrap::tests::repeated_full_vms_reuse_global_compiler_work`: `left: 3, right: 1` at `bootstrap.rs:1411`.
  - Not classified against clean HEAD. The second one mentions generic conformance evidence and could be related to the WP-5 identity and typing edits or to P1 work; check first.
- `canonical_bootstrap_stack` (1) and `cli_smoke` (3): passed.
- `tests/core/mod.rs` (1062 tests): the log has 111 `FAILED` lines and **no final summary and no failure bodies**; the run ended before the summary. Counts by group:
  `audit_probes::math` 15, `audit_probes::complex` 6, `audit_probes::algebraic_literals` 5, `language::generic_conformance` 5, `language::data_e2e` 4, `language::associated_traits` 3, `compiler_contract_metadata` 4, `compiler_declaration_dispatch` 2+, `language::derived_conformance` 2, `language::compiler_lowering` 2, `language::abstract_classes` 2, and single failures in `language::{iteration,inherent_impl,conditional_conformance,compiler_lowering_scenarios,chars,algebraic_data_pattern_context,algebraic_data_execution}`.
  - Whether these are baseline (the core suite has never been measured in this effort) or caused by the WP-5 edits or the regenerated artifact is **unknown**.
  - Quickest way to classify: pick one test per group, run it in a clean `HEAD` worktree (`git worktree add --detach <dir> HEAD`, own target dir) and in the main tree once `telos-compiler-artifact` compiles again.
  - The single-test rerun attempted at the end (`-- isqrt_rejects_negative compiler_contract_metadata::debug_mode`) did not build because of the other session's in-progress edit.

## 4. Not run

Full `--test semantic` after WP-5 (last full run: 2229 passed, 114 failed, `semantic-full-failures-2026-10-31.txt`); the `static-data` corpus label; `cargo clippy --workspace`; `cargo test -p telos-compiler-artifact` after the other session's edits; any `.telosc` round trip of a value argument (type-graph codec is owned by the other session).

## 5. Reproduce a single group quickly

```bash
S=<scratch dir>; RUST_TEST_THREADS=2 RUSTFLAGS='' cargo test -j 2 -p telos-semantic --test semantic -- <filter> > $S/x.txt 2>&1
grep -E '^test .*FAILED' $S/x.txt | sed 's/^test //; s/ \.\.\. FAILED//' | sort > $S/mine.txt
sort docs/implementation-spec/type-system-and-callables/evidence/semantic-full-failures-2026-10-31.txt > $S/base.txt
comm -23 $S/mine.txt $S/base.txt     # names not in the baseline
```
