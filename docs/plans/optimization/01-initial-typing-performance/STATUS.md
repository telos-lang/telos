# Initial typing performance — status

2026-12-02 — Plan and workspace ready. No fresh runtime or compiler tests executed in the planning batch. Baseline source is changing concurrently.

| Milestone | State |
|---|---|
| OPT-T00 — Reconcile and instrument | READY |
| OPT-T10 — Persistent typing authority | PLANNED; partial candidate implementation already present |
| OPT-T20 — Specialization and call-entry reuse | PLANNED |
| OPT-T30 — Overlay, environment and cache lifetimes | PLANNED |
| OPT-T40 — Semantic analysis and static computation | PLANNED |
| OPT-T50 — Relations, membership, artifact install | PLANNED |
| OPT-T60 — Initial performance qualification | BLOCKED on implementation and package correctness |

Last observed package results are historical, not fresh certification: parser consumer passed, full suite incomplete; HTTP 3/6 passed; Ecom missing structural reflection export. See [current state](analysis/current-state.md). The later source now shows persistent indexes and snapshot hierarchy reuse in specialization; these must be revalidated before implementing overlapping work.

Next: pin source/configuration and rerun small workloads, verify current candidate optimizations and record achieved improvements in [umbrella logs](../logs/README.md). Assign production work only after tracing its implementation-program ownership.

## Implementation follow-up — 2026-12-02

Current concurrent source includes persistent registry indexes, lazy owner parameter interning, snapshot hierarchy reuse, a bounded owner-specialization cache and overlay delta publication. This batch advanced T20/T30 by caching IDs rather than payloads and moving successful lookups before record clones, sharing environment payload ownership, extending transaction consumers and adding feature-gated specialization/adapter/hierarchy/commit counters. The focused registry/environment/overlay tests all passed. Default-feature Archon build passed.

T00 partial (source provenance and new counters; release and allocation baseline open). T10 partial (metadata-only hierarchy still rebuilt). T20 partial (call-entry recipe/witness caching, broader authority tests pending). T30 partial (remaining structural reflection copies and dynamic storage lifetime unresolved). T40 partial (adopted historical finite-enum regression; broader compiler profiling and optimization pending). T50/T60 open.

Historical reports now show parser 102/102 and HTTP 6/6. Ecom remains blocked by static constant reduction on commercial_units::referenceCharge, InvalidOperationOperands. These are not fresh package results after this patch.

See [verified optimization logs](../logs/README.md) and [current evidence](evidence/2026-12-02-typing-followup/README.md).

### Fresh package execution and regression results

- Instrumented typing unit matrix: 84/84.
- Default-feature Archon builds.
- Parser: 102/102; cold debug test invocation 125.53 s, 1.11 GiB maximum RSS.
- HTTP: 6/6; cold debug test invocation 49.90 s, 0.89 GiB maximum RSS.

See [raw evidence and provenance](evidence/2026-12-02-typing-followup/README.md). These are single debug runs combining build and runtime; no release-mode targets, before/after timing, memory plateau, or independent guest-phase budget certified. Existing PERF003 and PERF007 implementation records are related; do not declare their canonical checkpoint state from this subplan.

### Final checkpoint for this batch

Ecom fresh isolated invocation fails at artifact validation: fiscal::staticQuote Invalid(InvalidOperationOperands), exit 65 after 106.90 s (0.99 GiB maximum RSS). No guest cases executed. Resolve static evaluation correctness independently, preserving currency-indexed constant semantics. Historical commercial_units::referenceCharge error is not a fresh result. Counter regression confirms 101 requests, 100 hits, one miss and one intern/new entry, zero adapter/hierarchy constructions for the synthetic receiverless generic callable.

Remaining highest priority: T10 metadata-only hierarchy projection; T20 caller-relative recipe and witness reuse; T30 lifetime and accounting; T40 measured compiler replay/inference/static evaluation; T50 relation and reflection projection; T60 Ecom correctness and matched release scaling. The subplan remains IN_PROGRESS; no release performance or complete memory gate is certified. See [evidence](evidence/2026-12-02-typing-followup/README.md).

### Closed call-entry recipes

