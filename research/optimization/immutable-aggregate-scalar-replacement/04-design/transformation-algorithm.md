# Transformation algorithm — provisional first-slice architecture

Status: DERIVED / SOURCE-GROUNDED / PRE-M3. This is not an authorized implementation plan.

## 1. Scope

The first implementation family should extend LANG005 without introducing a general SSA IR.

It should support, in order:

1. correctness repair for existing direct virtual let publication;
2. correctness gates for represented Data and semantic-while synthesized capture;
3. immutable if/match product joins;
4. same-shape mutable local rebinding with staged commit;
5. compiler-synthesized while-deopt leaf capture;
6. exact-inline result delivery into the same destination abstraction.

General source closure capture, arbitrary loop phi construction, unboxed non-inlined ABI and represented-adapter elision remain separate extensions.

## 2. Canonical compiler facts

Conceptual records:

    VirtualShapePlan
      semantic product identity
      logical component topology
      relative leaf coordinates
      leaf_count

    VirtualStorage
      head_slot
      leaf_count

    VirtualValue
      value_id
      version
      shape
      storage
      materialization_state

    VirtualBinding
      binding_id
      value_id
      mutable
      published

The first implementation does not need heap allocation for these compiler records. Compact IDs and per-function vectors/maps are sufficient.

## 3. Shape admission

Before any virtualization:

1. resolve the canonical product construction;
2. reject unsupported/dynamic expansion;
3. enforce leaf/depth budgets;
4. enforce exact semantic identity;
5. query ProductRepresentationConstraints;
6. reject any Data containing a represented component until an effect-preserving policy exists;
7. use corrected subshape-relative offsets.

A represented child of an otherwise virtual parent can remain one ordinary canonical Value leaf if evaluation order is preserved.

## 4. Private destination reservation

Never expose a new source binding merely because its leaf storage must exist before its initializer/control-flow producers.

Reserve a destination region under compiler-private symbols:

    reserve_private_virtual_storage(leaf_count)

The region is rooted ordinary Value-local storage.

After successful initializer/join completion:

    publish_virtual_binding(storage, source_symbol, binding_id, shape)

Publication:
- changes only compiler Local.name/local_names for the head slot;
- records Active/VirtualBinding state;
- performs no runtime move;
- happens after every source-visible initializer computation succeeds.

This is the same discipline as setup_pattern_frame / commit_pattern_frame.

## 5. Direct constructor let

Current LANG005 becomes:

    storage = reserve_private_virtual_storage(shape.leaf_count)
    compile constructor leaves into storage
    publish binding
    return

Constructor arguments continue to evaluate in source order.

If evaluation raises/non-locally exits, publication is never reached and the private region dies with ordinary frame unwinding.

## 6. Immutable if/else join

For:

    let p = if c { P(a) } else { P(b) }

planner produces:

    ProductJoinPlan {
      shape
      destination
      predecessors
    }

Lowering:

    storage = reserve_private_virtual_storage(L)
    compile c
    branch else

    then:
      compile predecessor into storage
      jump join

    else:
      compile predecessor into storage

    join:
      publish p

Each reaching predecessor must establish every required leaf.

For the initial small-shape slice, establish all leaves. Demand-pruned joins can follow after attribution.

An early-return/raise predecessor need not write destination leaves because it never reaches the join.

## 7. Match join

Generalize the existing scalar $match_result pattern:

    result leaf region = L slots

Each successful arm:
- evaluates/matches under its arm scope;
- writes every join leaf;
- releases arm-local scratch;
- jumps to the common continuation.

After the end label, publish/read the virtual result.

No separate phi object is required.

## 8. Materialized incoming edge

Initially reject materialized incoming values unless exact identity is proven and canonical decomposition is explicitly requested.

A legal bridge:

    canonical Value
      -> logical component projections
      -> join leaves

Represented Data remains excluded because those projections may run effectful read adapters.

For non-represented products, the bridge is a profitability choice, not a legality requirement.

## 9. Mutable binding initialization

For:

    let mut p = P(...)

if every reachable assignment is proven same exact shape and no unsupported capture/representation condition exists:

    storage = reserve private stable leaf region
    compile initial leaves
    publish mutable virtual binding
    version = 0

The persistent region is reused physically, but semantic versions are distinct values.

## 10. Mutable reassignment

For:

    p = RHS

never overwrite persistent leaves while RHS may observe p.

Lowering:

    stage = reserve temporary leaf region after persistent storage
    compile RHS leaves into stage using old p
    // no guest code after staging begins commit
    for each leaf:
        GetLocal(stage[i])
        SetLocal(p.storage[i])
        Pop
    release stage
    p.version += 1
    invalidate materialization cache

The commit sequence is compiler-internal direct local stores.

If RHS raises before commit, persistent leaves retain the old value.

## 11. Parallel-copy optimization

Do not implement cycle scheduling first.

The staging algorithm is correct for:

    p = P(p.second, p.first)

and arbitrary overlapping old-leaf reads.

After measurement, a copy scheduler may:
- forward non-overlapping dead sources directly;
- topologically order acyclic moves;
- use one cycle scratch.

Correctness must remain equivalent to full staging.

## 12. Alias snapshot

For:

    let old = p
    p = P(...)

old denotes the prior immutable semantic value.

Do not bind old directly to p's reusable storage.

Allowed policies:

