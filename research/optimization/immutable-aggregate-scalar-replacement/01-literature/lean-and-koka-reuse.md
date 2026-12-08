# IASR-R008 — Lean and Koka reuse, ownership and functional-but-in-place execution

Status: initial implementation checkpoint. Pinned Lean [c424912319b52b861827f510a0299e9071272ebe](https://github.com/leanprover/lean4/tree/c424912319b52b861827f510a0299e9071272ebe), Koka [a73c1c107e6371bcc7afa1167e0c50a75bc1df40](https://github.com/koka-lang/koka/tree/a73c1c107e6371bcc7afa1167e0c50a75bc1df40), acquired 2026-12-08. Upstream HEAD snapshots, not numbered releases. Both repository licenses Apache-2.0 ([Lean](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/LICENSE), [Koka](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/LICENSE)); per-file notices apply. Explanatory algorithms below are original reconstructions. Telos feat/const-data HEAD 89fa9338f45d5be29527602568db8453853e3abb; worktree not assumed clean.

Primary literature: [Counting Immutable Beans, Ullrich/de Moura, IFL 2019](https://arxiv.org/abs/1908.05647); [Perceus, Reinking/Xie/de Moura/Leijen, PLDI 2021](https://doi.org/10.1145/3453483.3454032); [extended publication](https://www.microsoft.com/en-us/research/publication/perceus-garbage-free-reference-counting-with-reuse/). Literature establishes the RC/reuse model; formal proof derivations and benchmark reproduction not audited here. Perceus garbage-freedom claim is for cycle-free programs under its model.

Neither lean, lake nor koka was found on local PATH. No compiler installation, build, execution or runtime timing. Checked-in regression evidence only.

## 1. Executive finding and scope boundary

Scalar replacement eliminates a physical object. Reset/reuse retains an object representation but can avoid allocating a fresh object by repurposing dead storage, and selective reuse can avoid rewriting unchanged fields. Compiler-directed reference management eliminates needless dup/drop operations and can preserve dynamic uniqueness. These are complementary, not interchangeable.

Telos's live heap is tracing mark-sweep with Copy generational arena handles, not RC. A local last use cannot establish unique heap ownership. Importing dynamic RC uniqueness checks would require a different memory-management contract. Prefer local scalar replacement and direct representation transport first. Investigate static nonescape/unique ownership, compiler-private reusable storage, or a separately qualified ownership-aware subsystem only for unavoidable allocation hotspots. No runtime change proposed as IASR prerequisite.

## 2. Source inventory

| File | Responsibility |
|---|---|
| [Lean ResetReuse](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ResetReuse.lean) | Candidate placement and compatibility, 333 lines |
| [Lean ExpandResetReuse](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ExpandResetReuse.lean) | Hot/cold path expansion, selective stores, 385 lines |
| [Lean ExplicitRC](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ExplicitRC.lean) | Liveness and inc/dec insertion, 677 lines |
| [Lean InferBorrow](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/InferBorrow.lean) | Parameter borrow inference, 460 lines |
| [Lean PropagateBorrow](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/PropagateBorrow.lean) | Earlier ownedness facts; inventory only |
| [Lean Passes](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/Passes.lean), [EmitC](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/EmitC.lean) | Pass order, runtime lowering |
| [Lean lean.h](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/include/lean/lean.h), [object.cpp](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/runtime/object.cpp) | RC operations and runtime layout; selected APIs inspected |
| [Koka Parc](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/Parc.hs) | Precise automatic RC, 1035 lines |
| [Koka ParcReuse](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/ParcReuse.hs) | Reuse token analysis, 960 lines |
| [Koka ParcReuseSpec](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/ParcReuseSpec.hs) | Selective field reuse, 339 lines |
| [Koka FromCore](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/FromCore.hs), [Borrowed](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Core/Borrowed.hs) | C backend orchestration, borrowing annotations |
| [Koka kklib.h](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/kklib/include/kklib.h), [refcount.c](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/kklib/src/refcount.c) | Dynamic uniqueness, drop/reuse, allocation |
 
Seven central compiler files total 4189 lines. Downloaded source/test/license caches under ignored .artifacts/lean-source and .artifacts/koka-source. Traced subset, not exhaustive line coverage.

## 3. Lean: pass order and representation contract

[Passes.lean:144–155](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/Passes.lean#L144-L155) runs impure-phase pushProj, insertResetReuse, dead variable cleanup, case simplification, inferBorrow, explicitBoxing, explicitRc, expandResetReuse, coalesceRC, further projection movement. Reset insertion uses propagated ownedness before later full borrow inference. This separation permits RC insertion to understand reset/reuse as IR operations, then expand conditional code and coalesce redundant RC.

CtorInfo describes physical object fields and scalar storage. [mayReuse](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ResetReuse.lean#L70-L76) requires identical size, usize, ssize; strict pass also requires matching constructor-name prefix. Relaxed mode permits different constructor families with matching layouts. It is not enough to compare logical field count, semantic type or byte size alone.

The initial insertion is a heuristic; success at compile time means a candidate exists, not that every runtime call will reuse memory.

## 4. Lean reset placement: R, D, S

[ResetReuse.lean](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ResetReuse.lean#L18-L38) explicitly associates its implementation with three functions from Counting Immutable Beans.

R = Code.insertResetReuse [255–281](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ResetReuse.lean#L255-L281). Walk case alternatives, tracking scrutinees already encountered and propagated ownedness. Skip scalar constructors, borrowed scrutinees and already-found objects to avoid double reset. Process nested branches and join points. The second relaxed pass collects existing reset targets first. [Decl.insertResetReuse](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ResetReuse.lean#L307-L328) runs strict then relaxed.

D = locate dead region [188–247](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ResetReuse.lean#L188-L247). Traverse continuation backwards, returning changed code and whether x is live anywhere in region. At branches use liveness checks; descend where needed. A constructor storing x is treated conservatively as a likely nonreuse case. Owned-argument consumption prevents inserting a reset after that consumption. Other last uses permit searching the following dead region. Distinguish direct owned parameter use from borrow/other uses via [classifyUse](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ResetReuse.lean#L149-L179); unknown/indirect callable consumption is conservative. The source notes the paper's naive repeated suffix liveness test is quadratic; the backward traversal avoids that particular pattern. No global linear bound inferred (nested branches, candidate count, liveness queries and repeated S scans matter).

S = find compatible constructor in dead region [83–125](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ResetReuse.lean#L83-L125). Search the continuation, join points and case alternatives for a compatible allocation. Replace allocation with reuse token plus ctor info, tag-update flag and arguments. If any compatible replacement is found, insert reset before region; otherwise leave code unchanged. Mutually exclusive alternatives may use the same token, but a single execution must not consume it twice. The pass is run before inc/dec IR; unexpected already-expanded operations are unreachable.

Original reconstruction:
```text
for candidate deconstructed owned object x:
  find region after last nonconsuming use of x
  find compatible allocation on reachable continuation
  if found:
      token = reset(x, layout)
      replace selected constructor by reuse(token, new_layout, args)
  otherwise preserve original
```

Important: dead variable does not imply dead object. Reset attempts dynamic exclusivity, unlike static-only scalar replacement. The token represents allocation storage, not a valid old semantic value.

## 5. Borrow inference and explicit RC

[InferBorrow.infer](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/InferBorrow.lean#L266-L342) initializes parameter map, propagates ownedness and repeats over declaration set until modified=false. Parameter borrow flags change toward owned, with annotation and forced-reason handling. Known external signatures consulted when local map missing. [collectCode](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/InferBorrow.lean#L421-L456) propagates constraints through local join points, calls and tail-call preservation. Current comments restrict function TCO support to self-calls. Do not claim this pass is a worklist solver: inspected implementation rescans declarations until convergence.

[ExplicitRC VarInfo, LiveVars, DerivedValInfo](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ExplicitRC.lean#L51-L114) track possible/definite reference, persistence, constructor info, killable live variables versus borrowed ones and parents/children of derived values. [useVar/addDescendants](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ExplicitRC.lean#L291-L331) can mark descendants as borrowed if all required parents remain live. [addIncBeforeAux](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ExplicitRC.lean#L454-L478) counts consuming occurrences once per distinct argument: if live afterward, borrowed, or also passed in borrowed position, increment for all consuming uses; otherwise one consumption may transfer original ownership. Non-reference arguments bypass RC.

[LetDecl.explicitRc](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ExplicitRC.lean#L536-L578) handles constructor/reuse/partial applications, object projections, raw projections, full known calls, unknown closure calls and resets. It can convert certain array gets to borrowed variants. A dead result is dropped, but impure let evaluation is not simply erased. This is the same crucial distinction as R007 structural demand versus evaluation obligations.

Telos: retain derived-reference/root provenance and exact call contract; do not synthesize inc/dec for Copy Value. A borrowed view can remain valid only while an actual root or owner remains available. If using an optimized leaf slot instead of aggregate parent, root enumeration must trace that leaf. Static liveness is not itself GC root visibility.

## 6. Lean expansion and runtime exclusivity

[ExpandResetReuse](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ExpandResetReuse.lean#L203-L283) expands reuse into a join receiving either the old allocation or fresh allocation. [reset expansion](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/ExpandResetReuse.lean#L313-L370) creates isShared predicate and token join. Important nuance: [EmitC.emitIsShared](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/Lean/Compiler/LCNF/EmitC.lean#L692-L696) emits logical negation of lean_is_exclusive, not the separate lean_is_shared helper. [lean_is_exclusive](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/include/lean/lean.h#L792-L806) succeeds for single-threaded heap object with internal RC==1; non-single-threaded cases conservatively fail. Do not infer from name isShared that every nonshared object is reusable.

Reset fast path retains original storage; drops unread reference fields and can avoid previously inserted increments for projected fields kept alive by retained storage. Slow path increments required projections, decrements old owner, supplies erased/null token. Reuse fast path writes changed object fields and updates constructor tag if necessary; same-field scalar/unboxed sets recognized and skipped on reuse path. Slow path allocates and applies the stores needed on fresh storage. Remaining common stores can stay in continuation. Unconsumed reset token dec becomes del.

```text
if exclusive(old):
    release unused children
    token = old storage
else:
    preserve live projected children
    drop old reference
    token = absent

... original intervening computation ...

if token available:
    update changed fields and tag
    result = token
else:
    result = allocate new constructor
```

[lean_ctor_release](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/src/include/lean/lean.h#L907-L916) explicitly clears released field to scalar after dec, avoiding double decref if reuse fails on later path and old block is dropped. This is a concrete initialization invariant, not an optional cleanup. A reuse token must be consumed or disposed exactly once on each reachable path. Retagging cannot bypass canonical representation/scan invariants.

## 7. Koka Perceus: precise RC before reuse

[FromCore](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/FromCore.hs#L90-L100) orders parcCore (precise RC), parcReuseCore, then optional parcReuseSpecialize. Unlike Lean's reset insertion before explicit RC, Koka matches explicit drops to subsequent allocations. Do not merge the two pass orders.

[Parc](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/Parc.hs#L784-L803) maintains owned and live sets, shape info and borrowed parameter metadata. [useTName/useTNameBorrowed](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/Parc.hs#L557-L583) traverse liveness backward: consuming use requires dup if already live or borrowed; borrowed last use may require drop after the call if caller owns it. [parcBorrowApp/parcBorrowArg](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/Parc.hs#L192-L233) let-float borrowed and non-total owned arguments so cleanup follows call without reordering evaluation. Nonrefcounted values skip such operations.

[optimizeDupDrops/specializeDrop](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/Parc.hs#L319-L411) use shape/child relations to fuse alias dup/drop and build unique/shared alternatives. A unique parent can transfer ownership to children without dup/drop pairs; shared branch duplicates needed descendants and decrements parent. Unknown child layout, function/box/int and certain value types restrict specialization; some value-type dup/drop pairs cancel entirely when all child forms permit. Actual code uses makeDropSpecial as intermediate expression, which ParcReuse recognizes.

This is separate from general heap escape analysis. Precise drops increase runtime uniqueness by shortening owned reference lifetime, but only within the RC/effect model. Koka closure/handler lifetime details and cyclic graph handling are not fully audited.

## 8. Koka reuse-token dataflow

[ReuseState](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/ParcReuse.hs#L588-L609) contains Available = IntMap [ReuseInfo] keyed by allocation byte size, Deconstructed = map name -> optional pattern/byte size/scan fields, Reused set, fresh ID and lazy constructor state. ReuseInfo records token name and optional constructor pattern. This permits matching physical allocation size independently of constructor name.

[ruLet'](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/ParcReuse.hs#L201-L257) sees ordinary drop or specialized drop; creates candidate token using ruMakeAvailable only for known deconstructed layout and when reuse enabled. It returns a deferred function taking Reused: if token eventually used, rewrite drop into drop-reuse or uniqueness-dependent address reuse; otherwise retain ordinary drop. [ruLet](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/ParcReuse.hs#L176-L187) analyzes continuation, intersects available state with entry and emits token declarations only for chosen reuses. This avoids gratuitous uniqueness probes for unused donors.

[ruPattern](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/ParcReuse.hs#L304-L323) records shape using actual constructor representation, not merely instantiated semantic type; excludes box constructors from reuse. Unknown shape needs fixed datatype allocation size. [ruTryReuseCon](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/ParcReuse.hs#L335-L359) looks up compatible size, consumes first available token, marks it reused and produces alloc-at. A same-constructor preference helper is present but disabled; comment says picking can prevent reuse in FIP programs. Do not infer best-fit matching is implemented.

[ruBranches/ruGuard](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/ParcReuse.hs#L278-L334) isolate branch/guard state, intersect availability and union reused token sets; branches that do not consume a token needed elsewhere drop it. [setAvailableIntersect](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/ParcReuse.hs#L692-L699) intersects size buckets and token identities, not arbitrary same-size tokens. Lambda/guard test contexts use withNone. Lazy-constructor rules are distinct and not fully audited.

Original reconstruction:
```text
drop(x):
   if known allocation size and eligible donor:
       offer token to continuation
allocation(size):
   if available matching token:
       consume token once
       emit alloc_at(token,args)
after continuation:
   rewrite donor drop only if token consumed somewhere
join:
   retain only tokens available with same identity on all predecessors
   dispose unconsumed token on relevant paths
```

Compiler cost: candidate maps and set operations, repeated branch intersections and pattern traversals; actual map/list cost depends on bucket cardinality. No measured bound. Telos should begin with small region-local budgets and explicit single-consumption tracking, not copy lazy-constructor machinery or global ownership state.

## 9. Koka selective field reuse and runtime

[ParcReuseSpec.ruSpecialize](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/src/Backend/C/ParcReuseSpec.hs#L121-L194) recognizes constructor application with InfoReuse pattern. Match unchanged variables, dup of same variable, and same nullary constructor. Heuristic oldTagBenefit + matching fields >= 1 + ((1 + arity) div 4). If selected, float required dup and non-total expressions, emit conditional reuse-valid branch updating only nonmatching fields and tag as required, otherwise allocate fresh constructor. This is a specific upstream heuristic, not a proposed Telos numeric default. Non-total computation still executes in correct order. Details of C macro/tag/scan field variants remain further audit.

[kklib.h](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/kklib/include/kklib.h#L306-L309) encodes unique as refcount==0 (different convention from Lean). [kk_block_drop_reuse](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/kklib/include/kklib.h#L808-L818) decrements shared local counts and returns null; delegates unique or thread-shared cases to cold function. [kk_block_check_drop_reuse](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/kklib/src/refcount.c#L217-L236) unique case drops scanned children, resets header invalid and returns block; shared/sticky case uses normal drop and returns null. [kk_block_alloc_at](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/kklib/include/kklib.h#L628-L641) mallocs when null, otherwise reuses supplied block, reinitializes size/scan/cpath/tag metadata. Source includes TODO for usable size assertion, so correctness relies on compiler layout matching. [kk_reuse_drop](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/kklib/include/kklib.h#L914-L920) frees unused token.

Do not count reference count zero as ordinary dead object in Telos. Koka's RC encoding, thread sharing protocol and invalid header state are specific runtime contracts.

## 10. Live Telos source cross-check

| Source | Verified fact |
|---|---|
| telos-core/src/heap/mod.rs:124–142 | ObjRef is Copy index-plus-generation handle, not raw pointer; handle equality tests backing identity |
| heap/mod.rs:171–201 | Heap owns SlotMap plus secondary maps for exact runtime types, membership evidence and method table metadata; allocation latches pending GC |
| heap/mod.rs:747–759 | get_mut borrows arena object, not a uniqueness proof; stale handles rejected via generation |
| heap/mod.rs:864–951 | non-moving tracing mark-sweep, explicit worklist; roots enumerated by VM; cycles supported; no guest finalizers per comments; sweep retains corresponding metadata only for marked handles |
| heap/data.rs | DataObject carries RuntimeDataDescriptorId and ProductStorage |
| heap/trace.rs:631–645 | Data/ADT tracing consults layout value_slot_offsets, reconstructs Value from two raw words and traces references |
| value/repr.rs:68–75 (R004) | Value is 16-byte Copy, no implicit RC increment |

Heap::collect comments explicitly justify mark-sweep rather than RC for cycles, citing ADR-0050. Normative ADR/spec and full equality/identity behavior remain to be audited. GC marks reachability, not number of aliases. A unique root is not sufficient to prove no heap edges or other roots refer to donor. Rust mutable borrow of Heap prevents overlapping Rust borrows, not guest-language aliasing.

Potential hazards of in-place overwrite of a DataObject:
- Old aliases (including closures, fibers, collections, native state and cached values) might observe changed value.
- Reusing same ObjRef without generation update can violate identity or stale-handle and cache assumptions.
- SecondaryMap exact type/class roots and conformance/membership evidence may become stale.
- ProductLayoutRegistry scan offsets must match newly stored fields at every permitted safepoint.
- Partial initialization or constructor failure can publish invalid data; managed leaves need roots.
- Allocation/byte telemetry and resource-budget effects must remain correct.
- Structural equality and type identity must be preserved even if backing allocation identity is not observable for transparent data.

Separate three possible mechanisms:
A. Existing arena recycling after collection (already generation-safe).
B. Statically proven nonescaping, compiler-private storage reuse without exposing changed identity (future qualified work).
C. Dynamic ownership/uniqueness subsystem (separate runtime architecture project, not IASR). An added reference count on every Value operation risks defeating performance and requires cycle/sharing design. No recommendation to migrate GC to RC.

## 11. Regression evidence

- [Lean simple_reuse.lean](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/tests/elab/simple_reuse.lean): guard_msgs expects inferBorrow trace for borrowed Option argument; despite file name, not a direct allocation-reuse proof.
- [Lean reusebug.lean](https://github.com/leanprover/lean4/blob/c424912319b52b861827f510a0299e9071272ebe/tests/compile/reusebug.lean): recursive expression reassociation with repeated shared variable; expected output (1 + ((2 * x) + x)). Functional expectation only.
- [Koka reuse1.kk](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/test/parc/reuse1.kk): unzip list of pairs with two accumulating lists, potential constructor reuse. No checked-in result examined for this fixture.
- [Koka reuse-spec1.kk](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/test/parc/reuse-spec1.kk): tree balancing constructors, selective updates candidate.
- [Koka parc-closure-reuse.kk.out](https://github.com/koka-lang/koka/blob/a73c1c107e6371bcc7afa1167e0c50a75bc1df40/test/parc/parc-closure-reuse.kk.out): checked-in transformed Core explicitly drops closure f before constructing Pt instead of reusing it; captures determine actual closure storage size, not result type. This is a negative structural test expectation.

No regression execution, allocator traces or IR generated locally. See [reference audit](../05-experiments/lean-koka-reuse-reference-audit.md).

## 12. Telos transfer matrix and research priorities

| Mechanism | Telos application |
|---|---|
| Last-use backward traversal | Leaf liveness, scratch slot reuse, materialization cache retirement |
| Derived borrows | Root provenance and reference-containing leaf validity |
| Exact owned/borrowed call interface | Future representation/ownership contract; not implied by direct call selection |
| Compatible allocation layout | Canonical descriptor proof; never nominal type only |
| Single-use reuse token | Compiler-private resource ownership, path-valid initialization |
| Selective field writes | Parallel-copy and in-place update only when actual ownership permits |
| Unique/shared fallback | Only possible with legitimate dynamic exclusivity authority |
| Precise RC insertion | Not directly applicable to tracing heap |
| Allocation donor pool | Separate workload-driven investigation after IASR baseline |

Prioritize local virtual products, alias/subshape forwarding, demand-aware CFG, mutable binding scalarization, lazy materialization, exact inline transport and typed leaf/ABI work. Reuse virtual local slots through liveness/interference first rather than overwrite a materialized public product. For persistent collection nodes or list transformations, measure allocation pressure and actual sharing; future ownership proofs may unlock reuse when representations cannot be eliminated. Coordinate with collection fusion and closure elimination research, avoid a duplicated pass.

Candidate experiments (not run): statically nonescaping value versus shared alias, branch donor consumed/disposed, old alias after reassignment, cyclic reference graph, layout/metadata mismatch, forced collection during leaf use, constructor failure and exceptional exits. Compare canonical path with treatment; count physical allocations avoided, arena slots recycled, changed field stores, root/trace work, frame size, dispatch and runtime. Distinguish new object identity from recycled storage. No new tickets; existing IASR planned tickets remain untouched.

## 13. Confidence and next milestone

EXTERNAL-CONFIRMED: Lean R/D/S, strict/relaxed compatibility, borrow/RC insertion and expanded exclusivity path; Koka precise RC, size-indexed tokens, branch intersection and selective writes, selected runtime APIs. SOURCE-CONFIRMED: Telos Copy generational handles, mark-sweep and layout-driven tracing, secondary metadata maps. DERIVED: static ownership and compiler-private storage reuse are plausible complementary directions; no dynamic uniqueness proof established. No runtime measurements.

Outstanding: full formal literature proof, Lean PropagateBorrow, Koka lazy reuse and C macro lowering, concurrency/RC overflow details, pinned toolchain execution, full Telos semantics/GC/callable/frame audit and measured materialization baseline. Initial external M1 checkpoints now recorded for all eight studies; not exhaustive source completion and not performance qualification. Next: comparative synthesis, current-state source/ticket audit (M2), measurements (M3), then design ratification. Do not activate optimization implementation tickets without authorization.