T20.3 is partial: [closed-recipe reuse](../logs/2026-12-02-runtime-dispatch-reuse-closed-call-entry-recipes.md) passed its focused counter and correctness regression. Empty bindings avoid allocation and interning after parent validation. Templates remain uncached because the ordinary instantiator can return incomplete results without a completion signal. A fresh isolated Universe and state resolved the previous strict-startup failures: the instrumented runtime typing matrix passed 84/84 against the compiler snapshot before later semantic edits. T10 hierarchy reuse also requires a sound response to live superclass mutations; metadata registration alone is not an adequate invalidation boundary.

Static execution follow-up: value-classified generic parameters now reify their specialized values through an iterative, metered, transactional import; ordinary type parameters remain descriptors. Reflected binary calls in static callable bodies retain source operand order and the checker-selected receiver. The semantic static-callable suite passed 44/44; focused importer, identity, descriptor and residual checks also passed. The Ecom-like generic enum reproducer now passes, but Ecom itself has not been rerun. The reflected-callable source-denied package test passed 1/1: provider source was removed before consumer compilation and consumer source before artifact execution. This does not verify inherited generic hierarchy specialization. See the [continuation record](evidence/2026-12-02-closed-recipe-reuse/continuation.md).

T10 is partial: [metadata-only receiver specialization](../logs/2026-12-02-runtime-specialization-reuse-metadata-hierarchy.md) now reuses its hierarchy baseline in the focused fixtures, with guarded reuse after live edge reads. The source-denied inherited generic case, static-value-bearing templates, publication invalidation matrix and general relation paths remain open.

### Hierarchy publication and value ownership follow-up

Focused metadata hierarchy tests passed 3/3, including new coverage for pool and module publication invalidation of both hierarchy and specialization caches, and static-value-bearing superclass templates across independent query forks. The [raw log](evidence/2026-12-02-closed-recipe-reuse/hierarchy-publication-values.txt) is a unit-test result, not source-denied inherited callable execution or complete T10 certification.

### Fresh Ecom attempt — 2026-12-02

A current debug compiler built a fresh isolated Universe (211 modules; artifact SHA-256 `f8dce9c873370929128c313824d6366173531dfeebeb559334bbda915627ee03`). Ecom was run offline from a verified scratch copy, with an isolated toolchain and package output. It exited 1 after 111.67 s during Ecom publication: `error[artifact.canonical_image.invalid]: canonical publication is incomplete: validation error: referential integrity error: canonical callable analysis cannot contain internal incidents`. No guest tests ran; the error does not identify the incident or establish the status of either previously failing constant. [Command and provenance](evidence/2026-12-02-closed-recipe-reuse/ecom-current-commands.txt); [raw result](evidence/2026-12-02-closed-recipe-reuse/ecom-current-failure.txt). The isolated and shared Universe hashes were unchanged. An earlier scratch-copy attempt failed before compilation because its copy filter omitted source `.telos` files; [that setup failure](evidence/2026-12-02-closed-recipe-reuse/ecom-setup-failure.txt) is retained.

The cross-package inherited generic method fixture passed 1/1 with provider source removed before consumer compilation and consumer source removed before execution ([log](evidence/2026-12-02-closed-recipe-reuse/inherited-source-denied.txt)). It establishes the observed call result, not that this path exercised metadata-only callable-specialization caching. The fixture's earlier setup failed because it removed the provider manifest; [that result](evidence/2026-12-02-closed-recipe-reuse/inherited-source-denied-setup-failure.txt) is retained.

The new instrumented source-denied inherited reflective-call fixture is **failing**, not a passed hierarchy gate. After correcting a missing `Selector` import, provider and consumer compiled with source denial; execution failed while reifying `doesNotUnderstand(_)`: ``callable signature specialization: receiver type does not apply to declaration owner `Any` ``. [Raw log](evidence/2026-12-02-closed-recipe-reuse/inherited-reflection-failure.txt). It fails before the hierarchy counters and output assertions, so neither can be claimed. The earlier missing-import failure is [retained](evidence/2026-12-02-closed-recipe-reuse/inherited-reflection-setup-failure.txt).

The diagnostic-only rerun reproduced the publication failure and identified the first rejected callable as `historical_pricing::associatedVariantConstructionPreservesType`; its `RelationInvariantViolation` reports `receiver specialization is missing a required owner binding` ([incident log](evidence/2026-12-02-closed-recipe-reuse/ecom-current-incident.txt)). The exporter source hash matched before and after temporary instrumentation. The first incident does not establish that it is the only incident.

