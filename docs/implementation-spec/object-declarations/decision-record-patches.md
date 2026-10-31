# Decision-record patch specification for `object` declarations

- Status: **Applied companion patch record**
- Date: 2026-10-31
- Applies to: [TDR-0104](../../decisions/accepted/0104-object-declarations-singleton-cardinality-is-vm-invariant.md), ratified 2026-10-31
- Purpose: record the amendments and cross-reference updates applied to the accepted TDR corpus so the new decision integrates without contradictory historical/current rulings.

## 1. Patch policy

Telos decision records preserve historical rationale. Existing accepted records should not be silently rewritten as though they originally anticipated `object`.

For each affected TDR, use one of two mechanisms:

1. **Normative amendment note** — when the new decision changes or narrows a central rule of the accepted TDR.
2. **Related/cross-reference note** — when the accepted ruling remains correct but its scope now explicitly includes the new declaration category.

The accepted `object` TDR is the primary citation for singleton-object semantics. Existing TDRs do not duplicate its complete design.

Where this plan says "add amendment metadata", the accepted TDR should add a short metadata line such as:

```markdown
- Amended by: [TDR-0104](./0104-object-declarations-singleton-cardinality-is-vm-invariant.md) — <precise scope>.
```

TDR-0104 was assigned at ratification on 2026-10-31.

## 2. Mandatory amendments

The following accepted decisions contain rules whose meaning must change or be extended normatively.


## TDR-0035 — Hierarchy-stability policy: sealed reparenting + single inheritance

**Path**

```text
docs/decisions/accepted/0035-hierarchy-stability-policy.md
```

### Why a patch is required

TDR-0035 currently establishes:

- one superclass;
- no runtime superclass reassignment;
- the hierarchy is stable after class creation.

The new `object` decision introduces an additional and stronger class-axis property:

```text
nonInheritable(C)
```

for attached singleton classes.

This is not the same thing as "superclass is sealed after definition." The old TDR must not leave readers with the impression that all class-graph restrictions are exhausted by reparenting immutability.

### Metadata patch

Add:

```markdown
- Amended by: [TDR-0104](./0104-object-declarations-singleton-cardinality-is-vm-invariant.md) — adds a
  non-inheritable class policy for object-attached singleton classes. This is
  stronger than immutable superclass links: a non-inheritable class cannot be
  selected as the superclass of a new class at all.
```

### Decision-section patch

After the single-inheritance ruling, add a short subsection equivalent to:

```markdown
### Non-inheritable classes

The hierarchy-stability decision fixes the shape and mutability of an existing
superclass graph; it does not require every class to be eligible as a
superclass.

[TDR-0104](../../decisions/accepted/0104-object-declarations-singleton-cardinality-is-vm-invariant.md) introduces the semantic property `nonInheritable(C)` for an
object-attached class. A class carrying that property may itself have one
superclass, but no distinct class may use it as a direct or transitive ancestor.

This is distinct from both:
- fixed superclass identity; and
- a sealed/closed subclass family.

The singleton-object decision owns the cardinality reason and runtime
enforcement.
```

### Do not change

Do not weaken:

- single inheritance;
- superclass immutability;
- the rejection of runtime reparenting.

`object` composes with all three.


## TDR-0051 — Constructors are ordinary class-side methods

**Path**

```text
docs/decisions/accepted/0051-constructors-are-ordinary-class-side-methods.md
```

### Why a patch is required

This is the most important existing-decision amendment.

TDR-0051 deliberately separates ordinary constructor methods from low-level allocation and exposes/retains a bare allocator model. The new decision establishes that fresh raw allocation is **not universally authorized for every concrete class**.

For an object-attached class, constructor lookup may still occur, including inherited constructor methods, while allocation must fail.

### Metadata patch

Add:

```markdown
- Amended by: [TDR-0104](./0104-object-declarations-singleton-cardinality-is-vm-invariant.md) — raw allocation
  is class-policy-governed. Object-attached singleton classes reject fresh raw
  allocation even if an inherited allocator/constructor selector is reachable.
  Constructor dispatch remains ordinary class-side dispatch.
```

### Raw-allocation section patch

Where TDR-0051 describes `new_`/bare allocation, add:

```markdown
#### Allocation authorization is class-policy-governed

`new_` is a raw-allocation operation, not an unconditional promise that every
class object can manufacture a fresh instance.

A class may carry an allocation policy that rejects fresh allocation. In
particular, an object-attached singleton class is `SingletonManaged` under
[TDR-0104](../../decisions/accepted/0104-object-declarations-singleton-cardinality-is-vm-invariant.md). Its sole instance is created only by the declaration-owned
materialization path.

Therefore:

```text
ordinary class + raw allocator
    -> fresh instance, subject to existing class restrictions

singleton-managed attached class + raw allocator
    -> runtime allocation error
```

This does not special-case constructor lookup. Constructors remain ordinary
class-side methods; the allocation boundary is the authority that decides
whether a fresh instance may exist.
```

### Constructor-decorator section patch

Add a cross-reference:

```markdown
`@constructor` is invalid in an `object` declaration because the declaration
owns its canonical one-shot materialization. The singleton-object TDR owns that
source restriction.
```

### Do not change

Do not redefine `new()` to return the canonical object.

Do not make singleton retrieval a constructor operation.

Do not revert the ordinary class-side method model.


## TDR-0054 — Class declarations join the binding namespace

**Path**

```text
docs/decisions/accepted/0054-class-declarations-join-the-binding-namespace.md
```

### Why a patch is required

The new declaration can introduce:

```text
object O
```

or:

```text
object O
attached class C
```

from one source declaration.

Both names must participate in the same module-level collision discipline that TDR-0054 established for classes.

### Metadata patch

Add:

```markdown
- Amended by: [TDR-0104](./0104-object-declarations-singleton-cardinality-is-vm-invariant.md) — `object`
  declarations participate in the module binding namespace. The named form
  `object O for C` atomically reserves both `O` and `C`; the unnamed form
  reserves only `O` lexically while retaining a hidden semantic class identity.
```

### Decision patch

Add:

```markdown
### Object declaration bindings

`object O { ... }` introduces one module binding named `O`.

`object O for C { ... }` introduces two module bindings from one declaration:
the canonical object binding `O` and attached class binding `C`.

Both names are checked against the same module binding namespace before
materialization begins. A collision on either name rejects the declaration;
the implementation must not publish the first binding and then discover that
the second collides.

The unnamed attached class has semantic identity but no lexical binding and
therefore contributes no synthetic source name to collision checking.

`object Same for Same` is invalid because one module binding name cannot
simultaneously denote the object instance and its attached class object.
```

### Diagnostic guidance

Extend the duplicate-diagnostic discussion so object conflicts can use an
object-specific code while retaining the same two-site principle.

Suggested codes:

```text
object.already_defined
object.class_name_already_defined
```

The exact diagnostic taxonomy may be owned by the implementation/specification
work, but collision behavior is normative.


## TDR-0074 — Replace `extends` with `is` for class inheritance

**Path**

```text
docs/decisions/accepted/0074-replace-extends-keyword-with-is.md
```

### Why a patch is required

The new grammar uses:

```telos
object O is B {}
object O for C is B {}
```

The old decision title/text speaks specifically about class inheritance even
though the same superclass relation now appears on another declaration
category.

### Metadata patch

Add:

```markdown
- Amended by: [TDR-0104](./0104-object-declarations-singleton-cardinality-is-vm-invariant.md) — the `is`
  superclass clause also appears in `object` declarations and establishes the
  ordinary superclass of the attached class.
```

### Decision patch

Add:

```markdown
The `is` inheritance spelling is also used by object declarations:

```telos
object Runtime is Service {}
object Runtime for RuntimeType is Service {}
```

In both cases `is Service` applies to the object's attached nominal class.
No separate `extends`, `of`, or singleton-specific inheritance operator is
introduced.
```

### Do not change

`is` remains the runtime type-test operator in expression position. The
object-header grammar disambiguates the declaration use.


## TDR-0082 — Declaration modifiers and identity-based access domains

**Path**

```text
docs/decisions/accepted/0082-declaration-modifiers-and-identity-based-access-domains.md
```

### Why a patch is required

