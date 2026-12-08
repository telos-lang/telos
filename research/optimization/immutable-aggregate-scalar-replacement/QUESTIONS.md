# Research questions

1. Where does Telos first require physical aggregate materialization, and what semantic/representation facts are still available?
2. How do LLVM, GHC, Swift, OCaml and Graal actually identify and rewrite eligible aggregates? Which exact IR nodes, interfaces and analysis algorithms implement this?
3. Which operations require materialization, and can eligible uses be handled locally without global escape analysis?
4. How do nested values, joins, loops, effects, exceptional exits and managed references affect correctness?
5. What source-confirmed existing Telos optimizations and tickets overlap? Which owner layer should implement the transformation?
6. What costs remain in the upstream implementations and in Telos, and what changes are necessary to reach comparable measured performance?
7. How can analysis, code growth and incremental compiler overhead be bounded?

## R001 follow-up questions

- Which existing virtual-product restrictions are essential for semantic correctness versus merely conservative profitability?
- How do live Telos branch joins, mutable bindings and inlined-call scopes carry leaf slots and ownership? Can existing lowering handle simultaneous leaf assignments without clobbering inputs?
- What are the actual physical representations and runtime costs of leaf GetLocal operations? Does typed-scalar-locals work remove those costs?
- What materialization reasons dominate real workloads, after distinguishing planning rejection from dynamic materialization?
- Which LLVM rewrite branches and regression cases need deeper investigation? See R001 section 12.

## R002/R003 follow-up

- How does Telos represent callable result shape/provenance and normal return paths today? Which owning layer can publish representation summaries without duplicating formal semantic authority?
- Can existing selected direct invoke and frame conventions transport one or multiple leaf results without a generic tuple Value? What are the verifier, GC/ownership, exceptional-exit and separate-compilation constraints?
- How should constructed versus forwarded product results and incompatible branch returns be distinguished? What compiler-cost and code-size budgets bound summary/SCC processing and workers?
- Can a general-entry adapter and specialized internal entry reuse T0026's virtual-value domain while preserving canonical callable identity?
- What does GHC's STG/Cmm/native return ABI do with transit values, and how much of the reference performance is backend-specific?

## R004 follow-up

- Which Telos roots retain managed virtual leaves across calls, GC safepoints, scope exits and scratch-slot changes? What are observable destruction/identity semantics?
- Can reserve/set/pop/get operations be reduced for virtual products with proven physical leaf types, while preserving open upvalue and bilateral dispatch state?
- How should reassignment publish simultaneous leaf updates without exposing partial changes or clobbering old inputs on errors?
- Can nested subshape references remain virtual through projection/alias/inline consumers rather than materializing a subproduct?
- Where does Telos require a universal Value result ABI, and which exact calls can use an independent leaf transport?

## R005 follow-up

- Can Telos express per-predecessor leaf transfers and demand-aware joins within existing lowering without a new full SSA representation?
- Which leaf recipes require extra VM instructions/scratch reservations, and when do they outweigh allocation savings?
- How can loop entry/backedges guarantee stable initialized shapes, simultaneous updates and GC-root safety?
- What is the minimum valid physical ABI change for exact non-inlined calls?
- How do Flambda2 recursive replay, inactive variant lane proofs and Reaper code rewrites work in detail?

## R006 follow-up

- Can Telos retain immutable leaf availability across opaque calls while proving backing identity is unobservable and preserving represented-component semantics?
- Which value-version/alias-owner relation prevents stale caches after reassignment, including old aliases?
- What cache slot and initialization proof is sufficient at mixed joins and zero-trip loops? Is guarded caching profitable versus one-shot reconstruction?
- Are cache and leaf roots inside the traced frame window at all safepoints, including exceptional exits?
- Which constructor validation/evaluation or allocation resource effects constrain sinking? What telemetry distinguishes merge-induced, unsupported-use and loop materialization?

## R007 follow-up

- Can existing Telos product planning express monotone origin and demand constraints without a separate global analysis?
- Which callable/constructor/exception edges can be proven closed under a specialized representation contract in separate compilation?
- Where do semantic identity, physical layout and GC descriptors currently have canonical owners?
- Can physically compatible generic instantiations share representation-specialized entries without erasing semantic obligations?
- Which workloads actually justify deep collection flattening, and what compile-memory/code-growth budgets should bound it?

## R008 follow-up

