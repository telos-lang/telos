# Telos Research Paper Opportunity Analysis

Date: 2026-11-13. Worktree: `next` (uncommitted Universe/typed-dispatch migration in progress).

Scope: an adversarial search for 5–10 research-paper proposals in Telos that could aim at the
standard of the strongest POPL/PLDI/OOPSLA/ECOOP/ICFP papers. About 22 candidate directions
were generated and reviewed hostilely; six survive.

## How to read the evidence labels

The status of every Telos mechanism cited here is labelled, because much of the
research-relevant design is **proposal text, not current Telos**:

| Label | Meaning |
|---|---|
| **Implemented** | Present in current source and exercised by the build. |
| **Partial** | Related infrastructure exists, but not the full contract. |
| **Ratified (buildwork)** | Accepted inside the *future* proposal under `docs/work/history/buildwork/ratified/` or `docs/work/history/buildwork/proto/`. Per `docs/work/history/buildwork/README.md`, this "does not change the current language contract"; `docs/specs` remains authoritative. |
| **Specified** | In `docs/specs` or an accepted TDR. |
| **Absent** | No source implementation found. |

Source evidence was taken from files read in this worktree on 2026-11-13. Paper and award
claims were checked against primary sources where noted; the reference list is at the end.

---

## 1. Executive assessment

### The deepest themes

1. **Static contracts over an open, evolving behavior world.** Telos's buildwork defines
   `DispatchWorld`s: immutable, atomically published behavior snapshots. Every send captures
   the latest world, and publication must preserve the static contracts that loaded code
   already relies on (WORLD-STATIC-COMPAT, `route-sets.md`; TD-WORLD-ASSUMPTION-EXPLICIT and
   TD-WORLD-ROUTE-COMPAT, `arch/typed-dispatch/dispatch-worlds-and-runtime.md` §§38–40).
   Combined with result-monotone, coherent, runtime-selected overloading (ROUTE-MONOTONE,
   ROUTE-GLOBAL-ARMS), this is the most original architectural idea in the repository. It
   reads as a *typed* generalisation of Julia's world age.
2. **Selection is not proof.** Runtime behavior is chosen only by exact runtime types and the
   captured world. Static types prove coverage and bound results, and never select
   (ROUTE-RUNTIME-SELECT: "Adding an annotation or an import can't change the arm";
   COND-VIEW-NOT-SELECTION). That principle is old for multimethods (Cecil, λ&). Applied to
   **conditional members under declared variance** and to **interception over overloaded
   interfaces**, it exposes two crisp, publishable problems:
   - a conditional member is unsound under subsumption unless its guard is monotone, or its
     contract is certified uniformly (COND-UNIFORM-CONTRACT);
   - interception must be indexed by the selected arm as well as the call site
     (INT-SITE-ARM).
3. **Exactness as a design invariant.** Every value is meant to have an exact ground type
   (REIFY-EXACT). That type only moves down the subtype order (REIFY-CLASS-CHANGE,
   PROTO-MONOTONE), and one relation serves the checker, the VM and reflection
   (REIFY-ONE-RELATION). This is what lets Telos aim for structural, overloaded and
   conditional boundary checks without wrappers (VALUE-TYPE-STABLE).
4. **Identity is authority-independent; observation is authority-relative.** Descriptors
   compare without authority, but surfaces, shapes and subtyping are computed relative to a
   viewer (AUTH-IDENTITY-INDEPENDENT, SURF-ACCESS-RELATIVE, VIEW-KEY). The spec itself records
   a real negative fact: viewer-relative structural subtyping is **not monotone** in
   authority when exact or optional entries exist.
5. **"Never guess" as a methodology.** Relations are three-valued (proven, refuted or stuck).
   Budgets are deterministic and charged even on memo hits. Exhaustion is never coerced to a
   Boolean (ROUTE-BUDGET-NO-GUESS; static-evaluation §§7, 10).

### What Telos does unusually well, from a research perspective

The design documents keep refusing to let two authorities answer the same question. There is
one relation, one route-selection kernel (`telos-semantic/src/route_kernel.rs`, already used
by VM dispatch and route reflection), one conditional-applicability authority, one canonical
descriptor factory, and an explicit viewer and world for every judgment (the VIEW-SITES
table). The documents are already shaped like proof obligations. That is rare, and it is what
makes the agreement theorems below plausible to state.

### What is less novel than it first looks

| Telos mechanism | Why it is not novel on its own |
|---|---|
| Route sets: runtime-selected overloading with static coverage, monotone results and meet arms | This is Castagna–Ghelli–Longo's λ& (1995), Cecil, MultiJava (OOPSLA 2000) and Julia. Coverage by atom splitting is a syntactic approximation of semantic subtyping. |
| Route algebra and region-based coverage | CDuce semantic subtyping; Laurent & Nguyễn, *Implementing Set-Theoretic Types* (OOPSLA 2026). The repository's own research reports already reached this conclusion. |
| Surfaces as selector-keyed rows with `Pick`/`Omit`/`Map` | Row polymorphism (Wand, Rémy), Ur's type-level record computation (Chlipala, PLDI 2010), TypeScript mapped types. |
| Reified generics | CLR (Kennedy & Syme, PLDI 2001), Nom (Muehlboeck & Tate, OOPSLA 2017), Swift runtime metadata. |
| `proto` monotone object evolution | Directly overlapped by *Type-Safe Monotonic Object Evolution* (Mirrlees-Black, Wu, Richards, Muehlboeck; OOPSLA 2026), and earlier by the Fisher–Honsell–Mitchell object calculus, monotonic references and Self maps. |
| Module functions as receiverless methods of a closed module class | Newspeak (modules as objects), 1ML. |
| Compile-time budgets | Zig's eval branch quota, Lean's heartbeats, GHC's reduction depth. The novelty is narrower: see P6. |

### Implementation reality (important for every proposal)

- **Route kernel: Partial.** `select_least_arm` (`route_kernel.rs:190`) is shared by VM
  dispatch (`telos-core/src/vm/dispatch.rs:812–826`) and route reflection
  (`telos-core/src/primitive/route_reflection.rs:42`). VM admission uses
  *compiler-certified nominal class-ancestry predicates*, not the semantic relation itself.
- **Reification: Partial.** `runtime_type_of_value` (`telos-core/src/typing/reify.rs:10–27`)
  recovers exact types for sum specializations and data descriptors, but falls back to the
  nominal class for ordinary objects. The repository's soundness report states that
  REIFY-EXACT is unimplemented for generic collections.
- **Runtime reflection placeholders.** `TypeDescriptor.reflect<T>()` and
  `isSubtype(of:viewedFrom:)` currently return `not_implemented`
  (`route_reflection.rs:760`, `:776`).
- **Coinduction: Absent.** `check_subtype_impl` *refutes* a revisited pair
  (`telos-semantic/src/types/relation.rs:673–675`), contrary to PROT-COINDUCTIVE.
- **DispatchWorld: Absent.** There is no `DispatchWorld` in `telos-core` or
  `telos-semantic`. The current VM still uses the override-epoch guard (TDR-0016/0043), the
  two-step pattern that TD-WORLD-NO-DOUBLE-PUBLISH rejects.
- **Interception (I5): Absent** (`arch/dispatch-reflection/IMPLEMENTATION-STATUS.md`).
- **Conditional applicability guards: Absent** (no source hits).
- **Budgets: Implemented.** `QueryBudget::default` (`telos-semantic/src/types/outcome.rs:95–101`)
  and `RelationOutcome` with `BudgetExceeded`/`Blocked`/`DynamicBoundary` (`outcome.rs:392`)
  exist. Static-evaluation memo-replay fuel exists
  (`telos-semantic/src/static_eval/machine.rs:77`, `:390`).
- **Known unsoundness in the current tool, found by the repository's probes**
  (`docs/work/history/buildwork/reports/2026-11-06-soundness-decidability-and-toolchain-investigation.md`):
  - tuple projection lowered to unchecked dynamic sends (PS-03, PS-04);
  - record key order observable, which breaks `===` (RR-01);
  - all three Kennedy–Pierce ingredients admitted (DC-03, DC-04);
  - recursive aliases crash the checker (DC-05).

**Consequence.** No final proposal can be submitted on current implementation evidence alone.
The ranking weighs research strength over readiness, as requested, and labels every gap.

---

## 2. What makes classic PL papers strong

The table is a reference set chosen for relevance to Telos, not a survey. Awards marked ✔
were verified on the SIGPLAN award pages or the authors' pages; unmarked papers are
influential by citation and adoption.

| Paper | Tension resolved | Abstraction introduced | Property that mattered | Evidence | Why it generalised |
|---|---|---|---|---|---|
| Wadler & Blott, POPL 1989, type classes | Ad hoc overloading vs parametric polymorphism and inference | Type classes, translated to dictionary passing | Typing preserved by translation into HM | Small, exact translation | Any language with qualified types (Haskell, Rust traits, Swift protocols, Scala implicits) |
| Mitchell & Plotkin, TOPLAS 1988 | Abstract data types vs typed λ-calculus | ∃-types | "Abstract types have existential type": a slogan that is also a theorem | Formal | Became the vocabulary of modules |
| Necula, POPL 1997, proof-carrying code ✔ (POPL Most Influential Paper 2007) | Running untrusted code vs trust | Code carries proofs; a small checker validates them | Soundness relative to a small trusted checker | Prototype on real code | The pattern "ship evidence, check cheaply at the boundary" |
| Morrisett et al., POPL 1998, TAL ✔ (POPL MIP 2008) | Types vanish at the machine level | Typed assembly | Type preservation through compilation | Compiler | Typed IRs everywhere |
| Chambers, Ungar & Lee, OOPSLA 1989 (Self maps), with PICs (ECOOP 1991) | Dynamism vs performance | Hidden classes and inline caches | Cost model, not a theorem | Real VM | Every JavaScript and Ruby VM |
| Belyakova et al., OOPSLA 2020, world age | `eval` vs optimization | World age; the Juliette calculus | Formal semantics plus correctness of optimizations | Corpus: only 4–9 of more than 4,000 packages bypass world age | The first rigorous account of a pragmatic runtime mechanism |
| Muehlboeck & Tate, OOPSLA 2017, Nom ✔ (Distinguished Paper) | Sound gradual typing vs performance | Nominal typing with runtime type information | Soundness with under 10% worst-case overhead | Compiler plus benchmark lattice | Reframed the "gradual typing is dead" debate |
| Bracha & Ungar, OOPSLA 2004, mirrors ✔ (OOPSLA MIP 2014) | Reflection vs encapsulation and deployment | Mirrors, and the principles of encapsulation, stratification and ontological correspondence | Design principles, no theorem | Case analysis (Self, Strongtalk, JDI) | A vocabulary that later reflective APIs follow |
| Rompf & Amin, OOPSLA 2016, DOT soundness ✔ (OOPSLA MIP 2026) | A long-open soundness question for path-dependent types | Minimal DOT calculus | A soundness proof that had resisted attempts | Mechanised | Scala 3's foundation |
| Jung et al., POPL 2018, RustBelt | `unsafe` libraries vs language safety | Semantic typing in Iris (Iris: POPL MIP 2025 ✔) | Library-level safety theorem | Coq | The template for verifying unsafe abstractions |
| Greenman, Muehlboeck & Tate, PLDI 2014, F-bounded shapes | Undecidable, unwieldy F-bounded subtyping | Material–shape separation | Decidability under the restriction | 13.5 MLOC Java corpus shows the restriction never bites | A negative result turned into a validated discipline |
| Kennedy & Pierce, 2007; Grigore, POPL 2017 | Expressiveness vs decidability | — (negative) | Undecidability of nominal variance; Java generics are Turing-complete | Proofs | Constrained later language designs |
| Leroy, POPL 2006, CompCert ✔ (POPL MIP 2016) | Compiler trust | Verified compiler | Semantic preservation | Real compiler | Verified toolchains |

### Reusable patterns, used here as the quality bar

- **Q1. A named tension with a concrete failing example.** World age, Nom and RustBelt each
  begin with something that breaks.
