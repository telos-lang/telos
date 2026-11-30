# Telos Buildwork — B2 Implementation Plan

**Program:** Buildwork structural upgrade  
**Phase:** B2 — Class tower, value strata, core placement, and universal identity semantics  
**Target branch:** `next`  
**Repository:** `telos-lang/telos`  
**Planning-time remote HEAD inspected:** `c578b21e24ac1d19e81bfd741ac7f99decf219b0`  
**Implementation prerequisite:** B0 and B1 complete on `next`  
**Status:** Implementation plan  
**Primary downstream consumer:** B3 — reified types / descriptor ABI  
**Also enables:** B4–B7 selectors, variants/reflection, surfaces, typed dispatch

---

# 1. Purpose

B2 is the kernel ontology migration.

It replaces the current effective model:

```text
Object
├── Behavior
│   ├── Class
│   └── Metaclass
├── Number
│   ├── Int
│   └── Float
├── String
├── Symbol
├── Bool
├── Option
├── Result
├── Tuple
├── Record
├── Pack
├── Collection
└── ...
```

with the ratified Buildwork class tower:

```text
Any                                  universal protocol
├── Object                           identity = allocation
│   ├── Behavior
│   │   ├── Class
│   │   └── Metaclass
│   └── ordinary identity classes
└── Value                            identity = structure; immutable
    ├── Number
    │   ├── Int
    │   └── Float
    ├── String
    ├── Symbol
    └── Data                         state = declared components
        ├── Tuple
        ├── Record
        ├── Pack
        ├── product data
        └── SumData
            ├── Bool
            │   ├── Bool::True
            │   └── Bool::False
            ├── Option<T>
            │   ├── Option::Some
            │   └── Option::None
            ├── Result<T, E>
            └── Ordering
```

The migration is deeper than changing superclass pointers.

B2 changes:

- the root class;
- the meaning of `Object`;
- the semantic identity law of values;
- bootstrap topology;
- metaclass topology;
- compiler-parented `data` and sum declarations;
- placement of kernel scalar classes;
- placement of recognized products;
- public/private status of the runtime Nil/uninitialized sentinel;
- the universal protocol;
- `is` and `===`;
- the interpretation of many existing `Object` annotations;
- native metadata;
- Universe artifact identity;
- lookup-chain depth and therefore performance.

B2 must land as one coherent semantic migration, even though it should be implemented through reviewable subphases.

---

# 2. Ratified authority

B2 is primarily governed by the ratified Buildwork documents:

```text
class-tower.md
recognized-products.md
sums-and-variants.md
core-traits.md
final-members.md
type-forms.md
```

Important rules carried into this plan are:

```text
TOWER-ROOT
TOWER-STRATA
TOWER-NO-CROSS
TOWER-IMPLICIT
TOWER-DEPTH
VALUE-EGAL
VALUE-WELL-FOUNDED
VALUE-NO-MUTATION
VALUE-NO-COPY
OBJECT-ONLY
DATA-MEMBERSHIP
DATA-TRANSPARENT
DATA-DERIVED
KERNEL-VALUE
TOWER-BOOL-SUM
TOWER-PRIVATE-SENTINEL
ANY-UNIVERSAL-SURFACE
OBJECT-IDENTITY-SURFACE
ANY-NAME-DEFERRED
RECOG-DATA
RECOG-OWNER
RECOG-NO-COLLECTION
RECORD-CANONICAL-ORDER
VARIANT-CLASS
VARIANT-METACLASS
SUMDATA-NOT-SUM
ORD-NOT-UNIVERSAL
ORD-SELECTOR
FIN-INTRINSIC
FIN-INTRINSIC-ABSENT
FIN-INTRINSIC-TYPING
```

B2 must amend the current normative `docs/specs` owners before or together with implementation. The future Buildwork files are design authority for the migration, but current specs remain the operative language contract until adopted.

---

# 3. Architectural boundary

B2 owns the **physical and semantic class/value ontology**.

It does **not** own the full structural-reflection or future dispatch architecture.

## 3.1 In scope

B2 includes:

- `Any` as root class and top type;
- `Object` and `Value` as disjoint direct strata;
- `Data` and `SumData`;
- kernel Value placement;
- compiler parenting of product and sum data;
- sum-root runtime parent `SumData`;
- ordinary metaclasses for variant classes;
- recognized products under `Data`;
- `Tuple` removal from `Collection`;
- private Nil/uninitialized sentinel removal from the surface semantic tower;
- universal surface relocation from `Object` to `Any`;
- bodyless `final intrinsic` `is` and `===`;
- complete `===` semantics for Object and Value strata;
- a runtime stratum classification mechanism;
- semantic `Any` / `Object` / `Value` subtype relationships;
- migration of `Object` annotations that really meant “anything” to `Any`;
- early core capability declarations and bounded ordering migration;
- native metadata and artifact topology migration;
- source/artifact bootstrap and performance certification.

## 3.2 Explicitly out of scope

B2 must not expand into:

- B3 full reified descriptor redesign;
- B4 selector API redesign;
- B5 public `Product`, `Sum`, `Variant`, or viewer-relative structural reflection;
- compiler-derived `Product` / `Sum` conformance;
- public `SumData#variant` reflection unless a narrowly private runtime hook is required;
- `deriving Enum` for sums;
- B6 conditional surfaces;
- full derived-`Hash` guarded entries;
- `KeyEq` witness architecture;
- B7 route sets and `DispatchWorld`;
- typed interception;
- proxy generation;
- `Behavior#>>` family work beyond prerequisites already landed in B0;
- full removal of every transitional universal member whose replacement requires conditional surfaces.

If one of these becomes necessary for a B2 correctness property, stop and isolate the minimal prerequisite rather than silently implementing the later phase.

---

# 4. B2 hard prerequisite: resolve `Char`

The ratified `class-tower.md` explicitly places:

```text
Number
Int
Float
String
Symbol
```

under `Value`, but it does **not** place `Char`.

The current runtime has a canonical immediate `Char` class under `Object`, and current value classification understands Char as a primitive value.

This is a real semantic gap.

B2 must not infer the answer from implementation convenience.

Before class topology is changed, adopt an explicit ruling for `Char`.

The likely choices are:

```text
A. Char is a kernel opaque Value
B. Char is Data
C. Char remains Object
D. Char ceases to have a surface class/type
```

The existing model strongly suggests **A**, but B2 must not encode that inference as normative fact without a ratified decision.

The ruling must specify:

- superclass;
- `===` semantics;
- equality/hash capability placement;
- whether it is a KERNEL-VALUE exception like String/Symbol;
- native metadata placement;
- TypeDescriptor/reification category;
- interaction with immediates.

**No B2 topology commit should land until this is resolved.**

---

# 5. Preconditions from B0 and B1

B2 assumes B0 has already delivered:

- real `final`;
- separate intrinsic/native modifier semantics;
- bodyless `final intrinsic` support;
- supertraits;
- `any Trait`;
- canonical core capability names.

B2 assumes B1 has already delivered:

```text
Error is a trait
ErrorObject is compatibility-only
Result failure variant is Err
structural data errors are raisable
Raised carries AnyError
catch membership is type/conformance based
fatal VM failures are not Error
```

This is important because B2 will place structural errors under `Data` while any surviving `ErrorObject` bridge remains under `Object`.