A diagnostic-only rerun shows the failed receiver is the provider `Child` and the first direct-supertype projection already returns no result while targeting Universe `Any` ([log](evidence/2026-12-02-closed-recipe-reuse/inherited-reflection-owner-path.txt)). It does not yet distinguish absent metadata from declaration/class mapping or hierarchy authority. The instrumented source was returned byte-for-byte to its prior hash.

Further edge diagnostics show **snapshot mode**, not metadata-only mode: the selected snapshot has neither a Child template nor superclass, while the runtime Child class is registered and its live superclass maps to provider Parent ([log](evidence/2026-12-02-closed-recipe-reuse/inherited-reflection-edge.txt)). This establishes an authority/coverage conflict; it does not authorize overlaying or replacing the snapshot hierarchy. Resolve snapshot coverage and authority explicitly before a production correction.

A second diagnostic-only Ecom run identified the rejected call precisely: `none.value` at `examples/ecom/src/historical_pricing.telos:58` selects the Universe `Family.value` getter, but its target has no receiver specialization for required owner parameter `TypeParameterId(71)` ([log](evidence/2026-12-02-closed-recipe-reuse/ecom-owner-binding.txt)). It exited 1 at the same publication gate. This identifies the failing call, not why specialization is absent; the checker source hash matched before and after diagnostic instrumentation.

Snapshot provenance was narrowed further ([log](evidence/2026-12-02-closed-recipe-reuse/inherited-reflection-snapshots.txt)): Child belongs to metadata pool 1, whose snapshot contains its declaration, generic superclass template, and Parent; pool 2 is the newer selected snapshot and lacks Child, and the Any callable belongs to pool 0, which also lacks Child. Choosing pool 1 requires an explicit snapshot selection/coverage contract; no authority change was made.

A focused semantic fixture now reproduces the same incident without Ecom: `semantic::integration::generic_adts::singleton_associated_family_value_preserves_generic_owner_evidence` fails on the missing receiver owner binding ([log](evidence/2026-12-02-closed-recipe-reuse/family-owner-reproducer.txt)). The fixture is deliberately retained failing until the semantic/lowering contract is corrected.

### Continuation against b57dc17db — 2026-12-02

The current checkout already included an uncommitted structural singleton-associated-family getter correction. The focused semantic regression `singleton_associated_family_value_preserves_generic_owner_evidence` now passes 1/1 (debug, `RUST_MIN_STACK=33554432`, [raw log](evidence/2026-12-02-closed-recipe-reuse/family-owner-candidate-test.txt)). The generic ADT suite passed 2/2 ([log](evidence/2026-12-02-closed-recipe-reuse/generic-adts-candidate-suite.txt)); the focused runtime singleton getter passed 1/1 ([log](evidence/2026-12-02-closed-recipe-reuse/family-owner-runtime-candidate.txt)). Full Ecom publication remains open.

T10.2: a candidate selecting the newest snapshot with both nominal receiver declaration and exact callable signature was tested and rejected: the source-denied reflection fixture failed with `no retained semantic snapshot covers the receiver and callable together` ([log](evidence/2026-12-02-closed-recipe-reuse/inherited-reflection-coverage-candidate.txt)). The candidate was removed; the original snapshot selection remains. This excludes simple joint-membership selection as a complete correction. Separate hierarchy projection authority from callable contract authority only through stable identities and explicit store-lineage translation, or repair snapshot composition; neither has yet been implemented. Do not silently fall back to metadata-only witness resolution or transplant TypeIds across stores.

T20.4: witness preparation now borrows caller and constructor evidence slot slices rather than copying both complete slot vectors before determining which witnesses are actually needed. Only selected slots retained by the resulting plan are cloned. The [focused structural improvement](../logs/2026-12-02-runtime-conformance-borrow-evidence-slots.md) builds; generic conformance suite passed 7/12, with five pre-execution guest compilation failures (four static-body errors, one parse error). No full suite pass or measured speedup is claimed.

### Runtime evidence ownership follow-up

T30.4: [shared interned evidence payloads](../logs/2026-12-02-runtime-evidence-share-interned-payloads.md) removes duplicate ownership in conformance and existential registries; 2/2 focused unit tests passed. Checked ID conversion does not establish typed exhaustion or memory plateau. No measured RSS/release improvement claimed.

### Unconstrained conformance and Ecom qualification follow-up

