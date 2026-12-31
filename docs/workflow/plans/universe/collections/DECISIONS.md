# Decision ledger

This file distinguishes settled planning decisions from hypotheses. Normative language changes still require the appropriate specification process.

## Accepted planning decisions

### D001 — Telos-first algorithm ownership

**Decision:** search, insertion, split, merge, deletion, rebalancing, range navigation, iteration, and persistent path-copy policy live in Telos source unless a later measurement demonstrates that a reusable lower-level primitive is necessary.

**Reason:** this keeps collection policy inspectable, exercises Telos as a systems language, and prevents a collection-by-collection native-runtime accretion.

**Forbidden shortcut:** implement the finished collection as a thin wrapper around Rust `BTreeMap`.

### D002 — VM assistance must be collection-agnostic

Any VM/runtime addition must make sense independently of BTreeMap: fixed-capacity storage, sealing/freezing, bulk slot move/copy, efficient tracing, or verified indexed access are examples.

A `BTreeSplitNode` primitive or BTree-specific bytecode fails this test.

### D003 — persistent and mutable peers are separate semantic types

Target public families:

```telos
BTreeMap<K |= Ord, V>      // Value
MutBTreeMap<K |= Ord, V>   // Object
BTreeSet<T |= Ord>         // Value
MutBTreeSet<T |= Ord>      // Object
```

This follows the existing `Map`/`MutMap` and `Set`/`MutSet` semantic split.

### D004 — BTreeMap is sorted, not insertion ordered

Iteration order is ascending key order under the map's ordering evidence. It must not inherit hash Map's first-insertion encounter-order rules.

### D005 — start with an ordinary B-tree, not a B+ tree

The reference implementation stores key/value entries in tree nodes. B+ leaf-only values remain an experiment for range-heavy workloads.

Reason: conventional B-tree path copying is simpler, avoids persistent leaf-link complexity, and gives a clean reference implementation.

### D006 — fanout is an implementation parameter, not public type identity

Do not expose the B-tree degree in `BTreeMap<K,V>` unless later use cases demonstrate a semantic need. Tune node capacity behind the implementation boundary.

### D007 — no leaf links in the first persistent representation

Ordered iteration uses an explicit path stack. Persistent doubly/singly linked leaves make structural sharing and update repair substantially more expensive.

### D008 — the first optimization target is representation/dispatch cost, not algorithm replacement

Maintain one source algorithm. Improve its substrate and compiler lowering. If an optimized representation is introduced, preserve the reference path for differential verification.

### D009 — bulk construction deserves a separate fast path

Sorted input can build a tree substantially more efficiently than repeated insertion. The public API may expose a checked sorted-input constructor after the basic family is stable. Ordinary `Collect` remains valid for arbitrary input.

### D010 — Set reuses Map's tree machinery

`BTreeSet<T>` should not grow a second balancing algorithm. It should use a shared internal node/search kernel or a map-with-unit specialization whose representation overhead can be erased.

### D011 — existing `OrderedSet` keeps its meaning

`OrderedSet` is positional/reorderable. It is not renamed to or replaced by sorted BTreeSet.

### D012 — correctness-first mutable peer may wrap a persistent root

The first `MutBTreeMap` implementation may store one persistent `BTreeMap` value plus mutable identity/version state and replace that root after each successful update.

**Reason:** this closes mutable API, iterator invalidation, freeze/thaw, and failure-atomicity semantics without introducing mutable-node aliasing at the same time as the persistent tree.

In-place mutable nodes are a measured second-stage representation optimization, not a prerequisite for C04 correctness.

### D013 — initial internal node capacity is 31 keys

The implementation draft uses `MAX_KEYS = 31`, `MIN_KEYS = 15`, and a one-entry 32-key transient overflow builder.

This is a **benchmark starting point**, not public semantics or an ABI promise. C05 may change it.

### D014 — v1 node storage separates keys, values, and children

The source reference uses three dense stores rather than an array of entry products.

**Reason:** key search need not load values, child cardinality has a distinct invariant, and BTreeSet can later specialize away Unit payload storage.

Interleaved entries remain a C05 experiment.

### D015 — copy-freeze before consuming seal

The first bounded-to-immutable storage path copies the initialized prefix. Zero-copy sealing is deferred until alias/ownership invalidation has a proof-backed semantic mechanism.

Correctness and ordinary alias semantics outrank one allocation optimization.

### D016 — source drafts are executable design artifacts, not premature production files

Implementation-grade Telos/Rust drafts live under `source/` in this workspace until their owning checkpoint closes.

