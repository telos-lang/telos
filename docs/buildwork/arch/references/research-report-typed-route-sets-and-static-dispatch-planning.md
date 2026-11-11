# Deep Research Report: Typed Route Sets, Static Dispatch Planning, Semantic Artifacts, and Incremental Compilation for TELOS-NEXT

## Research plan and evidence protocol

The investigation was organized around a compiler-architecture question rather than a language-feature survey: **what semantic products and execution machinery let a statically typed language support runtime-type multimethod selection while maximizing compile-time resolution, preserving separate compilation, and avoiding dynamic-language-style invalidation?** The strongest precedents are fragmented across different systems, so no single language should be copied wholesale. Julia provides a mature runtime multiple-dispatch engine and world-relative compilation model; Open Dylan provides sealed dispatch domains and unusually aggressive static multimethod optimization; Cecil/Chambers–Chen provides the clearest published discriminator-planning algorithm; Rust provides coherence, open-world negative reasoning, stable identities, metadata and red-green semantic incrementality; Swift provides a useful negative precedent for overload-search complexity and a positive precedent for preserving rich typed dispatch structures into a lowered IR; MultiJava and open-multimethod C++ expose the separate-compilation/global-coherence trade-off directly. citeturn634215view1turn630359view2turn152852search6turn381834search0turn976073view0turn481779view0turn481779view1

The research was executed in four prioritized phases. **Semantic selection** traced applicability, specificity, ambiguity and generic inference. **Execution planning** traced how semantic method sets become dispatch trees, tables, vtables, caches or direct calls. **Separate compilation and persistence** examined metadata, stable identities, serialized typed products and link/load validation. **Incrementality and world evolution** examined dependency tracking, negative information, invalidation and publication. Tier A sources were inspected down to compiler/runtime symbols where accessible; Tier B systems were included where they contribute a distinct implementable technique rather than merely another example of ordinary overload resolution.

The primary-source hierarchy was: current compiler/runtime source; official compiler architecture documentation and language specification; original papers describing the implemented or historical architecture; only then secondary material if needed for discovery. Current-source GitHub pages retrieved through the research interface sometimes expose only mutable `main`/`master` URLs rather than the exact commit SHA. Those cases are explicitly marked **branch-current, SHA not captured** rather than being presented as immutable permalinks. Julia's current official devdocs in this research session identify themselves as generated with Julia **1.14.0-alpha3.78 on November 7, 2026**, which provides a concrete version anchor for the corresponding runtime-model claims. citeturn634215view4

The requested uploaded `TELOS-NEXT.md` could not be re-opened through the file-search service in this session: both retrieval attempts failed at the file service. Consequently, Telos facts below are divided strictly into **project requirements supplied in this request** and **external findings**. I do not claim new line-by-line verification of the uploaded specification in this report. The Telos requirements supplied here are nevertheless sufficiently precise to conduct the architecture comparison: one selector may own several typed arms; the selected arm is the unique least admitting arm under reified runtime argument types; receiver-specific effective-route resolution, conditional guard evaluation and route-generic instantiation happen before selection; static `ROUTE-COVER`, result monotonicity and overlap/meet coherence establish soundness; multi-arm entries lower through a compiler-generated route head; separately compiled artifacts may contribute behavior; and candidate immutable dispatch worlds are coherently validated before publication.

### Prioritized research questions

| Priority | Question | Principal primary targets | Architectural decision it informs |
|---|---|---|---|
| Critical | Is Telos semantically closer to static overloads or true multimethods? | Julia, Dylan, MultiJava, C++ open multimethods | Whether the checker may resolve a multi-arm call to one callable |
| Critical | How should a validated route set become executable? | Chambers–Chen, Open Dylan, Julia, open-multimethod C++ | DAG/tree/table/head representation |
| Critical | How can direct calls remain sound if behavior can be extended through linked artifacts? | Dylan sealed domains, LLVM WPD, Julia worlds | Direct/guarded-direct criteria |
| Critical | How should independent route contributions be checked? | Rust coherence, MultiJava, open-multimethod C++ | Compile-time vs link/load-time coherence |
| Critical | Which semantic facts deserve durable identities and fingerprints? | rustc metadata/query system, Swift serialization, Scala TASTy, GHC `.hi` | `.telosc` design |
| High | How should negative facts be represented? | Rust coherence/intercrate ambiguity, GHC instances | Open-world route overlap and absence dependencies |
| High | Should generic inference participate in arm selection? | Swift, Kotlin, Roslyn vs Julia/Dylan | Solver architecture and complexity |
| High | What should incremental invalidation depend on? | rustc red-green, GHC fingerprints, Kotlin snapshots | Route-specific query graph |
| High | How should dynamic fallback be cached? | Open Dylan, Julia, SBCL, JVM/.NET runtime | PIC/entry/selection caches |
| Medium | When are dense multidimensional dispatch tables worthwhile? | C++ open multimethods, SBCL, Chambers–Chen | Optional optimization |
| Medium | Which typed IR/artifact representations survive separate compilation usefully? | Swift SIL, Scala TASTy, rustc `.rmeta` | Portable route semantic products |

## Telos semantic target and the crucial classification

The external research confirms that Telos's proposed route sets are **not conventional typed overloads**. Java, C++, Swift, C#, Kotlin and Scala generally use compile-time argument types, conversions and contextual inference to choose one declaration during semantic analysis; ordinary virtual dispatch may later refine the receiver implementation, but it does not redo overload resolution from every runtime argument's class. C++ overload resolution is performed over a candidate set before code generation, and LLVM whole-program devirtualization is a later optimization of virtual calls rather than runtime overload selection. Swift explicitly models overload alternatives as constraint-system disjunctions and selects one solution during type checking. Kotlin similarly constructs an overload candidate set and computes a most-specific callable through type constraints. citeturn787525search3turn976073view0turn976073view1turn612389search0

Julia, Dylan, MultiJava and CLOS instead provide useful semantic precedents because argument runtime types participate in method applicability. Julia's official implementation documentation says a call `f(x,y)` constructs, conceptually, a tuple type containing `typeof(f)`, `typeof(x)` and `typeof(y)` and invokes the generic lookup entry point `jl_apply_generic`; adding a method consists of associating a tuple type and body through `jl_method_def`. citeturn634215view1 MultiJava describes multimethod dispatch as selecting the unique most-specific applicable specializer tuple from the **dynamic types** of the dispatched arguments; the paper deliberately contrasts this with Java/C++ static overload resolution. citeturn481779view0turn718632view0

That classification has an immediate Telos implementation consequence. A multi-arm typed send whose static argument is a supertype cannot ordinarily be represented after semantic checking as merely:

```rust
ResolvedCall {
    callable: CallableId,
}
```

because the actual arm can legitimately depend on a narrower runtime argument type. The semantic product must instead preserve the **route family plus a proof over the caller's static region**:

```rust
struct RouteApplication {
    route_set: RouteSetId,
    caller_pack: CanonicalPackType,
    fixed_route_generics: CanonicalGenericArgs,
    coverage: CoverageCertificateId,
    static_result: CanonicalType,
    statically_unique_arm: Option<RouteArmId>,
}
```

The last field is an optimization fact, not the definition of the call.

This distinction can be expressed formally. For static caller region \(S\), the compiler proves:

\[
\forall a \in S,\quad
\exists !\,m \in M:
m = \operatorname{leastApplicable}(M,a)
\]

and establishes a static result \(R_S\) satisfying:

\[
\forall a \in S,\quad
R_{\operatorname{selected}(a)} <: R_S
\]

Runtime execution computes only the residual function:

\[
a_{\text{runtime}}
\mapsto
\operatorname{leastApplicable}(M,a_{\text{runtime}})
\]

That separation is stronger than Julia's ordinary dynamic semantics because Telos statically proves coverage and result safety before execution.

### Static resolution has several distinct meanings

The precedents expose a terminology problem that Telos should resolve explicitly. **Static type admission** means proving that the call is legal. **Static dispatch planning** means compiling the complete runtime decision procedure. **Static arm resolution** means proving that one arm is selected for every runtime value admitted at the site. **Direct binding** means emitting a call that bypasses the route entry entirely. Those are progressively stronger claims.

Open Dylan is especially valuable here. Its compiler optimization code computes argument type estimates, estimates effective methods, and, when all methods are known and the conditions permit it, upgrades a generic-function call to a method call; otherwise it may install a call-site cache. The current `sources/dfmc/optimization/dispatch.dylan` path contains `maybe-upgrade-gf-to-method-call`, reached after `estimate-effective-methods`, and the source explicitly states that if a single potentially applicable method is always applicable, a simple compile-time dispatch is possible. citeturn630359view1turn630359view2

Dylan's sealed domains provide the semantic basis for such decisions. A sealed domain constrains later methods/classes from changing a specified slice of a generic function's dispatch behavior. This is a more precise precedent for Telos than globally “sealed classes”: what matters for devirtualization is not merely that a class declaration cannot be monkey-patched, but that **the selected arm over the relevant receiver/argument region cannot change in any behavior world under which the compiled call is valid**. citeturn152852search0turn152852search1

