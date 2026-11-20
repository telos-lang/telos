---
id: TEST004.C2
program: TEST004
checkpoint: TEST004.C2
kind: checkpoint-record
status: IN_PROGRESS
completion: PARTIAL
verification: VERIFIED_FOCUSED
---

# TEST004.C2 — Structural generation and replay

## Implemented and exercised

The active Hypothesis suite covers immutable preorder regions, nested span
containment, LIFO token authority, and rejection of mismatched recorded
topology. The deterministic shrink pipeline removes optional payloads
and list elements before trying primitive edits. It measures complexity
from the replayed example and verifies the same failure on the final tape.
Runtime coverage includes full optional and flat-list searches and nested
product span remapping. The default `Property.check` evaluates standard
edges before using the fresh provider factory.

Recorded `Example` values enforce topology during replay. Edits that remove
a span are pending tapes until a strategy draw reconstructs their topology.
Primitive edits retain the recorded topology, and the primitive pass
leaves controlling choices to structural passes.

## Plan ledger

| Plan | Scope | Status | Completion | Verification | Outcome |
|---|---|---|---|---|---|
| [TEST004.C2.P1](TEST004.C2.P1-structural-replay-closure.md) | Deterministic stream identity, framework-owned discard, and nested-strategy compiler/runtime closure | IN_PROGRESS | PARTIAL | UNVERIFIED | Active |

## Nested-strategy blockers

Resolved at `deeda5143`. The former reproductions (`nested-strategy-evidence`
and `nested-list-materialization`) are now active fixtures in
`tests/runtime/src/strategies/nested-strategy-test.telos`, and the full
runtime target passed 75 cases, 0 failed on 2026-11-20 (63 before the discard-ownership fixtures)
(`archon test --manifest-path packages/hypothesis/Archon.toml`). The
`tests/runtime/src/blocked/` quarantine is empty.

## Shrink repertoire and health (2026-11-20)

- `StructuralShrinkPass` now also shrinks `Sum`/`Variant` controllers toward
  earlier branches (offset edits, payload span deleted or kept; replay,
  same-origin and complexity checks decide acceptance). Branch payloads are not
  redrawn, so a kept-payload edit only survives when branch shapes match.
- Fixed: `Example.matchesTopology` compared regions by identity, so any replay
  of a recorded `OneOf` example failed topology validation; it compares by value.
- `HealthFailure::GenerationErrors` is produced by search (non-discard
  generation errors share the discard budget). `SizeGrowth`, `NoBaseBranch`
  and `PersistedIncompatible` remain declarative: no failure signal exists
  (`tryConsumeSizeBudget` falls back to the base case).
  Framework faults are typed, not string-matched: `ExampleStatus::Faulted`
  (provider consumption mismatch, unconsumed tape, evaluation never completed)
  stops the search immediately as `Errored`, while `ExampleStatus::Errored`
  (the strategy raised) is budgeted. The earlier `isFrameworkError` message
  comparison is gone.

## Remaining acceptance

- Nested conditional strategies: certified (see above).
- Keyed fresh streams: implemented (`GenerationSeed`, `keyed_stream` fixtures).
- Discard control: framework-owned via an evaluator latch. `Assume.that` sets
  `Assume._rejected` before throwing; the evaluator arms the latch around each
  property call and classifies the example as Discarded if it is set, even when
  user code caught the `Discard`. Limits: process-global (single-threaded
  evaluation assumed); armed around the property call only, not strategy draws.
  Revisit when the language gains non-catchable control signals.
- Collection, text and bytes shrinking: `StructuralShrinkPass` also proposes
  deleting several adjacent elements of a `Collection` region at once (every
  excess element down to the minimum, then the last and first half), which lists,
  sets, maps and now text share. `TextStrategy` records a `Collection` region with
  one `Element` region per character, so characters are deletable. New
  `BytesShrinkPass` shrinks a `Bytes` choice toward its target bytes, to shorter
  strings (prefix, half, single-byte drops) and per byte toward its target byte
  (target, halfway, one step). `ExampleComplexity` now ranks bytes by length
  (structural cost) then by total distance to the target bytes, instead of length
  only. Tests: `engine/collection-shrinking-test.telos` (7 cases; hypothesis 82
  passed). Still open: reordering/sorting elements, redrawing payloads on branch
  switches, and a pass that shrinks several byte or integer choices together.
- Resume the common runtime and compiler registration at their respective
  specification gates.

## Active plan and next action

`TEST004.C2.P1` is active. The nested-strategy failures are closed and
generation streams derive from semantic run/test/phase context; assumption
rejection is the remaining item. Update the plan ledger and
verification evidence only after focused acceptance runs complete.