- **Q2. One abstraction that explains several mechanisms.** Type classes and existentials.
- **Q3. A short theorem statement.** "Abstract types have existential type."
- **Q4. A real implementation that validates the cost model.** Self, Nom, world age.
- **Q5. Corpus evidence that a restriction rarely bites.** World age (4–9 of 4,000+
  packages); shapes (13.5 MLOC).
- **Q6. Negative result plus discipline.** Shapes; Rust's "always applicable" specialization.
- **Q7. A slogan someone can repeat years later.**

Telos proposals were filtered against Q1–Q7. A proposal with no Q1 failing example and no Q3
theorem was rejected, however sophisticated the mechanism.

---

## 3. Telos architectural map

```text
                     ┌─────────────────────────────────────────────┐
                     │ canonical type store + relation             │
                     │ telos-semantic/src/types/{store,relation}.rs │
                     │ outcome.rs: Proven | Refuted | Blocked |    │
                     │   DynamicBoundary | BudgetExceeded …         │
                     └──────────────┬──────────────────────────────┘
          ┌─────────────────────────┼───────────────────────────────┐
          ▼                         ▼                               ▼
  exact reification          surfaces (selector rows)        static evaluation
  REIFY-* (ratified)         SURF-*, PROT-*, VIEW-* (ratified)  docs/spec/lang/typing/static-evaluation.md
  telos-core/typing/reify.rs  conditional members COND-*       static_eval/machine.rs (memo fuel)
  (Partial)                   (Absent in code)                  (Implemented)
          │                         │
          └────────────┬────────────┘
                       ▼
            route sets + shared route kernel
            ROUTE-* (ratified); route_kernel.rs (Partial, shared by VM + reflection)
                       │
       ┌───────────────┼─────────────────────────┬────────────────────────┐
       ▼               ▼                         ▼                        ▼
 typed dispatch   call keys / Invocation     families / methods     DispatchWorld + loaded
 DSP-*, Message   <S,Site,Arm>, Proxy,       FAM-*, AUTH-* provenance  assumptions WORLD-*,
 (Partial)        Capability (Absent: I5)    (Partial: Method, Family) TD-WORLD-* (Absent)
       │               │                         │                        │
       └───────────────┴─────────── reflection authority ─────────────────┘
                         AUTH-*, REFL-NO-UNWRAP, VIEW-KEY (ratified; isSubtype placeholder)
                                          │
                       artifacts: telos-compiler-artifact/src/semantic/world.rs (+proof.rs,
                       per-callable frozen proof graphs), core/artifact/validate.rs (certified
                       route diagnostic products checked at load)            (Implemented/Partial)
```

### The semantic dependencies that matter for research

- **Route selection depends on reification.** Arms admit by the *reified* argument types
  (ROUTE-RUNTIME-SELECT). Without REIFY-EXACT for objects, arm selection on generic
  parameter types cannot be exact.
- **Conditional applicability depends on reification and worlds.** Guards are decided "per
  receiver `TypeId`" in "the send's world" (ROUTE-CONDITIONAL-GUARD, COND-ENTRY).
- **Interception depends on the route kernel and call keys.** The proxy stub performs
  "ordinary generic/least-arm selection, and constructs exact `Site`/`Arm` keys"
  (INT-STUB-PER-ROUTE).
- **World compatibility depends on everything above.** Its assumption vocabulary is
  ExactReceiver, SealedHierarchy, FinalEntry, RouteContract, ConditionalApplicability and
  StableTraitWitness (`dispatch-worlds-and-runtime.md` §38).
- **Reflection depends on viewers.** `is` and subtyping use the viewer named in the
  VIEW-SITES table. Caches must be keyed by viewer and world (VIEW-KEY,
  REIFY-RELATION-WORLD).

---

## 4. Candidate-generation results

Twenty-two directions were generated. The table records the hostile verdict on each.

| # | Candidate | Verdict | Reason |
|---|---|---|---|
| C1 | Behavior-world refinement for live, typed, open dispatch | **Final (P1)** | Tension with a failing example; a typed generalisation of world age; Telos is uniquely positioned. |
| C2 | Conditional members under declared variance and exact reification | **Final (P2)** | Sharp negative result plus discipline; general across Swift, Rust, Scala, Kotlin and Julia. |
| C3 | Arm- and site-indexed typed interception | **Final (P3)** | A precise unsoundness of caller-typed transformers; positive theorem. |
| C4 | Wrapper-free structural boundaries via exact reification | **Final (P4)** | Extends the concrete-types line from nominal to structural, overloaded and conditional types. Weakest novelty of the finals. |
| C5 | Authority-relative total reflection, with viewer non-monotonicity | **Final (P5)** | Representation independence under total reflection; a concrete non-monotonicity result. |
| C6 | Deterministic, cache-invariant budget semantics | **Final (P6)** | Nearly implemented; moderate novelty; empirical angle. |
| C7 | Route sets as a paper in their own right | Rejected | λ&, Cecil, MultiJava, Julia; an expert says "this is λ&" and is right. |
| C8 | Region algebra / semantic subtyping for route coverage | Rejected | CDuce/SSTT (OOPSLA 2026); an engineering adaptation. |
| C9 | `proto`: monotone structural prototype evolution | Rejected (long-term) | Overlapped by *Type-Safe Monotonic Object Evolution* (OOPSLA 2026); not compiled; its soundness is self-described as "a sketch, not a proof". Residual novelty (structural rows, runtime-checked `Live` mutation instead of affine permissions) is not a full paper. |
| C10 | Exact reification without a universal type word | Rejected standalone | CLR already gives exact runtime types without an extra word (per-instantiation method tables). Folded into P4's cost model. |
| C11 | Call keys as derived operation GADTs | Folded into P3 | Alone, this is GADTs, higher-kinded-data "barbies" or TypeScript mapped types. |
| C12 | First-class selector-pattern families | Folded into P5 | Method references, generic functions and Smalltalk method objects are known; the authority-provenance part belongs in P5. |
| C13 | Symbolic rest clauses in selector rows | Rejected | Too narrow; resembles TypeScript index signatures and Ur. |
| C14 | Module functions as methods of a closed module class | Rejected | Newspeak, 1ML. |
| C15 | Static evaluation with compile-time/runtime agreement (CONST-AGREEMENT) | Folded into P6 | `constexpr`, Zig `comptime` and CompCert floats are known. |
| C16 | Typed doesNotUnderstand / typed `perform` | Folded into P3 | Scala `Dynamic`, Ruby `method_missing`. |
| C17 | Certified dispatch predicates validated at artifact load | Folded into P1 | PCC, TAL, WebAssembly validation. In P1 it becomes "artifacts carry typing assumptions". |
| C18 | Decidability restrictions (equal bounds, non-expansive inheritance, regular protocols) | Rejected | Pierce 1994, Kennedy & Pierce 2007, Amadio & Cardelli 1993; Telos applies them correctly but they are not new. |
| C19 | Viewer non-monotonicity of structural subtyping | Folded into P5 | Real and crisp, but too small alone. |
| C20 | "One reified behavioral row algebra" serving typing, reflection, families, interception and attenuation | Folded into P5 and P3 | As stated it is reuse. It becomes research only through an agreement or authority theorem, which P5 and P3 provide. |
| C21 | Probe-driven differential agreement testing (checker vs VM) | Rejected | Chaliasos et al. (OOPSLA 2021, PLDI 2022) on typing-bug finding; a methodology note, not a paper. |
| C22 | Annotation-independent semantics ("types prove, never select") as a global gradual-guarantee-like theorem | Rejected as stated | REIFY-CONSTRUCTION makes inferred and annotated type arguments observable: `Option<Never>::None is Option<String>` is true, while `Option<Int>::None is Option<String>` is false. Telos only guarantees *selection* independence for fixed values. This negative fact is recorded in P4. |

### Tempting rejections, explained

- **Route sets** look like the centrepiece but are the least defensible standalone novelty.
  Their value is as the substrate that makes P1, P2 and P3 non-trivial: ROUTE-MONOTONE is
  the hinge in all three.
- **`proto`** would have been a strong candidate before OOPSLA 2026. *May* changes the run-time
  class of an object to a subclass and uses affine permissions for evolvable references.
  Telos's PROTO-MONOTONE plus runtime-checked `Live` mutation is a different trade-off, but a
  reviewer will cite *May* immediately. The idea also has no implementation.
- **"One relation shared by checker and VM"** is only interesting where it is *not* trivially
  true by sharing code. The real content is soundness of symbolic static answers for every
  ground runtime instantiation, world and viewer. That content lives in P4 and P5.

---

## 5. Ranked final proposals

| Rank | Proposal | Novelty | Depth | Generality | Formal | Systems | Evaluation | Maturity | Clarity | Prior-art defensibility | Impact ceiling | Readiness |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 1 | **P1** Typed world refinement: live open dispatch that preserves static contracts | 8 | 9 | 8 | 8 | 9 | 7 | 2 | 8 | 7 | 9 | Needs implementation + semantic resolution |
| 2 | **P2** Conditional behavior meets subsumption: monotone guards and uniform contracts | 8 | 8 | 9 | 9 | 5 | 7 | 3 | 9 | 7 | 8 | Needs formal proof first (theory can start now) |
| 3 | **P3** Arm-indexed interception: typed intercession without erasure | 7 | 7 | 7 | 7 | 7 | 7 | 3 | 8 | 6 | 7 | Needs implementation (formal core can start now) |
| 4 | **P4** Structural boundaries, checked once: exact reification for wrapper-free soundness | 6 | 7 | 7 | 7 | 8 | 8 | 3 | 7 | 5 | 7 | Needs implementation |
| 5 | **P5** Total reflection, partial observation: authority-relative structural typing | 6 | 8 | 7 | 8 | 5 | 6 | 2 | 7 | 6 | 7 | Needs semantic resolution + implementation |
| 6 | **P6** Budgets are semantics: deterministic, cache-invariant compile-time limits | 5 | 6 | 8 | 6 | 7 | 8 | 6 | 8 | 6 | 5 | Ready now (empirical study needed) |

Scores are 1–10. "Maturity" means the supporting implementation that already exists; it was
deliberately not allowed to dominate the ranking.

---

### P1. Typed world refinement

*Primary contribution: type-theoretic/semantic, with a substantial runtime/implementation
component.*

#### A. Candidate titles

- **Typed World Age: Live Dispatch Evolution That Preserves Static Contracts**
- World Refinement: Sound Live Update for Statically Typed Open Dispatch
- Every Send Sees the Latest World, Soundly
- Assumption-Precise Behavioral Updates for Typed Multiple Dispatch

#### B. One-sentence contribution

We show that a statically typed language with open, runtime-selected dispatch can let *every
new send* observe the latest published behavior, which is more live than world-age freezing,
without recompiling or invalidating loaded code, provided each published world *refines the
typing assumptions recorded by loaded code*. We characterise that refinement and prove
mixed-world executions sound.

#### C. Research problem

The tension is **dynamic evolution vs static guarantees vs optimization**.

- **Julia's world age** (Belyakova et al., OOPSLA 2020) reconciles `eval` with optimization by
  delaying visibility. Code running in an older world does not see new methods until control
  returns to top level, or until `invokelatest`. Julia has no static types, so the question
  "does the update break a typing promise?" never arises.
- **HotSpot-style dependency deoptimization** records *speculative optimization* assumptions,
  such as a unique concrete method found by class-hierarchy analysis, and repairs a violated
  assumption by deoptimizing. A violated **typing** assumption cannot be repaired that way.
  If compiled code promised its caller a `NodeId` and a newly loaded overload returns a
  `String`, there is no correct code to fall back to.
- **JVM HotSwap/DCEVM, .NET Edit-and-Continue and Dart hot reload** classify edits
  ("rude edits", "requires hot restart") by engineering rules, with no semantic account.
- **Dynamic software updating** (Proteus; Stoyle et al., POPL 2005) gives type-safe updates
  through update points and con-freeness, for whole-program C-like code. It does not address
  open, runtime-selected dispatch.
- **Modular multimethods** (Millstein & Chambers, ECOOP 1999 / Information and Computation
  2002; MultiJava, OOPSLA 2000) make separately compiled multimethods type-safe at link time
  in a static world.
- **Loader constraints** (Liang & Bracha, OOPSLA 1998) keep class-name meanings consistent
  across loaders, not behavioral contracts.

