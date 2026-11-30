# TDR-0104 — Object declarations pair one canonical instance with one attached non-inheritable class; singleton cardinality is a VM invariant

- Status: Accepted
- Date: 2026-10-31
- Ratified: 2026-10-31
- Amends:
  - [TDR-0035](./0035-hierarchy-stability-policy.md) — introduces a non-inheritable class policy distinct from superclass immutability and sealed/closed hierarchy policy.
  - [TDR-0051](../retired/0051-constructors-are-ordinary-class-side-methods.md) — raw allocation becomes class-policy-governed; singleton-managed classes reject fresh allocation even when an inherited allocator or constructor is reachable.
  - [TDR-0054](./0054-class-declarations-join-the-binding-namespace.md) — `object` declarations join the same module binding namespace and the named form atomically introduces both an object binding and an attached-class binding.
  - [TDR-0074](./0074-replace-extends-keyword-with-is.md) — the `is` superclass clause applies to `object` declarations as well as ordinary `class` declarations.
  - [TDR-0082](./0082-declaration-modifiers-and-identity-based-access-domains.md) — defines modifier and shared access-domain behavior for object declarations and their named attached class.
  - [TDR-0101](./0101-classifiers-are-proper-types.md) — an attached singleton class remains an ordinary class object/type value; its denotation may be a one-inhabitant nominal type.
- Amended by:
  - [TDR-0105](./0105-bounded-syntax-and-construction-model.md) — attached-class member placement uses `Self.` and class initializers use the distinct `init Self(...)` declaration category; object materialization remains declaration-owned.
- Related:
  - [TDR-0002](./0002-metaclass-tower-parallel-rule.md)
  - [TDR-0010](./0010-static-instance-slot-layout.md)
  - [TDR-0015](./0015-class-side-stored-static-fields.md)
  - [TDR-0047](./0047-non-moving-mark-sweep-collector.md)
  - [TDR-0053](./0053-classes-are-closed.md)
  - [TDR-0080](./0080-data-is-a-nominal-transparent-immutable-value-product.md)
  - [TDR-0096](./0096-types-are-lazily-reified-runtime-values.md)
  - [TDR-0097](./0097-one-membership-kernel-and-runtime-type-values-in-is.md)
  - [TDR-0103](./0103-compiler-owned-type-tests-retain-testable-refinement.md)

## Context

Telos already has the machinery that most languages have to invent specially for singleton objects:

- every ordinary object is an instance of a class;
- every class is itself an object, instance of its metaclass;
- the metaclass hierarchy follows the parallel rule;
- class-side members are ordinary members installed on the metaclass side;
- class objects are first-class runtime type values;
- constructors are ordinary class-side methods;
- raw allocation is distinct from normal initialization;
- class identity is module-scoped and class declarations are closed;
- class declarations participate in the ordinary binding namespace.

A singleton declaration therefore does **not** require a second object model, a module-like namespace object, a special dispatch path, or a Scala-style companion construct layered beside the class system.

What is missing is one language declaration that states a stronger invariant over the existing object model:

> a declaration owns one attached nominal class and exactly one canonical instance of that class.

The source form should support two use cases:

```telos
object Scheduler {
    ...
}
```

where callers need the distinguished runtime object but do not need a separately named class, and:

```telos
object Scheduler for SchedulerType {
    ...
}
```

where the attached nominal class is itself part of the source/API vocabulary.

Both forms must mean the same semantic structure. The second form adds a source binding for the attached class; it does not create a different kind of singleton.

A source-only convention is insufficient. Telos constructors are ordinary inherited class-side methods, and the VM exposes raw allocation machinery. A singleton guarantee enforced only by suppressing source constructors could be bypassed by inherited constructors, `Class::allocate`, `NewInstance`, reflection, dynamic class values, native code, artifact loading, or future serialization. The cardinality rule therefore has to be a VM invariant attached to the class itself.

This decision also has to distinguish three concepts that are easily conflated:

1. **closed declaration** — a class cannot be reopened after definition;
2. **sealed hierarchy** — the set/location of permitted subclasses is constrained;
3. **non-inheritable class** — no subclass may exist at all.

