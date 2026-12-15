# Continuation: closed rest expansion and runtime-key normalization

## Scope and environment

Branch feat/stable-tuples-closure, baseline HEAD 50f88bba8. Dirty shared worktree; concurrent semantic test builds/edits observed and preserved. Debug/test builds only; configured flags and sccache retained, per-invocation CARGO_INCREMENTAL=0. No staging, commit, push, artifact replacement or release benchmark. Final strict corpus used pinned Universe with TELOS_UNIVERSE_ARTIFACT_STRICT=1 and TELOS_DENY_SOURCE_BOOTSTRAP=1. Worktree-level verification, not isolated A/B evidence.

## Closed complete expansion into a rest declaration

In checker/expression.rs, apply_closed_tuple_binding_expansion preflights a single complete expansion of an immutable local binding with a closed canonical Tuple shape. It uses the full ordered selector, requires exact dispatch to a non-generic rest target with no route, then checks the original operand once. Projection facts inherit checked knowledge and proof dependencies; no synthetic child expression identities. Existing ordinary application validates fixed and residual slots. The preflight is not authority; if the checked read disagrees or retains pending/rigid/symbolic evidence, retain the dynamic boundary using the already checked operand. Existing open/multiple/complex expansion paths are unchanged. Focused semantic regression verifies one operand product, ready checked return and incompatible fixed argument rejection.

## Preserving original Tuple authority in runtime rest capture

ArgumentPackBuilderObject retains the original immutable complete Tuple source only when a complete expansion starts with an empty builder and every visible slot is successfully copied. Subsequent contributions invalidate that source, consumption transfers it exactly once, and GC tracing roots it while builder-owned. InvokePack explicitly roots the transferred source for the synchronous method dispatch. The ordinary direct-rest branch passes this provenance explicitly; no ambient VM state or new serialized field. Before reshaping, compare full physical census, ordered labels and raw Value identity, including floating NaN/signed zero. Project the original source's visible residual intervals through finish_tuple_slice when materializing rest, preserving checked descriptor authority; otherwise ordinary capture remains unchanged. Virtual rest windows are unchanged. Runtime unit controls exercise source invalidation/consumption and typed residual projection with hostile physical mismatch.

No formal-parameter-to-actual-argument type substitution, blanket Bool widening or fixture weakening. Scope is a sole complete Tuple expansion with direct ordinary rest dispatch. Mixed contributions, explicit scalar argument sends, attributed/native/proxy paths and metadata Tuple origins do not obtain this authority. Sharing a view is performed in both product optimization modes; this is semantic evidence, not an allocation benchmark.

## Runtime Int/Symbol subscript normalization

In checker/static_key_read.rs, normalize_runtime_tuple_subscript_result uses tracked inhabitance dependencies, budget and cancellation to normalize a genuinely runtime Int/Symbol key on an already authenticated direct-value Tuple subscript arm. Use element for integer, labeled_element for Symbol, Never for proven uninhabited receiver; preserve symbolic/dependent/unavailable-static states. The route application updates only the broad checked result; no exact-key result recipe or fixed-slot fact is fabricated. Both tuple-lookup executions pass.

## Qualification

- Previous strict baseline: 52/62.
- Closed expansion corpus: 52/62 (rest fixture progressed from semantic Dynamic to one remaining exact runtime identity mismatch in the direct labeled call). Expanded capture's semantic and runtime observations pass.
- Final strict corpus: 54/62, 8 failed. Both tuple-lookup modes newly pass; no previously passing fixture regressed.
- Two exact runtime unit regressions passed with source bootstrap denied. Initial broad name filter inadvertently included preexisting descriptor_project test requiring source bootstrap; that test refused the strict harness. Exact tests rerun individually and passed. No claim that the broad filter passed.
- Focused semantic integration regression passed in the normal source-based Fixture harness. The strict attempt refused source bootstrap, as expected for this harness; retained both logs.
- 38 fixtures / 527 canonical directives / zero migration drift; git diff --check passed.

Remaining fixtures: tuple-escape-and-forwarding, tuple-key-authority, tuple-rest-capture, tuple-variadic-lanes. Full G8 remains open. No pinned artifact freshness/portable package qualification in this tranche.

## Next implementation target: actual argument type authority

The remaining direct captures reconstruct Bool payloads as singleton True/False. Do not solve by replacing actual component type identity with the formal rest bound. Introduce a separate checked actual-argument component shape product, distinguish it from ProvenSendContract.arguments (the admitted Site::Arguments contract), transport it through compiler lowering and independently validated executable metadata. Validate producer identities, label order, physical coordinate mapping and generic recipe environment; provide an explicit unavailable state per slot. Materialize residual descriptor using checked actual component recipe only when authenticated; runtime-only entries use genuine value-derived authority. Carry provenance through mixed scalar/expansion assembly, residual slicing, forwarding and virtual windows without leaking authority to replacement arguments or replayed continuations. Qualification must include source-free artifact roundtrip and malformed producer/label/type claims, scalar Bool/True distinctions, mixed expansions, nested forwarding, split/empty lanes, GC, both optimization modes, and no additional guest-visible argument evaluation or Tuple allocation at ordinary fixed sends.

Other remaining work: standalone static Range authority and variadic lane resolution/inference; artifact producer freshness and independent hostile admission tests for prior union lookup work.
