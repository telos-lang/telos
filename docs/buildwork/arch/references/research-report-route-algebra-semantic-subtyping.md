# Telos Route Algebra Investigation: Semantic Subtyping, Symbolic Coverage, and Proof-Producing Regions

## Audit baseline and research scope

The requested handoff file, `/mnt/data/TELOS-NEXT.md`, is **not present in the active workspace**. The full prior audited report is also not available as a separate artifact. The only uploaded project material available here is `Pasted text.txt`, which contains the audit titled *“Audit of the deep-research report: what is still missing.”* I therefore treat that audit as the authoritative handoff for this pass, but I do **not** infer any normative TELOS-NEXT rule that is merely referenced by the audit and not reproduced in it.

The available audit identifies one gap above all others: Telos's architecture assumes operations such as `subtype`, `overlap`, `meet`, `disjoint`, `coverage`, `leastApplicable`, and `routeSubtype` without establishing the concrete algorithms, representations, proof objects, or complexity policy needed to implement them. It explicitly calls this **the highest-priority missing research**, elevates CDuce and semantic subtyping to Tier A, and asks the next investigation to specify an actual `RouteTypeAlgebra` whose operations return proof-producing results rather than bare Booleans. It also calls out symbolic `ROUTE-COVER` as the immediate follow-on: coverage should be investigated as set subtraction and emptiness rather than only Cartesian atom enumeration with a 64-atom limit. fileciteturn0file0

The audit's effective acceptance criteria for this pass are therefore recoverable even though TELOS-NEXT itself is missing. The next design must answer whether intersections are empty, how applied generics overlap under variance, whether an overlap must be representable as a source-level Telos type, how coverage can be proved without enumerating all atoms, and how failed proofs yield useful uncovered/counterexample regions. It must also expose complexity rather than hiding it behind an outer `O(n²)` arm comparison. fileciteturn0file0

The timing of this investigation is unusually favorable. OOPSLA 2026 has just published Laurent and Nguyễn's *Implementing Set-Theoretic Types*, a practical implementation study expressly aimed at bridging the gap between the mathematical formulation of set-theoretic types and real compiler data structures and algorithms. It covers unrestricted union, intersection and negation, recursive types, polymorphism, subtyping, and overloaded behavior, and evaluates alternative representations and optimizations against the historical CDuce implementation. citeturn484020view0turn162009search1

**Research conclusion:** the audit's highest-priority gap can be closed far enough to start implementation. Telos should make a symbolic, proof-producing **canonical region algebra** the authority beneath route coherence, `ROUTE-COVER`, overlap/meet reasoning, and route-set subtyping. Source-level `Ty` should not itself be required to represent every intermediate overlap or difference.

## Findings on the canonical RouteTypeAlgebra

The strongest foundation is the semantic-subtyping identity that reduces subtyping to emptiness. If types denote sets of values, then

\[
A <: B
\quad\Longleftrightarrow\quad
A \setminus B = \varnothing
\quad\Longleftrightarrow\quad
A \land \neg B = \varnothing .
\]

This is not merely a mathematical convenience. CDuce's semantic-subtyping work derives a complete algorithm by reducing subtyping to emptiness, and the 2026 SSTT implementation uses the same reduction as its basic computational interface. citeturn829009view0turn484020view0

That gives Telos a much smaller semantic kernel than the audit's apparent list of independent operations suggests. `subtype`, `disjoint`, `overlap`, `equivalent`, `subtract`, and coverage can all reduce to Boolean region operations plus one authoritative emptiness procedure:

```rust
trait RouteTypeAlgebra {
    fn region_of_type(&self, ty: Ty) -> CanonicalRegion;

    fn union(
        &self,
        a: CanonicalRegion,
        b: CanonicalRegion,
    ) -> CanonicalRegion;

    fn intersect(
        &self,
        a: CanonicalRegion,
        b: CanonicalRegion,
    ) -> CanonicalRegion;

    fn subtract(
        &self,
        a: CanonicalRegion,
        b: CanonicalRegion,
    ) -> CanonicalRegion;

    fn complement(
        &self,
        a: CanonicalRegion,
    ) -> CanonicalRegion;

    fn empty(
        &self,
        a: CanonicalRegion,
        budget: ProofBudget,
    ) -> ProofResult<EmptinessProof>;

    fn subtype(
        &self,
        a: CanonicalRegion,
        b: CanonicalRegion,
        budget: ProofBudget,
    ) -> ProofResult<SubtypeProof>;

    fn overlap(
        &self,
        a: CanonicalRegion,
        b: CanonicalRegion,
        budget: ProofBudget,
    ) -> ProofResult<OverlapEvidence>;

    fn cover(
        &self,
        static_region: CanonicalRegion,
        arms: &[CanonicalRegion],
        budget: ProofBudget,
    ) -> ProofResult<CoverageProof>;
}
```

The key design change from the audited proposal is the distinction between a **source/compiler type** and a **canonical region**. The audit asked what happens if the exact overlap of two Telos types is not representable as a Telos type. The answer should be: this is not an error and should not weaken the algebra. `meet(A,B)` should return a `CanonicalRegion`, not necessarily a source-reifiable `Ty`. CDuce/SSTT already operate internally on Boolean descriptors whose role is to denote sets, not to preserve programmer syntax. SSTT represents Boolean combinations using ordered Binary Decision Trees whose atoms can be complex type constructors; their interpretation directly denotes union, intersection and complement of regions. citeturn484020view0

A useful Telos representation is therefore:

```rust
struct CanonicalRegion {
    root: RegionNodeId,
    fingerprint: RegionFingerprint,
}

enum RegionAtom {
    Nominal(NominalAtom),
    Variant(VariantAtom),
    Generic(GenericAtom),
    Tuple(TupleAtom),
    Structural(StructuralAtom),
    Protocol(ProtocolAtom),
    Singleton(SingletonAtom),
}
```

and internally a region node should be a reduced ordered decision structure over those semantic atoms, not a fully materialized DNF. SSTT's 2026 design is especially relevant here: its BDTs are variants of reduced ordered BDDs, but leaves may carry richer lattice elements and the implementation deliberately does not require global DAG/hash-cons sharing. Its semantic simplification removes branches that are redundant because of semantic relations between atoms, not merely syntactic equality. citeturn484020view0turn662349view2

That last point matters for Telos. Suppose `Dog <: Animal`. A purely propositional BDD regards `Dog` and `Animal` as unrelated Boolean variables, whereas Telos knows that `Dog ∧ ¬Animal` is empty. A useful route-region representation must therefore combine ordinary Boolean canonicalization with **semantic atom relations**. SSTT's semantic simplification was designed for exactly this situation: its atoms may be correlated by subtyping, and the simplifier uses those semantic facts to remove redundant decision nodes. citeturn484020view0

Applied generics should enter the same algebra as first-class atoms with constructor identity and declared parameter variance, rather than being expanded ad hoc by the route system. The 2026 SSTT work describes tagged constructors as a modular mechanism for disjoint constructor families and notes that the representation generalizes to opaque types with invariant or covariant parameters. It also emphasizes that new type constructors can often be integrated without modifying the outer Boolean machinery. citeturn286344view0turn286344view2

For Telos, a generic atom should therefore expose a constructor-specific relation:

```rust
trait RegionConstructor {
    fn compare(
        &self,
        lhs_args: &[CanonicalRegion],
        rhs_args: &[CanonicalRegion],
        ctx: &mut ProofContext,
    ) -> ConstructorRelation;

    fn intersect(
        &self,
        lhs_args: &[CanonicalRegion],
        rhs_args: &[CanonicalRegion],
        ctx: &mut ProofContext,
    ) -> ConstructorIntersection;
}
```

For a covariant `List<T>`, `List<A> <: List<B>` follows from `A <: B`; for an invariant constructor, equality/equivalence of the relevant parameter regions is required. Distinct nominal generic constructors can be declared disjoint where Telos's runtime/value semantics permit that conclusion. The exact variance rules remain a normative dependency on the unavailable TELOS-NEXT specification; this report establishes the machinery, not those missing language rules.

