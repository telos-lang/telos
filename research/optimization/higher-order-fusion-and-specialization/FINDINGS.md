# HOF findings

See initial HOF-R001 source checkpoint under 01-literature/ocaml-flambda/. No measured performance or ratified architecture.

## 2026-12-08 — HOF-R001

- HOF-F001 — EXTERNAL-CONFIRMED: Flambda separates exact closure identity, group/environment facts, application arity and body availability; direct calls may still pass closure environment.
- HOF-F002 — EXTERNAL-CONFIRMED: default recursive specialization uses useful invariant parameter approximations, closed group and profitability gates; parameter relation conservatively handles escaping and partial calls.
- HOF-F003 — EXTERNAL-CONFIRMED: capture-to-argument and capture projection unboxing are distinct; wrappers/surrogates preserve indirect entry and use explicit argument budget/closure growth guards.
- HOF-F004 — SOURCE-CONFIRMED: Telos Closure opcode allocates Closure and Block, carries home-frame/context/env metadata; upvalue reads resolve open owning-fiber cells or closed values. [Lifecycle](02-current-state/closure-lifecycle.md).
- HOF-F005 — SOURCE-CONFIRMED: T0070/T0022/T0047 already address relevant direct invocation, exact inlining and iterator allocation mechanisms; avoid overlapping implementation. [Ticket audit](02-current-state/existing-ticket-audit.md).
- HOF-F006 — DERIVED: general callable specialization and legal fusion should share target/capture facts but keep their correctness gates independent. No direct-call or fusion implementation selected.

Evidence: [Flambda dossier](01-literature/ocaml-flambda/README.md). No runtime measurements.

## 2026-12-08 — HOF-R005

- HOF-F007 — EXTERNAL-CONFIRMED: Rust infers minimal captured places and lowers closures to typed aggregate operands; concrete closure identities and capture values are distinct.
- HOF-F008 — EXTERNAL-CONFIRMED: Map/Filter/Copied fold and try_fold compose consumer callbacks inward; slice fold overrides default next loop with indexed traversal, removing per-element Option operations at library source level.
- HOF-F009 — EXTERNAL-CONFIRMED: Rust mono-item collector deduplicates reachable instances, bounds recursive instantiation depth and deterministically sorts parallel output; MIR inliner resolves direct instances and validates ABI/body before rewriting.
- HOF-F010 — OBSERVED IR: matching-revision Rust pipeline and manual loop have zero callback calls/allocas in optimized LLVM; pipeline ARM64 has four-way scalar unrolling. Dynamic callback pipeline retains two indirect calls and one stack slot but still single traversal.
- HOF-F011 — OBSERVED IR / TEST: field-sensitive capture, early exit and scalarized tuple accumulator confirmed; two fixture tests passed (64 differential cases and observable callback order). No timings.
- HOF-F012 — DERIVED: consumer-passing internal iteration is a viable fusion architecture independent of direct callback specialization; consider it before new pipeline IR, but never change eager Telos semantics without proof.

Evidence: [Rust dossier](01-literature/rust/README.md), [probe](05-experiments/HOF-E007-filter-map-fold/rust-iterator-probe.md).

## 2026-12-08 — HOF-R002 and Telos M3 continuation

- HOF-F013 — EXTERNAL-CONFIRMED: MLton ClosureConvert performs whole-program monotone propagation of finite syntactic-lambda sets through a structural abstract value domain; application sites subscribe to newly discovered lambdas via handlers rather than re-solving targets at lowering time.
- HOF-F014 — EXTERNAL-CONFIRMED: MLton represents each distinct reachable lambda set as a generated sum datatype whose constructors identify concrete lambdas and carry environment tuples; application lowers to a constructor case whose arms make direct first-order SSA calls with `(environment, argument)`.
- HOF-F015 — EXTERNAL-CONFIRMED: MLton LambdaFree separates mutually-recursive function references from external free variables, while Globalize removes globally available values before environment construction. Target identity, recursive group reconstruction and capture payload are distinct mechanisms.
- HOF-F016 — SOURCE-CONFIRMED: Telos deliberately exposes eager direct collection operations and separately exposes lazy `Iter` adapters. Passing fixtures confirm direct `List.map` is eager while `.iter.map` is lazy and `take(0)` does not consume upstream.
- HOF-F017 — SOURCE-CONFIRMED: Telos executable semantic metadata already preserves exact selected callable identity for trait and associated invocation into source-free/runtime structures, while current selected activation still performs required witness/type-environment and canonical call work.
- HOF-F018 — DERIVED: HOF should split into three cooperating lanes: callable target/environment specialization, lazy `Iter` adapter/traversal lowering, and separately justified eager collection deforestation. A dedicated pipeline IR is not currently justified as the common foundation.

