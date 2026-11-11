# Second-Order Technical Audit of “Telos Route Algebra Investigation: Semantic Subtyping, Symbolic Coverage, and Proof-Producing Regions”

## Audit scope, source access, and closure verdict

The uploaded handoff **TELOS-NEXT.md is still not directly accessible as a standalone source in this session**. The only uploaded artifact available to me is the prior audit text, which repeatedly quotes or paraphrases TELOS-NEXT requirements but is not the handoff itself. I also could not retrieve the completed report titled **“Telos Route Algebra Investigation: Semantic Subtyping, Symbolic Coverage, and Proof-Producing Regions”** as a separate document or public source; an exact-title web search found no copy. I therefore distinguish direct evidence from second-order evidence throughout this audit. The earlier audit is available and establishes, among other things, that Telos requires route coherence, static coverage, route-set subtyping, viewer-relative structural/protocol information, immutable dispatch worlds, conditional entries, reflection, families, proxies, and reified runtime type tests. fileciteturn0file0

That source limitation matters. I can rigorously audit **the architecture and claims reproduced in the prior audit**, and I can cross-check those claims against the technical literature, but I cannot truthfully claim line-by-line verification of TELOS-NEXT or of every statement in the completed route-algebra report. Any closure level asserted by that report should therefore be treated as **provisional**, not independently verified.

The strongest overall conclusion is that the report appears to have advanced Telos from “unresearched route algebra” to a plausible **research architecture**, but not to a closed semantic or implementation design. The prior audit already identified missing work around semantic subtyping, symbolic coverage, dispatch compilation, runtime tests, immutable worlds, certificates, incrementality, ABI, and testing. fileciteturn0file0 This second-order audit finds a deeper problem: several proposed abstractions still collapse distinctions that must remain separate for soundness—**semantic denotation vs. syntax normalization, applicability vs. priority, emptiness vs. uninhabitedness, static subtyping vs. runtime testability, proof generation vs. proof checking, and immutable world identity vs. semantic compatibility**.

The literature supports caution. Semantic subtyping can give complete algorithms for rich Boolean type algebras, including recursive types, but this depends on a precisely defined model and type grammar; it is not an automatic consequence of introducing union/intersection/negation operators. citeturn658669search1turn658669search0 Existentials and advanced parametric subtyping can cross into undecidability surprisingly easily: the 2024 Julia work proves undecidability for Julia's unrestricted existential subtyping and restores decidability only by restricting the grammar. citeturn195151search4turn195151search10 BDDs likewise provide canonical Boolean representations only **for a fixed variable order**, and their size remains exponential in the worst case; variable ordering itself is a major algorithmic problem. citeturn658669search8turn171453search0turn171453search6

Accordingly, I would downgrade any report closure labels approximately as follows: **semantic model: open; decision procedure: partially specified; symbolic coverage: promising prototype direction; proof-producing regions: architecture only; static/runtime correspondence: open; world/incremental integration: open; optimizer design: exploratory; production readiness: not closed**. That is not a criticism of the direction; it is the technically defensible maturity level given the outstanding obligations.

## Evidenced gaps in the completed research

### The universe and complement model is still underspecified

The deepest soundness question is not “how do we represent `A & !B`?” but **what set does `!B` complement against?** Semantic subtyping defines negation relative to a universe of semantic values. Frisch, Castagna, and Benzaken obtain their results by constructing a model in which Boolean connectives have precise set-theoretic interpretations; top, bottom, recursion, products, functions, and complements all depend on that model. citeturn658669search0turn195151search1

For Telos, at least six universes could plausibly differ: all mathematical Telos values; all runtime-representable values; values visible in a captured `DispatchWorld`; values inhabitable under the current viewer/module surface; values admitted by an FFI boundary; and values representable after erasure. The report's symbolic-region design is unsound if it silently treats these as interchangeable.

This affects `Top`, `Bottom`, negation, disjointness, witness generation, sealed sums, dynamic values, open-world extension, and route coverage. Under an open world, for example, “not currently known subtype of `Shape`” is not generally equivalent to semantic `¬Shape`; under a viewer-relative surface, “does not expose protocol P to viewer V” need not mean “is not semantically a P.” The prior audit identifies viewer-relative structural/protocol information, but the route-algebra proposal as reproduced there does not parameterize basic operations by a viewer, world, or universe. fileciteturn0file0

A sound API therefore cannot simply be:

```text
subtype(a, b)
meet(a, b)
empty(region)
```

unless the semantic environment is embedded in the operands. Conceptually the authority needs something like `JudgmentContext { world, viewer, universe, phase, representation_policy }`. Without that, cached proofs risk being reused in contexts where their premises differ.

### Inhabitation is being conflated with set emptiness

The report's use of an `empty(region)` primitive is necessary but insufficient. Telos needs to specify whether **semantic non-emptiness implies runtime inhabitation**. A type can denote a non-empty mathematical set while having no constructible value in the current program/world, or be inhabited abstractly but impossible to witness without violating encapsulation. Recursive, abstract, existential, nominal, FFI, and viewer-relative types make this distinction material.

Semantic-subtyping algorithms commonly reduce `s <: t` to emptiness of `s ∧ ¬t`, but that emptiness is defined in the chosen semantic model. citeturn486211search40turn195151search2 That does not automatically imply Telos can manufacture a concrete runtime witness when the result is non-empty. The report should distinguish at least:

```text
SemanticallyEmpty
SemanticallyNonEmpty(AbstractWitness)
RuntimeInhabited(RuntimeWitness)
RuntimeInhabitationUnknown
```

This is especially important for diagnostics. A “counterexample type” is not the same thing as a realizable counterexample value.

### `dynamic` is not merely another top-like type

The audit material mentions Dynamic boundaries and reified runtime checking, but the route-algebra design does not appear to settle whether `dynamic` is a semantic set type, an unknown/imprecise type, a boundary marker, or some combination. Those choices are not interchangeable.

Gradual type systems with Boolean type connectives distinguish static set-theoretic types from an unknown type, and derive gradual subtyping/casting semantics rather than interpreting unknown as ordinary top. citeturn195151search9turn195151search3 If Telos's `Dynamic` behaves similarly, then identities such as `Dynamic & T = T`, `Dynamic <: Top`, or `¬Dynamic = Bottom` may be wrong or operationally misleading.

The report therefore needs a normative classification of `Dynamic`: **semantic type, consistency relation, existential package, erased runtime representation, or boundary form**. Until that is fixed, static coverage and TypeTestPlan generation cannot be proved equivalent.

### Generic variance is far more dangerous than the report acknowledges

The proposed region algebra speaks in terms of applied generics, but the report needs an explicit decidability theorem for Telos's variance rules. Julia is an instructive warning: bounded existentials, invariant constructors, union types, and dispatch interact sufficiently strongly that unrestricted Julia subtyping is undecidable; the PLDI 2024 result regains decidability by stratifying method signatures from value types and restricting value-type variance. citeturn195151search4turn195151search10 Structural parametric subtyping with recursion is also undecidable in the general case; recent work obtains decidability by imposing a restricted parametric discipline. citeturn195151search8

Therefore “support declared variance” is not an implementation detail. Telos needs a type-grammar theorem answering which combinations of covariance, contravariance, invariance, recursion, existential opening, and negation are legal in route signatures. Otherwise the region engine can accidentally inherit an undecidable fragment.

### Viewer-relative structural and existential types are missing from proof identities

The first audit explicitly calls out viewer-relative structural/protocol information. fileciteturn0file0 Yet a canonical region fingerprint that depends only on type syntax cannot safely represent such types. Structural semantic subtyping can coexist with nominal subtyping, but the semantic interpretation must define which fields/methods are visible and what constitutes membership. citeturn195151search0

If `surface(T, ViewerA) != surface(T, ViewerB)`, then a cached fact such as `T <: ProtocolP` needs the viewer identity—or a stable capability/surface identity—in its dependencies. Existentials create a similar issue: a witness may be valid only under a particular opening context. The report should therefore treat proof fingerprints as **judgment fingerprints**, not type fingerprints.

### Recursive types and nominal inheritance need a termination strategy

The report appears to invoke recursive types as part of the algebra but does not establish whether Telos uses equirecursive or isorecursive semantics, whether recursive nominal inheritance is permitted, and where coinduction is required. Recursive subtyping is decidable for important fragments, but implementation requires memoization/automata/coinductive techniques; naive recursion can explode. citeturn486211search7turn486211search18 Modern Boolean-algebraic treatments likewise stress caching discovered recursive relationships to avoid exponential behavior. citeturn486211search5

This is a hidden blocker for region hashing and canonicalization: cyclic semantic graphs require stable graph identities, not recursive tree serialization.

### Coherence is still not separated cleanly from dispatch priority

The earlier audit says Telos coherence reasons about ordered arms, disjoint arms, and explicit meet arms. fileciteturn0file0 A second-order audit needs to insist on four distinct relations:

**applicability**: runtime tuple lies in an arm domain;  
**specificity**: one arm's domain is semantically contained in another;  
**priority**: language-defined tie-breaking or orientation order;  
**coherence**: all tuples have a uniquely justified result under the dispatch rules.

Treating explicit meet arms merely as a mechanism for establishing priority is insufficient. For two overlapping incomparable arms `A` and `B`, an explicit `A∧B` arm closes the overlap only if it is applicable to the **entire semantic intersection**, is itself unambiguous relative to all other arms, and has a result/effect contract compatible with every static type through which that intersection can be reached.

This is closely related to the classical reason overloaded functions are modeled using intersections: coherence requires more than identifying an applicable branch. citeturn658669search0

### Result-type coherence is a missing proof obligation

Coverage proves that a call region has an applicable arm. It does not prove that **all runtime refinements produce results consistent with the statically assigned return type**.

Suppose a route is statically seen through a broad signature `S -> R`, but a more specific later arm returns `R2`. Even if `R2 <: R` is intended, Telos needs a theorem establishing that every arm reachable within the statically certified region satisfies the call's result contract. This becomes more subtle for generic result types depending on inferred type arguments.

Julia's invalidation experience demonstrates the practical significance of assumptions about all currently known methods' return types: adding methods can invalidate inferred result information even when basic dispatch still succeeds. citeturn601978search5turn601978search9 Telos's immutable worlds simplify the temporal semantics, but they do not eliminate the need for **result-coherence dependencies**.

