# Telos Buildwork B2 — Luna Patch-Grade Implementation Plan

```yaml
---
id: LANG013.C1
category: LANG
program: LANG013
checkpoint: LANG013.C1
kind: implementation-plan-suite
title: Buildwork B2 — Class Tower, Value Stratum, Core Placement, and Exact Sameness
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED

target_branch: next

planning_baseline:
  repository: telos-lang/telos
  branch: next
  revision: 869aafc4e9273b21ed6ee07b3b71fcc91e36e2ae
  observed_date: 2026-11-08

depends_on:
  - LANG011.C1        # Buildwork B0 — must be COMPLETED and sufficiently verified
  - BUILDWORK-B1      # exact program/checkpoint id must be substituted once B1 is adopted

plans:
  - LANG013.C1.P0
  - LANG013.C1.P1
  - LANG013.C1.P2
  - LANG013.C1.P3
  - LANG013.C1.P4
  - LANG013.C1.P5
  - LANG013.C1.P6

execution_gate: BLOCKED_ON_PREDECESSORS

supersedes:
  - docs/work/history/buildwork/impl/telos-buildwork-b2-implementation-plan.md

primary_downstream_consumers:
  - B3 reified types and reflection
  - B5 Product/Sum structural classification
  - B6/B7 derived capabilities, Hash, collection-key evidence
---
```

> **Program-ID note.** `LANG013` is reserved here on the assumption that B0 remains `LANG011` and B1 receives the next language-program slot. Before committing the checkpoint scaffolding, verify that `LANG013` is still free. If not, renumber this suite mechanically. That is a metadata-only adaptation and does not require architectural consultation.

---

# 1. Executor contract

This suite is written for a Luna-class implementer operating under constrained architectural authority.

The implementer is expected to:

- verify live paths and signatures before editing;
- follow the architecture and invariants below rather than redesigning B2;
- make routine Rust, Telos-source, import, naming, and private-helper adaptations without escalation;
- use narrow tests during BUILD;
- preserve unrelated failures rather than repairing the repository opportunistically;
- update checkpoint state at every plan boundary;
- stop at the explicit architectural triggers below.

The implementer is **not** authorized to:

- weaken the `Object`/`Value` stratum distinction;
- represent semantic `Any` with a second nominal type alongside `TypeData::Any`;
- preserve generic sum erasure by weakening `VALUE-EGAL`;
- add a parallel runtime type-identity system;
- preserve `Object` as a hidden top type;
- keep `===` as an ordinary dispatchable method;
- expose `Nil` merely because its kernel class remains canonical;
- box Bool solely to make it fit the sum machinery;
- make `Value`, `Data`, or `SumData` ordinary user-subclassable roots;
- absorb B3 reflection, B5 structural reflection, B6/B7 derived Hash, route sets, proxies, interception, or unrelated Buildwork work.

The execution principle is:

```text
semantic truth first
    ↓
canonical lowering metadata
    ↓
runtime representation
    ↓
artifact encoding
```

Never reconstruct an earlier semantic fact from a lower layer when an authoritative product already exists.

---

# 2. Goal

B2 replaces the historical “everything is an Object” kernel with the ratified two-stratum class tower:

```text
Any
├── Object
│   ├── Behavior
│   │   ├── Class
│   │   └── Metaclass
│   ├── Collection
│   ├── Function
│   ├── Fiber
│   ├── resource/identity classes
│   └── ordinary source `class` declarations
│
└── Value
    ├── Number
    │   ├── Int
    │   └── Float
    ├── String
    ├── Symbol
    ├── Char
    ├── Nil                         private kernel-only value class
    │
    └── Data
        ├── Tuple
        ├── Record
        ├── Pack
        ├── ordinary product data
        │
        └── SumData
            ├── Bool
            │   ├── Bool::True
            │   └── Bool::False
            ├── Option<T>
            │   ├── Option<T>::Some
            │   └── Option<T>::None
            ├── Result<T, E>
            ├── Ordering
            └── ordinary sum data
```

`Any` simultaneously becomes:

1. the canonical runtime root class;
2. the static top proper type already represented by `TypeData::Any`;
3. the owner of behavior universally promised to all values.

The defining runtime distinction becomes:

```text
Object value
    identity = allocation

Value value
    identity = exact semantic type + exact structural/canonical state
```

and therefore:

```text
x === y
```

is compiler-owned, total, non-overridable exact sameness over the entire language.

---

# 3. Checkpoint acceptance objective

`LANG013.C1` may close only when all of the following are simultaneously true.

## 3.1 Tower

```text
Any.superclass       == none
Object.superclass    == Any
Value.superclass     == Any
Data.superclass      == Value
SumData.superclass   == Data

Behavior.superclass  == Object
Class.superclass     == Behavior
Metaclass.superclass == Behavior
```

Kernel placements agree with the target tower:

```text
Number/String/Symbol/Char -> Value
Nil                       -> Value, private
Int/Float                 -> Number

Tuple/Record/Pack         -> Data

Bool/Option/Result/
Ordering/sum declarations -> SumData

ordinary class            -> Object
ordinary product data     -> Data
ordinary sum data         -> SumData
exact sum variant         -> its owning sum root
```

## 3.2 Static type system

The source declaration called `Any` and the semantic top type are one identity:

```text
canonical source Any
        ==
TypeStore::any()
        ==
TypeData::Any
```

There is no separate nominal `Any`.

The subtype relation proves:

```text
Int <: Value
Int <: Any
Int !<: Object

SomeOrdinaryClass <: Object
SomeOrdinaryClass <: Any
SomeOrdinaryClass !<: Value

Point <: Data
Point <: Value
Point <: Any
Point !<: Object

Option<Int> <: SumData
Option<Int> <: Data
Option<Int> <: Value
Option<Int> <: Any
Option<Int> !<: Object

Nil <: Value
Nil <: Any
Nil !<: Object
```

No special rule remains saying that every nominal type is an `Object`.

## 3.3 Metaclasses

The root exception is:

```text
Any.class.superclass == Class
```

For every canonical class `X != Any`:

```text
X.class.superclass == X.superclass.class
```

Every runtime-generated exact variant behavior class has its **own ordinary metaclass**.

For example:

```text
Option::Some.class.superclass == Option.class
Option::None.class.superclass == Option.class

Bool::True.class.superclass == Bool.class
Bool::False.class.superclass == Bool.class
```

A variant class may not use `Class` directly as its metaclass merely because it was generated by the VM.

## 3.4 Universal surface

These operations are universal through `Any`:

```text
class
toString
==
!=
matches
understands
perform
respondsTo
doesNotUnderstand
methodFor
is
===
```

`name` is **not** made universal.

Identity/allocation operations remain `Object`-specific.

`hash` is not added as universal behavior.

Comparison operators do not remain universal merely because they historically lived on `Object`.

## 3.5 Intrinsics

`is` and `===` are compiler-owned final intrinsic operations.

They do not have:

```text
runtime Method entries
Method values
Family entries
override points
proxy/interception routes
ordinary selector dispatch
```

`Bytecode::Same` remains the execution authority for `===`.

## 3.6 Bool

Bool is semantically:

```telos
native data Bool {
  True
  False
}
```

with behavior supplied through:

```telos
impl Bool {
  ...
}
```

The runtime may continue using `ValueTag::Bool`.

Required:

```text
true  exact variant = Bool::True
false exact variant = Bool::False

true.class  == Bool::True
false.class == Bool::False
```

Bool is registered in ordinary enum/sum semantics.

## 3.7 Exact generic sums

The runtime preserves enough canonical semantic type information to distinguish exact generic sum applications.

The following may not collapse merely because they share a runtime root or immediate encoding:

```text
Option<Int>::None
Option<String>::None

Option<Int>::Some(1)
Option<Number>::Some(1)

Result<Int, E>::Ok(1)
Result<String, E>::Ok("1")
```

This information must reuse the existing runtime semantic type machinery, especially `RuntimeTypeRef` / `RuntimeTypeRecipe`.

## 3.8 `===`

`===` implements:

```text
Object:
    same allocation

Value:
    same exact semantic type
    ∧ same exact variant where applicable
    ∧ recursively === corresponding components

opaque kernel Value:
    same exact type
    ∧ same canonical representation
```

At minimum:

```text
distinct ordinary objects with identical fields       !==
same object reference                                  ===

small Int 1 vs equivalent heap-backed Int 1            ===
Int 1 vs Float 1.0                                     !==

Float +0.0 vs -0.0                                     !==
same NaN bit-pattern                                   ===
different NaN payload                                  !==

separate String("abc") representations                 ===
same canonical Symbol                                  ===
same Char scalar                                       ===

same exact product + === components                    ===
same record irrespective of nonsemantic source order   ===
same exact Pack                                        ===

same exact sum application + variant + fields          ===
different generic sum applications                     !==

data containing same Object reference                  ===
data containing distinct equivalent-looking Objects    !==
```

## 3.9 Nil

Nil remains a real private kernel Value class but is never a public absence value.

Required:

```text
Nil.superclass == Value
UniverseKey::Nil exists
CoreClasses::nil_class exists
ValueTag::Nil exists
```

but:

```text
Nil is not exported
Nil is not in the prelude
ordinary user lookup cannot name Nil
user code cannot construct Nil
user code cannot receive raw Nil
Nil cannot be a user-written conformance target
```

VM internals may classify the sentinel as `Nil`.

The raw sentinel must be converted or rejected before crossing a guest-visible value boundary.

## 3.10 Artifacts

A source-built Universe and artifact-built Universe must agree on:

- canonical declaration identities;
- class relations;
- metaclass relations;
- instance strata;
- enum representation;
- exact sum specialization;
- intrinsic ownership;
- native signature top types;
- Bool variant semantics;
- Nil privacy.

An artifact describing the obsolete Object-root topology must not silently execute.

---

# 4. Repository grounding

## 4.1 Planning-time branch

Verified remote state:

```text
repository: telos-lang/telos
branch:     next
HEAD:       869aafc4e9273b21ed6ee07b3b71fcc91e36e2ae
main:       c578b21e24ac1d19e81bfd741ac7f99decf219b0
```

`next` is four commits ahead of `main` at planning time.

The current B0 checkpoint is still:

```text
IN_PROGRESS / PARTIAL / BASELINE_BLOCKED
```

B2 implementation therefore **must not begin yet**.

B1 is also a semantic prerequisite because it changes which error declarations are ordinary classes versus Data values.

## 4.2 Live source facts at planning time

The following are verified current facts, not historical assumptions.

### `Any`

