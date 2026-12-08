# Scanner, writer, Raw, and runtime execution

**Status:** Draft normative proposal

## One syntax kernel

Dynamic parsing, typed decoding, and Raw validation share one strict JSON syntax kernel.

There must not be three independently specified parsers.

Conceptually:

```text
input String/Bytes
       |
       v
 strict scanner
   /   |   \
  /    |    \
Value Decoder<T> Raw
```

The branches differ in materialization, not JSON grammar.

## Scanner capabilities

The scanner needs direct operations equivalent to:

- inspect next JSON kind;
- consume null and booleans;
- decode String;
- scan exact Number;
- begin/end Array;
- begin/end Object;
- return decoded object member name;
- skip-and-validate one complete value;
- assert end of top-level document.

This is a semantic interface, not a commitment to a public scanner type.

## Dedicated hot path

The production scanner is not required to express every token through generic parser combinators. JSON typed decoding needs low-overhead structural operations and should avoid closure/rule allocations on its hot path.

The generic parse package may still provide a reference parser or test oracle.

## Direct typed decode

For a statically known product, decoding tracks field slots and presence state without constructing `json.Object`.

Example logical state:

```text
id_slot
name_slot
active_slot
seen_bits
```

When a field is recognized, its target decoder runs directly.

Construction occurs only after the complete object is validated and every required component has a legal value.

## Known-key dispatch

Declared wire names are compiler-known constants. Runtime implementation may choose:

- direct length/byte comparisons;
- trie/switch;
- perfect hash;
- generated lookup table;
- other specialized strategy.

The public codec contract does not require general-purpose Map lookup for known product fields.

## Unknown member skipping

Ignore mode uses a `skipValueAndValidate`-style operation. It must account for:

- nested depth;
- String validity;
- number validity;
- duplicate names within skipped objects;
- resource limits.

No dynamic subtree is built.

## Duplicate tracking

Known-field seen bits are insufficient because duplicate unknown names must also be rejected.

Each object scope therefore has a duplicate-name strategy that covers every decoded member name. The representation may use a small inline fingerprint set and spill for larger objects, but collision handling must preserve exact String equality semantics.

## String construction

String decoding should avoid temporary intermediate Strings where practical.

An unescaped input String can take a fast path. Escaped input decodes directly into its final Telos String buffer where ownership permits.

The semantic contract does not require a particular allocation strategy.

## Dynamic container construction

`json.Array` and `json.Object` are immutable published values even if the parser uses private mutable builders internally. The construction path must not expose a partially built container or retain caller-visible aliases to mutable backing storage.

The dynamic parser therefore follows the same all-or-nothing value-publication principle as typed product decoding: parse/build privately, then publish the completed JSON value.

## Raw

`json.Raw` stores one validated JSON source value as logically immutable source octets and supports direct re-emission without parsing into `json.Value`.

A typed product component of type Raw may capture the exact source representation of the nested JSON value after validating it. If mutable `Bytes` storage is used internally, the captured bytes are privately owned/copy-isolated and never exposed as mutable backing.

Raw construction is always validated through public APIs.

## Direct encode

Typed encoding writes directly from T to the output sink.

It does not build `json.Value` first.

The String-returning convenience operation may allocate an output buffer. `json.write` writes directly into the provided sink.

## Dynamic stringify

`json.stringify(json.Value)` traverses the dynamic tree and emits strict JSON. Member order may follow Object encounter/insertion order for deterministic presentation.

Canonicalization standards are separate APIs.

## Native/SIMD acceleration

The scanner/writer may later use native intrinsics for:

- UTF-8 validation;
- structural-character scanning;
- quote/backslash detection;
- whitespace skipping;
- numeric scanning;
- bulk escape emission.

Such acceleration cannot alter the semantic behavior of pure-Telos/const execution.
