# Telos JSON technical specification set

**Status:** Draft feature specification  
**Target branch:** `feat/const-data`  
**Workspace:** `docs/workflow/plans/packages/json`

## Purpose

This directory specifies the proposed Telos JSON feature as a language-integrated typed wire-format facility. The specification is intentionally split by semantic ownership so parser syntax, Telos type mapping, derivation, compiler lowering, and operational safety can evolve without conflating their contracts.

These documents are proposals. Where they conflict with an accepted Telos language specification, the accepted language specification remains authoritative and this workspace must be revised.

## Existing Telos contracts assumed

The proposal is based on current Telos contracts including:

- immutable nominal `data` products and closed sums;
- ordered Tuple and unordered Record structural products;
- required versus optional structural Record member presence;
- `Option<T>` as presence/absence rather than nullability;
- exact unbounded `Int` and IEEE-754 binary64 `Float`;
- proper type unions and transparent type aliases;
- explicit nominal trait conformance and trailing `deriving (...)` syntax;
- compiler-defined derived/synthesized conformance rules only where an authoritative specification explicitly grants them;
- typed attributes, with derivation-consumed metadata statically reduced;
- constructor/visibility authority;
- static evaluation through `const`;
- representation freedom and scalar-replacement legality for immutable products.

Relevant owners include `docs/spec/lang/product/`, `docs/spec/lang/typing/`, `docs/spec/lang/traits/`, `docs/spec/lang/objects/`, the staged attribute specifications, and accepted TDRs.

## Specification index

1. [Public package and API surface](00-package-api.md)
2. [JSON syntax profile and dynamic data model](01-syntax-and-data-model.md)
3. [Type mapping, presence, null, and numbers](02-type-mapping-presence-null-numbers.md)
4. [Products, records, collections, and maps](03-products-records-collections.md)
5. [Sums and variants](04-sums-and-variants.md)
6. [Codec capabilities, derivation, attributes, and custom codecs](05-codecs-derivation-metadata.md)
7. [Errors, limits, security, and compatibility](06-errors-limits-security.md)
8. [Scanner, writer, Raw, and runtime execution](07-runtime-execution.md)
9. [Compiler semantic products, artifacts, incremental behavior, and optimization](08-compiler-integration.md)
10. [Static evaluation, schema directionality, and staged ecosystem features](09-static-eval-schema-evolution.md)
11. [Proper type unions and codec ambiguity](10-unions-and-codec-ambiguity.md)

## Resolved core decisions

The initial specification fixes the following rather than leaving them as implementation options:

- standard `json` is a strict JSON profile; permissive JSON dialects are separate formats;
- UTF-8 byte input carrying a leading BOM is rejected by standard `json`;
- duplicate object member names are rejected after escape decoding;
- JSON null has one canonical JSON-domain singleton value/type and is not `Option::None` or `Unit`;
- dynamic `json.Value::Null` wraps that canonical `json.Null` value rather than introducing a second null atom;
- `Option<T>` represents member absence only in a field/member context and has no universal JSON value representation;
- structural Record required/optional presence is preserved exactly;
- default codecs for proper type unions exist only when branch selection is statically unambiguous;
- ordinary typed decoding bypasses `json.Value`;
- dynamic numbers preserve exact JSON numeric value, including the sign of lexical negative zero, and are never reduced through `Float` by default;
- `Int` decoding is exact and unbounded;
- structural Tuple/Record codecs are resolved structurally and do not imply nominal trait conformance;
- nominal default wire capability is explicit through `deriving (json.Encode, json.Decode)` or an explicitly specified default-codec mechanism;
- generic abstract code uses nominal `json.Encode`/`json.Decode` evidence or accepts an explicit `json.Encoder<T>`/`json.Decoder<T>`;
- derivation configuration is compile-time metadata; runtime reflection is not a fallback;
- closed structural records reject undeclared object members unless an open/captured remainder is part of the requested type;
- nominal `data` decoding rejects unknown members by default, with explicit ignore/capture policy available;
- every derived sum uses one stable tagged-object default representation; String enum representation is explicit rather than shape-dependent;
- arbitrary order-dependent untagged decoding is not part of the initial contract;
- object member order is never required for decoding, including tagged sums;
- codec meaning is represented by canonical semantic products and directional encode/decode fingerprints;
- static and runtime JSON execution must agree on wire semantics.

## Non-goals of the initial specification

The initial core does not require zero-copy borrowing, JSON5/JSONC, arbitrary runtime reflection serialization, order-dependent untagged unions, JSON Patch, JCS canonicalization, or full JSON Schema import. These may be layered later without changing the core type mapping.
