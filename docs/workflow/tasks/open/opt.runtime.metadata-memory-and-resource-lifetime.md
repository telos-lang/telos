---
ticket_code: T0036
---

# opt.runtime.metadata-memory-and-resource-lifetime — Establish bounded runtime metadata ownership and lifetime

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-core/src/typing/environment.rs::RuntimeTypeEnvironmentRegistry and conformance_environment.rs registries allocate IDs with checked conversion followed by expect; overlay.rs exposes bytes_used.

**Remaining** Account for retained canonical registry and overlay growth, including checked allocation failure. Measure retained bytes after repeated specializations; establish a lifetime policy before reclaiming IDs.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: P0 | Classification: source-confirmed ownership and resource-policy gaps, unmeasured retention risk | Workstreams: T30, T50.3 | Depends on: opt.runtime.typing-authority for authority/handle contract; coordinate opt.call.preparation-and-conformance-reuse and opt.runtime.type-relations-and-membership.

Audit revision: `b57dc17db6347a6f4e38e36ee6316f52ebc7a471` + dirty worktree, 2026-12-02. Source locations refer to that inspection; line numbers may drift. No fresh executable measurements in this audit.

## Problem and grouped findings

- `typing/overlay.rs::RuntimeTypingOverlay` (~281) retains Vec and HashMap copies of every type/kind node. The field `bytes_used` is declared but no updates were found in the inspected typing directory. `intern_type`, `intern_kind` and transaction provisional/commit ID allocation use unchecked usize-to-u32 casts. Transaction commit checks base length and collisions, but does not enforce a resource budget.
- `typing/environment.rs::RuntimeTypeEnvironmentRegistry`, `conformance_environment.rs::RuntimeConformanceEnvironmentRegistry` and `RuntimeExistentialEvidenceRegistry` retain append-only canonical entries. Arc-sharing removes duplicate owned payloads, not lifetime growth. Checked conversion panics on exhaustion; this is not a typed limit.
- `vm/gc.rs` (~214) roots all conformance/existential registry handles; discarded guest evidence can therefore keep method/route objects reachable. It does not establish an actual leak without retention measurements. Cache eviction alone does not free arena entries.
- `primitive/route_reflection.rs::structural_type_values` (~1869) clones the entire runtime overlay, clones it back into the VM, then clones TypingContextData and assigns the overlay to a guest context. Guest-context-local handles have distinct lifetime/authority requirements. This is a source-confirmed whole-context copying path; no measured allocation volume yet.
- `typing/context.rs::descriptor_cache` and registry type-constructor weak cache retain keys; stale entries are removed on lookup. Audit stale cardinality and pruning. Stable identity strings and cache payloads are variable-sized; entry counts do not bound memory.
- `runtime_conformance.rs::UnlimitedSpecializationControl` (~42, 408) allows unlimited receiver projection steps. Pair with query/work limits, but do not turn valid complex programs into arbitrary failures.

## Existing evidence

[Overlay transaction](../../logs/opt/2026-12-02-runtime-type-overlay-transactional-publication.md) verifies provisional IDs, deduplication and abandoned delta no-growth; [type environment sharing](../../logs/opt/2026-12-02-runtime-type-environment-share-interned-payloads.md); [evidence payload sharing](../../logs/opt/2026-12-02-runtime-evidence-share-interned-payloads.md) 2/2 focused tests. No retained-memory or release speedup claim.

## Implementation scope

