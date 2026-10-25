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

Common project-oriented commands SHOULD support:

```text
--manifest-path <FILE>
--target-dir <DIR>
--color auto|always|never
--plain
```

Development/advanced explicit toolchain path override may remain available:

```text
--toolchain <DIR>
```

but normal toolchain selection is through the proxy/channel/default system.

Machine-readable administrative commands SHOULD support:

```text
--format human|json
```

or a consistent `--json` shorthand.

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
```

Resolves one runnable target, builds if necessary, then runs.

It MUST use the same resolved graph/toolchain/build products as `archon build`.

### `archon test`

```bash
archon test
archon test --test parser
archon test parse_integer
archon test --test parser parse_integer
archon test --no-run
```

Owns:

```text
test overlay selection
build orchestration
test harness
filtering
aggregation
summary
```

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
archon toolchain channel set nightly 0.5.0-nightly.20261025.a563731a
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
project .archon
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

## Package mutation commands

These remain future/local-registry follow-ons but belong to Archon:

```text
add
remove
update
fetch
tree
```

They must preserve transactional `Archon.toml` / `Archon.lock` consistency.

They are not Telos commands.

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

## Error rendering

Archon domain errors remain typed until the CLI boundary.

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