No existing semantics answers this question: *in a statically typed language whose dispatch
is open and selected at runtime by exact types, which behavior updates preserve the typing of
code that is already loaded and running, and how can a runtime decide that locally?*

#### D. Telos insight (repository evidence)

- **World model (Ratified, buildwork).** `docs/work/history/buildwork/ratified/route-sets.md`, "Dispatch
  worlds":
  - WORLD-IMMUTABLE and WORLD-ATOMIC-PUBLISH;
  - WORLD-SEND-LATEST: "An ordinary or other live send captures the latest published world at
    its send boundary";
  - WORLD-ONE-SEND: every behavior-sensitive step of a send uses its captured world;
  - WORLD-STATIC-COMPAT: publication "must preserve already-loaded static contracts:
    required selector coverage, route contract subtyping, result covariance, monotonicity,
    and guarded final/direct-binding assumptions … If this cannot be established, reject the
    candidate";
  - WORLD-METHOD-FROZEN, WORLD-FAMILY-SNAPSHOT, WORLD-PROCEED-LIVE, WORLD-PROXY-SHAPE and
    WORLD-CACHE.

  The document states explicitly that these "are proposed semantics, not a claim that the
  current VM implements" them.
- **Assumption vocabulary and validation (Ratified architecture).**
  `docs/work/history/buildwork/arch/typed-dispatch/dispatch-worlds-and-runtime.md`:
  - §5, TD-WORLD-COMPAT-SEPARATE: world IDs carry no semantic order;
  - §38: assumptions such as `ExactReceiver(C)`, `SealedHierarchy(H, fp)`, `FinalEntry(E)`,
    `RouteContract(E, fp)`, `ConditionalApplicability(P)` and `StableTraitWitness(W)` are
    "explicit data, not inferred from machine-code shape";
  - §39: reverse indexes from changed semantic keys to dependent assumptions;
  - §40, TD-WORLD-ROUTE-COMPAT: "An added disjoint arm may be compatible with some loaded
    call regions and incompatible with others; validation should be assumption-precise";
  - TD-WORLD-VALIDATE-NO-REPAIR and TD-WORLD-NO-DOUBLE-PUBLISH.
- **Why many updates are automatically refinements.**
  - ROUTE-MONOTONE: "a more specific arm returns a subtype";
  - ROUTE-RESULT: the static result is the union of the least covering arms' results, "a
    sound bound for any arm that actually runs, including an arm only a subclass or unseen
    impl provides";
  - ROUTE-GLOBAL-ARMS: "ROUTE-MONOTONE and WORLD-STATIC-COMPAT keep an unseen arm sound".
- **Bounded admission before publication.** ROUTE-LINK-CHECK and ROUTE-LINK-BOUNDED run a
  budgeted recheck of merged sets before publication; exhaustion leaves the previous world
  active.
- **Existing substrate (Implemented or Partial).**
  - Artifacts already carry per-callable frozen proof graphs
    (`telos-compiler-artifact/src/semantic/world/proof.rs`, about 940 lines, inside an
    8.9K-line semantic-world module).
  - Load-time validation checks certified route diagnostic products
    (`telos-core/src/artifact/validate.rs`).
  - The shared route kernel exists (`route_kernel.rs`).
  - `DispatchWorld` itself is **Absent**, and the current override-epoch guard (TDR-0016)
    must be replaced.

The Telos distinction is fourfold:

1. Assumption sets are **typing obligations**, not speculation.
2. Capture is **per send**, which is finer than world age's per-top-level freezing.
3. **Mixed-world stacks are normal**: old frames continue while nested sends see newer
   worlds.
4. **Result-monotone, coherent, open overloading** makes a large, precisely characterised
   class of updates refinements by construction.

#### E. Minimal conceptual example

The Telos syntax below is illustrative; ROUTE-ORPHAN requires module `b` to own a type
argument.

```telos
// module a, compiled against world W0
trait Handles<N> { add(_ n: N) -> NodeId }
class Builder {}
impl Handles<Expr> for Builder { add(_ n: Expr) -> NodeId { … } }
fn emit(b: Builder, e: Expr) -> NodeId { b.add(e) }
//   recorded: RouteContract(Builder, #add(_), atom Expr ⇒ result <: NodeId)

// module b, loaded while emit runs in a loop; b owns Literal <: Expr
impl Handles<Literal> for Builder { add(_ n: Literal) -> LiteralId { … } }  // LiteralId <: NodeId
```

The candidate world W1 merges a more specific arm whose result is covariant. `emit`'s
assumption still holds, so W1 refines W0 for `emit`'s assumption set. W1 is published, and the
*next* `b.add(e)` with a literal selects the new arm. Frames already running keep W0 for
their current send.

The same update with `-> String` violates ROUTE-MONOTONE and is rejected at admission.
Removing the `Expr` arm violates coverage, so the candidate is rejected and the old world
stays.

As a calculus: a configuration is `⟨W_n, σ, F₁@W_{i₁} ⋯ F_k@W_{i_k}⟩`; a `publish(W')` step
fires only if `W_n ⊑_{A(σ)} W'`.

#### F. Closest prior art

| System | Superficial similarity | Material difference |
|---|---|---|
| Julia world age (OOPSLA 2020) | Versioned method tables; optimization-safe `eval` | Untyped. Visibility is delayed to top level (a freeze). Telos is *more live* (per send) and constrains *which* updates may publish (refinement), to keep static typing. |
| HotSpot dependencies and deoptimization (Paleczny, Vick & Click, 2001; Hölzle, Chambers & Ungar, PLDI 1992) | Registered assumptions, reverse indexes, invalidation on class load | Assumptions are speculative and repairable; Telos's are semantic and unrepairable, so the answer is to reject publication rather than deoptimize. |
| UpgradeJ (Bierman, Parkinson & Noble, ECOOP 2008) | Typed class upgrades with incremental re-typechecking | Class-version upgrades, not open runtime-selected overloading with per-send world capture. Its formal setting is the right comparison point and must be read in full. |
| Proteus DSU (POPL 2005; TOPLAS 2007) | Type-safe update, con-freeness | Update points in whole-program C; no open dispatch, no worlds captured per send, no overload monotonicity. |
| MultiJava, Millstein & Chambers | Modular safety of open multimethods | Static link-time world; no live publication or mixed-world execution. |
| Liang & Bracha loader constraints | Typing safety across dynamic loading | Name/type consistency, not behavioral route contracts. |
| Dart hot reload, .NET EnC, DCEVM | Live update with static types | Engineering edit classifications; no theorem and no assumption-precise validation. |

**Potential novelty claim:** a refinement relation on behavior worlds, *indexed by the
explicit typing assumptions of loaded code*, under which per-send latest-world capture is
type-safe for open, runtime-selected, result-monotone dispatch, together with a mixed-world
soundness theorem.

#### G. Defensible novelty claim

- **Established fact:** Telos's buildwork specifies the model above (WORLD-*, TD-WORLD-*).
  None of it is implemented.
- **Plausible inference:** under ROUTE-MONOTONE, ROUTE-UNAMBIGUOUS and coherence, adding any
  arm that keeps the merged set admitted preserves every RouteContract assumption. The
  interesting incompatibilities come from conditional applicability, finality, sealed
  hierarchies, frozen proxy shapes and cached generic inference.
- **Hypotheses requiring proof or evaluation:**
  - mixed-world soundness;
  - locality, meaning a refinement check need only inspect assumptions indexed by changed
    keys;
  - most realistic updates are refinements;
  - per-send capture costs little.

#### H. Formalization opportunity

```text
λworld =
    FJ-style core (closed classes, single receiver)
  + route sets: ≥2 arms on one discriminating slot, least-arm runtime selection
  + well-formedness: ROUTE-UNAMBIGUOUS, ROUTE-MONOTONE
  + typed sends that emit assumptions  A ::= RouteContract(C, sel, atom, R) | Final(C, sel) | Sealed(H)
  + worlds W: finite maps (C, sel) ↦ route set, plus finality and sealing
  + publish(W') transition, guarded by  W ⊑_A W'
  + frames tagged with the captured world; per-send capture
  + frozen method handles (WORLD-METHOD-FROZEN) as world-pinned closures
Extension 1: conditional guards (shares calculus with P2).
Extension 2: proxies with fixed shapes (shares calculus with P3).
Omit: generics (or invariant generics only), rows, reflection, budgets, GC, concurrency.
```

#### I. Important theorems

1. **Mixed-world soundness.** Suppose a configuration is well-typed, and every publication
   satisfies `W_old ⊑_{A(loaded)} W_new`. Then it steps or is a value (progress); every step
   preserves typing, including frames typed against older worlds (preservation); and a typed
   send never reaches a terminal miss or a result outside its static bound.
2. **Refinement locality.** `W ⊑_A W'` holds iff it holds for the assumptions indexed by
   `keys(W' ∖ W)`. This justifies the reverse indexes of §39.
3. **Freshness.** Every send initiated after `publish(W')` observes W'. This is the property
   world age deliberately gives up.
4. **Arm-addition lemma.** For admitted, result-monotone, coherent sets, adding an arm that
   keeps the merged set admitted preserves all RouteContract assumptions. No recompilation is
   needed.
5. **Negative result.** Without result monotonicity, every non-trivial arm addition breaks
   some well-typed loaded program. Constructive.

   Corollary: per-send freshness combined with static typing of open overloading
   *requires* ROUTE-MONOTONE, or else world freezing or recompilation.

#### J. Implementation contribution

**Required:**
- immutable, structurally shared dispatch worlds (§35);
- assumption emission in compiler artifacts, building on the existing frozen proof graphs;
- reverse indexes and a candidate validator;
- atomic publication;
- per-send world capture threaded through `send.rs` and `dispatch.rs`;
- world-keyed caches (WORLD-CACHE);
- old-world lifetime under the mark-sweep GC (§§45–48);
- integration with the `telos dev` and REPL loaders;
- replacing the override-epoch guard.

**Existing:**
- the route kernel;
- typed route heads with certified predicates (`dispatch.rs:780–826`);
- artifact proof graphs;
- load-time validation.

This is the largest implementation effort of the six.

#### K. Evaluation (designed to falsify)

1. **Mechanized proof** of theorems 1–5 in Coq, Lean or Agda.
2. **Differential testing.** Generate random programs and update sequences. For each
   published refinement, check that sends issued after publication behave exactly as a fresh
   run in the final world. For each rejected update, construct a witness program it would
   break.
   - *Failure:* any accepted update with no observable violation-free fresh-run equivalent.
   - *Failure:* rejected updates without witnesses, meaning the check is too conservative.
3. **History replay.** Treat consecutive commits of Telos packages (about 1,000 `.telos` files
   and 80K lines today) as live updates, and classify each as admitted, rejected with a
   reason, or out of scope (for example a class shape change). As a cross-language
   comparison, replay method-addition sequences from Julia package histories, translated to
   route sets, and measure what fraction are result-monotone refinements.
   - *Failure:* fewer than about half of method-level edits admitted.
4. **Cost.** Measure per-send capture overhead with `scripts/bench.sh vm` and the Wren
   comparisons (target under 2–3%); publication latency against the number of loaded
   assumptions (expect a trend that is sublinear, near constant per changed key); memory
   held by retained old worlds.
5. **Cache precision.** Count cache entries invalidated per publication, compared with the
   current global epoch bump.

#### L. Main reviewer objections

| Objection | Evidence needed to answer it |
|---|---|
| "This is Julia world age plus HotSpot dependencies." | A side-by-side calculus comparison showing world age as the special case "never publish during a top-level call". Show a program that is live in Telos and frozen in Julia, and an update HotSpot would deoptimize but which is a *type error* if allowed. |
| "You only handle additions; real updates change types." | The replay study's category breakdown. Be explicit that shape changes need restart; Telos's classes are closed (TDR-0053). |
| "Per-send freshness breaks transactional reasoning." | Show that pinning mechanisms exist (frozen `Method`, family snapshots) and measure how often mixed-world behavior is observable in practice. Offer opt-in pinned regions. |
| "Refinement is just Liskov substitution for worlds." | Mechanised cases where Liskov-style reasoning is insufficient: conditional applicability, finality bypass for proxies, sealed-hierarchy closures and cached Dynamic-G inference. |
| "It is speculative." | True today. A submission needs the implementation. |

