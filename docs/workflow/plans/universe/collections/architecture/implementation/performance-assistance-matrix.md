# Collection performance-assistance matrix

This matrix is the cross-cutting implementation map for language/compiler/VM assistance. It distinguishes semantic capabilities, compiler-private optimization, existing primitive specialization, and representation experiments.

| Mechanism | Layer | Primary consumers | Semantic risk | Gate / evidence |
| --- | --- | --- | --- | --- |
| Frozen bilateral capability | semantic lowering + VM | BTreeMap/Set, BinaryHeap, RangeMap, IntervalTree, sort/search algorithms | **high**: DispatchWorld, reflected fallback, private decline | R001 + C01 + P01/P11/P19 |
| Retained canonical Hash/KeyEq evidence | semantic lowering + VM | Map/Set/MutMap/MutSet and hash-keyed utilities | **high**: cached hashes vs DispatchWorld publication | R006 + P17/P18 |
| Runtime-sized immutable dense storage | heap/native mechanical | BTree, PersistentVector, possible immutable BitSet | **high**: aliasing, GC, nominal identity | C02 |
| Bounded mutable dense storage | heap/native mechanical | node builders, transient vectors | medium: capacity/failure atomicity | C02 |
| Copy-freeze | storage runtime | BTree/PVector mutable->persistent builders | medium: allocation/resource behavior | C02 |
| Final immutable getter projection | compiler | all source structures | low when finality proof canonical | existing compiler + disasm |
| Internal helper inlining | compiler | BTree, Rope, Heap, PVector, Deque | low under ordinary inliner rules | profile/disasm |
| Product scalar replacement | compiler | BTree helper results, Rope/PVector frames | medium: escape/control-flow | existing product_opt + P02/P09 |
| Concrete iterator devirtualization | compiler | List/Array/Vector/BTree/Rope/PVector | medium: dispatch/finality | P10 |
| Cursor scalar replacement | compiler | concrete nonescaping iterators | medium: mutation/version semantics | P10 |
| Exact/upper-bound iteration cardinality | compiler/private facts | Collect/toList, transforms, builders | low/medium: termination/mutable-source discipline | P15 |
| Exact/upper-bound builder reserve | compiler/private facts | List collect, text build, transforms | low | P10/P15/P07 |
| Iterate loop fusion | compiler | map/filter/collect chains | **high**: callback order/errors/termination | P10 + effect proof |
| Indexed-loop bounds elimination | compiler | List/Array/Vector/Buffer/BTree/PVector/Heap | medium: proof correctness | C05/P02/P09 |
| Proven indexed read | compiler / VM-private fallback | List/Array/Bytes/Vector/Slice/Buffer/FrozenStorage | medium: alias/length-proof validity | P12 |
| MutableBag mutation version | heap + existing-style internal bridge | MutableBag value/entries iterators | **semantic change**: current spec is live iteration | R005 + P13 |
| Allocation-free mutable hash bucket probe | existing primitive implementation | MutMap/MutSet/MutableBag/IndexedDict/OrderedSet | low/medium: reentrant structural lock invariant | P17 |
| Allocation-free persistent collision preflight | existing HAMT implementation | Map/Set and other persistent-hash users | low/medium: callback borrow/root safety | P17 |
| Persistent order leaf cursor | generic iterator mechanics | Map/Set first; Bag/Bijection if representation converges | low/medium: cached leaf GC + tombstones | P18 |
| Persistent keyed tombstone compaction | persistent representation | Map/Set churn workloads | medium: order/representative/evidence preservation | P18, measure before landing |
| Persistent-hash traversal cursor | generic native transient only if measured | Bag/Bijection, possibly Map/Set | medium: order/GC/callback boundary | D024 + P14/P18 |
| Fixed-power arithmetic strength reduction | compiler | PVector, bit structures | low if Int semantics identical | P09 |
| DispatchWorld exact-binding fast-path guard | compiler + VM/send-site metadata | any ordinary send erased by specialization | **high**: live behavior publication/fallback fidelity | D032 + staged publication tests |
| Virtual Empty/One List replacement | compiler + existing primitive | List prepend/insert/remove/pop | medium/high: escape + staged dispatch/evaluation-order proof | D029/D032 + P05 |
| Existing rawReplaceSlice shape fast path | primitive implementation | List | low/medium: self-splice, failure atomicity | P05 |
| Incremental PositionIndex repair | heap implementation | IndexedDict/OrderedSet | medium: commit atomicity/index correctness | P06 |
| StringBuildRegion | compiler/private | StringBuilder, interpolation, Rope flatten, renderers | **high**: toString callback order | P07 |
| Generic growable string-build buffer | VM/internal only if needed | String construction | medium/high: primitive-floor expansion | P07 escalation |
| Rope AVL source specialization | compiler | Rope | low/medium | P08 |
| PVector leaf-chunk iterator | source + compiler | PersistentVector | low | P09 |
| Stable-order interval algebra | source capability | RangeMap, IntervalTree | **high**: order-world consistency | C01 + P11 |
| BTreeSet Unit payload erasure | representation specialization | BTreeSet | medium: layout/debug parity | C05 |
| Tiny BTree flat representation | representation specialization | BTreeMap/Set | medium: crossover and iterator semantics | C05 after baseline |
| Leaf/internal BTree physical split | representation specialization | BTree | medium: GC/layout | C05 |
| Primitive-key unboxed lanes | representation specialization | BTree/PVector/BitSet | high: type/boxing semantics | late C05 |
| popcount / ctz Int lowering | language/runtime numeric primitive or intrinsic | BitSet and general numeric code | low if general and exact | measured BitSet |
| RingBuffer over Buffer | pure source + proven-index compiler | streaming/scheduler bounded queues | low: new-family semantics + sticky exhaustion | P19 |
| DisjointSet over MutMap/List | pure source + compiler | graph/compiler connectivity workloads | medium: R006 key evidence, indexed mutation | R006 + P19 |
| Static collection evaluation | static evaluator + artifact | lookup tables, BitSet, PVector, Rope/radix tables | high: materialization/evidence portability | after source runtime correctness |

