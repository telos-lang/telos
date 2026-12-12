# Reflection Tuple projection fusion

**Status:** Draft optimization specification  
**Depends on:** `09-structural-accessor-lowering.md`, `12-runtime-intrinsic-tuple-members.md`, `22-lazy-metadata-backed-reflection-tuples.md`
**Owns:** Reflection-specific observation fusion and reification bounds; 37 owns general fusion planning.

## Purpose

This document defines compiler/runtime fusion rules that consume a lazy metadata-backed reflection Tuple without allocating an intermediate Tuple object or reifying elements that the program does not observe.

The optimization target is not reflection-specific syntax. It is elimination of a represented Tuple boundary when the consumer operation can be answered directly from the backing authority.

## Baseline without fusion

Spec `22` already permits:

```text
TypeDescriptor
    ↓
metadata-backed Tuple Value
    ↓
Tuple operation
```

That removes eager element reification, but it may still allocate one metadata Tuple carrier.

Fusion goes further:

```text
reflection producer
    ↓
known Tuple consumer
    ↓
direct metadata operation
```

and eliminates the carrier when it does not escape.

## Core rule

A reflection Tuple producer may be fused with a following Tuple operation when all of the following hold:

1. the producer's metadata authority is exact and authenticated;
2. the consumer has authenticated canonical callable authority or an admitted structural proof, and checked result/presence facts where applicable (specs 08/25);
3. the Tuple value is not observably captured between producer and consumer;
4. evaluation order and error behavior are preserved;
5. the fused operation returns the same semantic result.

## Size fusion

For:

```telos
descriptor.arguments.size
```

the target lowering is:

```text
metadata argument count
```

not:

```text
allocate MetadataTupleView
→ invoke Tuple.size
```

and certainly not:

```text
reify all arguments
→ construct Tuple
→ size
```

No element descriptor is reified.

## Positional/labeled size fusion

For positional-only reflected collections:

```text
positionals.size
    → metadata count

labeled.size
    → 0
```

when the compiler can prove the reflected field is positional-only.

For mixed metadata-backed Tuple shapes, counts come from lane metadata directly.

## Constant index fusion

For:

```telos
descriptor.arguments[0]
```

or typed `at(0)`, the fused path checks presence unless already guaranteed, then reifies only the selected element. A raising subscript returns the payload or raises; at wraps success in the specialized Option and returns None on absence. Structural dot is legal only with a fixed-slot proof, which a homogeneous open reflection sequence does not supply merely because its element type is known. Preserve checked callable identity and effects.

No Tuple carrier allocation is required if the intermediate Tuple value has no other use.

## Dynamic index fusion

For:

```telos
descriptor.arguments[i]
```

the runtime may still fuse:

```text
evaluate i
→ normalize Tuple index
→ metadata bounds check
→ reify selected element
```

The dynamic index does not require eager sequence materialization.

## Slice fusion

For:

```telos
descriptor.arguments[a..b]
```

the compiler/runtime may return a metadata-backed Tuple view directly over the source range.

If that result is immediately consumed again, the slice carrier itself may remain virtual.

Example:

```telos
descriptor.arguments[2..5].size
```

may become:

```text
normalize bounds
→ compute end - start
```

with zero Tuple carrier and zero element reification.

## Slice-index fusion

For:

```telos
descriptor.arguments[a..b][i]
```

a proven fused path is:

```text
normalize outer range
→ normalize i against sliced length
→ translate to source metadata index
→ reify one element
```

No intermediate Tuple is required. Preserve both range normalization/failure and the inner access's visible-coordinate presence/result contract; a static slice bound alone is not proof that the index succeeds.

## Iteration fusion

A loop over a reflection Tuple may compile to a metadata cursor directly.

Conceptually:

```telos
for arg in descriptor.arguments {
    use(arg)
}
```

becomes:

```text
for metadata index in argument range:
    reify one descriptor
    execute loop body
```

The optimizer may still allocate an iterator/cursor object if required by the general iteration protocol, but should avoid a materialized Tuple.

## Expansion fusion

For:

```telos
target(*descriptor.arguments)
```

the compiler/runtime may stream reflected elements directly from metadata into outgoing argument assembly.

This necessarily reifies each expanded element, but avoids:

- a reflection Tuple root;
- an intermediate element vector;
- a second pass over the sequence.

## Equality fusion

When one or both Tuple operands are known metadata-backed reflection sequences, equality may stream directly over metadata.

Potential fast path:

```text
same authenticated metadata sequence identity/range
    → exact/equal result where semantics permit
```

Fallback:

```text
compare lengths
→ reify/compare corresponding elements lazily
→ short-circuit
```

No dense Tuple is required.

## Hash fusion

Hashing may stream metadata elements directly into the Tuple hash combiner.

If the metadata layer already carries a certified structural hash that is exactly compatible with Tuple hash semantics, the runtime may use it.

A metadata fingerprint may not be substituted merely because it is convenient; compatibility with language Tuple hash must be proven.

## TypeDescriptor shape fusion

The same principle applies within the complete Tuple shape descriptor.

For example, code that only asks:

```text
tupleDescriptor.shape.elements.size
```

need not construct every `TupleElementDescriptor`.

The shape's fixed-entry count is available from type metadata.

## Tail fusion

For open Tuple descriptors, checks such as:

```text
shape.positionalTail
shape.labeledTail
```

can be constructed independently of fixed-element Tuple realization.

Reading a tail must not force `shape.elements` to reify.

## Constructor parameter fusion

