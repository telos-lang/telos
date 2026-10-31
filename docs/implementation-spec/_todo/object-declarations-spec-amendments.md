# Existing Specification Amendments for `object` Declarations

**Status:** Proposed companion specification patch plan  
**Date:** 2026-10-31  
**Applies with:**
- `docs/specs/objects/class-model.md`
- `docs/specs/objects/object-declarations.md`
- `docs/specs/vm/singleton-objects.md`

---

## 1. Purpose

This document specifies the amendments required across the existing Telos specification corpus when `object` declarations are introduced.

It is **not** a new semantic owner. The three new specifications remain authoritative for the new feature:

```text
docs/specs/objects/class-model.md
    general class/metaclass/hierarchy semantics

docs/specs/objects/object-declarations.md
    source-language `object` declaration semantics

docs/specs/vm/singleton-objects.md
    VM singleton cardinality and enforcement
```

The amendments below integrate those documents into existing specification ownership without duplicating their full semantics.

The governing rule is:

> Existing specifications should be amended only where their current ownership intersects the new feature. They should reference the new owner rather than restating the entire `object` model.

---

# 2. Amendment summary

| Existing specification | Required change | Primary reason |
|---|---|---|
| `docs/specs/README.md` | **Required** | Add new files to the authoritative ownership/index map |
| `docs/specs/source-declarations.md` | **Required** | `object` becomes a declaration category and may introduce two bindings |
| `docs/specs/bindings-and-fields.md` | **Required** | Reservation, uninitialized reads, and atomic publication during object initialization |
| `docs/specs/objects/classes.md` | **Required** | Object materialization reuses ordinary instance initialization but is not ordinary construction |
| `docs/specs/objects/values.md` | **Recommended** | Clarify identity-bearing `object` singleton versus allocation-identity-free singleton representations |
| `docs/specs/objects/data-objects.md` | **Required** | Clarify nullary `data` singleton semantics versus identity-bearing `object` |
| `docs/specs/typing/type-values.md` | **Required** | Attached class remains an ordinary class type value; singleton denotation is derived |
| `docs/specs/typing/type/type.nominal.md` | **Required** | Add non-inheritable/final nominal-domain and singleton-cardinality laws |
| `docs/specs/typing/type/type.exact.md` | **Required** | Explicitly prevent singleton class cardinality from implicitly admitting `exact(O)` |
| `docs/specs/typing/type/type.static-value.md` | **Recommended** | Cross-reference identity-bearing object singletons as non-static values |
| `docs/specs/typing/type-tests.md` | **Required** | Membership in singleton attached classes uses the ordinary membership kernel |
| `docs/specs/vm/values-and-objects.md` | **Required** | Canonical objects remain ordinary heap-backed identity-bearing objects; no new immediate tag |
| `docs/specs/vm/vm-execution-model.md` | **Required** | Integrate object materialization into module/runtime initialization and failure behavior |
| `docs/specs/vm/bytecodes.md` | **Required when lowering lands** | Document whichever bytecode/semantic-recipe realization is chosen |
| `docs/specs/compiler-artifacts/telosc.md` | **Required** | Portable object/class recipe, fresh-VM materialization, no `ObjRef`/`ClassId` transport |
| `docs/specs/modules/*` or owning module-init spec | **Conditional** | Only if module initialization/publication is owned somewhere more specific than current binding/VM specs |
| `docs/specs/reflection/*` | **Conditional** | Only when canonical-object/finality reflection surfaces are exposed |

---

# 3. `docs/specs/README.md`

## Amendment type

**Required — ownership/index update**

## Required changes

Add the three new specifications to the authoritative specification map.

The object-model area should identify:

```text
objects/class-model.md
    class declarations, class objects, metaclasses, inheritance,
    hierarchy stability, subclassability, non-inheritable classes

objects/object-declarations.md
    source-language object declarations, attached class ownership,
    canonical instance semantics, initialization and typing

vm/singleton-objects.md
    runtime singleton materialization, allocation enforcement,
    finality backstop, canonical-instance state
```

The README should make the ownership split explicit:

```text
objects/classes.md
    fields/defaults/ordinary instance construction

objects/class-model.md
    class and metaclass identity/hierarchy

objects/object-declarations.md
    singleton object declaration semantics
```

## Do not

Do not describe the entire object grammar or runtime state machine in the top-level README.

The README is an ownership/index document, not the semantic owner.

---

# 4. `docs/specs/source-declarations.md`

## Amendment type

**Required — new declaration category and binding product**

## Required semantic additions

Add `object` to the set of source declaration categories.

The specification must distinguish:

```telos
object O {}
```

which introduces one lexical declaration binding:

```text
O -> canonical object
```

from:

```telos
object O for C {}
```

which introduces two lexical declaration bindings:

```text
O -> canonical object
C -> attached class object
```

Both names originate from one source declaration.

## Atomic declaration reservation

Add the rule:

> A declaration that introduces more than one module binding reserves and validates all of its binding names as one declaration operation before successful publication.

For `object O for C`, a collision on either name invalidates the whole declaration.

The following must be invalid:

```telos
let O = ...
object O for C {}
```

```telos
class C {}
object O for C {}
```

```telos
object Same for Same {}
```

## Hidden attached class

Clarify that:

```telos
object O {}
```

still has a stable attached class declaration identity, but that identity has no lexical source binding.

Therefore the declaration specification must distinguish:

```text
semantic declaration identity
```

from:

```text
source binding introduced by the declaration
```

## Top-level placement

Add `object` to module-top-level-only declaration rules.

## Modifier legality

Add an `object` row to any declaration-modifier matrix.

Initial legality:

```text
ordinary visibility/access modifiers    allowed
native                                  not introduced
foreign                                 not introduced
intrinsic                               not introduced
primitive                               not introduced
generic parameters                      not allowed
```

For `object O for C`, the object and named attached-class bindings initially share the declaration's access domain.

## Cross-reference

The file should point to:

```text
objects/object-declarations.md
```

for the semantic meaning of the attached class and canonical object.

## Do not

Do not define:

- singleton cardinality;
- VM allocation policy;
- field initialization order;
- `Meta<C>`;
- exact-object typing.

Those belong elsewhere.

---

# 5. `docs/specs/bindings-and-fields.md`

## Amendment type

**Required — initialization/publication state**

## Required additions

Object declarations need a binding lifecycle in which names can be reserved before their values become readable.

For:

```telos
object O for C {
    init {
        ...
    }
}
```

the specification must allow the declaration to reserve both bindings while they remain semantically uninitialized.

During object initialization:

```telos
self
self.class
```

are valid.

Reads through:

```telos
O
C
```

before declaration publication are uninitialized binding reads.

## Atomic publication

Add a declaration-level publication rule:

> When one declaration owns multiple bindings, successful initialization publishes the declaration coherently; ordinary source execution must not observe a successfully initialized subset of those bindings while another binding from the same declaration remains partially initialized.

This is particularly important for:

```text
O
C
```

in a named object declaration.

## Initialization failure

If object initialization fails:

```text
reserved -> initialized
```

does not occur.

The binding specification should defer module failure semantics to the module/VM execution owner but should state that a failed declaration is not considered successfully initialized.

## Reentrancy

A recursive read of `O` or `C` through the module binding during initialization remains an uninitialized-binding access.

This is separate from the VM's internal ability to access the nascent object through `self`.

## Do not

Do not make object bindings a special new binding storage category unless required by implementation.

The specification only requires their initialization/publication semantics.

---

# 6. `docs/specs/objects/classes.md`

## Amendment type

**Required — lifecycle integration**

## Current ownership to preserve

`objects/classes.md` remains the owner of:

```text
declared instance fields
field defaults
mutable/immutable field initialization
raw allocation versus normal construction
constructor initialization
parent initialization ordering
same-instance superclass initialization
```

## Add a section: Object-attached class initialization

The new section should state:

> An object-attached class uses the ordinary instance field and initialization lifecycle defined by this specification. `object` does not introduce a second field/default initialization model.

For canonical object `O` and attached class `C`:

```text
physical allocation of O
    precedes
ordinary field/default initialization of C
```

but the allocation itself is declaration-owned rather than an ordinary constructor invocation.

## Parent initialization