B2 must not preserve an obsolete “all errors are Objects” assumption.

---

# 6. B2 exit definition

B2 is complete only when all of the following hold:

1. `Any` is the runtime root class and semantic top type.
2. `Object.superclass == Any`.
3. `Value.superclass == Any`.
4. `Object` and `Value` are disjoint semantic strata.
5. `Data.superclass == Value`.
6. `SumData.superclass == Data`.
7. ordinary source `class` declarations default to `Object`.
8. product `data` declarations are compiler-parented to `Data`.
9. sum roots are compiler-parented to `SumData`.
10. variant classes are direct subclasses of their sum root.
11. every variant class has its own ordinary metaclass.
12. the metaclass parallel rule holds for Any, both strata, Data/SumData, all kernel classes, and dynamically materialized variants.
13. `Number`, `Int`, `Float`, `String`, `Symbol`, and the resolved `Char` placement obey the ratified Value rules.
14. `Tuple`, `Record`, and `Pack` are under `Data`.
15. `Tuple` is no longer a subclass of `Collection`.
16. `Bool` is a sum root under `SumData` while its immediate encoding remains valid.
17. the private Nil/uninitialized sentinel has no surface semantic type/class identity.
18. `class`, `toString`, `==`, `!=`, `matches`, `understands`, `perform`, `respondsTo`, `doesNotUnderstand`, and `methodFor` are universal through `Any`.
19. `name` has **not** been made universal.
20. `is` and `===` are final intrinsic facades on `Any` with no runtime method entries.
21. `===` implements allocation identity for Object values and exact-type structural identity for Value values.
22. Float `===` is bit-based.
23. Data/recognized-product `===` recursively uses `===`.
24. records use canonical field order for observations relevant to VALUE-EGAL.
25. `TypeDescriptor::Top`, current type tests, and semantic top-type logic agree that top is class `Any`.
26. old annotations using `Object` to mean top have been audited and migrated.
27. native metadata and artifacts encode the same topology as source bootstrap.
28. stale artifacts encoding the old Object-root topology are rejected.
29. VM and comparison benchmarks pass the B2 performance gate.

---

# 7. Recommended implementation sequence

```text
B2.0  Normative cut + topology census + Char ruling + perf baseline
  │
  ├── B2.1  Bootstrap root topology: Any / Object / Value / Data / SumData
  │
  ├── B2.2  Semantic subtype model + compiler parenting + Object→Any annotation audit
  │
  ├── B2.3  Runtime Value/Data/Sum placement + private sentinel decoupling
  │
  ├── B2.4  Recognized products + sum/variant class/metaclass materialization
  │
  ├── B2.5  Any universal surface + final intrinsic is / ===
  │
  ├── B2.6  Complete VALUE-EGAL + stratum classification
  │
  ├── B2.7  Early core traits / ordering placement
  │
  ├── B2.8  Native metadata + artifact ABI migration
  │
  └── B2.9  correctness, bootstrap, artifact, and performance certification
        │
        ▼
       B3
```

B2.1 through B2.6 are one semantic chain and should not be allowed to drift into long-lived inconsistent branch states.

---

# 8. B2.0 — normative cut, census, `Char`, and performance baseline

## 8.1 Adopt current-spec changes

Amend the current normative specifications governing:

- root class;
- type top/bottom relationships;
- class declarations and implicit superclass;
- `data` runtime classes;
- sums/variants;
- metaclass parallel rule;
- value identity;
- `Object`-specific behavior;
- universal members;
- type tests;
- recognized products;
- Nil/uninitialized semantics;
- ordering operator ownership.

Do not adopt the B5 reflection surface in this step.

## 8.2 Topology census

Before implementation, record every place that assumes:

```text
Object is root
Object means every value
data superclass = Object
sum root superclass = Object
Tuple <: Collection
Nil is a public class/type
variant.class == Class
```

Required census areas:

```text
telos-core
telos-semantic
telos-native-meta
telos-native-surface
telos-modules / artifact code
packages/universe
tests
examples
docs/specs
benchmark fixtures
```

## 8.3 `Object` annotation census

Search all source and compiler-known annotations using `Object`.

Classify each use as:

```text
A. genuinely identity-bearing Object
B. intended top type → migrate to Any
C. metaclass/class-object protocol
D. Dynamic boundary
E. stale/obsolete
```

This cannot be a blind search/replace.

Examples:

```text
weak references                → Object
identity collections           → Object
dynamic attribute owner        → Object
arbitrary payload              → Any
universal receiver             → Any
error payload                  → Any
class object                   → Behavior/Class as appropriate
```

## 8.4 Establish B2 benchmark baseline

Before changing lookup depth, run the canonical benchmark set.

At minimum record:

- VM benchmark suite;
- Wren comparison suite;
- ordinary instance send;
- class-side send;
- primitive numeric operation;
- subclass test / `is`;
- `===`;
- data equality;
- tuple/record access;
- sum variant dispatch;
- VM startup / Universe bootstrap.

Record:

```text
machine
compiler profile
revision
run count
warmup policy
median
dispersion
```

Recommended policy if no repository-wide threshold already exists:

```text
>3% stable regression: investigate
>5% stable regression: B2 blocker unless explicitly justified
```

Use existing repository performance policy if stricter.

## Exit gate

No topology implementation begins until:

- current specs have an adoption patch;
- `Char` has a ratified placement;
- Object-annotation migration inventory exists;
- baseline performance is recorded.

---

# 9. B2.1 — bootstrap `Any / Object / Value / Data / SumData`

## 9.1 Current bootstrap problem

The current runtime bootstrap allocates eight apex rows:

```text
Object
Behavior
Class
Metaclass
Object class
Behavior class
Class class
Metaclass class
```

and makes:

```text
Object.superclass = None
```

B2 changes the root.

## 9.2 New apex allocation

The bootstrap must allocate at least:

```text
Any
Object
Behavior
Class
Metaclass
Any class
Object class
Behavior class
Class class
Metaclass class
```

before links are patched.

`Value`, `Data`, and `SumData` can then be created through the ordinary core-class helper once the apex is stable.

Do not create `Any` using an ordinary helper that assumes an existing parent.

## 9.3 Required instance-side edges

```text
Any.superclass       = None
Object.superclass    = Any
Value.superclass     = Any
Behavior.superclass  = Object
Class.superclass     = Behavior
Metaclass.superclass = Behavior
Data.superclass      = Value
SumData.superclass   = Data
```

Only the kernel may create direct subclasses of `Any`.

## 9.4 Required metaclass edges

Special root rule:

```text
(Any class).superclass = Class
```

Parallel rule thereafter:

```text
(Object class).superclass    = Any class
(Value class).superclass     = Any class
(Behavior class).superclass  = Object class
(Class class).superclass     = Behavior class
(Metaclass class).superclass = Behavior class
(Data class).superclass      = Value class
(SumData class).superclass   = Data class
```

and generally:

```text
(X class).superclass == (X.superclass) class
```

for every non-root class row.

## 9.5 `Any` class object semantics

`Any` is itself a class object.

Therefore:

```text
Any.class is Any class
Any class is an instance of Metaclass
```

and class-object lookup still travels through the Object stratum:

```text
Any class → Class → Behavior → Object → Any
```

The existence of `Value` does not make class objects Values.

## 9.6 CoreClasses structure

Extend the canonical runtime class registry with:

```rust
any_class
value_class
data_class
sum_data_class
```

and corresponding metaclass handles if the structure stores them explicitly.

Update every resolver/key path.

## 9.7 Bootstrap comments and invariants

Do not leave comments that still describe “Object as the apex” or “8 apex rows.”

Bootstrap documentation is executable architecture documentation here and must change with the topology.

## Required tests

Verify exact edges for:

```text
Any
Object
Value
Behavior
Class
Metaclass
Data
SumData
```

Verify:

```text
Any has no superclass
Object and Value share Any
Object is not below Value
Value is not below Object
Class remains below Object through Behavior
```

## Exit gate

The minimal kernel can boot with the new root graph before other classes are reparented.

---

# 10. B2.2 — semantic subtype model, compiler parenting, and top-type migration

Runtime pointers are not enough. The semantic type system must agree.

## 10.1 `Any` is top class and top type

Replace the old typing facade representation with canonical class identity:

```telos
native primitive class Any { ... }
```

`TypeDescriptor::Top` continues to denote `Any`.

Do not retain a second semantic “intrinsic data Any” identity.

Required law:

```text
∀ T. T <: Any
```

for every inhabited runtime value type.

`Never` remains a bodyless `intrinsic type` with no instances.

## 10.2 Stratum relation

Required semantic law:

```text
Any = Object ⊎ Value
Object ∩ Value = Never
```

This does **not** mean the compiler must encode Any as an explicit union node.

The class hierarchy is the nominal proof.

## 10.3 Default source `class`

A source declaration:

```telos
class Account { ... }
```

has implicit superclass:

```text
Object
```

not `Any`.

A user may not choose `Value`, `Data`, or `SumData` as a source superclass.

## 10.4 Product `data`

Every product `data` declaration receives compiler-owned parent:

```text
Data
```

Users do not write:

```telos
data Point(...) is Data   // invalid syntax/model
```

## 10.5 Sum `data`

Every sum root receives compiler-owned parent:

```text
SumData
```

Its exact variants inherit from the root.

## 10.6 Kernel-value exception

Normal `class` means Object-stratum identity.

Only explicitly kernel-owned primitive classes may be compiler/native placed under `Value` despite using class syntax.

At minimum:

```text
Number
Int
Float
String
Symbol
```

plus `Char` according to B2.0 ruling.

User source cannot reproduce this exception.

## 10.7 Semantic declaration products

Update semantic products so they record the effective compiler-owned parent for:

```text
ordinary class
product data
sum root
exact variant
kernel primitive Value
```

Do not make downstream code rediscover category from syntax ad hoc.

## 10.8 Object→Any annotation migration

Apply the B2.0 census.

Any annotation that means “arbitrary value” must become `Any`.

Do not leave broad APIs typed `Object` simply to avoid compilation fallout; that would incorrectly exclude Values after B2.

Conversely, identity-specific APIs should stay `Object`.

## Exit gate

Semantic subtype queries and runtime superclass queries agree for all B2 core categories.

---

# 11. B2.3 — runtime Value/Data/Sum placement and private sentinel decoupling

## 11.1 Kernel scalar reparenting

Current bootstrap places Number/String/Symbol under Object.

Reparent:

```text
Number → Value
Int    → Number
Float  → Number
String → Value
Symbol → Value
```

Apply the ratified `Char` ruling.

Do not change physical immediate/heap representation merely because semantic parentage changes.

## 11.2 Object-stratum kernel classes

Keep identity-bearing classes below Object, including:

```text
Behavior
Class
Metaclass
Function
Closure
BoundMethod
Method
MethodFamily
BoundMethodFamily
Family
Fiber
Resource
Module
Package
Project
System
Collection
mutable/native resource handles
ErrorObject bridge, if still present
```

The exact list must come from the B2 census.

## 11.3 `Data`

Create:

```telos
native primitive class Data is Value {
    native toString -> String
    const native ==(_ other: Any) -> Bool

    // kernel-only hook; not public Hash conformance by itself
    internal native structuralHash -> Int
}
```

B2 must implement enough of `Data`'s logical product view for inherited `==` and `toString` to work for ordinary product/sum data.

`structuralHash` may be installed as an internal kernel primitive, but B2 must **not** implement B6/B7 guarded public `hash` entries.

## 11.4 `SumData`

Create the nominal root:

```text
SumData → Data → Value
```

B2 does not need to expose the final public `variant -> Variant` reflection API.

If runtime ADT machinery needs an internal exact-variant query, keep it internal until B5.

`SumData` must not conform to `Sum` in B2.

## 11.5 Bool

Current Bool is under Object.

Target:

```text
Bool → SumData
True → Bool
False → Bool
```

The VM may retain immediate booleans.

Physical immediacy does not exempt Bool from Value/Data identity laws.

## 11.6 Option / Result / Ordering

Canonical sum roots become:

```text
Option   → SumData
Result   → SumData
Ordering → SumData
```

Their exact variants remain direct subclasses of their own root.

## 11.7 Private Nil/uninitialized sentinel

The ratified model says the runtime sentinel is not a surface semantic value/type.

Current runtime metadata has a canonical `Nil` class under Object.

B2 must separate:

```text
representation metadata
```

from:

```text
surface class/type identity
```

Required outcome:

- no source-visible `Nil` class/type;
- no public conformance target `Nil`;
- no reified semantic class identity `Nil`;
- no type test can identify the sentinel as a surface type;
- no universal protocol relies on `Nil` as an ordinary class;
- VM may retain an internal tag or private class-like metadata if required by dispatch/GC/bootstrap.

Audit every source use of `nil`.

Any source-level use that depends on a public Nil value must be migrated according to the current language model, typically to `None`, `Unit`, or an internal VM path.

Do **not** delete `Bytecode::Nil` or low-level sentinel representation merely to satisfy semantic naming.

## Exit gate

All ordinary runtime values fall into the correct semantic stratum, and the private sentinel is no longer a language-visible class.

---

# 12. B2.4 — recognized products and sum/variant metaclasses

## 12.1 Product runtime parent

Current `register_data_from_spec` materializes product data with:

```text
Object
```

as parent.

Change it to:

```text
Data
```

for product data.

Artifact-preallocated class validation must expect the same parent.

## 12.2 Sum runtime parent

Current `allocate_general_enum_classes` creates sum roots under `Object`.

Change general sum roots to:

```text
SumData
```

Canonical Universe sum roots must already have the same topology.

## 12.3 Variant classes

A variant class is:

```text
leaf
direct child of its sum root
shared by all applications of that root declaration
```

Example:

```text
Option::Some → Option → SumData
```

Do not place a variant directly under `SumData`.

## 12.4 Variant metaclasses

Current general variant allocation assigns:

```rust
case_class.class = class_class
```

which gives the variant no ordinary per-class metaclass.

Replace this with ordinary class allocation semantics:

```text
variant.class = variant metaclass
variant metaclass.superclass = root.class
variant metaclass.class = Metaclass
```

The parallel rule must hold without a special exception.

Prefer one reusable helper for creating a runtime class + metaclass pair rather than hand-assembling a partial class row in ADT code.

## 12.5 Variant class names

The ratified model describes variant classes using qualified names such as:

```text
Option::Some
Bool::True
```

Audit whether the runtime class display name, reflection name, and artifact identity currently use unqualified:

