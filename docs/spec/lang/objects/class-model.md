# Telos Language Specification — Class Model

- **Status:** Normative
- **Semantic ownership:** class declarations, class objects, metaclasses, inheritance, hierarchy stability, subclassability, and non-inheritable classes
- **Primary decisions:** TDR-0002, TDR-0035, TDR-0053, TDR-0054, TDR-0074, TDR-0101, TDR-0104, TDR-0110

---

## 1. Scope

This specification defines the semantic class model of Telos.

It owns:

- class declarations as nominal type declarations;
- class objects as runtime values;
- metaclasses;
- the parallel metaclass hierarchy;
- single inheritance;
- superclass identity and hierarchy stability;
- declaration closure;
- subclassability and non-inheritable classes;
- the relationship between exact runtime class and nominal class membership;
- the distinction between class identity, class-object identity, source bindings, and presentation names.

This specification does **not** define:

- instance field syntax, defaults, immutable-field completion, or constructor initialization — see [Class Instance Fields and Construction](../objects/classes.md);
- foundational value/object identity — see [Values](../objects/values.md);
- selector identity or method dispatch — see [Typed Dispatch](../dispatch/typed-dispatch.md);
- source declaration access modifiers — see [Source Declarations](source-declarations.md);
- runtime type-value protocol and `Meta<C>` — see [Type Values](../typing/type-values.md);
- physical VM class/object representation — see [VM Values and Objects](../../arch/data-representation/01-value-representation.md);
- singleton `object` declarations — see [Object Declarations](object-declarations.md);
- the `Any` / `Object` / `Value` / `Data` / `SumData` root strata — see [Class Tower](class-tower.md).

The class model is semantic. A conforming implementation may use different internal data structures so long as the relationships defined here remain observationally equivalent.

---

## 2. Normative language

The terms **MUST**, **MUST NOT**, **REQUIRED**, **SHOULD**, **SHOULD NOT**, and **MAY** express normative requirements.

The following notation is used throughout:

```text
class(x)              exact runtime class object of value x
superclass(C)         direct superclass of class object C, if any
metaclass(C)          class(C), written in Telos as C.class
decl(C)               stable nominal declaration identity represented by C
instances(C)          proper nominal type denoted by class object C
descendant(D, C)      D is C or a transitive subclass of C
strictDescendant(D,C) D is a proper subclass of C
subclassable(C)       C is permitted to be used as a superclass
nonInheritable(C)     C is forbidden as a superclass
```

Where source examples use `C.class`, that expression denotes the ordinary runtime class of the class object `C`.

---

# Part I — Classes and class objects

## 3. A class declaration introduces nominal identity

A source declaration:

```telos
class Point {
    ...
}
```

introduces a distinct nominal class declaration.

Nominal class identity is declaration identity. It is not determined by:

- class name text alone;
- structural member equality;
- superclass equality;
- source range;
- runtime `ClassId`;
- heap address;
- reflection descriptor address;
- import order.

Two class declarations with equal bodies remain distinct nominal classes unless another specification explicitly defines them as the same declaration.

```telos
class A {}
class B {}
```

implies:

```text
decl(A) != decl(B)
A != B
```

> **Nominal identity invariant**
>
> A class's semantic type identity originates from its stable declaration identity.

---

## 4. A class object is a runtime object

Every class declaration has a runtime class object.

For:

```telos
class Point {}
```

the expression:

```telos
Point
```

in value position denotes the class object associated with the `Point` declaration.

The class object is itself an ordinary runtime object participating in the Telos object model.

It may therefore:

- receive messages;
- have a class;
- participate in reflection;
- be passed as a value;
- serve as a runtime type value where the typing specification permits.

A class declaration and its runtime class object are related but are not the same identity domain.

```text
class declaration identity
    ≠
runtime allocation identity of the class object
```

The runtime class object reifies the declaration's nominal class identity.

---

## 5. Class names are bindings, not semantic identity

A source class name is a module binding for the class object.

For:

```telos
class Point {}
```

the module binding `Point` refers to the runtime class object associated with the declaration.

The source binding is not itself the nominal type identity.

Consequently:

- REPL shadowing may bind a later `Point` name to a new class object and declaration;
- previously created objects retain their original class identity;
- class identity does not mutate because a source name is rebound;
- artifact relocation may reconstruct a fresh runtime class object while preserving the same stable declaration identity.

