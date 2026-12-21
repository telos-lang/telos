# Architecture contracts and decisions

## Settled constraints

Normative semantics, canonical callable identity, static/runtime type algebra, exact-case and structural proofs, runtime-selected membership, dynamic Self, reified generics, conditional dispatch and viewer-scoped reflection are preserved. Portable stable identity is not a runtime numeric ID. Resource failure is distinct from refutation. Source-denied execution must not require source compiler structures. Shared-code generics are the initial strategy; do not introduce unrestricted monomorphization.

## A1 — Persistent execution typing world (proposed)

Use the existing RuntimeTypingRegistry/TypingContextData ownership. Index stable identity, parameter metadata, canonical type nodes, superclass templates, conformance candidates and owner plans at installation. Bind caches to explicit immutable authority; pool registration and nominal linking may be separate transactions, so publish coherent worlds only after relevant installation succeeds.

First reuse frozen semantic store prefixes and authoritative hierarchy where sound. A persistent adapter is a transitional option, not a second permanent type universe. Avoid caching an adapter containing borrowed VM references or query-specific Self/active recursion state. Store immutable shared indexes/graph separately from operation-local memo, substitutions and proof scratch. A metadata-only source-denied path must acquire equivalent hierarchy and parameter authority once, not rebuild on every call. Validate cross-pool relocation, incompatible identity collisions and snapshot lineage before reuse.

Longer-term move to executable IDs and a storage-independent common relation kernel; keep stable refs at loader/publication/diagnostic boundaries. Do not assume pool-local TypeId equality means semantic equality across stores.

## A2 — Prepare once, execute many times

Classify calls: no environment, closed recipe, receiver projection, caller-relative substitution, witness forwarding, guarded dispatch, genuinely dynamic resolution. Lower/resolve the earliest sound evidence. Reuse existing RuntimeCallEnvironmentRecipe, environment registries, dispatch world and inline caches. Compute runtime-use summary only if reflection, captures, dynamic Self and downstream recipe dependencies are accounted for; never silently erase observable type identity.

A prepared-call product contains exact selected method/route, type environment ID and conformance environment ID. Prefer distinct cache layers (owner projection, recipe result, witness materialization, dispatch) over a single oversized key.

Required inputs for cache identity as relevant: callable/recipe identity, receiver runtime type, callable generic arguments, binding mode, parent environment, conformance inputs, nominal/type world, implementation/conformance authority, captured dispatch generation, viewer/capability profile for reflection. Cache scope must distinguish exact variants, instance/class side, conditional impls, inherited generic bindings, unsaturated Self and symbolic/open recipe modes. Do not cache failures caused by cancellation, resource exhaustion, incomplete authority or dynamic boundary as negative results.

Closed calls should not invoke general inference; warmed generic calls should not reconstruct environments or solve identical obligations. Interning only deduplicates the result; lookup must precede preparation. Keep cache bounded; verify stale-world invalidation, retained captured worlds and eviction/re-resolution.

## A3 — Overlay and lifetime

Separate immutable base metadata, managed dynamic type graph, interned type/conformance environments, bounded caches, guest heap and query-local scratch. Replace whole-overlay clone with staged append/delta; commit only new canonical nodes, remap temporary refs atomically or prove stable allocation on commit; rollback cannot publish handles, break interning, or leave capacity/accounting inconsistent. Nested operations share parent allocation/work limits. Verify interner consistency under failure and collision.

Initial resource controls: explicit node/byte limits, capacity accounting, bounded caches with eviction, stale weak-entry cleanup, checked handle allocation. Define lifetime policy for append-only arenas; cache eviction does not reclaim a referenced canonical node. Audit reachability from object classifiers, descriptors, closure/frame environments, witnesses, artifacts and captured worlds before reclamation. Never recycle raw IDs while live refs exist. Long-running novel-type workload must either reclaim unreachable allocations or enforce documented typed limits; no silent endless accumulation.

## A4 — Compiler locality and common proofs

Reuse existing SemanticDb, query fingerprints, ParentMap, frozen type/value prefixes, module and callable products. Count query requests/executions/replays, store forks, transient types, solver obligations, candidate scans, coverage work and static eval. Separate scratch from committed types; speculative inference should not retain every rejected node. Use identity/memo fast paths, indexed candidates, canonical substitutions, finite enum residual and bounded graph traversal. Preserve dependency invalidation correctness (including constructor lifecycle facts), cancellation and budget semantics.

Static evaluation cache keys include definition, canonical arguments, relevant semantic authority and observable allocation identity; cache only semantically reusable evaluation. No global budget inflation. Charge actual traversed work and allocations, not just successful proof nodes.

## A5 — Projection, relations, loader

Reuse existing metadata profiles; separate executable recipe/witness/classifier/hierarchy facts from optional reflection/debug/editor products. Measure memory before extracting runtime snapshot subsets. Preserve exact visibility and hostile artifact rejection; stable identities validate once then relocate into execution identities. Batch dispatch-world publication where install profiles justify it.

Runtime relation fast paths must share canonical semantics (same ID is a valid shortcut only within its authority). Cache bounded decisions, not incomplete proofs. Membership can reuse certified plans; exact variants use discriminants where appropriate; descriptors are lazy weakly cached guest values, not compulsory reification objects. Keep algebra normalization compact and budgeted; avoid distributive expansion and global scans.

## Decisions requiring implementation validation

- Persistent adapter vs storage-independent kernel transition: begin with minimal shared indexes/hierarchy and scoped scratch; select based on measured residual reconstruction and maintainability.
- Cache capacity, layout and world invalidation granularity: choose from instrumented workloads; conservative generation invalidation first if sound.
- Dynamic metadata lifetime: bounded generation-scoped storage vs tracing/reclamation; choose once root graph measured. Initial limits do not imply long-term reclamation.
- Runtime snapshot projection breadth: enumerate actual consumers and source-denied guarantees before removal.
- Timing/memory budgets: initial targets in ACCEPTANCE.md are provisional engineering gates, not language specifications.
