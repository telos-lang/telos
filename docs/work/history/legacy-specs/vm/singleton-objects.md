# Telos VM Singleton Objects

> **Historical, non-authoritative migration material.** Retired on 2026-11-30; not a current implementation or semantic specification. Consult docs/spec for current owners.

- **Status:** Normative implementation-internals specification
- **Specification domain:** `docs/specs/vm/`
- **Primary decision:** [TDR-0104](../../../../decisions/accepted/0104-object-declarations-singleton-cardinality-is-vm-invariant.md) — the VM enforces singleton cardinality across allocation and class-creation paths.
- **Language owner:** [Object Declarations](../../../../spec/lang/objects/object-declarations.md)
- **Class-model owner:** [Class Model](../../../../spec/lang/objects/class-model.md)

---

## 1. Scope

This specification defines how the canonical Telos VM realizes the singleton guarantee of an `object` declaration.

The language specification establishes, for canonical object `O` and attached class `C`:

```text
class(O) = C
∀x. class(x) = C ⇔ x === O
nonInheritable(C)
instances(C) = { O }
```

This VM specification defines the runtime invariants required to make those laws unbypassable across:

- ordinary raw allocation;
- constructor execution;
- inherited constructors;
- `NewInstance`-style operations;
- superclass initialization;
- class creation;
- reflection/runtime class operations;
- native runtime helpers;
- artifact loading;
- garbage collection;
- re-entrant object initialization.

It does not redefine source syntax, typing, or object initialization meaning. Those are owned by [Object Declarations](../../../../spec/lang/objects/object-declarations.md).

This specification is intentionally stronger than “the compiler normally creates one instance.” The VM must prevent a second exact-class instance from being created through any authorized runtime path.

---

## 2. Normative language

The terms **MUST**, **MUST NOT**, **REQUIRED**, **SHOULD**, **SHOULD NOT**, and **MAY** express requirements on the canonical Telos VM.

The following notation is used:

```text
C                         object-attached singleton class
O                         canonical singleton object
rawAllocate(C)            ordinary class-instance allocation path
materializeSingleton(C)   privileged declaration-owned materialization
exactClass(x)             exact runtime class of x
subclassPolicy(C)         runtime class policy controlling subclass creation
allocationPolicy(C)       runtime class policy controlling instance allocation
singletonState(C)         runtime singleton lifecycle state
```

---

# Part I — Runtime class policies

## 3. Allocation and subclassability are independent policies

The VM must model at least two independent class-level questions:

```text
May this class be used as a superclass?
May ordinary runtime code allocate a fresh instance of this class?
```

These are not the same property.

An object-attached class requires:

```text
subclassPolicy(C) = Final
allocationPolicy(C) = SingletonManaged
```

The exact Rust enums or field layout are implementation mechanisms, but the semantic states must be explicit and unambiguous.

---

## 4. Allocation policy

The VM's class allocation policy must distinguish at least the logical categories:

```text
Ordinary
Abstract
NativeRepresentation
SingletonManaged
```

An implementation may encode additional categories.

The important invariant is that a singleton-managed class is not treated as ordinary merely because it is concrete and has an ordinary instance layout.

---

## 5. Subclass policy

The VM's subclass policy must be able to represent:

```text
subclassable
non-inheritable/final
```

and any separately supported sealed-family semantics.

A singleton-attached class is non-inheritable.

No runtime or artifact operation may establish a class whose superclass chain contains a non-inheritable class below the new class.

---

## 6. Avoid boolean-policy accretion

The VM SHOULD model class policy through explicit semantic categories rather than independent booleans such as:

```text
is_abstract
native_repr
is_singleton
is_final
```

whose combinations could admit invalid states.

This is an architectural recommendation rather than a source ABI requirement, but the resulting implementation must make impossible or reject contradictory policy combinations.

---

# Part II — Physical allocation and checked allocation

## 7. Physical allocation is not public allocation authority

The VM may maintain an internal operation that allocates instance storage for a class.

Conceptually:

```text
allocateInstanceStorageUnchecked(C) -> ObjRef
```

This operation:

- allocates physical instance storage;
- initializes VM-private slot sentinels as required;
- does not itself establish language authorization to allocate the class.

It must be private to trusted VM internals.

A general primitive, reflection API, bytecode handler, or native helper that receives an arbitrary class identity must not call this unchecked seam directly.

---

## 8. Ordinary allocation is checked