### Guards and effects are not part of the current coherence algebra

The prior audit already called for a distinct conditional-entry architecture. fileciteturn0file0 The deeper omission is that guards are being treated as admission preconditions, while their semantic effect on coherence is not formalized.

If a guard depends only on compile-time/world-stable type facts, it can potentially participate in the static region algebra. If it can inspect runtime values or mutable state, then it becomes a predicate-dispatch feature, and coverage/coherence must reason over predicates rather than just types. Chambers and Chen explicitly distinguish general predicate dispatch from ordinary multimethod dispatch and compile predicates into dispatch structures under specific assumptions. citeturn601978search6turn601978search7

Likewise effects matter if Telos allows effect-sensitive overloads or guards. Two arms with identical input regions but incompatible effect contracts cannot be declared coherent merely because their result types match. The report needs to state either that effects are excluded from route selection/coherence, or incorporate them explicitly.

### Extensibility breaks “minimality” unless evolution rules are formalized

The report needs a theorem for what happens when a new arm is added to an existing route. An arm that was the unique least applicable arm in world `W` may no longer be least in `W+1`; coverage can improve while result-type assumptions or optimized direct bindings become invalid.

World age in Julia exists precisely to make dispatch semantics stable enough for optimized code in the presence of new definitions. citeturn601978search1turn601978search4 Telos's immutable `DispatchWorld` is a cleaner model, but the compatibility relation between worlds must say exactly which old proof products remain valid.

### Canonicalization is being overidentified with semantic equivalence

A central new gap is the difference between **canonical syntax** and a **canonical representation of semantic denotation**. Flattening unions, sorting operands, deduplicating nodes, and applying obvious absorption rules can produce deterministic syntax without making two semantically equivalent types structurally equal.

BDD theory illustrates this sharply. A reduced ordered BDD is canonical only for a fixed variable order; change the order and the representation changes, while poor orders can cause exponential growth. citeturn658669search8turn171453search0

Therefore the report must define whether `CanonicalRegion` means:

1. deterministic syntactic normal form,
2. hash-consed expression DAG,
3. semantic canonical form under a fixed theory/order, or
4. merely an internal normalized operand to algorithms.

Those are materially different guarantees. If semantic cache keys assume (3) while the implementation provides only (1) or (2), cache misses are benign but **cache hits based on an unsound quotient can be catastrophic**.

### Product-region factoring is not solved by Boolean canonicalization

Telos dispatch domains are products of argument types. A Boolean representation over atomic predicates can encode tuple regions, but naive construction can destroy product structure and create combinatorial explosion.

For example:

\[
(A\times X)\cup(A\times Y)
\]

should preferably factor to:

\[
A\times(X\cup Y)
\]

when sound. Conversely, arbitrary Boolean factoring across correlated generic constraints may be invalid. The report needs a dedicated **product-region representation and factoring theory**, not just a generic Boolean DAG.

### Constructor theory is an unresolved satisfiability problem

Applied generics, nominal constructors, singleton types, structural types, and existential packages introduce theory predicates beyond propositional atoms. Whether `List<Int> & List<String>` is empty depends on variance and representation semantics; whether `C<A> & D<B>` is empty may depend on nominal inheritance; whether structural types overlap can depend on member compatibility.

Using a BDD only solves the Boolean shell. The leaves still require a **theory solver**. This is exactly why SMT combines Boolean reasoning with theory solvers; semantic-subtyping-with-SMT work has shown that this approach can provide emptiness checks and counterexamples for rich first-order type formulations. citeturn195151search2

The report's BDT/BDD direction therefore needs a precise answer to “what is the theory of atomic predicates?”

### Negative constraints require first-class representation

A symbolic coverage engine fundamentally computes differences:

\[
S \setminus \bigcup A_i
\]

so negative constraints are unavoidable. Treating negation only as syntactic `Not(T)` is insufficient for generic variables, existential witnesses, nominal exclusions, and viewer-relative protocol facts.

The region engine likely needs constrained nodes such as:

```text
T <: Upper
T !<: Excluded
T != U
Ctor(T) = List
NotConforms(T, P, viewer)
```

or an equivalent solver representation. Without this, witness generation will either be incomplete or generate impossible counterexamples.

### The proposed three-way proof API is not yet sound enough

The prior audit proposes:

```text
Proven(P)
Refuted(Counterexample)
Unknown(ComplexityReason)
```

fileciteturn0file0

That is directionally good, but the compiler semantics must specify **which judgments permit Unknown** and what each caller must do. A coverage checker cannot treat `Unknown` as success. An overlap checker cannot treat `Unknown` as disjoint. An optimizer may safely treat `Unknown` as “do not optimize.” A diagnostic engine may report it.

This should be enforced in types rather than convention. For example, semantic admission might consume only `Decided<Proof, Refutation>`, while optional optimization APIs return `Attempt<Proof, Refutation, BudgetExceeded>`.

### Proof generation is still inside the trusted computing base

“Proof-producing regions” overstates closure unless there is an independent checker. A certificate emitted by the same complex algorithm that made the decision does not reduce the semantic trusted base unless something simpler validates it.

