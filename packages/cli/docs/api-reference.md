# API reference

## Values

### `CliValue`

```telos
trait CliValue {
  Self.parseCli(_ source: String) -> Result<Self, String>
  Self.cliValueName -> String
}
```

Built-in conformances exist for `String`, `Int`, `Float`, and `Bool`. `cliValue<T>()` adapts any conformance to `ValueParser<T>`.

### `ValueParser<T>`

A typed parser for one argv token.

Composition:

- `map<U>(metavar, using:)`
- `tryMap<U>(metavar, using:)`
- `validated(message, using:)`

Factories:

- `cliValue<T>()`
- `choiceValue(choices)`
- `stringValue()`, `intValue()`, `floatValue()`, `boolValue()`
- `customValue<T>(metavar, parser)`

`choiceValue` snapshots and validates its choice set and rejects duplicate choices.

## Raw matches

`RawMatches` is root-exported because it is part of the public `Decoder<T>` callback contract. Its `values(key)` operation returns a snapshot; a decoder cannot mutate the scanner's backing occurrences through an observed list.

## Bindings

| Constructor | Result |
|---|---|
| `flag` | `OptionBinding<Bool>` |
| `countFlag` | `OptionBinding<Int>` |
| `requiredOption<T>` | `OptionBinding<T>` |
| `optionalOption<T>` | `OptionBinding<Option<T>>` |
| `defaultOption<T>` | `OptionBinding<T>` |
| `repeatedOption<T>` | `OptionBinding<List<T>>` |
| `requiredRepeatedOption<T>` | required `OptionBinding<List<T>>` |
| `argument<T>` | `ArgumentBinding<T>` |
| `optionalArgument<T>` | `ArgumentBinding<Option<T>>` |
| `rest<T>` | `ArgumentBinding<List<T>>` |

`OptionBinding<T>` exposes `key`, `longName`, `shortName`, `decoder`, and `spec`. `ArgumentBinding<T>` exposes `key`, `name`, `decoder`, and `spec`.

Value-taking options require a non-empty metavar. Flag specs must not carry one. Short spellings are exactly one byte.

## Decoder

`Decoder<T>` exposes `run`, `map`, `tryMap`, and aggregate `validated`. `constantDecoder` supports commands without parsed fields.

Fixed-arity typed composition is available through overloaded `decode(...)` (2–8 arguments).

## Builders

`CliBuilder` supports:

- `about`, `version`;
- `option`, `argument`;
- raw `constraint`;
- `requires`, `conflicts`, `atLeastOne`, `atMostOne`, `exactlyOne`, `allOrNone`;
- `build`, `buildValue`, and `build2` … `build8`.

`CliGroupBuilder<T>` supports `about`, `version`, `command`, and `build`. Empty command groups are rejected.

Direct `Cli<T>` construction is package-owned so callers cannot create contradictory leaf/group states.

## Scanner semantics

Supported forms include:

- `--name value`
- `--name=value`
- `-x value`
- `-xVALUE`
- `-x=VALUE`
- clustered flags such as `-vvv`
- mixed short clusters such as `-vp8080`
- `--` option termination
- built-in `-h` / `--help`
- built-in `--version` only when the schema declares a non-empty version; otherwise `--version` may be defined as an ordinary application option

Required options and required positional arguments are schema facts and are checked before decoder execution.

## Constraints

`CliConstraint` supports:

```text
Requires
Conflicts
AtLeastOne
AtMostOne
ExactlyOne
AllOrNone
```

Constraints use canonical `Symbol` keys; diagnostics project those keys back to user-facing option/argument names. Group member lists are deep-copied into a frozen `CliSchema`.

## Help and completion

Help is a deterministic projection of `CliSchema`. Required options are explicit in usage and option metadata; repeatable/optional annotations are retained.

`completionItems(schema)` emits shell-independent entries for options, positional arguments, and subcommands with required/repeatable metadata.

`Cli.help` and `Cli.completions` provide root-path convenience projections.

## Command catalog

`CommandCatalog` validates and copies descriptors on every construction path and indexes them by name. Observation includes:

- `size`
- `contains(name)`
- `descriptor(named:)`
- `names`
- `descriptors`

The catalog deliberately cannot execute its `RegistrationTargetIdentity` values.

## Environment-aware decoding

`Decoder<T>(envAware: run)` accepts a function of type
`(RawMatches, (String) -> Option<String>) -> Result<T, CliError>`.
Pass the lookup through `runWithEnv(matches, env: lookup)` when composing
decoders. `run(matches)` supplies an empty lookup.

`repeatedOption` and `requiredRepeatedOption` use the same element parser
for command-line values and environment values. With `.env("TAGS")` alone,
`a,b` is one value. Adding `.envDelimiter(",")` yields two values.
