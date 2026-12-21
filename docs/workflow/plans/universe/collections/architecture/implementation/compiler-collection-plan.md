# Compiler integration plan for source-authored collection optimizations

## Current compiler architecture

`telos-core` compiles AST directly to bytecode. It does not currently have a general SSA/MIR optimization layer.

Existing optimization/fact mechanisms are therefore the precedent:

- `compiler/lib/product_opt.rs` — AST pre-pass producing a per-function `ProductFunctionPlan` stored in `FunctionState`;
- `compiler/boundedness.rs` — syntax + immutable-binding facts carried through `const_fact_scopes`;
- `compiler/inliner.rs` — guarded source-level selector fast paths preserving ordinary dispatch fallback;
- semantic `ModuleLoweringSemantics` — authoritative BindingId, resolved invocation, send-site, product, evidence and type facts;
- chunk side tables — executable send-site metadata orthogonal to bytecode.

Collection optimization should reuse these patterns rather than introduce a second compiler.

## Proposed module

```text
telos-core/src/compiler/lib/collection_opt.rs
```

Owned by the AST-to-bytecode compiler.

Initial responsibility:

1. short-lived List replacement virtualization;
2. normalized/proven index facts local to one function;
3. iterator/cardinality call-site plans once concrete iteration specialization exists.

Do not put stable ordering/FrozenOrder here; that is semantic/VM evidence.

## FunctionState additions

Conceptual:

```rust
pub(crate) struct FunctionState {
    ...
    pub(crate) product_plan: ProductFunctionPlan,
    pub(crate) collection_plan: CollectionFunctionPlan,
    pub(crate) active_virtual_lists: BTreeMap<u16, ActiveVirtualList>,
}
```

`collection_plan` is built next to `product_plan` when compiling:

- a member/function/block body;
- the top-level module body.

Keep an independent optimization-mode seam so differential verification can disable collection optimization without disabling product optimization.

## Semantic authority

### Bindings

Use `ModuleLoweringSemantics.bindings: BTreeMap<SourceRange, BindingId>`.

Never resolve local names/scopes independently in the optimizer.

### Canonical List identity

Use:

```rust
telos_semantic::core_surface::universe_declaration(
    telos_native_meta::UniverseKey::List
)
```

and resolved invocation/type-form evidence.

Do not recognize a class merely because its source spelling is `List`.

### Send identity

Use semantic resolved invocation / exact callable information where available.

A candidate `rawPush` or `rawReplaceSlice` use is admitted only when lowering proves it is the canonical List operation expected by the optimization. Unknown/overridden/dynamic sends reject virtualization.

## Dispatch soundness prerequisite

The List constructor and internal raw methods are ordinary Methods, not final merely because they are native/internal. There is currently no general DispatchWorld binding-guard bytecode analogous to the sacred Bool/Block guards.

Therefore Phase A uses the staged exact-binding design in `dispatch-fastpath-guards.md`:

- guard canonical `List.class::call()` at the original constructor boundary;
- guard canonical `rawPush` at its original send boundary;
- guard canonical `rawReplaceSlice` at its terminal send boundary;
- on a later guard failure, materialize the hidden canonical List state proven by earlier successful guards and execute the original current-world send.

This preserves independent behavior publication between source sends rather than freezing one DispatchWorld across the whole optimization region.

## Phase A — virtual empty/singleton List replacement

### Candidate shape

Source example:

```telos
let mut replacement = List<T>()
replacement.rawPush(value)
receiver.rawReplaceSlice(start, end, replacement)
```

or empty replacement with no push.

### Candidate requirements

- local binding only;
- initializer is exact canonical List construction;
- binding is not captured;
- binding is not reassigned to a new List/value;
- allowed mutations are zero or one canonical `rawPush`;
- exactly one terminal use as canonical `rawReplaceSlice` replacement argument;
- no whole-value observation before terminal use;
- no method/property/index call on candidate other than admitted operations;
- no pack expansion / reflection / return / argument escape;
- candidate does not cross a nested block boundary;
- candidate does not cross a control-flow join whose virtual contents differ.

Initial states:

```text
Empty
One(Value)
Materialized
```

### Negative control

`List.removeAll(where:)` builds an arbitrary retained List in a loop. It fails the single-push/cardinality rule and materializes normally.

### Source methods expected to optimize

- prepend;
- clear;
- insert;
- remove;
- popFirst;
- popLast.

### Evaluation and dispatch order

Virtualization must preserve:

1. a current-world binding check at the original List constructor send boundary;
2. pushed value evaluation exactly once at its original rawPush boundary;
3. a current-world rawPush binding check at that same boundary;
4. start/end expressions exactly once in source order;
5. receiver evaluation exactly once;
6. a current-world rawReplaceSlice binding check at its original terminal boundary;
7. ordinary fallback behavior when any guard fails;
8. rawReplaceSlice failure/commit semantics.