Proof-producing SMT systems deliberately separate proof search from checking; LFSC and Alethe-style workflows use independent proof checking for this reason. citeturn575076search3turn575076search7turn575076search18 CompCert similarly illustrates the distinction between trusting an optimizing transformation and validating its result with a smaller checker or machine-checked proof. citeturn575076search6turn575076search22

Telos does not need theorem-prover-scale certificates, but it does need a small checker for facts such as subtype, disjoint, coverage, and selected-arm justification if artifacts are going to persist those facts across builds.

### Static-to-runtime correspondence is not established

The report proposes a shared `TypeTestPlan`, which is the correct architectural direction, but the crucial theorem is absent:

> For every reifiable Telos type `T`, world `W`, viewer `V`, and runtime value `v`, executing `TypeTestPlan(T,W,V)` accepts `v` iff `v` belongs to the semantic interpretation of `T` under the same context.

Without that correspondence theorem, “sharing the implementation” between `is`, route dispatch, Dynamic boundaries, and reflection is merely code reuse, not semantic unity.

Witness-table approaches in Swift illustrate that runtime conformance depends on explicit metadata/witness structures, and resilient boundaries deliberately hide layouts behind runtime mechanisms. citeturn664121search32turn664121search6 Telos needs an analogous representation contract.

### Erasure and FFI boundaries remain a soundness hole

If some generic arguments or protocol facts are erased, no exact runtime test can reconstruct them without side metadata or a wrapper witness. Therefore route admissibility must distinguish **statically expressible** types from **runtime-testable** types.

The report needs something like:

```text
Reifiability::Exact
Reifiability::WitnessBacked
Reifiability::Approximate
Reifiability::NotRuntimeTestable
```

Approximate runtime tests cannot safely implement route selection unless additional checks restore exactness. FFI values make this especially important because external representations may not carry Telos metadata at all.

### Dispatch-plan compilation lacks a semantic validation boundary

The prior audit correctly asks whether the runtime should use a pointer DAG, bytecode, or flattened representation. fileciteturn0file0 The deeper omission is that **the optimized plan itself needs validation against the declarative selector**.

Chambers and Chen's work demonstrates that multiple and predicate dispatch can be compiled into lookup DAGs and optimized using static and profile information. citeturn601978search6 But for Telos, the strongest engineering design is to retain a slow reference selector and prove or differentially test:

\[
PlanSelect(plan, tuple) = DeclarativeSelect(routeSet, tuple)
\]

for all relevant tuples. That separates semantic correctness from optimization correctness.

### World identity is too coarse for cache invalidation and too fine for reuse

A cache guarded only by `WorldId` is sound but pessimistic: every world publication invalidates everything. A cache keyed only by route fingerprints risks missing semantic dependencies such as parent inheritance, protocol conformance, structural surfaces, variance declarations, type aliases, or result contracts.

Rust's incremental system uses stable fingerprints and a dependency graph precisely so unchanged semantic results can remain valid across sessions. citeturn664121search0turn664121search3 ThinLTO similarly uses module summaries and content hashes to make cross-module analysis incremental. citeturn664121search2turn664121search49

Telos therefore needs **dependency-complete semantic fingerprints**, not just deterministic hashes.

### Compile-time denial of service needs explicit budget semantics

The report recognizes exponential worst cases but does not yet appear to define resource governance. BDD size can grow exponentially; dynamic reordering helps but is heuristic. citeturn658669search8turn171453search0 Real type systems also encounter exponential compile-time pathologies: Rust has documented cases where recursively expanding types produce exponential compile time or effectively nonterminating monomorphization. citeturn171453search9turn171453search10

The security implication is standard algorithmic-complexity denial of service: adversarial inputs can intentionally drive worst-case behavior. citeturn171453search8 Telos therefore needs budgets for region nodes, solver steps, recursion depth, witness search, BDD reorder work, memory, and route-plan size.

Critically, the fallback policy must be judgment-sensitive. A compiler may conservatively reject an unproved static route call after exhausting a mandatory proof budget; it may not conservatively **accept** one. Optimization queries can simply fall back to generic dispatch.

### Determinism is not guaranteed by hashing alone

The report should specify that canonical fingerprints are invariant under thread scheduling, hash-map iteration order, incremental evaluation order, and BDD reordering policy. Parallel compilation makes this nontrivial.

Stable hashing as used by rustc explicitly requires stable representations across compiler sessions. citeturn664121search0 If Telos's region canonicalizer uses adaptive variable ordering, the report must decide whether the ordering is part of the persisted identity or whether semantic fingerprints are computed independently of physical BDD layout.

### Testing remains too implementation-oriented and not semantic enough

The prior audit already asks for fuzzing and differential validation. fileciteturn0file0 The missing step is a **finite-domain executable oracle** capable of enumerating every value/type relation in deliberately tiny Telos worlds. That gives exact answers for subtype, overlap, coverage, selected arm, result type, and world evolution on bounded models.

This should coexist with randomized/property-based testing. QuickCheck established the effectiveness of custom generators for algebraic properties. citeturn806886search3 Csmith showed that randomized differential testing finds large numbers of real compiler bugs. citeturn806886search2 Hephaestus specifically targets type-system bugs and reported 156 bugs across Java, Kotlin, and Groovy compilers. citeturn171453search12 Specification-based compiler testing using executable semantics has likewise found previously unknown semantic bugs. citeturn806886search5

