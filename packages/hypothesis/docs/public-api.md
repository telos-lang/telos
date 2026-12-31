# Current API

## Choices and strategies

`choices.choice` and `choices.request` define the primitive choice and request
sums. `ChoiceProviderFactory<P>` produces a concrete `P` for each fresh
example. The package provides scripted, replay, and seeded random providers.
The random provider uses Universe's xoshiro256++ generator and bounded integer
sampler. This changes streams from the earlier 31-bit generator. Replay still
consumes recorded decisions.

`DrawData<P>` records choices and structural regions. The strategy uses
`enterRegion` for an ordinary region and `enterControlledRegion` when the next
choice controls its shape. Close regions in reverse opening order. A draw with
unclosed or invalid regions fails when frozen.

`Example(choices:)` constructs a tape from supplied choices. `DrawData.example`
freezes choices and topology. Both `choices` and `regions` accessors return
copies. See [Strategies](strategies.md) for the typed strategy interface.

## Property execution

`PropertySpec<T, S>` pairs a concrete strategy, a typed predicate, and a
property identity symbol. `Property.check` uses standard edge generation
before starting the caller's fresh provider factory. Each edge attempt counts
against the same search budgets as a fresh attempt.

`SearchEngine.run` runs fresh examples only. `SearchEngine.runPhases` accepts
explicit and edge `Example` tapes independently of the fresh provider type.
Explicit examples preserve their original tape and ordinal and do not consume
the generation or shrink budgets.

`Settings` controls valid examples, discards, attempts, shrink evaluations,
and accepted shrinks. `Statistics` records those counts separately from
verification replays.

`PropertyResult<T>` has `Passed`, `Falsified`, `Flaky`, `GaveUp`, and
`Errored` cases. A provider or strategy error surfaces as `Errored`. A raised
predicate error is a falsification with a typed failure origin. A rejected
assumption or filter counts as a discard. `OutcomeAdapter` maps property
results to `universe.testing.TestOutcome`.