```text
Some
None
True
False
```

If visible class identity requires qualified names to satisfy the adopted spec, migrate display metadata in B2.

Do not alter `VariantId` identity semantics owned by B5.

## 12.6 Recognized products

Canonical built-ins:

```telos
intrinsic data Tuple<***Es>(***Es)
intrinsic data Record<**Fs> { **Fs }
intrinsic data Pack<***Es>(***Es)
```

must all have runtime parent:

```text
Data
```

## 12.7 Remove `Tuple <: Collection`

Current bootstrap places:

```text
Tuple → Collection
```

Target:

```text
Tuple → Data
```

Iteration remains through `Iterate` conformance, not nominal inheritance.

Audit all code that uses:

```text
is subclass of Collection
collection_class
```

as a proxy for “iterable” or “collection-like”.

The recognized-products proposal specifically calls out native primitive code that still references `collection_class`.

Do not preserve the incorrect edge for compatibility.

## 12.8 Record canonical order

VALUE-EGAL requires indistinguishable equal records to expose the same logical ordering.

Ensure:

```text
keyAt
labelAt
iteration
rendering
logical equality/sameness observation
```

use canonical `FieldKey` order.

Source field expressions still evaluate in source order.

Only storage/observation order changes.

## 12.9 Existing handwritten product methods

Tuple/Record/Pack currently have hand-written `==`, `hash`, and/or `toString`.

B2 should:

- make inherited Data semantics correct;
- remove overrides only where layout convergence already makes them redundant;
- otherwise retain behavior-compatible overrides temporarily.

Do not force full Hash migration here.

## Exit gate

All ordinary data and sum classes materialize in the Value stratum, recognized products are Data, Tuple is not Collection, and every variant obeys the metaclass parallel rule.

---

# 13. B2.5 — move the universal protocol to `Any`

## 13.1 Universal members

Move these from Object ownership to Any ownership:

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
```

These are promised for every ordinary surface value.

## 13.2 `name` stays deferred

Do **not** move a value-level `name` member to Any.

The ratified proposal explicitly defers it because of component/member collisions.

This does not affect:

```text
Behavior#name
x.class.name
```

## 13.3 Object-only members

Keep identity/allocation-specific behavior on Object:

```text
class=(_)
identityHash
rawAttributes
attachAttribute
freezeAttributes
invariantEnter
invariantExit
```

and all other identity-only facilities such as:

```text
weak references
identity collections
finalizers
dynamic attributes
class reassignment
```

where implemented.

A Value must not acquire these through Any.

## 13.4 Protocol/source implications

Any protocol/surface machinery that previously assumed `Object` as the implicit routed base must be prepared for `Any`.

Do not implement B6 surface synthesis now; only change the base authority needed by current universal lookup.

## 13.5 Universal native primitives

Audit native primitives currently registered on Object.

For every moved selector decide whether:

```text
A. primitive is valid for all Values and should be installed on Any
B. source implementation belongs on Any
C. implementation requires stratum dispatch internally
D. current behavior is Object-specific and should not move
```

Avoid accidental Value exposure of identity-only operations.

## Exit gate

A `Value` such as Int, String, Tuple, or data error can use the complete universal Any protocol without inheriting from Object.

---

# 14. B2.5a — `is` as `Any` final intrinsic facade

B0 established final/intrinsic representation.

B2 relocates the operator owner.

Canonical declaration:

```telos
native primitive class Any {
    final const intrinsic is<B>(_ target: TestOf<B>) -> Bool
}
```

Required properties:

- no runtime method entry;
- no `Method`;
- no `Family`;
- no callable reference;
- no `Surface` entry;
- exact selector is reserved;
- `.is(...)` send spelling is rejected where the ratified operator syntax requires `x is T`;
- compiler recognizes declaration identity, not spelling;
- membership authority remains the canonical type-test engine.

Update any hard-coded owner checks from Object to Any.

`TestOf` and top-type checks must recognize class Any.

---

# 15. B2.5b — `===` as `Any` final intrinsic facade

Canonical declaration:

```telos
native primitive class Any {
    final const intrinsic ===(_ other: Any) -> Bool
}
```

Required properties:

- operator-only lowering;
- no runtime method table entry;
- no native `Object#===` primitive;
- no `Method`/`Family`/callable reference;
- exact selector reserved everywhere;
- `x === y` types as Bool for any operands;
- execution goes through the single semantic sameness kernel;
- Dynamic/proxy behavior cannot override the answer.

Current `Bytecode::Same` is the natural execution path and should remain the sole runtime operator path.

Remove the ordinary Object primitive route once the intrinsic path is authoritative.

---

# 16. B2.6 — complete `VALUE-EGAL`

## 16.1 Required law

```text
x === y
⇔
stratum(x) = stratum(y)
∧
Object: same allocation
Value: same exact type
       ∧ corresponding components are ===
       kernel opaque: same canonical representation
```

This is stronger and more precise than generic language `==`.

## 16.2 Stratum classification

The ratified plan calls for a stratum bit in class metadata and tag-based classification for immediates.

Current `ClassObject` has no stratum field.

Add explicit instance-stratum metadata.

Recommended representation:

```rust
enum InstanceStratum {
    Universal, // Any: no exact runtime value is directly an Any instance
    Object,
    Value,
}
```

or an equivalent compact encoding.

A raw boolean is possible, but an explicit `Universal` state prevents accidental treatment of the root itself as an ordinary Object or Value class.

For heap values, exact class metadata should answer the stratum.

For immediates, use tag classification without requiring heap allocation.

## 16.3 Object semantics

For Object-stratum values:

```text
=== ⇔ same allocation / exact object identity
```

No structural traversal.

Class objects themselves are Objects.

## 16.4 Int

Preserve semantic integer identity across immediate and large-int representations if those are implementation representations of one exact `Int` value.

No numeric coercion:

```text
1 === 1.0 → false
```

## 16.5 Float

Use bitwise representation identity.

Required:

```text
+0.0 === -0.0  → false
NaN value === itself → true
```

Different NaN payload representations are equal under `===` only if their canonical bit representations are the same.

Do not use IEEE `==`.

## 16.6 String

String is a Value.

Two distinct heap allocations containing the same exact String value must be `===`.

Therefore the current fallback-to-object-identity behavior for heap Strings is insufficient.

Use canonical String content representation.

## 16.7 Symbol

Symbol is a Value.

Use canonical symbol identity/content representation.

Interning may make this cheap, but semantic correctness must not depend on accidental allocation identity.

## 16.8 Bool

Bool is a sum Data value.

`true` and `false` compare by exact variant/canonical immediate representation.

## 16.9 Char

Implement according to the B2.0 ruling.

## 16.10 Data products

For ordinary product data:

```text
same exact data declaration/application
+
component-wise ===
```

Component traversal stops structurally when an Object component is reached because recursive `===` then uses allocation identity.

## 16.11 Sum values

For sums:

```text
same exact sum application
+
same exact variant
+
component-wise ===
```

Different variants are never `===`.

## 16.12 Tuple

Compare:

- exact Tuple type/shape;
- labels;
- components via `===`.

## 16.13 Record

Compare:

- exact Record type / canonical field-key shape;
- corresponding logical values via `===`.

Canonical order must make observation consistent with sameness.

## 16.14 Pack

Compare:

- exact positional/labeled shape;
- labels;
- values via `===`.