An object-attached class requires the third property. Merely sealing it is not enough, because ordinary Telos nominal class denotation includes instances of subclasses.

Finally, this decision must not accidentally broaden `exact(v)`. Current exact-value typing admits static values; ordinary identity-bearing class instances are not static values merely because a declaration guarantees there is only one of them. A singleton nominal class can therefore have one inhabitant without being identical to an `exact(v)` form in the current type algebra.

## Decision

### 1. `object` is a first-class declaration category

Telos adds a module-level declaration form:

```text
object-declaration
    := "object" ObjectName
       ["for" ClassName]
       ["is" SuperclassType]
       ObjectBody
```

The canonical source forms are:

```telos
object O {
    ...
}

object O is B {
    ...
}

object O for C {
    ...
}

object O for C is B {
    ...
}
```

The order is canonical: `for C` precedes `is B`.

`object` is a declaration keyword. `for` and `is` retain their existing token identities and are interpreted by the object-header grammar in this position.

### 2. Every object declaration introduces an attached nominal class

For every object declaration `D`, the semantic program contains:

```text
object declaration       O
attached nominal class   C
attached metaclass       C.class
canonical instance       O
```

with:

```text
class(O) = C
```

The attached class is an ordinary Telos class for purposes of:

- nominal identity;
- superclass relationships;
- field layout;
- instance method dispatch;
- class-side method dispatch;
- metaclass inheritance;
- `Self`;
- trait/protocol conformance;
- runtime type values;
- reflection;
- runtime membership.

There is no `SingletonClass`, `ObjectClass`, or singleton-specific metaclass species in the language model.

### 3. The unnamed form hides only the class binding, not the class

For:

```telos
object O {
    ...
}
```

the declaration introduces one source binding:

```text
O -> canonical object instance
```

The attached nominal class still has stable semantic identity and a runtime class object, but no source binding is introduced for it.

The ordinary value-level route to the class object is:

```telos
O.class
```

The implementation MUST NOT expose a generated lexical name such as:

```text
OType
O$Class
__O
<O class>
```

as a source-resolvable binding.

Diagnostic or reflection presentation MAY render the hidden class as `O.class` or equivalent descriptive text, but presentation text is not semantic identity.

### 4. `for C` declares the attached class

For:

```telos
object O for C {
    ...
}
```

the declaration atomically introduces:

```text
O -> canonical instance
C -> attached class object / nominal class type
```

and guarantees:

```telos
O.class === C
```

`for C` does **not** refer to an already existing class and cannot retrofit singleton semantics onto one.

Therefore this is invalid when `C` is already bound:

```telos
class C {}
object O for C {}   // ERROR
```

and this is not the semantic desugaring:

```telos
class C {}
const O = C.new()
```

The object declaration owns the class from its creation.

### 5. Object and attached-class identities are distinct and stable

The object declaration and its attached class have distinct stable semantic identities even though one source declaration introduces both.

The named form has two source-addressable declaration identities:

```text
object declaration identity O
attached class declaration identity C
```

The unnamed form has:

```text
object declaration identity O
attached hidden class identity classOf(O)
```

The hidden class identity MUST be derived from stable declaration identity, not from:

- heap address;
- `ClassId`;
- source byte offset;
- compiler traversal order;
- display name;
- random generated name.

The concrete internal identity representation is implementation-owned.

### 6. An object-attached class may have an ordinary superclass

The `is` clause establishes the same nominal superclass relationship as an ordinary class declaration.

For:

```telos
object O for C is B {
    ...
}
```

the language establishes:

```text
superclass(C) = B
C <: B
```

The attached metaclass follows the existing parallel rule:

```text
superclass(C.class) = B.class
```

No object-specific superclass or dispatch relation exists.

When the `is` clause is absent, the same default superclass rule used by ordinary classes applies.

### 7. An object-attached class is intrinsically non-inheritable

Every attached class `C` has the semantic property:

```text
nonInheritable(C)
```

No distinct nominal class may have `C` as its direct or transitive superclass.

Thus:

```telos
object Root for RootType {}

class Child is RootType {}   // ERROR
```

is invalid.

This property is stronger than hierarchy sealing and distinct from declaration closure.