Explicitly state that object initialization uses the existing same-instance parent initialization rule.

For:

```telos
object O for C is B {
    init {
        super.new(args)
    }
}
```

the parent initializer acts on the same already allocated `O`.

It must not create a separate `B` instance.

## Raw allocation distinction

Add:

> The existence of a raw allocation mechanism does not imply that every class authorizes ordinary raw allocation. Object-attached classes are subject to the singleton allocation policy specified by `vm/singleton-objects.md`.

This keeps the field/construction spec consistent with the new VM invariant.

## No constructor synthesis

Clarify that the compiler may synthesize declaration-owned initialization machinery for an object with no explicit `init`, but that machinery is not an ordinary source-visible constructor.

## Cross-reference

Link to:

```text
objects/object-declarations.md
vm/singleton-objects.md
```

## Do not

Do not copy the singleton state machine into `classes.md`.

---

# 7. `docs/specs/objects/values.md`

## Amendment type

**Recommended — identity clarification**

## Required clarification

Add object declarations to the identity-bearing value examples.

The values specification should distinguish:

```text
identity-bearing canonical object singleton
```

from:

```text
allocation-identity-free singleton representation
```

The important rule is:

> A semantic domain may contain exactly one value without implying allocation identity. Conversely, an `object` declaration specifies one identity-bearing canonical object whose identity is semantically significant.

This protects the foundational value model from conflating:

```text
DataSingleton
AdtSingleton
object declaration singleton
```

## Suggested relationship text

```text
A source `object` declaration denotes one identity-bearing ordinary object per VM.
Its singleton cardinality is a property of its declaration and attached nominal
class, not a consequence of an immediate singleton representation.
```

## Do not

Do not define object grammar, class finality, or runtime allocation here.

---

# 8. `docs/specs/objects/data-objects.md`

## Amendment type

**Required — semantic boundary**

## Required addition

Add a dedicated comparison subsection such as:

```markdown
## Relationship to `object` declarations
```

It should state:

> A nullary `data` declaration and an `object` declaration may both yield a domain with one semantic value, but they do not have the same identity or representation semantics.

### Nullary `data`

A nullary data value is:

```text
transparent
shallowly immutable
allocation-identity-free
representation-flexible
non-inheritable
```

The runtime may share, inline, rematerialize, or otherwise optimize its representation while preserving value semantics.

### `object`

An object declaration is:

```text
identity-bearing
opaque ordinary object state
possibly mutable
attached to an ordinary class/metaclass
one canonical runtime object per VM
non-inheritable through its attached class
```

## Required rule

Do not define `object` as a special case of nullary `data`, and do not implement nullary data through the identity-bearing singleton-object contract.

## Cross-reference

Link to:

```text
objects/object-declarations.md
```

---

# 9. `docs/specs/typing/type-values.md`

## Amendment type

**Required — attached class type-value semantics**

## Required additions

Add a subsection for object-attached classes.

For:

```telos
object O for C {}
```

`C` remains an ordinary class object/type value.

The general class-object rule remains:

```text
denote(C) = instances(C)
```

The object declaration establishes:

```text
exactClassInstances(C) = { O }
subclasses(C) = ∅
```

therefore:

```text
instances(C) = { O }
```

The singleton-valued denotation is a consequence of existing class type-value semantics plus object cardinality/finality.

## `Meta<C>`

Add the derived consequence:

```text
inhabitants(Meta<C>) = { C }
```

for a non-inheritable attached class `C`, assuming `Meta<C>` denotes class objects for `C` and its subclasses under the existing type-value rules.

This is extensional cardinality, not a new metatype constructor.

## Hidden attached classes

For:

```telos
object O {}
```

the hidden attached class still has a precise runtime type-value identity.

The absence of a lexical class binding does not weaken semantic typing.

## Do not

Do not add:

```text
SingletonType
ObjectSingletonType
SingletonMeta
```

No new type-value representation is required.

---

# 10. `docs/specs/typing/type/type.nominal.md`

## Amendment type

**Required — formal nominal laws**

This file should become the formal registry owner of non-inheritable nominal classes and singleton nominal cardinality.

## Existing deferral to close