Evidence: [MLton dossier](01-literature/mlton/README.md), [comparative synthesis](01-literature/comparative-synthesis.md), and Telos current-state dossiers under [02-current-state](02-current-state/).

## 2026-12-08 — advisory, identity and GHC/stream-fusion checkpoint

- HOF-F019 — SOURCE-CONFIRMED: Telos advisory ValueShape already represents exact callable identity and bounded finite alternatives through Callable(CallableId) and canonical Union; the union cap is eight and overflow conservatively widens to Unknown. The advisory solver is separately bounded (100,000 steps by default) and reports BudgetExceeded rather than affecting formal checking.
- HOF-F020 — SOURCE-CONFIRMED: advisory Expr::Block currently analyzes the block body but publishes Unknown; block checking produces callable type/capture knowledge but no TypedExpression/ExpressionAnalysis CallableId. General first-class block target propagation is therefore absent despite the reusable advisory lattice.
- HOF-F021 — SOURCE-CONFIRMED: general CallableBody is open-world and the advisory workspace is reconstructed empty on artifact import. Restricted StaticCallableProgram bodies persist for static/const evaluation, but no portable general HOF target/capture/body summary exists today.
- HOF-F022 — SOURCE-CONFIRMED: CallableLocalId disambiguates source callables contributing to one dispatch entry and must not be reused for nested block literals. SourceSiteId supplies a snapshot-local block-expression coordinate but is explicitly not a durable identity across snapshot replacement.
- HOF-F023 — EXTERNAL-CONFIRMED: GHC fold/build fusion is a phase-controlled producer/consumer contract with late canonical fallback. Current filter fusion rules preserve predicate order explicitly; fusion correctness depends on evaluation order, not merely final values.
- HOF-F024 — EXTERNAL-CONFIRMED: stream fusion represents producers as non-recursive state steppers returning Yield/Skip/Done; current vector-stream retains this architecture for map/filter/take/zip and terminal folds. Skip is the key representation for filter-like non-yield transitions.
- HOF-F025 — DERIVED: Telos should test consumer-passing/direct lazy-Iter specialization first, but retain a compiler-only Yield/Skip/Done stepper as an evidence-backed candidate for complex adapters. No new public pipeline abstraction is justified.

Evidence: Telos current-state dossiers, [GHC dossier](01-literature/ghc/README.md), [MLton dossier](01-literature/mlton/README.md), and [comparative synthesis](01-literature/comparative-synthesis.md).

## 2026-12-08 — target-propagation and specialization substrate checkpoint

- HOF-F026 — SOURCE-CONFIRMED: existing advisory flow already transports any non-Unknown argument fact into CallableParameterId contributions, joins contributions, seeds callee parameter bindings and iterates them to convergence. Once a block target fact exists, most local/interprocedural propagation machinery can be reused unchanged.
- HOF-F027 — SOURCE-CONFIRMED: higher-order `f.call(...)` is still analyzed as an ordinary method call; advisory method resolution has no callable-value-target lane. A dedicated higher-order invocation observation/admission edge is required after target propagation.
- HOF-F028 — SOURCE-CONFIRMED: the checker tracks captured LocalType values transiently for closure escape checks but does not publish a durable per-block capture set; compiler lowering later derives UpvalueDescriptor topology. Target propagation cannot safely imply explicit-capture lowering yet.
- HOF-F029 — SOURCE-CONFIRMED: Function#call(***) is already a shape-native gateway that reuses the current argument window and immediately enters VM::activate_function. A standalone "skip Function gateway" optimization is unlikely to be the major HOF payoff.
- HOF-F030 — SOURCE-CONFIRMED / DERIVED: the sacred block inliner proves zero-allocation/zero-frame body splicing is viable, but its correctness depends on syntax-local literal blocks executing in their original home activation. It does not supply arbitrary callback parameter/capture remapping, and copying a Telos block with non-local return into a higher-order worker would change the return target.
- HOF-F031 — DERIVED: initial worker specialization should restrict to exact, zero-capture blocks without non-local return, then add immutable captures as explicit worker parameters. General imported body availability should reuse T0022's checked-body architecture rather than create a second HOF body IR.

