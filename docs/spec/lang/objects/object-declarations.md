# Object Declarations

- **Status:** Normative; core design ratified by TDR-0104
- **Semantic ownership:** source-language `object` declarations, attached classes, canonical instances, initialization, typing, and publication
- **Primary decision:** [TDR-0104](../../../decisions/accepted/0104-object-declarations-singleton-cardinality-is-vm-invariant.md) — accepted; object declarations pair one canonical instance with one attached non-inheritable class

---

## 1. Scope

This specification defines Telos `object` declarations.

An `object` declaration introduces:

- one distinguished identity-bearing runtime object;
- one attached ordinary nominal class;
- one ordinary metaclass for that class;
- one exact-class instance of the attached class;
- optionally, a source binding naming the attached class.

This specification owns:

- source grammar of `object`;
- declaration and binding semantics;
- named and hidden attached classes;
- superclass semantics;
- non-inheritability;
- singleton cardinality;
- object-body member placement;
- constructor prohibition;
- one-shot object initialization;
- declaration publication;
- principal typing;
- the relationship to runtime type values, class membership, data objects, exports, and REPL shadowing.

The general class/metaclass/hierarchy model is defined by [Class Model](class-model.md).

Field/default/immutable initialization rules are defined by [Class Instance Fields and Construction](../objects/classes.md).

Foundational object identity is defined by [Values](../objects/values.md).

The accepted design requirements for runtime enforcement of singleton cardinality are retained in [VM Singleton Objects](../../../work/history/legacy-specs/vm/singleton-objects.md).

This document deliberately does **not** extend the static-value universe or redefine `exact(v)`.

---

## 2. Normative language and notation

The terms **MUST**, **MUST NOT**, **REQUIRED**, **SHOULD**, **SHOULD NOT**, and **MAY** express normative requirements.

For an object declaration:

```telos
object O for C is B {
    ...
}
```

this specification uses:

```text
O                     canonical object binding/value
C                     attached nominal class
B                     direct superclass of C
class(O)              exact runtime class of O
classOf(O)             semantic attached-class identity of O
singletonClass(C)      C is an object-attached singleton class
canonicalObject(C)     canonical object owned by C
```

For the unnamed form, `classOf(O)` exists semantically even though no lexical class binding exists.

---

# Part I — Declaration grammar

## 3. Canonical syntax

The declaration grammar is:

```text
object-declaration
    := "object" ObjectName
       ["for" ClassName]
       ["is" SuperclassType]
       ObjectBody
```

The four canonical forms are:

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

When both optional clauses are present, `for` precedes `is`.

A reversed form such as:

```telos
object O is B for C {}
```

is invalid.

---

## 4. `object` is a declaration, not an expression

An object declaration introduces module declarations and runtime initialization work.

It is not:

- an object literal;
- an anonymous class expression;
- a constructor invocation;
- a namespace literal;
- a data constructor.

The source name following `object` is the name of the canonical object binding.

---

## 5. Object declarations are module-top-level declarations

In this version of the language, an object declaration is legal only at module top level.

The following are invalid:

```telos
fn f() {
    object Local {}
}
```

and:

```telos
class Outer {
    object Nested {}
}
```

This specification does not define:

- one singleton per function invocation;
- one singleton per closure environment;
- one singleton per enclosing instance;
- path-dependent nested singleton types.

Those require separate language decisions.

---

## 6. Object declarations are non-generic

Generic object declarations are invalid:

```telos
object Cache<T> {}
```

This specification defines one declaration, one attached class, and one canonical object per VM/runtime image.

It does not define a family of canonical objects parameterized by generic arguments.

An object may inherit from a legal concrete specialization:

```telos
object IntCache for IntCacheType is Cache<Int> {
    ...
}
```

provided ordinary class inheritance permits that superclass.

---

# Part II — Declaration products

## 7. Every object declaration owns an attached class

Every object declaration creates the semantic structure:

```text
object declaration O
    │
    ├── canonical object value O
    │
    └── attached nominal class C
             │
             └── metaclass C.class
```

with:

```text
class(O) = C
```

The attached class is an ordinary Telos class governed by [Class Model](class-model.md).

No singleton-specific class or metaclass species is introduced.

---

## 8. Unnamed attached class

For:

```telos
object Scheduler {
    ...
}
```

the declaration creates:

```text
source binding:
    Scheduler -> canonical object

semantic attached class:
    classOf(Scheduler)
```

The attached class has:

- stable nominal declaration identity;
- field layout;
- instance member surface;
- metaclass;
- superclass;
- type-value identity;
- reflection identity.

It has **no lexical source binding**.

The source-visible route to the runtime class object is:

```telos
Scheduler.class
```

The language does not create a source-resolvable name such as:

```text
SchedulerType
Scheduler$Class
__Scheduler
```

for the hidden class.

Diagnostic and reflection presentation MAY describe the class using text such as `Scheduler.class`, but presentation is not semantic identity.

---

## 9. Named attached class

For:

```telos
object Scheduler for SchedulerType {
    ...
}
```

the declaration creates two module bindings:

```text
Scheduler     -> canonical object
SchedulerType -> attached class object
```

and guarantees:

```telos
Scheduler.class === SchedulerType
```

The `for` clause **declares** the attached class.

It does not refer to a previously declared class.

Therefore:

```telos
class SchedulerType {}

object Scheduler for SchedulerType {}
```

is invalid because the object declaration cannot attach singleton semantics retroactively to an existing class.

---

## 10. Object and class declaration identities are distinct

The object declaration and attached class have distinct semantic identities.

Named form:

```text
object declaration identity: Scheduler
class declaration identity:  SchedulerType
```

Unnamed form:

```text
object declaration identity: Scheduler
class declaration identity:  classOf(Scheduler)
```

The attached hidden class identity must be stable across semantic analysis, artifact projection, loading, reflection, and tooling.

It must not be derived from a heap address, runtime class handle, source offset, or diagnostic display name.

---

# Part III — Bindings and namespace

## 11. The object binding is immutable

The binding introduced by:

```telos
object O {}
```

is a declaration binding.

The binding cannot be reassigned.

The object itself may still contain mutable fields.

```text
immutable declaration binding
    ≠
immutable object state
```

---

## 12. Named object declarations reserve both names atomically

For:

```telos
object O for C {}
```

both `O` and `C` participate in the module binding namespace.

Before declaration materialization begins, the implementation must establish that neither name collides with another binding in the same declaration scope.

The declaration is rejected if either name conflicts.

The implementation must not successfully publish `O` and only later discover that `C` conflicts, or vice versa.

The following is invalid:

```telos
object Same for Same {}
```

because one module binding name cannot simultaneously denote the canonical object and its class object.

The hidden class of:

```telos
object O {}
```

does not create a synthetic lexical binding and therefore reserves no second source name.

---

## 13. Access domain

An object declaration uses the ordinary declaration access/visibility system.

For the named form:

```telos
private object O for C {}
```

the initial language model assigns the same declaration access domain to both introduced bindings.

This specification does not introduce separate object-binding and attached-class visibility modifiers.

Implementation kinds such as `native`, `foreign`, `intrinsic`, or `primitive` object declarations are not introduced by this specification.

---

# Part IV — Inheritance and class model

## 14. `is` applies to the attached class

For:

```telos
object O for C is B {
    ...
}
```

the `is B` clause establishes:

```text
superclass(C) = B
C <: B
```

The object itself does not create a second inheritance relation.

The attached metaclass follows the ordinary parallel rule:

```text
superclass(C.class) = B.class
```

The same rule applies to the unnamed form using `classOf(O)`.

---

## 15. Default superclass

When no `is` clause is present, the attached class uses the ordinary default superclass rule for classes.

