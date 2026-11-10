---
id: LANG014.C1
category: LANG
program: LANG014
checkpoint: LANG014.C1
kind: checkpoint-record
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# LANG014.C1 — Module function language closure

## Objective and ownership boundary

Complete module functions as part of the canonical module behavior system: exact
selector identity, semantic signatures and bodies, authorized imports/exports,
linking, runtime holder behavior, reflection, and artifact persistence. The
semantic layer owns formal identities and body facts; module interfaces own
public route authority; the compiler and VM consume those published products.

## Plans ledger

| Plan | Scope | Status | Completion | Verification | Outcome |
|---|---|---|---|---|---|
| [Module functions implementation plan v3](module-functions-implementation-plan-v3-patch-grade.md) (`LANG014.C1.P1`) | End-to-end module function closure | SUPERSEDED | PARTIAL | UNVERIFIED | Superseded as the active execution plan by P2 after route-aware interfaces landed and the implementation boundary moved downstream. |
| [Luna patch-grade module function completion plan](LANG014.C1.P2-luna-patch-grade-module-functions-completion-plan.md) (`LANG014.C1.P2`) | Route cutover through runtime, artifacts, tooling, and focused certification | IN_PROGRESS | PARTIAL | BASELINE_BLOCKED | P0 recorded the hidden receiver and exact-selector rules in TDR-0107. P1 migrated consumers to selector routes. The P2 source classifier now supplies both semantic and interface route collection, with exact collisions rejected. Its focused interface and semantic tests pass; later execution and Universe certification remain open. |

## Established invariants

- Module functions use `CallableId` owned by the synthetic
  `<module-behavior>` declaration, with exact selectors and instance dispatch
  side.
- `ModuleBehaviorSurface` is the module's selector-keyed internal route
  authority; accepted routes preserve canonical declaration or callable
  identity.
- `telos-modules::module_source_contributions` owns source-level selector
  classification. Semantic behavior collection and the interface's local
  route catalog consume the same set. Exact collisions leave the selector
  ambiguous and select no candidate.
- Child exposure remains a package path capability in `exposed_children` until
  linking supplies the canonical child identity for a module Getter route.
- The runtime receiver is the canonical module object. Source `module` carries
  exact `ModuleId` denotation; `self`, `Self`, and `super` are unavailable.
- Missing body products remain incomplete. Bodyless module functions stay
  incomplete until their required native or intrinsic runtime products are
  represented.
- Preserve unrelated worktree changes unless the user explicitly authorizes
  committing and pushing them; such edits should remain separate from the
  LANG014 implementation commit.

## Stable interface and takeover map

- Semantic identities and receiver mode: `telos-semantic/src/identity.rs`,
  `telos-semantic/src/checker/context.rs`.
- Selector-keyed surface: `telos-semantic/src/module_functions.rs`.
- Public selector-route authority: `telos-modules/src/interface.rs` and
  `LinkedModuleInterface.routes`.
- Shared source contribution classification:
  `telos-modules/src/interface.rs::module_source_contributions`.
- Signature publication and body queries: `telos-semantic/src/db/query.rs`,
  `telos-semantic/src/session.rs`, `telos-semantic/src/checker/body.rs`.
- Detached compiler lane: `telos-core/src/modules/semantic_lowering.rs`,
  `telos-core/src/compiler/lib/impl_decl.rs`, `telos-core/src/vm/mod.rs`.
- Active implementation contract: [P2 plan](LANG014.C1.P2-luna-patch-grade-module-functions-completion-plan.md).

## Verification ledger

- `RUSTFLAGS='' cargo check -p telos-modules`: PASS.
- `RUSTFLAGS='' cargo test -p telos-core --lib canonical_universe_program_is_process_singleton -- --nocapture`: FAIL after 40.05 s with `FormalImage("canonical publication is incomplete: unblocked final snapshot")`.
- `RUSTFLAGS='' cargo test -p telos-core --test core module_function_lowers_and_compiles_to_detached_method -- --nocapture`: FAIL during Universe artifact refresh with the same incomplete-publication error. The test did not reach detached-method compilation.
- The incoming handoff recorded 8 semantic `module_function` tests passing. The latest focused filter instead selects 8 tests, of which one passes and seven stop before semantic analysis at the existing Universe parser error below.
- P2 T0 baseline: `RUSTFLAGS='' cargo check -j 2 -p telos-modules` PASS;
  semantic/core/LSP checks each fail on the same 34 stale route/export API
  errors. No production source was changed before this census.
- P2 P0: TDR-0107 records the hidden receiver and exact-selector contribution
  rules; `docs/specs/callables/functions.md` now names it as an active decision.
- P2 P1: `cargo check -j 2` passes for `telos-semantic`, `telos-core`, and
  `telos-lsp` after migrating route consumers and stale test fixtures.
- P2 P1: `cargo test -j 2 -p telos-modules --test interface_extraction`
  passes (15 tests); `cargo test -j 2 -p telos-semantic --lib
  public_route_query_uses_the_exact_selector` passes (1 test).
- P2 P1: the latest semantic `module_function` filter selects 8 tests; one
  passes, while seven stop before analysis because canonical Universe parsing
  rejects the existing `trait` parameter in `packages/universe/src/type/descriptor.telos`
  at bytes 323–328.
