# Ticket reconciliation notes — 2026-12-21

Reviewed the 113 tickets originally in `open/` and `planned/` against the current working tree (HEAD `dea6e4edb7eee824cfe90d1ce8b43204b7c5db9d`). The tree contained unrelated changes at review time. The review used source and existing records; no builds or tests were run. Historical evidence retains its original revision and scope.

The tickets carry the revised scope and remaining work. The notes below record questions, evidence limits and decisions for review. A proposed optimization without a measured benefit remains a proposal. The Phase A closure of T0157 uses its recorded qualification; Phase B remains a no-go until its stated gates are met.

## Review set 1

- T0155 (0) lang.variadic-generic-constructor-correctness.md — OPEN. The static RecordFields loop is explicitly rejected before lowering. Constructor and method application repairs are recorded above. Static iteration lowering and runtime coverage remain; inspect generic diagnostic deduplication separately. Uncertainty: Whether diagnostic cleanup is still needed requires a focused diagnostic census. Anchors: telos-semantic/src/checker/statement.rs:221; telos-semantic/tests/semantic/capabilities/iteration.rs::record_fields_static_iteration_fails_before_lowering_until_canonical_static_lane_exists
- T0050 (3) opt.artifact.io-and-validation-reuse.md — OPEN. Admission accepts borrowed slices, returns target identity/capabilities with the admitted set and can retain dependency projects for prior reuse. The path API still reads file bytes. Do not reimplement the old deep-clone fix. Audit repeated admission at callers and retained projection costs under current policy. Uncertainty: Remaining I/O and admission cost needs matched attribution; source inspection alone cannot establish a bottleneck. Anchors: telos-core/src/modules/package_executable.rs::admit_package_set_with_target, load_package_telosc_from_slices_impl, load_package_telosc_from_bytes
- T0012 (6) opt.bytecode.predicate-branch-fusion.md — OPEN. Runtime-only host-bool fusion and structural/source-free evidence are recorded in the implementation checkpoint. The remaining exit gate is matched release timing for comparison, induction, Float and Ecom workloads. Uncertainty: No new release evidence was run in this review. Anchors: telos-core/src/vm/runtime_intrinsic.rs::predicate_branch_fusion_host_bool_kernels_cover_fusible_catalog_and_large_int_slow_lane, predicate_branch_fusion_branch_only_and_composed_plans_record_physical_fusion
- T0071 (9) opt.call.bound-exact-call-fast-path.md — OPEN. Exact Family acquisition retains selector/access/origin and live dispatch-world behavior. BoundMethod uses a captured binding. Inspect the live exact-family hot path before proposing cache changes; preserve pattern-family and live replacement behavior. Uncertainty: Ecom representation frequency and lookup cost require a measured trace. Anchors: telos-core/src/vm/send.rs::acquire_exact_family_authority, activate_acquired_exact_family, activate_bound_method
- T0035 (12) opt.call.preparation-and-conformance-reuse.md — OPEN. Empty bindings and bounded all-Closed recipe reuse already exist. Template recipes still instantiate against the parent and constrained conformance has separate materialization. Restrict further work to measured repeated complete products with exact authority keys. Uncertainty: Frequency and benefit of remaining Template/constrained lanes are unmeasured here. Anchors: telos-core/src/vm/dispatch.rs::materialize_type_bindings_against, materialize_conformance_environment_against_in_world
- T0023 (15) opt.call.virtual-callable-capability.md — PLANNED. Existing exact Family and BoundMethod paths preserve distinct live and captured semantics. The virtual callable capability proposal remains unimplemented; establish the Ecom trace and escape/identity contract before authorization. Uncertainty: No evidence of an implemented virtual callable representation found in the inspected compiler/VM paths. Anchors: telos-core/src/vm/send.rs::acquire_exact_family_authority, activate_bound_method
- T0189 (18) opt.compile.archon.checked-body-send-facts-roundtrip.md — OPEN. ACQ-036 through ACQ-039 extend the original prototype with in-memory source attachment, typed frontier checks and query-boundary provider avoidance. The real Ecom shadow checks use copied producer authority. Durable completeness and independent receiving dependency authority remain separate gates. Uncertainty: Source-only fields and durable authority remain open under T0094/T0095; do not infer production reuse from shadow parity. Anchors: telos-semantic/src/artifact/export/checked_body_roundtrip.rs; telos-semantic/src/db/query.rs::try_acquire_callable_body_candidate
- T0157 (21) opt.compile.archon.exact-noop-root-check.md — CLOSED. Phase A live classifier and three Archon call sites verified against the recorded release and state matrix; Phase B explicitly no-go until independently admitted compiler-only publication has cost and hostile-cache evidence. Anchors: telos-core/src/incremental/engine.rs::probe_semantic_freshness; telos-core/src/toolchain/execute.rs::check_package_with_state_impl; archon/src/build.rs; telos-core/tests/incremental.rs::semantic_freshness_probe_respects_producer_families_and_admission. No new tests run.
- T0196 (24) opt.compile.archon.receiving-generation-dependency-reconstruction.md — PLANNED. The currentness validator checks live receiving authority; ACQ-038 shadow acquisition copies producer authority. Independent reconstruction of every receiving dependency remains the planned ACQ-042 work. Uncertainty: Whether each fingerprint-only family can be reconstructed without additional source products is unresolved. Anchors: telos-semantic/src/db/mod.rs:1254; telos-semantic/src/db/query.rs::try_acquire_detached_callable_body
- T0177 (27) opt.compile.archon.typed-check-prior-acquisition.md — OPEN. Typed prior acquisition has experimental evidence and default changed-source use remains gated by the recorded debug regression. Later detached acquisition proves a narrower provider boundary. Preserve exact-hit default and compare net cost before activation. Uncertainty: The recorded experiment does not establish positive end-to-end economics. Anchors: docs/workflow/plans/optimization/compiler/archon/analysis/selected-importer-and-prior-acquisition.md; telos-semantic/src/db/query.rs::try_acquire_callable_body_candidate
- T0039 (30) opt.compile.inference-and-proof-work.md — OPEN. Worklist and local provenance mechanisms exist. Investigate remaining repeated relation/projection/proof work using matched counters; keep proof terminals and exact dependencies intact. Uncertainty: No current matched hot-path profile establishes the remaining cost. Anchors: telos-semantic/src/checker/inference.rs::unify_terms, edge_worklist_quiescence_oracle_and_differential_parity; telos-semantic/src/db/query.rs::refresh_generic_conformance_root
- T0106 (33) opt.compile.package-dag-locality.md — OPEN. Sequential and parallel workers inject the production closure for each node; bounded jobs and dependency readiness exist. Evaluate closure size and a separate memory permit before changing receipt selection. Uncertainty: A memory budget and dependency-closure cost need measurement. Anchors: archon/src/scheduler.rs::library_prerequisites, WorkspaceBuildExecutor::compile_libraries
- T0090 (36) opt.compile.qualification-baseline.md — OPEN. Capture-local source revision attribution and runtime counters exist. Compilation qualification still needs matched workload manifests, phase boundaries and resource evidence. Use the counter definitions already published in this ticket. Uncertainty: No matched complete qualification set was executed in this review. Anchors: telos-semantic/src/metadata/stable_identity.rs::SourceRevisionReceipt; telos-core/src/vm/runtime_counters.rs::RuntimeIntrinsicCounters
- T0092 (39) opt.compile.source-syntax-summaries.md — OPEN. Body-free signature hashing is present, with source anchors where provenance requires them. The functions still hash AST syntax; their comments identify S7 summaries as future work. ACQ-007 is a separate source-identity improvement. Uncertainty: Portable declaration summaries and their change-classification contract remain unverified. Anchors: telos-semantic/src/db/fingerprint.rs::signature_direct_input_fingerprint, function_signature_direct_input_fingerprint
- T0147 (42) opt.data.cfg-product-joins.md — PLANNED. Existing virtual products and materialization do not establish general CFG product joins. Keep this proposal gated on representation and control-flow proof, including incoming bridges and alias liveness. Uncertainty: No general join implementation was identified in the inspected product planner. Anchors: telos-core/src/compiler/lib/product_opt.rs::ActiveVirtualProduct, emit_virtual_materialization
- T0072 (45) opt.data.component-field-access-specialization.md — OPEN. Logical component projection and represented-slot access are present. Slice A focused evidence is recorded in the ticket; Slice B requires workload evidence before further specialization. Uncertainty: Residual hot component traffic needs measurement. Anchors: telos-core/src/compiler/lib/product_opt.rs::emit_virtual_projection; telos-core/src/vm/data.rs::read_data_component_or_represented
- T0019 (48) opt.data.materialization-attribution.md — PLANNED. MaterializationReason describes planner rejection. The virtual materialization emitter exists, but its existence does not attribute runtime reconstruction causes. Keep the proposed cause taxonomy separate. Uncertainty: No complete cause-at-site/runtime-count report was identified in the inspected planner. Anchors: telos-core/src/compiler/lib/product_opt.rs::MaterializationReason, emit_virtual_materialization
- T0148 (51) opt.data.proven-native-slot-layout.md — PLANNED. Physical storage supports narrow lanes, while ordinary Int projection remains Value. Proof-authorized Int64 layout selection is a separate proposed optimization; preserve LargeInt semantics and GC masks. Uncertainty: Proof production and artifact admission for this layout remain to be established. Anchors: telos-core/src/modules/semantic_lowering.rs::project_slot_repr_type; telos-core/src/product/storage.rs::ProductStorage
- T0152 (54) opt.data.virtual-capture.md — PLANNED. CapturedBinding is rejected by the planner. A virtual capture ABI remains proposed and must preserve escaping and mutable upvalue semantics. Uncertainty: No multi-leaf capture ABI was identified in the inspected planner. Anchors: telos-core/src/compiler/lib/product_opt.rs::MaterializationReason, emit_virtual_projection
- T0077 (57) opt.heap.ecom-allocation-gc-pressure.md — OPEN. Small-arity construction and inline storage are recorded as landed. Separate allocation counts, collector time and physical memory before proposing collector changes. Uncertainty: Remaining Ecom allocation/GC attribution requires matched evidence. Anchors: telos-core/src/vm/data.rs::construct_data_value_from_slice; telos-core/src/product/storage.rs::ProductStorage; telos-core/src/vm/gc.rs::service_gc_safepoint
- T0154 (60) opt.incremental.source-revision-identity-reuse.md — OPEN. Capture-local reuse is implemented and focused debug evidence records the source-scan reduction. The receipt is verified at capture end and discarded on source changes. Broader regression/release qualification remains. Uncertainty: No release measurement was run for this review. Anchors: telos-semantic/src/metadata/stable_identity.rs::SourceRevisionReceipt; telos-semantic/src/incremental/format.rs::source_revision_receipt_preserves_graph_bytes_and_invalidates_between_captures
- T0016 (63) opt.proof.guaranteed-representation-proofs.md — OPEN. CanonicalDomain validation exists and rejects variable-representation Int guarantees. Entry guards require independent entry-slot evidence. Empty evidence at production callers leaves checked-entry optimization disabled. Uncertainty: A portable entry-domain certificate and its admission remain outstanding. Anchors: telos-core/src/vm/runtime_intrinsic.rs::materialize_runtime_intrinsic_entry_guards; telos-core/src/artifact/validate.rs
- T0054 (66) opt.proof.runtime-authority-composition.md — OPEN. Both functions now prefer composed ArtifactReceiverAuthority and retain a semantic_snapshots().next() fallback. Earlier text claiming only projection migrated is stale. Resolve remaining fallback authority and verify multi-package ordering before closure. Uncertainty: Whether fallback is legitimate for non-artifact callers needs an explicit caller census. Anchors: telos-core/src/typing/runtime_conformance.rs::reduce_associated_projection_runtime, check_runtime_conformance_constraint; telos-core/src/typing/registry.rs::artifact_receiver_authority
- T0076 (69) opt.runtime.dispatch-key-inline-cache-guard.md — OPEN. Dispatch-world capture and exact Family authority already preserve binding/access identity. The proposed key/guard must account for live replacement and captured generations. Verify actual cache behavior before changing representation. Uncertainty: No new measurement establishes key lookup as the remaining bottleneck. Anchors: telos-core/src/vm/send.rs::acquire_exact_family_authority, activate_acquired_exact_family; telos-core/src/vm/dispatch_world.rs
- T0067 (72) opt.runtime.ecom-attribution.md — OPEN. Intrinsic attempt/hit/miss, allocation and fusion counters exist. The ticket records matched baseline evidence. Callable representation and bilateral attribution still need an end-to-end Ecom report. Uncertainty: Counter coverage and matched release economics remain unverified here. Anchors: telos-core/src/vm/runtime_counters.rs::RuntimeIntrinsicCounters; telos-core/src/vm/send.rs::activate_bound_method
- T0014 (75) opt.runtime.intrinsic-micro-runs.md — PLANNED. Existing quickening/fusion overlays do not establish general micro-runs. Defer until execution-control and fusion acceptance are complete; preserve bounded safepoint service and portable bytecode. Uncertainty: No general micro-run implementation was identified in the inspected runtime. Anchors: telos-core/src/vm/runtime_intrinsic.rs::RuntimeIntrinsicExecutionLaneContract; telos-core/src/chunk.rs
- T0003 (78) opt.runtime.numeric-int-float-fast-paths.md — OPEN. Int and Float kernel lanes and source-free tests are recorded above. M6 performance qualification remains open; preserve complete-domain fallback and overflow promotion semantics. Uncertainty: No matched release performance gate was executed here. Anchors: telos-core/src/vm/runtime_intrinsic.rs::int_mul_fast_hit_executes_without_allocation_and_matches_exact_product, int_mul_overflow_promotes_directly_without_fallback_and_enforces_bit_limit
- T0043 (81) opt.runtime.observability-and-performance-qualification.md — OPEN. Runtime counters and scoped compile attribution are present. Final qualification still requires matched compilation, resource and package measurements with explicit timer boundaries. Uncertainty: Existing scoped evidence does not certify the complete release matrix. Anchors: telos-core/src/vm/runtime_counters.rs::dump_summary; telos-semantic/src/metadata/stable_identity.rs::SourceRevisionReceipt
- T0037 (84) opt.runtime.type-relations-and-membership.md — OPEN. A reusable metadata hierarchy and prefix-aware subtype path exist, with source tests for live edges and publications. General relation callers still require a census of authority and hierarchy construction. Uncertainty: The remaining whole-world cost must be measured on fixed local queries. Anchors: telos-core/src/typing/relation.rs::build_hierarchy, RuntimeMetadataHierarchy, subtype_with_hierarchy_prefix
- T0095 (87) opt.semantic.body-value-reuse.md — OPEN. ACQ-038/039 establish detached candidate validation and provider-boundary avoidance in focused tests. Real Ecom shadow installation uses producer dependency authority; independently reconstructed receiving authority and acquisition economics remain open. Uncertainty: No production persistence or speedup follows from the focused acquisition evidence. Anchors: telos-semantic/src/db/query.rs::try_acquire_callable_body_candidate, try_acquire_detached_callable_body
- T0137 (90) opt.semantic.candidate-pruning.md — OPEN. Production inherited-conformance discovery skips authenticated leaf traits before directional matching. Broader application and contextual-variant filtering remain to be developed. Check unresolved candidates and terminal outcomes before expanding the filter. The benefit of additional filtering remains unmeasured. Anchors: telos-semantic/src/impls.rs::query_target_filtered_controlled and inherited_discovery_prunes_only_authenticated_leaf_contracts.
- T0128 (93) opt.semantic.compact-query-id-dependency-graph.md — OPEN. QueryKey-based storage and deterministic ordering remain the source contract. Measure key and edge storage before introducing compact process-local IDs; portable identity stays stable. Uncertainty: No dominant memory cost has been established by this source review. Anchors: telos-semantic/src/db/scheduler.rs::QueryScheduler; telos-semantic/src/db/mod.rs::SemanticDbUndoJournal
- T0101 (96) opt.semantic.finite-grant-certification.md — OPEN. Grant publication checks cancellation, arithmetic, extent and budget before inserting the ledger entry. Focused failure and retry tests are present. Full probe/final identity and static-fuel certification remain separate. Uncertainty: Existing focused evidence does not establish all static evaluator and nested-path gates. Anchors: telos-semantic/src/checker/context.rs::grant_finite_iteration_steps, failed_grant_leaves_ledger_and_budget_unchanged_and_rejects_mismatched_extent; telos-semantic/src/checker/statement.rs
- T0132 (99) opt.semantic.inference-provenance-local-merge.md — OPEN. VarSlot owns provenance maps and union takes only the losing representative’s local maps. The original global-map rebuild finding is historical. Verify watcher deduplication, diagnostic parity and scaling before qualification. Uncertainty: No new scaling or release qualification was run. Anchors: telos-semantic/src/checker/inference.rs::unify_terms, bound_origins, bound_roles
- T0114 (102) opt.semantic.live-universe-revisions.md — OPEN. Live discovery and parsed/interface caches retain global state. SourceRevisionReceipt covers capture-local fingerprint reuse and does not provide a revisioned Universe source snapshot. Preserve immutable embedded/admitted paths. Uncertainty: A coherent source snapshot and root-isolation contract remain unimplemented in the inspected paths. Anchors: telos-modules/src/builtin.rs::GLOBAL_LIVE_TREE; telos-modules/src/builtin_interface.rs::BUILTIN_PARSED_CACHE, BUILTIN_INTERFACE_CACHE
- T0130 (105) opt.semantic.parallelism-prerequisites.md — PLANNED. QueryScheduler is a serial deterministic BTreeSet worklist. Package-level bounded parallelism exists independently. Compiler-internal workers remain deferred until locality and memory gates pass. Uncertainty: No compiler-internal worker implementation was identified. Anchors: telos-semantic/src/db/scheduler.rs::QueryScheduler; archon/src/scheduler.rs::WorkspaceBuildExecutor
- T0113 (108) opt.semantic.retained-session-delta-floor.md — OPEN. The retained session stages publication and has per-key database undo. Inspect actual map copies and persistent handles separately; scheduler snapshot alone does not establish retained-edit cost. Uncertainty: Dominant copied roots and RSS scaling require measured evidence. Anchors: telos-semantic/src/session.rs::update_candidate_with_budget_and_cancel_and_delta; telos-semantic/src/db/mod.rs::SemanticDbUndoJournal
- T0131 (111) opt.semantic.semantic-db-transaction-delta-journal.md — OPEN. Dirty membership uses first-touch undo; scheduler_mut still lazily clones the queue. The production caller census determines whether a scheduler delta change has measurable value. Avoid repeating the dirty-set conversion. Uncertainty: Production activation and scheduler mutation costs require separate confirmation. Anchors: telos-semantic/src/db/mod.rs::SemanticDbUndoJournal, clear_dirty_current, scheduler_mut; telos-semantic/src/db/scheduler.rs::QueryScheduler