- Which Telos compiler-private leaf slots can be recycled using liveness/interference proofs without changing any heap object identity?
- What static ownership/nonescape proof would establish no guest-visible aliases, including suspended fibers, native roots, cached metadata and captured values?
- What exact semantic constraints apply to backing identity, equality, constructor validation, allocation budgets and generation-safe reuse?
- Can future persistent-collection optimizations exploit proven unique internal nodes independently of a general reference-counting runtime?
- How should layout/metadata updates, initialization and roots be validated at all legal safepoints?

## M2 initial audit follow-up

- Does canonical recipe production exclude represented slots, omitted defaults and body initialization from virtual construction? Trace start_represented_data_build and represented reads; identify exact legal proof rather than assuming ordinary argument identity.
- Are nested leaf offsets root-relative or subshape-relative? Inspect all shape constructors and lowering consumers, then differentiate with a nonzero-start nested projection fixture under enabled/disabled optimization.
- Which mapping/layout validation failures are impossible under validated canonical artifacts, and which must remain observable?
- Reconcile live T0031 unboxed-product ABI, T0147 joins, T0152 virtual capture and T0153 virtual structural operations before proposing new tickets.

## M2 checkpoint resolutions and remaining questions

- RESOLVED: nested leaf offsets are currently inconsistent, not merely ambiguous. See IASR-F045 and E003. The remaining task is runtime qualification and later authorized repair.
- RESOLVED: represented physical slots do not imply that VirtualShapePlan should hold physical values. Current virtual leaves are logical Values; canonical rematerialization re-enters ConstructData and representation initialization.
- RESOLVED: StorageRepresentation.initialize/read are not proven optimizer-elidable. They are ordinary Telos callables; existing tests observe side effects and throws. Represented Data sinking must preserve equivalent adapter execution or conservatively stop unless the normative contract is tightened.
- RESOLVED: current source-call transport is one receiver Value + Value arguments + one returned Value. T0031 is therefore a genuine ABI change, not an exact-dispatch tweak. Its profitability remains OPEN pending post-inline M3 measurement.
- RESOLVED FOR FIRST SLICE: current structured branch/loop lowering has enough stable-slot, scope-cleanup and compute-before-publish machinery to prototype T0145/T0147 with staged/parallel leaf transfers. Full SSA remains an OPEN fallback only if E004/E006 invalidate this approach.
- RESOLVED: authoritative Data defaults/body structural initialization are not carried by the live DataComponentSyntax/parser/semantic constructor model. IASR must be re-qualified when that language feature becomes executable.
- OPEN: after exact inline + T0026, how many exact non-inlined product calls remain dynamically hot enough to justify T0031?
- RESOLVED OPERATIONALLY: source-built in-process Universe is provenance-safe, but no reusable compatible target exists and the prior isolated probe cost ~9.7 GB. Wait for the next compatible target rather than recreating a large build solely for E003/E009/E010/E011/E013 runtime qualification.

## M2/M4 control-flow checkpoint

- RESOLVED: current virtual-let publication is lexically unsound for nested shadowing because the source symbol is installed before constructor-argument compilation. E011; fix via private destination slots and post-success metadata promotion.
- RESOLVED: semantic while introduces a compiler-synthesized capture boundary invisible to ProductPlanner's source nested_block_depth accounting. E010; ordinary one-slot upvalue capture is insufficient for a virtual product.
- RESOLVED FOR DESIGN: the runtime's ordinary multi-upvalue machinery is sufficient for a compiler-synthesized leaf-capture bridge. One upvalue per leaf preserves open/closed lifetime and sibling closure sharing without a new runtime capture object.
- RESOLVED FOR DESIGN: same-function T0145/T0147 does not require full SSA for the first slice. Existing match result slots, deferred pattern publication, loop cleanup and stable locals support private destinations plus staged commit.
- RESOLVED FOR CONTAINMENT: apply the conservative semantic-while synthetic-capture gate first. Product optimization is default-enabled and T0145 is not implemented, so correctness should be restored without coupling the repair to a new capture feature. Recover virtual fast-path execution later with the leaf-upvalue bridge when T0145/T0152 is authorized.
- RESOLVED FOR FIRST ECOM SLICE: Money is one leaf, so full staging needs one persistent + one temporary Value leaf (32 bytes product-specific peak) and cannot form a parallel-copy cycle. A scheduler is not a T0145 Ecom prerequisite. OPEN for multi-leaf workloads: when does measured staging traffic justify a parallel-copy scheduler?
- OPEN: after T0019 attribution, how often do materialized incoming CFG edges justify a decomposition bridge instead of abandoning the virtual join?
