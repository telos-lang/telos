# Generation, examples, replay domains, and deterministic streams

Status: **candidate library specification for `packages/hypothesis`**, revised 2026-11-20.

## 1. Typed draw path

Generation remains:

```text
Strategy<T>
    |
DrawData<P>
    |
ChoiceRequest
    |
P |= ChoiceProvider
    |
ChoiceBuffer
    |
Example
```

The strategy does not store an erased existential provider.

## 2. Replay-domain validation

A recorded choice is replay-compatible only when:

- choice kind matches;
- recorded value belongs to the new request domain;
- structural position is compatible;
- the finite trace is consumed exactly.

Invalid replay is not coerced.

## 3. Immutable examples

The current defensive-copy property of `Example` is retained.

External mutation of a source `List<Choice>` or byte buffer cannot alter a
recorded example.

## 4. Full consumption

A compatible finite replay must consume the complete trace.

Trailing choices and premature exhaustion are replay incompatibilities.

## 5. Structural metadata

The target `Example` extends the current choice tape with structural spans:

```text
choices: List<Choice>
spans: List<Span>
```

`List` is an ordinary runtime collection.

## 6. Deterministic per-example identity

Fresh generation uses a splittable/keyed seed derivation conceptually equivalent
to:

```text
hash(
  engineRngVersion,
  runSeed,
  TestId,
  generationPhase,
  exampleOrdinal,
  laneOrdinal,
)
```

This prevents unrelated test order, worker scheduling, or sharding from
perturbing the example stream.

## 7. Edge generation

Strategies may provide deterministic edge examples before fresh random
generation.

Representative edges:

```text
Int: 0, 1, -1, admissible bounds
Bool: false, true
Option: None, representative Some
List: empty, singleton
sum: each admissible variant
```

An edge example generated through the strategy has normal replay/shrink
semantics.

## 8. Size budget

The engine supplies a finite size/depth budget.

Collection and recursive strategies consume this shared budget rather than
silently creating independent unbounded recursion policies.
