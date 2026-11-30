# Typed Dispatch and Route Sets: Architectural Precedents and Implications for Telos

## Executive conclusion

The external evidence strongly reinforces the direction in `TELOS-NEXT`, but it also sharpens one architectural point:

> **Telos should not implement typed route sets as a runtime multimethod search facility. It should implement them as a statically certified dispatch algebra that is compiled into an executable discriminator.**

The closest precedents are not Java/C++ overloads. Those choose an overload from **static argument types** and then perform ordinary receiver dispatch. Telos explicitly has different semantics: a multi-arm selector is one route set, the exact receiver specialization and captured world determine the effective set, and the **reified runtime argument types choose the arm**. TELOS-NEXT

Architecturally, the strongest precedents divide into complementary groups:

| Precedent | What Telos should take from it |
|---|---|
| **Dylan** | Sealed dispatch domains, explicit extensibility boundaries, direct binding when a domain is known closed, cached multidispatch otherwise |
| **Cecil / Chambers–Chen** | Compile multidispatch to a **lookup DAG + optimized decision trees**, and prune the graph using static type information |
| **Julia** | Runtime-type multiple dispatch, method-table specialization/caching, world-relative behavior — plus a warning about method invalidation |
| **MultiJava / open multimethod C++** | Separate compilation plus **link-time global coherence checking** where independent contributions meet |
| **Rust** | Coherence/orphan reasoning, conservative reasoning about potentially future impls, proof-oriented semantic queries |
| **Swift** | Rich constraint/type-analysis products separated from SIL/runtime dispatch; vtable and witness-table representations for already-resolved dynamic choices |
| **Rust + Swift compiler architecture** | Fine-grained dependency queries and persisted dependency graphs |
| **CLOS** | Separate *applicable method computation*, *effective method construction*, and cached discriminating functions |
| **JVM `invokedynamic` / .NET DLR** | Typed call-site objects, compiled guards, polymorphic caches, invalidation points |
| **LLVM devirtualization** | Direct binding is sound only when the optimization has a valid **closed-world/visibility assumption** |

The resulting Telos architecture should therefore have **three deliberately separate products**:

```text
semantic route set
    ↓
certified dispatch plan
    ↓
runtime dispatch entry
```

They must not be collapsed into a single mutable method table.

---

# 1. Telos's semantic target, restated precisely

The active proposal already has the right abstract semantics.

A selector owns one route-set entry. Runtime arguments do not select among unrelated selector declarations; they select an **arm within that entry**. The exact receiver specialization is resolved first, route generics are instantiated, conditional guards are applied, and the least admitting arm is selected from the remaining set. TELOS-NEXT

For a multi-arm selector, the specification intentionally lowers that entry to one dictionary method — a compiler-owned head — while individual arms remain code objects outside the method dictionary. Decision trees, caches and direct binding are permitted only as optimizations of that semantic type match. TELOS-NEXT

That puts Telos somewhere between Julia/Dylan-style generic functions and conventional object-method dispatch:

```text
ordinary object dispatch
receiver → selector → method

Telos route dispatch
receiver exact type + world
      ↓
selector → effective route set
      ↓
reified argument types
      ↓
least applicable arm
      ↓
real method body
```

Critically, a statically proven multi-arm send is **not supposed to perform runtime type checking in the defensive sense**. Static `ROUTE-COVER` has already proved that all statically admitted values are covered. The remaining runtime operation is selection. `TELOS-NEXT` explicitly calls this a `Selecting` send: its arguments and result are already proven, and runtime merely chooses the arm. TELOS-NEXT

That distinction should drive the implementation.

---

# 2. Java and C++: useful mainly as a counterexample

Java and C++ have two largely separate mechanisms:

```text
static overload resolution
        +
runtime receiver overriding
```

In Java, compilation finds accessible/applicable overloads and selects the most specific declaration. That selected declaration's descriptor is then what participates in runtime virtual dispatch. In other words, adding an overload later does not retroactively cause already-compiled callers to choose it; the overload decision was made from source-level static types during compilation. [Oracle Documentation](https://docs.oracle.com/javase/specs/jls/se17/html/jls-15.html?utm_source=chatgpt.com)

