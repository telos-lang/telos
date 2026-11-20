# IMPLEMENTATION INCIDENT — RESOLVED

## 1. Identity

- Program: `TEST004`
- Checkpoint: `TEST004.C2`
- Plan/task: `TEST004.C2.P1.T2`
- Repository: `/Users/altunhasanli/telos-lang/.worktrees/next`
- Branch/revision: `next` / `5483f1931`

## 2. Escalation trigger

The attempted evaluator change reached a compiler artifact publication failure. Completing T2 may require a VM/compiler control-flow contract or a new owner for assumption state; the plan requires escalation before either change.

## 3. Required invariant

A caught `Assume.that(false)` must still discard its example. Preserve the typed strategy contract:

```telos
Strategy<T>.draw<P>(DrawData<P>) where P |= ChoiceProvider
```

## 4. Expected architecture

`TEST004.C2.P1.T2` says to reuse an internal control channel. If enforcing rejection needs a new VM/compiler control-flow contract, stop and escalate. The current implementation uses a process-wide `Assume` latch around predicate calls.

## 5. Observed behavior before the fix

`Evaluator.evaluate` calls `Strategy.draw` before arming the latch. An uncaught `Discard` is classified during generation. A strategy that catches `Discard` and returns a value bypasses that classification. The existing latch check covers caught rejection only in the property predicate.

An attempted generation-scope latch failed while Archon resolved Hypothesis:

```text
error[artifact.canonical_image.invalid]: canonical publication is incomplete:
limit exceeded: callable pattern variant candidate is duplicated
context: while building `hypothesis`; phase: resolve
```

After removing that attempt, the same command failed earlier while resolving testkit:

```text
error[artifact.digest_mismatch]: artifact digest differs from the authorized digest
context: while building `testkit`; phase: resolve
```

The initial shared-worktree baseline comparison stopped earlier on a testkit
artifact digest mismatch. A fresh isolated two-member workspace later passed
the baseline and reproduced the caught-draw regression, separating that local
cache mismatch from the source behavior.

## 6. Minimal reproduction

```telos
transform: |value: Int| {
  try {
    Assume.that(false, reason: "strategy rejected")
    value
  } catch swallowed {
    value
  }
}
```

Expected: evaluator classifies the generated example as discarded.

Command:

```sh
./target/debug/archon test --toolchain . --manifest-path packages/hypothesis/Archon.toml --test runtime property.assumeOwnership
```

## 7. Relevant code path

```text
Assume.reject
  -> Discard (catchable Error)
  -> Strategy.draw
  -> Evaluator.classifyDrawError only if Discard escapes draw
  -> evaluatePredicate arms and checks the latch
```

## 8. Scoped implementation attempt

The removed attempt armed `Assume` before `Strategy.draw` and, after the draw/catch block, changed the draw result to `Discarded` when the latch was set. It added a `MapStrategy` regression whose transform catches `Discard` and returns normally. The compiled package failed before the regression could run.

## 9. Evidence

- `packages/hypothesis/src/core/assume.telos`: `Assume` stores rejection in mutable class-level state.
- `packages/hypothesis/src/property/evaluator.telos`: latch arming and inspection occur in `evaluatePredicate`, after strategy generation.
- With the attempted draw-scope change, Archon reported `artifact.canonical_image.invalid`.
- With the source restored, the same command reported `artifact.digest_mismatch` while resolving testkit.

## 10. Causal hypothesis

The process-wide latch can cover a swallowed rejection during generation if
the evaluator owns and inspects it around `Strategy.draw`. Reassigning
`DrawOutcome<T>::Discarded` at the generic join point caused the artifact
validator to reject a repeated variant declaration identity.

## 11. Alternatives considered

1. Add a VM-owned non-catchable discard effect while preserving the typed strategy API.
2. Give each evaluation an explicit discard scope shared by strategy generation and predicate evaluation; define how `Assume.that` reaches that scope without process-wide mutable state.
3. Keep the latch as a documented single-threaded transitional mechanism, after fixing the artifact publication failure, and explicitly defer reentrant/concurrent evaluation.

## 12. Attempts

- Added a test-only `Strategy<Int>` implementation. Archon reported the duplicate callable-pattern candidate error.
- Replaced that fixture with the existing `MapStrategy` implementation. The same artifact error remained.
- Reverted the evaluator and test changes. The baseline command stopped earlier on the testkit artifact digest mismatch.

## 13. Why local authority was insufficient

The first artifact error did not identify its owner, and a process-wide latch
would lose outer rejection state during nested searches. The isolated
comparison identified the duplicate generic variant path; nested cases showed
the latch also needed save/restore semantics.

## 14. Resolution (2026-11-20)

`Assume.enterEvaluation` and `Assume.leaveEvaluation` save, clear, and restore
the enclosing latch. `Evaluator.evaluate` wraps draw and predicate work in
that scope and uses a direct `ExampleStatus<T>::Discarded` return, avoiding the
duplicate generic `DrawOutcome<T>` variant candidate. The existing `ensure`
path restores state on normal return, raised errors, and non-local returns.

The two nested-search regressions failed before the scope change and passed
afterward. The assumption suite passed 9 cases; the full Hypothesis runtime
target passed 87 cases in the live workspace after removing the invalid
package-local Weave lock and using a fresh target directory. The typed strategy
API and VM/compiler contracts were unchanged.

The artifact failure came from duplicate stable variant identities in generic
pattern proof data: the checker retains candidates per reachable
specialization, while the artifact validator rejects repeated variant
declarations. Returning `ExampleStatus<T>::Discarded` directly avoids that
publication path. The validator itself was not changed.

The compiler artifact validator remains a latent issue for other code that
publishes repeated stable variant identities across specializations. Concurrent
or interleaved evaluation also remains outside the latch contract. No further
architectural decision is required to close `TEST004.C2.P1.T2` under the current
single-threaded execution model.
