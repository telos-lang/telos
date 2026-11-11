# Final-by-default classes, `base`, `sealed`, and typed dispatch

This fits Telos unusually well. I would make it a foundational property of the class model:

```telos
class C { ... }          // final, non-inheritable

base class B { ... }     // open inheritance hierarchy

sealed class S { ... }   // inheritable, but closed/controlled hierarchy
```

The current `TELOS-NEXT` architecture already distinguishes non-inheritable classes from inheritable classes at the surface level: non-inheritable class surfaces have a closed tail, inheritable class surfaces an open tail. TELOS-NEXT It also explicitly leaves **default inheritability of `class`** unresolved. TELOS-NEXT

Your proposal closes that open design point in a way that materially strengthens typed dispatch.

The central architectural consequence is:

> **Ordinary `class` should mean an exact nominal receiver domain. `sealed class` should mean a finite nominal receiver domain. Only `base class` should mean an open nominal receiver domain.**

That gives the compiler much stronger information than simply “this method is virtual.”

---

## 1. Three inheritance policies

I would represent inheritability explicitly in semantics:

```rust
enum InheritancePolicy {
    Final,
    Sealed(SealDomainId),
    Base,
}
```

The meanings should be:

| Declaration | May have subclasses? | Where? | Receiver domain | Surface tail |
|---|---:|---|---|---|
| `class C` | no | nowhere | exact `C` | closed |
| `sealed class S` | yes | seal domain only | finite/closed | open |
| `base class B` | yes | wherever access allows | open | open |

The distinction between the last two columns is important.

A sealed class has an **open behavioral surface with respect to its subclasses**—a subclass may introduce additional methods—but a **closed subtype universe**. Those are different properties.

That suggests explicitly separating:

```text
Surface openness
    Can a subtype have additional behavior?

Subtype-domain openness
    Can an unknown subtype exist?
```

The three policies then become:

```text
class C
    surface       = closed
    subtypeDomain = Exact(C)

sealed class S
    surface       = open
    subtypeDomain = Finite(S, S1, S2, ...)

base class B
    surface       = open
    subtypeDomain = Open(B)
```

That distinction should become part of the semantic architecture.

---

# 2. `class` should mean final, not merely “currently without subclasses”

This should be a language invariant.

```telos
class Point {
    x: Float
    y: Float
}
```

means:

```text
Point has no nominal subtype other than Point itself.
```

It must not mean:

> No subclass happens to be present in the current compilation.

That gives the compiler a permanent fact:

\[
v : Point \implies \operatorname{exactType}(v)=Point
\]

This is extremely powerful.

For ordinary user-defined classes, the normal receiver dispatch problem collapses immediately.

Given:

```telos
class Parser {
    parse(_ input: String) -> AST { ... }
}

p: Parser
p.parse(text)
```

there is no question:

```text
which subclass override of Parser.parse runs?
```

There cannot be one.

What may remain dynamic is **route-arm selection within `Parser.parse`** if `parse` is multi-arm.

This cleanly separates:

```text
receiver polymorphism
```

from:

```text
argument-route polymorphism
```

---

# 3. `base` should be the explicit opt-in to open-world nominal inheritance

For example:

```telos
base class Animal {
    speak() -> String { ... }
}

class Dog is Animal {
    speak() -> String { ... }
}
```

`Animal` explicitly states:

> Arbitrary future subclasses are part of my contract.

That is a meaningful API commitment and should carry the optimization consequences of that commitment.

A value:

```telos
a: Animal
```

does **not** identify an exact receiver type.

The compiler must ordinarily preserve:

```text
Animal
├── known subclasses
└── possibly future subclasses
```

subject to the captured `DispatchWorld`.

This is where ordinary virtual receiver dispatch remains necessary.

The useful language-design property is that this cost is now **visible in the source model**:

```text
class       → exact receiver
sealed      → finite receiver
base        → open receiver
```

That is an excellent fit for Telos's optimization philosophy.

---

# 4. `sealed` should mean a transitive closed hierarchy

I would make `sealed` stronger than merely “direct subclasses are restricted.”

Consider:

```telos
sealed class Expr

sealed class BinaryExpr is Expr

class Add is BinaryExpr
class Multiply is BinaryExpr

class Literal is Expr
```

The closure of `Expr` is:

```text
Expr
├── BinaryExpr
│   ├── Add
│   └── Multiply
└── Literal
```

There must be no escape such as:

```telos
base class ExtensibleBinary is Expr
```

because that would make:

```text
Expr is sealed
```

semantically false.

I therefore recommend:

```text
A descendant of a sealed class may be:

    class          // final leaf
    sealed class   // closed intermediate branch

but never:

    base class
```

