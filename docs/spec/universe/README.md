# Telos Universe Package — Architecture and Semantic Contract

> **Migration scope:** existing semantic contract retained; not a fresh implementation certification. Newer accepted product, callable, type-form, reflection and diagnostic owners take precedence where their contracts overlap.

- **Status:** Authoritative design specification
- **Scope:** Builtin package identity, source ownership, module/package semantics, prelude policy,
  semantic integration, runtime bootstrap, reflection, and tooling
- **Canonical package:** `universe`

---

The structured error data used by the reserved bottom calls are owned by the
canonical Universe package; their payload and runtime semantics are specified
in [Bottom Intrinsics](../lang/intrinsics/README.md).

## 1. Purpose

Telos has one canonical builtin package:

```telos
universe
```

`universe` contains the language/runtime substrate and everything distributed as part of the default
Telos platform. It is not a compatibility namespace, a synthetic compiler module, or a
presentation-only facade. It is a real package in the module graph, composed of real packages and
modules with real source units, declarations, exports, source locations, runtime module objects, and
reflection identities.

The governing invariant is:

> Every builtin declaration, module, package, runtime behavior, reflection product, semantic
> identity, and tooling location must refer to the same canonical Universe module graph.

Different compiler/runtime layers may project different representations of one entity, but they must
not create competing builtin ownership models.

This document defines that contract. It intentionally does not enumerate the full API of the
Universe library, define every native primitive ABI, or prescribe patch-by-patch implementation
work. The source-visible UTF-8 text contract is owned by [Text and String Model](text.md); the
public type-reflection API is
owned by [Runtime Typing Reflection](../lang/reflection/runtime-typing.md).

## Source authority and migration status

This specification defines the approved canonical architecture. The module and declaration examples below describe the **TARGET** identity unless explicitly marked **CURRENT**. A TARGET identity may already be the CURRENT owner (see the table below); where it is not, the CURRENT owner is the one in the table. They do not claim that every target path is already authored.

The builtin Universe is authored in `packages/universe/src/`. `telos-modules/build.rs` validates `packages/universe/Archon.toml` against the shared builtin package descriptor and derives the module catalog and embedded-source lookup from that source tree. This is the only source authority for `UniverseSourceProvider`, source bootstrap, and native-key source paths. `ProjectIdentity::Universe` remains the builtin identity; loading the manifest through the ordinary filesystem project loader still produces a resolved filesystem project, not the builtin.

The obsolete source package at `telos-core/core/universe/` has been retired and must remain absent. Do not restore, mirror, or route production code through that path. The distinct Rust runtime substrate at `telos-core/src/universe/` remains in use. Older implementation and migration records may mention the retired path as historical evidence; current authority notes in those records supersede their staged-tree instructions.

| Declaration | CURRENT owner (`packages/universe/src`) | TARGET canonical owner | Status |
|---|---|---|---|
| `Object` | `universe.object::Object` | `universe.object::Object` | Reached |
| `Behavior` | `universe.behavior::Behavior` | `universe.behavior::Behavior` | Reached |
| `Class` | `universe.class::Class` | `universe.class::Class` | Reached |
| `Metaclass` | `universe.metaclass::Metaclass` | `universe.metaclass::Metaclass` | Reached |
| `Bool` | `universe.bool::Bool` | `universe.bool::Bool` | Reached |
| `Data` | `universe.data::Data` | `universe.data::Data` | Reached |
| `SumData` | `universe.data::SumData` | `universe.data::SumData` | Reached |
| `Number` | `universe.number::Number` | `universe.number::Number` | Reached |
| `Int` | `universe.int::Int` | `universe.int::Int` | Reached |
| `Float` | `universe.float::Float` | `universe.float::Float` | Reached |
| `StringIndex` | `universe.string_index::StringIndex` | `universe.string_index::StringIndex` | Reached |
| `Selector`, `SelectorPattern` | `universe.selector::Selector`, `universe.selector::SelectorPattern` | `universe.selector::Selector`, `universe.selector::SelectorPattern` | Reached |
| `Module` | `universe.module::Module` | `universe.module::Module` | Reached |
| `Package` | `universe.package::Package` | `universe.package::Package` | Reached |
| `Project` | `universe.project::Project` | `universe.project::Project` | Reached |
| `Message` | `universe.message::Message` | `universe.message::Message` | Reached |
| `Proceed` | `universe.callable.function::Proceed` | `universe.callable.function::Proceed` | Reached; re-exported by `universe.type.dispatch` |
| `Attribute` | `universe.attribute::Attribute` | `universe.attribute::Attribute` | Reached |
| `Tuple` | `universe.tuple::Tuple` | `universe.tuple::Tuple` | Reached |
| `Pack` | `universe.pack::Pack` | `universe.pack::Pack` | Reached |
| `Record` | `universe.record::Record` | `universe.record::Record` | Reached |
| `Option` | `universe.option::Option` | `universe.option::Option` | Reached |
| `Result` | `universe.result::Result` | `universe.result::Result` | Reached |
| `Unit` | `universe.unit::Unit` | `universe.unit::Unit` | Reached |
| `System` | `universe.system::System` | `universe.system::System` | Reached |
| `Fiber` | `universe.concurrency.fiber::Fiber` | `universe.concurrency.fiber::Fiber` | Reached |
| `Future` | `universe.concurrency.future::Future` | `universe.concurrency.future::Future` | Reached |
| `FutureView` | `universe.concurrency.future::FutureView` | `universe.concurrency.future::FutureView` | Reached |
| `FutureSubscription` | `universe.concurrency.subscription::FutureSubscription` | `universe.concurrency.subscription::FutureSubscription` | Reached |
| `CompletionSource` | `universe.concurrency.completion_source::CompletionSource` | `universe.concurrency.completion_source::CompletionSource` | Reached |
| `Backoff` | `universe.concurrency.backoff::Backoff` | `universe.concurrency.backoff::Backoff` | Reached |
| `Tracer` | `universe.diagnostic.tracer::Tracer` | `universe.diagnostic.tracer::Tracer` | Reached |
| `TypeError`, `TypeCheckSite` | `universe.diagnostic.type_error::TypeError`, `universe.diagnostic.type_error::TypeCheckSite` | `universe.diagnostic.type_error::TypeError`, `universe.diagnostic.type_error::TypeCheckSite` | Reached; exposed so guest code can catch route and boundary type failures |
| `OffBehavior` | `universe.features.off_behavior::OffBehavior` | `universe.features.off_behavior::OffBehavior` | Reached |
| `Iter` | `universe.iteration::Iter` | `universe.iteration::Iter` | Reached |
| `Iterate` | `universe.iteration::Iterate` | `universe.iteration::Iterate` | Reached |

