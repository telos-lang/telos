# Universe Reflection Data Migration — Detailed Implementation Plan

**Repository:** `aureat/phalcom-lang`  
**Branch:** `main`  
**Repository anchor:** `ada585065dbb560620b2b0d75ccdca951203d45a`  
**Anchor commit:** `feat(universe): retire legacy canonical source tree`  
**Plan date:** 2026-10-25  
**Primary scope:** `packages/universe/src/reflection/**`, its native/runtime backing in `phalcom-core`, and the minimal semantic/native/artifact infrastructure required to make the source-owned model authoritative.

---

## 1. Purpose

This plan implements the reflection redesign identified in the current `universe` audit:

1. move immutable reflection records from bespoke Rust heap-object representations into Telos-owned `native data` declarations;
2. replace weak `String`/`Symbol` classification surfaces with typed Telos data domains where the classification is closed and public;
3. keep live runtime objects and semantic-authority handles native and opaque;
4. reduce primitive-per-field Rust code to a small validated materialization boundary;
5. make reflection caches use canonical typed identities rather than display strings or incidental heap addresses;
6. repair existing source/native contract mismatches before representation migration;
7. preserve public module paths, declaration names and selectors wherever compatible;
8. make the representation transition explicit in Universe/artifact compatibility rather than pretending an old class-backed image is interchangeable with a new data-backed image;
9. establish fast, focused verification at every slice so implementers do not need full workspace tests, full Universe rebuild loops, or long source-free end-to-end runs while doing ordinary implementation work.

This document is intended to be implementation-directive, not exploratory. Requirements labeled **MUST**, **MUST NOT**, **SHALL**, or **Gate** are architectural constraints for the implementing agent.

---

# 2. Current-main anchor and changed repository assumptions

The plan is intentionally anchored after the legacy Universe source retirement.

At `main@ada585065dbb560620b2b0d75ccdca951203d45a`:

```text
phalcom-modules/build.rs
    reads ../packages/universe/Archon.toml
    walks ../packages/universe/src
    generates universe_catalog.rs
    generates embedded_source(...)
```

The build script explicitly states:

> `packages/universe/src` is the only source of truth.

Therefore this implementation **MUST NOT** introduce or update a second Universe source tree, compatibility mirror, generated source copy, or synchronization ledger for `phalcom-core/core/universe`.

### Repository anchor files

The most important current blobs at the planning anchor are:

| File | Blob |
|---|---|
| `phalcom-modules/build.rs` | `5d94c3c3ac0b4c5d1bf237a4bd54cef3e5182242` |
| `phalcom-core/src/modules/reflection_cache.rs` | `e7f0aa3c4aaf03eb1e9e721aa6825fc47f1c6912` |
| `phalcom-core/src/heap/reflection.rs` | `4ac900ec199ddda67510e30f84548c1bd1073774` |
| `phalcom-core/src/primitive/reflection.rs` | `e70cef0998ccd92f720e2c529caf41fc347d8e52` |
| `phalcom-semantic/src/core_surface/conformance.rs` | `83249c6ee0d092ddb63d15bc2df86f7465cd7e92` |
| `phalcom-core/src/vm/data.rs` | `524c345ee2a200cd91d0f89e29dbaabdb478f0b5` |
| `phalcom-core/src/data.rs` | `b4e74e34fe8c216dc1beb6e696da44040c32777e` |
| `phalcom-core/src/modules/semantic_lowering.rs` | `55d302385c6242f6cbb68951e6f301cb7bf6afd9` |
| `phalcom-native-meta/src/universe.rs` | `776cb2ab00d5ccc18a1552d5602ff317945a4e74` |

If implementation starts after `main` advances, the implementer SHALL first compare these ownership points and update this plan only where the live architecture has materially changed. A shifted line number alone is not a reason to redesign the plan.

---

# 3. Current facts that constrain the implementation

## 3.1 Canonical source ownership is already correct

`phalcom-modules/build.rs` discovers the Universe directly from `packages/universe/src`. This migration therefore edits the production source authority directly.

**Consequence:** there is no shadow/source cutover phase in this plan.

---

## 3.2 The generic runtime `data` substrate already exists

The runtime already provides the machinery required for immutable reflection records:

```rust
pub struct RuntimeDataDescriptor {
    pub semantic_owner: DeclarationId,
    pub runtime_id: RuntimeDataDescriptorId,
    pub behavior_class: ClassId,
    pub exact_type: Option<RuntimeTypeRef>,
    pub layout: ProductLayoutId,
    pub component_slots: Option<Box<[u32]>>,
}
```

and:

```rust
pub fn register_data_from_spec(
    &mut self,
    spec: &DataDeclarationLoweringSpec,
) -> Result<ClassId, RuntimeError>
```

plus:

```rust
pub fn construct_data_value(
    &mut self,
    descriptor_id: RuntimeDataDescriptorId,
    components: Vec<Value>,
) -> Result<Value, RuntimeError>
```

and exact/generic construction via `DataConstructionLoweringSpec`.

This plan SHALL reuse that machinery. It SHALL NOT add a parallel “reflection record” storage engine.

---

## 3.3 Non-sum `data` already conforms as a class-shaped Universe nominal

`phalcom-semantic/src/core_surface/conformance.rs::source_nominal` currently classifies:

```text
non-sum data -> SourceNominalKind::Class
sum data     -> SourceNominalKind::Enum
```

The same conformance path currently requires ordinary `UniverseBindingKind::Class` rows to be source-declared `native`.

That gives the migration bridge:

```text
native class Foo
    ->
native data Foo(...)
```

without requiring an immediate redesign of `UniverseBindingKind`.

**Requirement:** the first representation migration for existing canonical reflection bindings SHALL use `native data`, not ordinary non-native `data`, unless the same slice deliberately changes and proves the Universe native-conformance rule.

---

## 3.4 Current reflection cache identity is too weak

Current `ReflectionCache` is effectively:

```rust
pub struct ReflectionCache {
    uris: HashMap<String, ObjRef>,
    module_identities: HashMap<String, ObjRef>,
    package_identities: HashMap<String, ObjRef>,
    project_identities: HashMap<String, ObjRef>,
    package_infos: HashMap<String, ObjRef>,
    project_manifests: HashMap<String, ObjRef>,
    export_tables: HashMap<ObjRef, ObjRef>,
    child_module_tables: HashMap<ObjRef, ObjRef>,
    projects: HashMap<String, ObjRef>,
}
```

Current implementations derive several keys from display strings such as `identity.to_string()` or project/manifest names.

This is contrary to the existing modularity-reflection architecture and must be corrected as part of this work.

---

## 3.5 Current source/native contracts contain real mismatches

The live declarations and primitives currently disagree in several places.

### `Module.namespace`

Source:

```telos
native namespace -> Symbol
```

Runtime:

```rust
Ok(Value::symbol(ns).wrap_some()?)
```

or `None`.

**Required semantic decision:** the public API SHALL become `Option<Symbol>` unless the architecture can prove every `Module` necessarily has package namespace information. Current runtime behavior and standalone-module semantics favor `Option<Symbol>`.

### `Module.metadata`

Source:

```telos
native metadata -> Map
native __metadata__ -> Map
```

Runtime currently extracts only the `documentation` attribute and returns `Option<String>`.

This is not a representation bug. It is a public-contract bug.

### `Module.__understands__(Selector)`

Source accepts `Selector`, while the runtime currently accepts symbol/string-like values and interns them.

The protocol boundary must become actually selector-typed.

### `ProjectManifest.source`

Source:

```telos
native source -> Uri
```

Runtime returns a `String`.

### `ResolvedProjectDependency.origin`

Source:

```telos
native origin -> Uri
```

Runtime returns a `Symbol`.

The correct target is neither of these. The concept is package provenance/origin.

### `ModuleDependency.reason`

Source:

```telos
native reason -> String
```

Runtime returns a `Symbol`.

The target should be a typed dependency-reason domain.

### `Export.kind`

Source:

```telos
native kind -> ExportKind
```

Runtime returns a raw symbol (`#binding` or `#module`).

These mismatches MUST be corrected before deleting legacy native representations.

---

# 4. Architectural requirements

## AR-01 — One source authority

`packages/universe/src/**` SHALL be the sole declaration source for public Universe reflection types.

No generated duplicate source declarations are permitted.

---

## AR-02 — Canonical authority flows one way