The object declaration does not introduce a singleton-specific root class.

---

## 16. The attached class is non-inheritable

Every object-attached class is intrinsically non-inheritable.

For:

```telos
object Root for RootType {}
```

this is invalid:

```telos
class Child is RootType {}
```

Formally:

```text
singletonClass(C)
    ⇒
nonInheritable(C)
```

and therefore:

```text
¬∃D. D != C ∧ strictDescendant(D, C)
```

This property is stronger than hierarchy sealing.

The attached class may itself inherit from an ordinary superclass.

---

# Part V — Singleton cardinality

## 17. Canonical object theorem

For every object declaration with canonical object `O` and attached class `C`:

```text
class(O) = C
```

and:

```text
∀x. class(x) = C ⇔ x === O
```

where `===` is the identity/exactness relation appropriate to an identity-bearing object.

This is the exact-class uniqueness theorem.

---

## 18. Whole nominal class cardinality

Ordinary class denotation includes instances of subclasses.

Because an object-attached class is non-inheritable:

```text
instances(C)
    =
{ x | class(x) = C }
```

and because exact-class cardinality is one:

```text
instances(C) = { O }
```

Thus the nominal class type itself has one inhabitant.

This is not merely a promise that there is one *direct* instance while subclasses may exist.

---

## 19. Scope of uniqueness

Singleton uniqueness is scoped to one Telos VM/runtime image.

Two independent VMs loading the same declaration have distinct runtime canonical object identities:

```text
VM A -> O_A
VM B -> O_B
```

Each VM separately satisfies:

```text
instances(C_A) = { O_A }
instances(C_B) = { O_B }
```

The language does not require process-global host-language static identity.

---

# Part VI — Object body semantics

## 20. Ordinary members are instance members

Members declared normally inside an object body belong to the attached class's instance side.

```telos
object Registry for RegistryType {
    mut _count: Int = 0

    increment() {
        _count = _count + 1
    }
}
```

means:

```text
_count      instance field of RegistryType
increment   instance member of RegistryType
```

Calling:

```telos
Registry.increment()
```

is ordinary instance dispatch on the canonical object.

The language does not reinterpret all object members as class-side members.

---

## 21. `Self.` preserves ordinary class-side placement

Class-side members use the same `Self.` declaration head as ordinary classes.

```telos
object Registry for RegistryType {
    Self.schemaVersion -> Int = 3
}
```

The member belongs to the ordinary class/metaclass side.

Named access:

```telos
RegistryType.schemaVersion
```

Unnamed-class access:

```telos
Registry.class.schemaVersion
```

No automatic forwarding is introduced between instance-side and class-side members.

---

## 22. Instance state and class-side state remain distinct

Even though the attached class has exactly one ordinary instance, the following remain distinct semantic storage/behavior planes:

```text
canonical object O
attached class object C
attached metaclass C.class
```

A mutable instance field of `O` is not a class-side field merely because there is only one instance.

---

## 23. Constructors are forbidden

A class initializer declaration is invalid inside an `object` declaration. Object materialization remains declaration-owned.

Example:

```telos
object Service for ServiceType {
    init Self() {
        ...
    }
}
```

is invalid.

An ordinary class-side method named `new` is permitted, but it has no construction privilege. The prohibition is on the distinct `init Self(...)` declaration category.

Constructor prohibition is a source-language rule, not the mechanism that enforces cardinality.

Inherited class-side behavior may still be discoverable through ordinary lookup; runtime allocation authority remains governed by [VM Singleton Objects](../../../work/history/legacy-specs/vm/singleton-objects.md).

---

# Part VII — Object initialization

## 24. Object materialization is declaration-owned

The canonical object is not created by an ordinary source-visible constructor call.

It is materialized by the declaration lifecycle.

Conceptually:

```text
establish attached class/metaclass
        ↓
allocate canonical object through privileged singleton path
        ↓
initialize the object
        ↓
publish declaration bindings
```