The relationship between declaration bindings and access domains is specified by [Source Declarations](source-declarations.md).

---

# Part II — Exact runtime class and nominal membership

## 6. Every identity-bearing class instance has one exact runtime class

For an ordinary identity-bearing class instance `x`, `class(x)` denotes the unique runtime class object that directly classifies that instance.

If:

```telos
class Animal {}
class Dog is Animal {}

let d = Dog()
```

then:

```text
class(d) = Dog
```

not `Animal`.

`Animal` remains a nominal supertype of `d` through class ancestry.

The exact runtime class relation is therefore distinct from nominal membership.

---

## 7. Class objects denote instances of their class and subclasses

A class object is also a runtime type value under [Type Values](../typing/type-values.md).

For a class object `C`, its denotation is:

```text
instances(C)
```

where:

```text
x ∈ instances(C)
    iff
descendant(class(x), C)
```

Thus:

```telos
class Animal {}
class Dog is Animal {}

let d = Dog()
```

establishes:

```text
d ∈ instances(Dog)
d ∈ instances(Animal)
```

The class object `Animal` does not denote only exact `Animal` instances; it denotes the nominal class domain including subclass instances.

This rule is fundamental to the meaning of class subtyping and to `Meta<C>`.

---

## 8. Exact-class membership is not ordinary class membership

The language model distinguishes:

```text
class(x) = C
```

from:

```text
x ∈ instances(C)
```

The first means `C` is the exact runtime class.

The second permits any subclass of `C`.

For an inheritable class:

```text
class(x) = C
    ⇒
x ∈ instances(C)
```

but the converse does not generally hold.

A specialized specification may establish that a particular class is non-inheritable, in which case the two relations coincide for that class.

---

# Part III — Metaclasses

## 9. Every class object has a metaclass

Because class objects are ordinary objects, every class object itself has a class.

For class object `C`:

```text
C.class
```

is its metaclass.

Conceptually:

```text
instance x
    class(x) = C

class object C
    class(C) = C.class
```

There is no semantic category in which a class object exists outside the class system.

---

## 10. The metaclass hierarchy is parallel to the instance hierarchy

Telos obeys the parallel metaclass rule:

```text
(C.class).superclass
    ==
(C.superclass).class
```

whenever `C` has a superclass.

For:

```telos
class Animal {}
class Dog is Animal {}
```

the class hierarchy is:

```text
Dog
  ↓
Animal
  ↓
Object
```

and the class-side/metaclass hierarchy is:

```text
Dog.class
  ↓
Animal.class
  ↓
Object.class
  ↓
Class
```

subject to the kernel closure rules of the Universe class tower.

This parallel rule is normative.

> **Parallel-tower invariant**
>
> Class-side inheritance follows the same nominal superclass chain one metaclass level above the instance hierarchy.

---

## 11. Class-side behavior uses the metaclass hierarchy

Class-side behavior does not require a separate static dispatch system.

A source member with a `Self.` declaration head is associated with the class object's ordinary class/metaclass side.

Inherited class-side behavior therefore follows the parallel metaclass chain.

For:

```telos
class Base {
    Self.kind -> Symbol = #base
}

class Child is Base {}
```

a class-side lookup beginning from `Child` may inherit behavior from `Base` according to ordinary dispatch over:

```text
Child.class -> Base.class -> ...
```

Selector lookup itself is owned by [Dispatch](../dispatch/route-sets.md).

---

## 12. Class-side state is distinct from instance state

The existence of one class object for a class does not collapse class-side state into ordinary instance state.

For class `C`, the language distinguishes:

```text
state of an instance x where class(x) = C
```

from:

```text
state associated with the class object C / its metaclass placement
```

The same distinction remains meaningful even for a class that has exactly one ordinary instance.

---

# Part IV — Inheritance

## 13. Telos uses single nominal class inheritance

A class has at most one direct superclass.

The canonical source form is:

```telos
class Dog is Animal {
    ...
}
```

The clause:

```telos
is Animal
```

establishes:

```text
superclass(Dog) = Animal
```

and the nominal subtype edge:

```text
Dog <: Animal
```

Class inheritance is distinct from:

- trait conformance;
- `impl` declarations;
- structural compatibility;
- generic constraints.

Those mechanisms do not create additional class superclasses.

