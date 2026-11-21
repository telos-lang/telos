# Integration with common testing, Archon, reflection, and proxies

Status: **candidate integration specification for packages/hypothesis**, revised 2026-11-21.

## 1. Common test kind

A property becomes one common static runtime test descriptor whose engine/kind
identifies Hypothesis. It belongs to the same package/target/module topology as
ordinary @test declarations.

Archon can therefore select properties before VM execution by target, kind,
tag, stable TestId, or text projection.

## 2. Private property execution adapter

The compiler-generated private TestEntry for a property performs typed argument
generation and invocation.

The public descriptor contains parameter/type metadata but not executable
callable authority. Runtime reflection is not the static property-discovery
mechanism.

## 3. Instance seed

Hypothesis receives a deterministic seed rooted in the common TestContext.

The common runner derives the test-instance seed from run seed + stable TestId
+ ordinal. Hypothesis then derives its generation/shrink/replay substreams.

This prevents unrelated scheduler ordering from changing a property's fresh
generation stream.

## 4. Progress events

Hypothesis may emit structured progress for phase start, explicit examples,
persisted replay, fresh-example/discard counts, falsification, shrink
candidates/acceptance, verification replay, and coverage summaries.

Reporters decide how much progress to display.

## 5. Settings precedence

~~~text
Hypothesis defaults
    <
Archon/project profile
    <
@propertyOptions(...) contribution
    <
CLI property overrides
~~~

Common timeout, isolation, tags, and skip policy are resolved by the parent
testing layer before the property adapter starts.

## 6. Reflection

Reflection may describe property registration, parameter types/labels, retained
strategy metadata, property options, and Arbitrary derivation provenance where
available.

It is not property discovery/execution authority.

## 7. Isolation

A property can run in stronger common isolation.

For crash/timeout properties, candidate shrinking may re-run each tape in a
fresh VM/subprocess if execution policy and cost budgets permit. Those
engine-internal attempts remain associated with the same common TestInstance
unless the runner explicitly schedules a separate repeat ordinal.

## 8. Typed fault policies

Hypothesis may generate an I |= Intercept<S> and wrap dependencies using the
accepted proxy model. The fault policy is replayable/shrinkable typed strategy
data; it does not weaken call contracts.

## 9. Nominal limitation

A generated proxy remains structural surface S. If the system under test
requires a specific nominal target class, Hypothesis must use a real/fake
nominal instance or explicit adapter; it cannot forge nominal identity.