## 16.15 Well-founded traversal

The native structural traversal does not require general cycle detection because Value-to-Value edges are acyclic by the ratified value law.

An Object component terminates structural recursion.

Implement traversal iteratively where required by existing bounded-stack/runtime rules.

## 16.16 Tests

Required examples include:

```telos
obj === obj
obj === anotherEquivalentLookingObject

1 === 1
1 === 1.0

0.0 === -0.0

let n = Float.nan
n === n

"abc" === "abc"

(a: 1) === (a: 1)

{a: 1, b: 2} === {b: 2, a: 1}   // according to exact canonical Record type rules

Some(1) === Some(1)
Some(1) === None

DataWithObject(o) === DataWithObject(o)
DataWithObject(o1) === DataWithObject(o2)
```

## Exit gate

`Bytecode::Same` is the single runtime implementation of the ratified law across both strata.

---

# 17. B2.7 — early core traits and ordering placement

B2 should establish the capability vocabulary needed by the new tower without pulling in later conditional-surface machinery.

## 17.1 Declare core traits

Ensure canonical declarations exist for:

```telos
trait Eq
trait Hash
trait PartialOrd
trait Ord |= PartialOrd + Eq
trait Enum
```

plus B0-renamed operator capabilities.

The declarations and simple explicit kernel conformances belong here.

## 17.2 Eq

`Eq` is a law/capability, not the route that makes `==` callable.

`Any#==` remains universal.

Do not create a separate PartialEq.

## 17.3 Hash

Declare the canonical `Hash` trait and obvious explicit kernel conformances.

However, defer:

- full derived Data Hash;
- key-equivalence witness architecture;
- guarded `hash` entries;
- conditional surface membership;
- collection witness cutover.

Those belong to B6/B7.

## 17.4 Public `hash` transitional rule

The target says `hash` is not universal.

If current runtime/source has a broad `Object#hash`, B2 must not move it to Any.

If removing it now would require B6/B7 witness/surface machinery, keep it as an explicitly documented transitional Object-side compatibility entry and schedule removal in the owning later phase.

Do not describe that transitional state as the final Hash semantics.

## 17.5 PartialOrd

Relational operators:

```text
<
<=
>
>=
```

move out of universal Object/Any ownership and into `PartialOrd`.

Defaults are expressed in terms of:

```text
<=>(_)
```

where feasible with the current trait-default implementation.

## 17.6 `<=>`

Adopt one canonical selector:

```text
<=>(_)
```

`compare(_)` is not an alias.

Migrate compiler/checker/VM special handling that still treats `compare` as the comparison operator.

Do not rename unrelated methods such as:

```text
Float#totalCompare
TermOrder.compare
Goals.compare
```

## 17.7 Ord

`Ord` is:

```telos
trait Ord |= PartialOrd + Eq
```

and does not narrow `<=>`'s result type.

## 17.8 Enum

`Enum` is an ordinary capability.

B2 may declare/reclaim it, but **does not** implement automatic or explicit sum `deriving Enum` lowering unless that is independently required by the B2 normative cut.

The sums proposal assigns the explicit derivation behavior to later structural work.

## Exit gate

Core capability ownership no longer contradicts the new class tower, without importing B6/B7 conditional-dispatch architecture.

---

# 18. B2.8 — canonical native metadata and artifact migration

B2 changes the kernel ABI.

## 18.1 UniverseKey

Current native metadata starts with:

```text
Object
Behavior
Class
Metaclass
```

and has no:

```text
Any
Value
Data
SumData
```

Add canonical keys for the new classes.

After B1, ensure the Error class key already reflects `ErrorObject`.

## 18.2 Class relation table

Target core relations include:

```text
Any      → none
Object   → Any
Value    → Any
Behavior → Object
Class    → Behavior
Metaclass→ Behavior
Data     → Value
SumData  → Data

Number   → Value
Int      → Number
Float    → Number
String   → Value
Symbol   → Value
Char     → <B2.0 ruling>

Bool     → SumData
Option   → SumData
Result   → SumData
Ordering → SumData

Tuple    → Data
Record   → Data
Pack     → Data
```

Object-stratum classes remain below Object.

## 18.3 Nil key

A public/canonical `UniverseKey::Nil` contradicts the target semantic model if that key is exposed as a built-in surface class.

Choose one:

```text
A. remove it from semantic native metadata and retain private runtime metadata elsewhere
B. mark/split it as explicitly runtime-private and exclude it from source/type/reflection catalogs
```

Do not leave it looking like an ordinary canonical language class.

## 18.4 Native surface schema

The current inspected native metadata reports:

```text
NATIVE_SURFACE_SCHEMA_VERSION = 2
```

B2 almost certainly changes enough canonical class identity and relation data to require a schema/fingerprint migration.

Do not rely on textual class-name drift to catch incompatibility accidentally.

## 18.5 Universe artifact

A B2 artifact must encode:

- Any root;
- Object/Value strata;
- Data/SumData;
- new class relations;
- recognized-product parents;
- sum-root parents;
- variant metaclass relations if persisted;
- relocated universal members;
- final intrinsic facade metadata;
- absence/private status of Nil;
- revised core capability declarations.

## 18.6 Stale artifact rejection

An artifact encoding:

```text
Object.superclass = none
Tuple.superclass = Collection
Option.superclass = Object
```

must not boot under the B2 compiler/runtime.

Reject it by explicit schema/version/fingerprint incompatibility.

## Exit gate

Source bootstrap and artifact bootstrap reconstruct exactly the same tower.

---

# 19. B2.9 — invariant rewrite and certification

## 19.1 Rewrite `verify_invariants`

Current invariants explicitly require:

```text
Object.superclass == None
Behavior.superclass == Object
Error.superclass == Object
```

and maintain a fixed ordinary-row list.

Rewrite them around architectural laws rather than old row counts.

## 19.2 Required root invariants

```text
Any.superclass == None
Object.superclass == Any
Value.superclass == Any
Data.superclass == Value
SumData.superclass == Data
```

## 19.3 Metaclass invariants

Verify:

```text
Any.class.superclass == Class
```

and for every other canonical class:

```text
X.class.superclass == X.superclass.class
```

Include:

- Object;
- Value;
- Data;
- SumData;
- all kernel classes;
- all canonical sum roots;
- all canonical variants;
- dynamically registered data;
- dynamically registered sum variants.

Prefer a generic invariant traversal over a brittle hard-coded fixed-size array where possible.

## 19.4 Stratum invariants

Verify:

```text
Object subtree carries Object stratum
Value subtree carries Value stratum
Any is universal/root only
no superclass edge crosses from one stratum to the other
```

except the direct root edges:

```text
Object → Any
Value  → Any
```

## 19.5 Data invariants

Verify:

```text
product data.superclass == Data
sum root.superclass == SumData
variant.superclass == its sum root
```

## 19.6 Recognized product invariants

Verify:

```text
Tuple.superclass == Data
Record.superclass == Data
Pack.superclass == Data
Tuple !<: Collection
```

## 19.7 Sentinel invariants

Verify the private sentinel:

- cannot be looked up as a semantic built-in class;
- cannot be used as a type annotation;
- is not exported;
- remains safe for VM internal use.

## 19.8 Universal surface invariants

Check that Value-stratum instances answer the universal Any protocol and do **not** answer Object-only identity operations unless separately conformed/implemented.