If the file currently defers "sealed/final nominal domains" or equivalent, narrow or close that deferral.

The new language feature requires one precise case:

```text
nonInheritable(C)
```

means no proper nominal descendant may exist.

## Required laws

Use the next available registry identifiers at implementation time.

Conceptually add laws equivalent to:

```telos
NonInheritableNominalHasNoNominalDescendants<C> {
    nonInheritable(C)
    implies
    not exists D where D != C and nominalDescendant(D, C)
}
```

```telos
ObjectSingletonInhabitsAttachedClass<O, C> {
    singletonObject(O, C)
    implies
    O in C
}
```

```telos
ObjectSingletonClassHasOneInhabitant<O, C> {
    singletonObject(O, C)
    and nonInheritable(C)
    implies
    inhabitants(C) == {O}
}
```

```telos
ObjectSingletonClassCanonicalInhabitant<O, C, X> {
    singletonObject(O, C)
    and X in C
    implies
    X === O
}
```

## Required distinction

The formal registry should preserve:

```text
non-inheritable nominal type
```

as distinct from:

```text
sealed family
closed declaration
exact value type
```

## Cross-reference

Reference:

```text
objects/class-model.md
objects/object-declarations.md
```

as prose owners.

---

# 11. `docs/specs/typing/type/type.exact.md`

## Amendment type

**Required — explicit non-implication**

## Required addition

Add a section clarifying that singleton nominal cardinality does not automatically make the inhabitant eligible for `exact(v)`.

Given the current exact-type rule:

```text
wellFormed(exact(v)) iff staticValue(v)
```

an identity-bearing object declaration instance remains outside `exact(v)` unless the static-value specification is separately amended.

For:

```telos
object O for C {}
```

both may be true:

```text
inhabitants(C) = { O }
```

and:

```text
not wellFormed(exact(O))
```

under the current model.

## Required rationale

Cardinality and static-value eligibility are different axes:

```text
one inhabitant
    does not imply
portable/static value identity
```

A runtime `ObjRef` must never become exact-type identity merely because only one object exists.

## Future compatibility note

A future declaration-backed exact-object feature may be introduced, but it must use stable semantic declaration identity and explicitly amend the exact/static-value specifications.

## Do not

Do not normalize:

```text
C == exact(O)
```

under the current specification.

---

# 12. `docs/specs/typing/type/type.static-value.md`

## Amendment type

**Recommended — explicit cross-reference**

## Required clarification

Add object declaration instances to the examples of identity-bearing values that are not static values under the current rules.

For example:

```text
ordinary class instances
object-declaration canonical instances
mutable collections
escaping closures
```

remain outside the static-value universe unless another specification explicitly admits them.

The canonical status of an object declaration does not change this.

## Cross-reference

Point to:

```text
type.exact.md
objects/object-declarations.md
```

---

# 13. `docs/specs/typing/type-tests.md`

## Amendment type

**Required — membership consequence**

## Required addition

Add a subsection establishing that singleton attached class tests use the same membership kernel as ordinary class types.

For:

```telos
object O for C {}
```

the expression:

```telos
x is C
```

uses ordinary runtime type-value membership.

No identity-specific test form is introduced.

Because:

```text
instances(C) = { O }
```

the result has the derived property:

```text
x is C
    iff
x === O
```

subject to the existing semantics of `is` and identity.

## Important ownership rule

The membership kernel remains generic.

It need not have a dedicated:

```text
SingletonObjectTestPlan
```

merely to recognize `C`.

An optimization may reduce a known final singleton class test to identity comparison, but the semantic rule remains ordinary class membership.

## Flow refinement

If the type-test specification owns flow narrowing, it should state that successful membership refines to `C`, not to a newly invented exact-object type.

---

# 14. `docs/specs/vm/values-and-objects.md`

## Amendment type

**Required — runtime representation integration**

## Required addition

Add source `object` canonical instances to the heap-backed identity-bearing object categories.

The current VM model should state:

```text
object declaration canonical instance
    -> ordinary Obj-backed class instance
```

unless/until an equivalent identity-preserving representation is specified.

## No new `ValueTag`

Add an explicit rule:

> Singleton cardinality alone does not justify a dedicated immediate `ValueTag`.

Do not introduce:

```text
ObjectSingleton
```

merely because the attached class has one inhabitant.

## Distinguish existing singleton tags

Clarify that:

```text
AdtSingleton
DataSingleton
```

represent allocation-identity-free/specialized value categories and do not define source `object` semantics.

## Runtime class mapping

The canonical object must report the ordinary attached class as its runtime class through the existing class mapping machinery.

## GC note

Reference `vm/singleton-objects.md` for the canonical class-to-object tracing edge.

---

# 15. `docs/specs/vm/vm-execution-model.md`

## Amendment type

**Required — initialization/execution integration**

## Required additions

Add object materialization to the runtime/module initialization responsibilities.

The execution model should state that module initialization may include declaration-owned object initialization that:

```text
establishes the attached class
allocates the canonical object through privileged runtime authority
runs ordinary guest/native initialization code
publishes module bindings only after success
```

## Execution frames

Object initialization executes through the ordinary VM execution machinery.

No special call-stack universe is introduced.

If the initializer invokes Telos code, it uses ordinary:

```text
CallFrame
value stack
control stack
raise/unwind
GC safepoints
```

subject to singleton lifecycle state owned by `vm/singleton-objects.md`.

## Failure

An exception/error escaping object initialization causes module/declaration initialization failure.

The VM execution model should defer the singleton-state consequence to `singleton-objects.md`, but must not imply that normal execution continues with a partially initialized binding.

## Reentrancy

Nested execution during object initialization may re-enter module/object references.

The VM execution model must preserve ordinary execution correctness while the singleton lifecycle remains `Initializing(O)`.

---

# 16. `docs/specs/vm/bytecodes.md`

## Amendment type

**Required once implementation lowering is selected**

## Rule

Do not add speculative bytecodes to the normative VM spec before implementation chooses the lowering.

The final implementation may use:

```text
dedicated object materialization bytecode(s)
```

or:

```text
existing class/materialization instructions plus executable semantic recipes
```

Either design must satisfy `vm/singleton-objects.md`.

## If a dedicated bytecode is introduced

The bytecode spec must define:

```text
stack inputs
stack outputs
class/object identity operands
failure behavior
singleton-state preconditions
artifact encoding
validator requirements
same-instance initialization interaction
```

## Existing `NewInstance`

If `NewInstance` remains the fresh-allocation/same-instance construction primitive, amend its row to state:

```text
class operand with SingletonManaged policy
    -> allocation error

existing canonical instance operand used for parent initialization
    -> preserves the same instance
```

## Do not

Do not document raw numeric opcode values until the landing selects the next free slot under the repository's opcode/schema rules.

---

# 17. `docs/specs/compiler-artifacts/telosc.md`

## Amendment type

**Required — portable declaration/runtime recipe**

## Required portable information

The artifact must be able to represent:

```text
object declaration stable identity
attached class stable identity
optional source-visible attached-class binding
superclass identity
allocation policy = SingletonManaged
subclass policy = Final/non-inheritable
field/layout recipe
instance behavior recipe
class-side behavior recipe
object initializer recipe
module binding/publication relationship
```

The precise wire layout is implementation-owned by this specification.

## Forbidden portable state

The artifact must not encode as stable semantic identity:

```text
ObjRef
ClassId
heap address
GC generation
live singleton runtime state
process-local object pointer
```

## Fresh-VM rule

Loading the same artifact into independent VMs produces independent runtime object/class handles while preserving declaration identity correspondence.

Each receiving VM materializes its own canonical object exactly once.

## Validation rules

Artifact validation must reject at least:

```text
multiple object declarations claiming the same attached class
multiple canonical materialization recipes for one class
SingletonManaged class without Final/non-inheritable policy
subclass of Final/non-inheritable singleton class
object/class identity mismatch
initializer targeting the wrong attached class
portable runtime handle leakage
duplicate materialization claim
```

## Relocation

Relocation must update all stable semantic references to the receiving VM's class/object identities before executable materialization.

## Cross-reference

Reference:

```text
objects/object-declarations.md
vm/singleton-objects.md
objects/class-model.md
```