`object` becomes a new declaration category and therefore needs an explicit
modifier/access-domain ruling rather than inheriting legality accidentally from
`class`.

### Metadata patch

Add:

```markdown
- Amended by: [TDR-0104](./0104-object-declarations-singleton-cardinality-is-vm-invariant.md) — adds `object` as
  a declaration category with ordinary access/visibility modifiers. The named
  attached-class binding shares the object's access domain in the initial
  design.
```

### Modifier-legality patch

Extend the relevant declaration-category table with:

```text
object declaration:
    ordinary visibility/access modifiers       allowed
    native                                      not introduced
    foreign                                     not introduced
    intrinsic                                   not introduced
    primitive                                   not introduced
```

Add normative text:

```markdown
For `object O for C`, `O` and `C` are distinct semantic identities introduced
by one declaration and share the declaration's access domain. This decision
does not introduce independent visibility modifiers for the attached class
binding.

The hidden attached class of `object O` remains semantically identifiable but
has no lexical name to which a separate source access modifier could attach.
```

### Do not change

Do not reinterpret `primitive` or `intrinsic` as mechanisms for VM singleton
authority. The initial singleton implementation is a Telos declaration with
runtime-enforced class policy.


## TDR-0101 — Classifiers are proper types; class objects denote their instances

**Path**

```text
docs/decisions/accepted/0101-classifiers-are-proper-types.md
```

### Why a patch is required

This TDR defines the crucial existing rule:

```text
class object k denotes instances(k)
```

An object-attached class is not an exception. Instead, the new decision gives a
new cardinality consequence:

```text
instances(C) = {O}
```

because `C` is non-inheritable and has exactly one exact-class instance.

### Metadata patch

Add:

```markdown
- Amended by: [TDR-0104](./0104-object-declarations-singleton-cardinality-is-vm-invariant.md) — object-attached
  classes remain ordinary class-object type values. Their denotation uses the
  existing `instances(k)` rule and is singleton-valued because the attached
  class is non-inheritable and has one canonical exact-class instance.
```

### Class-object denotation patch

Add:

```markdown
#### Singleton attached classes

For:

```telos
object O for C {}
```

`C` remains an ordinary class object and type value. No singleton-specific
classifier is introduced.

The general rule:

```text
denote(C) = instances(C)
```

still applies. [TDR-0104](../../decisions/accepted/0104-object-declarations-singleton-cardinality-is-vm-invariant.md) establishes:

```text
exactInstances(C) = { O }
subclasses(C) = ∅
```

therefore:

```text
instances(C) = { O }
```

This is a cardinality property of the nominal class, not a change to class
object denotation.
```

### `Meta<C>` consequence

If this TDR contains the `Meta<C>` discussion, add:

```markdown
Because an attached singleton class is non-inheritable, the `Meta<C>` slice is
extensionally singleton-valued: its only class-object inhabitant is `C`.
This does not introduce a new metatype constructor and does not require
`Meta<C>` to be intensionally identical to an exact-value type.
```


## 3. Required extension/cross-reference updates

The following accepted TDRs remain semantically correct but should be updated
so readers can discover how their rules apply to `object`.


## TDR-0002 — Metaclass tower follows the parallel rule

**Path**

```text
docs/decisions/accepted/0002-metaclass-tower-parallel-rule.md
```

### Patch type

Cross-reference / scope clarification; no central ruling changes.

### Add

Metadata:

```markdown
- Extended by: [TDR-0104](./0104-object-declarations-singleton-cardinality-is-vm-invariant.md) — an object's
  attached class and metaclass are ordinary participants in the parallel tower.
```

Consequence note:

```markdown
An `object` declaration does not create a singleton-specific metaclass.
If its attached class `C` has superclass `B`, then the existing rule applies
unchanged:

```text
C.class.superclass == B.class
```
```


## TDR-0015 — Class-side stored static fields live on the metaclass instance

**Path**

```text
docs/decisions/accepted/0015-class-side-stored-static-fields.md
```

### Patch type

Cross-reference only.

### Add

```markdown
The `@class` side of an `object` declaration uses this same storage model.
Singleton instance state and attached-class/metaclass state remain distinct;
the fact that the attached class has one ordinary instance does not collapse
the two storage planes.
```