They must remain parser/rustfmt-valid, but their presence does not override unresolved C01/C02 semantics or authorize bypassing canonical package/runtime registration.

### D017 — existing collection hot paths are part of this program

The source-first collection program is not limited to new types. It should remove accidental representation/compiler costs in existing `List`, `IndexedDict`, `OrderedSet`, `RangeMap`, and text-builder paths when the improvement preserves their ratified semantics.

This prevents new collection infrastructure from becoming a parallel island while mature hot paths remain needlessly expensive.

### D018 — List mutation optimization must preserve the existing splice seam

Do not add native `prepend`, `insert`, `remove`, or `pop` selectors.

The accepted `rawReplaceSlice` seam remains the semantic primitive. Compiler scalarization may erase short-lived empty/one-element replacement Lists, and the existing runtime primitive may specialize those shapes internally.

This follows TDR-0017/TDR-0018/TDR-0075 instead of growing the primitive floor per hot verb.

### D019 — positional hash collections should repair indexes incrementally first

For `IndexedDict` and `OrderedSet`, the first performance correction is in-place Vec mutation plus incremental cached-position repair.

Do not redesign their public APIs or jump directly to an order-statistic tree until this lower-complexity representation fix is measured.

### D020 — Rope remains source-level text policy

Rope balancing, concatenation, slicing, edit policy, and leaf-retention decisions live in Telos source.

No Rope-specific heap object, rotation primitive, join opcode, or native tree algorithm is part of the initial architecture.

### D021 — runtime-sized persistent sequence does not replace static Vector

The existing `Vector<T,N>` keeps exact static extent as part of its type identity.

`PersistentVector<T>` is explicitly user-confirmed as a core Universe collection, despite acceptable overlap with Array and Vector. It may reuse C02 dense storage without erasing or weakening `Vector<T,N>` semantics. Array has fixed runtime extent and can materialize frozen from static evaluation; PersistentVector is justified by persistent structural editing, not merely immutability.

### D022 — no user-visible unchecked indexed access

Index-range proofs belong to the compiler/VM implementation, not to a new `unsafeAt`/`rawAtUnchecked` collection API.

Where source has already proven a canonical in-range index, the compiler may remove duplicate primitive normalization/bounds work or use one generic VM-private proven-index operation. If proof is unavailable or invalidated by aliasing/mutation, ordinary checked raw access remains.

### D024 — snapshot iteration remains until measured

`Bag`/`Bijection` key-snapshot iteration is allocation-heavy in theory but semantically simple and callback-safe.

Do not replace it preemptively. P14 must show material cost before introducing a generic persistent-hash traversal cursor. Collection-specific raw-next primitives are rejected.

### D025 — StringBuilder retains String chunks, not Dynamic chunks

Every `StringBuilder.append(Dynamic)` converts its operand to String before retention. The source representation should therefore store `List<String>` and make the internal `String.rawJoin` contract accept `List<String>`.

This narrows representation and enables specialization without changing callback order. Capacity remains a non-observable byte hint until a compiler/runtime StringBuildRegion consumes it.

### D026 — collection compiler optimizations use semantic identity

Short-List virtualization, concrete iterator specialization, and other collection fast paths must recognize canonical declarations/callables from semantic lowering (for example canonical Universe `List` identity), not class/selector spelling alone.

Unknown/dynamic/overridden sends fall back to ordinary dispatch. This is the collection analogue of existing product and sacred-inliner proof discipline.

### D027 — persistent-sequence mutable correctness peer precedes transient ownership optimization

`MutPersistentVector<T>` first wraps one persistent value plus mutation version, providing strong failure atomicity, O(1) correctness-mode freeze, and explicit semantic no-op rules.

Exclusive mutable trie nodes/zero-copy sealing are C05 representation optimizations and must preserve that established public behavior.

### D028 — iterator exhaustion is terminal independently of mutation policy

The canonical `Iter` contract requires sticky exhaustion: once `next` returns `None`, every later `next` on that iterator returns `None`.

This is independent of whether mutation before exhaustion is live, fail-fast, snapshot-based, or unspecified.

Current live/growable source cursors for `List`, `Buffer`, `IndexedDict`, `OrderedSet`, and `MutableBag` need an explicit terminal `_done` state because later growth can otherwise revive an exhausted iterator. Planning replacement drafts preserve each collection's pre-exhaustion mutation behavior and change only the terminal-exhaustion violation.

Compiler cursor scalarization must preserve the terminal state rather than copying a revivable source implementation literally.

