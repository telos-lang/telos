# Flow typing across suspension

[Design index](../README.md) · 15 · Proposed contract

## Rule already in force

Apply [mutation and alias invalidation](../../../../../docs/spec/lang/typing/type-tests.md#27-mutation-aliasing-and-refinement-invalidation) to operations that can let another computation mutate the storage supporting a proposition. [Matching evaluation](../../../../../docs/spec/lang/matching/evaluation-and-sites.md) separately protects the scrutinee snapshot when a guard suspends. These rules govern cold checking, incremental checking and optimized code.

```telos
if box.value is String {
  pending.await
  box.value.uppercase()
}
```

Assume `box.value` is a mutable field of a broader declared type and the last selector requires `String`. Another fiber can replace the field before resumption. Require a fresh proof at the second read. For a computed getter a second call may already be unstable before any suspension. Do not use such a getter to prove a suspension-specific regression.

```telos
let saved = box.value
if saved is String {
  pending.await
  saved.uppercase()
}
```

An immutable local still holds the tested value. Preserving that value's stable nominal type says nothing about the current contents of a mutable object reachable from it.

## Decision table

| Supporting storage or fact | After a possible transfer |
|---|---|
| Stable identity of an immutable local or captured immutable value | Retain the identity-based proposition |
| Mutable cell captured by another closure | Drop a narrowing that can be falsified |
| Field reachable through aliases | Re-read and recheck before a narrowed operation |
| Proven unaliased local with no reachable writer | Retain only if the existing analysis establishes that proof |
| Snapshot of a scrutinee | Keep the already evaluated value, including bindings still live for the arm |
| Mutable outer variable referenced by a guard | Invalidate on resume and before later alternatives where necessary |

## No special name table

An arbitrary callback or dynamic send can hide the transfer. Treat opaque mutation conservatively. An operation named `await` need not suspend, and an innocent-looking helper may wait. Neither name nor a runtime observation of immediate readiness establishes a static proof. Preserve existing invalidation on assignment and native calls. Joining paths can keep only facts valid on every incoming path. Apply this on exceptional edges as well.

Conservative invalidation may make an existing unsound program require a snapshot or re-test. That cost is narrower than invalidating all immutable facts. Do not add a callable modifier or introduce an alternate flow engine for fibers.

## Evidence

Pair each row with a positive and negative semantic case. Repeat through a helper, generic callback, dynamic dispatch, an alias mutation and a guard that resumes false. Assert a single evaluation of the scrutinee and correct handling of a subsequent arm. Change a closure to capture a writer, compare incremental diagnostics with a cold run, undo the edit and check restoration. An optimized run must never reuse the stale field value.
