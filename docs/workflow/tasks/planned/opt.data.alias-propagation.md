---
ticket_code: T0024
---

# opt.data.alias-propagation — Propagate virtual transparent products through immutable aliases

## Live-tree reconciliation — 2026-12-21

**Lifecycle** PLANNED. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** compiler/lib/product_opt.rs::ActiveVirtualProduct owns virtual slots; decide_product_optimization rejects unsupported candidate uses.

**Remaining** After attribution, test direct aliases and nested subproduct aliases across scope exit and branches. Preserve root materialization decisions and avoid allocating solely for an alias copy.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Rank: **10 of 26**  
Priority: **P1**  
Estimated effort: **M–L**  
Expected benefit: **High where alias boundaries are material**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Executive target

Allow immutable aliases of an already-virtual transparent product to refer to the same virtual leaf storage instead of forcing a whole-value materialization.

Canonical motivating shape:

```telos
let money = Money(total)
let result = money
result.minorUnits
```

Target representation:

```text
money  ─┐
        ├──> VirtualProductRef { leaves: [slot N], shape: Money }
result ─┘
```

rather than:

```text
money leaves
 -> materialize Money
 -> store result as ordinary Value
 -> GetDataComponent
```

The same model should support aliases of a statically known nested transparent subproduct.

## Why current LANG005 behavior creates an alias boundary

The current optimizer is construction/binding-centric.

`ProductPlanner` recognizes a candidate when a local binding's initializer itself has a resolved product construction shape. A simple initializer `let q = p` is not a new construction, so `q` has no independent `VirtualShapePlan`.

Meanwhile a read of `p` in ordinary value context is recorded as a `WholeValue` use. Current code generation for a whole read of an active transparent product calls `emit_virtual_materialization` immediately.

Therefore a semantically trivial immutable alias can simultaneously:

1. count as a whole-value use of `p`;
2. fail to become a virtual candidate itself;
3. force a materialized product solely to copy the value into `q`.

This ticket removes that artificial boundary.

## Semantic basis

Transparent immutable products do not expose backing allocation identity. For Data specifically, the accepted value-product model authorizes scalar replacement, copying components, flattening, and delayed materialization.

Therefore two immutable bindings may share one virtual representation when semantic analysis proves they denote the same value and neither binding operation requires a representation boundary.

Initial scope:

- `Data`;
- `Tuple`;
- `Record`.

Do not automatically extend whole-value aliasing to `Variant` in the first slice. Exact enum virtualization currently has stricter whole-value observation rules and should retain them until separately justified.

## Key architectural change: decouple semantic bindings from physical head slots

Today active virtual products are effectively discovered through a local slot:

```text
resolve bare name -> local slot -> active_virtual_product(slot)
```

and `FunctionState::active_virtual_products` is keyed by head slot.

That representation is awkward for aliases because an alias should not require its own duplicate leaf region.

Move toward a model with two concepts:

```rust
struct VirtualProductStorage {
    head_slot: u16,
    leaf_count: u16,
    shape: VirtualShapePlan,
}

struct VirtualProductRef {
    storage: VirtualProductStorageId,
    subshape_offset: u16,
    shape: VirtualShapePlan,
}
```

and a binding map:

```text
BindingId -> VirtualProductRef
```

Multiple `BindingId`s may point to one storage object.

The exact internal types may be simpler, but **semantic binding identity must stop being synonymous with physical head-slot ownership**.

## Why `BindingId` should be the lookup key

`ModuleLoweringSemantics::bindings` already maps compiler source sites to canonical semantic `BindingId`.

Using `BindingId` for virtual-value lookup:

- survives shadowing;
- avoids variable-spelling heuristics;
- naturally supports aliases;
- composes with inline callee binding remapping;
- gives `opt.data.materialization-attribution` stable semantic ownership.

Local slots remain a physical storage implementation detail.

## Alias forms

### A1 — direct whole-product alias

```telos
let q = p
```

If `p` is a transparent virtual product and `q` is immutable/non-escaping, `q` points to the same `VirtualProductRef`.

No `ConstructData`, `BuildTuple`, `BuildRecord`, `SetLocal` value copy, or component load is necessary merely for the alias.

### A2 — nested transparent subproduct alias

```telos
data Outer(_ money: Money, _ id: Int)
let m = outer.money
m.minorUnits
```

If `outer.money` maps to a nested `VirtualShapePlan`, bind `m` to:

```text
same storage
+ subshape leaf offset
+ nested Money shape
```

without rematerializing `Money`.

### A3 — alias chain

```telos
let b = a
let c = b
let d = c
```

Normalize to one root/storage reference. Do not create chains that make every read walk several alias nodes.