### D029 — Empty/One List temporary virtualization does not erase a catchable allocation failure

The initial List splice virtualization recognizes only ordinary empty `List()` construction plus zero/one `rawPush` before one terminal `rawReplaceSlice` use.

The accepted VM error mapping puts host/global allocator exhaustion outside the guest Error plane: host OOM is fatal, not a catchable Telos allocation error. Ordinary `rawPush` uses normal Vec growth rather than the explicit `List.withCapacity` reservation API.

Therefore eliminating that short-lived List allocation does not remove a catchable `ResourceLimit` and Q16 is closed for this exact pattern.

This does **not** authorize replacing explicit `List.withCapacity` or other catchable reservation operations with virtual storage. Advisory compiler reservations remain best-effort and non-observable.

### D030 — runtime size facts produce advisory reserve hints, not public `withCapacity` calls

`List.withCapacity(n)` is a source-visible operation with an explicit reservation budget and catchable `ResourceLimit` behavior. An optimizer must not introduce that failure boundary merely because it knows or estimates a result size.

Collection/cardinality optimization instead uses best-effort internal reservation: attempt reserve under the existing backing policy and silently fall back to the ordinary unreserved List when the hint is rejected or cannot be reserved.

Source collection algorithms should likewise avoid `List.withCapacity(runtimeSize)` unless their own contract intentionally accepts that explicit reservation failure. Deque rebalance and RopeBuilder drafts therefore use ordinary Lists and leave exact counts as compiler hints.

StringBuilder `capacity`/`reserve` follow the same non-observable-hint principle; Q15 is closed by D025/D030.

### D031 — authoritative direct-versus-optional indexed access wins over legacy total-`at` implementation

The current `docs/spec/universe/collection` pages supersede older implementation plans, accepted-decision rationale, fixtures, and source behavior where they conflict.

For List/Array/Bytes, the accepted model separates strict/direct indexed access from optional lookup. Current source/runtime still retain parts of the older total-`at` convention where an out-of-range `rawAt` produces the kernel `None` singleton.

Production work must first reconcile source/tests to the accepted public API. The internal `rawAt` primitive may remain total initially as an implementation seam, but optimized public paths must preserve the accepted strict-versus-optional distinction.

Proven-index lowering is sequenced **after** this migration so it cannot make legacy behavior harder to remove.

### D032 — erasing an ordinary Method send requires semantic finality or a current-world exact-binding guard

Collection/compiler fast paths may not replace an ordinary live Method send merely because its current implementation is native/internal or because semantic analysis knows the receiver type.

An erased send is lawful only when either:

1. canonical semantic metadata proves the selected member final; or
2. the optimized path checks the current DispatchWorld binding at the original send boundary and falls back/materializes faithfully when that binding no longer matches the expected callable.

For virtual List splice temporaries, guards are staged independently at constructor, `rawPush`, and `rawReplaceSlice` boundaries so behavior publication between sends remains observable exactly where source would observe it.

The guard mechanism must be reusable beyond List specialization and should integrate with existing send-site/DispatchWorld lookup machinery rather than become a collection-specific opcode family.

### D033 — Public naming and role boundaries

New pairs use the bare name for the immutable Value and `Mut` for the
identity-bearing Object. A frozen snapshot need not promise fast persistent
edits. [The API guide](collections/api.md) enumerates both kinds. Existing
List, Array, Vector, MutableBag, Buffer, Bytes, IndexedDict and OrderedSet
keep their names and behavior. No literal, generic bound or prelude change
follows from introducing a family.

### D034 — Endpoints and construction

Queue restricts Deque to FIFO. Stack uses Chain for persistent links and
List for a writable tail. A persistent pop returns the item and remaining
value together. Collect consumes its source once and preserves the documented
traversal order, including top-first stacks. Empty operations use Option.
A full ring reports an error unless the caller selects an overwrite operation.

### D035 — Shared kernels and visibility

Both B-tree maps occupy one source module. The old mutable import re-exports
the writable declarations. Set peers project Unit-valued maps. Both heaps
use one comparison-parameterized kernel. MultiMap holds persistent groups.
Union-find stages the key index and appends one complete row. Keep storage,
ordering capabilities, heap entries and partition rows out of the facade.

### D036 — Preserve typed entries and chunk boundaries

Pair collectors keep an `Option<(key: K, value: V)>` step and unwrap it only
after checking presence. This preserves both labels across the generic
cursor boundary. Bulk collection never depends on a second traversal.
Vector construction uses a bounded chunk and the same full-tail promotion
operation as append. A completed chunk can be shared. The mutable builder
does not hand out writable storage.

