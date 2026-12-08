# Products, records, collections, and maps

**Status:** Draft normative proposal

## Topology drives product representation

Telos distinguishes ordered and unordered products. Default JSON codec resolution follows that semantic topology.

- ordered products encode as arrays by ordinal coordinate;
- unordered products encode as objects by projected member name.

For anonymous structural Tuple/Record types this is **structural codec resolution**, not implicit trait conformance. Telos conformance targets remain nominal.

For nominal data products, the same topology is used only after the declaration explicitly publishes the corresponding default JSON codec.

## Tuple

A structural Tuple has a default JSON array codec when every element has a default JSON value codec.

For target Tuple `(Int, String)`:

```json
[42, "answer"]
```

is valid, while shorter or longer arrays are errors.

No nominal `json.Encode`/`json.Decode` conformance is synthesized for the anonymous Tuple type merely because its structural codec can be resolved.

## Ordered nominal data

A tuple-shaped data declaration explicitly deriving JSON uses array representation:

```telos
data Point(
  _ x: Float,
  _ y: Float,
) deriving (json.Encode, json.Decode)
```

maps to:

```json
[1.5, 3.0]
```

Source-order coordinates define wire order. Physical storage layout does not.

Because positional formats are version-fragile, public API DTOs should generally prefer unordered record-shaped products unless compact positional representation is intentional.

## Structural Record

A structural Record has a default JSON object codec when every effective key has a valid JSON member-name representation and every member has a valid field codec.

Required and optional member presence is preserved exactly.

Example:

```telos
type User = {
  id: Int,
  name: String,
  nickname?: String,
}
```

requires `id` and `name` and permits `nickname` to be absent. On encoding, an absent optional structural member is omitted; a present member is encoded with its declared value codec.

### Closed structural Records

Closed structural Record targets reject undeclared JSON members. This is a consequence of requesting the closed structural shape rather than a configurable nominal codec policy.

### Open structural Records and remainders

An open typed remainder can capture otherwise unmatched object members. The preferred JSON extension form is conceptually:

```telos
type Envelope = {
  id: String,
  kind: String,
  **: json.Value,
}
```

The remainder receives unmatched JSON members as dynamic JSON values.

A completely unconstrained dynamic remainder must not silently become `Dynamic`.

## Record key domain

JSON member names are Strings.

Default automatic structural mapping supports keys whose effective wire name is unambiguous String text. Symbol-named fields map to the symbol spelling; String keys map to their String value.

Other structural key classes, including Int or Bool keys, require explicit key representation rather than implicit stringification.

If two distinct Telos fields map to the same effective JSON member name, codec resolution fails.

## Record-shaped nominal data

A nominal braced data product explicitly deriving JSON uses object representation:

```telos
data User {
  id: Int
  name: String
  nickname: Option<String>
} deriving (json.Encode, json.Decode)
```

Default source member names become canonical wire names.

Unlike structural Record, unknown-member behavior for nominal data is a codec policy. The default is Reject. Ignore or Capture must be declared explicitly.

## Nullary products

A deliberately derived zero-coordinate ordered product may encode as `[]`. A zero-member unordered product may encode as `{}`. This topology rule does not make `Unit` JSON-encodable by default.

## Sequences

Supported homogeneous nominal sequence types map to arrays when their element type has a JSON value codec.

The JSON package should express standard collection support through explicit package-owned conditional codec rules/conformances rather than hard-coding every nominal container in the compiler. Structural Tuple remains handled by structural codec resolution.

The JSON mapping does not imply mutability or preservation of a particular internal collection implementation.

## Map

`Map<String,T>` may map to a JSON object when T has a JSON value codec.

Other key types require an explicit reversible key codec/provider. No automatic use of `toString` occurs.

Encoding must reject a key set in which distinct Telos keys produce the same JSON member name.

## Unknown field capture for nominal data

A component may be designated as the rest/capture component through JSON metadata. It must be compatible with an immutable JSON object/dictionary representation.

Exactly one capture component is allowed. Capture is mutually exclusive with Reject and Ignore for unmatched members.

## Field order

Object member order is not semantic.

Default presentation order is nevertheless deterministic:

- record-shaped nominal `data`: logical declaration/component order;
- structural Record: canonical `FieldKey` order from the Record type system, because source order is not part of Record identity;
- `json.Object`: preserved encounter/insertion order;
- `Map<String,T>`: Map encounter order unless an explicitly selected codec says otherwise.

Consumers must not treat any of these ordinary presentation orders as part of JSON object meaning. A separate canonicalization protocol may impose a different ordering.
