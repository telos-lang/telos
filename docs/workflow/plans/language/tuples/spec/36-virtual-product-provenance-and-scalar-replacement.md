# Virtual product provenance and scalar replacement

**Status:** Draft normative optimization architecture; implementation choices remain subject to qualification.
**Depends on:** 08-structural-accessor-semantic-identity.md, 09-structural-accessor-lowering.md, 12-runtime-intrinsic-tuple-members.md, 14-runtime-tuple-physical-representations.md, 15-o1-tuple-views-and-slicing.md, 16-tuple-realization-materialization-and-escape.md, 17-invocation-windows-and-tuple-rest-capture.md, 22-lazy-metadata-backed-reflection-tuples.md, 25-tuple-lookup-and-slice-shape-calculus.md, 27-portable-checked-tuple-evidence.md, 30-tuple-executable-instructions-and-validation.md, 35-private-lane-and-argument-machinery-consolidation.md.
**Owns:** Compiler virtual product identity, origin/constituent mapping, eligibility, scalar replacement and use classification. 16 owns semantic realization and escape; 37 owns operation composition; 38 owns execution of realization plans.

## Scope

Extend the existing representation-aware product optimizer, not a parallel Tuple-only optimizer, selector resolver, semantic relation engine or general-purpose optimizing IR. A virtual product is an already evaluated semantic value whose required observations can be implemented without a general first-class carrier. Virtuality is not synonymous with a list of scalar slots: a bounded window or authenticated metadata sequence may be virtual without enumerating all constituents.

The optimizer cannot change the canonical checked type, presence, fixed-slot evidence, errors, or actual result recipe. Optimization rejection is not a source diagnostic, a reason to widen a checked type, or permission to skip mandatory semantic computation.

## Source-grounded baseline

| Production source | Existing mechanism |
| --- | --- |
| telos-core/src/compiler/lib/product_opt.rs | ProductPlanner, ProductFunctionPlan, CandidateBinding, VirtualShapePlan, VirtualComponentPlan, ActiveVirtualProduct, ProductUseSummary, MaterializationReason |
| telos-core/src/compiler/lib/mod.rs | Plan creation for bodies; local binding allocation and emission |
| telos-core/src/compiler/lib/state.rs | Per-function plan and active_virtual_products keyed by head slot |
| telos-core/src/compiler/lib/expr.rs | Ephemeral and active property projections, whole-value realization |
| telos-core/src/compiler/lib/match_expr.rs | Exact virtual variant pattern path |
| telos-core/src/compiler/lib/scope.rs | Pruning active virtual products outside live locals |
| telos-core/src/modules/semantic_lowering.rs | Bindings, anonymous product specs, associated/invocation and intrinsic evidence |
| telos-core/tests/core/compiler/product_optimization.rs | Existing decision, exact runtime type, nested products, ephemeral projection and enabled/disabled tests |

Current virtual kinds include Data, Tuple, Record and Variant. The planner walks lexical AST with checked ModuleLoweringSemantics, not a CFG-wide SSA analysis. It builds fixed construction plans, recursively flattens some nested shapes, treats other children as ordinary Value leaves, and currently caps flattened leaves at 8 with a recursion cutoff at depth > 4. These are implementation budgets, not semantic arity or nesting limits.

The binding decision conservatively rejects global/mutable/reassigned/captured bindings, opaque expansions, multiple whole uses, repeated-loop whole use and nonprofitable candidates. Variant virtualization is restricted to exact pattern use without whole-value observation. Whole-value reads of transparent products call emit_virtual_materialization; projections use GetLocal or materialize a nested subshape. The existing virtual Tuple construction spec carries a finite positional count, labels, layout and runtime type recipe. It does not describe an arbitrary open runtime sequence.

IASR research under research/optimization/immutable-aggregate-scalar-replacement/04-design (virtual-aggregate-model, alias-value-versioning, represented-component-soundness, profitability-model) contains source-grounded provisional designs. Its 10-final/selected-architecture.md is empty at this inspection. The architecture below is a Stable Tuples proposal that consumes those constraints; it does not claim the broader IASR architecture is ratified or implemented.