LLVM reinforces the same point from a single-dispatch setting. Whole-program devirtualization depends on whole-program/LTO visibility metadata and will not make equivalent assumptions where external virtual implementations can still appear. LLVM's WPD implementation even has explicit checking/fallback modes for cases where whole-program assumptions might be compromised. citeturn787525search0turn787525search7turn787525search8turn787525search20

For Telos, therefore:

```text
closed class declaration
        ≠
closed route region
        ≠
closed dispatch world
```

The absence of monkey-patching greatly simplifies effective-set construction, but independently linked trait/module/package contributions can still change route selection unless the ownership and world rules prohibit it. Direct binding must consequently be justified by a **dispatch-stability proof**, not by the mere fact that class definitions are immutable.

## Tier A investigations: actual compiler and runtime architectures

### Julia: what should be borrowed, and what should explicitly not be copied

A representative Julia definition:

```julia
f(x::Number) = :number
f(x::Int)    = :int

function g(x::Number)
    f(x)
end
```

travels through a pipeline unlike a conventional overload. Julia currently uses JuliaSyntax by default to produce ASTs; top-level evaluation proceeds through `jl_toplevel_eval_flex`, which expands/lowers the AST and chooses interpretation or JIT compilation. On first compilation for an argument-type combination, compiler type inference runs; the official compiler architecture documentation identifies `Compiler/src/typeinfer.jl` as the inference implementation and `codegen.cpp` as the native-code generation path. citeturn634215view0

The semantic/runtime dispatch object is a method table indexed by type signatures. `jl_method_def` inserts a method defined by a tuple signature and body. The runtime generic-call path is `jl_apply_generic`. citeturn634215view1 The current C runtime representation describes `jl_typemap_t` as a roughly tree-shaped structure whose `TypeMapLevel` nodes split based, when profitable, on a key in the tuple at an offset; small leaves may remain sorted linear lists. citeturn634215view2

This source inspection corrects an earlier architectural shorthand worth auditing explicitly: **the evidence does not support describing Julia's current dispatch structure simply as a “left-to-right decision tree.”** The primary runtime header says *roughly tree-shaped* and allows splitting on the tuple key at `offs`; it also explicitly retains linear leaves where a tree would not be profitable. Any stronger left-to-right characterization should be treated as historic or implementation-specific unless a particular current `typemap.c` algorithm is cited. citeturn634215view2

Julia specializes methods separately from their generic definitions. `jl_method_instance_t` stores `specTypes`, static-parameter values, backedges and a code-instance cache; the source describes it as a unique dictionary-key-like representation of a particular `Method` specialized for a set of argument types. citeturn634215view2turn634215view3 That split is extremely relevant to Telos:

```text
RouteArm              ≈ declaration/body identity
RouteInstantiation    ≈ arm under concrete receiver/G substitutions
DispatchDecision      ≈ runtime selected arm
CompiledCodeInstance  ≈ executable specialization
```

Those identities should not be conflated.

Julia's world mechanism is both a precedent and a warning. The current runtime increments a global world counter when methods or bindings are published. Inference captures a `validation_world`, records backedges, then checks whether the world changed before extending inferred `CodeInstance` validity to infinity; subsequent method additions can invalidate dependent code through those backedges. citeturn634215view4 Current Julia documentation also describes task-local world age and limits visibility of newly published methods to preserve optimization assumptions. citeturn477877search1

For Telos, the **good idea** is a coherent world-relative snapshot. The **bad fit** is Julia's routine runtime mutation plus arbitrary dependent-code invalidation. If Telos can validate a complete candidate `DispatchWorld` before publication, it can reject a world that breaks loaded static contracts rather than publishing first and then chasing invalidations.

Julia's serialization code further supports keeping world identity separate from portable semantic identity. Julia's documentation explicitly warns that precompilation world ages are not portable session identities; current system-image handling serializes runtime/compiler state with relocation and external-link machinery rather than treating world counters as stable semantic names. citeturn477877search1turn943937search5 Telos should therefore never serialize an integer runtime world generation as the durable identity of a `.telosc` route contract.

**End-to-end lesson for Telos:** retain a generic route contract separate from specializations and code instances; use runtime type tuples only after semantic admission; make effective-route lookup tree/cache representations implementation details; and prefer prepublication world compatibility over Julia-style postpublication invalidation.

### Open Dylan: the strongest precedent for static partial dispatch

Dylan's generic functions dispatch on multiple arguments and allow rich specializer forms. The Open Dylan runtime and optimizer show a mature split between generic-function semantics, discriminating functions and direct-call optimization. The current generic-function model includes method collections, discriminator/cache information and domain/sealing information; runtime dispatch starts with an absent discriminator and on miss calls `handle-missed-dispatch`, which computes a dispatch engine using `calculate-dispatch-engine`. citeturn579243view0turn630359view0

The current runtime contains concrete adaptive discriminator structures. `linear-class-key-lookup` scans key/value pairs and `%gf-dispatch-linear-by-class` obtains an object-class unique key. When a class discriminator grows, Open Dylan can move to a hashed representation; the hashed form uses a power-of-two table and a second-probe sequence. Source comments explicitly discuss keeping class/wrapper keys stable to permit lazy invalidation. citeturn630359view3turn630359view4

That runtime path suggests a **size-sensitive representation policy**, not a single universal route-plan representation:

```text
one arm                → direct/single entry
very small polymorphic → linear discriminator / tiny PIC
larger nominal set     → hash or indexed discriminator
structured type set    → decision DAG
```

More important is the compiler's static optimization. `guaranteed-joint?` is documented as a conservative relation used while reasoning about whether argument estimates are inside specializer domains; if exactly one potentially applicable method remains and is guaranteed applicable, the compiler can dispatch directly. `maybe-upgrade-call` obtains argument type estimates and effective methods, tries `maybe-upgrade-gf-to-method-call`, and otherwise may install a profiling or ordinary call-site cache. citeturn630359view1turn630359view2

The historic 2000 “Partial Dispatch” work describes the broader architecture: infer whatever is statically known, use sealing to precompute as much of the generic-function decision as possible, and leave a residual discriminator for runtime information. citeturn123247search5turn123247search0 This is almost exactly the appropriate optimization model for Telos:

\[
\operatorname{Plan}(M)
\quad\xrightarrow{\text{static caller region }S}\quad
\operatorname{ResidualPlan}(M,S)
\]

rather than constructing a new overload algorithm at every call site.

One important audit qualification: the historic paper describes a broader partial-dispatch strategy than should automatically be assumed enabled in today's compiler. Current Open Dylan source verifies direct method upgrading, argument-type-estimate reasoning and call-site cache upgrading, while current developer documentation still discusses partial dispatch as an area requiring further understanding/work. Historic paper mechanisms and current implementation status should therefore be cited separately. citeturn630359view2turn579243view0

**Telos implication:** implement one canonical generic route plan, then partially evaluate it using static receiver/argument information. Preserve a proof stating why eliminated branches are impossible. That yields maximal static optimization without letting optimizer logic redefine dispatch semantics.

### Cecil and Chambers–Chen: dispatch planning should be a compiler problem

The Chambers–Chen OOPSLA work is the clearest direct precedent for generating an efficient runtime discriminator for symmetric multiple dispatch and predicate dispatch. Their algorithm first reduces rich predicates into a simpler multimethod model, then constructs a **lookup DAG** representing a sequence of single-dispatch decisions; individual discriminator operations are implemented using optimized decision trees combining identity tests, class-range tests and table lookup. Static type information prunes unreachable paths, while profile information may optimize path ordering. The authors report material improvements even relative to an already optimized baseline. citeturn152852search6

The essential architectural separation is:

```text
multimethod semantics
       ↓
lookup DAG
       ↓
optimized discriminator implementation
```

The DAG is not the source of truth; it is one executable realization of the method-ordering relation.

No current Cecil compiler repository with a verifiable modern end-to-end parser-to-runtime path was established in this investigation. The Chambers–Chen paper is therefore used here as a **historic primary implementation paper**, not as evidence about a maintained current compiler. That limitation matters, but the algorithmic idea remains directly implementable.

For Telos, a route planner should consume an already admitted partial order of arms and produce something like:

```rust
enum DispatchNode {
    Test {
        predicate: RuntimePredicateId,
        on_true: NodeId,
        on_false: NodeId,
    },
    Select(RouteArmId),
}
```

The planner should be free to choose slot order and predicate shape according to cost, because semantic least-arm ordering was established earlier. Caller-static pruning should operate as partial evaluation:

```rust
fn specialize_plan(
    generic: &DispatchPlan,
    static_region: &CanonicalPackType,
) -> ResidualDispatchPlan;
```

A route plan should therefore have an optimizer/version fingerprint distinct from the route-set semantic fingerprint.

### Rust: coherence, open-world conservatism and stable semantic products

