# IASR findings

No verified findings yet. Record claim IDs, classification, revision-pinned sources or measurement evidence, assumptions, limitations and confidence here; link detailed studies rather than duplicating them.

## 2026-12-08 — IASR-R001 checkpoint

- IASR-F001 — EXTERNAL-CONFIRMED: LLVM SROA partitions analyzable entry-block stack allocations by access intervals and promotes eligible storage to SSA; it is not general heap escape analysis.
- IASR-F002 — EXTERNAL-CONFIRMED: SROA uses deduplicated candidate/refinement worklists, batched deletion and promotion, and distinct CFG-preservation policies. mem2reg tries trivial cases before pruned SSA.
- IASR-F003 — SOURCE-CONFIRMED: live Telos product_opt.rs already defines virtual product shapes, leaf frame slots, eligibility decisions, projection and materialization. A second local scalarization subsystem would duplicate existing machinery.
- IASR-F004 — SOURCE-CONFIRMED: planner rejects mutable/reassigned bindings and certain repeated whole uses; nested subshape projections can rematerialize. Existing planned T0145/T0025/T0026/T0019 address related extensions.
- IASR-F005 — DERIVED: logical component paths can often replace LLVM's byte-interval machinery for transparent immutable products. Native parity still depends on physical leaf representation, frame/dispatch overhead and ownership.

Evidence, source anchors and limitations: [LLVM SROA dossier](01-literature/llvm-sroa.md). No measured findings.

## 2026-12-08 — IASR-R002/R003 checkpoint

- IASR-F006 — EXTERNAL-CONFIRMED: GHC CPR encodes arity-sensitive constructed result facts, with compact flat constructor and unknown states; joins lose precision on incompatible constructors or arities.
- IASR-F007 — EXTERNAL-CONFIRMED: recursive binding groups iterate CPR signatures to stability; nested result facts require appropriate field evaluation guarantees, with constructor arity and recursion restrictions.
- IASR-F008 — EXTERNAL-CONFIRMED: worker/wrapper composes input demand and output CPR into internal representation entries, then simplification can cancel reconstruction; NOINLINE does not imply OPAQUE.
- IASR-F009 — OBSERVED IR: local GHC 9.14.1 paired Core probe showed unboxed result transit with CPR and boxed P with CPR disabled, including recursive workers; lazy fields remained lifted and opaque producer retained canonical result. Pinned source is GHC 9.12.2, not this binary. No runtime measurements.
- IASR-F010 — DERIVED: Telos needs distinct producer result facts and consumer representation demand; an out-of-line specialized result ABI could complement T0026, but owning interfaces and actual ABI constraints require source audit. Avoid a second competing virtual-product system.

Evidence: [CPR](01-literature/ghc-constructed-product-result.md), [worker/wrapper](01-literature/ghc-worker-wrapper.md), [Core probe](05-experiments/ghc-cpr-core-probe.md).

## 2026-12-08 — IASR-R004 checkpoint

- IASR-F011 — EXTERNAL-CONFIRMED: Swift SIL SROA decomposes typed struct/tuple stack storage by logical fields, preserves qualifiers and lexical/dynamic lifetime flags, rejects unknown uses and skips unprofitable whole-only traffic. It is distinct from ownership-aware mem2reg.
- IASR-F012 — EXTERNAL-CONFIRMED: Swift mem2reg models ownership and storage validity separately, promotes via local sweep or block arguments, and repairs lifetimes. PredictableMemOpt uses demanded subelement bitsets and available-value provenance with conflict masking and full-availability requirements for takes.
- IASR-F013 — EXTERNAL-CONFIRMED: OSSA distinguishes borrowed projection from consuming destructure; unused owned fields still have cleanup obligations. Swift ARC rules cannot be directly assumed for Telos GC.
- IASR-F014 — OBSERVED IR: local Apple Swift 6.3.2 probe showed local/nested aggregate elimination, one-field join and scalar loop-carried state; borrowed read without retain versus owned reference return with one retain. Non-inlined typed Point call lowered to a two-i64 result without heap construction. Pinned source is 6.2.3; no runtime timings.
- IASR-F015 — SOURCE-CONFIRMED: Telos Value is a 16-byte Copy representation; existing virtual leaves reserve contiguous Value slots, emit SetLocal/Pop and GetLocal, and scratch reservation modifies stack/upvalue state. ProductStorage <=2 words is inline within its storage representation. No Swift-style retain inferred from Value copying.
- IASR-F016 — DERIVED: aggregate elimination alone leaves uniform slot traffic and dispatch costs; typed locals, direct leaf transport, lifetime/root verification and demand-aware joins should be evaluated jointly. No new implementation architecture ratified.

Evidence: [Swift dossier](01-literature/swift-aggregate-optimization.md), [IR probe](05-experiments/swift-aggregate-ir-probe.md).

## 2026-12-08 — IASR-R005 checkpoint

- IASR-F017 — EXTERNAL-CONFIRMED: Flambda2 continuation unboxing records recursive shape decisions and edge-indexed argument recipes, relates original parameter to new constituents in the typing environment, and prunes unused parameters while preserving computation dependencies.
- IASR-F018 — EXTERNAL-CONFIRMED: nonrecursive decisions filter on known uses and direct availability; recursive handlers defer edge completion and restrict general variant/closure decomposition. Escaping exception handlers and ordinary return continuations are excluded.
- IASR-F019 — EXTERNAL-CONFIRMED: annotated callable unboxing creates a specialized internal function with constituent arities and a canonical boxed wrapper in closure conversion.
- IASR-F020 — EXTERNAL-CONFIRMED: Reaper uses points-to/use relations and call-witness constraints to distinguish full unboxing from representation change, with a configurable used-field budget.
- IASR-F021 — EXTERNAL-CONFIRMED regression expectations: checked-in Fexpr references show joined record elimination, naked float loop state with final boxing, and option accumulator exit discriminant/payload. Both local OCaml switches report flambda:false; no tests executed.
- IASR-F022 — DERIVED: a Telos join representation plan should combine canonical shape, leaf demand, per-edge transfer recipes, dependency order and initialization/root obligations. Extend existing virtual products rather than duplicating machinery.

Evidence: [Flambda2 dossier](01-literature/ocaml-unboxing.md), [reference audit](05-experiments/flambda2-unboxing-reference-audit.md).

## 2026-12-08 — IASR-R006 checkpoint

- IASR-F023 — EXTERNAL-CONFIRMED: Graal tracks exclusive virtual entries/materialized reference in per-block object-ID indexed copy-on-write state, with node-specific virtualization and deferred graph effects.
- IASR-F024 — EXTERNAL-CONFIRMED: unsupported inputs cause use-site materialization; nested virtual references are committed together, with state changed before recursive traversal and alias references updated.
- IASR-F025 — EXTERNAL-CONFIRMED: mixed virtual/materialized predecessors can force materialization on virtual edges; compatible virtual states merge differing fields, and identity/lock/exception constraints restrict merging.
- IASR-F026 — EXTERNAL-CONFIRMED: loop processing has bounded iteration attempts, nested-loop cutoffs and conservative materialize-all retry; frame-state mappings retain reconstructible virtual values for deoptimization.
- IASR-F027 — SOURCE-CONFIRMED: live planned T0025 already specifies retained leaves, alias-owned cache, branch-local materialization, straight-line first slice, zero-trip loop constraints and GC-root requirements.
- IASR-F028 — DERIVED: immutable product leaf availability can remain independent of path-dependent cache validity, avoiding some mixed-state merge allocations; version/alias validity and roots must be verified. Prioritize simple dominance reuse before guarded loop/cache infrastructure.

Evidence: [Graal dossier](01-literature/graal-partial-escape-analysis.md), [regression reference audit](05-experiments/graal-pea-reference-audit.md). No Graal test execution or runtime measurements.

## 2026-12-08 — IASR-R007 checkpoint

- IASR-F029 — EXTERNAL-CONFIRMED: MLton LocalFlatten propagates local tuple origin forward and unsupported-consumer demand backward through block arguments. It permits a materialized incoming producer if inserted selects can supply a flattened destination.
- IASR-F030 — EXTERNAL-CONFIRMED: whole-program Flatten uses an event-driven two-point lattice with disjoint-set unification, requiring explicit constituent availability and coordinating call, return, raise, jump and constructor layouts.
- IASR-F031 — EXTERNAL-CONFIRMED: Useless distinguishes structural slot existence, usefulness and wantedness, propagates demand across compatible values, and rewrites private types and interfaces.
- IASR-F032 — EXTERNAL-CONFIRMED: DeepFlatten embeds eligible immutable tuples in mutable fields/sequence elements; its own guide warns about compiler memory costs. PackedRepresentation centralizes physical types, projections, construction, case discrimination and object descriptors.
- IASR-F033 — EXTERNAL-CONFIRMED: monomorphise caches exact type-vector instances and duplicates mutually recursive declarations together; MLton's finite-instantiation assumptions must not be presumed for Telos.
- IASR-F034 — DERIVED: use bounded, region-local monotone constraints and demand-aware leaf transport, with a canonical representation authority and separate semantic/physical specialization keys. Do not require global representation rewriting or deep collection flattening for local IASR.

Evidence: [MLton dossier](01-literature/mlton-representation-analysis.md), [reference audit](05-experiments/mlton-representation-reference-audit.md). No MLton execution or runtime measurements.

## 2026-12-08 — IASR-R008 checkpoint