---

## 14. The superclass relation is transitive

If:

```text
superclass(B) = A
superclass(C) = B
```

then:

```text
C <: B
C <: A
```

and instances of `C` inhabit all three nominal class domains:

```text
instances(C) <: instances(B) <: instances(A)
```

The runtime ancestry relation must agree with semantic nominal subtyping for valid class declarations.

---

## 15. Superclass identity is fixed after class establishment

Once a class declaration has been established, its superclass relationship is immutable.

A program cannot mutate:

```text
superclass(C)
```

to point at a different class.

An implementation may allocate and wire class objects in multiple internal steps during bootstrap or declaration materialization, but no successfully established class may later be reparented as an ordinary language operation.

> **Hierarchy-stability invariant**
>
> A class's established superclass identity does not change during its semantic lifetime.

---

## 16. Class declarations are closed

A class declaration is defined once by its owning declaration.

Source code cannot reopen an existing class declaration by repeating:

```telos
class C {
    ...
}
```

in order to mutate its existing member table or layout.

A later REPL declaration with the same source spelling creates a fresh declaration/class identity and shadows the previous binding according to the REPL model; it does not reopen the old class.

Closed declaration semantics are independent from subclassability.

A class may be:

```text
closed and subclassable
closed and non-inheritable
```

These are separate properties.

---

# Part V — Subclassability

## 17. Subclassability is opt-in

An ordinary class declaration is non-inheritable unless it carries the class-only
`base` modifier:

```telos
class LocalValue {}                 // cannot be used as a superclass
base class ExtensibleValue {}        // may be used as a superclass
sealed base class ModuleValue {}    // direct subclasses must be in this module
```

`base` makes the class eligible to be selected as a direct superclass. Without
`base`, the declaration is non-inheritable:

```text
class C without base  ⇒ nonInheritable(C)
class C with base     ⇒ subclassable(C)
```

This policy belongs to the class declaration identity. It is not inferred from
the presence of a constructor, the class's implementation origin, whether the
class is abstract, or whether its declaration is closed against reopening.
TDR-0053's closed declaration rule and this subclassability rule are separate.

Every operation that establishes a direct superclass edge MUST check the
superclass's policy before publishing the new class. The source checker,
bootstrap, runtime class creation, and executable-artifact loading MUST agree
on the same policy. A source diagnostic alone is not authority to create an
otherwise forbidden runtime class.

Under the parallel metaclass rule ([TDR-0002](../../../decisions/accepted/0002-metaclass-tower-parallel-rule.md)), a generated metaclass carries the same `base` and `sealed` policy as its source class so the corresponding class-side edge can be established consistently. The source class's `abstract` policy is not copied to its metaclass.

---

## 18. Non-inheritable classes have no subclasses

If:

```text
nonInheritable(C)
```

then no distinct nominal class `D` may have `C` as a direct or transitive superclass.

Formally:

```text
nonInheritable(C)
    ⇒
¬∃D. strictDescendant(D, C)
```

A declaration that attempts:

```telos
class D is C {}
```

must be rejected when `C` is non-inheritable.

This rule applies independently of module boundaries or source origin.

A runtime or artifact path that creates classes must preserve the same invariant; the source checker is not permission to construct an invalid class graph elsewhere.

---

## 19. Non-inheritable is stronger than sealed

This specification uses **non-inheritable** to mean:

```text
no subclass may exist
```

This is intentionally stronger than a sealed-family concept in which subclasses may exist but are constrained to a known set or ownership scope.

Accordingly:

```text
nonInheritable(C)
```

does not mean merely:

```text
the compiler currently knows all subclasses of C
```

It means:

```text
the set of proper subclasses of C is empty
```

Data object types and object-attached singleton classes may use this property
under their owning specifications.

## 19.1. Abstract classes

The declaration modifier `abstract` marks a class as non-instantiable and
eligible to declare or leave unresolved abstract member requirements.
`abstract` is valid only with `base`:

```telos
abstract base class Number is Value {}
abstract base class Cursor<T> protected() {
  private mut done: Bool = false
  protected pull() -> Option<T>
}
```

`abstract` without `base` is invalid (`modifier.abstract_requires_base`).
`abstract` does not silently imply `base`; writing `abstract base` preserves
the uniform rule that every subclassable class explicitly carries `base`.
Static-only utility classes and uninhabited phantom classes do not use
`abstract`; they are expressed as constructorless non-`base` classes
([Class Instance Fields and Construction](classes.md)).