Rust does not implement runtime multimethod dispatch, but its coherence machinery solves one of Telos's hardest static problems: deciding whether independently authored implementations can overlap in an ecosystem where other crates may legally add implementations later.

The rustc coherence documentation states that impl overlap checking compares trait/inherent implementations and that orphan checking must account for potential impls in upstream or downstream crates, not merely the currently observed program. citeturn381834search0 Current `rustc_trait_selection/src/traits/select/mod.rs` contains `IntercrateAmbiguityCause::{DownstreamCrate, UpstreamCrateUpdate}` and explicitly records cases where a trait obligation is ambiguous because downstream crates may implement a trait or an upstream crate may add an implementation in a future version. citeturn628241view2

That is a direct precedent for Telos's route-overlap API returning more than a Boolean:

```rust
enum OverlapProof {
    Disjoint(DisjointCertificate),
    Overlap(OverlapWitness),
    Unknown(OpenWorldReason),
}
```

`Unknown` must not be silently converted to `Disjoint`. For an open trait/protocol domain, “no current common subtype found” is not a proof.

Rust's orphan check is equally relevant. Current rustc has a dedicated coherence `orphan_check_impl` path under `compiler/rustc_hir_analysis/src/coherence/orphan.rs`; the Rust Reference defines the requirement that either the trait is local or an appropriate local type occurs while uncovered type parameters obey locality restrictions. citeturn958160view2turn600003search6 Telos's equivalent route-ownership rule should be checked **when admitting a contribution**, while global route coherence remains a later composition obligation.

Rust's incremental compiler offers perhaps the best direct precedent for Telos semantic products. The red-green algorithm recursively attempts to prove cached dependencies unchanged; if a dependency must be rerun but produces the same stable fingerprint, downstream nodes remain green. Current rustc documentation identifies the implementation in `compiler/rustc_middle/src/dep_graph/graph.rs`. citeturn628241view1 Results are fingerprinted using stable equivalents of session-local IDs. `DefPathHash` consists of a stable crate component and a crate-local path hash, is designed to survive compilation sessions, and rustc actively checks collisions; `StableCrateId` is explicitly documented as stable across compilation sessions. citeturn628241view0

This supports a strong Telos rule:

> **Every persisted route/query key must be reconstructible from semantic ownership and stable paths/content, never from process-local `TypeId`, arena index, method-table slot or pointer.**

Rust metadata is also instructive. `.rmeta` carries crate metadata with lazy tables, `TraitImpls`, raw IDs that are remapped when loaded, a metadata version and crate hash. citeturn628241view3turn600003search4 This is a better model for `.telosc` route semantics than serializing runtime method dictionaries.

The Rust end-to-end analogy is:

```text
impl declaration
→ HIR/coherence ownership check
→ trait selection / ambiguity reasoning
→ monomorphized or dictionary/vtable use
→ .rmeta trait/impl metadata
→ stable query fingerprints across sessions
```

The stages differ semantically from Telos because Rust normally resolves trait obligations statically rather than choosing instances from runtime argument types; the valuable pieces are coherence, stable identities, metadata and query architecture.

### Swift: a negative precedent for route inference, a positive precedent for typed IR

Swift's overload solver demonstrates exactly why Telos should keep route selection out of contextual expression inference. Swift represents an overload binding as a `BindOverload` constraint and an overload set as a `Disjunction`. Member lookup may introduce overloaded alternatives; the solver explores alternatives alongside conversion, subtyping, generic and contextual constraints. The compiler documentation explicitly notes exponential worst-case behavior and uses constraint-graph decomposition and other heuristics to control the search. citeturn976073view0turn976073view1 The current source-level definition in `include/swift/Sema/Constraint.h` includes `BindOverload`, `ValueMember`, `Disjunction` and `ApplicableFunction`. citeturn464322search1

Telos should reject this architecture for typed route arms. Given a route set:

```telos
f(_ x: List<Int>) -> A
f(_ x: List<String>) -> B
```

a context-sensitive literal should not be independently elaborated against both routes to discover which arm “wins.” The correct pipeline is:

```text
elaborate argument once
        ↓
obtain one static type
        ↓
prove ROUTE-COVER
        ↓
runtime type chooses an arm
```

Likewise, expected-result typing must not choose a route arm. Otherwise two callers using the same runtime values could execute different implementations solely because their expected result contexts differ.

Swift's later SIL architecture is a much better precedent. `sil_vtable` records the potential destinations of class dynamic dispatch and maps method declarations to implementing SIL functions; `class_method` and `super_method` express dynamic class dispatch explicitly in SIL. Witness tables encode protocol-conformance dispatch, mapping required methods and associated type/conformance evidence, and generic conformances can be specialized while referring back to a normal conformance. citeturn976073view2turn976073view3 The current `SILModule` source maintains vtable and witness-table lookup structures. citeturn958160view4

This is a positive precedent for Telos's typed IR:

```rust
enum TypedInvocation {
    DirectArm { ... },
    SelectingRoute { ... },
    VirtualSelectingRoute { ... },
    DynamicRoute { ... },
    BilateralProbe { ... },
}
```

Do not lower every kind of invocation immediately to a generic “call selector” opcode. Retaining the semantic dispatch mode into typed/lowered IR enables devirtualization, route-plan specialization and verification.

Swift serialization is also relevant. Its serialized module separates control/version information, dependencies, a SIL implementation block/index and AST declarations/types with file-local IDs and cross-module references. citeturn976073view4 The lesson is not that Telos should serialize its entire AST, but that **semantic declarations and optimizable implementation bodies have different persistence roles** and can coexist in one portable artifact.

Swift's incremental driver, however, is much coarser than the target Telos architecture: it principally performs cross-file dependency analysis, frontend tasks are skippable, and module merging/linking still run. citeturn976073view5 Rust's semantic query architecture is therefore the stronger incremental precedent.

### MultiJava and open-multimethod C++: two opposite solutions to separate compilation

MultiJava's original design attacks the multimethod modularity problem by imposing restrictions strong enough that **every separately checked set of compilation units remains safe without new link-time type checking**. Its paper explicitly distinguishes client-side checks from implementation-side completeness/ambiguity checks and requires modular checking to consider only visible types and methods. citeturn676021view0turn633479view0 Its compilation strategy incurs additional runtime overhead only where open-class or multiple-dispatch features are actually used. citeturn481779view0

That is not necessarily the best trade-off for Telos. The restrictions required by pure modular safety reduce extensibility. The open-multimethod C++ work makes the opposite trade: compile translation units separately, then, **once all overriders are known at link time**, perform return-type consistency checks, ambiguity resolution and dispatch-table generation. Runtime dispatch becomes a table lookup indexed by dynamic types. citeturn676021view4turn676021view3

The paper's model implementation modifies the EDG front end and linker. Its object-model extension adds per-base-method dispatch tables and open-method table information; the runtime scheme is constant-time at the cost of potentially large multidimensional tables. citeturn676021view3turn676021view5 The authors also identify a serious dynamic-loading problem: independently compiled modules can each be type-correct yet become mutually ambiguous or violate covariant-return constraints when loaded together; they explicitly note that conflicts caught at compile/link time become harder once load-time rejection is disallowed. citeturn718632view3turn676021view4

Telos's candidate-world rule gives it a better answer: **load time is allowed to reject the candidate before publication**. Therefore Telos can adopt the expressive link-time model rather than MultiJava's strongest modular restrictions while still avoiding runtime ambiguity.

A candidate package does not need to prove:

```text
my routes can never interact badly
with any future possible package
```

It needs to provide sufficient portable semantics for:

```text
all contributions in candidate world
             ↓
effective-set construction
             ↓
coherence + monotonicity + ownership
             ↓
compatibility with loaded assumptions
             ↓
atomic publication or rejection
```

That is one of the strongest externally supported parts of the current Telos proposal.

## Tier B corroboration and unique techniques

### C++/Clang/LLVM

C++ is primarily a negative semantic precedent and a positive optimization precedent. Clang's semantic layer builds `OverloadCandidateSet`s and calls `AddOverloadCandidate`/template equivalents before resolving the call; this is compile-time overload choice, not runtime multimethod selection. citeturn787525search3 Telos must not model route arms as ordinary static overload candidates whose chosen declaration is baked into the call.

LLVM whole-program devirtualization is valuable because it makes the optimization assumption explicit. `WholeProgramDevirt.cpp` checks whole-program visibility and uses type metadata to identify possible virtual callees; Clang documents LTO visibility as the condition under which those assumptions are valid. citeturn787525search5turn787525search8

Telos implication: introduce an explicit dispatch-stability proof class, for example:

```rust
enum BindingProof {
    ExactValueTypes,
    FinalRoute,
    ClosedDomain(RouteDomainCertificateId),
    SealedWorld(DispatchWorldId),
    WorldGuarded {
        world: DispatchWorldId,
        fallback: DispatchPlanId,
    },
}
```

The optimizer must never silently infer “closed world” merely because its current query result sees one arm.

### JVM, HotSpot and `invokedynamic`

