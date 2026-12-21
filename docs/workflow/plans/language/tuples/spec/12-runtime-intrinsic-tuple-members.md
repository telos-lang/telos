# Runtime intrinsics for Tuple operations

**Status:** Draft optimization specification  
**Depends on:** `09-structural-accessor-lowering.md`, `11-direct-native-tuple-members.md`
**Owns:** Intrinsic operation catalog, exact callable authority, physical guards and fallback.

## Purpose

This document defines the runtime-intrinsic role for hot Tuple operations.

Runtime intrinsics bypass ordinary callable activation only when exact semantic authority and physical representation contracts prove that doing so preserves the selected public operation.

They complement structural Tuple projection; they do not replace it.

## Structural projection is not an intrinsic send

For:

```telos
t.0
t.other
```

the compiler should use structural projection lowering.

When admitted as structural accesses under specs 06/07, these accesses do not call `Tuple::at`, `Tuple::get`, or any getter and therefore do not require runtime-intrinsic callable authority.

The preferred lowering is virtual-slot projection or `GetTupleSlot`.

## Public native operations may have intrinsic lanes

Operations such as:

```telos
t.size
t.positionalSize
t.labeledSize
t.at(i)
t.labelAt(i)
```

are public semantic callables.

When the compiler proves the exact canonical Tuple callable, it may replace ordinary activation with a runtime intrinsic.

## Mandatory intrinsic catalog

The Stable Tuples implementation must qualify the following minimum intrinsic operation identities under 42 P05/P07. The catalog is required; individual call sites select the intrinsic only under the exact authority, guard and representation conditions below:

```text
TupleSize
TuplePositionalSize
TupleLabeledSize
TupleAt
TupleLabelAt
```

`TupleSize` already exists in the current runtime-intrinsic catalog.

The others are target additions. `TupleAt` denotes the non-raising `at(Int) -> Option<Element>` operation; a raising integer subscript is a different semantic operation (for example `TupleIndexGet`) and must receive a distinct intrinsic identity if it is intrinsified. Sharing a host kernel does not merge their error contracts.

Dynamic Symbol lookup can be added as `TupleLookupLabel` if profiling demonstrates that bypassing native activation materially helps beyond the direct native implementation.

View-producing operations such as `positionals`, `labeled`, and range slicing may remain direct native/structural VM operations initially because their important optimization is view construction and view elimination rather than dispatch alone.

## Fast shapes

The runtime-intrinsic representation vocabulary must be extended before indexed Tuple operations can use the same fast-lane machinery.

Today `RuntimeIntrinsicFastShape` contains unary `TupleValue` only. It has no binary `TupleValueImmediateInt` lane. Stable Tuples therefore adds, as an explicit schema/runtime prerequisite:

```text
TupleValueImmediateInt
```

and, only if dynamic Symbol lookup is intrinsified:

```text
TupleValueSymbol
```

Adding a fast shape is not local to the VM executor: the common enum, operation descriptors, native-surface shape table, portable artifact enum/codec, semantic export/materialization, validator, guard logic, and runtime executor must agree on the new operand count and carrier checks.

`TupleValue` denotes the semantic runtime Tuple representation family, not only today's root object.

It must include Unit, root, and slice/view where the operation contract supports them.

Metadata-backed reflection views may require either extension of the TupleValue execution lane or a separate lowering path when projection can reenter/reify metadata.

## Exact callable authority

Intrinsic binding is authorized by the exact canonical callable identity and trusted native-surface metadata.

Selector spelling alone must never authorize a Tuple intrinsic.

A user type declaring its own `size` getter cannot acquire `TupleSize`.

This preserves the current runtime-intrinsic authority model.

## Mandatory semantic result refinement

Canonical callable result-refinement authority is distinct from runtime-intrinsic authority. The former is mandatory during checking for static keys (including symbolic receiver projections); the latter permits physical acceleration when representation and coverage evidence allow it. See `25-tuple-lookup-and-slice-shape-calculus.md`. An optimization-disabled build must infer the same types. A canonical native implementation must satisfy the refined contract on every legal representation.

