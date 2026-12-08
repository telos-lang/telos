# Pass placement — provisional

Status: DERIVED from the current compiler architecture. No new global IR is proposed.

## Existing placement

LANG005 ProductPlanner runs as a per-function AST/semantic-lowering prepass before bytecode emission. It consumes ModuleLoweringSemantics and produces ProductFunctionPlan.

This is the correct general layer for first-slice IASR because:
- exact semantic construction/projection authority is already projected;
- lexical BindingId facts are available;
- source control structure remains visible;
- bytecode-local slot allocation has not yet happened;
- no optimizer needs to re-run semantic dispatch/type resolution.

## Proposed phases

### Phase A — semantic projection

During ModuleLoweringSemantics production, project compiler facts that are globally semantic rather than caller-local:
- exact product construction recipes;
- exact anonymous product specs;
- represented Data component constraints;
- exact call/inlining authority;
- source binding/expression identities.

Do not expose VM-local layout IDs as semantic truth.

### Phase B — product planning

Per callable, before emission:
1. discover candidate shapes;
2. classify uses with materialization causes;
3. resolve alias/version relations;
4. analyze same-shape mutable assignments;
5. identify if/match joins;
6. add synthetic deopt/capture boundaries;
7. apply legality gates;
8. apply hard budgets/profitability;
9. produce immutable ProductFunctionPlan.

### Phase C — destination-aware bytecode emission

Codegen consumes the plan and allocates:
- private virtual destinations;
- persistent mutable leaf regions;
- temporary staging;
- join destinations;
- synthetic captured leaf upvalues.

Codegen must not independently loosen planner legality.

### Phase D — attribution attachment

When diagnostic attribution is enabled, emission records:
- final plan decision;
- materialization frontier cause;
- emitted IP/site key;
- leaf/copy/slot estimates.

This metadata is diagnostic and should be compiled out or sink-free in ordinary production builds.

## Why not after bytecode generation

A post-bytecode scalar replacement pass would have to reconstruct:
- exact product identity;
- lexical publication/shadowing;
- structured predecessor semantics;
- source/call boundary reasons;
- represented-component authority.

That duplicates semantic information already available earlier and makes deopt/capture reasoning harder.

## Why not semantic checker optimization

IASR is a representation transformation, not part of type checking. Semantic analysis should publish facts, not decide VM frame layout or profitability.

## Why not full SSA first

Existing compiler structures already implement:
- stable local slots;
- explicit structured jumps;
- match result destinations;
- deferred lexical publication;
- loop cleanup;
- ordinary upvalue cells.

T0145/T0147 can lower phi-like behavior directly to destinations/edge copies. Introduce a general SSA/CFG IR only if E004/E006 demonstrate cases whose value justifies that compiler complexity.

## Separate compilation

Product planning runs in the consumer compiler using imported semantic authority. It must not inspect dependency source text.

Facts whose changes affect legality (for example represented component storage) must participate in existing semantic artifact invalidation/reprojection.

## Interaction with exact inlining

T0022/T0026 should run in the same planning/emission family:
- exact inline plan supplies body/result structure;
- caller provides virtual result destination;
- normal return paths transfer leaves to it.

Do not design a separate product-result representation for the inliner.

## Interaction with T0148

Typed/native leaf lanes are a backend representation refinement after semantic virtual-value planning.

Planner identity/use/version facts should remain valid whether physical leaf storage is ValueLocal or a future typed lane.