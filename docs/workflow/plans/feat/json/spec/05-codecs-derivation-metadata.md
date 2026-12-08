# Codec capabilities, derivation, metadata, and custom codecs

**Status:** Draft normative proposal

## Two related concepts: codec resolution and nominal capability

The JSON system distinguishes:

1. **default codec resolution for an exact type** — a compiler/package query that can resolve primitives, structural types, standard containers, and explicitly published nominal codecs;
2. **nominal `json.Encode` / `json.Decode` capability evidence** — an explicit public contract carried by nominal types and usable in generic constraints.

These are intentionally not identical because Telos traits have nominal conformance targets: anonymous Tuple and Record types cannot acquire ordinary trait conformance merely from their shape.

## Nominal capability model

The JSON package defines directional nominal capabilities. In the initial design these are **sealed derived/default-codec capabilities**, analogous to other compiler-defined derived evidence: ordinary source cannot publish a working default codec merely by writing an empty conformance.

```text
json.Encode
json.Decode
```

They mean that the nominal target publishes a canonical default JSON encode/decode contract.

Encode and Decode are separate because accepted input and emitted output need not be symmetric.

For abstract generic T, `T |= json.Decode` or `T |= json.Encode` is sufficient evidence that the corresponding default codec can be selected.

The capability evidence is non-behavioral metadata/evidence for codec selection; it does not require per-value virtual dispatch.

## Structural default codec resolution

Concrete structural Tuple and Record types can have default codecs synthesized from their exact structural type form.

This does not synthesize `T |= json.Decode` or `T |= json.Encode` for those anonymous types. It is a JSON codec-resolution rule, not a structural trait-conformance rule.

Generic APIs that must accept such types use an explicit `json.Decoder<T>`/`json.Encoder<T>` parameter when nominal evidence is unavailable.

## Explicit nominal derivation

Nominal data does not become JSON serializable merely because its components happen to have codecs.

The declaration must explicitly publish the capability:

```telos
data User {
  id: Int
  name: String
} deriving (json.Encode, json.Decode)
```

This makes wire representation an intentional API contract.

The current compiler only recognizes a limited built-in derivation set. Supporting `json.Encode`/`json.Decode` therefore requires a deliberate extension of derivation resolution; these names are proposed behavior, not a claim that the current parser/compiler already accepts them.

## Generic obligations

Derived generic codecs are conditional.

For:

```telos
data Page<T> {
  items: List<T>
} deriving json.Decode
```

the derived nominal capability is conditional on a default decode codec for the component graph, normally including `T |= json.Decode` when T itself is an abstract nominal type parameter.

The compiler should preserve generic parameterization where profitable rather than fully cloning the entire codec at every use.

## Capability provenance

A successful nominal `json.Decode` or `json.Encode` conformance must carry JSON codec-recipe provenance.

A bare source conformance with no codec recipe is not sufficient to publish the default codec in the initial design and should be rejected. The initial surface should not encourage `impl json.Decode for T {}` as a registration mechanism. Initially, nominal default capability comes from:

- compiler semantic derivation requested by trailing `deriving`;
- JSON-package/compiler-owned built-in or conditional rules;
- a future explicitly specified default-codec provider mechanism.

This prevents an empty marker `impl json.Decode for T {}` from claiming behavior that has no implementation.

## Derivation phase

JSON derivation requires resolved semantic information and therefore belongs in semantic derivation, not only parser-level AST expansion.

The desired pipeline is:

```text
DerivationSyntax
    -> resolved declaration/type
    -> semantic derivation provider
    -> nominal conformance evidence
    -> canonical JSON codec recipe
    -> lowering/code generation
```

The current early derivation expansion mechanism may remain for simple derivations, but JSON must not permanently depend on source-text reconstruction.

## Metadata

Derivation is configured by statically evaluated JSON metadata attached to declarations/components/variants.

Proposed package-owned attribute:

```telos
from json import Json
```

`Json` is ordinary typed attribute metadata consumed by the JSON derivation provider. It does not gain authority to create conformances itself; the trailing deriving request remains the authority.

Because derivation consumes the metadata at publication time, the applied metadata must reduce to closed static values.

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
- transparent/newtype representation when legal;
- whole-type selected custom codec.

Product-component level:

- canonical wire name;
- decode aliases;
- skip encode;
- skip decode;
- selected custom codec;
- unmatched-member capture/rest.

Variant-level:

- canonical wire tag/name;
- decode aliases.

Per-component metadata inside inline sum-case payloads is deferred until the language gives those components a retained attribute attachment point.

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
- incompatible custom codec direction;
- non-static derivation-consumed metadata.

## Constructor authority

Automatic derived decoding may construct the target only through authority available to the type's derivation context.

Runtime reflection must not bypass restricted constructors.

An explicit `deriving json.Decode` on a type with a restricted raw structural constructor is an authorization by the type owner, but tooling should warn when that constructor appears to protect an invariant.

Invariant-preserving types should normally select a validating custom decoder rather than derive raw structural construction.

## Explicit alternate codec providers

Multiple representations of one type are normal. Therefore callers and fields can select provider values explicitly:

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

The selected provider must be statically type-compatible with `json.Decoder<T>` or `json.Encoder<T>` for the relevant direction. Derivation-consumed provider values must be static.

Static selection must permit full specialization. A provider value is not required to be a heap object.

## Whole-type custom default codec

A nominal declaration that wants a non-structural default representation, such as UUID-as-String, may select a whole-type codec in its `@Json` metadata and still explicitly derive the directional capability.

The derivation then publishes that selected provider as the nominal default rather than exposing private physical/product structure.

## No name-based conventions

The framework never guesses a codec from methods named `parse`, `new`, `toString`, or similar conventions.

## No runtime reflection fallback

If default codec resolution fails, compilation fails unless the programmer explicitly selects a dynamic/reflection facility.

The compiler must not silently ship reflection descriptors and “try anyway” at runtime.
