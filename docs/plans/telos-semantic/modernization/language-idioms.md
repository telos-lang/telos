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

## Refutable iteration request

The requested `for let Some(value) = ...` is **not implemented by the current parse_for**: it expects a pattern followed by in, not a let binding and equals. Do not invent its semantics in executable staged source. Candidate language requirement: qualify whether this means a repeated optional pull (termination on None) or filtering elements of an iterable (skip nonmatching elements); these are distinct operations. Existing idioms:

```telos
while let Some(item) = cursor.next {
  consume(item)
}
for candidate in optionalItems {
  if let Some(item) = candidate {
    consume(item)
  }
}
```

If a refutable for form is ratified, add a parser/semantic/runtime fixture for the exact spelling and specify exhaustion, nonmatch, scope, destructuring, and strict zip interaction. Keep any compiler change outside this plan pending explicit authorization.

## Contextual variant style

Prefer bare variant names in match patterns where scrutinee's exact sum type fixes the owner. Prefer bare construction when a concrete expected result type fixes the owner. Retain qualifiers in mixed/unknown type contexts, generic inference boundaries, comparison RHS without expected type evidence, nested sum constructors with unclear context, and ambiguity with types or lexical bindings. Verify resolution, not just parser acceptance. Examples: `match relation { Proven => ...; Blocked(reason) => ... }`, `match self.get(id) { Tuple(shape) => ... }`, and `recordRow(...) -> RecordRowFormation { ... Formed(...) }`. No global text replacement of constructor names in arbitrary expressions.