- IASR-F035 — EXTERNAL-CONFIRMED: Lean ResetReuse finds deconstructed owned candidates, searches dead regions and inserts reset only when a compatible reuse exists. Strict and relaxed passes compare physical constructor shape and avoid double reset.
- IASR-F036 — EXTERNAL-CONFIRMED: Lean inferBorrow and ExplicitRC distinguish owned/borrowed liveness and derived-reference dependencies; expanded reset/reuse uses negated runtime exclusivity, preserves live projected fields and omits proven self stores on reuse path.
- IASR-F037 — EXTERNAL-CONFIRMED: Koka Parc inserts precise RC before size-indexed token reuse; tokens are matched to allocations, intersected by identity at branches and disposed if unconsumed. Selective reuse specialization skips matching fields under an explicit heuristic.
- IASR-F038 — SOURCE-CONFIRMED: Telos uses Copy generational ObjRef handles, non-moving tracing mark-sweep and layout-driven product tracing; per-object secondary metadata follows handle generation. Current heap does not supply RC-based uniqueness.
- IASR-F039 — DERIVED: transfer compiler liveness, ownership and layout proofs, not RC runtime machinery. Prefer compiler-private slot reuse and scalar elimination; investigate materialized storage reuse separately with nonescape/identity/root proofs.
- IASR-F040 — EXTERNAL-CONFIRMED regression expectations: Lean borrow trace and functional reusebug result; Koka negative closure-reuse reference drops closure rather than treating result type as storage size. No pinned execution.

Evidence: [Lean/Koka dossier](01-literature/lean-and-koka-reuse.md), [reference audit](05-experiments/lean-koka-reuse-reference-audit.md). Initial external research checkpoints R001–R008 recorded; not exhaustive or performance-qualified.

## 2026-12-08 — comparative synthesis and initial M2 audit

- IASR-F041 — DERIVED: the eight studies support separating semantic shape, constituent demand/availability, value version, physical transport and materialization validity; no new full SSA, whole-program or RC prerequisite established.
- IASR-F042 — SOURCE-CONFIRMED (normative documents): the newer Telos NEXT product chapters specify shallow immutability, complete structural state including hidden slots, exact type identity and explicit-first initialization followed by declaration-order defaults/body initialization. TDR-0080 is historical supporting authority.
- IASR-F043 — SOURCE-CONFIRMED: ConstructData distinguishes represented-slot builds from ordinary construction; ordinary mapping uses fixed arrays for <=8 args, then ProductStorage and boxed DataObject arena allocation. GetDataComponent distinguishes ordinary and represented reads. Whether virtual eligibility excludes incompatible represented recipes remains unresolved.
- IASR-F044 — SOURCE-CONFIRMED: live shape discovery bounds depth at >4 and leaf count at 8. Scalar projection uses GetLocal; subshape projection can recursively materialize. Current nested offset arithmetic warrants differential verification (HYPOTHESIS, not confirmed defect).

Evidence: [comparative synthesis](01-literature/comparative-synthesis.md), [source map](02-current-state/source-map.md), [Data lifecycle](02-current-state/aggregate-lifecycle.md), [normative audit](02-current-state/language-semantics.md). No new runtime measurement.

## 2026-12-08 — M2 representation, nested-shape and callable-boundary checkpoint

- IASR-F045 — SOURCE-CONFIRMED: recursive VirtualShapePlan construction mixes coordinate systems. Child shapes are seeded with the parent's running root offset, while compilation, projection and rematerialization add the parent NestedProduct offset again. A directly nested constructor beginning after an earlier leaf is therefore misaddressed. Repair is not authorized in this research checkpoint.
- IASR-F046 — SOURCE-CONFIRMED: existing nested product optimizer tests do not discriminate IASR-F045. The Pair test passes prebound Point locals rather than directly nested constructors; the mixed nested test uses identifiers and returns a constant. E003 now contains a nonzero-offset fixture and source analysis; runtime differential execution remains pending.
- IASR-F047 — SOURCE-CONFIRMED: represented Data physical layout is composed at runtime from installed StorageRepresentation entries. VirtualShapePlan therefore describes logical leaves, not the final physical backing. Canonical emit_virtual_materialization emits ConstructData, which re-enters represented initialization rather than writing ProductStorage directly.
- IASR-F048 — SOURCE-CONFIRMED: canonical represented construction can activate StorageRepresentation.initialize, validate exact Physical type and propagate control transfers; represented projection activates read through a load-only StorageCell. Direct virtual projection instead returns the logical leaf. The optimization contract for effects/error timing of eliminated physical representation remains INCONCLUSIVE from inspected normative text.
- IASR-F049 — SOURCE-CONFIRMED: ResolvedInvocationSpec and InvokeResolvedAssociated provide exact target/call-environment authority but still use universal Value stack/frame transport. The live inliner handles sacred control-flow constructs; planned T0022 is the general exact-call inliner and T0031 is a separate deferred unboxed product ABI.
- IASR-F050 — SOURCE-CONFIRMED: current tickets already own alias propagation (T0024), lazy materialization (T0025), inline scalarization (T0026), mutable locals (T0145), CFG joins (T0147), native materialized lanes (T0148), nested materialized flattening (T0150), capture (T0152), virtual structural operations (T0153) and non-inlined unboxed ABI (T0031). New parallel tickets are not justified by the current research.

Evidence: 02-current-state/compiler-lowering.md, current-representations.md, runtime-materialization.md, callable-boundaries.md, existing-ticket-audit.md, optimization-gap-analysis.md and E003.

## 2026-12-08 — M2 GC/root and structured-control-flow checkpoint

- IASR-F051 — SOURCE-CONFIRMED: current virtual product leaves live as Values in the VM stack. VM::collect_roots traces every active stack Value, so managed references in persistent and ephemeral virtual leaf slots are GC roots while the slots are live.
- IASR-F052 — SOURCE-CONFIRMED: ReleaseScratchLocal closes an upvalue with the departing Value when necessary, removes the stack slot and shifts higher open-upvalue indices. Suspended Fiber objects trace their stack, frames, open upvalues and control stack. Current Value-leaf virtualization therefore reuses existing root/upvalue machinery rather than requiring an IASR-specific root table.
- IASR-F053 — SOURCE-CONFIRMED: RepresentedDataBuild control records explicitly trace behavior_class, slot_values and pending logical values; representation read/write/initialize phases trace their live cells/values. The active and suspended control stacks participate in root enumeration.
- IASR-F054 — SOURCE-CONFIRMED + DERIVED: structured lowering already preserves frame-height invariants across loops/branches, uses stable pre-loop scratch slots, and evaluates a scalar assignment RHS before SetLocal publication. This is sufficient evidence to prototype T0145/T0147 with stable leaf destinations and staged/parallel transfers before considering a new SSA IR; it is not proof that all join cases fit the existing IR.
- IASR-F055 — INCONCLUSIVE execution evidence: the E003 runtime probe was stopped before fixture execution because live producer fingerprints would have refreshed shared Universe authority. The canonical Universe artifact was not replaced; the source-confirmed nested-offset defect remains unqualified at runtime.

Evidence: 02-current-state/runtime-materialization.md, compiler-lowering.md, and 05-experiments/IASR-E003-nested-aggregates/results/2026-12-08-runtime-probe-attempt.md.

## 2026-12-08 — M3 instrumentation and physical-cost audit checkpoint

- IASR-F056 — SOURCE-CONFIRMED: perf-observability already emits aggregate CompilerProductVirtualized/CompilerProductMaterialized counters while lowering local binding decisions, but does not retain rejection reason, source site, leaf count, use summary or dynamic execution frequency.
- IASR-F057 — SOURCE-CONFIRMED: runtime-counters already measure product projection substeps, scratch reserve/release, sends/frames, guest heap allocations, Data allocations by descriptor and GC. ProductCounters.construct_data, load_singleton and data_object_alloc are declared but have no live increment sites; their zero values are not operation absence.
- IASR-F058 — SOURCE-CONFIRMED: Value is 16 bytes; ProductSlotRepr native scalar slots consume one u64 word while Value consumes two. ProductStorage keeps <=2 words inline and boxes larger word buffers. Current virtual leaves remain 16-byte Value slots, so aggregate allocation removal can increase physical frame bytes relative to native materialized payload lanes.
- IASR-F059 — SOURCE-CONFIRMED: every positive-arity Data materialization stores DataObject behind Box in Object::Data; products over two raw words add a ProductWords::Heap box. HeapCounters.data_allocations counts guest Object arena insertions, not these secondary host allocations.
- IASR-F060 — SOURCE-CONFIRMED: estimated_object_bytes has no Data-specific external-size accounting; HeapCounters.total_estimated_bytes therefore excludes Box<DataObject> and boxed ProductWords payload bytes. It must not be presented as exact Data allocation bytes.
- IASR-F061 — DERIVED: the minimum M3 instrumentation is a three-layer ledger—planner outcome, compiler materialization frontier, runtime execution/allocation—plus targeted Data secondary-allocation counters. Existing T0019 remains the implementation owner; no duplicate instrumentation ticket is needed.

Evidence: 03-measurements/instrumentation-requirements.md, materialization-attribution.md, baseline-protocol.md, workload-selection.md and 02-current-state/current-representations.md.

## 2026-12-08 — M2 planner-policy and M3 attribution-fidelity checkpoint

- IASR-F062 — SOURCE-CONFIRMED: LANG005 restrictions mix semantic/evidence boundaries, current representation limitations and profitability/resource policies. Mutable/reassigned, captured, repeated whole use and CFG/call boundaries are not intrinsic Data semantic prohibitions.
- IASR-F063 — SOURCE-CONFIRMED: live MaterializationReason is not an accurate complete rejection taxonomy. Several variants have no producer, ProductUseSummary.opaque_expansion is never set, and build_virtual_shape collapses multiple causes into None before decide_product_optimization runs.
- IASR-F064 — SOURCE-CONFIRMED: root shapes exceeding the eight-leaf budget return None inside build_virtual_shape, so LeafBudgetExceeded is generally not reached for that candidate; nullary immediate constructions similarly return None and can be reported as NoResolvedConstruction rather than NullaryAlreadyImmediate.
- IASR-F065 — SOURCE-CONFIRMED: ephemeral constructor-to-projection virtualization is stored separately from binding decisions and bypasses the existing CompilerProductVirtualized/Materialized binding-counter path. Static attribution needs an explicit ephemeral denominator.
- IASR-F066 — DERIVED: T0019 must capture typed shape-build outcomes at the point information is lost before its rejection histograms can be used to rank optimization work. Planner rejection and runtime rematerialization should remain separate taxonomies.

