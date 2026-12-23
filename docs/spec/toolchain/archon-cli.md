# `archon` Command-Line Interface

**Status:** Proposed consolidated specification

`archon` is the project/package/toolchain orchestrator for Telos.

The command surface is organized around one rule:

> **Archon resolves project intent into exact authority before Telos is invoked.**

Archon owns project discovery, dependency solving, toolchain selection, target selection, registry/cache policy, publication, and operational diagnostics.

---

## Global invocation

Conceptually:

```bash
archon [GLOBAL OPTIONS] <COMMAND> [COMMAND OPTIONS]
```

The stable proxy may also consume a leading toolchain selector:

```bash
archon +stable build
archon +nightly test
archon +0.4.0 check
```

The `+selector` is resolved by the proxy and removed before the selected Archon driver parses command arguments.

---

## Global options

Common project-oriented commands support:

```text
--manifest-path <FILE>
--target-dir <DIR>
--registry <DIR>
--locked
--offline
--color auto|always|never
--plain
--diagnostic-format text|json
```

Development/advanced explicit toolchain path override remains available:

```text
--toolchain <DIR>
```

Normal toolchain selection operates through the proxy, channel, and default system.

Machine-readable administrative commands support:

```text
--format text|json
```

alongside `--json` where applicable.

---

## Package creation and initialization

Package scaffolding commands create or initialize valid Telos module worlds.
They do not require a toolchain (`universe.telosc`).

### `archon new`

```bash
archon new <path>
archon new <path> --bin
archon new <path> --lib
archon new <path> --name custom-name
archon new <path> --namespace custom_ns
archon new <path> --no-git
```

Creates a new Telos package at `<path>`.

Options:
- `--bin`: Scaffolds an executable package with `[[bin]]` in `Archon.toml`, `src/.telos`, and `src/main.telos` (default).
- `--lib`: Scaffolds a library package with `[lib]` in `Archon.toml`, `src/.telos`, `src/lib.telos`, `tests/.telos`, and `tests/smoke.telos`.
- `--name <name>`: Explicit package name (defaults to directory basename).
- `--namespace <namespace>`: Canonical module namespace in snake_case (defaults to normalized package name).
- `--git` / `--no-git`: Initializes a git repository (default true when git is available).
  Writes a `.gitignore` ignoring the local cache and generated root (`/.telos/`).

Fails if `<path>` exists and is not empty.

### `archon init`

```bash
archon init
archon init [path]
archon init --lib
archon init --bin
```

Initializes an existing directory in place without overwriting user files.

Rules:
- Infers `--bin` if `src/main.telos` or `main.telos` exists.
- Infers `--lib` if `src/lib.telos`, `lib.telos`, or `src/<namespace>.telos` exists.
- If neither exists, defaults to binary package.
- Creates `src/.telos` if missing.
- Appends `/.telos/` to an existing `.gitignore` or creates one if absent.
- Refuses to run if `Archon.toml` already exists (`ARCHON-PROJECT-ALREADY-EXISTS`).

---

## Build commands

### `archon check`

```bash
archon check
archon check --bin server
archon check --test parser
archon check --example basic
archon check --bench throughput
```

Semantically checks the selected package/overlay.

`check` may persist workspace incremental state but need not freeze a canonical package `.telosc`.

### `archon build`

```bash
archon build
archon build --bin server
archon build --test parser
archon build --example basic
archon build --bench throughput
```

Produces requested durable build products through normal build/cache machinery.

### `archon run`

```bash
archon run
archon run --bin server
archon run --example basic
archon run -- arg1 arg2
```

Resolves one runnable target, builds if necessary, then executes the target with trailing arguments.

Target selection rules:
- If a package defines exactly one binary, it runs automatically.
- If multiple binaries exist, the binary matching `default-run` or specified by `--bin <NAME>` runs.
- Examples run when specified via `--example <NAME>`.
- Packages with only a `[lib]` target fail with an explicit diagnostic.

### `archon test`

```bash
archon test
archon test parser
archon test --test parser
archon test --filter lexer
archon test --lane source
```

Owns:
- Test overlay selection (`--test <name>`)
- Target filtering: positional `[filter]` or `--filter <pattern>` matching test identifiers
- Lane selection with `--lane runtime`, `--lane source`, or `--lane all` (default) in standalone packages and workspaces
- Build orchestration, test execution, and result reporting