No general-purpose `final` source modifier is introduced by this decision. Implementations may represent the property internally as a `Final`/`NonInheritable` subclass policy.

### 8. Singleton cardinality is a language theorem

For object declaration `O` with attached class `C`:

```text
class(O) = C
```

and:

```text
∀x. exactClass(x) = C  ⇔  x === O
```

Because `C` is non-inheritable:

```text
inhabitants(C) = { O }
```

where ordinary nominal class denotation includes exact instances of the class and instances of subclasses.

The guarantee is scoped to one Telos runtime image/VM. Independent VMs materialize independent canonical instances:

```text
VM A: O_A
VM B: O_B
```

No process-global Rust/static singleton identity is required or implied.

### 9. The object binding is immutable

`O` is a declaration binding and cannot be reassigned.

For the named form, `C` is likewise the ordinary immutable class declaration binding.

The object itself may contain mutable fields. Binding immutability does not imply object-state immutability.

### 10. Object declarations participate in the ordinary binding namespace

At module scope, all names introduced by an object declaration are reserved atomically before declaration materialization.

For:

```telos
object O for C {}
```

both `O` and `C` must be available in the module namespace.

Any collision with an existing module-level binding is invalid, including bindings introduced by:

- another object;
- class;
- `let`/`const`;
- module import;
- function declaration;
- any other declaration category sharing the canonical binding namespace.

The same identifier cannot serve as both object and attached class name:

```telos
object Same for Same {}   // ERROR
```

The unnamed form reserves only `O` lexically.

Duplicate diagnostics SHOULD identify both the existing and duplicate declaration sites where the shared diagnostic infrastructure permits it.

### 11. Object declarations are module-top-level only

In this decision, object declarations may occur only where ordinary module-level class declarations are allowed.

These are invalid:

```telos
fn make() {
    object Local {}
}
```

and:

```telos
class Outer {
    object Nested {}
}
```

This decision deliberately does not define:

- one singleton per function invocation;
- one singleton per closure instance;
- one singleton per enclosing object;
- path-dependent nested singleton classes.

Those are separate language-design problems.

### 12. Object declarations are non-generic

Generic object declarations are invalid:

```telos
object Cache<T> {}   // ERROR
```

This decision defines:

```text
one object declaration
one attached nominal class
one canonical instance
```

It does not define singleton families parameterized by static or runtime arguments.

Generic singleton families, if ever added, require a separate decision.

An object may still inherit from a legal concrete specialization when ordinary class inheritance permits it:

```telos
object IntCache for IntCacheType is Cache<Int> {
    ...
}
```

### 13. Ordinary body members are instance-side members

Members without a `Self.` declaration head belong to the attached class's instance side.

Example:

```telos
object Registry for RegistryType {
    mut _entries: Map<String, Object>

    register(_ value) {
        _entries[value.name] = value
    }
}
```

means that `_entries` is storage in the canonical `RegistryType` instance and `register` is an ordinary instance method.

Calling:

```telos
Registry.register(value)
```

is ordinary instance dispatch.

The implementation MUST NOT reinterpret object-body members as static/class-side members merely because the class has one instance.

### 14. `Self.` heads declare class-side members

Class-side members use the `Self.` placement syntax defined by TDR-0105.

```telos
object Registry for RegistryType {
    mut Self._generation: Int = 0

    Self.schemaVersion -> Int = 3
}
```

The class-side member is installed on the ordinary metaclass side, and class-side storage remains storage associated with the class object under the existing metaclass-field model.

Named form:

```telos
RegistryType.schemaVersion
```

Unnamed form:

```telos
Registry.class.schemaVersion
```

No forwarding from instance sends to class-side members is implied.

### 15. Class initializers remain distinct from object materialization

An object declaration owns the only creation of its attached class instance.
It therefore rejects `init Self(...)` and `init Self.name(...)`; those
declarations belong to class bodies. The declaration-owned `init { ... }` hook
below remains the one-shot initializer used during object materialization.

This rule is a source-language diagnostic. It is **not** the cardinality enforcement mechanism.