Evidence: 02-current-state/existing-optimizations.md and 03-measurements/materialization-attribution.md.

## 2026-12-08 — provisional M4 model checkpoint

- IASR-F067 — DERIVED: the smallest shared abstraction for T0024/T0025/T0145/T0147 separates semantic virtual value identity/version from physical leaf storage and source BindingId. Immutable aliases can share a value; mutable rebinding publishes a new value/version even when physical destinations are reused.
- IASR-F068 — DERIVED: materialization cache validity belongs to a semantic value/version, not a binding name or slot range. Leaf availability can remain valid after canonical materialization for transparent immutable products.
- IASR-F069 — DERIVED: current structured branch/loop lowering provides enough stable-slot and scope-cleanup machinery to attempt first-slice leaf joins and mutable loop-carried storage with staged/parallel transfers. Full SSA remains unjustified until E004/E006 disprove that model.
- IASR-F070 — DERIVED: semantic compatibility and physical compatibility must be separate relations. Exact owner/applied type, topology, hidden structural state and variant identity remain semantic authority even when two products share a physical leaf layout.

Evidence: 04-design/candidate-representation-model.md, virtual-aggregate-model.md, control-flow-analysis.md and materialization-frontiers.md. These are provisional and must be accepted/rejected with M3 measurements.

## 2026-12-08 — constructor, representation-effect, ABI and attribution checkpoint

- IASR-F071 — SOURCE-CONFIRMED: authoritative NEXT Data semantics require explicit-argument evaluation, omitted defaults, ordered body structural initializers and publish-last exactly-once initialization, but the live DataComponentSyntax/parser/semantic DataInfo do not carry component initializer/default expressions. The executable Data constructor is currently the narrower complete-component subset.
- IASR-F072 — DERIVED: future Data-default/body-initializer implementation is a hard IASR extension gate. Virtualization must preserve the canonical initialization machine or wait until a canonical bridge exposes fully initialized logical leaves; current complete-argument assumptions must not silently extend to the full specified model.
- IASR-F073 — SOURCE-CONFIRMED: StorageRepresentation initialize/read/write are ordinary effectful Telos callables. Existing tests mutate observable counters in these methods and throw from read; the specification states runtime errors remain ordinary runtime semantics. Represented Data construction/projection activate the same Initialize/Read witness machinery.
- IASR-F074 — DERIVED: represented Data is therefore effect-sensitive for IASR. Eliminating or reordering initialize/read is not proven semantics-preserving merely because physical backing is unobservable; block such transformations, reproduce equivalent adapter execution, or establish a stricter normative purity/elision contract.
- IASR-F075 — SOURCE-CONFIRMED: the current source-call ABI transports receiver plus arguments as Values in one stack window and Bytecode::Return transports exactly one Value after frame cleanup/checking. Exact/resolved dispatch does not change this representation.
- IASR-F076 — DERIVED: T0031 must define a genuine multi-leaf entry/result ABI and preserve checked-return, callee-integrity, existential result evidence, unwind and GC semantics. It remains correctly deferred behind exact inlining/T0026 and dynamic residual-boundary evidence.
- IASR-F077 — SOURCE-CONFIRMED: live LANG005 has two direct rematerialization frontiers: whole active-virtual local read and nested-subshape projection. Recursive rematerialization is internal reconstruction. Current UseContext loses whether a whole read was a return, call receiver, call argument or other boundary.
- IASR-F078 — DERIVED: T0019 attribution must type shape-build failure at its source, refine diagnostic whole-use context, record ephemeral projections, attach materialization cause before calling the common helper, and correlate emitted IP to runtime execution. A research refinement is recorded in 03-measurements/t0019-attribution-design.md.

## 2026-12-08 — represented-Data LANG005 soundness checkpoint

- IASR-F079 — SOURCE-CONFIRMED: LANG005 product planning/lowering does not consult StorageRepresentation/represented-component metadata. For an eligible represented Data local, compile_virtual_constructor_into_slots evaluates the logical constructor argument directly into a leaf local and scalar projection emits GetLocal; neither path invokes the canonical represented Initialize/Read adapters.
- IASR-F080 — SOURCE-CONFIRMED + DERIVED: because StorageRepresentation adapters are ordinary effectful Telos callables, a represented Data construction followed by direct projection can preserve the projected logical result while changing observable behavior: canonical execution performs initialize then read, whereas current virtual lowering can perform neither. A later whole-value boundary can also delay initialize from source construction time to rematerialization time.
- IASR-F081 — SOURCE-CONFIRMED: the current T0025 represented-component prose assumes delayed initialization at materialization and treats direct logical-leaf projection as sufficient. That assumption is incompatible with the live effectful StorageRepresentation contract unless adapter effects are separately proven elidable or reproduced. T0025 must be reconciled before authorization; this research does not edit the production ticket.
- IASR-F082 — SOURCE-CONFIRMED: an isolated runtime discriminator can avoid shared Universe artifact refresh by leaving TELOS_UNIVERSE_ARTIFACT unset/empty, which makes compilation use the in-process source-built canonical Universe. The remaining practical blocker is build cost / lack of a reusable compatible target, not artifact isolation itself.

Evidence: 02-current-state/current-representations.md; 04-design/materialization-frontiers.md; live product_opt.rs, vm/attribute.rs and attribute_representation.rs; 05-experiments/IASR-E009-represented-component-effects.

## 2026-12-08 — represented-Data remediation authority checkpoint

- IASR-F083 — SOURCE-CONFIRMED: the canonical semantic snapshot already retains enough cross-module authority to identify represented Data components: PrivilegedAttributeApplication carries exact AttributeStorageId and completed staged Represent effects, and artifact import/export preserves the representation effect/storage identity.
- IASR-F084 — SOURCE-CONFIRMED: caller-local ModuleLoweringSemantics.attribute_plans/attribute_representations are insufficient as the sole LANG005 gate because they are projected for declarations owned by the currently lowered module, while callers may construct imported represented Data.
- IASR-F085 — DERIVED: the smallest sound first remediation is a compiler-only snapshot-derived set of represented DataComponentId values (or conservative owner set) supplied to ProductPlanner. Any represented component rejects recursive Data virtualization, including ephemeral projection; a represented child may remain one canonical scalar Value inside a partially virtual parent.
- IASR-F086 — DERIVED: do not add imported representation execution plans to caller runtime ownership merely to gate IASR, and do not expand DataConstructionLoweringSpec/artifact schema unless implementation ownership requires it. Keep semantic representation authority, runtime installation, and optimization eligibility as separate layers.

Evidence: 04-design/represented-component-soundness.md; semantic attribute staging/publication/import; compiler attribute_plan/elaboration; semantic_lowering attribute projection.

## 2026-12-08 — represented structural-observation checkpoint

- IASR-F087 — SOURCE-CONFIRMED: canonical Data Object#hash and base equality iterate logical product slots through drive_read_data_product_slot; exact transparent sameness (===) likewise reads represented slots through the same driven logical projection path. Representation read adapters can therefore execute during complete-state structural observations.
- IASR-F088 — DERIVED: T0153's virtual === / future equality-hash optimizations are not representation-independent in the operational sense for represented Data. Even when the result is derivable from logical leaves, skipping canonical read adapters can change side effects/errors. Exact class/type observations that do not read components remain a different, potentially safe category.
- IASR-F089 — DERIVED: IASR demand/elimination analysis must distinguish “logical result independent of physical representation” from “canonical operation has no representation-adapter effects.” Result equivalence alone is insufficient authorization.

Evidence: primitive/object.rs Data hash/equality paths; vm/exactness.rs DataSlots; planned T0153.

## 2026-12-08 — structured-control-flow and semantic-while fallback checkpoint

- IASR-F090 — SOURCE-CONFIRMED: current branch/match/loop lowering already provides the machinery needed for a first non-SSA product-join implementation: explicit predecessor jumps/common labels, stable compiler-owned locals, reverse-order scratch release, loop base_num_locals cleanup, and match result slots that all arms write before one continuation read.
- IASR-F091 — SOURCE-CONFIRMED: pattern lowering already implements deferred lexical publication. It reserves visible slots under compiler-private names, stages values, then commit_pattern_frame renames the locals to source symbols and copies staged values only after successful matching. A product join can reuse this private-destination → publish pattern without exposing the binding during its initializer.
- IASR-F092 — DERIVED: for immutable let-bound join results, destination leaves may be reserved privately before predecessor compilation and promoted to the source binding only at the join. For mutable reassignment, all RHS leaves must instead stage before any destination overwrite; scratch locals reserved after the persistent leaf region can be safely released in reverse without shifting that persistent region.
- IASR-F093 — SOURCE-CONFIRMED: semantic Expr::While is compiled through a guarded inline whileTrue fast path plus compiler-synthesized materialized condition/body block fallbacks. ProductPlanner visits the semantic while body directly and does not classify its outer-product references as nested-block captures.
- IASR-F094 — SOURCE-CONFIRMED: an immutable virtual product referenced by projection inside semantic while can therefore be virtualized, while the deopt fallback block captures only the source-named head leaf through ordinary one-slot upvalue resolution. Inside the fallback, ordinary GetDataComponent lowering then treats that scalar leaf as the canonical aggregate receiver. E010 records the discriminator.
- IASR-F095 — DERIVED: compiler-synthesized deopt closures must count as representation boundaries. The smallest correctness repair is to make affected bindings capture-equivalent/ineligible for LANG005; a more selective cold-path bridge belongs to T0152-style virtual capture/materialization work.
- IASR-F096 — DERIVED: E010 does not establish a need for SSA. It establishes that same-function edge transfer and cross-function/deopt representation transport are separate problems. Keep T0145/T0147 structured; handle deopt/capture boundaries explicitly.