Multiple dispatch is naturally represented in the same algebra by making an arm's admitted domain a **region of argument tuples**. For an arity-\(k\) route arm,

\[
R_i = T_{i0} \times T_{i1} \times \dots \times T_{i(k-1)}.
\]

A call site's static domain is likewise

\[
S = S_0 \times S_1 \times \dots \times S_{k-1}.
\]

Semantic-subtyping research already handles product types as proper set-theoretic constructors; CDuce's algorithm decomposes product-region emptiness into component conditions rather than enumerating every product value. citeturn829009view1turn854533view2 Telos can use an n-ary tuple atom directly rather than encoding nested binary products, but the semantics are the same.

This immediately makes the key route predicates precise:

```text
disjoint(A, B)  := empty(A ∩ B)

overlap(A, B)   := nonempty(A ∩ B)

subtype(A, B)   := empty(A \ B)

equivalent(A,B) := subtype(A,B) && subtype(B,A)

meet(A, B)      := A ∩ B          // always a CanonicalRegion
```

The result is stronger than a special-purpose multimethod algorithm because it gives route coherence, coverage, diagnostics, and route-set subtyping the same mathematical authority.

## Symbolic ROUTE-COVER and proof products

The audit's criticism of the current 64-atom scheme is well founded. The right semantic definition of static route coverage is:

\[
U
=
S
\setminus
\bigcup_i R_i
\]

and coverage holds exactly when

\[
U = \varnothing .
\]

That formulation is a direct application of the same Boolean region algebra used for subtyping. It does not require enumerating the Cartesian product of union members and sealed variants before proving anything. CDuce's semantic-subtyping literature already shows that a Boolean type need not be reasoned about by eagerly enumerating its semantic values; subtyping is reduced to symbolic emptiness of a canonical Boolean expression. citeturn829009view0turn829009view1

SSTT provides stronger implementation evidence against eager materialization. Its representation uses decision trees for Boolean combinations of atoms, and the authors explicitly discuss the danger of generating potentially exponential structures eagerly. Their implementation uses structural decomposition and memoized/fixed-point reasoning over recursive graphs rather than first expanding the entire semantic object. citeturn854533view2

Accordingly, `ROUTE-SPLIT-LIMIT = 64` should not remain the semantic definition of coverage. It can remain useful during migration as a cheap finite oracle or a fallback diagnostic strategy for regions consisting solely of explicitly enumerable sealed alternatives, but the canonical proof should be:

```rust
fn cover(
    static_region: CanonicalRegion,
    arms: &[CanonicalRegion],
) -> ProofResult<CoverageProof> {
    let admitted =
        arms.iter()
            .copied()
            .fold(EMPTY, |u, arm| union(u, arm));

    let uncovered = subtract(static_region, admitted);

    match empty(uncovered, COVERAGE_BUDGET) {
        Proven(empty) =>
            Proven(CoverageProof {
                static_region,
                admitted,
                emptiness: empty,
            }),

        Refuted(nonempty) =>
            Refuted(CoverageCounterexample {
                uncovered,
                witness: nonempty.witness,
            }),

        Unknown(reason) =>
            Unknown(reason),
    }
}
```

This design closes a second audit gap: diagnostics no longer need to reconstruct failure information after a Boolean `false`. The failing object **is the uncovered region**.

A useful proof-product hierarchy is:

```rust
enum ProofResult<P, C = Counterexample> {
    Proven(P),
    Refuted(C),
    Unknown(ComplexityReason),
}

struct SubtypeProof {
    lhs: CanonicalRegion,
    rhs: CanonicalRegion,
    difference: CanonicalRegion,
    emptiness: EmptinessProof,
}

enum OverlapEvidence {
    Disjoint(EmptinessProof),
    Overlap {
        region: CanonicalRegion,
        witness: RegionWitness,
    },
}

struct CoverageProof {
    static_region: CanonicalRegion,
    admitted_region: CanonicalRegion,
    emptiness: EmptinessProof,
}

struct CoverageCounterexample {
    uncovered: CanonicalRegion,
    witness: RegionWitness,
}
```