---

# 18. Module initialization specification, if separately owned

## Amendment type

**Conditional**

If a dedicated module initialization specification exists or is introduced, it should own the module-level ordering relationship:

```text
declaration reservation
dependency/module readiness
class establishment
object initialization
binding publication
module ready
```

It should incorporate the object rule:

> A module containing an object declaration does not reach its successfully initialized state until each eager object declaration required by that initialization path has completed.

If this ownership remains split between `bindings-and-fields.md` and `vm-execution-model.md`, do not create a redundant module-only object specification.

---

# 19. Reflection specifications

## Amendment type

**Conditional — only when runtime API is exposed**

If reflection exposes singleton metadata, amend the reflection owner rather than `object-declarations.md` with API-level rules.

Potential observable facts include:

```text
isNonInheritable(C)
isObjectAttachedClass(C)
canonicalObject(C) -> O
```

If `canonicalObject(C)` exists:

```text
it returns the existing object
it never allocates
```

Do not overload an existing type-form `constructor` concept to mean canonical object lookup.

---

# 20. Diagnostics specification/catalog

## Amendment type

**Required if diagnostics have a normative catalog**

Add codes or categories for at least:

```text
object.already_defined
object.class_name_already_defined
object.same_binding_name
object.nested_declaration
object.generic_declaration
object.duplicate_init
object.constructor_forbidden
object.invalid_superclass
object.parent_init_required
class.non_inheritable_superclass
runtime.singleton_allocation
runtime.singleton_initialization_cycle
artifact.singleton_invariant
```

Exact naming should follow the repository's existing diagnostic taxonomy.

The source diagnostic should point to the relevant declaration spans and, for name conflicts, the prior declaration site where supported.

---

# 21. Specifications that should not become new files

Do **not** create the following solely for `object`:

```text
docs/specs/objects/singleton-types.md
docs/specs/objects/object-initialization.md
docs/specs/typing/type/type.singleton-object.md
docs/specs/typing/singletons.md
docs/specs/compiler-artifacts/singletons.md
docs/specs/vm/object-class.md
```

Their responsibilities already have owners:

| Concern | Owner |
|---|---|
| General class/metaclass hierarchy | `objects/class-model.md` |
| Object source semantics | `objects/object-declarations.md` |
| Field/default initialization | `objects/classes.md` |
| Nominal cardinality | `typing/type/type.nominal.md` |
| Exact-value eligibility | `typing/type/type.exact.md` |
| Static-value eligibility | `typing/type/type.static-value.md` |
| Runtime class type values | `typing/type-values.md` |
| Membership | `typing/type-tests.md` |
| Runtime singleton enforcement | `vm/singleton-objects.md` |
| Runtime object representation | `vm/values-and-objects.md` |
| Bytecode realization | `vm/bytecodes.md` |
| Portable representation | `compiler-artifacts/telosc.md` |

---

# 22. Normative ownership matrix after amendments

After these patches, ownership should be unambiguous.

| Question | Normative owner |
|---|---|
| What is a class? | `objects/class-model.md` |
| What is a metaclass? | `objects/class-model.md` |
| How does class inheritance work? | `objects/class-model.md` |
| What does non-inheritable mean? | `objects/class-model.md` + formal laws in `type.nominal.md` |
| What syntax declares an object singleton? | `objects/object-declarations.md` |
| What does `for C` mean? | `objects/object-declarations.md` |
| What does `is B` mean on an object? | `objects/object-declarations.md` + `objects/class-model.md` |
| How many instances may the attached class have? | `objects/object-declarations.md` |
| How is that invariant enforced? | `vm/singleton-objects.md` |
| How are fields/defaults initialized? | `objects/classes.md` |
| How are object bindings published? | `bindings-and-fields.md` + `objects/object-declarations.md` |
| What is the type of `O`? | `objects/object-declarations.md` |
| What does class object `C` denote? | `typing/type-values.md` |
| What formal nominal laws follow? | `typing/type/type.nominal.md` |
| Is `exact(O)` valid? | `typing/type/type.exact.md` + `type.static-value.md` |
| How does `x is C` work? | `typing/type-tests.md` |
| How is `O` represented physically? | `vm/values-and-objects.md` |
| How is singleton allocation blocked? | `vm/singleton-objects.md` |
| How does bytecode realize it? | `vm/bytecodes.md` |
| How is it persisted in `.telosc`? | `compiler-artifacts/telosc.md` |
| How does nullary `data` differ? | `objects/data-objects.md` |

