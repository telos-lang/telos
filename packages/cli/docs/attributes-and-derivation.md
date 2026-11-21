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

These attributes intentionally have no privileged hook implementations. They are typed declaration metadata for a compiler-owned `CliArguments` derivation.

## Derivation contract

```telos
trait CliArguments {
  Self.cli -> Cli<Self>
}
```

A manual implementation is always valid. A future compiler derivation must produce behavior equivalent to such an implementation.

The expected type-directed mapping is:

| Component | CLI interpretation |
|---|---|
| `@flag x: Bool` | presence flag |
| `@countFlag x: Int` | occurrence counter |
| `@option x: T` | required value |
| `@option x: Option<T>` | optional value |
| `@option x: List<T>` | repeated value |
| `@argument x: T` | required positional |
| `@argument x: Option<T>` | optional positional |
| `@rest x: List<T>` | trailing remainder |
| `@flatten x: T` | merge `T |= CliArguments` |

The package does not itself create this conformance because ATTR001 correctly does not grant attributes arbitrary conformance-generation authority.

## Typed defaults

`@defaultValue<T>(value)` retains the actual value type. Defaults are not stringly typed.

## Environment fallback

`@env(name)` reserves metadata for compiler/library integration with the read-only `System.env` surface. Core parsing remains explicit and host-independent.