The ordinary class-instance allocation API must consult `allocationPolicy(C)` before allocating.

Conceptually:

```text
rawAllocate(C):
    match allocationPolicy(C):
        Ordinary             -> allocate storage
        Abstract             -> error
        NativeRepresentation -> error or specialized path
        SingletonManaged     -> error
```

The exact error representation is implementation-defined within the runtime error specification.

The rejection must happen before a new exact-class object is allocated.

---

## 9. Singleton rejection is pre-allocation

For singleton-managed `C`:

```text
rawAllocate(C) -> error
```

The runtime MUST NOT:

1. allocate another instance;
2. count or compare instances;
3. discover there are two;
4. reject the new object afterward.

The second object must never come into existence as a valid heap object through the ordinary allocation path.

---

## 10. One checked boundary for arbitrary class allocation

Every runtime path that can receive an arbitrary class identity and request an ordinary instance must converge on the checked allocation policy.

This includes, where present:

```text
Class::allocate / new_
NewInstance with a class operand
constructor expansion
inherited constructors
reflection allocation
dynamic class-value allocation
native helper functions receiving arbitrary ClassId
artifact-created executable operations
future generic allocation facilities
```

A subsystem must not reproduce its own partial `abstract`/`native`/`singleton` checks if a central checked allocator exists.

---

# Part III — Singleton lifecycle

## 11. Every singleton-managed class has one lifecycle state

The runtime must retain enough state to distinguish at least:

```text
NotSingleton

Unmaterialized(declaration)

Initializing {
    declaration,
    canonical_instance
}

Initialized {
    declaration,
    canonical_instance
}

Failed {
    declaration
}
```

Equivalent representations are permitted.

The state is associated with the attached class identity, not with a source name string.

---

## 12. Class establishment precedes object materialization

The attached class and metaclass must exist before the canonical object's physical storage can be allocated.

The materializer therefore has access to the completed class policies:

```text
allocationPolicy(C) = SingletonManaged
subclassPolicy(C) = Final
```

before object initialization begins.

An implementation must not create the first object while the class is still temporarily ordinary/subclassable and only mark it singleton afterward.

---

## 13. Privileged singleton materialization

Exactly one trusted VM path is authorized to create the canonical object for an unmaterialized singleton class.

Conceptually:

```text
beginSingletonMaterialization(C, declaration) -> O
```

The operation:

1. verifies `C` is `SingletonManaged`;
2. verifies `C` is in `Unmaterialized`;
3. physically allocates one instance through the private storage seam;
4. records that instance as the canonical object;
5. transitions to `Initializing(O)`;
6. returns the nascent object for initialization.

The operation is not exposed as an ordinary guest callable.

---

## 14. `Initializing(O)` is recorded before user initialization

The transition:

```text
Unmaterialized
    ->
Initializing(O)
```

must occur before:

- superclass initializer code;
- field default evaluation;
- explicit object `init`;
- user-overridable code reachable from initialization.

This is the critical re-entrancy invariant.

If initialization re-enters a path that asks to materialize the same declaration, the runtime can observe that `O` already exists and must not allocate another instance.

---

## 15. Successful completion

When object initialization completes successfully:

```text
Initializing(O)
    ->
Initialized(O)
```

The same `O` remains the canonical instance.

No replacement object may be installed.

---

## 16. Failure

If initialization fails:

```text
Initializing(O)
    ->
Failed
```

or an equivalent terminal failed module state.

The failed declaration must not respond to a subsequent accidental retry by allocating a second instance.

This specification does not require general retryable object initialization.

If a future module-retry model is introduced, it must explicitly define how failed singleton state is reset without violating cardinality.

---

## 17. Repeated materialization requests

When state is:

```text
Initialized(O)
```

a second materialization request must not allocate.

The runtime may:

- return/resolve the already initialized canonical object to trusted initialization machinery;
- reject the duplicate materialization request as an internal/artifact error;

depending on the caller contract.

Guest-visible source code has no ordinary materialization operation.

---

# Part IV — Superclass initialization

## 18. Fresh allocation and same-instance initialization are distinct

Telos class construction may use a machine operation that has two logical roles:

```text
class operand
    -> allocate a fresh instance

existing instance operand
    -> preserve that same instance while entering parent initialization
```

The singleton invariant applies differently to the two roles.

For singleton-managed class `C`:

```text
fresh allocation from class C
    -> forbidden
```