- Inventory root graph: guest classifiers, type descriptors/contexts, data/variant specializations, frames/closures, conformance/existential slots, artifacts, caches and captured worlds. Specify base immutable storage versus dynamic graph, scratch, and guest lifetimes. Account for cross-context type handles.
- Make overlay/evidence/environment allocation fallible at guest-reachable resource boundaries. Preflight checked IDs, node/byte cost, capacity and nested transaction work; commit only after all reservations/validation succeed, or rollback. Do not partially publish provisional IDs or silently wrap. Distinguish resource errors from nonmatch.
- Account for actual payload and indexes (including variable-size identity strings and capacity); instrument live/peak nodes and bytes, cumulative allocation, cache occupancy and root retention. Define explicit configurable/testable policy for dynamic types and evidence, with low-limit fixtures.
- Remove structural reflection copies by sharing immutable prefixes or relocating only requested graph into a correctly owned guest context. Preserve independent context semantics; no raw handle sharing across unrelated arenas.
- Select bounded arenas for the initial milestone or safe reclamation if needed. Document limitations; bound retained roots, caches and stale weak entries. Never recycle IDs with live references. Use reachability-aware reclamation/generation handles only after root correctness is established.
- Meter genuinely dynamic receiver specialization (including template/proof work via existing budgets); propagate typed outcomes and avoid cache insertion on incomplete/failed work. Do not raise global semantic limits to mask repeated work.

## Acceptance

- Identical warm operations plateau for ten batches in type/environment/witness counts and live bytes. Novel-type/evidence and failed-transaction stress must either reclaim or return documented typed limits; no panic/wraparound/partial publication under low-limit fixture.
- Forced GC tests verify live reflective descriptors, classifier, closure, witness, captured method and context-local handles survive, while eligible stale cache roots are released. Check exact authority across contexts.
- Transaction rollback under resource failure preserves base lengths, interner, bytes and handle identities. No whole overlay copies on normal specialization; explicit reflection cost scales with requested graph rather than accumulated unrelated overlay.
- Quantify RSS, live metadata, native allocation churn and guest heap separately using opt.runtime.observability-and-performance-qualification. Do not claim Arc sharing halves total memory.

## Recommended design — bounded append-only first, explicit reachability before reclamation

### Resource ownership model

The near-term architecture should retain immutable base metadata for its admitted lifetime and use a managed dynamic arena with explicit budget. Introducing a moving/reclaiming type collector before enumerating roots is risky. A bounded append-only generation is an acceptable first milestone only if it accounts for all retained metadata, supports typed exhaustion, and never silently grows. Long-lived novel type workloads may still need reclamation; keep that as a documented follow-up if bounded policy is sufficient for initial packages.

| Storage | Owner / lifetime | Proposed policy |
|---|---|---|
| Base pool / shared type-value prefix | Admitted authority Arc | Immutable, count shared backing once |
| Dynamic types/kinds | Context/arena identity | Checked append, staged transactions, byte/node budgets |
| Type/conformance/existential envs | VM-owned arenas | Canonical payload sharing, checked limits; roots until eligible reclamation |
| Prepared/proof caches | Scoped VM authority | Bounded weight + entry count, evict without invalidating live IDs |
| Reflection descriptors | Guest heap + context | Weak cache, stale generation pruning; graph ownership explicit |
| Proof/import scratch | Query | Meter nested work, release on return/failure |
| Dispatch capture | Immutable world | Retain as long as actual captures exist, account shared rows |

### Fallible reservation and atomic publication

The existing RuntimeTypeOverlaySink returns RuntimeTypeRef directly, and type_transaction's base length is its only identity check. A detached delta could have the same length in a different arena; length alone is not ownership. Existing direct intern and transaction paths clone node payload into vector and interner, and unchecked casts can wrap. Extend incrementally, not by mechanically changing every call to unwrap a Result.

Introduce a metered sink or fallible sink contract and adapt guest-reachable callers first. A conceptual staged delta contains arena identity + base generation/length, type and kind additions, byte/slot reservation and provisional graph references. Validate against exact base and all referenced nodes; preflight checked_add, u32 representability, policy limit and fallible capacity reservation before publication. Commit must not fail halfway after exposing new handles; validate canonical collisions and remapping before mutating. If actual allocation errors cannot be recovered in a path, distinguish policy exhaustion (typed) from host allocator failure rather than claiming all OOM recoverable.

```text
begin operation (shared parent budget)
 → stage unique nodes, reserve logical bytes/IDs, validate references
 → reserve arena + interner capacity
 → validate exact base / canonical sequence
 → publish nodes + accounting + result handle together
failure → discard unpublished delta and release reservations
```

