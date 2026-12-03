# Native iteration and contextual variants

Branch parser evidence: telos-ast/src/parser.rs parse_for reads a pattern, optional `at` index binding, then requires `in` for each comma-separated lane. Existing fixture telos-core/tests/fixtures/language/iteration/iteration_for_option_c.telos demonstrates:

```telos
for item in items { consume(item) }
for item at index in items { consume(index, item) }
for left in lhs, right in rhs { consume(left, right) }
for (key, value) in pairs { consume(key, value) }
for offset in 0..size { consume(Int(offset)) }
```

Range's current Item is numeric rather than established Int; preserve typed indexing via explicit conversion only for proven integral bounds. Half-open ranges avoid off-by-one. Parallel lanes require equal lengths (keep previous explicit size checks); check return/break/continue behavior, evaluation once, ordinals, and capture freshness.

## Refutable iteration — approved staged target

The user approved the explicit counterpart `for let pattern in iterable`. Use it in the candidate semantic source now. It skips nonmatching items, unlike ordinary `for pattern in iterable`, which currently raises on mismatch. This is an intentional compiler dependency, not an implemented grammar feature. See [compiler implementation requirements](refutable-for.md).

```telos
for let Some(value) in optionalItems {
  consume(value)
}

for let Ready(signature) in signatures.iter.map(|entry| entry.result) {
  consume(signature)
}
```

Use only when dropping nonmatches is the actual algorithm. Never filter out Blocked/Invalid from proof, fail-fast traversal, or diagnostic propagation. Keep `while let Some(value) = cursor.next` for a pull loop terminating on exhaustion. The form with equals after for-let is not part of the proposal.

## Contextual variant style

Prefer bare variant names in match patterns where scrutinee's exact sum type fixes the owner. Prefer bare construction when a concrete expected result type fixes the owner. Retain qualifiers in mixed/unknown type contexts, generic inference boundaries, comparison RHS without expected type evidence, nested sum constructors with unclear context, and ambiguity with types or lexical bindings. Verify resolution, not just parser acceptance. Examples: `match relation { Proven => ...; Blocked(reason) => ... }`, `match self.get(id) { Tuple(shape) => ... }`, and `recordRow(...) -> RecordRowFormation { ... Formed(...) }`. No global text replacement of constructor names in arbitrary expressions.
