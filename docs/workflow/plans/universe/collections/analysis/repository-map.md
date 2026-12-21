# Repository map for implementers

This is a targeted navigation index, not a complete repository inventory.

## Universe API/source

- `packages/universe/src/collection/map.telos` — persistent hash-map semantics/API precedent.
- `packages/universe/src/collection/mutable_map.telos` — mutable peer and mutation-version precedent.
- `packages/universe/src/collection/set.telos`
- `packages/universe/src/collection/mutable_set.telos`
- `packages/universe/src/collection/range_map.telos` — source-level persistent AVL precedent.
- `packages/universe/src/collection/buffer.telos` — bounded mutable storage.
- `packages/universe/src/collection/vector.telos` — immutable exact-extent sequence.
- `packages/universe/src/collection/array.telos`
- `packages/universe/src/collection/list.telos`
- `packages/universe/src/collection/ordered_set.telos` — positional ordering; do not conflate with sorted set.
- `packages/universe/src/iteration/iterate.telos` — `Collect` and conversions.
- `packages/universe/src/ordering.telos` — runtime ordering values/traits.

## Runtime storage/primitives

- `telos-core/src/heap/buffer.rs`
- `telos-core/src/primitive/buffer.rs`
- `telos-core/src/primitive/vector.rs`
- `telos-core/src/primitive/list.rs`
- `telos-core/src/primitive/array.rs`
- `telos-core/src/heap/persistent_keyed.rs`
- `telos-core/src/primitive/persistent_keyed.rs`
- `telos-core/src/primitive/map.rs`
- `telos-core/src/primitive/mut_map.rs`

## Compiler/runtime optimization

- `telos-core/src/compiler/lib/product_opt.rs` — scalar replacement/materialization.
- `telos-core/src/compiler/inliner.rs` — guarded source-call inlining machinery.
- `telos-core/src/compiler/lib/expr.rs` — invocation and sequence literal lowering.
- `telos-core/src/vm/dispatch.rs`
- `telos-core/src/vm/mod.rs` — world version/cache context.
- `telos-core/src/bytecode.rs`

## Normative specifications

- `docs/spec/lang/traits/ordering.md`
- `docs/spec/lang/traits/collection-capabilities.md`
- `docs/spec/lang/traits/hashing.md` — contrast with hash keyed collections.
- `docs/spec/lang/dispatch/worlds.md`
- `docs/spec/lang/dispatch/bilateral-operators.md`
- `docs/spec/lang/collection/sequence-literals.md`
- `docs/spec/lang/product/components.md`
- `docs/spec/lang/product/const-data.md`
- `docs/spec/lang/typing/static-evaluation.md`
- `docs/spec/lang/typing/generic-constraints.md`

## Verification and package examples

- `packages/slotmap/tests/` — package-local Telos tests.
- `packages/hypothesis/src/strategies/collections.telos` — collection property generation.
- `packages/testkit/`
- `docs/perf/METHODOLOGY.md`
- `benchmarks/`

## Planning workflow authority

- `AGENTS.md`
- `docs/agents/sol-principal-architect-project-doctrine.md`
- `docs/agents/prompt--create-plan.md`

Before editing any of these paths, inspect the current HEAD and local diff. This branch is active and the plan was intentionally created without resetting unrelated changes.
