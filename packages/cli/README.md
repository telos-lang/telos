# cli

Typed command-line construction for Telos.

`cli` keeps parsing and application values statically typed while leaving process and terminal concerns outside the package. Its semantic foundation is `Cli<T>`: a frozen `CliSchema` plus a `Decoder<T>`.

## Manual builder

```telos
from cli import (
  CliBuilder,
  CliOutcome,
  argument,
  defaultOption,
  decode3,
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
    .build(
      decode3(
        release.decoder,
        jobs.decoder,
        package.decoder,
        using: |releaseValue, jobCount, packageName| {
          BuildOptions(releaseValue, jobCount, packageName)
        },
      )
    )
```

Successful parsing yields `BuildOptions`, not a string-keyed match bag.

## Subcommands

Map leaf result types into a common sum and group them:

```telos
data Action {
  Build(_ options: BuildOptions)
  Test(_ options: TestOptions)
}

let app = group<Action>(
  "tool",
  "Project tooling",
  [
    buildCli.map(|value| { Action::Build(value) }),
    testCli.map(|value| { Action::Test(value) }),
  ],
)
```

## ATTR001 integration

The package exposes:

- `CliArguments`: ordinary type-to-parser contract;
- passive metadata under `cli.attributes`;
- `@command`: typed ATTR001 registration for unary `Unit` handlers;
- `CommandCatalog`: descriptor-only command registration discovery.

Compiler-owned `deriving CliArguments`, argv transport, executable registration binding, artifact schema projection, and Archon integration are external integration work. The package does not fake those capabilities.

See `docs/` for architecture and reference details.
