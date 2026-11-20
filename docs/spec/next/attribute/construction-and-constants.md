# Attribute construction and constant configuration

Status: **candidate normative amendment for Telos NEXT**, revised 2026-11-20.

Semantic ownership: outer attribute call syntax, ordinary construction,
admissible static configuration, constant helpers, and duration ergonomics.

## 1. Attribute applications use ordinary call arguments

The candidate syntax is:

```telos
@name
@name(arguments...)
```

where `arguments...` uses the ordinary Telos call-argument Pack grammar.

Thus labels and normal line breaking are permitted:

```telos
@retry(every: s(3), maximum: 5)

@cache(
  capacity: 128,
  expiresAfter: Duration.minutes(5),
)
```

The parser should reuse the ordinary call-argument parser rather than maintain
a positional-only attribute mini-grammar.

The nullary spelling:

```telos
@signal
```

denotes the ordinary nullary construction `signal()`.

**ATTR-CALL-GRAMMAR.** Attribute construction does not have a weaker argument
language than ordinary calls.

## 2. Ordinary value construction

A source application is elaborated as an ordinary typed construction whose
result type must conform to `Attribute`.

For example:

```telos
data retry(
  every: Duration,
  maximum: Int,
)

impl Attribute for retry {}
```

makes this the canonical ergonomic form:

```telos
@retry(every: s(3), maximum: 5)
```

No attribute-specific schema or constructor registry exists.

## 3. Static values are not attribute-specific

When privileged configuration must be static, the admitted values are exactly
the ordinary static-value domain defined by `static-evaluation.md`.

Examples include:

- `Unit`, `Bool`, `Int`, `Float`, `String`, and `Symbol`;
- type values and other admitted static descriptor values;
- Packs, Tuples, Records;
- immutable `data` and Sum values whose construction is static;
- closed immutable sequence values admitted by static evaluation;
- exported `const` bindings;
- results of exact static calls.

There is no `StaticAttribute` marker and no special list of annotation
constant forms. Static eligibility is decided per value.

## 4. Constructor and call requirements

A call or construction used by privileged configuration is usable when:

1. ordinary type checking succeeds;
2. the target resolves exactly;
3. the operation is static-eligible;
4. every required argument is static;
5. a cross-package callable is declared `const`;
6. the result belongs to the static-value domain;
7. evaluation stays within ordinary deterministic static budgets.

Identity-bearing class instances, mutable collections, escaping closures, and
runtime object identity are not static configuration values.

## 5. Constants compose normally

These are valid when their definitions satisfy ordinary static rules:

```telos
export const standardRetryDelay = s(3)
export const standardRetryCount = 5

@retry(
  every: standardRetryDelay,
  maximum: standardRetryCount,
)
```

Likewise, a normal `const fn` may compute configuration:

```telos
export const fn retryDelay(_ tier: deploymentTier) -> Duration {
  match tier {
    deploymentTier.Local => Duration.milliseconds(50)
    deploymentTier.Staging => s(1)
    deploymentTier.Production => s(3)
  }
}
```

No attribute-specific evaluation rule is involved.

## 6. Duration factories must support static configuration

The current time library uses ordinary `Duration` data factories. To make
cross-package attribute configuration such as `Duration.seconds(3)` valid,
the deterministic factories used for configuration must satisfy the normal
`const` contract.

The intended surface is:

```telos
impl Duration {
  const Self.nanoseconds(_ value: Int) -> Duration
  const Self.microseconds(_ value: Int) -> Duration
  const Self.milliseconds(_ value: Int) -> Duration
  const Self.seconds(_ value: Int) -> Duration
  const Self.minutes(_ value: Int) -> Duration
  const Self.hours(_ value: Int) -> Duration
}
```

Their bodies are deterministic arithmetic plus immutable data construction and
therefore naturally fit static evaluation.

This is a standard-library requirement, not special attribute syntax.

## 7. `s(3)` shorthand

Telos may expose an ordinary compact helper:

```telos
export const fn s(_ value: Int) -> Duration {
  Duration.seconds(value)
}
```

With that helper in scope:

```telos
@retry(every: s(3), maximum: 5)
```

means exactly the same ordinary value computation as `s(3)` elsewhere.

The attribute system assigns no special meaning to the name `s`.

Other convenience functions may be supplied by the time library, but they are
ordinary `const fn` APIs.

## 8. No unit-literal requirement

A future spelling such as:

```telos
3s
250ms
```

would require a separate language design for unit-suffixed literals. It is not
part of the attribute system and is not required for this specification.

If introduced later, it should lower to the same ordinary `Duration` value
semantics available outside attributes.

## 9. Structured configuration

Rich attribute configuration should use normal immutable data and Sum types:

```telos
data retryMode {
  Immediate
  Fixed(_ interval: Duration)
  Exponential(_ initial: Duration, _ factor: Int)
}

data retry(
  maximum: Int,
  mode: retryMode,
)

@retry(
  maximum: 5,
  mode: retryMode.Exponential(s(1), 2),
)
```

This replaces the need for an attribute configuration DSL.

## 10. Invalid privileged configuration

The following are not publication-time configuration:

```telos
@retry(every: System.clock.now, maximum: 5)
@retry(every: Environment.retryDelay, maximum: 5)
@retry(every: Random.nextDuration(), maximum: 5)
```

If runtime state should control policy, freeze a stable key or immutable policy
descriptor and perform the live lookup in the installed runtime behavior.

## 11. Invariants

| ID | Rule |
|---|---|
| ATTR-ARGS-NORMAL | labels, Packs, and line breaking follow ordinary call syntax |
| ATTR-CONSTRUCT-NORMAL | attribute construction uses ordinary type checking and constructors |
| ATTR-STATIC-PER-VALUE | static eligibility is a property of the concrete value/expression, not the attribute nominal type |
| ATTR-CONST-REUSE | existing `const` bindings/functions compose attribute configuration without special treatment |
| ATTR-DURATION-CONST | duration factories used across static package boundaries obey the normal `const` contract |
| ATTR-UNIT-SUGAR-SEPARATE | numeric unit suffixes are an independent language feature |