## Review set 2

Source inspection only. No builds or tests were run. All 38 files retain their original directories. Scoped diff check and relative Markdown target existence checks passed. Existing focused evidence is historical and was not rerun.

## Classifications and remaining questions

### opt.artifact.executable-cache-decision — OPEN

Source inspection on 2026-12-21. telos-core/src/modules/compile.rs::ModuleLoweringCache and compile_analyzed_with_cache_and_options reuse ModuleLoweringSemantics by module and input fingerprint. The cache is retained in compile_session.rs. package_executable.rs has CheckClosure admission and resume.

Qualify the full fingerprint authority, actual lowering versus reuse counters, and cold/warm parity before an S13 persistence decision. No new executable cache is justified by source inspection.

### opt.bytecode.interpreter-frame-registerization — OPEN

Source inspection on 2026-12-21. telos-core/src/vm/dispatch.rs::run_until_inner still reads `let frame = *self.frames.last().unwrap()` after the service calls. Only the callable is hoisted under closure identity.

Stage A can narrow the read while retaining canonical IP. Stage B requires activation identity and observation-boundary evidence; optimized machine-copy cost remains unmeasured.

### opt.bytecode.runtime-input-quickening — OPEN

Source inspection on 2026-12-21. telos-core/src/vm/runtime_intrinsic.rs::RuntimeIntrinsicInputPlan and materialize_intrinsic_transform_plans keep producer plans separate from the proof pool. input_quickening_input_quickening_records_physical_execution_and_policy_denial asserts two dispatch iterations saved.