`packages/universe/src/typing/types.telos` still declares:

```telos
intrinsic type Any
```

The semantic store already owns canonical top-type identity through `TypeData::Any`.

### Bool

`packages/universe/src/scalar/bool.telos` still declares:

```telos
native primitive class Bool is Object
native primitive class True is Bool
native primitive class False is Bool
```

Bool is not yet an enum semantic root.

### Nil

`packages/universe/src/scalar/nil.telos` still declares:

```telos
native primitive class Nil is Object {}
```

### Runtime tower

`telos-core/src/universe/core_classes.rs` still bootstraps `Object` as the root and initially creates kernel values beneath `Object`.

The same file already applies `UNIVERSE_CLASS_RELATIONS` after allocation, making the native metadata table the appropriate canonical built-in topology authority.

### Static relation

`telos-semantic/src/types/relation.rs` still contains explicit nominal shortcuts that treat canonical `Object` as a universal supertype.

Those shortcuts must disappear.

### Product data

`VM::register_data_from_spec` still creates ordinary data behavior classes beneath:

```rust
self.universe.classes.object_class
```

### Runtime sums

`RuntimeAdtRepresentation` currently has:

```rust
General
NativeOption
```

`RuntimeEnumDescriptor` carries declaration/root/representation/variants but no exact applied runtime semantic type.

### Variant classes

General variant classes are manually created with:

```rust
case_class.class = class_class
case_class.superclass = Some(root_class_id)
```

so generated variants currently violate the target parallel metaclass rule.

### `===`

Compiler execution already has the correct backbone:

```text
BinaryOp::Same
    ↓
Bytecode::Same
    ↓
VM::semantic_same
```

but semantic checking still turns `BinaryOp::Same` into selector `"==="` and performs ordinary dispatch resolution.

### Existing product exactness

Declared Data construction already carries:

```text
RuntimeTypeRecipe
RuntimeTypeRef
exact semantic specialization
```

and must be reused.

---

# 5. Required reads before implementation

Before P0 starts, read:

```text
AGENTS.md

docs/implementation/README.md

docs/implementation/LANG011-buildwork-b0-foundations/
  C1-b0-language-foundations/CHECKPOINT.md
  final B0 walkthrough
  final B0 handoff

final B1:
  PROGRAM.md
  CHECKPOINT.md
  final numbered plan
  walkthrough
  handoff

docs/work/history/buildwork/README.md

docs/work/history/buildwork/ratified/
  class-tower.md
  recognized-products.md
  sums-and-variants.md
  core-traits.md
  final-members.md
  type-forms.md

docs/specs/
  README.md
  universe.md
  source-declarations.md
  objects/data-objects.md
  objects/enums.md
  objects/traits.md
  objects/impl.md
  typing/type/type.any.md
  typing/type-tests.md
  numeric-capabilities.md
  vm/bytecodes.md

docs/work/history/buildwork/impl/telos-buildwork-b2-implementation-plan.md
```

Then inspect the live versions of all source files named in the impact map below.

Do not blindly reuse planning-time line numbers.

---

# 6. Normative authority

Authority order for B2 is:

```text
1. Explicit later user rulings
2. Adopted current specification text
3. Ratified Buildwork decisions not superseded by #1
4. This implementation architecture
5. Current source/tests as evidence of existing behavior
6. Historical implementation documents
```

## 6.1 Explicit B2 amendments

### Nil

The older Buildwork rule that placed Nil outside the semantic tower is superseded.

Canonical B2 rule:

> `Nil` is a private canonical kernel class under `Value`. It remains non-exported, non-constructible, and unavailable to ordinary guest source. Raw sentinel values may not escape the VM.

Suggested rule names:

```text
TOWER-PRIVATE-NIL-VALUE
NIL-NOT-EXPORTED
NIL-NO-ESCAPE
```

### Bool

Canonical source model:

```telos
native data Bool {
  True
  False
}
```

with ordinary inherent behavior:

```telos
impl Bool {
  ...
}
```

Immediate representation remains an optimization/representation choice.

### Char

B2 adopts the following architectural disposition unless superseded before P0 closes:

> `Char` is an opaque kernel `Value`, parallel to `String` and `Symbol`. It is not `Data`; its exact-sameness representation is its Unicode scalar value.

This removes the unresolved topology hole.

---

# 7. Takeover state

At B2 takeover, the implementer must create a fresh state packet containing:

```text
current HEAD
working-tree status
B0 completion/verification
B1 completion/verification
tracked Universe artifact hash
Universe artifact mode
current artifact schema constants
current native-surface schema
current semantic-world schema
current executable/artifact schema relevant to ADTs
current canonical Universe fingerprint
current focused tower tests
current exact-sameness tests
current source-bootstrap result
current artifact-only bootstrap result
```

If B0 or B1 is not complete enough to support B2 declarations, mark:

```text
LANG013.C1 = BLOCKED
```

and stop.

Do not begin B2 by compensating for unfinished B0/B1 work.

---

# 8. Architecture

## 8.1 One class graph

There is one nominal runtime hierarchy.

`UNIVERSE_CLASS_RELATIONS` owns canonical built-in superclass relationships.

Compiler and semantic projections consume that authority; they do not keep independent hand-maintained copies.

Source declarations state or imply language meaning, but the bootstrap metadata table is the canonical built-in wiring catalog.

## 8.2 One `Any`

The following must converge:

```text
source declaration identity
semantic TypeData::Any
runtime Any class
TypeDescriptor::Top / future descriptor view
type-test top semantics
native ABI top annotations
```

This does **not** mean every layer uses the same Rust representation.

It means they denote the same language type.

## 8.3 Stratum is metadata, not another hierarchy

Add a compact runtime classification, conceptually:

```rust
pub enum InstanceStratum {
    Universal,
    Object,
    Value,
}
```

It answers:

> Which sameness/mutation laws govern instances of this class?

It does not answer superclass questions and must never become a substitute for the class graph.

Expected classification:

```text
Any       Universal
Object    Object
Value     Value

ordinary Object descendants  Object
kernel Value descendants     Value
Data/SumData/variants         Value

all Class/Metaclass objects as runtime values:
    Object stratum
```

## 8.4 Behavior class != exact semantic type

This distinction is mandatory.

Example:

```text
Option<Int>::None
Option<String>::None
```

may share:

```text
behavior class = Option::None
physical immediate shape
```

while having different:

```text
exact semantic type
```

Likewise for generic/phantom Data.

B2 must never infer exact semantic type merely from:

```text
runtime class
payload values
layout
variant discriminant
```

## 8.5 Exact-type substrate

Reuse:

```text
RuntimeTypeRef
RuntimeTypeRecipe
canonical semantic metadata pools
semantic type equivalence
```

Declared product Data already demonstrates the model.

Sums must join that substrate.

No new:

```text
ExactSumTypeId
ValueTypeToken
GenericEnumIdentity
```

parallel type algebra is permitted.

## 8.6 Exact sum construction

The exact applied sum type is construction-site information.

Do **not** stuff one generic specialization into `RuntimeEnumDescriptor`, because that descriptor represents the declaration/root.

Introduce an executable construction product analogous to Data construction.

Conceptually:

```rust
pub struct VariantConstructionLoweringSpec {
    pub variant: VariantId,

    /// Canonical runtime recipe for the exact constructed case type.
    pub type_recipe: RuntimeTypeRecipe,

    /// Source compilation may carry relocation metadata where the existing
    /// Data construction path requires it.
    pub exact_type: Option<Arc<SemanticMetadataBundle>>,

    pub arity: u8,
}
```

The exact field form may follow the existing Data lowering conventions.

The important ownership is:

```text
EnumLoweringSpec
    declaration/root/variant structure

VariantConstructionLoweringSpec
    exact construction-site specialization
```

`AssociatedLoweringSpec::ConstructVariant` and the direct variant construction path must carry or reference this construction spec rather than only:

```text
VariantId + arity
```

The runtime interns/reuses an exact specialization descriptor from the recipe.

## 8.7 Runtime sum specialization

Introduce an interned runtime specialization layer conceptually equivalent to:

```rust
RuntimeSumSpecialization {
    enum_id: RuntimeEnumId,
    exact_type: RuntimeTypeRef,
    ...
}
```

Variant values must be able to recover:

```text
exact sum/case application
```

without consulting the caller's static reference.

The exact storage strategy may vary by representation, but semantics may not.

For heap ADT cases, a specialization handle in the case object or its descriptor is acceptable.

For immediates/nullary values, use an existing canonical shared specialization/environment representation if possible.

Do **not** heap-box every `Option::None` solely to preserve specialization.

If the existing immediate encoding fundamentally cannot preserve exact generic specialization without requiring B3's entire reification architecture, stop at P4 and consult.

## 8.8 Bool representation

Add:

```rust
RuntimeAdtRepresentation::NativeBool
```

or the mechanically equivalent representation marker.

Semantic structure:

```text
Bool
├── Bool::True
└── Bool::False
```

Physical structure may remain:

```text
ValueTag::Bool
payload 0/1
```

`runtime_variant_of(true)` and `runtime_variant_of(false)` must return canonical runtime variant IDs.

## 8.9 Variant class allocator

Create one reusable internal class/metaclass-pair allocator.

Conceptually:

```text
allocate class
allocate metaclass

metaclass.class      = Metaclass
metaclass.superclass = superclass.class

class.class          = metaclass
class.superclass     = superclass
```

Use the same invariant-preserving mechanism for:

- ordinary generated classes where appropriate;
- hidden exact sum variant behavior classes.

Do not manually construct variant rows with `class = Class`.

## 8.10 Universal intrinsic path

Typing:

```text
BinaryOp::Same
    -> analyze operands
    -> result Bool
    -> intrinsic semantic record
```

Lowering:

```text
BinaryOp::Same
    -> Bytecode::Same
```

Execution:

```text
Bytecode::Same
    -> VM::semantic_same
```

No ordinary dispatch stage belongs in the chain.

---

# 9. Ownership boundaries