No storage semantics change is required.


## TDR-0047 — Non-moving mark-sweep collector

**Path**

```text
docs/decisions/accepted/0047-non-moving-mark-sweep-collector.md
```

### Patch type

Implementation-invariant cross-reference.

### Add

```markdown
Runtime metadata that holds a canonical object reference for a singleton
attached class contributes an ordinary traced heap edge/root according to the
collector's existing object-graph rules. [TDR-0104](../../decisions/accepted/0104-object-declarations-singleton-cardinality-is-vm-invariant.md) does not introduce
finalization or a separate singleton lifetime model.
```

Do not prescribe the exact Rust field location in the historical GC decision.


## TDR-0053 — Classes are closed

**Path**

```text
docs/decisions/accepted/0053-classes-are-closed.md
```

### Patch type

Scope extension / REPL clarification.

### Add metadata

```markdown
- Extended by: [TDR-0104](./0104-object-declarations-singleton-cardinality-is-vm-invariant.md) — attached
  singleton classes are closed declarations as well. REPL object
  redeclaration creates a fresh object/class pair and shadows the previous
  bindings; it never reopens or rematerializes the old pair.
```

### Add to top-level restriction

```markdown
`object` declarations are likewise module-top-level only under TDR-0104.
```

### Add to REPL section

```markdown
The same shadow-not-reopen principle applies to an object declaration.
A later-cell `object O ...` creates a new attached class identity and a new
canonical instance. Existing references retain the old pair.
```

Do not modify the closed-class core ruling.


## TDR-0080 — `data` is a nominal transparent immutable value product

**Path**

```text
docs/decisions/accepted/0080-data-is-a-nominal-transparent-immutable-value-product.md
```

### Patch type

Boundary clarification.

### Why

Both nullary `data` and `object` may colloquially be called "singletons", but
their semantics are intentionally different.

### Add

```markdown
[TDR-0104](../../decisions/accepted/0104-object-declarations-singleton-cardinality-is-vm-invariant.md) introduces identity-bearing `object` singletons. They are not
nullary data values.

A nullary data singleton's uniqueness belongs to the exact applied data type
and does not require one heap allocation or identity-bearing object instance.

An `object` singleton instead owns one ordinary nominal attached class and one
canonical identity-bearing runtime instance per VM; it may contain mutable
state and participates in the ordinary class/metaclass tower.

These features are complementary rather than aliases.
```

No `data` semantics change.


## TDR-0096 — Types are lazily reified runtime values

**Path**

```text
docs/decisions/accepted/0096-types-are-lazily-reified-runtime-values.md
```

### Patch type

Cross-reference plus exact-value boundary clarification.

### Add

```markdown
An object-attached class is an ordinary class object and therefore participates
in the existing runtime type-value reification model. Its denotation may have
one inhabitant without changing its runtime type-value representation.

The canonical object instance itself does not become a static/reified type
entity merely because its attached nominal class is singleton-valued.
TDR-0104 does not broaden `exact(v)` to arbitrary identity-bearing runtime
objects.
```

No change to lazy type descriptor materialization is required.


## TDR-0097 — One membership kernel; runtime type values in `is`

**Path**

```text
docs/decisions/accepted/0097-one-membership-kernel-and-runtime-type-values-in-is.md
```

### Patch type

Cross-reference only.

### Add

```markdown
Membership in an object-attached singleton class uses the same membership
kernel as every other class type value. No identity-special-case membership
surface is introduced.

For singleton class `C` with canonical object `O`, kernel acceptance of
`x is C` entails `x === O` only because TDR-0104 establishes that `O` is the
sole inhabitant of `C`.
```


## TDR-0103 — Compiler-owned type tests retain `Testable` refinement

**Path**

```text
docs/decisions/accepted/0103-compiler-owned-type-tests-retain-testable-refinement.md
```

### Patch type

Optional cross-reference if the record discusses class-object test evidence.

### Add

```markdown
An attached singleton class remains an ordinary `Testable<C>` class-object
case. Singleton cardinality may strengthen downstream reasoning but does not
create a second test/refinement mechanism.
```

