# Comparative synthesis — IASR-R001–R008

2026-12-08. Evidence basis: the eight linked dossiers and IASR-F001–F040 in [FINDINGS](../FINDINGS.md); pinned revisions, licenses and source anchors in [REFERENCES](../REFERENCES.md). This is a synthesis of initial checkpoints, not a fresh exhaustive upstream audit or performance qualification.

## 1. Mechanism taxonomy

| Study | Representation and analysis domain | Transfer / transformation | Scope and limiting assumptions |
|---|---|---|---|
| [LLVM SROA](llvm-sroa.md), F001–005 | Entry-block alloca; byte intervals and pointer-use slices | Partition analyzable storage, rewrite accesses, promote via trivial cases or pruned SSA | Function-local; unsupported/escaping pointers restrict promotion; not heap PEA |
| [GHC CPR](ghc-constructed-product-result.md), F006–007 | Arity-sensitive constructed-result facts, nested constructor facts | Constructor/application transfer; incompatible results join conservatively; recursive signatures iterate | Lazy evaluation and saturation matter; result proof alone changes no ABI |
| [GHC worker/wrapper](ghc-worker-wrapper.md), F008–010 | Demand and CPR signatures over Core | Compose specialized argument/result conventions; wrapper retains semantic entry; simplifier cancels reconstruction | Worker size, unfolding, opacity, recursion and laziness constrain applicability |
| [Swift SIL](swift-aggregate-optimization.md), F011–016 | Typed addresses, flattened subelements, ownership and available-value provenance | Split storage, promote to block arguments, replace loads with available values; repair lifetimes | Ownership and lexical validity constrain rewrites; native typed ABI distinct from allocation removal |
| [Flambda2](ocaml-unboxing.md), F017–022 | Recursive shape decisions, continuation uses, per-edge extra arguments | Add constituent parameters and recipes; establish environment equations; prune unused parameters | Known-use and recursive restrictions; escaping exception and ordinary return continuations excluded in this mechanism |
| [Graal](graal-partial-escape-analysis.md), F023–028 | Object IDs, per-block virtual entries or materialized reference, aliases | Virtualize operations; commit nested materializations at unsupported uses; merge fields | Identity, locks, deoptimization, mutable fields and bounded loop replay constrain transformation |
| [MLton](mlton-representation-analysis.md), F029–034 | Origin, eligibility, demand and physical representation constraints | Forward origins/backward unsupported uses; unify compatible interfaces; rewrite private types and layouts | Global flatten and monomorphisation rely on closed-world facts; local flatten does not require all of these |
| [Lean/Koka](lean-and-koka-reuse.md), F035–040 | Owned/borrowed values, last use, compatible constructor sizes and reuse tokens | Reset/reuse when exclusive, retain live derived references; intersect token availability on joins | Reference-counting/exclusivity machinery, not scalar replacement; cannot infer uniqueness from Telos last use |

## 2. Cross-cutting comparison

### Semantic prerequisites and authority
LLVM recovers legality from storage uses and alias constraints. Swift also carries typed and ownership-qualified operands. GHC establishes producer result structure without claiming arbitrary evaluation is dispensable. Flambda2 derives argument recipes from known types and available values. Graal virtualizes objects while preserving observable identity and state where needed. MLton constrains private representations globally. Lean/Koka require an ownership authority before changing existing storage.

Telos has a stronger allocation-identity-free contract for Data, but only shallow immutability. Referenced objects may themselves be mutable or identity-bearing. Preserve constructor evaluation and represented-component conversion, exact applied type and hidden structural state. The canonical semantic layer remains authoritative; representation planning consumes it rather than reconstructing it.

### Demand, availability and transport
The common distinction is between what is known to exist, what a consumer needs, and what is physically available. MLton Useless and Swift subelement demand motivate independent masks; GHC separates producer CPR and input demand; Flambda2 models edge-specific transport. A Telos leaf can be available but not demanded, demanded but require a projection, or obligated to be evaluated even when its result is unused. A logical shape does not prescribe newly allocated contiguous slots.

A candidate bounded domain is (shape, value version, demanded leaves, available sources, cache validity). This is DERIVED, not an existing interface. Transfer for a known constructor establishes leaf sources only after required initialization; projection demands a coordinate; an opaque use demands a canonical representation; a join requires each reachable predecessor to supply the demanded coordinates. Missing or incompatible proofs select canonical fallback. A mutable binding publishes a new version only after successful evaluation; old aliases remain on the old version.

### Control flow and materialization
LLVM/Swift use SSA promotion or block arguments; Flambda2 and MLton coordinate edge transfers; Graal merges virtual object states and bounds iterative loops. Telos should first test structured edge recipes and stable destinations before requiring full SSA. Mixed materialized/virtual predecessors may supply leaves by projection where semantics and cost permit. Immutable leaves may remain usable after materialization; cache validity can merge independently. A guarded cache introduces root, initialization and dispatch costs; first qualify dominance reuse, then mixed-path/loop caching. Backedge copies must be parallel or safely scheduled. Zero-trip loops must not allocate eagerly.

