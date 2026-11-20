# Attribute construction, constants, and numeric suffix values

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

Semantic ownership: outer attribute call syntax, ordinary construction,
admissible static configuration, constant composition, and use of
binding-backed numeric suffix expressions in attributes.

## 1. Ordinary call arguments

`@name(arguments...)` uses the ordinary Telos call-argument Pack grammar,
including labels and ordinary line breaking:

```telos
@retry(every: 13s, maximum: 5)

@cache(
  capacity: 128,
  expiresAfter: 5m,
)
```

The candidate parser converges attribute arguments with the ordinary call
argument parser rather than retaining a positional-only mini-grammar.

Nullary `@signal` denotes ordinary nullary construction `signal()`.

## 2. Ordinary value construction

An application is an ordinary typed construction whose result type conforms to
`Attribute`:

```telos
data retry(
  every: Duration,
  maximum: Int,
)

impl Attribute for retry {}

@retry(every: 13s, maximum: 5)
```

No attribute-specific constructor registry, schema language, or expression
language exists.

## 3. Binding-backed numeric suffixes

For non-`i/j/k` suffixes, Telos uses ordinary binding-backed call sugar:

```text
<numeric-literal><identifier>
    ≡
<identifier>(<numeric-literal>)
```

Therefore:

```telos
13s
5m
250ms
```

mean:

```telos
s(13)
m(5)
ms(250)
```

Attributes add no additional semantics.

Suffix identifiers use ordinary lexical/module resolution. Aliasing and
shadowing work exactly as they do for the equivalent ordinary call. There is no
global suffix registry.

This matters for short names such as `m`: if one import binds `m` to
minutes and another to meters, ordinary name-resolution rules require the
program to select or alias the intended binding. Attribute syntax does not
create a special unit namespace.

Contiguity remains significant: `13s` is a suffix expression; `13 s` is
not.

The native `i`/`j`/`k` algebraic suffix forms retain their separately
specified semantics and are not rewritten to binding-backed calls.

The suffix form performs no conversion or unit-specific coercion. The numeric
literal retains its ordinary type and ordinary call checking decides
applicability. For example, `1.5s` is equivalent to `s(1.5)`; if the
resolved `s` accepts only `Int`, that expression is an ordinary call type
error rather than a suffix-specific conversion.

## 4. Static and runtime use

Suffix syntax is not inherently static:

```telos
let timeout = 13s
```

is an ordinary runtime call equivalent to `s(13)`.

Inside publication-affecting configuration:

```telos
@retry(every: 13s, maximum: 5)
```

the same call must reduce statically because the enclosing attribute has a
privileged consumer. Cross-package `const` requirements apply to the resolved
suffix binding exactly as to its ordinary call form.

## 5. Static values

Privileged attribute configuration uses exactly the ordinary static-value
domain. It can contain literals, type values, Packs, Tuples, Records,
static immutable data/Sum values, admitted closed immutable sequences,
exported constants, exact static call results, and suffix values whose
desugared calls are statically valid.

There is no `StaticAttribute` marker. Static eligibility is per concrete
value/expression.

## 6. Duration suffix bindings

A time package can expose concise ordinary bindings:

```telos
export const fn s(_ value: Int) -> Duration {
  Duration.seconds(value)
}

export const fn m(_ value: Int) -> Duration {
  Duration.minutes(value)
}
```

Equivalent ordinary callable declarations are valid provided `s(13)` and
`m(5)` produce `Duration` and satisfy the normal static-call contract where
used statically.

Thus:

```telos
@retry(every: 13s, maximum: 5)
@cache(expiresAfter: 5m)
```

are compact ordinary constructions, not attribute literals.

Deterministic `Duration` factories reached across a static package boundary
must themselves satisfy the normal `const` contract.

## 7. Constants compose normally

```telos
export const normalRetryDelay = 13s
export const normalRetryCount = 5

@retry(
  every: normalRetryDelay,
  maximum: normalRetryCount,
)
```

has no attribute-specific evaluation rule. Normal `const fn` helpers may
likewise compute rich configuration.

## 8. Structured configuration

Use ordinary immutable data and Sum values for rich configuration:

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
  mode: retryMode.Exponential(1s, 2),
)
```

This avoids a separate attribute configuration DSL.

## 9. Invalid privileged configuration

Runtime-only values do not become static because they occur in an attribute:

```telos
@retry(every: System.clock.now, maximum: 5)
@retry(every: Environment.retryDelay, maximum: 5)
@retry(every: Random.nextDuration(), maximum: 5)
```

Freeze a stable key or immutable policy descriptor when live runtime state
should control the installed behavior.

## 10. Invariants

| ID | Rule |
|---|---|
| ATTR-ARGS-NORMAL | labels, Packs, and line breaking follow ordinary call syntax |
| ATTR-CONSTRUCT-NORMAL | attribute construction uses ordinary type checking and constructors |
| ATTR-SUFFIX-NORMAL | non-`i/j/k` numeric suffixes keep ordinary binding-backed call semantics |
| ATTR-SUFFIX-RESOLUTION | suffix identifiers use ordinary lexical resolution; no attribute/global suffix registry exists |
| ATTR-STATIC-PER-VALUE | static eligibility belongs to the concrete value/expression, not the attribute nominal type |
| ATTR-CONST-REUSE | ordinary `const` bindings/functions compose attribute configuration |
| ATTR-SUFFIX-STATIC-CALL | a privileged suffix is static exactly when its desugared ordinary call is static |
