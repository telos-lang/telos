# Tuple realization, materialization, and escape

**Status:** Draft optimization and implementation specification  
**Depends on:** `09-structural-accessor-lowering.md`, `14-runtime-tuple-physical-representations.md`, `15-o1-tuple-views-and-slicing.md`
**Owns:** Semantic realization, escape and lifetime boundaries; 36–39 own compiler plans and storage optimizations.

## Purpose

This document defines when a semantic Tuple must become a runtime value and when that runtime value must own dense product storage.

Specs 36 and 38 own virtual provenance, eligibility and executable integration; spec 39 owns physical allocation and transfer policy. This document retains semantic realization/escape authority.

The optimization rule is:

> Materialize because an observation or lifetime boundary requires it, not because the source construct belongs to a particular historical product family.

This is the representation-policy counterpart to removing first-class Pack identity.

## Terminology

Stable Tuples distinguishes three states that older implementation discussions often called “materialized” indiscriminately.

### Virtual Tuple

A Tuple exists only in compiler/runtime-private representation.

Examples:

- scalar-replaced local components;
- an ephemeral constructor immediately projected;
- a frame-local rest capture window;
- a metadata-backed logical sequence not yet reified.

A virtual Tuple is not yet a general first-class `Value`.

### Realized Tuple value

A Tuple has a stable language `Value` carrier.

Examples:

- Unit;
- compact Tuple root;
- O(1) Tuple view;
- stable metadata-backed Tuple carrier (spec 22).

A realized view may still share another root's storage.

### Dense Tuple materialization

A positive-arity Tuple owns a compact root with its own `ProductStorage`.

Dense materialization copies/reifies the visible components into fresh root storage when no existing suitable root can represent the required lifetime/shape.

These states must not be conflated.

## Verified current optimizer

The current representation-aware product optimizer already has:

```rust
VirtualProductKind::Tuple { ... }
```

and can scalar-replace eligible nonescaping Tuple constructions into frame scalar slots.

It also supports Record and data/variant products.

It does **not** have a Pack virtual-product kind.

Current materialization decisions already consider facts such as:

- mutable binding;
- captured binding;
- reassignment;
- whole-value use;
- repeated loop use;
- dynamic/unproven construction;
- expanded arguments;
- leaf budget.

This is direct evidence that Tuple virtualization is already a representation decision independent of call argument transport.

## Semantic invariant

Every representation of the same semantic Tuple must produce the same language result for:

- structural projection;
- dynamic index/label access;
- iteration;
- `===`;
- `==`;
- hashing;
- type tests;
- reflection where reflection is defined;
- spreading/forwarding.

The optimizer may change representation but not semantic Tuple identity/shape.

## Evaluation-order invariant

Virtualization and delayed materialization must preserve source evaluation order and side effects.

For:

```telos
let t = (effectA(), effectB())
use(t.0)
```

the compiler may avoid allocating `t`, but it may not omit or reorder `effectB()` unless an independent language optimization proves that evaluation itself is removable.

Tuple scalar replacement is not dead-code-elimination authority.

## Projection does not require realization

A known structural projection:

```telos
t.0
t.name
```

does not require a Tuple `Value` when the compiler already owns the projected scalar.

The preferred path is:

```text
virtual Tuple
    ↓
lane-relative structural slot
    ↓
scalar/local value
```

No root or view is created.

## Known dynamic-like observations may remain virtual

A whole-value operation does not automatically require dense storage.

If the compiler/runtime can implement an operation directly over virtual components, it may do so.

Examples include:

- `size`;
- `positionalSize`;
- `labeledSize`;
- explicit static-key lookup with checked facts from spec 25 (At<I> itself is a type-level operation, not a runtime observation);
- equality/exactness against another known virtual product;
- hashing;
- iteration internal to the same optimized body;
- immediate `*`, `**`, or `***` forwarding.

The optimization boundary is capability-based rather than syntactic.

## `===` does not force heap identity

Tuple exactness is structural and representation-independent.

Therefore:

```telos
a === b
```

does not inherently force either operand into a heap root.

The optimizer may compare virtual shape/components directly.

This is materially different from an identity-bearing object category.

## Ordinary equality and hashing