The TARGET column records intended declaration owners. Rows marked *Reached* are authored at their target owner today. The [concurrency contract](concurrency.md) lists all facade exports and their declaring modules. [Concurrent iteration](concurrent-iteration.md) specifies scoped producers, receiver cursors and bounded transformations. The root re-exports `System` separately from the concurrency facade. `Tracer` belongs to `universe.diagnostic`, and `OffBehavior` belongs to feature-flag policy. Iteration protocols and adapters share the root `universe.iteration` module; the reusable cursor hierarchy, `SequentialSource`, `IterableSource`, and module-owned constructors are specified in [Universe iteration library](iteration.md). Package-level descriptions of the current source modules are indexed in [`packages/universe/docs/README.md`](../../../packages/universe/docs/README.md).

---

## 2. One builtin package, multiple policies

There is no independent `core` package and no independent `std` package. Facilities historically
thought
of as language core, runtime library, or standard library all belong to `universe`.

Conceptually:

```text
Universe
├── object and class model
├── root-level fundamental types
├── callable model
├── ADTs and errors
├── collection
├── reflection
├── concurrency
├── text / regex
├── IO / filesystem / path
├── JSON
├── math / random / time (including time testing utilities)
├── process / networking
└── other facilities shipped by Telos
```

Universe membership is independent of other policies.

| Property | Meaning |
|---|---|
| **Universe** | Distributed as part of the canonical builtin package |
| **Primordial** | Needed to establish the runtime substrate itself |
| **Native** | Has VM/compiler/runtime-assisted implementation |
| **Prelude** | May be referred to without explicit import |
| **Eager** | Must be initialized during ordinary bootstrap |
| **Source-owned** | Has an authored canonical `.telos` declaration |
| **Runtime-support** | Exists for runtime behavior but is not necessarily a source-visible declaration |

For example:

```text
Object
    Universe: yes
    primordial/native/prelude/eager: yes

Int
    Universe: yes
    primordial/native/prelude/eager: yes

Option
    Universe: yes
    source-owned: yes
    native representation: yes
    prelude: yes
    primordial: not necessarily

json
    Universe: yes
    prelude: no
    primordial: no
    eager: no
```

The implementation must not infer one policy from another. In particular:

```text
Universe ≠ prelude
Universe ≠ primordial
Universe ≠ eager
Universe ≠ native
```

---

## 3. Canonical identity model

The identity mappings in this section describe the TARGET architecture. Where
an owner differs from the current build, the CURRENT owner is shown
in the source-authority table above.

### 3.1 Project identity

Universe has a distinct project identity, conceptually:

```rust
enum ProjectIdentity {
    Universe,
    Resolved(ResolvedProjectId),
    Synthetic(SyntheticProjectId),
}
```

Universe is not encoded as project number zero, as a synthetic project, or as a filesystem project.

### 3.2 Module identity

A Universe module is identified by:

```text
ProjectIdentity::Universe + ModulePath
```

Module-path examples (all CURRENT):

```text
universe:<root>
universe:number
universe:int
universe:float
universe:unit
universe:data
universe:selector
universe:module
universe:package
universe:project
universe:message
universe:attribute
universe:option
universe:result
universe:collection.list
universe:diagnostic.error
universe:reflect
universe:json
```

The root package is the empty `ModulePath`.

Canonical helpers may be expressed as:

