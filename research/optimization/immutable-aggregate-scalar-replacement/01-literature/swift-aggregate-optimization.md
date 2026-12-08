# IASR-R004 — Swift SIL aggregate optimization and ownership

**State:** first source-audit checkpoint; typed SROA, memory promotion, partial available-value reconstruction and ownership contracts traced.  
**Reference:** Swift 6.2.3 release, commit [484e622d1c0afcae5b12a31c090a74ad0901e44f](https://github.com/swiftlang/swift/tree/484e622d1c0afcae5b12a31c090a74ad0901e44f), accessed 2026-12-08.  
**License:** [Apache-2.0 with Runtime Library Exception](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/LICENSE.txt); source descriptions and original explanatory pseudocode; upstream regression cases linked, not copied wholesale.  
**Independent compiler probe:** Apple Swift 6.3.2 (swiftlang-6.3.2.1.108), arm64-apple-macosx26.0; distinct from pinned source. See [probe](../05-experiments/swift-aggregate-ir-probe.md).  
**Telos:** feat/const-data, HEAD 89fa9338f45d5be29527602568db8453853e3abb; live worktree, not assumed clean.

## 1. Executive findings

Swift demonstrates four separate mechanisms that should not be conflated: (1) a typed aggregate may already be an SSA value with no heap object, (2) logical fields of stack storage can be separated by typed SROA, (3) mem2reg eliminates eligible field storage with ownership-aware value flow, and (4) available-value dataflow can reconstruct only requested subelements and reject unsafe takes. A further simplifier cancels aggregate construction and projections. These are different mechanisms from general heap escape analysis.

The distinctive lesson for Telos is that **the lifetime and physical representation of each constituent must survive independently of the aggregate's physical existence**. Immutability is not sufficient to eliminate a managed reference's rooting, copy, consumption or destruction obligations. Swift's ARC and OSSA rules are not Telos's memory model; reproduce the necessary proof obligations using Telos's actual GC and Value semantics.

Swift also supplies a second alternative to GHC-style workers: where a concrete product's ordinary ABI already transports its constituent machine values, an out-of-line call need not allocate the aggregate at all. This is observed in our separate compiler probe, not a universal Swift ABI guarantee.

## 2. Pinned source inventory

| Source | Responsibility |
|---|---|
| [SILSROA.cpp](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILSROA.cpp) | Typed allocation splitting (408 lines) |
| [SILMem2Reg.cpp](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILMem2Reg.cpp) | Ownership-aware stack-to-SSA promotion (2315 lines) |
| [PredictableMemOpt.cpp](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Mandatory/PredictableMemOpt.cpp) | Logical subelement availability and dead allocation elimination (2521 lines) |
| [Ownership.md](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/docs/SIL/Ownership.md) | OSSA ownership, forwarding, lexical lifetimes and barriers |
| [SIL.md](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/docs/SIL/SIL.md) | SIL representation reference |
| [OwnershipUtils.h](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/include/swift/SIL/OwnershipUtils.h) | Ownership utilities (downloaded, deeper API audit pending) |
| [Projection.h](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/include/swift/SIL/Projection.h), [Projection.cpp](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SIL/Utils/Projection.cpp) | Typed projection utilities (downloaded, deeper audit pending) |
| [SimplifyInstruction.cpp](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Analysis/SimplifyInstruction.cpp) | Local constructor/projection cancellation |
| [PassPipeline.cpp](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/PassManager/PassPipeline.cpp) | Optimization ordering |
| [sroa_ossa.sil](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/test/SILOptimizer/sroa_ossa.sil) | SROA-specific ownership regression expectations |
| [mem2reg_ossa_nontrivial.sil](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/test/SILOptimizer/mem2reg_ossa_nontrivial.sil) | Nontrivial promotion regression expectations |
| [sroa_bbargs.sil](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/test/SILOptimizer/sroa_bbargs.sil) | Block-argument splitting cases (inventory only) |

Cached in ignored .artifacts/swift-source/. Source hashes: SILSROA.cpp `c22e25ad35bf194b9d718cd581cf8da493707e1255a481e8aa4843aeeff9957b`; SILMem2Reg.cpp `ec1671195d7bbe7d975f1064ceb67e7051c4f717c3d641c25a044c7ad4fa4277`; PredictableMemOpt.cpp `6d4b4d893f73b6c8c6f23cf8bece64062abde77f63cd9f4549da9871714eb060`. Pinned regression tests were read, not run; no pinned sil-opt built.

## 3. Representation domains: SIL values, addresses and ownership

Swift's SIL represents typed object values separately from addresses. A struct or tuple SSA instruction describes a typed aggregate, not intrinsically a heap allocation. An alloc_stack introduces addressable storage; a struct_element_addr or tuple_element_addr identifies a sublocation; struct_extract or tuple_extract projects a value; destructure_struct/tuple can decompose a whole aggregate with ownership forwarding. The backend can lower an aggregate SSA value into multiple machine operands without constructing an object.

This is an essential contrast with a generic heap-backed Telos DataObject. Comparing counts of Swift struct instructions and Telos heap constructors as though they represented the same operation would be invalid.

### 3.1 Ownership kinds and forwarding

[Ownership.md](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/docs/SIL/Ownership.md#L160-L190) defines these value-level categories:

| Kind | Contract |
|---|---|
| None | Trivial or otherwise outside OSSA value lifetime requirements, including addresses |
| Owned | Independent value, consumed exactly once along normal ownership-valid paths |
| Guaranteed | Borrowed/scoped value whose enclosing owner stays live until its scope ends |
| Unowned | Instantaneous validity; must copy before owned/guaranteed use |

The document also describes Any as the bottom of the ownership constraint lattice, not a normal concrete value ownership kind. Do not confuse that lattice with a product shape lattice.

Forwarding instructions derive result ownership from operand ownership. A transformation must preserve that relationship, not just copy an SSA identifier. [Forwarding rules](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/docs/SIL/Ownership.md#L386-L540) explain why an owned nontrivial struct cannot be partially consumed through struct_extract: the remainder would have no well-defined ownership. A consuming destructure yields each field as its own value, with unused nontrivial fields still requiring cleanup. Guaranteed extraction instead relies on the enclosing borrow scope; the field is not automatically a separately owned reference.

Original pseudocode, illustrative only:

```text
borrowed_projection(owner, field):
    borrow = begin_borrow(owner)
    field_value = project_guaranteed(borrow, field)
    use(field_value)
    end_borrow(borrow)

consuming_projection(owner, requested):
    fields = destructure_owned(owner)
    destroy every unneeded owned field
    return requested owned field
```

In Telos, Value is Copy (see section 10); do not interpret the above as permission to add Swift ARC operations. Instead establish which storage/roots keep each managed leaf alive, including across calls, safepoints, reassignment and errors. Verify actual finalization/weak reference/identity semantics before changing lifetime timing.

### 3.2 Lexical lifetime and deinit barriers

[Variable lifetimes](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/docs/SIL/Ownership.md#L743-L850) constrain destruction timing for named nontrivial values. Swift preserves lexical scope constraints and prevents destruction motion across relevant deinitialization barriers (synchronization, weak/unowned reads, pointer accesses). Inlining may introduce lexical borrow/move scopes to retain original argument lifetime guarantees. This is evidence that eliminating the wrapper of a value is not equivalent to eliminating its lifetime.

Telos should document whether observable lifetime barriers exist, whether references are GC roots or otherwise tracked, and whether removing a temporary changes root reachability at a collection point. Swift's specific barrier list is not a Telos language specification.

## 4. SIL SROA: typed allocation decomposition

### 4.1 Public and internal architecture

[createSROA/createEarlySROA](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILSROA.cpp#L379-L408) construct function transforms distinguished by whether semantic types may be split. The main driver [runSROAOnFunction](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILSROA.cpp#L335-L377) scans alloc_stack instructions accepted by shouldExpand, excludes String in early mode to preserve higher-level opportunities, and processes a LIFO worklist. Newly created field allocations are added for recursive refinement. On mutation the pass invalidates instruction analyses.

[SROAMemoryUseAnalyzer](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILSROA.cpp#L45-L73) holds the allocation, small vectors of aggregate loads, stores and field-address instructions, and either a TupleType or StructDecl. Its methods analyze, chopUpAlloca, createAgg, getEltNoForProjection and createAllocas divide legality, logical indexing and rewriting.

Unlike LLVM's byte intervals, this pass can exploit typed field identity. Tuple position is read directly; struct stored-property identity is mapped to its ordinal ([projection indexing](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILSROA.cpp#L77-L104)). The pass does not require arbitrary byte-range partitioning.

### 4.2 Legality and profitability

[analyze](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILSROA.cpp#L106-L192) rejects non-struct/non-tuple types and aggregates with unreferenceable storage. It walks direct non-debug uses:

| Direct use | Action |
|---|---|
| Store into allocation | Record; construction source supplies benefit |
| Store of address | Reject |
| Load from allocation | Record; extraction consumer supplies benefit |
| Struct/tuple element address | Record projection; benefit |
| Deallocation | Ignore during analysis |
| Unrecognized user | Reject |

The initial direct-use classifier does not recursively prove all derived field addresses nonescaping before splitting. Subsequent per-field processing and promotion can conservatively leave a captured field in memory. A projection is accepted for forwarding to the corresponding replacement allocation, not a proof that all descendants disappear.

A candidate without any recognized benefit remains intact. This avoids splitting whole-value store/load traffic into many field operations when no subsequent simplification is expected. The statistic NumChoppedAllocas increments on successful analysis before returning hasBenefit, so it should not be interpreted as an exact count of executed rewrites without checking the counter semantics.

### 4.3 Rewrite algorithm

[createAllocas](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILSROA.cpp#L194-L233) creates per-field stack storage using actual lowered types, preserving lexical and dynamic-lifetime flags; it attaches field-specific debug fragments. [chopUpAlloca](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILSROA.cpp#L235-L333) performs the transformation:

```text
new_storage = allocate each stored field in canonical order
enqueue new_storage for recursive decomposition
for aggregate load:
    load fields using original ownership qualifier
    build typed aggregate value for existing users
    replace old load
for aggregate store:
    destructure source with ownership-aware builder
    store each field using original store qualifier
    remove old store
for field address projection:
    forward to matching field allocation
for old deallocation:
    emit child deallocations in reverse order
for debug uses:
    generate field fragments
erase original allocation and replaced uses
```

A load may temporarily reconstruct a typed aggregate SSA value. This is not evidence of heap allocation and may cancel in a later pass. SROA itself does not guarantee all alloc_stack instructions are removed. It preserves ownership qualifiers through builder operations rather than replacing every store/load with generic copying.

### 4.4 Cost and pass placement

Derived cost: a function scan visits instructions once per invocation; splitting visits candidate direct uses and creates O(field_count) storage per split, and aggregate loads/stores expand to O(field_count) operations before cleanup. Recursive nesting, repeated stored-property ordinal lookup, expanded uses and downstream optimization can increase total work. No measured or universal linear bound established.

[Pipeline](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/PassManager/PassPipeline.cpp#L345-L365) runs aggregate lowering and SILCombine before EarlySROA, then mem2reg, DCE and further simplification. The main optimization sequence [420–458](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/PassManager/PassPipeline.cpp#L420-L458) runs copy forwarding before aggregate lowering, then EarlySROA or SROA, then Mem2Reg. CopyAddr opportunities must be consumed before expansion; retaining String as a semantic type early avoids damaging higher-level passes. [Post-inliner](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/PassManager/PassPipeline.cpp#L530-L550) reruns mem2reg and cleanup. Telos should similarly preserve constructor/type proofs through the high-level stages and schedule scalarization after relevant consumer exposure without indiscriminate rescans.

## 5. Ownership-aware memory-to-register promotion

### 5.1 Entry and eligibility

[SILMem2Reg::run](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILMem2Reg.cpp#L2289-L2315) obtains dominance, dead-end block, basic callee and nonlocal access analysis. The driver scans reachable blocks and collects stored owned and guaranteed values before promotion. On success it deletes delayed instructions, canonicalizes value lifetimes and updates guaranteed PHIs.

[isCaptured](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILMem2Reg.cpp#L507-L560) classifies supported load/address projection uses, stores into but not of storage, recursively checked store_borrow, deallocation/debug, end_borrow and loadable destroy_addr. Other users conservatively capture storage. [promoteAllocation](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILMem2Reg.cpp#L2187-L2240) rejects nontrivial dynamic-lifetime alloc_stack in OSSA, captured allocations and address-only types for SSA promotion; handles deletable write-only allocations without lexical lifetime obligation; tries a single-block sweep before general PHI placement.

### 5.2 Live value representation

[LiveValues](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILMem2Reg.cpp#L85-L205) explicitly distinguishes owned, guaranteed and trivial state. Owned state stores the stored value and lexical move; guaranteed state stores a value and possible lexical borrow; none state stores a value. StorageStateTracking separately tracks whether a storage location remains initialized/valid. A take may invalidate storage even though a historical SSA identifier still exists.

This is a critical design requirement: a leaf binding should not just contain a ValueSource. It may also need initialization/liveness and ownership/root state, at least in the verifier/analysis. The implementation need not introduce such metadata into every runtime slot if it can discharge those proofs statically.

### 5.3 Single-block algorithm

[removeSingleBlockAllocation](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILMem2Reg.cpp#L1941-L2050) uses a running optional storage state. A load reads the current replacement. A take ends lexical lifetime where appropriate and marks the storage invalid; an assigning store can destroy the previous owned value, then establishes the new value. Lexical stores may create a replacement lexical move; store_borrow follows separate rules. The original memory operations are removed. Empty types can have a special empty/undef value; this does not authorize reads of arbitrary uninitialized storage.

For a Telos reassigned product, evaluate the entire right-hand side with old leaves available, then publish the new leaf mapping. If updating in place, a parallel-copy plan is needed for swaps or expressions dependent on old values. On failure during field evaluation, avoid exposing a half-updated binding; keep original observable evaluation and cleanup behavior. This is a candidate Telos invariant, not a claim Swift implements Telos's exact assignment semantics.

### 5.4 Cross-block algorithm

[StackAllocationPromoter::run](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILMem2Reg.cpp#L1785-L1843) first prunes local loads/stores, leaving up to one of each per block and recording the last store. [promoteAllocationToPhi](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Transforms/SILMem2Reg.cpp#L1680-L1784) implements a dominator-tree bottom-up PHI placement approach referencing Sreedhar and Gao's POPL 1995 algorithm.

Original reconstruction:

```text
collect blocks with remaining stores / store_borrow
priority queue = definitions ordered by dominator-tree depth
while queue not empty:
    root = deepest pending definition
    walk dominated subtree
    inspect CFG edges not direct dominator-tree edges
    consider targets no deeper than root
    reject visited, outside allocation dominance or dead-after-dealloc targets
    enqueue new phi locations as further definitions
create block arguments
repair predecessor arguments and uses
prune unnecessary proactive phis; end lexical lifetimes
delete storage
complete required ownership lifetimes
```

This is not merely untyped LLVM mem2reg copied into SIL. The representation must support ownership-aware block arguments, lifetime completion (including enum cases), and cleanup. The detailed addBlockArguments/fixBranchesAndUses and borrowed-phi implementation remains a follow-up depth audit. No global complexity guarantee inferred from the cited algorithm; priority queue, dominance data, CFG visits, liveness fixups and per-allocation work matter.

## 6. Predictable memory optimization: constituent availability

This source supplies a closer analog to Telos's logical virtual-shape domain than byte-range LLVM SROA. It operates on memory locations and available values, not general path-sensitive heap virtualization.

### 6.1 Canonical flattened subelements

[getNumSubElements](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Mandatory/PredictableMemOpt.cpp#L93-L121) recursively counts leaves of tuples and fully referenceable structs; other types are single elements. An empty nontrivial struct is not silently treated as a zero-ownership value. [computeSubelement](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Mandatory/PredictableMemOpt.cpp#L156-L223) walks from a projected address to the root, adding leaf counts of preceding tuple/struct fields, through selected address/box/access/dependence instructions. An existential interior projection is unsupported by this path.

Example logical layout:

```text
Outer(Point(x,y), z)
  point.x -> 0
  point.y -> 1
  z       -> 2
```

The logical path→flattened index mapping corresponds closely to Telos VirtualShapePlan and leaf_offset. Cache/reuse canonical shape offsets where profitable instead of recomputing recursively at every hot use.

### 6.2 Available-value record

[AvailableValue](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Mandatory/PredictableMemOpt.cpp#L228-L300) stores SILValue, SubElementNumber and SmallSetVector<SILInstruction *,1> of insertion points. Identity equality compares value and subelement number; equal values can merge insertion points. The record is move-only. The insertion-point provenance supports ownership-correct reconstruction; two syntactically equal field types alone are not enough.

### 6.3 Demand-driven backward search

[computeAvailableElementValues / computeAvailableValuesFrom](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Mandatory/PredictableMemOpt.cpp#L1455-L1576) start with a bitset of demanded subelements at a use, a vector of results and conflict bits. Scan backwards only in blocks with local definitions/kills, process relevant writes, escapes and takes, and remove satisfied elements. Walk predecessor blocks for remaining demanded elements. A visited-block map tracks required bitsets; revisiting with incompatible requirements marks differences conflicting. Conflicting values are masked out rather than arbitrarily selecting one predecessor's definition. No available element means failure.

This is a demand query, not a universal forward fixed-point that creates PHIs for every leaf. Its advantage is focusing work on requested values. Its limitation is that disagreeing incoming values may lose availability rather than construct a general merge. Separate SSA join machinery is still needed. The full updateAvailableValues transfer and escape rules remain to be examined.

### 6.4 Selective reconstruction and ownership

[AvailableValueAggregator::canTake / aggregateValues](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Mandatory/PredictableMemOpt.cpp#L760-L880) distinguish complete available values, recursively reconstructed aggregates and missing leaves. A taking operation requires full availability; otherwise fail. An ordinary copy can use available components and load missing ones where valid. Fully available aggregate is reused before recursively rebuilding fields. If top-level result is guaranteed but requires an owned result, emit a copy and end relevant introducing borrows.

[OptimizeDeadAlloc::tryToRemoveDeadAllocation / canRemoveDeadAllocation](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Mandatory/PredictableMemOpt.cpp#L2004-L2075) check removal eligibility before committing, reject unsupported uses, check mark_dependence bases, takes and destroys, and track lifetime-fixup requirements. On failure, delete inserted instructions. This is a transferable analyze→prove→rewrite discipline; avoid partially changing Telos IR/bytecode state when optimization declines.

Derived cost: query complexity depends on predecessor traversal, instruction scans in definition/kill blocks, demanded-leaf bitsets, conflict tracking and ownership repair. Repeating queries independently can duplicate work. Do not blindly replace a cheap local Telos plan with this entire analysis; consider demand-driven subshape propagation only after identifying residual materialization sites.

## 7. Direct construction/projection cancellation

[InstSimplifier::visitTupleExtractInst and visitStructExtractInst](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/lib/SILOptimizer/Analysis/SimplifyInstruction.cpp#L146-L173) inspect operands through ownership instructions, find directly constructed tuple/struct values and return the matching field. The tuple visitor also has specialized overflow/truncation simplification. This is the minimal value-level scalar replacement rule, separate from stack storage promotion.

```text
project(construct(exact_type, [a,b]), field_b) -> b
```

The caller of this simplifier must preserve ownership and replace uses safely. A returned SILValue is not permission to erase every producer instruction, drop unused field evaluation or bypass constructor semantics. Telos already has lowering for direct virtual leaf projection; extending that mechanism to ephemeral and nested subproduct references may be cheaper than adding a generic new SROA pass.

## 8. Pinned regression expectations

| Case | Expected evidence |
|---|---|
| [sroa_ossa @dont_sroa_without_benefit](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/test/SILOptimizer/sroa_ossa.sil#L60-L76) | Whole store/load with no recognized benefit remains intact under SROA alone |
| [sroa_ossa @struct_with_obj_fields](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/test/SILOptimizer/sroa_ossa.sil#L458-L495) | Destructure owned aggregate into Obj fields, preserve load copy/take qualifiers and reverse deallocation |
| [sroa_ossa @captured_struct](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/test/SILOptimizer/sroa_ossa.sil#L383-L415) | Captured aggregate conservative case |
| [mem2reg @multiple_store_vals](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/test/SILOptimizer/mem2reg_ossa_nontrivial.sil#L101-L123) | No stack allocation; destroy old reference and new reference at required locations |
| [mem2reg @basic_block_with_loads_copy_and_take](https://github.com/swiftlang/swift/blob/484e622d1c0afcae5b12a31c090a74ad0901e44f/test/SILOptimizer/mem2reg_ossa_nontrivial.sil#L357-L378) | No stack allocation; redundant copy/destroy pair canonicalized while original destruction remains |

These FileCheck expectations use sil-opt with verification enabled. They are source-confirmed expected behavior, not execution results of this research session.

## 9. Independent local compiler probe

An original Swift fixture tests local and nested products, same-shape branch join, loop-carried reassignment, non-inlined producer, borrowed reference read, owned reference return and a non-inlined identity boundary. Compiled raw SILGen, -Onone SIL, -O SIL and -O LLVM IR with local Apple Swift 6.3.2.

| Case | Optimized observation |
|---|---|
| local, nested | Point/Outer construction and projection disappear; Int representation extracts/arithmetic remain |
| join | Only demanded Int field crosses join; other product field absent from executable value flow |
| loop | Loop header has three Builtin.Int64 arguments; no alloc_stack or Point construction |
| consume | SIL call still returns typed Point; lowered LLVM IR returns {i64,i64} |
| boundary | Typed Point constructed in SIL; LLVM call takes two i64 and returns two i64 without heap constructor |
| borrowedField | Direct immutable Ref.n address/load; no retain/release in function |
| ownedField | RefPair gone, one strong_retain in SIL / swift_retain call in LLVM IR for owned result |

The optimized LLVM compiler merged identical producer/identity implementations: consume may call opaque by symbol despite source calling produce. The call remains out-of-line in emitted IR. The Swift function named opaque is merely @inline(never), not equivalent to GHC's OPAQUE semantics.

Neither raw SIL alloc_stack counts nor struct instruction counts are heap allocation counts. The probe is full pipeline, not an isolated SROA attribution experiment, and no runtime timings were collected. See [probe evidence](../05-experiments/swift-aggregate-ir-probe.md).

## 10. Telos live source correspondence and newly established costs

| Source | Source-confirmed fact |
|---|---|
| telos-core/src/compiler/lib/product_opt.rs:17 | MAX_VIRTUAL_PRODUCT_LEAVES = 8 |
| product_opt.rs:1094–1120 | Virtual binding reserves contiguous local slots via ReserveScratchLocal; first carries source symbol, rest scratch symbols |
| product_opt.rs:1134 onward (tuple branch) | Compile arguments in source order, SetLocal then Pop for scalar leaf, recurse nested shapes |
| product_opt.rs:1396–1417 | Leaf projection emits GetLocal; nested subshape projection can rematerialize |
| telos-core/src/value/repr.rs:68–75 | Uniform 16-byte Value; repr(C), Clone + Copy, two u64 fields |
| telos-core/src/vm/dispatch.rs:4042–4079 | GetLocal computes stack index and copies Value onto operand stack; SetLocal copies top Value into target slot, without popping |
| dispatch.rs:4079 onward | ReserveScratchLocal clears relevant bilateral dispatch world, handles higher open upvalues and inserts nil into stack |
| telos-core/src/product/storage.rs:49–96 | ProductStorage holds layout ID and word storage; <=2 words inline, otherwise boxed word slice |

The Value copy is not itself a Rust ARC retain or drop. Do not equate Swift strong_retain/strong_release to Telos GetLocal/SetLocal. Trace heap tracing, root enumeration and safepoints before asserting whether materialization elimination changes managed-reference liveness. Value's 16 bytes describe representation size, not all CPU load/store traffic or actual physical register usage.

The difference is now concrete: an eligible two-leaf virtual product reserves two uniform Value slots (32 bytes of logical slot storage, excluding frame/stack capacity and temporaries); a corresponding Swift native pair can be represented by two 64-bit values. This does not imply every Telos product is twice as expensive or predict a throughput ratio. The VM bytecode operations, frame reservation, stack manipulation and dispatch still matter independently.

## 11. Transfer requirements and provisional architecture

| Swift concept | Telos applicability |
|---|---|
| Typed SROA field index | Already present in VirtualShapePlan; prefer logical paths over byte ranges |
| shouldExpand / benefit gate | Preserve leaf budget and explicit profitability checks; avoid expanding bulk whole-value traffic |
| Borrowed vs consumed decomposition | Transfer lifetime/root proof obligations, not Swift ARC syntax |
| Storage valid vs historical value | Required for mutable-binding, exceptional flow and simultaneous updates |
| Scalar block args | Same-shape CFG/loop leaf merges, lower to actual Telos slot or SSA representation |
| AvailableValue subelement + provenance | Demand-driven nested subshape propagation; distinguish available leaves from materialized value |
| Conflict masking | Safe fallback on incompatible incoming facts, do not select arbitrary predecessor |
| Whole take needs complete availability | Materialization requires canonical complete valid shape and live constituents |
| Ownership repair and verification | Preserve GC roots, scope, exceptional cleanup and semantic barriers under Telos rules |
| Debug fragments | Preserve source binding→leaf mapping where debugging requires it |
| ABI without heap object | Evaluate one-leaf and multi-leaf specialized result transport separately from local scalarization |

The immediate recommendation is to reuse LANG005, T0145 mutable local scalarization, CFG product joins, lazy materialization, alias propagation and T0026 exact-inline scalarization. Add no implementation ticket yet. Extend virtual references to subshapes without forcing materialization when the consumer needs only deeper leaves. For a reassignment, maintain old leaves until complete evaluation and use an explicit parallel-update plan; invalidate materialization cache with version change. The design must be reconciled with actual current compiler code, existing tickets and semantic failure behavior before ratification.

Potential physical performance improvements (not measured): eliminate redundant reserve/set/pop/get dispatch, use representation-specific scalar locals where proven, preserve GC roots for managed fields, and use direct result ABI for non-inlined calls. Typed local work already exists in planned tickets. Do not propose a second runtime representation system without auditing it.

## 12. Qualification plan and gaps

- Verify live Telos product construction/alias/scope paths, capture handling, GC/root scanning, upvalues and exceptional exits. Confirm actual ownership obligations and whether leaf/root lifetime is externally observable.
- Isolate local, nested, same-shape joins and loop reassignment with baseline/treatment; count dynamically executed Data/tuple/record constructors and leaf slot reserve/get/set/pop operations separately.
- Add managed-reference cases: borrowed/read-only projection, returned reference, overwritten reference leaf, unused field with observable evaluation, branch and failure paths, collection during live leaf use. Differentially verify actual Telos semantics.
- Deepen Swift input/output ABI and resilient/address-only type restrictions, ownership-aware simplification callsites, PredictableMemOpt transfer functions, SSA repair and upstream test suite.
- Compare Swift probe native assembly only under equivalent semantics/hardware and optimization settings; a native-vs-VM result is not an IASR-only speedup.

**Confidence:** upstream source mechanism and cited test expectations confirmed; local compiler IR observations independently verified at a different Swift version; Telos slot representation and listed operations source-confirmed; architectural mappings derived and provisional. No runtime measurements, production change, or performance parity conclusion.

**Next:** IASR-R005 OCaml Flambda/Flambda2 unboxing and representation specialization, then Graal path-sensitive virtual objects. In parallel complete Telos lifecycle/GC/callable audit before implementation design.
