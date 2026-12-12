# Private argument assembly and forwarding

**Status:** Draft call-runtime implementation specification  
**Depends on:** `17-invocation-windows-and-tuple-rest-capture.md`
**Owns:** Private builder execution, reservation/effect ordering and expansion/forwarding semantics.

## Purpose

This document defines the compiler-private mutable machinery used to assemble dynamically shaped calls and dynamically shaped Tuple values after public Pack identity is retired.

The core rule is:

> Mutable argument assembly is an execution mechanism, not a first-class immutable Pack value.

Stable Tuples retains the useful private builder architecture while removing Pack from its semantic interpretation and public naming.

## Verified current implementation

The runtime already contains:

```rust
ArgumentPackBuilderObject
```

whose source comment explicitly describes it as:

```text
Compiler-owned, deliberately unobservable outgoing-argument accumulator.
```

It stores:

- positional Values;
- ordered labels;
- ordered labeled Values;
- optional duplicate-label index;
- one pending-label reservation.

It is GC traced.

The builder is used for both:

- dynamically shaped Tuple construction; and
- dynamically shaped invocation.

That shared use is strong evidence that it is product/argument assembly state rather than a public Pack value.

## Current dynamic Tuple path

For a Tuple literal containing dynamic expansion or computed labels, the compiler currently emits a builder sequence ending in:

```text
FinishTuplePack
```

The VM drains the builder and calls `finish_tuple`.

Therefore the mutable builder already has no requirement that its final immutable product be Pack.

## Current dynamic invocation path

For a dynamically shaped send, the VM currently:

1. drains positional/label/value vectors from the builder;
2. synthesizes the runtime selector;
3. appends the positional and labeled values into the VM stack argument window;
4. invokes directly.

It does **not** first call `finish_pack` merely to invoke.

Thus dynamic invocation already demonstrates:

```text
mutable builder
    ↓
call window
```

without first-class immutable Pack allocation.

## Target terminology

The semantic target is a neutral private concept such as:

```text
ArgumentBuilder
ArgumentShapeBuilder
OutgoingArgumentBuilder
```

rather than:

```text
ArgumentPackBuilder
```

The exact internal Rust name is not normative.

The important invariant is that the builder is not a language Pack/Tuple value.

## Unobservable status

A builder must never be exposed through:

- source variables;
- reflection;
- `.class`;
- `===`;
- ordinary method dispatch;
- user-visible return values;
- generic collection APIs.

Its heap allocation exists solely because mutable staged arguments must survive VM execution/GC boundaries safely.

The builder's heap-object status does not grant it language object identity.

## Mutation

The builder is intentionally mutable.

It may:

- append positional arguments;
- reserve labels;
- fill reserved labels;
- append labeled arguments;
- expand contributors;
- maintain duplicate-label acceleration state.

This mutability is legal because the builder is compiler-private and unpublished.

It does not weaken Tuple immutability.

## Evaluation order

Builder operations must preserve source evaluation order.

For every scalar labeled contribution (literal, statically computed, or runtime-computed), reservation/fill order is normative whenever a runtime duplicate or invalid-label failure remains possible:

1. resolve the literal label or evaluate the label expression;
2. reserve/validate it;
3. evaluate corresponding value;
4. fill the exact reserved slot.

An invalid or duplicate label fails before the corresponding payload is evaluated; no later source contribution is evaluated after that failure. Previously evaluated operands retain their effects. For an expansion, evaluate the expansion source once, then append its admitted entries in lane order, validating duplicate labels before publication. A failed expansion does not undo the source expression's completed effects. The private builder is discarded on failure. Static checking may diagnose a proven duplicate without executing the program. Changing builder naming or public product semantics must not reorder these effects.

## Duplicate labels

Duplicate labeled arguments remain invalid according to callable/product construction semantics.

The current builder uses:

- linear label search for small label counts;
- a `HashSet<Symbol>` once a threshold is reached.

That threshold is an internal tuning policy.

Spec 01 owns label uniqueness and spec 02 owns canonical Symbol identity; the builder enforces the invariant:

```text
one label occurs at most once in one assembled labeled lane
```