```rust
ModuleId::universe(path)
ModuleId::universe_root()
```

The exact API is implementation-specific; the semantics are not.

### 3.3 Declaration identity

Every source-visible builtin declaration is owned by the exact module in which it is authored. Each identity shown below is the TARGET identity; the source-authority table marks which are not yet the CURRENT owner:

```text
universe.number::Number
universe.int::Int
universe.float::Float

universe.unit::Unit
universe.option::Option
universe.result::Result
universe.ordering::Ordering

universe.collection.list::List
universe.collection.map::Map
```

`Proceed` is part of the sealed Function family and is canonically owned by `universe.callable.function`. Its export from `universe.type.dispatch` re-exports the same declaration; it does not create a second identity. This is an identity migration from `universe.type.dispatch` to `universe.callable.function`. The re-export chain preserves the public `universe.type::Proceed` binding.

The compiler must not flatten these declarations into the Universe root and must not reconstruct
them under a synthetic builtin module merely because they have native implementations.

The following are different declarations even though their short names match:

```text
universe.result::Result
my_project.domain.result::Result
third_party.validation.result::Result
```

Short names are lookup/presentation syntax, not canonical identity.

### 3.4 Native keys

The runtime may maintain compact keys such as:

```text
UniverseKey::Object
UniverseKey::Int
UniverseKey::Float
UniverseKey::Option
UniverseKey::Result
UniverseKey::Ordering
```

These keys are runtime/native associations, not a second declaration database. Each key maps to the
canonical source declaration or to an explicitly internal runtime-support identity. The mappings
below describe the TARGET associations; where a path differs from the CURRENT owner it is listed in the table above:

```text
UniverseKey::Int
    -> universe.int::Int

UniverseKey::Float
    -> universe.float::Float

UniverseKey::Option
    -> universe.option::Option

UniverseKey::Result
    -> universe.result::Result
```

Native and intrinsic metadata may enrich canonical declarations with
implementation information; it must not create competing semantic ownership.
The host implementation may be the runtime/VM for executable native declarations
or the compiler/semantic normalizer for intrinsic type members. An intrinsic
type-member registry is an implementation association with the canonical
declaration, not a second declaration database.

---

## 4. Source graph and canonical documents

Universe is composed of authored packages/modules. A representative topology is:

```text
universe/
├── .telos
├── object.telos
├── value.telos
├── data.telos
├── behavior.telos
├── class.telos
├── metaclass.telos
├── ordering.telos
├── bool.telos
├── char.telos
├── float.telos
├── int.telos
├── nil.telos
├── number.telos
├── string.telos
├── string_index.telos
├── symbol.telos
├── unit.telos
├── selector.telos
├── module.telos
├── package.telos
├── project.telos
├── message.telos
├── attribute.telos
├── callable/
├── option/
├── diagnostic/
├── collection/
├── iteration.telos
├── tuple.telos
├── pack.telos
├── record.telos
├── system.telos
├── concurrency/
├── features/
├── reflection/
├── io/
├── fs/
├── path/
├── text/
├── regex/
├── json/
├── math/
├── random/
├── crypto/
├── time/
│   └── testing.telos
├── process/
├── net/
└── typing/
```

The precise set may evolve. The invariant is that each node has one canonical `ModuleId` and one
canonical
authored source unit.

Canonical virtual URIs use the module graph directly:

```text
telos://universe/
telos://universe/object
telos://universe/number
telos://universe/int
telos://universe/float
telos://universe/unit
telos://universe/data
telos://universe/option
telos://universe/result
telos://universe/collection/list
telos://universe/json
```

The module system owns the mapping:

```text
ModuleId <-> canonical Universe URI
```

LSP/editor code must consume that codec rather than reimplementing it.

A physical sysroot override may substitute physical source files for bundled source, but only the
source location changes. Semantic identity remains the same.

There must be no aggregate synthetic source document equivalent to `telos://core` that
concatenates all
builtins into one pseudo-module. Such a document destroys exact module ownership, package structure,
import provenance, source navigation, and reflection fidelity.

---

## 5. Package, import, export, and `expose` semantics

Universe participates in the ordinary Telos module/package model.

### 5.1 Imports

Examples:

```telos
import universe.json
import universe.collection.list
import universe.reflect
```

Selective import:

```telos
from universe.collection.list import List
```

Alias:

```telos
import universe.json as json
```

The semantic target is always canonical. For example, selective `List` binds to:

```text
universe.collection.list::List
```

not to a synthetic root declaration and not to a local import-site declaration.

### 5.2 Relative imports

Universe modules belong to a real package hierarchy and therefore use the same relative import
semantics as ordinary packages. `ProjectIdentity::Universe` must be sufficient context for canonical
relative resolution.

A separate bootstrap dependency mechanism may cache or precompute dependencies, but it must not
define different language semantics.

### 5.3 `expose`

Existence in the builtin source catalog does not imply external importability.

These are separate facts:

```text
module exists
module is a child
module is exposed
module is imported
module is prelude-visible
```

External imports must respect package exposure at every relevant boundary.

