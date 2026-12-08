# Alias propagation and value versioning — provisional design

Status: DERIVED / SOURCE-GROUNDED. This refines T0024 and its interaction with T0145/T0025/T0147.

## Semantic authority

`ModuleLoweringSemantics.bindings` maps declaration/read source sites to canonical `BindingId`.

That is sufficient to discover and compile direct immutable aliases without relying on variable spelling:

    let q = p

can be represented as:

    q_binding_id -> same VirtualProductValueId as p

when the initializer expression's binding read resolves exactly to `p`.

Nested shadowing remains unambiguous because each read site already carries the semantic binding identity.

## Distinguish three identities

Aliases make the M4 separation mandatory:

1. **BindingId** — lexical name/binding identity;
2. **VirtualProductValueId** — one immutable semantic product value/version;
3. **VirtualProductStorageId** — physical leaf storage currently carrying that value.

For immutable aliases:

    p BindingId ─┐
                 ├─> VirtualProductValueId V
    q BindingId ─┘
                          |
                          v
                 VirtualProductStorageId S

The alias does not create a new semantic value and need not create new product leaves.

## Direct immutable alias

Source:

    let p = Money(x)
    let q = p
    q.minorUnits

Plan:

1. construct `p` into virtual storage;
2. publish `p -> V`;
3. recognize `q` initializer as exact `BindingId(p)`;
4. publish `q -> V`;
5. aggregate q's projection use into V's use summary;
6. emit no canonical Money solely for alias creation.

## Compiler binding representation

Do not force semantic virtual aliases to be represented by duplicate leaf ranges.

Preferred architecture:

    FunctionState.virtual_bindings:
        BindingId -> VirtualProductRef

where:

    VirtualProductRef {
        value_id
        subshape_path/offset
    }

Codegen for a variable read should first consult the read site's semantic BindingId and virtual binding map. Only ordinary nonvirtual reads fall back to symbol -> local/upvalue/global resolution.

This also fixes several architectural awkwardnesses:
- multiple aliases can share storage;
- a subproduct alias needs no fake source-named head slot;
- inline remapping can target BindingId;
- cache ownership follows value_id rather than local slot.

## Scope/lifetime bookkeeping

A metadata-only alias has no runtime local slot whose removal automatically ends its compiler lifetime.

Therefore virtual binding metadata must carry lexical scope depth or an explicit scope owner and be pruned on `end_scope`.

Conceptually:

    VirtualBindingRef {
        binding
        value
        scope_depth
    }

Physical storage lifetime must dominate every alias use.

For the common nested-scope alias of an outer root, the root storage already outlives the alias.

If an optimization would make an alias outlive its current storage region, either:
- extend storage lifetime deliberately; or
- materialize before the boundary.

## Debug/local metadata

Do not allocate a 16-byte runtime placeholder solely so an alias has a source name.

If debugger/local-inspection infrastructure later requires a concrete Value slot, make that an explicit observability boundary or debug-mode policy. It should not silently defeat release-mode scalar replacement.

## Alias graph planning

Use a multi-phase local plan:

### A. Discover roots

Find exact product constructions and candidate shapes.

### B. Discover alias edges

Eligible forms:

    Binding(alias) <- Binding(source)

    Binding(alias) <- Subproduct {
        source_binding,
        exact_component_path,
    }

Only immutable lexical aliases with exact semantic authority enter this graph.

### C. Normalize

Resolve every alias to:

    root VirtualProductValue
    + optional subshape path

Use path compression or direct normalized output. Do not leave long alias chains in codegen.

### D. Aggregate uses

Every use through every alias contributes to the same semantic value's:
- projections;
- whole-value boundaries;
- captures;
- loop use;
- materialization causes.

Planner decisions are made once per semantic virtual value/root, not independently per alias binding.

## Nested subproduct alias

Example:

    let outer = Outer(Money(x), id)
    let money = outer.money
    money.minorUnits

If `outer.money` is a proven nested virtual subshape:

    money -> VirtualProductRef {
        value = outer_value,
        path = [.money],
    }

No nested Money materialization is required.

This relies on corrected E003 relative coordinates.

## Alias from a mutable binding: snapshot, not sharing

Source:

    let mut current = Money(10)
    let old = current
    current = Money(20)

`old` denotes the semantic value/version that `current` held at the alias declaration.

It must not point to mutable reusable storage that later receives Money(20).

At alias creation choose one of:

1. **copy leaves** into independent immutable virtual storage;
2. **materialize** the old value canonically;
3. **transfer ownership** of the old storage to the snapshot and allocate/reuse a different region for the mutable binding, if liveness/profitability proves this cheaper.

First T0145 implementation should prefer (1) for small virtual values or (2) as conservative fallback.

## Version model

A mutable binding maps to successive values:

    current -> V0(storage S)
    rebind
    current -> V1(storage S)

Physical S may be reused.

An immutable snapshot:

    old -> V0

must retain either independent V0 leaves or a materialized V0 object before S is overwritten for V1.

Materialization cache state follows V0/V1, never S by itself.

## Cache sharing

Immutable aliases of the same `VirtualProductValueId` share one materialization cache plan.

Example:

    let q = p
    opaque(p)
    opaque(q)

can materialize once and reuse the cache when path/control-flow planning permits.

A subproduct alias may use a separate nested-value/cache identity if that simplifies ownership, but it must still derive from the same immutable root version.

## Branch aliases

Safe first forms:
- straight-line alias;
- alias entirely within one branch;
- branches whose incoming alias is proven to be the same value/version.

Different incoming virtual values require T0147's product join, even when shapes match.

Do not collapse:

    if c { p } else { q }

into one alias root merely because `p` and `q` have the same Data type.

## Capture

A source closure capturing an alias is still a capture of the underlying virtual value.

Alias indirection must not hide capture from planner eligibility.

For sacred guarded blocks, the synthetic leaf-upvalue bridge may capture the normalized root/subshape leaves.

## Whole-value boundaries

Alias creation itself is not a whole-value boundary.

Only the eventual consumer determines whether canonical representation is required.

This is the central T0024 correction to current LANG005, where `let q = p` is seen as a whole read of p and therefore materializes immediately.

## Interaction with exact inlining

Inlined parameters and receiver bindings should use the same map:

    callee BindingId -> caller VirtualProductRef

rather than synthesizing temporary product Values.

This is the clean bridge between T0024 and T0026.

## Complexity

Let A be alias edges.

Discovery + normalization should remain near:

    O(A α(A))

or simple near-linear traversal for the acyclic lexical graph.

No general points-to analysis is required.

## First implementation order

1. direct immutable whole-product alias;
2. alias chains;
3. nested subproduct alias;
4. cache sharing;
5. inlined parameter/receiver aliases;
6. mutable-source snapshot copies;
7. same-value branch aliases.

Defer arbitrary join aliases to T0147.