### `archon bench`

```bash
archon bench
archon bench --bench throughput
```

Owns benchmark orchestration and reporting.

---

## Package publication

### `archon publish`

```bash
archon publish
archon publish --registry local
archon publish --dry-run
```

Publishes the current package to a registry.

Initial default:

```text
local
```

Dry-run prepares/verifies the candidate and shows source/release authority without registry mutation.

Publication does not silently edit the package version.

Path-dependency publication failures are explicit.

---

## Registry administration

### `archon registry list`

Lists configured registries.

Initial output contains:

```text
local
```

### `archon registry show <REGISTRY>`

Shows:

```text
registry id
backend kind
storage/path
schema
health summary
```

### `archon registry path <REGISTRY>`

For local filesystem backends, prints resolved root.

### `archon registry verify <REGISTRY>`

```bash
archon registry verify local
archon registry verify local --full
```

Quick mode validates metadata/index structure.

Full mode verifies immutable source authority.

Registry verification is read-only unless a separate repair command is explicitly invoked.

---

## Package registry inspection

### `archon package list`

```bash
archon package list
archon package list --registry local
```

Lists published packages/releases.

### `archon package show`

```bash
archon package show slotmap
archon package show slotmap@0.1.1
```

Shows immutable release authority, dependency requirements, source digest, and registry origin.

It does not show arbitrary path checkouts as registry releases.

---

## Toolchain administration

### `archon toolchain list`

Lists exact installed versions and channel references.

### `archon toolchain show <SELECTOR>`

Shows:

```text
requested selector
exact version
host
generation digest
compatibility digest
Universe digest
component paths/digests
provenance
```

### `archon toolchain which`

Shows the exact generation selected in the current invocation context.

### `archon toolchain which --explain`

Shows selector precedence and why the generation won.

### `archon toolchain channel list`

Lists channel → exact version mappings.

### `archon toolchain channel set`

```bash
archon toolchain channel set stable 0.4.0
archon toolchain channel set nightly 0.5.0-nightly.20261025.ra563731a
```

Moves only selector metadata.

### `archon toolchain default`

```bash
archon toolchain default
archon toolchain default stable
archon toolchain default nightly
archon toolchain default 0.4.0
```

Reads/sets the user default selector.

### `archon toolchain verify <SELECTOR>`

Validates installed generation manifest/components/Universe/compatibility.

### `archon toolchain uninstall <EXACT>`

Removes one exact installed generation after reference checks.

Normal uninstall accepts an exact version, not an ambiguous moving channel.

---

## Host/path diagnostics

### `archon paths`

Shows resolved:

```text
project .telos
bin
config
data
state
cache
toolchains
registries
```

Structured output SHOULD be supported.

This command must not need to create absent directories merely to report them.

---

## `archon doctor`

Performs non-destructive environment/toolchain/registry/cache/workspace health checks.

Checks include:

```text
proxy installation/PATH
host paths
default/channel integrity
selected toolchain integrity
Universe validity
registry health
cache accessibility
project manifest/lock relationship
workspace generated-state health
```

Doctor distinguishes:

```text
OK
warning
error
```

and gives actionable diagnostics.

It MUST NOT silently repair durable authority.

---

## Cache commands

### `archon cache path`

Shows the resolved global cache root.

### `archon cache stats`

Reports counts/bytes by object class where available.

### `archon cache verify`

Checks content-addressed object integrity and indexes.

### `archon cache clean`

Deletes reconstructable global cache state.

It MUST NOT delete:

```text
toolchains
registry releases
project source
Archon.lock
```

A future `gc` may retain referenced/recent objects according to policy.

---

## Build explainability

### `archon explain build`

Reports why package products are:

```text
reused
recompiled
invalidated
missing
corrupt
incompatible
```

Example conceptual output:

```text
slotmap@0.1.1
  disposition: recompiled
  reason: source changed

keys@0.1.0
  disposition: reused artifact
  build key: ...
  artifact: blake3:...
```

Fine-grained sessions may additionally report:

```text
modules reused/changed/added/retired
queries reused/invalidated/recomputed
```

Explain output is generated from typed build decisions, not log scraping.

---

## Lockfile operating modes

