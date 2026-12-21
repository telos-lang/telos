# Language cases

The earlier sections preserve the initial failures and the steps used to classify them. The final focused results and source-plan review below describe the latest state.

## Starting state

The branch is `candidate/foundational-consolidation-20261216`. The incoming TelosDoc migration remains intact. The corpus census lists 967 drivers and one helper before this work. Existing paths are retained during the runner migration.

## Rest and dispatch

TDR-0111 and the callable argument specification retire proper Pack in source. Message accepts the open ordered product `(***: Any)`. Removed obsolete imports and updated message bounds in dispatch, rest and family fixtures. Replaced positional pack views with indexed Tuple traversal in the rest and family sum cases. The reflection argument type list now uses a singleton Tuple. The decorator case reads the retained attributes through Tuple indexing.

The first locked `rest_zero_prefix` run failed to compile because `stable_tuple_oracle.rs` had moved during concurrent cleanup. The runner owner repaired the include. The next run began refreshing the shared Universe artifact and was interrupted before the artifact changed. Subsequent runs use `TELOS_UNIVERSE_ARTIFACT=''` and an isolated state directory. Focused results and remaining failures follow.

The locked `rest_zero_prefix` run selected one Rust test and failed semantic analysis with three `type.generic.underconstrained` diagnostics. The open Tuple return type and comparison cross a generic boundary. The next discriminator keeps the empty-Tuple equality inside the rest method, where the capture has its concrete shape, and returns Bool. This preserves the empty value check.

## Source extraction

The [mapping](cases.tsv) lists candidate source-only extractions from the ADT scenarios and record tests. Originals remain until the original and replacement runs and wrong-expectation controls establish equivalence. Bytecode checks, including the wildcard no-extract assertion, stay in Rust. Ignored scenarios and tests of runtime layout, GC, evidence, and module identity remain in their owning host tests.

## Focused checks in progress

The correction for `rest_zero_prefix` retained the same three underconstrained diagnostics. It remains active. The semantic failure needs a producer-level discriminator before another correction. The source-only additions cover empty collection context, range endpoints, nested options, record spread and exhausted loop state.

The proposed iteration plan probes refer to `SequentialSource`, `StatefulCursor`, and constructor functions that are absent from the shipping iteration module. The B-tree source tests import `universe.collection.btree_map`, which is also absent from the shipping source. Their independent models and original probes remain in place. They cannot be treated as runnable shipping tests without porting their behavior to supported APIs. Existing Universe collection and iteration sources were checked for these names.

The `functional` label selected 12 drivers and stopped at `algebra_writer_journal` with three `type.generic.underconstrained` diagnostics. The `control_flow` label selected 16 drivers and stopped at the simple `true and true` truth-table driver with the same three diagnostics. This is also the diagnostic count for the rest case. The common producer needs isolation before further fixture corrections. The remaining functional drivers have not yet executed.

## Additional focused results

The `errors` label selected 25 drivers and stopped at `annotation_construct_own_fields` with the same three underconstrained diagnostics. The new `data` label selected 12 drivers and stopped at `braced_arm_value` with the same diagnostic. The new `patterns` label selected two drivers and stopped at `record_remainder_binding` with those three diagnostics and an additional `associated.generic.underconstrained` for `ExactCase<Option::None, Option<T>>`.

The new negative groups each selected one driver and passed. `data/negative/non_exhaustive_case` checked `match.non_exhaustive` in semantic analysis. `patterns/negative/or_patterns_require_same_bindings` checked `match.pattern.or_binding_mismatch` in semantic analysis.

The 12 functional drivers reference the shipping functional, Option and Result APIs. Their first driver failed before execution. The other 11 remain unverified, so their pending labels remain. No output expectations were changed to accommodate a failure.

Nested groups now cover collection ranges, option combinators, dispatch DNU, reflection methods, loop exhaustion and iteration protocols. The [mapping](cases.tsv) records all 38 moves. The original CLI while-let fixture retains its path. The 14 audit sources retain their process observations. Concurrency probes 03, 04 and 09 include timestamped stderr, and probes 06 and 11 retain exit 70. These historical process observations include known defects and cannot serve as accepted language expectations. The audit replay script reads the stdout and exit sidecars. Its `--state` option refers to a historical Rust probe absent from this checkout.

## Shared blocker and remaining work

The cold compiler and corpus session both report the same three diagnostics in `universe:collection.bytes`. The host log `/tmp/cleanup-number-mul.log:615` gives byte ranges 16555..16622, 18004..18060 and 18960..19016. They point to `self.drainBuffer.then` in `BufferedWriter.write`, `flush` and `finish`. The untyped `_inner` makes the callback result dynamic, while `Future.then<U>` requires a `Future<U>` result. Subsequent callbacks also return synchronous values. The owning Universe source lies outside this brief. The parent received the evidence for an owning-layer decision.

