# IASR-R003 — GHC worker/wrapper transformation

**State:** first source-audit checkpoint; argument and result composition traced, detailed argument and native ABI audits remain.  
**Reference:** GHC 9.12.2 release, pinned commit [383be28ffdddf65b57b7b111bfc89808b4229ebc](https://github.com/ghc/ghc/tree/383be28ffdddf65b57b7b111bfc89808b4229ebc); 2026-12-08.  
**License:** [Glasgow Haskell Compiler License](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/LICENSE).  
**Related:** [CPR analysis](ghc-constructed-product-result.md), [LLVM SROA](llvm-sroa.md), [independent GHC 9.14.1 Core probe](../05-experiments/ghc-cpr-core-probe.md).

## 1. Executive finding

Worker/wrapper separates a function's public semantic calling convention from an internal optimized representation convention. Demand analysis determines profitable input decomposition, CPR supplies result decomposition facts, and one transformation builds both directions. It does not require the original function body to be inlined at every call site. A small wrapper may inline, exposing a worker call to consumers; the original computation remains out-of-line or recursive.

This is the missing conceptual bridge between Telos's body-local virtual products and allocation-free calls that cannot be fully inlined. A distinct worker entry should be considered only after auditing actual Telos ABI constraints; it is not a ratified alternative to T0026.

## 2. Implementation source map

| Source | Role |
|---|---|
| [WorkWrap.hs](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap.hs) | Binding traversal, eligibility, split creation and Id metadata |
| [WorkWrap/Utils.hs](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap/Utils.hs) | Split-body generation, argument and result decomposition |
| [CprAnal.hs](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/CprAnal.hs) | Result proof producer |
| [Types/Cpr.hs](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Types/Cpr.hs) | Result abstract domain |
| [Pipeline.hs](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/Pipeline.hs) | Phase placement |

WorkWrap.hs: 1067 lines, SHA-256 `1e523cbac66a35ae313b9b654ec90fdb428f087c50078e81f1d82f9c5a6ff570`; Utils.hs: 1767 lines, SHA-256 `e7826ecee80ea3106bcad107696a8872d151f87df779d2e4ca067bf09e56e3f5`. Local source cache and license retained under .artifacts/ghc-source/.

## 3. Architecture and phase placement

[Pipeline](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/Pipeline.hs#L172-L179) schedules Demand(True) → CPR → WorkerWrapper → post-worker-wrapper simplification when worker/wrapper enabled. Without it, demand does not prepare unboxing and CPR is omitted in that group. A late demand/CPR/WW sequence can run again, followed by simplification; final demand runs separately for downstream correctness/performance information ([late pipeline](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/Pipeline.hs#L329-L344)). The driver dispatches CPR and wwTopBinds at [505–514](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/Pipeline.hs#L505-L514).

The division of responsibilities matters:

```text
Core
  demand analysis       -> input usage / boxity facts
  CPR analysis          -> result shape / saturation facts
  worker/wrapper        -> new Core binding pair and specialized types
  simplifier            -> cancel rebox/unbox, expose worker calls,
                           simplify recursive paths and local redexes
  later backend         -> lower unboxed transit values to actual ABI
```

A worker/wrapper split by itself does not guarantee allocation elimination. Some cancellation happens in the worker itself (constructor followed by case), some in consumers (wrapper rebuild followed by case). Performance must be evaluated on final optimized IR and emitted code, not just the presence of a worker.

## 4. Binding selection

[wwTopBinds / wwBind / wwExpr](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap.hs#L69-L153) traverses Core, processes nested expressions before attempting a split on the binding. Nonrecursive originals produce ordered nonrecursive bindings; recursive groups remain a group with expanded binding pairs. Fresh unique supply prevents capture.

[tryWW](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap.hs#L538-L620) applies policy:

| Condition | Action |
|---|---|
| Absent non-join binding with valid filler | Replace RHS with filler |
| INLINE unfolding | Leave unsplit |
| Record selector | Leave unsplit |
| OPAQUE | Leave unsplit and assert stripped CPR/boxity metadata |
| Function (or join) | splitFun |
| Eligible nonrecursive thunk | splitThunk |
| Otherwise | retain original |

NOINLINE is not the same as OPAQUE. GHC can split a NOINLINE function into a worker retaining the non-inline policy while exposing the wrapper. This is verified by the independent Core probe. Join-point CPR is stripped to avoid invalid control-flow representation changes; argument splitting may still be supported.

[splitFun](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap.hs#L759-L810) collects the manifest value binders at the chosen worker/wrapper arity; does not eta-expand solely for this split. It obtains input demand and result CPR, calls mkWwBodies and leaves binding unchanged if no useful transformation exists. If the simplified original is certain to inline, the pass can attach a stable unfolding rather than create redundant worker/wrapper pair. Otherwise it allocates worker identity and calls mkWWBindPair.

Important for Telos: ordinary selected direct calls, inline calls, tail calls, indirect calls and reflection/FFI boundaries are not interchangeable. A specialized result entry must be explicitly selected and verified, and a public callable's identity/signature semantics must remain canonical.

## 5. Interfaces and transformation state

[Utils](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap/Utils.hs#L136-L305) defines WwOpts (family environments, simple optimizer options, CPR enable flag, module, unlifting option) and WwResult. The latter is a four-part result:

| Component | Purpose |
|---|---|
| Worker value-argument demand list | Metadata for new callable |
| Worker join arity | Counts type/value arguments as appropriate |
| Wrapper-body context: worker Id → CoreExpr | Generates public callable body |
| Worker-body context: original RHS → CoreExpr | Generates specialized computation body |

The body contexts are compositional transformations, not a stored runtime wrapper object. They can be applied to stable unfoldings as well as the original RHS. The pass deliberately constructs the split largely from facts and types instead of inspecting the computation body again, except for beta reduction and simplification.

Original explanatory signature reconstruction:

```text
make_bodies(options, original_id, arity, manifest_args,
            result_type, arg_demands, result_cpr)
    -> optional(worker_demands, join_arity,
                build_wrapper(worker_id),
                build_worker(original_rhs))
```

The exact upstream signatures are linked above, not claimed as Telos APIs.

## 6. Input and output unboxing decisions

[DataConPatContext / UnboxingDecision](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap/Utils.hs#L611-L745) share a shape-description abstraction parameterized by Demand or Cpr. It carries the resolved constructor, normalized type arguments, coercion, and per-field analysis data. Decisions are DontUnbox, DoUnbox(context), or DropAbsent.

### Input (canUnboxArg)

- Absent demand: DropAbsent.
- Otherwise normalize type/family application.
- Require a single algebraic data constructor and an unboxed product demand with compatible representation arity.
- Return the constructor context and field demands or DontUnbox.

The broader worker/wrapper recursion and demand preparation imposes more constraints than this single predicate. Do not infer that it alone proves every argument optimization legal.

### Result (canUnboxResult)

- Extract known constructor tag and nested result facts from CPR.
- Normalize result type to type constructor, type arguments and coercion.
- Require algebraic constructors and a valid constructor tag for that type.
- Reject existential type/coercion variables and constructor constraints.
- Return shape/context or DontUnbox.

A type with multiple constructors can qualify for output unboxing when the analysis identifies the exact returned constructor. Unlike input unboxing, it does not require the type to be single-constructor. A tag alone is insufficient without matching type identity and valid representation fields.

These are GHC-specific representability rules: its unboxed result tuples cannot directly transport dependent existential fields or constraint-kind fields in this scheme. Telos should derive its own admissibility rules for generics, variants, dynamic types, constraints, reflection and native ABI.

## 7. The composition algorithm

[mkWwBodies](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap/Utils.hs#L171-L285) proceeds as follows:

1. Clone original manifest binders with fresh IDs and suitable substitution; remove stale occurrence metadata.
2. Normalize/substitute result type.
3. Invoke mkWWstr to obtain worker input variables/strictness marks, wrapper argument-unpacking context and reconstructed arguments for original RHS.
4. Invoke mkWWcpr_entry to obtain result-rebuilding and result-unpacking contexts.
5. Add a void worker argument if required by calling/evaluation conventions, preserving argument ordering.
6. Build worker call, beta-reduced call to original RHS, wrapper and worker body using the contexts.
7. Emit a split only if the input change is useful (with void exception) or CPR is useful.

Explanatory composition:

```text
wrapper(original_args):
    unpacked_args = input_unpack(original_args)
    transits = call_worker(unpacked_args)
    return rebuild_result(transits)

worker(worker_args):
    reconstructed_args = input_rebuild(worker_args)
    result = original_body(reconstructed_args)
    return unpack_result(result)
```

This intermediate Core may contain apparent redundant boxes. Later simplification removes those that are provably redundant. A Telos lowering could instead construct an explicit virtual product from incoming leaves, bypassing a transient generic Value entirely, if the existing planner/bytecode infrastructure supports that invariant.

### Input-side details and constraints

[mkWWstr, mkWWstr_one, unbox_one_arg](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap/Utils.hs#L895-L1107) implement recursive input decomposition. The first checkpoint established the entry/consumer relationship and eligibility, but not every absent-filler, evaluatedness, existential, multiplicity or call-by-value branch. Further study should distinguish dropping an unused argument from dropping its evaluation; the latter is not generally legal in an eager language.

[isWorkerSmallEnough](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap/Utils.hs#L294-L303) bounds worker value-argument count relative to max_worker_args and original argument count; type variables are excluded. This is a concrete code-size/ABI profitability principle, not a universal numeric threshold. Inspect demand-analysis boxity selection for the complete budget enforcement path.

## 8. CPR result construction in detail

### 8.1 Entry and recursive decomposition

[mkWWcpr_entry](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap/Utils.hs#L1484-L1523) has three stages:

1. Allocate a fresh result binder and a case context that names/evaluates the original body result.
2. Call mkWWcpr_one recursively to obtain transit variables, an expression reconstructing the original result, and a context unpacking the result on the worker side.
3. Use move_transit_vars to encode the return transport and its inverse on the wrapper side.

When no useful result unboxing is possible or CPR disabled, return identity contexts and a false useful flag.

[mkWWcpr / mkWWcpr_one / unbox_one_result](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap/Utils.hs#L1524-L1587) model a recursive tree traversal. For an unknown field fact, keep the existing field variable as a transit; for a known admissible result constructor, generate fresh pattern binders for representation fields, recursively decompose those fields, flatten transit variables in order, construct a reconstruction expression with the correct type arguments/coercion, and compose a constructor case unpacker. A flat fact with no nested field list stops deeper unboxing. An already-unboxed tuple without useful nested decomposition is not split again.

Original algorithmic pseudocode:

```text
decompose(result_var, cpr):
    context = admissible_result_constructor(type(result_var), cpr)
    if context absent:
        return (false, [result_var], result_var, identity)
    fields = fresh_representation_pattern_binders(context)
    children = recursively_decompose(fields, nested_cpr)
    if already_unboxed_tuple and no nested improvement:
        return unchanged result
    transits = concatenate(child.transits)
    rebuild = reconstruct_original_constructor(child.rebuild, type/coercion)
    unpack = case_unpack(result_var, fields) composed with child.unpack
    return (true, transits, rebuild, unpack)
```

The exact recursive return tuple types CprWwResultOne and CprWwResultMany contain usefulness, OrdList Var, rebuilt expression(s), and a CoreExpr → CoreExpr unpacking context. OrdList allows composition of variable sequences without naive repeated list append. The implementation is a tree-shaped decomposition with conservative leaf fallback.

### 8.2 Return transport and singleton case

[move_transit_vars](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap/Utils.hs#L1589-L1620) chooses the worker return representation:

- One transit variable whose type is unlifted or expression is HNF: return that variable directly; wrapper binds it with a default case.
- Otherwise: use an unboxed tuple of transit variables and corresponding single-alternative case in wrapper.

The singleton restriction preserves laziness for a lifted unevaluated result. Returning a bare lifted field and forcing it via default case could change termination. An unboxed singleton tuple can transport it without forcing the component. An unboxed tuple is an aggregate of transit values in Core, not necessarily a heap object, and does not promise all values fit into hardware registers. Native register/stack assignment is a separate backend question.

For Telos, a one-leaf immutable product is particularly attractive (Money-like wrappers), but the scalar result must retain canonical semantic reconstruction at general boundaries. If leaves are managed references, they still require correct transfer/rooting semantics even if the outer product vanishes.

## 9. Worker identity and metadata

[mkWWBindPair](https://github.com/ghc/ghc/blob/383be28ffdddf65b57b7b111bfc89808b4229ebc/compiler/GHC/Core/Opt/WorkWrap.hs#L812-L925) returns worker before wrapper because the wrapper references it. It computes the worker type from generated RHS and creates a fresh worker Id. It copies applicable occurrence and inline policy, derives worker unfolding by applying the same context, installs worker demand metadata, resets worker CPR to top, sets arity, and preserves join-point status when applicable. The wrapper retains original identity and gains wrapper unfolding/activation policy; old loop-breaker metadata is cleared on the wrapper.

Wrapper activation considers original inline pragmas and rules so that transformations are not exposed too early and prevent other rewrites. Worker activation respects NOINLINE policy. This is a compiler-correctness and profitability issue: a split affects inlining, recurrence, rules, metadata, and dependency invalidation.

Telos equivalent requirements, pending source audit: specialized entries must not replace semantic callable identity or create independent formal resolution; representation metadata belongs to an appropriate compiler/artifact layer; worker signatures, activation and imported summaries must be versioned and validated; fallback must remain canonical when an exact entry is absent or incompatible. A stale proof must never select a mismatched frame ABI.

## 10. Actual observed Core — independent probe

Original fixture defines strict P, NOINLINE pair/recur producers, projection consumers, lazyPair with an error field and OPAQUE opaquePair. Local GHC 9.14.1 -O2 and -O2 -fno-cpr-anal both compile with Core Lint. The source study itself remains pinned to GHC 9.12.2.

Normalized excerpts (original explanatory formatting of observed output):

```haskell
-- CPR on:
$wpair :: Int# -> (# Int#, Int# #)
$wpair x = (# x +# 1#, x +# 2# #)
consume x = case x of I# n ->
  case $wpair n of (# a,b #) -> I# (a +# b)

-- CPR off:
$wpair :: Int# -> P
$wpair x = P (x +# 1#) (x +# 2#)
consume x = case x of I# n ->
  case $wpair n of P a b -> I# (a +# b)
```

The input unboxing remains with CPR disabled, isolating the representation difference in output. The recursive worker similarly returns an unboxed tuple when enabled, calls itself on the recursive path, and contains no P constructor in the observed Core. Without CPR its base case constructs P. OPAQUE producer retains a boxed result. A lazy outer pair worker returns two lifted Int fields via unboxed tuple, including an unevaluated error expression's binding.

See [probe](../05-experiments/ghc-cpr-core-probe.md) for exact commands and version distinction. This is structural IR evidence, not an allocation or latency measurement.

## 11. Telos architecture transfer

### 11.1 Distinct mechanisms to preserve

| Mechanism | Telos relationship |
|---|---|
| Argument demand/boxity | Consumer requirements for whole versus leaf inputs |
| CPR result shape | Producer-side proof of compatible constructed result |
| Worker creation | Specialized internal call convention, separate from public semantic ABI |
| Wrapper | Canonical materialized entry/fallback |
| Inlining | Expose/cancel adapter; not necessarily inline original computation |
| Recursive worker calls | Preserve leaf result transport without repeated reboxing |
| Return transit | Explicit physical leaf locations, not a heap tuple |
| Backend ABI | Slot/register transport and managed-reference obligations |

T0026 is specifically about inlined exact call regions, including receiver, parameters, fresh/forwarded results, branches and guarded fallback. Its listed dependencies include optimization facts, statically selected direct invocation, exact inlining, alias propagation, lazy materialization, CFG product joins and mutable local scalarization. Its existence does not establish out-of-line worker support. A later architecture decision should determine if specialized result transport can extend the same virtual value abstraction, rather than creating a second unrelated protocol.

### 11.2 Candidate contract (unratified)

A specialized call descriptor should identify:

- original canonical callable and selected target;
- exact argument/result representation contract, including saturation and instantiation;
- input leaf order, shape and ownership conventions;
- result leaf order and physical slot types;
- exceptional exit, cleanup and root/lifetime behavior;
- fallback/materialization entry;
- representation ABI revision and dependency provenance;
- validity conditions and profitability/size budget.

The contract should permit direct scalar result consumption by ActiveVirtualProduct-compatible lowering. A result that becomes a generic tuple Value before projection would defeat much of the objective. For a stack VM, a multi-result instruction, caller-provided output slots, or another verified frame ABI might be appropriate; **no choice among these is made yet**. Inspect actual bytecode, verifier, frame and interpreter constraints before selecting.

### 11.3 Semantic boundaries

Preserve canonical dispatch and observable constructor semantics. Do not move constructor validation, field evaluation, effects, errors or ownership across a call just because the result type is immutable. A worker may transport a result only after the original computation has discharged the relevant obligations. All normal returns need compatible leaves; incompatible returns conservatively retain ordinary representation unless an explicit tagged-result ABI is proven. Unknown invocation, reflection, capture, FFI, dynamic/erased interfaces and ABI mismatches require canonical fallback where applicable.

Telos's exact selected call optimization is a promising foundation because it already resolves identity before invocation, but representation optimization must consume that proof rather than recreate semantic authority.

### 11.4 Cost model

Candidate profitability (derived):

```text
benefit = avoided aggregate creation + avoided projections + avoided RC/GC
          + avoided dispatch/boxing where applicable
cost = adapter overhead + leaf argument/result traffic + spills/frame slots
       + extra code size + analysis and artifact metadata
```

Measure actual dynamic call sites, including projection-only callers and materializing callers. More leaves may increase stack/slot traffic, register pressure or code size; a worker called mostly by ordinary materializing consumers might regress. Avoid uncontrolled worker specialization by semantic type when physical representation compatibility and observable behavior allow sharing. Preserve debug and stack traces according to Telos contracts.

## 12. Verification matrix for future Telos planning

| Fixture | Required structural evidence |
|---|---|
| One-leaf result, direct selected call | No intermediate aggregate; direct leaf transfer |
| Multi-leaf result | Ordered leaf transport; no temporary heap tuple |
| Recursive producer | Compatible worker return on base/recursive paths; no redundant reboxing |
| Multiple same-shape returns | Correct merged leaves and constructor identity |
| Incompatible shapes | Conservative materialized fallback |
| Forwarded argument | Preserve sharing/identity; no avoidable unpack-repack |
| Constructor validation/error | Same evaluation and failure order |
| Managed-reference leaves | Correct roots, ownership transfers and cleanup |
| Unknown/opaque target | Canonical ABI retained |
| Materializing caller | One necessary reconstruction, no extra worker penalty without benefit |
| Separate package/import | Verified versioned representation facts and fallback on mismatch |
| Compilation cost | Bounded summary/variant count, no check-only overhead without need |

Measure dynamically executed constructions/materializations by cause, frame writes, direct/indirect call counts, runtime dispatch, physical boxing/RC costs, code size and compiler overhead. Compare with GHC native execution only after matching semantics and backend constraints.

## 13. Open work

- Deep audit of input-side worker logic, thunk splitting, absent fillers, multiplicity/linearity and worker arity budget consumers.
- Trace GHC Core→STG→Cmm→native multi-value return calling conventions (register assignment, stack fallback, GC root maps) before claiming physical ABI parity.
- Read pinned upstream regression tests and run a matching GHC build if practical; installed probe version differs.
- Complete Telos source-level selected invocation, return/frame layout, verifier and package artifact audit.
- Determine whether existing planned tickets encompass an out-of-line specialized result ABI or whether a future approved scope extension is required.

No production implementation or ticket creation was performed. This dossier describes a reference mechanism and candidate correspondence, not a ratified Telos worker/wrapper design.
