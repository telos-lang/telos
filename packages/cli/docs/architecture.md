# Architecture

## Semantic core

```text
List<String>
    ↓
scanner + CliSchema
    ↓
RawMatches
    ↓
Decoder<T>
    ↓
T
```

The public foundation is `Cli<T>`, not reflection or attributes.

## Four distinct products

| Product | Responsibility |
|---|---|
| `CliSchema` | descriptive, capability-free CLI structure |
| `Cli<T>` | executable typed parser |
| `CliArguments` | ordinary type → `Cli<Self>` contract |
| `CommandCatalog` | descriptor-only ATTR001 command registration discovery |

## Invariants

1. Parsing is host-independent and accepts explicit `List<String>`.
2. Schema validation happens before normal parsing.
3. Typed defaults remain typed.
4. Constraints refer to canonical binding keys, not aliases/spellings.
5. Manual construction and future compiler derivation share the same `Cli<T>` semantics.
6. Attributes do not manufacture fields, callables, or trait conformances.
7. `@command` is registration, not runtime interception.
8. `RegistrationTargetIdentity` remains descriptive; the package does not reinterpret it as invocation authority.
9. No native CLI parser or CLI-specific VM opcode is required.

## Layering

```text
cli.attributes / @command
           ↓
CliArguments / CommandCatalog
           ↓
Cli<T> / CliBuilder / Decoder<T>
           ↓
CliSchema / scan / RawMatches
           ↓
ValueParser<T> / CliValue
```

Dependencies flow downward only.
