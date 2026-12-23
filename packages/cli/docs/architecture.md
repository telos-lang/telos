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

The foundation is `Cli<T>`, not reflection or attributes. Host/process transport supplies argv; the package parses explicit values.

## Distinct products

| Product | Responsibility |
|---|---|
| `CliSchema` | frozen, descriptive, capability-free CLI structure |
| `RawMatches` | schema-assigned raw occurrences with snapshot observation |
| `Decoder<T>` | typed interpretation and aggregate validation |
| `Cli<T>` | executable schema + decoder or typed command group |
| `CliArguments` | ordinary type → `Cli<Self>` contract |
| `CommandCatalog` | validated descriptor-only ATTR001 registration discovery |

## Invariants

1. Parsing is host-independent and accepts explicit `List<String>`.
2. Structural schema errors are rejected when `CliSchema` is constructed.
3. Requiredness is schema metadata, not hidden only in a decoder.
4. Schemas copy mutable input lists; constraint member lists are copied recursively.
5. `RawMatches` does not expose mutable occurrence backing through `values`.
6. Typed defaults remain typed.
7. Constraints use canonical binding keys while diagnostics project user-facing names.
8. Leaf/group construction authority is package-owned; an empty command group is invalid.
9. Manual construction and future compiler derivation share `Cli<T>` semantics.
10. Attributes do not manufacture fields, callables, or conformances.
11. `@command` is registration, not interception, and validates its static command name.
12. `RegistrationTargetIdentity` remains descriptive; this package never treats it as invocation authority.
13. No CLI-specific VM opcode or native parser is required.

## Layering

```text
cli.attributes              @command
      │                        │
      │ passive metadata       │ RegistrationDerive
      ↓                        ↓
future compiler derive    CommandCatalog
      │                        │
      └──────→ CliArguments ←──┘
                  │
                  ↓
       Cli<T> / CliGroupBuilder
                  │
                  ↓
        CliBuilder / Decoder<T>
                  │
                  ↓
       CliSchema / scan / RawMatches
                  │
                  ↓
       ValueParser<T> / CliValue
```

The registration side remains descriptor-only until Telos provides a general checked registration-identity-to-callable bridge.

## Presentation products

Help and completion are projections of the same frozen `CliSchema`; neither owns an independent command model. This keeps requiredness, repeatability, hidden entries, argument ordering, and command names consistent across parsing and tooling.

## Why fixed-arity decoder helpers exist

Telos already has strong callable generics, but manually nesting decoder composition is noisy. Overloaded `decode(...)` (2–8 arguments) and the matching `CliBuilder.build2` … `build8` are library ergonomics only: they do not change the parser model and can later coexist with compiler-generated `CliArguments` implementations.

## Static projection

The semantic planner resolves the trait and attribute imports before
elaboration. The same plan supplies the generated parser and the artifact
command tree. CLI inspection reads that tree without initializing the VM.
Manual builders can use runtime state, so inspection reports no static
schema when the package contains only manual parsers.