Compiler resolution and editor completion must consume the same exposure model; it is invalid for
completion to hide a child that compilation accepts.

### 5.4 Exports

Universe module public surfaces derive from ordinary source/interface semantics. Native metadata may
augment a module only where runtime-provided declarations require it.

The model is:

```text
source/interface semantics
+
explicit native augmentation
```

not:

```text
all builtin declarations are public
```

Root-level convenience re-exports do not change the defining declaration's identity.

For module functions, an export item may use the existing exact selector or selector-pattern
grammar from [Selectors](../lang/dispatch/selectors.md). The linked public interface retains the
resolved exact callable routes. `export parse` selects the Getter `parse`; `export parse(_)`
selects only that exact Method; `export parse(...)` selects matching Methods only; and
`export parse...` selects the complete applicable named-base selector family. An exact
selector is never widened to sibling overloads. Imports and re-exports consume those exact
routes, preserving each function's defining module and `CallableId`.

---

## 6. Prelude semantics

The prelude is a visibility policy over canonical declarations. It is not an alternate declaration
namespace.

The conceptual bindings below describe the TARGET prelude. The current prelude resolves through the CURRENT owners in the source-authority table.

Conceptually:

```text
PreludeBindings {
    "Object" -> universe.object::Object
    "Int" -> universe.int::Int
    "Float" -> universe.float::Float
    "String" -> universe.string::String
    "Option" -> universe.option::Option
    "Result" -> universe.result::Result
    "Unit" -> universe.unit::Unit
    ...
}
```

Thus:

```telos
const x: Int = 42
```

resolves `Int` directly to:

```text
universe.int::Int
```

### 6.1 Lookup precedence

At minimum:

```text
1. lexical/local declaration
2. explicit imported/re-exported binding
3. prelude binding
```

Therefore local shadowing remains valid:

```telos
class Int {
}

const x: Int = Int()
```

Here `Int` is the local declaration.

### 6.2 No broad builtin-name fallback

Prelude lookup must not be implemented as:

```text
if UniverseKey has this spelling, accept it
```

because native/runtime metadata contains names that are not necessarily prelude-visible or
source-visible.

### 6.3 Runtime-support identities

The VM may require behavior classes corresponding to implementation concepts such as `Some` and
`None`.
That does not imply that bare `Some` or `None` are ordinary nominal source types.

The semantic model must distinguish:

```text
source-visible declaration
runtime-support behavior
exact variant type
```

For example, an exact case such as `Option<Int>::Some(_)` must not be conflated with a VM
support class merely because
the runtime uses such a class for dispatch or `.class` behavior.

---

## 7. Semantic Universe baseline

The semantic analyzer must know enough about Universe to analyze user code without rebuilding the
complete platform on every edit.

The intended model is a reusable semantic baseline, whether represented by one structure or several
immutable shared products.

Conceptually it contains:

```text
UniverseSemanticBaseline
├── parsed module/source catalog
├── source locations
├── module interfaces
├── linked imports/exports
├── canonical declaration catalog
├── hierarchy
├── generic declaration information
├── callable/field signatures
├── ADT metadata
├── native/source associations
├── source semantic index
└── prelude bindings
```

Required properties:

1. declarations use their real Universe module identities;
2. native/bootstrap data enriches those declarations rather than duplicating them;
3. user/project semantics overlay the baseline;
4. the complete Universe graph is cheaply discoverable;
5. deep body analysis is performed only when required.

This deliberately separates:

```text
catalog/interface/declaration knowledge
```

from:

```text
deep method/body semantic analysis
```

A compiler/LSP must be able to discover `universe.json` or navigate to `List<T>` without eagerly
analyzing every
Universe body.

### 7.1 Identity convergence

For the canonical identity, the compiler should obtain the same declaration no matter which canonical route reaches it:

```text
UniverseKey::Result
    ↓
universe.result::Result

Prelude "Result"
    ↓
universe.result::Result

Authored source declaration
    ↓
universe.result::Result
```

These are different lookup mechanisms over one identity, not three declarations.

---

## 8. Typing, generics, and source validity

Universe declarations use the same formal type system as user declarations.

For example:

```telos
data Option<T> { ... }
data Result<T, E> { ... }
class List<T> { ... }
```

Their semantic forms retain the same information as user declarations:

- generic binder identity;
- generic parameter kinds;
- bounds and `where` clauses;
- variance when supported;
- generic method binders;
- callable signatures;
- substitution semantics;
- exact-case and ADT relationships.

Native implementation does not justify weakening public signatures to `Dynamic` when the formal type
system can express the real contract.

Source-owned intrinsic type members likewise use the formal type-level domain
and type-member contracts. For example, a compiler-intrinsic structural `Map<F>`
is not a runtime message send and does not make anonymous structural types legal
ordinary inherent-`impl` targets.

A native body exemption is not a signature-soundness exemption. Source-owned Universe declarations
must themselves be semantically valid.

For example, a method equivalent to:

```telos
unwrapOr<U>(_ default: U) -> U
```