Thus closure is transitive.

### Legal

```telos
base class A

sealed class B is A
sealed class C is B
class D is C
```

`A` remains open, but the subtree rooted at `B` is closed.

### Illegal

```telos
sealed class A
base class B is A
```

because `B` would reopen `A`'s hierarchy.

---

# 5. Recommended seal domain: the package

The key question is what “controlled” means.

I recommend:

> **Direct and indirect descendants of a `sealed class` must belong to the same package artifact as the sealed root.**

Not merely the same source file, and preferably not merely the same module.

This aligns very naturally with `.telosc`.

For example:

```text
package syntax

ast/expression.telos
    sealed class Expr

ast/literals.telos
    class Literal is Expr

ast/operators.telos
    sealed class Binary is Expr
    class Add is Binary
    class Multiply is Binary
```

The package compiler can construct one definitive certificate:

```text
SealedHierarchy(Expr)
    = complete
```

before emitting the package artifact.

A same-module rule would unnecessarily discourage splitting a hierarchy across files/modules.

An unrestricted same-project rule would weaken separate compilation.

The **package artifact is the natural semantic sealing boundary**.

---

# 6. The parent/child legality matrix

I would define inheritance composition approximately like this:

| Parent | `class Child` | `sealed class Child` | `base class Child` |
|---|---:|---:|---:|
| `class Parent` | no | no | no |
| `sealed class Parent`, same seal domain | yes | yes | **no** |
| `sealed class Parent`, outside seal domain | no | no | no |
| `base class Parent` | yes | yes | yes |

This gives clean semantics.

A `sealed` class under a `base` class is especially useful:

```telos
base class Message

sealed class SystemMessage is Message

class Startup is SystemMessage
class Shutdown is SystemMessage
```

`Message` remains extensible.

`SystemMessage` is a closed region within it.

That closed region can be separately optimized.

---

# 7. `sealed` should not imply abstract

I would keep these concepts orthogonal.

A sealed class is about:

```text
who may subclass this class?
```

It is not inherently about:

```text
may this class itself have instances?
```

Therefore:

```telos
sealed class Token { ... }
```

may itself have exact `Token` instances unless some separate construction rule prevents them.

This matters for exhaustive analysis.

A sealed hierarchy:

```text
S
├── A
└── B
```

does **not** imply:

\[
S = A \mid B
\]

if exact instances of `S` can exist.

Its domain is instead:

\[
Exact(S) \cup A \cup B
\]

The compiler should model this internally even if Telos never exposes an `Exact<S>` syntax.

If Telos later supports abstract classes, then:

```telos
abstract sealed class S
```

could allow:

\[
S = A \mid B
\]

when the hierarchy has no other inhabitable intermediate nodes.

That is an optimization/exhaustiveness consequence, not something `sealed` should imply automatically.

---

# 8. This dramatically changes the normal receiver-dispatch case

With final-by-default classes, most:

```telos
x: C
x.foo(...)
```

calls have a statically known exact receiver class.

Previously an inheritable `C` implies:

```text
C
├── C itself
├── subclass A
├── subclass B
└── unknown future subclasses
```

Now ordinary:

```telos
class C
```

means:

```text
C only
```

So receiver lookup becomes:

```text
C + #foo(...)
      ↓
known effective route entry
```

at semantic-analysis/link time.

That means the default Telos dispatch architecture becomes:

```text
exact receiver entry
       ↓
possibly route-arm selection
```

rather than:

```text
runtime receiver lookup
       ↓
possibly route-arm selection
```

That is a substantial optimization improvement.

---

# 9. But class finality and route-set finality are different

This distinction is essential.

The current route-set proposal allows `impl` members to contribute arms, and all linked arms in the captured world are runtime candidates. TELOS-NEXT

So:

```telos
class C
```

proves:

```text
there can be no subclass of C
```

but **does not necessarily prove**:

```text
no future linked impl can contribute behavior involving C
```

Those must remain separate facts.

I would model three independent closure axes:

| Axis | Question |
|---|---|
| **Hierarchy closure** | Can a more-specific receiver class exist? |
| **Route closure** | Can the selector gain/shadow an arm? |
| **World closure** | Can execution observe a different behavior world? |

For example:

```telos
class C {
    f(_ x: Number) -> Number { ... }
}
```

gives:

```text
HierarchyClosure = Exact
```

but unless `f` is also `final` or world assumptions provide equivalent protection:

```text
RouteClosure != necessarily permanent
```

The existing specification already says a final route set admits no new arms, and direct binding must remain valid under the world assumptions that proved it. TELOS-NEXT