The JVM gives a useful call-site representation precedent. An `invokedynamic` instruction has a fixed method descriptor, resolves to a `CallSite`, and the target must retain the call-site method type. citeturn787525search38turn787525search39 HotSpot's interpreter resolves dynamic calls through `LinkResolver::resolve_invoke` and records the dynamic call in the constant-pool cache. citeturn787525search2 HotSpot also has compiled inline-cache infrastructure and can clean or repatch sites as compiled targets are deoptimized or unloaded. citeturn787525search27

Telos should borrow the **typed call-site descriptor** concept, not `invokedynamic`'s dynamic linkage semantics:

```rust
struct SendSiteContract {
    selector: StableSelector,
    caller_argument_pack: CanonicalTypeRef,
    expected_result: CanonicalTypeRef,
    fixed_route_generics: CanonicalGenericArgs,
}
```

That object is exactly what dynamic sends, interception and result-boundary checking require.

### C# Roslyn and .NET dynamic dispatch

Roslyn confirms that ordinary C# overload inference is a compile-time candidate-ranking system. Generic method type inference occurs before or as part of ordinary overload applicability; current source under `Semantics/OverloadResolution/MethodTypeInference.cs` implements those rules. citeturn757271search11 The C# specification separates static binding from `dynamic`, where a runtime binder selects behavior. citeturn757271search0turn757271search3

The .NET runtime's virtual-call stub system contributes a useful cache design: virtual dispatch stubs can be optimized for sites believed monomorphic, using a `<token,type>` key and a global cache. citeturn757271search40 C#'s dynamic binder builds runtime expressions/rules for dynamic operations rather than representing every statically typed call this way. citeturn757271search31

Telos implication: **PIC/binder-like machinery belongs on dynamic or highly polymorphic boundaries, not in the semantics of every selecting typed route call.**

### Scala 3 and TASTy

Scala 3's TASTy is an unusually strong precedent for preserving typed semantic information beyond ordinary object code. Official documentation describes TASTy as serialization of the fully typechecked AST and notes that Scala compilers read TASTy from already compiled dependencies because JVM class files lose type information needed by later compilation. citeturn694757search2turn694757search7 TASTy is versioned and typically shipped alongside class files. citeturn694757search7

Telos should not necessarily serialize full typed ASTs, but `.telosc` should follow the same principle: if downstream route coherence, `Applies`-like queries or route-set subtyping require semantic facts that executable bytecode does not preserve, those facts belong in the artifact explicitly.

### Kotlin FIR and incremental snapshots

Kotlin's overload specification further illustrates why result/lambda context can make overload resolution expensive and nonlocal: most-specific candidate selection constructs pairwise type constraints, and a special annotation can even use lambda result types to refine applicability. citeturn612389search0turn612389search30 That is useful functionality for Kotlin but exactly the wrong direction for Telos runtime route semantics.

Kotlin's newer FIR frontend is a more useful architectural precedent: FIR preserves resolution state in a frontend IR through explicit phases, while backend IR is separate. citeturn612389search5turn612389search17 Kotlin/JVM incremental compilation relies on classpath snapshots that capture API structure, while Kotlin/Native incremental compilation can track compiled IR/files inside KLIB artifacts. citeturn612389search24turn612389search3

The Telos target should be finer-grained than classpath snapshots: route-contract fingerprints should allow a body or unrelated selector to change without invalidating typed route users.

### GHC

GHC provides two relevant lessons. First, typeclass instance choice shows how open overlapping declarations can undermine coherence: GHC's documentation warns that overlapping instances can lead to different selections in different compilation contexts. citeturn109610search1 `GHC.Core.InstEnv.lookupInstEnv` contains the implementation rules and tracks visible orphan modules specially because orphan instances are not automatically forced into scope by their type/class owners. citeturn109610search3 Telos's ownership and explicit world composition are cleaner, but the warning is important: instance/route visibility must not accidentally depend on incidental package loading.

Second, `.hi` interfaces are a strong incremental precedent. GHC fingerprints interfaces and individual declarations and stores fingerprints of things a module actually used; recompilation can stop early when those dependencies remain unchanged. citeturn109610search0 `GHC.Iface.Recomp` implements the check against an old `ModIface`, and `ModIface` is the in-memory representation of `.hi`. citeturn109610search2turn109610search19

Telos should similarly persist **used semantic dependencies**, but at selector/route granularity rather than merely module declaration granularity.

### CLOS and SBCL

CLOS provides a conceptual decomposition worth preserving even though its openness is much greater than Telos needs. The Metaobject Protocol distinguishes determining applicable methods, computing an effective method, and installing a discriminating function. If applicability is determined solely from classes, `compute-applicable-methods-using-classes` may be memoized. citeturn791267search5

SBCL's implementation makes that dynamic model fast through adaptive discriminating functions. A generic function begins with an initial discriminating function and may transition into no-method, direct/default, one-class, two-class, caching or dispatch states; substantive method changes reset the discriminator. citeturn791267search2turn791267search3 Its multiple-dispatch cache hashes the wrappers of the discriminating argument classes and excludes argument positions on which all methods specialize only on the root type. citeturn791267search6

The reusable lesson is **do not put non-discriminating argument positions in the route decision key**. The part Telos should reject is CLOS's arbitrary runtime method mutation and customizable applicability semantics, because those would destroy the compile-time route proof model.

## Cross-cutting findings and audit of previous architectural claims

### The right semantic pipeline

Across the primary sources, the most defensible Telos pipeline is:

```text
source / imported semantic contribution
              │
              ▼
       declaration route arms
              │
     inheritance / traits /
     modules / package impls
              │
              ▼
     effective route set
              │
   coherence / monotonicity /
   runtime-testability proofs
              │
              ▼
        certified route set
          ┌───┴────┐
          │        │
          ▼        ▼
   static call   dispatch
   coverage      planner
          │        │
          ▼        ▼
   typed send   generic plan
          │        │
          └───┬────┘
              ▼
      caller-specialized plan
              │
              ▼
       executable route head
```

This closely follows the successful separation found in Swift SIL, CLOS discriminating functions, Chambers–Chen lookup DAGs, Rust semantic queries and Dylan's compile-time-to-runtime partial dispatch. citeturn976073view2turn791267search5turn152852search6turn628241view1turn630359view2

### Specificity and ambiguity should remain semantic, not operational

The route planner must not determine which arm is “more specific” by its decision-tree order. MultiJava's symmetric dispatch reports ambiguity when no unique most-specific method exists instead of silently using argument position or declaration order. citeturn481779view0turn718632view0 Open-multimethod C++ likewise distinguishes symmetric best-match semantics from asymmetric left-to-right dispatch. citeturn481779view1

This strongly supports Telos's least-admitting-arm rule and meet-arm closure. The semantic relation should be something like:

\[
A \prec B
\iff
P_A <: P_B \land P_A \not\equiv P_B
\]

For unordered arms \(A,B\), the admission checker must prove either:

\[
P_A \cap P_B = \bot
\]

or establish an arm \(M\) whose parameter pack represents the overlap/meet and is more specific than both.

The runtime does not need an ambiguity branch for a published route set. If two arms are simultaneously minimal at runtime, the compiler/linker/world-builder invariant has failed.

### Result covariance is not merely a type-system nicety

The C++ open-multimethod paper uses covariant return information as part of ambiguity handling and explicitly checks return consistency at link time. citeturn676021view4turn718632view2 Telos's monotone result rule is conceptually cleaner: if a more-specific arm can replace a less-specific one for a subset of values, its result must remain inside the result contract promised for the broader region.

This rule is the reason a proven selecting send does **not** need a dynamic result cast merely because the runtime chose a narrower arm. It should be exploited aggressively.

### Open-world negative facts must carry an authority boundary

Rust's `DownstreamCrate` and `UpstreamCrateUpdate` ambiguity causes are direct evidence that “currently absent” and “impossible” are different semantic facts. citeturn628241view2 GHC's special handling of orphan instance visibility demonstrates the same issue from another angle. citeturn109610search3

Telos negative products therefore need a world/composition basis:

```rust
struct NegativeRouteEvidence {
    authority: SemanticWorldBasis,
    subject: NegativeRoutePredicate,
    dependencies: Arc<[StableDependencyKey]>,
}
```

Examples include “no local override for selector S,” “no applicable conditional contribution for receiver specialization T,” and “arms A/B are disjoint under current sealed nominal domain.” The latter may remain stable across worlds only if the proof rests on a genuinely closed domain.

### Dense matrices are a specialization, not the core architecture

Open-multimethod C++ demonstrates that dense multidimensional dispatch tables can achieve constant runtime lookup, but its own representation introduces potentially large tables whose size reflects combinations across virtual argument domains. citeturn676021view3turn676021view5 Chambers–Chen demonstrates an alternative DAG/tree representation that prunes with static information. citeturn152852search6

Telos should therefore permit three plan families:

| Route shape | Preferred representation |
|---|---|
| One arm | no route discriminator |
| Tiny route set / hot few tuples | direct tiny chain or PIC |
| Small dense sealed nominal product | optional multidimensional table |
| General nominal + traits + generics + intersections | decision DAG |
| Megamorphic dynamic boundary | shared route plan + bounded cache |

A matrix over \(k\) discriminating slots with domain sizes \(n_1,\ldots,n_k\) costs approximately:

\[
O\left(\prod_i n_i\right)
\]

whereas a symbolic DAG depends primarily on distinguishable predicates and can share suffix decisions. That makes the DAG the appropriate general representation.

### Generic inference must precede arm selection

Swift and Kotlin show the complexity produced when overload choice and contextual inference interact. Swift's solver represents overloads as disjunctions and acknowledges exponential worst cases. citeturn976073view0turn976073view1 Kotlin's most-specific-candidate process uses pairwise constraints and may specially involve lambda result types. citeturn612389search0

Telos's multi-arm route model should therefore enforce:

```text
infer/fix one G for the route family
             ↓
substitute G into every eligible arm
             ↓
perform arm selection
```

and reject:

```text
try arm A → infer GA
try arm B → infer GB
rank successful arm-specific inferences
```

Expected result type should not be an input to arm selection. This is both semantically cleaner and algorithmically much more tractable.

### Prior-claim audit

| Prior claim | Audit result |
|---|---|
| “Julia uses a left-to-right dispatch tree.” | **Overstated.** Current primary source says `TypeMap` is roughly tree-shaped and can split on tuple key at an `offs`; small leaves may be linear. Strict left-to-right was not verified. citeturn634215view2 |
| “Dylan sealing allows static multimethod binding.” | **Verified with nuance.** Sealed domains constrain extension; current optimizer source has conservative type-estimate reasoning and direct GF→method upgrades. The full historic “partial dispatch” paper architecture should not automatically be assumed enabled everywhere today. citeturn152852search1turn630359view1turn630359view2 |
| “MultiJava relies on link-time ambiguity checking.” | **Incorrect for original MultiJava.** Original MultiJava deliberately imposes modular restrictions so successful compilation units are safe without new link-time/run-time type checks. Relaxed variants and C++ open-multimethod work use later checking. citeturn633479view0turn481779view0turn676021view4 |
| “Rust can prove negative coherence from currently visible impls.” | **Incorrect.** Rust explicitly reasons about possible upstream/downstream impls and records intercrate ambiguity. citeturn628241view2 |
| “Swift witness tables are a route-table analogue.” | **Only structurally.** SIL witness tables encode an already established protocol conformance and its requirement implementations; they do not perform general overload/route selection. citeturn976073view3 |
| “Typed artifacts should preserve compiler semantics beyond executable code.” | **Strongly verified.** Rust `.rmeta`, Swift serialized modules, Scala TASTy and GHC `.hi` all preserve semantic information required by downstream compilation. citeturn628241view3turn976073view4turn694757search7turn109610search0 |
| “Method body changes need not invalidate route typing.” | **Strongly supported by incremental precedent.** Rust red-green and GHC declaration fingerprints demonstrate reuse when a recomputed semantic dependency is unchanged. citeturn628241view1turn109610search0 |

## Actionable Telos architecture and implementation requirements

### Hard requirements

The following are consequences of the stated Telos semantics, reinforced by the external evidence.

**The semantic authority must be an effective route-set product, not the runtime method dictionary.** A route head is executable lowering. A cache is optimization state. Neither defines applicability or specificity. This mirrors CLOS's separation of methods/discriminating functions and Swift's separation of type semantics from SIL dispatch structures. citeturn791267search5turn976073view2

**Route-set coherence must be complete before publication.** Runtime ambiguity is not an accepted dispatch outcome. Independent artifact composition must trigger affected-set revalidation, analogous to the link-time phase in open-multimethod C++ but occurring during candidate-world construction. citeturn676021view4

**Single-arm selectors must bypass general route discrimination.** MultiJava explicitly designed overhead to occur only where multiple dispatch/open extensions are used, and Open Dylan has direct/default discriminator states. citeturn481779view0turn791267search3

**Portable artifact identities must never be session-local runtime identities.** Rust's `DefPathHash`/`StableCrateId` and remapped `.rmeta` IDs provide the strongest concrete precedent. citeturn628241view0turn628241view3

**Generic inference and argument elaboration must not backtrack per arm.** Swift and Kotlin demonstrate the complexity this would import. citeturn976073view1turn612389search0

**Any direct binding must retain a proof/dependency stating why a future compatible world cannot change the selected arm, or else carry a world guard.** Dylan sealing and LLVM WPD both show the need for a closed-domain/visibility premise. citeturn152852search1turn787525search8

### Recommended canonical semantic IR

```rust
struct RouteArmContract {
    id: StableRouteArmId,

    owner: StableBehaviorOwner,
    selector: StableSelector,
    side: DispatchSide,

    binder: CanonicalGenericBinder,
    parameter_pack: CanonicalTypeRef,
    result: CanonicalTypeRef,

    applicability: CanonicalGuardProgram,
    executable: StableCallableRef,

    semantic_fingerprint: Fingerprint128,
}

struct EffectiveRouteSet {
    id: StableRouteSetId,

    receiver_region: CanonicalReceiverRegion,
    selector: StableSelector,
    side: DispatchSide,

    binder: CanonicalGenericBinder,
    arms: Arc<[StableRouteArmId]>,

    specificity: PartialOrderGraph,
    overlap_evidence: Arc<[OverlapCertificate]>,
    monotonicity_evidence: Arc<[ResultRelationCertificate]>,
    runtime_testability: RuntimeTestCertificate,

    semantic_fingerprint: Fingerprint128,
}

struct RouteApplication {
    route: StableRouteSetId,

    static_argument_pack: CanonicalTypeRef,
    fixed_generics: CanonicalGenericArgs,

    coverage: CoverageCertificate,
    static_result: CanonicalTypeRef,

    // Some(A) only when A is selected for every runtime value
    // admitted by this application's static region.
    statically_unique_arm: Option<StableRouteArmId>,
}
```

The route-set fingerprint should exclude executable body hashes and source positions. Body changes belong to executable products; source positions belong to provenance products. Rust's stable hashing infrastructure and GHC's declaration-specific interface fingerprints strongly support that separation. citeturn628241view1turn109610search0

### Dispatch-plan construction

The planner should first receive an admitted route set, never raw declarations. A sound baseline algorithm is:

```text
Input:
    certified EffectiveRouteSet M
    optional static caller region S
    fixed route generics G

Normalize:
    substitute receiver parameters and G
    discard arms impossible within S
    identify discriminating argument slots

Build:
    if one surviving arm and coverage proves it universal:
        Direct
    otherwise:
        choose a runtime predicate that partitions candidate arms
        recursively construct true/false subplans
        merge structurally identical suffixes
        emit Select(arm) when one arm is provably least over region

Optimize:
    hoist cheap exact/nominal tests
    eliminate predicates implied by static region
    merge equivalent nodes
    optionally profile/reorder semantically independent tests

Output:
    DispatchPlan(route_semantic_fingerprint,
                 plan_optimizer_version,
                 nodes)
```

A semantic-admission implementation can initially compare every pair of \(n\) arms, giving \(O(n^2)\) relation queries. Rust's overlap machinery makes pairwise checks practical because impl families are ordinarily small. citeturn381834search0 The expensive operation is not the pair count but the type-relation proof beneath each pair, so those relation queries should be canonicalized and memoized.

DAG generation complexity depends on predicate structure; no universal polynomial optimum exists for generating a minimum-cost decision tree. The planner should therefore use heuristics and retain the simple semantic selector as the correctness oracle. Chambers–Chen explicitly separates semantic dispatch from optimized lookup-DAG/tree construction and uses static/profile information to improve the executable structure. citeturn152852search6

### Runtime type-test architecture

Nominal subtype tests can be compiled using cheap class/type metadata, but Telos route predicates may also involve generic applications, traits/protocols and intersections. Swift demonstrates that runtime conformance information can be attached to class/vtable structures for fast existential checks, while Rust trait-object metadata demonstrates that runtime vtable pointers are execution artifacts rather than stable semantic identities. citeturn976073view2turn600003search5

Recommended runtime predicate IR:

```rust
enum RuntimeTypePredicate {
    Exact {
        slot: u16,
        ty: RuntimeTypeHandle,
    },

    NominalSubtype {
        slot: u16,
        class: RuntimeClassHandle,
    },

    GenericApplication {
        slot: u16,
        constructor: RuntimeTypeConstructor,
        argument_pattern: RuntimeTypePatternId,
    },

    Conforms {
        slot: u16,
        trait_key: RuntimeTraitKey,
    },

    Intersection {
        predicates: PredicateRange,
    },
}
```

The compiler's semantic relation remains authoritative; runtime predicates are compiled representations of proven runtime-testable types.

### Typed invocation IR and optimization decision tree