| Fact | Canonical owner | Consumers | Forbidden duplicate authority |
|---|---|---|---|
| Built-in superclass topology | `UNIVERSE_CLASS_RELATIONS` | bootstrap, semantic baseline, invariant checker | second hard-coded class table |
| Semantic top | `TypeStore::any()` / `TypeData::Any` | checker, relations, type tests | nominal duplicate Any |
| Source identity of Any | canonical Universe declaration | builtin resolver | alternate Any declaration |
| Runtime class identity | `CoreClasses` + Heap class rows | VM | semantic TypeId as heap ClassId |
| Instance stratum | `ClassObject` metadata derived from canonical topology | `semantic_same`, assertions | a second hierarchy |
| Data exact specialization | existing data registry + `RuntimeTypeRef` | construction, sameness | inferred type from payload |
| Sum declaration structure | enum semantic/lowering descriptors | compiler/VM | runtime AST reconstruction |
| Sum exact specialization | new construction-site recipe + runtime specialization | sum construction, sameness, future reification | declaration-global generic specialization |
| Bool semantic variants | ordinary enum semantics | compiler/runtime/reflection | standalone source True/False declarations |
| Bool physical representation | VM `ValueTag::Bool` | VM | semantic classification |
| Nil semantic kernel identity | canonical private Universe Nil | VM | guest namespace |
| Nil privacy | Universe export/name-resolution boundary + runtime escape checks | source/compiler/VM | deleting kernel identity |
| `===` semantics | `VM::semantic_same` | `Bytecode::Same` | `Object#===` primitive |
| `is` semantics | canonical type-test machinery | checker/compiler/VM | ordinary method dispatch |
| Artifact compatibility | owning artifact codecs/schema/fingerprint | loader | accepting stale topology silently |

---

# 10. Durable invariants

## Tower

**B2-TOWER-01 — Any root**

```text
Any.superclass == none
```

and `Any` is semantic top.

**B2-TOWER-02 — Two direct semantic strata**

```text
Object.superclass == Any
Value.superclass  == Any
```

No third direct public stratum exists.

**B2-TOWER-03 — No cross-stratum inheritance**

An Object-stratum class cannot inherit from a Value-stratum class, and vice versa, except both meet at `Any`.

**B2-TOWER-04 — Declaration-category parenting**

```text
class        -> Object
product data -> Data
sum data     -> SumData
variant      -> sum root
```

**B2-TOWER-05 — Single built-in topology catalog**

Canonical built-in parent edges are not independently duplicated.

## Metaclasses

**B2-META-01**

```text
Any.class.superclass == Class
```

**B2-META-02**

For canonical `X != Any`:

```text
X.class.superclass == X.superclass.class
```

**B2-META-03**

Every generated variant behavior class owns a proper metaclass.

## Types

**B2-TYPE-01**

Canonical source `Any` maps to `TypeData::Any`.

**B2-TYPE-02**

No nominal duplicate of `Any` exists.

**B2-TYPE-03**

`Object` has no top-type shortcut.

**B2-TYPE-04**

`Never` remains the bottom type/form and is not turned into a class.

## Strata

**B2-STRATUM-01**

Class stratum metadata describes instances, not the class object.

**B2-STRATUM-02**

Metaclass/class objects remain Object-stratum runtime values.

## Values

**B2-VALUE-01**

Object exact sameness is allocation identity.

**B2-VALUE-02**

Value exact sameness requires the same exact semantic type.

**B2-VALUE-03**

Structural Value sameness recursively applies `===` to corresponding components.

**B2-VALUE-04**

Opaque kernel Values compare canonical representations.

**B2-VALUE-05**

Generic and phantom arguments participate in exact identity even when behavior class and layout are shared.

**B2-VALUE-06**

Existing `RuntimeTypeRef` machinery is the runtime semantic identity substrate.

## Bool

**B2-BOOL-01**

Bool is an ordinary closed semantic sum.

**B2-BOOL-02**

Immediate encoding does not alter Bool's semantic classification.

**B2-BOOL-03**

`true` and `false` have exact variant identity.

## Intrinsics

**B2-INTRINSIC-01**

`is` and `===` cannot be declared, overridden, intercepted, or reified as ordinary callable methods.

**B2-INTRINSIC-02**

`===` has one execution authority: `VM::semantic_same`.

## Nil

**B2-NIL-01**

Nil is a canonical private kernel Value class.

**B2-NIL-02**

```text
Nil.superclass == Value
```

**B2-NIL-03**

Nil is absent from guest exports, prelude bindings, ordinary lookup, construction, and user conformance targeting.

**B2-NIL-04**

Raw Nil never crosses a guest-visible value boundary.

**B2-NIL-05**

Internal canonical sentinel sameness satisfies:

```text
Nil === Nil
```

**B2-NIL-06**

`UniverseKey::Nil` and `CoreClasses::nil_class` are bootstrap identities, not evidence of public export.

## Bootstrap

**B2-BOOT-01**

Missing Data/ADT descriptors cannot fall back to `Object`, `Any`, or another cross-stratum class.

Missing descriptor state is an invariant failure or checked runtime error at the appropriate boundary.

## Artifacts

**B2-ART-01**

Source and artifact bootstrap produce the same class/value semantics.

**B2-ART-02**

Artifacts encoding obsolete class topology or incompatible ADT specialization metadata are rejected before execution.

## Capabilities

**B2-CAP-01**

Comparison behavior is not universal merely because it historically lived on Object.

**B2-CAP-02**

`Hash` remains an opt-in capability; B2 does not implement full derived structural Hash.

---

# 11. Non-goals

B2 does not implement:

- public reified type descriptors from B3;
- complete generic reification for every language category beyond the minimum required to make B2's values sound;
- public Product/Sum/Variant structural reflection;
- compiler-derived `Product` or `Sum` conformances if that remains assigned to B5;
- conditional derived `Eq`/`Hash`;
- key-witness composition;
- heterogeneous `any Hash` collection semantics;
- `deriving Enum`;
- route sets;
- typed interception;
- proxies/prototypes;
- immutable dispatch worlds;
- new `name` semantics on `Any`;
- functional update syntax;
- general conversion redesign;
- removal of `Bool.call` compatibility APIs;
- collection redesign merely because Tuple leaves `Collection`;
- optimization work beyond preserving B2 performance.

Do not opportunistically implement downstream Buildwork specifications.

---

# 12. Expected impact map

## Native metadata

```text
telos-native-meta/src/universe.rs
```

Expected:

- `Any`, `Value`, `Data`, `SumData` keys;
- canonical source identities;
- new parent relations;
- Nil private export status;
- Bool source classification changes;
- catalog/fingerprint changes.

## Core class bootstrap

```text
telos-core/src/universe/core_classes.rs
telos-core/src/universe/invariants.rs
telos-core/src/heap/class.rs
telos-core/src/universe/mod.rs
```

Expected:

- new roots/metaclasses;
- stratum;
- generic metaclass-pair creation;
- law-based invariants.

## Core primitives/surface

```text
telos-core/src/universe/primitives.rs
telos-core/src/primitive/object.rs
telos-core/src/primitive/boolean.rs
telos-core/src/primitive/number.rs
telos-core/src/primitive/string.rs
telos-core/src/primitive/symbol.rs
```

Expected:

- universal primitive installation moves;
- `object_same` disappears;
- Bool integrates with enum semantics;
- no public Nil path.

## Runtime values/products/sums

```text
telos-core/src/value/mod.rs
telos-core/src/data.rs
telos-core/src/adt.rs
telos-core/src/product/anonymous.rs
telos-core/src/vm/data.rs
telos-core/src/vm/adt.rs
telos-core/src/vm/mod.rs
telos-core/src/vm/dispatch.rs
telos-core/src/vm/send.rs
```

Expected:

- Data/SumData parenting;
- sum specialization;
- NativeBool;
- exact sameness;
- missing-descriptor hardening.

## Semantic lowering/compiler

```text
telos-core/src/modules/semantic_lowering.rs
telos-core/src/modules/materialize.rs
telos-core/src/compiler/lib/enum_decl.rs
telos-core/src/compiler/lib/associated.rs
telos-core/src/compiler/lib/expr.rs
telos-core/src/compiler/lib/class_decl.rs
telos-core/src/compiler/lib/product_opt.rs
```

Expected:

- exact variant construction recipes;
- no specialization erasure;
- intrinsic `===` execution path preserved.

## Semantic core

```text
telos-semantic/src/core_surface/identity.rs
telos-semantic/src/canonical_baseline.rs
telos-semantic/src/db/query.rs
telos-semantic/src/types/relation.rs
telos-semantic/src/types/store.rs
telos-semantic/src/types/native.rs
telos-semantic/src/typing_builtins.rs
telos-semantic/src/types/annotation.rs
telos-semantic/src/signature.rs
telos-semantic/src/checker/context.rs
telos-semantic/src/checker/expression.rs
telos-semantic/src/const_native.rs
telos-semantic/src/enum_semantics.rs
```

Expected:

- new canonical declarations;
- Any mapping;
- hierarchy rules;
- no Object-top shortcut;
- intrinsic operator typing;
- native ABI top migration.

## Native surface

```text
telos-native-surface/src/lib.rs
```

Audit every place where `Object` means “ABI accepts arbitrary Telos value.”

Migrate that semantic use to `Any` or an explicit ABI wildcard if such a representation already exists.

Do not change genuine identity-object requirements.

## Universe source

At minimum:

```text
packages/universe/src/typing/types.telos
packages/universe/src/object/object.telos
packages/universe/src/scalar/bool.telos
packages/universe/src/scalar/nil.telos
packages/universe/src/option.telos
packages/universe/src/result.telos
packages/universe/src/object/ordering.telos
packages/universe/src/scalar/string.telos
packages/universe/src/scalar/char.telos
packages/universe/src/scalar/symbol.telos
packages/universe/src/numbers/...
packages/universe/src/collections/...
```

Do not move canonical `Any` to another module. Preserve its existing canonical declaration identity.

## Artifacts

Likely impact:

```text
telos-compiler-artifact/
telos-type-meta/
telos-core/src/artifact/
telos-semantic/src/artifact/
artifacts/universe.telosc
```

Only bump schemas whose encoded representation actually changes.

---

# 13. Implementer decision authority

## FIXED

Luna must not change:

- `Any` is both runtime root and semantic top.
- source Any maps to existing `TypeData::Any`.
- Object and Value are disjoint direct strata.
- ordinary class defaults to Object.
- product data defaults to Data.
- sum data defaults to SumData.
- Bool is a semantic sum.
- Nil is private but under Value.
- Char is an opaque Value for this plan.
- `===` is final intrinsic, not ordinary dispatch.
- exact generic arguments participate in Value sameness.
- runtime sum exactness reuses canonical runtime type machinery.
- variant classes have proper metaclasses.
- missing descriptors fail closed.
- Tuple leaves nominal Collection inheritance.
- Nil remains unexported.
- no B3/B5/B6/B7 scope expansion.

## MECHANICALLY FLEXIBLE

Luna may adapt:

- private helper names;
- exact Rust enum names for stratum;
- whether a helper lives in `core_classes.rs` or a private adjacent module;
- vector/map implementation used for specialization interning;
- test module placement within the existing harness;
- temporary local variable names;
- equivalent current artifact APIs;
- exact source file used for newly introduced Value/Data/SumData declarations if dependency-cycle constraints require it, provided canonical IDs are updated once and remain stable;
- mechanical schema version numbers according to current live constants.

## VERIFY-FIRST

Before editing, confirm:

- B0's final names (`TestOf` versus transitional names);
- B1's final ErrorObject/error-data disposition;
- whether `LANG013` is free;
- actual current artifact schema numbers;
- current native-surface encoding;
- exact `RuntimeTypeRecipe` forms supported for `ExactCase`;
- whether immediate Option already gained specialization support during B0/B1;
- whether `ClassObject` changed during predecessor work;
- whether source-level `Any` identity still resides at `universe.typing.types.Any`;
- whether any Object-as-top shortcuts were removed by B0/B1;
- whether current performance tooling still uses `scripts/bench.sh vm`;
- current source-denied artifact-bootstrap status.

A VERIFY-FIRST difference may be adapted locally only when it changes mechanics.

If it invalidates architecture, STOP.

---

# 14. Global STOP / CONSULT triggers

Stop implementation and produce an incident packet if any of these occurs.

## Identity/type architecture

1. Making source `Any` a class would require creating a nominal semantic type distinct from `TypeData::Any`.
2. The runtime cannot associate a canonical class with semantic `Any` without introducing duplicate top identities.
3. A proposed fix needs payload inspection to reconstruct generic type arguments.
4. Exact sum identity appears to require a new type algebra instead of `RuntimeTypeRef`.

## Sum specialization

5. `Option<Int>::None` cannot preserve its exact specialization under the current immediate representation without a cross-cutting design not bounded by B2.
6. A generic sum construction site does not expose enough semantic type information to build a `RuntimeTypeRecipe`.
7. Static constants, callable-family construction, and direct constructor invocation require incompatible specialization models.
8. Two plausible specialization architectures remain after one focused investigation.

## Hierarchy

9. A compiler subsystem requires Object to remain implicit top for correctness rather than merely legacy convenience.
10. Moving a kernel scalar to Value requires retaining mutable/identity semantics incompatible with Value laws.
11. Char turns out to have observable hidden mutable/allocation identity.
12. Tuple relies on nominal `Collection` inheritance for semantics that cannot be expressed through its existing protocol/conformance surface.

## Intrinsics

13. Removing the runtime `===` method breaks an intended reflective guarantee that contradicts `FIN-INTRINSIC`.
14. `BinaryOp::Same` cannot be typed without passing through ordinary dispatch because semantic infrastructure lacks an intrinsic-result product.
15. overriding/intercepting `===` is relied on by accepted current specifications.

## Nil

16. A guest-visible operation legitimately returns raw Nil rather than Option/Unit/error.
17. `Nil` must be exported for bootstrap correctness.
18. putting Nil under Value causes guest-visible inheritance solely because export/privacy and class hierarchy are improperly coupled.

## Artifacts

19. An old artifact cannot be reliably distinguished from the new topology.
20. artifact import would need to reconstruct missing exact generic sum identity from runtime values.
21. source and artifact bootstrap disagree after one serious correction.

## Testing/debugging

22. The same semantic failure remains after two serious architecture-consistent correction attempts.
23. a proposed workaround duplicates canonical state or weakens an invariant.
24. passing a gate requires changing the expected semantics rather than fixing implementation.
25. B2 causes scope expansion into B3/B5/B6/B7.

The incident packet must include:

```text
HEAD
task/gate
minimal reproducer
observed behavior
relevant source excerpts
current hypothesis
architecture conflict
options considered
recommended ruling
tests needed
whether the plan needs amendment
```

---

# 15. Debugging budget

## Mechanical errors

Allowed:

```text
up to 3 coherent correction cycles
```

Examples:

- stale helper name;
- import;
- borrow/lifetime adaptation;
- moved schema type;
- test path;
- formatter/compiler signature drift.

Continue while each cycle produces new information.

## Semantic failures

For one failing invariant:

```text
1. record observed result
2. state one primary hypothesis
3. run one discriminating test/read
4. perform one architecture-consistent correction
5. rerun exact reproducer
```

A second serious correction is permitted if the evidence clearly distinguishes another cause.

After that:

```text
STOP / CONSULT
```

Do not random-walk through patches.

---

# 16. Testing-surface analysis

The following coverage obligations are mandatory.

| ID | Obligation |
|---|---|
| B2-COV-01 | Any/Object/Value/Data/SumData runtime hierarchy |
| B2-COV-02 | parallel metaclass rule, including Any root exception |
| B2-COV-03 | generated variant owns metaclass |
| B2-COV-04 | source Any and `store.any()` canonical identity |
| B2-COV-05 | Object no longer top |
| B2-COV-06 | ordinary class defaults to Object |
| B2-COV-07 | product data defaults to Data |
| B2-COV-08 | sum data defaults to SumData |
| B2-COV-09 | Tuple/Record/Pack placement; Tuple !<: Collection |
| B2-COV-10 | kernel opaque Values placement |
| B2-COV-11 | Bool registered as exact two-variant sum |
| B2-COV-12 | Bool immediate representation preserved |
| B2-COV-13 | Bool variant `class` and runtime variant identity |
| B2-COV-14 | generic sum exact specialization |
| B2-COV-15 | phantom/generic Data exactness retained |
| B2-COV-16 | `===` has no ordinary dispatch target |
| B2-COV-17 | Object allocation sameness |
| B2-COV-18 | Int representation-independent exactness |
| B2-COV-19 | Float bit exactness |
| B2-COV-20 | String/Symbol/Char exactness |
| B2-COV-21 | anonymous product exactness |
| B2-COV-22 | declared Data exactness |
| B2-COV-23 | sum exactness |
| B2-COV-24 | nested Object component identity cutoff |
| B2-COV-25 | record observation canonicality relevant to VALUE-EGAL |
| B2-COV-26 | Nil -> Value and private |
| B2-COV-27 | raw sentinel escape prevention |
| B2-COV-28 | Any universal surface works on Object and Value instances |
| B2-COV-29 | Object-only behavior absent from Values |
| B2-COV-30 | native signatures use Any when they mean top |
| B2-COV-31 | source/artifact tower parity |
| B2-COV-32 | stale artifact rejection |
| B2-COV-33 | missing Data/ADT descriptor fails closed |
| B2-COV-34 | source bootstrap |
| B2-COV-35 | source-denied artifact bootstrap |
| B2-COV-36 | lookup/value-operation performance does not regress materially |

---

# 17. Verification execution budget

## BUILD mode

Run only discriminating tests.

Expected budget per patch:

```text
2–8 exact regressions
1 cargo check of directly changed crates
1 focused existing suite only when a coherent subsystem cut is complete
```

Preferred commands:

```sh
RUSTFLAGS='' cargo check \
  -p telos-native-meta \
  -p telos-semantic \
  -p telos-core
```

and filtered tests:

```sh
RUSTFLAGS='' cargo test -p telos-semantic --test semantic b2_
RUSTFLAGS='' cargo test -p telos-core --test core b2_
```

Use narrower path/name filters whenever possible.

## STABILIZE mode

Run affected suites:

```sh
RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::native_core
RUSTFLAGS='' cargo test -p telos-core --test core object_model::invariants
RUSTFLAGS='' cargo test -p telos-core --test core language::numeric_values
RUSTFLAGS='' cargo test -p telos-core --test core language::data_e2e
RUSTFLAGS='' cargo test -p telos-core --test core language::option
```

Also run focused artifact tests after artifact changes.

## CERTIFY mode

Only P6/checkpoint certification should run broad gates.

Do **not** run during ordinary BUILD:

```text
full workspace test
full workspace clippy
full release build
all semantic integration tests
all telos-core tests
all performance suites
repeated Universe rebuilds after every source edit
```

A broad failing suite is not a debugging oracle.

---

# 18. Baseline and unrelated-failure policy

Classify every unexpected failure.

## A — Caused

Directly attributable to B2.

Fix before the relevant gate closes.

## B — Possibly caused

Mechanism plausibly overlaps B2.

Run one discriminating test or source trace.

Then classify A or C.

## C — Unrelated

Clearly pre-existing or outside B2's changed mechanisms.

Record and defer.

Do not repair.

## D — Baseline blocker

A known predecessor/tooling failure prevents a required gate from being executed or interpreted.

Record separately.

Do not claim PASS.

If a required B2 acceptance property cannot be demonstrated because of D, checkpoint verification remains blocked even if implementation appears correct.

---

# 19. Patch sequence

```text
P0  Normative closure + takeover census
 │
 ▼
P1  Root topology + semantic relation substrate
 │
 ▼
P2  Universal surface + kernel Value cut + core capability ownership
 │
 ▼
P3  Product/sum runtime placement + variant metaclasses
 │
 ▼
P4  Bool semantic sum + exact generic sum specialization
 │
 ▼
P5  Complete VALUE-EGAL + intrinsic hardening
 │
 ▼
P6  Nil privacy + artifacts + invariants + performance + certification
```

P4 is the highest architectural-risk patch.

P2 is the highest atomic-surface migration patch.

---

# 20. LANG013.C1.P0 — Normative Closure and Live Census

```yaml
id: LANG013.C1.P0
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
depends_on:
  - completed B0
  - completed B1
follows: null
```

## Purpose

Freeze the exact B2 semantic target against the live post-B1 repository before any class-graph mutation.

P0 is intentionally documentation, census, baseline, and discriminating-test preparation.

## Preconditions

- B0 has passed its required exit gates.
- B1 semantic cutover is complete enough that its class/data inventory is stable.
- worktree is understood and user changes are protected.

## Consumes

- explicit B2 rulings;
- current ratified Buildwork specs;
- post-B1 source tree;
- current artifact/schema state.

## Produces

- adopted Nil amendment;
- adopted Char placement;
- adopted Bool source target;
- exact-sum runtime design record;
- live Object-as-top census;
- live hierarchy-source census;
- current artifact compatibility map;
- performance baseline;
- checkpoint and coverage ledger.

## T1 — Create checkpoint scaffolding and takeover packet

### Files

Create:

```text
docs/implementation/LANG013-buildwork-b2-class-tower/PROGRAM.md
docs/implementation/LANG013-buildwork-b2-class-tower/C1-class-tower/CHECKPOINT.md
```

Add numbered plan files if repository convention requires each plan to live separately.

### Required shape