without making any specific duplicate-detection data structure normative.

## Pending-label invariant

At most one reserved label may await its value in the current builder protocol.

A builder may not be:

- finished;
- expanded into another operation;
- invoked;

while a label reservation remains unfilled.

Malformed compiler bytecode fails closed.

## GC tracing

The builder owns staged Values until drained.

Its GC tracer must visit:

- every staged positional Value;
- every staged labeled Value;
- any future Value-bearing builder state.

Labels themselves are interned Symbols and do not require object tracing.

Builder draining must preserve rooting across any operation that may allocate or reenter the VM.

## Dynamic Tuple construction

When the builder is used to construct a source Tuple, completion produces:

```text
zero components → Unit
positive components → compact Tuple root
```

unless a future compiler optimization can prove a cheaper virtual representation before publication.

The builder itself is never the result value. Checked construction evidence must retain per-entry expansion mode and computed-label authority; spec 02 owns prefix-safe inference, including later fixed entries after unknown contributions. Finishing an actual concrete builder may yield a more precise runtime shape than its checked bound; it must satisfy that bound and must never reorder entries to match it.

## Removal of `FinishPack`

After first-class Pack source/runtime identity is fully removed, a terminal operation whose only purpose is:

```text
builder → immutable Pack
```

has no final semantic role.

Current `FinishPack` may survive temporarily for:

- source compatibility lowering;
- artifact-version compatibility;
- staged migration.

Its eventual target is removal.

It must not become the canonical route for constructing Tuple.

## `FinishTuplePack` naming

Likewise `FinishTuplePack` describes historical implementation machinery rather than the semantic result.

A future bytecode vocabulary may rename it to:

```text
FinishTuple
FinishArgumentProductAsTuple
```

or equivalent.

Bytecode renaming is artifact-version work and need not block semantic unification.

## Dynamic invocation

A builder used only for invocation should be consumed directly into the call transport.

Target flow:

```text
ArgumentBuilder
    ↓
selector/layout finalization
    ↓
VM argument window
    ↓
dispatch
```

There is no semantic reason to allocate an intermediate Tuple.

## Dynamic super send

The same rule applies to dynamic super sends.

The builder supplies the outgoing lanes; dispatch uses the appropriate superclass/dispatch-world authority.

No intermediate first-class Tuple is required solely because the call is dynamic.

## Subscript setter

The setter value remains a distinguished invocation lane rather than part of the structural positional/labeled builder product.

The current `InvocationLayout` already models the setter value separately.

Stable Tuples preserves that distinction.

## Expansion contributors

The private builder may consume source values through:

```text
*source
**source
***source
```

according to the language expansion rules.

A semantic Tuple is one canonical expansion source.

Other permitted sources, such as Record/Map for labeled expansion or ordinary iterables where specified for positional expansion, retain their own language contracts.

Builder internals must not infer public Pack semantics from these inputs.

## Tuple view expansion

Expanding a Tuple view should operate on its visible lane ranges directly.

The builder must not densify a view into a root merely to copy its visible lane values into outgoing arguments.

A baseline implementation may copy individual visible Values into builder vectors because the builder owns its staged argument window.

It should avoid an additional intermediate `Vec` snapshot where rooting/reentrancy rules permit direct indexed transfer.

## Rooting during expansion

The current VM sometimes snapshots source lanes into an owned `Vec` before mutating the destination builder so no heap borrow crosses an operation that may allocate or reenter.

Stable Tuples does not require those temporary vectors semantically.

However, removing them is legal only when the implementation can prove:

- source backing remains rooted;
- no Rust borrow is held across heap mutation/reentry;
- each transferred Value remains GC safe.

Correctness takes precedence over eliminating the temporary vector.

## Forwarding virtual rest captures

A frame-local rest capture may feed an outgoing builder directly.

For:

```telos
fn forward(***args) {
    target(prefix, ***args)
}
```

the preferred path is:

```text
evaluate prefix
    ↓
ArgumentBuilder
    ↓
append virtual rest lanes directly
    ↓
invoke
```

No rest Tuple root is required.

## Builder bypass

When all outgoing arguments are statically shaped, the compiler should bypass the builder entirely and emit the ordinary fixed call path.