This becomes even more important once class finality is default.

---

# 10. `final` member still has an important role

Default-final classes do **not** make the `final` member modifier redundant.

On:

```telos
base class Animal {
    final identityKind() -> Kind { ... }
}
```

`final` says subclasses cannot replace or extend that selector's route set.

Likewise:

```telos
sealed class Expr {
    final sourceRange() -> Range { ... }
}
```

means every descendant uses that same selector behavior.

The route proposal already treats finality at the whole route-set level: every arm is final or none are, and a final set admits neither additional nor shadowing arms. TELOS-NEXT

This becomes a powerful combination:

```text
sealed receiver hierarchy
+
final selector
=
finite receiver domain
+
one invariant route entry
```

Often there is then **no receiver dispatch at all**.

---

# 11. Typed dispatch should model receiver-domain closure explicitly

I would add a first-class semantic product:

```rust
enum ReceiverDomain {
    Exact {
        class: ClassId,
    },

    Sealed {
        root: ClassId,
        hierarchy: SealedHierarchyId,
    },

    Open {
        root: ClassId,
    },
}
```

This should be computed independently of route selection.

Then a typed send begins with:

```text
receiver static type
        ↓
ReceiverDomain
        ↓
effective route possibilities
        ↓
argument route analysis
```

That matches Telos's existing **receiver-first** route semantics.

---

# 12. Final classes: route dispatch becomes argument-only dispatch

Consider:

```telos
class Formatter {
    format(_ x: Int) -> String { ... }
    format(_ x: Float) -> String { ... }
    format(_ x: Number) -> String { ... }
}
```

and:

```telos
f: Formatter
n: Number

f.format(n)
```

Because `Formatter` is final:

```text
receiver exact type = Formatter
```

The compiler can completely remove receiver polymorphism.

The problem is only:

```text
runtime type of n
    ↓
which format arm?
```

So the dispatch plan becomes:

```text
Int     → arm 0
Float   → arm 1
Number  → arm 2
```

This is the ideal architecture discussed previously: runtime performs only the genuinely unresolved discrimination.

---

# 13. Final receiver + exact argument = zero dispatch

If:

```telos
x: Int
formatter.format(x)
```

then:

```text
receiver       exact Formatter
selector       exact #format(_)
argument       exact Int
route set      known
selected arm   known
implementation known
```

and the entire dispatch pipeline collapses:

```text
formatter.format(x)
        ↓
direct arm
        ↓
inline
```

This will likely become the **common optimization state** for straightforward object-oriented Telos code.

That is a major consequence of final-by-default.

---

# 14. Sealed classes create a finite receiver-dispatch problem

Now consider:

```telos
sealed class Node {
    value() -> Number { ... }
}

class IntNode is Node {
    value() -> Int { ... }
}

class FloatNode is Node {
    value() -> Float { ... }
}
```

For:

```telos
n: Node
n.value()
```

the compiler knows that the receiver must belong to a finite domain.

If exact `Node` objects are constructible:

```text
Node
IntNode
FloatNode
```

are the complete possibilities.

Instead of an unrestricted virtual lookup:

```text
receiver.class
→ method dictionary
→ selector lookup
```

the compiler can produce:

```text
receiver TypeId
├── IntNode   → IntNode.value
├── FloatNode → FloatNode.value
└── Node      → Node.value
```

Possibly as a compact switch.

That is qualitatively different from an open `base class`.

---

# 15. And the receiver discriminator can frequently disappear

Suppose all sealed descendants inherit the same implementation:

```telos
sealed class Node {
    source() -> Source { ... }
}

class A is Node
class B is Node
class C is Node
```

Then:

```telos
n: Node
n.source()
```

has the same target for every element of the finite receiver domain.

The compiler can prove:

```text
∀ T ∈ descendants(Node):
    resolve(T, #source()) = Node.source
```

and produce:

```text
direct Node.source
```

despite `Node` being inheritable.

This is **sealed-hierarchy devirtualization**.

---

# 16. Sealed receiver dispatch and route-arm dispatch can be fused

This gets particularly interesting for route sets.

Suppose:

```telos
sealed class Processor {
    process(_ x: Number) -> Number { ... }
}

class FastProcessor is Processor {
    overload process(_ x: Int) -> Int { ... }
}

class SafeProcessor is Processor {
    overload process(_ x: Float) -> Float { ... }
}
```

At:

```telos
p: Processor
x: Number
p.process(x)
```

there are conceptually two dynamic dimensions:

```text
receiver runtime class
argument runtime class
```

A naive implementation does:

```text
receiver dispatch
    ↓
find effective route head
    ↓
argument dispatch
    ↓
arm
```