Nested projection/recipe operations must share parent budget, not independently commit a child whose parent later fails when contract requires atomicity. Existing direct interning may intentionally retain canonical nodes on failure; document and bound any such allowed retention rather than claiming global rollback. Use test-injected tiny limits to exercise overflow without allocating billions of nodes. Replace panic-at-checked-conversion paths for guest-controlled type/evidence creation; invariant violations remain internal errors, not user-facing nonmatch.

### Accounting and budget design

Maintain gauges for logical live/retained payload bytes, arena/interner capacity estimates and total committed nodes, and cumulative counters for allocated/committed/discarded bytes. Arc-sharing means counting one payload allocation plus two refs/index entries, not two payloads. Include boxed children, stable path/selector strings, nested slot arrays, keys and retained captures; define measurement limitations where allocator overhead is estimated. Record separate current/peak bytes for base, overlay, environments, evidence, caches and scratch; don't equate RSS with live bytes.

Use a per-VM limit plus per-operation work/depth/new allocation limits with explicit defaults and test overrides. Reuse existing QueryBudget/SpecializationControl rather than introducing unbounded internal traversals; charge relevant edges, relation pairs, node creation and nested work. A warm hit may still consume logical semantic budget if specification requires it; physical counters remain separate.

### Reflection ownership correction

route_reflection.rs::structural_type_values clones the overlay into VM and guest context. Preferred direction: shared immutable graph prefix + context-local append tail, analogous to semantic frozen store, so a guest context retains only reachable immutable base and its additions. Alternative: relocate the requested observation's complete graph to an isolated context with explicit memo/remapping, preserving cycles, kinds, type lambdas and static values. Choose by expected observation volume and required context semantics; the latter is simpler if graph is small and independent. Do not share numeric Overlay IDs without same arena lineage. Do not copy the entire descriptor weak cache into a new context. Preserve viewer/capability and context-local resolution.

### GC and lifetime proof

vm/gc.rs traces all evidence registry method/route handles. Before reclaiming, enumerate roots from frames, closures, objects, type descriptors, module/class metadata, existential wrappers, constructor evidence, caches and captured worlds; include native activations and temporary staged operations. Prove root traversal with forced collection between prepare and execute. Weak references must be validated against heap generation and pruned under bounded work; cache eviction must not invalidate live type/environment IDs. If later reclaiming arena slots, use generation-tagged handles or stable indirection; no free-list recycling of raw u32 IDs.

Delivery: first accounting and low-limit policy, then transactional migration, reflection ownership, forced GC/root stress and novel type workloads. Test repeated success, equivalent interning, abandoned transaction, stale/cross-arena delta, late allocation failure, nested failure, distinct contexts, cache eviction, guest exception behavior, and captured witness lifetime. Publish retained-byte distributions and actual growth slope for 10 repeated batches and bounded novel inputs. A successful small Arc pointer-sharing test is not memory qualification.


## 2026-12-03 architecture verification

**Verdict: CONFIRMED for resource governance; performance impact remains unmeasured.**

Recent Arc-sharing and overlay-transaction work is real and should remain credited. The arena/interner now shares immutable payloads, and abandoned type transactions no longer require a full-overlay rollback copy.

The retained-cardinality problem remains. `RuntimeTypeEnvironmentRegistry`, `RuntimeConformanceEnvironmentRegistry` and `RuntimeExistentialEvidenceRegistry` are append-only canonical arenas with no node/byte limit or reclamation policy. Their ID allocation uses `u32::try_from(...).expect(...)`, which turns exhaustion into a panic. `RuntimeTypingOverlay` is also append-only; type/kind IDs are produced with unchecked `as u32`, and the existing `bytes_used` field is not maintained by the interning path. Cache entry caps do not bound these canonical arenas.

Treat this as a resource-governance/correctness issue first. Establish accounting, checked reservation and typed exhaustion before considering reclamation. A retained-memory growth experiment is still required before assigning performance magnitude.

See `../audits/2026-12-03-architecture-verification/memory-and-resource-ownership.md`.

## Plan ownership

[Plan](../../plans/optimization/program/README.md) · [Ticket register](../../plans/optimization/program/tickets/README.md)

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
