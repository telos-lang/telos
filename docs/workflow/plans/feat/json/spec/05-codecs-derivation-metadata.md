# Codec capabilities, derivation, metadata, and custom codecs

**Status:** Draft normative proposal

## Capability model

The JSON package defines independent nominal capabilities:

```text
json.Encode
json.Decode
```

Encode and Decode are intentionally separate because accepted input and emitted output need not be symmetric.

A combined convenience alias or constraint may exist later, but it must not erase directional semantics.

## Explicit derivation

Nominal data does not become JSON serializable merely because its components happen to have codecs.

The declaration must explicitly publish the capability:

```telos
data User {
  id: Int
  name: String
} deriving (json.Encode, json.Decode)
```

This makes wire representation an intentional API contract.

## Structural types

Structural Tuple and Record types may receive structural codec evidence directly from their type form when their components satisfy the required codec obligations. They have no nominal declaration on which to place a deriving clause.

## Generic obligations

Derived generic codecs are conditional.

For:

```telos
data Page<T> {
  items: List<T>
} deriving json.Decode
```

the semantic result is equivalent to a `Page<T> |= json.Decode` conformance requiring decode evidence for T and any container-level requirements.

The compiler should preserve generic parameterization where profitable rather than fully cloning the entire codec at every use.

## Derivation phase

JSON derivation requires resolved semantic information and therefore belongs in semantic derivation, not only parser-level AST expansion.

The desired pipeline is:

```text
DerivationSyntax
    -> resolved declaration/type
    -> semantic derivation provider
    -> conformance evidence
    -> canonical Json codec recipe
    -> lowering/code generation
```

The current early derivation expansion mechanism may remain for simple derivations, but JSON must not permanently depend on source-text reconstruction.

## Metadata

Derivation is configured by statically evaluated JSON metadata attached to declarations/components/variants.

Proposed package-owned attribute:

```telos
from json import Json
```

Example:

```telos
@Json(
  renameAll: json.CaseStyle::Snake,
  unknownFields: json.UnknownFields::Ignore,
)
data User {
  @Json(
    name: "user_id",
    aliases: ("id", "userId"),
  )
  id: UserId

  displayName: String
} deriving (json.Encode, json.Decode)
```

The exact general attribute syntax remains owned by the Telos attribute specification. JSON consumes typed static attribute values; it does not define a parallel annotation grammar.

## Initial metadata vocabulary

Declaration-level:

- rename-all case policy;
- unknown-field policy;
- sum representation/tag/content names;
- transparent/newtype representation when legal.

Component-level:

- canonical wire name;
- decode aliases;
- skip encode;
- skip decode;
- selected custom codec;
- unmatched-member capture/rest.

Variant-level:

- canonical wire tag/name;
- decode aliases.

The initial design deliberately excludes broad flattening and arbitrary untagged trial decoding.

## Static metadata validation

Derivation must reject:

- duplicate canonical wire names;
- alias/canonical collisions;
- duplicate variant tags;
- tag/payload field collisions;
- multiple rest captures;
- contradictory unknown-field policies;
- a skipped decode component without any legal construction value;
- invalid use of transparent representation;
- incompatible custom codec direction.

## Constructor authority

Automatic derived decoding may construct the target only through authority available to the type's derivation context.

Runtime reflection must not bypass restricted constructors.

An explicit `deriving json.Decode` on a type with a restricted raw structural constructor is an authorization by the type owner, but tooling should warn when that constructor appears to protect an invariant.

Invariant-preserving types should normally publish an explicit custom decoder that invokes their validating factory.

## Custom codec conformance

A type owner may implement JSON capability manually. The implementation is ordinary typed Telos code and may choose any valid wire representation.

The framework never guesses a codec from method names such as `parse`, `new`, or `toString`.

## Explicit alternate codec values

Multiple representations of one type are normal. Therefore callers and fields can select a codec value explicitly:

```telos
json.decodeWith<Instant>(text, using: unixSeconds)
json.encodeWith(value, using: iso8601)
```

and:

```telos
data Event {
  @Json(with: unixMillis)
  timestamp: Instant
} deriving json.Decode
```

Static selection must permit full specialization. A codec value is not required to be a heap object.

## No runtime reflection fallback

If derivation or capability resolution fails, compilation fails unless the programmer explicitly selects a dynamic/reflection facility.

The compiler must not silently ship reflection descriptors and “try anyway” at runtime.
