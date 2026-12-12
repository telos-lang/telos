# Invocation windows and Tuple rest capture

**Status:** Draft call-runtime and optimization specification  
**Depends on:** `03-variadic-binders-as-tuple-values.md`, `16-tuple-realization-materialization-and-escape.md`
**Owns:** Invocation admission, residual capture, window stability and argument transport.

## Purpose

This document defines how callable argument lanes and rest parameters operate after first-class Pack values are retired.

The central distinction is:

> Invocation shape is not a Tuple allocation.

Calls continue to use specialized runtime argument windows. Rest parameters have Tuple value semantics, but their runtime representation may remain virtual until an ordinary first-class value is required.

## Verified current fixed-call architecture

Current exact/fixed calls already avoid first-class Pack transport.

The runtime uses:

```text
VM stack window
+
InvocationLayout
+
ArgumentView
```

`InvocationLayout` records:

- structural positional count;
- structural labels;
- distinguished setter value when present.

`ArgumentView` is a compact non-borrowing view of the active stack window and exposes positional/labeled values directly.

Therefore Stable Tuples does **not** replace fixed calls with materialized Tuples.

## Fixed-call invariant

For ordinary calls such as:

```telos
f(10, 20, debug: true)
```

the physical execution model remains conceptually:

```text
receiver
10
20
true
    +
InvocationLayout {
    positionals = 2
    labels = [#debug]
}
```

No Tuple value is created merely because the semantic argument shape is an ordered two-lane product.

## Argument-shape semantics

The language may describe an invocation as an ordered positional/labeled shape.

That semantic description does not require the runtime to represent the complete invocation as:

```telos
Tuple(...)
```

at the call boundary.

The specialized invocation window is an unobservable physical representation.

## Rest parameter semantics

A rest parameter binds an ordinary Tuple value semantically.

The declaration's residual lane contract determines its checked Tuple bound; exact symbolic specialization may preserve more shape under specs 02/03/25. Runtime residual values are finite, and type openness is not a runtime value property.

### Positional rest

```telos
fn f(*rest) { ... }
```

binds a positional-only Tuple:

```text
rest : (*: T)
```

for the declaration's element contract.

### Labeled rest

```telos
fn f(**rest) { ... }
```

binds a labeled-only Tuple:

```text
rest : (**: T)
```

with original labels/order preserved.

### Split rest

A declaration with separate positional and labeled rest parameters receives two Tuple values:

```text
positional rest → positional-only Tuple
labeled rest    → labeled-only Tuple
```

### Complete rest

```telos
fn f(***rest) { ... }
```

binds one complete two-lane Tuple containing both residual lanes.

### Empty rest

Every empty rest capture is Unit.

There is no separate EmptyPack value.

## Verified current rest behavior

For ordinary bytecode rest methods, current `reshape_rest_method_arguments`:

1. copies the incoming argument window into a temporary `Vec<Value>`;
2. roots those values;
3. truncates/rebuilds the stack into declaration-local parameter order;
4. allocates one or more immutable Pack values for residual lanes;
5. pushes those Pack values into rest parameter slots.

Current helpers are:

```text
capture_positional_rest_pack
capture_labeled_rest_pack
capture_rest_pack
```

and all eventually call `finish_pack`.

This is the principal eager first-class Pack materialization boundary in ordinary rest activation.

## Current shape-aware exception

Current shape-aware native primitives and proxy stubs already avoid this reshape/materialization step.

`activate_rest_method...` preserves the incoming `InvocationLayout` and enters shape-aware native/proxy code with the original argument window intact.

This proves the call model and the rest-value model are separable.

It also supplies the optimization model for Stable Tuples.

## Correctness cutover

Spec 33 owns the dependency-ordered producer and consumer cutover, including classifier, checked residual mapping, static reification, dense runtime capture and source-free contracts. This section owns the underlying runtime semantics.

The first Pack-removal implementation need not solve rest virtualization immediately.

A correct baseline is:

```text
current bytecode rest reshape
    ↓
capture residual lanes
    ↓
materialize Tuple instead of Pack
```

Specifically:

- positional capture → positional-only Tuple;
- labeled capture → labeled-only Tuple;
- complete capture → mixed Tuple;
- zero residual entries → Unit.

This establishes semantic unification before deeper call-frame optimization.

## No change to fixed call transport

The correctness cutover must not regress fixed calls into:

```text
fixed arguments
    ↓
construct Tuple
    ↓
call
```

Only an actual first-class rest binding may initially trigger Tuple realization.

## Frame-local rest virtualization

After correctness cutover, ordinary bytecode rest bindings should be eligible for a private frame-local representation.

Conceptually:

```text
RestCapture {
    frame/invocation identity,
    positional interval,
    labeled interval,
    labels/layout authority,
}
```