Inherited constructor-shaped class-side methods may remain reachable through ordinary method lookup; any attempt by them to perform fresh allocation of the singleton-managed attached class is rejected by the VM allocation policy.

### 16. Object materialization is not ordinary construction

The unique object is created by a declaration-owned, privileged materialization operation.

Conceptually:

```text
create attached class and metaclass
        ↓
privileged allocate canonical instance
        ↓
run canonical instance initialization
        ↓
publish declaration bindings
```

This operation is not a user-visible constructor, is not selected by an ordinary selector, and cannot be invoked repeatedly by source code.

Raw allocation remains distinct from initialization.

### 17. `init` is the one-shot explicit object initializer

An object body may contain at most one contextual `init` block:

```telos
object Service for ServiceType is BaseService {
    mut _running: Bool = false

    init {
        super.new(configuration)
        prepare()
    }
}
```

`init` has these semantics:

```text
- exactly zero caller-supplied parameters;
- no selector identity;
- not a Method value;
- not an ordinary member;
- not reflectively callable as a method;
- executes at most once for the declaration in one VM;
- executes with the nascent canonical object as `self`;
- cannot return or substitute a different object;
- participates in ordinary field definite-initialization analysis;
- uses ordinary superclass-initializer selection rules.
```

`init` is contextual object-body syntax; this decision does not require `init` to become a globally reserved keyword.

### 18. Field/default and parent initialization reuse ordinary class rules

The attached class uses the same field lifecycle as ordinary class instances.

When parent initialization is required, the object initializer must perform the ordinary explicit superclass initialization required by the class construction specification.

Initialization order is:

```text
required parent initialization
        ↓
defaults declared by the attached class
        ↓
remaining explicit object initializer body
        ↓
successful completion
```

Each declaring class initializes its own fields exactly once according to the ordinary class initialization rules.

The object feature does not create a parallel field-initialization semantics.

### 19. Declaration publication is atomic

The object binding must not expose a partially initialized canonical instance.

For the named form:

```telos
object O for C {
    init {
        ...
    }
}
```

the module reserves both declaration names, materializes the class and object privately, completes initialization, and then publishes the successful declaration.

During initialization:

```telos
self
self.class
```

refer to the nascent object and attached class.

Reading `O` or `C` through their module bindings before publication is an uninitialized declaration/binding read under the ordinary binding-initialization rules.

If materialization or initialization fails, the declaration does not become successfully published and module initialization fails according to the ordinary module-failure semantics.

The precise storage strategy may publish internal handles before source-visible publication, but source-level observation must satisfy this atomicity rule.

### 20. Object materialization is eager with module initialization

This decision uses eager declaration materialization.

A top-level object is materialized as part of its module's normal initialization, not lazily on first field/method access.

A future explicit lazy-object facility may be designed separately.

This decision does not define implicit Scala/Kotlin-style first-access initialization.

### 21. The object binding's principal type is the attached nominal class

For:

```telos
object O for C {}
```

the principal nominal typing relation is:

```text
O : C
```

For:

```telos
object O {}
```

the same relation holds against the hidden attached nominal class:

```text
O : classOf(O)
```

The hidden attached class remains semantically precise even though source code has no lexical name for it.

Member lookup and type checking on `O` use that attached class surface.

### 22. The attached class remains an ordinary type value

The class object participates in the existing runtime type-value model.

For a named attached class `C`:

```text
C
```

is the ordinary class object/type value denoting `instances(C)`.

Because the object declaration establishes:

```text
instances(C) = { O }
```

the denotation is singleton-valued, but no new type-value constructor is introduced.

Likewise, because `C` is non-inheritable, the inhabitants of `Meta<C>` are extensionally restricted to the class object `C` itself under the existing `Meta` rule.

This is a consequence of ordinary class/type-value semantics plus non-inheritability, not a special singleton metatype.

### 23. Runtime membership remains ordinary nominal membership

A test:

```telos
x is C
```

uses the existing membership kernel and ordinary class ancestry evidence.

No singleton-specific `is` path is introduced.

For a singleton attached class `C`, successful membership implies:

```text
x === O
```

because `O` is the only inhabitant of `C`.

The VM MAY optimize this consequence, but the semantic relation remains ordinary nominal membership.

