# IASR-R005 — OxCaml / Flambda2 representation and continuation unboxing

Status: first source-audit checkpoint. Pinned upstream snapshot [530620aa29a063f3867016eddc3e06be4a43d485](https://github.com/ocaml-flambda/flambda-backend/tree/530620aa29a063f3867016eddc3e06be4a43d485), acquired 2026-12-08. Not a numbered release. License: [repository LICENSE](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/LICENSE); individual headers govern LGPL-2.1 with linking exception or MIT as applicable. Pseudocode is original reconstruction, not verbatim source. Local Telos HEAD 89fa9338f45d5be29527602568db8453853e3abb, feat/const-data, not assumed clean. OCaml 5.2.1 and 5.5.0 switches both report flambda:false; no Flambda2 execution. Upstream expected Fexpr dumps inspected only.

## 1. Executive result

Flambda2's local continuation optimizer provides a coordinated rewrite of incoming control-flow edges and handler representation. It does not just split a constructor into fields: it introduces extra parameters with typed representation, records per-use argument recipes, relates the old parameter to those constituents in the typing environment, simplifies the handler, and finally removes unused original and extra arguments. This is exceptionally relevant to Telos's CFG product joins and mutable immutable-product accumulators.

Distinguish three mechanisms: (1) type-driven continuation unboxing, (2) annotation-driven function parameter/result unboxing during closure conversion, and (3) Reaper's broader points-to/use-based representation analysis. These are separate implementations. The third should not be assumed necessary for a first Telos local optimization.

## 2. Source inventory

| File | Responsibility |
|---|---|
| [unboxing_types.mli](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/unboxing_types.mli) | Recursive decision domain, per-use facts, phases |
| [optimistic_unboxing_decision.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/optimistic_unboxing_decision.ml) | Shape and kind proofs, recursive restrictions |
| [unbox_continuation_params.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/unbox_continuation_params.ml) | Filter and completion driver |
| [unboxing_epa.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/unboxing_epa.ml) | Argument recipes, variant checks |
| [build_unboxing_denv.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/build_unboxing_denv.ml) | Handler environment equations |
| [is_unboxing_beneficial.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/is_unboxing_beneficial.ml) | Availability profitability |
| [unboxers.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/unboxers.ml) | Primitive proofs and unbox operations |
| [continuation_extra_params_and_args.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/continuation_extra_params_and_args.ml) | Ordered parameters and per-edge recipes |
| [apply_cont_rewrite.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/apply_cont_rewrite.ml) | Usage-sensitive final rewrite |
| [simplify_let_cont_expr.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/simplify_let_cont_expr.ml) | Handler traversal and orchestration |
| [join_points.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/join_points.ml) | Environment/CSE join |
| [closure_conversion.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/from_lambda/closure_conversion.ml) | Callable adapters and specialized implementation |
| [unboxed_params.md](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/docs/unboxed_params.md) | Annotation semantics |
| [reaper/unboxing_analysis.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/reaper/unboxing_analysis.ml) | Points-to and use-based representation restrictions |

Seven local unboxing ML files plus Reaper comprise 3158 lines; supporting implementation, license, interfaces and fixtures downloaded in ignored .artifacts/ocaml-source/. This is a traced subset, not an exhaustive audit of every downloaded line.

## 3. Continuations as representation boundaries

Local continuations have named parameters and explicit incoming applications; they need not be allocated first-class function objects. A function return may also feed a continuation, requiring a wrapper to name returned values.

Illustrative source:

```ocaml
type point = { x : int; y : int }
let choose b x y =
  let p = if b then { x; y } else { x = y; y = x } in
  p.x
```

Original explanatory IR:

```text
yes: p0 = block(0,x,y); goto k(p0)
no:  p1 = block(0,y,x); goto k(p1)
where k(p): return project(p,0)
```

Intermediate added arguments and environment equation:

```text
yes: goto k(p0,x,y)
no:  goto k(p1,y,x)
where k(p,px,py):
  compiler fact: p = block_shape(0,[px,py])
  return px
```

Possible final simplified IR:

```text
yes: goto k(x)
no:  goto k(y)
where k(px): return px
```

The equation is not a runtime allocation. Original aggregate remains until its uses become dead; if a whole-value consumer remains, its original representation may still be required. Unboxing and allocation elimination are distinct. Dropping unused parameters does not authorize dropping observable field evaluation.

## 4. Decision domain and shape proofs

Actual variants in [unboxing_types.mli](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/unboxing_types.mli):

| Variant | Payload / contract |
|---|---|
| Unique_tag_and_size | Tag, Block_shape, field decisions |
| Variant | Tag parameter, constant-constructor decision, tag-indexed shape/fields |
| Closure_single_entry | Function slot and captured value-slot decisions |
| Number | Naked numeric kind and extra parameter record |
| Do_not_unbox | Explicit reason |

Each field_decision carries an Extra_param_and_args record, nested decision, and kind with subkind. Extra_param_and_args carries fresh variable, debug UID and map from Apply_cont_rewrite_id to argument recipe. Decisions.t records original parameter/decision pairs, processed edge IDs and invalid edge IDs. Refusal reasons include Not_beneficial, Max_depth_exceeded, Incomplete_parameter_type, Not_enough_information_at_use, Not_of_kind_value, Unboxing_not_requested, All_fields_invalid.

[make_optimistic_decision](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/optimistic_unboxing_decision.ml#L72-L153) rejects alias-to-symbol and non-Value kinds, tries numeric deciders, then bounds recursive aggregate decomposition with configured max_unboxing_depth. Exact block tag/shape/size proof enables field recursion. General variant and single-entry closure decisions are restricted to nonrecursive mode. Numeric proofs precede the aggregate depth cutoff. No numeric default for max depth was verified.

[make_optimistic_fields](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/optimistic_unboxing_decision.ml#L155-L210) creates typed fresh field variables from Block_shape, defines their kinds, builds an immutable-block type with alias fields and meets it with the original type. Bottom rejects the shape; otherwise recurse with refined environment. Mixed physical kinds are preserved, rather than treating all fields as universal boxed values.

Original reconstruction:

```text
decide(type, env, depth, recursive):
  reject alias-to-symbol or non-Value kind
  if numeric proof succeeds: Number(...)
  if depth cutoff reached: refuse
  if exact block proof succeeds:
      define fresh field aliases with physical kinds
      refined = meet(type, immutable_block_shape(fields))
      if bottom: refuse
      recursively decide field representations
  if nonrecursive and supported variant/closure proof: ...
  otherwise refuse
```

Telos should consume canonical semantic identity and physical leaf facts; nominal type alone does not establish a physical layout.

## 5. Per-edge recipes and validity

[Extra_arg](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/continuation_extra_params_and_args.ml#L17-L52) has three forms: Already_in_scope (variable or constant), New_let_binding (fresh variable plus primitive), New_let_binding_with_named_args (fresh variable and primitive generator for named return values). [unbox_arg](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/unboxing_epa.ml#L27-L85) distinguishes Available, Generated, Added_by_wrapper_at_rewrite_use and Poison. A proof returning Known_result supplies an existing simple; Need_meet generates a primitive under the established shape contract; Invalid rejects the edge. Generated values can feed further projections; an unnamed return edge may defer naming to its rewrite wrapper.

[compute_extra_args_for_block](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/unboxing_epa.ml#L302-L330) processes canonical field order, determines access primitive and kind-specific poison, records edge recipe, recurses into nested decisions. The [variant path](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/unboxing_epa.ml#L350-L450) requires sufficiently precise constructor information at each use; ambiguous mixed alternatives can prevent current unboxing. Inactive payload lanes receive internal poison values. This is not a valid ordinary payload: safety relies on proof that the lane cannot be observed incorrectly.

For Telos: represent each edge's available leaves, constants, validated field loads, or canonical fallback separately. A virtual incoming value can forward its leaves; a materialized incoming value may require projections; a function-return edge may require an adapter. Their costs are different. Future tagged representation must verify active-lane and root scanning invariants rather than introducing arbitrary poison into ordinary Value slots.

## 6. Two-phase orchestration

[make_decisions](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/unbox_continuation_params.ml#L82-L150) builds a shape decision from joined handler types, refines with each known use's type environment and argument, filters on profitability, then extends the handler environment. Filter phase may downgrade an unsupported decision; invalid applications tracked separately. Handler is simplified using surviving facts, then [compute_extra_params_and_args](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/unbox_continuation_params.ml#L185-L203) completes unseen edge recipes.

[prepare_dacc_for_handlers](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/simplify_let_cont_expr.ml#L1248-L1318) skips ordinary single-inlinable-use handlers (existing environment suffices), escaping exception handlers, Return and Toplevel_return. Ordinary return ABI does not change implicitly through this pass.

Recursive mode: [handler traversal](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/simplify_let_cont_expr.ml#L1345-L1404) chooses optimistic representations before all backedges are seen. Per-use maps are initially empty; the ordinary nonrecursive profitability filter is skipped. The body is simplified before edge completion. General variant/closure shapes are restricted in this mode. Invariant parameter handling has a separate [join path](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/simplify_let_cont_expr.ml#L1625-L1655). In Compute_all_extra_args, Prevent_current_unboxing is an internal error rather than silently invalidating a proof already used in simplification. Full recursive replay/refutation machinery remains to be audited.

Candidate Telos first implementation: analyze compatible initializer and every backedge up front, choose stable leaf destinations only if each predecessor can supply the contract, and avoid irrevocable rewrite before validating all transfers. Simultaneous updates must preserve old inputs; field expressions may fail before publication. Do not copy Flambda2's recursive strategy without understanding its replay rules.

## 7. Environment equations and final pruning

[denv_of_decision](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/build_unboxing_denv.ml#L20-L65) introduces extra variables in handler environment, builds immutable-block shape with aliases to those variables, meets original parameter with shape, then recurses. Variant code adds tag/is_int relations and CSE facts; numeric path relates naked and boxed representations. This is a model for preserving source-level identity while making constituent values available as optimization-only facts.

[join_points.join](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/join_points.ml#L132-L196) merges CSE-derived extra parameters with previous ones, introduces them in use environments and performs a cut-and-n-way typing environment join with scope boundaries. Thus continuation expansion supports common expressions as well as aggregate fields.

[EPA.add](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/continuation_extra_params_and_args.ml#L70-L135) requires a consistent list of extra parameters and recipes for every edge ID; missing expected mappings are internal errors, and invalid IDs propagate. [Apply_cont_rewrite.create](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/apply_cont_rewrite.ml#L21-L85) stores original and extra parameter usage: Unused, Used, Used_as_invariant. [make_rewrite](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/apply_cont_rewrite.ml#L155-L241) prunes original and extra arguments and tracks dependencies among generated lets. An unused extra argument can still require its defining let when another retained argument depends on it.

Example: if only p.point.x is demanded, a projected point needed to compute x may require a temporary, but point itself and y need not cross the join. Distinguish transported values from required computations. In Telos, source field evaluation obligations are independent of leaf transport liveness.

## 8. Profitability and complexity

[is_unboxing_beneficial_for_epa](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/is_unboxing_beneficial.ml#L19-L31) counts an existing simple name or non-poison constant at at least one edge as direct benefit; generated lets do not count. The block/variant/closure filter requires some directly available immediate field and recursively filters child decisions. Naked immediate untagging is accepted as cheap; other numeric unboxing requires direct availability. Recursive handlers skip this nonrecursive filter because loop-body gains may dominate entry cost. This is a heuristic, not a guarantee.

[Profile counters](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/simplify/unboxing/unbox_continuation_params.ml#L151-L183) record unbox, do_not_unbox and max_depth_exceeded. Distinguish decision counts from dynamic allocation elimination.

Derived cost: per candidate parameter with U known use sites and F decision nodes, feasibility can traverse O(U*F) decision nodes, excluding type proof, meet, persistent map, join and primitive construction cost. Recipe storage can grow with the same cross-product. Pruning reduces runtime transport, but not all analysis overhead. Recursion and variants can amplify costs. No overall asymptotic bound or timings established.

For Telos, start with current eight-leaf bound, measure used versus potential leaf count, cap edge/depth expansion and prefer available direct operands. Record bailouts and measure compiler cost with edge count and nesting. Do not select new numeric defaults without evidence.

## 9. Callable argument/result unboxing: separate closure-conversion mechanism

[unboxed_params.md](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/docs/unboxed_params.md) documents [@unboxable] on function parameters and results for boxed numbers and single-block products. This is best effort: unknown/indirect calls retain the ordinary boxed interface. The annotation changes compilation strategy, not the public semantic convention. An internal unboxed function is generated alongside a wrapper; the wrapper may inline without inlining the original computation.

Actual closure-conversion source:

| Symbol | Responsibility |
|---|---|
| [compute_body_of_unboxed_function](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/from_lambda/closure_conversion.ml#L2320-L2405) | Replace selected params with typed variables, temporarily reconstruct original values, build internal argument arity |
| [result adapter](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/from_lambda/closure_conversion.ml#L2457-L2528) | Intercept boxed result, project constituents, transfer to new return continuation |
| [make_unboxed_function_wrapper](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/from_lambda/closure_conversion.ml#L2568-L2655) | Project public boxed inputs, preserve unchanged inputs, invoke internal implementation |
| [return wrapper](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/from_lambda/closure_conversion.ml#L2698-L2768) | Accept internal result constituents, reconstruct canonical boxed result |

The internal function is always fully applied; its parameter arity uses a single non-unarized product of constituent kinds, avoiding useless currying adapters. Its result arity lists constituent kinds explicitly. Local allocation regions and end_region must be handled when introducing these adapters. Exact annotation admission, wrapper inlining metadata and native ABI remain follow-up work.

```text
public f(boxed_input):
    parts = unpack(boxed_input)
    result_parts = f_internal(parts)
    return reconstruct(result_parts)

internal f_internal(parts):
    input = reconstruct(parts)
    output = original_computation(input)
    return unpack(output)
```

Simplification can remove redundant reconstruction and projection. This resembles GHC worker/wrapper, though the mechanism here is driven by explicit annotation and layout eligibility rather than GHC CPR. Telos may prefer automatic specialization using proven representation contracts. Do not require public annotations merely to achieve ordinary efficient immutable products. The source documentation's limited annotation support for variants must not be conflated with the independent continuation and Reaper passes.

## 10. Reaper: broader points-to-driven unboxing

[reaper/unboxing_analysis.ml](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/reaper/unboxing_analysis.ml) (1324 lines) describes an independent global flow analysis. Its introductory comments and actual rules separate representation eligibility from unboxing decisions.

A candidate needs a unique allocation source at relevant field-reading uses. Unknown sources, aliases with other allocation sources and unknown nonlocal field reads can prevent representation changes. Call convention changes require known compatible call witnesses. The [calling convention rules](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/reaper/unboxing_analysis.ml#L293-L356) propagate restrictions from witness uses/source facts to code IDs. Indirect unknown-arity calls are a conservative boundary in these rules; the comments identify the complexity of partial and overapplication wrappers.

[Unboxing rules](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/reaper/unboxing_analysis.ml#L362-L604) propagate restrictions from field constructors/accessors, points-to facts, symbols, closure calls, return relations and parameters. A value passed to or returned by a callable with an unchangeable calling convention may be prevented from full unboxing. A nested value stored in a used field of a representation-constrained enclosing allocation may also be prevented. Unused fields can be treated differently. Relations include cannot_change_representation, cannot_unbox0, cannot_unbox, to_unbox and to_change_representation. Ordered Datalog rules establish restrictions before selecting used, non-prohibited nodes; some objects can change representation without being entirely eliminated.

[Unboxed_fields](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/reaper/unboxing_analysis.ml#L72-L125) is a recursive Field.Map, with Not_unboxed leaf or Unboxed subtree. [perform_analysis0](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/middle_end/flambda2/reaper/unboxing_analysis.ml#L715-L790) seeds restrictions using configured reaper_max_unbox_size and the number of used real fields excluding function slots. It runs the ordered rule schedule, then computes new variables; profiling counters distinguish unboxed blocks, changed representations and total unboxed variables. The exact default budget was not verified. mk_unboxed_fields, full points-to construction, code-change computation and actual rewrite consumer require further study.

Telos lesson: distinguish complete elimination, changed/flattened physical representation and unchanged canonical storage. Broader global analysis may eventually justify representation changes beyond local shape analysis, but should not be introduced before local attribution and current proof machinery are understood. No recommendation to adopt Datalog itself.

## 11. Pinned regression references

These are compile-only test expectations checked into the pinned source, not newly executed results.

| Test / reference | Expected optimized structure |
|---|---|
| [block_unboxed](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/testsuite/tests/flambda2/examples/block_unboxed.ml) / [Fexpr](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/testsuite/tests/flambda2/examples/block_unboxed.simplify.reference) | Record alternatives simplified; continuation accepts naked float, x available directly, no record constructor in foo |
| [float_unboxing_rec](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/testsuite/tests/flambda2/examples/float_unboxing_rec.ml) / [Fexpr](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/testsuite/tests/flambda2/examples/float_unboxing_rec.simplify.reference) | Loop carries naked int64 counter and float; final return alone boxes float |
| [option_accumulator_unboxing](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/testsuite/tests/flambda2/examples/option_accumulator_unboxing.ml) / [Fexpr](https://github.com/ocaml-flambda/flambda-backend/blob/530620aa29a063f3867016eddc3e06be4a43d485/testsuite/tests/flambda2/examples/option_accumulator_unboxing.simplify.reference) | No Some/Just accumulator construction; exit continuation carries discriminator and payload, poison on inactive branch |

The option example does not establish general recursive variant eligibility: the final IR has a nonrecursive exit continuation with discriminator/field, while the loop itself carries a counter. Other simplification and mutable-reference transformations contribute. Full-pipeline expected IR does not isolate one pass.

See [reference audit](../05-experiments/flambda2-unboxing-reference-audit.md).

## 12. Telos correspondence and candidate integration

| Reference mechanism | Candidate Telos application |
|---|---|
| Recursive shape and kind decisions | Reuse VirtualShapePlan, enrich with physical leaf facts |
| Extra args keyed by use ID | Per-predecessor transfer recipe for join/loop |
| Available vs generated operand | Direct forwarding vs projection/adapter; explicit cost |
| Handler environment equation | Virtual shape view in optimization context, no new semantic authority |
| Used/unused/invariant argument classes | Pruned join leaves and loop-invariant components |
| Extra let dependency retention | Keep required intermediate computations, not unnecessary transport |
| Deferred recursive completion | Validate all entry/backedge contracts before publication |
| Canonical wrapper and internal function | Complement T0026 exact inline scalarization with non-inlined transport |
| Reaper unique source/use restrictions | Possible future broader representation proof |
| Kind-aware discriminant/payload | Future tagged representation with verified active-lane/root validity |

Candidate, unratified plan:

```text
JoinRepresentationPlan:
    canonical_semantic_shape
    demanded_leaf_paths
    physical_leaf_kinds
    destination_slots_or_values
    per_predecessor_transfers:
        direct_leaf | constant | validated_projection | canonical_fallback
    dependency_order
    proof_revision
    initialization_and_root_obligations
```

Every valid predecessor must supply a compatible destination layout. Compute new values before publishing changes where old leaves are still needed, preserve source evaluation/effects and root reachability. Do not represent a partial demand as a complete materializable value without an actual source for all required fields. A fallback may require retaining canonical product or declining the transformation.

R001/R004 source-confirmed baseline: Telos VirtualShapePlan and ActiveVirtualProduct already supply logical leaf offsets and contiguous slots; maximum virtual leaves is 8; Value is 16-byte Copy; scalar construction uses SetLocal/Pop and projection uses GetLocal; scratch reservation changes stack/upvalue state. Adding extra per-edge copies can offset allocation savings. This research reuses earlier baseline evidence; it does not claim a new exhaustive Telos source audit.

Reconcile T0145 mutable-local scalarization, CFG product joins, alias propagation, T0025 lazy materialization, T0026 inline-call scalarization, T0019 materialization attribution, typed scalar locals and scratch-free/fused bytecode work. No new ticket created. Verify actual Telos CFG and frame conventions before selecting concrete data structures; do not assume SSA or multi-result support exists.

## 13. Qualification plan

E004/E006 fixtures: same-shape joins demanding one/both/nested leaves; a materialized incoming edge; loop backedge swapping fields; field computation failing before publication; managed references live across collection points. Verify baseline/treatment semantic equivalence, evaluation order, initialization and roots. Inspect actual bytecode and count dynamic product constructors, leaf copies, GetLocal/SetLocal/Pop, scratch reserve/release, VM dispatch, frame high-water and compiler cost as predecessor/leaf counts increase.

E007: compare inline vs non-inlined selected direct calls and unknown calls. Verify saturation, callable identity, instantiated physical kinds, argument/result order, exception cleanup, roots and artifact compatibility. Independent leaf transport must not create temporary heap tuple. Compare with GHC specialized workers and Swift concrete value ABI, avoiding any claim of native parity without equivalent measurements.

## 14. Confidence and open work

EXTERNAL-CONFIRMED: decision/recipe protocol, type equations, usage-sensitive rewrite, annotated callable adapters, Reaper restrictions and checked-in expected output. DERIVED: Telos candidate edge plan and costs. No new Telos performance measurements, no Flambda2 executable run.

Outstanding: recursive replay/refutation and inactive-lane proof details, deeper kind/type join implementation, annotation frontend/region/native ABI, Reaper graph and code rewrite consumer, historical Flambda1 source comparison (not audited here), pinned toolchain and regression execution if authorized. Local OCaml 5.2.1 and 5.5.0 both flambda:false. No compiler installation/build attempted. No production modifications or tickets.

Next R006: Graal partial escape analysis; focus on virtual object state, path-specific materialization, state merges and deoptimization. Then comparative synthesis and Telos lifecycle/GC/ABI/instrumentation before design ratification.