## Distinct identities and authority

The logical model separates four domains:

~~~rust
struct VirtualProductRef {
    definition: VirtualDefinitionId,
    visible: VisibleProductProjection,
}
struct VirtualValuePlan {
    checked: CheckedProductAuthority,
    exact_recipe: Option<RuntimeTypeRecipeRef>,
    origin: ProductOrigin,
    availability: ConstituentAvailability,
    obligations: ProductObligations,
}
struct VirtualBinding {
    binding: BindingId,
    version: BindingVersion,
    value: VirtualProductRef,
}
~~~

Illustrative interfaces, not required concrete Rust definitions. VirtualDefinitionId identifies a static compiler definition, not a particular dynamic evaluation. BindingId identifies the lexical binding; BindingVersion distinguishes compiler-visible reaching definitions. Each execution of a definition in an activation or loop iteration establishes a new dynamic value instance. Physical locations describe constituent storage, not identity. Neither the definition ID nor a binding version alone proves that a prior execution's contents or cached carrier are still available. For example, a loop with 100 executions has one static construction definition and 100 dynamic evaluations; no per-iteration compiler ID is required. A stable root/metadata snapshot may support multiple instances and visible projections. These compiler-local identities are not guest object identities, content hashes or portable semantic handles.

A checked receiver type may be open or a union, while the evaluated value has a finite visible shape. Keep the canonical checked type distinct from the exact runtime recipe and from what the optimizer knows about shape/counts. An exact count may be a runtime length, not a compile-time constant. A known element type does not prove an element exists.

## Origins and constituent providers

| Origin | Required authority | Constituent provider |
| --- | --- | --- |
| Fixed construction | Checked contribution plan, finite exact layout and type recipe | Evaluated Value leaves or nested subshapes |
| Existing realized root/view | Authenticated stable Value and visible coordinates | Representation-neutral product read |
| Frame-local rest window | Admitted residual argument mapping, live content and owner | Borrowed lane ranges or verified mapping |
| Metadata sequence | Exact authenticated producer, committed snapshot/environment | Count, label and selected descriptor reifier |
| Derived lane/slice | Parent origin plus proven or normalized visible transform | Composed mapping, not new semantic authority |
| Composition | Ordered evaluated contributions and admission/duplicate proof | Segments or bounded scalar leaves |

Unit is canonical immediate; no positive-arity virtual storage or carrier allocation is needed to denote empty results. A zero-length result still has to discharge all preceding evaluation and failure obligations.

A bounded scalar leaf provider can retain a materialized nested product as one Value leaf. A virtual nested subshape is different: it has an independent product boundary and its own recipe. Do not flatten semantic nesting. Dynamic windows and metadata cannot be enumerated into a leaf table simply to fit MAX_VIRTUAL_PRODUCT_LEAVES. Keep them compact as ranges/mappings, with separately bounded planning complexity. Private argument builders are unfinished mutable state, never a complete virtual immutable product.

## Coordinate and source-order mapping

Source contribution order, visible logical lane coordinates, nested path, and physical leaf slots are independent. Use the checked construction plan (27) to relate them. Evaluate every required child and label/key exactly once in source order; reserve labels before corresponding payload when required. Construction can publish a virtual value only when complete on the normal path.

A logical path contains family-appropriate coordinates: Tuple uses Positional(i) or Labeled(i), Data uses the authenticated declared component, Record its canonical field mapping. A path through nested products preserves each boundary. A single total-order index is not a general fixed labeled coordinate on an open Tuple. Resolve lane coordinates against the actual visible shape/mapping, never hidden backing coordinates.

For the existing recursive scalar layout use child-local offsets: every child plan starts at zero, and its parent edge stores the child's base relative to the parent. Compose each edge exactly once with checked arithmetic. For each node, scalar entries occupy one leaf and nested entries occupy their child leaf_count; these ranges partition [0, leaf_count) with no overlap or holes. Logical coordinates are unique and cover the required components; the root reservation contains the full span. Validate offsets, span ends, frame capacity and operand width before emission. Alternative physical encodings require an explicit equivalent mapping proof, not mixed offset conventions.