A guard that passes at the constructor does not authorize later raw sends: each erased ordinary activation is guarded independently.

D029 closes the allocation-failure question for this exact pattern: ordinary `List()` + `rawPush` has no catchable guest allocation failure to preserve; host OOM is fatal. Explicit capacity/reservation APIs are outside this optimization and remain observable.

## Bytecode/runtime representation

Prefer not to add a Telos-visible selector.

First investigate attaching a fast-path recipe to the existing ordinary send-site metadata so the VM can attempt the mechanical specialization only after resolving the current binding. This naturally reuses the send's DispatchWorld capture and ordinary fallback. If that cannot represent staged virtual-object materialization cleanly, add one generalized `GuardDispatchBinding` bytecode/executable side table—not a List-specific guard.

Options in order:

### A. Existing Invoke with compiler-private replacement descriptor

Add a bytecode/internal primitive lane that identifies Empty/One without materializing a List.

### B. Dedicated VM-private splice opcodes

```text
ListSpliceEmpty
ListSpliceOne
```

These are acceptable only as compiler-private lowering of the already-ratified `rawReplaceSlice` semantic seam. They are not new source operations.

### C. Primitive-call metadata

Attach a replacement-shape side record to the rawReplaceSlice invocation.

Choose based on bytecode architecture/code-size. Source semantics are identical.

## Phase B — proven indexed access

### Why this is a different analysis

Index facts are flow-sensitive rather than escape-sensitive.

Examples:

```telos
let n = self.size
let mut p = index
if p < 0 { p = n + p }
if p >= 0 and p < n {
    self.rawAt(p)
}
```

The compiler can prove `p` canonical on the dominated path.

### Initial scope

Do not build a general theorem prover.

Recognize canonical local patterns emitted throughout Universe collection source:

- `i = 0; while i < n; i = i + 1`;
- negative-index normalization followed by lower/upper guard;
- child index from bounded binary-search loop;
- storage index from fixed fanout arithmetic when operands have proven ranges.

### Proof record

Conceptual:

```rust
struct ProvenIndexSite {
    access_range: SourceRange,
    receiver_binding: Option<BindingId>,
    normalized_index_binding: BindingId,
    length_source: LengthAuthority,
}
```

### Mutation invalidation

Proof remains valid only while logical length authority is stable.

Immutable/fixed length:

- Vector;
- Slice extent;
- Array length;
- Bytes length;
- FrozenStorage.

Mutable length:

- List;
- Buffer;
- BoundedStorage.

Any unknown call that may alias a mutable-length receiver conservatively kills the fact.

Do not use value mutation (`rawSet`) as a length invalidator when receiver identity is known.

## Phase C — iteration cardinality

### Do not overload boundedness

`boundedness.rs` currently proves only termination class:

```text
Bounded / Unbounded / Unknown
```

Many useful collection sizes are runtime-known, not compile-time integer literals.

Adding `Exact(usize)` to `SourceFacts` would therefore solve only literals and could tempt the compiler to re-evaluate source expressions to obtain size.

### Correct representation

Semantic yield cardinality is a **call-site codegen plan** tied to an already-evaluated source/cursor.

Conceptual:

```text
CardinalityPlan
  Unknown
  ExactFromSourceSize
  UpperBoundFromSourceSize
  UpperBoundFromSourceCapacity
  ExactLiteral(n)
  UpperBoundLiteral(n)
  Take(sourcePlan, n)
  Skip(sourcePlan, n)
  Min(leftPlan, rightPlan)
```

It is valid only when the collection contract makes the corresponding size/capacity fact a true statement about successful yields.

Keep non-semantic allocation heuristics separate:

```text
ReservationPlan
  None
  Semantic(cardinality)
  CurrentSourceSizeHint
  SourceCapacityUpperBound
```

This distinction is essential for live mutable iteration:

- current List source re-reads `size` on every `next`; its initial size is only a reservation heuristic unless List later ratifies snapshot/fail-fast semantics;
- Buffer is explicitly live by specification, so initial size is not cardinality, while fixed capacity is a valid upper bound;
- current MutableBag is explicitly live; R005 must ratify fail-fast semantics before its initial total count can be used as exact ordinary-exhaustion cardinality;
- MutMap/MutSet are fail-fast, so their initial size is exact on the path that reaches ordinary exhaustion, but version checks remain mandatory.

At codegen, source expression is evaluated once into the same scratch/local used for iteration. Any size/capacity read comes from that evaluated value; the optimizer never duplicates the original source expression.

### Reservation is advisory, not a new failure boundary

Do not implement a compiler hint by blindly emitting public `List.withCapacity(n)`.

That constructor intentionally applies an explicit reservation budget and maps reserve failure to a catchable resource error. The ordinary `List()` + append path can have different allocation timing/failure behavior.

For optimization, reservation must be non-observable:

1. allocate the same ordinary empty List semantics as the source path;
2. ask a VM/compiler-private helper to *attempt* additional backing capacity;
3. if policy or allocator reserve rejects the hint, silently keep the ordinary List;
4. execute the exact source append loop.

This preserves semantics while still eliminating reallocations when reservation succeeds.

### Dependency

Implement only after/with concrete Iterate specialization, because an ordinary dynamic `source.toList` send can be overridden and cannot be replaced by compiler-owned collect logic without a dispatch guard.

Use the sacred-inliner model:

- prove/guard canonical Iterate/collector implementation;
- optimized path uses cardinality + builder;
- fallback performs the original send.

## Phase D — concrete cursor scalarization

Once canonical iteration is guarded/inlined:

- cursor allocation may be virtualized when nonescaping;
- cursor fields become locals;
- `next` body inlines;
- mutation-version guards remain ordinary effects;
- callbacks remain in source order.

This is structurally similar to product scalar replacement but cursor state is mutable, so use a separate planner.

## Interaction with dispatch guards

`CollectionFunctionPlan.dispatch_guards` records every ordinary send erased by a candidate. The expected callable identity comes from semantic lowering/canonical native metadata; selector spelling is insufficient.

Codegen may omit the guard only when canonical semantic finality proves that member unchangeable.

For a guard failure after earlier virtual stages, `GuardFallback::MaterializeVirtualListThenSend` reconstructs a canonical List from already-evaluated virtual state and then executes the original send in the current world.

See `dispatch-fastpath-guards.md` for publication/subclass/interception tests.

## Interaction with `boundedness.rs`

Keep `boundedness.rs` authoritative for rejection of provably unbounded exhaustors.

Collection optimization may consume boundedness facts:

- never form eager collect fast path for `Unbounded`;
- `take(n)` produces bounded pipeline;
- Unknown remains legal and simply loses reservation facts.

Do not make optimization metadata affect whether a program is accepted.

## Interaction with product optimization

Run planners independently but define precedence:

1. semantic lowering is fixed;
2. product plan;
3. collection plan;
4. bytecode emission.

If the same binding would be claimed by both planners, product virtualization wins only for true product shapes; List/cursor objects remain collection-plan territory.

Both modes need independent disable switches for differential testing:

```text
ProductOptimizationMode
CollectionOptimizationMode
```

## Instrumentation

Compiler counters:

- short Lists analyzed;
- Empty/One candidates accepted;
- rejection reason histogram;
- proven-index sites;
- proven-index kills by alias/unknown call;
- cardinality plans exact/upper/unknown;
- cursor allocations virtualized;
- optimized path vs guarded fallback code size.

VM/perf counters:

- List replacement allocations removed;
- normalized-index helper calls removed;
- result builder reallocations;
- cursor allocations;
- sends/yield.

## Required rejection reasons

Keep explicit enum values rather than one boolean:

```text
NotCanonicalList
NotLocal
Captured
Reassigned
UnknownUse
MultipleTerminalUses
TooManyPushes
PushInLoop
CrossesNestedBlock
ControlFlowDiverges
DynamicDispatch
ExplicitReservationOrResourceOperation
```

This makes optimization failures auditable.

## Tests

### Planner/unit

- canonical prepend/insert/remove patterns accepted;
- `removeAll` rejected;
- user-defined class named List rejected;
- aliased temporary rejected;
- captured temporary rejected;
- two pushes rejected in v1;
- terminal replacement twice rejected;
- unknown method call rejected.

### Compiler differential

Compile with collection optimization off/on and compare:

- output values;
- callback trace;
- errors;
- mutation versions;
- GC behavior;
- source spans/tracebacks where relevant.

### Disassembly

Golden tests prove optimized List methods contain no temporary List allocation while fallback/general replacement remains.

## Edit map

Likely production files:

```text
telos-core/src/compiler/lib/collection_opt.rs       new
telos-core/src/compiler/lib/state.rs                plan + active virtual state
telos-core/src/compiler/lib/mod.rs                  planner setup/mode
telos-core/src/compiler/lib/expr.rs                 specialized use emission
telos-core/src/compiler/lib/scope.rs                invocation metadata helpers
telos-core/src/compiler/boundedness.rs              consume only, do not overload
telos-core/src/bytecode.rs                          only if VM-private op chosen
telos-core/src/vm/*                                 VM-private splice/index lowering
telos-core/src/primitive/list.rs                    existing semantic seam fast paths
```

Exact file set depends on whether Option A/B/C is selected after disassembly.

## Acceptance

The implementation is successful when ordinary Telos List/source iteration becomes faster **without**:

- new user-visible unsafe operations;
- selector-name guessing;
- bypassing ordinary dispatch;
- changing callback/error order;
- moving List algorithms into Rust;
- weakening unbounded-iteration diagnostics.
