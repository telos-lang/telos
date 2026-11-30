# Collection rendering and display specialization

## Current state

Universe collection rendering currently mixes source and native policy:

- `Map`, `Set`, `MutMap`, `MutSet`, `List.join`, and the new Vector draft use source `StringBuilder`;
- `List.toString` and `Array.toString` remain native primitives;
- native List/Array renderers snapshot Values before any user-defined display callback;
- native rendering uses `Value::to_display_string`, which is **not equivalent** to ordinary source `value.toString` for every value shape.

String is the key example: inside a collection display, a String element retains its quoted/debug representation rather than rendering as unquoted text.

## Immediate mechanical optimization

Planning runtime drafts:

```text
source/telos-core/primitive/list.rs
source/telos-core/primitive/array.rs
```

preserve the existing element snapshot and `Value::to_display_string` callback boundary, but remove the second `Vec<String>` allocation:

```text
snapshot Values
output = one String buffer
for value in snapshot:
  part = to_display_string(value)
  output.push(part)
finalize output
```

This preserves:

- source element order;
- exactly one display callback per snapshotted element;
- snapshot-before-callback reentrant mutation behavior;
- quoted/debug String elements;
- failure at the same logical element.

## Why source `item.toString` is not a valid replacement

A tempting Telos implementation:

```telos
for item in self {
  builder.append(item.toString)
}
```

is not proven equivalent.

Problems:

1. `toString` and VM display formatting are not identical for all values;
2. live mutable iteration can observe mutations caused by element callbacks, while the current native renderers snapshot first;
3. List current iterator semantics are themselves being aligned for sticky exhaustion;
4. generic callback rendering needs to preserve the exact collection display grammar.

Therefore moving List/Array `toString` into Telos requires two reusable source capabilities, not a one-off rewrite.

## Required source capabilities

### 1. Canonical display/debug-text conversion

Potential capability names:

```text
displayString
debugString
Display.render
```

Naming and semantics are outside this collection plan.

Required law:

> source activation produces exactly the textual representation currently owned by `Value::to_display_string`, including quoted/debug String behavior.

It should be usable by:

- collection renderers;
- interpolation/debug output;
- diagnostics where appropriate;
- record/product renderers if they use the same representation class.

Do not expose VM-internal representation details merely to eliminate one primitive.

### 2. Callback-free snapshot/copy source mechanism

For mutable collections whose current rendering is snapshot-based, source policy needs a way to copy logical elements before invoking user display behavior.

Possible mechanisms:

- ordinary source copy loop over callback-free internal raw storage operations;
- generic snapshot builder optimized by the compiler;
- immutable Array/List snapshot value.

The snapshot operation itself must invoke no element user callbacks.

## List source migration candidate

Once canonical display conversion exists:

```telos
toString -> String {
  let snapshot = List<T>()
  let n = size
  let mut i = 0
  while i < n {
    snapshot.rawPush(rawAt(i))
    i = i + 1
  }

  let out = StringBuilder()
  out.append("[")
  i = 0
  while i < snapshot.size {
    if i > 0 { out.append(", ") }
    out.append(display(snapshot.rawAt(i)))
    i = i + 1
  }
  out.append("]")
  return out.toString
}
```

Compiler List-builder scalarization/advisory reserve can later remove some snapshot/builder overhead without moving the policy back to Rust.

## Array source migration candidate

Same structure with prefix/suffix:

```text
Array([ ... ])
```

Array has fixed length but mutable values. Snapshot is still required if the established renderer promises callback-time mutation does not affect the current rendering.

## Persistent collections

Immutable persistent structures do not require a value snapshot for mutation safety.

BTreeMap/BTreeSet/Rope/PersistentVector can render directly over immutable cursors if:

- display callbacks cannot mutate the retained value;
- behavior-world/display dispatch semantics remain ordinary source semantics;
- cursor exhaustion/error laws are preserved.

## Mutable fail-fast renderers

`MutMap`/`MutSet` already use source rendering plus mutation-version checks around callbacks.

This is a different observable policy from snapshot rendering:

- snapshot renderer continues over old elements after receiver mutation;
- fail-fast renderer raises ConcurrentMutation.

Do not homogenize these without specification authority.

## StringBuilder relationship

The typed-chunk StringBuilder draft (`List<String>`) is the preferred source accumulation layer once display text has been materialized.

Compiler StringBuildRegion can virtualize the chunk list and final allocation later.

## Performance probes

Add P16 comparing:

- current native List/Array renderer;
- one-output-buffer native draft;
- eventual source snapshot + StringBuilder reference;
- StringBuildRegion specialization.

Metrics:

- snapshot bytes;
- temporary String objects;
- host Vec allocations;
- final output reallocations;
- callback sends;
- ns/element;
- peak memory.

## Correctness fixtures

Must include:

- String elements remain quoted/debug-formatted;
- user object overriding display/toString;
- callback throws on element N;
- callback mutates the rendered mutable collection;
- empty/singleton/many elements;
- nested collection rendering;
- GC during callback;
- optimization enabled/disabled.

## Decision

Short term: keep List/Array rendering primitive but remove accidental `Vec<String>` allocation.

Long term: move formatting policy into Telos only after a canonical display-text capability and callback-free snapshot story exist.
