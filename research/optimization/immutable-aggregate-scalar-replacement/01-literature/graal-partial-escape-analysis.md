# IASR-R006 — Graal partial escape analysis

Status: first implementation checkpoint. Pinned upstream snapshot [8644eaea776711e02bc319e81a9c4416495f2e80](https://github.com/oracle/graal/tree/8644eaea776711e02bc319e81a9c4416495f2e80), acquired 2026-12-08; not a numbered release. Per-file license headers (GPLv2 with Classpath exception for inspected compiler files) and [repository LICENSE](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/LICENSE) govern source. Algorithms below are original explanatory reconstructions. Telos live worktree feat/const-data HEAD 89fa9338f45d5be29527602568db8453853e3abb, not assumed clean.

Primary literature: [Stadler, Würthinger and Mössenböck, CGO 2014](https://research.jku.at/en/publications/partial-escape-analysis-and-scalar-replacement-for-java/), [author publication summary](https://labs.oracle.com/pls/apex/f?p=94065%3A10%3A3604903697731%3A4467), [Stadler thesis landing page](https://ssw.jku.at/Research/Papers/Stadler14PhD/). Publication summary reports up to 58.5% less allocated memory and up to 33% performance improvement in evaluated workloads. Historical reported maxima, not Telos predictions. Full thesis not audited.

Local Java installations: Homebrew OpenJDK 24.0.1 and two Java 17 builds on arm64. JVMCI options accepted by java -version, but this does not establish a Graal compiler provider or execute a Graal optimization. No Graal build, graph probe or pinned test run was performed.

## 1. Executive finding

Graal PEA tracks allocation identity and field state separately at each control-flow point. It replaces eligible allocations with virtual objects and handles loads/stores through their scalar entries. An unsupported use forces materialization before that use. At a merge, compatible virtual states can be joined field by field, but a mixture of virtual and materialized states often forces materialization on the remaining virtual predecessors. Thus PEA is path-sensitive, not a guarantee that all cold escapes can be isolated across arbitrary subsequent merges.

Telos's transparent immutable products allow a potentially simpler and stronger domain: retain leaves independently of whether a physical value has been constructed; cache the physical representation only when valid for the same semantic value version. Existing T0025 explicitly proposes this distinction. Do not import Graal's exclusive virtual/materialized state or its mutable Java object identity machinery wholesale.

## 2. Source inventory

| Source | Responsibility |
|---|---|
| [PartialEscapePhase](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapePhase.java) | Phase contract, scheduling, iterations |
| [EffectsClosure](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/EffectsClosure.java) | CFG traversal, deferred effects and loop convergence |
| [EffectsPhase](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/EffectsPhase.java) | Phase driver (downloaded, deeper audit pending) |
| [PartialEscapeClosure](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeClosure.java) | Allocation/use handling, materialization, merges, frame state |
| [PartialEscapeBlockState](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeBlockState.java) | Dense object state array, COW and commit construction |
| [ObjectState](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/ObjectState.java) | Virtual entries versus materialized value |
| [VirtualizerToolImpl](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/VirtualizerToolImpl.java) / [interface](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/nodes/spi/VirtualizerTool.java) | Node-specific virtualization and state updates |
| [GraphEffectList](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/GraphEffectList.java) | Deferred graph effects |
| [VirtualObjectNode](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/nodes/virtual/VirtualObjectNode.java) / [VirtualInstanceNode](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/nodes/virtual/VirtualInstanceNode.java) | Type, identity, field layout and materialization recipe |
| [CommitAllocationNode](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/nodes/virtual/CommitAllocationNode.java) / [AllocatedObjectNode](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/nodes/virtual/AllocatedObjectNode.java) | Commit representation and resulting references |
| [VirtualObjectState](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/nodes/virtual/VirtualObjectState.java) / [MaterializedObjectState](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/nodes/virtual/MaterializedObjectState.java) | Deoptimization state descriptions |
| [PartialEscapeAnalysisTest](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler.test/src/jdk/graal/compiler/core/test/ea/PartialEscapeAnalysisTest.java) | Graph assertions and materialization frequency |
| [PartialEscapeWithExceptionTest](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler.test/src/jdk/graal/compiler/core/test/ea/PartialEscapeWithExceptionTest.java) / [iteration tests](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler.test/src/jdk/graal/compiler/core/test/ea/PartialEscapeAnalysisIterationTest.java) | Additional regression sources |

Source cached under ignored .artifacts/graal-source/. Five central implementation files (Phase, Closure, BlockState, ObjectState, VirtualizerToolImpl) total 3066 lines. Core mechanisms traced; this is not a claim that every source line or lowerer was audited.

## 3. State and identity

[ObjectState](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/ObjectState.java#L48-L175) stores ValueNode[] entries, ValueNode materializedValue, LockState locks, ensureVirtualized, cached EscapeObjectState and copyOnWrite. Exactly one of entries and materializedValue is present. escape(materialized) clears entries and invalidates cached state. setEntry invalidates cached frame-state descriptor. cloneState copies entries but shares immutable lock-state chain and cached descriptor until invalidation. Equality compares entry arrays, locks and materialized value; do not assume every flag participates in equivalence.

[VirtualObjectNode](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/nodes/virtual/VirtualObjectNode.java#L45-L132) supplies logical type, objectId, entryCount/kinds, hasIdentity and getMaterializedRepresentation. VirtualInstanceNode resolves actual fields and returns an allocation representation. A virtual allocation is not the same as a nominal class type: multiple instances of identical type have different allocation identities.

[PartialEscapeBlockState](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeBlockState.java#L53-L173) indexes ObjectState[] by dense virtual object ID; null entries indicate absent/not currently reachable states. An array reference count enables copy-on-write at block forks. Individual states are also lazily copied before mutation. setEntry avoids copying when the exact value node is unchanged. [adoptAddObjectStates and equivalentTo](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeBlockState.java#L387-L442) allow identity fast paths and state comparison without unconditional deep copying.

Telos correspondence: existing ActiveVirtualProduct maps immutable product to leaf slots. Alias owner and value version must be distinguished from shape/type ID; equal shape is not necessarily equal value. For immutable leaves, branch-state copies may share stable descriptions and record only changed cache/availability metadata. Do not blindly copy a dense table per branch if sparse or persistent local facts are cheaper; measure actual candidate counts.

## 4. Phase and virtualization protocol

[PartialEscapePhase](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapePhase.java#L59-L183) operates on scheduled high-tier StructuredGraph before high-tier lowering. It can run iteratively, optionally combined with early read elimination, and resets object IDs for its closure. It skips analysis without virtualizable allocations when read elimination is off. The full EffectsPhase cleanup and default pipeline schedule remain follow-up topics.

Original call/transfer reconstruction:

```text
schedule graph
traverse CFG in reverse postorder with special loop handling
  process eligible allocation -> create virtual object and alias
  virtualizable node -> use virtualizer tool to read/write entries
  unsupported input -> ensure materialized before actual use
  state split -> attach reconstruction mappings
  merge -> reconcile virtual states / materialized references
collect graph effects
apply accepted effects in ordered traversal
cleanup/canonicalize, optionally repeat
```

[NewInstanceNode.virtualize](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/nodes/java/NewInstanceNode.java#L78-L95) checks runtime virtualization eligibility and excludes java.lang.ref.Reference subtypes (can escape at safepoint), creates VirtualInstanceNode with identity and default initial field values, creates state and replaces allocation with virtual alias. Constructors' subsequent stores/effects remain represented in graph; creation of a virtual state is not permission to omit constructor evaluation.

[VirtualizerToolImpl.createVirtualObject](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/VirtualizerToolImpl.java#L345-L369) resolves entry aliases, assigns object ID, adds state and virtual alias, records counter/log/effect. [replaceWithVirtual/replaceWithValue](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/VirtualizerToolImpl.java#L293-L313) enqueue node deletion/replacement and maintain aliases. [LoadFieldNode.virtualize](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/nodes/java/LoadFieldNode.java#L253-L269) resolves virtual receiver, looks up field index, obtains entry and checks stamp compatibility before replacing load. [StoreFieldNode.virtualize](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/nodes/java/StoreFieldNode.java#L115-L125) updates entry and deletes store when field is known.

[PartialEscapeClosure.processNode](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeClosure.java#L216-L338) avoids scheduled CallTargetNode materialization before actual invoke by processing call target at Invoke. It marks nodes with virtual inputs and invokes specialized virtualization handlers; remaining consumers undergo input handling. [processNodeInputs](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeClosure.java#L469-L493) resolves virtual aliases and forces materialization of unsupported inputs, then rewrites input to materialized value. Repeated demands on the same path do not allocate again because ensureMaterialized checks the state.

Telos should preserve this precise use boundary principle: do not materialize simply because an AST node is scheduled, a callable is selected or a future opaque use exists. Evaluate the original semantic constructor obligations at the original point; materialize physical storage at the first actual whole-value boundary where permitted.

## 5. Materialization and nested graphs

[PartialEscapeBlockState.materializeBefore](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeBlockState.java#L209-L290) accumulates allocated object placeholders, flattened entries, lock lists, ensureVirtual flags and other allocation representations. It queues an effect that inserts or extends a CommitAllocationNode immediately before the fixed demand point. A special insertion case handles a begin node immediately after a control split.

[materializeWithCommit](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeBlockState.java#L292-L343) obtains current entries, creates materialized representation and changes object state before traversing nested references. It reserves a contiguous region in the flattened values list for that object's fields; recursively materializes nested virtual entries, or uses their already materialized references. Marking state before recursion prevents repeated allocation of shared subobjects and allows cyclic reference descriptions. Strict lock ordering can force other virtual locked objects to materialize. The effect rewrites intra-commit allocated references to corresponding virtual object references in commit values.

[updateStatesForMaterialized](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeClosure.java#L690-L706) scans current virtual entries to replace references to the newly materialized object. This is necessary for mutable identity-bearing objects. It is a potentially expensive scan and should not be copied for immutable structural values if alias owner/version facts suffice.

[CommitAllocationNode](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/nodes/virtual/CommitAllocationNode.java#L120-L185) validates value count against summed entry counts, delegates lowering and can itself be virtualized in a later iteration. Actual native heap allocation/initialization/barrier lowering and deopt object reconstruction are not fully traced in this checkpoint.

Original reconstruction:

```text
materialize(id, state, before):
  if already materialized: return reference
  entries = current entries
  ref = create allocation placeholder
  state[id] = Materialized(ref)
  reserve commit fields
  for field in entries:
      if field refers to virtual object:
          field = materialize(field.id, state, before)
      record field in commit
  enqueue ordered commit effect
  return ref
```

Telos nested transparent products should use canonical emit_virtual_materialization and exact construction recipes, not raw ProductStorage writes. Nested cache ownership may belong to a subshape if an outer construction is unnecessary. Unlike Graal, no general cyclic mutable graph reconstruction is needed for the initial transparent-product scope; reference leaves remain ordinary managed values.

## 6. Merge behavior: the crucial limitation

[MergeProcessor.merge](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeClosure.java#L929-L1090) intersects object states present on all predecessors, reuses identical arrays or states where possible, and otherwise classifies each object across incoming edges.

| Incoming state | Graal behavior |
|---|---|
| All virtual, compatible locks/kinds | Merge fields with PHIs where differing |
| All same materialized reference | Reuse reference |
| Mixed virtual/materialized, or incompatible lock state | Materialize virtual predecessors and merge references |
| Incompatible field representations | Materialize incoming objects |
| Exception-state restriction | May force materialization at merge |
| Same virtual allocation across object PHI | Alias/eliminate redundant PHI |
| Different virtual allocations across PHI | Merge if types/entries/locks/identity conditions permit; otherwise materialize |

[mergeObjectStates](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeClosure.java#L1138-L1375) checks physical kind compatibility, including special two-slot and virtual byte-array handling. It creates scalar PHIs for differing entries, not every unchanged value. [mergeObjectEntry](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeClosure.java#L1376-L1412) can materialize virtual references to form object-valued PHIs. [processPhi](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeClosure.java#L1413-L1552) checks distinct allocations for same type/entry count/locks and either identity-free status or a restricted single-usage proof; self-reference with identity is rejected. Compatible inputs yield a new virtual object representing the PHI. Otherwise virtual predecessors are materialized and references substituted.

When materialization affects the merge state, the merge clears accumulated merge effects and retries against changed predecessor states. This is not a source-order walk or one global escape bit.

Important Telos example: construct Point before if; log on true branch; project after join. If the true path becomes materialized and the false path remains virtual, Graal's generic mixed-state rule may materialize false path at merge. Telos can potentially preserve immutable leaves after the true-branch construction, so both paths continue with identical leaf availability and no need to allocate on false path. This is a derived opportunity contingent on actual Telos transparent value semantics, not a description of Graal behavior.

## 7. Loops, deferred effects and compiler-cost bounds

[EffectsClosure.applyEffects](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/EffectsClosure.java#L154-L205) collects effects in traversal order; applies non-CFG effects before CFG-changing effects. This avoids committing changes while analysis is still revising earlier materialization/PHI choices. [processLoop](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/EffectsClosure.java#L366-L585) merges entry and backedges, iterates until state equivalence; limit of 10 iterations per attempt in the pinned code. Clears effects on retry. Nested-loop depth restrictions stop new virtualizations; overflow may restore saved outer-loop analysis state and rerun with MATERIALIZE_ALL. A first iteration-limit failure retries in materialize-all mode; a repeated failure raises GraalError. CompilationAlarm checks progress. Do not describe this as a universal ten-pass maximum or a proven global polynomial bound.

[PartialEscapeClosure.ensureMaterialized](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeClosure.java#L574-L606) enforces loop cutoff and may throw retryable bailout for ensureVirtualized state or an overflow exception, else materializes only virtual objects. [processLoopExit](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeClosure.java#L774-L837) has proxy/exception-state handling. Detailed proxy and killed-location cache logic remains outstanding.

Derived cost: dense state clone O(number of object IDs) when shared array modified; per-object clone O(entries); compatible merge costs proportional to common candidate states times predecessor count and entries, with extra retries/PHIs. Nested materialization recursively follows virtual references, while updateStatesForMaterialized scans all currently tracked virtual entries per newly materialized object. Loop iteration and nesting can multiply costs; actual profile needed. Telos should start with bounded per-product cache dominance/availability analysis, not full JIT graph traversal. Analyze, validate, then emit; maintain a conservative fallback if budget exceeded.

## 8. Deoptimization and runtime obligations

[processNodeWithState/addVirtualMappings](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/PartialEscapeClosure.java#L494-L543) obtains unique frame state when shared, collects virtual objects reachable from frame and lock state, includes referenced virtual objects, and attaches VirtualObjectState or MaterializedObjectState. [ObjectState.createEscapeObjectState](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler/src/jdk/graal/compiler/virtual/phases/ea/ObjectState.java#L128-L151) caches reconstruction descriptors and omits default-valued entries in virtual snapshots. Repeated iterations update existing mappings carefully rather than overwriting constructor-state snapshots blindly.

Graal must reconstruct interpreter state at deoptimization, including object identity, current fields and locks; materialization placement also respects exception state and lock order. Telos should not implement speculative deoptimization just for IASR. Instead preserve actual bytecode verification, GC roots and source/debug obligations at its existing runtime boundaries. If a later JIT requires deopt, virtual reconstruction becomes a separate contract. Do not assume a cached ObjRef in compiler metadata is a GC root. A root audit remains required.

## 9. Pinned regression evidence

[PartialEscapeAnalysisTest.testPartialEscapeAnalysis](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler.test/src/jdk/graal/compiler/core/test/ea/PartialEscapeAnalysisTest.java#L371-L405) clears state-after for structural testing, runs DCE/canonicalization, asserts no NewInstanceNode or NewArrayNode, then sums number of virtual objects in CommitAllocationNode and block-relative frequency multiplied by object count. Also checks specified invalid node classes with uses. These are static graph counts and estimated frequencies, not measured dynamic allocations.

| Fixture | Expected result |
|---|---|
| [test1Snippet](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler.test/src/jdk/graal/compiler/core/test/ea/PartialEscapeAnalysisTest.java#L80-L97) | One commit object; weighted materialization frequency 0.25; only one nested conditional returns object, others return field |
| [test2Snippet](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler.test/src/jdk/graal/compiler/core/test/ea/PartialEscapeAnalysisTest.java#L99-L116) | Three static commit objects, weighted frequency 1.5; nested reference graph and stores |
| [test3Snippet](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler.test/src/jdk/graal/compiler/core/test/ea/PartialEscapeAnalysisTest.java#L118-L135) | One commit object, weighted frequency 0.5; no used field load/store nodes |
| [testDeoptWithVirtualObjects](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler.test/src/jdk/graal/compiler/core/test/ea/PartialEscapeAnalysisTest.java#L274-L295) | Runtime test includes explicit deopt and verifies directive executed |
| [PartialEscapeWithExceptionTest](https://github.com/oracle/graal/blob/8644eaea776711e02bc319e81a9c4416495f2e80/compiler/src/jdk.graal.compiler.test/src/jdk/graal/compiler/core/test/ea/PartialEscapeWithExceptionTest.java) | Arraycopy/blackhole loop regression with loop peeling disabled |

testCache is annotated Ignore in this revision, so do not claim it passes or use its expected frequency as qualification. None of these tests ran in this session.

## 10. Telos T0025 cross-check

Read live docs/workflow/tasks/planned/opt.data.lazy-materialization.md. T0025 is PLANNED / NOT AUTHORIZED. It already describes the intended three representation states, alias-shared cache owner, four storage strategies, straight-line first slice, branch-local materialization, conservative post-join handling, loop zero-trip issue, represented components, exact type/equality/hash/reflection and GC root requirements. It cites TDR-0080 as semantic authority; the TDR and actual runtime equality/identity behavior were not re-audited in this checkpoint.

Therefore the following is a refinement of T0025, not a competing design or new task.

Separate facts:
- semantic shape and value version (not merely lexical binding or equal shape);
- leaf availability and liveness (including nested subshapes);
- materialized cache validity for the same version: absent, definite, or path-dependent;
- cache location and root/initialization proof.

Candidate state table:

| Incoming cache validity for same version | Join result |
|---|---|
| absent + absent | absent, keep compatible leaves |
| definite + definite | definite only if compatible destination/reference or valid transfer plan |
| absent + definite | path-dependent; keep leaves, no eager allocation just to normalize |
| any different value version | no reusable cache without proof; join new leaves separately |

For a later whole-value use after a mixed join, possible choices are one-shot reconstruction (may duplicate prior allocation), a guarded cache slot with explicit initialization flag, or a control-flow edge rewrite at a genuinely executed boundary. Do not use a magic nil sentinel unless verifier/representation proves it unambiguously denotes absence. Avoid unconditional cold-edge allocations and avoid reading uninitialized cache. The best strategy depends on use frequency, liveness and slot overhead.

Loop invariant product built outside loop: allocate only at first executed whole-value use; on zero-trip loop allocate nothing. Same-iteration product: invalidate cache on new semantic value publication, not necessarily on every source alias. Old aliases to prior immutable value must retain their own leaves/cache or force safe fallback. Constructor expressions/validation stay at original semantic point; materialization itself may still have error/resource accounting constraints. Confirm Telos's exact guarantees before sinking.

### Proposed implementation sequence within existing tickets

1. T0025 straight-line first use + dominance-proven reuse; canonical materialization and live leaves, no new runtime opcode by default.
2. Branch-local one-shot and same-branch reuse; no shared cache unless needed.
3. Integrate alias owner and version with T0145 reassignment and CFG join planning. Keep old aliases valid.
4. Add path-dependent cache only after attribution shows mixed joins/loops justify flag checks or edge splitting.
5. Evaluate nested subshape caching and selected callable result transport with T0026 and later ABI design.

No ticket edits or activation. Existing eight-leaf, 16-byte Value, scratch local overhead evidence from R004 makes profitability essential: extra cache/root slots, branches and dispatch can outweigh avoided construction for tiny products.

## 11. Qualification requirements

| Fixture | Required result (proposed gate) |
|---|---|
| Projection only | zero product constructions |
| Conditional opaque use, then projection | false path zero, true path one, subject to semantic eligibility |
| Two whole uses same path/version | one construction when reuse selected |
| Mixed join, later whole use | valid cache or canonical fallback; no uninitialized read; quantify duplicate allocation |
| Loop-invariant product, zero trips | zero constructions |
| Loop-invariant repeated boundary | at most one on executed-use path for selected caching |
| Reassigned product with old alias | old/new values correct, no stale cache |
| Nested subshape escape | only necessary subshape materialized if legal |
| Forced GC / exception / failed construction | valid roots, initialization and evaluation order |
| Identity-bearing/opaque representation | canonical fallback |

Count original candidate sites, optimized graph/bytecode sites, dynamically executed constructions, materialization reasons (unhandled consumer, merge, loop exit, fallback), cache hits/misses and actual allocations separately. Also measure cache checks, local/frame traffic, high-water mark, VM dispatch, elapsed time and compiler analysis cost. Graal's graph-weighted frequency test motivates static placement checks, but do not confuse those with runtime instrumentation.

## 12. Confidence and open work

EXTERNAL-CONFIRMED: exclusive virtual/materialized state, COW block states, deferred effects, use-site and merge materialization, loop bounds/fallback, frame-state mappings and checked-in regression assertions. SOURCE-CONFIRMED: T0025 already proposes persistent leaves/cache and staged control-flow strategies. DERIVED: immutable leaf/cache split can avoid some generic Graal mixed-state merge allocations; exact legality/profitability unqualified. No measurements, no pinned compiler run, no production change.

Remaining: Graal lowering of CommitAllocationNode, detailed deoptimization reconstruction and GC/lock semantics, loop proxy/cache implementation, exact default phase placement/options, identity and virtual array edge cases, pinned test execution if authorized. Telos TDR-0080/equality/GC/frame/constructor audit, materialization attribution and real baseline still required. Next R007: MLton representation analysis, followed by Lean/Koka reuse and comparative synthesis.