The authority direction SHALL remain:

```text
compiler / linker / resolver / VM authority
            |
            v
reflection projection
            |
            v
Telos-visible reflection values
```

Reflection values MUST NOT become a source from which compiler, linker, package, type, proof, or artifact authority is reconstructed.

Forbidden:

```text
PackageInfoDescriptor
    -> Telos PackageInfo
    -> later parse PackageInfo back into PackageInfoDescriptor
```

---

## AR-03 — Representation is selected by semantics

Use the following rule:

| Semantic category | Representation |
|---|---|
| immutable descriptive record | `native data` initially |
| closed public classification/outcome | `data` or `native data` where canonical native binding requires it |
| live namespace/environment | native class |
| semantic/compiler authority | opaque native handle |
| live indexed view | native class/view, with source-owned derived methods |
| derived convenience behavior | Telos `impl` |

Do not migrate a type merely to reduce Rust code if doing so makes an authority forgeable.

---

## AR-04 — Existing canonical reflection bindings migrate through `native data`

For existing `UniverseKey` reflection declarations such as `PackageInfo`, `PackageAuthor`, `PackageRequirement`, `ProjectManifest`, `ResolvedProjectDependency`, `ModuleDependency`, `Export`, and `ExportKind`, migration SHALL preserve the existing canonical declaration owner and name.

Use:

```telos
native data ...
```

rather than creating a new helper type under another module and aliasing it.

---

## AR-05 — No bespoke record heap type after successful migration

After a record has been migrated and all consumers are updated, the corresponding dedicated Rust payload and `Object::*` variant SHALL be removed.

Example final state:

```text
PackageAuthorObject          removed
Object::PackageAuthor        removed
Heap::package_author(...)    removed
PackageAuthor getter natives removed
```

The migration MUST NOT leave permanent dual storage.

---

## AR-06 — Native producers construct by declaration/component identity, never unchecked slot numbers

Native reflection production MUST NOT depend on “component 0 is name, component 1 is email” as an unverified convention.

The construction boundary SHALL resolve a source-owned data declaration and validate component names/identities before calling generic data construction.

At minimum, the bridge MUST reject:

- unknown component name;
- duplicate component;
- missing required component;
- component count mismatch;
- declaration not registered;
- descriptor/layout mismatch.

A source field rename or removal must fail a focused contract test rather than silently misconstruct a value.

---

## AR-07 — Extend generic data runtime metadata rather than adding reflection-only layout knowledge

`register_data_from_spec` already receives:

```rust
DataDeclarationLoweringSpec {
    owner,
    layout,
    components,
}
```

The preferred implementation is to retain enough generic declaration-component metadata in `RuntimeDataRegistry` to support safe named native construction.

Recommended shape:

```rust
#[derive(Clone, Debug)]
pub struct RuntimeDataComponent {
    pub id: DataComponentId,
    pub local_name: Box<str>,
    pub logical_index: u32,
}

#[derive(Clone, Debug)]
pub struct RuntimeDataDeclaration {
    pub owner: DeclarationId,
    pub behavior_class: ClassId,
    pub components: Box<[RuntimeDataComponent]>,
}

pub struct RuntimeDataRegistry {
    declarations: HashMap<DeclarationId, RuntimeDataDeclaration>,
    // existing descriptor maps...
}
```

This is generic runtime `data` metadata, not reflection-specific metadata.

---

## AR-08 — Provide one validated native-to-data materialization seam

Preferred API:

```rust
impl VM {
    pub(crate) fn construct_registered_data_named<'a>(
        &mut self,
        owner: &DeclarationId,
        fields: impl IntoIterator<Item = (&'a str, Value)>,
    ) -> Result<Value, RuntimeError>;
}
```

or an equivalent API with stronger component IDs.

Internally:

```text
DeclarationId
    -> registered RuntimeDataDeclaration
    -> validate field set
    -> map names to logical components
    -> fixed RuntimeDataDescriptorId
    -> construct_data_value(...)
```

For generic data, use the existing `DataConstructionLoweringSpec` path instead. Do not broaden the first helper into a second type-instantiation engine.

---

## AR-09 — Reflection cache values become `Value`

A cache containing reflected data SHALL not assume every cached value is an `ObjRef`.

Preferred direction:

```rust
HashMap<Key, Value>
```

not:

```rust
HashMap<Key, ObjRef>
```

This preserves compatibility with:

- heap-backed positive-arity data;
- immediate/nullary data singletons;
- future representation optimizations.

GC rooting MUST be updated accordingly.

---

## AR-10 — Reflection cache keys use canonical identity types

Target keys:

```rust
module_identities: HashMap<ModuleId, Value>
package_identities: HashMap<PackageArtifactIdentity, Value>
project_identities: HashMap<ProjectIdentity, Value>

package_infos: HashMap<PackageArtifactIdentity, Value>

export_tables: HashMap<ModuleId, Value>
child_module_tables: HashMap<ModuleId, Value>
```

For project manifest/project caches, use a canonical project identity/generation owned by the project subsystem.

If current `ProjectIdentity` alone cannot distinguish semantic manifest generations in the same VM/session, use the existing project/runtime generation authority rather than inventing a reflection-only integer.

Display strings MUST NOT be cache keys where a typed identity exists.

---

## AR-11 — Display formatting is not identity

The following are forbidden as semantic cache keys:

```rust
identity.to_string()
format!("mod:{id}")
project.name.clone()
manifest.name.clone()
```

unless the value is explicitly only a presentation cache.

---

## AR-12 — Stable export descriptors retain live value resolution

`Export` should become an immutable record for:

```text
name
kind
module
```

but `Export.value` SHALL remain a live native operation.

Invariant:

```text
descriptor identity is stable
exported mutable binding value is not snapshotted
```

---

## AR-13 — Deterministic ordering remains explicit

The migration must preserve deterministic ordering for:

- export names;
- child module names;
- package requirements;
- resolved project dependencies;
- metadata attributes where the source model defines or canonicalizes order.

Do not expose `HashMap` iteration order.

---

## AR-14 — Metadata becomes a typed public model

`Module.metadata` SHALL no longer claim `Map` while returning documentation text.

Target concepts:

```telos
data MetadataValue { ... }
data Attribute(...)
data ModuleMetadata(...)
```

The exact `MetadataValue` variants SHALL be derived from the portable/retained metadata domain, not from arbitrary AST implementation details.

Documentation becomes one derived query over metadata, not the only retained value.

---

## AR-15 — Dependency categories remain separate

The implementation SHALL keep these domains distinct:

```text
Project manifest dependency declaration
PackageInfo durable package requirement
ResolvedProjectDependency
ModuleDependency
```

A path dependency MUST NOT be serialized as a fake registry requirement with `"*"` merely to fit `PackageRequirement`.

---

## AR-16 — Closed classifications use real types, not magic strings/symbols

Target closed domains include:

```text
ExportKind
PackageOrigin
DependencyPhase
DependencyReason
TypingProfile
ReflectionCapability descriptor
typing/relation/member outcome families
```

Rust enums that already represent the same domain should map directly to these values.

Do not create a second taxonomy whose spelling is only “similar”.

---

## AR-17 — Capability descriptors are not authority tokens

A source-visible enum value such as:

```text
ReflectionCapability::InspectProofs
```

only describes a capability.

It MUST NOT grant that capability.

`TypingContext` or the trusted runtime context remains the authority-bearing native object.

---

## AR-18 — Type descriptors stay opaque

`TypeDescriptor` and other canonical semantic handles MUST NOT become reconstructible Telos data trees.

Public structured observations may be data; canonical semantic identity remains native/compiler-owned.

---

## AR-19 — Artifact incompatibility is explicit

Changing canonical Universe declarations from native classes with bespoke heap payloads to `native data` changes semantic/runtime representation assumptions and likely changes Universe source/interface/semantic digests.

The implementation MUST NOT:

- force old and new artifacts to compare equal;
- suppress source/interface digest changes;
- reuse an old Universe artifact merely because names/selectors match;
- add “class-or-data” permanent fallback branches.

The correct outcome is:

```text
new source
 -> new canonical image identity/digests
 -> old incompatible artifact rejected or not selected
```

If a toolchain schema/ABI field is already the owner of such compatibility, use it. Do not add a reflection-specific compatibility version unless existing compatibility fields cannot express the change.

---

## AR-20 — Public compatibility is preserved separately from artifact compatibility