Normal commands should support explicit policy similar to:

```text
normal
locked
frozen/offline
```

Exact spelling may be:

```bash
--locked
--offline
--frozen
```

Semantics:

### Normal

May update `Archon.lock` when resolution policy requires and command permits.

### `--locked`

Must not change lockfile.

If current manifest/registry state requires a lock update, fail.

### `--offline`

Must not perform network access.

For the local-only initial system this mostly constrains future remote transports.

### `--frozen`

Equivalent to strongest reproducibility policy:

```text
locked + offline + no implicit mutation of resolution authority
```

The initial local-only implementation may stage these flags before networking exists, but semantics should be reserved consistently.

---

## Dependency and lockfile management

Package dependency commands modify `Archon.toml` and synchronize `Archon.lock`.
Mutations preserve existing formatting, table ordering, and comments.
All edits acquire an advisory lock on `.telos/lock` and commit atomically.

### `archon add`

```bash
archon add <spec>...
archon add math
archon add math@^0.2.0
archon add util --path ../util
archon add helper --rename my_helper
archon add test-helpers --dev
archon add math --registry /path/to/registry
archon add math --offline
```

Adds one or more dependencies to `[dependencies]` or `[dev-dependencies]`.

Behavior:
- Supports shorthand spec (`name`, `name@req`, or explicit flags `--path`, `--rename`).
- Resolves the highest compatible version from the configured registry when version is omitted.
- Validates that adding the dependency preserves a valid acyclic graph.
- Rolls back `Archon.toml` on resolution or graph validation failure.
- Synchronizes `Archon.lock` with selected versions, sources, and checksums.

### `archon remove`

```bash
archon remove <dep>...
archon remove helper --dev
archon rm helper
```

Removes one or more dependencies from `[dependencies]` or `[dev-dependencies]`.
`archon rm` is an alias for `archon remove`.

Behavior:
- Removes the declared dependency and strips empty sections if no dependencies remain.
- Re-resolves and updates `Archon.lock`.
- Removes `Archon.lock` if zero dependencies remain in the package.
- Fails with `ARCHON-DEP-NOT-DECLARED` if the dependency is not declared in the manifest.
- Detects if an argument is a transitive-only dependency and emits `ARCHON-DEP-NOT-DIRECT`.

### `archon fetch`

```bash
archon fetch
archon fetch --locked
archon fetch --offline
archon fetch --registry /path/to/registry
```

Resolves the dependency graph and materializes all package archives into the package cache (`.telos/registry/src/`) without compiling targets.

Operating flags:
- `--locked`: Requires `Archon.lock` to exist and match `Archon.toml` exactly.
- `--offline`: Fails with `ARCHON-RESOLVE-OFFLINE-MISS` if any package is not present in local cache.

### `archon update`

```bash
archon update
archon update -p math
archon update --offline
archon update --registry /path/to/registry
```

Re-resolves dependencies against the registry, selecting the newest versions satisfying manifest requirements and rewriting `Archon.lock`.
Specifying `-p <package>` restricts the update to the selected package while keeping other locked versions intact.

---

## Project and graph inspection

Graph inspection commands query the static project graph and resolved dependencies without invoking a compiler or toolchain.

### `archon tree`

```bash
archon tree
archon tree --depth 1
archon tree --no-dev
archon tree --invert math
archon tree --format json
```

Visualizes the dependency hierarchy:
- Text output renders using standard tree connectors (`├──`, `└──`, `│   `).
- Cyclic or repeated dependencies are marked with `(*)`.
- `--no-dev`: Excludes development dependencies from the tree.
- `--duplicates` (or `-D`): Repeats already-visited subtrees instead of collapsing them.
- `--depth <N>` (or `-d <N>`): Limits traversal depth.
- `--invert <package>` (or `-i <package>`): Inverts the tree to show packages that depend on `<package>`.
- `--format json`: Emits machine-readable tree structure.

### `archon info`

```bash
archon info
archon info --format json
archon info --json
```

Displays package identity, manifest path, target definitions, and direct dependencies in human-readable or JSON format.

### `archon metadata`

```bash
archon metadata
archon metadata --format-version 1
archon metadata --no-deps
```

Emits complete machine-readable JSON metadata describing package targets, dependencies, and workspace structure for editor and IDE integration.

