# Code style and design patterns

1. **Semantic names.** Prefer `DeclarationId`, `TypeElaboration`, `Relation`, `Resolution`; avoid vague names such as `Node`, `Thing`, `Context` or `State` without qualification.
2. **Strong IDs.** Never accept raw `Int` where a semantic identity is intended.
3. **Immutable products, explicit mutable sessions.** Keep declarations, types, resolutions and diagnostics immutable; concentrate mutation in named stores/builders/sessions.
4. **Sum types for alternatives.** Use `data` for declaration kinds, semantic types, resolution outcomes, relation outcomes and constraints.
5. **Formation before querying.** Validate and canonicalize once at construction boundaries.
6. **No stringly compiler logic.** Names are strings only when truly source names; codes, kinds, namespaces and modes are dedicated types.
7. **No exception-driven source errors.** User mistakes produce diagnostics/results.
8. **Budget recursive algorithms.** Relations, normalization, inference and explanation traversal have explicit resource limits.
9. **Deterministic publication.** Sort diagnostic/snapshot/fingerprint output by stable keys.
10. **Generation-safe caching.** Do not cache solver-local or transient views beyond their owner.
11. **Adapters over shared representation.** Parser, Rust authority and reflective typing interoperate through explicit adapters.
12. **Comments explain authority and invariants.** Do not narrate obvious control flow.
13. **Tests encode laws.** Prefer reflexivity, idempotence, commutativity and coherence tests where semantics define them.
14. **Optimize after measuring.** Instrument first; accelerate measured hot paths without changing semantic contracts.

## Idiomatic Telos

- Prefer direct `for item in source` for traversal. Do not manufacture an index unless position is part of the algorithm. Use `while let` for a stateful pull/worklist and `while` for convergence or index-sensitive mutation.
- Prefer `find(where: ...)`, `any(where: ...)`, `all(where: ...)`, `iter.map`, `filterMap`, `flatMap` and folds when their evaluation order and short-circuit behavior fit. Materialize exactly once where the return contract is eager. Avoid `List.toList` as a copying operation (it returns self).
- Keep nominal identity comparison at the identity boundary. Change raw comparisons only after confirming derived or explicit Eq/Hash semantics; do not use Dynamic to bypass generic constraints.
- Distinguish sequence order from set membership. Preserve precedence, first-match and first-blocked behavior, diagnostic order, and identity allocation order.
- Compose Analysis and relation results with domain-specific operations. Do not turn incomplete proof rules into refutations or eagerly consume recursive proof obligations.
- Prefer typed indexes and immutable published products when measured; isolate mutable builders. Separate structural interning identity from deterministic serialized fingerprints.
- Use concise expressions and selector labels when they communicate semantic roles. Do not introduce abstraction layers solely to demonstrate language features.
- A compiler workaround requires a minimal reproduction, affected source location, expected semantics, and removal criteria. Approved staged syntax such as refutable `for let` is used with a tracked compiler dependency and explicit qualification gates.
- Review every new indexed traversal and every new raw-identity comparison. The acceptance criterion is justified semantics, not a zero-while metric.

See [modernization workstream](../modernization/README.md) for the staged implementation and qualification gates.

### Native iteration and sum syntax

Prefer `for item at index in items` to artificial counters, and `for left in lhs, right in rhs` to paired indexing after validating equal lengths. Use bounded ranges for genuine index intervals, `while let` for optional pulls, and `for let pattern in source` for intentionally refutable filtering (approved target, compiler dependency). Use contextual bare variants in exact typed patterns and result positions; keep explicit owners when inference needs them. For ordered mutable indexes choose a tree-based collection where sorted insertion/search is material; do not replace a linear scan with repeated sorting. See [language idioms](../modernization/language-idioms.md) and [Universe candidates](../modernization/universe/README.md).