```rust
enum DispatchStrategy {
    Direct {
        arm: StableRouteArmId,
        proof: BindingProofId,
    },

    GuardedDirect {
        world: DispatchWorldId,
        arm: StableRouteArmId,
        fallback: DispatchPlanId,
    },

    Selecting {
        plan: DispatchPlanId,
    },

    VirtualSelecting {
        selector: StableSelector,
        entry_contract: StableRouteContractId,
    },

    Dynamic {
        site_contract: SendSiteContractId,
    },

    Bilateral {
        direct: CandidateDispatch,
        reflected: CandidateDispatch,
    },
}
```

The optimizer should choose among them in this order:

```text
Is selector single-arm under all admissible receiver worlds?
    yes → ordinary existing call path

Can receiver + argument static region prove one invariant arm?
    yes → Direct

Can one arm be proven for this specific DispatchWorld only?
    yes → GuardedDirect(world, arm, residual fallback)

Is effective entry statically known but argument arm is not?
    yes → Selecting(specialized plan)

Can receiver's runtime specialization choose a different entry?
    yes → VirtualSelecting

Is caller crossing Dynamic/reflection boundary?
    yes → Dynamic with typed site contract

Is language operator bilateral?
    yes → bilateral outer protocol;
          each orientation independently uses the same route machinery
```

This is essentially Dylan partial dispatch plus LLVM-style guarded devirtualization adapted to Telos's stronger route semantics. citeturn630359view2turn787525search20

### Cache design

Do not build one global “dispatch cache.” The semantic lifetimes differ.

| Cache | Key | Value | Invalidation |
|---|---|---|---|
| Effective-entry | `(DispatchWorldId, exact receiver TypeId, selector, side/origin)` | effective route entry/head | never mutates inside world; discarded with world |
| Generic-inference | `(route set, relevant runtime types)` | fixed `G` | route/world lifetime |
| Arm-selection | `(instantiated route set, discriminating TypeIds)` | arm | route/world lifetime |
| Call-site PIC | small observed `(world, receiver/argument type tuple)` | executable arm | guard miss; bounded replacement |
| Artifact/query cache | stable semantic query key | semantic product + fingerprint | red-green dependency validation |

Open Dylan's transition from monomorphic to linear to hashed discriminators and SBCL's wrapper caches show why adaptive small caches are worthwhile. citeturn630359view3turn630359view4turn791267search6 Non-discriminating argument positions must be omitted from decision-cache keys, exactly as SBCL excludes positions whose methods all use the root specializer. citeturn791267search6

### Incremental semantic query architecture

A query graph modeled after rustc should make route semantics addressable independently:

```rust
enum DispatchQueryKey {
    RouteArm(StableRouteArmId),

    DeclaredRouteSet {
        owner: StableBehaviorOwner,
        selector: StableSelector,
    },

    EffectiveRouteSet {
        receiver: CanonicalReceiverKey,
        selector: StableSelector,
        composition_basis: SemanticWorldBasis,
    },

    ArmOverlap {
        left: StableRouteArmId,
        right: StableRouteArmId,
    },

    RouteCoherence(StableRouteSetId),

    RouteCoverage {
        route: StableRouteSetId,
        static_pack: CanonicalTypeKey,
        fixed_generics: CanonicalGenericArgsKey,
    },

    RouteSubtype {
        actual: StableRouteSetId,
        required: StableRouteContractId,
    },

    DispatchPlan {
        route: StableRouteSetId,
        static_region: Option<CanonicalTypeKey>,
        planner_version: PlannerVersion,
    },

    SendSite(StableSendSiteId),
}
```

The critical dependency split is:

```text
CallableBody ───────────────→ executable arm code
      │
      └── NOT automatically → RouteCoherence / Coverage

RouteArmContract
      ↓
EffectiveRouteSet
      ↓
Coherence
      ├──→ Coverage → TypedSend
      └──→ DispatchPlan → RouteHead
```

If a body changes but the arm contract fingerprint remains identical, red-green validation should keep route coherence, coverage and callers green. Rust's red-green algorithm is the direct precedent for this kind of semantic reuse. citeturn628241view1

Negative facts require explicit queries too:

```rust
NoEffectiveEntry(receiver, selector, world_basis)
NoApplicableConditionalContribution(receiver_specialization, selector, world_basis)
ArmsProvablyDisjoint(a, b, proof_basis)
NoMoreSpecificArm(route, static_region, world_basis)
```

They must never be represented as unqualified eternal absence.

### `.telosc` semantic artifact products

A recommended logical artifact organization is:

| Product | Semantic role | Body-sensitive? | Link/load action |
|---|---|---:|---|
| `StableRouteArmRecord` | portable arm contract | No | relocate type/callable refs |
| `DeclaredRouteSetRecord` | ownership-local selector contributions | No | compose |
| `ExportedRouteContract` | downstream typing authority | No | import into semantic DB |
| `CoherenceCertificate` | prior proof over exact dependencies | No | reuse if environment fingerprint matches |
| `RouteApplicationEvidence` | optional persisted hot/static call proof | No | validate dependencies |
| `DispatchPlan` | executable discriminator IR | No body dependency | relocate/rebuild if planner version differs |
| `SendSiteContract` | selector + caller `A/R/G` | No | load for Dynamic/interception |
| `ExecutableArmBinding` | route arm → code object | Yes | relocate/link |
| `QueryDependencyGraph` | exact semantic dependencies/fingerprints | Depends on query | red-green reuse |
| `ReflectionRouteMetadata` | route descriptors/owners/visibility | No | project into reflection API |
| PIC/runtime cache | none | — | **never portable** |

Rust `.rmeta`, Scala TASTy, Swift serialized AST/SIL and GHC interfaces all demonstrate that downstream compilation benefits from preserving semantic information independently of machine code. citeturn628241view3turn694757search7turn976073view4turn109610search0

Stable IDs should resemble:

```rust
struct StableRouteArmId {
    package: StablePackageId,
    owner_path: StableDefPathHash,
    selector: StableSelector,
    declaration_disambiguator: StableHash64,
}
```

with collision checking rather than silent collision acceptance, following rustc's `DefPathHash` precedent. citeturn628241view0

### Candidate-world publication

The externally supported publication algorithm is:

```text
1. Decode package semantic contributions.
2. Verify artifact/schema/producer compatibility.
3. Relocate stable type, owner, selector and callable identities.
4. Validate route-contribution ownership/orphan rules.
5. Determine which effective selector entries change.
6. Recompose only those effective route sets.
7. Reuse valid coherence certificates where all dependencies match.
8. Re-run overlap/meet/result-monotonicity/runtime-testability proofs
   for invalidated sets.
9. Recompute affected route-subtyping and exported contracts.
10. Validate every retained compiled-code world assumption:
      coverage
      expected result bounds
      finality/domain closure
      direct bindings
      proxy/interception contracts
11. Build or relocate dispatch plans and executable route heads.
12. Build immutable world-scoped entry/selection caches empty.
13. Atomically publish the candidate DispatchWorld.
14. Keep the old world alive while retained Method/family/code
    references still hold it.
```

This combines Rust-style dependency validation with the link-time global checking demonstrated by open-multimethod C++ and the coherent-world idea demonstrated by Julia, while avoiding Julia's normal mode of publishing a method and then invalidating dependent code. citeturn628241view1turn676021view4turn634215view4

The compatibility checker should evaluate explicit assumptions recorded by compiled code rather than diffing whole worlds:

```rust
enum WorldAssumption {
    StaticCoverage {
        route_contract: StableRouteContractId,
        domain: CanonicalTypeRef,
        result_upper_bound: CanonicalTypeRef,
    },

    DirectArm {
        site: StableSendSiteId,
        arm: StableRouteArmId,
        proof: BindingProofId,
    },

    FinalEntry {
        receiver_region: CanonicalTypeRef,
        selector: StableSelector,
    },

    RouteSubtype {
        actual: StableRouteContractId,
        required: StableRouteContractId,
    },
}
```

That lets an unrelated new route publish without touching existing code while correctly rejecting a new arm that would invalidate a direct binding or static result contract.

### Correctness and optimization validation

Keep a deliberately simple reference selector permanently:

```rust
fn reference_select(
    effective: &InstantiatedEffectiveRouteSet,
    runtime_args: &[RuntimeTypeHandle],
) -> RouteArmId {
    let admitted = effective
        .arms()
        .filter(|arm| arm.runtime_admits(runtime_args));

    unique_least_by_subtyping(admitted)
}
```

Every optimized representation should be differential-tested against it:

```text
reference selector
    ==
decision DAG
    ==
dense-table specialization
    ==
PIC hit path
    ==
artifact-relocated plan
    ==
incrementally reused plan
```

Property-based tests should generate random nominal hierarchies, open/closed traits, generic substitutions, overlaps, meet arms and conditional guards. A published set must satisfy the invariant that every value in a proven coverage region produces exactly one selected arm and that the selected arm's result is a subtype of the static result.

### Requirements classification

