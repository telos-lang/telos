# Indexed-access specification / implementation drift

## Status

This is an **implementation alignment issue**, not a new semantic proposal.

`docs/spec/README.md` establishes `docs/spec/` as authoritative when accepted specifications conflict with older decisions, implementation plans, tests, or source.

## Authoritative public model

The current collection specifications distinguish:

- direct indexed access — requires a valid index / fails when invalid;
- optional `get(index)` — returns `Option` and may normalize negative indices;
- strict bracket reads where specified;
- writes — require a valid index.

Clear examples:

### List

`docs/spec/universe/collection/List.md`:

```text
at(index) uses direct indexed access and fails for an invalid index
get(index) returns Option and accepts negative indices
```

### Array

`Array.md`: direct reads/writes require a valid index; optional reads may use negative indices.

### Bytes

`Bytes.md`: `at(index)` and `set(index,value)` are bounds-checked direct operations.

## Current implementation drift

### List

Current source:

```telos
at(_ i: Int) -> T {
  return self.rawAt(i)
}
```

Current native `rawAt` normalizes negative indices and returns the kernel `None` singleton on out-of-range.

Historical fixture `option_list_oob_chain.telos` explicitly depends on `List.at(5).isNone`.

That fixture and older TDR-0039 rationale preserve the former total-`at` model but no longer override the accepted List specification.

### Array

Current source declares:

```telos
at(_ i: Int) -> T | None = rawAt(i)
```

and `rawAt` likewise returns `None` on miss.

This conflicts with the newer direct-read contract and also widens `first`/`last` to `Option<T | None>` unnecessarily.

### Bytes

Current `Bytes.at(i) -> Int = rawAt(i)` delegates to a primitive whose documented historical convention returns `None` on out-of-range.

That conflicts with the accepted bounds-checked direct-read surface.

## Minimal migration

Do **not** immediately change the primitive floor.

The lowest-risk migration keeps total internal `rawAt` for optional reads and changes public source wrappers.

### List

Conceptual accepted source:

```telos
at(_ index:Int) -> T {
  let n = size
  let mut i = index
  if i < 0 { i = n + i }
  if i < 0 or i >= n {
    throw IndexError("List index out of range")
  }
  return rawAt(i)
}

get(_ index:Int) -> Option<T> {
  let n = size
  let mut i = index
  if i < 0 { i = n + i }
  if i < 0 or i >= n { return None }
  return Some(rawAt(i))
}
```

Whether direct `at` should accept negative indices must be checked against the final direct-index wording; List currently says `get` accepts negatives and only says `at` fails invalid. Do not infer negative-direct behavior from legacy rawAt.

### Array

- make direct `at` return `T` and raise on invalid index;
- make `first/last` become `Option<T>`;
- keep `get` optional;
- direct bracket remains strict;
- use canonical normalized index in `rawAt/rawSet` after source validation.

### Bytes

- validate direct `at` before `rawAt` and raise canonical IndexError;
- keep `get` optional;
- pass canonical normalized indexes into raw primitives after source proof.

## Primitive question

After public migration, decide whether internal `rawAt` should remain total or become strict.

Reasons to retain total rawAt:

- historical primitive floor already exists;
- `get` can use it safely;
- no ABI/native-surface churn.

Reasons to make rawAt strict:

- public wrappers already prove bounds;
- eliminates ambiguous kernel `None` payload from an internal method typed as T;
- simplifies proven-index specialization.

Preferred first implementation: **retain rawAt ABI**, fix source wrappers, then let compiler proven-index lowering bypass duplicate normalization on validated paths.

## Compiler interaction

`architecture/implementation/proven-indexed-access.md` must use the accepted public contract:

- strict `at` invalid path raises before proven access;
- optional `get` invalid path returns None before proven access;
- only the dominated valid branch lowers to a proven raw load;
- legacy total-at behavior must not be encoded into optimized public methods.

## Destructuring

TDR-0039 used total List.at as historical rationale for an explicit destructuring arity guard.

Changing public `at` to strict does not invalidate the lowering:

1. initializer is still evaluated once;
2. arity/shape guard still runs first;
3. guarded positional reads are in-range;
4. no user-observable out-of-range `at` occurs on a valid pattern.

Update stale rationale/tests, not the working lowering shape.

## Test migrations

### Replace legacy optional-at fixtures

`option_list_oob_chain.telos` should move optional access to `get`:

```telos
xs.get(5).map(...).unwrapOr(...)
```

and add a negative fixture that `xs.at(5)` raises.

### Collection contract harness

Remove/rename any `BareValue` contract assumption that includes out-of-range totality. In-range direct reads may still return bare values.

### Array / Bytes

Add:

- strict direct out-of-range;
- optional get miss;
- negative optional read;
- valid direct read;
- strict write.

## Optimization sequencing

Do this alignment **before** production proven-index optimization.

Otherwise optimized and unoptimized paths risk preserving different public contracts.

## Non-goal

This plan does not rewrite historical accepted-decision documents. They remain design history; `docs/spec` owns current semantics.