There is good precedent for expecting useful counterexamples from semantic subtyping. Castagna and Frisch explicitly identify the ability to exhibit an element lying in one interpretation but not the other as an advantage of semantic subtyping, and note that CDuce uses the semantic machinery to produce informative errors. citeturn412339view1 The current SSTT paper also reports that historical CDuce's subtyping engine works by constructing an inhabitant of the tested region, although SSTT itself changes the implementation strategy for performance. citeturn854533view0

Telos should separate two forms of counterexample. A **concrete witness** is possible when all relevant atoms can construct or identify a representative value/type tuple. A **symbolic witness** is always sufficient for compiler diagnostics: for example,

```text
(arg0: Circle & ¬Filled, arg1: List<Int> & ¬List<Number>)
```

or a path through the region decision graph. This means lack of a runtime value constructor never prevents a useful coverage error.

The audit's requested “first slot where the viable frontier empties” can also be derived from the proof rather than implemented as unrelated diagnostic logic. Given an uncovered tuple-region \(U\), project it slot by slot and compare each prefix against the union of compatible arm prefixes. The first projection whose compatible frontier becomes empty is the diagnostic slot. This is an implementation inference from the region formulation rather than a claim established in the external literature, and it needs validation against the exact TELOS-NEXT diagnostic rules once that specification is available.

The same framework handles route coherence. For arms \(A\) and \(B\):

```text
A ∩ B = ∅
    => disjoint; no ambiguity

A <: B or B <: A
    => ordered overlap

otherwise
    => incomparable overlap region I = A ∩ B
```

The unresolved language-specific question is what the required explicit meet arm must prove about \(I\): exact equality, complete coverage by a more-specific arm, or another condition. The audit says TELOS-NEXT makes explicit meet arms normative, but that normative text is unavailable here. Therefore this report deliberately does not invent the admission criterion. The infrastructure needed to check whichever rule TELOS-NEXT defines is now clear: the compiler can form \(I\) exactly as an internal region and compare it against the candidate meet arm with `subtype`, `equivalent`, or `cover`.

## Complexity, representation trade-offs, and failure policy

The audit correctly warned that saying route admission performs `O(n²)` arm-pair checks obscures the real complexity. Modern evidence makes this concern stronger. The 2026 SSTT paper states that semantic subtyping for its full set-theoretic algebra is in EXPTIME and explicitly treats controlling practical representation growth as a central implementation problem. citeturn484020view0 A separate POPL 2026 result on Boolean-algebraic subtyping derives another decision procedure for union, intersection, negation and equi-recursive types, but still has exponential worst-case complexity and proves hardness even without recursive types. citeturn577950search0

There is therefore no credible architecture in which Telos can promise that Boolean route reasoning is “cheap” merely because there are few arms. The implementation needs explicit resource and representation policy.

The newest empirical evidence points toward **semantic simplification as the default**, not blind hash-consing. In SSTT's experiments, representations that did not systematically simplify semantically accumulated sufficiently large intermediate types that some workloads did not finish within the experiment's one-minute limit. Hash-consing shared roughly half of nodes in some cases but did not solve the traversal-growth problem. The authors conclude that systematic semantic simplification offers the best default balance between type size and runtime efficiency for their workloads. citeturn662349view3turn662349view0

The same work provides an important contradictory result that argues against overgeneralizing any one optimization. For simple subtyping instances, caching could be slower because its bookkeeping overhead exceeded the work saved; on repeated complex queries, however, the optimized cached algorithm was dramatically better and a naive variant could time out. citeturn662349view1 Telos should therefore avoid a design where every tiny nominal subtype query is forced through heavyweight global memoization.

A sensible two-level strategy is:

```text
Fast atomic path
    exact nominal equality
    nominal ancestry/range test
    sealed-tag disjointness
    simple generic variance
    singleton equality
        ↓
Symbolic region path
    Boolean combinations
    recursive/applied structures
    tuple regions
    coverage/difference
    incomparable-overlap proofs
```