| Classification | Recommendation |
|---|---|
| **Hard requirement** | One canonical semantic route algebra shared by checker, linker and runtime-plan generator |
| **Hard requirement** | Effective route sets are immutable semantic products |
| **Hard requirement** | Runtime ambiguity impossible in a published world |
| **Hard requirement** | One-arm calls do not pay general multidispatch overhead |
| **Hard requirement** | Route generic inference fixed before arm choice |
| **Hard requirement** | Expected result cannot influence runtime arm selection |
| **Hard requirement** | Portable artifacts use stable semantic IDs, never runtime pointers/indices |
| **Strong recommendation** | Chambers-style symbolic decision DAG as default multi-arm plan |
| **Strong recommendation** | Partial evaluation of generic plans using caller static regions |
| **Strong recommendation** | Candidate-world validation instead of postpublication code invalidation |
| **Strong recommendation** | Rust-like red-green semantic query persistence |
| **Strong recommendation** | Separate route contract, proof certificate, dispatch plan and executable body fingerprints |
| **Strong recommendation** | World/region proof attached to every direct binding |
| **Optional experiment** | Dense table for small sealed nominal Cartesian domains |
| **Optional experiment** | Profile-guided predicate ordering |
| **Optional experiment** | Tiny monomorphic/polymorphic inline caches ahead of shared plan |
| **Rejected** | Linear source-order scan as normative semantics |
| **Rejected** | Julia-style unrestricted method-table mutation plus arbitrary invalidation |
| **Rejected** | Swift/Kotlin-style arm-specific contextual constraint search |
| **Rejected** | Using source order or argument-position priority to break semantic ambiguities |
| **Rejected** | Serializing process-local `TypeId`, method pointer, vtable pointer or world-counter value |
| **Rejected** | Treating the route head/runtime dictionary as the canonical route representation |

### Implementation phases and dependencies

The strongest implementation order after this research is:

| Phase | Deliverable | Depends on | Exit condition |
|---|---|---|---|
| Semantic identity | `RouteArmId`, canonical arm contract, route-set identity | existing selectors/types | deterministic fingerprint round-trip |
| Relation authority | subtype/equivalence/overlap/meet/runtime-testable proofs | canonical types | proof-bearing API, bounded unknown |
| Effective sets | inheritance/trait/module/conditional composition | identity + relation | deterministic effective set |
| Coherence | specificity graph, overlap/meet, result monotonicity | effective sets | no admitted runtime ambiguity |
| Coverage | static atom/region coverage + result | coherence | typed multi-arm sends without VM support |
| Reference execution | simple correct route head | coverage | reference selector passes semantic corpus |
| Artifact semantics | route records/certs/IDs/source-free reload | stable identities | fresh-process equivalence |
| Incremental queries | exact route/coherence/coverage deps | artifact/query IDs | body-only edit preserves route products |
| Planner | decision DAG + static pruning | reference execution | differential equivalence |
| Runtime caching | entry cache, arm cache, PIC | planner | measured benefit, bounded memory |
| Direct binding | closed-domain/world proofs | planner + assumptions | guarded/direct differential tests |
| Live worlds | candidate validation + atomic publication | all semantic products | incompatible world rejected before visibility |
| Reflection/interception | project canonical route products | stable route identity | no independent selection semantics |

## Source matrix, evidence ledger, and unresolved experiments

### Primary-source matrix

The source-code URLs below are the exact paths inspected. For Julia, Rust, Swift and Open Dylan code pages, the retrieval interface exposed branch-current URLs but did not expose a commit SHA; they are therefore marked **branch-current, SHA not captured**. Versioned documentation/papers are stable where indicated.

