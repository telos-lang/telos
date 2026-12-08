# Proper type unions and codec ambiguity

**Status:** Draft normative proposal

## Purpose

Telos has semantic proper-type unions. JSON codec resolution must define when a union can be decoded or encoded without introducing order-dependent trial parsing.

This rule also governs `json.Nullable<T>`, because that alias is `T | json.Null`.

## Principle

A default codec for a union exists only when branch selection is statically deterministic for the relevant direction.

The decoder must not implement a general union as “try A, then B, then take the first success”.

## Wire-domain summary

The compiler associates each default decoder with a conservative accepted JSON wire domain. At minimum the analysis distinguishes:

- null;
- boolean;
- string;
- number;
- array;
- object.

It may refine domains further when exact static facts are available, for example exact String literals, known tagged-sum discriminator values, or other proven disjoint constraints.

The analysis is conservative: failure to prove disjointness means no default union decoder, not runtime guesswork.

## Disjoint unions

Examples with naturally disjoint JSON kinds can receive default union codecs:

```telos
String | Int
Bool | String
json.Null | Int
TupleType | String
ObjectRecord | List<Int>
```

The JSON token kind selects one branch without speculative decoding.

## Overlapping numeric unions

`Int | Float` does not receive a default decoder.

The accepted JSON languages overlap because integral JSON numbers are valid targets for both Int and Float.

The programmer must choose an explicit representation or custom decoder if such a union is required.

## Object/object and array/array unions

Two object-shaped or two array-shaped alternatives are not assumed disjoint merely because their Telos types differ.

A future refinement may prove disjointness from exact required tags/literals. Until such proof exists, an explicit tagged sum or custom codec is preferred.

## Nullable

`json.Nullable<T>` is:

```telos
T | json.Null
```

A default decoder exists when T's accepted wire domain excludes JSON null.

Examples:

- `json.Nullable<String>`: valid default codec;
- `json.Nullable<Int>`: valid default codec;
- `json.Nullable<json.Value>`: no default codec, because `json.Value` already accepts JSON null;
- `json.Nullable<json.Null>`: union normalization reduces to `json.Null`.

This prevents two valid target branches for one JSON atom.

## Encoding unions

Default union encoding also requires deterministic branch selection.

For disjoint semantic alternatives, the exact runtime value/type state selects one codec.

If a value can inhabit more than one surviving union branch with different wire representations, default encode resolution fails unless type normalization removes the redundant branch or the codec analysis proves both branches emit the same contract.

The encoder must not select a branch by source union operand order.

## Union normalization

Codec resolution operates on canonical semantic union identity after ordinary Telos union normalization, including commutativity, associativity, idempotence, Never identity, Any absorption, and subtype absorption.

Source operand order is retained only for diagnostics where useful; it has no codec precedence.

## Relation to nominal sums

A nominal closed sum is preferred when alternatives are part of a durable protocol and require stable explicit case identity.

Proper unions are appropriate for genuinely structural/disjoint wire alternatives. Nominal sums use the tagged representation rules in `04-sums-and-variants.md`.

## Diagnostics

A rejected ambiguous union should name the overlapping wire domain:

```text
json.decode.ambiguous-union

Cannot derive a default JSON decoder for:

    Int | Float

Both alternatives accept JSON number values.

Use an explicit codec or a tagged nominal sum.
```

The diagnostic should identify narrower overlapping branches where possible rather than reporting only that the union is unsupported.