### A4 — inline receiver/parameter aliases

After `opt.data.inlined-call-scalarization`, a callee parameter may already refer to caller virtual product leaves. An immutable local alias inside the inlined body should reuse the same mechanism.

This is one reason to make alias propagation a generic `BindingId -> VirtualProductRef` facility rather than an AST-only peephole.

## Ineligible alias forms

Initially reject/materialize for:

- mutable alias binding;
- reassigned source or alias;
- assignment through a pattern whose identity cannot be proven;
- opaque closure capture;
- global/module binding;
- field/collection/index storage;
- dynamic expansion;
- branch/phi-like value where incoming aliases differ (owned by `opt.data.cfg-product-joins`);
- type/shape disagreement;
- alias that outlives the virtual storage's legal lexical lifetime.

## Planner architecture

Use a multi-phase product plan rather than relying on traversal order.

### Phase 1 — discover product roots

Record candidate constructions and their shapes exactly as LANG005 does today.

### Phase 2 — discover immutable alias edges

Conceptual record:

```rust
enum ProductAliasSource {
    Binding(BindingId),
    Subproduct {
        root: BindingId,
        component_path: Box<[u32]>,
    },
}

struct ProductAliasEdge {
    alias: BindingId,
    source: ProductAliasSource,
}
```

Only record an edge when semantic binding/projection authority is exact.

### Phase 3 — normalize alias graph

Resolve each alias to:

```text
root product candidate
leaf offset
subshape
```

Reject cycles or malformed graphs even if normal Telos lexical rules make cycles unlikely.

Use path compression/normalized maps so codegen lookup is O(1) or close to it.

### Phase 4 — aggregate use summaries by virtual value

Uses through every alias must contribute to the root value's escape/materialization decision.

Example:

```telos
let p = Money(10)
let q = p
opaque(q)
```

must not incorrectly classify `p` as projection-only merely because the opaque use occurs through `q`.

Aggregate:

- projections;
- whole-value uses;
- captures;
- escape/storage;
- loop depth;
- materialization causes;

across the alias equivalence class.

### Phase 5 — decide virtualization once

The root construction owns physical leaf storage. Aliases own references only.

## Code generation model

### Root binding

Compile as today:

```text
reserve leaf slots
compile constructor components into leaves
register root BindingId -> VirtualProductRef
```

### Alias declaration

For an eligible alias:

```text
evaluate no runtime value
reserve no duplicate product leaves
bind alias BindingId -> same/subshape VirtualProductRef
```

If compiler local bookkeeping requires a lexical binding entry for name resolution/debug metadata, keep that metadata without creating an ordinary runtime `Value` slot solely for the alias.

### Alias read

Resolve the read's semantic `BindingId`, then:

- projection -> load exact leaf;
- nested-product projection -> produce subshape ref/materialize only if required;
- whole-value observation -> delegate to `opt.data.lazy-materialization`;
- unsupported observation -> canonical materialization.

## Lexical lifetime and storage ownership

Aliases cannot keep a physical leaf region alive after the root compiler scope has reclaimed it.

Compute storage lifetime as the union of eligible alias lifetimes.

### Easy case

Alias is nested inside root's lexical scope:

```telos
let p = ...
{
  let q = p
  ...
}
```

`q` cannot outlive `p`; current root storage lifetime is sufficient.

### Lifetime-extension case

If an inline transform or expression form would make an alias logically live beyond the root's current physical-scope end, either:

- extend root storage lifetime deliberately; or
- materialize before the boundary.

Do not leave a `VirtualProductRef` pointing to released scratch/local slots.

## Branch and dominance rules

The first implementation should be conservative around joins.

Safe:

- straight-line alias;
- alias entirely inside one branch;
- all incoming branches provably refer to the same root/subshape.

Defer/materialize:

- join where aliases may refer to different products;
- branch-local root whose storage does not dominate the alias use;
- control flow requiring a virtual-product phi not yet represented.

`opt.data.cfg-product-joins` owns the later leaf-level join representation. This ticket must expose reusable `VirtualProductRef`/storage identity rather than inventing a competing alias-only representation.

## Interaction with `opt.data.lazy-materialization`

Aliases in the same equivalence class should share materialization state.

Conceptually:

```text
VirtualProductStorage
  leaves
  optional materialized cache

p -> storage
q -> storage
r -> storage + subshape offset
```

If `p` and `q` both reach opaque whole-value uses, `opt.data.lazy-materialization` should materialize the root once when semantically sufficient and reuse it.

A subproduct alias may need its own nested-materialization cache because materializing the outer product is not always required to pass the nested value.

## Interaction with exact inlining and inlined-call scalarization