Evidence: compiler/inliner.rs semantic while lowering; compiler/lib/loops.rs, scope.rs, patterns.rs, match_expr.rs; product_opt.rs; 05-experiments/IASR-E010-while-deopt-virtual-capture.

## 2026-12-08 — synthetic deopt virtual-capture design checkpoint

- IASR-F097 — SOURCE-CONFIRMED: Bytecode::Closure opens one ordinary upvalue cell per local UpvalueDescriptor only when the closure opcode executes. capture_upvalue deduplicates by absolute stack slot, so sibling closures share writes; frame/scope exit closes the live Value into the cell.
- IASR-F098 — DERIVED: semantic-while fallback can transport a virtual product without a new runtime capture object by emitting one ordinary upvalue descriptor per virtual leaf and recording a compiler-only CapturedVirtualProduct shape→upvalue map in the fallback FunctionState.
- IASR-F099 — DERIVED: this leaf-upvalue bridge also supports mutable virtual bindings if RHS leaves stage before SetUpvalue commit. Open leaf cells remain shared with the outer frame and sibling/escaping fallback closures, preserving lexical rebinding semantics; final frame close preserves escaped captures.
- IASR-F100 — DERIVED: for T0145's semantic-while Ecom target, this compiler-synthesized mutable leaf-capture bridge (or an equivalent representation switch) is a hidden prerequisite. A blanket CapturedBinding fallback repair would be correct but erase the intended loop optimization.
- IASR-F101 — DERIVED: restrict the first bridge to compiler-synthesized deopt blocks. It shares low-level mechanisms with T0152 but does not require general source-closure escape analysis or a new runtime ABI. Nested capture remains blocked on E003 coordinate repair.

Evidence: vm/dispatch.rs Closure/capture_upvalue/close_upvalues_from; compiler semantic-while fallback; 04-design/synthetic-deopt-virtual-capture.md.

## 2026-12-08 — virtual-let publication/shadowing checkpoint

- IASR-F102 — SOURCE-CONFIRMED: ordinary let semantics and ProductPlanner both evaluate/analyze the initializer before publishing the new lexical binding, while the current LANG005 virtual path reserves the product head under the source symbol before compiling constructor arguments.
- IASR-F103 — SOURCE-CONFIRMED: nested lexical shadowing is supported; add_local rejects only same-scope redeclaration and resolve_local searches the newest matching live local first. A virtualized shadowing initializer can therefore resolve an intended outer read to the newly reserved inner virtual head slot.
- IASR-F104 — SOURCE-CONFIRMED + DERIVED: pattern lowering already supplies the exact repair precedent: reserve future visible locals under synthetic names and promote Local.name/local_names only after successful evaluation. Virtual let destinations should be private until initializer success, then promoted without a runtime move.
- IASR-F105 — DERIVED: deferred virtual-binding publication should become a common primitive for existing direct constructor scalar replacement, T0147 join destinations, and any future destination-driven product result lowering. It fixes an existing correctness issue rather than being optional CFG infrastructure.

Evidence: compiler/lib/mod.rs let lowering; compiler/lib/scope.rs add/resolve local; compiler/lib/patterns.rs deferred visible-name commit; E011.

## 2026-12-08 — anonymous-product reachability and cost checkpoint

- IASR-F106 — SOURCE-CONFIRMED: positive-arity Tuple and Record both use ProductStorage, but TupleObject is embedded directly in Object::Tuple while RecordObject is Box-backed. DataObject is likewise Box-backed.
- IASR-F107 — SOURCE-CONFIRMED: ProductStorage keeps at most two u64 words inline and allocates ProductWords::Heap for word_len > 2. Static Tuple/Record layout projection uses one-word Float64/Bool/Symbol slots and two-word Value slots; Int stays Value because type identity alone does not prove bounded Int64.
- IASR-F108 — DERIVED: current virtual leaves are always 16-byte Values, so virtualizing native one-word Tuple/Record components can double their payload-width contribution in the live frame. Leaf count is not physical-byte equivalence.
- IASR-F109 — SOURCE-CONFIRMED: HeapCounters classify Tuple/Record guest arena insertions only as other_allocations; estimated_object_bytes has no Tuple/Record/Data ProductStorage or Box accounting. Existing runtime counters cannot attribute anonymous-product allocation or secondary storage cost.
- IASR-F110 — SOURCE-CONFIRMED: ProductPlanner can build and recursively rematerialize Tuple/Record virtual shapes, but its direct projection recognizer accepts GetDataComponent property chains only. Ordinary Tuple at(_) and Record get(_) are method/protocol uses and are visited as whole-value receiver uses.
- IASR-F111 — SOURCE-CONFIRMED: test_tuple_and_record_scalar_replacement_and_sinking does not prove scalar replacement. Each anonymous-product local has zero recognized projections and one whole-value identity-call use, which current transparent-product policy rejects as NoProfitableVirtualUse; the test asserts semantic parity only.
- IASR-F112 — DERIVED: current Tuple/Record virtual infrastructure is still reachable as nested shape/rematerialization machinery under a recognized virtual root such as Data. It should not be described as equivalent top-level projection scalar replacement.
- IASR-F113 — SOURCE-CONFIRMED: build_virtual_shape stops recursive flattening at depth > 4 by returning None. The parent treats that child as one Scalar leaf, so the depth limit implements partial flattening rather than rejecting the parent.
- IASR-F114 — SOURCE-CONFIRMED: MAX_VIRTUAL_PRODUCT_LEAVES = 8 was explicitly introduced as a conservative engineering threshold pending measurement, not language semantics. Root shapes above the ceiling are rejected; nested shapes that fail their own leaf budget can collapse to one scalar parent leaf.
- IASR-F115 — SOURCE-CONFIRMED: BuildStaticTuple and BuildStaticRecord allocate a temporary Vec<Value> for source components on every positive-arity execution. Static Record then allocates a second logical-order Value vector before ProductStorage construction.
- IASR-F116 — SOURCE-CONFIRMED: small ordinary ConstructData is materially better optimized: for arity <= 8 it copies stack arguments through fixed arrays and maps components through fixed arrays, avoiding those temporary Vec allocations. Represented Data and arity > 8 take vector paths.
- IASR-F117 — SOURCE-CONFIRMED: static Tuple/Record construction rebuilds and hash-interns ProductShape, ProductLayout and RuntimeAnonymousProductDescriptor on every execution. The registries deduplicate persistent entries, but executable anonymous-product specs have no per-site runtime descriptor cache analogous to closed ConstructData.
- IASR-F118 — SOURCE-CONFIRMED: materialize_exact_type clones the active RuntimeTypeEnvironment before checking RuntimeTypeRecipe. Closed anonymous-product recipes therefore still clone the environment; non-empty generic environments deep-clone boxed binding slices even though instantiate_type_recipe(Closed) simply returns the retained type.
- IASR-F119 — DERIVED: canonical anonymous-product baseline cost contains transient host allocation/metadata work not represented by HeapCounters. IASR profitability for Tuple/Record may therefore be higher than guest-allocation counts alone imply, despite compact ProductStorage and wider virtual Value leaves.

Evidence: product/mod.rs, product/storage.rs, product/shape.rs, product/anonymous.rs, heap/object.rs, heap/mod.rs, modules/semantic_lowering.rs, vm/dispatch.rs, typing/environment.rs, product_opt.rs, E012.
## 2026-12-08 — typed scalar local lane checkpoint

- IASR-F120 — SOURCE-CONFIRMED: T0148 proven-native-slot-layout narrows materialized ProductStorage only; it explicitly does not require typed VM locals. T0151 opt.runtime.typed-scalar-locals is the owner of narrower IASR frame leaves.
- IASR-F121 — SOURCE-CONFIRMED: current local/frame representation has one shared Value-slot coordinate system. VM.stack and parked FiberObject.stack are Vec<Value>; CallFrame.stack_offset, GetLocal/SetLocal, scratch insertion/removal, artifact max_slots validation and open-upvalue keys all refer to that same slot space.
- IASR-F122 — DERIVED: a variable-width mixed main stack would force pervasive byte-offset/mapping changes in ordinary local access, scratch shifting, upvalue capture, fibers and validation. It is not the preferred first T0151 representation.
- IASR-F123 — SOURCE-CONFIRMED: runtime intrinsics already contain specialized I64/F64/Bool execution and local-producer quickening, but producer plans acquire Value operands and successful non-branch transforms push/replace a Value result. Existing RIF therefore does not keep a chain in native scalar storage.
- IASR-F124 — SOURCE-CONFIRMED: Int I64 arithmetic kernels return Value because checked i64 overflow promotes through the canonical arbitrary-precision path and may allocate BigInt. An I64 typed destination requires stronger result-range proof or a guard/fallback that reconstructs canonical Value semantics; wrapping is invalid.
- IASR-F125 — DERIVED: the least invasive first typed-local physical model is a per-fiber pointer-free scalar side stack Vec<u64> plus callable lane-kind metadata, leaving the universal Value stack and ABI unchanged. I64/F64/Bool/Symbol can share one raw u64 storage class with static lane kind.
- IASR-F126 — DERIVED: each activation still needs a scalar-frame base. This can be an added CallFrame field or a parallel frame-offset vector; the latter avoids widening every CallFrame but adds parallel VM/Fiber state. This is a measurement/design choice, not yet resolved.
- IASR-F127 — DERIVED: typed local storage only becomes compelling when producer/intrinsic/destination chains execute raw scalar-to-scalar. Standalone GetScalarLocal->Value and Value->SetScalarLocal conversions preserve semantics but can erase the throughput benefit.
- IASR-F128 — DERIVED: existing runtime-overlay quickening is a strong implementation precedent for scalar producer/consumer fusion: prepare runtime-local transforms from validated logical bytecode, execute raw lanes on the proof hit path, and reconstruct canonical Value operands on guarded miss.
- IASR-F129 — DERIVED: first T0151 scope should exclude typed upvalues/captured scalar locals. Capture can decline narrowing or bridge to Value. Consequently, semantic-while mutable IASR leaves that require shared fallback capture should remain Value lanes in the first typed-local slice.
- IASR-F130 — SOURCE-CONFIRMED: portable executable prototypes currently serialize max_slots/upvalues/local_names but no scalar-lane layout. Source-free typed locals require a stable artifact lane/proof recipe; process-local scalar offsets must not be serialized.
- IASR-F131 — DERIVED: fiber park/resume and pooling must carry the scalar side stack and scalar-frame-base state atomically with Value stack/frames/open upvalues. Scalar-only lanes need no GC scanning; any future reference lane requires a different precise-root contract.
- IASR-F132 — DERIVED: IASR's VirtualProductValue/Storage abstraction should remain independent of leaf physical representation so ValueLocal and future TypedScalarLocal can coexist. This confirms the current M4 separation rather than requiring a redesign.

