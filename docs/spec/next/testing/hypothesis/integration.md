# Integration with common testing, Archon, reflection, and proxies

Status: **candidate integration specification for `packages/hypothesis`**, revised 2026-11-20.

## 1. Common test kind

A property becomes one common runtime test descriptor whose engine/kind
identifies Hypothesis.

Archon can therefore select properties before VM execution.

## 2. Private property execution adapter

The compiler-generated private `TestEntry` for a property performs typed
argument generation and invocation.

The public descriptor contains parameter/type metadata but not the executable
callable capability.

## 3. Progress events

Hypothesis may emit structured progress:

```text
phase started
explicit example evaluated
persisted replay evaluated
fresh example counts
discard counts
falsification discovered
shrink candidate evaluated
shrink accepted
verification replay
coverage summary
```

Reporters decide how much progress to display.

## 4. Settings precedence

```text
Hypothesis defaults
    <
Archon/project profile
    <
@propertyOptions(...) contribution
    <
CLI property overrides
```

Common `@timeout`, `@isolate`, and tags are resolved by the parent testing
layer.

## 5. Reflection

Reflection may describe:

```text
property registration
parameter types/labels
retained strategy metadata
property options
Arbitrary derivation provenance where available
```

It is not property discovery/execution authority.

## 6. Isolation

A property can run in stronger common isolation.

For crash/timeout properties, candidate shrinking may re-run each tape in a
fresh VM/subprocess if the execution policy and cost budget permit it.

## 7. Typed fault policies

Hypothesis may generate an `I |= Intercept<S>` and wrap a dependency using the
accepted proxy model.

Example property families:

```text
retry succeeds after N transient failures
transaction cleanup occurs under generated service failure
cache preserves ordering
authorization rejects generated forbidden operations
client tolerates generated typed service errors
```

The fault policy is itself replayable/shrinkable data/strategy structure.

## 8. Nominal limitation

A generated proxy remains structural surface `S`.

If the system under test requires a specific nominal target class, Hypothesis
must use a real/fake nominal instance or an explicit adapter; it cannot use a
proxy to forge nominal identity.