Renamed 64 provisional test functions by removing milestone prefixes. Renamed the specialization and protocol test files, and updated their module declarations. The mapping records each function name. No source-only Rust original was removed because positive equivalence and deliberately wrong controls remain unverified. The wildcard instruction assertion remains in Rust. The new data and pattern drivers remain active.

The current focused evidence covers the two new semantic negatives and the reported positive blockers. It does not establish full corpus behavior. The original while-let CLI comparison, exact error-bridge cases, original Rust runs and wrong-expectation controls still need completion. The proposed iteration and collection sources retain their independent models and historical contracts pending a port to the shipping API.

## Retained host checks

The ADT scenario file has 28 tests. Twelve have candidate source-only replacements, nine are already ignored, two active tests inspect bytecode or lowering, and five active tests retain additional execution or identity coverage. The wildcard no-extract check is among the bytecode tests. The two record test files each have one source-only candidate.

The initial trait and inherent-implementation review added seven further candidates. Their originals remain in place. The trait test that checks detached default installation also inspects lowering and the runtime class, so it remains in Rust. The other retained tests cover conformance evidence, runtime descriptors, GC, compilation modes, and dispatch identity. Full classification of all Rust candidates remains open.

## Exact comparison results

- `cargo test -p telos-cli --test dev golden::fixture_control_flow_if_let_while_let -- --exact --nocapture` selected one test and failed. Actual stdout was empty. The expected 12 lines match the original sidecar, including all three counter and annotated-loop values.
- The freshly built `target/debug/telos dev run` on the same fixture exited 65 with empty stdout. Stderr contained three `error[type.generic.underconstrained]: generic parameter is underconstrained` diagnostics. The process never reached loop execution.
- Exact corpus selections for `control_flow_if_let_while_let`, `errors_attempt_bridge` and `errors_result_bridge` each selected one driver and failed before execution with the shared three diagnostics. Both error bridges parsed and reached semantic analysis. Their stdout and error-class expectations remain unchanged.
- `cargo test -p telos-core --test core language::record_ -- --test-threads=1 --nocapture` selected two original tests and failed both. Record remainder also reports `associated.generic.underconstrained` for `ExactCase<Option::None, Option<T>>`. Record spread also reports six `const.body-not-static` diagnostics for its Map and spread constants. The replacement sources retain these checks. The originals remain in Rust.
- The wrong-expectation controls were not run because the corresponding originals and replacements have yet to pass. No test was deleted on the strength of a failed comparison.

All commands used `TELOS_UNIVERSE_ARTIFACT=''` and a scratch state directory. The source-built Universe is therefore part of the observed failure. The shared artifact and state were left untouched.

## Cross-owner path references

A targeted search found no live Rust, shell, Python, TypeScript or manifest references to the 38 old relative paths. Twelve Markdown lines still mention old paths. The [mapping](cases.tsv) supplies the replacements. Historical implementation records should retain their original observations, with a current pointer added where they serve as live navigation.

The active references requiring review are `docs/implementation/COLL006/COLL006.C1/P4/COLL006.C1.P4-bracket-migration-census.md` lines 294 and 336, and `docs/implementation/LANG005/LANG005.C6/LANG005.C6.P5-P6-stateful-iteration-remediation-plan.md` lines 236 and 2445. These refer to the moved iteration protocol, option list, and collection range protocol sources. Other matching lines are historical reports or headings. The repository cleanup owner or integration pass can decide whether to update those pointers.

## Live Universe retest

The parent corrected the shared Universe generic constraint failure. The source-built Universe was used with the artifact disabled and an isolated state directory. The focused rest group now passes all 9 drivers and its semantic negative group passes both drivers. The exact output is in `/tmp/cases-new-rest_dispatch.log` and `/tmp/cases-new-rest_dispatch_negative.log`.

Stream fixtures now import their public byte-stream classes explicitly and use Unit for successful close results and Option for UTF-8 decoding. The runtime negative for unflushed close passes in `/tmp/cases-new-streams_negative.log`. The positive run in `/tmp/cases-new-streams.log` selected 9 drivers and initially failed all 9. Seven reach runtime and report `Expected Resource instance, got object`, including the new buffered-writer continuation driver. The remaining two exposed missing Future imports and untyped Option values, corrected after that run. The parent has the runtime evidence. The public Resource check remains intact.

Record remainder now checks absence with `.isNone` in both its Rust original and candidate. Record spread uses runtime bindings for the Map and spread results in both copies. Static evaluation excludes identity-bearing mutable collections under `docs/spec/lang/typing/static-evaluation.md` §3, and the test still checks each labeled source and destination. Focused reruns are pending.