- P2 P2: `RUSTFLAGS='' cargo check -j 2 -p telos-modules` and
  `RUSTFLAGS='' cargo check -j 2 -p telos-semantic` pass.
- P2 P2: `RUSTFLAGS='' cargo test -j 2 -p telos-modules --test
  interface_extraction` passes (20 tests), and `RUSTFLAGS='' cargo test -j 2
  -p telos-modules --test repair_regressions` passes (32 tests).
- P2 P2: `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib
  module_functions::tests` passes (7 tests), including parity between the
  shared source classifier and `ModuleBehaviorSurface`.
- P3 semantic exact route consumption: `RUSTFLAGS='' cargo check -j 2 -p
  telos-semantic` passes. Focused checker tests pass:
  `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib
  checker::context::tests::synthesize_` (5) and
  `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib
  checker::context::tests::tracking_resolver_records_` (2).
  These tests cover exact qualified Method selection, Getter-only call
  rejection (`CallShapeMismatch`), import/route dependency recording,
  bare/module-qualified Getter functions, aliased selective/qualified Method
  canonical `CallableId` preservation, authored Setter functions, and selective
  Setter-only vs Getter-only mutability enforcement. Legacy
  `CheckingContext::module_value_exports` and `TypeResolver::resolve_module_export_symbol`
  were retired.
- P4 lowering projection & compiler consumption: `RUSTFLAGS='' cargo test -j 2
  -p telos-core --lib module_function_selection_projects_resolved_invocation_and_generic_call_recipe`
  passes (1 test), verifying `LoweringSiteKind::ResolvedInvoke`,
  `ResolvedInvocationSpec`, `Chunk::resolved_call_environments`, and compiler
  emission of `Bytecode::InvokeResolvedAssociated`.
- P5 & P6 hidden module receiver ABI, `module` expression lowering, and exact
  module function execution: `RUSTFLAGS='' cargo test -j 2 -p telos-core --lib
  finalized_runtime_read_tests:: -- --nocapture` passes (4 tests, including
  `module_functions_execute_with_hidden_receiver_and_module_expression`,
  `generic_and_cross_module_functions_execute_through_resolved_invocation_lane`,
  and `self_inside_module_function_or_nested_block_is_rejected_by_compiler`).

The two core failures do not isolate a detached-method defect. The canonical
test advances past the earlier missing `Iterate` header and fails at the final
snapshot completeness check. The source currently declares
`export intrinsic unsupported() -> Never` without a body or a registered
compiler/runtime implementation. The semantic completeness check leaves
bodyless module functions pending until their required runtime products exist.

The user explicitly chose to keep this intrinsic unsupported. Do not implement
it, map it to the VM sentinel, or mark its bodyless product complete. Universe
bootstrap certification remains deferred while that source declaration lacks
an executable product.

- `cargo test -p telos-ast --test integration module_functions:: -- --nocapture`:
  PASS, 15 tests, including exact and patterned import/export selectors and
  physical line-break boundaries.
- `cargo test -p telos-modules --test interface_extraction`: PASS, 15 tests,
  before the latest parser boundary change.

## Deferred and baseline issues

- Canonical Universe publication remains blocked by the bodyless intrinsic
  `unsupported` declaration. The normative module-functions specification
  admits intrinsic functions only when an owning specification defines their
  executable semantics. Do not mark this declaration complete without a
  canonical runtime product.
- The existing VM bootstrap reads `unsupported` as a module global, while the
  edited Universe source declares it as a function. Keep the source edits
  intact; this legacy runtime lookup remains unresolved and blocks Universe
  bootstrap certification.
- The semantic module-function integration filter also encounters the parser
  error for the `trait` parameter in `packages/universe/src/type/descriptor.telos`.
  That parameter is unchanged from the branch base, so the tests fail before
  module-function analysis.
- The starting HEAD was `c7fd44641`; the worktree already contained source and
  documentation edits. They are preserved; no files were staged, reset, or
  committed during this work.

## Consultation and amendment ledger

TDR-0107 was added to reconcile the hidden module receiver and exact-selector
contribution rules. The user's decision to leave `unsupported()` without runtime
semantics is recorded above.

## Active plan and next action

- Active: `LANG014.C1.P2`.
- Latest completed work: P2 unified source contribution classification across
  semantic behavior collection and interface route extraction. P3 completed
  semantic exact-route consumption across unqualified/qualified Methods,
  Getters, Setters, Subscripts, selective capabilities, and module aliases, fixed
  established module-receiver call premises (`module_call_premise`), and retired
  `CheckingContext::module_value_exports` and `resolve_module_export_symbol`.
  P4 published `resolved_invocations` and `Chunk::resolved_call_environments`
  and wired compiler emission of `Bytecode::InvokeResolvedAssociated`. P5 & P6
  implemented `ActivationReceiverMode::HiddenModule`, `Expr::CurrentModule`
  (`module`) lowering, and runtime execution of same-module, cross-module, and
  generic module functions through `VM::bind_behavioral_associated_target` and
  `Bytecode::InvokeResolvedAssociated`.
- Next: implement P7 (synthetic per-module runtime holder `ModuleObject::behavior_class`
  and `VM::create_runtime_class_pair`), then proceed through P8–P14 in plan
  order. Keep Universe bootstrap certification deferred because `unsupported()`
  has no executable product.