is invalid if one branch can return unrelated `T` without a constraint relating `T` and `U`.

The Universe therefore consumes Telos's own type system. It has no privileged escape hatch from
it.

---

## 9. ADTs and variant identity

Builtin ADTs such as:

```text
Option<T>
Result<T, E>
Ordering
```

are canonical source-owned closed sums declared with `data`.

Their source declarations determine:

- nominal data identity;
- generic binders;
- variant identities;
- constructor selectors;
- method signatures;
- source locations;
- documentation/navigation surfaces.

Physical runtime storage is separate.

A variant identity is conceptually:

```text
VariantId(
    owner = universe.result::Result,
    selector = Ok(_)
)
```

It is distinct from:

```text
runtime variant ID
case discriminant
runtime behavior class
source spelling
```

Therefore compiler/runtime lowering must not recognize variants by strings such as `"Ok"`, `"Some"`,
or `"Equal"`.
A user enum may legally use the same names.

Semantic resolution must determine the `VariantId`, and executable lowering must carry that identity
forward.

### 9.1 Representation independence

The VM may represent an ADT using:

```text
general heap cases
immediate unary wrappers
singletons
other specialized storage
```

without changing semantic identity.

For example, `Option<Int>` remains an application of canonical `universe.option::Option`
regardless of how `Some(42)` is encoded in `Value`.

---

## 10. Runtime bootstrap and nominal identity

This section specifies the bootstrap model for the single canonical
Universe authority. Bootstrap uses the CURRENT owners listed in the
source-authority table.

Some runtime objects must exist before authored Universe source can execute. Primordial allocation
is therefore legitimate for the object/class/metaclass substrate and other runtime-critical
identities.

The rule is that primordial runtime objects implement canonical declarations; they do not replace
them.

A representative bootstrap sequence is:

```text
1. allocate primordial runtime identities;
2. materialize canonical Universe package/module objects;
3. bind primordial/native objects into their owning modules;
4. install native implementations;
5. compile/execute required Universe source in canonical modules;
6. establish root exports and prelude policy;
7. publish completed runtime/reflection products.
```

Universe source executes in the runtime module object corresponding to its canonical `ModuleId`. For
example, `number.telos` executes in `universe:number`, not in the root package and not in
a hidden `core` module.

### 10.1 One nominal runtime root

Within one VM, one canonical nominal declaration corresponds to one canonical root runtime class
identity.

For `Result`:

```text
semantic declaration
    universe.result::Result

ADT registry root class
    same canonical Result ClassId

runtime typing association
    same canonical Result ClassId

module binding/export
    same canonical Result ClassId

reflection
    same nominal Result identity
```

The runtime must not allocate another closed-sum root merely because generic ADT registration also
needs a class.

Variant behavior classes may be distinct runtime objects, but they must attach
to the same canonical closed-sum/case semantics.

### 10.2 Intrinsic structural and static facades

Universe exposes the C4 structural/static model through canonical source declarations.
Those declarations are discovery, reflection, and tooling anchors over canonical
semantic identities; they do not mint parallel compiler domains.

Representative structural anchors include:

```telos
intrinsic data Pack<***Es>(***Es)
intrinsic data Tuple<***Es>(***Es)
intrinsic data Record<**Fs> { **Fs }

type PositionalPack<T: Type> = Pack<*: T>
type LabeledPack<T: Type> = Pack<**: T>
type CompletePack<T: Type> = Pack<***: T>

intrinsic data ProductShape { ... }
intrinsic data OrderedShape(...)
intrinsic data UnorderedShape(...)
intrinsic data Variant(...)
type Variants = PositionalPack<Variant>
```

`Pack` is the first-class proper structural type, with proper specializations
`PositionalPack<T>`, `LabeledPack<T>`, and `CompletePack<T>`. A pack of types is
a static value of `PositionalPack<Type>`, `LabeledPack<Type>`, or
`CompletePack<Type>`
([TDR-0095](../../decisions/accepted/0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md)).
Structural members bind their packs without bounds:

```telos
impl<***Es> Tuple<***Es> {
  intrinsic type Positionals: PositionalPack<Type>
  intrinsic type Labeled: LabeledPack<Type>
  intrinsic type Entries: CompletePack<Type>
  intrinsic type Element: Type
  intrinsic type At<I: Int>: Type
  intrinsic type Map<F: Type -> Type>: Type
}

impl PositionalPack<Type> {
  intrinsic type Map<F: Type -> Type>: PositionalPack<Type>
}

impl<T: Type> PositionalPack<T> {
  intrinsic type View: PositionalPackView<T>
}

impl<T: Type> LabeledPack<T> {
  intrinsic type View: LabeledPackView<T>
}

impl<T: Type> CompletePack<T> {
  intrinsic type PositionalEntries: PositionalPack<T>
  intrinsic type LabeledEntries: LabeledPack<T>
}

impl<**Fs> Record<**Fs> {                       // **Fs ⦂ TypeForm<Row(Type)>
  intrinsic type Value: Type
  intrinsic type Map<F: Type -> Type>: Type
}
```