Evidence: T0148/T0151 planned tickets; VM/Fiber/CallFrame/upvalue source; runtime_intrinsic local-producer/Value-result execution; Int i64 promotion kernels; portable prototype schema; 04-design/typed-scalar-local-lanes.md.
## 2026-12-08 — virtual variant case-environment checkpoint

- IASR-F133 — SOURCE-CONFIRMED: materialized general AdtCaseObject retains payload storage plus optional specialization, constructor_type_environment and conformance_environment. GetVariantPayload records non-empty constructor_type_environment into CallFrame.case_type_environment before exposing a payload value.
- IASR-F134 — SOURCE-CONFIRMED: active_caller_type_environment merges the ordinary frame type environment with opened case bindings, and generic call-environment materialization consumes that merged authority. Constructor case state is therefore operational compiler/runtime state, not redundant payload metadata.
- IASR-F135 — SOURCE-CONFIRMED: VirtualProductKind::Variant retains only VariantId and scalar payload leaves. build_virtual_shape blocks constructor sites with non-empty conformance_slots but does not block non-empty call-environment type bindings and discards VariantConstructionLoweringSpec.
- IASR-F136 — SOURCE-CONFIRMED: the virtual-variant match path loads payload leaves directly and does not execute GetVariantPayload or push CaseWitnessScope around the arm. Ordinary match lowering does both where required.
- IASR-F137 — SOURCE-CONFIRMED: semantic checked_case_call_transfer can be produced from an opened constructor-local type rigid without any trait conformance requirement. attach_case_checked_call_at requires an active CaseWitnessScope and hard-errors when absent.
- IASR-F138 — DERIVED/SOURCE-CONFIRMED PATH: a type-binding-only generic variant can pass the current conformance-only virtual-construction gate yet require checked generic case-call transfer in a match arm. Payload-only virtualization then lacks both compiler CaseWitnessScope and runtime case type environment. E013 records the discriminator.
- IASR-F139 — DERIVED: the conservative first repair is to reject virtual general variants whenever construction retains type/value bindings or conformance evidence that match-arm execution can require. Merely pushing CaseWitnessScope is insufficient because the runtime constructor environment would still be absent.
- IASR-F140 — DERIVED: a future fully virtual generic case needs a richer VirtualVariantValue carrying specialization and constructor/evidence environment state, or an equivalent canonical case-opening bridge. That is distinct from simple payload scalar replacement.

Evidence: heap/adt.rs; vm/adt.rs; vm/dispatch.rs GetVariantPayload and case environment merging; compiler match_expr.rs/scope.rs; semantic checked_case_call_transfer; E013.
## 2026-12-08 — default-enable severity checkpoint

- IASR-F141 — SOURCE-CONFIRMED: Compiler::new defaults ProductOptimizationMode to Enabled, and VM bootstrap initializes product_optimization_mode as Enabled. Current LANG005 scalar replacement is therefore the default execution/compiler mode, not an opt-in research feature.
- IASR-F142 — DERIVED: E003/E009/E010/E011/E013 should be treated as correctness-containment prerequisites before performance broadening. Runtime differential evidence is still required for qualification but is not needed to justify conservative source-proven gates.
- IASR-F143 — DERIVED: the minimal current E010 repair can conservatively classify semantic-while references as synthetic capture and decline immutable virtualization. This does not block an existing mutable IASR feature because T0145 is not implemented; a later synthetic multi-leaf capture bridge can recover the optimization when T0145 is authorized.
- IASR-F144 — DERIVED: containment order C0 publication -> C1 coordinates -> C2 represented gate -> C3 variant environment gate -> C4 while capture creates trustworthy primitives for subsequent T0019/M3 work without activating broader optimization tickets.

Evidence: compiler/lib/mod.rs default constructor; vm/bootstrap.rs; 09-decisions/correctness-containment.md.
## 2026-12-08 — Pack product and argument-transport checkpoint

- IASR-F145 — NORMATIVE/SOURCE-CONFIRMED: Pack is a recognized immutable data product with exact owner identity, independent positional/labeled lanes and ordinary representation freedom. The call-argument specification explicitly permits fixed argument windows, virtual/segmented Packs and view-based rest capture where legal.
- IASR-F146 — SOURCE-CONFIRMED: current ProductPlanner does not scalar-replace first-class Pack. VirtualProductKind has no Pack case, build_virtual_shape handles static Tuple/Record anonymous specs but not AnonymousProductConstructionKind::Pack, and explicit Pack(...) is lowered as a special unqualified call.
- IASR-F147 — SOURCE-CONFIRMED: current dynamic call argument construction already avoids final Pack materialization in an important path. ArgumentPackBuilderObject is private, and InvokePack consumes its positional/labeled vectors directly into the invocation stack rather than first allocating a Pack root.
- IASR-F148 — SOURCE-CONFIRMED: ordinary bytecode rest-method activation copies the full incoming argument window into a Vec<Value>, then materializes nonempty rest lanes as root Pack objects. Closure positional-rest activation likewise collects/copies residual arguments and builds a Pack.
- IASR-F149 — NORMATIVE/SOURCE-CONFIRMED: the language contract permits O(1)/view-style rest representation when lifetime permits, but the current runtime Pack slice can only reference a heap Pack root. It cannot reference an activation argument window. Eliminating rest Pack allocation therefore requires an internal activation-backed view/segmented representation plus escape/materialization handling, not merely reuse of PackObject::Slice.
- IASR-F150 — SOURCE-CONFIRMED: nonempty Pack roots are Box<PackObject> guest heap objects backed by ProductStorage; Pack slices avoid storage copying but still allocate a boxed PackObject slice. EmptyPack is immediate.
- IASR-F151 — SOURCE-CONFIRMED: BuildStaticPack allocates a temporary Vec<Value> and follows the same repeated shape/layout/descriptor registration path as other static anonymous products. Dynamic Pack construction adds a boxed ArgumentPackBuilderObject, multiple Vecs, optional HashSet duplicate-label index at 8 labels, and then final root Pack materialization.
- IASR-F152 — DERIVED: Pack optimization should be split into three programs: argument-window/segmented transport, rest-capture escape/materialization, and first-class Pack scalar replacement. Treating all three as ordinary local IASR would obscure the highest-value boundary.
- IASR-F153 — DERIVED: a future VirtualPackValue must retain two-lane topology and labels as shape metadata, not flatten Pack into Tuple. Static Pack is the reasonable first IASR slice; dynamic expansion additionally requires exact duplicate-label/type-error timing.
- IASR-F154 — DERIVED: before adding VirtualProductKind::Pack, measure Pack root/slice/builder allocations, rest-capture sites, immediately forwarded/re-expanded Packs and raw structural operation frequency. Rest-heavy evidence should prioritize argument ABI/escape work rather than generic product-leaf machinery.

Evidence: recognized-products.md; callable arguments.md; compiler Pack lowering; product Pack construction/view/slice; VM rest reshaping and InvokePack; heap Pack/PackBuilder; 04-design/pack-virtualization.md.

## 2026-12-08 — separate-compilation and attribute fingerprint checkpoint

- IASR-F155 — SOURCE-CONFIRMED: semantic artifacts preserve privileged attribute owner/storage identity and completed Represent effects. Source-free import reconstructs exact AttributeStorageId::DataComponent, so represented-component IASR eligibility does not require provider source text.
- IASR-F156 — SOURCE-CONFIRMED: AttributePublication input fingerprinting hashes full AttributeArgumentId, whose owner includes DataComponentId. Moving a privileged component attribute therefore changes the provider input fingerprint and forces publication recomputation.
- IASR-F157 — SOURCE-CONFIRMED: compute_publication_digest does not hash AttributePublicationApplication.application_id.owner or PrivilegedAttributeApplication.storage, even though those fields can carry exact component target identity. AttributePublication product fingerprint is derived from that digest plus collection counts.
- IASR-F158 — SOURCE-CONFIRMED/DERIVED: SemanticDb dependency edges compare observed/current ProductFingerprint only. A recomputed publication whose representation target changes but whose current digest inputs remain otherwise equivalent can therefore present the same fingerprint to dependents. This is a fingerprint-completeness defect and a correctness-sensitive incremental invalidation risk for any cached represented-component optimization fact.
- IASR-F159 — DERIVED: before making represented-component eligibility a reusable query product, hash stable target identity (at least application_id.owner; storage as well unless proven redundant) into AttributePublication product_digest and add a component-retarget invalidation test. Until then, derive the gate compiler-locally from the current admitted snapshot.
- IASR-F160 — SOURCE-CONFIRMED: checked case-call transfers/result bindings are serialized, validated and source-free round-tripped with target callable, binder, case/arm/variant, constructor parameter and argument mapping authority. E013's generic-case legality gate can therefore be source-free.
- IASR-F161 — DERIVED: source consumer over source-free provider and already-compiled source-free executable are different IASR phases. The former must reconstruct complete legality authority; the latter must execute already-selected lowering and should not replan from reduced runtime metadata.

