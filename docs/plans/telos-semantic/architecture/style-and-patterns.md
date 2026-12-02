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