`View`, `PositionalEntries`, and `LabeledEntries` are the canonical structural Pack
members. The `Map` declaration above remains the separately specified operation on
`PositionalPack<Type>`. Tuple keeps its concrete `Positionals`, `Labeled`, `Entries`,
`At`, and `Map` members; those names are not Pack aliases.

Record has no inherent `Fields` type member for its internal row term. It receives the
compiler-derived `Product` and `UnorderedProduct` capabilities, and public Record
reflection uses `Product::Shape` / `UnorderedProduct::UnorderedShape` with `UnorderedShape`,
`FieldKey`, `FieldInfo`, and `UnorderedTail`.

Product/OrderedProduct/UnorderedProduct and Sum are compiler-derived sealed
capabilities attached to canonical declarations. Ordinary user implementations cannot
forge them.

`Pack()` is distinct from Unit/`()` and the empty Record.

The full semantic contracts are owned by
[Structural Products](../lang/product/recognized-products.md),
[Structural Sums](../lang/product/sums-and-variants.md), and
[Static Evaluation](../lang/typing/static-evaluation.md).

### 10.3 Foundational typing classifiers

The classifiers of the type system are canonical Universe declarations in
`universe.type` (Tier 0/1), exported by the prelude:

```telos
// universe.type.domain
intrinsic data Kind {
    Type
    Arrow(_ parameters: PositionalPack<Parameter>, _ result: Type)
    Row(_ field: Type)
    Bound(_ level: Int)
}
intrinsic data Parameter(_ mode: BinderMode, _ element: Type)
intrinsic data BinderMode { Single  Positional  Labeled  Complete  Fields }
intrinsic type BoundType<L: Int>

// universe.type.type
intrinsic type TypeForm<K: Kind>
intrinsic type AnyForm
type Type = TypeForm<Kind::Type>
intrinsic type SubtypeOf<B: Type>
intrinsic type Testable<B: Type>
intrinsic type Meta<C: Type>
intrinsic type Any
intrinsic type Never

// universe.type.type
trait TypeTest<B> {
    admits(_ value: Any) -> Bool
    narrow(_ value: Any) -> Option<B>
}
impl<B> TypeTest<B> for Testable<B> {}

// universe.type.boundary
intrinsic data Boundary { Dynamic }
const Dynamic = Boundary::Dynamic

// universe.type.shape
intrinsic data TypeShape { ... }
intrinsic data Argument { Static(_ value: Any)  Dynamic }
```

Their semantics are owned by [Type-Level and Static Domains](../lang/typing/type-level-domains.md)
and [Type Values](../lang/typing/type-values.md). They are identified by canonical
declaration identity, never by spelling (§18). Classifiers are proper types
([TDR-0101](../../decisions/accepted/0101-classifiers-are-proper-types.md)). The
`TypeTest<B>` trait capability and its `Testable<B>` conformance follow
[TDR-0103](../../decisions/accepted/0103-compiler-owned-type-tests-retain-testable-refinement.md).

The `Module` class gains one compiler-made closed subclass per module,
`Module⟨m⟩`, whose instance methods are the module's top-level `fn`
declarations ([Module Functions](../lang/callables/functions.md)).

---

## 11. Materialization, discovery, and initialization

Three concepts must remain distinct:

```text
Discoverable Universe graph
    ≠
Deeply analyzed Universe graph
    ≠
Runtime initialization graph
```

### Materialization

The VM may preallocate module/package objects for the complete Universe graph. This is useful for
stable identities, parent/root links, circular dependencies, reflection, and import targets.

### Initialization

Top-level execution is separate. Only modules required by the runtime's initialization/reachability
policy should execute.

The presence of a module in the Universe catalog does not imply it must run during VM startup.

This separation becomes essential as Universe includes platform facilities such as filesystem,
networking, regex, JSON, or testing.

### Runtime linked reads

Prelude/import access should resolve to canonical module bindings, conceptually:

```text
LinkedReadSpec::Binding(
    universe.int::Int
)
```

rather than relying on:

```text
GetGlobal("Int")
if missing -> search hidden builtin globals
```

A hidden fallback creates a second namespace semantics and undermines canonical ownership.

---

## 12. Module context intrinsics

Universe modules participate in the same lexical context model as ordinary modules.

### `__module__`

The current module object.

### `__package__`

The package context defined by Telos's ordinary module/package semantics. Equivalent Universe and
user package/module shapes must behave consistently.

### `__root__`

The Universe root package for Universe modules.

### `__project__`

Universe is toolchain-owned rather than a user's development project. Unless Telos explicitly
defines a reflective project object for Universe, ordinary development-project semantics must not be
fabricated.

Builtin materialization and ordinary program materialization must agree on these language-visible
meanings.

---

## 13. Reflection and reification

This section owns canonical Universe identity and reification at the package
boundary. The public typing descriptors, query contexts, capability checks,
and result variants are specified by
[Runtime Typing Reflection](../lang/reflection/runtime-typing.md). Formal consistency
between runtime reflection and static type semantics is specified by the
[Type Algebra reflection laws](../lang/typing/type/type.reflection-pattern.md).