Likewise `==` and `hash` need not force dense Tuple materialization if their semantics can be evaluated directly over:

- virtual slots;
- a view;
- a root;
- another authenticated Tuple backing.

The implementation must not use materialization merely as a shortcut when a cheaper representation-safe kernel is available on a hot path.

## When a stable Tuple Value is required

A virtual Tuple must become a realized Tuple value when it crosses a boundary that requires an ordinary stable `Value` carrier and that boundary has no representation-aware protocol.

Common examples include:

- return from the current activation;
- storage into a heap object or mutable collection;
- storage into a module/global binding;
- capture by an escaping closure;
- passing to an opaque or legacy native ABI expecting one `Value`;
- passing to dynamically selected code without a shape-aware transfer contract;
- retention beyond the lifetime of its compiler-private backing.

Realization may produce a view rather than a dense root if stable backing already exists.

## When dense materialization is required

Dense root construction is required only when the Tuple needs a stable first-class value and no existing stable backing can represent it.

Examples:

- scalar-replaced components escape the frame;
- a frame-local rest window escapes and no promotable stable backing exists;
- a metadata-backed logical Tuple must cross an ABI that cannot retain the metadata representation;
- an assembled Tuple combines components from unrelated sources and must persist as one value.

Dense materialization conceptually performs:

```text
visible Tuple shape
+
visible component values
    ↓
finish Tuple root
```

with Unit canonicalization for zero arity.

## View realization

If a Tuple is already represented by stable root backing and the required result is a lane/range subset, realization should prefer an O(1) view.

Examples:

- `positionals`;
- `labeled`;
- range slicing;
- rest slicing from an already-realized Tuple;
- forwarding a subset when a first-class Tuple value is actually required.

A view is sufficient even when it escapes because it owns a GC edge to its stable root.

## Frame-local representations

A frame-local rest capture or scalarized Tuple may reference activation-owned storage that cannot outlive the frame.

Such a representation must never escape as a raw pointer/borrow.

Before an escape boundary, the runtime/compiler must either:

- promote it to stable Tuple backing; or
- copy it into a dense root.

The implementation must not create a heap object containing unsafe references into movable/resizable VM stack storage.

## Closure capture

Capturing a virtual Tuple in a closure is an escape boundary unless the closure itself is proven nonescaping and the compiler extends the virtual lifetime safely.

The conservative baseline is:

```text
virtual Tuple captured by closure
    → realize before closure publication
```

For a view whose root is already heap-stable, the view may itself be captured.

## Return

Returning a virtual Tuple from a function requires a stable Tuple `Value`.

The return may be Unit, an existing stable root/view (including an authenticated metadata carrier), or a newly materialized root.

The caller must never receive compiler-private frame coordinates.

## Store

Writing a Tuple into an ordinary storage location that outlives the current expression requires a realized value.

This includes:

- object/data component;
- Array/List/Map/other collection element;
- global/module binding;
- generic storage cell.

A compiler may still sink or elide the store if an independent optimization proves it unobservable.

## Opaque calls

A call boundary is opaque when the compiler/runtime cannot prove that the callee can consume the Tuple's current private representation.

At that boundary, the Tuple must be realized.

A shape-aware native ABI, a structural intrinsic, or a compiler-recognized forwarding path may consume the private representation directly and therefore avoid realization.

## Forwarding

Immediate expansion is explicitly not an escape requiring realization.

For:

```telos
target(***args)
```

where `args` is a frame-local Tuple capture, the preferred path is:

```text
capture lanes
    ↓
outgoing argument window/builder
```

without constructing an intermediate Tuple root.

If `args` is also stored or returned elsewhere, that independent use may require realization.

## Interaction with Tuple views

A realized view is already stable.

Operations must not densify it merely because it crosses an ordinary Tuple-typed call boundary, unless the callee ABI specifically requires dense storage.

The canonical public contract is semantic Tuple, not `TupleObject` root.

## Interaction with dynamic indexing

A dynamic integer or Symbol access against a virtual Tuple may remain virtual when the compiler can implement the lookup over its private shape.

If the coordinate truly depends on runtime shape that is not retained in the virtual form, realization is permitted.

