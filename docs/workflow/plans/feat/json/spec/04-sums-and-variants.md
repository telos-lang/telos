# Sums and variants

**Status:** Draft normative proposal

## Scope

Telos sum-shaped `data` declarations are closed nominal sums with exact variant identities. JSON encoding must preserve that closed-world identity using a deterministic representation.

JSON tags are data. They never trigger runtime type loading, class lookup, or arbitrary constructor discovery.

## All-nullary sums

A sum in which every applicable variant is nullary uses a JSON String by default when it explicitly derives JSON capability.

Example:

```telos
data Status {
  Pending
  Running
  Complete
} deriving (json.Encode, json.Decode)
```

Default wire values are:

```json
"Pending"
```

Variant renaming metadata may change canonical strings. Decode aliases may accept legacy strings without changing canonical encoding.

An unknown string is a decode error unless the user explicitly models an unknown/catch-all case with a custom codec.

## Payload-bearing sums

If any applicable variant carries payload state, the default representation is adjacently tagged.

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

The payload itself uses the exact variant payload product codec.

## Why adjacent tagging is the default

Adjacent tagging is uniform across:

- scalar payloads;
- tuple payloads;
- record payloads;
- nullary cases.

It permits dispatch after reading one known tag and avoids speculative N-variant decoding.

## Configurable tags

Declaration metadata may select different tag/content member names and variant wire names.

The compiler must reject effective tag collisions and duplicate canonical/alias names.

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

It is not the default because it is less natural for common HTTP/event payloads and extension handling.

## Untagged sums

Arbitrary untagged sum derivation is not part of the initial feature.

A future untagged mode may be admitted only when the compiler can prove wire alternatives sufficiently disjoint, or when the user supplies an explicit custom decoder that owns ambiguity policy.

Declaration-order “first variant that parses” semantics are explicitly rejected as a default because they make protocol meaning order-dependent and produce poor diagnostics.

## Generic sums and applicable cases

Codec derivation operates over applicable exact variants for the requested exact applied sum type. GADT/result-specialized cases that are impossible for an exact application do not participate in that codec.

If applicable-case specialization cannot be resolved at derivation time, the compiler reports an unsupported derivation rather than widening or dynamically probing cases.

## Root structural requirements

Common root structural requirements on sum-shaped data are schema/projection facts, not duplicate storage. Encoding serializes exact-case state once. A root requirement must not cause the same logical component to be emitted a second time.

## Unknown variants and protocol evolution

Ignoring unknown object members does not make a closed sum forward-compatible with unknown future variants.

Protocols requiring unknown variant retention should model it explicitly, commonly with a case carrying tag plus `json.Raw` or `json.Value`, and an explicit custom codec.

Telos should not weaken exhaustiveness of ordinary closed sums merely to emulate open protocol enums.