Reflection must expose canonical Universe ownership.

For example, the reflection of `Int` must identify:

```text
declaration: universe.int::Int
module:      universe.int
source:      telos://universe/int
```

A reflection of `Result<T,E>` preserves its closed-sum identity, generic parameters, exact module,
cases, and
relevant native/runtime implementation metadata.

Reflection must not expose obsolete semantic ownership such as a `core` module or separate
`builtin_std` project.

### Generic specialization

Reified types such as:

```text
List<Int>
Option<String>
Result<Int, Error>
```

are specializations of canonical Universe declarations.

Type values are lazily materialized and canonically interned per VM
([Type Values](../lang/typing/type-values.md)): a non-generic nominal type is its class
object, and other forms have representation-independent semantic identity.
Their constructor/declaration identity remains canonical. Reification must never
cause specializations to appear owned by a synthetic builtin namespace.

---

## 14. Editor and LSP contract

Tooling consumes module and semantic products; it must not create its own builtin interpretation.

### Go-to-definition

For:

```telos
const x: Int = 42
```

definition navigation targets the authored `Int` declaration in:

```text
telos://universe/int
```

For:

```telos
from universe.collection.list import List
```

`List` navigates to the canonical `class List<T>` declaration in:

```text
telos://universe/collection/list
```

Module aliases have module targets:

```telos
import universe.json as json
```

`json` denotes `ModuleId(universe.json)`, not a fabricated local declaration.

### Hover

Hover must use compiler-owned semantic presentation. Prelude and explicit-import references to the
same declaration must present equivalent type/declaration identity.

### Completion

Completion uses the same module/interface products as compilation:

```telos
import |
```

includes `universe` plus valid project/dependency roots.

```telos
import universe.|
```

shows externally available children.

```telos
import universe.collection.|
```

shows valid exposed children.

`core` and `std` are not builtin roots.

### Source semantic index

Import/export syntax should retain semantic targets at useful granularity. For:

```telos
import universe.collection.list
```

the path components correspond to:

```text
universe     -> Universe root
collection   -> universe.collection
list         -> universe.collection.list
```

For selective imports, aliases, re-exports, and `expose`, tooling should consume the canonical
targets
already established by module/semantic analysis.

---

## 15. Stable identity, persistence, and diagnostics

Universe has a durable builtin identity suitable for metadata and reflection. A stable reference may
conceptually contain:

```text
namespace: universe
toolchain/library version
module path
declaration path
```

Resolved user projects require their own durable identity. Session-local graph IDs such as `proj#1`
must
not be serialized as stable project identity.

Historical persisted references to removed `core` or `std` ownership must be versioned, invalidated,
or
explicitly migrated. They must not be silently reinterpreted.

Diagnostics likewise use exact source ownership:

```text
Universe declaration diagnostic
    -> actual Universe module/source

User declaration diagnostic
    -> actual user module/source
```

No diagnostic path should fabricate a generic `core` owner.

---

## 16. Bootstrap tiers

Universe may be divided into conceptual bootstrap/dependency tiers while remaining one package.

### Tier 0 — primordial substrate

Object/class/metaclass foundations, scalar foundations, runtime-critical callable
infrastructure, and the typing classifier knot (`Kind`, `TypeForm`, `Type`), whose
identities the compiler seeds primordially.

### Tier 1 — foundational language library

Option, Result, diagnostics, collections, and common protocols.

### Tier 2 — platform library

Text/regex, filesystem/path, JSON, networking, process, time, and random facilities.

### Tier 3 — development/tooling library

Testing and tooling-oriented facilities.

The exact membership may evolve. The rule is:

> Lower bootstrap tiers must not acquire dependencies on higher tiers that require those higher
> facilities before the substrate needed to implement them exists.

Tiering controls dependency and initialization policy; it never creates separate builtin package
identities.

---

## 17. Normative invariants

A conforming implementation preserves all of the following.

| ID | Invariant |
|---|---|
| **U-1** | Telos has exactly one builtin package identity: Universe. |
| **U-2** | Every source-visible builtin declaration is owned by its authored Universe module. |
| **U-3** | No production semantic/runtime/tooling path uses a hidden `core` module as declaration authority. |
| **U-4** | Former standard-library facilities have Universe ownership; there is no independent `std` identity. |
| **U-5** | Native compiler/runtime keys associate implementation with canonical declarations instead of creating parallel declarations. |
| **U-6** | Prelude availability is policy over canonical declarations, not a second namespace. |
| **U-7** | Runtime-support behaviors do not automatically become source-visible nominal types. |
| **U-8** | Universe obeys ordinary import, relative-import, export, and `expose` semantics. |
| **U-9** | Compiler, semantic queries, reflection, and LSP consume the same canonical module/declaration graph. |
| **U-10** | One canonical nominal declaration corresponds to one canonical root runtime class identity within a VM. |
| **U-11** | Optimized physical value representation does not change nominal declaration or variant identity. |
| **U-12** | Definition/hover navigation points to real authored Universe source modules. |
| **U-13** | Full Universe discovery does not require eager execution or deep analysis of every module. |
| **U-14** | Persisted identity never depends on session-local project numbering. |
| **U-15** | Native implementation does not exempt source-owned Universe declarations from formal type-signature correctness. |

