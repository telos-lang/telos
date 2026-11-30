# StringBuilder improvement specification

## Current state

`packages/universe/src/text/builder.telos` currently stores:

```text
_chunks: List<Dynamic>
_byteCount: Int
```

`append` converts each input to String/Char text and appends one chunk. `toString` delegates to the existing native bulk `String.rawJoin(_chunks)`.

Two public capacity APIs currently carry no implementation effect:

- `init Self(capacity: Int)`;
- `reserve(additionalBytes:)`.

## Constraints

### Preserve source policy

`StringBuilder` remains a Telos-authored mutable protocol.

Do not replace it with a Rust `String`/`StringBuilder` wrapper solely for speed.

### Preserve callback order

For Dynamic input, conversion to String must occur exactly once per append in source order.

### Preserve final type

`toString -> String` always returns one contiguous String.

Do not silently return Rope.

### Do not misuse Bytes

Current `Bytes` is fixed-length `Box<[u8]>` by deliberate security/zeroization design. It must not become a growable byte accumulator merely to optimize StringBuilder.

## Stage 0 — benchmark current chunk model

Record:

- append count;
- average/min/max chunk bytes;
- final bytes;
- List allocations/growth;
- number of String chunk objects retained;
- rawJoin time;
- total builder time.

Workloads:

- many 1-byte/ASCII chunks;
- many short interpolation fragments;
- mixed large Strings + chars;
- large pre-existing String chunks;
- repeated clear/reuse;
- render-heavy collection `toString` paths.

## Stage 1 — typed source chunks and explicit capacity-hint semantics

A parser-valid replacement draft now exists at `source/universe/text/string_builder.telos`.

It changes the retained chunk lane from `List<Dynamic>` to `List<String>` because every append already converts its input before storage. This narrows the representation without changing callback order.

The matching internal source declaration should become:

```telos
internal native String.rawJoin(_ list: List<String>) -> String
```

The runtime primitive remains dynamically defensive, but source typing now expresses the actual invariant.

The draft also retains a non-observable byte `capacityHint` for a future compiler/runtime StringBuildRegion. `reserve` updates only that hint; it does not pretend List element capacity is byte capacity.

A corresponding rustfmt-valid primitive draft exists at `source/telos-core/primitive/string_join.rs`. It removes the temporary `Vec<Value>` snapshot, validates every element as String, uses checked byte-length accumulation, and performs two callback-free immutable passes before one final String allocation.

## Stage 2 — make capacity semantics useful without new primitives

The constructor's argument is documented in bytes, while List capacity is in elements. There is no exact byte->chunk conversion.

Therefore do not pretend `List.withCapacity(capacityBytes)` is semantically meaningful.

Preferred interpretation:

- `capacity` and `reserve` are optimization hints, not observable guarantees;
- retain a byte reservation hint internally;
- compiler/runtime string-construction region may consume the hint;
- current source fallback can remain functionally no-op until a real byte-construction seam exists.

Update Telosdoc to say *capacity hint* explicitly rather than implying guaranteed reservation.

## Stage 3 — reduce chunk cardinality in source

Without a growable byte store, source can still avoid pathological tiny chunks by coalescing adjacent small text into a pending String **only if** doing so does not reintroduce quadratic repeated concatenation.

Naive:

```text
pending = pending + text
```

for every tiny append is rejected because it repeatedly copies the pending prefix.

Possible bounded coalescing:

- accumulate at most a small fixed number of tiny chunks;
- periodically call `String.rawJoin` on that bounded local group;
- append the resulting larger chunk to the main list.

This limits tiny-chunk overhead while bounding copy amplification.

Measure before landing.

## Stage 4 — compiler string-construction region

This is the preferred high-leverage mechanism.

### Source patterns

```text
StringBuilder()
  append...
  toString
```

and immutable String concatenation/interpolation chains.

### Compiler-private representation

Conceptual:

```text
StringBuildRegion
  chunks: virtual sequence<String>
  exactByteCount: optional Int
  capacityHint: optional Int
```

Operands are evaluated and converted in source order; the virtual sequence is materialized only if:

- builder identity escapes;
- an intermediate builder method unknown to the compiler is invoked;
- reflection observes storage-dependent state;
- control flow prevents safe region formation.

### Finalization

The existing rawJoin semantic seam can remain the final operation.

Compiler may feed it a materialized List only at the final boundary, or a VM-private chunk lane if the runtime can consume one without adding a public selector.

## Stage 5 — reusable growable byte construction seam, only if measured

If rawJoin/chunk-list overhead remains dominant, investigate a generic **unpublished build buffer** rather than expanding Bytes.

Candidate properties:

- VM/compiler-private or internal native class;
- growable Vec<u8>;
- no security/zeroization claims inherited from Bytes;
- append String UTF-8 bytes callback-free after conversion;
- reserve exact/at-least bytes;
- consuming finalization to String;
- no user-observable backing identity.

This is a String-construction mechanism, not a public general Bytes replacement.

Any new Telos-visible native binding requires the primitive-floor decision process.

## Stage 6 — collection rendering integration

Map/Set/List/BTree/Rope rendering often follows:

```text
builder.append(open)
for each item:
  builder.append(separator)
  builder.append(item.toString)
builder.append(close)
return builder.toString
```

Once StringBuildRegion exists:

- inline final builder methods;
- preserve each `item.toString` callback exactly once/in order;
- avoid intermediate chunk List allocations where nonescaping;
- reserve rough/exact bytes if item strings are already materialized.

## Rope interaction

### Flattening Rope

`Rope.toString` is a natural StringBuildRegion:

- byteCount is exact;
- each Rope leaf is already a String;
- no per-leaf Dynamic conversion required;
- final allocation size can be known exactly.

This can make Rope flattening one exact allocation + linear copies.

### Building Rope

`RopeBuilder` remains distinct and does not share StringBuilder's final contiguous allocation contract.

## Suggested source cleanup

Regardless of optimization mechanism:

- add Telosdoc explaining capacity/reserve are hints;
- document O(total output bytes + chunks) finalization intent;
- document that `append(Dynamic)` invokes `toString` once;
- make empty append a semantic no-op;
- keep `byteCount` exact.

## Tests

### Semantics

- Dynamic object with counted `toString` invocation;
- `toString` throwing at a specific append;
- Char UTF-8 byte counts;
- empty strings ignored;
- clear/reset;
- reserve/capacity do not change output;
- builder reuse after toString;
- interpolation evaluation order.

### Optimization equivalence

Run with string-build-region optimization disabled/enabled and compare:

- output bytes;
- callback trace;
- thrown error identity/order;
- builder state after append/clear;
- allocation failure boundaries where observable.

## Benchmarks

- N = 10/100/10k single-byte chunks;
- 16-byte chunks;
- mixed 1-byte and 4-KiB chunks;
- Rope flatten;
- List/Map/BTree render;
- interpolation with 2/8/32 operands;
- repeated builder clear/reuse.

## Acceptance

Prefer compiler-region optimization if it removes most overhead while keeping StringBuilder policy in Telos.

A new growable native byte builder is justified only if:

1. the source/reference behavior is stable;
2. rawJoin/List chunk overhead remains material after scalarization/inlining;
3. the seam is reusable for String construction outside StringBuilder;
4. the primitive-floor process approves any visible binding.