Record:

```text
HEAD
branch
working tree
predecessor outcomes
current artifact hash
schema versions
known baseline failures
performance commands/results
```

### Forbidden

- no source-code changes;
- no silent assumption that planning-time HEAD is still current.

### Test/run

None beyond baseline probes.

### Acceptance

Checkpoint accurately represents takeover state.

---

## T2 — Adopt B2 normative amendments

### Files

At minimum:

```text
docs/work/history/buildwork/ratified/class-tower.md
docs/work/history/buildwork/README.md
```

and effective specs affected by adoption.

### Required amendments

#### Nil

Replace the obsolete “outside semantic tower” statement with:

```text
Nil is a private canonical kernel Value class.
It is not a public source type/value and may not escape as a raw sentinel.
```

#### Char

Record:

```text
Char is an opaque kernel Value.
Char !<: Data.
```

#### Bool

Record canonical source semantics:

```telos
native data Bool {
  True
  False
}
```

and explicitly separate:

```text
semantic sum identity
from
physical immediate encoding
```

#### Exact sums

Record that generic sum runtime values retain exact applied semantic type using the canonical runtime semantic-type substrate.

### Forbidden

Do not use P0 to redesign public reflection.

### Acceptance

No remaining B2 topology question is left for Luna to improvise.

---

## T3 — Produce live semantic/topology census

Search and classify every meaningful use of:

```text
UniverseKey::Object
object_class
is_object(...)
"Object" in native type forms
Object superclass fallback
Object default parent
Object native ABI wildcard
```

Each occurrence receives one classification:

```text
KEEP_OBJECT
CHANGE_TO_ANY
CHANGE_TO_VALUE
CHANGE_TO_DATA
CHANGE_TO_SUMDATA
REMOVE_SPECIAL_CASE
INVESTIGATE
```

Do the same for:

```text
Nil
Bool/True/False
Tuple parentage
variant class allocation
=== primitive
```

### Acceptance

No known hidden Object-as-top assumption remains uncatalogued.

---

## T4 — Freeze exact-sum specialization architecture

Trace every variant construction lane:

```text
semantic associated resolution
static/direct variant construction
callable-family variant construction
static constants
bytecode ConstructVariant
VM construct_variant_value
NativeOption
```

Confirm that the construction site has or can receive the exact semantic result type.

Prepare a short design note with the exact structures to modify.

### STOP

If exact type information is absent before compiler lowering and must be reconstructed from runtime payload, consult.

### Acceptance

One bounded architecture exists for:

```text
generic heap sum
generic singleton sum
NativeOption
future NativeBool
```

---

## T5 — Capture performance and bootstrap baseline

Capture:

```text
source Universe bootstrap
artifact bootstrap
ordinary method send
class-side send
Int arithmetic
String operation
type test
===
Data exact equality
Tuple access
sum construct/match
```

Use existing benchmark infrastructure rather than inventing a new benchmark framework.

Record commands and noise.

### Acceptance

P6 has a meaningful before/after comparison.

---

## P0 gate

P0 closes when:

```text
normative target is unambiguous
exact-sum design is bounded
all Object-as-top uses are classified
predecessors are ready
baseline evidence is recorded
```

---

# 21. LANG013.C1.P1 — Root Topology and Semantic Relation Substrate

```yaml
id: LANG013.C1.P1
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
depends_on:
  - LANG013.C1.P0
follows: LANG013.C1.P0
```

## Purpose

Introduce the new root classes and semantic identity relationships without yet moving every public kernel value into the Value stratum.

P1 establishes the substrate on which the atomic P2 surface migration can operate.

## T1 — Extend canonical Universe metadata

### Read/edit

```text
telos-native-meta/src/universe.rs
```

### Required

Add canonical keys for:

```text
Any
Value
Data
SumData
```

Preserve:

```text
Nil
```

Define final built-in root edges:

```text
Any     -> none
Object  -> Any
Value   -> Any
Data    -> Value
SumData -> Data
```

Do not yet force every existing kernel class parent change if that would make P1 unable to bootstrap independently; P2/P3 own those category moves.

Mark Nil non-exported if this can be done independently now.

### Forbidden

- second parent table;
- deleting Nil;
- making UniverseKey imply export.

### Tests

Add catalog-level assertions that new keys resolve and that Nil is canonical but non-exported.

---

## T2 — Bootstrap Any/Value/Data/SumData and their metaclasses

### Read/edit

```text
telos-core/src/universe/core_classes.rs
telos-core/src/heap/class.rs
```

### Required

Expand `CoreClasses`:

```rust
any_class
object_class
value_class
data_class
sum_data_class
```

Preserve:

```rust
nil_class
```

Create proper class/metaclass rows.

Root rules:

```text
Any.superclass = none
Any.class.superclass = Class
```

For all other roots, apply the parallel rule.

Introduce `InstanceStratum`.

Expected:

```text
Any      Universal
Object   Object
Value    Value
Data     Value
SumData  Value
Nil      Value
```

The actual class objects themselves remain Object-stratum runtime objects.

### Required helper

Refactor enough class-pair allocation that future generated variant classes can use the same invariant-preserving operation.

Do not yet broadly rewrite all class creation if unnecessary.

### Tests

Extend:

```text
telos-core/tests/core/object_model/invariants.rs
```

with `b2_` tests for root topology and stratum.

---

## T3 — Convert source Any to canonical class without duplicating semantic Any

### Read/edit

```text
packages/universe/src/typing/types.telos
telos-semantic/src/typing_builtins.rs
telos-semantic/src/types/annotation.rs
telos-semantic/src/types/store.rs
telos-semantic/src/core_surface/identity.rs
```

### Required

Source declaration becomes a runtime class declaration while its semantic type resolution remains:

```rust
store.any()
```

Add core declaration identities for:

```text
Any
Value
Data
SumData
```

### Critical regression

Assert:

```text
resolve(canonical source Any) == store.any()
```

and prove no `TypeData::Nominal { declaration: Any }` is introduced as a second top type.

### STOP

Any duplicate semantic top identity => consult immediately.

---

## T4 — Remove Object-as-top type relation

### Read/edit

```text
telos-semantic/src/types/relation.rs
telos-semantic/src/db/query.rs
telos-semantic/src/canonical_baseline.rs
```

### Required

Remove rules equivalent to:

```rust
is_object(sup_decl) => proven
```

Generic top behavior remains:

```text
T <: Any
```

through `TypeData::Any`.

Make hierarchy defaults declaration-category aware rather than treating missing parent information as Object universally.

At this stage:

```text
ordinary class -> Object
kernel root declarations -> explicit canonical parent
```

P3 will activate Data/sum category parenting for runtime materialization.

### Tests

Add semantic regressions:

```text
Int <: Any
Object <: Any
Value <: Any
Object !<: Value
Value !<: Object
```

and an ordinary fixture class:

```text
Foo <: Object
Foo <: Any
Foo !<: Value
```

---

## P1 focused verification

```sh
RUSTFLAGS='' cargo test -p telos-semantic --test semantic b2_any
RUSTFLAGS='' cargo test -p telos-semantic --test semantic b2_stratum
RUSTFLAGS='' cargo test -p telos-core --test core b2_root
RUSTFLAGS='' cargo test -p telos-core --test core object_model::invariants
```

Then:

```sh
RUSTFLAGS='' cargo check \
  -p telos-native-meta \
  -p telos-semantic \
  -p telos-core
```

Do not run the full workspace.

## P1 acceptance

- Any exists as runtime root.
- Object and Value are direct children.
- source Any is still semantic `TypeData::Any`.
- Object-top shortcuts are gone.
- metaclass root rule is correct.
- stratum metadata exists.
- Nil can already be classified Value/private if activated.
- no public kernel scalar has yet been broken by losing universal Object methods.

---

# 22. LANG013.C1.P2 — Universal Surface and Kernel Value Cut

```yaml
id: LANG013.C1.P2
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
depends_on:
  - LANG013.C1.P1
follows: LANG013.C1.P1
```

## Purpose

Perform the atomic semantic cut that moves universal behavior to `Any` while moving opaque kernel Values out of `Object`.

This patch must not leave a state where `Int <: Value` but universal operations still exist only on `Object`.

## T1 — Move universal declarations to Any

### Read/edit

```text
packages/universe/src/typing/types.telos
packages/universe/src/object/object.telos
```

Move or redeclare on canonical Any:

```text
class
toString
==
!=
matches
understands
perform
respondsTo
doesNotUnderstand
methodFor
is
===
```

Do **not** move:

```text
name
class=
identity-specific hash
rawAttributes
attachAttribute
freezeAttributes
invariantEnter
invariantExit
```

Do not make `hash` universal.

### Signature migration

Where a universal parameter currently uses `Dynamic` or `Object` solely because Object historically meant top, use the canonical B2/B0 type where appropriate.

Do not mechanically replace every Dynamic with Any; Dynamic remains a distinct gradual boundary.

---

## T2 — Make `is` and `===` true intrinsic facades

### Read/edit

```text
docs/work/history/buildwork/ratified/final-members.md   # confirm adopted wording
packages/universe/src/typing/types.telos
telos-semantic/src/checker/context.rs
telos-semantic/src/checker/expression.rs
telos-semantic/src/const_native.rs
telos-core/src/compiler/lib/class_decl.rs
telos-core/src/compiler/lib/expr.rs
telos-core/src/universe/primitives.rs
telos-core/src/primitive/object.rs
```

### Required

For `===`:

- semantic checker does not resolve selector `"==="`;
- compiler still emits `Bytecode::Same`;
- runtime no longer installs an Object/Any Method for `===`;
- no Method/Family can reify it;
- declaration attempts are reserved/rejected;
- Universe itself receives no exemption.

For `is`:

- declaration identity moves from Object facade to Any facade;
- type-test authority remains canonical membership machinery.

### Tests

Add:

```text
b2_same_has_no_dispatch_target
b2_same_cannot_be_overridden
b2_same_cannot_be_declared_in_impl
b2_same_has_no_method_ref
b2_is_owned_by_any
```

Use current diagnostics rather than inventing B2-specific error codes unless necessary.

---

## T3 — Reparent opaque kernel Values

Change canonical parents:

```text
Number -> Value
String -> Value
Symbol -> Value
Char   -> Value
Nil    -> Value
```

`Int`/`Float` remain under Number.

Nil remains private.

Do not put these under Data.

### Tests

Assert each:

```text
<: Value
<: Any
!<: Object
```

and that universal methods continue to function.

Examples:

```telos
1.class
1.toString
1 == 1
1.respondsTo(...)
"abc".class
#foo.class
'a'.class
```

---

## T4 — Migrate native top/wildcard uses

Audit:

```text
telos-semantic/src/signature.rs
telos-semantic/src/types/native.rs
telos-native-surface/src/lib.rs
native metadata declarations
```

For each historical Object slot, distinguish:

```text
actual Object requirement
versus
“any Telos value” ABI slot
```

The latter becomes `Any` unless the repository already has an explicit ABI-erasure representation with exactly the intended semantics.

### Forbidden

Do not make every native method accept Any merely to silence type mismatches.

---

## T5 — Land bounded core capability ownership

B2 owns only the early class-tower capability surface necessary to remove false universal behavior.

Declare/finalize the foundational capability names required by the adopted core-traits specification:

```text
Eq
Hash
PartialOrd
Ord
Enum
```

Move comparison operators away from universal Any/Object ownership according to the accepted ordering model.

Use canonical:

```text
<=>
```

where the adopted specification requires it.

Explicitly defer:

```text
derived Data Eq/Hash
conditional Hash
collection key witnesses
deriving Enum
Sum/Product derived classification
```

### STOP

If this task expands into B6/B7 witness derivation, stop and split scope.

---

## P2 focused verification

Run new intrinsic/universal regressions first.

Then focused kernel tests:

```sh
RUSTFLAGS='' cargo test -p telos-core --test core language::numeric_values
RUSTFLAGS='' cargo test -p telos-core --test core language::chars
RUSTFLAGS='' cargo test -p telos-core --test core language::strings_text_model
RUSTFLAGS='' cargo test -p telos-core --test core object_model::invariants
```

Run semantic core-surface tests affected by ownership.

## P2 acceptance

A Value-stratum `Int`, String, Symbol, or Char can access every promised universal Any operation despite no longer inheriting Object.

Object-only behavior is absent.

`===` cannot be dispatched.

---

# 23. LANG013.C1.P3 — Product/Sum Placement and Variant Metaclasses

```yaml
id: LANG013.C1.P3
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
depends_on:
  - LANG013.C1.P2
follows: LANG013.C1.P2
```

## Purpose

Move declared products, recognized products, and sums to their final Value-stratum parents and repair generated variant class topology.

## T1 — Product Data parent

### Read/edit

```text
telos-core/src/vm/data.rs
telos-semantic/src/canonical_baseline.rs
telos-semantic/src/db/query.rs
telos-core/src/compiler/lib/class_decl.rs
```

Change runtime behavior-class parent:

```diff
- object_class
+ data_class
```

for declared product Data.

Artifact preallocation validation must expect the same parent.

### Required

This is declaration-category semantics, not an inference based on fields at runtime.

---

## T2 — Recognized products

Reparent:

```text
Tuple  -> Data
Record -> Data
Pack   -> Data
```

Remove:

```text
Tuple <: Collection
```

Preserve iteration/access behavior through traits/protocols/inherent behavior already available.

### Tests

Assert:

```text
Tuple <: Data
Tuple <: Value
Tuple !<: Object
Tuple !<: Collection

Record <: Data
Pack <: Data
```

Run focused Tuple/Record/Pack runtime tests.

### STOP

If a semantic operation genuinely requires `Tuple <: Collection` rather than a capability, investigate and consult before retaining fake inheritance.

---

## T3 — Sum roots under SumData

### Read/edit

```text
telos-core/src/vm/adt.rs
telos-core/src/adt.rs
telos-semantic/src/canonical_baseline.rs
telos-semantic/src/db/query.rs
```

General enum roots:

```diff
- Object
+ SumData
```

Canonical:

```text
Option
Result
Ordering
```

must agree with native metadata.

User sums receive the same category parent.

---

## T4 — Repair variant class/metaclass allocation

Replace manual:

```rust
ClassObject::bare(...)
case_class.class = class_class
```

with the canonical class/metaclass-pair helper.

Required:

```text
variant.superclass       == sum root
variant.class.superclass == sum root.class
```

The variant metaclass itself is an instance of `Metaclass`.

### Tests

Cover:

```text
ordinary general sum
Option::Some/None
Result variants
Ordering variants
```

Bool comes in P4.

---

## T5 — Harden descriptor/class fallback

Audit `Value::class` and related Data/ADT class recovery.

Any path that currently says:

```text
descriptor missing -> Object
```

must be removed.

Missing specialization/descriptor is not a legitimate cross-stratum fallback.

Use:

- invariant assertion where state is compiler/VM impossible;
- checked internal error where malformed artifact/runtime input can cause it.

Do not substitute Any.

---

## P3 focused verification

```sh
RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::
RUSTFLAGS='' cargo test -p telos-core --test core language::data_e2e
RUSTFLAGS='' cargo test -p telos-core --test core language::data_runtime
RUSTFLAGS='' cargo test -p telos-core --test core language::option
RUSTFLAGS='' cargo test -p telos-core --test core collections::pack
RUSTFLAGS='' cargo test -p telos-core --test core b2_variant_metaclass
```

If `adts::` is too broad for BUILD, run only newly affected submodules and defer the full ADT set to stabilization.

## P3 acceptance

Every product/sum declaration materializes in the correct class stratum and every exact variant satisfies the ordinary parallel metaclass law.

---

# 24. LANG013.C1.P4 — Bool Sum and Exact Generic Sum Specialization

```yaml
id: LANG013.C1.P4
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
depends_on:
  - LANG013.C1.P3
follows: LANG013.C1.P3
risk: HIGH
```

## Purpose

Close the two genuinely new runtime architecture gaps:

1. Bool becomes a semantic sum while remaining immediate.
2. generic sum values retain exact applied semantic identity.

Do not begin P5 exact-sameness completion until P4 is sound.

---

## T1 — Convert Bool source to native sum

Target source:

```telos
//! Boolean logic and truth values.
//!
//! Bool is the canonical closed two-variant truth-value sum.
//! The VM may represent both variants as immediates.

from universe.text.errors import BoolParseError

native data Bool {
  True
  False
}

impl Bool {
  native Self.call() -> Bool
  native Self.call(_ value: Dynamic) -> Bool

  Self.parse(_ text: Dynamic) -> Result<Bool, BoolParseError> {
    let s = text.toString
    if s == "true" {
      return Result::Ok(true)
    }
    if s == "false" {
      return Result::Ok(false)
    }
    Result::Error(BoolParseError("Invalid boolean string: " + s))
  }

  native and(_ other: Bool) -> Bool
  native or(_ other: Bool) -> Bool
  const native not -> Bool

  native ifTrue(_ then: Dynamic) -> Dynamic
  native ifFalse(_ otherwise: Dynamic) -> Dynamic
  native ifTrue(_ then: Dynamic, ifFalse: Dynamic) -> Dynamic

  native hash -> Int

  toString -> String {
    match self {
      Bool::True => "true"
      Bool::False => "false"
    }
  }
}

export Bool
```

Retain current Bool compatibility calls for B2.

Do not migrate Bool conversion semantics in this patch.

---

## T2 — Register Bool as ordinary enum semantics

### Read/edit

```text
telos-semantic/tests/semantic/adts/native_core.rs
canonical Universe enum semantic registration
telos-core/src/compiler/lib/enum_decl.rs
telos-core/src/vm/adt.rs
```

Delete/invert the existing expectation:

```text
Bool remains primitive, not enum
```

Replace with:

```text
Bool is canonical enum
variants exactly True and False
both singleton/nullary
```

`True` and `False` cease to be independent source class declarations.

They remain hidden/exact runtime behavior classes generated/bound from Bool's variants.

---

## T3 — Add NativeBool runtime representation

### Read/edit

```text
telos-core/src/adt.rs
telos-core/src/vm/adt.rs
telos-core/src/value/repr.rs
artifact ADT representation codec if persisted
```

Add representation case:

```rust
NativeBool
```

Required constructor mapping:

```text
Bool::True  -> Value::bool(true)
Bool::False -> Value::bool(false)
```

Required introspection:

```text
runtime_variant_of(true)  -> True runtime variant
runtime_variant_of(false) -> False runtime variant

case_payload_len(true/false) -> 0
case_behavior_class(true)    -> Bool::True class
case_behavior_class(false)   -> Bool::False class
```

No allocation merely because Bool is now semantically a sum.

---

## T4 — Introduce variant construction exact-type product

### Read/edit

```text
telos-core/src/modules/semantic_lowering.rs
telos-core/src/compiler/lib/associated.rs
telos-core/src/compiler/lib/expr.rs
telos-core/src/compiler/lib/product_opt.rs
telos-core/src/modules/materialize.rs
executable semantics indexing
artifact projection/encoding as required
```

Current:

```text
ConstructVariant { variant, arity }
```

does not carry enough information for a generic runtime exact type.

Introduce a construction-site semantic product that carries:

```text
variant identity
arity
RuntimeTypeRecipe for exact constructed case type
required relocation metadata
```

The exact case type should derive from the semantic result already resolved at the construction site.

Do not compute it from runtime payloads.

### Bytecode

Prefer keeping the physical bytecode compact by indexing an executable construction-spec table.

For example conceptually:

```text
ConstructVariant { construction: u16 }
```

or retain arity inline if useful.

Do not force semantic metadata directly into each instruction.

Any opcode/wire change must obey append/versioning policy.

---

## T5 — Runtime specialization registry

Extend runtime ADT state with an interned specialization identity.

Conceptually:

```rust
RuntimeSumSpecialization {
    enum_id: RuntimeEnumId,
    exact_type: RuntimeTypeRef,
}
```

If exact case identity needs to be retained separately from root application, structure the specialization accordingly.

The semantic answer must distinguish:

```text
Option<Int>::None
Option<String>::None
```

even when:

```text
behavior_class == none_class
physical tag    == immediate none
```

### Required reuse

Use the same metadata-pool/type-recipe machinery as Data.

Semantic equivalence must use canonical runtime type equivalence rather than raw pointer/handle coincidence where the existing API requires semantic comparison.

---

## T6 — Integrate every variant construction lane

Audit and update:

```text
direct bytecode construction
associated constructor invocation
first-class variant constructor thunk
family invocation
static constant materialization
NativeOption
NativeBool
General ADT
```

No lane may silently construct a value without attaching/reaching its exact specialization.

### Critical negative test

Construct equivalent-looking values through two distinct lowering paths and prove the exact type is the same when semantics are the same.

---

## P4 tests

### Semantic

Replace old Bool regression with tests such as:

```text
b2_bool_is_canonical_sum
b2_bool_has_exact_two_variants
b2_bool_literal_exact_case_types
```

