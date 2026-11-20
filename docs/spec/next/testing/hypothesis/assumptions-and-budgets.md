# Assumptions, health checks, counters, and search budgets

Status: **candidate library specification for `packages/hypothesis`**, revised 2026-11-20.

## 1. `assume`

```telos
assume(condition)
```

terminates the current generated attempt with `Discarded` when `condition` is
false.

It uses a Hypothesis-internal control path rather than a generic user `Error`.

## 2. Precise search accounting

The current kernel exposes `generatedExamples` and increments it for every
generation attempt, including a future discarded attempt.

A **valid example** is a generated attempt that reaches the property body and produces a pass or falsification rather than a discard or framework error. A falsifying example counts as valid before search terminates.

The mature API should make the distinction explicit:

```telos
data Statistics(
  attemptedExamples: Int,
  validExamples: Int,
  discardedExamples: Int,
  shrinkEvaluations: Int,
  acceptedShrinks: Int,
  verificationReplays: Int,
)
```

Compatibility accessors may preserve:

```text
generatedExamples == attemptedExamples
discards == discardedExamples
```

during migration.

## 3. `maxExamples` semantics

Target semantics:

```text
maxExamples
    maximum number of valid fresh/edge generated examples required

maxDiscards
    maximum discarded generated attempts tolerated

maxAttempts
    optional/derived absolute generation-attempt ceiling
```

A practical default can derive:

```text
maxAttempts = maxExamples + maxDiscards
```

unless a profile supplies an explicit stricter cap.

This is clearer than using one counter simultaneously as both search strength
and rejection budget.

## 4. Explicit/persisted phase accounting

Explicit regression examples do not consume `maxExamples`.

Persisted counterexample replays do not consume the fresh generation budget.

Strategy edge examples may either count toward `validExamples` or have a
separate phase cap; the chosen profile behavior must be reported. The default
proposal counts successful edge examples toward the valid-example goal because
they exercise the same property domain.

## 5. Shrink budgets

Separate:

```text
maxShrinkEvaluations
maxAcceptedShrinks
```

The existing `maxShrinkSteps` corresponds to accepted improvements, not a hard
execution bound.

Every candidate property replay consumes one shrink evaluation.

## 6. Health checks

Representative checks:

```text
too many discards
generation repeatedly errors
recursive/collection size grows pathologically
strategy cannot reach a base branch
persisted examples are repeatedly incompatible
test deadline is exhausted
```

Health failures produce structured `GaveUp`/error information rather than
passing silently.

## 7. Sparse filters

A highly sparse strategy filter should generate a health diagnostic and suggest
a constructive strategy.

Property-level semantic preconditions remain best expressed through `assume`.