Evidence: attribute publication digest/fingerprints; attribute artifact export/import; SemanticDb dependency fingerprint comparison; checked-case semantic world export/import tests; 04-design/separate-compilation-authority.md.

## 2026-12-08 — anonymous-product structural-operation authority checkpoint

- IASR-F162 — SOURCE-CONFIRMED: Tuple/Record public reads are ordinary Telos behavioral methods over internal native primitives. Tuple.at implements negative-index normalization, bounds logic and Option result construction; Record.get delegates to internal rawLookup.
- IASR-F163 — SOURCE-CONFIRMED: Tuple.rawSize is explicitly pure and registered as runtime intrinsic TupleSize with TupleValue fast-shape authority. Tuple.rawAt and Record.rawLookup are internal native primitives but currently lack runtime-intrinsic and explicit purity annotations.
- IASR-F164 — SOURCE-CONFIRMED/DERIVED: ResolvedInvocationSpec supplies exact behavioral target/call-environment authority but is not itself a structural coordinate descriptor. ProductPlanner currently does not consume resolved Tuple/Record calls as virtual-safe operations.
- IASR-F165 — DERIVED: shape-only anonymous observations such as exact Tuple size are the lowest-risk T0153 extension because the answer is static and canonical intrinsic authority already exists. Element/key reads need stronger operation authority or exact inlining.
- IASR-F166 — DERIVED: constant Tuple.at can be optimized safely only by preserving its public negative-index/bounds/Option semantics, preferably through exact inlining + constant folding rather than duplicating the method algorithm in ProductPlanner.
- IASR-F167 — DERIVED: closed Record.get(constant key) can map directly to a logical virtual leaf/None only with exact behavioral authority and the canonical FieldKey -> logical index map. Source field ordinal is insufficient.
- IASR-F168 — DERIVED: the preferred enabling path is reuse of exact-inline/runtime-intrinsic proof infrastructure for canonical raw structural primitives, followed by ProductPlanner ScalarProjection classification. A selector-name whitelist would be unsound.
- IASR-F169 — DERIVED: exact product receiver/argument propagation through an inlined method is a companion to T0026 result propagation. If the receiver is materialized at inline entry, Tuple/Record direct-read optimization cannot realize its main allocation benefit.

Evidence: universe tuple/record source; tuple/record primitives; runtime TupleSize intrinsic; ResolvedInvocationSpec; 04-design/anonymous-product-operations.md.

## 2026-12-08 — delayed exact-type materialization checkpoint

- IASR-F170 — SOURCE-CONFIRMED: get_or_bind_data_descriptor instantiates DataConstructionLoweringSpec.type_recipe against the active CallFrame.type_environment only. It does not use CallFrame.case_type_environment or active_caller_type_environment.
- IASR-F171 — SOURCE-CONFIRMED: static Tuple/Record/Pack materialize_exact_type and get_or_bind_sum_specialization likewise instantiate their product/sum type recipes against CallFrame.type_environment, not accumulated opened-case bindings.
- IASR-F172 — SOURCE-CONFIRMED: CallFrame.type_environment is assigned when a frame is activated; opened generic/existential cases update the separate case_type_environment. active_caller_type_environment merges those only for later generic call-environment materialization.
- IASR-F173 — DERIVED: delaying canonical product materialization within one activation does not need to snapshot a separate construction-time runtime type environment under the current VM contract. Canonical eager construction and delayed IASR rematerialization resolve their exact product type against the same stable frame.type_environment.
- IASR-F174 — DERIVED: this does not weaken E013. General variant case payload virtualization is unsound because match-arm generic calls require constructor-local case bindings/evidence; product construction exact-type recipes intentionally use a different base-environment channel.
- IASR-F175 — DERIVED: VirtualProductValue should retain exact semantic type/recipe authority, but no additional runtime environment token is justified for ordinary delayed Data/Tuple/Record/Pack materialization unless future VM semantics make product recipes depend on mutable case environments.

Evidence: vm/data.rs get_or_bind_data_descriptor/data_spec_exact_type; product/mod.rs materialize_exact_type; vm/adt.rs get_or_bind_sum_specialization; frame.rs; vm/dispatch.rs case environment merge.

## 2026-12-08 — Data hidden structural state checkpoint

- IASR-F176 — SOURCE-CONFIRMED: DataConstructionLoweringSpec.layout is projected from the complete concrete materialized Data product shape; component_to_logical must cover every DataInfo component or projection fails closed.
- IASR-F177 — SOURCE-CONFIRMED: compiler attribute plans may reserve hidden attribute layout slots for class instances, but compile_data explicitly rejects Data attribute plans with any hidden_slots. Data declarations currently admit no class-style attribute hidden layout state.
- IASR-F178 — DERIVED: current LANG005 does not need a separate virtual hidden-slot vector for Data. The live representation-sensitive extension to declared Data components is StorageRepresentation, already covered by E009.
- IASR-F179 — DERIVED: if future language/runtime work permits hidden structural slots on Data, IASR must be requalified because complete-state equality/hash/sameness would require preserving those slots even when they are not source-projectable. The current rejection is an implementation boundary, not a semantic claim that hidden state can never exist.

Evidence: semantic_lowering build_data_construction_spec_with_info; compiler/lib/data_decl.rs attribute-plan validation; attribute_plan hidden slot model.

## 2026-12-08 — canonical construction validation checkpoint

- IASR-F180 — SOURCE-CONFIRMED: ProductStorage construction validates component count, layout bounds/word count and physical slot representation. Data argument mapping similarly validates arity, permutation uniqueness and layout/descriptor presence.
- IASR-F181 — SOURCE-CONFIRMED: failures from these static Data/ProductStorage invariants are surfaced as RuntimeError::Internal (or ProductBuildError::Storage/InvalidSpec mapped to Internal), not as ordinary product-construction language errors.
- IASR-F182 — SOURCE-CONFIRMED: user-observable duplicate-label/key validation exists for dynamic Tuple/Record/Pack construction, but current build_virtual_shape admits only closed static Tuple/Record forms and rejects/does not model expansions/computed shapes. Dynamic Pack is outside current LANG005 entirely.
- IASR-F183 — DERIVED: for the current admitted static Data/Tuple/Record virtualization subset, IASR does not need to execute canonical backing construction solely to reproduce layout/mapping/slot-encoding checks. Those checks defend validated compiler/runtime authority rather than define ordinary successful-program semantics.
- IASR-F184 — DERIVED: this conclusion does not cover StorageRepresentation adapters (E009), future Data defaults/body initializers, or dynamic anonymous/Pack expansion validation. Those remain semantic/effectful construction obligations where applicable.
- IASR-F185 — DERIVED: T0019 should distinguish internal invariant fallback/error telemetry from semantic materialization causes. An Internal storage/layout failure is evidence of malformed compiler/artifact/runtime state, not a profitability reason to keep ordinary products materialized.

Evidence: product/storage.rs; product/mod.rs ProductBuildError mapping; vm/data.rs mapping/storage construction; current static virtual-shape admission.

## 2026-12-08 — sacred guarded-block capture checkpoint

- IASR-F186 — SOURCE-CONFIRMED: ProductPlanner treats every source Expr::Block as a nested capture region. Any outer candidate read inside the block sets ProductUseSummary.captured and transparent products are rejected as CapturedBinding.
- IASR-F187 — SOURCE-CONFIRMED: sacred ifTrue/ifFalse/ifTrue-ifFalse/and/or/whileTrue lowering compiles literal blocks twice in one source operation: an inline guarded fast path in the current function and a materialized block fallback under with_deopt_fallback.
- IASR-F188 — DERIVED: current capture rejection is conservative and correct for these source-written sacred blocks, but it forfeits virtual-product execution on the inline fast path even when every hot use is projection-only. This is the performance mirror of E010, whose semantic-while planner failed to see the synthesized fallback capture.
- IASR-F189 — DERIVED: the synthetic multi-leaf upvalue bridge designed for E010 can serve as a general guarded-block capture mechanism: fast path uses local virtual leaves; fallback block captures those same leaves through ordinary upvalues; GuardBool/GuardBlock miss retains canonical source semantics.
- IASR-F190 — DERIVED: keep ordinary source closures outside the first recovery slice. Sacred literal-block sites are compiler-recognized, have an explicit guarded fallback, and therefore form a narrower T0152 subproblem with clearer profitability/control-flow authority.
- IASR-F191 — SOURCE-CONFIRMED: the current Ecom sources inspected do not use the sacred literal-block selectors directly; their IASR priority remains semantic while/direct method/bound-callable paths rather than this recovery.

Evidence: product_opt.rs Expr::Block capture accounting; compiler/inliner.rs sacred recognition and guarded fallback lowering; Ecom source search.

## 2026-12-08 — Ecom mutable staging cost checkpoint

