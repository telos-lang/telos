# Telos Package and Source Layout Rules

## 1. Terminology

Telos source files use the `.telos` extension exclusively. Legacy `phalcom`, `.ph`, `package.ph`, and equivalent legacy naming are retired.

A **project** is an Archon-managed build/workspace root.

A **package** is a Telos namespace rooted at a source directory containing a special `.telos` source file.

The special filename `.telos` is **source code**, not metadata. `Archon.toml` remains responsible for build/package configuration.

---

## 2. Project root

For a project named `parse`:

```text
parse/
├── Archon.toml
├── .telos/
└── src/
```

At the **project root**, `.telos` is always a directory:

```text
parse/.telos/
```

It contains generated/local Telos and Archon state such as:

```text
.telos/
├── build/
├── cache/
├── incremental/
└── artifacts/
```

### Invariant

```text
<project-root>/.telos/
```

is generated state and must never be interpreted as Telos source.

It should be safe to delete and regenerate.

---

## 3. Package root

The package `parse` is rooted at:

```text
parse/src/
```

Its package-root source file is:

```text
parse/src/.telos
```

Therefore:

```text
src/.telos
```

defines the package/root namespace:

```text
parse
```

There is no `package.telos` and no `.package.telos`.

`.telos` is the canonical source representation of the containing package namespace.

---

## 4. Root library source

`src/.telos` is the **library/package root source file**.

Declarations placed in it belong directly to namespace `parse`:

```telos
public class Parser
    ...

public func parse(source: String) -> SyntaxTree
    ...
```

Conceptually:

```text
src/.telos → parse
```

The filename does not introduce another namespace component.

There must be no explicit source declaration duplicating the filesystem-derived package name unless Telos independently requires such syntax for another reason. Package identity should have one authoritative source rather than allowing the filesystem and source declaration to disagree.

---

## 5. Executable entry point

For now, retain `main.telos` as the conventional executable entry source:

```text
parse/
└── src/
    ├── .telos
    └── main.telos
```

The roles are therefore:

```text
src/.telos      → package/library root
src/main.telos  → default executable entry
```

A library-only package may contain only:

```text
src/.telos
```

A package that also exposes a default executable contains:

```text
src/
├── .telos
└── main.telos
```

`archon run` uses `main.telos` as the conventional default executable entry.

The implementation should continue treating `main.telos` as a distinguished executable entry source rather than requiring the package-root `.telos` file itself to contain `main`.

---

## 6. Ordinary source files

Ordinary `.telos` source files add their filename stem to the package namespace.

Given package `parse`:

```text
src/
├── .telos
├── lexer.telos
└── parser.telos
```

the namespace mapping is:

```text
src/.telos        → parse
src/lexer.telos   → parse.lexer
src/parser.telos  → parse.parser
```

The package-root `.telos` file is the zero-component form: it represents the directory namespace itself.

---

## 7. Nested package/module roots

A nested directory can represent its own namespace root by containing `.telos`.

Example:

```text
parse/
└── src/
    ├── .telos
    └── core/
        ├── .telos
        ├── token.telos
        └── span.telos
```

Namespace mapping:

```text
src/.telos             → parse
src/core/.telos        → parse.core
src/core/token.telos    → parse.core.token
src/core/span.telos     → parse.core.span
```

Thus `.telos` always means:

> Define the namespace represented by this containing directory.

This rule applies recursively.

---

## 8. File-form versus directory-form namespaces

Telos should support two structural representations of a namespace.

A leaf namespace can be represented by a normal source file:

```text
src/core.telos
```

which defines:

```text
parse.core
```

If that namespace later needs children, it can instead use directory form:

```text
src/core/
├── .telos
├── token.telos
└── span.telos
```

where:

```text
src/core/.telos → parse.core
```

The namespace identity remains `parse.core`.

### Collision invariant

These two forms must **not coexist**:

```text
src/
├── core.telos
└── core/
    └── .telos
```

Both claim the same namespace:

```text
parse.core
```

The compiler/source-discovery layer must diagnose this as a duplicate namespace definition.

Recommended diagnostic shape:

```text
error: duplicate namespace `parse.core`

  src/core.telos
  src/core/.telos

Both paths define the same Telos namespace.
Use either the file form or the directory-root form.
```

---

## 9. `main.telos` is reserved

Within a package root, `main.telos` has distinguished executable semantics.

For:

```text
src/
├── .telos
└── main.telos
```

the implementation must not accidentally treat `main.telos` merely as an ordinary source discovered by generic filename-to-namespace mapping if the current executable model gives it privileged behavior.

