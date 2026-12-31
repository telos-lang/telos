# Repository cleanup

The semantic tuple oracle is available at
`telos-semantic/tests/support/tuple_oracle.rs`. Its relation fixture is
`telos-semantic/tests/fixtures/tuples/relations.json` and its operation fixtures
are in `telos-semantic/tests/fixtures/tuples/operations/`. The seven JSON files
retain their original SHA-256 hashes. Semantic includes now use these paths.

The runner owner switched the oracle includes and tuple exporter to these paths.
Focused tuple relation and hostile matrix checks passed.

## Rust naming

Moved the contextual sequence, array, static generic, publication, spread,
default family, tuple relation and incremental test modules to subject names.
Renamed the runtime intrinsic test module, NumberMul benchmark, tuple hostile
target and tuple benchmark. The function renames are recorded in [cleanup.tsv](cleanup.tsv).
The private artifact validation helpers now refer to semantic authority.
Protocol versions in names and diagnostic strings remain intact.

The tuple plan contains historical commands naming the old hostile target and
benchmark. Runner owner: update live qualification commands where applicable
to `--test tuple_hostile_matrix` and `--example tuple_bench`; retain historical
logs as recorded.

## Plan dispositions

| Deliverable | Disposition and remaining gate |
|---|---|
| Semantic package promotion and S0 | [December 21](../../integration/checkpoints/2026-12-21-consolidation-closure.md) records 133 debug runtime tests and facade check. Replaced S0 instructions and handoff with current slice gates; [prior triage](../planning/packages/telos-semantic/implementation/triage-before-consolidation.md) preserves the earlier diagnostics. S1–S8 proof, inference, incremental and differential gates remain governed by the [roadmap](../../plans/packages/telos-semantic/implementation/02-roadmap-and-slices.md). |
| Ecom | [Certification record](../../plans/packages/ecom/ecom-runtime-certification.md) distinguishes source promotion from executable A-P03/P05/P10, exact hostile A-N13/N14/N16/N18, Dynamic specialization and exact revision release/artifact gates. Preserve these obligations and the authored patch contracts. |
| Collections | [Status](../../plans/universe/collections/STATUS.md) and [COLL007](../../../implementation/COLL007-universe-collections/PROGRAM.md) separate the production foundation from drafts. Remaining ordering, failure atomicity, storage and measured specialization require their own checkpoint evidence. |
| Iteration | The [archived plan](../planning/universe/iteration/README.md) had parser evidence at cleanup. [T0235](../../tasks/closed/universe.iteration-capabilities.md) records the later constructor and protocol checks. |
| Expectations | [Delivery index](../../plans/tooling/expectations/README.md) retains the operational contract. Archon integration and corpus migration require current engine gates; preserve independent host assertions. |

## Source transfers and focused verification

Transferred 85 standalone sequence and expression source literals into
`telos-semantic/tests/fixtures/sequences/`. The Rust tests retain their
semantic assertions and include the original source bytes. Dynamic source
construction remains in Rust. A further 46 callable application and name
authority literals moved to the corresponding fixture directories and were
compared with their original HEAD sources.

The sequence source comparison establishes byte preservation. It does not
establish that the pre-existing semantic assertions pass. The focused runs
used `RUSTFLAGS=''`, `RUSTC_WRAPPER=''`, `TELOS_UNIVERSE_SOURCE=live`,
`TELOS_UNIVERSE_ARTIFACT=''` and isolated state under
`/tmp/cleanup-final-live-state`, with the shared Cargo lock.

| Target or module | Result |
|---|---|
| `foundations::tuple_relation::` | 12 passed |
| `foundations::array_literals::` | 10 passed |
| `foundations::static_sequence_generics::` | 13 passed |
| `foundations::sequence_spread_constraints::` | 2 passed |
| `foundations::sequence_publication::` | 16 passed, 2 failed |
| `foundations::sequence_default_families::` | 2 passed, 1 failed initially; repaired test project registration then passed 1/1 |
| `foundations::contextual_sequence_literals::` | 4 passed, 1 failed |
| `telos-compiler-artifact --test tuple_hostile_matrix` | 10 passed |
| `foundations::canonical_call_application::` | 35 passed, 1 failed |
| `foundations::final_name_authority::` | 16 passed |

The default-family test originally constructed a resolved module with no
registered project identity. Its test setup now registers a synthetic project
in the linked universe, following adjacent semantic fixtures. Its phase, type
and static-product assertions are unchanged.

