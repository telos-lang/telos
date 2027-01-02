---
ticket_code: T0248
status: closed
priority: P0
work_unit: T3
gate: G3
decisions: [D6, D7]
depends_on: [T0246, T0247]
---

# Unwind to the callback floor and preserve every saved exit through ensure

Closed · P0 · [T3](../../plans/universe/errors/implementation.md#t3-extend-the-existing-control-machinery) · [G3](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D6, D7](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Check handler membership](universe.errors.handler-proof.md) · [Root the occurrence](universe.errors.occurrence.md).

## Scope

Use the existing control stack for typed recovery and cleanup. Every exit must have one owner, including private operator decline, suspension and host termination.

## Implementation

1. Thread the proved target, arity and occurrence through OnBody, OnMatch and OnHandler. Restore the callback floor before entering user code. Run a matching callback outside its own protection and preserve misses.
2. Store the pending transfer in EnsureCleanup. Resume once, discard normal cleanup values and let a winning guest raise retain the displaced occurrence. Preserve preexisting history, prevent identity cycles and bound the chain.
3. Classify guest-native failures once at the producer. Preserve private decline destinations, live nonlocal targets and host exit policies. Bypass guest cleanup on fatal faults.

## Acceptance criteria

- [x] The ordered trace is `body, A, B, cleanup` when A raises B. A handler never catches its own replacement error. A suspended cleanup runs once across resumption.
- [x] Two failing cleanups retain `outer → inner → body`. Rethrowing the same occurrence creates no self-link. Prior views and causal links remain unchanged.
- [x] Returning cleanup restores a saved return, raise, private decline or nonlocal transfer. Raising cleanup supersedes each. Fatal and hard host stops never become catchable conditions.

## Implementation in the consolidation candidate

A handler owns its active transfer. Cleanup preserves a displaced failure
without changing the payload or an existing observation. Rethrowing a
winner keeps its prior history and appends distinct displaced producers.
The trial limit is eight links. `errors/occurrence_control_matrix.telos`
now verifies ordered `body,A,B,cleanup,` when handler A raises B (no
self-catch), returning cleanup restoring a saved return and rethrown raise,
and cleanup raise superseding a saved return.

Both private transfers now run through returning and raising cleanup
under forced collection. VM tests check the owning probe IP, the nonlocal frame token and heap value, and the absence of displaced
history on a superseding raise. The suspended cleanup fixture counts
entries and collects between yields. The typed handler fixture covers
group dispatch, case misses, a replacement raise and the Raised binder.

See the [DIAG001.C1.P2 evidence](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#debug-verification-for-the-cutover).

## Verification

Strict private Universe SHA-256
`361db6da180f69b00ea10831eac7d39337d70c443da1974a1ced7895e9017d31` on the debug pair.
Native surface check passed for 607 declarations. The parser passed 3/3,
semantic existential checks 28/28 and selected core library tests 36/36.
Errors passed 21/21 positive and 13/13 negative cases. Concurrency passed
147/147 positive and 19/19 negative cases. Both source-denied tests passed
(2/2), as did the CLI traceback check (1/1 with `CARGO_INCREMENTAL=0`).

Exercise every row of the cleanup matrix under forced GC. Run `fatal_does_not_run_ensure_cleanup`, the first-match corpus fixture and the two cleanup tests linked below. Record handler counts, root observations and the winning transfer.

## References

- Telos source · [`callable/closure.telos`](../../plans/universe/errors/source/universe/src/callable/closure.telos) · [`diagnostic/error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/error.telos)
- Telos tests · [`errors/experience.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Guest fixtures · [`aNewRaiseCanReachTheNextHandlerAndCleanupRunsOnce`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L90) · [`cleanupDisplacesWithoutChangingTheCauseChain`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L107)
- Rust reference · [`control.rs · Exit`](../../plans/universe/errors/source/rust/src/control.rs#L200) · [`control.rs · Pending`](../../plans/universe/errors/source/rust/src/control.rs#L268) · [`runtime.rs · displacement_appends_existing_history_without_cycles_or_mutation`](../../plans/universe/errors/source/rust/tests/runtime.rs#L122)
- Integration points · [`telos-core/src/primitive/block.rs`](../../../../telos-core/src/primitive/block.rs) · [`telos-core/src/vm/control.rs`](../../../../telos-core/src/vm/control.rs) · [`telos-core/src/vm/dispatch.rs`](../../../../telos-core/src/vm/dispatch.rs) · [`telos-core/src/vm/gc.rs`](../../../../telos-core/src/vm/gc.rs) · [`telos-core/src/vm/api.rs`](../../../../telos-core/src/vm/api.rs) · [`telos-core/tests/fixtures/language/errors/`](../../../../telos-core/tests/fixtures/language/errors)
- Design and evidence · [cleanup is an exit rule](../../plans/universe/errors/handling.md#cleanup-is-an-exit-rule) · [behavioral oracles that are easy to miss](../../plans/universe/errors/verification.md#behavioral-oracles-that-are-easy-to-miss)

## Acceptance evidence

The saved exits and displacements are covered by the control
matrix, the suspended generator and fatal, decline and nonlocal transfer
tests. Handler proof publication remains separately tracked by
[handler membership](universe.errors.handler-proof.md).

See the [acceptance review](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#acceptance-review) for the selected tests and private image.

### Current private debug verification

Debug CLI and strict private Universe at
`ca89470cbf9b2630e1321418715477a7c4bf67c424d3daf98bb6d0a61c22fcd7`.
The 50 library tests and 33 core integration tests passed. The focused
proxy and source-denied package selection passed 2/2, with the legacy
proxy also in the 33. The errors corpus passed 23 positive and 16
negative cases. Concurrency passed 147 positive and 19 negative cases.
Both CLI traceback tests and the provider visibility test passed with
`CARGO_INCREMENTAL=0`.
See the [final receipts](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#final-coordinated-verification)
for the build, earlier failures and exact test selections.
