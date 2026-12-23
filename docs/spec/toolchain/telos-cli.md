# `telos` Command-Line Interface

**Status:** Proposed consolidated specification

`telos` is the low-level compiler/runtime/artifact driver.

Its central rule is:

> **Telos operates on explicit resolved authority. It does not perform package management.**

Archon may invoke or embed the same compiler operations after resolving project/package policy.

---

## Proxy selection

The normal `telos` command on `PATH` is a stable toolchain proxy.

Examples:

```bash
telos +stable inspect foo.telosc
telos +nightly verify foo.telosc
telos +0.4.0 --version
```

The proxy resolves the exact toolchain generation using the same precedence as Archon.

After dispatch, the selected Telos binary does not independently choose another toolchain.

---

## Commands

The stable low-level command family is:

```text
compile
check
run
repl
inspect
verify
```

Additional artifact-focused commands may be added later if they preserve the same inspection/verification subsystem.

### `telos dev` (unstable)

`telos dev` is the development interpreter. It is not part of the stable
family and its surface may change without notice:

```text
telos dev run      <PATH | -s SOURCE>   compile and run a module, package, or project
telos dev check    <PATH | -s SOURCE>   semantic check without running
telos dev tokenize <PATH | -s SOURCE>
telos dev parse    <PATH | -s SOURCE>
telos dev disasm   <PATH | -s SOURCE>
```

Unlike every other command, `telos dev` compiles the Universe from source and
reads loose source directly. It exists for the language corpus, benchmarks, and
editor run actions; packages are built and run through `compile` and `run` (or
Archon). Its exit statuses follow `sysexits.h` (`64` usage, `65` source
rejected, `66` missing input, `70` runtime failure, `74` I/O) rather than the
driver's exit classes.

---

## `telos compile`

Compiles one explicitly resolved package world.

Conceptually:

```bash
telos compile \
  --package-root <DIR> \
  --name <NAME> \
  --version <VERSION> \
  --namespace <NAMESPACE> \
  --entry <MODULE> \
  --universe <FILE> \
  --dependency ... \
  --transitive ... \
  --edge ... \
  --output <FILE>
```

The current flag-heavy direct interface is suitable for compiler development.

Archon normally constructs an equivalent typed `ResolvedBuildPlan` internally rather than shelling out with string flags.

`telos compile` MUST NOT resolve package version ranges.

---

## `telos check`

Semantically realizes the same explicit resolved package world but does not require freezing a package artifact.

It may use retained compiler-session infrastructure when invoked through embedding/daemon contexts.

The one-shot CLI does not imply cross-process persistence unless explicitly configured by higher-level tooling.

---

## `telos run`

Runs an explicitly supplied executable package artifact under an explicitly supplied Universe/dependency artifact chain.

Conceptually:

```bash
telos run app.telosc \
  --universe universe.telosc \
  --with-artifact dep1.telosc \
  --with-artifact dep2.telosc \
  -- ...
```

Telos validates the artifact chain.

It does not search a registry or cache for missing dependencies.

Program arguments after `--` must eventually be transported unchanged to runtime; until implemented, the CLI must clearly report the limitation rather than silently pretend transport occurred.

---

## `telos repl`

Starts the Telos interactive compiler/runtime.

A direct bare REPL may use the selected toolchain Universe.

A project-aware REPL belongs to:

```bash
archon repl
```

because Archon owns dependency/project resolution.

---

## `telos inspect`

Read-only structured artifact inspection as defined by
[`artifact-inspection.md`](artifact-inspection.md).

Base:

```bash
telos inspect foo.telosc
```

Topic families:

```text
summary/header/sections/size
compatibility/dependencies/composition
modules/imports/exports
symbols/references/find
semantic/types/conformances/statics
queries/impact
metadata/presentation/source maps
executable/disassembly/call graph
diff/API diff/size diff/consistency check
```

Selectors/filters may narrow large topics.

Examples:

```bash
telos inspect foo.telosc header
telos inspect foo.telosc modules
telos inspect foo.telosc semantic --format json
telos inspect foo.telosc queries --summary
telos inspect foo.telosc metadata
telos inspect foo.telosc executable
```

The topic names and exact filter syntax belong to the artifact-inspection
specification.

### Inspection guarantees

Inspection:

```text
parses bounded untrusted bytes
does not execute artifact code
does not run module initializers
does not perform implicit registry lookup
does not silently load adjacent dependencies
does not publish mutable compiler/runtime authority
```

It may decode typed artifact sections.

Composition-aware inspection requires explicit external artifacts/Universe.

---

## `telos inspect --format json`

JSON is a versioned machine protocol.
The artifact report envelope is `telos.artifact-inspection/v1`; inspection
failures follow [`diagnostics-and-output.md`](diagnostics-and-output.md).

Requirements:

```text
schema/version field
stable enum spellings
no Rust Debug strings as API
no ANSI
deterministic ordering where semantic order is irrelevant
explicit null/optional semantics
```