### 24. Singleton nominal cardinality does not extend `exact(v)`

Current exact-value typing admits values in the static-value universe. Identity-bearing ordinary class instances are not static values merely because the class has one inhabitant.

Therefore:

```text
inhabitants(C) = { O }
```

does not, by this decision alone, make:

```text
exact(O)
```

well-formed.

This decision does not amend the static-value admissibility rule for exact types.

A future decision may introduce a stable declaration-backed exact-object form, but it must do so explicitly rather than treating a process-local heap reference as portable type identity.

### 25. `object` and nullary `data` remain different semantic categories

A nullary `data` value may have one semantic value per exact applied data type and may use allocation-identity-free representation.

A source `object` is instead an identity-bearing opaque object with:

- an attached ordinary nominal class;
- an ordinary metaclass;
- ordinary instance dispatch;
- potentially mutable state;
- one canonical runtime identity per VM.

The singleton guarantee of `object` is therefore not a replacement for nullary `data`, nor is nullary `data` the implementation model for `object`.

### 26. Visibility follows declaration access rules

An object declaration may use ordinary access/visibility modifiers permitted for source declarations.

For the named form, object and attached-class bindings share the declaration's access domain unless a later decision introduces separate class-binding visibility.

This decision does not introduce independent:

```text
object visibility
attached-class visibility
```

within one `object ... for ...` declaration.

Initial `object` declarations are Telos-implemented declarations. `native`, `foreign`, `intrinsic`, and `primitive` object forms are not introduced here.

### 27. REPL redefinition shadows; it does not reopen or rematerialize an old object

Redefining an object name in a later REPL cell creates:

```text
new object declaration identity
new attached class identity
new metaclass
new canonical instance
```

and shadows the earlier binding.

Existing references to the older object and class remain bound to the older identities.

REPL redefinition never:

- patches the old attached class;
- re-runs initialization on the old instance;
- changes the old canonical instance relation.

This mirrors the closed-class REPL model.

## VM cardinality invariant

### 28. Singleton cardinality is enforced at the raw-allocation boundary

The runtime MUST associate the attached class with a raw-allocation policy that rejects fresh ordinary allocation.

Conceptually:

```text
rawAllocationPolicy(C) = SingletonManaged
```

The exact implementation enum/field name is not language ABI.

The guarantee must cover every dynamic path that can receive an arbitrary class identity, including at least:

- inherited constructors;
- the class raw allocator;
- `NewInstance` or its successor;
- reflective allocation;
- dynamic `Meta<C>` values;
- native runtime helpers receiving arbitrary `ClassId`;
- executable artifact materialization;
- future deserialization/reconstitution paths.

Source-level constructor rejection alone is insufficient.

### 29. Exactly one privileged materialization operation may allocate the canonical instance

The VM has one authorized declaration-materialization path that may physically allocate the singleton class.

Its logical lifecycle is:

```text
Unmaterialized
      ↓
Initializing(O)
      ↓
Initialized(O)
```

and failure becomes a terminal failed initialization state according to module/runtime initialization semantics.

The canonical instance must be recorded as `Initializing(O)` **before** any user-authored/default/parent initialization code executes.

This ordering prevents reentrant initialization from creating a second instance.

A second materialization request while the class is already `Initializing` or `Initialized` MUST NOT allocate another object.

### 30. Ordinary allocation fails before a second instance exists

For singleton-managed class `C`:

```text
ordinaryRawAllocate(C)
    -> error
```

The runtime must reject the operation before allocating or publishing another exact-class instance.

The implementation MUST NOT temporarily allocate a duplicate and then detect/count/reject it afterward.

### 31. Same-instance superclass initialization remains valid

Existing superclass initialization may operate on an already allocated child instance.

Therefore the VM distinguishes:

```text
fresh allocation from singleton class C
    => forbidden

super-initialization operating on already materialized O
    => permitted; no allocation
```

The object feature must reuse same-instance parent initialization rather than manufacturing a parent or sibling instance.

### 32. Non-inheritability has a runtime/artifact backstop

The semantic checker rejects source subclasses of singleton-attached classes.