### Callable boundaries and independent compilation
GHC workers and Flambda2 wrappers demonstrate that inlining is not necessary for specialized transport. Swift demonstrates concrete physical return transport. MLton shows coordinated representation rewriting but its whole-program premises are inappropriate as a default for Telos packages. Separate semantic callable identity from physical entry contract and version it with artifact compatibility. Start with exact inline regions, then compare selected physical entries with worker/wrapper adaptation; generic/dynamic callers retain canonical ABI. A multi-result ABI must not allocate an intermediate tuple merely to transport constituents. No proof of compatibility across independently loaded artifacts yet exists in this synthesis.

### Lifetime and physical layout
Swift's borrowed projections and consuming destructures distinguish value availability from lifetime; Lean/Koka make derived-reference liveness explicit. Telos has tracing roots, not RC counts. Compiler-private slots may be reused after liveness proof; materialized object mutation or recycling is a separate problem requiring genuine exclusivity and generation-safe metadata. Keep reference leaves and caches traced across safepoints, suspension, exceptions and native boundaries. Preserve descriptor/type identity independently of physical layout; MLton packed representation suggests centralized layout authority. Neither uniform Value copies nor scratch reservations disappear just because an aggregate disappears.

### Profitability, complexity and fallback
LLVM worklists and fast paths, MLton monotone constraints, Swift demand-driven lookup, GHC bounded worker choices, Flambda2 eligibility and Graal loop limits all support budgeted analysis. A local scan with bounded shape depth and leaf count is the first candidate. For a proposed sparse graph with V fact nodes, E edges and L bounded leaf bits, a monotone bit-addition worklist can be designed around O((V+E)L) fact changes/propagation, excluding shape construction and rewrites; this is a design target, not an established bound for LANG005. Nonmonotone cache or representation choices need explicit phase separation or bounded fallback. Measure compiler memory and wall time, specialization growth, transport copies, frame pressure and actual dynamic allocations. Do not make optimization facts an eager semantic query prerequisite.

## 3. Transfer priority and discriminating experiments

| Priority | Transfer | Qualification |
|---|---|---|
| A | Logical decomposition, direct constituent consumption, evaluation/demand separation | E001–E003; canonical differential execution and emitted operations |
| A | Retain immutable leaves and alias/version correctness; simple dominance materialization cache | E005; allocation attribution and forced GC |
| A | Stable join destinations, edge recipes, simultaneous reassignment | E004/E006; mixed predecessors, zero-trip loops, backedge swaps |
| B | Exact inline propagation followed by specialized physical call contract | E007; compare canonical, inline and out-of-line paths, artifact and exceptional exits |
| B | Operand reuse, slot coalescing, typed local lanes | Compare residual dispatch and frame traffic independently of allocation |
| C | Heap reuse, deep collection layout, broad interprocedural constraints | Only after workload evidence and separate semantic/ownership qualification |

Rejected as unconditional prerequisites: byte-level slicing, new full SSA, JIT deoptimization state, whole-program compilation, global monomorphisation, RC migration, and native code generation. None is required by the current evidence for bounded local scalar replacement. Reconsider only if an experiment demonstrates an architectural limitation.

## 4. Evidence quality and performance limits

The GHC 9.14.1 and Apple Swift 6.3.2 probes are observed IR evidence, not execution of pinned 9.12.2/6.2.3 source and not timing measurements. Flambda2, Graal, MLton and Lean/Koka regression references were inspected, not executed. LLVM first checkpoint is not an exhaustive branch audit. No cross-language speed ratio or Telos runtime improvement is established. Source evidence supports structural expectations: eliminated product allocations, fewer projections or independent return lanes; it cannot quantify residual VM dispatch, generic Value traffic, GC or ABI cost.

Measure enabled/disabled product optimization using the same verified binary where supported, distinguish static candidate decisions from executed materialization sites, and record exact workloads, hashes, Universe, samples and input semantics. Compare allocation elimination separately from runtime speed and compiler overhead. Native parity requires comparable physical execution, not just identical allocation counts.

## 5. Decision boundary

The smallest coherent hypothesis is an extension of existing LANG005, not a separate optimizer: canonical shape and initialization proof; bounded constituent demand and availability; alias/version-aware propagation; edge transfer planning; selective materialization; physical lowering. The order is provisional. Current-state source audit and measured attribution must establish which extensions actually pay off. The research does not ratify a representation domain, ABI, CFG IR or implementation sequence.

Remaining questions: represented-slot conversion timing and effects; defaults and partial self; exact root coverage; canonical ABI and artifact constraints; whether existing local-slot emission can avoid redundant moves; measured dynamic causes and break-even leaf counts. See [QUESTIONS](../QUESTIONS.md).

## 6. Telos transfer matrix after M2/M4 audit

The current Telos source audit resolves the main mechanism-placement questions from the initial synthesis.

