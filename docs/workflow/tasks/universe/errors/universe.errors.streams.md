---
ticket_code: T0275
status: planned
priority: P1
work_unit: T7
gate: G7
wave: 5
decisions: [D2, D3, D6, D7, D11]
depends_on: [T0274]
---

# Migrate stream protocol errors and preserve pending bytes across failures

Planned · P1 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D2, D3, D6, D7, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Migrate scheduler failures](universe.errors.fiber-errors.md).

## Scope

Replace the five stream and resource classes while preserving ownership of the pending bytes, busy flag and retry state across every exit. Keep the wrapped provider's failure distinct from the stream's own checks.

## Implementation

1. Map closed access, outstanding bytes, overlapping operation, invalid count and zero progress to StreamError at the operation that knows the count or name. Align native resource and Telos stream checks.
2. Track the acknowledged prefix on each short write. Restore only the unacknowledged suffix after synchronous failure, rejection or returned error. Use the failure observer to release the owning operation once without turning a failed future into success.
3. Preserve synchronous close and the outer future and inner Result of finish. Check second close, a close during a write, rejected flush and retry. Do not silently finish, close or discard outstanding bytes.

## Acceptance criteria

- [ ] Negative and excessive counts preserve both count and submitted length. Zero progress terminates with the correct remaining size. A short write then retry transmits the original sequence exactly once.
- [ ] Overlap neither cancels the active write nor clears its busy flag. Close with outstanding bytes reports the pending count and keeps the writer open. A second successful close is idempotent.
- [ ] A throw before submission, a rejected future and an inner failure remain independently observable. Original typed errors and stored occurrences survive recovery. No asynchronous branch loses a pending suffix or reports duplicate completion.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Drive a scripted provider through each exit and record submitted bytes, acknowledged bytes, pending suffix, busy/closed state, completion count and raised identity. In the imported stream fixture, acknowledge two of five bytes, fail on the next submission, then verify that retry submits exactly the final three bytes.

## References

- Telos source · [`collection/bytes.telos`](../../../plans/universe/errors/source/universe/src/collection/bytes.telos) · [`concurrency/future.telos`](../../../plans/universe/errors/source/universe/src/concurrency/future.telos) · [`concurrency/completion_source.telos`](../../../plans/universe/errors/source/universe/src/concurrency/completion_source.telos) · [`diagnostic/error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`result.telos`](../../../plans/universe/errors/source/universe/src/result.telos)
- Telos tests · [`errors/experience.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Rust reference · [`control.rs · Pending`](../../../plans/universe/errors/source/rust/src/control.rs#L268) · [`control.rs · ensure`](../../../plans/universe/errors/source/rust/src/control.rs#L257) · [`control.rs · rethrow`](../../../plans/universe/errors/source/rust/src/control.rs#L120) · [`runtime.rs · pending_cleanup_is_traced_and_survives_suspension`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L108)
- Integration points · [`packages/universe/src/collection/bytes.telos`](../../../../../packages/universe/src/collection/bytes.telos) · [`packages/universe/src/concurrency/future.telos`](../../../../../packages/universe/src/concurrency/future.telos) · [`telos-core/src/primitive/resource.rs`](../../../../../telos-core/src/primitive/resource.rs) · [`telos-core/src/primitive/bytes.rs`](../../../../../telos-core/src/primitive/bytes.rs) · [`telos-core/src/universe/core_classes.rs`](../../../../../telos-core/src/universe/core_classes.rs)
- Design and evidence · [class ledger](../../../plans/universe/errors/migration.md#class-ledger) · [producers and callers](../../../plans/universe/errors/migration.md#producers-and-callers) · [behavioral oracles that are easy to miss](../../../plans/universe/errors/verification.md#behavioral-oracles-that-are-easy-to-miss)