But because `Processor` is sealed, the compiler can build one combined decision DAG:

```text
receiver FastProcessor?
    ├─ yes:
    │    arg Int? → FastProcessor.Int arm
    │    otherwise → inherited Number arm
    │
    └─ no:
         receiver SafeProcessor?
             ├─ yes:
             │    arg Float? → SafeProcessor.Float arm
             │    otherwise → inherited Number arm
             │
             └─ exact Processor:
                  → Number arm
```

Then optimize that DAG globally.

This is substantially better than blindly composing a vtable lookup with an overload lookup.

---

# 17. This is where Telos's typed dispatch architecture becomes exceptional

The compiler knows:

```text
sealed receiver alternatives
+
effective route set per receiver
+
route specificity
+
argument static domains
+
result covariance
```

So it can compile the *cross product* only where necessary.

And more importantly, it can partially evaluate it.

Suppose:

```telos
p: Processor
x: Int
```

The argument dimension disappears statically.

The DAG becomes:

```text
FastProcessor → specialized Int arm
SafeProcessor → inherited Number arm
Processor     → Number arm
```

If analysis later proves:

```telos
p: FastProcessor
```

the receiver dimension disappears too.

Then:

```text
direct Int arm
```

This is exactly the dispatch-entropy reduction architecture described previously, but sealed hierarchies make the receiver side dramatically more tractable.

---

# 18. `ROUTE-COVER` should be extended to sealed class domains

The current proposal splits static route-argument domains across unions and sealed-sum variants. TELOS-NEXT

I would extend that principle:

> A closed sealed class hierarchy may also be atomized for route coverage.

Suppose:

```telos
sealed class Shape

class Circle is Shape
class Square is Shape
```

and:

```telos
draw(_ x: Circle) -> CircleResult
draw(_ x: Square) -> SquareResult
```

If `Shape` itself cannot have exact instances, then:

```telos
s: Shape
draw(s)
```

can be statically proven covered:

```text
Shape domain
=
Circle | Square
```

and its result is:

```text
CircleResult | SquareResult
```

No generic:

```telos
draw(_ x: Shape)
```

catch-all is required.

If exact `Shape` instances are possible, then there is also a residual:

```text
Exact(Shape)
```

and the two child arms do not cover it.

Then either a `Shape` arm or some other proof is required.

This distinction must be semantically exact.

---

# 19. Sealed class atomization should reuse the route-set splitting budget

Do not introduce an unbounded hierarchy expansion.

Current `ROUTE-COVER` has a finite atom-splitting limit. The same machinery can include:

```text
union members
sealed-sum variants
sealed-class exact regions
```

So:

```text
Atomize(T)
```

becomes a shared semantic operation.

Conceptually:

```rust
fn atoms(ty: TypeId) -> BoundedSet<TypeAtom>;
```

Possible atoms:

```rust
enum TypeAtom {
    Ordinary(TypeId),
    SumVariant(VariantId),
    ExactClass(ClassId),
}
```

A large sealed hierarchy may exceed the existing budget and require a base catch-all or explicit `match`, just as enormous unions do.

That keeps static analysis deterministic.

---

# 20. A sealed hierarchy does **not** automatically improve every overlap proof

This is a subtle but important limitation.

The route specification currently distinguishes open traits from sealed traits when proving disjointness. Open traits cannot generally be considered disjoint because a type may later conform. TELOS-NEXT

Suppose:

```telos
sealed class Shape
```

and:

```telos
trait Drawable
```

Even though the class hierarchy of `Shape` is sealed, if `Drawable` is open and a legal future `impl` may make one of the known `Shape` subclasses conform, then:

```text
Shape ∩ Drawable
```

cannot simply be assumed empty.

So we must distinguish:

```text
subclass closure
```

from:

```text
trait-conformance closure
```

This is another reason not to treat `sealed class` as magically making all type relations closed-world.

When both sides are closed, however, the compiler can get much stronger.

For example:

```text
sealed class Shape
sealed trait Serializable
```

with complete conformance knowledge could permit finite-set intersection.

---

# 21. Trait conformance should remain independent of class inheritance

This is especially important given Telos's existing direction that trait conformance is not inherited merely because nominal class inheritance exists.

So:

```telos
sealed class Animal
class Dog is Animal
```

does not imply:

```text
Dog |= every trait Animal conforms to
```

unless that trait's own semantics explicitly provide such derivation.

The sealed hierarchy certificate therefore records:

```text
nominal subtype closure
```

not:

```text
inherited trait-conformance closure
```

Typed route analysis must continue using the actual conformance authority.