Preserve where possible:

```text
module path
declaration name
selector name
observable return semantics
```

Representation is allowed to change.

For deliberate public-type corrections (`Symbol` -> `PackageOrigin`, etc.), make the change explicitly and update all source consumers in the same or immediately dependent slice.

---

## AR-21 — Fast gates are mandatory

Every slice SHALL have:

1. `cargo check` on directly affected crates;
2. one or more focused tests selecting a known nonzero number of tests;
3. no full workspace test;
4. no broad Universe/SlotMap end-to-end run as a normal iteration gate.

Long source-free artifact certification belongs only at final integration/release certification, not ordinary implementation loops.

---

# 5. Target type classification

| Current declaration | Target representation | Keep native authority? | Notes |
|---|---|---:|---|
| `Module` | native class | yes | live namespace/runtime state |
| `Package` | native class | yes | live module/package hierarchy |
| `Project` | native class | yes | active development environment |
| `PackageAuthor` | `native data` | producer only | ordinary immutable record |
| `PackageRequirement` | `native data` | producer only | preserve current public fields initially |
| `PackageInfo` | `native data` | producer/cache only | durable immutable package projection |
| `ProjectManifest` | `native data` | producer/cache only | immutable validated development snapshot |
| `ResolvedProjectDependency` | `native data` | producer only | typed origin |
| `ModuleDependency` | `native data` | producer only | typed phase/reason |
| `ExportKind` | `native data` sum | only construction/registration | existing canonical native binding |
| `Export` | `native data` + native `value` | live value read | descriptor immutable, value live |
| `ExportTable` | native class/view | yes | indexed live reflection view |
| `ChildModuleTable` | native class/view | yes | indexed live package child view |
| `ModuleIdentity` | opaque native value | yes | typed `ModuleId` payload |
| `PackageIdentity` | opaque native value | yes | typed `PackageArtifactIdentity` payload |
| `ProjectIdentity` | opaque native value | yes | typed project identity payload |
| `Uri` | opaque/hybrid native value | yes | canonical parsing/normalization |
| `Attribute` | data/native-data | producer only | typed metadata projection |
| typing result families | data sums | native producer | public query outcome algebra |
| `ReflectionCapability` | data sum/descriptor | authority stays native | descriptor is not a grant |
| `TypeDescriptor` | native handle | yes | canonical semantic authority |
| `TypingContext` | native handle | yes | snapshot/capability authority |

---

# 6. Source model prototypes

These snippets lock the intended semantic shapes. Minor syntax adaptation is allowed only where required by the current parser; field names, ownership, and authority boundaries are not optional.

## 6.1 `PackageAuthor`

```telos
@!documentation("Structured package authorship metadata.")

from .uri import Uri

native data PackageAuthor(
  name: String,
  email: Option<String>,
  url: Option<Uri>
)

export PackageAuthor
```

No native getters should remain after this declaration is active.

---

## 6.2 `PackageRequirement`

First migration preserves current public semantics:

```telos
@!documentation("Durable package dependency requirement descriptor.")

native data PackageRequirement(
  alias: Symbol,
  package: String,
  versionRequirement: String,
  optional: Bool
)

export PackageRequirement
```

Do **not** combine this representation migration with a `Version`/`VersionRequirement` public API redesign. That can be a later type-strengthening slice.

---

## 6.3 `PackageInfo`

```telos
@!documentation("Durable package artifact metadata.")

from .package_author import PackageAuthor
from .package_identity import PackageIdentity
from .package_requirement import PackageRequirement
from .uri import Uri

native data PackageInfo(
  name: String,
  namespace: Symbol,
  version: Option<String>,
  authors: (*: PackageAuthor),
  description: Option<String>,
  license: Option<String>,
  homepage: Option<Uri>,
  repository: Option<Uri>,
  requirements: (*: PackageRequirement),
  defaultEntry: Option<String>,
  identity: PackageIdentity
)

impl PackageInfo {
  toString -> String {
    "<PackageInfo " + name + ">"
  }
}

export PackageInfo
```

If tuple-empty normalization means the `(*: T)` runtime representation is `Unit`, preserve the existing language-level tuple semantics. Do not special-case empty authors/requirements inside reflection storage.

---

## 6.4 Dependency classifications

Create source-owned closed domains under reflection, for example:

```telos
data PackageOrigin {
  Builtin
  Workspace
  Path
  Registry
  Vendored
  Embedded
}

data DependencyPhase {
  Runtime
}

data DependencyReason {
  BindingRead
  StaticConstantRead
  ModuleRead
}
```

The exact reason names SHALL be derived from canonical linker/runtime read categories. Do not preserve the current behavior where every linked read is labeled `#selectiveValueImport`.

If richer canonical reason metadata already exists when implementation begins, map that directly.

---

## 6.5 `ModuleDependency`

```telos
from .module import Module
from .dependency_phase import DependencyPhase
from .dependency_reason import DependencyReason

native data ModuleDependency(
  module: Module,
  phase: DependencyPhase,
  reason: DependencyReason
)

export ModuleDependency
```

---

## 6.6 `ProjectManifest`

Initial representation:

```telos
native data ProjectManifest(
  name: String,
  namespace: Symbol,
  version: Option<String>,
  authors: (*: PackageAuthor),
  description: Option<String>,
  license: Option<String>,
  homepage: Option<Uri>,
  repository: Option<Uri>,
  source: Uri,
  entry: Option<String>,
  defaultEntry: Option<String>,
  dependencyDeclarations: (*: ProjectDependencyDeclaration)
)

impl ProjectManifest {
  dependencies -> (*: ProjectDependencyDeclaration) {
    dependencyDeclarations
  }

  toString -> String {
    "<ProjectManifest " + name + ">"
  }
}
```

The current `dependencies`/`dependencyDeclarations` duplicate native getter pair should collapse to one stored component plus a source method/alias.

---

## 6.7 Project dependency declaration

Do not force path and registry declarations into `PackageRequirement`.

Target:

```telos
data ProjectDependencyDeclaration {
  Registry(
    alias: Symbol,
    package: String,
    requirement: String
  )

  Path(
    alias: Symbol,
    source: Uri
  )
}
```

If the public project-manifest contract cannot be changed in the first migration slice, keep the existing `PackageRequirement` view temporarily **only as a compatibility projection** and introduce the typed declaration in a separate explicitly scheduled slice. Do not continue producing `"*"` as if it were the canonical meaning of a path dependency.

---

## 6.8 `ResolvedProjectDependency`

```telos
native data ResolvedProjectDependency(
  alias: Symbol,
  requirement: Option<PackageRequirement>,
  packageInfo: PackageInfo,
  rootPackage: Package,
  origin: PackageOrigin
)

export ResolvedProjectDependency
```

---

## 6.9 `ExportKind`

Because `ExportKind` is already a canonical `UniverseKey`/native binding, use a native sum during the migration:

```telos
native data ExportKind {
  Binding
  Module
}
```

If native sum representation requires existing ADT registration rather than generic record registration, use `VM::construct_variant_value` and the canonical variant registry. Do not encode `Binding`/`Module` as symbols behind an `ExportKind` return annotation.

---

## 6.10 `Export`

```telos
from .export_kind import ExportKind
from .module import Module

native data Export(
  name: Symbol,
  kind: ExportKind,
  module: Module
)

impl Export {
  native value -> Dynamic

  isModule -> Bool {
    match kind {
      ExportKind::Module => true
      ExportKind::Binding => false
    }
  }

  isBinding -> Bool {
    match kind {
      ExportKind::Binding => true
      ExportKind::Module => false
    }
  }
}

export Export
```

Only `value` should require native runtime binding lookup after migration.

---

# 7. Rust materialization substrate

## 7.1 Extend generic runtime data registration

Modify:

```text
phalcom-core/src/data.rs
phalcom-core/src/vm/data.rs
```

to retain declaration component metadata.

Recommended API:

```rust
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct RuntimeDataComponent {
    pub id: DataComponentId,
    pub local_name: Box<str>,
    pub logical_index: u32,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct RuntimeDataDeclaration {
    pub owner: DeclarationId,
    pub behavior_class: ClassId,
    pub components: Box<[RuntimeDataComponent]>,
}
```

`VM::register_data_from_spec` SHALL register this schema before or with descriptor registration.

Registration MUST be idempotent. Re-registration of the same `DeclarationId` with a different component schema is an internal consistency error.

