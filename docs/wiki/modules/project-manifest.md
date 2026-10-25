# Project manifests

> Raw: [module topology source snapshot](../raw/modules/2026-09-08-module-topology.md)
> Updated: 2026-10-25

The `modules` crate models project structure through `Archon.toml` manifests. The schema lives in [manifest.rs](../../../phalcom-modules/src/manifest.rs) and is shared by the module loader, the language server, the `phalcom` and `telos` CLIs and `archon`. The full language-level contract is [package-model-and-manifest.md](../../specs/toolchain/package-model-and-manifest.md); this page describes how the `modules` crate consumes it.

The legacy `project.toml` format and its `ProjectManifest` / `ProjectSection` types are gone. A package is declared by exactly one `Archon.toml`.

## Manifest structure

`Manifest::parse` reads the manifest text and validates it in one step. The top-level tables are:

- `[package]` — `name`, `namespace` (required), `version`, `default-run` and the optional metadata fields `authors`, `description`, `license`, `homepage`, `repository`.
- `[lib]` — at most one; `root` is optional and defaults to the package namespace.
- `[[bin]]`, `[[test]]`, `[[example]]`, `[[bench]]` — targets, each with a `name` and an `entry` module identity.
- `[tests]`, `[examples]`, `[benches]` — the declared development worlds: a required `namespace` and an optional `path`.
- `[dependencies]`, `[dev-dependencies]` — path or registry dependencies.

```toml
[package]
name = "slot-map"
namespace = "slotmap"
version = "0.1.1"

[lib]

[[bin]]
name = "slotmap"
entry = "slotmap.main"

[tests]
namespace = "slotmap_tests"
path = "tests/runtime/src"

[[test]]
name = "runtime"
entry = "slotmap_tests.main"

[dependencies]
other_project = { path = "../other" }
```

## Names and identity

`PackageName` keeps both the spelling the author wrote and the normalized identity. Equality, hashing and ordering use the identity, so `slot-map`, `slot_map` and `SlotMap` are one package. `Display` shows the spelling; `as_str()` returns the identity, which is what compiler identities, artifact file names and `package_project_id` use. Normalization is `normalize_physical` in [identity.rs](../../../phalcom-modules/src/identity.rs): separators (`-`, space, `_`) become `_`, camel case is split and lowercased, anything else is rejected. See [identity.md](identity.md).

## Validation

`Manifest::parse` enforces the invariants that guard namespace integrity:

- `namespace` is present and parses as a valid `ModuleComponent`
- the package name normalizes to an identifier
- reserved roots (`universe`, `core`, `std`) are rejected as a namespace or a dependency alias
- dependency aliases are normalized through `ModuleComponent::from_physical`; two aliases that normalize alike, or an alias equal to the package namespace, are rejected
- dependency specs are either `path` or a registry requirement, never both
- the package declares a `[lib]` or at least one `[[bin]]`
- `default-run` names a declared binary
- each target kind that has targets has its development-world table (`ManifestError::MissingDevelopmentWorld`)
- a development namespace differs from the production namespace, from every other world's namespace and from every dependency alias
- a development `path` is relative, made of normal components, does not overlap `src/` and does not nest with another world's path
- each development target's entry sits in its world's namespace

Failures are reported as `ManifestError`, surfaced through `ProjectError::InvalidProjectManifest` when loaded from a file.

## Dependency specs

```rust
pub enum DependencySpec {
    Path { path: PathBuf },
    Registry { package: PackageName, requirement: VersionReq },
}
```

### Path dependencies

```toml
[dependencies]
sibling_project = { path = "../sibling" }
```

Resolved by filesystem lookup, relative to the manifest directory; the path must point to a directory containing `Archon.toml`. A dependency always loads its production world.

### Registry dependencies

```toml
[dependencies]
remote_lib = { package = "my-remote-lib", version = "^1.2" }
```

Resolved by a pluggable `DependencyProvider`. By default `NullDependencyProvider` rejects all registry dependencies, leaving registry lookup to downstream tools and keeping the module layer free of network I/O.

## Worlds and the validated view

A manifest describes more than one module world: the production world and up to three development worlds. The module loader consumes a *projection* of one world:

```rust
let view: Option<ValidatedProjectManifest> = manifest.world_view(World::Production);
```

- **Production world**: `name` is the normalized package name, `raw_name` the spelling, `source` is `src`, `entry` is the run binary's entry (`default-run`, else the only binary) and `default_entry` the `default-run` binary's entry.
- **Development world**: `name` and `raw_name` are the world namespace, so the project identity derived from them never collides with production. `source` is the world path; `entry` is the target's entry only when the world has exactly one target. Dependencies are `[dependencies]` plus `[dev-dependencies]`, plus a dependency on the package itself under the package namespace when a `[lib]` exists.

This view is what `ResolvedProject` stores (see [project-structure.md](project-structure.md)).

## Locating a world

`locate_project(path)` accepts an `Archon.toml`, a package directory, or a directory that is (or contains) a declared world's source path, and returns the manifest path together with the `World`. `discover_owning_project(file)` walks up to the nearest manifest and returns the world's source directory when the file lies inside a declared world, otherwise the package directory. Either result can be passed to `ProjectUniverse::load_root`.

## Dependency provider trait

```rust
pub trait DependencyProvider {
    fn resolve_package(&self, package: &str, version_requirement: &str) -> Result<ResolvedDependencySource, ProjectError>;
}
```

`ResolvedDependencySource` carries the resolved package's `Archon.toml`. Implementations can fetch from registries, local caches or other sources.

## Cross-reference

- See [project-structure.md](project-structure.md) for how manifests feed into resolved projects
- See [identity.md](identity.md) for module components and project identities