## Categories

### Semantic capabilities

These change what lawful long-lived state means and require explicit ratification:

- frozen bilateral/stable order;
- Text/ContiguousText split;
- any consuming ownership/seal API.

### Compiler-private optimizations

These should normally require no new Telos-visible API:

- builder/list virtualization;
- devirtualization;
- scalar replacement;
- bounds/range facts;
- capacity propagation;
- loop fusion;
- string-build regions;
- arithmetic strength reduction.

### Existing primitive implementation specialization

These preserve the accepted selector/native floor:

- rawReplaceSlice Empty/One shapes;
- rawJoin implementation improvements;
- IndexedDict/OrderedSet internal index repair;
- bulk copy/move implementation tuning.

### New native surface

Highest burden. Only when current source/native floor cannot express the required semantics efficiently/safely:

- FrozenStorage/BoundedStorage if no existing representation can be generalized;
- possibly a generic internal build buffer after P07;
- generic persistent-hash traversal cursor if snapshots are measured problematic.

## Priority

Implement in roughly this order:

1. semantic soundness gates (R001/C01 and R006 key evidence);
2. reusable storage (C02);
3. source reference correctness;
4. low-risk compiler devirtualization/projection;
5. high-confidence accidental-cost fixes (List temp, PositionIndex);
6. iterator/builder specialization;
7. representation specializations;
8. advanced machine-specific tuning.

Do not start from the bottom of the table because it looks faster.

## Proof obligation

Every candidate optimization must document:

- which source behavior is the reference;
- which user callbacks may occur;
- callback count/order preservation;
- behavior-world/evidence authority;
- mutation/failure commit point;
- GC/aliasing implications;
- disabled/reference mode for differential testing;
- code-size/maintenance cost;
- measurement that justified it.