T20.4: [unconstrained conformance fast path](../logs/2026-12-02-runtime-conformance-skip-empty-layout-adapters.md) passed 1/1 counter regression: 100 requests, zero adapters or hierarchy builds, invalid environment rejected; prior specialization counters preserved. Incoming type environment is borrowed. Constrained integration revalidation finished: 7/12 passed, exactly the same five pre-execution failures as the preceding batch (four static-body errors and one missing parameter type annotation), with identical failure messages. [Raw suite](evidence/2026-12-02-closed-recipe-reuse/conformance-fast-path-suite.txt). No newly failing case in this matrix.

Fresh default-feature debug `telos`/`archon` build succeeded ([build log](evidence/2026-12-02-closed-recipe-reuse/ecom-post-family-toolchain-build.txt)). Isolated Universe cold build passed 211 modules and produced the same SHA-256 as before (`f8dce9c873370929128c313824d6366173531dfeebeb559334bbda915627ee03`). Semantic phase 90.520s, encoding 15.899s, 18,098 recomputed queries ([phase report](evidence/2026-12-02-closed-recipe-reuse/ecom-post-family-universe-build.txt)). Ecom ran offline from verified source copies with fresh target/state and exited 1 after 117.67s, max RSS 1,086,586,880 bytes: `canonical publication is incomplete: limit exceeded: variant-constructor target has no exact variant constructor authority`. No guest tests executed. The former owner-binding error is not the reported first failure; this is not proof all historical constants or incidents are fixed. [Raw log](evidence/2026-12-02-closed-recipe-reuse/ecom-post-family-result.txt), [commands](evidence/2026-12-02-closed-recipe-reuse/ecom-post-family-commands.txt), [before](evidence/2026-12-02-closed-recipe-reuse/ecom-post-family-before.sha256), [after](evidence/2026-12-02-closed-recipe-reuse/ecom-post-family-after.sha256); isolated and shared Universe and binaries unchanged by the run. This run predates the final unconstrained-adapter patch and overlapped the start of its instrumented build, so not a matched performance result.

New artifact blocker: `telos-compiler-artifact/src/semantic/world.rs:4157`, `validate_invocation_target`, validates variant constructors solely against local `variant_contracts()` unlike external behavioral callable validation. `telos-semantic/src/artifact/import.rs:8009` authenticates external callable targets via the allowlisted owner catalogue and admitted prefix signature tables. Investigate exact offending target and extend this authority model to associated variant constructors/data constructors/components; standalone wire validation may defer only authenticated-on-admission references. Do not accept an arbitrary foreign owner or skip validation. The specific failing target is not yet confirmed.

Cross-package snapshot blocker: `ComposedArtifactSemanticBase` in `telos-core/src/modules/telosc_compiler_wire.rs` validates every retained generation against shared final type/static-value stores, and `ExternalSemanticSessionSeed::from_validated_authorities` (`telos-semantic/src/external_base.rs`) composes owner-scoped semantic tables. `install_package` in `package_executable.rs` nevertheless publishes only the package generation snapshot into the runtime pool. Investigate exposing a separate, immutable runtime query authority projection from the validated composed seed, with publication/epoch semantics and exact store ownership; do not construct a synthetic source/query snapshot or assume independent runtime pools share a common store lineage. No production authority change made this turn.

### T60.3 — structural invocation and executable family correction

Implemented upstream structural target authority through scoped wire validation and admitted prefix lookup, and fixed lost variant family specialization by adding executable schema 28 targets referencing existing construction recipes. [Implementation and verification record](evidence/2026-12-02-closed-recipe-reuse/t60.3-authority-and-specialization.md). Wire regression 32/32 passed; focused source-denied family regression passed, including schema downgrade and invalid reference index checks in broader suite. No performance improvement claimed. T60.3 remains open pending full Ecom and other artifact regressions.

T60.3 rerun: isolated fresh Universe 211 modules passed; Ecom exits 1 during `commercial_units` lowering (`specialized generic argument has the wrong domain`), 107.13 s, max RSS 1,257,570,304 bytes, no guest tests. Previous constructor-authority error no longer first reported. See [final evidence](evidence/2026-12-02-closed-recipe-reuse/t60.3-authority-and-specialization.md). Next isolate static-domain specialization; T10.2 follows. Correctness changes only; no performance achievement claimed.

### T60.3 — value-classified product materialization