### The benchmark plan still lacks adversarial and tail-latency requirements

Average compile time and average dispatch latency are not sufficient. Route algebra is exactly the kind of workload whose pathological cases dominate developer experience.

The benchmark suite should report at least P50/P95/P99 and maximum for:

- subtype/emptiness query latency;
- route admission;
- coverage;
- witness generation;
- plan construction;
- incremental rebuild;
- world publication;
- first dispatch and steady-state dispatch;
- memory peak;
- certificate size/check time.

It should explicitly include 64, 128, 256, 512, and 1024 logical atoms or equivalent symbolic complexity, even if those cases exceed current production limits, because a symbolic algorithm that merely moves the 64-way explosion into a BDD is not a scalability win.

## Source- and specification-dependent unknowns

The following issues cannot be responsibly “resolved” from external literature because they depend on Telos's normative semantics. They should be treated as **specification blockers**, not implementation details.

| Specification-dependent question | Why it matters |
|---|---|
| What exactly is the semantic universe for complement? | Determines negation, top/bottom, difference, coverage, and witnesses. |
| Is Telos open-world at the type level, route-contribution level, both, or neither within a `DispatchWorld`? | Determines whether negative facts are monotone and cacheable. |
| Does `Bottom` denote semantic impossibility, non-instantiability, or both? | Affects witness generation and exhaustiveness. |
| Is `Dynamic` unknown, top, existential, erased representation, or boundary marker? | Determines subtyping and runtime-check semantics. |
| Are structural/protocol types interpreted relative to viewer/module/capability? | Determines judgment identity and caching. |
| Are existential packages transparent to route dispatch? | Affects applicability and generic inference. |
| What variance forms are legal in route signatures? | Determines decidability. |
| What recursive type semantics does Telos use? | Determines subtype algorithm and canonicalization. |
| Can nominal inheritance contain cycles or repeated generic instantiation? | Affects termination and overlap theory. |
| Are conditional-entry guards purely type/world predicates or arbitrary value predicates? | Decides whether type-region coverage is sufficient. |
| Can guards have effects? | Affects reproducibility and dispatch semantics. |
| Is arm priority derivable only from specificity, or are there declaration/order rules? | Determines coherence. |
| Does an explicit meet arm need to cover the exact semantic intersection or merely some operational overlap? | Determines ambiguity closure. |
| What result covariance is required when more-specific arms are added? | Determines route evolution compatibility. |
| Are effects part of method/route type? | Determines result/effect coherence. |
| What is the normative behavior when a mandatory proof reaches a complexity budget? | Determines language acceptance semantics. |
| Which types must be runtime-reifiable? | Determines TypeTestPlan completeness. |
| What metadata is guaranteed across FFI? | Determines safe dynamic dispatch. |
| May old worlds be invoked indefinitely by captured families/methods? | Determines world reclamation and ABI. |
| Is `.telosc` trusted, verified, or merely a cache? | Determines certificate/checker architecture. |
| Is a package allowed to add an arm to another package's route? | Determines evolution and coherence scope. |

Until these questions are fixed, no implementation should encode assumptions about them into `CanonicalRegion`, `TypeTestPlan`, or persisted certificates.

## Novel research and design opportunities

Several improvements go materially beyond both the completed report and the prior audit.

### Separate semantic IR from solver IR

Do not make the BDD or normalized DAG the semantic authority. Introduce two representations:

```text
SemanticRegion
    stable, context-explicit, persistent, declarative

SolverRegion
    ephemeral, algorithm-specific, BDD/SAT/SMT/DAG representation
```

This lets Telos replace BDDs, adjust variable ordering, or introduce SMT without invalidating serialized semantic identities.

A useful invariant is:

\[
Decode(CompileSolverRegion(R)) \equiv R
\]

while permitting many solver layouts for one semantic region.

### Use a hybrid fast path rather than one universal decision procedure

The majority of real route queries may be simple nominal cases. Telos should therefore classify queries before invoking the full Boolean solver:

```text
exact nominal equality
→ nominal ancestor/range check
→ simple generic variance check
→ small union/intersection algebra
→ symbolic region engine
→ SMT/reference fallback
```

Julia's experience is relevant here: its production subtype implementation contains specialized machinery for tuples, unions, existential variables, and invariant constructors rather than reducing everything to one generic algorithm. citeturn486211search3turn486211search38

The acceptance criterion should be that the fast paths are observationally identical to the reference semantics, not merely “usually correct.”

### Prefer lazy difference construction for coverage

Instead of immediately constructing:

\[
S - \bigcup_i A_i,
\]

represent uncovered space lazily:

```text
ResidualRegion {
    base: S,
    exclusions: [A1, A2, ...]
}
```

Materialize or normalize only when a solver needs it. This can preserve product structure and avoid premature Boolean expansion.

### Make BDD ordering adaptive but non-semantic

Bryant's canonicality depends on a fixed ordering, while Rudell's work shows dynamic reordering can dramatically reduce space in practice. citeturn658669search8turn171453search0 Telos should therefore allow adaptive ordering **inside a solver instance** while keeping persisted semantic fingerprints independent of that order.

Candidate initial ordering heuristics should put cheap/high-discrimination predicates first: exact nominal identity, sealed variant tags, generic constructor identity, nominal ancestry, then structural/protocol predicates. Profile data can refine execution-plan ordering later, but it must never change semantics.