Recommended invariant:

```rust
same owner
    => same ordered (DataComponentId, local_name, logical_index)
```

---

## 7.2 Named component construction

Implement a generic helper.

Pseudo-code:

```rust
pub(crate) fn construct_registered_data_named<'a>(
    &mut self,
    owner: &DeclarationId,
    fields: impl IntoIterator<Item = (&'a str, Value)>,
) -> Result<Value, RuntimeError> {
    let declaration = self
        .data_registry
        .declaration(owner)
        .ok_or_else(|| RuntimeError::Internal(
            format!("data declaration {owner} is not registered")
        ))?
        .clone();

    let descriptor = self
        .data_registry
        .descriptor_by_declaration(owner)
        .ok_or_else(|| RuntimeError::Internal(
            format!("fixed data descriptor {owner} is not registered")
        ))?;

    let mut values = vec![Value::nil(); declaration.components.len()];
    let mut seen = vec![false; declaration.components.len()];

    for (name, value) in fields {
        let component = declaration
            .components
            .iter()
            .find(|component| component.local_name.as_ref() == name)
            .ok_or_else(|| RuntimeError::Internal(
                format!("unknown data component {owner}.{name}")
            ))?;

        let index = usize::try_from(component.logical_index)
            .map_err(|_| RuntimeError::Internal("component index overflow".into()))?;

        if seen[index] {
            return Err(RuntimeError::Internal(
                format!("duplicate data component {owner}.{name}")
            ));
        }

        seen[index] = true;
        values[index] = value;
    }

    if seen.iter().any(|seen| !*seen) {
        return Err(RuntimeError::Internal(
            format!("missing data component while constructing {owner}")
        ));
    }

    self.construct_data_value(descriptor, values)
}
```

Production implementation should use an indexed component lookup rather than a linear scan if this becomes hot. The first requirement is correctness and one source of layout authority.

---

## 7.3 Reflection-specific wrapper

A small reflection helper may wrap the generic data API, but it MUST NOT own field layouts.

Example:

```rust
pub(crate) fn package_author_value(
    vm: &mut VM,
    author: &PackageAuthorDescriptor,
) -> PhResult<Value> {
    let owner = reflection_declaration("package_author", "PackageAuthor");

    let name = vm.alloc_string_value(author.name.clone());
    let email = option_string(vm, author.email.as_deref())?;
    let url = option_uri(vm, author.url.as_deref())?;

    vm.construct_registered_data_named(
        &owner,
        [
            ("name", name),
            ("email", email),
            ("url", url),
        ],
    )
    .map_err(Into::into)
}
```

The bridge may name public fields, but the source-owned runtime declaration decides their logical component identity and layout.

---

# 8. Reflection cache redesign

## 8.1 Immediate target

Refactor `ReflectionCache` away from string identity and universal `ObjRef`.

Illustrative target:

```rust
#[derive(Debug, Default)]
pub struct ReflectionCache {
    uris: HashMap<CanonicalUriKey, Value>,

    module_identities: HashMap<ModuleId, Value>,
    package_identities: HashMap<PackageArtifactIdentity, Value>,
    project_identities: HashMap<ProjectIdentity, Value>,

    package_infos: HashMap<PackageArtifactIdentity, Value>,
    project_manifests: HashMap<ProjectManifestCacheKey, Value>,

    export_tables: HashMap<ModuleId, Value>,
    child_module_tables: HashMap<ModuleId, Value>,

    projects: HashMap<ProjectIdentity, ObjRef>,
}
```

`Project` remains a live native object and may stay `ObjRef`.

`ProjectManifestCacheKey` MUST be a project-owned semantic/runtime identity. It MUST NOT be `String` project name.

---

## 8.2 Cache tracing

Once values are cached, tracing must root heap-backed `Value`s and harmlessly ignore immediate data singletons.

Implement one helper and use it consistently, for example:

```rust
fn trace_cached_value(value: Value, push: &mut impl FnMut(ObjRef)) {
    if let Some(object) = value.gc_obj_ref() {
        push(object);
    }
}
```

Use the actual existing GC-aware value accessor if a stronger helper already exists.

Do not manually interpret `Value` tag bits in `ReflectionCache`.

---

## 8.3 Identity payload improvements

Do not immediately delete opaque identity objects. Improve their native payloads first.

### `PackageIdentityObject`

Target:

```rust
pub struct PackageIdentityObject {
    pub identity: PackageArtifactIdentity,
}
```

not:

```rust
pub struct PackageIdentityObject {
    pub identity_str: String,
}
```

### `ModuleIdentityObject`

Target should retain the canonical `ModuleId`, plus a lazily/materialized `Uri` only if that is actually needed.

### `ProjectIdentityObject`

Retain the typed `ProjectIdentity` or project-owned durable identity rather than a display string.

This allows equality/hash/caching to be based on the real authority.

---

# 9. Work breakdown

The implementation is intentionally sliced so each stage can compile and prove correctness quickly.

---

# Slice R0 — Baseline, contract tests, and drift lock

## Goal

Create focused tests that capture the current public/native mismatches and the migration invariants before moving representation.

## Files

```text
phalcom-core/tests/core/modules/reflection.rs
phalcom-core/tests/core/modules/project_reflection.rs
phalcom-core/src/primitive/reflection.rs
phalcom-semantic/tests/semantic/integration/native_conformance.rs
```

Potentially add:

```text
phalcom-core/tests/core/modules/reflection_contract_types.rs
```

if keeping the contract tests separate improves readability.

## Required tests

Add focused tests for:

1. `Module.namespace` return domain;
2. `ProjectManifest.source` runtime type;
3. `ResolvedProjectDependency.origin` runtime type;
4. `ModuleDependency.reason` runtime type;
5. `Export.kind` runtime type;
6. `Module.metadata` real result type;
7. `__understands__` consuming an actual `Selector`.

Tests may initially fail if written before R1. They should be committed with the corresponding repair or kept local until the repair compiles; do not leave red main.

## New invariant test

Add a source/native reflection contract test that enumerates the migrated reflection selectors and validates the declared result family against runtime construction.

This does not need to become a general-purpose dependent-type validator in R0. A table-driven regression for known high-risk reflection selectors is acceptable.

## Fast gate

```bash
cargo check -p phalcom-semantic --lib
cargo check -p phalcom-core --lib
cargo test -p phalcom-semantic --test semantic test_native_surface_conformance -- --nocapture
cargo test -p phalcom-core --test core test_module_reflection_contract -- --nocapture
cargo test -p phalcom-core --test core test_project_reflection_contract -- --nocapture
```

**Gate rule:** verify each filtered test command reports at least one executed test. `0 passed; 0 failed; N filtered out` is not evidence.

## Exit criteria

- mismatches are encoded as explicit tests or documented pending failures tied to R1;
- no representation migration yet;
- `cargo check` remains clean.

---

# Slice R1 — Repair source/native public contracts without representation changes

## Goal

Make the current native-class implementation semantically honest before converting storage.

## R1.1 `Module.namespace`

Change source:

```telos
native namespace -> Option<Symbol>
```

and retain runtime behavior.

Update callers if any source assumes an unconditional symbol.

Do not change runtime to invent a namespace for standalone modules.

---

## R1.2 `ProjectManifest.source`

Keep the public source type:

```telos
source -> Uri
```

Change Rust storage/materialization to store or derive a canonical `Uri` value instead of returning a raw String.

Preferred short-term internal payload:

```rust
pub source: ObjRef // UriObject
```

until `ProjectManifest` moves to data.

`get_or_create_project_manifest` SHALL call the canonical URI materializer.

---

## R1.3 `ResolvedProjectDependency.origin`

Change public API to:

```telos
origin -> PackageOrigin
```

Introduce `PackageOrigin`.

If a source-owned sum cannot yet be constructed safely at this stage, introduce the type and construction helper in R2 and keep R1/R2 in one commit series. Do not temporarily relabel the symbol as `Uri`.

---

## R1.4 `ModuleDependency.reason`

Do not change source from `String` to `Symbol` just to match the current implementation.

Introduce the typed target:

```telos
reason -> DependencyReason
phase -> DependencyPhase
```

The current constant `#selectiveValueImport` assignment is not sufficient. Map real `RuntimeLinkedRead` categories.

Minimum correct initial mapping:

