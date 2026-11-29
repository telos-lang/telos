# Reflection metadata and live handles

Status: **authoritative for Telos NEXT**, accepted 2026-11-16; ratified metadata buildwork consolidated 2026-11-29.

Semantic ownership: the current Universe metadata values and the live
`Module`, `Package`, and `Project` reflection handles.

This specification deliberately describes the current accepted surface. The
older buildwork proposal that removes `ExportTable`, all double-underscore
compatibility members, and several live accessors remains a future cleanup
proposal, not current semantics.

## 1. Value versus live-handle rule

Immutable reflected facts are represented primarily as `data`. Runtime
entities whose identity denotes a live namespace/workspace remain classes.

Current live handles are:

- `Module`;
- `Package <: Module`;
- `Project`;
- `ReflectionCapability`;
- live table/route helper classes where the API is inherently a runtime view.

This distinction is semantic: copying a metadata value does not manufacture a
new live module or project identity.

## 2. URI

`Uri` is structured normalized data with three variants:

```telos
native data Uri {
  WithAuthority(...)
  Absolute(...)
  Opaque(...)
}
```

`Uri.parse` validates and normalizes input. `toString` reconstructs canonical
text from the structured components. Scheme text is normalized lowercase.

## 3. Identity values

- `ModuleIdentity` is opaque native data and exposes its canonical `uri`.
- `PackageIdentity` is an opaque durable package identity.
- `ProjectIdentity` has `Stable` and `Session` cases.
- `ProjectSessionToken` is an identity-bearing runtime token.
- `ProjectIdentity.isStable` is true only for the stable case.

A session-local project identity is not portable merely because its local
integer happens to match one in another session.

## 4. Package/project metadata

Current immutable metadata includes:

- `PackageAuthor`;
- `PackageRequirement`;
- `PackageInfo`;
- `ProjectManifest`;
- `ProjectDependencyDeclaration`;
- `ResolvedProjectDependency`;
- `ModuleMetadata`;
- metadata attribute/target/value records.

Semantic versions remain strings at the Universe metadata boundary so the
Universe does not depend on an external semver package.

`ProjectManifest.dependencies` is a derived view of
`dependencyDeclarations`; both do not represent independent dependency sets.

## 5. Exports

`ExportKind` has exactly:

```telos
native data ExportKind {
  Binding
  Module
}
```

`Export(name, kind, module)` is a metadata descriptor. Its `value` accessor
is intentionally live: reading the descriptor does not freeze the exported
runtime value.

`ExportTable` remains a live class in the current API and provides names,
keys, size, containment, descriptor lookup, and value lookup.

The future proposal to replace `ExportTable` with a plain Map is not current
authority.

## 6. Module dependencies

`ModuleDependency` records:

```telos
native data ModuleDependency(
  module: Module,
  phase: DependencyPhase,
  reason: DependencyReason,
)
```

The currently accepted closed vocabularies are:

```telos
native data DependencyPhase { Runtime }

native data DependencyReason {
  BindingRead
  StaticConstantRead
  ModuleRead
}
```

## 7. Module

`Module` is a canonical live runtime object. Its public reflective surface
includes logical name/namespace, package relations, package info, exports,
module metadata, dependencies, URI, and `ModuleIdentity`.

Module dispatch behavior is specified by
[Module functions and module behavior](../callables/functions.md).

The `__exports__`, `__export__`, `__understands__`, `__metadata__`,
`__dependencies__`, `__uri__`, `__name__`, `__id__`, and `__path__`
members are compatibility/internal hooks in the current source. Their presence
does not make them the preferred public reflection protocol and they may be
removed by a later accepted migration.

## 8. Package

`Package` is a `Module` with narrowed package relations, child-module access,
root-package information, package metadata, and `isRoot`.

The canonical package child surface is currently
`children -> Map<Symbol, Module>`. `ChildModuleTable` may remain present as a
compatibility reflection type, but it is not the canonical Package accessor.

## 9. Project

`Project` is a live active-development handle exposing:

- name and namespace;
- validated `ProjectManifest`;
- root package;
- resolved dependencies;
- optional development entry module identity;
- `ProjectIdentity`.

A Project value is not portable project metadata merely because some of its
components are portable.

## 10. Attributes and reflection values

The current Universe attribute root is the marker trait:

```telos
trait Attribute {}
```

Reflection uses immutable descriptor data such as `AttributeApplicationDescriptor` and metadata value/target records. `ReflectionCapability` remains a live class because it denotes authority rather than immutable facts.

The general rule remains: immutable reflected facts are data; live namespace/workspace/authority handles remain classes.

## 11. Normative invariants

| ID | Rule |
|---|---|
| META-LIVE-HANDLE | Module, Package and Project are live identity-bearing runtime handles |
| META-URI-STRUCTURED | Uri is normalized structured data, not an unvalidated String alias |
| META-IDENTITY-OPAQUE | module/package/project identity constructors are not general public fabrication APIs |
| META-PROJECT-SESSION | session project identity includes session authority and is nonportable |
| META-EXPORT-DESCRIPTOR | Export describes an exported entry; its value accessor remains live |
| META-EXPORT-TABLE-CURRENT | ExportTable remains part of the current accepted module reflection API |
| META-DEPENDENCY-TYPED | dependency phase/reason are typed data, not ad-hoc symbols |
| META-INTERNAL-HOOKS | double-underscore members are compatibility/internal hooks, not preferred public protocol |
| META-ATTRIBUTE-TRAIT | Attribute is a marker trait, not a live reflection class |
| META-REFLECTION-CAPABILITY-LIVE | ReflectionCapability remains a live authority-bearing class |