---

# 20. File-level implementation workset

This is an implementation census, not a promise every file changes.

## 20.1 Bootstrap / class metadata

```text
telos-core/src/universe/core_classes.rs
telos-core/src/universe/invariants.rs
telos-core/src/heap/class.rs
telos-core/src/universe/
```

Primary work:

- Any apex;
- Value/Data/SumData;
- metaclass wiring;
- stratum metadata;
- invariant rewrite.

## 20.2 Native metadata

```text
telos-native-meta/src/universe.rs
telos-native-surface/
```

Primary work:

- keys;
- relations;
- schema;
- public/private sentinel distinction.

## 20.3 Data and ADT materialization

```text
telos-core/src/vm/data.rs
telos-core/src/vm/adt.rs
telos-core/src/data/
telos-core/src/adt/
```

Primary work:

- Data parent;
- SumData parent;
- per-variant metaclass;
- exact runtime behavior class relations.

## 20.4 Value and sameness

```text
telos-core/src/vm/mod.rs
telos-core/src/value/
telos-core/src/bytecode/
telos-core/src/primitive/object.rs
telos-core/src/universe/primitives.rs
```

Primary work:

- stratum classification;
- complete semantic sameness;
- remove Object `===` method route;
- Bytecode::Same authority.

## 20.5 Semantic type system

```text
telos-semantic/src/types/
telos-semantic/src/checker/
telos-semantic/src/typing_builtins.rs
telos-semantic/src/core_surface/
telos-semantic/src/const_native.rs
telos-semantic/src/source_index/
telos-semantic/src/db/
```

Primary work:

- Any class as top;
- Object/Value disjointness;
- compiler-owned data parents;
- final intrinsic owner relocation;
- Object→Any annotation semantics;
- early traits/order.

## 20.6 Compiler

```text
telos-core/src/compiler/lib/class_decl.rs
telos-core/src/compiler/lib/
telos-core/src/modules/semantic_lowering.rs
```

Primary work:

- implicit superclass rules;
- protected kernel parent rules;
- reserved `is`/`===`;
- universal surface owner;
- data/sum lowering metadata.

## 20.7 Universe source

Likely:

```text
packages/universe/src/object/object.telos
packages/universe/src/typing/types.telos
packages/universe/src/reflection/structural.telos
packages/universe/src/collections/tuple.telos
packages/universe/src/collections/record.telos
packages/universe/src/collections/pack.telos
packages/universe/src/scalar/
packages/universe/src/collections/
```

Do not introduce B5 public reflection APIs prematurely.

## 20.8 Specs and implementation docs

```text
docs/specs/
docs/work/history/buildwork/
docs/implementation/
```

Record B2 decisions, especially:

- Char;
- transitional Hash surface;
- sentinel representation split;
- any deferred recognized-product cleanup.

---

# 21. Compiler-owned root restrictions

The following names/parents are kernel-owned.

Users must not be able to write:

```telos
class MyValue is Value {}
class MyData is Data {}
class MySum is SumData {}
class Strange is Any {}
```

except through the normal category that assigns the parent implicitly:

```telos
class Account {}       // → Object
data Point(x: Int)     // → Data
data OptionLike { ... }// → SumData
```

Kernel primitive declarations are privileged.

Enforce this by canonical declaration identity, not by string name where possible.

---

# 22. Class-stratum metadata design

The runtime needs a fast answer for the identity law of an exact value.

## Recommended invariant

For any exact runtime class `C`:

```text
C.instanceStratum == Object
or
C.instanceStratum == Value
```

except the universal root `Any`.

The field should be set at class creation and validated against superclass edges.

### Ordinary class

inherits:

```text
Object
```

stratum.

### Data / sum / variant

inherits:

```text
Value
```

stratum.

### Kernel values

explicit Value stratum.

### Metaclasses / class objects

Object stratum.

### Immediates

answer by tag without heap lookup where practical.

This metadata should support:

- `===`;
- debugging/invariants;
- future allocation/reflection optimizations.

It must not become a second independent semantic hierarchy that can disagree with superclass structure.

---

# 23. Any/Object/Value and method lookup

One dispatch model still covers all values.

B2 must not create separate dispatch engines for Object and Value.

For an Int send, lookup conceptually walks:

```text
Int → Number → Value → Any
```

For Account:

```text
Account → Object → Any
```

For Option::Some:

```text
Option::Some → Option → SumData → Data → Value → Any
```

The longer chain is intentional.

Caching/lookup optimizations may be adjusted, but semantic lookup order must match the hierarchy.

---

# 24. Recognized product and collection audit

Removing `Tuple <: Collection` is a semantic breaking point.

Audit:

- `Collection.hasInstance`;
- native methods taking Collection;
- iteration primitives;
- size/indexing helpers;
- generic constraints;
- tests that assume Tuple is a Collection;
- runtime code using `collection_class` for admissibility.

Replace category tests with the actual capability required.

Examples:

```text
needs iteration → Iterate
needs indexed access → dedicated surface/capability
needs mutable collection identity → Collection or narrower class
needs arbitrary product → Data/Product later
```

Do not create a fake `Collection` conformance for Tuple merely to preserve old code.

---

# 25. Data base semantics

B2 introduces the first trustworthy common nominal base for all structural data.

## 25.1 `toString`

The native implementation should use the logical product/sum representation.

It must not depend on physical heap layout.

## 25.2 `==`

Data default equality is semantic and overridable.

It should compare according to the adopted Data rules and remain distinct from `===`.

## 25.3 `structuralHash`

May exist as an internal native kernel operation, but does not itself establish `Hash` conformance.

Do not expose blanket `Data |= Hash`.

## 25.4 No hidden state

A Data runtime representation may contain implementation metadata, caches, descriptor handles, or storage layout bookkeeping, but those are not semantic state.

The declared logical components remain the complete observable value state.

---

# 26. SumData phase boundary

B2 creates the class:

```text
SumData
```

because it is required for the tower.

However B2 deliberately defers the public structural reflection layer.

Therefore at B2 exit:

```text
Option <: SumData
Result <: SumData
Bool <: SumData
```

is true.

But these later facts may still be deferred:

```text
Option |= Sum
Option::Some |= Product
x.variant -> Variant
Option.variants(...)
```

unless a later phase has already been intentionally pulled forward through a separately adopted dependency.

Do not infer trait conformance from nominal inheritance.

---

# 27. Nil/uninitialized sentinel migration checklist

B2 must explicitly answer each of these:

- Is `nil` legal source syntax after B2?
- If yes, what semantic value/type does it denote?
- If no, which source uses must migrate?
- Does `Value::class` still return a private runtime class handle for the sentinel?
- Can reflection expose that handle?
- Can `is` test it?
- Can it appear in an `Any` variable?
- Can it be returned from user code?
- Is it serialized in artifacts?
- Does GC/native dispatch need the private metadata?

The ratified target requires:

```text
no surface semantic position under Any/Object/Value
```

so any “yes” above must be justified as private implementation behavior, not language semantics.

---

# 28. Artifact and bootstrap gate matrix

B2 must pass all of these independently.