---

# 22. Class finality also improves bilateral dispatch substantially

This interacts particularly well with the recently implemented bilateral operator architecture.

Recall that bilateral dispatch conceptually considers:

```text
direct orientation
then possibly reflected orientation
```

and static proof orientation need not equal the eventual runtime candidate when subclasses can introduce more-specific routes.

Final-by-default classes reduce that uncertainty.

Suppose:

```telos
lhs: A
rhs: B
```

and both `A` and `B` are final.

The compiler knows:

```text
no runtime subtype of A exists
no runtime subtype of B exists
```

Therefore if the direct route is statically impossible:

```text
A has no direct arm admitting B
```

a runtime subtype cannot suddenly create one.

The direct orientation is definitively refuted.

The compiler can lower immediately to:

```text
reflected orientation only
```

if reflected capability exists.

---

# 23. With sealed operands, bilateral dispatch becomes finite-plan dispatch

If:

```text
left: sealed root L
right: sealed root R
```

the compiler can enumerate the relevant exact receiver regions:

\[
L_1,\ldots,L_n
\]

and:

\[
R_1,\ldots,R_m
\]

and determine direct/reflected candidate structure for each viable cell.

It does **not** need to perform an unrestricted open-world bilateral search.

Instead it can compile:

```text
(L1, R1) → direct route A
(L1, R2) → reflected route B
(L2, R1) → direct route C
...
```

then compress that table into a DAG.

This is another place where sealed hierarchies directly increase static dispatch planning capacity.

---

# 24. `unsupported()` semantics remain unchanged

Sealed classes do not change the important rule:

```text
select one arm
→ execute it
→ if unsupported(), decline that orientation
```

They only help determine which arm/orientation is possible.

If a compiler statically knows the selected direct arm:

```text
directArm = A
```

but `A` may execute:

```telos
unsupported()
```

then the reflected fallback may still be required.

The compiler must not turn:

```text
statically selected arm
```

into:

```text
guaranteed successful orientation
```

unless it separately has proof that the arm cannot decline.

This preserves the current bilateral no-arm-fallthrough semantics.

---

# 25. Surface semantics need a small but important revision

Current `TELOS-NEXT` says:

```text
non-inheritable class → closed surface
inheritable class     → open surface
```

which is correct for ordinary structural surface semantics. TELOS-NEXT

But once sealed classes exist, the compiler should not overload “open surface” to also mean “open subtype universe.”

Introduce a separate semantic projection:

```text
T::Surface
```

and internally:

```text
SubtypeDomain<T>
```

For:

```telos
class C
```

```text
C::Surface    = closed
SubtypeDomain = Exact(C)
```

For:

```telos
sealed class S
```

```text
S::Surface    = open
SubtypeDomain = SealedClosure(S)
```

For:

```telos
base class B
```

```text
B::Surface    = open
SubtypeDomain = Open(B)
```

That avoids forcing structural-surface machinery to carry nominal hierarchy closure indirectly.

---

# 26. Metaclasses get the same benefit

The current surface proposal says `Meta<C>` is closed if `C` is non-inheritable. TELOS-NEXT

That should naturally become:

```text
Meta<C> where C final
    exact metaclass receiver domain

Meta<S> where S sealed
    finite metaclass hierarchy

Meta<B> where B base
    open metaclass hierarchy
```

So class-side typed dispatch benefits too.

For example:

```telos
S.make(...)
```

where `S` ranges over a sealed class family can potentially compile to a finite metaclass dispatch plan rather than a generic behavior lookup.

This matters for `Self.from(_)`, factory methods, conversions, and reflection-oriented class-side APIs.

---

# 27. `.telosc` must carry hierarchy policy as semantic authority

This should not be reconstructed from method tables.

Add portable artifact facts along these lines:

```rust
enum InheritancePolicyV1 {
    Final,

    Base,

    Sealed {
        domain: StableSealDomainRef,
        root: StableClassRef,
    },
}
```

For sealed roots, persist a closure certificate:

```rust
struct SealedHierarchyV1 {
    root: StableClassRef,

    direct_children: Arc<[StableClassRef]>,
    descendants: Arc<[StableClassRef]>,

    hierarchy_fingerprint: Fingerprint128,
}
```

Possibly also:

```text
constructibility / exact-inhabitation facts
```

where needed for exhaustive analysis.

No runtime `TypeId` belongs in this portable representation.

---

# 28. A sealed hierarchy certificate is a semantic ABI product

If package version 1 exports:

```text
sealed Shape
├── Circle
└── Square
```

and package version 2 adds:

```text
Triangle
```

then:

```text
SealedHierarchy(Shape)
```