### Introduce semantic-aware cache policies

Cache entries should carry dependency classes:

```text
TypeGrammarStable
NominalHierarchyStable
ProtocolSurface(viewer)
GenericVarianceStable
RouteSetStable(selector)
WorldLocal
RepresentationStable
```

This permits selective persistence. A pure Boolean simplification can survive world changes; an overlap proof involving an open protocol surface may not.

### Treat witness minimization as a first-class optimization

A counterexample region like:

```text
(A | B) & !C & List<X where X <: Number>
```

is useful to the solver but bad for users. The diagnostic layer should search for a smaller witness under a cost function:

\[
cost =
w_1 \cdot constructors +
w_2 \cdot negations +
w_3 \cdot genericDepth +
w_4 \cdot viewerFacts
\]

SMT-based semantic-subtyping work demonstrates the practical value of counterexample generation. citeturn195151search2 Telos should optimize for **human-minimal semantic witnesses**, not merely first-found solver models.

### Make proof checking independent and deliberately weaker than proof search

A strong architecture is:

```text
complex solver
   ↓
compact derivation/certificate
   ↓
small deterministic checker
```

The checker should not contain BDD reordering, heuristics, SMT search, or route-plan optimization. It should only replay primitive rules.

This follows the same trust-reduction principle used by proof-producing SMT ecosystems. citeturn575076search3turn575076search7

### Validate optimized dispatch programs

Introduce a `DispatchPlanCertificate` proving that every leaf corresponds to the declarative selector over the path predicate.

For small plans, validate exhaustively. For larger plans, validate symbolic path partitions:

```text
path_region ⊆ selected_arm.domain
path_region ∩ any_higher_priority_arm.domain = ∅
union(path_regions) = admitted_region
```

This turns route-plan compilation into a certifying optimization rather than part of the language's trusted semantics.

### Share region DAGs across routes

Many route sets will reuse facts such as `Int <: Number`, `List<T>`, protocol conformance, and sealed variant partitions. A global hash-consed immutable region DAG can substantially reduce memory if its nodes are context-safe.

The optimization should be evaluated against contention: global interning improves sharing but can hurt parallel compilation. A likely compromise is thread-local construction followed by deterministic merge/intern.

### Add profile-guided specialization only above the semantic layer

Chambers and Chen showed that profile information can improve dispatch-tree search without altering dispatch semantics. citeturn601978search6 Telos should use profile data only for plan layout, PIC selection, residual-plan cloning, and test ordering.

The optimizer should be budgeted by both latency benefit and code-size cost. This avoids reproducing the general problem where aggressive indirect-call specialization grows code disproportionately.

### Make proof-carrying compilation selective

Not every subtype query needs a persisted certificate. Persist certificates only when they cross a trust or compilation boundary:

```text
exported route coherence
cross-package coverage
world compatibility
serialized optimized dispatch plan
ABI-visible specialization
```

Internal ephemeral queries can use ordinary memoized results. This prevents certificate size from becoming a new compile-time/memory bottleneck.

## Gap-to-evidence matrix

