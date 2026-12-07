# Runtime architecture verification

## Authority path

The runtime now has a focused admitted-prefix authority for nominal receiver queries, but not yet one authority surface covering every runtime semantic operation. The important representations are:

| Representation | Current role | Limitation |
|---|---|---|
| `ArtifactReceiverAuthority` | Owner-routed nominal hierarchy and owner snapshot lookup over an installed artifact prefix | Focused on nominal receiver authority; trait proof composition remains incomplete and several consumers bypass it. |
| `SemanticSnapshot` | Canonical semantic store, hierarchy, conformance index, trait surfaces and callable data for one generation | Direct recency selection can still choose an authority unrelated to the proof/projection owner. |
| `RuntimeMetadataHierarchy` | Persistent metadata-derived type store and hierarchy templates | Metadata-only fallback; it does not carry complete conformance/callable proof authority. |
| `RuntimeTypingOverlay` | Runtime-created type forms | Append-only, context-local identity; it cannot be interpreted as a semantic snapshot store. |
| live heap class graph | Current superclass edges and class/metaclass objects | Carries executable/live topology, not generic templates or semantic proof products. |

### Current specialization path

`specialize_callable_ref_environment` first checks the specialization cache. A non-generic nominal owner can return through a local fast path. Other receiver-specialized calls still build an adapter from the newest snapshot or callable pool fallback, but hierarchy traversal and owner/callable lookup now prefer `ArtifactReceiverAuthority` when an admitted prefix has been published.

Package installation builds that authority from the installed generation prefix, checks that upstream query products are compatible with the anchor store/static-value lineage, materializes the program, then publishes the owner map. Publication clears callable-specialization state and advances the binding-recipe epoch.

This is sufficient for the previously failing inherited nominal receiver path. It is not yet a general proof authority: the source explicitly rejects foreign trait-owner use where the selected snapshot lacks the required trait surface. `reduce_associated_projection_runtime` and `check_runtime_conformance_constraint` still use the first semantic snapshot directly.

### Required extension

Extend the admitted-prefix authority model only as far as required by remaining runtime semantic consumers. The extended contract should expose:

- compatible canonical type and static-value store lineage;
- declaration, variant, callable and parameter identities;
- owner-routed hierarchy templates and live-superclass dependency policy;
- callable signatures and conditional context;
- conformance index, witness plans, trait surfaces and derived rules where proof consumers require them;
- publication identity/epoch and installation availability;
- stable translation rules for runtime overlay/base references.

Do not construct a second runtime semantic universe alongside `ArtifactReceiverAuthority`. Query-local substitutions, `Self`, proof recursion, budgets, viewer state and temporary imported nodes remain local. Executable dispatch publication remains a separate identity unless the specification proves both worlds change atomically.

## Relation path

The general relation entry points still create a fresh adapter and hierarchy:

```text
subtype / union / intersection / relation / equality / hash
    -> RuntimeTypes::new(...)
    -> build_hierarchy(...)
        -> for every pool
            -> for every declaration
                -> declaration translation
                -> nominal lookup
                -> live superclass lookup
                -> generic superclass template translation
    -> semantic relation operation
```

The same pattern appears in behavioral-surface operations, often with `RuntimeTypes::new_with_recipes`.

This makes a local relation query depend on unrelated installed declarations. General adapters created without a semantic snapshot also preintern every registered parameter. The persistent metadata hierarchy proves that much of this data can be built once; replacing all relation calls with it directly would still be unsound until opt.runtime.typing-authority defines how semantic authority, live edges and viewer-specific behavior compose.

## Call preparation path

`materialize_type_bindings_against` has three useful lanes today:

| Lane | Current behavior |
|---|---|
| Empty bindings | Validate parent ID, return EMPTY. |
| All Closed recipes | Check bounded closed-recipe cache; on miss materialize once and cache. |
| Any Template recipe | Instantiate every binding against the parent and intern the resulting environment; no reusable template result cache. |

That is a substantial improvement over the original broad claim. opt.call.preparation-and-conformance-reuse should now focus on complete Template instantiation and constrained conformance, not closed recipes.

Conformance preparation also has an empty-layout fast path. When constraints or trait-default evidence exist, it still constructs proof/evidence nodes and recursively materializes nested environments. Reuse is safe only with a key that includes semantic authority, exact caller/constructor evidence and captured dispatch dependencies.

## Cost model

Let:

- `D` = total declarations across loaded pools;
- `R` = recipe bindings at a call site;
- `C` = conformance obligations;
- `W` = nested witness nodes;
- `G` = relation graph relevant to the actual query.

Current structural cost:

| Operation | Current structural cost |
|---|---|
| General runtime relation | `O(D + G)` before semantic proof because hierarchy construction scans the world. |
| General adapter without snapshot | Adds parameter preinterning proportional to all registered parameters. |
| Closed call-entry recipe | One cold `O(R)`; warmed lookup is bounded-map lookup plus environment retrieval. |
| Template call-entry recipe | `O(R + instantiated type graph)` on every call before interner deduplication. |
| Monomorphic owner specialization | Local fast path; no semantic hierarchy build. |
| Generic/inherited specialization | Cache hit is local; miss depends on selected snapshot/metadata hierarchy and relevant owner path. |
| Constrained call | Evidence/proof work depends on `C` and `W`; no general cross-call prepared proof cache was established. |

Target warmed behavior is `O(G)` for novel relation work and local keyed lookup for repeated exact preparation. Unrelated world size must not appear in the steady-state cost of a fixed local query.


## Dispatch route preparation

`VM::select_route_arms` still mixes two kinds of work:

1. immutable route validation: arm presence, completeness, rank/count, slot set normalization, diagnostic-product agreement and atom/relation index validity;
2. invocation-dependent admission: testing actual argument values against arm predicates and selecting the least admitting arm.

The first category executes on every typed route call. It allocates the viable-arm vector and per-arm slot vectors, sorts slot indices, checks diagnostic shape and performs repeated linear slot lookup. Those facts should be validated into a captured immutable execution plan when route publication becomes authoritative. The second category must remain on the call path.

A prepared route plan must freeze the same predicate and diagnostic payload it validates. Validating a mutable arm object once and then rereading changed predicates later would be unsound.

## Interpreter control and ingress

The dispatch back-edge executes:

```text
check_execution_control()
service_gc_safepoint()
```

for each opcode. The execution-control call is cheap when no control is installed. Under an allocation limit, every 256 charged steps trigger `Heap::refresh_live_estimated_bytes`, which is a full live-object scan. If the limit is exceeded, forced collection recomputes the gauge and `check_execution_control` immediately performs another refresh.

`service_gc_safepoint` always enters reactor ingress polling. No active source means the OS readiness call is skipped, but the worker completion channel is still probed. Active pollables permit a zero-timeout OS poll at every opcode safepoint.

The safe optimization boundary is therefore clear: preserve exact step charging and GC safepoint legality, while replacing periodic heap scans with mutation-complete accounting and replacing unconditional reactor polling with a race-safe pending/wakeup protocol plus bounded active-source cadence.