```text
RuntimeLinkedRead::Binding        -> BindingRead
RuntimeLinkedRead::StaticConstant -> StaticConstantRead
RuntimeLinkedRead::Module         -> ModuleRead
```

If “phase” is always runtime in the current linked runtime graph, `DependencyPhase` may initially contain only `Runtime`.

---

## R1.5 `Export.kind`

Introduce a real `ExportKind` value.

Do not annotate a symbol as `ExportKind`.

---

## R1.6 `Module.metadata`

Replace the incorrect `Map` declaration.

If the full typed metadata implementation is scheduled for R7, use an explicit transitional API only if necessary, e.g.:

```telos
native documentation -> Option<String>
```

and remove/withhold `metadata` until the typed model exists.

Preferred approach: implement the typed metadata model in R7 and make R1 change the current declaration so it no longer lies.

There SHALL NOT be a released state where `metadata -> Map` returns `Option<String>`.

---

## R1.7 `__understands__`

Resolve the supplied `Selector` through the selector object/canonical selector API.

Do not continue accepting arbitrary String as a hidden compatibility behavior unless explicitly specified.

## Fast gate

```bash
cargo check -p phalcom-modules
cargo check -p phalcom-semantic --lib
cargo check -p phalcom-core --lib

cargo test -p phalcom-core --test core test_module_reflection_contract -- --nocapture
cargo test -p phalcom-core --test core test_project_reflection_contract -- --nocapture
cargo test -p phalcom-core --lib standalone_module_package_info_is_none -- --nocapture
```

## Exit criteria

All reflection source signatures touched in R1 agree with runtime values.

No class-to-data migration begins before this gate is green.

---

# Slice R2 — Generic native construction of registered data

## Goal

Create the reusable substrate that allows Rust to materialize source-defined immutable data without bespoke heap structs.

## Files

```text
phalcom-core/src/data.rs
phalcom-core/src/vm/data.rs
phalcom-core/tests/core/language/data_runtime.rs
```

Potentially:

```text
phalcom-core/src/vm/reflection_data.rs
```

for thin helper adapters only.

## Requirements

1. retain `DataDeclarationLoweringSpec.components` in runtime registry;
2. idempotently validate declaration schema;
3. provide named native construction;
4. do not expose physical word offsets to reflection producers;
5. use the existing `ProductLayout` / `ProductStorage` path;
6. generic/exact specialization continues to use `DataConstructionLoweringSpec`;
7. no changes to language-level `data` equality/hash semantics are permitted for this feature.

## Tests

Add:

```text
registered_data_named_construction_maps_by_component_name
registered_data_named_construction_rejects_unknown_component
registered_data_named_construction_rejects_duplicate_component
registered_data_named_construction_rejects_missing_component
data_declaration_reregistration_rejects_schema_drift
```

Also retain existing GC proof.

## Fast gate

```bash
cargo check -p phalcom-core --lib

cargo test -p phalcom-core --test core \
  registered_data_named_construction \
  -- --nocapture

cargo test -p phalcom-core --test core \
  data_packed_value_slot_keeps_gc_child_alive \
  -- --nocapture
```

If the substring selection runs multiple small related tests, that is acceptable.

## Exit criteria

Rust can construct a fixed source-defined `data` record by declaration identity and named components without bespoke heap storage.

---

# Slice R3 — Convert leaf records: `PackageAuthor`, `PackageRequirement`

## Goal

Prove the migration pattern on the least-connected reflection records.

## Source changes

```text
packages/universe/src/reflection/package-author.ph
packages/universe/src/reflection/package-requirement.ph
```

Convert to `native data`.

## Rust changes

Replace:

```text
PackageAuthorObject
PackageRequirementObject
```

construction in `ReflectionCache` with the generic data materializer.

Temporarily leave old object variants present only if another consumer still requires them during the same slice. They MUST be deleted before the slice closes unless an explicit tracked dependent slice requires a short compatibility staging commit.

## Consumer changes

Audit:

```text
vm.heap.package_author(...)
vm.heap.package_requirement(...)
Object::PackageAuthor
Object::PackageRequirement
```

All read consumers should stop inspecting reflection heap structs.

The authoritative Rust-side descriptor remains:

```text
PackageAuthorDescriptor
PackageRequirementDescriptor
```

Reflection is projection only.

## Cache policy

`PackageAuthor`/`PackageRequirement` do not require global canonical interning unless public semantics promise object identity stability.

Do not invent interning solely because the old constructor happened to allocate a heap object.

## Tests

Add field-observation tests through normal Telos sends, not heap accessors.

Example assertions:

```text
author.name
author.email
author.url
requirement.alias
requirement.package
requirement.versionRequirement
requirement.optional
```

No test should use `vm.heap.package_author(...)` after migration.

## Fast gate

```bash
cargo check -p phalcom-native-meta
cargo check -p phalcom-semantic --lib
cargo check -p phalcom-core --lib

cargo test -p phalcom-semantic --test semantic test_native_surface_conformance -- --nocapture
cargo test -p phalcom-core --test core package_info -- --nocapture
```

Use the actual current package-info test filter; confirm nonzero execution.

## Exit criteria

- source declarations are `native data`;
- all getters are generated by `data`;
- bespoke object payloads/getter primitives are gone for these two types;
- runtime behavior is source-visible and type-correct.

---

# Slice R4 — Typed dependency and export classifications

## Goal

Eliminate raw Symbol/String taxonomies.

## Add source files

Recommended:

```text
packages/universe/src/reflection/package-origin.ph
packages/universe/src/reflection/dependency-phase.ph
packages/universe/src/reflection/dependency-reason.ph
```

Expose them from:

```text
packages/universe/src/reflection/package.ph
```

## `ExportKind`

Convert:

```text
native class ExportKind
```

to canonical native sum data.

Implement native production through canonical ADT/variant registration and:

```rust
VM::construct_variant_value(...)
```

or the existing nullary variant fast path.

Do not introduce a reflection-only enum representation.

## `ModuleDependency`

Convert to `native data`.

Map real runtime linked-read shape.

## `ResolvedProjectDependency.origin`

Begin returning `PackageOrigin`.

## Tests

Add exact case tests:

```text
binding export -> ExportKind::Binding
module export  -> ExportKind::Module

binding linked read        -> DependencyReason::BindingRead
static constant linked read -> DependencyReason::StaticConstantRead
module linked read          -> DependencyReason::ModuleRead
```

At least one test must pattern-match the returned Telos data value rather than only compare `toString`.

## Fast gate

```bash
cargo check -p phalcom-semantic --lib
cargo check -p phalcom-core --lib

cargo test -p phalcom-core --test core test_module_reflection_contract -- --nocapture
cargo test -p phalcom-semantic --test semantic test_native_surface_conformance -- --nocapture
```

## Exit criteria

No `#binding`, `#module`, `#workspace`, or dependency-reason magic symbol crosses the public reflection API for these fields.

---

# Slice R5 — Convert `Export`

## Goal

Make export descriptors source-shaped data while preserving live binding resolution.

## Source

Convert `Export` to `native data(name, kind, module)` and move `isModule` / `isBinding` into Telos.

Keep only:

```telos
native value -> Dynamic
```

## Rust

`ExportTable` stores `Value` descriptors rather than `ObjRef`-specific `ExportObject` handles.

`export_value` must read the three data fields through a stable internal representation seam or, preferably, retain the minimum live lookup authority separately.

### Preferred design

Do not read the public Telos data back into authority.

Instead make `Export.value` native dispatch resolve from:

```text
receiver's source-owned immutable fields
```

only if those fields are non-authoritative keys (`Module` object + name), and validate that the receiver is the canonical runtime `Export` data declaration.

This is one of the few acceptable reflection-value-to-live-query paths because the data carries the explicit public lookup key, not compiler semantic authority.

Alternative: maintain a cache-side map from canonical Export data value identity to live runtime export reference. Use this only if data equality/identity makes direct keying safe and simpler.

## Required invariant

```text
Export descriptor: immutable
Export.value: current live binding
```

## Fast test

Add a fixture with a mutable exported binding:

1. obtain descriptor;
2. read value;
3. mutate binding;
4. retain same descriptor;
5. read changed value.

Command:

```bash
cargo test -p phalcom-core --test core export_descriptor_live_value -- --nocapture
```

## Exit criteria

- `ExportObject` deleted;
- `isModule`/`isBinding` native primitives deleted;
- only live value resolution remains native.

---