| Gap | Class | Severity | Priority | Evidence / rationale | Candidate implementation | Measurable acceptance test |
|---|---|---:|---:|---|---|---|
| Complement universe undefined | A/B | **Soundness blocker** | P0 | Semantic negation requires a defined model/universe. citeturn658669search0 | `JudgmentContext.universe` + normative semantics | 100% agreement between declarative model and solver for bounded worlds containing negation/top/bottom |
| Dynamic semantics unresolved | B | **Soundness blocker** | P0 | Gradual unknown is not ordinary top. citeturn195151search9 | Separate `DynamicType` semantics from semantic `Top` | Complete truth table for `Dynamic`, union, intersection, negation, subtype, runtime casts |
| Viewer-relative judgments omitted from cache identity | A/B | **Soundness blocker** | P0 | Structural membership can depend on visible structure. citeturn195151search0 | Contextual judgment fingerprints | Same type pair under two viewers must never share a proof unless dependencies prove equivalence |
| Existential/generic variance decidability | A/B | **Soundness blocker** | P0 | Unrestricted existential subtyping can be undecidable. citeturn195151search4 | Restrict route-signature grammar; prove decidability | Termination on adversarial generated signatures; mechanized proof for accepted grammar |
| Applicability/priority/coherence conflated | A | **Soundness blocker** | P0 | Multiple dispatch requires distinct applicability and specificity reasoning. citeturn601978search2 | Separate relations and proof objects | Exhaustive finite-world test that every admitted tuple selects exactly one arm |
| Result-type coherence missing | A | **Soundness blocker** | P0 | New methods can invalidate inferred result assumptions. citeturn601978search5 | `RouteResultCoherenceProof` | Every arm reachable in certified call region has result subtype/effect compatible with static result |
| Guard semantics outside region algebra | A/B | **Soundness blocker** if value-dependent | P0 | Predicate dispatch is strictly richer than type dispatch. citeturn601978search6 | Guard classification: static/world/value/effectful | Guarded route differential tests against reference interpreter |
| Canonical syntax confused with semantic equivalence | A | High | P0 | BDD canonicality is order-relative. citeturn658669search8 | Semantic IR separate from solver IR | Equivalent randomly generated regions yield identical semantic decisions regardless of solver ordering |
| Constructor satisfiability theory unspecified | A | High | P0 | Boolean shell does not solve generic/nominal theory | Theory solver interface beneath Boolean engine | Differential results against finite oracle + SMT baseline on generated constructor constraints |
| Three-way proof result has unsafe callers | A | High | P0 | `Unknown` cannot mean success for mandatory proofs | Judgment-specific result types | Static checker contains no code path mapping Unknown→accepted |
| Independent certificate checker absent | A | High | P1 | Independent checking reduces solver TCB. citeturn575076search7 | Small deterministic checker | Mutate every certificate rule/operand; checker rejects 100% invalid mutations |
| Static/runtime correspondence theorem absent | A/B | **Soundness blocker** | P0 | Runtime witnesses/metadata must match static semantics. citeturn664121search32 | Canonical `TypeTestPlan` + correspondence spec | Exhaustive bounded-value agreement plus randomized runtime differential tests |
| Erasure/FFI runtime testability unspecified | B | **Soundness blocker** | P0 | Exact runtime membership may require metadata | `Reifiability` classification | Compiler rejects selecting routes requiring unavailable runtime evidence |
| Recursive-type termination not defined | A/B | High | P1 | Recursive subtyping requires coinduction/memoization. citeturn486211search18 | Coinductive/SCC solver | Termination and bounded memory on recursive benchmark family |
| Product-region factoring absent | A | Performance | P1 | Cartesian expansion can erase structure | Factored product DAG | 10×–100× synthetic product scaling without exponential materialization on factorable cases |
| BDD ordering policy absent | A/C | Performance | P1 | Ordering strongly affects BDD size. citeturn171453search0turn171453search6 | Adaptive solver-local ordering | P95 node count and solve time improve over fixed declaration order on benchmark corpus |
| Compile-time DoS budget missing | A | Security/performance | P0 | Worst-case symbolic algorithms can explode. citeturn171453search8 | Query CPU/memory/node budgets | Adversarial suite stays within configured resource ceiling with sound fallback |
| Cache dependencies incomplete | A | Soundness/performance | P0 | Stable fingerprints require dependency completeness. citeturn664121search0 | Semantic dependency graph | Mutation of each dependency invalidates exactly affected proof/cache entries |
| Parallel determinism not specified | A | Engineering | P1 | Stable artifacts require schedule-independent identity | Deterministic canonical merge/fingerprint | Bit-identical semantic artifacts across ≥100 randomized parallel schedules |
| Dispatch-plan validation absent | A/C | High | P1 | Optimized dispatch is another compiler transformation | Certifying plan compiler | Fuzz millions of runtime tuples: plan selector == declarative selector |
| Evolution compatibility proof incomplete | A/B | High | P1 | World changes affect dispatch/result assumptions. citeturn601978search1 | `WorldDelta` semantic dependency validation | Adding unrelated routes causes zero invalidation; affected routes invalidate precisely |
| Finite-domain semantic oracle missing | A/C | High | P0 | Executable semantics is a strong compiler oracle. citeturn806886search5 | Tiny exhaustive Telos model | Full enumeration up to configured world/value size agrees with production engine |
| Metamorphic/type-system fuzzing incomplete | A/C | High | P1 | Specialized typing fuzzers find many real bugs. citeturn171453search12 | Type-aware generator + equivalence mutations | Continuous campaign with zero unexplained mismatches; seeded mutants detected |
| Scaling beyond 64 atoms unproven | A | Performance/UX | P1 | Symbolic representation can still be exponential. citeturn658669search8 | Hybrid eager/symbolic solver | Published P50/P95/P99 for 64–1024 logical atoms and adversarial families |
| Witness quality unspecified | A/C | UX | P2 | Semantic systems can generate counterexamples. citeturn195151search2 | Witness minimizer | Human-oriented witness complexity decreases ≥50% versus raw solver witness on corpus |
| Real workload data missing | A | Performance | P1 | Planner choices should follow route distributions | Instrument Telos corpus | Corpus statistics published before threshold/heuristic freeze |

## Prioritized research and implementation roadmap

The work should proceed in dependency order rather than by subsystem ownership. The first milestone is a **normative semantic kernel**: define the value universe, top/bottom, negation, `Dynamic`, viewer/world parameters, recursive semantics, generic variance, existential behavior, and runtime reifiability. From that kernel, define declarative judgments for subtype, emptiness, overlap, route applicability, specificity, coherence, coverage, and result/effect coherence. No BDD or cache structure should be considered normative at this stage. Semantic-subtyping research shows that algorithmic completeness follows from a carefully defined model, not the reverse. citeturn658669search0turn195151search1

The second milestone is an **executable reference semantics plus finite-domain oracle**. Implement the intentionally slow versions first: denotational/bounded subtype, exhaustive tuple dispatch, straightforward coverage, and explicit world evolution. Use that implementation as the oracle for every later fast path. Specification-based testing and differential compiler testing both have strong evidence of finding semantic bugs that ordinary unit tests miss. citeturn806886search5turn806886search2

