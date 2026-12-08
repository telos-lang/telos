# Iterator representation and composition

[Map](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/library/core/src/iter/adapters/map.rs#L58-L74) contains source iterator I and callback F. [Filter](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/library/core/src/iter/adapters/filter.rs#L18-L29) contains source I and predicate P. [FilterMap](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/library/core/src/iter/adapters/filter_map.rs#L18-L57) similarly stores iterator and optional-result mapper. [Copied](https://github.com/rust-lang/rust/blob/af3d95584dbddcae597890340995509a7fb47a50/library/core/src/iter/adapters/copied.rs#L20-L39) wraps an iterator of references. Each adapter is a value with concrete type, not an eagerly produced sequence. The must_use annotations document lazy evaluation.

Map.next forwards next to source then transforms Some; Filter.next delegates to source.find(predicate); size_hint of Map preserves bounds, Filter changes lower bound to zero and retains upper. These pull paths remain available even if terminal consumer uses a different internal iteration path. A custom Iterator may override any applicable methods; the contract is not a textual rewrite of arbitrary functions called map/filter.

Pipeline probe type shape:
```text
Map<Filter<Copied<Iter<i64>>, PredicateClosure>, MapperClosure>
```
Unoptimized MIR shows each adapter constructor and concrete callback identity. No Vec construction or other intermediate collection is present in the source pipeline. Optimized IR eliminates adapter state and static callbacks.

Telos: distinguish a lazy view/iterator contract from eager collections. A lazy operator returns a representation of pending traversal, so interleaving and short circuit are part of its semantics. Transforming an eager pipeline to lazy traversal can remove effects or reorder failures. Audit protocol witnesses and exact selected methods; user-overridable operations cannot be bypassed by a name match. A source-specific traversal kernel can be shared with T0047; IASR can eliminate per-element Option/tuple where proven. Escaping adapters, multi-consumer, mutable sources and resumability require explicit analysis.