Explicit abstractness applies even when the class has no unresolved abstract
members, and does not propagate to subclasses. An `abstract base` class may be
extended wherever its `sealed` module restriction and constructor visibility
permit.

Concrete classes (`class`, `base class`, `sealed base class`) and `object`
declarations MUST discharge every own and inherited abstract member requirement
(after privileged attribute-provider staging). A concrete declaration with any
unresolved bodyless ordinary requirement is rejected at its declaration site
(`class.abstract_members_unresolved`). There are no implicitly abstract
concrete classes.

An `abstract base` subclass may introduce new abstract requirements or
redeclare an already-abstract inherited requirement with a compatible
signature, but MUST NOT un-implement (re-abstract) an inherited concrete
member (`class.cannot_reabstract_concrete_member`).

`Object`-stratum `abstract base` classes may declare instance state and
`super(...)`-only constructors with explicit restricted visibility (`protected`,
`module`, `package`, or `internal`; unannotated `Public` and `private` are
rejected with `class.abstract_constructor_visibility`). Base-class methods
that invoke `protected` hooks dispatch dynamically to concrete subclass
overrides using the subclass's own generic owner bindings and conformance
evidence ([Class Instance Fields and Construction](classes.md#template-method-and-protected-override-dispatch)).
`Value`/`Data`-stratum `abstract base` classes remain strictly stateless and
constructorless (§27).

Direct construction of an `abstract base` class is rejected both statically
(`class.abstract_instantiation`) and at runtime (including inside the class's
own methods, subclasses, `Self(...)` evaluated on the abstract class object,
and dynamic/reflective `Meta<C>` calls).

## 19.2. Sealed classes

The class-only modifier `sealed` is valid only with `base` (and may combine
with `abstract base` as `sealed abstract base`). It restricts direct subclass
declarations to the sealed class's declaring module:

```telos
sealed base class Token protected(_ text: String) {}
class Word(***super) is Token(***super) // legal in Token's module
```

A direct subclass declared in another module is rejected. Same-module
subclasses remain legal, so `sealed base` does not mean non-inheritable. The
restriction is checked against module identity and applies only to the direct
superclass relationship represented by the subclass's `is` clause. It does not
propagate to descendants: a same-module subclass that is itself `base` may
have direct subclasses in other modules. `sealed` without `base` is invalid
(`modifier.sealed_requires_base`).

A `protected` constructor or member is valid only on a `base` (or `abstract
base`) class; declaring `protected` on a non-`base` class is rejected
(`visibility.protected_requires_base`).

---

## 20. Non-inheritable does not prohibit inheritance from a parent

A non-inheritable class may itself have a superclass.

If:

```text
superclass(C) = B
nonInheritable(C)
```

then:

```text
C <: B
```

is valid while:

```text
no D may satisfy D <: C with D != C
```

Thus non-inheritability constrains descendants, not ancestors.

---

# Part VI — Class identity and runtime type values

## 21. Class objects are ordinary runtime type values

The type-value specification owns the full protocol, but the class model establishes the class-side prerequisite:

```text
class object C
    reifies
nominal class declaration C
```

and denotes:

```text
instances(C)
```

No separate descriptor is required merely because the type is nominal and class-backed.

Generic class constructors and applied generic class identities follow the typing specifications; this document does not redefine their application model.

---

## 22. `Meta<C>` follows the class hierarchy

Under [Type Values](../typing/type-values.md), `Meta<C>` is the type of class objects whose instance domains are subtypes of `C`.

The class model supplies the ancestry evidence that makes this work.

For ordinary classes:

```text
D <: C
    ⇒
D : Meta<C>
```

where `D` is the class object of the subclass declaration.

If `C` is non-inheritable, no distinct subclass class object exists beneath it, so the `Meta<C>` slice may become extensionally singleton-valued.

That is a derived fact, not a new metaclass category.

---

# Part VII — Declaration and runtime integrity

## 23. Class creation must preserve hierarchy validity

Every operation that establishes a new class identity must validate:

```text
- the direct superclass is legal;
- the superclass is not non-inheritable;
- the resulting hierarchy remains acyclic;
- the metaclass superclass follows the parallel rule;
- declaration identity is not duplicated improperly;
- the established class is not a reopen of another declaration.
```

Whether the operation originates from:

- source compilation;
- Universe bootstrap;
- artifact loading;
- reflection;
- a future dynamic class-construction facility;

does not change the semantic invariants.

---

## 24. Presentation names are not semantic identity

An implementation may present classes using names such as:

```text
Point
Point.class
<hidden class of Scheduler>
Scheduler.class
```

for diagnostics, debugging, or reflection.

Presentation text MUST NOT be used as the authoritative semantic identity of a class.

This is especially important for:

- same-spelled classes in different modules;
- REPL shadowing;
- compiler-owned hidden classes;
- artifact relocation.

Stable declaration identity is the semantic authority.

---

# Part VIII — Cross-specification relationships

## 25. Fields and construction

[Class Instance Fields and Construction](../objects/classes.md) owns:

- field declarations;
- defaults;
- immutable initialization;
- constructor paths;
- parent initializer ordering;
- raw allocation versus normal construction.

This document owns only the class/hierarchy identity on which those rules operate.

---

## 26. Object declarations

[Object Declarations](object-declarations.md) introduces a declaration whose attached class is an ordinary class governed by this specification, with two additional facts:

```text
nonInheritable(C)
```

and:

```text
exact-class instances of C = one canonical object O
```

The object declaration specification owns the singleton cardinality and declaration lifecycle.

---

## 27. Data values and Data-stratum abstract bases

Concrete data values are nominal concrete leaves but are not ordinary
identity-bearing class-instance declarations; see
[Product and data semantics](../product/README.md).

The class tower permits one constrained user class form in the Value/Data stratum:
a state-free `abstract base class X is Data` (or another permitted abstract Data
base). Such a class has no direct instances and may contribute nominal subtype
identity, abstract requirements, and inherited behavior only. It cannot contribute
instance fields, stored properties, initialization state, mutation, or
allocation-identity semantics.

A concrete product `data` may name such an abstract Data base as its superclass.
The concrete data declaration still owns its complete structural state and remains
non-inheritable.

Their transparency, value identity, constructor semantics, representation freedom,
and the exact restrictions on Data bases are owned by the product and class-tower
specifications.

Shared use of class objects, nominal ancestry, or ordinary method inheritance does
not merge Data values with identity-bearing Object-stratum classes.

---

## 28. Traits and implementations

Traits and `impl` declarations may contribute conformance or behavior without changing:

```text
superclass(C)
```

unless another specification explicitly introduces such a relationship.

Trait conformance is not class inheritance.

---

# Part IX — Formal invariants

## 29. Core laws

For ordinary class `C` and value `x`:

```text
CLASS-EXACT
    class(x) is unique for an ordinary identity-bearing class instance x

CLASS-DENOTATION
    x ∈ instances(C)
    iff
    descendant(class(x), C)

CLASS-REFLEXIVE
    descendant(C, C)

CLASS-PARENT
    superclass(C) = B
    ⇒
    C <: B

CLASS-TRANSITIVE
    C <: B ∧ B <: A
    ⇒
    C <: A

PARALLEL-META
    superclass(C) = B
    ⇒
    superclass(C.class) = B.class

SINGLE-INHERITANCE
    each established class has at most one direct superclass

STABLE-SUPERCLASS
    an established superclass relation cannot be reassigned

CLOSED-DECLARATION
    a source declaration does not reopen an existing class identity

NON-INHERITABLE
    nonInheritable(C)
    ⇒
    ¬∃D. strictDescendant(D, C)

NAME-NOT-IDENTITY
    equal presentation/source spellings do not imply equal nominal declaration identity
```

---

## 30. Required coherence

The following subsystems must agree on class identity and ancestry:

```text
semantic nominal subtyping
runtime superclass links
runtime membership
class-object type-value denotation
reflection
artifact loading
tooling/source index
```

A divergence in which one subsystem treats `D` as a subclass of `C` and another does not is a specification violation.

---

## 31. Explicitly out of scope

This specification does not introduce:

- multiple inheritance;
- runtime superclass mutation;
- class reopening;
- a `final` modifier on class declarations; member finality is specified in [Final Members](final-members.md);
- path-dependent nested classes;
- singleton-object exact types;
- structural class identity;
- a second metaclass model for singleton objects.
