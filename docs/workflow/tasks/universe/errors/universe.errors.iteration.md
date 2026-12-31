---
ticket_code: T0266
status: planned
priority: P1
work_unit: T7
gate: G7
wave: 2
decisions: [D2, D6, D11]
depends_on: [T0264]
---

# Align tuple access, strict zip and compiler-generated iteration failures

Planned · P1 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D2, D6, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Retain argument coordinates](universe.errors.arguments.md).

## Scope

Give tuple indexing and strict zip one observable contract across library adapters, native tuple primitives and compiler-generated loops. Reuse the indexing family established with the argument products.

## Implementation

1. Trace static tuple checks and dynamically rejected accesses. Keep compile-time rejections intact and retain the original coordinate and arity for guest failures.
2. Carry the zero-based attempted row and first exhausted lane into ZipLengthMismatch before discarding iterator state. Wire both the adapter and loop lowering through the same structured construction.
3. Protect iterator consumption and terminal state. Test all lanes ending together, unequal lengths in either direction, multiple exhausted lanes, repeated next calls and an iterator that raises independently.

## Acceptance criteria

- [ ] Native and source tuple accesses agree on valid coordinates and rejected payloads. Statically impossible accesses still receive the owning compile-time diagnostic.
- [ ] Strict zip reports the same position and exhausted lane through the adapter and the lowered loop. Ordinary zip and a simultaneous end terminate normally.
- [ ] Counting iterators show no extra reads for diagnosis or after terminal exhaustion. An underlying raise retains its original error and occurrence.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Compare instrumented per-lane read logs and typed catches across adapter, loop and imported code. Include zero-length lanes and a nonzero failing row.

## References

- Telos source · [`tuple.telos`](../../../plans/universe/errors/source/universe/src/tuple.telos) · [`diagnostic/indexing.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/indexing.telos) · [`diagnostic/iteration.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/iteration.telos) · [`iteration/adapters/zip.telos`](../../../plans/universe/errors/source/universe/src/iteration/adapters/zip.telos) · [`iteration/iter.telos`](../../../plans/universe/errors/source/universe/src/iteration/iter.telos) · [`iteration/iterate.telos`](../../../plans/universe/errors/source/universe/src/iteration/iterate.telos)
- Telos tests · [`errors/experience.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Rust reference · [`bridge.rs · raise`](../../../plans/universe/errors/source/rust/src/bridge.rs#L33) · [`control.rs · Raised`](../../../plans/universe/errors/source/rust/src/control.rs#L46) · [`native.rs · box_result`](../../../plans/universe/errors/source/rust/src/native.rs#L87)
- Integration points · [`telos-core/src/primitive/tuple.rs`](../../../../../telos-core/src/primitive/tuple.rs) · [`telos-core/src/compiler/lib/loops.rs`](../../../../../telos-core/src/compiler/lib/loops.rs) · [`packages/universe/src/iteration/adapters/zip.telos`](../../../../../packages/universe/src/iteration/adapters/zip.telos) · [`packages/universe/src/tuple.telos`](../../../../../packages/universe/src/tuple.telos) · [`telos-core/src/error.rs`](../../../../../telos-core/src/error.rs)
- Design and evidence · [class ledger](../../../plans/universe/errors/migration.md#class-ledger) · [producers and callers](../../../plans/universe/errors/migration.md#producers-and-callers) · [behavioral oracles that are easy to miss](../../../plans/universe/errors/verification.md#behavioral-oracles-that-are-easy-to-miss)
