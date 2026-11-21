# Attributes and derivation

## Passive metadata

`cli.attributes` defines ordinary ATTR001 attributes:

```text
@flag
@countFlag
@option
@argument
@rest
@flatten
@short(...)
@long(...)
@valueName(...)
@help(...)
@env(...)
@hidden
@defaultValue(...)
```

These are typed declaration metadata. They intentionally implement `Attribute` only; they do not receive privileged authority to synthesize fields or conformances.

## Derivation contract

```telos
trait CliArguments {
  Self.cli -> Cli<Self>
}
```

A manual implementation is always valid. A future compiler-owned derivation must synthesize behavior equivalent to an ordinary implementation of this trait and must use the same `CliSchema` / `Decoder<T>` semantics.

Expected type-directed interpretation:

| Component | CLI interpretation |
|---|---|
| `@flag x: Bool` | presence flag |
| `@countFlag x: Int` | repeat-count flag |
| `@option x: T` | required scalar value |
| `@option x: Option<T>` | optional scalar value |
| `@option x: List<T>` | repeated values |
| `@argument x: T` | required positional |
| `@argument x: Option<T>` | optional positional |
| `@rest x: List<T>` | trailing positional remainder |
| `@flatten x: T` | merge nested `T |= CliArguments` schema |

The current library additionally has `requiredRepeatedOption` for manual schemas. A compiler derivation needs an explicit rule before inferring non-empty repeated options; ordinary `@option x: List<T>` should not silently change cardinality.

## Typed defaults

`@defaultValue<T>(value)` retains the static value type. Defaults are not reparsed from display strings. Manual construction has the same property through `defaultOption(..., defaultValue)`.

## Naming metadata

`@short`, `@long`, and `@valueName` override presentation/parser metadata. Manual bindings retain canonical `Symbol` keys separately from user-facing spellings, which is also the required model for compiler derivation.

## Environment fallback

`@env(name)` is reserved typed metadata for integration with the general read-only environment surface. The core scanner remains deterministic over explicit argv and does not read process state.

## Compiler ownership

The package does not implement `deriving CliArguments` itself. That is deliberate: ATTR001 does not grant an attribute arbitrary authority to create a conformance. The compiler should consume these passive attributes when implementing the derivation and produce ordinary library values.
