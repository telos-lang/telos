# Reflection metadata as `data`

Status: ratified within the future proposal, revised 2026-11-06. Proposes converting
the module, package and project metadata types in
`packages/universe/src/reflection` from `native class` to `data`, and decides
which reflection types remain live classes. The `typing/` subfolder is deferred
(see [Deferred](#deferred)).

## The class test

- **REFL-CLASS-TEST.** A reflection type is a `class` only if it is a *live
  handle*: it has mutable or reloadable state, or its identity is held as a
  capability. Everything else is `data`: an immutable snapshot whose
  structural equality means "same facts".

By this test `Module`, `Package` and `Project` stay `native` classes. Their
members return `data`. `Module` is a mutable namespace, `Package` is a
`Module`, and `Project` carries a session-scoped identity.

- **REFL-VALUE-DATA.** The metadata types below are `native data`, the
  `Ordering` precedent: the VM constructs them, and they carry no interning or
  static-data guarantee. `intrinsic data` stays reserved for descriptors that
  need REFL-INTERNED ([reflection.md](reflection.md)). This reflects metadata
  being a cold path.

## Values

```telos
/// Whether an export is a value or type binding, or a re-exported child module.
native data ExportKind { Binding, Module }

/// Canonical text. `parse` normalizes once; accessors derive from the text.
native data Uri internal(text: String)
impl Uri {
  native Self.parse(_ text: String) -> Result<Uri, UriSyntaxError>
  const scheme -> Option<String> { … }
  const path -> String { … }
  native toString -> String
}

native data ModuleIdentity  internal(uri: Uri)
native data PackageIdentity internal(canonical: String)
native primitive class ProjectSessionToken internal {}

/// Stable identities may cross sessions; session-local identities may not.
native data ProjectIdentity internal {
  Stable(_ key: StableProjectIdentity)
  Session(_ session: ProjectSessionToken, _ local: Int)
}
impl ProjectIdentity {
  /// False for session-local identities, which must never be persisted.
  native isStable -> Bool
}

native data PackageAuthor(name: String, email: Option<String>, url: Option<Uri>)

native data PackageRequirement(
  alias: Symbol,
  package: String,
  versionRequirement: String,       // strings: the universe cannot depend on `semver`
  optional: Bool,
)

native data PackageInfo(
  name: String,
  namespace: Symbol,
  version: Option<String>,
  authors: PositionalPack<PackageAuthor>,
  description: Option<String>,
  license: Option<String>,
  homepage: Option<Uri>,
  repository: Option<Uri>,
  requirements: PositionalPack<PackageRequirement>,
  defaultEntry: Option<String>,
  identity: PackageIdentity,
)
```

`ProjectManifest` converts the same way. Its `entry` / `defaultEntry` and
`dependencyDeclarations` / `dependencies` pairs overlap. Before the shape is
final, check on the Rust side whether the second of each pair is derived from
the first. A derived member is an `impl` member, not a component.

```telos
native data ResolvedProjectDependency(
  alias: Symbol,
  requirement: Option<PackageRequirement>,
  packageInfo: PackageInfo,
  rootPackage: Package,
  origin: Uri,
)
```

- **REFL-IDENTITY-OPAQUE.** An identity has an `internal` constructor and no
  public components. Only `isStable` is observable. Opaque identity values
  still have semantically correct equality and hashing within their defined
  scope.
- **PROJECT-ID-SCOPE.** Ephemeral `ProjectIdentity` equality includes both
  session identity and local identity.
- **PROJECT-ID-NO-CROSS-SESSION.** Two ephemeral identities from different
  sessions never compare equal merely because their local integer IDs match.
- **PROJECT-ID-SESSION-OPAQUE.** The session token is not public reflection
  authority.
- **PROJECT-ID-NO-PERSIST-SESSION.** A session-local identity cannot be written
  into a portable artifact or durable metadata representation.
- **PROJECT-ID-STABLE-PORTABLE.** Only the stable case participates in durable
  cross-session identity. Its exact key source remains a separate metadata
  decision.

For example, `Session(S1, 17) != Session(S2, 17)` and
`Session(S1, 17) == Session(S1, 17)`. Neither session-scoped value is
portable.

## Dependencies and exports

```telos
/// Closed. A case is added when the loader emits another phase.
native data DependencyPhase  { Runtime }
/// One case per `RuntimeLinkedRead` variant.
native data DependencyReason { ValueImport, StaticConstant, ModuleImport }

native data ModuleDependency(module: Module, phase: DependencyPhase, reason: DependencyReason)

/// A descriptor, not a binding: it carries no value.
native data Export(name: Symbol, kind: ExportKind, module: Module)
impl Export {
  const isModule -> Bool  { kind == ExportKind::Module }
  const isBinding -> Bool { kind == ExportKind::Binding }
}
```

- **REFL-DEP-ENUMS.** `module_dependencies` (`telos-core/src/primitive/reflection.rs`)
  stamps every edge with the symbols `#runtime` and `#selectiveValueImport`,
  even for whole-module imports and static constants. `DependencyPhase` and
  `DependencyReason` replace both symbols, and the reason is chosen from the
  link read.
- **REFL-EXPORT-SPLIT.** `Export.value` read a live binding. A `data` snapshot
  of it would go stale, so the value moves to the module.
  `ExportTable` and `ChildModuleTable` are removed. Their `names` / `keys`
  members were duplicates, and `size`, `contains` and `descriptor` are `Map`
  operations.

## Live handles

```telos
native primitive class Module {
  native name -> Symbol
  native namespace -> Symbol
  native package -> Option<Package>
  native rootPackage -> Option<Package>
  native packageInfo -> Option<PackageInfo>
  native identity -> ModuleIdentity
  /// Immutable descriptors once the module is linked.
  native exports -> Map<Symbol, Export>
  /// Live value read.
  native export(_ name: Symbol) -> Option<Any>
  native dependencies -> PositionalPack<ModuleDependency>
  const uri -> Uri { identity.uri }
  doesNotUnderstand<A: CompletePack<Type>, R>(_ message: Message<A, R>) -> R   // DNU-GENERIC-FORM
}

native primitive class Package is Module {
  native parentPackage -> Option<Package>
  native children -> Map<Symbol, Module>
  const isRoot -> Bool { parentPackage.isNone }
}
```

`Package` keeps its narrowed overrides (`package`, `rootPackage`,
`packageInfo`). `Project` stays a `native class` with `manifest`,
`rootPackage`, `dependencies`, `developmentEntry` and `identity`.

- The `__exports__`, `__export__`, `__metadata__`, `__dependencies__`,
  `__uri__`, `__name__`, `__id__`, `__path__`, `__parent__`, `__children__`,
  `__version__`, `__namespace__` and `__understands__` members are removed
  after a search confirms the compiler and LSP don't call them.
  `__understands__` is replaced by the reified `Understands` / `Responds`
  checks.
- `Module#metadata -> Map<Dynamic, Dynamic>` is out of scope. It may later
  become a typed `attributes<A>()` (MTH-TYPED-ATTRIBUTES).
- `project.telos` has no `export Project`, unlike every sibling file. Fix it
  in the migration.

## Attributes

- **REFL-ATTRIBUTE-TRAIT.** The empty `native class Attribute` root is
  replaced by a marker trait:

  ```telos
  trait Attribute {}
  ```

  Applying `@X` requires `X |= Attribute`. Classes and `data` types can both
  be attributes, and `attributes<A>()` (methods.md) filters by reified type
  test. During migration the retention mechanism `Object#attachAttribute(_)`
  accepts any `Attribute`.

## Already ratified within the proposal; migration only

- `Selector`, `SelectorPattern` ([selectors.md](selectors.md)). The old
  `call` / `from` / `new` constructors taking `Dynamic` are removed. `parse`
  and `make` replace them.
- `Message<A, R>` ([typed-dispatch.md](typed-dispatch.md)).
- `implementation.telos` holds only a doc comment. Delete it. The
  implementation-kind type is `ImplementationKind` in
  [methods.md](methods.md).

## Deferred

The `typing/` subfolder is about 40 empty `class` husks. Most map to ratified
`data`, but converting them waits on
[probe 06](../probes/06-reification-and-descriptors.md): `Type` and
`TypeDescriptor` are two reflection ontologies, and descriptor equality does
not imply type equality. Fixed decisions that do not depend on it:

- **REFL-NO-INTERNAL-RESULT.** The `TypingInternalFailure`,
  `RelationInternalFailure` and `MemberInternalFailure` cases are removed.
  An internal fault is fatal, not a value (ERR-FATAL-NOT-ERROR).
- `TypingResult`, `TypeRelationResult` and `MemberLookupResult` become `data`
  sums. They remain only for tooling queries over non-ground source types
  (REFL-TOTAL).
- `TypeUse` is tooling-only and leaves the universe.
- `ReflectionCapability` stays a class, since it is an authority token.
- `Presence` is defined once in `structural.telos` and reused by reflection
  descriptors. Merging `ProductField` with `RecordFieldDescriptor` waits on
  probe 06.
- Gaps against the ratified `TypeDescriptor`: it has no case for `Dynamic`,
  type-level lambdas or `Self`, and nothing replaces `FieldSignature`.

## To verify before implementation

1. `data` supports components that are not public (REFL-IDENTITY-OPAQUE).
2. Child modules load eagerly. If loading is lazy, keep
   `child(_ name: Symbol) -> Option<Module>` instead of the `children` map.
3. Exports cannot be rebound after linking, so the `exports` snapshot stays
   valid.
4. `native data` and `intrinsic data` differ as assumed above.
5. The Rust side of the `ProjectManifest` overlaps.

## Cost

About 30 `UniverseKey` entries (`ExportKind` through `Uri`), their heap
variants (for example `Object::ModuleDependency`), their class slots in
`telos-core/src/universe/core_classes.rs`, and the natives in
`telos-core/src/primitive/reflection.rs` are replaced. Metadata is a cold
path, so no benchmark gate applies.

## Invariants

| ID | Statement |
|---|---|
| REFL-CLASS-TEST | a reflection type is a class only if it is a live handle |
| REFL-VALUE-DATA | metadata types are `native data` |
| REFL-IDENTITY-OPAQUE | identities are opaque; only `isStable` is observable |
| PROJECT-ID-SCOPE | ephemeral equality includes session and local identity |
| PROJECT-ID-NO-CROSS-SESSION | equal local integers do not equate different sessions |
| PROJECT-ID-SESSION-OPAQUE | session tokens do not grant public reflection authority |
| PROJECT-ID-NO-PERSIST-SESSION | session-local identities are nonportable |
| PROJECT-ID-STABLE-PORTABLE | only stable identities cross sessions |
| REFL-EXPORT-SPLIT | `Export` is a descriptor; the live value is read from the module |
| REFL-DEP-ENUMS | dependency phase and reason are sums, not symbols |
| REFL-ATTRIBUTE-TRAIT | `Attribute` is a marker trait |
| REFL-NO-INTERNAL-RESULT | typing result sums have no internal-failure case |

Future tests should compare same-session and cross-session ephemeral project
identities with reused local IDs, and verify that session identities are
rejected from portable artifact encoding while stable identities remain
eligible.
