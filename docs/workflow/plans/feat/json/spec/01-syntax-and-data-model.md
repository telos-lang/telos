# JSON syntax profile and dynamic data model

**Status:** Draft normative proposal

## Standard profile

The `json` package accepts a deliberately strict JSON profile compatible with the RFC 8259 grammar while resolving known interoperability hazards in the strict direction.

The standard profile requires:

- UTF-8 input for byte-oriented APIs;
- a leading UTF-8 BOM is rejected rather than ignored;
- exactly one complete top-level JSON value;
- leading and trailing JSON whitespace only;
- no comments;
- no trailing commas;
- no NaN or infinities;
- valid JSON string escapes;
- no unpaired surrogate code points after escape processing;
- exact case-sensitive object member names;
- duplicate object member names rejected;
- no automatic Unicode normalization;
- no primitive type coercion;
- resource limits enforced independently of grammar validity.

JSON5, JSONC, or configuration-oriented relaxed grammars are separate format packages or modules and must not alter the meaning of `json.decode`.

## Duplicate member identity

Duplicate member detection compares decoded member-name strings, not raw source spellings. Therefore:

```json
{"ab": 1, "a\u0062": 2}
```

is a duplicate-member error.

Duplicate rejection applies equally to:

- materialized dynamic objects;
- declared typed fields;
- ignored unknown fields;
- captured extension fields.

A typed decoder may use specialized tracking, but it may not weaken this semantic rule.

## Canonical JSON-null value

The package owns one JSON-null singleton:

```telos
data Null {
  Null
}
```

The inhabitant `json.Null::Null` is the typed JSON-domain representation of the JSON atom `null`.

Dynamic JSON does not introduce a second independent null value.

## Dynamic value algebra

The dynamic JSON model is a closed sum conceptually equivalent to:

```telos
data Value {
  Null(_ value: json.Null)
  Boolean(_ value: Bool)
  Number(_ value: Number)
  String(_ value: String)
  Array(_ value: json.Array)
  Object(_ value: json.Object)
}
```

Parsing JSON `null` therefore produces:

```telos
json.Value::Null(json.Null::Null)
```

just as parsing a JSON boolean produces a `Value::Boolean(Bool)`.

`json.Array` is a dedicated immutable runtime-sized sequence of `json.Value`. It is not Universe `List<T>` (which is mutable) and it is not the statically dimensioned `Vector<T,N>`. Its physical backing is private and may use mutable builder storage during construction so long as no mutability or allocation identity is observable after publication.

`json.Value` is not `Dynamic`. Every reachable value is guaranteed to belong to the JSON algebra.

## Array semantics

`json.Array` is a dedicated immutable value collection.

Required semantics:

- runtime-determined length;
- zero-based ordered access;
- semantic equality by length and corresponding `json.Value` equality;
- no public mutation;
- iteration in element order;
- private representation, including freedom to use a compact contiguous or persistent backing.

A parser may construct an array through a private mutable builder and freeze/publish only the completed `json.Array`.

## Object semantics

`json.Object` is a dedicated immutable String-keyed collection, not a Telos structural Record.

Required semantics:

- keys are decoded JSON strings;
- duplicate keys cannot exist;
- lookup is by exact String equality;
- semantic equality ignores member order;
- iteration may preserve encounter/insertion order for stable human-facing re-emission;
- internal representation is private and may use compact vectors, indexes, or maps.

Object ordering is presentation information, not semantic object identity.

## Number semantics

`json.Number` represents the exact finite decimal value described by a valid JSON number token without reducing it through binary64.

Its semantic state preserves:

- exact decimal magnitude;
- sign;
- the sign of lexical zero, so `-0` can be re-emitted and converted to negative-zero Float.

It need not preserve insignificant lexical scale or exponent spelling. Thus `1`, `1.0`, and `1e0` may normalize to the same exact nonzero numeric value, while `-0` retains its zero sign.

A conforming representation may use a normalized decimal coefficient/exponent pair plus a zero-sign bit, a validated lexeme plus cached conversions, or another exact finite-decimal form.

The following must not lose precision merely by parsing into `json.Value`:

```json
1234567890123456789012345678901234567890
1.2345678901234567890123456789
1e100000
```

Operational limits may reject excessively long numeric tokens before arbitrary-precision conversion.

Useful semantic operations include:

- exact-integrality test;
- exact conversion to `Int` when integral;
- checked conversion to `Float`;
- valid non-lossy JSON number rendering.

Numeric equality may follow exact mathematical value, with positive and negative zero equal and hash-compatible, while the retained zero sign remains available for representation/conversion. Exact original lexical preservation beyond that is the role of `json.Raw`.

## Raw values

`json.Raw` logically owns an immutable UTF-8 octet sequence that has already been validated as exactly one complete JSON value under the standard profile.

Its invariant is stronger than String or Bytes. Public construction therefore validates input.

Raw preserves the captured source representation for verbatim re-emission, including whitespace, number spellings, String escape spellings, and member order. Its implementation may use a privately owned copied `Bytes` buffer, but mutable Universe `Bytes` must never be exposed in a way that can invalidate the Raw value after validation.

For `raw(String)`, the source String is UTF-8 encoded without semantic rewriting before validation/capture.

## Unicode

JSON strings decode to ordinary Telos String values. The parser rejects malformed UTF-8 and unpaired surrogate escape sequences. It does not apply NFC/NFD or other normalization.

Consequently two Unicode sequences that render similarly but are different String values remain distinct member names unless Telos String itself specifies otherwise.

## Complete-validation guarantee

Successful `json.parse`, `json.raw`, and ordinary `json.decode<T>` imply that the complete consumed top-level value is syntactically valid. Typed decoding may skip unknown subtrees without materialization, but skipping still performs full syntactic validation and limit accounting.