The materialization operation has no ordinary source selector and is not itself a first-class callable.

---

## 25. Optional `init` block

An object body may contain at most one contextual `init` block:

```telos
object MainService for MainServiceType is Service {
    mut _running: Bool = false

    init {
        super(configuration)
        prepare()
    }
}
```

The `init` block is declaration initialization syntax.

It is not an ordinary method.

It has:

```text
no selector
no caller-supplied parameters
no ordinary member identity
no bound-method value
no callable reflection identity
```

Within the block:

```telos
self
```

denotes the nascent canonical object.

---

## 26. `init` executes at most once per successful declaration instance

For one VM/runtime image, a successfully initialized object declaration executes its object initialization exactly once.

Re-entry during initialization must not create another object or run a second independent initialization path.

The historical runtime enforcement requirements are retained in [VM Singleton Objects](../../../work/history/legacy-specs/vm/singleton-objects.md).

---

## 27. `init` cannot replace the canonical object

The `init` block initializes the already allocated canonical object.

It cannot return or substitute another object as the declaration's canonical instance.

The identity relation:

```text
canonicalObject(C) = O
```

is fixed by materialization, not selected by user code.

---

## 28. Field defaults reuse ordinary class initialization semantics

The attached class uses the same field/default rules as ordinary classes.

A field default is evaluated according to [Class Instance Fields and Construction](../objects/classes.md).

The object declaration does not define an alternative default-evaluation model.

---

## 29. Parent initialization uses ordinary same-instance semantics

If the superclass has an initialization obligation, the object initializer uses the ordinary explicit parent-initialization mechanism defined for classes.

For example:

```telos
object Service for ServiceType is BaseService {
    init {
        super(configuration)
    }
}
```

must initialize the superclass portion of the **same canonical object**.

It must not allocate a separate `BaseService` instance.

---

## 30. Initialization order

When parent initialization is required, the logical lifecycle is:

```text
required parent initialization
        ↓
attached-class field defaults
        ↓
remaining object initializer body
        ↓
successful object publication
```

Each declaring class initializes its own fields according to the ordinary class construction specification.

---

## 31. Missing parent initialization

If the superclass requires explicit initialization arguments or another parent-initialization action that cannot be satisfied without an object `init` block, omitting the required initialization is invalid.

The compiler should diagnose this at the declaration when it can establish the obligation statically.

---

# Part VIII — Publication and failure

## 32. Bindings are not readable before successful publication

The declaration bindings are reserved before initialization but are not semantically initialized until materialization succeeds.

For:

```telos
object O for C {
    init {
        ...
    }
}
```

during initialization:

```telos
self
self.class
```

are valid references to the nascent object and class.

A read through the declaration bindings:

```telos
O
C
```

before publication is an uninitialized declaration read under the ordinary binding rules.

This preserves cycle detection and prevents observation of partially initialized module declarations.

---

## 33. Publication is atomic at the declaration level

The named form introduces one semantic declaration unit with two source bindings.

Successful publication makes the completed object/class pair available coherently.

A conforming implementation must not expose a state in which source code can observe:

```text
O initialized but C uninitialized
```

or:

```text
C published as the declaration's class binding while O remains an externally readable partially initialized declaration
```

during ordinary module evaluation.

Internal runtime handles may exist before publication.

---

## 34. Initialization failure

If class establishment, object materialization, parent initialization, field initialization, or the explicit `init` block fails:

- the canonical declaration is not successfully published;
- no second canonical instance may be created as an accidental recovery path;
- module initialization fails according to the module/runtime error model.

This specification does not require failed module initialization to be retryable.

---

## 35. Initialization is eager

Object declarations are materialized as part of ordinary module initialization.

The language does not implicitly delay materialization until first field access or first method call.

A future explicit lazy-object facility would require a separate specification.

---

# Part IX — Static typing

## 36. Principal object type