This is compiler/runtime-private state, not a public heap object or class.

The exact data structure is implementation-defined.

## No raw stack pointer

A virtual rest capture must not contain a raw Rust slice/pointer whose validity depends on `Vec<Value>` storage addresses.

The VM stack may grow/reallocate and frame execution may mutate stack contents.

A valid implementation must use stable logical coordinates plus authenticated frame/window metadata, or another ownership mechanism that remains safe under VM stack movement.

## Frame lifetime

A virtual rest capture tied to an invocation window is valid only while that backing remains owned by the active frame/runtime structure.

It must not survive frame destruction without promotion to stable Tuple backing.

The runtime must fail closed on stale frame/capture identities if a generation-based representation is used.

## Parameter access

The bytecode compiler/runtime may represent a rest parameter specially while it remains virtual.

It is not required to force every source local to occupy an ordinary `Value` slot immediately.

Possible implementations include:

- declaration-local parameter mapping into the preserved invocation window;
- frame side metadata keyed by a rest parameter slot;
- special bytecodes for virtual-rest operations;
- compiler replacement of known rest uses with lane operations.

This specification defines behavior/lifetime, not one frame-layout implementation.

## Fixed parameter mapping

A virtual-rest activation still exposes fixed declaration parameters exactly as normal source locals.

The runtime/compiler must map:

- fixed positionals;
- fixed labeled arguments;
- rest lane(s);

from the physical invocation layout into declaration semantics.

This mapping must preserve argument evaluation order and labels.

## Rest mode decomposition

Let:

```text
P = incoming positional count
L = incoming labels in order

Fp = fixed positional count
Fl = fixed labeled count
```

After signature admission: the current `RestLayout::accepts` in `telos-core/src/method/mod.rs` requires exact fixed labels for positional-only rest and ordered fixed-label prefix for labeled/split/complete rest. `reshape_rest_method_arguments` in `telos-core/src/vm/dispatch.rs` then captures suffixes. This is invocation admission, not permission to reorder Tuple type prefixes. Preserve the admitted residual order. A future non-prefix admission rule would need explicit residual index mapping, not these interval assumptions.

### Positional rest

```text
fixed positionals = positionals[0 .. Fp]
rest positionals  = positionals[Fp .. P]
fixed labels      = incoming labeled prefix required by declaration
```

### Labeled rest

```text
fixed positionals = required positional prefix
fixed labels      = first Fl admitted fixed labels
rest labels       = remaining admitted labeled entries
```

### Split rest

Both residual intervals are retained independently.

### Complete rest

The complete capture consists of:

```text
positionals[Fp .. P]
++
remaining labeled entries
```

as one semantic Tuple.

## Typed rest contracts

Rest admission remains controlled by `RestLayout`/signature semantics or their successor.

Unifying the value type does not erase:

- fixed positional requirements;
- fixed labels;
- positional-rest versus labeled-rest acceptance;
- typed rest element contracts;
- complete-rest behavior.

These remain callable-shape semantics.

## Rest capture from existing Tuple backing

When an invocation originates from expanding an already-realized Tuple and a residual rest value is required, the runtime may use an O(1) Tuple view over that stable backing when the residual lanes correspond to contiguous source ranges.

It need not copy into a new root.

This optimization is representation-specific and must preserve the declaration's residual lane shape. Prove the residual ranges belong to one stable backing and are contiguous within each lane; otherwise use the appropriate virtual representation or realize. A fixed residual slot is relative to the residual Tuple, not the incoming argument window.

## Rest capture from a plain call window

A plain fixed/dynamic call window does not itself provide heap-stable backing.

The optimization levels are therefore:

### Level 1 — eager Tuple root

Copy residual values into a Tuple root.

This is the correctness baseline.

### Level 2 — frame-local virtual capture

Retain logical intervals over the active invocation/frame representation.

No first-class Tuple allocation occurs while uses remain representation-aware.

### Level 3 — escape-triggered realization

Materialize/promote only when a stable Tuple Value is required.

## Escape boundaries

A frame-local rest capture must be realized before:

- return as an ordinary value;
- storage in heap/global state;
- capture by an escaping closure;
- passage to an opaque legacy ABI expecting one `Value`;
- retention beyond the frame's lifetime.

It need not be realized for representation-aware operations.

## Rest observation without materialization

The following operations are candidates for direct virtual-rest execution:

- `size`;
- `positionalSize`;
- `labeledSize`;
- admitted fixed structural projection;
- canonical explicit static-key lookup with the presence/result facts of spec 25;
- dynamic index within retained lane metadata;
- iteration;
- `===`;
- `==`;
- hash;
- immediate forwarding via `*`, `**`, `***`.

Whether each is implemented in the first optimization phase is not semantic.