#### M. Likely venue fit

POPL if the work is theory-led with mechanisation. OOPSLA for theory plus system, the most
natural fit, matching world age. PLDI only with a strong performance story.

#### N. Research readiness

**Needs implementation and semantic resolution.** Open semantic questions:

- which Telos code may run during candidate initialization (TD-WORLD-INIT-ISOLATED);
- publication under native re-entry (§44);
- the exact assumption vocabulary for generic inference caches.

Estimated as a 12–18 month programme.

---

### P2. Conditional behavior meets subsumption

*Primary contribution: type-theoretic/semantic, a characterisation theorem.*

#### A. Candidate titles

- **Conditional Behavior Meets Subsumption**
- Guards Must Be Monotone in What Subtyping Forgets
- Sound Type-Conditional Dispatch with Declared Variance and Exact Runtime Types
- Uniform Contracts for Conditional Members

#### B. One-sentence contribution

Type-conditional members (conditional conformances, `where`-clause methods) are sound under
subtyping exactly when their guards are *monotone with respect to the information subsumption
discards*. For non-monotone guards (Self-typed, class-side and invariant-position bounds), a
*uniform-contract* rule restores static/dynamic agreement for exact-type runtime dispatch.
Both naive alternatives fail: static-evidence dispatch is incoherent, and exact-type dispatch
with "bound holds at T" availability is unsound.

#### C. Research problem

The tension is **open conditional behavior vs subtyping vs coherence**. Conditional behavior
depends on exact type arguments, and subsumption forgets them. Every mainstream language
sidesteps the combination:

- **Haskell** has no subtyping.
- **Rust** has subtyping only on lifetimes, and that alone made specialization unsound,
  because the guard depended on erased, subtyped information. The fix under discussion
  restricts specialization to "always applicable" impls (Turon, 2017 and 2018; the 2026 Rust
  project goal "Specialization: minimal implementation").
- **Julia** makes parametric types invariant.
- **Swift** allows covariance only for standard collections. Dynamic casts must evaluate
  conditional requirements at runtime (SE-0143). Protocol-extension methods dispatch
  *statically*, so behavior depends on the static view.
- **Scala** chooses implicits from the static type, so two views of one value can select
  different instances.

No language combines declaration-site variance, exact runtime type arguments, conditional
members selected at runtime, and a static/dynamic agreement guarantee.

#### D. Telos insight (repository evidence)

- **Static rules (Ratified).** `docs/work/history/buildwork/ratified/surfaces.md`:
  - SURF-CONDITIONAL;
  - **COND-UNIFORM-CONTRACT**: static availability requires "canonical proof that every
    admissible exact receiver `S <: T` has an effective entry satisfying that contract …
    Unknown is not proof … The proof must cover future admissible specializations, not only
    loaded ones";
  - COND-EXACT-RECEIVER / COND-VIEW-NOT-SELECTION;
  - COND-PROVEN-CARRIES-EVIDENCE: "A proven send carries its certified contract … not an
    instruction to call a fixed impl";
  - COND-DYNAMIC-GUARD: guards "execute no arbitrary user code";
  - COND-ABSENT-IS-MISS.
- **Runtime rules (Ratified).** `route-sets.md`:
  - ROUTE-CONDITIONAL-GUARD: "A guard is decided per receiver `TypeId`";
  - COND-PROVEN: a typed send "selects the same effective entry as a Dynamic send on the same
    value and world";
  - the explicit `Option<Circle> <: Option<Shape>` example: "the bound on `Shape` alone cannot
    certify a conditional method on `Option<Shape>`";
  - COND-NEVER-CLASS: `Option<Never>` is in the proof domain;
  - ROUTE-RUNTIME-SELECT, ROUTE-COHERENT and ROUTE-ORPHAN.
- **Implementation: Absent.** No conditional-applicability or guard code exists. Exact
  reification exists for sums and data (`reify.rs:10–24`), but not for class instances.
  Relevant semantic infrastructure exists: `telos-semantic/src/{generic_evidence,
  derived_conformance, impls, proof_fact}.rs` and `prover/`.

#### E. Minimal conceptual example

```telos
trait Default { Self.default -> Self }            // class-side, Self-typed requirement
class Shape {}
impl Default for Shape { Self.default -> Shape { Shape() } }
class Circle is Shape {}                          // inherits Shape.default, which returns Shape,
                                                  // not Self = Circle, so Circle does not conform
data Option<+T> { Some(_ value: T); None }
impl<T> Option<T> where T |= Default {
  orDefault -> T { match self { Some(v) => v, None => T.default } }
}

let o: Option<Shape> = Option<Circle>::None       // covariance
o.orDefault
```

- **Naive rule A** (bound holds at `Shape`, so the member is available): the program is
  accepted. At runtime the exact receiver is `Option<Circle>`, the guard `Circle |= Default`
  is false, and the send hits a terminal **miss** in statically accepted code.