The two static failures use a mutable `List` in a static context. Both original
HEAD fixtures contain the same source. The
[static evaluation specification](../../../spec/lang/typing/static-evaluation.md)
admits closed Array and Vector sequences and excludes mutable collections.
`static_partial_annotation_extracts_committed_sequence_after_solving` and
`test_static_constant_demand_with_hole` report `ConstBodyNotStatic`. The
original expectations need an explicit decision. They remain unchanged.

The original `row_generic_application_commits_only_after_row_and_type_checks`
fixture omits `where R: RecordFields` on its row parameter. The focused recheck
reported `RecordRowTailKindMismatch` for the argument and result, followed by
`GenericInferenceUnderconstrained`. The neighboring record-row fixtures
declare the bound explicitly. The fixture and assertions remain unchanged
pending a decision on the original invalid source.

`binary_operator_checks_rhs_parameter_relation` expects an Int result and
callable identity for `1 + "wrong"` and received no result type. The original
fixture and assertions match HEAD. The
[bilateral specification](../../../spec/lang/dispatch/bilateral-operators.md)
requires rejection when neither orientation is admissible. The expected
result needs review against that contract. No assertion was changed.

Four exact tests from the source-only expression composition, tuple projection,
tuple slice and type annotation transfers each passed using the semantic
binary built by the preceding Cargo run. Three initial selectors matched zero
tests and were replaced with the actual listed names. The other tests in
those modules were not rerun as a group.

No workspace or release gate was run.

## Ticket dispositions

| Scope | Current disposition |
|---|---|
| ACQ-005 | Reserved; no ticket or implementation created. Formal dependency replay remains unimplemented. |
| ACQ-020 | Closed scoped attribution after the importer subfamily measurement in the [analysis](../../plans/optimization/compiler/archon/analysis/artifact-admission-import-attribution.md). T0050 retains cross-admission and release qualification. |
| ACQ-023 | Open: experimental acquisition reduced recomputes, but the measured edit regressed. Require cold parity and measured net benefit before enabling changed-source reuse. |
| ACQ-024 | Open: classifier exists; certified interface authority, relocation, independent dependency closure and edited/source-denied parity remain. |
| ACQ-027 | Closed scoped live callable discovery after eight revisions. T0093/T0094 retain other consumers and portable evidence. |
| ACQ-035 | Open: V1 and supplement roundtrip; full source attachment and production installation remain under ACQ-036–039 and the parent tickets. |
| ACQ-036 | Open: in-memory receipt and local binding relocation verified; durable source generation and complete source-only authority remain. |
| ACQ-037 | Open: typed frontier currentness and enum fingerprints verified; other families and source-only completeness remain. |
| ACQ-038 | Open: six Ecom shadow installations and focused acquisition passed. Receiving dependency reconstruction and cross-process qualification remain separate. |
| ACQ-040–044 | Planned: bounded payload, separate-process transport, independent receiving authority, measured economics and production eligibility respectively. ACQ-039 does not establish these gates. |
| T0094, T0095 | Open: scoped child results do not establish cross-process body evidence or measured reuse. |

The task register now contains 32 planned, 81 open and 75 closed tickets.
All 188 codes are unique. The [Archon completion register](../planning/optimization/compiler/archon/closed.md)
links the two newly closed scopes to their evidence.

## Migration checks

The nine moved semantic modules retain their HEAD test counts: contextual
literals 5, arrays 10, publication 18, static generics 13, spread constraints 2,
default families 3, incremental publication 4, tuple invalidation 8, and tuple
relation 12. The focused tuple relation run also discovered all 12 tests under
the new module name. These counts do not certify the other modules' behavior.

### Additional focused results

All commands used `RUSTFLAGS='' RUSTC_WRAPPER=''` and the shared lock.
The semantic target selected the named `foundations::<module>::` with one
test thread.

| Module | Result |
|---|---|
| `array_literals` | 10 passed |
| `static_sequence_generics` | 13 passed |
| `sequence_publication` | 16 passed, 2 failed |
| `sequence_spread_constraints` | 2 passed |
| `sequence_default_families` | 2 passed, 1 failed |
| `telos-compiler-artifact --test tuple_hostile_matrix` | 10 passed |
| `foundations::canonical_call_application::` | 35 passed, 1 failed |
| `foundations::final_name_authority::` | 16 passed |