| Gate | Required proof |
|---|---|
| Native bootstrap | kernel graph constructs before Universe source |
| Universe source bootstrap | source declarations agree with runtime roots |
| Fresh artifact generation | new topology serializes |
| Source-denied artifact bootstrap | topology reconstructs without source |
| Stale artifact rejection | old Object-root artifact cannot boot |
| Runtime data registration | product data receives Data |
| Runtime sum registration | sum root receives SumData |
| Runtime variant registration | each variant gets ordinary metaclass |
| Type-system gate | Any/Object/Value relationships agree |
| Same operator gate | Bytecode::Same obeys VALUE-EGAL |

---

# 29. Correctness test matrix

## 29.1 Root graph

```text
Any.superclass == none
Object.superclass == Any
Value.superclass == Any
Data.superclass == Value
SumData.superclass == Data
```

## 29.2 Stratum disjointness

Statically and dynamically:

```text
Object !<: Value
Value  !<: Object
```

No exact runtime value is directly an instance of Any.

## 29.3 Default declarations

```telos
class C {}
```

→ Object

```telos
data P(x: Int)
```

→ Data

```telos
data S {
    A
    B(Int)
}
```

→ SumData root, variants under S.

## 29.4 Kernel values

Verify exact parent chains for:

```text
Int
Float
String
Symbol
Char
Bool
```

## 29.5 Recognized products

```text
Tuple <: Data
Record <: Data
Pack <: Data
Tuple !<: Collection
Unit == Tuple<>
```

## 29.6 Metaclasses

For every tested class:

```text
X.class.superclass == X.superclass.class
```

including:

```text
Any
Object
Value
Data
SumData
Option
Option::Some
general user sum variant
```

with the special root rule for Any.

## 29.7 Universal protocol

On:

```text
Int
String
Tuple
ordinary data
sum variant
ordinary Object
```

verify universal Any members.

## 29.8 Object-only surface

On Values, reject/unavailable:

```text
identityHash
class=
rawAttributes
attachAttribute
invariantEnter
...
```

unless separately defined by a different valid capability.

## 29.9 `is`

Verify Any-owned type tests across:

```text
Object
Value
Data
SumData
exact variant
Any
Never
any Trait
Dynamic
```

according to existing type-test rules.

## 29.10 `===`

Cover all VALUE-EGAL cases in §16.

---

# 30. Performance certification

B2 explicitly changes lookup depth.

## 30.1 Required benchmark categories

Run at minimum:

```text
scripts/bench.sh vm
Wren comparison benchmarks
ordinary instance dispatch
class-side dispatch
primitive arithmetic
String operations
Tuple access
Record access
data component access
sum variant dispatch
is/type tests
===
VM startup/bootstrap
```

## 30.2 Compare against B2.0 baseline

Report:

- absolute result;
- percentage change;
- median;
- dispersion;
- run count.

Investigate regressions before adding unrelated micro-optimizations.

## 30.3 Likely optimization targets

If regressions are real, prefer:

- lookup cache adaptation;
- fast stratum bit/tag checks;
- cached superclass display/depth where already architecturally appropriate;
- avoiding unnecessary heap lookup for immediate values;
- preserving existing dispatch keys.

Do **not** flatten the semantic hierarchy or add incorrect direct method copies simply to recover a benchmark.

---

# 31. Suggested implementation commits

Recommended review/bisect structure:

```text
1. buildwork/b2: adopt Any/Object/Value/Data/SumData tower and Char ruling
2. buildwork/b2: bootstrap Any root and Value strata
3. buildwork/b2: align semantic top type and compiler-owned parents
4. buildwork/b2: reparent kernel values and privatize Nil sentinel
5. buildwork/b2: reparent data/sums and fix variant metaclasses
6. buildwork/b2: move Tuple Record Pack under Data and remove Tuple Collection edge
7. buildwork/b2: move universal protocol from Object to Any
8. buildwork/b2: make is and === Any-owned final intrinsic facades
9. buildwork/b2: complete Value semantic sameness and stratum metadata
10. buildwork/b2: establish early core trait and ordering placement
11. buildwork/b2: migrate native metadata and Universe artifact schema
12. buildwork/b2: rewrite invariants and certify bootstrap/performance
```

If a step becomes too large, split by subsystem, but preserve semantic ordering.

---

# 32. Risk register

| Risk | Severity | Mitigation |
|---|---:|---|
| `Any` exists only semantically while runtime still roots at Object | Critical | bootstrap and semantic gates move together |
| runtime graph changes but native metadata remains old | Critical | atomic UniverseKey/class-relation migration |
| user classes can subclass Value/Data/SumData | Critical | privileged compiler-owned parent enforcement |
| Object annotations silently exclude Values | Critical | mandatory semantic census and migration |
| Value leaks identity-only Object methods | Critical | universal/identity surface audit |
| `===` remains heap identity for String/Data | Critical | complete VALUE-EGAL test matrix |
| Float `===` accidentally uses IEEE equality | Critical | explicit bit-level tests |
| variant classes keep `class_class` instead of own metaclass | Critical | generic class+meta allocation helper and invariant |
| Tuple remains Collection for compatibility | High | capability audit; hard remove edge |
| private Nil remains source-reflectable | Critical | split runtime representation metadata from semantic catalog |
| `Char` placement guessed | Critical | pre-implementation ruling |
| Data Hash work pulls in B6/B7 | High | internal structuralHash only; no blanket conformance |
| SumData work pulls in B5 reflection | High | nominal root only; defer public variant/Sum/Product |
| old artifacts load with Object-root topology | Critical | explicit schema/fingerprint incompatibility |
| longer lookup chains regress performance | High | pre/post benchmark gate |
| hard-coded invariant row count breaks as topology evolves | Medium | law-based traversal/invariants |
| universal `name` accidentally moves to Any | Medium | explicit deferred rule |
| metaclass chain introduces cycle | Critical | bounded invariant walk and exact chain tests |

---

# 33. Stop / escalation conditions

Stop and resolve architecture rather than improvising if:

1. `Char` placement is still unresolved.
2. semantic `Any` cannot be represented as the class root without breaking the current type-form model in a way that belongs to B3.
3. user data materialization cannot select Data/SumData parents without reworking the entire runtime descriptor ABI.
4. general variant classes cannot receive ordinary metaclasses without changing class identity assumptions elsewhere.
5. removing Tuple from Collection exposes an undocumented language guarantee that requires a new capability design.
6. Nil is still a required source-visible value but no current normative rule explains its post-B2 type.
7. `===` for String or kernel opaque Values cannot be implemented without exposing representation-dependent behavior.
8. moving universal methods to Any requires B6 surface architecture rather than ordinary class lookup.
9. PartialOrd migration requires full route-set implementation.
10. artifact readers cannot distinguish old Object-root topology from the new tower.
11. performance regression exceeds the agreed blocker threshold and cannot be attributed to measurement noise.
12. B2 would need to derive public `Sum`/`Product` or expose `Variant` metadata to complete nominal parenting.

---

# 34. B2 completion checklist

## Normative

- [ ] Any root adopted
- [ ] Object/Value strata adopted
- [ ] Data/SumData adopted
- [ ] Char placement explicitly adopted
- [ ] private sentinel rule adopted
- [ ] Any universal surface adopted
- [ ] VALUE-EGAL adopted
- [ ] recognized product placement adopted
- [ ] ordering placement adopted
- [ ] B5/B6/B7 deferred boundaries recorded

## Bootstrap