For the already materialized canonical object `O`:

```text
parent initialization of O
    -> permitted
```

provided no fresh exact-class instance is allocated.

---

## 19. Parent initialization must preserve canonical identity

When an object declaration initializes an inherited superclass portion, all parent initialization executes against the same canonical object.

The VM must preserve:

```text
self === O
```

through:

```text
derived object initialization
parent initializer
return to derived initialization
```

No parent instance may be allocated and later copied or merged into `O`.

---

## 20. `NewInstance`-style machine operation

If the VM has an instruction equivalent to `NewInstance`, its semantics for singleton classes must satisfy:

```text
NewInstance(C) where C is SingletonManaged
    -> runtime allocation error

NewInstance(O) where O is the existing canonical instance used for parent construction
    -> O
```

The exact instruction encoding is owned by [VM Bytecodes](bytecodes.md).

This specification owns only the allocation/cardinality effect.

---

# Part V — Runtime class creation and finality

## 21. Class creation must validate the superclass

Every runtime operation that establishes a class with direct superclass `S` must check the superclass policy before publishing the new class.

If:

```text
subclassPolicy(S) = Final
```

then:

```text
createClass(..., superclass = S)
```

must fail.

The check applies whether the class originates from:

- source lowering;
- Universe/bootstrap materialization;
- executable artifact loading;
- reflection;
- future dynamic class-generation facilities.

---

## 22. Finality is checked before publication

A runtime must not:

1. construct and publish `D`;
2. wire `superclass(D) = C`;
3. later notice `C` is non-inheritable.

The invalid descendant must never become an established class identity.

---

## 23. Parallel metaclass wiring remains ordinary

When a legal singleton attached class `C` inherits from ordinary class `B`, class creation wires:

```text
superclass(C) = B
superclass(C.class) = B.class
```

according to [Class Model](../../../../spec/lang/objects/class-model.md).

Singleton state does not introduce a special metaclass or alternate method lookup graph.

---

# Part VI — Runtime representation

## 24. The canonical object is an ordinary heap-backed identity-bearing object

A source `object` canonical instance is represented through the ordinary heap-backed object path for class instances.

It does not require a dedicated immediate `Value` tag.

In the current VM value model this means the surface value is ordinarily:

```text
ValueTag::Obj
    -> ObjRef
    -> Object::Instance
```

or a future representation with equivalent identity semantics.

---

## 25. Do not reuse data/ADT singleton representations

The runtime representations:

```text
AdtSingleton
DataSingleton
```

are allocation-identity-free or specialized value mechanisms with different semantic ownership.

They must not be reused as the identity model of source `object` declarations merely because all three may have one semantic value in some domain.

An `object` canonical instance must retain identity-bearing object semantics.

---

## 26. Runtime class identity remains ordinary

The canonical object reports the attached class through the ordinary `Value::class`/runtime-class relation.

No special branch may claim that the canonical object belongs to a synthetic singleton behavior class while the type system believes it belongs to the attached class.

The following must agree:

```text
exact runtime class of O
attached semantic class C
class object returned by O.class
nominal typing identity of O
```

---

# Part VII — Canonical-instance reachability and GC

## 27. The canonical relation is a GC-visible edge

If class metadata or singleton runtime state retains `O`, that reference is a live heap edge/root for tracing purposes.

The canonical object must not be reclaimed while the owning class/declaration remains live and able to produce the object binding.

---

## 28. Cycles are permitted

A common object graph is:

```text
C
  -> canonical O
O
  -> exact class C
```

This cycle is valid under tracing GC.

The collector must trace the relationship; it must not rely on acyclic ownership.

---

## 29. GC must preserve singleton state coherence

After collection:

```text
singletonState(C) = Initialized(O)
```

must still designate the same semantic/runtime object identity.

If object handles are generational or relocatable, all canonical references must be updated or preserved according to the heap's handle contract.

---

# Part VIII — Module initialization and publication

## 30. Runtime materialization may precede source-visible publication

During module initialization, the VM may internally hold:

```text
class C
canonical object O
singletonState(C) = Initializing(O)
```

before module declaration bindings become readable.

This is permitted and required for safe initialization.

The language publication semantics remain owned by [Object Declarations](../../../../spec/lang/objects/object-declarations.md).

---

## 31. Module bindings must not expose partial initialization

