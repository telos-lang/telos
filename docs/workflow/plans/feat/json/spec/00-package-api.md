# Public package and API surface

**Status:** Draft normative proposal

## Package ownership

JSON is owned by a dedicated `json` package. The existing Universe JSON placeholder is not the long-term implementation authority. Universe may temporarily forward compatibility names, but there must be one semantic implementation.

The package should be imported explicitly:

```telos
import json
```

The package must not make generic names such as `parse` or `stringify` globally ambient.

## Core public types

The initial package surface contains the following semantic types:

- `json.Value` — fully materialized dynamic JSON value;
- `json.Array` — immutable runtime-sized ordered JSON-value sequence;
- `json.Object` — immutable dynamic JSON object with String keys;
- `json.Number` — exact JSON number representation;
- `json.Null` — canonical singleton JSON-null type;
- `json.Nullable<T>` — transparent alias for `T | json.Null`;
- `json.Raw` — immutable owned source representation containing exactly one validated JSON value;
- `json.Pointer` — JSON Pointer path value used by diagnostics and later patch/schema tooling;
- `json.Limits` — operational resource limits;
- `json.ParseError`, `json.DecodeError`, and `json.EncodeError`;
- `json.Encoder<T>` and `json.Decoder<T>` — explicit codec-provider values for alternate/generic use;
- nominal default-codec capabilities `json.Encode` and `json.Decode`.

The proposed source-level null definition is semantically equivalent to:

```telos
export data Null {
  Null
}

export type Nullable<T> = T | Null
```

The one inhabitant is `json.Null::Null`. A convenience binding may be added later, but the feature does not require a new language-level `null` literal or keyword.

## Dynamic operations

```telos
json.parse(text: String) -> Result<json.Value, json.ParseError>
json.parseBytes(bytes: Bytes) -> Result<json.Value, json.ParseError>

json.stringify(value: json.Value) -> String
json.stringifyBytes(value: json.Value) -> Bytes
```

A well-formed `json.Value` always has a valid strict-JSON representation, so in-memory stringify is not fallible at the JSON semantic layer. Resource exhaustion remains an ordinary runtime/resource concern rather than an `EncodeError`.

## Typed operations and default codec resolution

Conceptually:

```telos
json.decode<T>(text: String) -> Result<T, json.DecodeError>
json.decodeBytes<T>(bytes: Bytes) -> Result<T, json.DecodeError>

json.encode<T>(value: T) -> Result<String, json.EncodeError>
json.encodeBytes<T>(value: T) -> Result<Bytes, json.EncodeError>
```

These operations require the compiler to resolve a **default JSON codec for the exact T**.

Default-codec resolution is broader than ordinary nominal trait conformance:

1. intrinsic JSON/primitive types have package/compiler-owned codecs;
2. supported structural Tuple and Record types receive structural recipes directly;
3. supported standard nominal collections use explicit package-owned conditional codec rules;
4. user nominal types publish a default codec explicitly, normally through `deriving (json.Encode, json.Decode)`;
5. otherwise resolution fails.

A structural Tuple/Record codec does **not** imply that the anonymous structural type nominally conforms to a trait. Telos conformance targets remain nominal.

## Generic abstract code

When T is abstract, the compiler cannot inspect one fixed structural T at the generic definition site. Generic code therefore needs evidence.

For nominal/default-capable abstract types:

```telos
fn load<T>(_ text: String) -> Result<T, json.DecodeError>
  where T |= json.Decode
{
  json.decode<T>(text)
}
```

For APIs intended to accept any explicit representation, including structural types or alternate codecs, accept the provider:

```telos
fn loadWith<T>(
  _ text: String,
  using decoder: json.Decoder<T>,
) -> Result<T, json.DecodeError> {
  json.decodeWith<T>(text, using: decoder)
}
```

This avoids inventing implicit structural trait conformance.

## Raw operations

```telos
json.raw(text: String) -> Result<json.Raw, json.ParseError>
json.rawBytes(bytes: Bytes) -> Result<json.Raw, json.ParseError>
json.decodeRaw<T>(raw: json.Raw) -> Result<T, json.DecodeError>
```

`decodeRaw<T>` uses the same default codec-resolution rules as `decode<T>`.

## Explicit custom codecs

A caller may select an alternate representation without changing the target type's default codec:

```telos
json.decodeWith<T>(text, using: decoder)
json.encodeWith(value, using: encoder)
```

The provider is statically typed as `json.Decoder<T>` or `json.Encoder<T>` (or a concrete type accepted as such by the package's provider protocol). Its existence does not require heap allocation or virtual dispatch when statically known.

## Streaming output

The package should expose a direct writer form conceptually equivalent to:

```telos
json.write(value, into: writer)
```

The exact generic writer/error signature remains owned by the I/O specification. The JSON requirement is that writer encoding can report both JSON encode failure and sink failure without first allocating a complete output String.

## Naming contract

| Name | Meaning |
| --- | --- |
| `parse` | JSON source to dynamic `json.Value` |
| `stringify` | dynamic `json.Value` to JSON |
| `decode<T>` | JSON source directly to statically typed T |
| `encode<T>` | statically typed T directly to JSON |
| `raw` | validate and preserve raw JSON |
| `write` | typed direct writer path |

Typed `decode<T>` must not be specified as `parse` followed by conversion from `json.Value`.

## No implicit method pollution

The JSON package does not require generated instance methods such as `value.toJson` or `T.fromJson`. Format ownership remains explicit at the call site and additional wire formats can coexist without changing nominal APIs.