Evidence: [callable target prototype](06-prototypes/callable-target-analysis/README.md), [higher-order specialization prototype](06-prototypes/higher-order-specialization/README.md), [virtual closure staging](06-prototypes/virtual-closures/README.md).

## 2026-12-08 — lazy Iter source and block-site integration checkpoint

- HOF-F032 — SOURCE-CONFIRMED: T0047 already owns trusted/non-escaping source-cursor consumption and removal of transient public `Some`/tuple products. HOF must own adapter/callback composition and legality, then consume T0047 source kernels rather than duplicate them.
- HOF-F033 — SOURCE-CONFIRMED: List/Array/Slice/Vector cursors are ordinary Telos iterator classes; Map/Set cursors have native `next` primitives. VectorIter is the simplest immutable finite source state (`Vector owner + index`). ListIter observes live mutable List size/storage until exhaustion and then becomes sticky via `_done`.
- HOF-F034 — DERIVED: immutable `Vector` is the preferred first Telos source for E006/E007 fusion qualification. Range adds first-pull validation/error semantics; List/Array add mutation visibility; Map/Set should wait for T0047 trusted-cursor integration.
- HOF-F035 — SOURCE-CONFIRMED: the advisory analyzer already receives a canonical `source_site_for_range` callback. Workspace construction builds it from expression attachments and returns a site only for a unique exact range; ambiguous ranges conservatively return no site.
- HOF-F036 — DERIVED: same-package block-target injection therefore requires no new source-index/query plumbing. The minimal analysis delta is block-site fact production plus a higher-order `call` consumer/admission edge; existing binding/parameter convergence can carry the fact between them.

Evidence: [higher-order flow design](04-design/callable-analysis/higher-order-flow-analysis.md), [standard-library contracts](04-design/integration/standard-library-contracts.md), [fusion legality](04-design/fusion/fusion-legality.md), and E006/E007 fixture specifications.

## 2026-12-08 — first HOF implementation checkpoint

- HOF-F037 — IMPLEMENTED / VERIFIED: advisory `ValueShape` now carries snapshot-local `BlockSite(SourceSiteId)` targets. Literal block facts flow through existing bindings and interprocedural `CallableParameterId` contributions without a second solver. Two targets remain a bounded union; nine targets widen to `Unknown` under the existing cap of eight.
- HOF-F038 — IMPLEMENTED / VERIFIED: same-snapshot higher-order `call(...)` sites publish a separate advisory `higher_order_calls` product. The ordinary Function-call semantic path is unchanged. `ModuleLoweringSemantics` projects these facts into source-local `HigherOrderCallCandidateLoweringSpec` records; the projection is explicitly nomination, not execution authority.
- HOF-F039 — IMPLEMENTED / VERIFIED: exact literal block calls have a guarded fast path that evaluates all arguments in caller scope, binds fixed block parameters afterward, splices the body in the original home activation, and retains the complete ordinary call as the deopt fallback. `GuardBlock` now invalidates when relevant Function/Closure `call(...)` methods are installed.
- HOF-F040 — CORRECTION / SAFETY GATE: T0022's traceback-provenance requirement applies to HOF frame elimination. Until logical inline-origin metadata exists, the executable block specialization lane is restricted to diagnostically safe non-raising leaves (literal or direct parameter return). Arithmetic/predicate/reducer blocks remain HOF candidates but are not frame-elided yet.
- HOF-F041 — SOURCE-CONFIRMED: formal checking of a passed-through `f.call(...)` publishes a proven send contract but no exact `CallableId`. `TryInvokeExact` still performs live method lookup, and the existing runtime-intrinsic machinery is synchronous-value oriented and cannot enter a source frame. A general passed-through callback direct-activation optimization therefore needs a new guarded activation seam or selected-call authority; it should not be inferred from selector spelling.

- HOF-F042 — IMPLEMENTED / VERIFIED: sacred/HOF override-epoch invalidation is now centralized in `VM::install_method_binding`, including successful route-arm publication. This closes a soundness gap where programmatic/proxy method publication could update `Function`/`Closure` call behavior without invalidating `GuardBlock`. The redundant `Bytecode::Method`-local notification was removed.