# Slice R6 — Convert `PackageInfo` and typed cache identity

## Goal

Move the primary durable package reflection record to source data and correct cache identity.

## Source

Convert `PackageInfo` to `native data`.

## Rust

`ReflectionCache::get_or_create_package_info` becomes a `Value` producer.

Key by:

```rust
PackageArtifactIdentity
```

not `identity.to_string()`.

### Required cache proof

Two `PackageInfoDescriptor`s with the same display `name` but different artifact identity must not collide.

Two requests for the same `PackageArtifactIdentity` must return the same cached reflected value if canonical descriptor identity is part of the public contract.

## Consumer rewrite

Current tests/readers that do:

```rust
vm.heap.package_info(obj).name
```

must instead use:

- the authoritative `PackageInfoDescriptor` before reflection materialization; or
- normal runtime sends when testing reflection output.

No internal compiler/runtime policy may read public `PackageInfo` data as its source of truth.

## Fast tests

Add:

```text
package_info_cache_uses_artifact_identity_not_display_name
package_info_same_identity_reuses_reflection_value
package_info_fields_match_descriptor
```

Gate:

```bash
cargo check -p phalcom-core --lib
cargo test -p phalcom-core --test core package_info_cache -- --nocapture
cargo test -p phalcom-core --test core test_module_reflection_contract -- --nocapture
```

## Exit criteria

`PackageInfoObject` and its getter primitives are gone.

---

# Slice R7 — `ProjectManifest`, dependency declaration model, and `ResolvedProjectDependency`

## Goal

Move project-descriptive state to source-owned data without conflating development input with durable package requirements.

## Part A — `ProjectManifest` representation

Convert to `native data`.

`source` must be a real `Uri`.

`dependencies` should become a source method returning the stored dependency declaration collection.

## Part B — dependency declaration model

Replace path-dependency fabrication.

Current behavior that converts path dependency to:

```text
package = alias
versionRequirement = "*"
```

MUST be removed as canonical reflection semantics.

Materialize:

```text
ProjectDependencyDeclaration::Path
ProjectDependencyDeclaration::Registry
```

from `phalcom_modules::manifest::DependencySpec`.

If backward compatibility requires `dependencyDeclarations -> (*: PackageRequirement)` for one transition, provide a separately named compatibility projection and mark it deprecated in source docs. Do not make the lossy form the underlying stored value.

## Part C — `ResolvedProjectDependency`

Convert to `native data`.

Map `PackageOrigin` from actual resolution provenance.

Do not hardcode every resolved dependency to `Workspace` if the resolver has richer provenance.

## Cache correction

Current `project_manifests: HashMap<String, ObjRef>` keyed by name is forbidden.

Use project identity/generation authority.

## Tests

Add:

```text
project_manifests_with_same_name_different_identity_do_not_collide
project_manifest_source_is_uri
project_manifest_path_dependency_preserves_path_origin
project_manifest_registry_dependency_preserves_requirement
resolved_dependency_origin_is_typed
```

Gate:

```bash
cargo check -p phalcom-modules
cargo check -p phalcom-core --lib

cargo test -p phalcom-core --test core test_project_reflection_contract -- --nocapture
cargo test -p phalcom-core --test core project_manifest_ -- --nocapture
```

## Exit criteria

- `ProjectManifestObject` gone;
- `ResolvedProjectDependencyObject` gone;
- no name-keyed manifest cache;
- no fake `"*"` path requirement as canonical representation.

---

# Slice R8 — Typed module metadata

## Goal

Replace the incorrect `Map`/documentation-only metadata surface with a faithful immutable public projection.

## Source model

Recommended:

```telos
data MetadataValue {
  Unit
  Bool(_ value: Bool)
  Int(_ value: Int)
  Float(_ value: Float)
  String(_ value: String)
  Symbol(_ value: Symbol)
  // add only variants actually supported by retained metadata
}

data Attribute(
  name: Symbol,
  arguments: (*: MetadataValue)
)

data ModuleMetadata(
  attributes: (*: Attribute)
)
```

If attributes have target/scope information in the retained metadata model, include it explicitly.

Do not expose parser-only source ranges or compiler-private AST nodes unless the public metadata specification explicitly owns them.

## Module API

Target:

```telos
native metadata -> ModuleMetadata
native __metadata__ -> ModuleMetadata
```

or `Option<ModuleMetadata>` if “no metadata object” is semantically preferable.

Prefer a non-optional empty metadata value if it simplifies users and accurately models the domain.

Derived convenience:

```telos
impl ModuleMetadata {
  documentation -> Option<String> {
    // inspect typed attributes
  }
}
```

## Rust

Materialize the full retained metadata set.

Delete the special-case native `documentation` extraction from `module_metadata`.

## Tests

Use a fixture with:

- documentation;
- one non-documentation attribute;
- multiple literal argument types.

Assert both are visible.

Fast gate:

```bash
cargo check -p phalcom-core --lib
cargo test -p phalcom-core --test core module_metadata -- --nocapture
```

## Exit criteria

No public method claims `Map` unless it actually returns a Map. Documentation is no longer the only reflected metadata.

---

# Slice R9 — Opaque identity payloads and URI canonicalization

## Goal

Remove display-string identity from native reflection objects while keeping identity values opaque.

## `ModuleIdentityObject`

Store canonical `ModuleId`.

`toString` derives presentation.

`uri` derives/caches canonical logical URI.

## `PackageIdentityObject`

Store `PackageArtifactIdentity`.

## `ProjectIdentityObject`

Store typed `ProjectIdentity` or the project subsystem's durable reflected identity.

Do not expose raw `ResolvedProjectId` numbers as stable textual identity.

## `UriObject`

Replace “raw arbitrary string equals URI identity” with a canonical URI key/value.

If a dedicated canonical URI type does not exist, create a small native internal type that:

- normalizes scheme;
- preserves canonical logical form;
- handles file URI construction centrally;
- implements Eq/Hash independently of incidental source spelling where required.

`Module.uri` and `ProjectManifest.source` SHALL use the same constructor path.

## Cache keys

Use typed identity payloads directly.

## Tests

Add:

```text
package_identity_cache_does_not_depend_on_to_string
module_uri_and_manifest_source_use_canonical_uri_constructor
same_module_id_reuses_module_identity
distinct_project_identity_same_name_does_not_collide
```

## Fast gate

```bash
cargo check -p phalcom-modules
cargo check -p phalcom-core --lib
cargo test -p phalcom-core --test core identity -- --nocapture
```

## Exit criteria

No reflection identity cache is keyed by a display string when typed identity exists.

---

# Slice R10 — Typing reflection outcome algebra

## Goal

Replace empty subclass families with typed algebraic results while keeping semantic authority native.

This slice is intentionally after the modular reflection substrate is stable.

## Source targets

### Typing result

Conceptual target:

```telos
data TypingResult<T> {
  Known(_ value: T)
  Unknown(_ failure: RelationFailure)
  Invalid(_ error: TypingError)
  Unavailable(_ reason: ReflectionUnavailable)
  Cancelled
  BudgetExceeded
  InternalFailure(_ error: ReflectionInternalFailure)
}
```

### Type relation

```telos
data TypeRelationResult {
  Satisfied(_ evidence: RelationEvidence)
  Rejected(_ failure: RelationFailure)
  DynamicBoundary(_ boundary: DynamicBoundary)
  Blocked(_ failure: RelationFailure)
  Cancelled
  BudgetExceeded
  InternalFailure(_ error: ReflectionInternalFailure)
}
```

### Member lookup

Use the same explicit closed-result principle.

### Capability/profile descriptors

```telos
data TypingProfile {
  RuntimeMinimal
  RuntimePublic
  ToolingDebug
  Proof
}

data ReflectionCapability {
  ObservePublicTypes
  ObserveSignatures
  ConstructTypeForms
  EvaluateRelations
  ObserveSourceUses
  ObservePrivateTypes
  ValidateRuntimeValues
  InspectProofs
  InvokeReflectively
  ObserveImplementationProvenance
}
```

Again: these are descriptive values, not grants.

## Native objects that remain

```text
TypingContext
TypeDescriptor
KindDescriptor where backed by canonical semantic handles
RelationEvidence if it carries unforgeable proof authority
```

Evidence may expose source-owned descriptive projections, but the proof handle itself remains opaque.

## Gate

Because much of the typing source is currently shell declarations, this slice should add narrow unit tests for result construction/pattern matching rather than large runtime typing scenarios.

