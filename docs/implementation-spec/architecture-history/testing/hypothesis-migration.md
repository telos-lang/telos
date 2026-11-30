# Hypothesis implementation and migration plan

> Historical candidate-spec planning or audit evidence; not current implementation architecture.

Status: **candidate implementation plan accompanying the Hypothesis specification**, revised 2026-11-20.

## 1. Preserve the active kernel

Keep:

```text
ChoiceProvider
ChoiceProviderFactory<P>
DrawData<P>
ChoiceBuffer
Example defensive copying
choice-domain replay checks
Strategy<T>
PropertySpec<T,S>
same-origin shrinking
verification replay
existing statistics during compatibility migration
```

Do not replace them with a dynamic generator protocol.

## 2. H0 — strategy coverage

Add ordinary library code for:

```text
IndexStrategy
BytesStrategy
text/string
option/sum
tuples/products
lists/collections
map/flatMap/oneOf
bounded recursion
```

## 3. H1 — assumptions and accounting

Implement:

```text
assume
active Discarded
attemptedExamples
validExamples
discardedExamples
maxDiscards
maxShrinkEvaluations
maxAcceptedShrinks
health checks
```

Retain compatibility accessors for `generatedExamples`/`discards` while
migrating users.

## 4. H2 — spans and shrink pipeline

Activate current `Span(start,end,depth)` generation.

Add structural role metadata using either an extended data type or parallel
compact table.

Refactor the integer-only shrinker into a pass pipeline.

## 5. H3 — common testing integration

Once the parent testing layer has structured events and private entry tables:

- make properties a common test kind;
- migrate runtime fixtures to `testkit`/Archon;
- preserve blocked/probe fixture semantics where still needed;
- remove `scripts/run_runtime_tests.py` only after parity.

## 6. H4 — `@property` registration

Implement a narrow compiler-known prototype if generalized attribute
registration is not yet runnable.

Required:

```text
non-null parameter pack
Unit result
TestId / SourceIdentity
@propertyOptions aggregation
@example type checking
parameter strategy override validation
```

Then migrate to generalized `RegistrationDerive`.

## 7. H5 — `Arbitrary`

Implement:

```text
trait Arbitrary
standard conformances
product derivation
sum derivation
component metadata
bounded recursive derivation
```

## 8. H6 — replay persistence

Implement strategy fingerprints, versioned tokens, persisted-first search, and
Archon storage routing.

## 9. H7 — coverage/search guidance

Implement classification, collection, required coverage, and optional
target-guided search.

## 10. H8 — stateful/behavioral testing

Build:

```text
typed test-double utilities
generated fault policies
state-machine/action programs
program shrinking
```

## 11. Required verification matrix

Every stage needs focused fixtures for:

```text
deterministic generation
choice-domain rejection
full replay consumption
provider/strategy errors
discard accounting
attempt/valid counter semantics
failure-origin preservation
strict shrink complexity
verification replay
strategy fingerprint stability
persistence incompatibility
static property registration
pre-run filtering
parallel stream independence
```

The package should increasingly dogfood the stable subset.
