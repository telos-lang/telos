---
ticket_code: T0271
status: planned
priority: P1
work_unit: T7
gate: G7
wave: 4
decisions: [D1, D6, D7, D11]
depends_on: [T0268]
---

# Distinguish managed rejections from hard limits and corrupt runtime state

Planned · P1 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D6, D7, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Migrate the test framework](universe.errors.testing.md).

## Scope

Assign each limit to the producer that knows whether the VM can safely continue. Make managed capacity and depth failures recoverable only with a valid guest state and sufficient evidence.

## Implementation

1. Trace ResourceLimit, list and byte capacity and allocation, call and type nesting depth, Option nesting and send arity to the actual guard. Separate managed refusal from hard resource policy, allocator failure and corrupt metadata.
2. Use the applicable ResourceExhausted case with requested and allowed sizes, actual arity or depth limit. Preserve Buffer.push as a returned failure. Do not allocate a new guest error if the failing path cannot safely construct it.
3. Keep deadline, cancellation, hard step/allocation exhaustion and host OOM under execution control. Test the terminal path through a controlled fault injector or a bounded host limit.

## Acceptance criteria

- [ ] A full buffer reports the actual request and capacity with cursor and contents unchanged. Exactly-at-limit success and first-over-limit rejection agree across the checked clients.
- [ ] A managed failure can be observed by the correct Result consumer or handler and executes the required cleanup. Depth and arity errors identify their own limits.
- [ ] Hard stops bypass guest catches and cleanup. The failure channel does not reenter guest allocation or formatting, and the host receives the existing terminal reason exactly once.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Run paired managed and terminal boundary fixtures with counters for catches, cleanup and host callbacks. Use bounded synthetic limits. Record every audited producer, including those proven unreachable.

## References

- Telos source · [`diagnostic/runtime.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/runtime.telos) · [`collection/buffer.telos`](../../../plans/universe/errors/source/universe/src/collection/buffer.telos) · [`collection/bytes.telos`](../../../plans/universe/errors/source/universe/src/collection/bytes.telos) · [`collection/list.telos`](../../../plans/universe/errors/source/universe/src/collection/list.telos) · [`result.telos`](../../../plans/universe/errors/source/universe/src/result.telos)
- Rust reference · [`control.rs · Stop`](../../../plans/universe/errors/source/rust/src/control.rs#L193) · [`control.rs · Exit`](../../../plans/universe/errors/source/rust/src/control.rs#L200) · [`control.rs · Pending`](../../../plans/universe/errors/source/rust/src/control.rs#L268) · [`runtime.rs · cleanup_preserves_private_and_nonlocal_transfers_but_skips_host_stops`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L145)
- Integration points · [`telos-core/src/error.rs`](../../../../../telos-core/src/error.rs) · [`telos-core/src/primitive/resource.rs`](../../../../../telos-core/src/primitive/resource.rs) · [`telos-core/src/primitive/buffer.rs`](../../../../../telos-core/src/primitive/buffer.rs) · [`telos-core/src/primitive/list.rs`](../../../../../telos-core/src/primitive/list.rs) · [`telos-core/src/primitive/bytes.rs`](../../../../../telos-core/src/primitive/bytes.rs) · [`telos-core/src/vm/execution_control.rs`](../../../../../telos-core/src/vm/execution_control.rs) · [`telos-core/src/vm/fatal.rs`](../../../../../telos-core/src/vm/fatal.rs) · [`telos-core/tests/core/vm_execution_control.rs`](../../../../../telos-core/tests/core/vm_execution_control.rs)
- Design and evidence · [VM disposition](../../../plans/universe/errors/migration.md#vm-disposition) · [producers and callers](../../../plans/universe/errors/migration.md#producers-and-callers) · [behavioral oracles that are easy to miss](../../../plans/universe/errors/verification.md#behavioral-oracles-that-are-easy-to-miss)