---

## 18. Prohibited shortcuts

The following are non-conforming unless the architecture is explicitly amended.

### Hidden-core preservation

Renaming a synthetic `core` module to `universe` while preserving declaration flattening is not
sufficient.

### Root flattening

All builtin declarations must not be defined as if owned by the Universe root.

### All-Universe-as-prelude

Universe membership must not imply implicit visibility.

### All-Universe-as-eager

Universe membership must not imply startup execution.

### Name-based builtin identity

Checks such as:

```text
name == "Result"
name == "Option"
name == "Int"
```

must not replace canonical identity when semantic identity matters.

### Parallel LSP semantics

LSP/editor tooling must not independently reinterpret Universe paths, imports, exports, or
declaration ownership.

### Native metadata as declaration authority

Native metadata must not become an alternate source of semantic declaration ownership.

### Physical path as semantic identity

Moving bundled sources or supplying a physical sysroot override must not change semantic identity.

### Silent compatibility namespaces

`core` or `std` must not survive as transparent aliases unless compatibility behavior is explicitly
specified as part of the language.

---

## 19. Conformance examples

### Prelude type

```telos
const x: Int = 42
```

Required:

```text
Declaration: universe.int::Int
Source:      telos://universe/int
Runtime:     canonical Int ClassId
```

### Explicit import

```telos
from universe.collection.list import List
const xs: List<Int> = ...
```

Required:

```text
List -> universe.collection.list::List
Int  -> universe.int::Int
```

If `List` is also prelude-visible, both routes denote the same declaration.

### Local shadowing

```telos
class Int {
}

const x: Int = Int()
```

Required: `Int` denotes the local declaration.

### Module alias

```telos
import universe.json as json
```

Required: `json` has a module semantic target for `universe.json`.

### User homonym

```telos
data Result {
    Ok(_ value: Int)
    Failure(_ message: String)
}
```

Required:

```text
user Result      != universe.result::Result
user Result::Ok  != canonical Universe Result::Ok
```

Matching/construction use resolved `VariantId`, never spelling alone.

### Native ADT storage

```telos
const x: Option<Int> = Option::Some(42)
```

The VM may encode the value immediately.

Required regardless of representation:

```text
nominal declaration -> universe.option::Option
variant identity     -> canonical Option::Some VariantId
reflection           -> Option<Int>
.class/dispatch       -> behavior associated with canonical Option/Some semantics
```

---

## 20. Implementation ownership and evolution

The exact repository organization may change, but responsibility should remain approximately:

| Concern | Authoritative layer |
|---|---|
| Universe project/module identity | module system |
| builtin source catalog | module/source provider |
| import/export/`expose` legality | module resolver/linker |
| declaration identity | module + semantic identity |
| prelude mapping | semantic/bootstrap policy |
| nominal/generic type meaning | semantic analyzer |
| closed-sum/case semantic identity | semantic analyzer |
| executable ADT identity lowering | semantic lowering |
| runtime closed-sum/class association | VM/runtime ADT registry |
| native implementation association | canonical native metadata plus the category-appropriate compiler/runtime registry |
| source definitions/occurrences | semantic source index |
| canonical Universe URI codec | module system |
| hover/definition presentation | semantic/editor products |
| LSP transport/adaptation | LSP |
| durable serialized identity | metadata/stable project identity |

A lower-level consumer must not become the source of truth for a higher-level semantic fact.

When adding a new Universe facility:

1. choose its canonical package/module location;
2. give it canonical Universe module identity;
3. provide source declarations where language-visible;
4. define ordinary export/`expose` behavior;
5. specify prelude, native, primordial, and eager policies independently;
6. map native keys to canonical source identities where required;
7. preserve authored source navigation and reflection;
8. add initialization dependencies only where necessary;
9. avoid introducing a new builtin namespace category.

Moving a declaration between Universe modules is identity-affecting unless an explicit
migration/aliasing scheme says otherwise.

---

## 21. Summary

Telos's Universe is not merely "the standard library under one name." It is the canonical builtin
module graph shared by every layer of the implementation.

```text
one builtin package
        |
        v
real packages and modules
        |
        v
real source-owned declarations
        |
        +-------------------+
        |                   |
        v                   v
semantic identities     native/runtime associations
        |                   |
        +---------+---------+
                  |
                  v
         runtime / reflection / tooling
```

The central rule is:

> Canonical semantic identity is singular; implementation representations may be plural.

A builtin declaration may simultaneously have authored source, a native implementation, a primordial
runtime class, an optimized value representation, a reified type descriptor, a prelude binding,
reflection metadata, and LSP presentation. These are projections of one canonical declaration and
one canonical Universe module graph.

The implementation is correct only when those projections agree.