- **Naive rule B** (dispatch with static evidence, Shape's dictionary): inside `orDefault` the
  reified `T` is `Circle` (REIFY-FRAME), yet `T.default` returns a `Shape`. That is **type
  confusion** inside a frame whose `T` is exact, and it violates VALUE-TYPE-STABLE. It is also
  view-dependent: viewed as `Option<Circle>` the member is unavailable, viewed as
  `Option<Shape>` it runs.
- **Telos (uniform contract):** the typed call is rejected unless every admissible exact
  `S <: Shape` satisfies `Default`. That can be shown when `Shape` is non-inheritable or
  sealed, or when a uniform fallback exists.
- **Monotone case:** with an inherited instance-side bound (`where T |= Hash`), a bound at `T`
  certifies every `S <: T`, and rule A is sound.

#### F. Closest prior art

| Work | Similarity | Difference |
|---|---|---|
| Rust specialization soundness (Turon, "Shipping specialization", 2017; "Sound and ergonomic specialization", 2018; `min_specialization`) | The unsoundness comes from guards sensitive to information subtyping erases (lifetimes). "Always applicable" is a monotonicity condition. | Blog and RFC folklore, specific to lifetimes and erasure. No general theorem and no runtime selection by exact types. P2 states the general characterisation, of which Rust's problem is an instance. |
| Swift conditional conformances (SE-0143) and dynamic casting | Runtime evaluation of conditional requirements | No formal agreement theorem; statically dispatched extension methods are view-dependent. |
| Scherer & Rémy, *GADTs Meet Subtyping* (ESOP 2013) | Closure conditions (upward or downward) for variance in the presence of type constraints | A static property of constructor equalities. P2 concerns runtime-selected behavior, open worlds and exact reification. The proof technique is likely transferable; cite it prominently. |
| Igarashi & Pierce, variance-based subtyping (FGJ variant parametric types) | Variance on an FGJ base | No conditional members. |
| Bruce et al., *On Binary Methods* (1995) | Self types break subsumption | Explains *why* Self-typed and class-side bounds are non-monotone; no conditional dispatch. |
| Type-class coherence (Wadler & Blott 1989; Bottu et al., ICFP 2019); Scala implicits (Oliveira, Moors & Odersky, OOPSLA 2010) | Coherence of evidence | Evidence comes from static types. That is precisely naive rule B. |
| Julia (Zappa Nardelli et al., OOPSLA 2018) | Dispatch on exact type parameters | Invariance avoids the problem. |

#### G. Defensible novelty claim

**Narrowest new claim:** a characterisation theorem (monotone guards make the naive rule
sound; any non-monotone guard admits a counterexample), a uniform-contract rule, and an
agreement theorem for exact-type runtime dispatch with declaration-site variance in an open
world.

- **Established:** Telos's rules (ratified) and the Rust and Swift folklore.
- **Inference:** Rust's lifetime-specialization hole is the special case "erased component =
  lifetime".
- **Hypothesis:** the uniform rule rejects few desirable programs in practice.

#### H. Formalization opportunity

```text
FGJ-cond =
    FGJ
  + declaration-site variance (+T, -T)
  + exact runtime type arguments on objects (reified; values carry ground types)
  + traits with instance-side and class-side (Self-typed) requirements; nominal conformance
  + conditional impl blocks  impl<X̄> C<X̄> where guards { methods }
  + runtime selection by exact receiver type, with unconditional fallback, then terminal miss
  + open world: judgments quantify over all class-table extensions admissible under
    orphan and coherence rules
Omit: route sets (one arm), rows/protocols, interception, worlds (fixed table), budgets.
```

#### I. Important theorems

1. **Monotonicity characterisation.** Call a guard *monotone* if `T |= G` and `S <: T` imply
   `S |= G` in every admissible extension. Then naive availability is sound iff every guard
   in the program is monotone. The "only if" direction is a constructive counterexample like
   the one above.
2. **Uniform-contract soundness.** Typed sends certified by uniform contracts never reach a
   terminal miss and always return within the static result, for every exact receiver
   subtype in every admissible extension.
3. **Selection agreement (annotation-independence of selection).** For a fixed value and
   world, a typed send and a Dynamic send select the same entry (COND-PROVEN).
4. **Incoherence of static-evidence dispatch.** Rule B admits a value with two static views
   that select different behavior.
5. **Coherence.** At most one contributing impl per receiver specialization and arm, under
   ROUTE-ORPHAN.
6. **Decidability of certification** for non-expansive, regular hierarchies. Certification is
   three-valued, and stuck means "not available".

#### J. Implementation contribution

**Required:**
- guard recipes: canonical predicates over an exact receiver `TypeId` that run no user code;
- uniform-certificate computation in `telos-semantic`;
- exact class-instance reification (REIFY-EXACT);
- caches keyed by exact receiver type (COND-CACHE-EXACT).

**Existing:** sum and data exactness, proof facts and generic evidence, and the route kernel
(guards filter candidates before arm selection, COND-GUARD-BEFORE-ROUTE).

#### K. Evaluation (designed to falsify)

1. **Mechanised metatheory** of theorems 1–6.
2. **Cross-language counterexample suite.** Encode each theorem's counterexamples in Swift
   (casts, extension dispatch), Scala 3 (implicits under covariance), Kotlin and Rust
   (specialization under `#![feature(specialization)]`), documenting real misbehavior. This
   demonstrates that the problem is general, not Telos-specific.
3. **Corpus study A (Telos).** Universe collections (for example `sum` where
   `T |= Add + Zero`) and `packages/*`: count conditional members, classify guards as monotone
   or not, and measure how many desirable typed calls the uniform rule rejects.
   - *Falsifier:* more than about 10–20% rejected with no cheap fix (`final`, a sealed
     hierarchy, or a fallback).
4. **Corpus study B (prevalence).** Mine Rust crates for `where`-clause impls whose bounds are
   not "always applicable", and Swift packages for conditional conformances whose
   requirements are class-side or Self-typed, to estimate how often non-monotone guards occur.
5. **Runtime cost.** Measure guard evaluation and cache hit rates once implemented.

#### L. Main reviewer objections

| Objection | Answer and evidence |
|---|---|
| "Known folklore (Rust)." | No published theorem covers variance plus exact reification plus runtime selection. Show that the Rust case is an instance. |
| "Just ban non-monotone guards." | Corpus B prevalence: `Default`, `init`-style requirements, `Eq`-style binary methods. Show what the ban would cost. |
| "Open-world certification makes conditional members useless on open classes." | Corpus A numbers, plus the escape hatches. |
| "Exact reification is the hard part and Telos lacks it." | The theorem does not depend on the implementation. State the status honestly. |
| "This is Scherer & Rémy." | Different object (runtime behavior vs constructor equalities). Cite the technique. |

#### M. Likely venue fit

POPL (characterisation plus mechanisation) or ECOOP. OOPSLA if the corpus component grows.

#### N. Research readiness

**Needs formal proof first.** The theory can start now and needs none of the missing
implementation. Implementation follows for the systems section.

---

### P3. Arm-indexed interception

*Primary contribution: language-design and abstraction, with a type-theoretic negative
result.*

#### A. Candidate titles

- **Interception Must Be Indexed by the Arm**
- Typed Intercession Without Erasure
- Dual-Indexed Invocation Evidence for Proxies over Overloaded Interfaces
- Proxies as Natural Transformations over Derived Operation Indices

#### B. One-sentence contribution

For proxies over interfaces whose operations are overloaded and selected at runtime, a handler
typed by the caller's static view is unsound for result-transforming interception unless the
transformation distributes over unions. Indexing invocation evidence by both the caller-site
key and the runtime-selected arm, with result-monotone overloading, suffices for type-safe,
composable, erasure-free interception, including generic and variadic operations.

#### C. Research problem

The tension is **intercession vs type preservation**.

- **Java and C#** dynamic proxies erase every call to `(Method, Object[]) -> Object`.
- **JavaScript Proxy** is untyped. Trustworthy proxies (Van Cutsem & Miller, ECOOP 2013)
  enforce invariants dynamically. Racket chaperones and impersonators (Strickland et al.,
  OOPSLA 2012) enforce relational constraints at runtime.
- **TypeScript** mapped types over `Proxy` are unsound.
- **Typed around advice** (StrongAspectJ, AOSD 2008; Jagadeesan, Jeffrey & Riely) makes
  `proceed` polymorphic, but over non-overloaded join points.
- **Effect handlers** type operations individually; object interfaces are not automatically
  operation indices.
- **Haskell higher-kinded data** gives natural transformations over hand-written GADTs, with
  no overloading.

With runtime overload selection, the call site and the executing arm *disagree*. The caller
sees `Expr | Stmt`; the arm is `Expr → ExprId`.

#### D. Telos insight (repository evidence)

- **Interception design (Ratified).** `docs/work/history/buildwork/ratified/typed-interception.md`:
  - `Invocation<S, Site, Arm>`;
  - INT-SITE-ARM: same selector and `G`; `Arm` is "the declared arm actually selected";
    `Arm::Result <: Site::Result`;
  - INT-PARAMETRIC, stated honestly as type safety: "not an exhaustive list of source
    expressions";
  - INT-TRANSFORM-KEYS and `Rekey`;
  - INT-STUB-PER-ROUTE: rest stubs preserve the exact selector and never expand a rest
    declaration into infinitely many methods;
  - INT-NO-ERASURE: "never builds an untyped Message and never uses dNU";
  - FIN-NOT-INTERCEPTED and FIN-TRANSFORM-PRESERVES, the analogue of trustworthy proxies'
    invariant enforcement;
  - REFL-NO-UNWRAP and PROXY-GENERATED-TYPE;
  - the allocation rules INT-ARGUMENT-VIEW, INT-MESSAGE-LAZY and INT-NONESCAPE-VIRTUAL ("A
    no-op nonescaping interceptor may therefore execute with zero heap allocations").
- **Call keys (Ratified).** `surfaces.md`: `CallKey<S, Sel, G, A>`, `Call<S>`,
  `Intercepted<S>`, CALL-KEY-UNIQUE, CALL-MATCH-REFINES and SURF-MAP-REKEY (the equations that
  type-check transformers with abstract `C`).
- **Overload rules (Ratified).** `route-sets.md`: ROUTE-MONOTONE, ROUTE-TARGET-RESELECTS and
  ROUTE-STUB-ENTRY.
- **Implementation.**
  - I5 interception runtime: **Absent**.
  - I1 call-key evidence: **Partial** (semantic route arms exist; `CallKey` is not published).
  - The route kernel is shared by dispatch and route reflection
    (`route_kernel.rs:190`, `:713`, `:739`; `route_reflection.rs`).

#### E. Minimal conceptual example (the negative result)

```telos
class Builder {
  add(_ n: Expr) -> ExprId { … }
  add(_ n: Stmt) -> StmtId { … }
  add(_ n: Expr & Stmt) -> ExprId & StmtId { … }       // meet arm (ROUTE-UNAMBIGUOUS)
}
// Exposed surface T = MapResults<Builder, List>:
//   add: ((Expr) -> List<ExprId>) & ((Stmt) -> List<StmtId>) & …

// Hypothetical caller-site-only transformer:
//   around<Site>(inv) -> List<Site::Result>
// A caller holding u: Expr | Stmt has Site::Result = ExprId | StmtId, so the handler may
// legally return [inv.proceed(), someStmtId] : List<ExprId | StmtId>.
// The caller's static type is ROUTE-RESULT on T: List<ExprId> | List<StmtId>.
// List<ExprId | StmtId> inhabits neither member, so the design is UNSOUND.
```

Telos's arm-indexed version returns `List<Arm::Result>` (`List<ExprId>` when the `Expr` arm
is selected), which inhabits the union.

Stacking also needs both indices. For the inner proxy, `Site` is the outer handler's
`proceed` key, which is the outer **Arm**.

#### F. Closest prior art

| Work | Similarity | Difference |
|---|---|---|
| StrongAspectJ; typed around advice | Polymorphic `proceed` typing | No overloads selected at runtime, no surface-changing transformers, no dual index. |
| Trustworthy proxies (ECOOP 2013); chaperones (OOPSLA 2012) | Proxies constrained to respect target invariants | Dynamic enforcement; Telos enforces statically, plus final-entry bypass. |
| Effect handlers, including Effekt's "Effects as Capabilities" (OOPSLA 2020) | Typed operations; handlers as natural transformations | Operation sets are declared, not derived from object surfaces with overloading and variadic selectors. |
| Haskell HKD and "barbies"; operational and freer monads | `forall a. f a -> g a` over operation GADTs | Hand-written indices; no runtime arm selection. |
| TypeScript mapped types (`Promisify<T>`) | Surface transformers like `MapResults` | Unsound and erased at runtime. |
| Java, C# and JavaScript proxies | Proxies as runtime objects | Erasure. |

#### G. Defensible novelty claim

**Narrowest claim:**

1. Caller-site-only typing of result transformers over runtime-selected overloads is unsound
   whenever `F` is not union-distributive.
2. Site/Arm dual indexing plus ROUTE-MONOTONE is sufficient for safety, no-op transparency and
   stack compositionality.
3. Operation indices can be derived automatically from structural surfaces that include route
   sets and symbolic rest clauses.

The zero-allocation claim is a hypothesis that needs the implementation.

#### H. Formalization opportunity

```text
λproxy =
    object calculus with finite structural surfaces
  + route sets (2–3 arms, a meet arm) + least-arm runtime selection + ROUTE-MONOTONE
  + proxies with handlers  ∀Site,Arm. Inv<S,Site,Arm> → R(Arm)
  + proceed (re-selecting at the target)
  + a result-mapping type operator F (List, Option)
Omit: generic routes (extension), rest selectors (extension), reflection, worlds, authority.
```

#### I. Important theorems

1. **Unsoundness.** For any surface with two unordered arms whose results `R1` and `R2` satisfy
   `F<R1|R2> ⊄ F<R1> | F<R2>`, a caller-site-typed transformer breaks preservation.
   Constructive.
2. **Soundness.** With INT-SITE-ARM construction and well-typed handlers, the calculus
   satisfies preservation and progress, and the value returned to the caller inhabits the
   caller's static result.
3. **Transparency.** The identity interceptor is contextually equivalent to its target, modulo
   identity (`===`) and reflection on the proxy's generated type.
4. **Compositionality.** `Proxy(Proxy(x, a), b)` is well-typed and equivalent to sequential
   composition, with the inner `Site` equal to the outer `Arm`.
5. **No forgery.** No handler can return a value outside `Arm::Result`. In the type-case-free
   fragment, a restricted free theorem holds. Concede that reified types (INT-REIFIED) defeat
   full relational parametricity; compare Neis, Dreyer & Rossberg (ICFP 2009).
6. **Finality.** Final entries never reach handlers, and transformers cannot change them.

#### J. Implementation contribution

**Required:**
- proxy class synthesis per surface, viewer and world-sensitive input;
- stubs per route entry and per rest clause;
- `Invocation` and `Proceed` natives with frame-local virtualization and escape promotion;
- `Rekey` computation;
- a world-consistent finality check;
- I1 call-key evidence.

**Existing:** the route kernel and semantic route arms.

#### K. Evaluation

1. **Mechanised core.**
2. **Expressiveness corpus.** Logging, timing, retry, caching, `Async<S> = MapResults<S, Task>`,
   `Attempted` error capture, and `Capability.attenuate`, all type-checked with zero casts.
   Compare the casts and unsafe operations needed in Java, C#, TypeScript and Racket
   chaperones.
3. **Allocation and speed.**
   - *Falsifiable claim:* zero heap allocations for a no-op, non-escaping interceptor.
   - Measure proxy overhead against a direct send. Cross-language numbers against Java proxies
     and JavaScript `Proxy` are indicative only.
4. **Fuzzing.** Generate random surfaces and transformers to stress `Rekey` arm correspondence.
5. **Authority attack suite** for REFL-NO-UNWRAP. Attempt to reach the target through
   reflection, families, `perform`, `Message#sendTo` and stacked proxies.

#### L. Main reviewer objections

| Objection | Answer |
|---|---|
| "StrongAspectJ did this." | No overloads and no surface transformers. Demonstrate the negative result does not arise there. |
| "Effect handlers subsume this." | Handlers do not derive indices from overloaded object surfaces or deal with runtime arm selection. |
| "The negative result is trivial." | It is simple, and that is the point. It fixes a design requirement that TypeScript-style mapped proxies violate. |
| "Reified types break parametricity." | Conceded. The claim is safety plus a restricted fragment theorem. |
| "Not implemented." | True. |

#### M. Likely venue fit

ECOOP (best fit) or OOPSLA.

#### N. Research readiness

**Needs implementation** (I1, I5). The formal core is independent and can start now.

---

### P4. Structural boundaries, checked once

*Primary contribution: runtime/implementation, with a semantic theorem.*

#### A. Candidate titles

- **Structural Types, Checked Once**
- Sound Structural Gradual Boundaries Without Wrappers
- Exactness Pays: Reified Types Make Structural, Overloaded and Conditional Boundaries O(1)
- Nominally Alive, Structurally Well

#### B. One-sentence contribution

If every runtime value carries or reaches an exact ground type that only moves down the
subtype order, then sound boundaries between dynamic and typed code need no wrappers or
deferred checks, for structural protocols, overloaded routes and conditional surfaces alike.
Each boundary is one memoizable type-to-type query keyed by (exact type, target, viewer,
world), and the static relation over symbolic types is sound for every ground instantiation.

#### C. Research problem

The tension is **sound gradual typing vs performance**, now for structural types.

- **Nom** (Muehlboeck & Tate, OOPSLA 2017, Distinguished Paper) solved it *nominally*.
- **Structural** types usually need wrappers (Typed Racket's deep types) or transient
  re-checks (Reticulated Python; Vitousek et al., POPL 2017). Static Python mixes concrete and
  transient checks (Lu et al., Programming 2023). KafKa (ECOOP 2018) studies the design space.
- **Go's interface assertions** check the method set of a value's dynamic type, cached in
  itabs, but Go's relation has no variance, overloading or conditional members.

Structural checks seem to need per-value inspection. Exact reification turns them into
per-type questions, but only if a value's type cannot change in ways that invalidate earlier
answers.

#### D. Telos insight (repository evidence)

- **Reification rules (Ratified).** `docs/spec/lang/reflection/runtime-typing.md`:
  - REIFY-EXACT and REIFY-EXACT-RECOVERABLE;
  - REIFY-NO-UNIVERSAL-WORD: "Reified generics do not require one dedicated machine word on
    every generic value";
  - REIFY-IMMEDIATE-SPECIALIZATION;
  - REIFY-ONE-RELATION, REIFY-TYPETEST and REIFY-ENTRY-SUBST;
  - **VALUE-TYPE-STABLE**: "one check where a value crosses into typed code is enough: no
    checking wrappers, and no deferred re-checks";
  - REIFY-CLASS-CHANGE: class change only to a subtype;
  - REIFY-RELATION-CACHE and REIFY-RELATION-WORLD;
  - REIFY-DECIDABLE, including its honest list of restrictions and the label "a hypothesis,
    not a proof".
- **Supporting decisions.** Closed classes (TDR-0053). Types as lazily reified runtime
  values, and one membership kernel (TDR-0096, TDR-0097). SURF-REIFIED-AGREES.
- **Implementation (Partial).**
  - Exact recovery for sums and data, with a nominal fallback for objects (`reify.rs:10–27`).
  - Three-valued `RelationOutcome` (`outcome.rs:392`).
  - Route admission at runtime goes through *certified nominal predicates*
    (`dispatch.rs:800–826`), a lowering of the relation, not the relation itself.
  - Coinduction: **Absent** (`relation.rs:673–675`).
  - Runtime `reflect` and `isSubtype`: placeholders.
  - The repository's soundness report says REIFY-EXACT is unimplemented for generic
    collections.
- **An honest negative.** REIFY-CONSTRUCTION ("A `None` built where `Option<Int>` is expected
  records `Option<Int>::None`") makes inference and annotation choices observable through
  `is`. Telos therefore does **not** satisfy a dynamic-gradual-guarantee-style "annotations
  never change behavior" property. The paper must state the property it does give: selection
  independence and boundary sufficiency.

#### E. Minimal conceptual example

```telos
protocol Named { name -> String }
fn greet(_ x: Named) -> String { "hi " + x.name }

let d: Dynamic = loadPlugin()        // an instance whose exact type is P<Int>
greet(d)                             // one check: P<Int>::Surface (viewer: caller) <: Named,
                                     // memoized on (TypeId(P<Int>), Named, Public, W)
let f: Dynamic = { (x: Int) -> Int in x + 1 }
let g: (Int) -> Int = f              // the closure carries its callable type (REIFY-CALLABLE):
                                     // one relation query, no wrapper
```

#### F. Closest prior art

Nom; Thorn's like types (Wrigstad et al., POPL 2010); Static Python; Transient/Reticulated;
monotonic references (Siek et al., ESOP 2015); KafKa; Typed Racket deep and shallow (Greenman
et al., PLDI 2022); "Gradually Typed Languages Should Be Vigilant!" (OOPSLA 2024); Go itabs;
CLR exact generics (Kennedy & Syme, PLDI 2001); Swift metadata casts; transient checks
eliminated by a JIT (Roberts et al., ECOOP 2019).

- **Superficial similarity:** concrete types with one check.
- **Material difference:** the target types are structural (open, exact and optional rows),
  overloaded route sets, conditional and viewer-relative surfaces with declared variance.
  The value's exact type is stable under monotone evolution, and the caches are scoped by
  world and viewer.

#### G. Defensible novelty claim

The concrete-types result extended from nominal to structural, overloaded and conditional
types, under an *exact-type stability* invariant, with a symbolic-to-ground soundness theorem
and a cost model that needs no universal type word.

**Risk:** this is the proposal most likely to be called "Nom plus Go". It is publishable only
with the structural, conditional and viewer theorems *and* convincing performance.

#### H. Formalization opportunity

```text
FGJ + declared variance
    + exact reified type arguments
    + structural protocols (finite rows; optional and exact entries)
    + Dynamic with entry checks (REIFY-ENTRY-SUBST)
    + two viewers
Omit: route sets beyond one arm, conditional members (cite P2), worlds (fixed), proxies.
```

#### I. Important theorems

1. **Exact-type stability** is preserved.
2. **Boundary sufficiency.** A value admitted once is never observed at a type it does not
   inhabit; no later checks are needed.
3. **Symbolic-to-ground soundness.** Static `Proven(T <: U)` implies runtime `σT <: σU` for
   every admissible ground `σ`.
4. **Decidability** on ground regular descriptors under equal-bound route comparison,
   non-expansive inheritance and regular protocols.
5. **Cache soundness** with keys `(A, B, viewer, world)`, collapsing the viewer as VIEW-KEY
   allows (shared with P5).

#### J. Implementation contribution

**Required:**
- exact class-instance reification, choosing between a class per specialization and a
  specialization environment;
- immediate tagging of nullary generic values;
- a bounded descriptor arena (REIFY-INTERNER-BOUNDED);
- runtime surfaces and a shared runtime relation, replacing or validating the lowered
  predicates;
- coinduction.

#### K. Evaluation

1. **Takikawa-style configuration lattice** on Telos programs mixing Dynamic and typed code.
   - *Falsifier:* worst-case overhead above Nom's roughly 10% bar.
2. **Memory.** Bytes per object and descriptor counts, compared with the current erased
   baseline.
3. **Cache hit rates.**
4. **Differential agreement.** Run millions of random ground type pairs through the static
   relation and the lowered runtime predicates. Today these are *different code paths*, so
   disagreement is possible and would be a finding.

#### L. Main reviewer objections

- "Nom plus Go."
- "You give up the gradual guarantee."
- "The cost moves into descriptor interning."
- "Untyped closures cannot cross a typed boundary."
- "Not implemented."

Each needs the theorem and the measurement above. The gradual-guarantee point must be
conceded, not argued away.

#### M. Likely venue fit

OOPSLA or ECOOP; PLDI if performance-led.

#### N. Research readiness

**Needs implementation.** REIFY-EXACT for objects is a header-level change (per the repository
report).

---

### P5. Total reflection, partial observation

*Primary contribution: type-theoretic/semantic, with security relevance.*

#### A. Candidate titles

- **Total Reflection, Partial Observation**
- Reflection That Cannot Break Abstraction
- Viewer-Relative Subtyping: Reflection, Structural Types and Encapsulation
- Abstraction-Safe Total Reflection via Authority-Relative Surfaces

#### B. One-sentence contribution

Reflection can be total over semantic identity (every value has an exact, comparable type,
and every query returns a plain answer) while preserving representation independence for
private structure and capability attenuation, by making the viewer an explicit input to the
structural subtype relation and to every reflective projection. Such relations are
necessarily non-monotone in authority once exact or optional entries exist, which forces
viewer-keyed caching and refutes the natural "a public answer is a lower bound" optimization.

#### C. Research problem

The tensions are **reflection vs abstraction** and **reflection vs authority**.

- Mirrors (Bracha & Ungar, OOPSLA 2004; OOPSLA Most Influential Paper 2014) argued for
  encapsulated reflection.
- Racket inspectors control structural reflection operationally.
- Java's module system (JPMS) restricts `setAccessible` across modules.
- Object capabilities (Miller, 2006) demand that reflection not amplify authority; membranes
  implement attenuation.
- **Structural typing adds a twist.** If `is P` consults members, privacy changes the answer.
  Go already has a hint of this: an interface with an unexported method can only be satisfied
  inside its package.

No formal account gives a representation-independence theorem in the presence of *total*,
exact reflection plus structural type tests.

#### D. Telos insight (repository evidence)

- **Authority rules (Ratified).** `docs/spec/lang/reflection/authority.md`:
  - AUTH-IDENTITY-INDEPENDENT and AUTH-OBSERVATION-RELATIVE;
  - AUTH-CACHE-NOT-AUTHORITY: "A cache stores data, not permission";
  - AUTH-STRUCTURAL-CLASSIFICATION (global) vs AUTH-STRUCTURAL-SHAPE (authority-relative);
  - AUTH-NO-VIEWER-CONFORMANCE;
  - AUTH-CAPABILITY-PROVENANCE, AUTH-CAPABILITY-NO-ESCALATE and AUTH-CAPABILITY-POSSESSION;
  - AUTH-LINT-NOT-SAFETY.
- **Viewer rules (Ratified).** `surfaces.md`:
  - SURF-ACCESS-RELATIVE: "Inaccessible members are absent, never present-but-failing";
  - VIEW-ACCESS-ONLY;
  - **VIEW-KEY**: "Do not shortcut with 'true under `Public` implies true under every
    viewer': optional and exact entries are not monotone as more entries become visible";
  - the VIEW-SITES table.
- **Reflection boundaries (Ratified).** REFL-TOTAL, REFL-NO-UNWRAP and
  `isSubtype(of:viewedFrom:)` in `reified-types.md`. PROXY-AUTHORITY and
  `Capability.attenuate` (an exact-surface proxy) in `typed-interception.md`. PROT-ANY-BASE:
  "universal operations cannot manufacture call keys for omitted extension entries".
- **Implementation.** `isSubtype(of:viewedFrom:)` is a placeholder (`route_reflection.rs:776`).
  Identity-based access domains exist (TDR-0082; `telos-semantic/src/access.rs`).

#### E. Minimal conceptual example (the non-monotonicity)

```telos
// module m
class Account { balance -> Int; private audit() -> Unit }   // non-inheritable: closed tail
protocol OnlyBalance = exact protocol { balance -> Int }

// viewer outside m:  Account::Surface = { balance }          ⇒ Account <: OnlyBalance
// viewer m:          Account::Surface = { balance, audit }   ⇒ Account </: OnlyBalance
protocol MaybeAudit { audit()? -> String }
// outside: exact surface lacks audit ⇒ satisfies the optional entry
// inside:  audit: () -> Unit, incompatible with () -> String ⇒ fails
```

A relation cached as "true at Public" is wrong at `m`, and the reverse also fails. Meanwhile,
changing `audit`'s body or type must not change *any* observation outside `m`: not `is`, not
reflection, not a proxy's surface, not a family, not a diagnostic.

#### F. Closest prior art

- Mirrors (2004).
- Racket inspectors and opaque structs.
- JPMS strong encapsulation.
- Go's unexported interface methods.
- Newspeak modules as objects (Bracha et al., ECOOP 2010).
- Object capabilities (Miller, 2006); Joe-E; membranes (Van Cutsem & Miller).
- Wyvern's capability-based module system (Melicher et al., ECOOP 2017).
- Non-parametric parametricity (Neis, Dreyer & Rossberg, ICFP 2009): generativity restores
  abstraction under type-case. This is the closest *formal* precedent.
- Dynamic sealing (Sumii & Pierce, POPL 2004); the Reynolds abstraction theorem.

The difference: the viewer is an input to the *structural subtype relation itself*, shared by
the static and runtime sides. The non-monotonicity theorem and cache non-authority are formal
consequences, and descriptor identity stays total.

#### G. Defensible novelty claim

A representation-independence theorem for private members and opaque data in a language with
total, exact reflection and structural `is`, achieved through viewer-relative surfaces; plus
the non-monotonicity characterisation and its implementation consequence.

- **Hypothesis:** the theorem survives every reflective channel Telos exposes.
- **Known risk:** diagnostics, such as a `MessageNotUnderstood` text naming a private
  selector.

#### H. Formalization opportunity

```text
Object calculus with ≥2 modules (viewers)
  + private members, structural protocols with exact and optional entries
  + is, surface(viewedFrom), descriptor identity (authority-free equality)
  + explicit memo table (cache) shared across viewers
  + optional: attenuating proxies; families with immutable provenance
Omit: generics, route sets, worlds.
```

#### I. Important theorems

1. **Representation independence.** Two implementations of a module that differ only in
   private members are contextually equivalent for every client in another module, including
   reflective clients. Proved with a logical relation.
2. **Identity totality and consistency.** Descriptor equality is authority-independent and
   consistent with the relation.
3. **Non-monotonicity characterisation.** The relation is monotone in authority on the
   fragment with open tails and required entries only. Exact or optional entries give
   counterexamples in both directions.
4. **Cache safety.** Memoization keyed by the collapsed viewer is sound; collapse is valid
   when no non-public entry is reachable.
5. **Attenuation.** `attenuate<P>(v)` exposes exactly P's non-universal entries, and no
   reflective path recovers omitted authority. Authority does not increase under moving,
   storing, binding or wrapping.

#### J. Implementation contribution

Viewer-relative runtime surfaces, a viewer-keyed relation cache, descriptor projections, proxy
opacity and family provenance. All are largely **Absent**.

#### K. Evaluation

1. **Mechanised logical relation.**
2. **Red-team attack suite** that tries to observe private structure through:
   - raw descriptor access;
   - a cache warmed by the privileged module;
   - `Message#sendTo` and `perform`;
   - families and stacked proxies;
   - error messages and diagnostics.

   Success means zero leaks; each leak found is a reported finding.
3. **Cache performance** against a naive viewer-insensitive cache.

#### L. Main reviewer objections

| Objection | Answer |
|---|---|
| "Racket inspectors and JPMS already do this." | They are operational, with no structural typing and no theorem. |
| "Non-monotonicity is obvious." | Small but load-bearing: it invalidates a natural cache optimization. |
| "It is folklore that access-respecting reflection preserves abstraction." | No formal result covers structural `is` together with exact identity. |
| "Diagnostics leak." | Must be resolved semantically first. |

#### M. Likely venue fit

POPL if the logical-relation result is strong; ECOOP otherwise. A security venue such as CSF
if the noninterference and attack framing dominates.

#### N. Research readiness

**Needs semantic resolution** (delegation syntax is "open" per AUTH-DELEGATION-EXPLICIT;
diagnostic leakage) **and implementation**.

---

### P6. Budgets are semantics

*Primary contribution: empirical and methodology, with a small semantic core.*

#### A. Candidate titles

- **Budgets Are Semantics: Deterministic, Cache-Invariant Resource Bounds for Compile-Time
  Reasoning**
- Never Guess: Three-Valued Type Relations with Monotone Budgets
- Making Compile-Time Limits Reproducible

#### B. One-sentence contribution

Resource limits on compile-time computation (type-level evaluation, subtyping, overload
admission, static evaluation) can be part of the language semantics without making results
depend on evaluation order, memoization or incremental-build history. Three rules achieve
this: meter canonical semantic work, charge memo hits their replayed cost, and treat
exhaustion as a third outcome that is never coerced to true or false.

#### C. Research problem

The tension is **termination vs reproducibility vs expressiveness**. Rich static reasoning is
undecidable: Java generics are Turing-complete (Grigore, POPL 2017), and C++ templates,
TypeScript conditional types and Scala implicits are similar. Implementations use ad hoc
limits whose outcomes can depend on checking order, cache state, incremental history or host
speed. Rust replaced its const-eval step limit with a lint in 1.72; Lean and Zig choose
deterministic counters.

#### D. Telos insight (repository evidence)

- **Static evaluation (Specified).** `docs/spec/lang/typing/static-evaluation.md`:
  - §6 outcomes: `Reduced | Symbolic | Invalid | Recursive | BudgetExceeded | Cancelled`;
  - §7: "Failure to prove is never converted to `false`";
  - §10: "A memoized result is charged as if it had been computed … Cache and interning state
    never change whether a computation exceeds its budget, and cold and incremental builds
    agree", and memory charges "derive from semantic value shape … not host allocator
    behavior";
  - §16 CONST-AGREEMENT.
- **Route admission (Ratified).** `route-sets.md`:
  - ROUTE-RELATION-BUDGET with fixed constants (10,000 steps, 1,000 pairs, 100 SCC
    iterations, depth 128), matching `QueryBudget::default` (`outcome.rs:95–101`);
  - ROUTE-BUDGET-NO-GUESS, ROUTE-ADMISSION-LIMIT and ROUTE-RUNTIME-ADMITTED;
  - REIFY-ROUTES-ADMITTED and REIFY-LIMIT: the runtime relation stays total *because*
    unpublishable descriptors are rejected at construction.
- **Implementation.** **Implemented:** `QueryBudget`, `RelationOutcome::BudgetExceeded`, and
  `memo_replayed_fuel` in `static_eval/machine.rs`.

#### E. Minimal conceptual example

A cold build evaluates `f(30)` for 9,000 fuel inside a parent budgeted at 10,000. An
incremental build hits the memo for `f(30)`.

- **Without replay charging:** the incremental build succeeds while the cold build fails. The
  builds are not reproducible.
- **With replay charging:** both exhaust identically.

Similarly, an overlap check on a route set that exceeds 10,000 steps rejects the declaration
deterministically. The set is never admitted with an unknown relation, and the runtime never
sees it.

#### F. Closest prior art

- Zig `@setEvalBranchQuota`.
- Lean `maxHeartbeats`, deterministic allocation-based counters.
- Rust `recursion_limit` and the const-eval long-running lint (1.72).
- GHC `-freduction-depth` and `UndecidableInstances`.
- C++ `constexpr` step limits, which are implementation-defined.
- TypeScript instantiation-depth limits.
- Incremental computation: Adapton (Hammer et al., PLDI 2014) and salsa.

The material difference is the explicit formal properties (memo invariance, monotonicity,
conservativity) across *all* compile-time reasoning, plus the link to runtime totality.

#### G. Defensible novelty claim

The combination of properties, a proof for a small calculus, and an empirical demonstration
that production compilers violate them. Novelty is moderate.

#### H. Formalization opportunity

A small language with memoized static calls, a metered evaluator and a three-valued relation.

#### I. Important theorems

1. **Determinism.** The outcome is a function of (program, budget) only.
2. **Memo and incremental invariance.** Any semantically consistent memo table yields
   cold-build outcomes.
3. **Monotonicity.** A non-exhausted result under budget B is unchanged under any budget
   B' ≥ B.
4. **Conservativity.** Exhaustion never becomes a Boolean, and the runtime relation is total
   on admitted descriptors.

#### J. Implementation contribution

Mostly present. Still needed: an audit that relation caches (REIFY-RELATION-CACHE) also charge
replayed cost, and that budget-sensitive answers are never published to shared caches (the
DERIVE-SCC-ATOMIC rule).

#### K. Evaluation

1. **Production compilers.** Stress programs run cold vs incremental and under file
   reordering in TypeScript (`tsc --incremental`), Scala 3, rustc's trait solver, C++
   compilers and Lean. Count outcome discrepancies.
2. **Telos.** Cold vs incremental builds over the repository history, with randomized cache
   eviction. Expect zero discrepancies; any discrepancy falsifies the claim.
3. **Overhead** of replay accounting.

#### L. Main reviewer objections

"Engineering, not research"; "Lean is already deterministic"; "monotonicity is trivial". The
answer is the cross-compiler discrepancy study plus the runtime-totality link.

#### M. Likely venue fit

OOPSLA (empirical track), ECOOP or SLE. A workshop paper if the empirical study is thin.

#### N. Research readiness

**Ready now**, apart from the empirical study.

---

## 6. Cross-proposal dependencies

```text
canonical type store + three-valued relation  (types/relation.rs, store.rs, outcome.rs)
   │
   ├── budgets / admission ───────────────────────────────────────────► P6
   │
   ├── exact reification (REIFY-*; typing/reify.rs) ────────────────────► P4
   │      │
   │      ├── conditional applicability (COND-*) ───────────────────────► P2
   │      │
   │      └── viewer-relative surfaces (SURF-ACCESS-RELATIVE, VIEW-*) ──► P5
   │
   └── route sets + shared kernel (ROUTE-*; route_kernel.rs)
          │
          ├── call keys, Invocation<S,Site,Arm>, proxies (I1, I5) ──────► P3
          │
          └── DispatchWorld + loaded typing assumptions (WORLD-*) ──────► P1
                 consumes: P2's guards (ConditionalApplicability assumptions),
                           P3's fixed proxy shapes (WORLD-PROXY-SHAPE),
                           P4/P5's world- and viewer-keyed caches
```

- **Theory dependencies.** P1's calculus extends naturally with P2's guards (Extension 1) and
  P3's proxies (Extension 2). P4 cites P2 for conditional surfaces and shares cache theory
  with P5.
- **Implementation dependencies.** REIFY-EXACT for objects gates P2's systems section, P4 and
  exact arm selection on generic parameters, which P1 and P3 need. I1 call keys gate P3.

---

## 7. Recommended publication strategy

| Question | Answer |
|---|---|
| Strongest first paper | **P2.** Theory-first, small calculus, cross-language counterexamples available now; needs none of the missing runtime work for the core claim. |
| Strongest theoretical paper | **P2**, with **P5** next (logical-relation representation independence). |
| Strongest systems paper | **P1**, once dispatch worlds exist. |
| Highest risk / highest reward | **P1**: largest implementation effort, most memorable result if it lands. |
| Most nearly ready | **P6**: mechanism implemented; needs the empirical study. |
| Most likely to be mistaken for existing work | **P4** ("Nom plus Go"), then **P3** ("StrongAspectJ, effect handlers, barbies"). Both need the negative or extended theorem up front, not the mechanism. |

Suggested sequencing:

1. P2, as theory with a counterexample suite.
2. P6, as an empirical side paper in parallel.
3. P3, formal core plus the I5 implementation.
4. P1, the flagship, after dispatch worlds and assumption artifacts land.
5. P4 and P5, opportunistically, once REIFY-EXACT and viewer-relative runtime surfaces exist.

---

## 8. Research roadmap for the top three

### P1: Typed world refinement

1. **Semantic questions to settle:**
   - the assumption vocabulary, especially Dynamic-G inference caches and conditional
     regions;
   - what candidate initialization may execute;
   - publication under native re-entry;
   - whether mixed-world observation needs opt-in pinned regions.
2. **Implementation work:**
   - persistent dispatch worlds with structural sharing;
   - assumption emission in artifacts, extending `semantic/world/proof.rs`;
   - reverse indexes, the validator and atomic publish;
   - per-send capture in `vm/send.rs` and `vm/dispatch.rs`;
   - world-keyed caches;
   - old-world GC rooting;
   - REPL and `telos dev` loader integration;
   - removal of the epoch guard.
3. **Formal calculus:** λworld as sketched, then Extension 1 (guards).
4. **Proof obligations:** mixed-world preservation and progress; refinement locality; the
   arm-addition lemma; the negative theorem without monotonicity.
5. **Mechanisation:** Coq or Lean, with syntactic proofs. Juliette's development is the model
   to compare against.
6. **Benchmarks and evaluation corpus:**
   - `scripts/bench.sh vm` and the Wren comparisons for capture overhead;
   - publication latency against assumption count;
   - replay of Telos package history;
   - Julia method-addition histories as an external corpus;
   - random update fuzzing.
7. **Prior-art comparison:** read UpgradeJ and Juliette in full, plus the HotSpot dependency
   mechanism, DCEVM, Dart hot-reload restrictions and Proteus. Write a precise "world age is
   the special case …" section.
8. **Expected artifacts:** mechanised proofs, the VM implementation, the replay harness and
   the update corpus.
9. **Kill criteria:**
   - capture overhead above 5% that cannot be engineered away;
   - fewer than about half of real method-level updates admitted;
   - soundness requiring restrictions that ban the arm additions motivating the work;
   - a close reading of UpgradeJ or related work revealing the same refinement result.

### P2: Conditional behavior meets subsumption

1. **Semantic questions:**
   - precise "admissible extension" quantification (orphan, coherence, sealed and `final`);
   - the role of `Never` arguments (COND-NEVER-CLASS);
   - whether trait conformance is inherited on instance side vs class side.
2. **Implementation work** (for the systems section): guard recipes, uniform certificates and
   exact class reification. Not required for the theory submission.
3. **Formal calculus:** FGJ-cond.
4. **Proof obligations:** theorems 1–6; the open-world quantification is the delicate part.
5. **Mechanisation:** Coq or Agda over FGJ, reusing existing FGJ developments.
6. **Benchmarks and corpus:**
   - counterexample suite in Swift, Scala 3, Kotlin and Rust;
   - Telos Universe conditional-member census;
   - Rust and Swift prevalence mining.
7. **Prior-art comparison:** Rust specialization history (RFC 1210, Turon's posts,
   `min_specialization`); SE-0143 and the Swift casting specification; Scherer & Rémy; Bruce
   et al. on binary methods; type-class coherence.
8. **Expected artifacts:** mechanised calculus, the counterexample repository and corpus
   scripts.
9. **Kill criteria:**
   - a published general theorem with the same characterisation turns up;
   - the uniform rule rejects most desirable conditional calls in the Telos corpus with no
     cheap fix;
   - the characterisation turns out to need Telos-specific assumptions that do not transfer
     to Swift, Rust or Scala.

### P3: Arm-indexed interception

1. **Semantic questions:**
   - `Rekey` for generic route sets;
   - interaction of rest stubs with arm keys;
   - world semantics of escaped `Proceed` (WORLD-PROCEED-LIVE).
2. **Implementation work:** I1 call-key evidence, then I5 (proxy synthesis, stubs,
   `Invocation`/`Proceed` virtualization and escape promotion, finality checks).
3. **Formal calculus:** λproxy.
4. **Proof obligations:** the unsoundness theorem; soundness; transparency (contextual
   equivalence); compositionality; finality.
5. **Mechanisation:** syntactic soundness in Coq. Transparency may need a logical relation.
6. **Benchmarks and corpus:** interceptor corpus (logging, timing, retry, async, error capture,
   attenuation), cast counts against Java, C#, TypeScript and Racket, and the allocation
   microbenchmark.
7. **Prior-art comparison:** StrongAspectJ, typed around advice, chaperones, trustworthy
   proxies, Effekt, higher-kinded data.
8. **Expected artifacts:** proofs, the implementation and the interceptor library.
9. **Kill criteria:**
   - prior typed-advice work already covers overloads selected at runtime;
   - the zero-allocation claim fails badly (no-op proxy more than 3× a direct send);
   - transformers turn out to need casts in common cases.

---

## 9. Final recommendation

### If Telos could submit only one paper intended to be genuinely influential

**Submit P1, typed world refinement.**

**Exact research claim.** In a statically typed language with open, runtime-selected,
result-monotone dispatch, every send may observe the latest published behavior. Loaded code
needs no recompilation or invalidation, provided each publication refines the typing
assumptions that loaded code explicitly recorded. Under that condition, mixed-world executions
are sound, and refinement is decidable locally from the changed keys. Julia's world age is
the special case that never publishes during a top-level call.

**What must be demonstrated for the claim to be credible:**

1. A mechanised calculus proving mixed-world soundness, refinement locality, the arm-addition
   lemma, and the negative result without monotonicity.
2. A working implementation in the Telos VM with per-send world capture. Show its overhead on
   the existing VM and Wren benchmarks stays within a few percent.
3. Assumption-precise validation whose latency scales with affected assumptions rather than
   loaded code size.
4. A replay study on real update histories showing that most method-level updates are
   admitted, with a categorised account of the rest.
5. A side-by-side comparison with Julia, showing strictly more liveness, and with HotSpot
   dependencies, showing typing assumptions that deoptimization cannot repair.

### Second-best opportunity

**Submit P2, conditional behavior meets subsumption.**

**Exact research claim.** Type-conditional members are sound under subtyping exactly when
their guards are monotone with respect to what subsumption forgets. For non-monotone guards,
static availability must be certified uniformly over all admissible exact receiver subtypes.
Exact-type runtime selection with uniform certification then gives static/dynamic agreement,
while static-evidence dispatch is provably incoherent. Rust's lifetime-specialization
unsoundness and Swift's view-dependent conditional behavior are instances of the same
phenomenon.

**What must be demonstrated:**

1. A mechanised characterisation and soundness proof over an FGJ-based calculus with
   variance, reified type arguments and open-world extension.
2. Cross-language counterexamples showing the phenomenon in production languages.
3. Corpus evidence that non-monotone guards occur in practice and that the uniform rule
   rejects few desirable programs, or that cheap escapes (`final`, sealed, fallback) cover
   them.

P2 is also the recommended *first* submission: it has the best ratio of novelty to
remaining work, and its calculus becomes Extension 1 of P1.

---

## References

Verified in this investigation (primary pages):

- J. Belyakova, B. Chung, J. Gelinas, J. Nash, R. Tate, J. Vitek. *World Age in Julia:
  Optimizing Method Dispatch in the Presence of Eval.* OOPSLA 2020.
  [arXiv:2010.07516](https://arxiv.org/pdf/2010.07516),
  [SPLASH page](https://2020.splashcon.org/details/splash-2020-oopsla/83/World-Age-in-Julia-Optimizing-Method-Dispatch-in-the-Presence-of-Eval).
- F. Muehlboeck, R. Tate. *Sound Gradual Typing is Nominally Alive and Well.* OOPSLA 2017,
  Distinguished Paper. [Project page](https://www.cs.cornell.edu/~ross/publications/nomalive).
- B. Greenman, F. Muehlboeck, R. Tate. *Getting F-Bounded Polymorphism into Shape.* PLDI 2014.
  [Project page](https://www.cs.cornell.edu/~ross/publications/shapes/index.html). An award
  was not verified.
- M. Vitousek, C. Swords, J. Siek. *Big Types in Little Runtime.* POPL 2017.
  [POPL page](https://popl17.sigplan.org/details/POPL-2017-papers/35/Big-Types-in-Little-Runtime-Open-World-Soundness-and-Collaborative-Blame-for-Gradual).
- T. Van Cutsem, M. Miller. *Trustworthy Proxies: Virtualizing Objects with Invariants.*
  ECOOP 2013. [Google Research](https://research.google/pubs/pub40736).
- M. Laurent, K. Nguyễn. *Implementing Set-Theoretic Types.* OOPSLA 2026.
  [arXiv:2611.09927](https://arxiv.org/pdf/2611.09927),
  [SPLASH page](https://2026.splashcon.org/details/oopsla-2026/92/Implementing-Set-Theoretic-Types).
- A. Mirrlees-Black, H. Wu, G. Richards, F. Muehlboeck. *Type-Safe Monotonic Object Evolution.*
  OOPSLA 2026. [DOI 10.1145/3798252](https://doi.org/10.1145/3798252).
- L. Parreaux et al. *Modular Type Safety for Traits with Extensible Variants and Deep Pattern
  Matching.* OOPSLA 2026. [Page](https://cse.hkust.edu.hk/~parreaux/publication/oopsla26b/).
- G. Castagna, L. Peyrot. *Polymorphic Records for Dynamic Languages.* OOPSLA 2025.
  [PDF](https://www.irif.fr/~gc/papers/oopsla25.pdf).
- G. Castagna, M. Laurent, K. Nguyễn. *Polymorphic Type Inference for Dynamic Languages.*
  POPL 2024. [Castagna's home page](https://www.irif.fr/~gc/index.html).
- X. Xu, X. Huang, B. Oliveira. *Liberating Merges via Apartness and Guarded Subtyping.*
  OOPSLA 2025. [PDF](https://i.cs.hku.hk/~bruno/papers/oopsla25liberating.pdf).
- *Gradually Typed Languages Should Be Vigilant!* OOPSLA 2024.
  [PDF](https://users.cs.northwestern.edu/~chrdimo/pubs/oopsla24-gmda.pdf).
- K.-C. Lu, B. Greenman, C. Meyer, D. Viehland, A. Panse, S. Krishnamurthi. *Gradual Soundness:
  Lessons from Static Python.* Programming 2023.
  [Journal page](https://programming-journal.org/2023/7/2/).
- A. Pelenitsyn, J. Belyakova, B. Chung, R. Tate, J. Vitek. *Type Stability in Julia.*
  OOPSLA 2021. [arXiv:2109.01950](https://arxiv.org/pdf/2109.01950).
- G. Stoyle, M. Hicks, G. Bierman, P. Sewell, I. Neamtiu. *Mutatis Mutandis: Safe and
  Predictable Dynamic Software Updating.* POPL 2005.
  [Page](https://www.cs.umd.edu/~mwh/papers/StoyleHBSN05.html).
- S. Liang, G. Bracha. *Dynamic Class Loading in the Java Virtual Machine.* OOPSLA 1998.
  DOI 10.1145/286936.286945.
- T. Millstein, C. Chambers. *Modular Statically Typed Multimethods.* ECOOP 1999; Information
  and Computation 175(1), 2002. C. Clifton et al. *MultiJava.* OOPSLA 2000.
  [PDF](https://web.cs.ucla.edu/~todd/research/oopsla00.pdf).
- A. Turon. *Shipping Specialization: A Story of Soundness* (2017) and *Sound and Ergonomic
  Specialization* (2018).
  [2017 post](https://aturon.github.io/tech/2017/07/08/lifetime-dispatch/),
  [2018 post](https://aturon.github.io/tech/2018/04/05/sound-specialization);
  [Rust 2026 project goal](https://rust-lang.github.io/goals/2026/specialization.html).
- Swift Evolution. [SE-0143: Conditional Conformances](https://github.com/apple/swift-evolution/blob/master/proposals/0143-conditional-conformances.md).
- Rust 1.72 release notes, unlimited const evaluation with a lint:
  [blog](https://blog.rust-lang.org/2023/08/24/Rust-1.72.0/).
- SIGPLAN Most Influential Paper awards:
  [POPL](https://www.sigplan.org/Awards/POPL) (Necula 2007; Morrisett et al. 2008; Leroy 2016;
  Iris 2025), [PLDI](https://www.sigplan.org/Awards/PLDI),
  [OOPSLA](https://www.sigplan.org/Awards/OOPSLA) (Mirrors 2014; DOT 2026; ownership types
  2008).
- *Classifying Capabilities* (extended version), [arXiv:2607.24504](https://arxiv.org/pdf/2607.24504),
  checked for overlap with P5. It is a Scala capture-checking paper with no material overlap;
  its venue was not confirmed.

Cited from established knowledge; full text not re-fetched in this pass:

- Wadler & Blott, POPL 1989.
- Mitchell & Plotkin, TOPLAS 1988.
- Castagna, Ghelli & Longo, *A Calculus for Overloaded Functions with Subtyping*, Information
  and Computation 1995.
- Chambers, Cecil (ECOOP 1992).
- Chambers, Ungar & Lee, OOPSLA 1989; Hölzle, Chambers & Ungar, ECOOP 1991 and PLDI 1992.
- Kennedy & Syme, PLDI 2001.
- Kennedy & Pierce, 2007; Pierce, bounded quantification undecidability, 1992/1994.
- Amadio & Cardelli, TOPLAS 1993; Grigore, POPL 2017.
- Igarashi & Pierce on variance-based subtyping; Scherer & Rémy, *GADTs Meet Subtyping*,
  ESOP 2013.
- Bruce et al., *On Binary Methods*, 1995; Bottu et al., ICFP 2019.
- Oliveira, Moors & Odersky, OOPSLA 2010.
- Zappa Nardelli et al., *Julia Subtyping: A Rational Reconstruction*, OOPSLA 2018.
- Bracha & Ungar, OOPSLA 2004 (Mirrors).
- Bracha et al., Newspeak modules as objects, ECOOP 2010.
- Miller, *Robust Composition*, PhD thesis 2006; Melicher et al., Wyvern, ECOOP 2017.
- Neis, Dreyer & Rossberg, ICFP 2009; Sumii & Pierce, POPL 2004.
- Strickland et al., *Chaperones and Impersonators*, OOPSLA 2012.
- De Fraine, Südholt & Jonckers, StrongAspectJ, AOSD 2008.
- Brachthäuser, Schuster & Ostermann, *Effects as Capabilities*, OOPSLA 2020.
- Wrigstad et al., POPL 2010; Siek et al., monotonic references, ESOP 2015.
- Chung et al., KafKa, ECOOP 2018; Greenman et al., PLDI 2022; Roberts et al., ECOOP 2019.
- Takikawa et al., POPL 2016; Garcia, Clark & Tanter, POPL 2016.
- Rompf & Amin, OOPSLA 2016; Jung et al., RustBelt, POPL 2018.
- Chlipala, Ur, PLDI 2010; Hammer et al., Adapton, PLDI 2014.
- Bierman, Parkinson & Noble, UpgradeJ, ECOOP 2008. Recalled; must be read in full before
  P1's novelty framing is finalized.
- Chaliasos et al., OOPSLA 2021 and PLDI 2022 (typing-bug studies).
- Paleczny, Vick & Click, *The Java HotSpot Server Compiler*, JVM 2001.

Repository sources:

- `docs/work/history/buildwork/README.md`.
- `docs/work/history/buildwork/ratified/{reified-types,surfaces,route-sets,typed-interception,reflection-authority}.md`.
- `docs/work/history/buildwork/proto/proto.md`.
- `docs/work/history/buildwork/arch/typed-dispatch/dispatch-worlds-and-runtime.md`.
- `docs/work/history/buildwork/arch/dispatch-reflection/IMPLEMENTATION-STATUS.md`.
- `docs/work/history/buildwork/probes/11-decidability.md`.
- `docs/work/history/buildwork/reports/2026-11-06-soundness-decidability-and-toolchain-investigation.md`.
- `docs/work/history/buildwork/arch/references/*.md`.
- `docs/spec/lang/typing/static-evaluation.md`.
- TDR-0053, TDR-0096, TDR-0097.
- `telos-semantic/src/{route_kernel.rs, types/relation.rs, types/outcome.rs, static_eval/machine.rs}`.
- `telos-core/src/{vm/dispatch.rs, typing/reify.rs, primitive/route_reflection.rs, artifact/validate.rs}`.
- `telos-compiler-artifact/src/semantic/world/proof.rs`.
