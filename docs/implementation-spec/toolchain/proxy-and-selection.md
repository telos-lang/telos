# Proxy and Toolchain Selection Implementation Specification

**Status:** Proposed

This document defines the stable proxy architecture and exact selector-resolution algorithm used by the `archon` and `telos` commands.

---

## Process model

The executables on normal user `PATH` are lightweight stable proxies:

```text
~/.local/bin/archon
~/.local/bin/telos
```

They resolve an exact installed toolchain and execute its owned binary.

Conceptually:

```text
argv + cwd + environment
        ↓
proxy selector parser
        ↓
selection resolver
        ↓
ToolchainStore
        ↓
ValidatedInstalledToolchain
        ↓
exec exact toolchain binary
```

The proxy does not invoke the exact binary as a nested wrapper process where `exec` is available; replacing the process preserves normal signal/exit semantics.

---

## Selector type

Conceptually:

```rust
pub enum ToolchainSelector {
    Channel(ToolchainChannel),
    Exact(ToolchainVersion),
    Path(PathBuf), // explicit development/advanced override only
}
```

Initial built-in channel names:

```rust
pub enum BuiltinChannel {
    Stable,
    Nightly,
}
```

The implementation may permit validated future channel names, but `stable` and `nightly` have policy semantics.

---

## Selection source

The resolver records where the winning selector came from:

```rust
pub enum SelectionSource {
    CommandLine,
    Environment,
    Project,
    UserDefault,
    StableFallback,
}
```

This value is retained for diagnostics and `which --explain`.

---

## Resolved selection

Conceptually:

```rust
pub struct ResolvedToolchainSelection {
    pub requested: ToolchainSelector,
    pub source: SelectionSource,
    pub exact_version: ToolchainVersion,
    pub host: HostTriple,
    pub generation_path: PathBuf,
}
```

After store loading:

```rust
pub struct ValidatedInstalledToolchain {
    pub selection: ResolvedToolchainSelection,
    pub manifest: ToolchainManifest,
    pub generation_id: ToolchainGenerationId,
    pub compatibility: ToolchainCompatibilityIdentity,
    pub universe: ValidatedUniverseAuthority,
    pub archon_binary: PathBuf,
    pub telos_binary: PathBuf,
}
```

---

## CLI `+selector` parsing

The proxy examines the argument vector before Clap or the selected command parser runs.

Recognize only a leading selector in the designated position:

```bash
archon +nightly build
telos +0.4.0 inspect foo.telosc
```

The proxy removes that argument before dispatch.

Do not globally reinterpret arbitrary program arguments beginning with `+`.

A selected program invoked after `--` must receive its arguments unchanged.

---

## Resolution algorithm

Normative pseudocode:

```text
if explicit +selector exists:
    requested = parse(+selector)
    source = CommandLine
else if ARCHON_TOOLCHAIN exists:
    requested = parse(env)
    source = Environment
else if project toolchain selector can be discovered:
    requested = selector from project file
    source = Project
else if user default exists:
    requested = default selector
    source = UserDefault
else if stable channel exists:
    requested = stable
    source = StableFallback
else:
    fail NoToolchainSelected

exact_version = resolve_channels(requested)
generation = store.resolve(exact_version, current_host)
validated = store.load_and_validate(generation)
dispatch validated command
```

---

## Project discovery in proxies

The proxy should perform only the minimum upward discovery required to locate the project toolchain selection file.

It MUST NOT:

```text
resolve package dependencies
load registry indexes
build the package graph
update Archon.lock
compile source
```

Those belong to the selected Archon driver.

Discovery should stop according to the same workspace boundary rules as Archon project discovery. Shared helper code should prevent proxy and driver disagreement.

---

## Explicit path selector

The current Archon vertical slice selects a toolchain directory explicitly.

Preserve an advanced development override:

```text
--toolchain <DIR>
```

or equivalent selector.

A raw path selector bypasses channel/version lookup but does not bypass manifest/Universe validation.

Path selection has explicit-command precedence.

Do not silently convert arbitrary current-working-directory paths into toolchains.

---

## Channel resolution

Channel state returns an exact version.

Conceptually:

```rust
pub struct ChannelRecordV1 {
    pub schema: u32,
    pub channel: ToolchainChannel,
    pub target: ToolchainVersion,
}
```

Reading a channel validates:

```text
schema
channel name
target version syntax
```

Then the store must prove the target generation exists for the host.

A dangling channel is an integrity/configuration error.

---

## User default

Default state contains a selector, not copied toolchain contents.

Conceptually:

```rust
pub struct DefaultToolchainRecordV1 {
    pub schema: u32,
    pub selector: ToolchainSelector,
}
```

