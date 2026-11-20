# Hypothesis semantic model

Status: **candidate library specification for `packages/hypothesis`**, revised 2026-11-20.

## 1. Evaluation pipeline

```text
PropertyDescriptor
    |
    v
argument StrategyPlan
    |
    v
ChoiceProvider + DrawData<P>
    |
    v
typed arguments + Example
    |
    v
property invocation
    |
    +-- Passed
    +-- Discarded
    `-- Falsified / Errored
            |
            v
         shrink
            |
            v
      verification replay
```

## 2. Strategy/value separation

`Strategy<T>` describes how to generate `T`.

`T` does not need to know:

- how it was generated;
- what primitive choices produced it;
- how it should shrink;
- how it should serialize for replay.

## 3. Example as generation evidence

An `Example` is a replayable record of primitive decisions, later augmented by
structural spans.

A shrink modifies generation evidence and reconstructs values through the
strategy.

## 4. Source property invocation

The compiler-generated property adapter invokes the canonical property callable
with the generated argument pack.

The adapter is part of the private test-entry lane described by the common
testing specification.

No runtime reflection scan or untyped `Message` is required for ordinary
property execution.

## 5. Search phases

Default order:

```text
1. explicit examples
2. persisted counterexamples
3. strategy edge examples
4. fresh generated examples
5. shrink after the first stable falsification
6. verification replay
```

Explicit examples are fixed and are not shrunk.

Persisted/generated/edge examples may enter shrinking when their provenance is
compatible with the strategy plan.

## 6. Library outcomes

```text
Passed
Falsified
Flaky
GaveUp
Errored
```

`GaveUp` means search health/budget prevented enough valid examples; it is not a
pass.

`Errored` denotes provider/strategy/framework failure before a property verdict
is known.

## 7. Failure identity

Hypothesis uses the common `FailureOrigin`.

Same-origin defaults include:

```text
assertion:
    TestId + assertion SourceIdentity

raised error:
    TestId + error TypeDescriptor + stable site when available

explicit:
    TestId + explicit failure key
```

A user can opt into an explicitly defined failure key where a coarser relation
is semantically justified.