The VM/module runtime must cooperate with the binding subsystem so ordinary source reads cannot observe the canonical object binding as successfully initialized before object initialization completes.

A private handle to `O` used as `self` during initialization is not publication.

---

# Part IX — Reflection and dynamic runtime operations

## 32. Reflection must use checked allocation

Any reflection operation capable of requesting a fresh instance for an arbitrary class must delegate to the same allocation-policy authority as ordinary class allocation.

It must not bypass `SingletonManaged`.

---

## 33. Reflection may expose the canonical relation

A reflection facility may expose facts such as:

```text
isSingletonClass(C)
canonicalObject(C)
isNonInheritable(C)
```

when authorized by the reflection specification.

If it exposes `canonicalObject(C)`, it must return the existing `O`.

It must never allocate another object to satisfy the query.

---

## 34. Do not overload type-value constructors for singleton lookup

If the runtime type-value model exposes a concept named `constructor` for type-form construction or type reflection, that facility must not be reinterpreted as “return the singleton object.”

Singleton object lookup, if reflectively exposed, is a distinct relation.

---

# Part X — Native runtime code

## 35. Arbitrary `ClassId` allocation is privileged

Native code that accepts an arbitrary runtime class identity must use the checked allocator.

Direct physical construction such as:

```text
InstanceObject::new(class, ...)
```

is only valid in narrowly audited VM-internal code whose class identity and policy are statically known or whose caller is the privileged singleton materializer.

---

## 36. Fixed kernel classes versus arbitrary classes

A native helper that constructs an instance of one fixed, canonical kernel error class may use an internal specialized path if that class can never be singleton-managed.

A helper that receives a caller-selected `ClassId` cannot rely on such an exemption.

The implementation should prefer a central checked allocation API to minimize future policy bypasses.

---

# Part XI — Artifacts and fresh-VM materialization

## 37. Portable artifacts do not contain live singleton object identity

A portable `.telosc` artifact must not persist:

```text
ObjRef
ClassId
heap slot
GC generation
live SingletonState::Initialized pointer
```

as the portable identity of the object.

Those are process/VM-local.

---

## 38. Portable object recipe

An executable artifact must carry enough stable information to reconstruct the declaration:

```text
object declaration identity
attached class declaration identity
optional source class binding identity/name
superclass identity
allocation policy = SingletonManaged
subclass policy = Final
field/layout/behavior recipe
initializer recipe
module publication relation
```

The exact wire structure is owned by [Telosc compiler artifact](../../../../spec/compiler/telosc.md).

---

## 39. Fresh VM materialization

Loading the same artifact into two VMs produces two independent canonical object instances.

Conceptually:

```text
artifact declaration D

VM A:
    C_A
    O_A

VM B:
    C_B
    O_B
```

with stable semantic declaration correspondence but no shared heap identity.

Each VM must independently satisfy the singleton invariant.

---

## 40. Artifact validation

Before execution or publication, artifact validation must reject inconsistent singleton recipes.

At minimum:

```text
- one attached class claimed by multiple object declarations;
- multiple canonical materialization recipes for one attached class;
- SingletonManaged class not marked Final/non-inheritable;
- Final singleton class used as a superclass of another class;
- object declaration identity mismatched with attached class identity;
- initializer recipe targeting the wrong class;
- process-local ClassId/ObjRef encoded as portable authority.
```

A malformed artifact must not be able to bypass source semantic checks.

---

# Part XII — Serialization and reconstitution

## 41. Future reconstitution must resolve, not duplicate

If a future serialization system represents a reference to a source object declaration, decoding in a VM must resolve to that VM's canonical object.

It must not allocate a second exact-class instance.

This specification does not define a serialization format.

---

# Part XIII — Runtime errors and failure modes

## 42. Allocation error

Attempting ordinary fresh allocation of a singleton-managed class is a runtime error.

The exact error class or code is specified elsewhere, but it must be distinguishable from:

- abstract-class allocation;
- native-representation allocation refusal;
- ordinary constructor failure.

---

## 43. Materialization cycle

A re-entrant request to begin materializing a singleton class already in `Initializing` must not allocate again.

The runtime may report a dedicated singleton-initialization cycle or declaration-cycle error appropriate to the caller.

---

## 44. Invalid final superclass

Attempting runtime or artifact class creation with a non-inheritable superclass is invalid.

The operation must fail before publishing the subclass.

---

# Part XIV — Required runtime invariants

## 45. Per-class invariant

