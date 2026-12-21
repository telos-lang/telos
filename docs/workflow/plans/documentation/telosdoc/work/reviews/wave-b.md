# Wave B WIP review

Status: first authoring pass complete for everyday semantic foundations.

## 1. Current WIP artifacts

- `wave-b/option-result.md`
- `wave-b/iteration.md`
- `wave-b/relations.md`
- `wave-b/control-scalars.md`

## 2. Source synchronization improvements

### `Option` uses `flatMap`, not the older proposed `andThen` spelling

The conceptual planning draft used `andThen` for optional chaining. Current Universe uses:

```telos
flatMap<U>(_ f: (T) -> Option<U>) -> Option<U>
```

The WIP follows the live API. `Result` separately uses `andThen`.

### Extraction failure is intentionally non-uniform in current source

Current source has:

```text
Option.unwrap
  None -> ArgumentError

Result.unwrap
  Error(e) -> e.raise()

Result.unwrapErr
  Ok(_) -> fresh generic Error

Result.expect / expectErr
  failed extraction -> UnwrapError carrying caller diagnostic context
```

The WIP now documents these operations according to the live surface rather than collapsing them into a generic unwrap-error story. A later planned diagnostics redesign may rationalize the family, but it is not the current implementation.

### `PartialOrd` documentation must include `Unordered`

The current source member comment for `<=>` lists only `Less`, `Equal`, and `Greater`, but `Ordering` has four cases and `PartialOrd` exists precisely because some pairs may be unordered.

The staged contract now makes `Ordering::Unordered` explicit and defines `Ord` as the stronger contract that must never produce it.

## 3. Documentation compression opportunities

### `Option` and `Result` are over-documented at the member level

Many current comments restate the implementation branch-by-branch. That information is correct but costly to scan.

The staged style is:

```text
parent type
  teaches variant model + when to choose the abstraction

high-value combinator
  says which side invokes the callback and which side propagates

obvious query
  one sentence
```

For example, `map` does not need six paragraphs once the `Option` type comment establishes the propagation rule.

### Iteration needs behavior-oriented detail

The opposite is true for iteration: short signatures hide important state/evaluation semantics. The staged `Iter` comment therefore explicitly covers:

- single-pass consumption;
- sticky exhaustion;
- adapter laziness;
- finite versus unbounded traversal.

`Iterate` explicitly does not promise cursor freshness because current Universe provides `Iterate` for every `Iter` by returning `self`.

## 4. Active Wave B blockers / questions

### BLOCK-B1 — inherent `hash` surfaces versus `Hash` evidence

`Option`, `Result`, `Bool`, and several other concrete values expose a `hash` member in source, while the accepted model says actual hash-key capability is gated by `Hash` conformance/evidence.

Documentation must distinguish:

```text
having a member named hash
!= automatically satisfying T |= Hash
```

Do not state that these generic types are universally hashable until conditional conformance behavior is verified.

### RESOLVED-B2 — sticky exhaustion ownership

`docs/spec/next/iteration/iterator.md` is the canonical owner: `None` denotes exhaustion, and once an iterator returns `None`, every later `next` on that same iterator also returns `None`. The staged `Iter.next` documentation can state this normatively.

### BLOCK-B3 — Bool source signature versus branch contract

Runtime primitives and the accepted sacred-selector decision make the semantics clear: the selected argument is a zero-argument callable; one-armed forms return `Some(result)` when taken and `None` when untaken; the paired form returns the selected callable result directly.

The remaining problem is the current broad `Dynamic` source signature/comment, not unknown runtime behavior. Production source should be tightened or otherwise explicitly encode the callable/Option contract.

### RESOLVED-B4 — `Error` public metadata surface

Accepted TDR-0062 explicitly defines three current user-visible structured error concepts beyond `message`:

- `kind`: a symbolic machine-readable condition;
- `cause`: the one user-visible causal chain;
- `displaced`: the independent failure superseded by a raising cleanup.

The staged Error documentation now includes those concepts while keeping backing storage and traceback/runtime machinery private. A later planned diagnostic-model migration may replace them, but it is not the current public contract.

## 5. Cross-type guidance now established

### Absence / failure / raised control

```text
Option<T>
  expected absence; no error payload

Result<T,E>
  recoverable failure with explicit payload

raise Error
  leave current operation through error handling
```

### Equality / identity / keys

```text
==              ordinary semantic equality
===             exact sameness
Eq              law that == is an equivalence relation
Hash / KeyEq    canonical key relation + compatible hash
```

### Traversal

```text
Iter
  one stateful traversal in progress

Iterate
  can provide an iterator
  freshness/repeatability depends on the concrete source
```

## 6. Readability review

The Wave B WIP intentionally uses less documentation than the current source for straightforward combinators, and more documentation than the current source for hidden semantic contracts such as iterator consumption and ordering laws.

This follows the core Telosdoc rule: **documentation depth follows semantic density, not method count or source size**.

## 7. Next Wave B actions

1. locate/ratify sticky exhaustion ownership;
2. audit conditional `Hash` conformances for `Option`, `Result`, `Bool`, and related values;
3. verify `Bool` branch-helper evaluation behavior;
4. keep current extraction-failure behavior explicit unless the planned diagnostic redesign is implemented first;
5. run link/reference and comment-width checks;
6. later inspect generated rendering before production migration.