Primary JSON data goes to stdout.

Diagnostics go to stderr unless an explicitly structured diagnostic mode is requested.

---

## `telos verify`

Read-only validation.

Basic:

```bash
telos verify foo.telosc
```

performs all format-local checks possible without external package authority.

Composition:

```bash
telos verify foo.telosc \
  --universe universe.telosc \
  --with-artifact dep.telosc
```

additionally validates against explicitly supplied external authority.

`verify` answers validity.

`inspect` answers what the artifact contains.

An inspection report may include validation status, but the concepts remain distinct.

---

## Verification failure detail

Compatibility failures should identify exact dimensions.

Examples:

```text
container schema mismatch
semantic model mismatch
stable identity schema mismatch
module semantic ABI mismatch
semantic artifact ABI mismatch
query fingerprint ABI mismatch
native catalog fingerprint mismatch
metadata schema mismatch
missing required capability
dependency/package authority mismatch
```

Avoid one undifferentiated:

```text
incompatible artifact
```

error.

---

## Telos does not own package resolution

Telos MUST NOT:

```text
read dependency version requirements from Archon.toml
choose a registry
solve SemVer requirements
write Archon.lock
publish package releases
choose stable/nightly
install missing toolchains
consult BuildKey indexes
perform cache GC
```

Direct compile/check flags describe already-resolved inputs.

---

## Telos does not own source fallback policy

When explicitly supplied artifact authority fails validation:

```text
operation fails
```

Telos does not find source and continue.

Archon may choose to construct another explicit source-compilation plan.

---

## Toolchain/Universe authority

The selected Telos binary belongs to one exact installed toolchain generation.

For direct commands requiring Universe:

- explicit `--universe` overrides are exact named authority;
- project/package commands should generally be performed through Archon;
- selected-toolchain Universe may be used by direct operations only where command semantics explicitly permit it.

Never search for "newest universe.telosc."

---

## Artifact inspection rendering

Human inspection should use clear semantic sections rather than debug dumps.

Example direction:

```text
Artifact  slotmap@0.1.1
Digest    blake3:...
Schema    telosc/2
Status    valid

Compatibility
  Semantic model       7
  Module ABI           3
  Semantic ABI         3
  Query ABI            4
  Native catalog       9bc2…
  Metadata schema      5

Contents
  Modules              14
  Declarations         182
  Queries              1,945
  Metadata nodes       7,214
  Portable executable  yes
```

Detailed views may use tables/trees.

Errors/warnings use `telos-diagnostics`.

---

## Human diagnostic behavior

Telos shares:

```text
--color auto|always|never
--plain
NO_COLOR
```

with Archon.

Compiler source diagnostics and artifact/tool errors share one semantic rendering substrate.

Runtime tracebacks remain specialized but visually consistent.

---

## Version/provenance output

Basic:

```bash
telos --version
```

Verbose:

```bash
telos --version --verbose
```

should expose:

```text
Telos version
toolchain exact version
generation digest
compatibility digest
Universe digest
source revision
host
```

This is important for compiler/artifact bug reports.

---

## Embedding parity

Direct CLI, Archon integration, tests, REPL, artifact inspection, and future language servers should reuse the same core compiler/artifact APIs.

The CLI must not become the sole implementation of:

```text
artifact decode
verification
compile planning
diagnostic construction
```

Core logic returns structured data/errors; the CLI renders them.

---

## Exit/output discipline

Primary command data:

```text
stdout
```

Diagnostics:

```text
stderr
```

Runtime program stdout/stderr follows runtime execution semantics.

Structured output must not be contaminated by decorative text.

---

## Non-goals

Telos does not initially provide:

```text
remote registry access
toolchain download
package publication
cache management
workspace dependency mutation
lockfile updates
```

Those remain Archon responsibilities.

## Guest process context

See the normative specification in
[`docs/spec/universe/process.md`](../universe/process.md).

The host supplies each VM with immutable arguments and an environment policy.
`System.args` returns a fresh list of lossy text arguments. Host options and
the host delimiter are excluded. `System.argsBytes` returns a fresh list of
exact Unix byte sequences or Windows UTF-16LE code units, one entry per
argument. `System.env(name)` reads the launch snapshot and returns `None`
for absent variables. Embedded VMs default to an empty environment.

`System.exit(n)` accepts integers from 0 through 255. A valid exit bypasses
guest handlers and `ensure` blocks. The VM shuts down resources once and
returns the status to the host. An invalid status raises an argument error.

## Static CLI tools

`telos cli completions FILE --shell SHELL` accepts Bash, Zsh, Fish and
PowerShell. `telos cli doc FILE --format FORMAT` accepts Markdown and man.
Use `--target` to select a published declaration. `telos cli diff OLD NEW`
compares schemas and accepts `--fail-on-breaking` to return status 1 when
the report contains a breaking change. These commands read the artifact
without running guest code.