## Immediate forwarding

For:

```telos
fn forward(***args) {
    target(***args)
}
```

the preferred physical path is:

```text
incoming invocation window
    ↓
virtual complete rest capture
    ↓
outgoing argument assembly/window
```

No intermediate Tuple root is required.

This is a primary Stable Tuples optimization objective.

## Partial forwarding

Likewise:

```telos
target(*positionalRest)
target(**labeledRest)
```

may consume the corresponding virtual lane directly.

A compiler should not force a Tuple root merely to immediately expand it again.

## Native shape-aware methods

Shape-aware native methods continue to receive `ArgumentView`.

They are not required to receive a materialized rest Tuple unless their source/native contract explicitly requests the rest parameter as an ordinary value.

Native helpers should expose lane access over the invocation window directly.

## Proxy and dispatch machinery

Proxy stubs and route selection may inspect the incoming shape without creating a Tuple.

Their internal use of labels/counts remains invocation metadata.

Unification must not regress route selection by replacing compact layout checks with general Tuple dispatch.

## Attribute mediation

Current attribute-chain handling can force a less direct activation path.

Stable Tuples permits an initial implementation to realize rest Tuples at an attribute-mediated bytecode boundary when the mediation machinery is not shape-aware.

However:

- the realized value is Tuple/Unit, never Pack;
- fixed calls without rest remain allocation-free;
- later shape-aware mediation may remove the realization.

## GC safety

A virtual rest capture must keep every referenced argument value alive for as long as the capture can observe it.

If the values remain in the active VM stack, normal VM root enumeration may provide this ownership.

If the implementation moves residual arguments into a side buffer, that buffer must participate in GC root tracing.

A virtual capture may never hide GC-relevant Values from the collector.

## Non-local control flow

Rest virtualization must remain correct across:

- nested calls;
- exceptions/raises;
- non-local block returns;
- fiber switching;
- any control path that can suspend/resume a frame.

A frame-local representation must follow the same lifetime/rooting discipline as the frame itself.

The implementation should prefer stable frame identity/generation over assumptions based only on current frame-vector index.

## Exactness

A virtual rest capture and an equivalent materialized Tuple are semantically exact when their Tuple shape/components are exact.

`===` must not distinguish:

```text
virtual residual window
vs
materialized residual Tuple
```

for the same semantic value.

## Internal naming

Names such as:

```text
capture_rest_pack
replacement Pack
raw pack
```

become misleading after semantic cutover.

They should migrate toward terminology such as:

```text
rest capture
argument window
Tuple rest
rest Tuple realization
```

Renaming may be staged after artifact/runtime compatibility work; names are not semantic authority.

## Current comment drift

The current `activate_rest_method` comment already says bytecode methods materialize declaration-local “Tuple/Unit captures,” while the implementation still calls Pack-producing helpers.

Stable Tuples should resolve this drift by making the implementation match the intended Tuple/Unit terminology, not by restoring Pack wording.

## Required tests

The rest test matrix must include:

- positional-only rest;
- labeled-only rest;
- split rest;
- complete rest;
- empty rest → Unit;
- mixed fixed + rest arguments;
- dynamic labels;
- rest method family/route selection;
- native shape-aware rest without Tuple allocation;
- proxy rest without Tuple allocation where supported;
- bytecode correctness baseline with Tuple capture;
- immediate `***rest` forwarding without intermediate root after virtualization;
- escape of rest through return/store/closure capture;
- GC stress with virtual rest active;
- non-local return/fiber suspension if the representation can cross those states;
- no Pack heap value produced by rest activation.

## Performance gates

Spec 42 P02/P08/P09 require fixed transport and stable-window positive witnesses plus escaping/unstable controls. Completed assembly in 39 is distinct from this specification's call admission.

For the optimized path, counters/evidence should show:

```text
fixed call:
    Tuple allocations = 0

shape-aware native rest:
    Tuple allocations = 0

bytecode rest, nonescaping immediate forwarding:
    Tuple root materializations = 0

bytecode rest, escaping:
    materialize only at escape
```

The performance target is not merely “Pack renamed Tuple.” It is reducing the eager capture/materialize-expand cycle itself.

## Backing-content stability

A live frame identity and GC rooting are necessary but not sufficient: the virtual capture denotes immutable captured slot contents. Pin or protect its backing range from destructive stack reshaping, slot reuse, parameter rebinding and overlapping outgoing argument writes, or preserve/promote the affected values before such operations. Generation validity alone cannot prove the contents are unchanged. A nested call or unwind may invalidate physical coordinates even if the frame survives. Forwarding must use overlap-safe transfer or independent storage, preserving the captured value for all remaining uses. This is shallow structural immutability, not a requirement to freeze the objects referenced by captured Values.