### Runtime

Add:

```text
b2_bool_immediate_is_registered_variant
b2_bool_variant_classes_obey_parallel_meta
b2_bool_construct_does_not_allocate

b2_option_none_retains_int_specialization
b2_option_none_int_differs_from_string_specialization
b2_some_retains_exact_application
b2_generic_result_retains_exact_application
b2_generic_sum_direct_and_family_construction_agree
```

### Existing

Run:

```sh
RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::native_core
RUSTFLAGS='' cargo test -p telos-core --test core language::option
```

Then exact new specialization tests.

## P4 STOP conditions

Mandatory consult if:

- immediate Option cannot retain specialization without boxing or major B3 machinery;
- RuntimeTypeRecipe cannot encode exact cases;
- generic sum specialization would be declaration-global rather than per exact application;
- a second exact-type registry appears necessary;
- static constants require a materially different identity model.

## P4 acceptance

Bool is an ordinary semantic sum, and every sum value can recover the exact semantic case/application required by `VALUE-EGAL`.

---

# 25. LANG013.C1.P5 — Complete VALUE-EGAL and Intrinsic Exact Sameness

```yaml
id: LANG013.C1.P5
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
depends_on:
  - LANG013.C1.P4
follows: LANG013.C1.P4
```

## Purpose

Make `VM::semantic_same` satisfy the complete two-stratum language law using the exact type infrastructure now available.

Do not add dispatch to implement equality.

---

## T1 — Establish stratum dispatch

At the beginning of semantic sameness, determine the semantic category without collapsing exact type.

Conceptually:

```text
if same raw representation where that is sufficient:
    fast accept only when consistent with semantic law

if different strata:
    false

Object:
    allocation identity

Value:
    exact semantic type first
    then category-specific canonical/structural comparison
```

Be careful with the existing early:

```rust
lhs.same_as(&rhs)
```

fast path.

It is valid only if raw sameness cannot make values of semantically different exact generic types compare equal.

Generic immediate Option is the important counterexample to audit.

A raw bit-pattern equality must not bypass exact applied-type comparison.

---

## T2 — Opaque kernel Values

Implement explicit semantics for:

### Int

Preserve current representation-independent integer content comparison:

```text
small 1 === heap BigInt(1)
```

when both exact type `Int`.

### Float

Compare IEEE bit representation.

Required:

```text
+0.0 !== -0.0
NaN bits X === NaN bits X
NaN payload X !== NaN payload Y
```

### String

Two Strings with the same canonical character content are exact-same even when allocations differ.

Do not use allocation identity.

### Symbol

Use canonical Symbol semantic identity/content.

### Char

Compare Unicode scalar value.

### Nil

The sole internal canonical Nil sentinel is exact-same to itself.

Nil is not a public test surface.

---

## T3 — Declared Data

Preserve existing descriptor/specialization authority.

Exact sameness is:

```text
same exact RuntimeTypeRef
AND
same logical shape
AND
recursive component ===
```

Do not regress phantom/generic identity.

If two Data descriptors share behavior class/layout but differ in exact generic arguments, `===` is false.

---

## T4 — Anonymous products

### Tuple

Require exact product type/shape and recursive values.

### Record

Require canonical logical key set/order and corresponding recursive values.

Any observation relevant to `VALUE-EGAL` must use canonical field order.

Audit:

```text
rawKeyAt
rawLabelAt
index-based record observation
Map conversion paths
```

if they can distinguish records that `===` considers identical.

Do not reorder evaluation; only canonicalize stored/observed semantic order.

### Pack

Require exact lane/label structure and recursive values.

Use existing anonymous product `exact_type` where present.

---

## T5 — Sums

For every sum:

```text
same exact applied semantic type
same exact variant
same payload arity/shape
recursive payload ===
```

Cover:

```text
General
NativeOption
NativeBool
Ordering
Result
```

For nullary variants, exact type + variant is sufficient.

No payload reconstruction is allowed to infer generic arguments.

---

## T6 — Object components terminate structural recursion

Example:

```telos
data BoxedRef(value: SomeObject)
```

Then:

```text
BoxedRef(o) === BoxedRef(o)       true
BoxedRef(o1) === BoxedRef(o2)     false when o1/o2 are distinct allocations
```

even when `o1 == o2`.

This provides the well-founded recursion boundary.

---

## T7 — Prove `===` remains non-reflective

Verify:

```text
no primitive Method installed
no selector lookup
no Method reference
no Family
no reflected binary route
no proxy/interceptor path
```

The source facade exists only to make the universal operation type-visible.

---

## P5 acceptance matrix

The implementation must include a table-driven or otherwise dense regression matrix covering at least:

| Left | Right | Result |
|---|---|---:|
| same ordinary object | itself | true |
| two distinct objects, same fields | each other | false |
| `Int(1)` immediate | heap `Int(1)` | true |
| `1` | `1.0` | false |
| `+0.0` | `-0.0` | false |
| NaN bits A | NaN bits A | true |
| NaN bits A | NaN bits B | false |
| separately allocated `"abc"` | `"abc"` | true |
| same Symbol | same Symbol | true |
| `'x'` | `'x'` | true |
| Bool True | Bool True | true |
| Bool True | Bool False | false |
| `Tagged<Int>(1)` | same exact construction | true |
| `Tagged<Int>(1)` | `Tagged<String>(...)` equivalent representation if possible | false |
| `Option<Int>::None` | same | true |
| `Option<Int>::None` | `Option<String>::None` | false |
| `Option<Int>::Some(1)` | same | true |
| `Result::Ok` | `Result::Error` | false |
| equal Tuple exact types | equal values | true |
| record source-order permutations | same logical record | true |
| same Pack | same Pack | true |
| Data containing same object | same | true |
| Data containing distinct objects | equivalent-looking | false |

Run:

```sh
RUSTFLAGS='' cargo test -p telos-core --test core language::numeric_values
RUSTFLAGS='' cargo test -p telos-core --test core language::data_e2e
RUSTFLAGS='' cargo test -p telos-core --test core collections::pack
RUSTFLAGS='' cargo test -p telos-core --test core b2_semantic_same
```

## P5 acceptance

`VM::semantic_same` is now a direct implementation of the language law rather than a collection of representation coincidences.

---

# 26. LANG013.C1.P6 — Nil Privacy, Artifacts, Invariants, Performance, and Certification

```yaml
id: LANG013.C1.P6
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
depends_on:
  - LANG013.C1.P5
follows: LANG013.C1.P5
```

## Purpose

Finish the migration by proving private sentinel containment, eliminating brittle topology assumptions, migrating artifacts, and certifying source/artifact/performance parity.

---

## T1 — Nil privacy and escape audit

### Source/metadata

Target:

```telos
//! Private runtime sentinel.
//!
//! Kernel-only Value used for VM sentinel state.
//! Not exported and never a guest absence value.
native primitive class Nil is Value {}
```

Ensure native metadata says:

```text
canonical = yes
exported  = no
prelude   = no
```

### Audit escape boundaries

Search all `Value::nil`, `NIL`, `is_nil`, sentinel conversions and return sites.

Classify every use:

```text
internal uninitialized state
private control sentinel
converted to None at guest boundary
converted to Unit
error/invariant
legitimate internal class query
```

Add explicit checks where necessary.

### Required negatives

User source cannot:

```telos
Nil
Nil()
x is Nil
impl SomeTrait for Nil
```

through ordinary lookup.

Do not special-case the parser. Namespace/export authority should enforce privacy.

### Internal positive

VM may assert:

```text
Value::nil().class == nil_class
Nil.superclass == Value
semantic_same(NIL, NIL) == true
```

---

## T2 — Rewrite Universe invariants as laws

### Read/edit

```text
telos-core/src/universe/invariants.rs
telos-core/tests/core/object_model/invariants.rs
```

Remove brittle assumptions such as:

```text
Object is root
fixed array length of ordinary rows
manual list of old topology
```

Assert invariant families instead:

```text
Any has no superclass
Object/Value direct Any
Data -> Value
SumData -> Data
Any meta root exception
parallel metaclass rule
stratum follows canonical parent law
no illegal cross-stratum parent
product Data placement
sum SumData placement
variant parent/meta rule
Tuple/Record/Pack placement
kernel Value placement
Nil private Value placement
```

An invariant test should continue catching future canonical classes without requiring a magic array length.

---

## T3 — Artifact schema/fingerprint migration

### First: verify actual live schema versions

Do not copy numbers from the planning baseline.

Identify which encoded formats changed.

Expected candidates:

```text
native surface/catalog
executable semantic lowering for variant constructions
ADT representation enum
runtime type relocation metadata
semantic world if exact construction metadata persists there
```

Bump only affected schemas.

### Required stale behavior

An artifact built against the old:

```text
Object root
Tuple -> Collection
Option -> Object
old Bool class model
old variant construction representation
```

must fail validation/version/fingerprint compatibility before runtime execution.

Do not attempt semantic compatibility shims unless an existing repository policy explicitly requires them.

---

## T4 — Regenerate Universe artifact

Build a clean fresh artifact outside the repository first.

Example pattern:

```sh
RUSTFLAGS='' cargo build -p telos-cli --bin telos

target/debug/telos universe build \
  --state /tmp/telos-buildwork-b2/state \
  --output /tmp/telos-buildwork-b2/universe.telosc \
  --fresh \
  --explain
```

Run source-denied bootstrap against the generated artifact.

Only after passing focused parity gates should the tracked:

```text
artifacts/universe.telosc
```

be replaced according to repository policy.

Record old/new hash and size.

---

## T5 — Source/artifact parity

Required parity probes must compare at least:

```text
Any/Object/Value/Data/SumData parents
Nil parent/privacy
Bool enum registration
Bool variant class
Option parent
Tuple parent
exact generic Option specialization
===
universal Any operation
Object-only negative
```

Artifact bootstrap may not rely on source fallback.

---

## T6 — Performance comparison

Use the P0 baseline.

Measure:

```text
ordinary exact send
inherited send
class-side send
Int arithmetic
String operation
type test
===
Data exact sameness
Tuple access
sum construction/matching
source startup
artifact startup
```

Lookup-chain depth increasing by itself is not a failure.

A statistically meaningful regression is.

Use the repository's current performance policy if one exists.

If no numerical policy exists, record distributions and consult before inventing a release threshold.

Do not “optimize” by reintroducing semantic shortcuts such as Object-as-top.

---

## T7 — Stabilization suites

Run directly affected semantic suites.

Run directly affected core suites.