The current reflection materializer repeatedly creates positional Packs for `TypeConstructor.parameters`.

Under Stable Tuples:

```telos
constructor.parameters.size
constructor.parameters[0]
```

should use declaration parameter metadata directly.

The same optimization framework should cover this field rather than creating a TypeDescriptor-only special case.

## Callable parameter fusion

Likewise:

```telos
signature.parameters.size
signature.parameters[i]
```

should read callable metadata without materializing all `ParameterDescriptor` values.

## Route/member reflection fusion

Reflection fields such as route arms, surface entries, attributes, variants, or structural components may adopt the same model **only when their acquisition snapshot is immutable and indexable**.

Dynamic route reflection is not permitted to fuse by re-querying the current dispatch world after acquisition. Its current runtime payload records a frozen snapshot and `world_version`; any lazy/fused replacement must consume equivalent captured authority so later mutations cannot change the reflected sequence retroactively.

For immutable semantic metadata, direct metadata indexing is sufficient. For dynamic reflection, fusion may operate over a frozen snapshot backing rather than the live registry.

This specification requires the optimization framework to be generic enough that new reflected Tuple fields do not need bespoke eager allocation, while preserving each reflection domain's snapshot/viewer semantics.

## Producer identity

The compiler/runtime must know which reflection producer created the sequence.

A generic arbitrary Tuple cannot be assumed to be metadata-backed.

Fusion authority may come from:

- dedicated lowering metadata;
- a known primitive/intrinsic result;
- a typed internal reflection handle;
- recognized runtime representation at execution.

## Compile-time versus runtime fusion

Fusion may happen at either level.

### Compiler fusion

The compiler sees the producer and consumer in one optimized body and emits a direct reflected metadata operation.

### Runtime intrinsic fusion

The compiler emits a generic operation, but the Tuple runtime kernel recognizes metadata-backed representation and answers directly.

Both are valid.

The strongest implementation combines them:

- compiler removes avoidable carriers when obvious;
- representation-aware runtime preserves laziness across abstraction boundaries.

## Escape barrier

Fusion stops when the intermediate Tuple becomes observably needed as a first-class value.

Examples:

```telos
let args = descriptor.arguments
storeGlobally(args)
```

The value may still remain metadata-backed per spec `22`, but compiler elimination of the carrier is no longer valid unless later whole-program analysis proves the store unobservable.

## Aliasing

Multiple reads of the same reflected Tuple do not require eager materialization.

Example:

```telos
let args = descriptor.arguments
print(args.size)
print(args[0])
```

A metadata Tuple carrier may persist and answer both lazily.

More aggressive compiler common-subexpression handling may avoid even the carrier if it retains the metadata source as a private SSA value.

## Error equivalence

Fusion must preserve:

- out-of-range errors;
- malformed metadata errors;
- descriptor reification failures;
- visibility/viewer restrictions where applicable;
- evaluation order of dynamic indices/bounds.

An optimization may not convert a deferred error into an earlier unrelated error or vice versa if that changes observable execution. Spec 22 owns acquisition validation and snapshot timing; spec 25 owns mandatory result specialization. Guaranteed/impossible presence optimizations still evaluate required operands and preserve canonical Option/raise behavior.

## Resource budgets

Reflection reification and semantic-query/runtime resource counters should charge actual work.

Examples:

```text
size
    → constant metadata lookup cost

index
    → one element reification cost

iteration over N
    → N element reifications

unused sequence
    → zero element reification
```

The old eager cost of all elements must not remain hidden behind one producer charge.

## Optimization observability

Instrumentation should record at least:

```text
reflection_tuple_carrier_elided
reflection_tuple_size_fused
reflection_tuple_index_fused
reflection_tuple_slice_fused
reflection_tuple_iteration_fused
reflection_elements_reified
reflection_elements_avoided
```

This supports performance qualification.

## Interaction with virtual-product optimizer

The product optimizer should eventually understand metadata-backed Tuple provenance as another virtual Tuple source.

Conceptually:

```text
VirtualTupleSource {
    ScalarSlots,
    ArgumentWindow,
    MaterializedRoot,
    Slice,
    MetadataView,
}
```

Specs 36–38 own the shared virtual provenance, operation composition and realization plan integration. This document remains the reflection-specific semantic and performance authority.

This document defines the observable optimization opportunities it must preserve.

## Required tests

Tests must cover:

- unused reflection sequence → zero carrier/element work where compiler fusion applies and required producer effects/validation are preserved;
- `.size` → zero element reification;
- constant index → one element;
- dynamic index → one selected element;
- out-of-range dynamic index error parity;
- slice → zero element reification;
- slice then size → zero element reification;
- slice then index → one element;
- iteration → exactly visited elements;
- short-circuit equality;
- hash without dense Tuple root;
- constructor parameter sequence;
- callable parameter sequence;
- TypeDescriptor argument sequence;
- source-free artifact execution;
- fallback behavior when fusion cannot prove producer identity.

## Performance gates

Spec 42 P10/P11 require positive fused count/selected lookup witnesses, measured reification and carrier work, and full traversal controls; no fallback can count as successful fusion evidence.

At minimum, the following probes should be allocation/counter-qualified:

```text
TypeDescriptor(of: value).arguments.size
TypeDescriptor(of: value).arguments[0]
TypeDescriptor(of: value).arguments[0..1]
TypeDescriptor(of: value).arguments[0..1].size
```

The accepted implementation must show that the cost scales with the observed subset, not the total reflected sequence.
