# Semantic package modernization

At this workstream's baseline, changes were scoped to this plan directory and did not touch a production package, Rust compiler, Universe, manifest outside the plan, or language specification. The semantic implementation has since moved to `packages/telos-semantic`; remaining modernization and qualification work is still open and does not replace C0–C8.

## Execution sequence

| Stage | Work | Status |
|---|---|---|
| M0 | Inventory, language feature qualification, style rules | initial GitHub source review |
| M1 | Direct traversal, search, transforms, tests | native indexed/parallel/refutable loops and contextual patterns staged; executable gate open |
| M2 | Analysis composition and relation algebra | map/flatMap/traverse and lazy proof aggregation staged |
| M3 | Typed indexes, ordered dedup, arena abstraction | typed arenas, ordered builders and generation declaration/owner indexes staged |
| M4 | Structural interning keys and storage ownership | local structural encoding, lazy legacy rendering and frozen type shapes staged |
| M5 | corpus-wide modernization, regression and performance qualification | planned |

Read [candidate Universe additions](universe/README.md), [collection operations](collection-operations.md), [semantic abstractions](semantic-abstractions.md), [qualification and blockers](verification.md).

## Rules

Preserve the existing semantic contract in M1; do not combine traversal changes with identity/hash, proof-rule, or storage representation changes. Separate code changes from compiler defects; record actual observed failures rather than assume unsupported features. Do not use a count target as a substitute for code review. Keep explicit loops for true algorithmic state.

## First source batch

| Module | Before | After |
|---|---:|---:|
| index | 13 | 2 |
| module_link | 21 | 3 |
| types/elaborate | 9 | 2 |
| types/store | 18 | 5 |
| symbol/scope | 5 | 2 |
| types/relation | 9 | 4 |
| workspace | 1 | 0 |
| Total | 76 | 18 |

Counts are line-leading while statements, not AST counts. Seven source modules out of the staged package are covered. The remaining modules and tests require review. This is structural evidence only, not parser or runtime evidence.

## Second traversal and composition batch

17 further source modules: 140 line-leading while statements reduced to 30 in the traversal-only pass (workspace graph/authority, symbol index, signatures, constraints, aliases, hierarchy, substitution and conformance). Follow-up composition, library additions and indexes eliminate additional loops. Some indexed pair traversals, duplicate reporting and fixpoint loops are retained deliberately.

The staged semantic code now depends on three proposed List members (copy, appendAll, findLast); these are source-drafted separately under modernization/universe. Do not claim the package compiles against unchanged Universe. See verification for the promotion order.

## Third idiom and ordered-collection pass

Use native indexed and lockstep for lanes instead of parallel index counters. See [language idioms](language-idioms.md). Use contextual variants in typed match arms; retain root qualifiers where owner inference is ambiguous. Proposed Universe additions expand to stable List.sorted, String.compareBytes and BTreeMap; code uses them directly. BTreeMap is an interface and implementation requirement, not an implemented standard collection. Record row formation, union/intersection deduplication and workspace duplicate checking use ordered maps. Structural intern keys remain a separate M4 task.

Added regression cases for duplicate diagnostic order and record-row canonical ordering/first duplicate. Module linking uses a bounded inclusive range for its N+1 fixed-point attempts; alias-template convergence still uses a genuine state-dependent while loop. Tests remain unexecuted.

## Fourth pass — refutable iteration and storage

User-approved refutable for-let lanes are now consumed by the candidate semantic source. See [refutable for](refutable-for.md) for grammar, mismatch policy, checker/lowering implementation and test matrix. Use of the syntax is a deliberate parser dependency. Five filtering sites select ready signature/alias products, lexical conformance assumptions, and owned members; propagation-sensitive paths keep exhaustive matches. Analysis adds isReady and readyValue, and selected authority queries use find/map/unwrapOr preserving first match and blocked/invalid payloads. Workspace declaration lookup searches a lazy traversal instead of constructing an entire flattened declaration list for each lookup. TypeStore now uses proposed typed Arena with node/key and row/key products. M4 structural keys remain pending; arena is a storage improvement, not a claim of structural interning.

## Fifth pass — canonical identity and generation indexes

See [structural interning](structural-interning.md) and Universe U5 FrozenList. Local interning no longer expands recursive strings; deterministic legacy rendering remains available on demand. Same-store relation/conformance equality uses canonical IDs. Workspace declaration/owner indexes are built once; indexed elaboration avoids repeated workspace-wide flattening. Remaining: deep workspace product immutability, fully typed structural key/hash qualification, bounded DAG-aware external encoding/order, and executable qualification.

## Sixth pass — indexed lexical authority and publication

Scope now snapshots its bindings and privately groups them by name. Declared/imported resolution searches the relevant bucket; external and prelude overlays still use the existing resolution logic. ModuleIndex, PackageIndex and ModuleSurface publish frozen inventories, with mutable builders confined to formation/linking. Package dependency path resolution and duplicate detection use first-wins keyed directories. Module linking builds raw source/path authority once and a prior-surface directory per synchronous propagation round, preserving diagnostic order and convergence behavior. Union/intersection formation deduplicates local IDs first and only orders nontrivial surviving sets by legacy keys. Degenerate normalization avoids expanding shared DAG strings. Remaining ordering issue is nontrivial sets with large expanded encodings. See [publication and lookup](publication-and-lookup.md).

## Seventh pass — indexed overlays and dependency-directed alias formation

See [alias worklists](alias-worklists.md). BindingIndex is shared by lexical, external and prelude authority; workspace type formation reuses generation-owned indexes. Parameter-domain and alias source/template lookups use private first-wins maps. Alias formation uses observed missing template dependencies and ordered current/next queues; terminal non-ready results no longer require whole-inventory retries. The existing final diagnostic pass and source publication order remain. BTreeMap.popFirst is a new U3 requirement. Executable qualification remains open.

## Eighth pass — dirty module surfaces and compressed canonical order

See [module worklists](module-worklists.md) and [compressed ordering](compressed-ordering.md). Link scheduling retains synchronous round barriers and historical convergence while recomputing only affected modules. Canonical framing is factored into TypeKeyCodec<K>; compressed keys preserve legacy byte ordering without materializing expanded strings during union/intersection normalization. Exact decimal lengths support deep DAGs beyond machine integer size. Remaining: deep publication, external rendering bounds, fully typed local identity, query invalidation infrastructure and executable qualification.

## Ninth pass — bounded output and immutable binders/signatures

See [bounded products](bounded-products.md). Bounded type/row rendering rejects expanded encodings above the explicit byte limit, using exact compressed lengths; rendering and comparison use continuation stacks. Generic binders, alias parameters and constraint source/signature sequences are frozen. Function/member/implementation authority uses frozen inventories and private first-wins indexes. Remaining: recursive compressed graph construction, unbounded legacy API migration, deeper diagnostics/trait/hierarchy/source ownership, typed local keys, query-local memoization and generation invalidation. No execution evidence.