Run artifact round-trip/source-denied tests.

Only after those pass, consider crate-wide tests.

Classify every failure A/B/C/D.

---

## T8 — Certification

Checkpoint certification should include, according to current repository policy:

```text
focused semantic suite
focused core suite
artifact codec/validation suite
source Universe build
source-denied artifact bootstrap
relevant package acceptance
performance comparison
```

A workspace-wide gate is run only if repository checkpoint policy requires it.

Do not promote verification to VERIFIED if a required gate remains blocked.

---

# 27. Deliberate verification gates

## G0 — Takeover gate

Must establish:

```text
B0 completed
B1 completed
cleanly understood branch/worktree
spec amendments adopted
exact-sum architecture frozen
```

Failure:

```text
do not start implementation
```

---

## G1 — Root identity gate

After P1:

```text
runtime Any exists
source Any == semantic Any
Object/Value direct Any
no Object-top shortcut
metaclass root law holds
```

Do not continue if source Any and `store.any()` diverge.

---

## G2 — Universal surface gate

After P2:

Prove on both strata:

```text
class
toString
==
respondsTo
```

and prove:

```text
Object-only operation unavailable on Int/String/etc.
=== has no dispatch target
```

---

## G3 — Structural placement gate

After P3:

```text
product data -> Data
sum data -> SumData
Tuple !<: Collection
variants own metaclasses
missing descriptor does not fall back to Object
```

---

## G4 — Exact sum gate

After P4:

Mandatory:

```text
Option<Int>::None exact specialization retained
Option<String>::None distinct
Bool ordinary semantic enum
Bool remains immediate
all variant construction lanes preserve specialization
```

This is a hard gate.

Do not implement final `VALUE-EGAL` around missing exact sum identity.

---

## G5 — Exact sameness gate

After P5, run the full acceptance matrix.

Expected:

```text
every row agrees with VALUE-EGAL
no ordinary === dispatch remains
```

---

## G6 — Bootstrap/artifact gate

After P6:

```text
source bootstrap passes
fresh artifact build passes
source-denied artifact bootstrap passes
source/artifact parity passes
stale artifact rejects
```

---

## G7 — Performance gate

Compare against P0 evidence.

If significant regressions occur, investigate mechanism before optimizing.

Do not weaken topology or exactness.

---

# 28. Final focused acceptance

Before checkpoint closure, demonstrate these examples.

## Semantic hierarchy

```telos
// conceptual assertions

Int <: Value
Int <: Any
not (Int <: Object)

class Ref {}
Ref <: Object
Ref <: Any
not (Ref <: Value)

data Point(x: Int, y: Int)
Point <: Data
Point <: Value
not (Point <: Object)

Option<Int> <: SumData
Option<Int> <: Data
Option<Int> <: Value
not (Option<Int> <: Object)
```

## Runtime tower

```text
Any.superclass == none
Object.superclass == Any
Value.superclass == Any
Data.superclass == Value
SumData.superclass == Data

Any.class.superclass == Class
Object.class.superclass == Any.class
Value.class.superclass == Any.class
Data.class.superclass == Value.class
SumData.class.superclass == Data.class
```

## Variant meta

```text
Bool::True.class.superclass == Bool.class
Bool::False.class.superclass == Bool.class
Option::Some.class.superclass == Option.class
Option::None.class.superclass == Option.class
```

## Bool

```text
Bool is enum/sum semantics
true.class == Bool::True
false.class == Bool::False
true remains immediate
false remains immediate
```

## Nil

```text
Nil.superclass == Value
Nil not exported
Nil cannot resolve in ordinary guest source
raw sentinel cannot escape
```

## Intrinsics

```text
1 === 1
```

compiles directly to the intrinsic path.

No `===` Method exists in effective method lookup.

A user declaration of `===` is rejected.

## Exact generic sum

```text
Option<Int>::None !== Option<String>::None
```

at the exact semantic-identity layer, despite shared physical absence representation.

## Object/value nesting

Two Data values containing the same Object allocation are exact-same when all other exact components agree.

Replacing that component with a distinct allocation makes them not exact-same.

---

# 29. Checkpoint bookkeeping

`CHECKPOINT.md` must maintain:

```yaml
status:
completion:
verification:
branch:
starting_revision:
current_revision:
last_updated:
active_plan:
latest_completed_plan:
next_action:
```

Maintain a plan ledger:

| Plan | Scope | Status | Completion | Verification | Outcome |
|---|---|---|---|---|---|
| P0 | normative closure/census | | | | |
| P1 | root topology/type relation | | | | |
| P2 | Any surface/kernel Value cut | | | | |
| P3 | Data/SumData materialization | | | | |
| P4 | Bool + exact sums | | | | |
| P5 | VALUE-EGAL | | | | |
| P6 | sentinel/artifact/certification | | | | |

Maintain a verification ledger containing:

```text
command
scope
revision
result
failure classification
notes
```

Never summarize a failed broad gate as “mostly passing” without retaining the exact failure state.

---

# 30. Walkthrough requirements

Each completed patch produces a walkthrough containing:

## Identity

```text
plan
starting revision
ending revision
branch
```

## What changed

Describe the semantic change, not merely files edited.

## Architecture

State whether implementation matches the plan.

List any mechanical deviations.

## Important source paths

Include the exact structures and call paths changed.

## Tests added

Map each to coverage IDs.

## Tests run

Give exact commands and results.

## Deferred tests

State why they were deferred.

## Failures

Classify A/B/C/D.

## Artifacts

If relevant:

```text
schema old/new
artifact hash old/new
artifact size old/new
source-denied result
```

## Remaining risks

No hidden TODOs.

---

# 31. Handoff requirements

If a patch closes cleanly, its handoff must tell the next implementer:

```text
current HEAD
working-tree state
completed invariants
new interfaces available
tests that establish them
known unrelated failures
what must not be revisited
exact next plan
```

For example, P4's handoff must explicitly state the API by which P5 obtains:

```text
exact runtime semantic type of a sum value
exact runtime variant
payload components
```

P5 must not rediscover that architecture.

---

# 32. Completion truth table

| Condition | Completion | Verification |
|---|---|---|
| Code partially edited | PARTIAL | UNVERIFIED |
| Focused task tests pass | PARTIAL | FOCUSED_TESTED |
| One numbered plan complete | plan COMPLETE | FOCUSED_TESTED or VERIFIED as appropriate |
| All P0–P6 implemented but artifact gate blocked | PARTIAL | BASELINE_BLOCKED |
| All semantic/runtime gates pass, perf pending | PARTIAL | STABILIZED |
| Source + artifact + focused suites + required perf pass | COMPLETE | VERIFIED |
| Broad unrelated workspace failures remain but are explicitly C-class and not checkpoint-required | may be COMPLETE | VERIFIED only if policy permits |
| Required source-denied artifact gate cannot run | not fully complete | BASELINE_BLOCKED |

---

# 33. Residual-risk register

## R1 — Immediate generic specialization

This is B2's largest technical risk.

NativeOption currently optimizes representation precisely by erasing ordinary heap object structure. Exact generic type must be restored without undoing the representation advantage.

Mitigation:

```text
P0 design freeze
P4 isolated implementation
hard G4 gate
no VALUE-EGAL workaround
```

## R2 — Universal surface dependency cycles

Moving universal operations to source `Any` may expose Universe module dependency cycles.

Mitigation:

- preserve canonical `Any` declaration identity;
- adapt source-file placement mechanically if necessary;
- do not solve cycles by retaining universal methods on Object.

## R3 — Hidden Object assumptions

Native ABI and checker code historically use Object as both nominal root and “anything”.

Mitigation:

- P0 census;
- semantic classification of every occurrence;
- no global search/replace.

## R4 — Variant metaclass assumptions

Some runtime code may rely on generated variants having `class == Class`.

That assumption is semantically obsolete.

Mitigation:

- repair through one canonical class/metaclass-pair helper;
- add exact variant meta regressions before changing downstream reflection.

## R5 — Artifact migration

Topology, native surface, and variant construction metadata cross artifact boundaries.

Mitigation:

- version only actual encoded changes;
- validate before execution;
- source-denied parity required.

## R6 — Nil privacy

Keeping Nil canonical increases the importance of keeping class identity and namespace visibility separate.

Mitigation:

```text
canonical metadata != export
private source declaration
escape audit
guest negative tests
```

## R7 — Performance

Every Value send now traverses an Any-rooted hierarchy and some exactness operations gain exact-type checks.

Mitigation:

- baseline before edits;
- retain constant-size class chains;
- intern specialization descriptors;
- compare canonical handles where sound;
- optimize only after semantic correctness.

---

# 34. Plan self-review

Before handing this suite to Luna, verify:

### Architecture

- [ ] one semantic Any only;
- [ ] Object/Value distinction explicit;
- [ ] Nil amendment included;
- [ ] Bool semantic/physical distinction explicit;
- [ ] exact generic sum architecture owned by construction lowering;
- [ ] no parallel exact-type algebra;
- [ ] variant metaclass fix explicit;
- [ ] universal/intrinsic cut atomic enough to avoid broken Values.

### Scope

- [ ] no B3 public reflection;
- [ ] no B5 Product/Sum surface;
- [ ] no B6/B7 derived Hash;
- [ ] no proxy/route/interception expansion.

### Execution

- [ ] each patch has bounded purpose;
- [ ] each patch exposes interfaces needed by the next;
- [ ] STOP triggers are objective;
- [ ] testing is sparse during BUILD;
- [ ] broad gates deferred to P6.

### Verification

- [ ] exact generic None covered;
- [ ] Bool immediate + semantic sum covered;
- [ ] Object/value nested exactness covered;
- [ ] Float bits covered;
- [ ] record canonical observations covered;
- [ ] Nil escape covered;
- [ ] artifact-only bootstrap covered;
- [ ] performance baseline and comparison covered.

---

# 35. Final implementer directive

Implement B2 in order:

```text
P0 -> P1 -> P2 -> P3 -> P4 -> P5 -> P6
```

Do not skip P4 and compensate in P5.

Do not treat runtime class identity as exact semantic type.

Do not treat `UniverseKey` membership as public export.

Do not preserve Object as a hidden top type.

Do not turn Value into “immutable Object”; it is a separate semantic stratum.

Do not box Bool merely because it becomes a sum.

Do not erase generic sum specialization merely because Option is immediate.

Do not expose Nil merely because its private class remains canonical.

The intended end state is:

```text
one class model
one semantic type identity system
one exact-sameness law
one canonical built-in topology
multiple optimized physical representations
```

That is the B2 boundary.