# JSON syntax profile and dynamic data model

**Status:** Draft normative proposal

## Standard profile

The `json` package accepts strict JSON compatible with RFC 8259 while deliberately resolving interoperability hazards in the strict direction.

The standard profile requires:

- UTF-8 input for byte-oriented APIs;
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

## Dynamic value algebra

The dynamic JSON model is a closed sum:

```telos
data Value {
  Null
  Boolean(_ value: Bool)
  Number(_ value: Number)
  String(_ value: String)
  Array(_ values: List<Value>)
  Object(_ value: Object)
}
```

The concrete sequence type used by `Array` may change for performance without changing the semantic model.

`json.Value` is not `Dynamic`. Every reachable value is guaranteed to belong to the JSON algebra.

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

`json.Number` represents the exact finite mathematical value described by a valid JSON number token.

It must not be implemented semantically as `Float`.

A conforming representation may use a normalized decimal coefficient/exponent pair, a validated lexeme plus cached conversions, or another exact finite-decimal form. The following must not lose precision merely by parsing into `json.Value`:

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
- canonical non-lossy JSON number rendering.

Exact original lexical preservation is the role of `json.Raw` rather than `json.Number`.

## Raw values

`json.Raw` owns source bytes/text that have already been validated as exactly one complete JSON value.

Its invariant is stronger than String or Bytes. Public construction therefore validates input.

Raw preserves enough lexical representation for exact pass-through re-emission, including whitespace, number spellings, and member order within the captured source.

## Unicode

JSON strings decode to ordinary Telos String values. The parser rejects malformed UTF-8 and unpaired surrogate escape sequences. It does not apply NFC/NFD or other normalization.

Consequently the two Unicode sequences that render similarly but are different String values remain distinct member names unless Telos String itself specifies otherwise.

## Complete-validation guarantee

Successful `json.parse`, `json.raw`, and ordinary `json.decode<T>` imply that the complete consumed top-level value is syntactically valid. Typed decoding may skip unknown subtrees without materialization, but skipping still performs full syntactic validation and limit accounting.