C++ similarly constructs a candidate set, filters viable functions, and chooses one best viable function at compile time. Virtual dispatch can subsequently choose a final overrider for the already-selected virtual function. [en.cppreference.com](https://en.cppreference.com/cpp/language/overload_resolution?utm_source=chatgpt.com)

This is **not** what Telos should do.

Consider:

```telos
class NumberPrinter {
  print(_ x: Number) -> String { ... }
  print(_ x: Int)    -> String { ... }
}

let x: Number = obtainInt()
printer.print(x)
```

Java-like overload semantics would bind `print(Number)` from `x`'s static type.

Telos route semantics require the runtime `Int` arm.

Therefore an implementation such as:

```text
checker chooses one overload
       ↓
normal virtual call
```

would be semantically wrong.

### Implication

The current semantic checker must not produce a `CallableId` as the definitive result of a proven multi-arm call.

It should produce something closer to:

```rust
TypedRouteInvocation {
    effective_route: RouteSetId,
    static_coverage: CoverageProofId,
    static_result: TypeId,
    generic_arguments: GenericArgs,
    strategy: ...,
}
```

A `CallableId` may be present only when static reasoning proves that one arm will necessarily be selected.

Java/C++ are still useful as precedents for ordinary single-arm dispatch and devirtualization, but not for the core route semantics.

---

# 3. Swift: an important warning about overload inference

Swift has one of the richer production overload-resolution engines. Its checker:

1. generates constraints;
2. solves them;
3. compares alternative solutions;
4. applies the winning solution to produce a fully typed expression.

Overloaded references introduce disjunctions into the constraint system; the solver explores possible choices and ranks successful solutions. Swift acknowledges that such solving has exponential worst-case behavior and therefore uses numerous heuristics and deliberately limits inference scope. [GitHub](https://github.com/swiftlang/swift/blob/main/docs/TypeChecker.md)

That is useful for Telos **ordinary expression inference**, but it would be a poor model for route selection.

`TELOS-NEXT` already makes the better decision:

- route-arm choice does not depend on the expected result;
- implicit conversions do not participate;
- multi-arm arguments generally synthesize independently;
- there is no per-arm inference backtracking.

This avoids turning every routed send into a Swift-style constraint-search problem.

## 3.1 Why this matters enormously

Suppose:

```telos
f(_ x: Int)    -> A
f(_ x: String) -> B
```

and:

```telos
f([])
```

If an empty literal could be elaborated differently under each arm, route resolution would become:

```text
try arm A
  infer literal
  solve constraints
  maybe success

try arm B
  infer literal differently
  solve constraints
  maybe success

rank successful interpretations
```

That is no longer type dispatch. It is general contextual overload search.

The specification correctly rejects such cases unless the argument can synthesize or every arm provides the same expected slot type.

### Telos implication

Maintain an extremely sharp boundary:

```text
expression elaboration
    ↓
one argument type per expression
    ↓
route coverage / runtime selection
```

Do not make the route solver a second expression solver.

This will make route semantics more predictable **and** drastically reduce compiler complexity.

---

# 4. Swift SIL: semantic resolution versus executable dispatch tables

Swift's later compiler pipeline is a much better precedent.

After type checking, Swift lowers into SIL, where class dynamic dispatch is represented explicitly through vtables. A `sil_vtable` maps visible method declarations to actual SIL implementations. Protocol/generic dispatch is represented through witness tables, which map protocol requirements to implementing functions and associated-type/conformance evidence. [GitHub](https://github.com/swiftlang/swift/blob/main/docs/SIL/SIL.md)

This separation is highly relevant to Telos:

```text
semantic/type layer
    establishes valid behavior

lowered IR
    records exact dispatch operation

runtime tables
    perform only the remaining dynamic choice
```

Telos needs the equivalent boundary.

### Proposed equivalent

```text
Semantic world

RouteSet
RouteArm
RouteCoverage
RouteSubtyping
RouteCoherence
ApplicabilityPredicate
        │
        ▼
Typed compiler IR

DirectArmCall
VirtualRouteCall
SelectingRouteCall
DynamicRouteCall
BilateralRouteCall
        │
        ▼
Runtime world

EntryTable
RouteHead
DispatchPlan
ExecutableArm
```

Do not make the runtime `MethodObject` itself the canonical representation of the semantic route set.

That would be analogous to trying to use Swift's vtable as the protocol/type checker.

---

# 5. Dylan: probably the closest architectural precedent

Dylan is exceptionally relevant because it combines:

- generic functions;
- multiple dispatch;
- static type information;
- library-level extensibility;
- sealing;
- compiled code;
- dispatch caching.

Its **sealed domain** mechanism lets a library guarantee that no future method or class can alter dispatch for a particular slice of a generic function's domain. Once that is guaranteed, the compiler may directly call the selected method with no runtime dispatch. Dylan can leave other domains open simultaneously. [package.opendylan.org](https://package.opendylan.org/dylan-programming-book/perform.html)

This is very close to the architectural property Telos gets from closed declarations plus controlled implementation ownership.

## 5.1 The key Dylan lesson

Dylan does not equate:

```text
generic function is globally open
```

with:

```text
every call requires maximally dynamic dispatch
```

Instead it allows particular domains to be proven invariant.

Telos should generalize that idea much more aggressively.

A Telos route region can potentially be classified as:

```rust
enum DispatchStability {
    Exact,
    DomainClosed,
    WorldStable,
    WorldGuarded,
    Live,
}
```

For an exact or certified closed region:

```text
static receiver region
+
static argument region
+
route certificate
        ↓
known unique arm
        ↓
direct call
```

For less specific types:

```text
known effective route
+
runtime argument type
        ↓
compiled discriminator
```

Only genuinely dynamic cases need full world-relative lookup.

## 5.2 Dispatch caching

Dylan also describes two levels of caching:

- a generic-function cache mapping argument-class combinations to applicable methods;
- **call-site caching**, exploiting the observation that a particular program location usually sees a small number of type tuples. [package.opendylan.org](https://package.opendylan.org/dylan-programming-book/perform.html)

That maps almost perfectly to the two-level cache proposed for Telos:

```text
Entry cache
(world, receiver exact type, selector)
    → effective route/head

Selection cache
(entry, G, argument TypeIds...)
    → selected RouteArm
```

Telos can do better than Dylan in many cases because the effective sets are statically certified before publication.

---

# 6. Julia: the most important semantic precedent — and the most important warning

Julia's method model is directly relevant.

Every Julia function is a generic function with a method table. For a call `f(x, y)`, lookup conceptually forms a tuple type containing the function and the runtime argument types and searches the method table. Results may be cached. [docs.julialang.org](https://docs.julialang.org/en/v1/devdocs/functions/)

This gives Julia the core property Telos also wants:

> runtime types determine the most specific applicable method.

Julia's implementation is also optimized around empirical dispatch patterns. Its documentation notes that most dynamically dispatched calls have one or two arguments and often can be resolved heavily from the first argument, so method-table lookup uses a left-to-right decision structure for efficient nearest-neighbor searching. [docs.julialang.org](https://docs.julialang.org/en/v1/devdocs/functions/)

There is an obvious correspondence:

```text
Julia
runtime type tuple → MethodTable → most specific method

Telos
receiver-specialized RouteSet + argument type pack
                → least arm
```

But Telos has stronger static guarantees.

## 6.1 Where Telos should deliberately diverge from Julia

Julia permits a method table to be extended at runtime. This causes a difficult invalidation problem.

If the compiler specialized code under an assumption such as:

```text
for these input types, method M is selected
```

a newly defined more-specific method may make that assumption false.

Julia therefore tracks dependencies and invalidates compiled method instances when method-table changes undermine earlier inference assumptions. Julia's compiler team has documented how such invalidations historically caused substantial recompilation and latency. [The Julia Programming Language](https://julialang.org/blog/2020/08/invalidations/?utm_source=chatgpt.com)

Telos should avoid inheriting this cost.

There is no reason for:

```text
add one route arm
    ↓
discover arbitrary compiled callers which inferred something from it
    ↓
invalidate huge portions of executable code
```

to be the normal architecture.

Instead, new route contributions should create a **candidate dispatch world**.

The candidate world is checked against the static contracts of loaded code before publication.

That is exactly the direction of `WORLD-STATIC-COMPAT`: a candidate may be published without recompilation only if existing coverage, route subtyping, result covariance, monotonicity, final/direct-binding assumptions and related certificates remain valid. Otherwise publication is rejected. TELOS-NEXT

This is a significant improvement over unrestricted Julia-style invalidation.

---

# 7. Julia world age versus Telos `DispatchWorld`

Julia solved another hard problem with **world age**.

New method definitions belong to a newer method-table world. Already-running code continues observing the method world in which it was executing; future top-level calls may observe the newer world. This allows Julia's compiler to make assumptions without every currently executing call suddenly acquiring new methods halfway through execution. [docs.julialang.org](https://docs.julialang.org/en/v1/manual/methods/?utm_source=chatgpt.com)

`TELOS-NEXT` has independently arrived at a cleaner, more explicit variation:

- published worlds are immutable;
- candidate worlds are validated before atomic publication;
- one live send captures one world;
- every behavior-sensitive operation within that send uses that same world;
- nested sends independently capture the newest published world. TELOS-NEXT

This is excellent.

## 7.1 Implementation implication: make world capture concrete

I would encode world capture in invocation state, not leave it as an ambient VM convention.

Conceptually:

```rust
struct SendContext {
    world: Arc<DispatchWorld>,
    caller: CallContext,
}
```

A routed invocation then cannot accidentally consult a newer world while:

- resolving the entry;
- evaluating a conditional route guard;
- selecting the arm;
- checking finality;
- validating target authority.

This will prevent a whole class of subtle mixed-world bugs.

## 7.2 But avoid Julia-style linear-world assumptions

Julia's world age implementation is historically counter-like, although current documentation cautions against depending on a simple integer model.

Telos should make the semantic identity opaque from the beginning:

```rust
struct DispatchWorldId(Fingerprint128);
```

or a generation handle plus a semantic fingerprint.

Consumers should ask:

```text
same world?
compatible world?
supersedes world?
```

rather than relying on numeric arithmetic.

---

# 8. CLOS: separate the discriminating function from methods

CLOS is dynamically much more open than Telos, but its architecture contains a very useful abstraction.

For a generic function call, CLOS conceptually:

1. determines applicable methods;
2. orders them by precedence;
3. constructs an **effective method**;
4. invokes that effective method. [CMU School of Computer Science](https://www.cs.cmu.edu/Groups/AI/html/hyperspec/HyperSpec/Body/sec_7-6-6.html?utm_source=chatgpt.com)

The Metaobject Protocol explicitly recognizes that applicability based on argument classes may be memoized. `compute-applicable-methods-using-classes` exists specifically so class-only dispatch rules can participate in implementation caching. [lisp-docs.github.io](https://lisp-docs.github.io/cl-language-reference/meta-object-protocol/dictionary/compute-applicable-methods-using-classes?utm_source=chatgpt.com)

The especially useful architectural insight is:

```text
method definitions
≠
discriminating function
≠
effective method
```

Telos should adopt exactly that distinction.

### Telos equivalent

```text
RouteArm
    user implementation

EffectiveRouteSet
    semantic set of eligible implementations

DispatchPlan
    discriminating function

RouteHead
    executable entry exposing the plan

Selected arm
    effective implementation for this invocation
```

That is much cleaner than turning every arm into a runtime dictionary method and making the dictionary implement overload resolution.

CLOS permits user customization of method selection. Telos should **not** adopt that part. The route algebra must remain compiler-owned to preserve static soundness.

---

# 9. Cecil and Chambers–Chen: the strongest runtime implementation precedent

The 1999 Chambers–Chen work on efficient multiple/predicate dispatch is almost a direct blueprint for the execution half of Telos route sets.

Their compiler:

1. reduces richer dispatch conditions into a simpler multimethod model;
2. constructs a **lookup DAG** for multiple dispatch;
3. implements individual discriminator steps as optimized decision trees;
4. combines identity checks, class-range tests and table lookup;
5. uses static type information to prune unreachable DAG paths;
6. can use profile information to optimize path ordering. [pldb.kirancodes.me](https://pldb.kirancodes.me/p/conf/oopsla/ChambersC99?utm_source=chatgpt.com)

This is much more appropriate to Telos than a naive loop such as:

```rust
for arm in route_set.arms() {
    if arm.accepts(args) {
        ...
    }
}
```

## 9.1 Recommended Telos plan compiler

The baseline semantic IR should be independent of a particular decision-tree strategy:

```rust
enum RoutePlanNode {
    Test {
        predicate: RuntimeTypePredicate,
        yes: NodeId,
        no: NodeId,
    },

    Select(RouteArmId),
}
```

But the planner should optimize those nodes.

Possible discriminator operations:

```rust
enum RuntimeTypePredicate {
    ExactType {
        slot: u16,
        ty: TypeId,
    },

    NominalSubtype {
        slot: u16,
        class: ClassId,
    },

    TraitConformance {
        slot: u16,
        witness: TraitKey,
    },

    AppliedType {
        slot: u16,
        constructor: TypeConstructorId,
        args: AppliedPatternId,
    },

    Intersection {
        slot: u16,
        predicate: PredicateProgramId,
    },
}
```

The semantic definition remains:

```text
choose the unique least admitting arm
```

The DAG is only an implementation of that function.

That is precisely consistent with `ROUTE-OPT-NOT-SEMANTICS`. TELOS-NEXT

## 9.2 Exploit static call-site information

A generic route plan may contain:

```text
Any
├── Number
│   ├── Int
│   └── Float
└── String
```

At a caller whose static argument type is `Number`, the compiler can specialize the plan to:

```text
Number
├── Int
├── Float
└── generic Number
```

No `String` test is necessary.

This should be treated as **partial evaluation of a certified discriminator**.

It is safer than inventing a different call-site overload algorithm.

---

# 10. A practical route-plan strategy: discriminator trees, not matrices

Several historical multimethod implementations have explored full dispatch matrices.

For a two-argument multimethod with concrete class IDs, a matrix can make dispatch approximately:

```text
table[leftClass][rightClass] → function
```

This is attractive for very small closed domains, and open-multimethod research has demonstrated constant-time implementations. Link-time analysis can also detect ambiguities and produce efficient tables. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S016764230900094X?utm_source=chatgpt.com)

But a general Telos route system includes:

- generic applications;
- traits;
- structural/protocol forms;
- unions and intersections;
- conditional `where` guards;
- reified generic receiver arguments;
- multiple discriminating slots.

A Cartesian dispatch matrix is therefore not a viable universal representation.

For \(d\) discriminating positions and \(n_i\) concrete possibilities at each position, naive table size approaches:

\[
\prod_{i=1}^{d} n_i
\]

That becomes pathological quickly.

### Recommendation

Use three representations opportunistically:

```text
1 arm
    direct method

small finite dense route set
    compressed table or switch

general route set
    decision DAG
```

The choice belongs in `DispatchPlanner`, not in semantic analysis.

---

# 11. MultiJava: modular multidispatch and separate compilation

MultiJava was specifically designed to preserve modular static type checking and compilation while adding symmetric multiple dispatch and open classes. Its design is important because it confronted the exact problem Telos artifacts will confront:

> How can independently compiled contributions safely participate in one multimethod family?

The MultiJava work emphasizes modular checks and a compilation strategy that incurs additional runtime machinery only where multiple dispatch/open extensions are actually used. [web.cs.ucla.edu](https://web.cs.ucla.edu/~todd/research/pub.php?id=toplas06\&utm_source=chatgpt.com)

MultiJava required substantial restrictions to guarantee that independently compiled methods could not later combine into an ambiguity that no individual compilation unit had seen.

Telos has more freedom.

## 11.1 Telos can defer global coherence to link/world construction

`TELOS-NEXT` explicitly requires every effective merged route set to be checked again when a dispatch world is linked or loaded. Independent contributions that become ambiguous together cause link/load failure, not a mysterious runtime ambiguity. TELOS-NEXT

This is the correct architecture.

A package artifact therefore does not need to prove:

```text
this route can never conflict with any future package
```

It needs to prove:

```text
this contribution is internally valid

and

its exported semantic contract is sufficient
for a future linker to check composition
```

Then:

```text
package A contribution
package B contribution
package C contribution
        ↓
candidate-world composition
        ↓
ROUTE-LINK-CHECK
        ↓
effective route certificate
```

This enables substantially more extensibility than MultiJava's purely modular restrictions while preserving runtime safety.

---

# 12. C++ open multimethod research: move global ambiguity detection to link time

Open-multimethod research for C++ reached a similar result from another direction: some ambiguity questions depend on the complete linked program rather than on one compilation unit.

The model implementations use link-time analysis to resolve and reject ambiguities and report constant-time runtime dispatch after suitable preprocessing. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S016764230900094X?utm_source=chatgpt.com)

This maps strongly onto Telos's `.telosc` architecture.

### Compilation-unit artifact

Store:

```text
declared arms
generic constraints
route types
owner identity
conditional guard IR
required type relations
executable arm reference
```

### Link-stage semantic product

Construct:

```text
effective arms
inheritance composition
trait/impl contributions
guard applicability template
coherence certificate
route-subtyping certificate
dispatch plan
```

### Runtime

Execute:

```text
already validated route plan
```

Never perform link-level ambiguity detection lazily at the first call.

That would turn a compile/link error into a runtime error and undermine `ROUTE-COVER`.

---

# 13. Rust coherence: a direct precedent for route-set admission

Rust's trait coherence implementation is very useful for the **static** half of the Telos problem.

Rust checks for overlapping implementations and combines that with orphan/coherence restrictions about which implementations may legally exist. Importantly, coherence cannot simply inspect the implementations currently visible and conclude they are disjoint: it has to reason about implementations that upstream/downstream crates could legally add. [Rust Compiler Development Guide](https://rustc-dev-guide.rust-lang.org/coherence.html)

That is very close to Telos's distinction between:

```text
provably disjoint
```

and:

```text
currently no known common subtype
```

For open traits, the latter is not enough.

## 13.1 Telos should have a dedicated `OverlapProof`

Rather than APIs such as:

```rust
fn overlaps(a: TypeId, b: TypeId) -> bool
```

use proof-bearing results:

```rust
enum OverlapResult {
    Disjoint(DisjointProof),
    Overlap(OverlapWitness),
    Unknown(UnknownOverlapReason),
}
```

`Unknown` must be treated conservatively as potential overlap for route admission.

This prevents a future optimization from accidentally turning lack of evidence into a proof of disjointness.

## 13.2 Pairwise comparison is acceptable initially

Rust's documentation notes that overlap checking often performs pairwise comparisons and is effectively \(O(n^2)\) for small sets. [Rust Compiler Development Guide](https://rustc-dev-guide.rust-lang.org/coherence.html)

That is probably acceptable for initial Telos route admission.

Most route sets should be tiny:

```text
1 arm
2 arms
3 arms
occasionally perhaps 5–10
```

For \(n = 10\), 45 pair checks are trivial compared with type-relation solving.

Do not prematurely build an extremely sophisticated interval index for semantic admission.

However, cache each canonical pairwise relation and establish explicit deterministic budgets.

---

# 14. Rust's orphan rule and Telos `ROUTE-ORPHAN`

The parallel is even stronger at ownership boundaries.

Rust uses the orphan rules to prevent arbitrary third-party impl combinations from destroying coherence.

Telos already proposes:

> a module may add an arm only when it owns the trait, receiver, or a type argument.

That is exactly the kind of restriction needed to bound route-composition authority. The final world is still rechecked because two independently legitimate contributions may interact in ways requiring global verification. TELOS-NEXT

### Recommendation

Make `ROUTE-ORPHAN` part of arm admission, not a later visibility or linker check.

The artifact should contain a certified ownership basis such as:

```rust
enum RouteOwnershipBasis {
    OwnsReceiver(TypeConstructorId),
    OwnsTrait(TraitId),
    OwnsTypeArgument {
        slot: u16,
        constructor: TypeConstructorId,
    },
}
```

Then the loader can cheaply verify that the persisted contribution was legally publishable.

---

# 15. Rust incremental queries: almost exactly the model Telos now needs

The Rust compiler persists query results and a dependency DAG. Its red-green algorithm can retain a downstream query as reusable when an upstream input was recomputed but produced the same semantic value. [Rust Compiler Development Guide](https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation.html)

This is extremely important for route sets.

Suppose:

```text
source arm declaration changes location
        ↓
RouteArm query reruns
        ↓
semantic RouteArm is identical
        ↓
EffectiveRouteSet stays green
        ↓
Coverage stays green
        ↓
callers stay green
```

Likewise:

```text
body edit
        ↓
CallableBody changes
RouteArmContract unchanged
        ↓
route coherence remains green
        ↓
callers do not re-typecheck
```

This is materially better than invalidating on source fingerprints or whole declaration surfaces.

## 15.1 The semantic product is what should be fingerprinted

The dependency graph should look roughly like:

```text
TypeRelation(A, B)
          │
          ├──────────────┐
          ▼              ▼
ArmOverlap(A,B)     ArmSpecificity(A,B)
          │              │
          └──────┬───────┘
                 ▼
        RouteCoherence(Set)
                 │
          ┌──────┴───────┐
          ▼              ▼
 RouteCoverage(...)   DispatchPlan(...)
          │              │
          ▼              ▼
    TypedSend        RouteHeadCode
```

A source location does not belong in those fingerprints unless location itself affects semantics.

This directly addresses the source-range sensitivity already visible in current LANG014 incremental work.

---

# 16. Swift RequestEvaluator: fine-grained semantic dependency tracking

Swift's RequestEvaluator was introduced partly to reduce dependence on mutable AST state and to make fine-grained compiler dependencies explicit. Lookup requests can act as dependency sinks under higher-level compilation requests, automatically recording what a file actually depended on. [GitHub](https://github.com/swiftlang/swift/blob/main/docs/RequestEvaluator.md)

Telos is already moving toward a similar query-oriented semantic architecture.

The route-set work should embrace it completely rather than temporarily computing overloads imperatively inside `expression.rs`.

Bad:

```rust
check_send(...) {
    walk_class_hierarchy();
    gather_methods();
    solve_overlap();
    infer_generics();
    ...
}
```

Better:

```rust
let entry =
    db.effective_route(receiver, selector)?;

let application =
    db.route_application(
        entry,
        caller_pack,
        fixed_generics
    )?;
```

The second formulation exposes exact reusable dependencies.

---

# 17. JVM `invokedynamic`: call sites as typed binding objects

`invokedynamic` offers another useful runtime precedent.

The bytecode instruction carries a fixed method descriptor — arity, argument types and result type — while a bootstrap method computes a `CallSite` target. A constant call site can become permanently linked; a mutable call site allows the target to change. JVM optimizers may speculatively inline stable mutable targets and invalidate assumptions when the call-site target changes. [cr.openjdk.org](https://cr.openjdk.org/~jrose/jvm/mutable-call-site.html?utm_source=chatgpt.com)

The analogy to Telos is strong:

```text
invokedynamic descriptor
≈
Telos call-site contract A → R

CallSite target
≈
route-head / direct target

MutableCallSite / SwitchPoint
≈
world-sensitive direct binding
```

## 17.1 Telos should keep call-site contracts explicit

Do not lower:

```telos
x.render(arg)
```

merely into:

```text
selector + argument registers
```

for dynamic/interceptable sites.

Retain:

```rust
struct SendSiteContract {
    selector: SelectorId,
    caller_pack: TypeId,
    expected_result: TypeId,
    fixed_generics: GenericArgPackId,
}
```

This gives the runtime exactly the information needed for:

- Dynamic boundaries;
- `Message<A,R>`;
- interception;
- checked reflected candidates;
- world compatibility;
- result validation.

It is the typed equivalent of a JVM call-site descriptor.

---

# 18. .NET DLR: polymorphic inline caching as the fallback, not the semantics

The Dynamic Language Runtime uses language-specific binders to create executable rules for dynamic operations and caches those rules at call sites. It supports multiple cache levels and uses runtime type information as guards before reusing an already-compiled binding. [Microsoft Learn](https://learn.microsoft.com/dotnet/framework/reflection-and-codedom/dynamic-language-runtime-overview?utm_source=chatgpt.com)

That is a good implementation precedent for Telos's **Dynamic** sends.

It is not a good semantic model for proven typed sends.

A Telos typed route send already knows:

```text
selector
effective route contract
static coverage
result bound
generic state
```

Therefore the VM does not need to invoke a general binder on a cold miss.

It can execute the precompiled route plan.

Dynamic sends may need a binder-like slow path:

```text
dynamic receiver
    ↓
resolve selector in captured world
    ↓
resolve/infer G
    ↓
choose arm
    ↓
validate result against Site::R
    ↓
cache guarded binding
```

That path can use DLR-like PICs.

---

# 19. LLVM devirtualization: direct calls need a visibility proof

LLVM whole-program devirtualization only performs aggressive assumptions when it has sufficient visibility into the relevant class hierarchy/type metadata. Otherwise a future external implementation could invalidate the assumption. [llvm.org](https://www.llvm.org/docs/TypeMetadata.html?utm_source=chatgpt.com)

This directly answers one of Telos's major implementation questions:

> When may a selecting route send become a direct call?

Not simply when the compiler sees one currently applicable arm.

It may directly bind when it has a certificate that:

```text
for all runtime values permitted at this call site
and all behavior visible under the required world policy,
selectedArm = A
```

That might follow from:

- exact receiver type;
- exact argument types;
- `final`;
- a sealed route region;
- a sealed dispatch world;
- a world-specific binding guarded by `DispatchWorldId`.

### Proposed lowering

```rust
enum RouteLowering {
    Direct {
        arm: RouteArmId,
    },

    GuardedDirect {
        expected_world: DispatchWorldId,
        arm: RouteArmId,
        fallback: DispatchPlanId,
    },

    Selecting {
        plan: DispatchPlanId,
    },

    VirtualSelecting {
        entry: DispatchEntryKey,
    },
}
```

The important thing is that the proof behind `Direct` is retained as a dependency.

---

# 20. The strongest synthesized architecture for Telos

The precedents converge on a very specific design.

## 20.1 Layer A — declaration contributions

Raw semantic contributions:

```rust
struct RouteArmContribution {
    id: StableRouteArmId,

    owner: BehaviorOwner,
    selector: Selector,

    binder: CanonicalBinder,
    parameter_pack: TypeId,
    result: TypeId,

    guard: ApplicabilityPredicate,
    callable: CallableId,

    provenance: RouteProvenance,
}
```

These are package-local and independently serializable.

---

## 20.2 Layer B — effective semantic route set

After inheritance/impl/world composition:

```rust
struct EffectiveRouteSet {
    id: RouteSetId,

    receiver: ReceiverSpecialization,
    selector: Selector,
    side: DispatchSide,

    binder: CanonicalBinder,
    arms: Arc<[EffectiveRouteArm]>,

    relation_graph: RoutePartialOrder,
    certificate: RouteCoherenceCertificate,

    semantic_fingerprint: Fingerprint128,
}
```

This is the **semantic authority**.

The `arms` order may be canonical for determinism, but source order has no dispatch meaning.

---

## 20.3 Layer C — route application product

For a static call region:

```rust
struct RouteApplication {
    route: RouteSetId,

    caller_pack: TypeId,
    fixed_generics: GenericArgPack,

    coverage: CoverageCertificate,
    result: TypeId,

    static_selected_arm: Option<RouteArmId>,
}
```

This is what `Applies`, `RouteFor` and `ResultFor` should consume.

---

## 20.4 Layer D — executable discriminator

```rust
struct DispatchPlan {
    route: RouteSetId,
    generic_mode: GenericPlan,
    nodes: Arc<[DispatchNode]>,
    entry: NodeId,

    plan_fingerprint: Fingerprint128,
}
```

The plan is derived from the route contract.

Different optimizer versions may produce different plans for the same route set.

---

## 20.5 Layer E — route head

For multi-arm entries only:

```text
method dictionary

#add(_)
    ↓
RouteHead(plan = P17)
```

The arms themselves remain executable targets referenced from the head.

This directly implements the specification's lowering rule. TELOS-NEXT

---

# 21. Route coherence should be compiled into a partial-order graph

For a route set with parameter packs:

\[
P_1, P_2, \dots, P_n
\]

construct the relation:

\[
P_i \preceq P_j
\iff
P_i <: P_j
\]

The compiler can store the transitive reduction or equivalent compact relation.

For example:

```text
                Any
               /   \
           Number  Text
           /    \
         Int   Float
```

Runtime selection need not rediscover this relationship.

## 21.1 Meet-arm validation

For any pair \(A,B\) that overlap but are unordered:

```text
A ∩ B ≠ Never
A ⊄ B
B ⊄ A
```

there must be an arm \(M\) whose parameter pack is equivalent to the pointwise meet:

\[
P_M \equiv P_A \cap P_B
\]

The result monotonicity constraints then require:

\[
R_M <: R_A
\]

and:

\[
R_M <: R_B
\]

This is precisely the kind of compiler-time structure that makes runtime ambiguity impossible. `TELOS-NEXT` requires exactly this class of ordering/disjointness/meet proof. TELOS-NEXT

### Runtime consequence

The route head never needs:

```rust
if matches_a && matches_b {
    throw AmbiguousDispatch
}
```

There should be no such path in admitted code.

If runtime ambiguity occurs, it is a compiler/linker invariant failure.

---

# 22. Build a plan from the partial order, not source order

A baseline algorithm can be:

```text
1. Remove arms impossible under caller static region.
2. Determine discriminating slots.
3. Score useful predicates.
4. Split candidate set using a predicate.
5. Recurse.
6. At a region with one provably least arm, emit Select.
```

Possible predicate scoring:

\[
score(test)
=
\frac{\text{candidate reduction}}
{\text{runtime cost}}
\]

Initially this can be heuristic.

For example:

```text
slot 0 exact-class test       cheap, high value
nominal superclass test       cheap
sealed-sum variant test       cheap
trait witness test            moderate
generic applied-type test     moderate
structural protocol test      potentially expensive
```

A plan could therefore choose to test a cheap nominal discriminator before a more expensive structural relation even when source declarations appeared in the opposite order.

This is fully semantics-preserving because route ordering is already known independently.

---

# 23. Skip non-discriminating slots

This requirement should be made an implementation invariant.

Suppose every arm has:

```telos
f(_ x: DifferentTypes, context: Context) -> ...
```

`context` cannot influence selection.

The route plan should never test its runtime type.

A planner should calculate:

```rust
DiscriminatingSlots {
    bitset: SmallBitSet
}
```

from the canonical arms.

This matters for setters, labeled arguments and larger pack shapes.

It also preserves an important abstraction: runtime selection depends only on type differences that can alter the least-arm result.

---

# 24. Generic route sets: compile inference separately from selection

One of the most important architectural separations should be:

```text
infer/fix route generic G
           ↓
substitute G into all arms
           ↓
select arm
```

Do not interleave:

```text
try arm 1 → infer G1
try arm 2 → infer G2
rank arms
```

That is the Swift-style search architecture Telos is intentionally avoiding.

### Runtime representation

Compile generic inference to a recipe:

```rust
struct GenericInferencePlan {
    variables: Arc<[GenericParameter]>,
    observations: Arc<[InferenceObservation]>,
    aggregation: Arc<[AggregationRule]>,
}
```

Example:

```telos
map<T>(_ values: List<T>) -> ...
```

might compile roughly to:

```text
observe argument 0
require constructor List
extract argument 0
bind T
```

Then cache:

```text
(route, runtime argument type pack)
    → fixed G
```

Selection then operates normally.

---

# 25. Conditional route guards: use proof programs, not arbitrary evaluation

A conditional contribution such as:

```telos
impl<T> Box<T> where T |= Hash {
  ...
}
```

should lower its `where` clause into a canonical guard program over reified type evidence.

For example:

```rust
enum GuardOp {
    Conforms(GenericTerm, TraitRef),
    Subtype(GenericTerm, TypeTerm),
    Equals(GenericTerm, TypeTerm),
    All(Range<GuardOp>),
}
```

The captured world participates because trait/conformance evidence is world-sensitive.

The exact receiver specialization participates because:

```text
Box<Int>
```

and:

```text
Box<List<Int>>
```

may share one nominal class but have different effective behavior.

The specification already requires memoization keys to incorporate world, receiver specialization, selector and further generic/argument facts where necessary. TELOS-NEXT

### Recommendation

Do not materialize one permanent VM class for every generic specialization solely to hold conditional method dictionaries.

Use:

```text
nominal behavior table
        +
specialization-sensitive guard/effective-entry cache
```

unless profiling proves another representation superior.

---

# 26. Revised cache architecture

The precedent literature strongly supports **several small caches with distinct semantic lifetimes**, rather than one giant “method cache.”

## Cache 1 — effective-entry cache

```text
Key:
    DispatchWorldId
    exact receiver TypeId
    selector
    dispatch side / super origin

Value:
    EffectiveEntryId
```

This handles:

- inheritance;
- conditional members;
- trait-provided behavior;
- effective head identity.

---

## Cache 2 — generic-instantiation cache

```text
Key:
    EffectiveEntryId
    runtime relevant type pack

Value:
    fixed G
```

Only needed for dynamically inferred generic routes.

---

## Cache 3 — selected-arm cache

```text
Key:
    EffectiveRouteSetId
    fixed G
    discriminating argument TypeIds

Value:
    RouteArmId
```

Do not include non-discriminating argument types.

---

## Cache 4 — call-site PIC

For hot call sites:

```text
(TypeId..., world)
    → executable arm
```

Keep only a small number of entries.

Fall back to the shared selection cache/plan.

This takes the useful parts of Dylan, Julia, CLOS and DLR caching without making caches semantic authorities. [docs.julialang.org](https://docs.julialang.org/en/v1/devdocs/functions/)

---

# 27. `.telosc`: semantic artifacts should resemble Swift witness information more than machine code caches

Swift's witness tables are instructive because they persist enough information to connect a generic/protocol contract to actual runtime implementations. Generic specializations may reuse underlying conformance structures with substitutions rather than replicating everything. [GitHub](https://github.com/swiftlang/swift/blob/main/docs/SIL/SIL.md)

Telos should similarly avoid persisting opaque route heads without their semantic authority.

I would add the following logical `.telosc` families.

| Product | Portable? | Semantically authoritative? |
|---|---:|---:|
| `RouteArmRecord` | yes | yes |
| `RouteSetContract` | yes | yes |
| `RouteCoherenceCertificate` | yes | conditionally reusable |
| `RouteApplicationEvidence` | selectively | yes |
| `DispatchPlan` | yes | no; derived |
| `RouteHeadExecutable` | yes | no; derived |
| `RouteReflectionMetadata` | yes | projection |
| Runtime PIC/cache state | no | no |

## 27.1 Portable arm record

Conceptually:

```rust
struct RouteArmV1 {
    id: StableRouteArmRef,

    owner: StableBehaviorOwner,
    selector: StableSelector,

    binder: CanonicalGenericBinderV1,
    parameters: CanonicalTypeRef,
    result: CanonicalTypeRef,

    guard: GuardProgramV1,
    implementation: StableCallableRef,

    visibility: VisibilityV1,
}
```

No process-local `TypeId`.

No runtime method pointer.

No source-range field in the semantic fingerprint.

---

# 28. Persist certificates, but validate their proof environment

A coherence certificate is not universally valid forever.

Its validity depends on:

```text
route contract
type relation semantics
trait/conformance world
canonicalization rules
compiler semantic version
```

Therefore:

```rust
struct RouteCertificateHeader {
    route_fingerprint: Fingerprint128,
    relation_version: ProducerFingerprint,
    dependency_fingerprint: Fingerprint128,
    admission_policy_version: u32,
}
```

The loader can reuse it only if those inputs remain valid.

This is the artifact equivalent of Rust's incremental query fingerprints.

---

# 29. The loader is a semantic linker

This is an important conceptual upgrade.

Today it is easy to think of an artifact loader as:

```text
decode bytecode
resolve references
install methods
```

Typed route sets make that insufficient.

The loader becomes a **semantic linker**:

```text
load package contributions
        ↓
resolve stable type identities
        ↓
compose hierarchies / impls
        ↓
compose effective route sets
        ↓
reuse or re-run coherence certificates
        ↓
verify WORLD-STATIC-COMPAT
        ↓
construct/relocate dispatch plans
        ↓
stage candidate DispatchWorld
        ↓
publish atomically
```

This is not optional if independent artifacts can contribute behavior.

The route-set specification already mandates rechecking merged sets before publication. TELOS-NEXT

---

# 30. World publication should avoid Julia-style arbitrary invalidation

There are two broad designs:

### Julia-like

```text
new method arrives
→ mutate visible method world
→ invalidate compiled assumptions
→ lazily recompile dependents
```

### Telos-compatible

```text
new artifact arrives
→ build candidate immutable world
→ verify compatibility with loaded contracts
→ publish atomically
```

The second is substantially cleaner for Telos.

A new world either:

```text
preserves all loaded semantic assumptions
```

or:

```text
is rejected pending recompilation/restart
```

This turns invalidation into an explicit compilation/linking event rather than an uncontrolled runtime phenomenon.

---

# 31. Fine-grained world compatibility should be certificate-driven

Do not compare the entire old and new world structurally.

Loaded code should record what assumptions it made.

For example:

```rust
enum WorldAssumption {
    RouteCoverage {
        route: StableRouteRef,
        domain: CanonicalPack,
        result_upper_bound: TypeRef,
    },

    DirectBinding {
        site: StableSendSite,
        selected_arm: StableRouteArmRef,
    },

    FinalEntry {
        receiver_region: TypeRef,
        selector: Selector,
    },

    RouteSubtype {
        actual: StableRouteRef,
        required: RouteContractRef,
    },
}
```

Candidate-world validation evaluates only those assumptions.

A new unrelated route should have no effect.

A new more-specific route may invalidate a direct binding but still preserve a general coverage/result contract.

This yields much more precise compatibility.

---

# 32. Route incrementality: proposed query decomposition

The current `next` branch already has exact module behavior route queries. Typed routes should generalize that architecture rather than bolt multi-arm logic into an aggregate surface.

Recommended query families:

```rust
RouteArm(StableRouteArmId)

DeclaredRouteSet {
    owner,
    selector,
}

InheritedRouteSet {
    declaration,
    selector,
}

EffectiveRouteSet {
    receiver_type,
    selector,
    world_basis,
}

RouteOverlap {
    arm_a,
    arm_b,
}

RouteCoherence(RouteSetId)

RouteSubtype {
    subtype,
    supertype,
}

RouteCoverage {
    route,
    generic_args,
    static_pack,
}

RouteResult {
    route,
    generic_args,
    static_pack,
}

DispatchPlan {
    route,
    specialization_region,
}

SendSitePlan(SendSiteId)
```

Each product should be independently fingerprinted.

---

# 33. Negative facts are crucial

Rust coherence and incremental-query precedents both make this clear.

You need durable facts such as:

```text
NoRoute(receiver, selector)
NoMoreSpecificArm(region)
NoConditionalContribution(receiver specialization)
NoOverlap(arm A, arm B)
```

But their authority must be scoped.

For example:

```rust
struct NegativeRouteFact {
    world_basis: DispatchSemanticGeneration,
    receiver: TypeRef,
    selector: Selector,
}
```

Otherwise a later package contribution could make a cached absence silently stale.

---

# 34. Body changes versus route-contract changes

This separation becomes even more important after studying Julia invalidation.

Julia's problems arise partly because compiled inference products can depend on the current method universe.

Telos should make dependencies explicit enough that:

```text
body edit
```

does **not** invalidate:

```text
route set identity
specificity
overlap
coverage
call result typing
```

unless body semantics are themselves part of a required proof, such as some future effect/termination condition.

Thus:

```text
RouteArmContract
    ≠
CallableBody
```

and:

```text
RouteSetFingerprint
    must not include
BodyFingerprint
```

The final executable route-head product may depend on both.

---

# 35. Interface changes should invalidate the smallest semantic region

Example:

```telos
class Builder {
  add(_ x: Expr) -> ExprId
  remove(_ x: Expr) -> Unit
}
```

Add:

```telos
debug() -> String
```

Then:

```text
Builder surface catalog changes
```

but:

```text
EffectiveRouteSet(Builder, #add(_))
```

does not.

Any caller of `add(_)` should remain green.

Only queries that enumerate the entire `Builder` surface must observe the new member.

This is exactly the exact-route-versus-catalog distinction the module-function work is already moving toward.

---

# 36. Module functions should adopt exactly the same route algebra

Module functions should not have a second overload implementation.

Current architecture:

```text
ModuleBehaviorSurface
    Selector → ModuleBehaviorRoute
```

Target:

```text
ModuleBehaviorSurface
    Selector → ModuleRouteSet
                  ↓
              RouteArm...
```

The same facilities should implement:

- specificity;
- overlap;
- meet arms;
- static coverage;
- generic inference;
- result union;
- head generation;
- reflection.

Only ownership and receiver treatment differ.

This will also make `From<S>` class-side route sets and ordinary module-function route sets use the same semantic machinery.

---

# 37. Bilateral dispatch must remain an outer combinator

External multiple-dispatch precedents make it tempting to merge bilateral operator dispatch into the route-set machinery.

Do not.

A route set chooses one arm **within one orientation**.

Bilateral dispatch chooses between orientations:

```text
direct route entry
    ↓
select one direct arm
    ↓
invoke
    ├─ success
    ├─ error
    └─ decline
          ↓
reflected route entry
    ↓
select one reflected arm
```

The specification explicitly prohibits falling back to another direct arm after the chosen direct arm executes `unsupported()`. TELOS-NEXT

That preserves a very valuable law:

> one invocation of one route entry has exactly one selected arm.

Bilateral fallback happens outside that rule.

---

# 38. The route head should be compiler IR, not generated Telos source

MultiJava historically used generated dispatching machinery. CLOS talks in terms of effective methods. Chambers constructs discriminator graphs.

Telos should take that idea but avoid creating synthetic Telos AST declarations.

Do not synthesize:

```telos
add(_ x: Expr | Stmt) -> ExprId | StmtId {
  if x is Expr { ... }
  ...
}
```

as actual source AST.

That would introduce:

- synthetic lexical scopes;
- fake source locations;
- normal name resolution;
- synthetic body queries;
- potentially confusing reflection;
- unwanted diagnostic origins;
- unnecessary incremental dependencies.

Instead produce:

```rust
enum SemanticCallableBody {
    Source(...),
    Native(...),
    RouteHead(DispatchPlanId),
}
```

or an equivalent lowered form.

The dictionary entry is a **real runtime method**, as required by the spec, without pretending the compiler-authored discriminator was authored Telos source.

---

# 39. Route plan optimization should be independently versioned

This follows from the compiler literature.

Chambers' lookup DAG and the many table/caching techniques show that the optimal execution representation may evolve substantially.

Therefore:

```text
route semantics version
```

and:

```text
dispatch-plan optimizer version
```

must be separate producer fingerprints.

Then an optimizer improvement can produce:

```text
Relowered
```

rather than:

```text
semantic cold rebuild
```

This fits the current incremental build engine's distinction among `Reassembled`, `Relowered`, `Incremental`, and cold builds.

---

# 40. Static-result monotonicity is a major Telos advantage

Julia's dynamic multiple dispatch does not give ordinary statically typed callers a Telos-style compile-time result contract.

Telos requires:

```text
if arm A is more specific than arm B
then Result(A) <: Result(B)
```

for ordered arms.

That means runtime specialization preserves the static caller's result bound.

This should be exploited in the optimizer.

Suppose:

```telos
process(_ x: Number) -> Number
process(_ x: Int) -> Int
```

A caller typed:

```telos
x: Number
```

has static result `Number`.

At runtime an `Int` arm may execute, but:

```text
Int <: Number
```

so no result check is required for a **proven selecting send**.

Only dynamic or otherwise unchecked boundaries need `DSP-RESULT-EXPECTS`.

This is a significant performance benefit of the semantic design.

---

# 41. Do not copy Julia's method-ordering quirks

Julia's internal method specificity is not simply subtype ordering; it contains language-specific method-sorting rules for tuple length, varargs and other cases. [docs.julialang.org](https://docs.julialang.org/en/v1.14-dev/devdocs/types/?utm_source=chatgpt.com)

Telos has an opportunity to stay cleaner.

The proposed rule:

\[
A \preceq B
\iff
Pack_A <: Pack_B
\]

is much easier to reason about.

Keep that rule.

Special forms such as rest parameters should be handled by explicit route-set rules — e.g. rest slots not discriminating — rather than adding ad hoc “specificity bonuses.”

This will materially simplify:

- coherence proofs;
- route subtyping;
- link validation;
- reflection;
- deterministic artifacts.

---

# 42. Do not copy CLOS method combination into ordinary dispatch

CLOS permits several applicable methods to combine (`before`, `after`, `around`, next method, custom combinations).

That is powerful, but it changes the meaning of dispatch from:

```text
choose one implementation
```

to:

```text
construct an effective composite implementation
```

Telos's current architecture deliberately wants one least arm.

Keep it.

Interception, `proceed`, forwarding and decorators provide a much more explicitly typed way to express behavioral composition.

The CLOS precedent is useful architecturally — discriminating function vs methods — not semantically.

---

# 43. Do not copy Swift's overload ranking into route specificity

Swift ranks complete type-checking solutions.

C++ and Java rank implicit conversions.

Those mechanisms are suitable where overloading is a compile-time convenience.

Telos route arms are an actual runtime type dispatch lattice.

Therefore selection must remain based on:

```text
subtyping / membership
```

not:

```text
conversion quality
literal conversion
expected return
declaration preference
```

Otherwise runtime type dispatch stops being stable and compositional.

The specification's `ROUTE-NO-CONVERSION` is therefore a strong architectural choice.

---

# 44. Revised implementation sequence after precedent analysis

The specification currently proposes route-set parsing/admission, send typing, heads, inheritance/link checking, number migration, conversions, then reflection and optimized decision trees. TELOS-NEXT

I would refine that into the following implementation program.

## Phase 1 — Semantic identity

Implement:

```text
RouteArmId
RouteSetId
canonical arm contract
canonical binder
semantic fingerprints
```

**Do this before runtime work.**

Artifact and incremental identities should be designed simultaneously.

---

## Phase 2 — Relation authority

Implement one shared relation layer for:

```text
pack subtyping
route specificity
overlap
disjointness
pointwise meet
result monotonicity
route-set subtyping
runtime testability
```

Use proof-bearing outcomes.

Introduce relation memoization and deterministic budgets.

---

## Phase 3 — Route collection

Change declaration surfaces from:

```text
Selector → one callable
```

to:

```text
Selector → RouteEntry
```

where:

```rust
enum RouteEntry {
    Single(RouteArmId),
    Multi(RouteSetId),
}
```

Do the same for module functions.

---

## Phase 4 — Effective-set composition

Implement:

- inheritance;
- shadowing;
- explicit `overload`;
- trait/impl contributions;
- conditional guards;
- canonical effective-set fingerprinting.

At this point no new runtime selection is necessary yet.

---

## Phase 5 — Coherence certification

Build and persist:

```text
specificity graph
overlap evidence
meet-arm evidence
monotonicity evidence
```

Add link-stage recertification.

---

## Phase 6 — Static call typing

Implement:

```text
ROUTE-COVER
RouteFor
ResultFor
Applies
generic G inference
caller pack preservation
```

At this point route semantics should be fully testable without a VM route head.

---

## Phase 7 — Reference discriminator

Implement the simplest obviously correct head:

```text
evaluate arguments once
run canonical membership tests
select unique least arm
invoke
```

No sophisticated optimization yet.

Use it as an executable reference oracle.

---

## Phase 8 — Artifact round-trip

Before optimizing dispatch, require:

```text
source compile
→ artifact
→ fresh-process source-denied load
→ identical route set
→ identical selected arm
```

This catches identity/lifetime errors early.

---

## Phase 9 — Incremental products

Introduce exact query families for:

```text
arm
effective set
coherence
coverage
route subtyping
plan
```

Ensure body-only edits do not poison route fingerprints.

---

## Phase 10 — Decision-DAG compiler

Replace the reference head with:

```text
static pruning
slot discrimination
lookup DAG
specialized membership tests
```

Keep the reference implementation available in debug/tests for differential checking.

---

## Phase 11 — Inline caches and direct binding

Only now add:

- entry ICs;
- arm PICs;
- specialization caches;
- direct calls;
- guarded direct calls.

Every optimization must be checked against the reference selector.

---

## Phase 12 — Live world publication

Implement full candidate-world staging and compatibility certificates after ordinary source/artifact execution is already correct.

This avoids debugging:

```text
route semantics
+
artifact relocation
+
world publication
+
cache invalidation
```

all at once.

---

# 45. Differential testing should become a permanent certification mechanism

The external literature makes one engineering recommendation especially compelling: keep a simple semantic selector and compare all optimized strategies against it.

Implement:

```rust
fn reference_select(
    set: &EffectiveRouteSet,
    receiver: TypeId,
    generics: GenericArgs,
    args: &[TypeId],
) -> RouteArmId;
```

This can be deliberately slow.

Then test:

```text
reference_select
    ==
decision_dag_select
    ==
cached_select
    ==
artifact_loaded_select
    ==
incremental_reused_select
```

for generated route lattices.

This enables property-based/fuzz testing over:

- random class hierarchies;
- random route packs;
- intersections;
- conditional guards;
- generic substitutions;
- added/removed arms.

A route set that passes semantic admission should never produce two selected arms or no selected arm for a proven coverage region.

---

# 46. Performance targets should distinguish four costs

Do not benchmark “dispatch” as one thing.

## A. Receiver entry lookup

```text
receiver + selector → entry
```

This should remain comparable to existing method lookup.

## B. Conditional effective-entry resolution

```text
exact generic receiver + guards → effective entry
```

Cache heavily.

## C. Arm discrimination

```text
argument TypeIds → arm
```

This is new multi-arm cost.

## D. Call body invocation

Existing method/native cost.

This decomposition will show where optimizations actually help.

---

# 47. Recommended benchmark families

| Benchmark | Architectural question |
|---|---|
| single-arm exact | Did route infrastructure slow ordinary sends? |
| single-arm virtual | Did world capture/table indirection regress current dispatch? |
| 2-arm one-slot | Baseline selecting cost |
| 3-arm subtype chain | Decision-tree depth |
| 3-arm meet lattice | Overlap handling |
| 2×2 diagonal | True multidispatch |
| 3 discriminating args | DAG scalability |
| generic receiver guard | Conditional-entry cache |
| generic route inference | Inference-plan cost |
| module-function routes | Receiverless route overhead |
| bilateral numeric | Outer bilateral + inner route interaction |
| monomorphic hot site | PIC/direct binding effectiveness |
| polymorphic hot site | PIC degradation behavior |
| megamorphic site | Shared plan fallback |
| source-denied artifact | Relocation and cold plan installation |
| body-only rebuild | Incremental reuse |
| new arm addition | Exact invalidation |
| candidate-world publish | Compatibility-check latency |

One-arm performance is especially important: `ROUTE-SINGLE-UNCHANGED` promises that ordinary methods should not start paying multidispatch overhead merely because the language supports route sets.

---

# 48. Architecture comparison summary

| System | Selection time | Open-world behavior | Static guarantees | Runtime implementation lesson | Telos disposition |
|---|---|---|---|---|---|
| Java | overload compile-time; override runtime | classes can evolve between compilation | strong per selected descriptor | vtable-style one receiver | **Do not copy overload semantics** |
| C++ | overload compile-time; virtual override runtime | link/LTO affects optimization | strong | vtables/devirtualization | use for single-arm/direct binding |
| Swift | compile-time constraint solver | module/resilience constraints | strong | SIL vtables/witness tables | use semantic/lowering separation |
| Rust | trait proof compile-time | crate-coherent open ecosystem | strong | static/monomorphized/vtable | use coherence + queries |
| Julia | runtime multiple dispatch | highly open, interactive | primarily dynamic | method tables, specialization, world age | closest runtime semantics, avoid invalidation model |
| Dylan | runtime multiple dispatch with sealing | explicitly controllable | typed | sealed domains, cached dispatch | **closest overall architecture** |
| CLOS | runtime generic functions | highly dynamic/MOP | dynamic | discriminating function + memoization | take layering, reject open MOP semantics |
| Cecil | multiple/predicate dispatch | optimizer-oriented | typed | lookup DAG + dispatch trees | **take planner design** |
| MultiJava | symmetric multidispatch | separately compiled extensions | modular static | restricted modular composition | take separate/link validation ideas |
| Open multimethod C++ | dynamic multidispatch | link-time global set | static + link checks | table/constant-time options | take linker role |
| JVM indy | bootstrap/link call site | mutable targets supported | typed descriptor | call site + invalidation | dynamic boundary/world guards |
| .NET DLR | runtime binder | dynamic | call-site signature | PIC/rule caching | Dynamic sends only |

---

# 49. Final recommendations

The web research changes the implementation recommendation in several concrete ways.

### 1. Make `EffectiveRouteSet` a durable compiler product

Not a transient result inside expression checking.

It should have:

```text
stable identity
canonical arms
receiver-specialization basis
specificity relation
coherence certificate
semantic fingerprint
```

Everything else should consume it.

### 2. Make `DispatchPlan` explicitly non-semantic

It is a compiler optimization artifact implementing:

```text
least admitting arm
```

A different DAG must not create a different route identity.

### 3. Model `DispatchWorld` more like an immutable Julia world plus a Dylan sealed-domain contract

The specification's current world rules are strong. Keep them.

Do not mutate method tables in place.

Build candidate worlds and atomically publish only compatible ones.

### 4. Use Rust-like coherence reasoning before execution

In particular:

```text
unknown disjointness != disjoint
```

Open traits require conservative overlap reasoning.

### 5. Perform link-time route recertification

MultiJava and open-multimethod work demonstrate why separately compiled multidispatch eventually needs a composition check.

Telos's current `ROUTE-LINK-CHECK` is therefore essential, not belt-and-suspenders redundancy.

### 6. Compile route heads using a Chambers-style decision DAG

Do not linear-scan all arms on every call.

But start with the simple reference matcher and optimize only after semantic equivalence is certified.

### 7. Keep generic inference before arm selection

Do not permit Swift-style per-overload inference search.

This is one of the best choices in the current specification.

### 8. Keep result type out of arm selection

Java and Swift overload systems show how contextual information can become part of overload choice.

For Telos's runtime route semantics this would be poisonous: the same values could execute different methods merely because the caller expected a different result.

The current rule should remain absolute.

### 9. Treat direct binding as a proof product

LLVM and Dylan demonstrate that direct dispatch elimination requires a closure/visibility guarantee.

Record that guarantee as an incremental/world dependency.

### 10. Build typed dynamic call-site caches, not a second dynamic binder

DLR/`invokedynamic` techniques belong at the Dynamic/interception boundary.

Proven route sends should execute precompiled plans.

### 11. Extend the current semantic-query system before extending the VM deeply

The repository already contains the right foundation: exact selector-route query keys, product fingerprints, persisted incremental evidence, frozen artifact reconstruction, and module-function route identity.

The next fundamental architectural addition should be:

```text
RouteArm
EffectiveRouteSet
RouteCoherence
RouteCoverage
DispatchPlan
```

as first-class query products.

### 12. Keep one reference selector forever

This is the practical safeguard that makes increasingly aggressive dispatch optimization sustainable.

---

# 50. The architecture I would now commit Telos to

Putting the Telos specification, current `next` architecture, and these precedents together yields this final design:

```text
                    SOURCE / IMPORTED ARTIFACTS
                              │
                              ▼
                 ┌─────────────────────────┐
                 │ RouteArm contributions  │
                 └─────────────────────────┘
                              │
                    inheritance / impl /
                    conditional composition
                              │
                              ▼
              ┌───────────────────────────────┐
              │ Canonical EffectiveRouteSet   │
              │                               │
              │ • canonical binder            │
              │ • arm contracts               │
              │ • specificity partial order   │
              │ • overlap/meet evidence       │
              │ • result monotonicity         │
              │ • guard programs              │
              └───────────────────────────────┘
                              │
                    semantic certification
                              │
              ┌───────────────┴───────────────┐
              ▼                               ▼
     RouteCoverage/Result             RouteCoherence
      call-site evidence               certificate
              │                               │
              └───────────────┬───────────────┘
                              ▼
                 ┌─────────────────────────┐
                 │    DispatchPlanner      │
                 │                         │
                 │ static pruning          │
                 │ discriminator DAG       │
                 │ table selection         │
                 └─────────────────────────┘
                              │
                              ▼
                 ┌─────────────────────────┐
                 │       .telosc           │
                 │                         │
                 │ route contracts         │
                 │ certificates            │
                 │ plans                   │
                 │ executable arm refs     │
                 │ query dependencies      │
                 └─────────────────────────┘
                              │
                    link / compatibility
                              │
                              ▼
                 ┌─────────────────────────┐
                 │     DispatchWorld       │
                 │       immutable         │
                 │                         │
                 │ entry indexes           │
                 │ relocated plans         │
                 │ executable arms         │
                 │ world-scoped caches     │
                 └─────────────────────────┘
                              │
                              ▼
           ┌────────────────────────────────────────┐
           │                  VM                    │
           │                                        │
           │ Direct                                 │
           │ Guarded-direct                         │
           │ Selecting                              │
           │ Virtual-selecting                      │
           │ Dynamic                                │
           │ Bilateral(direct → reflected)          │
           └────────────────────────────────────────┘
```

This architecture is stronger than any single precedent because Telos combines advantages that those languages usually trade off:

- Julia/Dylan-style runtime specialization;
- Rust-like coherence;
- Swift-like typed intermediate representation;
- Chambers-style compiled multidispatch;
- Rust-style incremental queries;
- Julia-style coherent worlds without unrestricted Julia-style mutation;
- static route coverage strong enough that ordinary selecting calls cannot fail;
- artifact-level semantic preservation.

The resulting implementation should make **runtime route selection a small, deterministic execution problem because compilation and linking already solved the hard semantic problem**.

That is the central architectural requirement I would carry into the implementation plan.