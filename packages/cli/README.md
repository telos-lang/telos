# cli

Typed command-line construction for Telos.

`cli` separates a descriptive, frozen `CliSchema` from typed decoding. The result of a successful parse is an application value `T`, not a string-keyed match bag.

## Manual builder

```telos
from cli import (
  CliBuilder,
  argument,
  defaultOption,
  flag,
  intValue,
  stringValue,
)

data BuildOptions(
  release: Bool,
  jobs: Int,
  package: String,
)

let release =
  flag(#release, "release")
    .short("r")
    .help("Build optimized artifacts")

let jobs =
  defaultOption(#jobs, "jobs", intValue(), 4)
    .short("j")
    .valueName("N")

let package =
  argument(#package, "PACKAGE", stringValue())

let cli =
  CliBuilder("build")
    .about("Build a package")
    .option(release)
    .option(jobs)
    .argument(package)
    .build3(
      release.decoder,
      jobs.decoder,
      package.decoder,
      using: |releaseValue, jobCount, packageName| {
        BuildOptions(releaseValue, jobCount, packageName)
      },
    )
```

Bindings expose their canonical `.key`, so constraints do not need a second copy of those symbols:

```telos
let json = flag(#json, "json")
let yaml = flag(#yaml, "yaml")

let cli =
  CliBuilder("render")
    .option(json)
    .option(yaml)
    .exactlyOne([json.key, yaml.key])
    .buildValue(())
```

## Parsing surface

The scanner supports long options, `--name=value`, short options, clustered flags such as `-vvv`, attached short values such as `-p8080` / `-p=8080`, required/repeated options, required/optional/rest positionals, and `--` termination.

`ValueParser<T>` supports `map`, `tryMap`, and `validated`; `choiceValue` covers small closed textual choices, while `CliValue` is the extension point for domain types.

## Subcommands

Map leaf result types into a common sum and group them, or incrementally build a group with `CliGroupBuilder<T>`.

```telos
data Action {
  Build(_ options: BuildOptions)
  Test(_ options: TestOptions)
}

let app =
  CliGroupBuilder<Action>("tool")
    .about("Project tooling")
    .command(buildCli.map(|value| { Action::Build(value) }))
    .command(testCli.map(|value| { Action::Test(value) }))
    .build
```

Command groups must contain at least one child; this keeps schema-only help/completion projections unambiguous.

## ATTR001 integration

The package exposes:

- `CliArguments`: ordinary type-to-parser contract;
- passive metadata under `cli.attributes`;
- `@command`: typed ATTR001 registration for unary `Unit` handlers;
- `CommandCatalog`: validated, indexed, descriptor-only command discovery.

`@command` rejects malformed static command names during registration. `RegistrationTargetIdentity` remains descriptive and capability-free.

Compiler-owned `deriving CliArguments`, argv transport, executable registration binding, artifact schema projection, and Archon integration remain external toolchain work.

See `docs/` for architecture and reference details.