[Correction and evidence](evidence/2026-12-02-closed-recipe-reuse/t60.3-value-product-and-selected-family.md): value-classified data binders now materialize canonical static values via `GenericInstantiation` and validated classifier fit; nested application retained, malformed category rejected. Semantic data matrix 45/45 and runtime currency fixture 1/1 passed. Selected-Family operational validation source-denied component fixture passed 1/1. Fresh isolated Ecom run (after value fix, before selected-Family fix) reaches execution; fails on Rational receiver identity, not commercial_units lowering (116.39s, peak RSS 1,272,758,272 bytes, zero registered tests). The same measure fixture precisely identifies Universe Rational vs measure Rational. Corrected nominal fingerprint authority (full stable declaration identity) with semantic model v2/query fingerprint ABI v6; focused identity 1/1, metadata export 12/12, metadata compatibility 27/27, source-denied measure integration 1/1 passed (expected output `15000`). Fresh isolated Universe built; shared artifact unchanged. Ecom not rerun after qualified fingerprint correction. T60.3 and T10.2 remain open pending Ecom registered tests and composed authority/inherited reflection respectively. No performance claim.

### T10.2/T60.3 — 2026-12-03 continuation

[Detailed implementation and evidence](evidence/2026-12-02-closed-recipe-reuse/t10.2-prefix-receiver-and-t60.3-qualified-ecom.md). Owner-routed nominal receiver authority over validated installed artifact prefix: inherited-reflection regression now 1/1 passed. Measure and component references passed follow-up; open proof and generic descriptor cases still fail. Ecom with qualified nominal fingerprints advances to executable validation, new first failure in fiscal static getter; no registered tests executed. Narrow specialized getter correction implemented, semantic 2/2 passed. Source-denied fixture initially passed publication/load but failed specialized Family `value` gateway dispatch; corrected gateway routing for `value` and `get()` and reran 1/1 passed (6.55s, output 20/20/true). Full Ecom not rerun after these changes. Composed trait proof authority remains open. No performance claim.

### T60.3 — Ecom authenticated qualification (2026-12-03)

[Evidence](evidence/2026-12-02-closed-recipe-reuse/t60.3-ecom-getter-qualification.md): fresh Universe 211/211 modules, Ecom executable publication/load passed after fiscal getter correction. Initial unpinned run exit 0 but zero registrations due to isolated framework source roots. Explicit scratch-only pins for verified locally built framework digests restored catalog: 81/84 selected, 3 filtered. Execution crashes before case reports (`<class audited> does not understand 'call(_)'`). Zero tests passed, one binary crash, exit 1. T60.3 still open; next isolate attribute constructor activation. Shared artifact unchanged; no performance comparison.

### Value-classified call-entry amendment — 2026-12-03

Status: IN_PROGRESS; completion: PARTIAL; verification: UNVERIFIED for call-entry values.

The stabilization handoff requires a value-classified parameter used in a method body to evaluate to its exact bound value. The focused `value_classified_parameters_remain_values_inside_generic_methods` test fails at `Amount<Currency::USD>(7).currency` with `no active runtime binding` for the impl-owned parameter. A compiler-product probe shows that the getter has a call-environment recipe with empty `bindings`. Constructor identity and a separate source-denied value-indexed forwarding test pass; neither exercises value-position access inside the callee.

Consultation found that `runtime_type_root_for_static_argument` discards `StaticArgument::Value`, covering-impl closure accepts only type bindings, and `RuntimeCallEnvironmentRecipe` plus call-entry materialization have no value lane. Amend call-entry projection to preserve semantic type and value domains separately, carry concrete durable values and deferred value parameters, translate declaration parameters to covering-impl parameters, and fail closed on missing or conflicting bindings. Include values in cache keys and reuse conditions. Extend portable call-environment encoding with tagged value forms, schema gating, validation, and source-denied materialization without changing older record layouts. Schema 30 is the handoff's unqualified format; a published stable V30 contract would require a new schema decision.

A separate runtime-specialization concern is unproven: metadata parameter interning omits value classifiers and may select a different parameter ID from the owning snapshot. Compare the selected IDs and covering map before changing that path. Do not infer classifiers from runtime classes.

Verification required: both currencies and jurisdiction branches in the focused getter test; direct and forwarded value parameters; distinct values; missing and conflicting bindings; portable round trips and rejection under older schemas. The broader source-denied `variant_construction_specializations_survive_artifact` test currently fails at runtime type membership before its reflection assertions. Its relationship to this amendment is unknown. Raw logs and machine/toolchain provenance for this stabilization are under `/tmp/telos-const-data-stabilization/`.