The source and recorded focused evidence cover runtime-local shapes and policy denial. The matched release performance gate in section 23 remains open. The live per-site producer plan is separate from the shared resolved proof.

### opt.call.exact-inline — PLANNED

Source inspection on 2026-12-21. telos-core/src/compiler/inliner.rs and compiler/lib/expr.rs::compile_inline_literal_block_call implement restricted existing inline paths. They do not establish general small-body inlining.

General exact-body authority, substitution, evaluation order and guarded fallback remain planned. Preserve source-free identity and resource limits before enabling the new lane.

### opt.call.statically-selected-direct-invoke — OPEN

Source inspection on 2026-12-21. telos-core/src/chunk.rs::ExecutableSemanticPool, ExecutableTraitInvocationSpec and AssociatedTargetCache already carry selected authority. vm/dispatch.rs::invoke_trait_selected is a selected activation seam.

Audit remaining per-call resolution and cache ownership before consolidating targets. Establish one pool/cache contract and preserve world invalidation and checked-call behavior.

### opt.compile.archon.checked-body-acquisition-economics — PLANNED

Source inspection on 2026-12-21. telos-semantic/src/db/query.rs::try_acquire_callable_body_candidate validates and publishes diagnostic candidates. Closed ACQ-039 records query-boundary provider avoidance and fallback.

