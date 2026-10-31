# Host Storage and Installation

**Status:** Proposed specification

This specification defines where Archon and Telos place installed toolchains, durable registry authority, mutable user state, reconstructable caches, command proxies, and workspace-local generated state.

The governing rule is:

> **Storage location follows lifetime and authority. Archon does not use one global directory as installation, cache, configuration, and workspace state simultaneously.**

The model is intentionally developer-facing. A developer should be able to infer whether a directory is authoritative, reconstructable, or workspace-local from its location and name.

---

## Terminology

This specification distinguishes the following roots.

| Logical root | Purpose | Authoritative? | Safe to delete as cache? |
|---|---|---:|---:|
| `ArchonBinDir` | stable command proxies | installation | No |
| `ArchonConfigDir` | user-authored configuration | Yes | No |
| `ArchonDataDir` | installed toolchains, registries, durable Archon-managed data | Yes | No |
| `ArchonStateDir` | mutable persistent selections and operational state | Yes, for selections | No |
| `ArchonCacheDir` | reconstructable global immutable/cache objects | No | Yes |
| `ArchonProjectDir` | workspace-local generated build/incremental state | No | Yes |

The word **authority** in this document means that deleting the object changes what is installed, published, or selected rather than merely forcing recomputation.

---

## Default Unix developer layout

The default user installation on supported macOS and Linux hosts is:

```text
~/.local/bin/
├── archon
└── telos

~/.config/archon/
└── config.toml

~/.local/share/archon/
├── toolchains/
├── registries/
└── metadata/

~/.local/state/archon/
├── channels/
├── default-toolchain
├── locks/
└── logs/

~/.cache/archon/
├── objects/
├── sources/
├── downloads/
└── indexes/
```

Every mutable package has its own independent generated directory, and a
multi-package workspace root has one more for workspace-wide state:

```text
<workspace>/
├── Archon.toml
├── Archon.lock
├── .telos/                 # workspace-wide state only
└── packages/
    └── atlas/
        ├── Archon.toml
        ├── src/
        └── .telos/         # atlas build state
```

In a single-package project the workspace root and the package directory are
the same directory, so there is exactly one `.telos/`.

This specification deliberately does **not** define a default global:

```text
~/.telos/
```

directory.

### HOST-I1 — `.telos` is package-local generated state

A directory named `.telos` MUST mean disposable generated state belonging to
the directory that contains it:

- `<package>/.telos/` holds that package's build state: incremental compiler
  generations, the source stat index, build indexes, target products, staging
  directories, and build locks.
- `<workspace>/.telos/` holds only state that is genuinely workspace-wide:
  resolution, workspace topology, and publish operations.

A package's build state MUST NOT be written into another package's `.telos/`.
A package whose source is immutable (a registry-materialized release, the
toolchain-installed Universe) has no writable `.telos/`; its builds use the
global cache keyed by `BuildKey`.

Module discovery MUST skip `.telos/`. Version control SHOULD ignore it.

Archon MUST NOT use `$HOME/.telos` as its default global installation, registry, cache, configuration, or user-state root.

This gives `.telos` one clear developer-facing meaning:

> **This directory belongs to this package (or workspace) checkout and can be discarded to force reconstruction of its generated state.**

Package-local placement, rather than one workspace-level directory, scopes
invalidation, locking, and cleanup to the package that changed: two packages
build concurrently without contending for one lock, a path dependency used by
several workspaces keeps one set of reusable generations (indexed by
`BuildKey`, so different resolutions coexist), and deleting one package's
`.telos/` costs only that package's rebuild.

---

## Platform environment conventions

Archon SHOULD honor XDG base-directory variables on Unix-like systems:

```text
XDG_CONFIG_HOME
XDG_DATA_HOME
XDG_STATE_HOME
XDG_CACHE_HOME
```

When unset, the defaults are:

```text
ArchonConfigDir = ~/.config/archon
ArchonDataDir   = ~/.local/share/archon
ArchonStateDir  = ~/.local/state/archon
ArchonCacheDir  = ~/.cache/archon
ArchonBinDir    = ~/.local/bin
```

