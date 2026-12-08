# Static evaluation, schema directionality, and staged ecosystem features

**Status:** Draft normative proposal

## Static execution

Typed JSON decoding and encoding should be eligible for Telos static evaluation when:

- the selected operation is declared/available as static;
- all selected nested codecs are statically executable;
- required scanner/writer primitives have static semantics;
- execution remains within compiler budgets.

Example target:

```telos
const decoded = json.decode<Config>("""
{
  "host": "localhost",
  "port": 8080
}
""")
```

The result is an ordinary static `Result<Config,json.DecodeError>` value.

Static execution of dynamic `json.parse` into `json.Value`, `json.Array`, `json.Object`, or `json.Raw` is not an initial requirement. Those dynamic container representations may need additional static-value support. The high-value initial guarantee is direct typed `json.decode<T>`/`json.encode<T>` for statically executable codecs.

## Runtime/static agreement

Static and runtime execution use the same JSON contract.

They must agree on:

- grammar;
- duplicate members;
- Unicode;
- numbers;
- field presence;
- aliases;
- defaults;
- unknown fields;
- tags;
- custom codec semantics where static execution is available.

Static execution may additionally fail because the compiler's evaluation budget is exhausted. Budget exhaustion is not a different JSON interpretation.

## No second compile-time JSON macro language

Compile-time JSON is ordinary `json.decode<T>` evaluated statically. A separate macro parser with different behavior is rejected.

## Schema directionality

The accepted input language and emitted output language of a codec can differ.

Examples:

- decoder accepts legacy aliases; encoder emits one canonical name;
- decoder accepts missing member through a constructor default;
- decoder ignores unknown fields;
- encoder skips selected fields.

Therefore schema generation is directional.

Future APIs should distinguish conceptually:

```text
DecodeSchema<T>
EncodeSchema<T>
```

A convenience single schema is valid only when both projections are equivalent or when the API clearly documents which direction it represents.

## Structural schema projection

Structural Record presence maps naturally to JSON Schema requiredness.

Closed Records map to closed object schemas. Typed/open remainders map to additional-property schemas where representable.

Tuple products map to fixed positional array schemas.

Recursive types produce reference graphs rather than infinite inline expansion.

## Custom codecs and schema

A custom codec is not necessarily schema-transparent.

A custom UUID String codec must not cause schema generation to inspect UUID's private product fields.

Custom codecs may provide directional schema capabilities. If absent, schema projection reports that the codec is opaque/unavailable.

## JSON Schema is not the Telos type system

Telos-to-schema projection is only one direction of the relationship. Arbitrary JSON Schema supports constraints that do not necessarily correspond to a plain Telos proper type.

Full schema import therefore belongs to a later subsystem that can combine structural type generation with runtime/refinement predicates where necessary.

## Streaming

Streaming array decode is a later API over the same `json.Decode<T>` capability.

It changes transactionality: elements may be observed before the entire source sequence has been consumed. That difference must be documented and must not weaken ordinary `json.decode<List<T>>`'s complete-value guarantee.

NDJSON and RFC JSON text-sequence framing should be separate framing packages/modules that reuse JSON value codecs.

## Canonicalization

RFC 8785/JCS is a separate profile because it imposes canonical ordering/number constraints that are not the same as ordinary exact Telos JSON semantics.

Future canonical API belongs under a distinct namespace such as `json.jcs`.

## JSON Pointer and Patch

`json.Pointer` is introduced early because error paths need it.

Typed Pointer/Patch helpers are staged later. They may use codec metadata to validate field paths and replacement target types at compile time, but they are not prerequisites for the core encoder/decoder.

## HTTP integration

HTTP JSON helpers should compose the core capabilities rather than define separate type mappings.

A future response-body helper conceptually uses `json.Decode<T>`. A response writer uses `json.Encode<T>` and should be able to stream directly into the HTTP output sink.

## Evolution rules

The codec contract is part of a public wire API. Changes such as canonical field rename, requiredness change, representation change, or variant tag change can be wire-breaking even when the Telos type still compiles.

Decode aliases and tolerant unknown-field policies are explicit compatibility tools rather than invisible global configuration.

A future compatibility checker can compare directional codec fingerprints/schemas to diagnose source-compatible but wire-breaking changes.