1. copy old leaves into independent virtual storage;
2. materialize old canonically;
3. reuse a prior immutable storage/value ID if p itself had not yet adopted reusable mutable storage.

T0024 should eventually select among these based on use demand.

## 13. Version and cache model

A mutable binding's physical region is not the semantic value identity.

Conceptually:

    version 0 -> storage S
    version 1 -> storage S
    version 2 -> storage S

Cached canonical materialization is keyed by value/version, not storage S.

On reassignment:
- old materialized objects remain valid immutable values;
- current cache becomes absent for the new version;
- aliases to old versions retain their own representation.

## 14. Semantic while

Same-function fast-path leaf operations use the persistent storage directly.

Because semantic while also has materialized deopt fallback blocks, every virtual outer product referenced by those blocks needs one of:

- conservative capture-equivalent rejection; or
- compiler-synthesized virtual leaf capture.

For the T0145 Ecom target, use the synthetic leaf-capture design rather than blanket rejection.

## 15. Synthetic deopt leaf capture

When compiling a synthesized fallback block:

    outer virtual storage leaf i
      -> ordinary UpvalueDescriptor i
      -> CapturedVirtualProduct.leaves[i]

Projection reads GetUpvalue for the selected leaf.

Whole-value boundaries rematerialize canonically from captured leaf Values.

Mutable reassignment:
- stage RHS values;
- commit with SetUpvalue per leaf.

Ordinary VM open/closed upvalue semantics provide sharing and escape lifetime.

No new runtime capture object is needed.

## 16. Source closure capture

Remain conservative for source-written closures until T0152.

The synthetic fallback mechanism proves the low-level leaf-upvalue representation, but it does not answer profitability/eligibility for arbitrary source closures.

## 17. Return / inline result destination

T0026 can reuse the same destination abstraction.

An exact inlined product result may receive a caller-provided virtual destination:

    compile_inlined_product_result(destination)

Multiple normal return paths become predecessor transfers into that destination.

This is another structured join, not a new representation system.

Do not extend across a non-inlined call boundary until T0031 is independently justified.

## 18. Exception and non-local exits

The implementation should follow a simple rule:

    no source-visible product publication before all fallible RHS work completes

For new immutable bindings, private destinations are not source-visible.

For mutable rebinds, stage before commit.

For joins, only reaching predecessors publish leaves.

Runtime frame unwinding already discards compiler-private temporary locals and closes open upvalues.

## 19. Slot allocation invariant

Persistent virtual regions must be reserved before temporary staging that may be released.

ReleaseScratchLocal removes a stack slot and shifts only higher slots/upvalue indices. Therefore:

    persistent leaves
    temporary leaves

released top-down is stable.

Never release/insert a scratch slot below a live persistent virtual region unless all affected numeric locations are rewritten.

## 20. Planner algorithm

Per function:

1. discover candidate construction shapes;
2. collect refined uses and assignment sites;
3. collect compiler-synthesized boundary facts such as semantic-while fallback capture;
4. resolve same-shape assignment/join constraints;
5. reject represented/effect-sensitive products;
6. determine snapshot aliases and whole-value boundaries;
7. select:
   - immutable virtual local;
   - immutable product join;
   - mutable stable-region product;
   - canonical materialized;
8. emit one immutable ProductFunctionPlan.

No iterative global points-to analysis is required for this scope.

## 21. Complexity target

Let:
- V = local bindings/product-producing expression sites;
- E = alias/assignment/join predecessor relations;
- L <= small leaf budget.

Planning should remain approximately:

    O((V + E) * L)

with bounded shape recursion and sparse per-binding records.

Do not introduce a whole-function dense dataflow lattice until E004/E006 demonstrate an unsupported join class worth its compiler cost.

## 22. Required correction gates before performance claims

Before treating the architecture as performance-ready:

1. repair E003 nested offset coordinates;
2. repair E011 private-before-publication virtual let semantics;
3. gate represented Data (E009);
4. repair/bridge semantic-while synthesized capture (E010);
5. implement T0019-class attribution;
6. run enabled/disabled differential fixtures;
7. then measure Ecom and rank T0145/T0147/T0026/T0152/T0031.

The correctness repairs are prerequisites, not optional optimization polish.

## 23. Commit atomicity and VM safepoints

The VM services execution control and GC before every bytecode, so a multi-leaf commit emitted as several `SetLocal` operations has safepoints between stores.

For an **uncaptured function-local** product this is acceptable:

- every fallible/guest-executing RHS operation has already completed before commit;
- `SetLocal` is a direct nonallocating write;
- no fiber switch or guest callback occurs between those stores;
- GC may run before the next store but only traces individually valid `Value` roots;
- host cancellation/deadline/budget termination is not guest-catchable and abandons/unwinds the activation.

Thus source code cannot observe a partially committed ordinary local.

This does **not** generalize to an escaping/shared multi-leaf captured product. Sequential `SetUpvalue` commits can be interrupted by host resource termination; cell unwind then closes the partially updated leaf set, and an already-escaped closure can survive into a later host drive.

Consequences:

- first T0145 slice: ordinary noncaptured locals can use staged sequential commit;
- one-leaf captured products are trivially atomic;
- general mutable captured multi-leaf products require one semantic no-safepoint commit primitive or an equivalent one-step version/storage swap;
- do not rely on ordinary runtime-intrinsic batching for this, because batching is deliberately disabled when exact per-opcode service points are required.
