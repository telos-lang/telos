# External dependency and core-surface authority

## Problem

The staged analyzer can now link modules inside one package and can preserve declaration identity across multiple indexed packages. It still cannot correctly analyze a real package that refers to dependency or implicit-prelude types.

For example, resolving `List<T>` by the spelling `"List"` would be architecturally invalid. The semantic identity must come from the actual declaration published by the canonical Universe/dependency package.

## Required design

The next workspace layer should separate three concepts:

1. **Indexed package** — declarations/modules formed with workspace-global IDs.
2. **Dependency map** — explicit mapping from an importing package to dependency package identities/namespaces.
3. **Core/prelude surface** — compiler-approved bindings derived from real indexed declarations.

Conceptually:

```text
WorkspaceGeneration
  packages: PackageId -> PackageIndex
  dependencies: PackageId -> DependencySet
  coreSurface: CoreSurface
```

A dependency entry must identify the actual target package, not merely carry a textual module prefix.

## Resolution order

A type/value lookup should eventually distinguish:

1. lexical/local scope;
2. explicitly imported local module bindings;
3. explicit external dependency imports;
4. compiler-defined implicit prelude/core bindings;
5. missing/ambiguous/inaccessible.

The prelude must not override explicit lexical bindings.

## Core surface

The initial core adapter should resolve canonical declarations such as the language's primitive/core identities from an indexed Universe package and publish their real `DeclarationId` values.

The exact initial list should be driven by compiler authority, not convenience. Likely early requirements include types needed by parser and semantic source such as:

- `Bool`
- `Int`
- `String`
- `Symbol`
- `List`
- `Option`
- `Unit`
- canonical `FieldKey` components

This list is a requirement inventory, not permission to create spelling-based identities.

## Verification requirements

Before real-package analysis:

- two packages indexed in different input orders must receive deterministic noncolliding semantic IDs within one generation;
- an external import resolves to the exact declaration identity in the dependency package;
- missing dependency/package/module/export paths produce distinct diagnostics;
- implicit core bindings resolve to actual indexed Universe declarations;
- local declarations can shadow implicit prelude names where language rules allow;
- the same core declaration observed through explicit import and prelude lookup has one semantic identity;
- no fallback creates a declaration identity from a string.