---

# 23. Recommended patch order

Apply specification changes in this order:

```text
1. docs/specs/objects/class-model.md
2. docs/specs/objects/object-declarations.md
3. docs/specs/vm/singleton-objects.md

4. docs/specs/README.md
5. docs/specs/source-declarations.md
6. docs/specs/bindings-and-fields.md
7. docs/specs/objects/classes.md
8. docs/specs/objects/values.md
9. docs/specs/objects/data-objects.md

10. docs/specs/typing/type-values.md
11. docs/specs/typing/type/type.nominal.md
12. docs/specs/typing/type/type.exact.md
13. docs/specs/typing/type/type.static-value.md
14. docs/specs/typing/type-tests.md

15. docs/specs/vm/values-and-objects.md
16. docs/specs/vm/vm-execution-model.md
17. docs/specs/compiler-artifacts/telosc.md
18. docs/specs/vm/bytecodes.md once lowering is fixed

19. diagnostics/reflection/module-specific owners as applicable
```

The first three establish ownership. The remaining amendments should reference those owners rather than independently redefining `object`.

---

# 24. Consistency audit after patching

Search the specification corpus for statements that could contradict the new model.

At minimum audit occurrences of:

```text
"class"
"metaclass"
"every class"
"all classes"
"subclass"
"sealed"
"final"
"non-inheritable"
"raw allocation"
"new_"
"NewInstance"
"constructor"
"module top-level"
"binding"
"exact("
"static value"
"singleton"
"DataSingleton"
"AdtSingleton"
"Meta<"
"instances("
"type value"
```

The final specification corpus must make the following propositions simultaneously clear:

```text
1. An object-attached class is an ordinary class with an ordinary metaclass.

2. The attached class may inherit from an ordinary superclass.

3. The attached class itself is non-inheritable.

4. The attached class has exactly one nominal inhabitant because:
       exact-class instance count = one
       and
       subclass count = zero.

5. Object member dispatch is ordinary class dispatch.

6. Class-side object members use the ordinary metaclass/class-side model.

7. Object fields/defaults use ordinary class field initialization.

8. Object materialization is declaration-owned, not ordinary construction.

9. Ordinary raw allocation of the attached class is forbidden centrally.

10. Constructor prohibition is not the cardinality enforcement mechanism.

11. `object O for C` introduces two bindings atomically.

12. `object O` still has a precise hidden attached nominal class.

13. Class object `C` remains an ordinary runtime type value.

14. `x is C` uses the one existing membership kernel.

15. Singleton nominal cardinality does not make `exact(O)` valid under the
    current static-value rules.

16. Nullary `data` singleton semantics remain allocation-identity-free and
    distinct from identity-bearing `object`.

17. The runtime does not need a dedicated ObjectSingleton value tag.

18. Artifacts carry stable declaration recipes, not live object/class handles.

19. Every VM materializes its own canonical object.

20. No source, reflection, native, bytecode, or artifact path can create a
    second exact-class instance or a subclass of the attached class.
```

If any amended specification implies the opposite, the specification integration is incomplete.

---

# 25. Completion criterion

The specification patch is complete when:

```text
- the three new specs are indexed and cross-linked;
- all declaration/binding ownership recognizes `object`;
- class initialization explicitly includes object-attached classes;
- nominal typing contains finality/cardinality laws;
- exact/static-value specs preserve the existing identity-bearing boundary;
- type-value and membership specs require no singleton-specific type machinery;
- VM representation keeps canonical objects ordinary identity-bearing objects;
- runtime execution and allocation specs make the singleton invariant unbypassable;
- `.telosc` can represent and validate object declarations without persisting
  runtime handles;
- no existing spec claims semantics that contradict the new object model.
```

This companion file should remain a patch/implementation aid. After the amendments land, normative meaning resides in the amended specification corpus itself.