Exact inlining introduces synthetic callee binding instances.

Alias identity should therefore support:

```text
InlineBindingId = (inline_instance, original BindingId)
```

or equivalent remapping.

`opt.data.inlined-call-scalarization` can then treat:

```telos
fn f(p: Money) {
  let q = p
  q.minorUnits
}
```

as a projection of the caller's original Money leaves.

## Interaction with const/static facts

Current compiler code may associate constant facts with immutable names.

An alias-elided binding still needs equivalent const/static fact propagation where those facts affect later lowering.

Do not make removal of the runtime local accidentally remove compile-time fact visibility.

## Debugging/reflection considerations

Ordinary source locals are not language-level heap identities, but tooling/debug builds may expect local names.

Policy:

- runtime semantic optimization may omit alias storage;
- debug metadata may map multiple source bindings to the same virtual storage/derived value;
- if a debugger requires materialized value inspection, synthesize it for debugging rather than disabling release optimization globally.

Do not make debug local presentation a hidden language-semantic alias identity.

## Detailed implementation sequence

### Phase A — attribution gate

Use `opt.data.materialization-attribution` evidence to confirm alias-induced whole-value materialization is material. If negligible, keep this ticket P1/deferred.

### Phase B — introduce binding-to-virtual-ref abstraction

Refactor current head-slot lookup without changing optimization decisions.

Required regression: existing LANG005 tests produce identical bytecode/behavior before alias support is enabled.

### Phase C — direct alias planning

Recognize `let q = p` for immutable transparent virtual products.

Aggregate q's uses into p/root decision.

### Phase D — direct alias codegen

Elide runtime alias materialization/local copy and map q to root storage.

### Phase E — nested subproduct aliases

Recognize exact component path whose target is `NestedProduct`; bind alias with offset/subshape.

### Phase F — alias chains and normalization

Flatten chains and test many aliases without compile-time lookup blowup.

### Phase G — integrate lazy-materialization state

Make root aliases share cached materialization where applicable.

### Phase H — inline-region aliases

Allow `opt.data.inlined-call-scalarization` callee parameters/locals to use the same virtual reference machinery.

## Telemetry

Report:

```text
product_alias.considered
product_alias.accepted
product_alias.rejected_by_reason
product_alias.direct
product_alias.subproduct
product_alias.chain_depth_before_normalization
runtime materializations avoided by alias
runtime component projections avoided by alias
```

Rank 3's materialization attribution should identify alias-related boundaries before/after.

## Correctness matrix

- direct Data alias;
- direct Tuple alias;
- direct Record alias;
- nested Data subproduct alias;
- mixed nested Data/Tuple/Record;
- long immutable alias chain;
- alias used only for projection;
- alias and root both projected;
- alias reaches opaque whole-value use;
- source captured -> materialize/decline;
- mutable alias rejected;
- reassigned source rejected;
- branch-local alias;
- ambiguous branch join rejected;
- root scope/lifetime boundary;
- inline parameter alias;
- forced GC with virtual leaves;
- debug/source metadata mapping.

## Structural acceptance

For a direct projection-only alias:

```text
alias-time ConstructData/BuildTuple/BuildRecord = 0
duplicate virtual leaf slots                  = 0
whole-value materialization                   = 0
runtime component lookup                      = 0
projection                                    = GetLocal leaf
```

## Failure modes

- keying aliases by variable spelling and confusing shadowed bindings;
- alias use not contributing to root escape analysis;
- duplicate leaf storage defeating the purpose;
- root leaves released while an alias still references them;
- nested subshape offset computed against the wrong root;
- aliasing a mutable/reassigned value;
- treating two branch alternatives with equal type as the same value;
- enum whole-value semantics broadened accidentally;
- const/debug metadata lost because no physical alias local exists.

## Non-goals

- mutable reference alias analysis;
- general SSA value numbering;
- virtual product phi nodes across arbitrary CFG joins (`opt.data.cfg-product-joins` owns that extension);
- enum whole-value aliasing in the first slice;
- escaping closure capture;
- changing product equality/identity semantics;
- materialization caching itself (`opt.data.lazy-materialization`).

## Start/finish gate

Begin after `opt.data.materialization-attribution` confirms alias boundaries matter, or as a prerequisite for `opt.data.inlined-call-scalarization`.

The ticket closes when immutable direct/subproduct aliases can share one virtual product storage safely, all alias uses contribute to root materialization decisions, and no runtime materialization is introduced solely to copy a transparent value between local names.

## Planning links

- [optimization/data/evaluation/checkpoints/README.md](../../plans/optimization/data/evaluation/checkpoints/README.md)
