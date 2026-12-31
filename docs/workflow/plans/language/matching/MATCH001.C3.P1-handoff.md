# MATCH001.C3.P1 Handoff

- `sequence_pattern_typing(ctx, subject, prefix_len)` is the canonical source for sequence family masks, element types, and owner-preserving `*rest` types (`List`, `Array`, `Vector<T, n - k>`).
- `CheckingContext::data_component_is_visible` enforces real viewer-scoped getter accessibility on nominal products (`R15c`).
- Static evaluation now has parity for two-lane `Tuple` rests, closed-by-default `Record` + `**rest`, substituted `Product` targets, and owner-preserving `Sequence` `*rest`.
- `Map` remains runtime-only in `StaticValueData` (returns `NoMatch` for non-Map static values per `R8b`).