## Decisions at runtime and language boundaries

The following choices govern this plan. The owning language and runtime
layers must establish their respective proofs before public promotion.

### R001 — Retain one ordering relation

Resolved in [COLL007.C1.P11](../../../../implementation/COLL007-universe-collections/COLL007.C1-foundations/COLL007.C1.P11-walkthrough.md).
The checked operator prototype retains both orientations. At acquisition its
block binds the lexical types, witnesses and an immutable dispatch world.
Each lineage may keep an older method table alive until its last holder
dies. Publication can proceed while those holders exist. New acquisitions
use the latest world. A user-defined key must continue to obey the laws
of `Ord`, including stability of the state that its comparison reads.

Capture the effective bilateral dispatch plan, trait evidence and immutable
world as one capability for each new ordered lineage. Preserve it through
edits, freeze and thaw. Use it for every boundary and priority comparison.
Unordered raises before publication. Resolve priority ties by serial alone.
[Runtime contract](architecture/implementation/ordered-evidence-runtime.md)
and [bilateral activation](architecture/implementation/frozen-bilateral.md)
own the implementation requirements. The source declaration cannot supply
missing runtime support.

### R002 — Copy initialized storage

Reuse `universe.collection.dense_storage`. No independent B-tree storage
class exists in the plan. Copy the initialized prefix, preserve exact type
arguments and trace only live values. An alias to a mutable builder stays
usable. Any consuming transfer requires a separate ownership contract.

### R003 — Cursor policy

Writable endpoints, rings, vector and sorted keyed peers invalidate an active
cursor after a successful observable edit. An empty removal, rejected push,
empty clear or identical tree/vector replacement leaves the version alone.
The first None ends all checks. A saved BitSet cursor copies normalized
words. MultiMap and StringPrefixMap cursors share their starting versions.
The snapshots keep reading old contents after the owner changes. Map views
supply a new owner cursor on each traversal. No implicit heap or
partition traversal is defined.

### R004 — Keep the contiguous Text contract

Rope exposes chunks and explicit flattening. Do not add Text conformance
until a streaming protocol and its consumers have a separate approved
migration. String and Substring retain the current view contract.

### R005 — Preserve live MutableBag traversal

Keep the accepted live occurrence policy until the first None. The staged
package uses the live repair. The versioned alternative under source remains
a historical experiment. Buffer and List keep their own iteration rules.

### R006 — Preserve the entire key relation

A stored hash, admitted domain and effective equality relation must stay
compatible through lookup and conversion. This includes numeric key rules.
Do not statically prehash, devirtualize user callbacks or cache final
digests without retained evidence or an equivalent publication guarantee.
[Hash evidence](architecture/implementation/hash-evidence-runtime.md)
records the runtime work. Mechanical allocation improvements must preserve
callback order, failures and reentry.

## Ratified structural observation dependency — 2026-12-01

COLL007.P10 and matching-completion C3 share the authoritative product
observation contract:

- [Decomposition and witness privacy](../../../../spec/lang/product/decomposition-and-reflection.md).
- [Exact-case logical slot authority](../../../../spec/lang/product/behavior.md).
- [Projected variant candidate sets](../../../../spec/lang/product/sums-and-variants.md).
- [Symbolic structural reflection](../../../../spec/lang/reflection/structural.md).

Reuse canonical structural identity and projection/specialization evidence in
the semantic checker, static evaluator, coverage presentation and runtime
lowering. Retain DataComponentId and VariantFieldId separately; a common
reference wrapper is permitted. No synthesized hidden getter, constructor
call, fabricated type or hidden-selector workaround is admissible.

The specification gate for nominal product syntax is closed. This does not
certify the compiler implementation, checked storage specialization, nested
Option representation, or PersistentVector promotion. Coordinate matching C3
rather than creating a competing parser/semantic pipeline.

## Experimental hypotheses

- H001: node capacities in the 15–31 key range will be a good initial VM tradeoff.
- H002: linear search wins for very small nodes; binary or hybrid search wins as comparison cost grows.
- H003: immutable sealed contiguous node storage materially outperforms chains of source objects.
- H004: devirtualizing proven final/frozen comparison evidence is more valuable than a bespoke node-search opcode.
- H005: product scalar replacement can remove temporary entry/tuple allocations in split and iterator code.
- H006: mutable-build-then-freeze is the best default `Collect` implementation for large persistent maps.

Every hypothesis must survive measurement.