## Public authority after wrapper removal

The binding target is the public direct-native callable.

For example:

```text
Tuple::size
    ↕ exact binding
TupleSize
```

There is no intermediate:

```text
Tuple::size source wrapper
    ↓
Tuple::rawSize native
```

and no need to certify that trivial forwarding body.

## Totality

`TupleSize`, `TuplePositionalSize`, and `TupleLabeledSize` should be total over every legal semantic Tuple representation.

When the runtime representation proof covers the complete Tuple domain, the compiler may emit an unconditional runtime intrinsic.

If a new representation is introduced that the intrinsic executor cannot yet consume, the representation proof must become guarded or the executor must gain the representation before unconditional emission is allowed.

## Dynamic index operations

`TupleAt` and `TupleLabelAt` consume a runtime Int.

`TupleAt` implements the non-raising `at(index)` contract and therefore returns canonical Option semantics, including the checked specialized result recipe where required by spec 25. A fast lane cannot substitute a broadly instantiated Option.

`TupleLabelAt` implements labeled-lane shape introspection and rejects negative/out-of-range labeled indexes according to the public `labelAt` contract.

If the compiler targets a raising integer subscript instead, that is a distinct semantic operation because out-of-range behavior raises.

The intrinsic catalog should not conflate operations with different error contracts merely because they share a host kernel.

## Input quickening

Hot Tuple index operations are candidates for runtime-input quickening when the index is represented as an immediate Int.

The quickened lane should:

- avoid generic Number normalization where an exact Int operand is proven;
- translate negative indexes according to the public dynamic indexing rule when the selected operation permits them;
- directly address root/slice Tuple representation.

A miss must preserve exact source behavior.

## Allocation

Size/count/label observations should be non-allocating.

Option-returning access may allocate only according to the canonical Option runtime representation; it must not allocate a Tuple.

Runtime-intrinsic metadata should state `may_allocate` truthfully.

## Branch fusion

Tuple presence/index operations should only become branch-fusible if the runtime intrinsic returns a host Boolean semantic result and the generic intrinsic framework can prove equivalent branching behavior.

Stable Tuples does not require branch fusion merely because the runtime-intrinsic system supports it elsewhere.

## Tracing and counters

Specs 37 and 39 own shared optimization planning and dynamic allocation attribution. Intrinsic operation authority and fallback semantics remain defined here.

Runtime counters should distinguish Tuple intrinsic executions by semantic operation.

Performance tests should be able to show:

```text
TupleSize hit
TupleAt hit/miss
ordinary Invoke avoided
```

without relying on wall-clock time alone.

## Artifact authority

Executable artifacts may carry runtime-intrinsic proofs using the existing authority/representation/coverage model.

The validator must ensure:

- exact Tuple callable identity;
- legal fast shape;
- legal coverage;
- trusted operation contract;
- no forged unguarded representation proof.

Pack-specific runtime intrinsic authority is not introduced.

## Migration of current `TupleSize`

Current code binds `TupleSize` to internal `rawSize` and can certify the source `size` wrapper.

Migration steps are:

1. declare public `size` native;
2. register `TupleSize` on that exact public native;
3. update canonical runtime-intrinsic registry identity;
4. remove the Tuple `rawSize` binding;
5. remove Tuple-size wrapper certification;
6. verify existing optimized call sites still lower to the same or better intrinsic path.

## Performance gates

Spec 37 preserves selected operation/guard authority and evaluation barriers; 42 records the required positive intrinsic/path witnesses and contrasting fallback controls.

The initial Stable Tuples performance evidence must show (42 P05/P07 include positive exact-call witnesses for the full minimum catalog):

- `t.size` on an exact Tuple avoids ordinary callable activation;
- root and slice/view size use O(1) kernels;
- structural `t.0` does not route through `TupleAt`;
- dynamic `t.at(i)` can use its exact intrinsic lane;
- no Pack object is created by any Tuple intrinsic.