| Upstream mechanism | Telos transfer | Owner / decision |
| --- | --- | --- |
| LLVM alloca partition / scalar pieces | Logical product decomposition into bounded leaf coordinates | Existing LANG005 `VirtualShapePlan`; E003 must fix child-relative coordinates first |
| LLVM promotion to SSA | Explicit edge destinations/copies | T0145/T0147 use structured local slots first; full SSA rejected as prerequisite |
| LLVM unsupported pointer escape | Canonical whole-value/capture boundary | T0025/T0152; materialize or explicit leaf capture |
| GHC CPR constructed-result fact | Product-valued exact result fact | T0026; producer/result shape belongs to semantic/inline plan, not ABI yet |
| GHC worker/wrapper | Specialized out-of-line product entry/result convention | T0031, explicitly profile-gated after exact inline/devirtualization |
| GHC demand vs CPR separation | Use demand independent of producer structure | `use-classification.md`; projection/whole/capture/join are distinct |
| Swift subelement promotion | Virtual leaf locations/destinations | ValueLocal first; T0151 typed side lanes later |
| Swift block arguments | Structured predecessor leaf transfer | T0147; current match-result/pattern-publication machinery is sufficient first slice |
| Swift ownership/lifetime repair | GC/upvalue/root invariants | Current Value leaves inherit stack/fiber/upvalue tracing; no Swift ownership model imported |
| Flambda2 continuation extra parameters | Edge-specific leaf transfer recipes | T0147/T0026; same principle without continuation IR rewrite |
| Flambda2 known-use unboxing | Exact-call / exact-operation gating | T0022/T0026/T0153; dynamic/unknown boundaries remain canonical |
| Flambda2 recursive decisions | Bounded local fixed-point only where needed | Not required for stable mutable Ecom loop; defer general loop-header iteration |
| Graal virtual-object state | Semantic VirtualProductValue + physical storage + materialization state | M4 candidate representation; T0024/T0025/T0145 |
| Graal materialize at unsupported use | Materialization frontier | T0025 plus T0019 cause attribution |
| Graal merge virtual fields | Same-shape join destinations | T0147 |
| Graal deoptimization materialization | Guarded sacred fallback bridge | E010 / synthetic multi-leaf upvalue capture; no JIT deopt framework required |
| MLton origin/demand constraints | Alias/value origin + unsupported-use propagation | T0024 and planner use classification |
| MLton representation rewriting | Materialized layout specialization | T0148/T0150, separate from semantic IASR |
| MLton closed-world flattening | Broad package/global representation rewrite | Rejected as default premise for independently compiled Telos |
| Lean/Koka reset/reuse | Compiler-private destination/slot reuse only after liveness proof | Possible later backend optimization; heap object reuse not inferred |
| Lean/Koka ownership authority | Exclusive heap reuse | Explicitly rejected for IASR without a Telos ownership/exclusivity proof |

### Telos-specific obligations with no direct upstream shortcut

Several decisive constraints come from Telos semantics/runtime rather than the surveyed scalar-replacement algorithms:

- **representation adapters:** `StorageRepresentation.initialize/read/write` can execute guest effects/errors; E009 requires a conservative gate or effect-preserving execution;
- **lexical publication:** E011 requires private destinations until initializer success;
- **generic case environments:** E013 requires retained constructor type/evidence authority for general variants;
- **guarded dynamic control:** sacred selector overrides require a correct materialized fallback; E010 maps this to leaf upvalues rather than JIT deoptimization state;
- **separate compilation:** optimization legality must survive semantic artifacts and complete incremental fingerprints;
- **Pack:** argument-shape virtualization/rest views are partly an ABI/escape problem rather than ordinary local aggregate scalar replacement;
- **static constants:** T0029 already owns canonical static folding and one-time lazy materialization.

These obligations limit how literally any upstream implementation can be transplanted.

## 7. Updated decision boundary

M2/M4 evidence supports one coherent representation architecture:

1. **semantic value identity** is separate from source binding and physical leaf storage;
2. **shape** carries exact semantic product identity and local/subshape-relative logical coordinates;
3. **use classification** decides whether a consumer needs a leaf, subproduct, virtual observation, canonical Value, capture, assignment or join transfer;
4. **private destinations** preserve initializer/publication semantics;
5. **mutable rebinding** reuses physical storage only through a new semantic value version and staged commit;
6. **structured edges** implement the first branch/match/loop joins without general SSA;
7. **canonical materialization** occurs at explicit frontiers and preserves representation effects/type identity;
8. **ordinary Value leaves** are the first GC-safe physical form;
9. **typed scalar lanes and unboxed call ABI** are later residual optimizations, not IASR prerequisites.

The primary unresolved questions are now measurement questions rather than representation-theory questions:

- which dynamic materialization causes dominate after correctness containment;
- whether exact inline/devirtualization removes enough call boundaries to keep T0031 deferred;
- break-even product sizes/layouts once frame pressure and host allocations are measured;
- whether materialized incoming CFG bridges occur often enough to justify decomposition;
- whether general source closure capture remains a meaningful residual cause.

Runtime qualification and T0019 attribution, not another imported IR model, are the next evidence gates.