Three collection probe behaviors now have executable corpus drivers for bounded Buffer and Vector boundaries, persistent RangeMap lookup, and the search-result product. The original planning probes remain unchanged. The optimization question in the product probe still requires host disassembly evidence.

## Focused live results

The live source-built Universe passed the 9 rest drivers and 2 rest negatives. The original while-let CLI golden passed 1/1 after removing obsolete `@get` field annotations. Its stdout retained all 12 original lines, including repeated bindings, tuple destructuring, and annotated bindings. The new empty, single, and exhausted cursor driver passed.

The 12 ADT, 4 implementation, 3 trait, and 2 record Rust originals passed in focused runs. All 21 source replacements passed, and all 21 disposable copies with a deliberately wrong first expectation failed at runtime expectation matching. The 21 duplicate Rust tests were removed only after those comparisons. Their mapping is marked `extracted` in [cases.tsv](cases.tsv). The wildcard instruction check and other host-specific checks remain in Rust. The originals ran with a 32 MiB test-thread stack because the default stack overflowed during class implementation compilation. The two record originals used the same runtime bindings and absence check as their replacements.

The new collection Buffer/Vector boundary and product search drivers passed. The RangeMap probe reached runtime and failed at `range_map.telos:382`, where `super()` reported `<RangeMap instance> does not understand 'call()'`. Its driver remains active. The product optimization probe still needs host disassembly evidence.

The initial functional run selected 12 drivers and passed 3. The passing `kinded_effects`, `option_result_composition`, and `validation_accumulation` drivers graduated to `functional/`. The other 9 remain active under `functional/pending/`. The observed failures include

- `algebra_writer_journal` — `<case> does not understand 'combine(_)'`.
- `arrows_and_choices` and `state_reader_errors` — `member.inaccessible` for `rawByteCount`.
- `folds_and_validation` and `persistent_chain` — specialized callable identity mismatch between a Chain variant and declaration for `tail`.
- `lens_and_rollback`, `reader_environment`, and `state_threading` — call depth limit exceeded at 10000.
- `typed_optics` — `<typing> does not understand 'sameShape(forward,backward)'`.

The error bridge run passed after explicit Result constructors, argument-error imports, and Float division return types were repaired in the fixtures. The attempt bridge still returns `Result::Error(<Error>)` for a successful computation. Its isolated diagnostic is `checked return boundary for on(_,_) expecting Result<Dynamic, Error> requires unavailable runtime membership evidence`. The parent received this product evidence. Invariant guards reported `internal.selector_access` on `invariantEnter()` from three fixtures, and postconditions reported unresolved `old`. The release-mode fixture's expected diagnostic offset was updated to its actual source offset. The remaining contract and data-attribute failures stay active.

The initial stream positive run selected 9 and failed 9. Seven reached the Resource error described above. Two exposed stale Future imports and untyped None, corrected afterward. The runtime-negative unflushed close passed. The 2 new iteration adapter drivers passed. The old separate-position iteration protocol was replaced with the current Iter/Iterate cursor and indexed traversal contracts. Focused reruns are recorded below.

## Final focused results

The later live-Universe runs supersede the earlier bootstrap failures recorded above. All runs disabled the shared artifact and used isolated state. The direct corpus binary ran with a 32 MiB thread stack.

| Surface | Result |
|---|---|
| Rest dispatch | 9 positive and 2 negative drivers passed. |
| Dispatch and DNU | 14 drivers passed. |
| Option combinators | 9 drivers passed. |
| Family | 16 positive and 7 negative drivers passed after the selector and frozen-family repairs. |
| Reflection | 10 drivers and the nested methods driver passed. |
| Iteration protocols | The cursor, user iterable, filter/map, take/chain and staged smoke equivalents passed. The smoke driver's 13 expected lines exactly match the original sidecar. |
| Collection boundaries | Buffer/Vector, strict/optional indexing, sticky exhaustion and search-result value checks passed. |
| Decorators | The repaired standard-library helper driver passed. Attribute retention still fails in the public attribute traversal. |
| Source-only extraction | 21 originals and 21 replacements passed. All 21 deliberately wrong expectation controls failed at runtime expectation matching. The wildcard bytecode assertion passed after extraction. |
| CLI | The while-let golden selected one test and passed with all 12 original output lines. |

The focused logs include `/tmp/cases-retest6.log`, `/tmp/cases-smoke.log`, `/tmp/cases-final-core.log`, `/tmp/cases-cli-golden-live.log`, and the original test logs listed in the preceding sections. The 81 passing Rust corpus groups in the filtered retest used a selection filter and do not establish that all corpus drivers pass. The StringBuilder port passed 1/1 in `/tmp/cases-builder-final.log` after using the public labeled capacity initializer.