The builder is justified only by runtime shape assembly needs such as:

- expansion;
- computed labels;
- dynamic selector construction;
- other genuinely dynamic argument topology.

Stable Tuples must not make the builder the universal call representation.

## Static Tuple construction bypass

Likewise statically shaped Tuple construction continues to use the direct static Tuple construction path.

The current compiler already distinguishes:

```text
statically shaped Tuple
    → BuildStaticTuple

dynamic Tuple shape
    → builder
    → FinishTuple...
```

That distinction should remain.

## Builder allocation optimization

A completed assembly token does not itself establish invocation admission. Spec 39 defines consuming transfer with rooted lanes and explicit destination authority; spec 30 owns the executable lifecycle. Spec 42 P09/P13 require actual elimination of intermediate guest products and the applicable redundant assembly work.

Spec 39 owns the physical transfer, rooting, layout compatibility and allocation accounting design. The private builder protocol and observable behavior remain defined here.

Because the builder is unobservable, the runtime/compiler may later optimize its physical storage aggressively.

Potential representations include:

- stack-local small buffers;
- reusable per-frame scratch buffers;
- inline small positional/labeled arrays;
- heap object only after a capacity/escape threshold.

These are optimization choices.

The initial Stable Tuples cutover may retain the existing GC-traced heap builder.

## No semantic `Tuple` type for builder

Even though the builder assembles Tuple-compatible lanes, it is not itself of type:

```telos
Tuple<***...>
```

A mutable incomplete builder can contain states no valid Tuple value can expose, including a pending label without its value.

The publication boundary is what creates a valid immutable Tuple.

## Artifact migration

Specs 30/31 own executable protocol and version admission; spec 35 owns the classification and optional terminology consolidation of retained private builder/transport machinery.

Current bytecode names include:

```text
NewArgumentPack
PackPushPositional
PackReserveStaticLabel
PackReserveComputedLabel
PackFillReservedLabel
PackExpandLabels
PackExpandComplete
InvokePack
SuperSendPack
FinishTuplePack
FinishPack
```

These names may remain in an older executable artifact version while their runtime meaning is reclassified as private argument assembly.

A later artifact version should adopt neutral names.

Artifact opcode spelling is not public Pack semantic authority.

## Validator requirements

Executable validation must ensure:

- builder instructions consume a builder produced by the matching creation path;
- pending-label state cannot be observed as a completed operation;
- label constants are valid exact canonical Symbols (including selector/subscript forms);
- successful construction is compatible with authenticated checked shape/recipe evidence;
- dynamic send arity remains within runtime selector limits;
- setter value is not absorbed into structural argument lanes;
- completion target is legal for the opcode/artifact version.

Forged bytecode must fail closed.

## Counters

Runtime counters should distinguish:

```text
ArgumentBuilder allocated
ArgumentBuilder bypassed
dynamic Tuple finished
dynamic invocation drained builder directly
builder expansion from Tuple root
builder expansion from Tuple view
builder expansion from virtual rest
intermediate Tuple allocation avoided
```

This makes the optimization goal measurable.

## Required tests

The builder test matrix must cover:

- static calls bypass builder;
- static Tuple construction bypasses builder;
- dynamic Tuple with computed labels;
- dynamic Tuple with positional/labeled/complete expansion;
- duplicate-label rejection;
- pending-label invariant;
- dynamic method send;
- dynamic subscript get/set;
- dynamic super send;
- Tuple root expansion;
- Tuple view expansion;
- virtual rest forwarding;
- GC stress while builder owns staged heap values;
- no user-observable builder class/identity;
- no immutable Pack value allocated by builder-only invocation.

## Performance gates

Stable Tuples should preserve or improve current dynamic-call behavior:

- dynamically assembled invocation does not allocate an intermediate immutable Tuple;
- fixed invocation continues to allocate neither builder nor Tuple;
- builder allocation is attributable only to genuinely dynamic topology;
- forwarding virtual rest does not introduce a capture-root-then-expand cycle;
- dynamic Tuple construction performs at most the publication allocation required by its chosen Tuple representation, aside from private builder storage.