The canonical region should use decision structures lazily enough that constructing `A | B | C` does not immediately enumerate DNF clauses. CDuce's implementation historically used lazy BDDs for this purpose, delaying distribution of accumulated unions until operations such as intersection, difference or negation require it. SSTT chooses a different trade-off: systematic semantic simplification makes construction more expensive but subsequent operations simpler, and the authors' 2026 benchmarks favor the latter for their corpora. citeturn854533view2 This disagreement is useful rather than problematic: Telos should benchmark both on **actual route regions** before freezing representation details.

`ProofResult::Unknown` also requires a stricter interpretation than the audit sketch might suggest. The underlying semantic relations should be designed as decidable for the supported Telos type fragment; `Unknown` should mean **the compiler's configured resource budget was exhausted or an unsupported semantic atom was encountered**, not “the type relation has three-valued semantics.” Accepting a route world on `Unknown` would make coherence or coverage unsound.

The safe policy is:

```text
Proven  => accept proof obligation
Refuted => reject, with counterexample
Unknown =>
    try a slower exact fallback when enabled;
    otherwise fail closed with a complexity diagnostic
```

For development tooling, Telos may additionally expose an approximate query API, but semantic admission of a `DispatchWorld` should never treat `Unknown` as success.

This recommendation also preserves the value of the existing 64-atom implementation. During rollout it can act as a **differential oracle** for finite sealed domains: run both the old enumerator and the symbolic engine and assert identical coverage/coherence results. That makes the migration much safer than replacing atom splitting in one step.

## Gap-to-evidence and closure matrix

| Audited gap / acceptance criterion | Evidence investigated | Closure for this pass | Remaining uncertainty |
|---|---|---|---|
| `subtype(A,B)` lacks an implementation basis | Semantic subtyping reduces `A <: B` to emptiness of `A \ B`; both classic CDuce theory and 2026 SSTT implement this foundation. citeturn829009view0turn484020view0 | **Closed architecturally.** Implement `subtype` as region difference + authoritative emptiness. | Exact Telos base-atom relation still depends on normative TELOS-NEXT type rules. |
| `overlap`, `disjoint`, `meet` were assumed primitives | Boolean region semantics makes these `nonempty(A∩B)`, `empty(A∩B)`, and `A∩B`; decision-tree representations support Boolean operations directly. citeturn484020view0 | **Closed architecturally.** | The exact coherence rule for an explicit meet arm is unavailable because TELOS-NEXT.md is missing. |
| Exact intersections may not be source-representable | SSTT/CDuce use internal semantic descriptors rather than requiring programmer syntax to be canonical. citeturn484020view0turn412339view1 | **Closed.** `CanonicalRegion` is an internal semantic product; reification to `Ty` is optional. | Diagnostic pretty-printing of non-reifiable regions needs Telos-specific UX design. |
| Applied generic overlap under variance | SSTT's modular constructor model supports tagged constructors and discusses invariant/covariant opaque parameters; outer Boolean machinery remains unchanged. citeturn286344view0turn286344view2 | **Partially closed.** Constructor-specific variance hooks are well justified. | TELOS-NEXT's exact variance, existential, applied-generic, and viewer-relative rules are not available. |
| `ROUTE-COVER` materializes union/sealed-product atoms and stops at 64 | Semantic subtyping proves inclusion by symbolic difference/emptiness; SSTT uses Boolean decision structures and explicitly avoids eager generation of potentially exponential structures. citeturn829009view1turn854533view2 | **Closed architecturally.** Define coverage as `empty(S \ ⋃ arms)`. | Real Telos corpus benchmarks are required before removing the 64-atom fallback entirely. |
| Coverage failure needs a witness | Semantic subtyping can support informative counterexamples; historical CDuce's implementation constructs inhabitants during subtyping. citeturn412339view1turn854533view0 | **Closed at API level.** Return uncovered symbolic region and, where possible, concrete witness. | Concrete inhabitant generation for structural/protocol/generic regions needs a Telos-specific algorithm. |
| Complexity was hidden behind outer `O(n²)` arm comparison | Current work identifies EXPTIME/exponential worst cases; 2026 Boolean-algebraic subtyping proves hardness even without recursion. citeturn484020view0turn577950search0 | **Closed as a design risk.** Add proof budgets, metrics, fallback, and fail-closed behavior. | Actual Telos workload distribution is unknown. |
| Canonical Boolean representation was unspecified | 2026 SSTT introduces BDTs plus semantic simplification; CDuce uses a different lazy-BDD trade-off. citeturn484020view0turn854533view2 | **Partially closed.** Decision structures are the strongest baseline; exact eager/lazy policy must be measured. | Need Telos benchmark corpus before selecting node sharing, simplification frequency, and atom order. |
| Recursive types / cyclic proofs risk unsound memoization | SSTT's emptiness algorithm explicitly treats recursion as a graph/fixed-point problem and warns that naïvely caching provisional recursion results requires invalidating dependents. citeturn854533view3 | **Partially closed.** Proof context must distinguish open assumptions from stable cache entries. | Telos's recursive type semantics are unavailable from the missing normative handoff. |
| `ProofResult` should distinguish proof/refutation/complexity | External algorithms are decidable but may be exponentially expensive; empirical implementations need aggressive representation control. citeturn577950search0turn662349view0 | **Closed with qualification.** `Unknown` is resource/unsupported-result only and must fail closed for semantic admission. | Compiler budget defaults require measurement. |
| One authority should serve coherence, coverage and later runtime type tests | The same set-theoretic representation supplies union/intersection/difference, constructor extension and emptiness/subtyping. citeturn484020view0 | **Closed as architectural recommendation.** | Compilation of canonical regions into runtime `TypeTestPlan` is the next separate research gap, not completed here. |