- IASR-F192 — SOURCE-CONFIRMED: Ecom Money is a one-component Data carrying minorUnits: Int. Money.plus/minus/times each return a freshly constructed one-component Money.
- IASR-F193 — SOURCE-CONFIRMED: the hot mutable product accumulators in stress.priceBatch (total) and reporting.summarize (gross/refunded) are all Money bindings. DiscountPolicy is two-component but immutable in priceBatch.
- IASR-F194 — DERIVED: full correctness-first staging for a mutable Money rebind needs one persistent Value leaf plus one temporary Value leaf. With 16-byte Value, the product-specific peak is 32 bytes during commit preparation, before unrelated expression temporaries.
- IASR-F195 — DERIVED: a parallel-copy scheduler is not a prerequisite for the first T0145 Ecom acceptance slice. One-leaf Money has no copy cycle; full staging is both simple and bounded. Parallel-copy scheduling should remain a post-measurement optimization for multi-leaf mutable products.
- IASR-F196 — DERIVED: reporting.summarize is an especially clean first T0145/T0026 qualification target because gross/refunded are one-leaf Money and their producer calls are direct Money.plus methods. priceBatch adds the first-class bound apply family and should remain the second integrated target.

Evidence: examples/ecom/src/foundation.telos, stress.telos, reporting.telos, policies.telos; current Value size; mutable staging design.

## 2026-12-08 — static/const aggregate boundary checkpoint

- IASR-F197 — SOURCE-CONFIRMED: canonical static evaluation already represents Tuple, Record, Pack, Variant and Data recursively as StaticValueData and projects them into StaticConstantRuntimeDescriptor recipes for runtime materialization.
- IASR-F198 — SOURCE-CONFIRMED: source reads of admitted static constants emit LoadStaticConstant. The VM resolves/materializes the declaring module's static constant lazily and caches the resulting runtime Value; repeated reads reuse the cached materialization rather than rebuilding the aggregate.
- IASR-F199 — SOURCE-CONFIRMED: static Data materialization reuses DataConstructionLoweringSpec and drive_construct_data_from_spec, so represented Data can still execute canonical representation initialization at first runtime materialization. Static evaluation does not imply physical representation effects have already happened.
- IASR-F200 — SOURCE-CONFIRMED: T0029 opt.data.static-folding already owns folding fully static construction/const calls/projections and explicitly requires reuse of the canonical static evaluator plus lazy ordinary-Data materialization only when runtime representation is required.
- IASR-F201 — DERIVED: runtime IASR should not introduce a second static aggregate virtualization system or treat LoadStaticConstant as an ordinary local constructor candidate. T0029 should eliminate projection-only static runtime work before/local to the static-constant boundary; IASR begins when a runtime product value is constructed or propagated dynamically.
- IASR-F202 — DERIVED: static product attribution should be reported separately from LANG005 runtime construction attribution. One cached first materialization and N static reads have different economics from N dynamic constructor executions.
- IASR-F203 — DERIVED: T0029 must inherit the same represented-component effect caution as IASR: a folded static projection cannot silently bypass runtime initialize/read behavior when the canonical static materialized Data would execute those adapters, unless semantic authority explicitly permits it.

Evidence: T0029; StaticConstantRuntimeDescriptor projection; modules/static_constant.rs; LoadStaticConstant compiler/VM paths.

## 2026-12-08 — mutable leaf commit atomicity checkpoint

- IASR-F204 — SOURCE-CONFIRMED: the dispatch loop performs `check_execution_control()` and `service_gc_safepoint()` before every logical opcode. Therefore sequential `SetLocal`/`SetUpvalue` leaf commits have VM service points between stores.
- IASR-F205 — SOURCE-CONFIRMED: `SetLocal` and `SetUpvalue` themselves are direct nonallocating writes and execute no guest code. Reactor safepoint polling only ingests readiness/completions; fiber switching/resumption occurs at explicit scheduler/fiber boundaries, not as an arbitrary consequence of `SetLocal`.
- IASR-F206 — SOURCE-CONFIRMED: GC is legal only at the dispatch safepoint, before an opcode. Heap allocation merely latches pending GC. GC between sequential leaf stores can observe a partially updated set of roots but cannot execute guest code or expose product coherence; all Values remain traced.
- IASR-F207 — SOURCE-CONFIRMED: host execution control failures are `VmDriveError::Resource`, deliberately separate from catchable `Guest` errors and never converted back into guest control transfer. Guest try/ensure handling consumes only `Guest` failures.
- IASR-F208 — SOURCE-CONFIRMED: resource termination is recoverable at the VM/host level. `run_cell(_quiet)` unwinds the cell and closes open upvalues, and execution-control tests explicitly run a later cell successfully on the same VM.
- IASR-F209 — DERIVED: for an uncaptured function-local mutable virtual product, full staging followed by sequential direct `SetLocal` stores is semantically publish-safe. No guest execution can observe between stores; if host resource termination occurs, the activation is abandoned and the partial local state is not resumable. A GC between stores only sees valid roots.
- IASR-F210 — DERIVED: the same argument is insufficient for a shared/escaping multi-leaf virtual capture. Resource termination between `SetUpvalue` commits can unwind/close a partially updated set of leaf cells. If a closure retaining those cells escaped before termination, a later host drive could observe a torn semantic product version.
- IASR-F211 — DERIVED: first-slice T0145 remains unaffected for Ecom Money because Money has one leaf and mutable source capture is out of scope. A future multi-leaf mutable synthetic-capture/T0152 implementation needs either one no-safepoint/fused commit operation or an equivalent atomic version-swap representation.
- IASR-F212 — DERIVED: a fused captured-product commit should be treated as a semantic atomic-publication primitive, not merely runtime bytecode batching. Runtime-intrinsic batching policy deliberately refuses to retire multiple logical service points under active execution control; ordinary RIF fusion is not a substitute for atomic captured-product publication.

Evidence: run_until_inner safepoint order; vm/api.rs execution control; error.rs drive planes; SetLocal/SetUpvalue handlers; unwind_to/upvalue close; reactor safepoint polling; vm_execution_control tests.

## 2026-12-08 — materialization cache checkpoint

- IASR-F213 — SOURCE-CONFIRMED: current LANG005 has no operational materialization cache. `ActiveVirtualProduct.materialization_spec` is initialized to `None` everywhere and has no read/use; every whole virtual read emits a fresh canonical materialization.
- IASR-F214 — SOURCE-CONFIRMED/DERIVED: `MultipleWholeValueUses` and `RepeatedLoopWholeUse` are conservative substitutes for absent cache planning, not semantic requirements.
- IASR-F215 — DERIVED: first T0025 slice should use a dedicated traced Value cache only for simple same-value repeated whole uses, with cache ownership keyed to semantic value/version. One-shot branch-local materialization needs no cache slot.
- IASR-F216 — DERIVED: leaf availability and cache initialization require separate dataflow states. A mixed branch join can keep leaves valid while cache state becomes MaybeInitialized; first implementation should decline cross-join cache reuse rather than add a flag.
- IASR-F217 — DERIVED: loop-lazy caching for a value constructed outside a zero-trip loop is potentially valuable but should remain telemetry-gated. Do not eagerly materialize before loop entry merely to share a cache.
- IASR-F218 — DERIVED: cache planning should follow or integrate with exact-inline planning because T0026 can erase whole-value boundaries that would otherwise motivate a cache slot.
- IASR-F219 — DERIVED: represented Data must be excluded from T0025's first cache/delay implementation. The live ticket's assumption that representation initialization can simply move to first materialization conflicts with E009's effectful initialize/read contract.
- IASR-F220 — DERIVED: a dedicated cache slot costs one additional 16-byte traced Value for the live region, so T0019/M3 must compare repeated dynamic materialization cost against frame/root pressure rather than treating caching as free.

Evidence: ActiveVirtualProduct/materialization_spec uses; planner whole-use rejections; T0025; 04-design/materialization-cache.md.

## 2026-12-08 — alias/value-version checkpoint

- IASR-F221 — SOURCE-CONFIRMED: ModuleLoweringSemantics.bindings already maps product declaration/read source ranges to canonical BindingId. T0024 direct alias discovery can therefore use semantic binding identity and does not need name/spelling heuristics.
- IASR-F222 — SOURCE-CONFIRMED: current ProductPlanner is construction-centric. A `let q = p` initializer is not a virtual construction shape, while the read of p is visited in ordinary Value context; current behavior therefore treats the alias as a whole-value boundary and can materialize solely to establish q.
- IASR-F223 — DERIVED: the long-term codegen lookup should be `BindingId -> VirtualProductRef -> VirtualProductValueId/storage`, with symbol/local lookup only for ordinary values. This allows aliases/subshape aliases without duplicate product leaf regions and composes with inlined binding remapping.
- IASR-F224 — DERIVED: a metadata-only virtual alias needs explicit lexical-scope bookkeeping because it may have no runtime local slot to trigger automatic scope pruning. Do not allocate a dummy 16-byte Value solely to preserve the alias source name in release code.
- IASR-F225 — DERIVED: alias uses must aggregate into the normalized root semantic value before virtualization/materialization planning. Capture/whole-use through q must affect p's shared value even when p itself is never directly used that way.
- IASR-F226 — DERIVED: an immutable alias of a mutable binding is a value-version snapshot, not a shared reference to reusable mutable leaf storage. Before the source storage is overwritten, preserve the old version through independent leaf copy, canonical materialization, or explicit storage ownership transfer.
- IASR-F227 — DERIVED: immutable aliases of the same value/version may share one materialization cache plan, while mutable rebinds invalidate only the current-binding relation to prior cache state.
- IASR-F228 — DERIVED: exact inlining should map callee receiver/parameter BindingIds directly to caller VirtualProductRefs. This makes receiver/argument propagation a T0024/T0026 composition rather than a separate ABI representation.

Evidence: T0024; ProductPlanner binding authority/current alias behavior; M4 value/storage/version model; 04-design/alias-value-versioning.md.

