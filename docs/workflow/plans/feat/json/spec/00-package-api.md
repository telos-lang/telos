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
- `json.Object` — immutable dynamic JSON object with String keys;
- `json.Number` — exact JSON number representation;
- `json.Null` — singleton JSON-null type;
- `json.Nullable<T>` — transparent alias for `T | json.Null`;
- `json.Raw` — immutable owned source representation containing exactly one validated JSON value;
- `json.Pointer` — JSON Pointer path value used by diagnostics and later patch/schema tooling;
- `json.Limits` — operational resource limits;
- `json.ParseError`, `json.DecodeError`, and `json.EncodeError`;
- `json.Encode` and `json.Decode` — nominal codec capabilities.

The proposed source-level null definition is semantically equivalent to:

```telos
export data Null {
  Null
}

export type Nullable<T> = T | Null
```

The package may additionally export a convenient singleton value such as `json.null`. The exact value spelling is surface API; the semantic requirement is one JSON-null inhabitant and a proper type usable in unions.

## Core operations

Dynamic operations:

```telos
json.parse(text: String) -> Result<json.Value, json.ParseError>
json.parseBytes(bytes: Bytes) -> Result<json.Value, json.ParseError>

json.stringify(value: json.Value) -> Result<String, json.EncodeError>
json.stringifyBytes(value: json.Value) -> Result<Bytes, json.EncodeError>
```

Typed operations:

```telos
json.decode<T>(text: String) -> Result<T, json.DecodeError>
  where T |= json.Decode

json.decodeBytes<T>(bytes: Bytes) -> Result<T, json.DecodeError>
  where T |= json.Decode

json.encode<T>(value: T) -> Result<String, json.EncodeError>
  where T |= json.Encode

json.encodeBytes<T>(value: T) -> Result<Bytes, json.EncodeError>
  where T |= json.Encode
```

Raw operations:

```telos
json.raw(text: String) -> Result<json.Raw, json.ParseError>
json.rawBytes(bytes: Bytes) -> Result<json.Raw, json.ParseError>
json.decodeRaw<T>(raw: json.Raw) -> Result<T, json.DecodeError>
  where T |= json.Decode
```

Streaming output:

```telos
json.write<T>(value: T, into: TextWriter) -> Result<Unit, json.EncodeError>
  where T |= json.Encode
```

The exact writer capability name follows the final I/O specification. The semantic contract is direct encoding into a sink without requiring a complete intermediate String.

## Naming contract

The vocabulary is intentional:

| Name | Meaning |
| --- | --- |
| `parse` | JSON source to dynamic `json.Value` |
| `stringify` | dynamic `json.Value` to JSON |
| `decode<T>` | JSON source directly to statically typed T |
| `encode<T>` | statically typed T directly to JSON |
| `raw` | validate and preserve raw JSON |
| `write` | typed direct writer path |

Typed `decode<T>` must not be specified as `parse` followed by conversion from `json.Value`.

## Explicit custom codecs

A caller must be able to select an alternate representation without changing the target type's global conformance:

```telos
json.decodeWith<T>(text, using: codec)
json.encodeWith(value, using: codec)
```

The codec value is a statically resolvable capability value. Its existence does not require heap allocation or virtual dispatch when the selected codec is statically known.

## No implicit method pollution

The JSON package does not require generated instance methods such as `value.toJson` or `T.fromJson`. Format ownership remains explicit at the call site and additional wire formats can coexist without changing nominal APIs.