The third milestone is a **decision-procedure bake-off**, not premature commitment to BDDs. Implement at least four backends behind one semantic API: small-region eager normalization, BDD/ROBDD, a structural semantic-subtyping algorithm, and an SMT encoding for oracle/baseline use. Benchmark real and adversarial route sets. Bryant's work gives BDDs strong operational foundations, but also explicitly acknowledges exponential worst cases; adaptive reordering mitigates rather than removes the risk. citeturn658669search8turn171453search0

The fourth milestone is **proof objects and checking**. Define a compact derivation language for the primitive Telos type/route rules and build the checker independently of the production solver. Only after mutation testing shows that the checker reliably rejects corrupted certificates should `.telosc` persist those certificates. Proof-producing SMT work provides a mature architectural precedent for keeping search complex and checking small. citeturn575076search3turn575076search18

The fifth milestone is **runtime correspondence**. Design runtime metadata and `TypeTestPlan`, including FFI and erased generic cases, then test the correspondence property exhaustively in bounded worlds. Dispatch-plan compilation should consume only these validated predicates. The runtime planner can then experiment with Chambers–Chen DAGs, Maranget-style decision trees, flat bytecode, multiway switches, and profile-guided specialization without changing language semantics. Chambers–Chen demonstrates both static pruning and profile-directed dispatch optimization, while Maranget demonstrates that decision-test selection materially affects compiled match quality. citeturn601978search6turn658669search9

The sixth milestone is **incrementality and world evolution**. Every semantic result should expose dependencies sufficient for precise invalidation; stable fingerprints should be computed from semantic inputs rather than physical solver representation. Rust's red-green system demonstrates cross-session stable fingerprints and result validation; ThinLTO demonstrates compact summaries merged at link time without eagerly loading complete module bodies. citeturn664121search0turn664121search2 The Telos equivalent should support route-summary linking, selective world validation, and deterministic parallel execution.

The seventh milestone is **optimization under explicit resource budgets**. Introduce hybrid fast paths, lazy simplification, adaptive variable ordering, region DAG sharing, semantic-aware cache eviction, residual plan reuse, PICs, and profile-guided specialization one at a time. Every optimization must have three measurements: speedup, memory/code-size impact, and semantic differential-test result. Compile-time budgets must be part of the public compiler behavior so malicious or accidental pathological types cannot monopolize CPU or memory. Algorithmic-complexity attacks are an established class of denial-of-service vulnerability. citeturn171453search8

The performance gate should not be “better average time.” Before declaring route algebra implementation-closed, Telos should publish distributions over real workloads and constructed adversarial families: P50/P95/P99/max query latency, peak memory, region-node counts, certificate size, certificate verification cost, world-build latency, incremental invalidation fan-out, cold and warm dispatch latency, and generated-code size. The benchmark must explicitly include symbolic cases beyond the current 64-atom threshold so that the implementation demonstrates genuine scaling rather than merely moving the explosion to another representation.

The **next three research investigations** should therefore be:

1. **Telos semantic kernel and decidability boundary.** Formalize universe/complement, `Dynamic`, viewer-relative structural types, existentials, generic variance, recursion, nominal inheritance, and reifiability. Derive the exact decidable route-signature grammar. Compare the resulting fragment against Frisch–Castagna–Benzaken semantic subtyping, CDuce's polymorphic set-theoretic work, Julia's decidability boundary, and recent parametric structural-subtyping results. Success means a written declarative semantics, a termination/decidability argument for mandatory compiler judgments, and an executable bounded model. citeturn658669search0turn486211search25turn195151search4turn195151search8

2. **Hybrid region solver and proof experiment.** Implement the same semantic API over eager normalized regions, ROBDDs with multiple orderings, structural semantic-subtyping algorithms, and an SMT baseline. Include negative generic constraints, products, recursive types, emptiness, coverage, and minimal witnesses. Build an independent proof checker concurrently. Success means zero mismatches against the finite oracle, sound behavior under budget exhaustion, and benchmark data through at least 1024 logical atoms/equivalent predicates. BDD experiments must include adaptive ordering because variable ordering has a demonstrated major effect on representation size. citeturn658669search8turn171453search0turn195151search2

3. **Static/runtime/world correspondence prototype.** Build `TypeTestPlan`, a slow declarative selector, two optimized dispatch-plan representations, world-delta dependency tracking, and certificate-aware `.telosc` summaries. Test exact methods, virtual families, Dynamic sends, proxies, conditional entries, bilateral operators, reflection, and FFI through the same semantic authority. Success means every optimized selector agrees with the reference selector, world changes invalidate exactly the dependent products, artifacts rebuild deterministically in parallel, and runtime membership agrees with static semantics on exhaustive bounded worlds. Julia's world-age work, rustc's dependency fingerprints, ThinLTO's summary index, and Swift's resilient dispatch mechanisms provide relevant implementation precedents without dictating Telos semantics. citeturn601978search1turn664121search0turn664121search2turn664121search6

The report's core architectural thesis—**semantic route proof first, residual runtime discrimination second**—remains strong. The closure claim should stop there. The remaining work is not merely optimization polish: it includes unresolved definitions that can change the answer to subtype, overlap, coverage, dispatch, runtime membership, and artifact validity. Until those definitions and correspondence proofs exist, Telos has a promising route-algebra architecture, not yet a closed route-algebra design.