Additionally, any runtime or artifact class-creation path capable of receiving an arbitrary superclass identity MUST reject a non-inheritable superclass.

A malformed or malicious executable artifact cannot create:

```text
Child <: C
```

when `C` is an attached singleton class.

This runtime validation protects the cardinality theorem from non-source entry paths.

### 33. `object` does not require a new runtime `Value` representation

The canonical instance is an ordinary identity-bearing object representation.

The language does not introduce an immediate `ObjectSingleton` value tag merely because the instance count is one.

Special immediate representations such as data/ADT singleton values remain separate representation categories with different identity semantics.

### 34. Canonical-instance metadata is a traced relationship

If runtime class metadata retains the canonical instance, that reference is part of the runtime object graph and must participate in reachability/GC tracing under the existing collector semantics.

The concrete storage location is implementation-owned.

The invariant is that the class-to-canonical-instance association cannot allow the unique object to be reclaimed while the class/declaration remains live.

### 35. Portable artifacts store recipes and stable identities, not live singleton objects

Compiler artifacts MUST NOT persist process-local singleton identity such as:

- `ObjRef`;
- `ClassId`;
- heap snapshots;
- GC state;
- mutable runtime object state.

An artifact carries stable declaration/class identity and materialization recipes sufficient for a receiving VM to create its own canonical instance.

Each receiving VM performs fresh materialization and enforces exactly one instance in that VM.

Artifact validation MUST reject inconsistent singleton metadata, including:

- multiple canonical object recipes for one attached class;
- a singleton attached class marked subclassable;
- a class recipe inheriting from a non-inheritable attached class;
- mismatched object/class declaration identity;
- duplicate materialization claims.

### 36. Reconstitution resolves the canonical declaration identity

Any future serialization/deserialization or object reconstitution facility MUST preserve the cardinality invariant.

A serialized reference to an object declaration is resolved to the receiving runtime's canonical object rather than allocating a new exact-class instance.

This decision does not otherwise specify a serialization format.

## Formal laws

For:

```telos
object O for C is B {
    ...
}
```

the following laws hold.

```text
OBJECT-CLASS
    class(O) = C

SUPERCLASS
    superclass(C) = B

PARALLEL-META
    superclass(C.class) = B.class

NON-INHERITABLE
    ¬∃D. D ≠ C ∧ nominalDescendant(D, C)

EXACT-CLASS-CARDINALITY
    ∀x. exactClass(x) = C ⇔ x === O

NOMINAL-CARDINALITY
    inhabitants(C) = { O }

BINDING
    O is an immutable declaration binding

NAMED-CLASS-BINDING
    when `for C` is present, C is the attached class binding and O.class === C

CONSTRUCTION
    sourceConstructor(C) = forbidden

RAW-ALLOCATION
    ordinaryRawAllocate(C) = invalid

MATERIALIZATION
    privilegedMaterialization(C) creates O at most once per VM

TYPE
    O : C

CLASS-TYPE-VALUE
    denote(C) = instances(C) = C

META-SLICE
    inhabitants(Meta<C>) = { C }

EXACT-NON-IMPLICATION
    singletonClass(C, O) does not imply wellFormed(exact(O))
    under the current static-value rule
```

For the unnamed form, replace the source identifier `C` above with the stable hidden attached-class identity `classOf(O)`.

## Consequences

### The feature is an extension of the existing object model, not a parallel model

Method dispatch, field layout, metaclass inheritance, class-side storage, runtime type values, and membership continue to use their existing machinery.

The new semantic content is concentrated in:

```text
canonical instance relation
+ non-inheritability
+ singleton-managed raw allocation
+ one-shot declaration materialization
```

### Named and unnamed forms are semantically aligned

The anonymous-class form is not weaker. It has the same nominal identity and runtime machinery; only the lexical class binding is omitted.

This allows concise singleton declarations without losing class/metaclass uniformity.

### Singleton class types are genuinely singleton-valued nominal types

Because subclasses are impossible and exact-class cardinality is one, the ordinary nominal class type itself has exactly one inhabitant.

That fact is available for type analysis and optimization without making the value a compile-time/static value.

### Construction metadata does not become the allocation security boundary