has changed semantically.

Code may have compiled:

```text
Shape → {Circle, Square}
```

into:

```text
one type test
```

or an exhaustive route proof.

Therefore descendant-set changes must change the hierarchy fingerprint.

This should invalidate exactly the semantic products that depended on closure.

---

# 29. Incremental queries should model hierarchy closure explicitly

I would add queries roughly like:

```rust
InheritancePolicy(ClassId)

DirectSubclasses(ClassId)

SealedHierarchy(SealedRootId)

SubtypeDomain(TypeId)

HierarchyRelation {
    sub,
    sup,
}

ReceiverDispatchDomain {
    static_receiver,
    world_basis,
}
```

Then:

```text
EffectiveRouteSet
DispatchPlan
RouteCoverage
Exhaustiveness
```

depend on `SealedHierarchy` only when they actually exploit its completeness.

This produces useful fine-grained behavior.

---

# 30. Incremental-change behavior

The intended invalidation matrix should look something like:

| Change | Sealed hierarchy product | Route contracts | Dispatch plans |
|---|---:|---:|---:|
| edit method body | unchanged | unchanged | usually unchanged |
| change method signature | unchanged | changes | affected plans |
| add unrelated final class | unchanged | unchanged | unchanged |
| add descendant under `base` | no sealed closure involved | affected receiver behavior | open-world plans remain valid/guarded |
| add descendant under `sealed` | **changes** | affected descendants | plans exploiting closure invalidate |
| change `class C` → `base class C` | **major change** | potentially broad | exact-receiver plans invalidate |
| change `class C` → `sealed class C` | exact → finite/openable | changes | exact plans invalidate |
| `sealed` → `base` | finite → open | **major change** | all closure assumptions invalidate |
| change descendant body only | unchanged | unchanged contract | executable code only |

That is precisely the kind of separation the new incremental architecture should preserve.

---

# 31. World publication must respect sealed-hierarchy assumptions

This is the runtime counterpart.

Suppose loaded code was compiled using:

```text
SealedHierarchy(Expr) = {Literal, Add, Multiply}
```

and a candidate world tries to introduce:

```text
Divide <: Expr
```

The loader cannot simply publish it.

It must either:

1. prove no loaded assumption is invalidated, or
2. reject publication and require recompilation/restart.

At minimum, a loaded assumption should be representable as:

```rust
WorldAssumption::SealedHierarchyComplete {
    root: StableClassRef,
    fingerprint: Fingerprint128,
}
```

That plugs directly into `WORLD-STATIC-COMPAT`.

---

# 32. For an initial implementation, be conservative

The theoretically most precise loader could determine that adding a new sealed descendant is harmless to some loaded code.

For example, a call using:

```telos
handle(_ x: Expr)
```

with a generic `Expr` catch-all may remain semantically valid.

But I would not implement that complexity initially.

First version:

> Any change to the published sealed-hierarchy fingerprint invalidates products that depended on its closure.

That is deterministic, simple and sound.

Fine-grained compatibility can come later.

---

# 33. Sealed hierarchies should be available to the route planner, not encoded into every route set

Do not expand:

```text
route arm parameter = Shape
```

into:

```text
Circle
Square
Triangle
...
```

inside the canonical route set.

That would make route identity depend unnecessarily on current hierarchy enumeration.

Keep:

```text
RouteArm:
    Shape -> ...
```

as the semantic declaration.

The route planner may query:

```text
SubtypeDomain(Shape)
```

and specialize its **execution plan**.

Thus:

```text
semantic route set
```

stays stable when possible, while:

```text
specialized dispatch plan
```

may change as sealed-hierarchy structure changes.

This preserves the important semantic/optimization separation.

---

# 34. This also avoids code-size explosion

A sealed hierarchy with 50 leaves should not automatically turn every:

```telos
f(_ x: Root)
```

arm into 50 artifact arms.

Instead:

```text
one semantic arm
```

can have:

```text
one nominal subtype test
```

or, where useful:

```text
specialized finite branches
```

inside the compiled plan.

The planner chooses based on cost.

Again:

> **Hierarchy closure is optimization information, not source-arm multiplication.**

---

# 35. Final-by-default classes substantially increase Telos's optimization ceiling in practice

In the previous analysis, the theoretical maximum already reached:

```text
direct + inline
```

like Rust/C++/Swift.

This change does not raise that mathematical maximum—zero dispatch is still zero.

What it changes is **how frequently Telos can reach the maximum**.

Before:

```text
ordinary class reference
    potentially virtual
```

After:

```text
ordinary class reference
    exact by default
```

So the expected spectrum shifts from:

```text
lots of virtual receiver dispatch
+
some static calls
```

toward:

```text
mostly exact receiver binding
+
route discrimination only where deliberately requested
+
open receiver dispatch only behind explicit base classes
```

That's a significant architectural improvement.

---

# 36. `base` becomes an explicit optimization boundary

This is valuable enough that I would treat `base` as a semantic signal to both programmer and compiler.

Writing:

```telos
base class Plugin
```

means the author deliberately accepts:

- open nominal extension;
- open receiver dispatch;
- potential subclass route specialization;
- reduced exhaustiveness;
- stronger world/versioning constraints.

Whereas:

```telos
sealed class Plugin
```

means:

- polymorphism is desired;
- but the subtype universe is intentionally bounded;
- whole-hierarchy analysis is permitted.

And:

```telos
class Plugin
```

means:

- no nominal receiver polymorphism at all.

This is much clearer than languages where everything is technically inheritable and optimizers merely hope a subclass does not appear.

---

# 37. The dispatch optimizer then has two independent lattices

## Receiver resolution

```text
Open
  ↓
Finite sealed domain
  ↓
Exact
```

## Arm resolution

```text
Dynamic boundary
  ↓
Known route set
  ↓
Specialized route plan
  ↓
Known arm
```

Their cross product gives the actual strategy.

For example:

| Receiver | Arm | Lowering |
|---|---|---|
| exact | exact | direct |
| exact | finite | argument discriminator |
| sealed finite | exact | receiver discriminator |
| sealed finite | finite | fused decision DAG |
| open | exact | virtual receiver dispatch |
| open | finite | receiver dispatch → route plan |
| dynamic | dynamic | full dynamic boundary |

This is a much more accurate architecture than one generic `InvokeVirtual`.

---

# 38. I would represent this explicitly in typed IR

Something like:

```rust
struct TypedSend {
    site: SendSiteId,

    receiver: ExprId,
    receiver_domain: ReceiverDomain,

    selector: SelectorId,

    arguments: Arc<[ExprId]>,
    caller_pack: TypeId,
    expected_result: TypeId,
    fixed_generics: GenericArgs,

    route_contract: RouteContractId,
    strategy: DispatchStrategy,
}
```

And:

```rust
enum DispatchStrategy {
    Direct {
        arm: RouteArmId,
    },

    ArgumentSelecting {
        route: EffectiveRouteSetId,
        plan: DispatchPlanId,
    },

    ReceiverSelecting {
        hierarchy: SealedHierarchyId,
        plan: DispatchPlanId,
    },

    FusedSelecting {
        hierarchy: SealedHierarchyId,
        plan: DispatchPlanId,
    },

    Virtual {
        selector: SelectorId,
    },

    VirtualSelecting {
        selector: SelectorId,
        static_contract: RouteContractId,
    },

    Dynamic {
        site: DynamicSendSiteId,
    },
}
```

Then optimization becomes progressive specialization rather than a binary virtual/nonvirtual rewrite.

---

# 39. One important terminology recommendation

I would avoid calling ordinary:

```telos
class C
```

a “sealed class.”

It is **final**.

And reserve:

```telos
sealed class S
```

for an actual finite hierarchy.

The concepts are related but materially different:

```text
final
    zero descendants

sealed
    known finite descendant universe

base
    potentially unbounded descendant universe
```

That vocabulary makes dispatch reasoning much easier.

---

# 40. Proposed normative invariants

I would fold something close to these into `TELOS-NEXT`:

| ID | Requirement |
|---|---|
| `CLASS-FINAL-DEFAULT` | An unmodified `class` is non-inheritable. |
| `CLASS-BASE-OPEN` | `base class` permits nominal subclasses subject to ordinary access/coherence. |
| `CLASS-SEALED` | `sealed class` permits subclasses only within its seal domain. |
| `SEALED-DOMAIN-PACKAGE` | A sealed hierarchy's seal domain is the declaring package artifact. |
| `SEALED-TRANSITIVE` | Every descendant of a sealed root remains in the same sealed hierarchy. |
| `SEALED-NO-BASE-DESCENDANT` | A descendant of a sealed root cannot be declared `base`. |
| `SEALED-CHILD` | A sealed parent may have final or sealed children only. |
| `SEALED-SUBTREE` | A sealed class may descend from an open `base` class, closing that subtree. |
| `SEALED-NOT-ABSTRACT` | Sealing and direct constructibility are independent. |
| `SURF-HIERARCHY-ORTHOGONAL` | Surface-tail openness and subtype-domain openness are distinct facts. |
| `DOMAIN-FINAL` | The nominal subtype domain of a final class contains only that exact class. |
| `DOMAIN-SEALED` | The nominal subtype domain of a sealed class is finite and compiler-enumerable. |
| `DOMAIN-BASE` | The nominal subtype domain of a base class is open. |
| `ROUTE-SEALED-SPLIT` | Static route coverage may atomize a sealed class domain under the ordinary split budget. |
| `DISPATCH-HIERARCHY-PLAN` | Dispatch plans may specialize using final/sealed receiver-domain evidence. |
| `SEALED-WORLD-COMPAT` | World publication preserves all loaded sealed-hierarchy completeness assumptions. |
| `SEALED-ARTIFACT` | `.telosc` carries portable inheritance policy and sealed-hierarchy certificates. |
| `CLASS-FINAL-NOT-ROUTE-FINAL` | Class non-inheritability does not itself prohibit independently legal `impl` route contributions. |

