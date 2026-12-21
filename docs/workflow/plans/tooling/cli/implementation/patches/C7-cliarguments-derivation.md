# C7 — CliArguments derivation authority and product-data derivation

## Objective

Allow explicit compiler-owned derivation of CliArguments while preserving manual library semantics.

## This patch begins with an authority decision

Current accepted derivation machinery recognizes a closed set. telos-ast/src/derivation.rs classifies Init, Enum, Eq, and Hash and rejects unknown names.

ATTR001 separately states that attributes do not manufacture nominal conformance authority.

Therefore implementation must not start by adding a package-name string case to the parser without an accepted ownership model.

## Step 0 — choose derivation architecture

### Recommended direction

Introduce or ratify a standard derivation registry whose requests are resolved by canonical trait identity after syntax parsing.

Desired flow:

~~~text
source deriving request
  -> AST preserves target syntax
  -> semantic name/type resolution
  -> canonical trait identity
  -> compiler-authorized derivation handler
  -> ordinary conformance / generated implementation
~~~

This avoids coupling telos-ast to packages/cli and scales to future standard derivations.

The registry must itself be closed/authorized by the compiler or toolchain. Arbitrary user code must not gain conformance-synthesis power.

### Minimal fallback

If Telos intentionally keeps all derivations language-owned and hardcoded, amend the accepted derivation specification to include CliArguments and define how the canonical cli package identity is resolved.

Do not make this an undocumented implementation exception.

## First implementation slice

Support product data only.

Defer sum/subcommand derivation to C8.

## Metadata input

Consume the existing passive metadata:

~~~text
@flag
@countFlag
@option
@argument
@rest
@flatten
@short
@long
@valueName
@help
@env
@hidden
@defaultValue
~~~

These attributes remain ordinary Attribute values.

## Type-directed mapping

| Component shape | Generated binding |
|---|---|
| @flag x: Bool | flag |
| @countFlag x: Int | countFlag |
| @option x: T | requiredOption<T> |
| @option x: Option<T> | optionalOption<T> |
| @option x: List<T> | repeatedOption<T> |
| @argument x: T | argument<T> |
| @argument x: Option<T> | optionalArgument<T> |
| @rest x: List<T> | rest<T> |
| @flatten x: T | compose nested T |= CliArguments schema/decoder |

@defaultValue<T> changes an otherwise-required scalar option into a typed default option when the value is statically representable.

Do not infer requiredRepeatedOption from List<T> without an explicit rule.

## Value parser discovery

For a scalar T, preferred rule:

~~~text
T |= CliValue
  -> use cliValue<T>()
~~~

If T does not provide CliValue, derivation fails at compile time unless a future explicit parser metadata mechanism is designed.

Do not use runtime reflection or string-based type lookup.

## Generated implementation

The generated result must be semantically equivalent to ordinary Telos source:

~~~telos
impl CliArguments for Config {
  Self.cli -> Cli<Self> {
    CliBuilder("config")
      .option(...)
      .argument(...)
      .build...(using: |...| { Config(...) })
  }
}
~~~

Prefer generated ordinary semantic/lowered code calling package APIs over a new runtime intrinsic.

## Arity problem

Current builder ergonomics stop at fixed arities.

Derivation must not silently cap types at eight components.

Before shipping C7, choose one:

1. add a variadic/pack-based ordinary Telos decoder composition API; recommended long-term;
2. generate nested Decoder.map/tryMap composition;
3. publish an explicit temporary field-count limit with diagnostics.

A compiler-only decoder path is not acceptable.

## Flatten is a separate complexity gate

Flatten must merge one parse domain, not invoke nested Cli.parse independently.

A correct implementation must merge:

- option and positional specs;
- canonical binding identities;
- constraints;
- decoder outputs;
- help/completion metadata;
- collision detection.

If packages/cli lacks schema composition, defer @flatten from the first C7 slice with a precise diagnostic rather than implement double parsing.

## Naming rules

Define deterministic default long-name inference. Preserve source component identity separately from display spelling.

@short, @long, and @valueName override presentation/parser metadata only.

Reject invalid/empty overrides at compile time using the same legality rules as CliSchema.

## Required diagnostics

Dedicated diagnostics should cover:

- @flag on non-Bool;
- @countFlag on non-Int;
- @rest on non-List;
- unsupported scalar parser type;
- multiple CLI role attributes on one component;
- duplicate long/short spelling;
- multiple rest components;
- invalid positional ordering;
- incompatible @defaultValue type;
- @flatten without CliArguments evidence;
- flatten collisions;
- unsupported generic/refined product shape.

Point at the component or attribute span, not only the enclosing declaration.

## Differential verification

For every supported shape construct both manual and derived versions and compare:

- schema;
- help;
- completion metadata;
- successful parsed value;
- parse error category;
- default behavior;
- hidden behavior;
- long/short/valueName overrides;
- generic instantiations where supported.

## Forbidden shortcuts

- ATTR001 hook that fabricates nominal evidence;
- runtime reflection field assignment;
- compiler-only scanner/decoder;
- silent arity truncation;
- package-name matching without canonical identity authority.

## Exit criteria

Derivation authority is accepted, product-data derivation produces ordinary CliArguments semantics, manual/derived differential tests pass, and unsupported cases fail at compile time with source-ranged diagnostics.


## C7 revision clarification — exact compiler ownership direction

### Do not extend `Derivation::classify` by package-name string as the final architecture

`telos-ast/src/derivation.rs` currently owns a closed syntax-level classifier for `Init`, `Enum`, `Eq`, and `Hash`, and `expand_trait_derivations` rejects unknown names. That is acceptable for language-owned built-ins, but it is the wrong permanent dependency direction for a package-owned `CliArguments` trait.

The recommended migration is:

~~~text
parser
  preserves DerivationSyntax
       |
       v
semantic name/type resolution
  resolves derivation target
       |
       v
canonical trait identity
       |
       v
compiler-authorized standard-derivation registry
       |
       v
generated ordinary conformance/implementation
~~~

The registry is compiler/toolchain-owned and closed to arbitrary user code. This preserves nominal-conformance authority without making `telos-ast` depend on `packages/cli` spellings.

### Migration requirement

If unknown-derivation rejection moves out of the AST expansion pass, audit all syntax tests and all downstream users of `DerivationSyntax`. Do not accidentally make misspelled derivations silently survive to code generation. The semantic phase must issue an equally precise unknown-derivation diagnostic after canonical resolution fails.

### Canonical package references

The derivation handler should resolve the canonical cli dependency and its exported `CliArguments`, `CliBuilder`, binding factories, `cliValue`, and decoder APIs through semantic/package identity. It must not emit unresolved source-name strings and hope ordinary lookup finds a similarly named user declaration.

### Product-data first slice

For the first implementation slice, consume the checked logical data-component list plus passive attribute products, generate one ordinary `CliArguments` conformance, and generate a class-side `Self.cli` implementation equivalent to hand-written source.

`@flatten` remains gated until one parse-domain schema/decoder composition API exists. Reject it precisely in the first slice rather than parsing argv twice.

### Arity strategy is a prerequisite, not cleanup

The existing builder convenience surface is fixed-arity. Before deriving arbitrary product data, choose and test an ordinary-library strategy for more than eight components. Preferred order:

1. efficient variadic/pack decoder composition if current type-system cost is acceptable;
2. generated nesting of ordinary `Decoder.map`/composition;
3. explicit temporary derivation arity limit with a compile-time diagnostic.

A compiler-private decoder is not acceptable because it would make manual and derived CLI semantics diverge.