TDR-0105 supersedes TDR-0051's model of construction as ordinary class-side
method behavior. Construction products do not replace the VM's class-policy
allocation checks. A reachable callable is not thereby authorized to allocate
a singleton-managed attached class.

### Class-side state remains distinct from instance state

Singleton instance state and class-object/metaclass state remain two distinct storage planes.

The language does not collapse them merely because there is one ordinary instance.

### Reflection becomes more informative without creating another identity system

Reflection may report:

```text
isObjectAttachedClass
canonicalObject
nonInheritable
```

but those are facts about ordinary declaration/class identities.

### Artifact loading remains process-local and deterministic

A compiled object declaration reconstructs one canonical object per receiving VM rather than transporting a heap identity.

## Alternatives considered

### Desugar to `const O = C.new()`

Rejected. This does not prevent additional construction, inherited allocators, reflection, dynamic allocation, or subclass instances. It also fails to make the type itself singleton-valued.

### Reuse a pre-existing class in `object O for C`

Rejected. Existing class creation may already have admitted instances or subclasses, making the cardinality theorem impossible to establish retroactively. `for C` therefore declares the class atomically with the object.

### Permit subclasses but restrict exact-class instances to one

Rejected for `object`. It yields:

```text
exactInstances(C) = { O }
```

but not:

```text
instances(C) = { O }
```

Such a design may be useful for prototypes, exemplars, defaults, or canonical instances, but it is a different abstraction.

### Treat all object members as class-side members

Rejected. It would create a special dispatch model and erase the useful distinction between state/behavior of the canonical instance and state/behavior of its class object.

### Make `C.new()` return `O`

Rejected. `new`/constructor behavior would cease to mean construction for this class and generic construction code would silently return a cached value. The canonical object is accessed through its object binding; reflection may expose the canonical relation explicitly.

### Model object singletons as nullary `data`

Rejected. Nullary data is allocation-identity-free immutable value semantics. `object` is identity-bearing, opaque, class/metaclass-participating, and may be mutable.

### Make every singleton lazy

Rejected for the initial design. Implicit first-access laziness creates recursion, failure caching, synchronization, and observable initialization-order complexity. Eager module initialization is the simpler baseline. A future explicit lazy facility can be added independently.

### Permit generic object declarations

Rejected. The meaning would be ambiguous between one global object and one object per specialization and would require a separate singleton-family design.

### Define `C == exact(O)`

Rejected under the current exact-value model. `exact(v)` is currently constrained to static values; a one-inhabitant identity-bearing runtime class does not make its object a static value.

## Specification integration

The detailed consolidated specifications are integrated into the authoritative
`docs/specs/` corpus:

```text
docs/spec/lang/objects/class-model.md
docs/spec/lang/objects/object-declarations.md
docs/work/history/legacy-specs/vm/singleton-objects.md
```

The canonical owner-spec updates are:

```text
docs/spec/README.md                              clarify VM specification scope
docs/spec/lang/objects/source-declarations.md                 amend declaration/binding rules
docs/spec/lang/objects/bindings-and-fields.md                 amend publication/init state
docs/spec/lang/objects/classes.md                     amend lifecycle integration
docs/spec/lang/typing/type-values.md                  amend singleton class denotation
docs/spec/lang/typing/type/type.nominal.md            add non-inheritable/cardinality laws
docs/spec/lang/typing/type/type.exact.md              preserve static-value boundary
docs/spec/lang/typing/type-tests.md                   ordinary membership consequence
docs/spec/arch/data-representation/01-value-representation.md               ordinary Obj representation
docs/spec/arch/vm/execution.md               module materialization lifecycle
docs/spec/arch/vm/bytecodes.md                        state object-materialization effects and ordering
docs/spec/compiler/telosc.md           portable object recipes
```

The existing owner specifications define the ratified contract. The proposed
consolidated documents collect related detail; they do not supersede the
canonical corpus until accepted and integrated. The bytecode specification
records the required materialization effect and ordering. The exact opcode or
instruction sequence remains compiler-owned until an implementation plan
selects an encoding and the VM specification is amended; this decision requires
the invariant, not one encoding.