The most significant item that cannot be closed is normative rather than algorithmic: without TELOS-NEXT.md, this pass cannot certify the exact relation that an explicit meet arm must have to an incomparable overlap, nor can it certify Telos's precise variance, viewer-relative structural/protocol, existential, or route-set-subtyping rules.

## Recommended Telos design

The route algebra should become a first-class compiler subsystem rather than a collection of type-checker helper functions. Its semantic authority should be a `CanonicalRegionStore` with immutable region nodes, stable fingerprints, and a proof context for recursion and memoization.

```rust
struct RouteTypeAlgebra {
    regions: CanonicalRegionStore,
    constructors: ConstructorRegistry,
    subtype_cache: SubtypeCache,
    proof_limits: ProofLimits,
}

struct ProofContext {
    open: SmallSet<ProofKey>,
    stable: ProofMemo,
    budget: ProofBudget,
    trace: ProofTrace,
}

enum ComplexityReason {
    NodeBudgetExceeded,
    BranchBudgetExceeded,
    RecursionBudgetExceeded,
    UnsupportedAtom(SemanticAtomKind),
}
```

`CanonicalRegion` should be the object exchanged between route coherence, `ROUTE-COVER`, route-set subtyping, diagnostic generation, and eventually `TypeTestPlan` compilation. `Ty` remains the language-facing type representation; conversion from `Ty` to region is authoritative and cached.

The internal representation should start from SSTT's 2026 design rather than reimplementing classic eager DNF. In particular, use ordered Boolean decision nodes over rich atoms, smart constructors, and semantic simplification. SSTT demonstrates that systematic semantic simplification can keep types from pathological growth and that syntactic hash-consing alone is not an adequate substitute. citeturn662349view0turn662349view3

Do **not**, however, copy SSTT's representation mechanically. Telos route regions have a different workload from general polymorphic type inference: they are likely to contain many nominal/variant atoms, fixed-arity tuple products, and repeated arm domains but comparatively fewer higher-order arrow types. The audit itself correctly demanded an empirical study rather than assuming other languages' cost structure transfers unchanged. fileciteturn0file0 The node-ordering policy, semantic-simplification aggressiveness, and sharing strategy should therefore be parameterized until corpus measurements exist.

The minimum proof invariants should be executable properties:

```text
subtype(A,B)  <=> empty(A \ B)

disjoint(A,B) <=> empty(A ∩ B)

equiv(A,B)    <=> subtype(A,B) ∧ subtype(B,A)

cover(S,Rs)   <=> empty(S \ union(Rs))

meet(A,B)     ≡  A ∩ B

subtract(A,B) ≡  A ∩ ¬B
```