No matched release acquisition/provider cost comparison is established. Split decode, reconstruction, relocation, validation and publication costs before production policy.

### opt.compile.archon.cross-process-candidate-transport — PLANNED

Source inspection on 2026-12-21. telos-semantic/src/db/query.rs::DetachedCallableBodyCandidate is process-local; the shadow qualifier seeds producer authority. Closed ACQ-039 covers the query boundary in-process.

A separate process transport and ordinary receiving-query proof remain gated on ACQ-040 and ACQ-042. Shadow probes do not satisfy transport acceptance.

### opt.compile.archon.portable-checked-body-candidate-payload — PLANNED

Source inspection on 2026-12-21. telos-semantic/src/db/query.rs::DetachedCallableBodyCandidate retains an Arc<CallableAnalysis>. artifact/export/checked_body_roundtrip.rs reconstructs selected values into a fresh TypeStore for diagnostics.

The roundtrip is not a bounded portable candidate payload with complete typed frontier authority. Keep malformed and unsupported forms fail-closed; transport remains a separate gate.

### opt.compile.archon.reconstructed-checked-body-acquisition — OPEN

Source inspection on 2026-12-21. telos-semantic/src/db/query.rs::try_acquire_callable_body_candidate validates the reconstructed product and publishes through the shared authority. qualify_reconstructed_callable_body_in_shadow_receiver uses a fresh TypeStore but seeds the receiving database from producer dependency authority. Closed ACQ-039 proves provider avoidance for the process-local query path.

The reconstructed value has not been shown to satisfy an ordinary receiving query with independently reconstructed dependency products. Keep shadow qualification separate from that gate and ACQ-040/041/043 transport and economics.

### opt.compile.final-qualification — OPEN

Source inspection on 2026-12-21. telos-core/src/modules/compile.rs::ModuleLoweringCache and telos-semantic/src/incremental/green.rs::IncrementalRevision supply distinct reuse layers. Neither establishes integrated release speedup.

Keep the gate open until matched clean/edit runs, byte parity and resource measurements cover the integrated configuration.

### opt.compile.lazy-semantic-import — PLANNED

Source inspection on 2026-12-21. telos-core/src/modules/package_executable.rs::CheckClosure::admit and resume already validate and resume package state. This does not establish demand-driven semantic materialization.

Profile loader stages before choosing a bounded product family. Preserve mandatory validation and negative authority on demand.

### opt.compile.pre-provider-query-gates — OPEN

Source inspection on 2026-12-21. telos-semantic/src/incremental/green.rs::IncrementalRevision::try_mark_green separates green validation from provider execution. db/query.rs::query_bootstrap_callable_signature_with_baseline_fingerprint is an existing pre-provider seam.

Inventory actual producers for shells, signatures, fields and definitions; require counters at producer boundaries and cold/warm parity for body and authority edits.

### opt.compile.remaining-hotspots-and-deferrals — OPEN

Source inspection on 2026-12-21. telos-semantic/src/incremental/green.rs::IncrementalRevision exposes providers_executed, green_without_provider and early_cutoff. telos-core/src/modules/compile.rs has separate lowering reuse.

Promote only a measured remaining hotspot after the prerequisite locality gates. The counters do not alone establish end-to-end savings.

### opt.compile.static-evaluation-reuse-and-cost — OPEN

Source inspection on 2026-12-21. telos-semantic/src/static_eval/machine.rs::StaticApplicationMemoKey, StaticCallKey and replay_memo_cost implement existing metered memoization. take_application_memo and with_application_memo expose transfer helpers.

