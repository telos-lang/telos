# Sums and variants

**Status:** Draft normative proposal

## Scope

Telos sum-shaped `data` declarations are closed nominal sums with exact variant identities. JSON encoding must preserve that closed-world identity using a deterministic representation.

JSON tags are data. They never trigger runtime type loading, class lookup, or arbitrary constructor discovery.

## Stable default representation

Every sum-shaped `data` that derives the default JSON codec uses the same **adjacently tagged object representation**, regardless of whether its current variants are nullary or payload-bearing.

Canonical default keys:

- `"type"` — variant tag;
- `"value"` — payload when present.

Example:

```telos
data Event {
  Created(_ user: User)
  Deleted(_ id: UserId)
  Heartbeat
} deriving (json.Encode, json.Decode)
```

Wire forms:

```json
{"type":"Created","value":{...}}
{"type":"Deleted","value":"usr_42"}
{"type":"Heartbeat"}
```

For a payload-bearing variant, the `value` member is required. For a nullary variant, a `value` member is rejected by the default adjacent representation. Unknown envelope members follow the sum declaration's ordinary JSON unknown-field policy.

A nullary-only sum therefore also uses tagged objects by default:

```telos
data Status {
  Pending
  Running
  Complete
} deriving (json.Encode, json.Decode)
```

maps to values such as:

```json
{"type":"Pending"}
```

This avoids a shape-dependent default in which adding one payload-bearing variant would silently change the representation of every existing nullary variant.

## Explicit String-enum representation

An all-nullary sum may explicitly request String representation:

```telos
@Json(sum: json.SumStyle::String)
data Status {
  Pending
  Running
  Complete
} deriving (json.Encode, json.Decode)
```

which yields:

```json
"Pending"
```

String representation is illegal for a sum with payload-bearing applicable variants.

Variant renaming metadata may change canonical String/tag values. Decode aliases may accept legacy values without changing canonical encoding.

## Why adjacent tagging is the general default

Adjacent tagging is uniform across:

- scalar payloads;
- tuple payloads;
- record payloads;
- nullary cases.

It permits dispatch after reading one known tag and avoids speculative N-variant decoding. Its shape also remains stable as new payload-bearing variants are added.

## Configurable tags

Declaration metadata may select different tag/content member names and variant wire names.

The compiler must reject effective tag collisions and duplicate canonical/alias names.

Object member order is not semantic. A decoder must accept the tag and payload members in either order. If the payload appears before the tag, the implementation may retain a validated source span/Raw fragment or another bounded deferred representation until the tag is known; it must not require callers to place `type` first.

## Internal tagging

An explicit internal-tag representation may be supported for variants whose payload is object-compatible:

```json
{"type":"created","id":1,"name":"Ada"}
```

Derivation is legal only if:

- every applicable payload can be represented as object members;
- the payload cannot produce the selected tag member name;
- extension/capture semantics remain unambiguous.

Otherwise derivation fails statically.

## External tagging

External tagging may be supported explicitly where desired, for example:

```json
{"Created": {...}}
```

It is not the default because the adjacent representation gives one uniform envelope and explicit tag member for common API/event protocols.

## Untagged sums

Arbitrary untagged sum derivation is not part of the initial feature.

A future untagged mode may be admitted only when the compiler can prove wire alternatives sufficiently disjoint, or when the user supplies an explicit custom decoder that owns ambiguity policy.

Declaration-order “first variant that parses” semantics are explicitly rejected as a default because they make protocol meaning order-dependent and produce poor diagnostics.

## Generic sums and applicable cases

Codec derivation operates over applicable exact variants for the requested exact applied sum type. GADT/result-specialized cases that are impossible for an exact application do not participate in that codec.

If applicable-case specialization cannot be resolved at derivation time, the compiler reports an unsupported derivation rather than widening or dynamically probing cases.

## Root structural requirements

Common root structural requirements on sum-shaped data are schema/projection facts, not duplicate storage. Encoding serializes exact-case state once. A root requirement must not cause the same logical component to be emitted a second time.

## Inline variant-payload metadata

Current Telos attribute placement is not yet fully symmetric for inline sum-case payload components. Initial JSON derivation therefore must not require per-component `@Json` metadata inside an inline variant payload.

When a payload needs field-level customization, wrap it in a named product `data` type whose components have ordinary JSON metadata. Variant-level metadata itself is supported.

A later language-level completion of case-payload component attributes may remove this restriction without changing wire semantics.

## Unknown variants and protocol evolution

Ignoring unknown object members does not make a closed sum forward-compatible with unknown future variants.

Protocols requiring unknown variant retention should model it explicitly, commonly with a case carrying tag plus `json.Raw` or `json.Value`, and an explicit custom codec.

Telos should not weaken exhaustiveness of ordinary closed sums merely to emulate open protocol enums.
