# Semantic abstractions

## M2 — Analysis and relations

Add map/flatMap on Analysis<T> with exactly-once invocation for Ready and no invocation for Blocked or Invalid; preserve payload and diagnostic order. Add traverse/sequence only after specifying fail-fast versus accumulating semantics; current type elaboration typically fails fast and must remain so. Use generic callable tests with distinct input/output types, invalid and blocked payload preservation, closure side effects, empty and early-stop traversal.

Extract lazy proof aggregation from types/relation. Conjunction: first refutation wins; otherwise first blocked reason; otherwise proven. Existential sufficient-proof search: first proof wins; otherwise first blocked reason; otherwise no witness. **No witness is not a general refutation** for union-target and intersection-source rules. Preserve their existing Unsupported completeness fallback. Do not apply a Boolean all/any blindly to partial semantic evidence. Keep evaluation order, budget consumption and first blocked reason exact. Test empty cases, every outcome ordering, early stop and budget exhaustion.

## M3 — typed collections and arenas

Use nominal Eq/Hash qualification for DeclarationId, ModuleId, ScopeId, SemanticTypeId, RecordRowId and SymbolTarget. Build indexes with explicit duplicate policy: first-wins, ambiguity retention or reject, depending on owner. Keep deterministic publication order independent of hash iteration. Evaluate IndexedDict, Map, OrderedSet and dense typed arenas; measure lookup and allocation costs, including persistent collection updates. Generic Arena<I,T> requires a typed identity construction witness or explicit factory callable, not unchecked conversion. Check cross-domain rejection and generation boundaries. List-to-index migration must preserve diagnostic and import shadowing order.

## M4 — canonical storage

Separate normalized generation-local structural interning keys from stable external serialization. Use canonical child IDs only within their owning store; keep deterministic ordering and cross-generation fingerprints based on stable structural authority. Hash collision must always fall back to full equality. Preserve union/intersection idempotence, commutativity, flattening, top/bottom elimination, row key uniqueness and label/rest/presence distinctions. Verify immutable key components; do not hash mutable List contents as durable keys. Benchmark deep repeated types, shared DAGs, wide unions/rows and interning hits/misses. StringBuilder can improve serialization independently but is not the interner design.

M2 implementation: query/result.telos defines map, flatMap and generic traverseAnalysis; elaborate and substitution consume the traversal and map operations. types/relation.telos uses lazy allRelations and sufficientRelation; the latter returns a blocked fallback rather than manufacturing a refutation. Existing paired positional relation checks remain explicit.

M3 implementation: typed arenas, ordered BTreeMap builders, first-wins declaration/owner/package/module indexes and substitution maps are staged. Workspace indexed elaboration consumes shared declaration authority.

M4 implementation: see [structural interning](structural-interning.md). Immediate child-ID framed keys and lazy legacy rendering are staged; canonical type shapes use proposed FrozenList. Full typed structural key representation, stable cross-generation authority, and deep workspace ownership remain open. No executable qualification claimed.