A default may reference a channel or exact version.

A path selector SHOULD NOT be persisted as the normal user default unless deliberately supported as development-only behavior; exact/versioned authority is preferable.

---

## Project selector file

Proposed file:

```text
Archon.toolchain.toml
```

Parser model:

```rust
pub struct ProjectToolchainSelection {
    pub selector: ToolchainSelector,
}
```

Allowed initial TOML:

```toml
[toolchain]
channel = "stable"
```

or:

```toml
[toolchain]
version = "0.4.0"
```

Unknown fields SHOULD be rejected.

Both `channel` and `version` together are invalid.

This file is not copied into registry dependency semantics unless publication policy explicitly includes it as non-semantic project metadata.

---

## Dispatch target

The proxy chooses one toolchain-owned binary:

```text
archon proxy -> <generation>/bin/archon
telos proxy  -> <generation>/bin/telos
```

The toolchain-owned binary should be the full driver, not another selector proxy.

---

## Recursion prevention

The implementation MUST prevent:

```text
proxy -> generation binary -> proxy -> ...
```

Recommended approach:

1. exact generation stores real driver binaries, not symlinks back to proxy;
2. proxy dispatch uses absolute component path from validated manifest;
3. optional internal environment marker records selected generation for diagnostics but is not relied on as the sole recursion barrier.

If packaging requires a same-named executable, its bytes/path must still be the real generation driver.

---

## Environment passed to selected binary

The proxy SHOULD provide selected-generation context through internal environment variables only where needed.

Potential values:

```text
ARCHON_SELECTED_TOOLCHAIN_VERSION
ARCHON_SELECTED_TOOLCHAIN_GENERATION
ARCHON_SELECTED_TOOLCHAIN_ROOT
```

Names are implementation-level and may be private.

The selected driver MUST NOT trust these values in place of its validated invocation context where integrity matters.

Do not leak proxy-only control arguments into Telos program arguments.

---

## Exit behavior

After successful resolution, the selected binary's exit status becomes the invocation exit status.

Selection/installation failures use Archon/Telos tooling error codes, not Telos program exit status.

Signals should propagate naturally through `exec` on Unix.

---

## `which` / explain data

Implement resolution as data first.

Conceptually:

```rust
pub struct ToolchainResolutionTrace {
    pub command_line: Option<ToolchainSelector>,
    pub environment: Option<ToolchainSelector>,
    pub project: Option<ProjectSelectionEvidence>,
    pub user_default: Option<ToolchainSelector>,
    pub stable_fallback: Option<ToolchainVersion>,
    pub chosen_source: SelectionSource,
    pub requested: ToolchainSelector,
    pub channel_resolution: Option<ToolchainVersion>,
    pub generation: ToolchainGenerationId,
    pub path: PathBuf,
}
```

`archon toolchain which --explain` renders this structure.

Normal resolution need not allocate verbose strings if tracing is not requested, but the same decision logic must be used.

---

## Errors

Typed errors:

```rust
pub enum ToolchainSelectionError {
    InvalidSelector { ... },
    NoToolchainSelected,
    ProjectSelectionMalformed { ... },
    ChannelMissing { ... },
    ChannelDangling { ... },
    VersionNotInstalled { ... },
    HostGenerationMissing { ... },
    InstalledGenerationInvalid { ... },
}
```

Do not stringify underlying manifest/integrity errors prematurely.

---

## Tests

### Precedence matrix

Prove every pairwise precedence edge:

```text
CLI > env
env > project
project > default
default > stable fallback
```

### Exact/channel equivalence

If:

```text
stable -> 0.4.0
```

then:

```bash
archon +stable ...
archon +0.4.0 ...
```

dispatch to the same generation.

### Default following channel

Move stable and prove a default of `stable` follows.

### Default exact pin

Move stable and prove default `0.4.0` does not move.

### Archon/Telos coherence

Both proxies resolve identical generation IDs under identical context.

### Missing generation

Clear diagnostic; no network access.

### Dangling channel

Fail as state corruption/configuration error.

### Invalid project selector

Fail with path/context; do not silently fall back.

### Argument preservation

Everything after selector removal remains byte/argument identical for selected driver, including `--`.

### Recursion

Generation dispatch does not re-enter proxy.

---

## Current-tree integration

Current selection/loading lives primarily in:

```text
archon/src/toolchain.rs
```

The implementation should extract domain logic before adding proxies so:

```text
existing --toolchain path
new +selector
ARCHON_TOOLCHAIN
project selection
default/channel
```

all converge on one validated installed-toolchain loader.