---

## Output discipline

Command result data:

```text
stdout
```

Diagnostics:

```text
stderr
```

Structured diagnostic output follows
[`diagnostics-and-output.md`](diagnostics-and-output.md). The V1 diagnostic
schema is `telos.diagnostic/v1` NDJSON; success reports such as paths, cache
statistics, or registry verification may define their own versioned schemas.

Program/test output may have command-specific routing, but must remain distinguishable from Archon diagnostics.

JSON mode:

```text
no ANSI
stable schema/version
one unambiguous primary data stream
```

Do not interleave human diagnostics into JSON stdout.

---

## Color/plain behavior

Archon and Telos should converge on:

```text
--color auto|always|never
--plain
NO_COLOR
```

Rendering uses the common diagnostics substrate.

`--plain` selects ASCII/no decorative terminal assumptions while preserving semantic content.

---

## Exit semantics

General categories:

```text
0   success
2   CLI usage/parsing error where Clap convention applies
1   tool/build/package/registry failure unless a more specific stable code is defined
```

Program execution may propagate program/runtime status according to the runtime command specification.

Administrative JSON consumers should inspect structured result/error codes rather than rely only on numeric exit codes.

---

## Error rendering and diagnostic codes

Archon domain errors remain typed until the CLI boundary and render via `telos-diagnostics` on `stderr`.
Output includes error codes, source context, line and byte spans, and edit-distance suggestions.

Common error codes:

| Diagnostic Code | Meaning |
|---|---|
| `ARCHON-LOCKFILE-OUTDATED` | `Archon.lock` does not match `Archon.toml` under `--locked` mode |
| `ARCHON-RESOLVE-OFFLINE-MISS` | Dependency archive missing from cache while `--offline` is active |
| `ARCHON-DEP-NOT-FOUND` | Requested dependency name does not exist in registry or dependency graph |
| `ARCHON-DEP-NOT-DECLARED` | Requested dependency is not declared in `Archon.toml` |
| `ARCHON-DEP-NOT-DIRECT` | Dependency name exists in graph only as a transitive dependency |
| `ARCHON-DEP-CYCLE` | Cyclic dependency detected during graph resolution |
| `ARCHON-DEP-NO-LIBRARY` | Dependency package does not declare a library (`[lib]`) target |
| `ARCHON-DISCOVERY-NOT-FOUND` | No `Archon.toml` found in the directory hierarchy |
| `ARCHON-DISCOVERY-INVALID-MANIFEST-PATH` | Path passed to `--manifest-path` does not exist or is invalid |
| `ARCHON-LOCK-ACQUISITION-TIMEOUT` | Could not acquire `.telos/lock` transactional file lock |
| `ARCHON-MANIFEST-INVALID-NAME` | Package name violates identifier or kebab-case rules |
| `ARCHON-MANIFEST-RESERVED-NAMESPACE` | Namespace is not a valid snake_case identifier or is reserved |
| `ARCHON-PROJECT-ALREADY-EXISTS` | `archon new` or `archon init` invoked on a target that already contains a package or files |

Required diagnostic context may include:

```text
toolchain selector
selection source
manifest
package/release coordinate
registry
build key
artifact digest
expected/observed compatibility
cache path/object
source path/span
```

Do not reduce these to:

```text
archon: {error-string}
```

as the final architecture.

---

## Direct artifact tooling

Low-level `.telosc` inspection/verification remains Telos-owned.

Archon MAY provide convenience delegation such as:

```bash
archon artifact inspect ...
```

only if it delegates to the selected Telos tooling semantics and does not fork the inspection schema.

The canonical low-level interface remains:

```bash
telos inspect
telos verify
```

---

## Command stability

The first stable command surface should prioritize:

```text
check/build/run/test/bench
publish
toolchain
registry
package
cache
paths
doctor
explain
```

before adding many convenience aliases.

Semantic stability matters more than preserving every experimental flag spelling used before this specification.

## CLI applications

`archon run -- ARG...` passes only the trailing arguments to the guest.
The process context and exit rules are defined in the
[Telos CLI specification](telos-cli.md#guest-process-context).
`archon cli completions`, `archon cli doc` and `archon cli diff` accept the
same artifact inputs and options as the [static CLI tools](telos-cli.md#static-cli-tools).