The same default developer-facing layout is used on macOS and Linux unless the user or an installation mechanism explicitly overrides it.

A system package manager MAY choose platform/package-manager-specific installation prefixes for proxies or packaged data. Such installations MUST preserve the same logical lifetime separation even if physical paths differ.

---

## Archon-specific path overrides

Implementations MAY expose explicit Archon overrides:

```text
ARCHON_CONFIG_HOME
ARCHON_DATA_HOME
ARCHON_STATE_HOME
ARCHON_CACHE_HOME
ARCHON_BIN_HOME
```

An Archon-specific override takes precedence over the corresponding generic XDG root.

A hermetic umbrella override MAY be supported:

```text
ARCHON_HOME=/tmp/archon-test
```

When used, it MUST still preserve lifecycle-specific subdirectories:

```text
$ARCHON_HOME/
├── bin/
├── config/
├── data/
├── state/
└── cache/
```

`ARCHON_HOME` MUST NOT redefine cache data as durable authority merely because all roots share one parent.

This mode is intended for:

- CI;
- isolated integration tests;
- containers;
- ephemeral SDK testing;
- hermetic development environments.

---

## Installed toolchains

Installed toolchains are durable user data.

They live beneath:

```text
$ArchonDataDir/toolchains/
```

Conceptually:

```text
toolchains/
├── 0.4.0/
│   └── aarch64-apple-darwin/
│       ├── toolchain.toml
│       ├── manifest.json
│       ├── bin/
│       │   ├── archon
│       │   └── telos
│       └── lib/
│           └── telos/
│               └── universe.telosc
└── 0.5.0-nightly.20261025.ra563731a/
    └── aarch64-apple-darwin/
        └── ...
```

The directory layout is not package identity. It is an installation representation of an immutable exact toolchain generation.

### HOST-I2 — installed toolchains are not cache

A generic cache cleanup operation MUST NOT delete:

```text
installed Telos compiler binaries
installed Archon driver binaries
installed Universe artifacts
toolchain manifests
toolchain generation metadata
```

If an installed toolchain is removed, it is an explicit uninstall operation.

---

## Stable command proxies

Normal user installation places:

```text
~/.local/bin/archon
~/.local/bin/telos
```

on `PATH`.

These commands are stable proxies or launchers. They resolve the selected exact toolchain generation and execute the corresponding toolchain-owned binary.

They are not copies of the currently selected compiler that are rewritten whenever `stable`, `nightly`, or the user default changes.

The official user-scoped installer MUST NOT require `/usr/local/bin`, `sudo`, or another privileged system prefix.

System package managers remain free to install the proxies in their own managed executable prefix.

---

## Durable registries

Registries are persistent authority and live under:

```text
$ArchonDataDir/registries/
```

The initial local registry is:

```text
$ArchonDataDir/registries/local/
```

Deleting the global cache MUST NOT remove a local published package release.

A registry release may be used to reconstruct compiler-specific `.telosc` artifacts after all cache objects have been deleted.

---

## User state

Mutable selections live under:

```text
$ArchonStateDir/
```

Examples include:

```text
channel markers
user default toolchain selection
operational locks
logs
```

The exact encoding is implementation-defined unless another specification makes it externally meaningful.

Channel state MUST NOT be represented by mutating the contents of an exact installed toolchain directory.

---

## Global cache

Reconstructable cross-project data lives under:

```text
$ArchonCacheDir/
```

Conceptually:

```text
objects/
    blake3/
        <prefix>/
            <digest>
sources/
downloads/
indexes/
```

Typical contents include:

- package `.telosc` cache objects;
- downloaded package archives;
- canonical source materializations;
- derived portable objects;
- reusable cache indexes.

### HOST-I3 — global cache is reconstructable

The following operation:

```bash
rm -rf "$ArchonCacheDir"
```

MUST leave authoritative installed state intact.

After deletion, Archon may be slower and may need to rebuild or rematerialize objects, but the following remain valid:

```text
installed toolchains
selected toolchain metadata
Universe artifacts owned by installed toolchains
local registry package releases
project source
Archon.toml
Archon.lock
project toolchain selection
```

---

## Package-local `.telos`

Package build state belongs under:

```text
<package>/.telos/
```

and workspace-wide state under `<workspace>/.telos/` (HOST-I1).

Conceptually, for a package:

```text
.telos/
├── SCHEMA                  # state schema version; mismatch = discard
├── lock                    # package build lock
├── sources.idx             # path -> (size, mtime, inode) -> source fingerprint
├── index/                  # BuildKey -> generation id, per profile/target
├── generations/<build-key>/manifest  # immutable; names its artifact digest
├── current/<profile>       # one small pointer file per profile, atomically replaced
├── objects/<ab>/<digest>   # content-addressed artifacts and products not carried by .telosc
├── staging/<txn>/          # in-flight candidates; deleted on recovery
└── build/<profile>/        # target products (executables, docs)
```

and for a workspace root:

```text
.telos/
├── state/
│   ├── workspace/
│   └── resolution/
└── publish/<operation-id>/
```

The exact internal shape is implementation-owned and may evolve; the
normative protocol (generations, pointer publication, recovery) is in
[incremental-compilation.md](incremental-compilation.md).

It is appropriate for data whose usefulness depends on this mutable checkout, including:

- source path → fingerprint mappings;
- module discovery state;
- workspace topology;
- retained incremental compiler state;
- query invalidation state;
- build indexes referring to global immutable objects;
- development overlay state;
- local build outputs.

It MUST NOT be used as portable package release authority.

### HOST-I4 — `archon clean`

The ordinary project command:

```bash
archon clean
```

means removal of the generated state and outputs owned by the selected package (`<package>/.telos/`) or, at a workspace root, by every member package plus `<workspace>/.telos/`.

It MUST NOT remove global toolchains, registry releases, or unrelated global cache objects.

A separate cache-management command owns global cache cleanup.

---

## Path discovery instrumentation

Archon MUST provide a command that explains resolved storage locations:

```bash
archon paths
```

Human-readable output should include at least:

```text
project
bin
config
data
state
cache
toolchains
registries
```

A structured output form SHOULD be supported.

This command must report resolved paths after environment overrides have been applied.

---

## Installation principles

The normal installation process MUST satisfy:

1. no root privileges;
2. no mutation of `/usr/local` by the official user installer;
3. stable proxies placed in a user-owned executable directory;
4. immutable versioned toolchain generations stored under durable data;
5. no toolchain contents stored only in cache;
6. atomic publication of an installed generation;
7. multiple exact versions may coexist;
8. selection is performed by proxy dispatch rather than shell activation;
9. uninstalling one exact generation does not modify other generations;
10. cache cleanup does not uninstall anything.

---

## Shell integration

The normal installation requires at most one persistent shell-path change:

```bash
export PATH="$HOME/.local/bin:$PATH"
```

Archon SHOULD NOT require:

```bash
eval "$(archon activate)"
```

or per-directory shell hooks merely to select project toolchains.

Project-aware toolchain resolution belongs in the proxy.

This keeps invocation consistent in:

- shells;
- IDEs;
- GUI-launched editor processes;
- CI;
- scripts;
- non-interactive environments.

---

## Cleanup semantics

The following command families must remain semantically distinct.

### Workspace cleanup

```bash
archon clean
```

Removes workspace-generated state.

### Global cache cleanup

```bash
archon cache clean
```

Removes reconstructable global cache state.

### Toolchain uninstall

```bash
archon toolchain uninstall <exact-version>
```

Removes a durable installed toolchain generation after selection/reference safety checks.

### Registry administration

Registry removal or package-release deletion, if ever supported, is an explicit registry operation and MUST NOT be part of cache cleanup.

---

## Security and integrity

Paths under user control do not imply trust.

When loading installed or cached content, Archon/Telos MUST still perform the integrity and compatibility validation specified by the relevant toolchain and artifact specifications.

A global cache object is reusable because its content identity and artifact validity are proven, not merely because it resides under `~/.cache/archon`.

---

## Non-goals

This specification does not define:

- remote toolchain download transport;
- GitHub release layout;
- package-manager packaging;
- global cache eviction policy;
- remote cache protocols;
- system-wide multi-user installations.

Those features must preserve the lifetime model established here.