That last invariant is particularly important.

---

# 41. Implementation sequence relative to typed route sets

I would **not** postpone this until after route-set optimization.

It belongs underneath typed dispatch.

### Stage 1 — class declaration semantics

Add:

```text
Final
Base
Sealed
```

to class semantic metadata.

Make plain `class` final.

Reject subclassing of final classes.

---

### Stage 2 — sealed-domain construction

At package semantic assembly:

```text
collect inheritance edges
→ verify seal ownership
→ reject base escape
→ construct transitive closure
→ fingerprint hierarchy
```

Persist that as a semantic product.

---

### Stage 3 — subtype-domain queries

Implement:

```text
ReceiverDomain<T>
SealedHierarchy<T>
```

independently of surfaces.

Use them in narrowing/exhaustiveness/type relations.

---

### Stage 4 — route coverage integration

Extend atom splitting from:

```text
unions
sealed sums
```

to:

```text
sealed class domains
```

while preserving the same deterministic budget.

---

### Stage 5 — receiver dispatch planning

Before sophisticated route-arm optimization, teach the compiler:

```text
final receiver → exact entry
sealed receiver → finite entry plan
base receiver → virtual entry
```

---

### Stage 6 — fused receiver + arm plans

Once typed route sets land, let `DispatchPlanner` jointly optimize:

```text
receiver-domain tests
+
argument-route tests
```

into a single DAG.

This is the important optimization payoff.

---

### Stage 7 — `.telosc` and incrementality

Persist:

```text
InheritancePolicy
SealedHierarchy
HierarchyFingerprint
```

and make route/exhaustiveness/dispatch queries depend on them exactly.

---

### Stage 8 — world compatibility

Add hierarchy completeness assumptions to candidate-world validation.

Only after that should live reloading be allowed to alter a sealed hierarchy.

---

# 42. The resulting Telos object model becomes very coherent

The final model is attractive because each keyword states a strong semantic contract:

```telos
class Point
```

> This exact class is the complete nominal type.

```telos
sealed class Expr
```

> This is a polymorphic type, but the complete nominal subtype universe is controlled and known.

```telos
base class ObjectModel
```

> This is an intentional extension point. Future nominal subtypes must be assumed.

And then route sets add a separate axis:

```telos
f(_ x: A)
f(_ x: B)
```

> Runtime argument type can choose among statically certified arms.

So the two mechanisms compose cleanly:

```text
nominal hierarchy
    determines possible receiver implementations

route set
    determines possible argument-selected implementations
```

The compiler can statically collapse either axis independently.

---

# Conclusion

I would adopt the proposal essentially as stated, with one strong refinement:

> **`sealed` should be package-scoped, transitive hierarchy closure, and a sealed hierarchy must not contain a `base` escape.**

That produces a very useful three-tier nominal model:

```text
class
    exact / final / singleton receiver domain

sealed class
    finite / closed polymorphic receiver domain

base class
    open polymorphic receiver domain
```

For typed dispatch, this is close to ideal.

It means that **ordinary classes eliminate receiver polymorphism by default**. `sealed` classes turn receiver polymorphism into a finite compile-time planning problem. Only `base` classes retain genuinely open receiver dispatch.

Combined with route sets, Telos can therefore progressively eliminate:

```text
receiver lookup
→ receiver discrimination
→ generic inference
→ route discrimination
→ indirect call
```

until the remaining execution is as small as the actual runtime uncertainty permits.

The most important compiler consequence is that `ReceiverDomain` and `EffectiveRouteSet` should become two separate first-class semantic inputs to `DispatchPlanner`. Once those exist, the optimizer can fuse sealed-hierarchy selection and typed arm selection into one statically certified decision DAG rather than stacking conventional virtual dispatch on top of runtime overload resolution.