## Source-plan review

The three collection probes remain available in their planning directory. The Buffer/Vector probe's public boundary behavior is covered by `collections/buffer_vector_storage_boundaries`. The RangeMap probe's port reaches the `super()` failure in the shipping implementation. The product search port checks found and insertion positions, including an absent value past the end. Its optimization question still needs a host disassembly check.

The 14 collection source files were reviewed against the shipping modules.

- `btree_map_test`, `btree_model_test`, and `btree_structure_test` require the absent BTreeMap module. `btree_model` is the independent oracle and remains unchanged. Structural balancing and allocation assertions need an owning implementation and host evidence.
- `essential_collections_test` requires absent BinaryHeap, Deque and BitSet modules. `ordered_interval_algebra_test` requires absent OrderedIntervalAlgebra. `persistent_vector_test` requires absent PersistentVector. `rope_test` requires absent Rope and RopeBuilder.
- `indexed_access_migration_test` has a partial port in `collections/indexed_access_strict_and_optional`. It covers strict misses, optional negative indices and lazy fallback.
- `list_map_utility_test` combines available List/Map operations with absent RingBuffer and DisjointSet. The existing List and Map corpus covers lookup and replacement separately. The original mixed module remains available for the missing operations.
- `mutable_iterator_exhaustion_test` has a partial port in `collections/mutable_cursor_stays_exhausted`. The existing IndexedDict and OrderedSet public-contract drivers cover positional operations. The original also checks their post-exhaustion mutation cases and the bag entries view, which this partial port does not establish.
- `mutable_bag_version_test` proposes fail-fast behavior for an active legacy MutableBag cursor. The accepted MutableBag page specifies live iteration and the shipping cursor has no version field. Keep this proposal for an explicit contract decision. The existing MutMap and MutSet contracts separately specify fail-fast behavior.
- `positional_collections_test` overlaps the IndexedDict and OrderedSet public-contract drivers. The original checks additional representative and index-repair details, so its full assertions remain in the plan.
- `string_builder_test` has a public-behavior port in `collections/string_builder_conversion_and_clear` covering conversion count, reserve, newline and clear through an alias.

The 13 iteration probes, six test modules and three examples were also reviewed.

- The baseline needs no staged API. The smoke sidecar is reproduced by `iteration/protocols/staged_smoke_equivalent` using user-defined Iter/Iterate cursors. The original uses absent `once`, `fromNext`, `unfold`, `SequentialSource` and staged cursor modules.
- `module_import` and `negative_missing_capability`, `negative_protected_hook`, `negative_wrong_factory`, `negative_wrong_result`, `negative_wrong_transition`, `negative_abstract_instantiation`, and `negative_final_override` depend on staged factories or Cursor classes. The old selector and protected/final-hook contracts cannot be checked through the shipping modules.
- `associated_refinement`, `inherited_evidence`, and `overlap` explore separate trait semantics. The first is explicitly experimental. Their original source remains available for semantic-owner review.
- `base_test`, `construction_test`, `error_test`, `iterable_source_test`, `sequential_test`, and `versioned_test` use absent Cursor, StatefulCursor, VersionedIter or staged factories. The current protocol drivers cover sticky exhaustion, independent traversals, lazy adapter evaluation, nested options and ordered user iteration. They do not establish the proposed protected hooks, callback-error recovery, factory invocation count or version validation.
- `fibonacci_cursor`, `grid`, and `sequences` depend on the same absent stateful/sequential/factory APIs. The source examples remain unchanged. The current user-iterable driver exercises the supported cursor protocol.

These partial ports preserve the original planning sources and independent models. They do not establish the missing APIs or full equivalence of the proposed contracts.

## Remaining failures and verification limits

The active RangeMap driver fails at `range_map.telos:382` because `super()` reaches `<RangeMap instance> does not understand 'call()'`. Other active failures include the attempt bridge's checked return membership, attribute traversal through `filter(_)` on a Tuple, derived data string conversion, `with` metadata, invariant guard access and unresolved `old`. The nine functional pending drivers retain the individual failures listed above. The initial stream positives exposed the Resource instance check, and the parent owns the subsequent Universe work. The stream negative passed. No expected answer was weakened to hide these failures.

No full corpus, workspace, or release gate was run. The shared artifact was left untouched. The report records focused evidence and the remaining product failures.

The inventory check passed with 1,044 drivers and 81 groups in `/tmp/cases-final-inventory.log`. At that time the separate manifest still recorded 1,040 drivers. The differences were three `collections` drivers and one `iteration/protocols` driver. The runner owner was notified through the parent.