Example: outer (a, (b, (c, d))) has outer leaf 0 for a, nested offset 1; inner b local offset 0, its nested offset 1; c/d local offsets 0/1. The outer path P1/P1/P1 resolves to 1+1+1 = 3. A nested whole observation uses the corresponding subshape recipe, not leaf zero.

### Checked contribution mapping and projection closure

The current static Tuple collector in telos-core/src/modules/semantic_lowering.rs:8310–8339 admits only static labels and no expansions; its AnonymousProductConstructionKind::Tuple has positional_len and labels but no general source_to_logical map. This does not establish an existing computed-key evaluation bug. Future lowering must consume the ordered checked contribution product in 27. Keep source event order, logical lane coordinate, constructor input order and physical storage offset separate; an evaluated key is not a value leaf. Computed static keys preserve their required evaluation and reservation semantics. If a mapping or event is unavailable, reject optional virtualization before committing any emission.

Classify each complete checked path against the constituent provider:

~~~rust
enum ProjectionPlan {
    Scalar { offset: LeafOffset },
    VirtualSubshape { offset: LeafOffset, shape: VirtualShapeRef },
    MaterializedLeaf {
        offset: LeafOffset,
        remaining: CheckedProjectionPath,
    },
    Unsupported,
}
~~~

The third case loads the existing Value and executes the remaining ordinary checked operations, including representation-sensitive reads. For example, Pair(p, Point(30, 40)).first.x may encounter a materialized p before the final x access. Do not treat that boundary as a missing path or substitute its first leaf. Verify every use, including a path ending at a nested product, before choosing persistent or ephemeral virtualization. Unsupported optional plans use ordinary checked lowering; missing mandatory authority is not an optimization miss. Use the same classification for planning, emission and reconstruction (38).

## Baseline audit obligations before extension

These are source-inspection findings, not newly executed failing tests.

| Site | Observed implementation | Required qualification/correction |
| --- | --- | --- |
| build_virtual_shape | Recurses with accumulated leaf_offset; child plan stores offsets while traversal/emission also adds parent offsets | Prove consistent coordinate convention; nonzero nested offsets, mixed nesting and frame capacity |
| Tuple literal planning/emission | Enumerates source entries as logical indices; matches checked finite spec | Require checked source-to-lane mapping and label reservation/effect authority; no AST-only guessing |
| GetProperty ephemeral emission (expr.rs) | scalar_offset_for_path(...).unwrap_or(0) | Never silently select leaf zero for missing/non-scalar path; select valid scalar/subshape or checked fallback |
| ProductPlanner::finish_plan | Binding decisions honor mode; ephemeral map returned directly and GetProperty consumes it | Independently qualify Disabled mode for ephemeral paths; gate all optional product optimization decisions |
| Associated GetDataComponent path | Existing planner recognizes declared Data component projections | Extend using new checked Tuple lane evidence; not name-only recognition or raw flat index |
| Nested Data constructor | Planner does not visibly consult complete admitted representation-sensitive component authority in inspected paths | Qualify effectful represented initialization/read, including imported declarations; conservatively stop flattening where authority is missing |

The independent audit (../scratch/independent-audit-specifications-36-43.md, O-A01–O-A04) establishes source-level counterexamples: a three-leaf (a,(b,c)) plan stores c at 2 and adds parent edge 1, selecting 3; use accounting discards DataProjection paths; ephemeral admission does not validate scalar/subshape paths and Disabled does not gate its returned map. Existing nested mixed-product test returns constant 200; the nested Data test uses preconstructed children. Neither establishes recursive direct projection coverage. These findings are not newly executed guest failures. Do not enable broader scalar replacement on top of an unverified baseline. Retain existing tests, add source/runtime/bytecode probes for these cases, and correct confirmed defects in their owning implementation work. A passing scalar-only or shallow-nesting case is insufficient.