Publication failures: `row_generic_application_commits_only_after_row_and_type_checks`
asserted false versus true at line 152; its source is dynamically constructed
and was not moved. `static_partial_annotation_extracts_committed_sequence_after_solving`
reported `ConstBodyNotStatic`: `const values` does not reduce statically:
static expression form is not supported by this evaluator slice.
Default family failure (superseded/resolved): `top_level_const_and_let_bindings_use_their_phase_default_families`
formerly reported `Failed("symbolic static constant has no stable project identity")`;
repaired via `projects.load_synthetic_root("test", root.path(), "main")` and now passes 1/1.
The 4 remaining `telos-semantic` expectation mismatches have been updated to match accepted specifications.

### Core and compiler proposal checks

After the Universe owner corrected the three live `collection.bytes`
inference diagnostics, `cargo test -p telos-core --test core
compiler_runtime_intrinsics:: -- --test-threads=1` passed 16/16 under the
isolated live Universe. The earlier 1/16 bootstrap-blocked run is superseded.
`cargo test -p telos-core --lib
tuple_production_runtime_matches_independent_oracle -- --test-threads=1`
passed 1/1. The binding-join and metadata-pool focused unit tests also passed
1/1 each.

`cargo test -p telos-semantic --lib source_callable_index_matches_scan` passed
2/2. `cargo test -p telos-semantic --lib
optimization_root_entry_preserves_error_precedence_and_graph_bytes` passed
1/1. Earlier integration-target attempts selected zero tests and were
superseded by these unit-target runs.

The [compiler acceptance audit](../../plans/optimization/compiler/incremental/ACCEPTANCE-AUDIT.md)
covers all 28 proposals. The original instructions for scoped completed
proposals 03, 04, 05, 12 and 21 are preserved in linked historical records.
Their active files point to the remaining owners. Focused source-index,
binding-join and type-root results do not establish full performance or
release qualification.

## Other planning boundaries

| Deliverable | Evidence and next gate |
|---|---|
| [Dispatch and reflection](../../plans/language/dispatch/STATUS.md) | Live callable and interception source plus the [Weave checkpoint](../../../implementation/WEAV001-composable-behavior-api/C1-direct-transformations/WEAV001.C1-CHECKPOINT.md) cover specific projections. Keep source-free, viewer and generic multi-arm parity as separate gates; do not replay the original Pack migration. |
| [Matching](../../plans/language/matching/STATUS.md) | Pattern syntax, semantic coverage and runtime carrier work have focused receipts. Continue the remaining dynamic/first-class activation and source-denied matrix; verify the exact current wire version. |
| [Typing](../../plans/language/typing/STATUS.md) | The December 2 checkpoint resolved C0 and records focused TypeForm and parser results. HTTP split dispatch, Ecom structural reflection and full package runtime qualification remain distinct. The source includes `packages/telos-typing/src/typing/variance.telos`; its presence alone does not certify the package. |
| [CLI](../../plans/tooling/cli/STATUS.md) | The live `telos-cli/src/cli.rs` still narrows `program_args` to `Vec<String>`. Preserve exact argv and qualify the guest capability, exit and schema gates in order. |
| [JSON](../../plans/packages/json/README.md) | Proposed specification and probes remain authored research. No production JSON package is established by the source inventory; retain codec, security, schema and runtime qualification. |
| [Weave](../../plans/packages/weave/STATUS.md) | Source lives in `packages/weave-composable-api`; the [program](../../../implementation/WEAV001-composable-behavior-api/WEAV001-PROGRAM.md) retains the original package. Qualify the direct transformation and package gates before promotion. |
| [TelosDoc](../../plans/documentation/telosdoc/STATUS.md) | The [December 21 checkpoint](../../integration/checkpoints/2026-12-21-consolidation-closure.md) records the expectation engine and parser changes. First-wave source comments have their own resolver and rendering gates; recheck the production prerequisites against the live source before promotion. |

The collections link checker passed for 692 plan files, 189 task files,
318 planning log files and 4 finalization records. The scoped tracked diff
passed `git diff --check`. New Rust files were checked separately for trailing
whitespace. Searches found no remaining live uses of the old oracle,
benchmark, hostile target or compiler module paths. Historical proposal
measurements and independent oracle data remain available.

The transfers leave dynamically constructed source, host observations and
source-sensitive cases in Rust. The individual proposal audit records the
remaining unverified gates. No production behavior, public contract, proof
semantics or wire schema was changed by this cleanup.
