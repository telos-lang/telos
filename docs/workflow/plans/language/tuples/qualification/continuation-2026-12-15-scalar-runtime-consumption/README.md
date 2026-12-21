# Scalar actual argument runtime consumption

Worktree feat/stable-tuples-closure, baseline 50f88bba8. Shared dirty worktree and concurrent edits/builds preserved. Debug builds, configured Rust flags/sccache, CARGO_INCREMENTAL=0. No staging/commits/pushes, release builds, or pinned Universe artifact regeneration. Strict pinned Universe SHA256 b5ac6ea6828ccd9a981582b7465b093cad0036598f8a8536c26cee77ad0b02da.

## Starting point

The live tree had advanced beyond the prior executable-candidate report. Existing V46 independent operand-flow authentication, production capture, installation authority and materialization had passed focused core and source-free package tests. The prior broad core stable_tuple suite had 23 passes and one rebuilt-prefix Tuple lookup failure. Preserve this independent work; do not attribute it to runtime consumption.

## Implementation

- Introduce transient ScalarRestArgumentTypes in vm/dispatch.rs, supplied only by original ordinary Invoke/InvokeSpecialized direct rest dispatch (both cached and uncached lookup). Exact caller arity and ordered labels are checked before mutation; recipes must be closed, grounded against the empty environment, and independently admitted at the runtime membership boundary. Membership never establishes the source type on its own. Unsupported/unavailable grounding or membership declines the whole candidate; a contradicted known type fails closed. Route, attribute, alias, native, proxy, captured/replayed and packed paths do not receive this original-window evidence.
- Checked actual types concern the original caller operands, not the callee's formal types. No target-specific return or method authority is inferred from them. The direct closure rest shape is validated separately. No blanket Bool widening, and no new Tuple allocation on ordinary fixed sends.
- Reshaping projects residual positional and labeled intervals independently. Existing authenticated complete-Tuple suffix transport remains distinct. Unit normalization and optimized virtual rest windows are unchanged. product::finish_tuple_with_component_types builds the residual exact overlay type in physical order, reifies unavailable components from values, preserves explicit Any, and uses the normal Tuple storage/descriptor finalization. Retain exact runtime type and nominal roots immediately. An entirely unavailable residual uses ordinary construction.
- Close source/portable parity gap: broader V70 candidates remain available for future extension, but the compiler attaches runtime candidates only in the same initial closed profile used by V46 source capture (same module, direct lexical root, nonempty, independently checked primitive syntax or immutable fixed entry parameter, known closed Base recipes). Shared scalar_source_operand_eligible predicate avoids divergent profile checks. This final alignment was added after the first integration build and separately qualified below.
- Strengthen source-free V46 package test to assert exact Bool descriptor identity for direct invocation and repeated parameter-producing call site in both runtime optimization modes. Existing structural hostile mutations retained. Add focused kernel regression covering known Bool versus missing/singleton, explicit Any vs unavailable, split/empty lanes, shape and membership rejection before stack mutation, GC retention.

## Qualification (initial integration build)

- Source-free V46 package (pinned Universe, source removed): PASS in both modes, three runtime type assertions per mode. Prior three hostile package mutations remain rejected.
- Canonical strict corpus: 58/62 (93.55%), vs previous 54/62. Four newly passing executions: tuple-rest-capture and tuple-escape-and-forwarding, each in both modes. No formerly passing corpus case regressed.
- Remaining four executions: tuple-key-authority (static Range bounds unsupported, erased reader mismatch, unresolved staticAt type); tuple-variadic-lanes (unresolved positional/labeled names, generic inference conflict).
- Focused kernel test build blocked by six unrelated concurrently edited vm/proxy.rs test errors (captured.arm now Option<ObjRef>, old tests expect ObjRef). Do not claim the kernel regression passed. Production integration build excludes those test-only errors.
- 38 fixtures / 527 canonical directives / zero drift; git diff --check passes. No fixture weakening.
- Final source-profile-aligned integration build passed. Pinned source-free V46 runtime witness passed again (both modes and all three hostile controls). Existing G6 rest-capture/Unit source-free witness passed. Strict canonical corpus reproduced 58/62 (identical pass/fail census to initial run). All four rest-related executions pass; only key-authority and variadic-lanes remain failing in both modes.

## Next steps

1. Rerun focused kernel test once concurrent proxy test API is reconciled. Extend initial admission profile to general immutable locals, call-result producers, unavailable slots, dependent caller recipes, cross-module signatures, mixed/dynamic contributions and virtual materialization only with matching source/portable proof. No formal parameter substitution or provenance through replaced operands. Existing complete expansion suffix path is qualified separately.
2. Remaining canonical fixtures: standalone static Range value authority and dependent key form/reader admission (tuple-key-authority); lane name resolution and inference (tuple-variadic-lanes). Inspect fixture contracts and impl-spec/02,03,04,07; reconcile normative syntax before changing fixtures.
3. G8 remains open: producer freshness and canonical Universe rebuild, portable hostile matrix, source-free parity, prior lookup rebuilt-prefix regression, memory/GC, virtual/fusion allocation counters, performance and release gate. See master implementation plan, integration/perf/schema/release plan and earlier continuation reports.
