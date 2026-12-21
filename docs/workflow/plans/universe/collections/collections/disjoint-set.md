# DisjointSet<T |= Hash> — proposed contract

Status: source reference draft; **not production-ready**. Depends on R006.
See [source](../source/universe/collection/disjoint_set.telos) and
[utility fixtures](../source/tests/list_map_utility_test.telos).

## Domain and public semantics

Mutable identity-bearing partition of admitted key-equivalence classes. Every
class owns one dense slot and retains its first admitted value. No removal,
iteration, or freeze/thaw in the initial API. Key equality and hashing are
exactly the retained Map evidence, not a second independent witness.

| Operation | Result |
| --- | --- |
| add(value) | Bool: new class admitted, false on duplicate |
| contains(value) | Bool |
| representative(value) | Option<T>: current root's retained value |
| componentSize(value) | Option<Int>: current root's cardinality |
| connected(a,b) | Option<Bool>: None if either absent |
| union(a,b) | Option<Bool>: None if absent, false if already connected, true on merge |
| size / componentCount | Int |

A representative is a member of the component, not a canonical permanent
identifier. Union by size chooses the larger root; ties favor the left operand's
root in this draft, but the API should not promise that particular tie outcome.
Compression changes the forest, not the abstract partition. No observable
mutation version is necessary until an iterator/view contract exists.

## Invariants

The three dense Lists have equal size n and the index contains n entries.
Every index value is one distinct slot in [0,n); all parent slots are valid.
Parent links form rooted forests, roots point to themselves, root size equals
the number of reachable members, and the sum of root sizes equals n.
Nonroot sizes are private stale data. Component count equals the number of roots.

## Admission transaction (required before promotion)

The reference add currently appends three dense entries before invoking
MutMap.insert. A throwing hash/equality callback leaves ghost entries; a
reentrant callback can corrupt the partition. Parser validation cannot detect
this. A second preliminary containsKey also repeats callbacks.

Preferred production direction: source algorithm plus generic transaction
mechanics, not a native union-find primitive.

1. Acquire a same-instance operation guard before any key callbacks. Reject
   reentrant access, including observations, during a staged mutation; ensure
   cleanup on every exit. Do not forbid unrelated DisjointSet access.
2. Preflight a single admitted map lookup/insertion under the retained key
   witness. A duplicate returns false with no dense-table changes. A prepared
   token must be tied to map identity, version and the exact evidence lineage.
3. Reserve space in all dense lists and precompute counts before publishing any
   state. Any catchable failure leaves the partition unchanged.
4. Commit the prepared map insertion and dense append operations without
   user callbacks or catchable allocation failure. No observer can see
   partially committed state. A stale token is discarded without mutation.
5. Publish component count and release the guard.

If a prepared-key mutation and no-fail reserved append cannot be expressed
using existing substrate, start with a correctness-only staged-copy baseline
that constructs a complete independent state and swaps a single private state
field on success. Label its O(n) admission cost; never claim near-constant
insertion until the generic transaction path is available. An alternative is
append-with-rollback only if rollback is provably callback-free, no-fail and
not observable through aliases. Do not attempt compensating hash removal.

Union must obtain both slots before changing links. Root search and compression
must not invoke arbitrary callbacks in the commit region; prove final or guarded
binding for internal dense operations (D032). Missing operands must not admit
new members. Callback side effects outside the collection are not rolled back.

## Cost and verification

With the prepared mutation seam and expected constant hash lookup, union by
size plus compression costs amortized O(alpha(n)) parent operations, excluding
user key callback cost. Storage O(n). A staged-copy fallback is explicitly
not this complexity class for add.

Use a small partition model (component labels) for deterministic randomized
add/union/query traces; include equal-but-distinct keys, collision families,
throwing hash and equality, same-instance reentry, failed reservation at every
stage, retained-world publication, object GC, and root changes after merging.
Check the forest invariants after every successful and rejected operation.
P19 must measure callback counts and dense operations separately.