For:

```telos
object O for C {}
```

the principal typing relation is:

```text
O : C
```

For:

```telos
object O {}
```

the relation is:

```text
O : classOf(O)
```

where `classOf(O)` is a proper nominal class type with stable semantic identity.

The hidden type remains usable by the compiler even though source code cannot spell its class binding directly.

---

## 37. Hidden class precision is preserved

The unnamed form does not widen the object merely because the attached class is hidden.

The compiler may use the hidden nominal type for:

- member lookup;
- selector checking;
- type inference;
- flow reasoning;
- reflection typing;
- editor hover;
- export/import products;
- artifact identity.

A hidden source spelling is unnecessary for semantic precision.

---

## 38. `Self`

Inside instance-side members of an object declaration, `Self` follows the ordinary class model of the attached class.

Because the attached class is non-inheritable, there is no proper runtime subclass refinement beneath that class.

Class-side `Self` follows ordinary class/metaclass rules.

---

# Part X — Runtime type values

## 39. The attached class is an ordinary class type value

For named attached class `C`, the value:

```telos
C
```

is the ordinary runtime class object and type value defined by [Type Values](../typing/type-values.md).

It denotes:

```text
instances(C)
```

The singleton declaration does not introduce a separate `SingletonTypeValue`.

---

## 40. `Meta<C>` consequence

Because `C` is non-inheritable, no distinct subclass class object exists beneath it.

Under the ordinary `Meta<C>` rule, the class-object slice is therefore extensionally singleton-valued:

```text
inhabitants(Meta<C>) = { C }
```

This is a derived cardinality fact.

It does not introduce a new metatype constructor.

---

## 41. Membership uses ordinary nominal membership

For:

```telos
x is C
```

the existing membership kernel tests ordinary membership in `instances(C)`.

No singleton-specific identity-test path is introduced.

Because:

```text
instances(C) = { O }
```

a successful test implies:

```text
x === O
```

but that implication follows from class cardinality, not from redefining `is`.

---

# Part XI — Relationship to exact types

## 42. Singleton nominal cardinality does not imply `exact(O)`

The class type `C` has one inhabitant.

That fact does **not** by itself make:

```text
exact(O)
```

a well-formed exact-value type.

Current exact-value typing is restricted by the static-value admissibility rules, and ordinary identity-bearing runtime class instances are not static values merely because their class has cardinality one.

Therefore:

```text
instances(C) = { O }
```

and:

```text
wellFormed(exact(O))
```

remain separate questions.

This specification does not broaden the static-value universe.

---

## 43. Future exact-object integration

A future specification may introduce stable declaration-backed exact identity for object declarations.

If so, it must use stable semantic declaration identity rather than a process-local heap reference.

This document makes no such feature normative.

---

# Part XII — Relationship to `data`

## 44. Nullary data and object singletons are distinct

A nullary `data` value may be semantically singleton-valued without possessing allocation identity.

An `object` declaration is an identity-bearing canonical object.

The distinction is:

| Property | Nullary `data` | `object` |
|---|---|---|
| Nominal | yes | yes |
| Transparent constituent state | yes | no; ordinary object state |
| Shallowly immutable | yes | not necessarily |
| Allocation identity | not semantic | semantic identity-bearing object |
| Ordinary attached class/metaclass | runtime behavior may use class machinery, but value semantics are data-owned | yes, directly |
| User mutable fields | no | yes |
| Inheritable | no | attached class is non-inheritable |
| Canonical runtime object per VM | not required by value semantics | required |

The two features must not be implemented as aliases.

---

# Part XIII — Exports, imports, and REPL

## 45. Named bindings export independently

For:

```telos
object O for C {}
```

`O` and `C` are distinct module bindings.

A module export mechanism may export either or both names according to the ordinary export specification.

Exporting only `O` does not erase the object's runtime class; callers can still observe:

```telos
O.class
```

subject to ordinary access/reflection rules.

