---
ticket_code: T0248
status: planned
priority: P0
work_unit: T3
gate: G3
decisions: [D6, D7]
depends_on: [T0246, T0247]
---

# Unwind to the callback floor and preserve every saved exit through ensure

Planned · P0 · [T3](../../../plans/universe/errors/implementation.md#t3-extend-the-existing-control-machinery) · [G3](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D6, D7](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Check handler membership](universe.errors.handler-proof.md) · [Root the occurrence](universe.errors.occurrence.md).

## Scope

Use the existing control stack for typed recovery and cleanup. Every exit must have one owner, including private operator decline, suspension and host termination.

## Implementation

1. Thread the proved target, arity and occurrence through OnBody, OnMatch and OnHandler. Restore the callback floor before entering user code. Run a matching callback outside its own protection and preserve misses.
2. Store the pending transfer in EnsureCleanup. Resume once, discard normal cleanup values and let a winning guest raise retain the displaced occurrence. Preserve preexisting history, prevent identity cycles and bound the chain.
3. Classify guest-native failures once at the producer. Preserve private decline destinations, live nonlocal targets and host exit policies. Bypass guest cleanup on fatal faults.

## Acceptance criteria

- [ ] The ordered trace is `body, A, B, cleanup` when A raises B. A handler never catches its own replacement error. A suspended cleanup runs once across resumption.
- [ ] Two failing cleanups retain `outer → inner → body`. Rethrowing the same occurrence creates no self-link. Prior views and causal links remain unchanged.
- [ ] Returning cleanup restores a saved return, raise, private decline or nonlocal transfer. Raising cleanup supersedes each. Fatal and hard host stops never become catchable conditions.

## Verification

Exercise every row of the cleanup matrix under forced GC. Run `fatal_does_not_run_ensure_cleanup`, the first-match corpus fixture and the two cleanup tests linked below. Record handler counts, root observations and the winning transfer.

## References

- Telos source · [`callable/closure.telos`](../../../plans/universe/errors/source/universe/src/callable/closure.telos) · [`diagnostic/error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/error.telos)
- Telos tests · [`errors/experience.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Guest fixtures · [`aNewRaiseCanReachTheNextHandlerAndCleanupRunsOnce`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L90) · [`cleanupDisplacesWithoutChangingTheCauseChain`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L107)
- Rust reference · [`control.rs · Exit`](../../../plans/universe/errors/source/rust/src/control.rs#L200) · [`control.rs · Pending`](../../../plans/universe/errors/source/rust/src/control.rs#L268) · [`runtime.rs · displacement_appends_existing_history_without_cycles_or_mutation`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L122)
- Integration points · [`telos-core/src/primitive/block.rs`](../../../../../telos-core/src/primitive/block.rs) · [`telos-core/src/vm/control.rs`](../../../../../telos-core/src/vm/control.rs) · [`telos-core/src/vm/dispatch.rs`](../../../../../telos-core/src/vm/dispatch.rs) · [`telos-core/src/vm/gc.rs`](../../../../../telos-core/src/vm/gc.rs) · [`telos-core/src/vm/api.rs`](../../../../../telos-core/src/vm/api.rs) · [`telos-core/tests/fixtures/language/errors/`](../../../../../telos-core/tests/fixtures/language/errors/)
- Design and evidence · [cleanup is an exit rule](../../../plans/universe/errors/handling.md#cleanup-is-an-exit-rule) · [behavioral oracles that are easy to miss](../../../plans/universe/errors/verification.md#behavioral-oracles-that-are-easy-to-miss)
