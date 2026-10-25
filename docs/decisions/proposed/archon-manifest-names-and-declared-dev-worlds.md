# TDR — `Archon.toml` is the only manifest: names normalize to identifiers and development worlds are declared

- Legacy record: none (new)
- Proposed: 2026-10-25

- Status: Proposed (needs user ratification)
- Date: 2026-10-25
- Related: [package-model-and-manifest.md](../../specs/toolchain/package-model-and-manifest.md);
  [project-manifest.md](../../wiki/modules/project-manifest.md)

## Context

Two manifest formats coexisted: the legacy `project.toml` read by the module loader, language server and `phalcom` CLI, and `Archon.toml` read by `archon`. Names were additionally required to be kebab-case on disk, and the module world of a test, example or bench target was derived as `<namespace>_tests`, `<namespace>_examples` or `<namespace>_benches`. Nested `project.toml` files under `tests/` and `examples/` were separate projects that merely happened to sit inside a package.

## Decision

1. **One manifest.** `Archon.toml` is the only manifest. Its schema lives in `phalcom-modules` and is shared by every tool. `project.toml` is removed from the compiler, tooling, fixtures and packages.
2. **Physical names normalize.** Module, package, project and published-package names may use any spelling that normalizes to an identifier: `-`, space and `_` become `_`, camel case is split and lowercased, any other character or a leading digit is an error. Two spellings in one directory that normalize alike are a hard error.
3. **Package identity is the normalized name.** `parse-tools`, `parse_tools` and `ParseTools` are one package. The written spelling is kept for display only.
4. **`namespace` is required** in `Archon.toml`. Without a manifest (standalone package, single file, REPL) it is generated from the directory or file name, unless a driver flag supplies one.
5. **Development worlds are declared, never derived.** `[tests]`, `[examples]` and `[benches]` each carry a required `namespace` and an optional `path` (default `tests`, `examples`, `benches`). A table is required whenever targets of its kind exist. The `<ns>_tests` derivation is removed.
6. **A declared world is a project of its own** to the module system, with its own root directory and its own durable identity, so a file under a world's path never classifies as production code.

## Consequences

- Packages can keep existing layouts (`tests/runtime/src`) by declaring `path`, and can name their test worlds freely.
- Nested `project.toml` files fold into the parent manifest; a tool given a world's directory resolves it through `locate_project`.
- `version` is mandatory for every manifest project, so every persistent project now has a durable `package_project_id`; ephemeral ids remain only for synthetic and standalone roots.
- Case-insensitive filesystems cannot hold two colliding spellings anyway, and case-sensitive ones now fail loudly instead of preferring one.
