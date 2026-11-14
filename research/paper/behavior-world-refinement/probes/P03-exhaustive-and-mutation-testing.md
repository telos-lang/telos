# P03 — Exhaustive selector comparison and seeded mutation history

**Status:** procedures and tests authored; not run.

## Claim under probe

For small finite route families, the algorithmic selector agrees with an independently stated least-arm oracle. A seeded sequence of candidate metadata edits accepts covariant specializations and rejects result-widening mutations without changing the current state on rejection.

## Why it matters

The route-addition argument has a finite proof surface: a new arm may be irrelevant, may become the new least arm, or may make an overlap ambiguous. The finite enumerator tests all route subsets within declared bounds; the history generator then checks repeated accepted and rejected transitions rather than one isolated example.

## Hypotheses

- **H1:** exhaustive selector results match between the denotational oracle and pairwise-minima algorithm for every enumerated key.
- **H2:** within the fixed fixture, covariant route edits preserve the retained call certificate.
- **H3:** widening edits are rejected—either by world-level result monotonicity or retained-call validation as applicable—and leave the immutable state unchanged.
- **H4:** fixed seeds reproduce the same serialized history.

## Prerequisites and commands

Run the bounded smoke enumeration before the larger bound. These commands are intentionally listed separately; neither is run-all automation.

```sh
python3 -m model.enumerate --max-arms 3
python3 -m unittest model.test_selector
python3 -m unittest model.test_history
python3 -m model.history --seed 314159 --steps 40
```

If smoke output is interpretable, the larger finite bound is:

```sh
python3 -m model.enumerate --max-arms 9
```

The small bound checks 130 unary route subsets and 910 exact argument keys. The larger bound checks all 512 subsets of nine parameter/result arm shapes and 3,584 selector cases. Both bounds use the declared `demo_graph`; they do not enumerate all subtype DAGs, selectors, arities, guards, or worlds.

## Positive and negative controls

Positive controls: a broad arm alone; a more-specific arm ordered before or after the broad arm; and an explicit meet arm below two incomparable arms. Negative controls: duplicate equivalent domains, two incomparable minima without a meet, unknown applicability, and a seeded more-specific route returning `Socket`. In the strengthened model, a comparable `Socket` specialization beneath a `Text` arm is already world-invalid; the history still treats rejection as the required outcome and does not misattribute that rejection solely to the retained call certificate. The history command forces one safe edit and one widening edit when the run has at least two steps, then uses its seed for the remaining candidate choices.

## Independent oracle

The reference selector quantifies over all admitted arms and selects one only if it is componentwise below every admitted arm. The implementation selector computes the undominated minima by pairwise strict dominance and selects only when the set has size one. The test includes incomparable minima so declaration order cannot silently choose a route. In a finite partial order a unique minimal element is necessarily least; no impossible unique-minimal/non-least counterexample is asserted.

## Pass, fail, and unavailable

- **Pass:** zero reference/algorithm disagreements at the declared bound; generated valid histories accept every expected covariant edit, reject every widening edit, and preserve old state on rejection.
- **Fail:** any disagreement, any accepted widening mutation, any rejected valid covariant history edit, or nonreproducible structured history for identical seed and bounds.
- **Unavailable:** commands not run, an environment failure, or an enumerator error before all declared cases are visited. Do not treat partial counts as complete evidence.

## Evidence schema

The enumerator emits `artifact`, `status`, `type_graph`, `runtime_types`, `possible_unary_arms`, `max_arms`, `worlds_checked`, `invalid_worlds`, `selector_cases_compared`, and `oracle_algorithm_disagreements`. The history emits `artifact`, `status`, seed, steps, accepted/rejected counts, final epoch, and per-step operation/verdict/reasons. Preserve complete output and add revision, interpreter version, exact command, and timestamp. See [`model/README.md`](../../probes/model/README.md).

## Limitations

The enumerator explores one fixed finite type graph, unary arm domains, and one receiver/selector entry. The history generator edits declared metadata and has no executable bodies. Neither provides a frequency estimate for real updates, proof of general route monotonicity, a benchmark, or evidence about the production compiler/runtime.

## Code map

- Bounded enumerator: [`model/enumerate.py`](../../probes/model/enumerate.py).
- Seeded mutation/history generator: [`model/history.py`](../../probes/model/history.py).
- Differential route controls: [`model/test_selector.py`](../../probes/model/test_selector.py).
- History acceptance/rejection controls: [`model/test_history.py`](../../probes/model/test_history.py).