Verify actual cross-root callers and compatible value-store/authority lifetimes before extending reuse. Separate replayed semantic cost from physical execution and release timing.

### opt.data.collections-text-and-iterator-allocation — OPEN

Source inspection on 2026-12-21. telos-core/src/heap/mod.rs contains product and collection allocation paths; vm/runtime_counters.rs::StringPrimitiveCounters and ProductCounters expose scoped observations. Existing borrowed string work has its own closed owner.

Profile remaining collection construction, hash traversal and iterator allocation by operation. Preserve rooted values across reentry; no blanket removal of argument buffers.

### opt.data.inlined-call-scalarization — PLANNED

Source inspection on 2026-12-21. telos-core/src/compiler/lib/product_opt.rs::VirtualShapePlan and ProductPlanner implement local virtual product planning. compiler/inliner.rs covers sacred selectors only.

Cross-inline-boundary virtual receiver/argument propagation depends on general exact inlining and its authority. No general scalarization across calls is established.

### opt.data.materialized-nested-flattening — PLANNED

Source inspection on 2026-12-21. telos-core/src/compiler/lib/product_opt.rs::VirtualShapePlan::subshape_for_path describes virtual nested products. heap/data.rs::DataObject and heap/record.rs::RecordObject remain materialized payload owners.

Virtual shape traversal does not establish one backing store for nested materialized products. Descriptor, identity, GC and reflection design remain planned.

### opt.data.static-folding — PLANNED

Source inspection on 2026-12-21. telos-core/src/modules/semantic_lowering.rs::project_static_constants and static_data_argument_mapping project existing static values and component identity. This is distinct from folding arbitrary proven calls in the compiler.

Define eligibility and source-free fallback for construction, calls and projections before implementation; preserve static resource and identity semantics.

### opt.data.virtual-structural-ops — PLANNED

Source inspection on 2026-12-21. telos-core/src/compiler/lib/product_opt.rs::emit_virtual_projection and emit_virtual_materialization handle existing virtual products. General representation-independent equality/hash observation is a separate planned consumer.

Require exact type and operation authority, mixed-representation behavior and materialization fallback before adding structural operations.

### opt.heap.guest-allocation-and-collection — OPEN

Source inspection on 2026-12-21. telos-core/src/heap/mod.rs::estimated_object_bytes, refresh_live_estimated_bytes, insert and collect provide partial estimates and full refresh. Mutable payload growth is not generally continuously accounted.

Retain existing estimator coverage and audit capacity changes and shared backing. Byte-sensitive pressure and hard limits require mutation accounting and safe safepoint service.

### opt.product.arena-inline-payload — PLANNED

Source inspection on 2026-12-21. telos-core/src/heap/object.rs::Object has inline Tuple and boxed Record/Data. Its compile-time size bound is at most 48 bytes. heap/mod.rs::alloc_data and alloc_record construct the boxes.

The planned conversion must preserve the whole-arena bound. Measure actual layout and allocation removal independently for each variant; no conversion has been established.

### opt.proof.numeric-range — PLANNED

Source inspection on 2026-12-21. telos-core/src/primitive/number.rs::BorrowedInt distinguishes immediate and heap-backed exact integers. product_opt.rs plans virtual shapes, but an Int semantic type alone supplies no bounded physical proof.

A shared conservative range/representation lattice remains planned. Gate storage narrowing and guard removal on physical proof, including overflow and joins.

### opt.runtime.borrowed-bigint-native-operands — OPEN

BorrowedInt and borrowed_int_arithmetic already cover exact comparison and add/subtract/multiply. Remaining owned int helpers and measured residual cost need review.

### opt.runtime.dispatch-route-and-family-execution — OPEN

Source inspection on 2026-12-21. telos-core/src/vm/dispatch.rs::select_route_plan and invoke_trait_selected implement route selection and selected activation. Existing route-plan prevalidation has a closed owner.

Measure remaining Family witness/environment composition and repeated preparation separately; preserve live world and admission checks.

### opt.runtime.interpreter-safepoints-and-execution-control — OPEN

Source inspection on 2026-12-21. telos-core/src/vm/dispatch.rs::run_until_inner calls check_execution_control and service_gc_safepoint before each logical dispatch. runtime_intrinsic.rs::intrinsic_batching_allowed gates short physical batches.

Existing batching does not by itself establish a general polling fast path. Qualify bounded cancellation, GC and reactor service and canonical frame state before changing cadence.

### opt.runtime.metadata-arena-resource-policy — OPEN

Source inspection on 2026-12-21. telos-core/src/typing/conformance_environment.rs interns shared Arc payloads for environment and existential evidence; typing/environment.rs and overlay.rs retain ID-indexed entries. Existing hits avoid new entries.

A uniform reservation/byte-cap policy across these arenas and atomic overlay publication remains open. Account shared payloads once and preserve stable IDs on failure.

### opt.runtime.numeric-native-boundaries-and-value-operations — OPEN

Source inspection on 2026-12-21. telos-core/src/primitive/number.rs::BorrowedInt and borrowed_int_arithmetic cover exact integer comparison and arithmetic; primitive/int.rs retains owned conversion helpers. vm/send.rs may require owned arguments across reentry.

Credit the landed borrowed kernel. Measure remaining native/value paths before changing them; preserve numeric hash/equality and root safety.

### opt.runtime.protocol-kernel-specialization — OPEN

Source inspection on 2026-12-21. telos-core/src/vm/runtime_intrinsic.rs implements runtime intrinsic plans and guarded input acquisition. Existing scalar kernels are not proof of general iterator or hash/equality protocol specialization.

Specify exact protocol authority and mutation/state behavior; qualify iterator, range and keyed-collection lanes separately.

### opt.runtime.typed-scalar-locals — PLANNED

Source inspection on 2026-12-21. telos-core/src/compiler/lib/product_opt.rs::ActiveVirtualProduct uses virtual product planning with ordinary VM locals. heap/object.rs and value.rs retain universal Value boundaries.

Typed physical local lanes remain planned. Require numeric proof, frame/root-map design and conversion measurements before activation.

### opt.semantic.callable-body-evidence — OPEN

Source inspection on 2026-12-21. telos-semantic/src/db/query.rs::DetachedCallableBodyCandidate and try_acquire_callable_body_candidate capture and validate typed observations; ACQ-039 records provider-boundary fallback. trait_dispatch.rs supplies bucket fingerprints.

