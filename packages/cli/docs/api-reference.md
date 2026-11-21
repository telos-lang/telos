# API reference

## Values

### `CliValue`

```telos
trait CliValue {
  Self.parseCli(_ source: String) -> Result<Self, String>
  Self.cliValueName -> String
}
```

The package supplies conformances for `String`, `Int`, `Float`, and `Bool`.

`cliValue<T>()` turns any `T |= CliValue` into a `ValueParser<T>`, so user-defined scalar/domain types participate in the manual builder without framework changes.

### `ValueParser<T>`

Typed parser for one option/argument token.

Public helpers:

- `cliValue<T>()`
- `stringValue()`
- `intValue()`
- `floatValue()`
- `boolValue()`
- `customValue<T>(metavar, parser)`

## Bindings

- `flag` → `OptionBinding<Bool>`
- `countFlag` → `OptionBinding<Int>`
- `requiredOption<T>` → `OptionBinding<T>`
- `optionalOption<T>` → `OptionBinding<Option<T>>`
- `defaultOption<T>` → `OptionBinding<T>`
- `repeatedOption<T>` → `OptionBinding<List<T>>`
- `argument<T>` → `ArgumentBinding<T>`
- `optionalArgument<T>` → `ArgumentBinding<Option<T>>`
- `rest<T>` → `ArgumentBinding<List<T>>`

Bindings combine erased schema metadata with a typed `Decoder<T>`. Short option spellings are exactly one byte in v1.

## Decoder

```telos
class Decoder<T> {
  run(_ matches: RawMatches) -> Result<T, CliError>
  map<U>(_ transform: (T) -> U) -> Decoder<U>
}
```

The initial fixed-arity composition surface is `decode2` through `decode5`.

## CliBuilder

A mutable construction helper that freezes into immutable `Cli<T>`.

Supported configuration:

- `about`
- `version`
- `option`
- `argument`
- `constraint`
- `build`

## Scanner semantics

Supported:

- `--name value`
- `--name=value`
- `-x value`
- flags and count flags;
- repeatable value options;
- required, optional, and rest positionals;
- `--` option termination;
- built-in `-h` / `--help`;
- built-in `--version`.

Short-option clusters are deliberately not part of the current v1 parser.

## CliOutcome

```telos
data CliOutcome<T> {
  Value(_ value: T)
  Help(_ text: String)
  Version(_ text: String)
}
```

Help and version are successful control outcomes rather than parse failures.

## Constraints

```telos
Requires
Conflicts
AtLeastOne
ExactlyOne
```

Each operates on canonical `Symbol` binding keys.

## Completion

`completionItems(schema)` projects shell-independent static completion entries. Shell script rendering belongs to Archon/tooling rather than this package.
