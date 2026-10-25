# Host Paths Implementation Specification

**Status:** Proposed

This document defines the canonical implementation for resolving Archon/Telos host filesystem roots.

No subsystem may independently synthesize global Archon paths.

---

## Canonical type

The implementation should expose one resolved path object.

Conceptually:

```rust
#[derive(Clone, Debug)]
pub struct ArchonHostPaths {
    pub bin: PathBuf,
    pub config: PathBuf,
    pub data: PathBuf,
    pub state: PathBuf,
    pub cache: PathBuf,
}
```

Derived accessors:

```rust
impl ArchonHostPaths {
    pub fn toolchains_dir(&self) -> PathBuf;
    pub fn registries_dir(&self) -> PathBuf;
    pub fn channels_dir(&self) -> PathBuf;
    pub fn objects_dir(&self) -> PathBuf;
    pub fn downloads_dir(&self) -> PathBuf;
    pub fn sources_dir(&self) -> PathBuf;
}
```

Path resolution is performed once per process/invocation and passed downward.

---

## Resolution precedence

For each lifecycle root:

```text
Archon-specific override
    ↓
generic XDG override
    ↓
default under user home
```

Example:

```text
ARCHON_CACHE_HOME
    else XDG_CACHE_HOME/archon
    else ~/.cache/archon
```

Equivalent rules apply to config/data/state.

### Bin root

For the normal user installer:

```text
ARCHON_BIN_HOME
    else ~/.local/bin
```

`XDG_BIN_HOME` is not part of the base XDG standard and should not be treated as universally available unless the project deliberately supports it.

---

## `ARCHON_HOME`

If `ARCHON_HOME` is set, it acts as a hermetic umbrella unless a more specific Archon override is present.

Recommended derivation:

```text
$ARCHON_HOME/bin
$ARCHON_HOME/config
$ARCHON_HOME/data
$ARCHON_HOME/state
$ARCHON_HOME/cache
```

Specific overrides remain strongest:

```text
ARCHON_HOME=/tmp/a
ARCHON_CACHE_HOME=/mnt/cache
```

resolves cache to `/mnt/cache`.

This permits CI to share cache while isolating installed test generations.

---

## User home resolution

Home-directory resolution failure is a typed startup/configuration error when a required default path cannot otherwise be derived.

Do not silently fall back to:

```text
current working directory
/tmp
/
```

for durable user state.

Hermetic tests should set explicit roots.

---

## Path normalization

Paths used for filesystem access may be normalized lexically where safe, but implementations MUST NOT require canonicalization that follows symlinks merely to construct the storage model.

Reasons:

- directories may not exist yet;
- symlink policy may be intentional;
- canonicalization can introduce TOCTOU assumptions.

Security-sensitive publication operations should separately validate destination ancestry/ownership according to their threat model.

---

## Directory creation ownership

Path discovery MUST NOT eagerly create every root.

Separate:

```text
resolve path
```

from:

```text
ensure directory exists for operation
```

For example:

```bash
archon paths
```

should be able to report absent optional directories without creating them.

Publication/install commands may create data/state directories.

Cache commands may create cache roots.

---

## Workspace path

Workspace `.archon` is not a field of `ArchonHostPaths`.

It derives from an explicit/discovered workspace root:

```rust
pub struct ArchonWorkspacePaths {
    pub root: PathBuf,
    pub generated: PathBuf, // root/.archon
}
```

This prevents accidental treatment of project state as a user-global root.

---

## Toolchain paths

Recommended internal representation:

```rust
pub struct ToolchainStorePaths {
    pub root: PathBuf,       // data/toolchains
    pub staging: PathBuf,    // data/toolchains/.staging
}
```

Exact generation:

```text
<root>/<version>/<host>/
```

Do not derive a toolchain path from an unvalidated raw selector string.

Parse:

```text
selector -> ToolchainVersion
```

then encode validated version components to filesystem-safe canonical names.

---

## Channel/default paths

Recommended:

```text
state/channels/<channel>.toml
state/default-toolchain.toml
```

or an equivalent versioned metadata representation.

Do not use mutable symlinks as the only normative representation; metadata files are easier to make portable and introspectable.

If symlinks are later used as an optimization/convenience, the canonical semantic authority remains the versioned state record.

---

## Permissions

Normal user installation creates user-owned directories.

The implementation should avoid broadening permissions.

Sensitive secrets are not currently part of this subsystem, so no credential-specific mode is required here, but files should respect normal user umask.

World-writable toolchain stores must be rejected or warned about if they undermine integrity assumptions.

---

## Path diagnostics

`archon paths` should be backed by structured data:

```rust
pub struct PathsReport {
    pub project: Option<PathBuf>,
    pub bin: PathBuf,
    pub config: PathBuf,
    pub data: PathBuf,
    pub state: PathBuf,
    pub cache: PathBuf,
    pub toolchains: PathBuf,
    pub registries: PathBuf,
}
```

Rendering belongs outside path discovery.

A JSON mode can serialize this report without reparsing human output.

---

## Tests

Required tests include:

### Defaults

With isolated fake home:

```text
config -> ~/.config/archon
data   -> ~/.local/share/archon
state  -> ~/.local/state/archon
cache  -> ~/.cache/archon
bin    -> ~/.local/bin
```

### XDG overrides

Each XDG variable redirects only its lifecycle root.

### Archon overrides

Each `ARCHON_*_HOME` takes precedence.

### `ARCHON_HOME`

Derives all lifecycle subdirectories.

### Mixed override

Specific root wins over umbrella root.

### No side effects

Path discovery alone creates no directories.

### Workspace separation

A workspace `.archon` path never aliases a user-global Archon directory by default.

### Cache deletion invariant

An integration test should populate:

```text
toolchain
registry release
cache object
```

then delete the resolved cache root and prove toolchain/registry authority remains.

---

## Current-tree integration targets

Likely integration points include:

```text
archon/src/toolchain.rs
archon/src/cli.rs
archon/src/build.rs
```

The implementation should introduce the host-path abstraction before adding channel/proxy/publication filesystem logic so subsequent code has no reason to hard-code user paths.
