# Virtual aggregate model — provisional invariants

Status: DERIVED/HYPOTHESIS.

## Core invariant

A virtual product is a semantic value for which the compiler can recover every required logical component without requiring a currently materialized aggregate object.

Virtuality is not “stored in scalar slots.” Slots are one implementation of constituent availability.

## Required facts

For each virtual value:
- exact semantic shape/type evidence;
- constituent source or destination for every available leaf;
- value version;
- complete-state obligations;
- optional canonical materialization cache;
- lifetime/root validity of managed constituent values.

For each binding/reference:
- canonical BindingId;
- value ID;
- optional nested subshape view;
- lexical lifetime.

## Operations

### Construction

Evaluate component expressions exactly in canonical order. Publish a virtual value only after every required constituent for that semantic construction has completed successfully. Hidden structural components and initializer/default obligations cannot be dropped merely because no projection uses them.

### Projection

If the requested canonical component is available as a logical leaf, consume that leaf. If it is a nested transparent subshape and the consumer can remain virtual, return a subshape view. Materialize only when the consumer requires a universal whole value or canonical observation that cannot be answered from facts/leaves.

### Immutable alias

Bind the new BindingId to the same VirtualProductValueId/subshape view. No leaf copy is required solely for aliasing.

### Reassignment

Evaluate the complete RHS against the old environment. Stage leaves or establish a safe parallel-copy schedule. Only then publish a new value/version to the mutable BindingId. Preserve snapshot aliases to the old value.

### Join

A join creates or reuses a destination storage/value only when every reachable predecessor can establish compatible semantic identity and every demanded leaf. Incoming materialized exact values may use canonical projections as a bridge when profitable and semantically valid.

### Materialization

Use the canonical constructor/runtime bridge, including exact descriptor, represented-component initialization and variant semantics. Cache only under proven value/version and path initialization.

## Partial flattening

A nested constructor need not be recursively virtualized. A parent leaf may itself be a canonical materialized Value. Depth/budget limits can therefore stop flattening locally rather than rejecting the entire parent shape.

This requires explicit representation in the shape/fact model: “scalar leaf containing a product Value” is different from “nested virtual subshape.” The current builder already behaves this way after recursion cutoff, but attribution should record the partial-flattening cause.

## Rooting

Current ValueLocal leaves inherit VM stack rooting. A future typed lane holding an ObjRef/reference-bearing payload must be represented in precise frame/root metadata before replacing Value storage. Never infer GC safety from compiler liveness alone.