## 2026-12-08 — product pattern decomposition checkpoint

- IASR-F229 — SOURCE-CONFIRMED: ProductPlanner creates binding candidates only for name patterns. Tuple/Record/nominal product destructuring declarations therefore cannot currently own a virtual product producer/destination even when the initializer shape is statically exact.
- IASR-F230 — SOURCE-CONFIRMED: anonymous Tuple declaration destructuring currently requires a whole subject Value, scratch storage, runtime Tuple class/arity checks, and behavioral element reads; Record destructuring similarly performs class/key lookup work.
- IASR-F231 — SOURCE-CONFIRMED: semantic pattern analysis already carries exact structural coordinates. Nominal Data declaration patterns can be certified statically irrefutable and projected as ExecutablePattern::Product with exact Data component indices; Tuple/Record PatternResolution carries positional/labeled/key coordinates.
- IASR-F232 — DERIVED: an irrefutable exact product declaration should be classified as ProductDecomposition demand rather than an unconditional whole-value use. A known producer can write directly to staged binding destinations and publish them after successful complete pattern processing.
- IASR-F233 — DERIVED: nominal virtual Data decomposition can skip root materialization and, when exact semantic identity proves membership, the root type test; child literal/type/refutable tests must still execute. Represented Data remains excluded because component observation can execute read adapters.
- IASR-F234 — DERIVED: exact anonymous Tuple/Record destructuring needs stronger semantic shape certification before class/arity/key checks can be removed. The existing nominal declaration irrefutability mechanism is the right precedent; do not infer safety from source syntax alone.
- IASR-F235 — DERIVED: T0026 product-result propagation and destructuring should share a destination abstraction so an inlined result can write directly to pattern binding destinations rather than BuildTuple/ConstructData followed by immediate decomposition.
- IASR-F236 — SOURCE-CONFIRMED/DERIVED: Ecom query code contains multiple exact Tuple destructuring sites for projected OrderSelection results. These are real downstream candidates for T0026 + product decomposition. Tuples already stored inside List rows remain a collection-storage boundary and are not removed by local IASR alone.

Evidence: semantic pattern resolution/projection; compiler pattern lowering; Ecom query destructuring; 04-design/pattern-decomposition.md; E014.

## 2026-12-08 — exact-inline/source-free body checkpoint

- IASR-F237 — SOURCE-CONFIRMED: `InvokeResolvedAssociated` does not execute a frozen semantic target. It captures a dispatch world and binds the selected behavioral target in that world before activation. Exact semantic callable identity alone is insufficient authority for unguarded inlining.
- IASR-F238 — SOURCE-CONFIRMED: T0070 statically-selected-direct-invoke explicitly distinguishes closed-installed versus current-world/live target authority and requires world/owner guards plus authoritative resolver refill for live categories. T0022 correctly depends on this selected-target seam.
- IASR-F239 — SOURCE-CONFIRMED: portable `CallableAnalysis` preserves rich checked expression/binding/flow/pattern/case/call authority but contains no general executable runtime statement/expression body. Imported analyses explicitly drop some source-only/lowering-only products.
- IASR-F240 — SOURCE-CONFIRMED: `EffectiveCallableDefinition` persists callable origin, canonical contract, source member index and body provenance only. `SourceBody` does not embed the source body. Generated delegation/Data-component projection provenance is separately reconstructable.
- IASR-F241 — SOURCE-CONFIRMED: semantic artifact design intentionally replaces raw ParsedModuleUnit/AST syntax with checked operational authority; the current portable executable operational program applies to the restricted static-callable subset, not arbitrary runtime Telos methods.
- IASR-F242 — DERIVED: first T0022 should have explicit body lanes: source-backed runtime body; reconstructable generated body; general source-free SourceBody rejected as `SourceFreeBodyUnavailable` with T0070 selected fallback.
- IASR-F243 — DERIVED: true source-free general exact inlining needs a new validated/fingerprinted portable checked inline-body/core program, or an equivalent compiler-image product. Checked call facts alone are not enough to reproduce arbitrary runtime body semantics.
- IASR-F244 — DERIVED: inline receiver/parameter transport should reuse T0024's `BindingId -> VirtualProductRef` mapping. Evaluate receiver/arguments once first; never substitute side-effecting argument ASTs directly into callee reads.
- IASR-F245 — DERIVED: inline product returns should use T0147-style structured destinations. T0026 is therefore result-representation propagation over the same join primitive, not a separate product phi mechanism.
- IASR-F246 — SOURCE-CONFIRMED/DERIVED: Ecom `Money.plus` is a tiny expression body in `foundation.telos`, while both `reporting` and `stress` import Money from that module. Cross-module body availability is therefore a real Ecom inline requirement. Source-backed workspace compilation can be the first lane; source-free dependency parity remains a separate finish gate.
- IASR-F247 — DERIVED: strongest `reporting.summarize` accumulator result requires C0-C4 -> T0019 -> T0070 -> T0022 -> T0145 + T0026. `priceBatch` additionally needs T0023/callable devirtualization for the bound `apply` leg before T0031 should be considered.

Evidence: T0070/T0022/T0026; InvokeResolvedAssociated; CallableAnalysis artifact schema/import; EffectiveCallableDefinition; artifact manifest; Ecom foundation/reporting/stress source; 04-design/exact-inline-product-integration.md.

## 2026-12-08 — Ecom exact live Family checkpoint

- IASR-F248 — SOURCE-CONFIRMED: prefix-`&policy.apply(_)` is analyzed through a one-selector `BehavioralFamilySpec::Exact` path and projected as `CallableReferenceLoweringSpec::MakeBoundFamily`; a concrete exact no-trait/no-conditional acquisition emits `Bytecode::MakeFamily` after evaluating the receiver once.
- IASR-F249 — SOURCE-CONFIRMED: `MakeFamily` captures the acquisition-time dispatch world, validates the exact selector/access through `acquire_exact_family_authority`, then allocates `Object::Family`. `ExactFamilyAuthority` retains selector + access class + access origin, but not the selected Method or acquisition world.
- IASR-F250 — SOURCE-CONFIRMED: exact Family invocation re-enters the current dispatch world on every activation, resolves the live binding for the retained selector, rechecks acquisition authority, validates selector shape and then invokes the current selected method. Live Family is not frozen target capture.
- IASR-F251 — SOURCE-CONFIRMED: runtime Family tests explicitly prove late method/requirement replacement is observed by live Family while frozen bound-method behavior remains fixed; exact Family authority also does not widen to later overloads.
- IASR-F252 — SOURCE-DERIVED, NOT MEASURED: one `priceBatch(N)` source execution acquires one `apply` Family before the loop and invokes it N times. Thus `priceBatch(100000)` has one Family acquisition/object construction path but 100,000 live Family activation/lookup paths on the written loop.
- IASR-F253 — SOURCE-CONFIRMED: ProductPlanner visits a bound callable-reference receiver in ordinary `UseContext::Value`. Current `policy` therefore has one whole-value acquisition use and no recognized projections, so `DiscountPolicy` remains canonical under the current `NoProfitableVirtualUse` rule.
- IASR-F254 — DERIVED: T0023 must introduce a virtual-safe callable-capability receiver use rather than simply ignoring the whole use. Acquisition-time selector/access validation is semantic and must still execute at the original `&policy.apply(_)` point even when no Family object is allocated.
- IASR-F255 — SOURCE-CONFIRMED/DERIVED: the intended virtual `DiscountPolicy(1000, Money(0))` receiver directly contains nested `Money` at component index/offset 1. Removing the Family acquisition materialization barrier therefore exposes the E003 nonzero nested-coordinate case; C1/E003 is a hard T0023 pricing prerequisite.
- IASR-F256 — DERIVED: the narrow first T0023 lane can be evidence-free exact `MakeBoundFamily`, invoke-only, nonescaping local. It can validate acquisition without freezing the target, retain selector/operation compiler-side and use T0070/T0022 guarded current-world invocation rather than Object::Family.
- IASR-F257 — SOURCE-CONFIRMED: lexical access authority is stable across nested Block closure calls: `current_access_class` uses the closure's retained lexical class and `current_access_origin` its defining module; `Bytecode::Closure` inherits lexical class from the enclosing closure. This supports reconstructing exact acquisition access authority in compiler-synthesized fallback blocks for the narrow same-lexical-context lane.
- IASR-F258 — DERIVED: T0023 has an E010-like semantic-while boundary because `apply` is used inside the loop body fallback block. The fallback must compile from virtual capability metadata and capture the virtual policy receiver leaves, not expect an upvalue containing Object::Family.
- IASR-F259 — DERIVED: acquisition validation cannot be deferred to the while fallback or first invocation. A zero-trip loop must still observe acquisition failure at the source `&policy.apply(_)` statement. Any later concrete fallback representation must originate from already-acquired authority, not reacquire in a later world.
- IASR-F260 — DERIVED: for `priceBatch`, eliminating one Family allocation is secondary. The high-value composition is T0023 + T0070/T0022 + T0026, which can remove N Family activation/live-lookup boundaries on guard hits and unlock fully virtual DiscountPolicy/Money receiver/result flow.
- IASR-F261 — DERIVED: source-free capability acquisition authority and source-free exact inline body are separate. T0023 may remain viable with a selected live fallback from imported semantic authority, while general `DiscountPolicy.apply` inlining remains blocked by T0022's SourceFreeBodyUnavailable lane until a portable inline-body product exists.

Evidence: callable-reference/family-application semantic lowering; compiler MakeFamily lowering; FamilyObject/ExactFamilyAuthority; activate_acquired_exact_family; live Family runtime tests; lexical access authority/Block closure inheritance; Ecom stress/policies; 04-design/virtual-callable-capability-integration.md; E015.