The optimizer should retain enough shape metadata to avoid needless materialization where practical. Guaranteed presence can remove a user-visible bounds failure path without fixing a coordinate. Conditional access retains the check; impossible safe access still preserves required receiver/key evaluation and canonical specialized Option construction. A virtual representation must not change the checked type or semantic operation identity.

## Interaction with reflection

Reflection is an observation boundary, but not automatically a dense-materialization boundary.

If reflection only needs:

- Tuple shape;
- labels;
- entry type/value at one coordinate;

an authenticated represented/lazy Tuple may answer directly.

The detailed reflection backing and fusion contracts are owned by specs 22 and 23.

The fallback implementation may realize a Tuple value for compatibility, but Stable Tuples treats eager reflection materialization as an optimization opportunity rather than semantic necessity.

## Materialization specification

Compiler-generated rematerialization must carry enough authenticated information to reconstruct:

- Tuple positional count;
- labels;
- source-order component mapping;
- exact runtime type recipe where required.

The existing virtual-product machinery already stores a materialization specification for active virtual products; Stable Tuples should extend that existing authority rather than introduce ad-hoc reconstruction.

## Nested products

A virtual Tuple may contain nested virtual products.

Projection may flatten nested structural paths when the optimizer can prove the layout.

If an outer Tuple escapes, nested virtual components are recursively realized according to their semantic type.

A nested Tuple component remains a distinct Tuple value boundary. Scalar replacement may flatten nested components while everything is virtual, but once an outer root is published, a nested Tuple-valued component stored in that root must itself be represented by a valid Tuple `Value` (Unit, root, or stable view). Dense outer materialization must not silently flatten away nested Tuple structure.

## Leaf budget

The current product optimizer uses a finite leaf budget.

Stable Tuples does not make the current threshold of eight leaves normative.

The threshold remains a tuning parameter.

The semantic requirement is only that exceeding an optimization budget changes representation/performance, never program behavior or inferred type. Mandatory static checking budgets follow spec 25, not this optimizer fallback.

## Materialization reasons and observability

Internal diagnostics/counters may classify materialization reasons such as:

```text
ReturnEscape
HeapStoreEscape
ClosureCaptureEscape
OpaqueCallEscape
DynamicShapeRequired
OptimizationBudgetExceeded
ExplicitConstruction
ViewBackingUnavailable
```

These are optimizer observability categories, not language errors.

## No Pack-based decision

No materialization decision may depend semantically on:

```text
historical value family == Pack
```

Once Pack is retired, the relevant facts are:

- current Tuple representation;
- shape knowledge;
- lifetime;
- operation capabilities;
- escape behavior.

## Required tests

Tests must prove:

- scalar-replaced Tuple projection allocates no Tuple;
- virtual Tuple whole-size observation can avoid materialization where implemented;
- returning a virtual Tuple yields correct realized Tuple semantics;
- storing a virtual Tuple yields correct realized Tuple semantics;
- closure capture cannot retain an unsafe frame reference;
- forwarding a virtual rest Tuple can avoid intermediate Tuple allocation;
- a realized view is not densified merely by passing it through Tuple-aware code;
- `===`, `==`, and hash are invariant under root/view/virtual representation;
- materialization preserves labels/order exactly;
- Unit remains canonical for zero arity.

## Performance qualification

Spec 36 owns checked projection closure across scalar, nested and realized constituents; 38 owns child-local reconstruction and instance-valid lifetime/realization; 42 P03/P05 and other applicable rows require actual selected-path evidence, not correct fallback alone.

Runtime/compiler counters should make it possible to distinguish:

```text
virtual Tuple constructed
structural projection from virtual Tuple
Tuple view realized
Tuple root materialized
materialization reason
materialization avoided by forwarding
```

Qualification should demonstrate allocation reduction, not only wall-clock changes.

## Initial implementation order

A correct staged implementation is permitted:

1. qualify and preserve existing Tuple scalar replacement (including the baseline audit obligations in 36);
2. add stable O(1) Tuple views;
3. replace Pack-value rest captures with ordinary Tuple realization;
4. add frame-local rest virtualization;
5. add escape-triggered materialization;
6. extend represented/lazy Tuple backings such as reflection metadata.

Semantic Pack retirement does not require every optimization level to land simultaneously.
