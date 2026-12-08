# Type mapping, presence, null, and numbers

**Status:** Draft normative proposal

## Core principle

JSON mapping follows Telos semantics rather than redefining them for serializer convenience.

In particular:

- `Option<T>` remains absence;
- JSON null is a value;
- structural optional-member presence remains distinct from member value type;
- `Unit` is not JSON null;
- numeric conversion follows the target Telos numeric domain.

## JSON null

The package defines singleton proper type `json.Null` and transparent type alias:

```telos
type Nullable<T> = T | json.Null
```

The one `json.Null` inhabitant is also the payload carried by dynamic `json.Value::Null`; there is not a second independent null atom.

`json.Nullable<T>` is an ordinary proper-type union. Its default decoder therefore follows the union-ambiguity rules. In particular, a default nullable decoder exists only when T does not itself accept JSON null. `json.Nullable<json.Value>` is intentionally not given an ambiguous default decoder; use `json.Value` when the dynamic JSON domain is desired.

Therefore:

| Telos type | JSON states |
| --- | --- |
| `String` | String only |
| `json.Nullable<String>` | String or null |
| optional structural `name?: String` | missing or String |
| optional structural `name?: json.Nullable<String>` | missing, null, or String |

This separation is normative.

## Option

`Option<T>` has no universal JSON value representation because absence is not a JSON value.

Therefore the following does not derive a normal array-element codec:

```telos
List<Option<Int>>
```

The user must choose an actual wire value, commonly:

```telos
List<json.Nullable<Int>>
```

which maps to arrays containing integers and JSON null.

### Nominal product component rule

A record-shaped nominal data component of type `Option<T>` is interpreted as member presence when using default derived object representation:

- `None`: omit member;
- `Some(value)`: emit member encoded as T;
- missing member: decode as `None`;
- present member: decode T and wrap in `Some`;
- present JSON null: error unless T itself admits JSON null.

This is a field codec rule, not a value codec for Option.

### Structural Record rule

Structural member presence is authoritative.

A required structural member:

```telos
{ value: Option<Int> }
```

does not become optional merely because its value type is Option. Since Option has no universal JSON value representation, this structural type does not receive the default JSON object codec.

Use:

```telos
{ value?: Int }
```

for absence, or:

```telos
{ value: json.Nullable<Int> }
```

for a required nullable member.

## Constructor defaults

For nominal derived decoding, a missing member is resolved in this order:

1. an explicit constructor/component default declared by the type;
2. Option field absence, producing `Option::None`;
3. otherwise, missing-field error.

This means an explicitly defaulted `Option<T>` component may choose a non-None default.

JSON-specific defaults are not required in the initial metadata vocabulary because Telos already has constructor defaults.

## Primitive mapping

| Telos type | Default JSON value mapping |
| --- | --- |
| `Bool` | boolean |
| `String` | string |
| `Int` | exact integral JSON number |
| `Float` | finite JSON number |
| `json.Null` | null |
| `json.Nullable<T>` | null or T |
| `json.Value` | any JSON value |
| `json.Raw` | any validated raw JSON value |
| `Unit` | none |
| `Result<T,E>` | none |
| `Dynamic` | none |
| `Any` | none |
| `Bytes` | none |

No mapping is inferred from `toString`, `parse`, `new`, or similar naming conventions.

## Int

Telos `Int` is exact and unbounded. JSON decoding to Int therefore never imposes an i64/u64 or binary64 range.

An exact JSON number decodes to Int if and only if its mathematical value is integral.

Thus:

| JSON | Int result |
| --- | --- |
| `1` | 1 |
| `1.0` | 1 |
| `1e3` | 1000 |
| `10e-1` | 1 |
| `-0` | 0 |
| `1.5` | type/value error |
| `1e-1` | type/value error |

The decoder determines integrality from the exact decimal representation. It does not parse through Float.

## Float

A target `Float` selects IEEE-754 binary64 conversion. Finite JSON numbers may round according to the Float conversion contract. Conversion that cannot produce a finite Float is an error.

Lexical JSON `-0` decodes to negative-zero Float. A negative-zero Float should encode using a negative-zero JSON spelling so a typed Float round trip preserves its sign.

Encoding NaN and infinities is an error because JSON has no corresponding number values.

## No primitive coercion

Default decoding never accepts String for numeric, Bool, or null targets merely because conversion is possible.

External APIs using stringified numbers or booleans require an explicit selected codec.