| Language/component | Primary source and inspected anchor | Observed fact | Confidence | Telos implication |
|---|---|---|---|---|
| Julia dispatch | [`JuliaLang/julia`, `doc/src/devdocs/functions.md`, `jl_apply_generic`, `jl_method_def`](https://github.com/JuliaLang/julia/blob/master/doc/src/devdocs/functions.md) citeturn634215view1 | Runtime tuple-type generic dispatch; method definition associates signature/body | High; branch-current | Multi-arm route remains a family until runtime types are known |
| Julia TypeMap | [`src/julia.h`, `jl_typemap_t`](https://github.com/JuliaLang/julia/blob/master/src/julia.h) citeturn634215view2 | Roughly tree-shaped; split by tuple-key offset when worthwhile; linear leaves possible | High; branch-current | Adaptive route-plan structures, and correction of “strict left-to-right tree” claim |
| Julia world/inference | [Julia 1.14-dev locks documentation](https://docs.julialang.org/en/v1.14-dev/devdocs/locks/) citeturn634215view4 | Publish under world lock; inference records backedges and validation world | Very high; exact generated version stated | World-relative proofs need explicit validity |
| Julia frontend | [`doc/src/devdocs/eval.md`](https://github.com/JuliaLang/julia/blob/master/doc/src/devdocs/eval.md) citeturn634215view0 | JuliaSyntax→lowering→inference→codegen path | High | Separate parse/lowering/inference/codegen products |
| Open Dylan runtime | [Method Dispatch hacker guide, `calculate-dispatch-engine`](https://opendylan.org/hacker-guide/topics/method-dispatch.html) citeturn630359view0 | Missing GF discriminator triggers runtime plan construction | High | Route head can point at derived discriminator |
| Open Dylan optimizer | [`sources/dfmc/optimization/dispatch.dylan`, `guaranteed-joint?`](https://github.com/dylan-lang/opendylan/blob/master/sources/dfmc/optimization/dispatch.dylan) citeturn630359view1 | Conservative static type relation can prove direct method dispatch | High; branch-current | Partial-evaluate plans using static regions |
| Open Dylan optimizer | same file, `maybe-upgrade-gf-to-method-call` citeturn630359view2 | Known effective methods can upgrade GF call to direct method; otherwise call-site cache | High | Direct vs cached/selecting strategy choice |
| Open Dylan runtime cache | [`sources/dylan/new-dispatch.dylan`, `linear-class-key-lookup`, hashed discriminator](https://github.com/dylan-lang/opendylan/blob/master/sources/dylan/new-dispatch.dylan) citeturn630359view3turn630359view4 | Linear and hash representations chosen by size | High | Size-sensitive route-cache implementation |
| Dylan sealing | [Dylan Reference Manual, sealed domains](https://opendylan.org/books/drm/Defining_Sealed_Domains) citeturn152852search1 | A sealed domain restricts later methods/classes that could change dispatch in that region | High | Domain-specific direct binding proof |
| Chambers–Chen | [UW Cecil project, “Efficient Multiple and Predicate Dispatching”](https://projectsweb.cs.washington.edu/research/projects/cecil/www/Papers/mult-pred-dispatching.html) citeturn152852search6 | Lookup DAG + optimized single-dispatch trees; static pruning | High; historic paper | Default general DispatchPlanner |
| Rust coherence | [rustc dev guide coherence](https://rustc-dev-guide.rust-lang.org/coherence.html) citeturn381834search0 | Pairwise overlap + orphan/negative reasoning | High | Route admission/link coherence |
| Rust intercrate ambiguity | [`rustc_trait_selection/.../select/mod.rs`, `IntercrateAmbiguityCause`](https://github.com/rust-lang/rust/blob/main/compiler/rustc_trait_selection/src/traits/select/mod.rs) citeturn628241view2 | Possible future upstream/downstream impls make predicates ambiguous | High; branch-current | Open-world absence ≠ disjointness |
| Rust orphan | [`rustc_hir_analysis/src/coherence/orphan.rs`](https://github.com/rust-lang/rust/blob/main/compiler/rustc_hir_analysis/src/coherence/orphan.rs) citeturn958160view2 | Dedicated locality/ownership pass | High; branch-current | Check route-contribution authority early |
| Rust incremental | [red-green dev guide, `graph.rs`](https://github.com/rust-lang/rust/blob/main/src/doc/rustc-dev-guide/src/queries/incremental-compilation-in-detail.md) citeturn628241view1 | Recompute changed dependency; retain downstream if semantic fingerprint unchanged | Very high | Exact semantic route product invalidation |
| Rust stable IDs | [`rustc_span/src/def_id.rs`, `DefPathHash`, `StableCrateId`](https://github.com/rust-lang/rust/blob/main/compiler/rustc_span/src/def_id.rs) citeturn628241view0 | Cross-session stable hashes with collision checks | Very high | Stable `.telosc` route identities |
| Rust metadata | [`rustc_metadata::rmeta`](https://doc.rust-lang.org/beta/nightly-rustc/rustc_metadata/rmeta/index.html) citeturn628241view3 | Versioned crate metadata, lazy tables, trait impls, ID remapping | High | Portable semantic artifact rather than runtime pointers |
| Swift constraint solver | [`docs/TypeChecker.md`, `BindOverload`, `Disjunction`](https://github.com/swiftlang/swift/blob/main/docs/TypeChecker.md) citeturn976073view0turn976073view1 | Overload search integrated with contextual constraint solving; exponential worst case | High; branch-current | Do not perform arm-specific expression inference |
| Swift constraint IR | [`include/swift/Sema/Constraint.h`](https://github.com/swiftlang/swift/blob/main/include/swift/Sema/Constraint.h) citeturn464322search1 | Concrete overload/member/disjunction constraint representation | High | Negative precedent for route algorithm |
| Swift SIL | [`docs/SIL/SIL.md`, vtable/witness tables](https://github.com/swiftlang/swift/blob/main/docs/SIL/SIL.md) citeturn976073view2turn976073view3 | Typed IR explicitly represents dynamic destinations and conformances | High | Preserve dispatch strategy into typed IR |
| Swift serialization | [`docs/Serialization.md`](https://github.com/swiftlang/swift/blob/main/docs/Serialization.md) citeturn976073view4 | Version/dependency, SIL, AST and index blocks separated | High | Distinct `.telosc` semantic/executable sections |
| MultiJava | [Clifton et al., OOPSLA 2000 PDF](https://people.csail.mit.edu/dnj/teaching/6898/papers/multijava.pdf) citeturn481779view0turn633479view0 | Modular client/implementation checks rule out runtime ambiguity without link checks | Very high; stable paper | Shows cost of pure modular guarantee |
| C++ open multimethod | [Pirkelbauer/Solodkyy/Stroustrup GPCE 2007](https://stroustrup.com/multimethods.pdf) citeturn676021view4turn676021view3 | Link-time ambiguity/result consistency; build dispatch tables | Very high; stable paper | Strong precedent for candidate-world link validation |
| LLVM WPD | [`WholeProgramDevirt.cpp`](https://www.llvm.org/docs/doxygen/WholeProgramDevirt_8cpp_source.html) citeturn787525search5 | Whole-program visibility gates devirtualization assumptions | High | Direct route calls require closure proof |
| JVM indy | [JVMS `invokedynamic`](https://cr.openjdk.org/~dlsmith/jep401/jep401-20260715/specs/jvms/jvms-6.html) citeturn787525search38 | Call site has fixed descriptor and linked CallSite | High | Explicit typed send-site contract |
| .NET virtual stubs | [CoreCLR virtual stub dispatch](https://github.com/dotnet/runtime/blob/main/docs/design/coreclr/botr/virtual-stub-dispatch.md) citeturn757271search40 | Monomorphic behavior optimized by token/type caches | High | PIC design precedent |
| Scala TASTy | [Scala 3 TASTy overview / compatibility](https://docs.scala-lang.org/scala3/guides/tasty-overview.html) citeturn694757search2turn694757search7 | Fully typed AST survives as distribution artifact | High | Preserve route semantics needed by downstream compilation |
| Kotlin | [Kotlin overload specification](https://kotlinlang.org/spec/overload-resolution.html) citeturn612389search0 | Most-specific overload uses constraint solving; special lambda-result refinement exists | High | Avoid contextual route-arm ranking |
| GHC interface | [GHC separate compilation / recompilation](https://ghc.gitlab.haskell.org/ghc/doc/users_guide/separate_compilation.html) citeturn109610search0 | Interface/declaration fingerprints + usage dependencies avoid recompilation | High; versioned docs | Persist actual semantic dependencies |
| GHC instances | [`GHC.Core.InstEnv`](https://ghc.gitlab.haskell.org/ghc/doc/libraries/ghc-9.15-inplace/src/GHC.Core.InstEnv.html) citeturn109610search3 | Instance lookup and orphan visibility explicitly managed | High; exact 9.15 doc tree | Route contributions must have stable visibility authority |
| CLOS MOP | [Generic Functions and Methods](https://clos-mop.hexstreamsoft.com/generic-functions-and-methods/) citeturn791267search5 | Applicable methods, effective method and discriminator are separate concepts; class-based results memoizable | High | Separate semantics from route-head executable |
| SBCL | [Discriminating Functions internals](https://www.sbcl.org/sbcl-internals/Discriminating-Functions.html) citeturn791267search0turn791267search6 | Adaptive discriminator/cache state, multiarg wrapper hashing | Medium-high; documentation historically old | Runtime cache optimization ideas, not semantics |

### Evidence versus inference ledger

| Statement | Status |
|---|---|
| Julia currently uses a roughly tree-shaped TypeMap with optional linear leaves | **Verified current source** citeturn634215view2 |
| Julia current runtime publishes methods into world ranges and tracks inference backedges | **Verified current official docs/source** citeturn634215view4turn634215view3 |
| Open Dylan can currently upgrade known generic calls to method calls | **Verified current source** citeturn630359view2 |
| The complete historic Dylan partial-dispatch optimizer is fully enabled today | **Not verified; do not assume** |
| Chambers lookup-DAG algorithm was a production strategy in the historic Cecil research compiler | **Verified by original implementation paper; current compiler unavailable** citeturn152852search6 |
| Rust distinguishes possible future external impls from proven absence | **Verified current source** citeturn628241view2 |
| Rust's query fingerprint model is an appropriate direct template for Telos incremental route products | **Architectural inference strongly supported by verified mechanism** citeturn628241view1 |
| Swift witness tables implement general multimethod selection | **False; rejected by inspected SIL semantics** citeturn976073view3 |
| Candidate-world validation is preferable to Julia-style invalidation for Telos | **Architectural inference**, enabled by Telos's stated immutable-world requirement and supported by Julia/open-multimethod evidence |
| A decision DAG will always outperform a table | **Not established.** Dense tables can outperform it in small sealed domains. citeturn676021view5 |
| `O(n²)` arm-pair admission will be sufficient at all Telos scales | **Unverified engineering assumption.** Appropriate baseline, benchmark required |
| Route-plan predicate ordering should use runtime cost heuristics | **Strongly supported optimization inference**, especially by Chambers–Chen and adaptive Dylan machinery citeturn152852search6turn630359view4 |
| A route-contract fingerprint should exclude body code and source ranges | **Architectural inference strongly supported by rustc/GHC semantic fingerprints** citeturn628241view1turn109610search0 |

### Unresolved questions and required experiments

| Question | Experiment | Success criterion |
|---|---|---|
| How large are realistic Telos route sets? | Instrument compiler over standard library/test corpus | Distribution of 1/2/3/5/10+ arm sets guides planner |
| Which predicate forms dominate? | Count exact, nominal, trait, applied-generic, intersection tests | Cost model based on real frequencies |
| Is pairwise coherence sufficient in practice? | Benchmark proof steps as arms and generic complexity increase | Admission remains bounded under specified budgets |
| When does dense-table dispatch beat DAG/PIC? | Generate sealed nominal grids at multiple arities/densities | Crossover point in time and memory |
| How much caller-static pruning is available? | Record fraction of plan nodes removed by static regions | Determines value of specialized `DispatchPlan` products |
| Should specialized plans be persisted? | Compare rebuild time, artifact growth and hit rate | Persist only when reuse wins materially |
| How expensive is exact receiver-specialization guard evaluation? | Microbenchmark conditional generic receivers | Determine whether separate guard/effective-entry cache is required |
| What world assumptions are actually needed by optimized code? | Instrument direct/devirtualized route lowering | Minimal `WorldAssumption` vocabulary |
| Can semantic fingerprints exclude all source/provenance movement? | Move declarations without semantic edits and compare query graph | Route/coherence/coverage remain green |
| Do imported certificates materially improve load time? | Load artifacts with reused vs recomputed coherence proofs | Justify certificate persistence complexity |
| Can result monotonicity remove all typed selecting-result checks? | Differential tests over narrowed runtime arms | Zero result checks on proven selecting path |
| Does route-head lowering preserve current single-arm performance? | A/B benchmark before and after route infrastructure | No statistically meaningful regression |
| Are PICs useful beyond precompiled DAGs? | Monomorphic/polymorphic/megamorphic call-site benchmark | Retain PIC only where it wins |
| How should open structural protocols affect disjointness? | Build adversarial independent-package conformances | No false disjointness under future legal contributions |
| What exact information must `.telosc` expose for source-free downstream `ROUTE-COVER`? | Compile dependency, delete source, compile consumer | Bit-identical/semantically identical route application results |

The central conclusion of the research is therefore narrower and stronger than “use multimethods like Julia.” **Telos should build a statically certified multimethod algebra, persist that algebra as portable semantic products, and compile each certified route into a residual discriminator specialized as far as static information and world-stability proofs allow.** Julia supplies the runtime semantics and demonstrates the cost of unrestricted world mutation; Dylan demonstrates domain sealing and static partial dispatch; Chambers–Chen supplies the correct plan-construction abstraction; Rust supplies coherence, stable identities and semantic incrementality; Swift demonstrates both the danger of contextual overload search and the value of typed dispatch IR; MultiJava and open-multimethod C++ establish the precise trade between modular restrictions and later global checking. Together they strongly favor Telos's immutable candidate-world direction, while also requiring one refinement to the earlier design: **“all types are statically known” is not by itself sufficient for direct binding; the relevant route region must also be proven behaviorally closed for the world policy under which the generated code will execute.**