For finite sealed universes, each invariant should additionally be checked against brute-force enumeration. For arbitrary regions, property tests should exercise Boolean identities such as commutativity, associativity, idempotence, absorption and De Morgan laws. Recursive cases need cycle-specific tests because the SSTT implementation evidence shows that naïve memoization of provisional recursive emptiness facts can produce dependent stale results. citeturn854533view3

The existing 64-atom `ROUTE-COVER` implementation should be retained temporarily as a **reference backend**, not as the canonical semantics:

```text
Phase A:
    old enumeration is authority
    symbolic engine runs in assertion mode

Phase B:
    symbolic engine is authority
    old enumeration checks finite cases

Phase C:
    old enumeration remains only in tests/debug builds
```

This staged change converts a risky semantic rewrite into a differential-validation exercise.

Finally, all proof artifacts should record semantic inputs and algorithm version rather than being treated as eternal truth:

```rust
struct RegionProofRecord<P> {
    algorithm_version: SemanticAlgorithmVersion,
    input_fingerprint: Fingerprint,
    result: P,
    dependencies: Box<[SemanticDependency]>,
}
```

That keeps this work compatible with the audit's later `.telosc` certificate/trust-model gap without prematurely defining artifact ABI.

## Remaining risks and next research or implementation actions

The highest-priority audited gap is now narrowed from “we do not know how to implement Telos route algebra” to a manageable set of Telos-specific semantic and engineering questions. The external evidence strongly supports semantic-set reasoning, difference-to-emptiness, decision structures, semantic simplification, and proof-producing failure regions. It also decisively rejects the assumption that the relation queries themselves are uniformly cheap. citeturn484020view0turn577950search0

The principal remaining risk is specification incompleteness in this environment. The actual TELOS-NEXT.md must be restored before implementation decisions that depend on exact Telos semantics are frozen. Specifically, its normative definitions are required for explicit meet-arm admissibility, declared generic variance, viewer-relative structural/protocol information, existential `any Tr` behavior, recursive/applied type rules, and route-set subtyping. None of those rules should be reverse-engineered from the audit's prose.

The next implementation slice should be a standalone `RouteTypeAlgebra` prototype with only the smallest Telos atom vocabulary needed to validate the architecture: nominal classes with declared subtype relationships, sealed variants, unions, intersections, negation/difference, invariant and covariant unary generic applications, and fixed-arity tuple regions. It should implement symbolic `subtype`, `overlap`, `disjoint`, `meet`, `subtract`, and coverage, and it should emit an uncovered symbolic witness. This is sufficient to test the core design before structural/protocol and recursive types are added.

The benchmark harness should record region-node count, maximum decision depth, semantic-simplification calls, subtype/emptiness cache hit rate, proof time, allocation volume, and maximum intermediate region size. It should compare at least three policies: plain ordered decision trees, semantically simplified decision trees, and a lazy-union variant modeled on CDuce. That comparison is justified by the current evidence: CDuce's lazy BDD strategy delays potentially expensive distribution, whereas SSTT's newer systematic simplification pays more during construction to make later operations cheaper. citeturn854533view2

The validation corpus should deliberately include the audited pathological cases rather than only ordinary dispatch: large union products that exceed 64 enumerated atoms, partially overlapping generic applications, incomparable multimethod domains, recursively defined types, negative regions produced by coverage subtraction, and repeated queries that expose whether caching pays for itself. SSTT's empirical results show that simple queries may lose from caching while repeated complex queries benefit dramatically, so the benchmark must report results by query class rather than one aggregate number. citeturn662349view1

After that prototype, the next deep-research investigation should be the **runtime type-test compilation** gap already identified by the audit: how a proven `CanonicalRegion` compiles into one authoritative `TypeTestPlan` consumed by route dispatch, `is`, conditional guards, Dynamic checks, and reflection. fileciteturn0file0 That is the logical successor because the work completed here establishes the semantic region IR that such a runtime compiler needs; moving directly to dispatch DAG heuristics before defining executable membership tests would again skip a semantic layer.