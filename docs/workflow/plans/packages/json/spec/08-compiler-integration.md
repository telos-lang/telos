# Compiler semantic products, artifacts, incremental behavior, and optimization

**Status:** Draft normative proposal

## Semantic ownership

JSON wire meaning is established during semantic analysis from canonical type/declaration facts. Runtime code does not rediscover the type by reflection.

The compiler owns a **default-codec resolution query** for an exact target and direction. Resolution may return a canonical recipe from one of four sources:

1. primitive/JSON-domain built-ins;
2. structural Tuple/Record synthesis;
3. JSON-package-owned standard nominal collection rules;
4. explicit nominal default-codec capability/derivation.

Explicit `decodeWith`/`encodeWith` bypass default selection and use the supplied provider.

## Directional recipes

The compiler should produce semantic products conceptually equivalent to:

```text
JsonEncodeRecipe<T>
JsonDecodeRecipe<T>
```

These are compiler concepts, not necessarily public runtime types.

A structural recipe does not imply nominal trait conformance for T.

A nominal `json.Encode`/`json.Decode` conformance must point to or carry provenance for the corresponding canonical recipe.

## Recipe inputs

A recipe uses canonical facts such as:

- exact target type identity;
- structural type form or nominal data declaration/constructor identity;
- exact applicable variants;
- component identity and type;
- required/optional structural presence;
- generic substitutions;
- constructor defaults;
- resolved JSON metadata;
- selected nested codec evidence;
- construction authority;
- unknown-field policy.

Physical layout offsets are not wire semantics.

## Recipe contents

A product recipe records enough information to lower directly:

- representation kind: scalar/array/object/tagged sum;
- field or coordinate mappings;
- canonical names and decode aliases;
- presence/default rules;
- nested codec dependencies;
- sum tags and payload recipes;
- constructor target;
- generic obligations.

## Directionality

Encode and Decode are separate semantic products and fingerprints.

A decode-only alias change must not invalidate the encoder if emitted representation is unchanged. An encode-only skip rule must not invalidate the decoder.

## Wire fingerprint

Each directional recipe has a stable wire-contract fingerprint derived only from semantically relevant dependencies.

Examples of changes that invalidate Decode:

- field type changes;
- requiredness changes;
- constructor default changes;
- decode alias changes;
- unknown-field policy changes;
- sum representation/tag changes;
- nested decoder fingerprint changes.

Examples that should not invalidate it:

- unrelated method bodies;
- physical field layout changes;
- optimizer decisions;
- documentation edits;
- unrelated conformances.

## Cross-package artifacts

A downstream package must be able to use an exported nominal default JSON capability without source files.

Artifacts therefore publish the necessary conformance and codec implementation/recipe provenance using the normal artifact model.

Structural recipes may be reconstructed from the canonical structural type itself plus imported nested codec evidence; source AST is never downstream codec authority.

## General semantic derivation

The long-term derivation architecture should be reusable beyond JSON:

```text
resolved deriving request
    -> semantic derivation provider
    -> generated conformance
    -> optional semantic recipe
```

JSON should not permanently become another hard-coded source-AST expansion in the parser.

The derivation provider must respect existing Telos rules that attributes cannot themselves originate trait conformance: `@Json` configures the independently authorized deriving request.

## Generic abstract code

At a generic definition with abstract T, structural codec synthesis cannot assume an eventual anonymous shape. The compiler requires either:

- nominal evidence such as `T |= json.Decode`/`json.Encode`; or
- an explicit `json.Decoder<T>`/`json.Encoder<T>` parameter.

At a concrete instantiation/call site, structural Tuple/Record codecs may resolve directly without fabricating trait evidence.

## Runtime reflection

Ordinary static JSON code emits no requirement for runtime Type descriptors, component reflection tables, field metadata maps, or per-instance codec pointers.

Explicit future reflection-based serialization, if provided, is a separate dynamic facility.

## Lowering

The lowering stage turns recipes into ordinary executable code plus narrow scanner/writer primitives.

Known nested codec calls use statically resolved evidence where possible.

The VM should not infer JSON structure from runtime values.

## Specialization policy

Semantic recipe generation, codec compilation, and call-site inlining are distinct decisions.

The compiler may:

- reuse a canonical compiled codec;
- specialize generic codecs for hot exact types;
- inline small codecs;
- retain shared bodies for large/generic compositions.

Full duplication at every call site is not required.

## Optimization contract

JSON-generated code must remain friendly to general Telos optimizations:

- constant propagation of wire names/tags;
- dead metadata elimination;
- closure/call devirtualization;
- escape analysis;
- immutable aggregate scalar replacement;
- stack/register promotion of decode slots;
- removal of final product materialization when it does not escape.

JSON should be an optimization client, not a collection of opaque runtime callbacks.

## IASR target

For:

```telos
data Point {
  x: Int
  y: Int
} deriving json.Decode
```

followed by immediate use of `x` and `y`, the optimizer is permitted to eliminate:

- a heap decoder-state object;
- the logical temporary product;
- the final Point materialization if it does not escape.

The semantic contract observes only immutable values and errors, not allocation identity.

## Compiler-performance requirements

Codec derivation must be measured for:

- cold semantic analysis;
- warm incremental analysis;
- default-codec resolution query count;
- recipe cache reuse;
- downstream invalidation;
- generated IR size;
- specialization count;
- binary size;
- artifact size.

Runtime speed does not justify uncontrolled semantic/codegen expansion.