For every initialized singleton attached class `C`:

```text
allocationPolicy(C) = SingletonManaged
subclassPolicy(C) = Final
singletonState(C) = Initialized(O)
exactClass(O) = C
```

and there exists no `x != O` such that:

```text
exactClass(x) = C
```

---

## 46. Whole nominal-domain invariant

Because `C` is final:

```text
no strict subclass of C exists
```

therefore runtime class ancestry must agree with:

```text
instances(C) = { O }
```

No artifact or reflection route may produce a descendant class that invalidates this result.

---

## 47. Debug/test heap census

A debug or verification build may validate:

```text
count(heap objects x where exactClass(x) = C) == 1
```

after successful initialization.

This census is a verification mechanism.

It is **not** the production enforcement strategy.

Production correctness comes from:

```text
checked allocation
+
one-shot materialization
+
runtime finality validation
```

---

# Part XV — Required audit surface

## 48. Allocation-site audit

Implementations adding singleton objects must audit every site equivalent to:

```text
InstanceObject::new
Object::Instance(...)
allocate_class_instance
NewInstance
Class::allocate / new_
reflection allocation
artifact preallocation/materialization
```

Any site that can construct an instance from an arbitrary class identity must either:

- use the central checked allocator; or
- be a documented privileged internal path with a proof that singleton-managed classes cannot reach it.

---

## 49. Class-creation audit

Audit every site that can establish:

```text
superclass(newClass) = existingClass
```

including:

- source class creation;
- kernel/bootstrap class creation;
- artifact class preallocation;
- reflection/dynamic class facilities.

Each relevant path must reject a final/non-inheritable superclass.

---

# Part XVI — State transition table

## 50. Canonical singleton state machine

The logical transitions are:

| Current state | Operation | Result |
|---|---|---|
| `Unmaterialized(D)` | privileged begin | allocate `O`, record `Initializing(D,O)` |
| `Unmaterialized(D)` | ordinary allocation | error |
| `Initializing(D,O)` | privileged begin again | cycle/error; no allocation |
| `Initializing(D,O)` | ordinary allocation | error |
| `Initializing(D,O)` | init success | `Initialized(D,O)` |
| `Initializing(D,O)` | init failure | `Failed(D)` |
| `Initialized(D,O)` | ordinary allocation | error |
| `Initialized(D,O)` | duplicate privileged materialize | return/reject according to trusted caller contract; never allocate |
| `Failed(D)` | ordinary allocation | error |
| `Failed(D)` | implicit retry | prohibited unless a future retry specification explicitly resets state |

No transition may produce a second canonical object.

---

# Part XVII — Cross-specification requirements

## 51. VM Values and Objects

[VM Values and Objects](values-and-objects.md) must classify canonical object instances as ordinary identity-bearing heap-backed objects rather than adding a singleton-specific immediate value category.

---

## 52. VM Bytecodes

[VM Bytecodes](bytecodes.md) owns the actual instruction-level realization.

Whether the implementation uses:

```text
dedicated object-class/materialization instructions
```

or:

```text
existing class instructions plus executable semantic recipes
```

does not change the invariants in this specification.

Any instruction that performs fresh class-instance allocation must obey the allocation policy.

---

## 53. VM Execution Model

[VM Execution Model](vm-execution-model.md) owns execution-state machinery.

Object initialization executes through ordinary frame/control machinery but must preserve the singleton lifecycle and module-publication rules defined here.

---

## 54. Compiler artifacts

[Telosc compiler artifact](../../../../spec/compiler/telosc.md) owns portable wire format and loading.

This specification owns the runtime invariants that artifact loading must reconstruct and validate.

---

# Part XVIII — Explicit non-goals

## 55. This specification does not require

- a special `ValueTag` for object singletons;
- process-global host-language statics;
- reference counting;
- a separate singleton heap;
- a second dispatch path;
- a singleton-specific metaclass;
- `new()` returning the canonical object;
- allocation followed by duplicate counting;
- source-visible hidden class names;
- exact-object type construction;
- lazy materialization.

---

## 56. Summary theorem

A conforming VM may use any internal representation that preserves:

```text
one attached ordinary class C
one canonical ordinary identity-bearing object O
no subclasses of C
no ordinary fresh allocation of C
one privileged materialization of O
ordinary class/metaclass/type-value behavior everywhere else
```

The implementation is correct only if every runtime entry path preserves that theorem.