- [ ] Any class allocated
- [ ] Any metaclass allocated
- [ ] Object → Any
- [ ] Value → Any
- [ ] Behavior → Object
- [ ] Class → Behavior
- [ ] Metaclass → Behavior
- [ ] Data → Value
- [ ] SumData → Data
- [ ] Any class → Class
- [ ] parallel metaclass rule passes

## Runtime placement

- [ ] Number → Value
- [ ] Int → Number
- [ ] Float → Number
- [ ] String → Value
- [ ] Symbol → Value
- [ ] Char per ruling
- [ ] Bool → SumData
- [ ] Option → SumData
- [ ] Result → SumData
- [ ] Ordering → SumData
- [ ] product data → Data
- [ ] sum roots → SumData
- [ ] variants → own root

## Variant classes

- [ ] direct root parent
- [ ] own metaclass
- [ ] metaclass parent = root.class
- [ ] canonical class naming reviewed
- [ ] no inherited Sum conformance assumption

## Recognized products

- [ ] Tuple → Data
- [ ] Record → Data
- [ ] Pack → Data
- [ ] Tuple no longer Collection
- [ ] iteration still works through Iterate
- [ ] Record observations use canonical order
- [ ] Unit remains Tuple<>

## Sentinel

- [ ] no public Nil class/type
- [ ] no Nil conformance
- [ ] no Nil reified surface identity
- [ ] runtime representation remains safe
- [ ] source uses audited/migrated

## Universal surface

- [ ] class on Any
- [ ] toString on Any
- [ ] == on Any
- [ ] != on Any
- [ ] matches on Any
- [ ] understands on Any
- [ ] perform on Any
- [ ] respondsTo on Any
- [ ] doesNotUnderstand on Any
- [ ] methodFor on Any
- [ ] name not universal
- [ ] Object-only identity operations remain Object-only

## Intrinsics

- [ ] Any#is final intrinsic
- [ ] Any#=== final intrinsic
- [ ] no runtime method entries
- [ ] selectors reserved
- [ ] Object `===` primitive removed
- [ ] Bytecode::Same authoritative
- [ ] static evaluator updated where required

## VALUE-EGAL

- [ ] Object allocation identity
- [ ] Int exact semantics
- [ ] Float bit semantics
- [ ] String value semantics
- [ ] Symbol value semantics
- [ ] Char semantics
- [ ] Bool semantics
- [ ] ordinary Data recursive semantics
- [ ] sum exact-variant semantics
- [ ] Tuple
- [ ] Record
- [ ] Pack
- [ ] Object component terminates structural recursion

## Semantic type system

- [ ] Any top identity canonical
- [ ] Object/Value disjoint
- [ ] user class defaults Object
- [ ] user cannot subclass Value/Data/SumData
- [ ] product data parent compiler-owned
- [ ] sum data parent compiler-owned
- [ ] Object→Any annotation census complete
- [ ] TypeDescriptor::Top agrees with Any

## Core traits

- [ ] Eq declared
- [ ] Hash declared
- [ ] PartialOrd declared
- [ ] Ord supertraits correct
- [ ] Enum reclaimed as capability
- [ ] relational members removed from universal owner
- [ ] `<=>` canonical selector
- [ ] `compare` not an alias
- [ ] full Hash derivation explicitly deferred

## Artifacts

- [ ] UniverseKey includes Any/Value/Data/SumData
- [ ] class relations updated
- [ ] Nil key removed/privatized
- [ ] schema/fingerprint migrated
- [ ] stale artifact rejected
- [ ] fresh artifact generated
- [ ] source-denied bootstrap passes

## Certification

- [ ] semantic tests
- [ ] compiler tests
- [ ] VM tests
- [ ] metaclass invariants
- [ ] data registration tests
- [ ] sum registration tests
- [ ] exact same tests
- [ ] workspace build
- [ ] Universe source bootstrap
- [ ] fresh artifact build
- [ ] source-denied artifact bootstrap
- [ ] benchmark suite
- [ ] Wren comparison
- [ ] regression report

---

# 35. B2 acceptance fixtures

## 35.1 Tower

```telos
class Account {}
data Point(x: Int, y: Int)
data Maybe<T> {
    None
    Some(T)
}
```

Expected:

```text
Account <: Object <: Any
Point   <: Data <: Value <: Any
Maybe   <: SumData <: Data <: Value <: Any
Maybe::Some <: Maybe
```

and:

```text
Point !<: Object
Account !<: Value
```

## 35.2 Universal Any protocol

```telos
Point(1, 2).toString
1.toString
"abc".toString
Account().toString
```

all resolve through the universal Any surface.

## 35.3 Object-only rejection

```telos
Point(1, 2).identityHash
```

must not succeed merely because every old value used to inherit Object.

## 35.4 Variant metaclass

For a source sum:

```telos
data Shape {
    Circle(radius: Float)
    Rect(width: Float, height: Float)
}
```

runtime invariants must prove:

```text
Shape::Circle.superclass == Shape
Shape::Circle.class.superclass == Shape.class
Shape::Rect.superclass == Shape
Shape::Rect.class.superclass == Shape.class
```

## 35.5 Tuple is not Collection

```text
Tuple <: Data
Tuple !<: Collection
Tuple |= Iterate        // once the B0/core trait migration provides it
```

## 35.6 Same

```telos
data Boxed(x: Any)

let a = Point(1, 2)
let b = Point(1, 2)
assert(a === b)

let o1 = Account()
let o2 = Account()
assert(o1 === o1)
assert(not (o1 === o2))

assert(not (0.0 === -0.0))

let n = Float.nan
assert(n === n)
```

---

# 36. Handoff condition to B3

B3 may begin only when reification has one stable runtime ontology to describe.

B3 must inherit these settled facts:

```text
Any is the root class and top type.
Object and Value are disjoint direct strata.
Data and SumData are real nominal kernel classes.
Product data is under Data.
Sum roots are under SumData.
Variants have real classes and ordinary metaclasses.
Tuple/Record/Pack are recognized Data products.
The private sentinel is not a semantic type.
=== has one exact runtime meaning.
TypeDescriptor::Top already means class Any.
```

B3 can then redesign descriptors around facts that are already physically true rather than using descriptors to paper over an old runtime tower.

---

# 37. Recommended implementation stance

Treat B2 as a **kernel ABI migration**.

The important implementation choices are:

1. move the real runtime apex to `Any`, not merely the semantic type checker;
2. represent Object/Value stratum membership explicitly and validate it against the hierarchy;
3. make Data/SumData compiler-owned parents rather than source-declared inheritance;
4. preserve one dispatch engine across both strata;
5. give every variant a normal metaclass instead of a class-side exception;
6. remove Tuple's Collection inheritance and replace nominal assumptions with real capabilities;
7. move only genuinely universal behavior to Any;
8. keep identity-sensitive behavior on Object;
9. make `is` and `===` compiler-owned final intrinsic operations;
10. complete `===` for all Value representations, especially String, Float, products, sums, and recognized products;
11. keep public structural reflection and conditional Hash routing out of B2;
12. migrate native metadata and artifacts atomically with the runtime graph;
13. treat lookup-depth performance as a release gate rather than an afterthought;
14. refuse to guess the missing `Char` placement.

If B2 closes with those properties, the rest of Buildwork can build on a coherent runtime and semantic ontology instead of carrying compatibility assumptions from the old Object-root model.