Fast commands:

```bash
cargo check -p phalcom-semantic --lib
cargo check -p phalcom-core --lib
cargo test -p phalcom-semantic --test semantic runtime_reflection -- --nocapture
```

Add a dedicated small test module if the existing filter would select too much.

## Exit criteria

Public query result classes no longer rely on “subclass name means tag”.

---

# Slice R11 — Retire remaining bespoke reflection heap records

## Goal

Complete cleanup only after all producers and consumers use the new model.

## Remove migrated structs from

```text
phalcom-core/src/heap/reflection.rs
```

Expected removals include:

```text
ProjectManifestObject
PackageInfoObject
PackageAuthorObject
PackageRequirementObject
ResolvedProjectDependencyObject
ModuleDependencyObject
ExportObject
```

Keep only genuinely live/native view/authority structs.

Likely retained:

```text
ProjectObject
ExportTableObject
ChildModuleTableObject
ModuleIdentityObject
PackageIdentityObject
ProjectIdentityObject
UriObject
```

subject to earlier slices.

## Remove corresponding variants/imports/accessors from

```text
phalcom-core/src/heap/object.rs
phalcom-core/src/heap/mod.rs
phalcom-core/src/heap/accessors.rs
phalcom-core/src/heap/trace.rs
phalcom-core/src/value/mod.rs
phalcom-core/src/value/render.rs
phalcom-core/src/artifact/capture.rs
```

## Remove getter primitives

From:

```text
phalcom-core/src/primitive/reflection.rs
```

delete primitive-per-field functions for data-owned fields.

Keep only:

- live operations;
- canonicalization/authority operations;
- selector/URI/identity functions that genuinely require native access.

## Gate

Use static search as a fast closure proof:

```bash
rg 'PackageInfoObject|PackageAuthorObject|PackageRequirementObject|ProjectManifestObject|ResolvedProjectDependencyObject|ModuleDependencyObject|ExportObject' \
  phalcom-core
```

Expected: zero results, except migration documentation/tests intentionally naming deleted symbols.

Then:

```bash
cargo check -p phalcom-core --lib
cargo test -p phalcom-core --test core test_module_reflection_contract -- --nocapture
cargo test -p phalcom-core --test core test_project_reflection_contract -- --nocapture
```

## Exit criteria

There is one runtime representation for each migrated record.

---

# Slice R12 — Artifact and compatibility closure

## Goal

Prove the representation migration integrates with existing compiler-artifact compatibility without making every development iteration run a long artifact scenario.

## Requirements

1. canonical Universe source/interface/semantic digest changes are accepted and recorded;
2. the change participates in existing `CanonicalCompatibilityIdentity` inputs;
3. no compatibility field is manually pinned to the old value;
4. old incompatible Universe artifacts are rejected/not selected;
5. source-free artifact loader reconstructs the source-defined data declaration semantics through existing artifact data/ADT metadata paths;
6. no reflection-specific ad hoc artifact section is added for these data records.

## Fast tests

Prefer synthetic compatibility tests in:

```text
phalcom-compiler-artifact
phalcom-core artifact validation unit tests
```

rather than a full fresh-process Universe artifact build.

Add a test equivalent to:

```text
reflection_declaration_shape_change_changes_compatibility
```

using a minimal synthetic identity or digest input.

Reuse existing unit coverage around:

```text
CanonicalCompatibilityIdentity
native_catalog_fingerprint_participates_in_compatibility
```

If the representation change is already captured by source/interface/semantic digests, prove that and do not add a new ABI field.

## Final bounded integration test

Only once after the implementation series is otherwise green, run one targeted source/artifact parity test that exercises reflection data materialization.

Do not make this a per-slice gate.

The parity program should cover:

```text
PackageInfo
ProjectManifest or package metadata
ExportKind
ModuleDependency
one data field getter
one live Export.value read
```

The source and artifact VM outputs must match semantically.

---

# 10. Fast verification matrix

The following commands are the default implementation loop.

## Compiler checks

```bash
cargo check -p phalcom-modules
cargo check -p phalcom-native-meta
cargo check -p phalcom-semantic --lib
cargo check -p phalcom-core --lib
```

Run only the crates touched by the current slice plus direct downstream crates.

## Canonical source/native conformance

```bash
cargo test -p phalcom-semantic \
  --test semantic \
  test_native_surface_conformance \
  -- --nocapture
```

Expected: nonzero test count.

## Module reflection

```bash
cargo test -p phalcom-core \
  --test core \
  test_module_reflection_contract \
  -- --nocapture
```

## Project reflection

```bash
cargo test -p phalcom-core \
  --test core \
  test_project_reflection_contract \
  -- --nocapture
```

## Standalone behavior

```bash
cargo test -p phalcom-core \
  --lib \
  standalone_module_package_info_is_none \
  -- --nocapture
```

## Data GC substrate

```bash
cargo test -p phalcom-core \
  --test core \
  data_packed_value_slot_keeps_gc_child_alive \
  -- --nocapture
```

## Data registry identity

```bash
cargo test -p phalcom-core \
  --test core \
  p4_registry_separates_declaration_class_from_exact_descriptors \
  -- --nocapture
```

### Test discipline

Do not run:

```bash
cargo test --workspace
```

as a normal development gate.

Do not repeatedly run multi-minute fresh-process artifact/SlotMap tests while changing field shapes or primitive getters.

Use compiler errors plus the focused tests above to converge first.

---

# 11. Acceptance invariants

These are closure requirements for the overall program.

## INV-01 — Sole source ownership

Every migrated public reflection record is structurally declared in:

```text
packages/universe/src/reflection/**
```

and no Rust struct duplicates its public component schema as a second source of truth.

---

## INV-02 — Canonical declaration identity

Migration preserves the existing declaration owner/name for existing canonical reflection types.

Example:

```text
universe.reflection.package_info::PackageInfo
```

remains that declaration.

Do not create `PackageInfoData` and wrap/alias it.

---

## INV-03 — No raw display identity

No cache uses a display string where a typed identity is available.

---

## INV-04 — No unchecked native slot construction

All native creation of source-defined data is schema-validated.

---

## INV-05 — Data storage is generic

Migrated records use:

```text
RuntimeDataDescriptor
ProductLayout
ProductStorage
DataObject / DataSingleton
```

not new reflection-specific heap layouts.

---

## INV-06 — Reflection does not become authority

No compiler/linker/type/package resolver logic treats Telos reflection records as canonical input.

---

## INV-07 — Live export semantics

`Export.value` observes current runtime binding state.

---

## INV-08 — Typed classifications

No public API claims `ExportKind`, `PackageOrigin`, `DependencyPhase`, or `DependencyReason` while returning String/Symbol.

---

## INV-09 — Metadata fidelity

`Module.metadata` exposes all retained public metadata allowed by the contract, not only documentation.

---

## INV-10 — Dependency distinctions survive

Path declaration, registry requirement, resolved dependency and module read are separate concepts.

---

## INV-11 — Opaque authority remains opaque

Users cannot fabricate a `PackageIdentity`, `ModuleIdentity`, `ProjectIdentity`, `TypingContext`, or canonical `TypeDescriptor` merely by constructing descriptive data.

---

## INV-12 — GC correctness

Cached data values keep all referenced heap values alive.

---

## INV-13 — Determinism

Reflection iteration order is deterministic and independent of Rust `HashMap` iteration.

---

## INV-14 — Artifact incompatibility is not hidden

Old incompatible artifacts are rejected/not selected rather than silently interpreted under the new declaration representation.

---

## INV-15 — No permanent dual representation

The final tree has one implementation path per migrated reflection record.

---

# 12. Forbidden implementation shortcuts

The implementing agent MUST NOT use any of the following shortcuts.

### 12.1 “Make source match whatever Rust returns”

Do not change:

```text
origin -> Uri
```

to:

```text
origin -> Symbol
```

only because the current payload stores a symbol.

Fix the semantic model.

---

### 12.2 Field-order native ABI

Do not write permanent code such as:

```rust
construct_data_value(id, vec![name, namespace, version, authors, ...])
```

without validating the source component mapping.

---

### 12.3 Reparse `toString`

Do not store typed identity and later recover it from `toString`.

---

### 12.4 Reflection-specific product storage

Do not add:

```text
ReflectionRecordObject
ReflectionRecordLayout
ReflectionValueSlots
```