Cross-process evidence remains separate from process-local acquisition. Complete receiving authority and portability before claiming persistent CallableBody reuse.

### opt.semantic.candidate-transaction — PLANNED

Source inspection on 2026-12-21. telos-semantic/src/checker/context.rs::run_candidate_probe and checker/inference.rs::InferenceCoordinator::fork still detach coordinator state. types/row_solver.rs has a rollback journal for row transactions.

A row journal is not a whole-coordinator transaction. Inventory all mutable state, bound nested rollback and preserve winner publication before replacing forks.

### opt.semantic.coverage-gadt-row-budget-scaling — OPEN

Source inspection on 2026-12-21. telos-semantic/src/checker/coverage/usefulness.rs::PlainEnumResidual and charge_search_work already bound and specialize part of coverage; inhabitation.rs charges steps and SCC iterations. types/row_solver.rs retains transactional solving.

Qualify attribution and resource terminals across wide enums, GADT and row stress cases. Keep row algorithm ownership with its dedicated tickets.

### opt.semantic.goal-memoization — OPEN

Source inspection on 2026-12-21. telos-semantic/src/types/relation.rs::ScopedRelationCache admits definitive outcomes; checker/context.rs holds the scoped cache and replays exact observations. The relation cache hit-path slice has recorded structural evidence.

Cross-context sharing still requires collision-resolved immutable authority, bounded retention and dependency replay. No release gain follows from hit-path source changes alone.

### opt.semantic.inference-relation-projection-proof-work — OPEN

Source inspection on 2026-12-21. telos-semantic/src/checker/inference.rs::solve_with_control and types/relation.rs::ScopedRelationCache are existing resource-aware owners. types/substitution.rs distinguishes metered traversal from summary fast paths.

Verify the integration contract across inference, relation, projection and proof terminal outcomes; preserve the root budget and local limits when adding reuse.

### opt.semantic.open-world-candidate-buckets — OPEN

Source inspection on 2026-12-21. telos-semantic/src/trait_dispatch.rs::TraitDispatchBucketKey and bucket_fingerprint implement partitioned candidate authority; db/key.rs::TraitDispatchBucket and db/query.rs record bucket dependencies. Guarded selector observation is documented in the existing ticket.

Candidate buckets are partially implemented. Audit unresolved and fallback heads, negative name/import lookups and guard changes before claiming open-world completeness.

### opt.semantic.probe-local-semantic-reuse — OPEN

Source inspection on 2026-12-21. telos-semantic/src/checker/context.rs holds a scoped relation cache and query_generic_conformance_proof_cached; types/substitution.rs has per-rewrite memoization. The existing exact reuse slice records dependency replay.

Broader call/inference, coverage and transfer reuse need exact flow/authority keys and changing-input tests. Measure saved scanner work without caching whole expressions.

### opt.semantic.row-streaming-diff — OPEN

Source inspection on 2026-12-21. telos-semantic/src/types/row_solver.rs::unify_shape_with_control normalizes both terms, merges sorted fields and clones equations and unmatched fields. The row solver already journals changes.

Reduce measured temporary copies only with transaction and diagnostic order preserved. Streamed solving must not alter rollback, budget or Symbol/String key identity.

### opt.semantic.substitution-deps — OPEN

Source inspection on 2026-12-21. telos-semantic/src/types/store.rs::free_type_deps and types/substitution.rs::apply_with_arena_memo implement closed/disjoint skipping. Metered control deliberately uses Unknown to preserve traversal accounting. types/specialization.rs::specialize_receiver_to_owner is the owner-relative seam.

Keep unsupported summaries conservative and preserve checked validation. Qualify compatible rewrite sessions and authority-qualified receiver specialization separately.

## Decision requiring care

ACQ-038 has reconstructed shadow publication and ACQ-039 has process-local query-boundary provider avoidance. Whether to close ACQ-038 depends on whether its original objective is limited to shadow publication. I retained OPEN / PARTIAL because the reconstructed shadow path seeds producer dependency authority and does not demonstrate an ordinary receiving query with independently reconstructed dependencies. ACQ-040/041/043 own payload, transport and economics.

Runtime input quickening has historical structural and source-free parity evidence but its ticket explicitly retains a release performance gate. I retained OPEN. No current release result was established.

## Review set 3

Scope: frozen manifest indices 2, 5, 8, ... 110. Source inspection and prior records only. No tests or builds were run. The live-tree reconciliation at the top of each ticket identifies current evidence and remaining work. Earlier plans and results remain labeled historical.

## Lifecycle changes

- T0135 opt.compile.pre-provider-reuse → open. The diagnostic acquisition path exists in db/query.rs, but its opt-in targets and open-world session-only policy leave general provider-free serving unqualified.
- T0102 opt.compile.scheduler-delta-journal → planned. scheduler_mut still snapshots the whole queue and the repository source census found only transaction-test callers. Question: is a production transactional caller expected, or should this remain deferred?
- T0062 opt.heap.guest-heap-mutation-byte-ledger → planned. refresh_live_estimated_bytes still scans the heap and check_execution_control refreshes every 256 steps. Question: which capacity-changing mutation APIs can be brought under exact accounting first?
- T0055 opt.runtime.dispatch-world-batched-publication → planned. with_recaptured_class clones one map and publish_dispatch_class publishes one class. Question: which installation boundary is proven unobservable to guest code and reentrant operations?
- T0110 opt.semantic.lexical-symbol-index → planned. resolve_local_in reverse-scans and upvalue/mutable capture resolution repeats the search. Question: do representative large scopes justify a symbol index after small-function costs?

## Remaining classifications