In particular, source discovery, semantic analysis, artifact production, Archon target inference, documentation, and IDE tooling must agree on whether `main.telos` is:

1. a distinguished executable source belonging to package `parse`; or
2. a normal `parse.main` module additionally selected as an executable.

For the migration, preserve the existing `main` semantics rather than silently changing this language behavior as part of the package-root rename.

The `.telos` migration should therefore be structurally independent from any future redesign of executable targets.

---

## 10. Source discovery must explicitly recognize `.telos`

Do not implement source discovery using only ordinary globs such as:

```text
*.telos
```

because `.telos` is dot-prefixed and many filesystem/globbing APIs omit hidden files by default.

Every relevant subsystem must explicitly recognize `.telos` as a first-class Telos source file:

- parser/compiler source discovery;
- semantic analysis;
- incremental compilation;
- dependency/module graph construction;
- artifact generation;
- Archon `check`, `build`, `run`, and `test`;
- formatter;
- language server;
- documentation generation;
- test source discovery where applicable;
- package scaffolding.

`.telos` must pass through exactly the same parsing and semantic pipeline as another `.telos` source file. Its special behavior is its **namespace identity and discovery role**, not a different grammar.

---

## 11. Source and build-state distinction

The same token `.telos` deliberately has two filesystem forms:

```text
.telos/    directory → generated project state
.telos     file      → package/directory root source
```

Their interpretation is structural and unambiguous.

Example:

```text
parse/
├── .telos/              # build/state directory
└── src/
    ├── .telos           # source root for `parse`
    └── core/
        └── .telos       # source root for `parse.core`
```

The implementation must distinguish by filesystem object type and source-root context, not by filename alone.

---

## 12. Canonical examples

### Minimal library

```text
parse/
├── Archon.toml
├── .telos/
└── src/
    └── .telos
```

```text
src/.telos → parse
```

### Library plus executable

```text
parse/
├── Archon.toml
├── .telos/
└── src/
    ├── .telos
    └── main.telos
```

`src/.telos` provides the package/library root.

`src/main.telos` provides the conventional default executable.

### Larger package

```text
parse/
├── Archon.toml
├── .telos/
└── src/
    ├── .telos
    ├── main.telos
    ├── lexer.telos
    ├── parser/
    │   ├── .telos
    │   ├── grammar.telos
    │   └── state.telos
    └── core/
        ├── .telos
        ├── span.telos
        └── text/
            ├── .telos
            └── utf8.telos
```

Namespace mapping:

```text
src/.telos                     → parse
src/lexer.telos                → parse.lexer

src/parser/.telos              → parse.parser
src/parser/grammar.telos       → parse.parser.grammar
src/parser/state.telos         → parse.parser.state

src/core/.telos                → parse.core
src/core/span.telos            → parse.core.span

src/core/text/.telos           → parse.core.text
src/core/text/utf8.telos       → parse.core.text.utf8
```

`main.telos` remains the package's conventional executable entry according to existing executable semantics.

---

## 13. Required invariants

The implementation should enforce the following rules:

1. All Telos source uses `.telos`.
2. `package.ph`, `package.telos`, `.package.telos`, and legacy `.ph` conventions do not exist.
3. `<project-root>/.telos/` is generated project/build state.
4. `<package-source-root>/.telos` is the package root source.
5. `.telos` is ordinary Telos syntax with special namespace identity.
6. The containing directory determines the namespace represented by `.telos`.
7. `foo.telos` and `foo/.telos` represent the same namespace and may not coexist.
8. Nested `.telos` files provide recursively nested namespace roots.
9. `main.telos` remains the default executable entry convention for now.
10. The `.telos` package-root migration must not opportunistically redefine existing `main.telos` executable semantics.
11. Tooling must explicitly discover hidden `.telos` source files.
12. Package/build configuration remains in `Archon.toml`; `.telos` source files must not become configuration descriptors.
13. Generated state belongs under project-root `.telos/`, never in package-root `.telos` source files.
14. Filesystem-to-namespace resolution must be deterministic and must diagnose duplicate namespace claims.

## 14. Migration target

The essential migration is:

```text
OLD
src/package.ph

NEW
src/.telos
```

and:

```text
OLD
src/main.ph

NEW
src/main.telos
```

with ordinary sources similarly migrating:

```text
OLD
src/core/token.ph

NEW
src/core/token.telos
```

The important architectural change is not merely the extension rename. `src/.telos` becomes the canonical representation of the package namespace itself, eliminating the artificial `package` filename from the Telos module model.