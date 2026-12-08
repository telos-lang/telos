# IASR-R001 — LLVM Scalar Replacement of Aggregates

**Status:** first source-audit checkpoint; core mechanism traced, deeper rewrite branches and executable qualification outstanding.  
**Access date:** 2026-12-08.  
**Upstream revision:** [57539418bae45e3c972e8f4f0a88577f807e8697](https://github.com/llvm/llvm-project/tree/57539418bae45e3c972e8f4f0a88577f807e8697). This is a deliberately fixed reference, not a claim to be the latest LLVM.  
**Telos correspondence:** local feat/const-data worktree, HEAD 89fa9338f45d5be29527602568db8453853e3abb, live working files (not asserted clean).  
**License:** LLVM Project, Apache-2.0 WITH LLVM-exception; [license](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/LICENSE.TXT). Small verbatim excerpts below are attributed to LLVM; other algorithms and examples are original explanatory reconstructions.

## 1. Executive findings

SROA is a function-local memory-to-value transformation, not a general heap escape analysis. It discovers statically analyzable uses of entry-block allocas, builds byte-interval slices, selects non-overlapping partitions respecting indivisible accesses, rewrites memory operations to suitable replacement storage, and promotes eligible replacement allocas into SSA. It repeats when rewriting or promotion exposes further opportunities. Its aim is not maximal fragmentation: bulk transfer regions may deliberately remain memory-backed.

This is a crucial distinction for Telos: the live compiler already represents transparent immutable products as compiler-owned frame leaves. LLVM provides an existence proof and engineering reference for extending that domain, not a justification to introduce another virtual-product system or byte-level alloca pass. The key research targets are constituent dataflow through reassignment, joins and calls; explicit materialization requirements; incremental worklists; and representation-aware profitability.

## 2. Source inventory and provenance

| Source | Role |
|---|---|
| [SROA.cpp](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp) | 5708 lines: pass, slices, partitions, rewrites, speculation, orchestration |
| [SROA.h](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/include/llvm/Transforms/Scalar/SROA.h) | Public pass contract and CFG option |
| [PromoteMemoryToRegister.cpp](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Utils/PromoteMemoryToRegister.cpp) | 1247 lines: promotability, fast paths, pruned SSA construction |
| [PromoteMemToReg.h](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/include/llvm/Transforms/Utils/PromoteMemToReg.h) | Promotion interface |
| [PassBuilderPipelines.cpp](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Passes/PassBuilderPipelines.cpp) | Pass ordering and repeated opportunities |
| [basictest.ll](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/test/Transforms/SROA/basictest.ll) | Regression expectations for splitting and promotion |
| [phi-and-select.ll](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/test/Transforms/SROA/phi-and-select.ll) | Pointer joins, speculation and CFG-sensitive behavior |

Downloaded these files and license directly from raw.githubusercontent.com at the pinned SHA. Local ignored cache: `.artifacts/llvm-source/llvm/`. SHA-256 of SROA.cpp: `fadffd11f87044dcf245c6503de247b1a3c212076f61dbcd1c44b63d5ee56404`; PromoteMemoryToRegister.cpp: `290a25ee333e51fb5c2b6bd42e9fc73734d88f9ef2ba1805ee96eec62ae12098`. The line anchors in this dossier refer to this revision only. No LLVM build or test execution was performed; the FileCheck expectations are source evidence, not newly measured results.

## 3. Architecture and interfaces

### 3.1 Public contract and analysis ownership

The [public header](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/include/llvm/Transforms/Scalar/SROA.h) exposes these exact declarations (verbatim LLVM, Apache-2.0 WITH LLVM-exception):

```cpp
enum class SROAOptions : bool { ModifyCFG, PreserveCFG };
```

```cpp
PreservedAnalyses run(Function &F, FunctionAnalysisManager &AM);
```

The constructor selects whether CFG mutations are permitted. [SROAPass::run](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L5632-L5646) acquires DominatorTreeAnalysis and AssumptionAnalysis, constructs a lazy DomTreeUpdater, invokes SROA::runSROA, then returns all analyses preserved if no change occurred. On mutation it preserves CFG analyses only if CFG was unchanged, and explicitly preserves the updated dominator tree. This is an important pass contract: CFG-preservation is a configurable constraint, not an assumption that SROA never changes control flow.

### 3.2 Call graph (original reconstruction)

```text
SROAPass::run
  SROA::runSROA
    seed entry-block allocas
    repeat:
      drain Worklist
        runOnAlloca
          remove dead allocas / reject unsupported shapes
          AggLoadStoreRewriter::rewrite
          AllocaSlices::AllocaSlices
            SliceBuilder::visitPtr
            collect and sort slices; reject aborted/escaped analysis
          clobber dead uses
          splitAlloca
            presplitLoadsAndStores
            AllocaSlices::partitions
            rewritePartition
              choose physical replacement type
              AllocaSliceRewriter::visit
              check PHI/select speculation
              enqueue promotion or refinement
          speculatePHINodeLoads
          rewriteSelectInstMemOps
        deleteDeadInstructions
        remove invalidated entries from worklists
      promoteAllocas
        PromoteMemToReg
          PromoteMem2Reg::run
      transfer PostPromotionWorklist into Worklist
```

Sources: [orchestration](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L5554-L5631), [runOnAlloca](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L5429-L5506), [splitAlloca](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L5205-L5298), [rewritePartition](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L4789-L4965).

### 3.3 Worklists and storage

| Member of SROA | Actual container | Role |
|---|---|---|
| Worklist | SmallSetVector<AllocaInst *, 16> | Ordered, deduplicated allocation candidates |
| DeadInsts | SmallVector<WeakVH, 8> | Batched deletion with weak handles |
| PostPromotionWorklist | SmallSetVector<AllocaInst *, 16> | Revisit candidates after promotion exposes opportunities |
| PromotableAllocas | std::vector<AllocaInst *> | Batch submitted to mem2reg |
| SpeculatablePHIs | SmallSetVector<PHINode *, 8> | Safety-checked pointer PHIs |
| SelectsToRewrite | SmallMapVector<SelectInst *, RewriteableMemOps, 8> | Selected memory-operation rewrites |

Source: [SROA class](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L170-L254). Inline-capacity containers favor small common cases and avoid duplicate pending items. Delayed deletion prevents dangling pointers during traversal. After deletion, references to dead allocas are explicitly removed from all relevant queues. A non-promotable partition is requeued only when replacement storage changed, rather than retrying an unchanged failed candidate indefinitely. This is a practical termination discipline, not a formal global complexity bound.

## 4. Analysis domain: from pointers to byte slices

### 4.1 Data definitions

[Slice](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L520-L584) stores the following exact private data members (verbatim LLVM):

```cpp
uint64_t BeginOffset = 0;
uint64_t EndOffset = 0;
PointerIntPair<Use *, 1, bool> UseAndIsSplittable;
```

The range is half-open [begin,end). A slice represents an operand use of the allocation, not a source-language field. Multiple loads/stores of the same region produce multiple slices. The packed bit indicates whether rewriting may split that particular operation across partitions; it is not a semantic mutability flag. A null Use pointer denotes a killed slice.

The comparator orders by increasing begin offset; for equal starts, unsplittable slices precede splittable slices; within that class larger end offsets precede smaller ones. Thus interval sweep sees constraining accesses first.

[AllocaSlices](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L591-L720) contains SmallVector<Slice,8>, a pointer to the instruction that caused escape/abort, and separate lists of dead instructions, droppable uses conditional on promotion, and dead operands. The last distinction matters for PHI/select inputs: an invalid operand can be eliminated without deleting the other valid inputs or the entire instruction. An aborted slice collection is not a complete description of the allocation and cannot authorize splitting.

[Partition](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L723-L788) is ephemeral: it carries begin/end offsets, iterators into the sorted slice vector, and SmallVector<Slice *,4> for splittable tails that started in an earlier partition. It is generated on demand rather than retained as a separate global graph.

### 4.2 Discovery algorithm

[SliceBuilder](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L1013-L1138) extends PtrUseVisitor. It starts from the alloca and follows relevant derived-pointer uses, tracking offset and access width using DataLayout. Its per-visit state includes allocation size, slice collection, memory-transfer map, PHI/select size cache, and deduplicated dead-instruction set.

| Use | Handling or conservative limitation |
|---|---|
| GEP/casts | Follow pointer derivation; dead unused instructions may be marked |
| Load/store | Require known offset and fixed access size; integer nonvolatile full-storage-width accesses can be marked splittable |
| Store of pointer itself | Escape and abort, rather than treat as a normal store into allocation |
| Memset/memtransfer | Dedicated visitors; memory-transfer identity and range constraints matter |
| PHI/select | Fold trivial selections; inspect reachable pointer uses; record unsplittable range using max access width if supported |
| Unknown user | Abort analysis |

The exact memory-intrinsic legality branches deserve further auditing ([visitors](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L1157-L1270)). PHI/select handling traverses downstream uses with a visited set; zero-index GEP and certain casts/joins are allowed, unsupported use chains abort. See [hasUnsafePHIOrSelectUse and visitPHINodeOrSelectInst](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L1274-L1388).

InsertUse skips zero-width or out-of-range starting accesses, clamps end to allocation size with overflow-aware arithmetic, and records dead operations separately. These rewrites depend on LLVM's poison/undefined-behavior rules; do not transfer them to Telos as permission to omit exceptions or observable initialization.

The constructor runs the visitor, stops if escape/abort is reported, removes killed slices and stable-sorts the rest ([constructor](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L1390-L1418)). This is a local proof domain based on discoverable pointer uses, not a whole-program points-to analysis.

## 5. Partitioning algorithm

[partition_iterator::advance](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L799-L966) is a forward interval sweep with reusable storage. It tracks the current partition, next slice iterator, end iterator and maximum end of active split tails.

Original pseudocode (explanatory, not copied source):

```text
advance(previous_partition):
    discard active tails ending at/before previous end
    retain splittable slices extending beyond previous end
    advance to next unconsumed slice

    if only active tails remain:
        yield trailing region
    else if continuing tails precede the next unsplittable slice:
        yield tail-only region up to the next slice
    else if first new slice is unsplittable:
        end = its end
        consume overlapping slices
        extend end only for unsplittable overlapping slices
    else:
        end = its end
        consume overlapping splittable slices and extend end
        truncate end at first intersecting unsplittable slice
    yield partition and overlapping tails
```

Illustrative interval case: unsplittable accesses [0,4) and [4,8), plus a splittable whole-width transfer [0,8), can be processed as two partitions. The transfer is rewritten across both via its tail. Conversely, an unsplittable [2,6) access overlapping those fields forces a combined span [0,8). This example describes the partition sweep in isolation; presplitting and later restrictions can change its actual inputs.

Before partitioning, [splitAlloca](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L5205-L5270) calls presplitLoadsAndStores. It also constrains splittable load/store boundaries: for allocations up to 1024 bytes, a SmallBitVector tracks boundaries inside accesses; for larger allocations only whole-alloca loads/stores retain splittability under this rule. It resorts slices if flags changed. This concrete threshold is a local compile-cost heuristic, not a Telos tuning recommendation.

### Cost model (derived, not measured)

Let U be visited pointer-use edges, S collected slices, P partitions, and T total overlapping tail visits. Slice storage is proportional to S, excluding visitor and rewrite state. Sorting is normally O(S log S) comparisons with stable-sort implementation caveats. The forward consumption of newly starting slices is O(S); repeated tail filtering/rewriting adds work proportional to tail incidences T, which may be large with overlapping ranges. The small-alloca boundary check costs the total byte-span scanned, bounded per slice by the 1024-byte threshold. Repeated refinement and promotion rounds, presplitting, IR expansion, dominance work and debug metadata handling contribute additional cost; do not assert a global linear bound.

For a Telos transparent product, canonical component paths can often substitute for byte intervals entirely. This removes overlap/endianness analysis from the local semantic transformation, provided no raw-layout observation is legal at that boundary.

## 6. Rewrite partitions and choose representation

[rewritePartition](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L4789-L4965) chooses a suitable storage type by considering a common use type, a subtype of the original allocation, the widest integer used, legal integer widths and finally a byte-array fallback. It checks whether integer widening or vector promotion is viable; a viable vector can replace the chosen storage type. It reuses the original alloca when the type and starting offset match, otherwise creates replacement storage with offset-compatible alignment, original address space and migrated debug location.

AllocaSliceRewriter receives the old/new allocations, interval, DataLayout, representation choices and PHI/select user sets. It rewrites both split tails and slices starting in the partition. The aggregate promotability flag is the conjunction of rewrite results, further constrained by safe PHI/select transformations. If immediately promotable, enqueue the new alloca; if speculation is required, enqueue safe operations and revisit; if not promotable but storage changed, revisit to expose refinements; otherwise stop. Speculative post-promotion candidates added on an unsuccessful attempt are rolled back.

Important: an alloca that is smaller or retyped is not necessarily eliminated. An integer/vector partition can reduce memory traffic while retaining physical storage. The actual transformation of individual loads/stores, bit insertion/extraction, endianness, metadata, memtransfer and volatile handling lives in [AllocaSliceRewriter](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L2607-L3662); these detailed branches remain the next depth-audit slice. [AggLoadStoreRewriter](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L3663-L4171) first decomposes suitable first-class aggregate accesses before slice formation. It is not the same stage as SSA promotion.

## 7. SSA promotion: the second half

### 7.1 Eligibility

[isAllocaPromotable](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Utils/PromoteMemoryToRegister.cpp#L65-L101) admits direct loads/stores matching allocated type and not volatile, rejects storing the address itself, and admits only restricted lifetime/droppable intrinsic and cast/GEP uses. Nonvolatile atomic loads/stores of the proven local alloca can be promoted under LLVM's local-memory assumptions. This does not imply arbitrary Telos atomics or shared memory are safe to remove.

### 7.2 Fast paths before global dataflow

[PromoteMem2Reg::run](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Utils/PromoteMemoryToRegister.cpp#L740-L870) batches allocas and computes read/write locations (AllocaInfo). It first removes ignorable intrinsic users, then deletes dead allocations, tries a single-store rewrite, and tries a single-basic-block promotion. Only the remaining candidates require general SSA construction.

This ordering is exceptionally relevant to Telos: solve local immutable projection with direct def-use substitution first, then pay for joins only where needed. Single assignment in an already value-oriented representation may need neither memory SSA nor dominance-frontier calculation.

### 7.3 General promotion

For a candidate with multiple reaching definitions:

1. Collect defining blocks (stores) and using blocks (loads).
2. Compute live-in blocks by walking predecessors backwards from uses. In a block with both a definition and use, check whether the first relevant access is a store (no incoming value needed) or load. Stop backwards traversal at definitions. Deduplicate visited blocks.
3. Compute the iterated dominance frontier of definitions, restricted to live-in blocks. This constructs pruned SSA, avoiding PHIs where the value is not live.
4. Sort PHI blocks by deterministic function numbering and queue one PHI per needed allocation/block.
5. Traverse CFG with incoming value vectors, initially LLVM undef. At each edge fill inserted PHI incoming entries; update current values to PHIs at block entry; replace loads with the current SSA value and update that value at stores. Visit blocks once for instruction rewrites while still recording incoming PHI edges.
6. Remove promoted memory instructions and allocas, simplify redundant PHIs and maintain debug records and applicable metadata/assumptions.

Sources: [live-in calculation](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Utils/PromoteMemoryToRegister.cpp#L998-L1065), [PHI queue and renamer](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Utils/PromoteMemoryToRegister.cpp#L1067-L1247), [promotion driver](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Utils/PromoteMemoryToRegister.cpp#L740-L997). The current implementation uses batched vectors and reverse lookup maps, not one independent whole-function rename traversal per alloca. Costs depend on candidate count, CFG edges, live-in sets and inserted PHIs; the general work should be avoided for trivial cases.

Telos must use its own definite-initialization and lifetime semantics. LLVM undef is not a valid blanket substitute for a missing Telos leaf.

## 8. Control flow and speculation

Pointer PHIs can prevent promotion because the memory address is selected before the load. SROA attempts to move loads to suitable predecessor edges and merge loaded values instead, after safety checks. A pointer select may be converted to a value select if both loads may execute safely; if not, ModifyCFG mode may introduce a branch and value merge to preserve conditional memory behavior. PreserveCFG mode must reject transformations requiring new CFG structure.

Source: [PHI safety and speculation](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L1529-L1699), [select safety/rewrites](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L1700-L1900), [partition promotion gating](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Transforms/Scalar/SROA.cpp#L4900-L4965).

Do not confuse these techniques with Graal-style path-sensitive heap virtual objects. SROA handles analyzable stack memory and pointer selection. Telos can potentially merge already-evaluated scalar fields at a value-level join without speculating field expressions, loads, exceptions or effects.

## 9. Worked examples and upstream regression evidence

### 9.1 Local immutable product

Original illustrative LLVM IR (not upstream test):

```llvm
define i64 @sum(i64 %x, i64 %y) {
entry:
  %p = alloca { i64, i64 }
  %px = getelementptr { i64, i64 }, ptr %p, i32 0, i32 0
  %py = getelementptr { i64, i64 }, ptr %p, i32 0, i32 1
  store i64 %x, ptr %px
  store i64 %y, ptr %py
  %a = load i64, ptr %px
  %b = load i64, ptr %py
  %r = add i64 %a, %b
  ret i64 %r
}
```

On a layout with adjacent eight-byte fields, the access slices form [0,8) and [8,16). After partition rewriting each field can be promoted by a trivial store/load forwarding path. Expected result (not executed):

```llvm
define i64 @sum(i64 %x, i64 %y) {
entry:
  %r = add i64 %x, %y
  ret i64 %r
}
```

One stack allocation, two GEPs, two stores and two loads disappear from this IR. This does not establish a count of retired machine instructions or heap allocations; register allocation may still introduce spills.

### 9.2 Actual regression cases

| Test (pinned source) | FileCheck expectation / lesson |
|---|---|
| [basictest @test0](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/test/Transforms/SROA/basictest.ll#L10-L38) | Lifetime markers and two simple local allocas disappear; arithmetic/bitcast remains |
| [basictest @test1](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/test/Transforms/SROA/basictest.ll#L40-L51) | Only the used field of a product is written/read; result becomes return constant zero |
| [basictest @test2](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/test/Transforms/SROA/basictest.ll#L53-L68) | Byte array carrying i64 across blocks becomes direct return of input |
| [phi-and-select @test1](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/test/Transforms/SROA/phi-and-select.ll#L6-L37) | Pointer PHI and load become scalar i32 PHI |
| [phi-and-select @test2](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/test/Transforms/SROA/phi-and-select.ll#L39-L60) | Pointer select and load become value select |
| [phi-and-select @volatile_select](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/test/Transforms/SROA/phi-and-select.ll#L813-L840) | PreserveCFG retains alloca; ModifyCFG branches and removes local alloca while retaining volatile external store |

These tests invoke both pass modes with FileCheck. They are checked-in expected behavior, not evidence that the tests were run in this session.

### 9.3 Pipeline position

[O1 function simplification](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Passes/PassBuilderPipelines.cpp#L403-L424) performs SROA early, then EarlyCSE, SimplifyCFG and InstCombine. [Post-unroll](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Passes/PassBuilderPipelines.cpp#L495-L515) reruns it before MemCpyOpt/SCCP. [Late unrolling/vectorization pipeline](https://github.com/llvm/llvm-project/blob/57539418bae45e3c972e8f4f0a88577f807e8697/llvm/lib/Passes/PassBuilderPipelines.cpp#L1240-L1260) uses PreserveCFG after variable offsets may have become constants, because cleanup passes are no longer available at that point. The optimization is exposed by other transformations and in turn exposes scalar optimization; repeated execution is intentional, not a universal requirement.

## 10. Telos correspondence — initial live source cross-check

The compiler already has LANG005 virtual-product infrastructure. The following observations were confirmed in the local working files, not inferred from ticket descriptions.

| Telos source | Observed implementation |
|---|---|
| telos-core/src/compiler/lib/product_opt.rs:29–90 | VirtualProductKind (Data, Tuple, Record, Variant); VirtualComponentPlan (scalar or nested product); VirtualShapePlan maps logical components to leaf offsets |
| product_opt.rs:139–205 | MaterializationReason; ProductOptimizationDecision; ProductUseSummary; ProductFunctionPlan; ActiveVirtualProduct |
| product_opt.rs:1001–1061 | Planner rejects mutable/reassigned/captured/global bindings, opaque expansion, excessive leaf counts, multiple or repeated deeper-loop whole uses; variant eligibility differs |
| product_opt.rs:1396–1417 | Scalar projection emits GetLocal(head_slot + leaf_offset); projection of a nested subshape materializes that subproduct |
| product_opt.rs:1420 onward | Data materialization loads or recursively materializes components in construction recipe argument order |
| telos-core/src/compiler/lib/expr.rs:1678–1680,2577–2580 | Expression lowering consumes active virtual products for projection and whole reads |

This is stronger than a generic proposal for local aggregate scalarization: Telos already has the relevant semantic leaf domain and lowering hooks. Do not introduce a competing analysis just to reproduce an LLVM pass.

### Existing work that must be reconciled

Read the opening sections of planned tickets under docs/workflow/tasks/planned:

| Ticket | Scope |
|---|---|
| T0145 opt.data.mutable-local-scalarization | Stable leaves for reassigned immutable-product bindings |
| T0026 opt.data.inlined-call-scalarization | Continuous representation through inlined callees and results |
| T0025 opt.data.lazy-materialization | Sink/cache materialization at whole-value boundaries |
| T0019 opt.data.materialization-attribution | Distinguish planning rejection and dynamic materialization |
| opt.data.materialized-nested-flattening | File identified; detailed audit outstanding |
| opt.runtime.typed-scalar-locals | File identified; detailed audit outstanding |

The first four ticket descriptions match mechanisms visible in the live product optimizer. Ticket status is planned/not authorized. No new implementation tickets are warranted by this checkpoint.

## 11. Transfer matrix and proposed implementation requirements

| LLVM mechanism | Telos transfer | Rationale |
|---|---|---|
| Byte-interval slice discovery | Adapt to canonical logical component path and exact product shape | Avoid reconstructing raw storage aliasing for semantically transparent values |
| Split overlapping byte accesses | Generally omit at semantic layer | Only needed at raw-layout/FFI/backend boundaries, if present |
| Partition type choice | Adapt to leaf physical representation facts | A leaf slot containing a generic Value is not equivalent to a native unboxed register |
| Single-store fast path | Reuse current immutable binding leaf substitution | Already partly present; verify no redundant whole-product construction |
| Pruned SSA / live-in PHIs | Adapt to loop-carried and join-specific leaf liveness | Needed for mutable lexical binding reassignment and multi-predecessor value flow; may be expressed via frame-slot writes rather than literal PHIs |
| Deduplicated worklists and progress checks | Adopt where iterative refinements actually needed | Keep compilation bounded; do not scan all bodies repeatedly |
| Conservative abort | Adopt explicit unsupported-use/materialization reason | Preserve semantic authority and avoid unsound optimization |
| Pointer PHI/select speculation | Adapt value-level joins only | Do not move observable effects into unexecuted paths |
| Debug and metadata migration | Adapt to source ranges and runtime/tooling contracts | Virtualization must not break diagnostics or debugger reconstruction |
| Pass repetition after exposing transformations | Adapt to exact inlining/rewrites | Prefer local invalidation and bounded work over unconditional global rescans |

Candidate progression, not ratified design: retain current virtual shape and active frame-slot domain; classify consumers by exact component path or actual whole-value demand; represent reassigned immutable products using stable leaf slots only when all reaching assignments are compatible; compute simultaneous updates safely (evaluate sources before overwriting dependent leaves); merge only needed leaves, preserving evaluation order and initialization; defer materialization to supported boundary with correct ownership and identity rules; invalidate cached materialization on redefinition. Unknown calls, capture, FFI, incompatible shapes and unsupported semantics retain the canonical fallback.

### Performance-parity requirements

Comparability requires measuring more than aggregate allocation. LLVM's optimized scalar IR still proceeds through native instruction selection and register allocation. Telos's current projection emits GetLocal, and its leaf slots may still carry generic runtime representations. Therefore even perfect materialization elimination does not imply native execution parity. Investigate typed scalar locals, stack dispatch, managed-value retain/release, callable ABI, frame traffic and backend lowering separately. A physical aggregate with bulk transfer may outperform excessive field splitting; preserve a profitability fallback.

For E001, compare baseline/treatment correctness, dynamically executed product constructions, materializations by reason, bytes allocated, frame/local operations, arithmetic/dispatch counts, compiler duration and artifact size. For E004/E006, add live leaf counts, CFG/state traffic, parallel assignment hazards, loop-time construction and register/frame pressure. Use existing materialization-attribution ticket before inventing a second recorder. Upstream opt examples should be run at the exact pinned revision or label version differences. Cross-language measurements must normalize observable semantics and optimization modes and separate VM overhead from allocation-elimination benefit.

## 12. Open work and confidence

EXTERNAL-CONFIRMED: the above structural algorithm, pass scheduling, fast-path ordering, data model, and cited regression expectations. SOURCE-CONFIRMED: the listed live Telos virtual-product interfaces and rejection conditions. DERIVED: cost model and candidate mappings. HYPOTHESIS: that extensions will attain comparable performance.

Remaining source depth: complete pointer visitor offset/escape rules; memory-intrinsic and overlapping-slice presplitting; integer/vector viability and detailed load/store rewrite; PHI/select safety/CFG edge cases and debug metadata; mem2reg fast-path implementation and unreachable CFG cleanup; broader regression corpus and actual LLVM test execution. No standalone opt was found on PATH or in checked Homebrew LLVM locations, and no LLVM build was attempted. No measured performance evidence exists.

Next research slice: GHC CPR and worker/wrapper at a pinned revision, with emphasis on product return analysis, worker result ABI, strictness and laziness differences, and implications for T0026. In parallel deepen current-state lifecycle and ticket audit. Do not ratify the Telos algorithm until these results and local materialization evidence are available.