- opt.artifact.installation-and-runtime-projection.md — OPEN. typing/registry.rs::ArtifactReceiverAuthority routes nominal owners; vm/dispatch_world.rs::with_recaptured_class still clones the class map. Inventory snapshot_for_pool and semantic_snapshots consumers by table and owner; compare retained backing after source-denied installation. Count recaptures and copied rows separately from decode, validation and initialization.
- opt.bytecode.lowering-and-executable-footprint.md — OPEN. chunk.rs::add_instruction now uses cache_site_for_ip and sparse invoke_sites/global_caches. scope.rs::resolve_local_in still scans; add_constant still appends. Compare constant identities and overflow, closure capture and source spans before changing lowering. Profile slot probes and constant duplication on large and small functions; the sparse cache mapping has its own closed evidence.
- opt.bytecode.store-pop-fusion.md — PLANNED. bytecode.rs::Bytecode contains SetLocal and Pop; the portable instruction manifest has no SetLocalPop entry. Record dynamic SetLocal/Pop pair frequency. If justified, verify stack and local error ordering, portable opcode round trips, jump targets and exact dispatch counts.
- opt.call.higher-order-callable-specialization.md — OPEN. telos-semantic/src/advisory/shape.rs::ValueShape::BlockSite and workspace.rs::higher_order_call expose bounded callback targets. compiler/lib/expr.rs::compile_inline_literal_block_call handles literal blocks. Verify escaped captures, unions exceeding the target bound, recursive callbacks and dynamic fallback. Measure adapter and dispatch removal for proven literal and passed block targets separately.
- opt.call.unboxed-product-abi.md — PLANNED. compiler/lib/product_opt.rs::emit_virtual_materialization reconstructs whole products at the ordinary call boundary. Measure residual non-inlined exact calls after scalar replacement. Verify leaf layout, GC rooting, generic and intercepted fallback and source-free bridge parity.
- opt.compile.archon.checked-body-eligibility-and-production-policy.md — PLANNED. telos-semantic/src/db/query.rs::checked_body_acquisition_enabled is opt-in; selected_checked_body_acquisition_target names three diagnostic targets. Require a written per-family eligibility and invalidation policy, bounded payload compatibility, eviction and fallback. Compare validated acquisition cost with provider execution before enabling defaults.
- opt.compile.archon.dependency-change-classification.md — OPEN. telos-semantic/src/db/query.rs::try_acquire_callable_body_candidate validates observations; artifact/export/checked_body_frontier.rs checks portable keys and completeness. Exercise implementation-only, interface and topology edits with independently validated current closure. Compare relocated products and executable bytes against cold compilation.
- opt.compile.archon.portable-dependency-frontier.md — OPEN. telos-semantic/src/artifact/export/checked_body_frontier.rs defines CheckedBodyDependencyFrontier and relocation; checked_body_roundtrip.rs validates source attachment. Extend typed frontier family audits and reject missing, changed, duplicate or unsupported observations. Reconstruct against source-denied receiving generations before enabling acquisition.
- opt.compile.archon.source-native-callable-binding-relocation.md — OPEN. telos-semantic/src/artifact/export/checked_body_roundtrip.rs holds SourceAttachmentReceipt; artifact/import.rs::import_checked_body_probe_records reconstructs binding records. Verify exact source bytes, source sites and callable-local binding/expression relocation across independent generations. Reject stale producer/schema receipts and missing source-only attachments.
- opt.compile.incremental-query-locality.md — OPEN. telos-semantic/src/incremental/green.rs::try_mark_green distinguishes value availability; db/query.rs::try_acquire_callable_body_candidate validates candidates. Compare provider entries, evidence-only green and served values on no-op, edit and revert. Include corrupt/missing values and source-denied execution in the qualification matrix.
- opt.compile.package-build-scheduling-and-incrementality.md — OPEN. telos-core/src/modules/package_image.rs::PackageSemanticSessionSeed and telos-semantic/src/session.rs support retained package state; db/query.rs has opt-in checked-body acquisition. Compare cold and incremental package DAG results and artifact bytes after dependency changes and reversion. Measure ready-queue scheduling, worker memory and independent dependency validation.
- opt.compile.pre-provider-reuse.md — OPEN. telos-semantic/src/db/query.rs::try_acquire_detached_callable_body implements a diagnostic acquisition path; incremental/policy.rs keeps open-world kinds session-only. Separate actual provider entries from green evidence; test missing, corrupt, stale and source-denied inputs. Publish eligible denominators, served values and validation/decode costs before changing defaults.
- opt.compile.scheduler-delta-journal.md — PLANNED. telos-semantic/src/db/mod.rs::scheduler_mut clones the scheduler on first transactional access. Its callers found under telos-semantic/src are transaction tests. Census transactional scheduler callers outside tests. If activated, compare enqueue/pop/clear rollback to a snapshot oracle and count copied entries for one mutation in a large queue.
- opt.data.alias-propagation.md — PLANNED. compiler/lib/product_opt.rs::ActiveVirtualProduct owns virtual slots; decide_product_optimization rejects unsupported candidate uses. After attribution, test direct aliases and nested subproduct aliases across scope exit and branches. Preserve root materialization decisions and avoid allocating solely for an alias copy.
- opt.data.compact-immutable-values.md — OPEN. telos-core/src/product/storage.rs::ProductStorage::new uses two inline words and a heap buffer above that limit. compiler/lib/product_opt.rs handles virtual materialization. Attribute Money, DiscountPolicy and Rate by construction and materialization reason. Compare residual word lengths and allocation counts before deciding on compact one-field Data.
- opt.data.lazy-materialization.md — PLANNED. compiler/lib/product_opt.rs::emit_virtual_materialization reconstructs products for whole-value uses. Measure repeated whole-value uses first. Verify delayed materialization and reuse across branches and loops with identity, GC and dominance checks.
- opt.data.mutable-local-scalarization.md — PLANNED. compiler/lib/product_opt.rs::decide_product_optimization rejects reassigned bindings. Exercise loop-carried reassignments, overlapping leaf updates and whole-value escape. Compare canonical binding replacement and exact observable values before enabling leaf updates.
- opt.data.typed-collection-layout.md — PLANNED. telos-core/src/product/storage.rs implements per-product storage; it supplies no homogeneous collection layout. Measure homogeneous collection workloads and representation costs. Verify mutation, mixed elements, GC tracing and source-free fallback for unsupported element types.
- opt.frontend.tokenization-and-parser-locality.md — OPEN. telos-ast/src/parser.rs::bump and eat advance without cloning; lexer.rs::next still retains significant-token information. Count remaining lookahead and token/AST scans separately from cursor advancement. Compare parser output and diagnostics on nested ambiguous forms and measure large/small inputs.
- opt.heap.guest-heap-mutation-byte-ledger.md — PLANNED. telos-core/src/heap/mod.rs::refresh_live_estimated_bytes scans objects; vm/api.rs::check_execution_control still refreshes every 256 steps. Inventory capacity-changing mutations and compare deltas to full recomputation after growth, shrink, failure and GC. Remove periodic scans only after the ledger remains exact under shared storage.
- opt.product.small-word-arena-storage.md — PLANNED. telos-core/src/product/storage.rs::ProductStorage::new inlines at most two words; heap/object.rs asserts Object size <= 48. Measure Object and candidate carrier sizes plus real word-length distribution. Reject any arm that widens the arena slot; verify GC, equality and source-free parity.
- opt.proof.optimization-facts.md — PLANNED. compiler/lib/product_opt.rs::VirtualShapePlan and ActiveVirtualProduct already carry local shape information; they do not establish a portable optimization-fact contract. Identify semantic owners for product and call projections, their identity and invalidation rules. Exercise unknown and stale facts and portable round trips without serializing VM handles.
- opt.runtime.complete-domain-largeint-lanes.md — OPEN. telos-core/src/vm/runtime_intrinsic.rs::execute_complete_int_lane handles complete-domain execution; modules/semantic_lowering.rs selects CompleteSemanticDomain. Retain selected Int add/sub/mul and comparison correctness and source-free evidence. Measure immediate and mixed/LargeInt release lanes separately, including overflow and normalization.
- opt.runtime.dispatch-world-batched-publication.md — PLANNED. telos-core/src/vm/dispatch_world.rs::with_recaptured_class clones the map and publish_dispatch_class publishes one class. Identify the installation boundary where intermediate worlds are unobservable. Count map copies and compare serial rows, old captures, reentrant mutation and rollback.
- opt.runtime.interpreter-tiering-and-jit-readiness.md — PLANNED. telos-core/src/vm/runtime_intrinsic.rs::intrinsic_batching_allowed provides guarded interpreter batching. Profile post-Tier-1 dispatch and call activation, callable hotness and guard stability. Estimate amortization before any native-tier experiment.
- opt.runtime.metadata-memory-and-resource-lifetime.md — OPEN. telos-core/src/typing/environment.rs::RuntimeTypeEnvironmentRegistry and conformance_environment.rs registries allocate IDs with checked conversion followed by expect; overlay.rs exposes bytes_used. Account for retained canonical registry and overlay growth, including checked allocation failure. Measure retained bytes after repeated specializations; establish a lifetime policy before reclaiming IDs.
- opt.runtime.numeric-operator-specialization.md — OPEN. telos-core/src/vm/runtime_intrinsic.rs::resolve_runtime_intrinsic and execute_complete_int_lane share numeric authority; semantic_lowering.rs selects execution lanes. Measure selected numeric operations in release separately from Ecom and source-free correctness. Compare fast hits, complete-domain misses, dispatch counts and timing under identical workloads.
- opt.runtime.safepoint-polling-fast-path.md — OPEN. telos-core/src/vm/api.rs::check_execution_control and vm/runtime_intrinsic.rs::intrinsic_batching_allowed retain exact service boundaries. Measure quiet reactor wake latency and throughput with idle, worker and pollable sources. Preserve exact step/deadline and GC-stress behavior and race coverage.
- opt.runtime.typing-authority.md — OPEN. telos-core/src/typing/registry.rs::ArtifactReceiverAuthority routes nominal owners; runtime_conformance.rs::reduce_associated_projection_runtime and check_runtime_conformance_constraint still fall back to semantic_snapshots().next(). Route associated projection and conformance checks through the owning admitted authority. Exercise source-denied inherited generic and trait proofs across multiple pools, including conflicting unrelated owners.
- opt.semantic.candidate-index.md — OPEN. telos-semantic/src/impls.rs::ConformanceIndex shares a parent overlay; trait_dispatch.rs::resolve_trait_candidates uses discovery indexes. Compare indexed and reference candidate sets for exact, generic, inherited and empty buckets. Test additions/removals and persistence invalidation with unrelated populations held independently variable.
- opt.semantic.cfg-worklist-loop-fixed-point-analysis.md — OPEN. telos-semantic/src/checker/flow/worklist.rs::solve_graph_with_transfers and graph.rs::ExecutableFlowAttachment exist; loop header solving still invokes probe_iteration. Connect graph transfers to production loop analysis without whole-source probe replay. Compare scanner-shaped loops, control exits and retained/cold publication, including cancellation.
- opt.semantic.cross-process-body-proof-persistence.md — OPEN. telos-semantic/src/canonical_image.rs::canonical_query_persistence and incremental/policy.rs keep open-world query kinds session-only. Inventory every observed dependency and reject nonportable evidence before promotion. Test changed and previously empty candidate sets, producer mismatch and relocation against cold results.
- opt.semantic.inference-edge-worklist.md — OPEN. telos-semantic/src/checker/inference.rs::enqueue_outgoing_edges, enqueue_incoming_edges and propagate_subtype_edges implement directional scheduling. Check directional scheduling across representative merges, forks and rollback against the reference solver. Measure disconnected graph visits and release scaling with terminal parity.
- opt.semantic.lexical-symbol-index.md — PLANNED. telos-core/src/compiler/lib/scope.rs::resolve_local_in reverse-scans active locals; resolve_upvalue_in and resolve_captured_mutable repeat searches. Measure active slots and reference depth first. If indexing is justified, maintain symbol-to-slot stacks on declaration and scope exit and compare shadowing, captures and emitted bytecode.
- opt.semantic.package-correctness-blockers.md — OPEN. telos-core/src/modules/semantic_lowering.rs and telos-core/src/typing/runtime_conformance.rs remain relevant to source-denied execution. The recorded focused gates distinguish nominal receiver and static getter fixes. Recheck the source-denied open-proof resolver and static descriptor value cases individually. Record current first failures and distinguish historical focused passes from fresh package qualification.
- opt.semantic.remaining-budget-coverage.md — OPEN. telos-semantic/src/checker/coverage/usefulness.rs uses CheckerControl and charge_search_work; db/budget.rs owns budget dimensions. Map each budget dimension to owner, charge, reset and terminal propagation. Exercise wide GADT/row and coverage searches under tiny limits and cancellation without changing semantic acceptance.
- opt.semantic.scaling-regression-and-qualification.md — OPEN. telos-semantic/src/checker/flow/worklist.rs and checker/inference.rs have scoped worklist implementations; qualification records remain under the optimization program. Run the scanner-shaped fixture under normal policy and compare cold/retained results, resource terminals and scaling counters. Preserve hard-authority bypass checks and record release evidence separately.