---

## 46. Unnamed attached classes are not export names

For:

```telos
object O {}
```

only `O` is a source export candidate by name.

The hidden attached class remains part of semantic/runtime metadata but has no independent lexical export name.

---

## 47. REPL shadowing creates a fresh pair

Redeclaring:

```telos
object O {}
```

in a later REPL cell creates a fresh:

```text
object declaration identity
attached class identity
metaclass identity
canonical object identity
```

and shadows the prior binding.

Existing references retain the earlier pair.

The REPL does not reopen the old class and does not rerun initialization on the old object.

---

# Part XIV — Reflection and tooling requirements

## 48. Source classification

Tooling should classify the canonical object binding as an object declaration.

For:

```telos
object O for C {}
```

tooling may expose two source symbols:

```text
O    Object
C    Class
```

originating from the same source declaration header.

For the unnamed form, only `O` has a lexical source symbol.

---

## 49. Hidden class navigation

A tool asked to navigate to the type/class declaration of an unnamed object's attached class should navigate to the owning `object` declaration header.

It must not invent a fake source token solely to provide navigation.

---

## 50. Completion

Completion for:

```telos
O.
```

uses the attached class instance surface.

Completion for:

```telos
O.class.
```

uses the attached class object's class-side/metaclass surface.

---

# Part XV — Diagnostics

## 51. Required diagnostic categories

An implementation must diagnose at least the following semantic failures, though exact code strings may be standardized by the diagnostics specification:

```text
object duplicate object binding
object duplicate attached-class binding
object same object/class source name
object constructor forbidden
object generic declaration forbidden
object nested declaration forbidden
object duplicate init block
object invalid superclass
object superclass initialization required
object invalid parent initialization
class attempts to inherit from non-inheritable attached class
```

Runtime-only attempts to manufacture another instance are governed by the VM specification.

---

# Part XVI — Formal laws

## 52. Core laws

For:

```telos
object O for C is B {
    ...
}
```

the following hold:

```text
OBJECT-CLASS
    class(O) = C

ATTACHED-SUPERCLASS
    superclass(C) = B

PARALLEL-META
    superclass(C.class) = B.class

NON-INHERITABLE
    nonInheritable(C)

NO-DESCENDANTS
    ¬∃D. D != C ∧ strictDescendant(D, C)

EXACT-CLASS-UNIQUE
    ∀x. class(x) = C ⇔ x === O

NOMINAL-SINGLETON
    instances(C) = { O }

OBJECT-TYPE
    O : C

NAMED-CLASS
    O.class === C

BINDING-IMMUTABLE
    O cannot be rebound by assignment

CONSTRUCTOR-FORBIDDEN
    object body cannot define a constructor

ORDINARY-MEMBERSHIP
    kernel(x, C) iff x ∈ instances(C)

EXACT-NON-IMPLICATION
    singletonClass(C) does not imply staticValue(O)
    and therefore does not imply wellFormed(exact(O))
```

For the unnamed form, replace source identifier `C` with the stable hidden class identity `classOf(O)`.

---

## 53. Required semantic coherence

The following must agree on the attached class identity:

```text
semantic type checker
runtime class object
module binding C when present
O.class
runtime type-value registry
artifact identity
reflection
LSP/source index
REPL shadowing
```

The following must agree on the canonical object relation:

```text
declaration initialization
runtime singleton state
reflection
artifact loading
membership/cardinality reasoning
```

A subsystem may cache these facts but may not derive a conflicting identity relation.

---

## 54. Explicitly out of scope

This specification does not define:

- generic object families;
- nested/path-dependent objects;
- lazy object initialization;
- attaching a singleton object to a pre-existing class;
- a general source `final` modifier;
- singleton-specific method dispatch;
- singleton-specific metaclasses;
- `new()` as canonical-object retrieval;
- exact runtime object types;
- process-global singleton identity;
- serialization syntax.