This is not required if TDR-0103 contains no class-specific explanatory text
that would benefit from the reference.


## 4. Decisions that should NOT be amended

The following nearby decisions should remain unchanged unless implementation
work reveals a direct contradiction.

### TDR-0010 — Static instance slot layout

No amendment is needed. The canonical singleton instance uses the ordinary
attached class layout.

### TDR-0011 — Selector signature encoding and dispatch

No amendment is needed. Object instance methods and `@class` methods use
ordinary selector identity and dispatch.

### TDR-0016 — Sacred selector inliner / override guard

No amendment is needed merely because `object` exists. If runtime reflection
later allows method installation on singleton classes, that is governed by the
same guard framework.

### TDR-0038 — Module import whole-module binding

No amendment is necessary for object semantics themselves. Imported object
bindings are ordinary module bindings. Any future selective import work should
already obey the unified collision rule from TDR-0054 plus TDR-0104.

### TDR-0098 — Static `data` is decided per value

No amendment is required beyond the `data`/`object` boundary note in TDR-0080.
`object` instances are not static data.

### TDR-0099 / TDR-0102 — Module functions and exports

No semantic amendment is required unless export syntax later gains a special
rule for the two bindings introduced by `object O for C`. Under the current
name-based model, `O` and `C` are simply distinct exportable names when both
are source-bound.

## 5. Recommended amendment ordering

Apply the decision patches in this order after the new TDR receives its
accepted number:

```text
1. TDR-0035   hierarchy policy
2. TDR-0051   allocation/constructor boundary
3. TDR-0054   binding namespace
4. TDR-0074   `is` superclass surface
5. TDR-0082   declaration modifiers/access
6. TDR-0101   class-object/type denotation

7. TDR-0002   parallel-tower cross-reference
8. TDR-0015   class-side storage cross-reference
9. TDR-0047   GC tracing cross-reference
10. TDR-0053  closed declaration / REPL scope
11. TDR-0080  data-vs-object boundary
12. TDR-0096  runtime type-value boundary
13. TDR-0097  membership-kernel boundary
14. TDR-0103  optional refinement cross-reference
```

The ordering is conceptual rather than an implementation dependency: the first
six records are the ones whose normative scope changes most directly.

## 6. Registry updates applied

The proposal was in `docs/implementation-spec/_todo/`, so it was moved directly
to `docs/decisions/accepted/0104-object-declarations-singleton-cardinality-is-vm-invariant.md`.
The accepted sequence now contains 102 records; the 10 existing proposed
records remain unnumbered. The registry entry and count were updated in
`docs/decisions/README.md`. This companion remains implementation/planning
evidence at `docs/implementation-spec/object-declarations/decision-record-patches.md`;
it is not a second decision record.

## 7. Consistency review completed

On 2026-10-31, the accepted decision corpus was searched for the terms below
and the matching passages were reviewed. TDR-0051's allocator rules now state
that instance representation is necessary but not sufficient for allocation;
its historical descriptions remain marked as prior context. TDR-0071's
all-allocation rejection is scoped to abstract `Number`. The remaining class
hierarchy, binding, type-value, membership, and exact-value statements agree
with TDR-0104 and its amendments.

At minimum audit:

```text
"every class can"
"all classes can"
"new_"
"bare allocator"
"sealed"
"subclass"
"module top-level"
"class declarations"
"binding namespace"
"extends"
"`is`"
"exact("
"singleton"
"Meta<"
"instances("
```

Verify the following final propositions are unambiguous across the accepted
record set:

```text
- object-attached classes are ordinary classes/metaclasses;
- they may inherit from an ordinary superclass;
- they are non-inheritable themselves;
- they are closed declarations;
- their raw allocation policy rejects fresh ordinary allocation;
- constructors remain ordinary methods and are not the cardinality boundary;
- `object O for C` introduces two bindings atomically;
- `object O` introduces no synthetic class binding;
- `is` names the object's attached-class superclass;
- class-object type-value semantics remain ordinary;
- membership uses the one existing kernel;
- nullary data singleton semantics remain distinct;
- exact-value admissibility is not broadened.
```

The propositions above are now explicit across TDR-0104, the amended accepted
records, and the owning specifications.