The generic data/product substrate already exists.

---

### 12.5 Broad `Dynamic` to avoid typing work

Do not replace problematic field types with `Dynamic` simply to make the migration compile.

---

### 12.6 Permanent class/data compatibility branches

Do not leave:

```rust
match value {
    Object::PackageInfo(old) => ...
    Object::Data(new) => ...
}
```

as the final architecture.

Short staging branches are acceptable only inside a bounded migration commit and must have a named removal gate.

---

### 12.7 New `UniverseKey` for every helper type by default

Source-owned helper data types do not automatically need canonical native keys.

Add a `UniverseKey` only when a real bootstrap/native-identity requirement exists.

---

### 12.8 Full-workspace testing as substitute for focused proof

A broad build passing does not prove:

- cache identity;
- live export semantics;
- typed origin;
- metadata fidelity;
- data GC rooting.

Use focused tests.

---

# 13. Detailed file impact map

## Universe source

Primary edits:

```text
packages/universe/src/reflection/package-author.ph
packages/universe/src/reflection/package-requirement.ph
packages/universe/src/reflection/package-info.ph
packages/universe/src/reflection/project-manifest.ph
packages/universe/src/reflection/resolved-project-dependency.ph
packages/universe/src/reflection/module-dependency.ph
packages/universe/src/reflection/export-kind.ph
packages/universe/src/reflection/export.ph
packages/universe/src/reflection/module.ph
packages/universe/src/reflection/attribute.ph
packages/universe/src/reflection/package.ph
```

New likely modules:

```text
packages/universe/src/reflection/package-origin.ph
packages/universe/src/reflection/dependency-phase.ph
packages/universe/src/reflection/dependency-reason.ph
packages/universe/src/reflection/metadata-value.ph
packages/universe/src/reflection/module-metadata.ph
packages/universe/src/reflection/project-dependency-declaration.ph
```

Typing phase:

```text
packages/universe/src/reflection/typing/result.ph
packages/universe/src/reflection/typing/evidence.ph
packages/universe/src/reflection/typing/context.ph
```

---

## Generic data runtime

```text
phalcom-core/src/data.rs
phalcom-core/src/vm/data.rs
phalcom-core/tests/core/language/data_runtime.rs
```

---

## Reflection runtime

```text
phalcom-core/src/modules/reflection_cache.rs
phalcom-core/src/primitive/reflection.rs
phalcom-core/src/modules/materialize.rs
phalcom-core/src/heap/reflection.rs
phalcom-core/src/heap/object.rs
phalcom-core/src/heap/mod.rs
phalcom-core/src/heap/accessors.rs
phalcom-core/src/heap/trace.rs
phalcom-core/src/value/mod.rs
phalcom-core/src/value/render.rs
phalcom-core/src/artifact/capture.rs
```

---

## Module/package authority

```text
phalcom-modules/src/package_info.rs
phalcom-modules/src/manifest.rs
phalcom-modules/src/identity.rs
```

Only change these where the canonical domain itself needs strengthening. Do not move public reflection behavior into `phalcom-modules`.

---

## Native metadata/conformance

```text
phalcom-native-meta/src/universe.rs
phalcom-semantic/src/core_surface/conformance.rs
phalcom-semantic/tests/semantic/integration/native_conformance.rs
```

Avoid widening `UniverseBindingKind` unless a concrete migration requirement cannot be expressed through the current `native data` classification.

---

# 14. Commit strategy

Use small architectural commits that leave the tree buildable.

Recommended sequence:

```text
test(reflection): lock source-native reflection contracts
fix(reflection): align public runtime reflection result types
feat(data): retain registered declaration component schema
feat(data): construct fixed data values by named components
refactor(reflection): migrate package author and requirement to native data
feat(reflection): type export and dependency classifications
refactor(reflection): migrate export descriptors to data
refactor(reflection): migrate package info to source-owned data
refactor(reflection): migrate project manifest and resolved dependency data
feat(reflection): expose typed module metadata
refactor(reflection): key caches by canonical typed identity
refactor(reflection): retain typed opaque identity payloads
feat(reflection): model typing query outcomes as data
refactor(reflection): retire bespoke reflection heap records
test(artifact): prove reflection representation compatibility boundary
```

Do not combine all source conversion and all heap cleanup into one giant commit. Compiler errors are much easier to localize when each migrated type closes fully before moving to the next cluster.

---

# 15. Implementation ordering rationale

The ordering is intentional.

### First: contract truth

Representation work on top of incorrect public signatures makes failures ambiguous. R1 establishes what values mean.

### Second: generic materialization

Without R2, each `native data` conversion would be tempted to introduce one-off construction code.

### Third: leaf records

`PackageAuthor` and `PackageRequirement` prove the pattern with minimal graph impact.

### Fourth: typed classifications

`ExportKind`, origins and dependency reasons eliminate weak string/symbol semantics before aggregate records depend on them.

### Fifth: aggregate records

`PackageInfo` and project descriptors become straightforward projections after the substrate exists.

### Sixth: metadata and identity tightening

These require more semantic decisions and are easier after the simple record path is proven.

### Last: typing reflection

The typing area is currently mostly declarative shells and has a larger semantic-authority surface. It should reuse the established data/result boundary, not be the experiment that invents it.

---

# 16. Definition of done

The reflection migration is complete only when all of the following are true:

- `packages/universe/src` remains the sole Universe source authority;
- immutable reflection record shapes live in Telos `native data`;
- Rust no longer contains bespoke public-field structs for migrated records;
- source/native return contracts agree;
- typed classifications replace raw public magic symbols/strings;
- `ReflectionCache` uses typed identities and caches `Value` where representation can be data;
- `PackageInfo` cache identity is `PackageArtifactIdentity`;
- project manifest cache identity is project-owned and not name-based;
- `ProjectManifest.source` is truly `Uri`;
- project path dependencies are not represented canonically as `versionRequirement = "*"`;
- `Export.value` remains live;
- `Module.metadata` returns an honest typed metadata model;
- opaque identities hold typed canonical authority rather than display strings;
- typing result families are proper closed outcomes, while `TypingContext`/`TypeDescriptor` remain authority-bearing native handles;
- focused source/native, reflection, data-GC and identity tests pass;
- artifact compatibility reflects the changed Universe representation;
- grep confirms obsolete reflection heap objects/getter primitives are gone;
- no full-workspace or long-running test is required for ordinary slice completion.

---

# 17. Minimal final acceptance command set

After all slices are complete and before broader CI:

```bash
cargo check -p phalcom-modules
cargo check -p phalcom-native-meta
cargo check -p phalcom-semantic --lib
cargo check -p phalcom-core --lib

cargo test -p phalcom-semantic \
  --test semantic \
  test_native_surface_conformance \
  -- --nocapture

cargo test -p phalcom-core \
  --test core \
  test_module_reflection_contract \
  -- --nocapture

cargo test -p phalcom-core \
  --test core \
  test_project_reflection_contract \
  -- --nocapture

cargo test -p phalcom-core \
  --lib \
  standalone_module_package_info_is_none \
  -- --nocapture

cargo test -p phalcom-core \
  --test core \
  data_packed_value_slot_keeps_gc_child_alive \
  -- --nocapture
```

Then run the newly added focused filters for:

```text
named data construction
typed ExportKind
typed ModuleDependency
PackageInfo cache identity
ProjectManifest cache identity
typed metadata
live Export.value
artifact compatibility identity
```

Only after these pass should the implementer spend time on a single bounded source/artifact parity certification run.

---

# 18. Principal implementation directive

The most important design rule for the implementer is:

> **Make Telos source own the shape and ordinary behavior of reflection values, while Rust retains only the authority that cannot safely or conveniently live in source.**

Do not interpret “retain as much source as possible” as “move semantic authority into Telos records.” The correct architecture is a narrow native projection boundary feeding strong source-owned data models.

The desired end state is:

```text
compiler / linker / resolver / VM
        |
        | canonical facts and handles
        v
small native reflection bridge
        |
        | validated source-owned constructors
        v
Telos data / result algebra
        |
        | source-defined convenience behavior
        v
ordinary user/tooling code
```

That architecture uses the data system the repository now has, materially reduces bespoke runtime surface area, preserves canonical semantic authority, aligns with source-free artifact work, and makes future reflection APIs substantially easier to extend without adding another Rust heap type and primitive family for every public record.