## Eligibility and effect preservation

Eligibility precedes profitability. Require a complete checked construction or producer authority; no opaque expansion or unresolved contribution is silently treated as a fixed finite scalar plan. Require stable constituent availability, validated type/recipe, source mapping, and consumer-specific operation authority. A virtual product may only answer observations for which it has a valid provider. On unsupported uses realize under 38.

A Data child may contain represented storage with effectful StorageRepresentation.initialize/read. Do not suppress, delay or repeat those calls by treating its logical source argument as an interchangeable Value leaf. Use complete admitted semantic attribute authority across source and artifact dependencies (not caller-local installation plans). Either preserve exact adapter execution and result/effects or leave that child as an ordinary materialized Value; if the parent itself is sensitive, conservatively reject virtualization. Tuple's immutable structure does not make arbitrary component operations pure.

A Tuple allocation may be omitted, but arbitrary child effects, type checks, key/label validation, expansion errors and cancellation/safepoint obligations are not dead by virtue of unused components. Independent DCE requires its own proof. Preserve language-defined error order, exact runtime type and ordinary equality/exactness semantics.

## Uses, aliases and control flow

Classify checked uses by canonical BindingId/site, not variable name. Extend ProductUseSummary or its successor to distinguish scalar projection, subshape projection, count, canonical lookup/slice, iteration, expansion, forwarding, exact type observation, whole Value demand, capture, reassignment and unknown uses. Store the needed path, operation authority and lifetime requirements; a count alone is not sufficient to reconstruct the transformation.

Direct immutable alias propagation and bounded subshape references are optional extensions, only when all alias lifetimes and consumers can be proven. Share the dynamic instance and backing; do not duplicate leaf slots merely for a name. Aggregate uses by reaching definition/version with proof of dynamic availability. Initial conservative ordinary realization is allowed for aliases outside required positive scenarios (42). Keep current conservative materialization for mutable/reassigned/captured, ambiguous join and opaque call cases until explicit versioned dataflow support exists (38).

A later join can preserve virtuality if every reachable predecessor establishes a compatible product identity/recipe and demanded constituents in safe common storage. Mutable reassignment needs RHS evaluation against the old version and atomic new-version publication; immutable aliases retain the old value. Loops require distinct dynamic value versions even if static candidate ID repeats. Neither optimization budgets nor mere lexical scope depth prove these properties.

## Planning and profitability

Reuse ProductPlanner and per-function lowering integration for first slices. Separate eligibility rejection, transformation selection, materialization frontier and physical cost. Keep existing conservative bounded policies until measured. Consider virtual frame slots/live range, code size, compile-time work, representation density, root/view retention, materialization frequency and actual dynamic hotness. A compact Tuple root may be cheaper than many long-lived Value leaves; static source use count is not runtime allocation count.

Bound recursion, leaf count, mapping size, aliases and analysis steps independently of abstract Tuple cardinality or static key magnitude. Use a checked ordinary lowering fallback selected before irreversible emission when optimization cannot prove eligibility. Do not treat a missing mandatory semantic product as an optional optimization miss (31).

## Qualification

- Fixed/nested Tuple and mixed Data/Record values, nonzero nested offsets, complete lane mapping, scalar/subshape/materialized-suffix/unsupported paths, aliases and shadowing. Force actual optimized reads and inspect reserved span/bytecode; include a depth-three direct constructor and a represented materialized child. Optional alias propagation is tested only if enabled; baseline alias semantics always apply.
- Unit, open checked receivers with finite runtime values, typed Any/Unconstrained declarations, exact generic recipe parity.
- Effectful child evaluation, duplicate reservation, represented initialization/read, imported representation authority and unknown calls.
- Disabled-mode baseline including ephemeral direct projection; missing or nested projection path must not read leaf zero.
- Frame width, leaf/depth/analysis budget and fallback; mutable/captured/reassigned baseline remains correct.
- Independent bytecode evidence, value/type/runtimeType and effects parity, actual allocation/projection counters and compiler work metrics. No performance claim from static plan selection alone.
