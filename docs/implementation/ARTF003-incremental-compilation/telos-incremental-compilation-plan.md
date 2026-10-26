# Telos Incremental Compilation — Implementation Plan

**Program:** ARTF003  
**Status:** Proposed  
**Baseline:** `main` at `d28420746` (after `4721a7c92`)  
**Scope:** Separate portable artifact authority from compiler-private incremental query graph; implement true red/green cross-process evaluation; prove computation locality  
**Objective:** Replace artifact-root resumption with a persisted incremental query evaluator. Preserve byte-identical clean-build semantics and strict `.telosc` authority.

---

## Current State Summary

> [!NOTE]
> This section grounds the plan in the live repository. All file references are verified against the current tree.

### What exists and works

| Subsystem | Location | Status |
|---|---|---|
| **In-process red/green engine** | [db/mod.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/db/mod.rs) — `validate_reuse`, `validate_ready`, `invalidate`, revision tracking | Complete for in-process. No cross-process persistence. |
| **Dependency recording** | [db/dependency.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/db/dependency.rs) — `DependencyRecorder`, `DependencyEdge` | Records per-query dependency edges with observed fingerprints. |
| **Fingerprint system** | [db/fingerprint.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/db/fingerprint.rs) (192 KB), [db/key.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/db/key.rs) — `InputFingerprint(u64)`, `ProductFingerprint(u64)` | Extensive per-query fingerprinting. 64-bit width. |
| **Portable identity** | [conformance_identity.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/conformance_identity.rs) — `PortableIdentity<'store>` | TypeStore-based identity mapping exists; used in some fingerprints. |
| **Producer fingerprints** | [telos-producer-fingerprint/](file:///Users/altunhasanli/dev/phalcom/phalcom/telos-producer-fingerprint/src/lib.rs), [build.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/telos-producer-fingerprint/build.rs) — `ProducerFamily`, `ProducerFingerprints` | Five families, build-script hashing, hard-coded crate→family mapping. |
| **Query persistence** | [artifact/query_policy.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/artifact/query_policy.rs) — `CanonicalQueryPersistence { EligibleStructural, OpenWorld, Unsupported }` | Controls `.telosc` artifact root eligibility only. |
| **Generation state** | [incremental/](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-core/src/incremental/) — `PackageStateDir`, `GenerationManifest`, `IncrementalBuilder`, `.telos/` layout | Manifest V1 with locking, staging, source stat index, object store. |
| **Build stats** | [engine.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-core/src/incremental/engine.rs) — `BuildStats` | `queries_{recomputed,revalidated,reused,retired}` by `QueryKind`. Source counts. |
| **Explain** | [telos-cli/src/universe.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/telos-cli/src/universe.rs) — `fn explain` | Prints recomputed/revalidated/reused/retired counts. |
| **Live tree** | [builtin.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-modules/src/builtin.rs) — `GLOBAL_LIVE_TREE: LazyLock<Arc<OnceLock<Arc<LiveTree>>>>` | Process-global OnceLock. Discovered once, never updated. |
| **Warm-vs-cold gate** | `telos-cli/tests/universe_edits.rs` | Universe edit matrix: body edit, signature edit, etc. verifies byte identity. |

### What the spec must fix

```mermaid
flowchart TD
    A["telos-doc absent\nfrom producer digest"] --> B["Producer fingerprint\nsoundness gap"]
    C["phalcom-native-surface\nsingle-family"] --> B
    D["Fallback '_ => Shared'\nis silent"] --> B

    E["InputFingerprint(u64)\n64-bit width"] --> F["Fingerprint\ncollision risk"]

    G["Some fingerprints hash\nraw TypeId/KindId"] --> H["Cross-process\nportability gap"]

    I["validate_reuse runs\nafter provider execution"] --> J["Reuse check\ntoo late"]

    K["No cross-process\ngraph persistence"] --> L["No provider\nsuppression"]

    M["GLOBAL_LIVE_TREE\nOnceLock"] --> N["Stale source in\nlong-lived processes"]

    O["OpenWorld queries\nimplicitly non-reusable"] --> P["Open-world\ninvalidation floor"]
```

---

## Architecture: Three Persistence Domains

The core architectural decision:

```mermaid
flowchart TD
    subgraph inputs["Explicit build inputs"]
        S["Source snapshots"]
        Man["Manifests / topology"]
        Dep["Dependency artifacts"]
        Prod["Producer identities"]
    end

    subgraph graph["Incremental query graph\n(compiler-private, disposable)"]
        SK["Stable query keys"]
        IF["Input fingerprints"]
        PF["Product fingerprints"]
        DE["Dependency edges"]
        CV["Optional cached values"]
        RG["Red/green state"]
    end

    subgraph canon["Canonical semantic generation"]
        VS["Validated snapshot"]
        AR["Portable artifact roots"]
        LA["Lowering authority"]
    end

    subgraph artifact["package.telosc"]
        Port["Portable"]
        Det["Deterministic"]
        SF["Source-free"]
        VA["Consumer-validated"]
    end

    inputs --> graph
    graph -->|"demanded products"| canon
    canon --> artifact
```

> [!IMPORTANT]
> `CanonicalQueryPersistence` governs `.telosc` importability.
> A new `IncrementalQueryPersistence` governs the compiler-private graph.
> These are independent policies. A query may be `EvidenceOnly` in the incremental graph while being `Unsupported` in the portable artifact.

---

## Implementation Slices

### Slice 0 — Baseline Instrumentation and Contract Freeze

**Objective:** Exact performance/correctness baseline without changing reuse behavior.

**Codebase targets:**
- [db/metrics.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/db/metrics.rs) — extend `QueryMetrics` with per-kind provider timing
- [engine.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-core/src/incremental/engine.rs) — extend `BuildStats` with phase timing
- [universe.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/telos-cli/src/universe.rs) — extend `explain()` output

**Changes:**

| # | Task | File(s) |
|---|---|---|
| T1 | Add per-`QueryKind` provider invocation count and wall-clock time to `SemanticDb` | `db/mod.rs`, `db/metrics.rs` |
| T2 | Add time-before-`validate_reuse` measurement per query kind | `db/query.rs` |
| T3 | Add invalidation reason counters (input changed / dependency changed / no prior / incompatible) | `db/mod.rs` |
| T4 | Add cold/warm phase-level timing breakdown (`parse`, `link`, `semantic`, `freeze`, `lower`, `encode`, `validate`) | `engine.rs` |
| T5 | Extend `BuildStats` with all new measurements | `engine.rs` |
| T6 | Extend `--explain` output to show per-kind breakdown | `universe.rs` |
| T7 | Record baseline measurements for the required edit scenarios | New doc under `docs/implementation-spec/incremental-artifacts/` |

**Required measurements (T7):**

```text
1. cold Universe build
2. unchanged rebuild
3. one-body edit
4. public interface edit (signature change)
5. module addition
6. module deletion
7. revert to original
```

**Gate:** Warm-vs-cold byte equivalence (`universe_edits.rs`) stays green. No behavioral change.

---

### Slice 1 — Producer Fingerprint Soundness

**Objective:** Close the producer fingerprint closure gap before broadening reuse.

**Codebase targets:**
- [telos-producer-fingerprint/src/lib.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/telos-producer-fingerprint/src/lib.rs) — `family_for_crate()`, `ProducerFamily`
- [telos-producer-fingerprint/build.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/telos-producer-fingerprint/build.rs) — `FAMILIES` const

**Current defect:** `telos-doc` is absent from every `FAMILIES` entry and from `family_for_crate()`. It falls through to `_ => ProducerFamily::Shared`, but `Shared` hashes only `phalcom-common`, `phalcom-diagnostics`, `telos-observability`. `phalcom-native-surface` is classified as `Lowering` only, but it influences semantic analysis.

**Changes:**

| # | Task | Detail |
|---|---|---|
| T1 | Introduce `ProducerImpact` bitflags | Replace single-family classification with impact sets: `FRONTEND \| SEMANTIC \| LOWERING \| CONTAINER` |
| T2 | Create authoritative `PRODUCER_INPUTS` manifest | Single source of truth for crate→impact mapping |
| T3 | Add `telos-doc` to SEMANTIC impact | |
| T4 | Add `phalcom-native-surface` to `SEMANTIC \| LOWERING` | |
| T5 | Derive build-script `FAMILIES` from the manifest | Eliminate the duplicated hard-coded list in `build.rs` |
| T6 | Walk actual production `Cargo.toml` dependency closure | Verify every production workspace dependency is classified |
| T7 | Reject unclassified production dependencies | `family_for_crate()` must return `Result`, not silent fallback |
| T8 | Distinguish dev/test dependencies from production | Only production deps need classification |

**Test matrix:**

| ID | Assertion |
|---|---|
| PROD-01 | Every production compiler dependency explicitly classified |
| PROD-02 | `telos-doc` source edit changes semantic producer identity |
| PROD-03 | `phalcom-native-surface` source edit changes semantic identity |
| PROD-04 | Lowering-only edit does not change semantic identity |
| PROD-05 | Container-only edit does not change semantic identity |
| PROD-06 | Adding an unclassified compiler dependency fails the closure test |
| PROD-07 | Identical source tree gives identical producer identities |
| PROD-08 | Absolute checkout path does not affect identity |

> [!WARNING]
> **Completion gate:** No broad new query persistence may be enabled until Slice 1 passes. This prevents reusing state across incompatible compiler changes.

---

### Slice 2 — Durable Fingerprint Portability

**Objective:** All persisted fingerprints use stable portable identity, not raw arena IDs.

**Codebase targets:**
- [db/fingerprint.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/db/fingerprint.rs) — the 192 KB fingerprint module
- [conformance_identity.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/conformance_identity.rs) — `PortableIdentity`
- [db/key.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/db/key.rs) — `InputFingerprint(u64)`, `ProductFingerprint(u64)`

**Changes:**

| # | Task | Detail |
|---|---|---|
| T1 | Standardize `PortableIdentity` as required context for all durable fingerprints | Type-level enforcement: durable hash functions require `&PortableIdentity<'_>` |
| T2 | Migrate `DeclarationShell` fingerprints | `hash_declaration_type_info` must use `identity.hash_kind(kind)` not raw `KindId` |
| T3 | Migrate generic binder headers | `hash_generic_binder_header` uses portable identity for all `TypeId` / `KindId` references |
| T4 | Migrate generic signatures and constraints | `TypeTerm::Canonical(TypeId)` → `identity.ty(TypeId)` |
| T5 | Migrate `InherentBodyContext` | `source_target_head: TypeId`, generic signature, covering substitutions |
| T6 | Migrate `CallableDefinition` fingerprints | All type-system references use portable identity |
| T7 | Audit every persisted query kind for raw `TypeId`, `KindId`, `StaticDomainId`, row IDs, `Debug` text, insertion-order collections | Systematic sweep of [db/fingerprint.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/db/fingerprint.rs) |
| T8 | Remove duplicate fingerprint recipes for identical query keys | One canonical fingerprint formula per `QueryKind` |
| T9 | Widen durable fingerprints to 128-bit: `QueryFingerprint([u8; 16])` | Replace `InputFingerprint(u64)` / `ProductFingerprint(u64)` |

**Verification approach:** Build semantically identical worlds under intentionally permuted allocation orders. For every persisted kind, assert `fingerprint_A == fingerprint_B`. Also verify semantic changes still change the expected fingerprint.

> [!IMPORTANT]
> **Completion gate:** Cross-process incremental graph work (Slice 3+) begins only when all graph-persisted identity is relocation-independent.

---

### Slice 3 — Incremental Evidence Graph Format

**Objective:** Define and implement the compiler-private persistent graph representation, independent of `.telosc`.

**New module:** `phalcom-semantic/src/incremental/` (recommended, not inside `canonical_image.rs`)

**New types:**

```rust
// Types to introduce in phalcom-semantic/src/incremental/
pub struct IncrementalQueryGraphV1 {
    pub schema: u32,
    pub producer: IncrementalProducerIdentity,
    pub nodes: Box<[IncrementalQueryEvidenceV1]>,
}

pub struct IncrementalQueryEvidenceV1 {
    pub key: StableQueryKeyV1,
    pub input_fingerprint: QueryFingerprint,
    pub product_fingerprint: QueryFingerprint,
    pub dependencies: Box<[IncrementalDependencyEdgeV1]>,
    pub value: Option<CachedQueryValueRefV1>,
}

pub enum StableQueryKeyV1 {
    ParsedModule(StableModuleRef),
    DeclarationShell(StableDeclarationRef),
    CallableSignature(StableCallableRef),
    CallableBody(StableCallableRef),
    FieldSignature(StableFieldRef),
    // ... per existing QueryKey variants
}
```

**Storage layout extension:**

```text
<package>/.telos/
    current                         # existing
    generations/<id>/manifest       # existing
    objects/<prefix>/<digest>        # existing
    query-graphs/<digest>           # NEW
    query-values/<prefix>/<digest>  # NEW (later)
```

**Changes:**

| # | Task |
|---|---|
| T1 | Define `StableQueryKeyV1` with portable identity references |
| T2 | Define `IncrementalQueryEvidenceV1` and `IncrementalDependencyEdgeV1` |
| T3 | Define `IncrementalQueryGraphV1` with schema version and producer identity |
| T4 | Implement deterministic binary encoding/decoding |
| T5 | Implement content-addressed storage under `query-graphs/` |
| T6 | Extend `GenerationManifest` with `incremental_graph_digest: Option<ArtifactDigest>` |
| T7 | Implement corruption-safe fallback (invalid graph → discard, continue cold) |
| T8 | Add allocation budget limits for graph decode |

**Test matrix:**

| ID | Assertion |
|---|---|
| IG-01 | Round-trip graph equality |
| IG-02 | Deterministic bytes (encode twice → identical) |
| IG-03 | Allocation-order-independent graph bytes |
| IG-04 | Corrupted graph falls back safely |
| IG-05 | Unknown schema falls back safely |
| IG-06 | Missing graph object falls back safely |
| IG-07 | Graph existence does not alter emitted `.telosc` bytes |

---

### Slice 4 — Evidence-Only Persistence Expansion

**Objective:** Break the transitive closure-poisoning: a query's evidence can persist even without its typed value becoming a canonical artifact root.

**Changes:**

| # | Task |
|---|---|
| T1 | Introduce `IncrementalQueryPersistence { ValueAndEvidence, EvidenceOnly, SessionOnly }` |
| T2 | Assign initial policies (see table below) |
| T3 | Persist evidence for `ParsedModule`, `SourceStructure`, `SourceFormalAttachment` |
| T4 | Prove `.telosc` canonical freeze is unchanged |

**Initial persistence policy:**

| Query family | `.telosc` root | Incremental evidence | Incremental value |
|---|:---:|:---:|:---:|
| `DeclarationShell` | ✓ | ✓ | ✓ |
| `DeclarationSurface` | ✓ | ✓ | ✓ |
| `CallableSignature` | ✓ | ✓ | ✓ |
| `FieldSignature` | optional | ✓ | ✓ |
| `CallableDefinition` | optional | ✓ | ✓ (after S2) |
| `ParsedModule` | ✗ | ✓ | optional |
| `SourceStructure` | ✗ | ✓ | ✗ |
| `SourceFormalAttachment` | ✗ | ✓ | ✗ |
| `HierarchyEdge` | dependency | ✓ | optional |
| `CallableBody` | ✗ | later | later |
| `ConformanceDispatch` | ✗ | later | later |

> [!NOTE]
> This slice proves the architectural independence of `.telosc` artifact closure and incremental evaluation closure.

---

### Slice 5 — True `try_mark_green` Evaluator

**Objective:** Implement persisted red/green evaluation without provider execution.

**Codebase target:** [db/mod.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/db/mod.rs) — `SemanticDb`

**New API in `SemanticDb`:**

```rust
pub enum GreenResult {
    Green { product_fingerprint: QueryFingerprint, value: CachedValueAvailability },
    NeedsEvaluation(QueryInvalidationCause),
}

pub fn try_mark_green(&mut self, key: &QueryKey, current_input: QueryFingerprint) -> GreenResult;
```

**State machine:**

```mermaid
flowchart TD
    A["Demanded query K"] --> B{"Previous node\nexists?"}
    B -->|No| C["Run provider"]
    B -->|Yes| D{"Direct input\nchanged?"}
    D -->|Changed| C
    D -->|Unchanged| E{"Validate\nold deps"}
    E -->|"Dep red"| C
    E -->|"All green"| F["MARK GREEN\n(zero provider work)"]

    C --> G{"Product fingerprint\nchanged?"}
    G -->|Same| H["Green-after-recompute\n(early cutoff)"]
    G -->|Different| I["Red\n(propagate)"]
```

**Changes:**

| # | Task |
|---|---|
| T1 | Introduce `IncrementalRevision { previous: Arc<IncrementalQueryGraph>, current: IncrementalQueryGraphBuilder }` |
| T2 | Implement `try_mark_green` with recursive dependency validation |
| T3 | Green queries copy evidence into new graph; red queries record fresh dependencies |
| T4 | Previous graph remains immutable |
| T5 | At build publication: canonicalize graph builder → content-addressed object → manifest |

**Core correctness tests (synthetic graph):**

| ID | Scenario | Expected |
|---|---|---|
| RG-01 | Unchanged tree | Zero providers executed |
| RG-02 | Changed direct input of leaf C in A→B→C | C runs; if same product, B and A green |
| RG-03 | C changes product | B runs; if same product, A green |
| RG-04 | B changes product | A runs |
| RG-05 | New query (no prior) | Provider executes |

> [!IMPORTANT]
> This is the semantic core of the architecture. These five tests must pass before any integration work.

---

### Slice 6 — Query Fast-Path Refactoring

**Objective:** Move reuse checks before expensive providers, using Slice 5's evaluator.

**Current pattern** (in [db/query.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/db/query.rs)):
```text
form semantic result → derive fingerprint → validate_reuse
```

**Target pattern:**
```text
derive cheap direct-input identity → try_mark_green → if green: retrieve → else: compute
```

**Priority order and direct-input sources:**

| # | Query | Direct input source |
|---|---|---|
| T1 | `DeclarationShell` | Declaration syntax summary (from parsed module) |
| T2 | `HierarchyEdge` | Supertype syntax and import context |
| T3 | `CallableDefinition` | Callable declaration syntax |
| T4 | `CallableSignature` | Declaration syntax summary + projection config |
| T5 | `FieldSignature` | Field declaration syntax |
| T6 | `DeclarationSurface` | Shell product + member catalog |

**Performance gate (body-only edit):**

```text
provider invocations for unaffected DeclarationShell:    0
provider invocations for unaffected CallableSignature:   0
provider invocations for unaffected FieldSignature:      0
```

"Revalidated after provider execution" does not satisfy this gate.

---

### Slice 7 — Declaration/Source Summary Layer

**Objective:** Create stable incremental boundaries between source syntax and semantic products.

**New query products:**

| Product | Owner | Stability property |
|---|---|---|
| `ModuleSourceSummary` | Module parse | Body-edit stable for unrelated declarations |
| `DeclarationSyntaxSummary` | Declaration | Range-independent, body-stable |
| `CallableSyntaxSummary` | Callable | Signature-only; body text excluded |
| `FieldSyntaxSummary` | Field | Declaration-only |
| `ImportSyntaxSummary` | Module | Import-clause structural hash |

**Primary invariant:** Editing a method body must not change `DeclarationSyntaxSummary` or `CallableSyntaxSummary` for any unrelated declaration.

**Requirements:**
- Deterministic structural hashing (building on existing `StructuralHash` in [phalcom-ast](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-ast/))
- Range-insensitive where ranges are non-semantic
- Cheap to compute (AST traversal, no semantic resolution)
- Portable

---

### Slice 8 — Explicit Open-World Candidate Buckets

**Objective:** Make dispatch and conformance incrementally reusable without unsafe negative caching.

**Note:** `TraitDispatchBucket` already exists in [QueryKey](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/db/key.rs#L47). This slice extends the model.

**New candidate-set queries:**

```rust
QueryKey::ConformanceCandidateBucket { trait_id, target_head }
QueryKey::ModuleVisibleNameBucket { module, name }
```

**Dependency chain:**
```text
ConformanceDispatch(K) depends on ConformanceCandidateBucket(K)
```

A previously negative dispatch result becomes reusable when its bucket remains green.

**Test matrix:**

| ID | Assertion |
|---|---|
| OW-01 | Adding unrelated conformance does not invalidate unrelated lookup bucket |
| OW-02 | Adding matching conformance invalidates exact affected bucket |
| OW-03 | Negative result remains green when candidate bucket unchanged |
| OW-04 | Negative result recomputes when relevant candidate bucket changes |
| OW-05 | Warm and cold results remain identical |

> [!CAUTION]
> Do not solve open-world invalidation with a single global `all_conformances_fingerprint`. That reproduces global invalidation. Partition by lookup key.

---

### Slice 9 — `CallableBody` Incremental Evidence

**Objective:** Eliminate the largest semantic warm-build cost center.

**Phase A — Evidence only:**
- Persist body query evidence (key, fingerprints, deps) without typed values
- Prove body dependency contracts are complete

**Phase B — Value caching (conditional):**
- Enable only after all body-local semantic dependencies have stable query keys
- Relevant open-world candidate sets must be explicit (requires Slice 8)
- Result relocation must be proven

**Target body dependency closure:**

```text
CallableBody
    ├── CallableDefinition
    ├── CallableSignature
    ├── owner generic contract
    ├── body syntax
    ├── relevant FieldSignature rows
    ├── relevant field lifecycle products
    ├── exact name bindings read by body
    ├── exact dispatch candidate buckets
    ├── exact conformance results
    └── exact static/module-value dependencies
```

**Gate:** A one-body edit must invoke body-analysis providers only for the edited callable and actual semantic dependents whose observed products changed.

---

### Slice 10 — Revisioned Live Universe Source

**Objective:** Make Universe development correct in long-lived processes.

**Codebase targets:**
- [builtin.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-modules/src/builtin.rs) — `GLOBAL_LIVE_TREE`, `LiveTree`
- [builtin_interface.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-modules/src/builtin_interface.rs) — `OnceLock` caches

**Changes:**

| # | Task |
|---|---|
| T1 | Replace `GLOBAL_LIVE_TREE: LazyLock<Arc<OnceLock<Arc<LiveTree>>>>` with explicit immutable `UniverseSourceSnapshot` |
| T2 | Each semantic generation consumes one immutable snapshot |
| T3 | Key linked-program caching by source-world fingerprint |
| T4 | Add explicit source-delta API for watch/LSP |
| T5 | Ensure `PHALCOM_UNIVERSE_LIVE_ROOT` cannot reuse state from a different root |

**Test matrix:**

| ID | Assertion |
|---|---|
| LIVE-01 | Two edits in one process observe both edits |
| LIVE-02 | Edit→revert restores original source fingerprint |
| LIVE-03 | Two different live roots stay isolated |
| LIVE-04 | Linked program changes when import topology changes |
| LIVE-05 | Body-only edit does not rebuild linked topology |

---

### Slice 11 — General Package-Owned Resumption

**Objective:** Apply the same evaluator to ordinary packages — no second incremental engine.

**Requirements:**
- Stable query ownership includes project, package, module, and declaration identity
- Same query graph, persistence contracts, red/green evaluator, producer invalidation, source snapshot model
- Dependency `.telosc` artifacts become explicit high-durability inputs
- Dependency interface fingerprint prevents unnecessary downstream invalidation

---

### Slice 12 — Measurement-Driven Value Caching

**Objective:** Persist typed values where `decode_cost < provider_recomputation_cost`.

**Candidate sequence (by expected benefit):**

```text
1. DeclarationShell
2. CallableSignature
3. FieldSignature
4. CallableDefinition
5. Small structural products
6. CallableBody (only after S9 dependency certification)
```

---

### Slice 13 — Executable Cache Reconsideration

**Objective:** Only after semantic warm compilation is efficient, profile and determine whether S5 module-level executable caching is justified.

---

## Dependency Graph Between Slices

```mermaid
flowchart TD
    S0["S0: Baseline\ninstrumentation"] --> S1["S1: Producer\nsoundness"]
    S1 --> S2["S2: Portable\nfingerprints"]
    S2 --> S3["S3: Evidence\ngraph format"]
    S3 --> S4["S4: Evidence-only\npersistence"]
    S3 --> S5["S5: try_mark_green\nevaluator"]
    S4 --> S5
    S5 --> S6["S6: Query\nfast-paths"]
    S6 --> S7["S7: Source/decl\nsummary layer"]
    S6 --> S8["S8: Open-world\nbuckets"]
    S7 --> S9["S9: CallableBody\nincrementality"]
    S8 --> S9
    S9 --> S10["S10: Live Universe\nrevisions"]
    S5 --> S11["S11: Package\nresumption"]
    S10 --> S11
    S9 --> S12["S12: Value\ncaching"]
    S12 --> S13["S13: Executable\ncache"]
```

---

## Correctness Invariants

Every invariant must hold at completion. CI-01 through CI-03 already substantially hold and must not regress.

| ID | Invariant |
|---|---|
| **CI-01** | `incremental artifact bytes == independent clean-build artifact bytes` for all accepted edit sequences |
| **CI-02** | History independence: returning to source state S produces identical artifact regardless of edit history |
| **CI-03** | Deleting `.telos/` cannot change diagnostics, success/failure, semantic results, or artifact bytes |
| **CI-04** | Deterministic graph encoding independent of process, insertion order, arena allocation |
| **CI-05** | Green node valid only when `current_direct_input == prior_direct_input AND ∀dep: current_dep_product == prior_dep_product` |
| **CI-06** | Unchanged recomputed product fingerprint stops dependents from invalidating (early cutoff) |
| **CI-07** | No current build mutates previous graph or previous `.telosc` |
| **CI-08** | Generation never reused across incompatible producer change |
| **CI-09** | No unrelocated semantic arena identity in durable encoding |
| **CI-10** | One canonical fingerprint formula per query kind |

---

## Performance Gates

| Stage | Gate | When |
|---|---|---|
| **Structural** | Body-only edit: unrelated `DeclarationShell`, `CallableSignature`, `FieldSignature`, `CallableBody` providers = 0 | After S6 |
| **Graph** | ≥ 90% of prior nodes `green_without_provider` for representative body edit | After S9 |
| **Timing** | Warm semantic provider time ≤ 25% of cold | After S9 |
| **Locality** | Warm cost correlates with dependency closure, not total project size | After S9 |

---

## Test Strategy

| Layer | Scope | Runtime |
|---|---|---|
| **A — Unit** | Fingerprints, stable keys, graph encoding, red/green transitions, corruption handling, producer closure | ms–seconds |
| **B — Focused integration** | Small synthetic modules proving body/signature/import/conformance edits with exact provider invocation counts | seconds |
| **C — Universe edit matrix** | Full differential: body edit, signature edit, import edit, conformance edit, module add/delete, revert. `warm == cold bytes` for every step. Extends existing `universe_edits.rs`. | minutes |
| **D — Randomized differential** | Deterministic random edit sequences over controlled corpus. After each edit: incremental build, clean build, compare diagnostics + artifact bytes. Seeded for reproducibility. | minutes–hours |

---

## Failure Policy

**Cold/evidence fallback (not build failure):**
- Incremental graph missing / corrupt / version unsupported
- Cached query value missing / incompatible
- Producer identity mismatch

**Hard failures (unchanged):**
- Invalid source
- Invalid semantic analysis
- Artifact validation failure
- I/O failure preventing atomic commit

---

## Migration Strategy

**No flag day required.**

| Phase | Manifest | Behavior |
|---|---|---|
| **V1 (current)** | `artifact_digest` only | No graph → cold or `.telosc` resumption |
| **V2 (S3)** | Add optional `incremental_graph_digest` | Old state readable; new generation created after next build |
| **V3 (S12)** | Add optional `incremental_value_index_digest` | Incompatible values → reuse evidence, recompute values on demand |

---

## Source Ownership Boundaries

| Module | Owns |
|---|---|
| `telos-producer-fingerprint` | Producer impact manifest, source digests, compiler-impact identity, closure tests |
| `phalcom-semantic::db` | Query state machine, previous/current graph, red/green evaluation, dependency recording, metrics |
| `phalcom-semantic::db::fingerprint` | Durable semantic fingerprint definitions, portable identity hashing |
| `phalcom-semantic::incremental` *(new)* | `StableQueryKey`, `IncrementalQueryGraph`, evidence types, graph encoding/decoding, schema validation |
| `phalcom-semantic::canonical_image` | Canonical compiler-image publication, portable query-root admissibility, artifact closure. Does **not** decide incremental persistence policy. |
| `phalcom-semantic::artifact::query_policy` | `CanonicalQueryPersistence` (`.telosc` policy) + `IncrementalQueryPersistence` (graph policy) |
| `phalcom-modules` | Immutable source snapshots, module graph inputs, source fingerprints, live source revisions |
| `phalcom-core::incremental` | Package-local generation transactions, state directories, content-addressed objects, manifests, GC. Does **not** understand semantic query internals. |

---

## Definition of Architectural Completion

The redesign is complete when this demonstration passes:

```text
Given:  a previously compiled Universe generation
When:   one callable body is changed without changing its declaration
Then:
  ✓ new source snapshot identifies exactly the changed source input
  ✓ prior query evidence is loaded
  ✓ unrelated declaration/signature queries become green without providers
  ✓ only the edited callable body and genuine changed-result dependents execute
  ✓ unchanged recomputed products cut off further invalidation
  ✓ compiler publishes a new current incremental graph
  ✓ generated universe.telosc is byte-identical to an independent clean build
  ✓ reverting the edit reproduces the original artifact bytes
  ✓ the same sequence succeeds inside one long-lived process
    without global source-cache staleness
```

---

## Estimated Effort and Risk

| Slice | Estimated effort | Risk | Notes |
|---|---|---|---|
| S0 | Small | Low | Instrumentation only |
| S1 | Small–Medium | Low | Well-scoped; current code is small |
| S2 | Medium–Large | Medium | 192 KB fingerprint file; systematic audit needed |
| S3 | Medium | Low | New code; clear specification |
| S4 | Small | Low | Policy assignment + persistence wiring |
| S5 | Large | **High** | Core evaluator. Recursive validation, cycle handling, correctness-critical |
| S6 | Large | Medium | Refactors every query provider call site in [query.rs](file:///Users/altunhasanli/dev/phalcom/phalcom/phalcom-semantic/src/db/query.rs) (202 KB) |
| S7 | Medium | Low | New summary queries; builds on AST `StructuralHash` |
| S8 | Medium | Medium | Requires careful candidate-set partitioning |
| S9 | Large | **High** | Body dependency closure must be complete; largest provider |
| S10 | Medium | Medium | Global state replacement; OnceLock removal |
| S11 | Medium | Low | Reuse existing evaluator for packages |
| S12 | Small–Medium | Low | Measurement-driven; incremental |
| S13 | Small | Low | Decision gate, not necessarily implementation |
