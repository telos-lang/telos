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
| [Luna patch-grade module function completion plan](LANG014.C1.P2-luna-patch-grade-module-functions-completion-plan.md) (`LANG014.C1.P2`) | Route cutover through runtime, artifacts, tooling, and focused certification | IN_PROGRESS | PARTIAL | UNVERIFIED | P0-P10 remain historically established. P11 now has V8 linked-target and selector-syntax projections with focused codec and source-denied projection passes; production package-chain materialization remains open. P13 exact products and workspace tests are partial and unverified. |
| [Bottom intrinsics implementation plan](LANG014.C1.P3-bottom-intrinsics-implementation-plan.md) (`LANG014.C1.P3`) | Reserved bottom calls, structured errors, private decline, fatal fault, and portable execution | IN_PROGRESS | PARTIAL | UNVERIFIED | Semantic recognition/reservation, static-evaluation termination, the structured `Unimplemented` source form, and semantic bilateral planning/projection are implemented in part. Bootstrap fixes include closed pack-kind recognition; generic `Message<A,R>` remains the ratified typed-send data, while the runtime miss object is `RuntimeMessage`. A prior gate passed G1 plus the then-current bilateral tests (17 total) and `cargo check -j 2 --workspace --tests` with warnings. Five newer bilateral cases, the lowering projection, and the WP8 selector migration are unverified. P3 remains partial: compiler/runtime/artifact closure is not established, and Universe artifact refresh is blocked by the unresolved `exponentialDelay` reference documented below. |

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
- Compiled module functions execute with a hidden canonical `ModuleObject`
  receiver. `ModuleObject::behavior_class` owns authored and projection methods,
  and the module object traces that holder.
- Static exact calls use `ResolvedInvocationSpec` and
  `Bytecode::InvokeResolvedAssociated`; dynamic sends use ordinary holder
  dispatch. Static constants remain lazy until their first actual read.
- Package artifacts use `ModuleWorldV8` for linked-route targets and
  selector-aware import syntax; V2-V7 remain readable with their historical
  capabilities. Focused source-denied projection tests pass, while production
  package-chain materialization remains open. The canonical Universe wire
  remains on its separate schema path.
- `PublicExport` query keys contain canonical exact selector encodings. A
  body-only edit preserves the route product, while selector and export edits
  change it.
- P13 now has exact internal route/catalog query products, an exact public
  route product keyed by selector, and initial callable scheduling and
  workspace-revision coverage. These are implementation slices, not an
  established incremental contract: the workspace matrix has not been compiled
  or run.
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
- Runtime holder and projections: `telos-core/src/heap/module.rs`,
  `telos-core/src/method/object.rs`, `telos-core/src/vm/api.rs`, and
  `telos-core/src/modules/materialize.rs`.
- Package schema 7 writer and reader: `telos-core/src/modules/package_artifact.rs`,
  `telos-core/src/modules/telosc_compiler_wire.rs`,
  `telos-core/src/modules/package_documentation.rs`, and
  `telos-modules/src/compiler_artifact.rs`.
- Semantic artifact publication: `telos-semantic/src/artifact/roots.rs` and
  `telos-semantic/src/artifact/export.rs`.
- LSP selective import completion: `telos-lsp/src/import_completion.rs`, through
  `SemanticQueryFacade::public_routes`.
- Active implementation contract: [P2 plan](LANG014.C1.P2-luna-patch-grade-module-functions-completion-plan.md).

## Verification ledger

- 2026-11-11 P11 focused gates: `RUSTFLAGS='' cargo test -j 2 -p
  telos-compiler-artifact module_world_v8 -- --nocapture` passed (9 codec and
  validation tests), and `RUSTFLAGS='' cargo test -j 2 -p telos-modules
  --test inline_exports v8_source_denied -- --nocapture` passed (7 source-denied
  projection/materialization tests). The broader inline-export suite previously
  had one unrelated unchanged duplicate-export fixture failure. Production
  package-chain materialization and source-denied runtime tests remain open.
  The CLI route-authority status test passed (1). The package-documentation and
  static-constant source-denied runtime tests compile, but both stop during
  canonical Universe construction at the known duplicate `Message` declaration
  before reaching their assertions; classify these as baseline D.
- 2026-11-11 P13 partial work: exact `ModuleBehaviorRoute` and catalog products,
  absent-route facts, query-key replay, callable delta scheduling, and a real
  multi-module revision matrix (`telos-semantic/tests/semantic/incremental/
  module_functions.rs`, scenarios f1-f6) are present. The matrix has not been
  compiled or run. One direct exact route-product test and the earlier direct
  public-route product test pass; neither proves workspace invalidation.
  `PublicExportFact` now excludes source ranges from its product/input identity,
  but session delta comparison still appears to treat a range-only linked-route
  change as a semantic route change. Route-query input fingerprints also retain
  source ranges. Last-known-good route products after whole-module removal and
  artifact dependency closure remain review items.
- At the 2026-11-10 continuation halt, P11/P13 work: `RUSTFLAGS='' cargo check -j 2 -p telos-core -p
  telos-cli --lib --tests` passed with warnings. Schema-8 codec and validation
  tests passed (6). The two `v8_source_denied` materialization tests fail during
  projection: `import_out` rejects selector-aware re-export items because the
  underlying V5 `ImportV1` stores legacy names. P11 remains blocked pending an
  import/provenance wire decision; linked-target persistence alone is insufficient.
- At that halt, the P13 direct route-product test passed (1). The `module_function` unit
  filter ran 16 tests: 15 passed and the package semantic export case stopped
  at the previously recorded canonical Universe generic-kind failure. The
  `exact_module_fact_tests` filter ran 9: 8 passed and one stopped at the
  previously recorded duplicate `Message` selector. Neither result establishes
  workspace-level incremental correctness.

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
- P5-P9 and P13 hidden module receiver ABI, `module` expression lowering, exact
  module function execution: `RUSTFLAGS='' cargo test -j 2 -p telos-core --lib
  finalized_runtime_read_tests:: -- --nocapture` passes (6 tests, including
  `module_functions_execute_with_hidden_receiver_and_module_expression`,
  `generic_and_cross_module_functions_execute_through_resolved_invocation_lane`,
  holder/projection dispatch, static-constant laziness and GC survival, and
  `self_inside_module_function_or_nested_block_is_rejected_by_compiler`).
- P10 implementation-kind completeness: `RUSTFLAGS='' cargo test -j 2 -p
  telos-semantic --lib module_function_completeness_is_implementation_kind_aware
  -- --nocapture` passes (1 test). The fixture covers bodyful and recovered
  bodyless Telos functions, registered and unregistered native functions,
  declaration-only intrinsic functions, and fail-closed foreign functions.
- P11-P13 compile and tooling closure: `RUSTFLAGS='' cargo check -j 2 -p
  telos-ast -p telos-modules -p telos-semantic -p telos-core -p telos-lsp --lib
  --tests` passes. The package writer and compiler reader compile against
  `ModuleWorldV7`; LSP completion consumes selector-aware public routes.
- P12 LSP focused tests: `RUSTFLAGS='' cargo test -j 2 -p telos-lsp --lib
  import_completion::tests -- --nocapture` passes (4 tests).
- P12 CLI inspector compatibility: `telos-cli::inspect::ArtifactLoader` now
  decodes schemas 2-7 through `ModuleWorldV7` and exposes the inner V5 world to
  existing inspection consumers. `RUSTFLAGS='' cargo check -j 2 -p telos-cli
  --lib --tests` passes.
- P13 exact-route incrementality: `RUSTFLAGS='' cargo test -j 2 -p
  telos-semantic --lib
  public_route_product_ignores_body_edits_but_tracks_selector_and_export_edits
  -- --nocapture` passes (1 test).
- P14 semantic surface: `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib
  module_functions::tests -- --nocapture` passes (7 tests).
- The production dead-code grep for `try_module_export_send`,
  `module_value_exports`, `resolve_module_export_symbol`, and
  `project_package_module_world_v6` returns no matches in `telos-modules/src`,
  `telos-semantic/src`, `telos-core/src`, or `telos-lsp/src`.
- `git diff --check` passes. `cargo fmt --all -- --check` remains blocked by
  pre-existing formatting drift outside the LANG014 work unit, including
  `archon`.

The two core failures do not isolate a detached-method defect. The canonical
test advances past the earlier missing `Iterate` header and fails at the final
snapshot completeness check. The source currently declares
`export intrinsic unsupported() -> Never` without a body or a registered
compiler/runtime implementation. The semantic completeness check leaves
bodyless module functions pending until their required runtime products exist.

At that earlier gate the user chose to defer intrinsic implementation. The
2026-11-10 request supersedes that choice. Universe bootstrap certification
remains open until the authorized intrinsic has a specified executable product.

- `cargo test -p telos-ast --test integration module_functions:: -- --nocapture`:
  PASS, 15 tests, including exact and patterned import/export selectors and
  physical line-break boundaries.
- `cargo test -p telos-modules --test interface_extraction`: PASS, 15 tests,
  before the latest parser boundary change.

## Deferred and baseline issues

- `LANG014-P11-LINKED-ROUTES` was the blocker at the continuation halt. V8 now
  persists linked targets and selector import syntax; focused codec and
  source-denied projection gates pass. Production package-chain loading and
  V8 fixture readers still need focused integration verification. The added
  core package-chain matrix has not been run.
- Active blocker `LANG014-P13-INVALIDATION`: the focused `PublicExport` query
  regression proves product fingerprints only. The patch now feeds
  module-function fingerprints into `contribution_delta` and adds f1-f6
  multi-module revision tests, but those tests are uncompiled. Range-only route
  changes, query retirement, and semantic artifact closure still need resolution
  and workspace evidence.

- P3 has removed the module-level `unsupported()` export, but core numeric
  primitives still return the legacy `SemanticRoots.unsupported` value; private
  decline, fatal fault propagation, compiler lowering, and executable V4 remain
  unimplemented. Do not claim Universe certification.
- The `trait` parameter in `type/descriptor.telos` is now `traitType` to avoid
  the parser-reserved word.
- `message.telos` now keeps ratified generic `Message<A,R>` and renames the old
  runtime miss/capture class to `RuntimeMessage`. Core class and primitive
  metadata were updated to refer to that runtime owner.
- G1 (`capabilities::bottom_intrinsics`, 9 tests) now PASSES. Four blockers
  that predate the bottom-intrinsic assertions were cleared, each at its owner:
  1. `telos-modules` linker Pass B resolved imports per module in map order, so
     root's re-export of `System` (via `.concurrency` -> `fiber`) was looked up
     before `fiber`'s own `import System` was registered. Imports now resolve on
     demand per module (`LinkContext::resolve_module_imports`, re-entrancy
     guarded). No Universe export/path change.
  2. `module.telos` carried `impl Show + Clone` in a class header (not valid
     syntax; `Show`/`Clone` were not even imported). Removed; conformance was
     never effective.
  3. `telos-native-surface/src/generated.rs` still keyed the runtime miss class as
     `UniverseKey::Message`; the `#[primitive]` owner and `doesNotUnderstand`
     parameter in `telos-core/src/primitive/object.rs` now say `RuntimeMessage`
     and the surface was regenerated with `telos-native-surface-gen`.
  4. Two ratified-spec declarations are ahead of the parser/checker and are parked
     with `DEFERRED` comments (no consumer): `native <:(_ other)` on
     `TypeDescriptor` (`<:` is not a valid method-name token; `isSubtype(of:viewedFrom:)`
     remains) and `type AnyMessage` (needs PACK-SUB kind resolution; checker rejects
     `Pack<***: Any>` as a `CompletePack<Type>` argument).
- Invalid intrinsic calls (wrong arity, `unsupported`/`unimplemented` outside a
  member context) no longer mark flow unreachable: that hid later diagnostics and
  treated erroneous code as dead. They publish unknown/suppressed knowledge only.
- WP2 source half done: `diagnostic/unimplemented.telos` is now structured
  `data Unimplemented(holder: TypeDescriptor, selector: Selector)` implementing
  `Error`; the `diagnostic/unsupported.telos` singleton module and its `expose`
  were removed. Structured `Unsupported` stays in `unsupported.telos`. The Rust
  `SemanticRoots.unsupported` sentinel is untouched (WP5).
- WP3 has a conservative semantic bilateral-plan slice. `binary_operator_spec`
  defines the operator orientations, and `checker/expression.rs` publishes
  `BilateralDispatchPlan` for bilateral operators only; explicit sends and
  unilateral operators (`==`, `<`, `and`, ...) publish none. A miss is `Refuted`
  only when the registry has no such orientation or a closed nominal receiver
  proves there is no route; otherwise it remains `Residual`. A closed receiver
  binds an admitted declaration as `Exact`, while an open receiver uses `Virtual`.
  Entry evidence is `Proven` or `RuntimeGuard`; result evidence distinguishes a
  selected static result from a runtime check; decline remains `MayDecline`.
  The checker captures and sorts semantic dependencies used to build the plan,
  closed-receiver misses record their declaration dependency, and the database
  fingerprint hashes the plan and its dependencies. The core semantic lowerer
  now projects plans by source range. Still incomplete: compiler consumption of
  that projection, artifact export/import of the plan (imports currently set it
  to `None`), and end-to-end execution. The five latest bilateral regressions,
  the new lowering projection, and the WP8 selector migration have not been
  verified.
  Decision (user, 2026-11-11, D10 resolved): reflected comparison is
  `<=>(from:)` (direct `<=>(_)`), `compare(_)` is removed with no alias, and the
  reflected result is the site's result with no reversal (BW-175, ratified
  `core-traits.md` ORD-REFLECTED-FROM replaces ORD-REFLECTED-REVERSE). The checker
  registry already follows it and uses no result reversal. WP8 now makes
  `compile_bilateral_binary` read selector names and labels from that registry,
  removes the compiler's separate bilateral selector table, and emits
  `ValidateOrdering { reverse: false }`. The `Number` and `StringIndex` sources,
  primitive registrations, const-native mapping, generated native surface,
  telogue comparison sends, and spaceship fixture were migrated. These changes
  remain unverified; `ValidateOrdering` retains its reverse flag in the bytecode
  ABI, and the compiler still does not consume the projected semantic plan.
- Stack-depth note: `apply_binary_operation_from_typed` and helpers are
  `#[inline(never)]`. Inlining them into the recursive synthesis path overflowed
  the stack in `ordinary-expression-stack-regression`. The plan is also boxed
  (`Option<Box<BilateralDispatchPlan>>`) on `TypedExpression`/`ExpressionAnalysis`
  because the inline plan grew `TypedExpression` enough to overflow that test.
- `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib artifact::export:: --
  --nocapture` runs 25 tests: 16 pass and 9 fail on existing parser, canonical
  generic-kind, and constraint-order fixtures. The updated module-function
  package-export test reaches the same canonical generic-kind failure as the
  neighboring package-owned identity tests, before its export assertions.
- The completion anchor is `bfe7c2e3e1`. Existing concurrent work was preserved;
  no reset, clean, stash, broad format, or unrelated repair was performed.

## Consultation and amendment ledger

TDR-0107 was added to reconcile the hidden module receiver and exact-selector
contribution rules. The user's decision to leave `unsupported()` without runtime
semantics was superseded by the 2026-11-10 expanded implementation request.

The supplied requirements resolved the P11/P13 consultation gates. P11 now
persists final linked route targets and a dense selector-syntax sidecar in V8,
alongside V7 route provenance. Materialization must reject missing authority,
without relinking or guessing targets. Focused codec and source-denied
projection gates pass; production package-chain materialization remains open.
P13 publishes initial exact internal route and catalog products and derives
public-route products from exact selector targets. Module-function changes
enter the ordinary callable invalidation lanes. Workspace-level invalidation,
range-only delta behavior, route retirement, and artifact closure remain
unverified.

The user authorized implementation of all three bottom forms:
`unsupported()`, `unreachable()`, and `unimplemented()`. The architectural
design is recorded in [Bottom Intrinsics](../../specs/bottom-intrinsics.md),
with the implementation contract in the
[P3 plan](LANG014.C1.P3-bottom-intrinsics-implementation-plan.md) and the
completion plan at [LANG014-C1-P3-bottom-intrinsics-completion-plan.md](LANG014-C1-P3-bottom-intrinsics-completion-plan.md).
No TDR is required. Contract review and completion planning resolved D1–D10:
- D1: Candidate-frame-owned probe authority (exact live member invocation or lexically nested closure referencing that live home invocation; ordinary helpers do not inherit decline authority).
- D2: Semantic metadata supports `ProvenNever` vs `MayDecline`, with conservative probe establishment first; erase only when both entry admission and body no-decline are proven.
- D3: Authoritative semantic bilateral planning (`BilateralDispatchPlan`) is part of P3.
- D4: Plan validity tracks semantic dependencies so stale proofs never eliminate valid candidates.
- D5: Private decline is an independent control effect, never inferred from `Never`.
- D6: Native refusal uses a value-free outcome normalized at the VM invocation boundary.
- D7: `unreachable()` propagates a non-guest fatal fault (`VmDriveError::Fatal(FatalVmFault)`) through nested/native drives, skips guest handlers/cleanup, stops scheduler/reactor work, and terminalizes the VM at the root boundary.
- D8: Portable executable schema V4 and bytecode ABI V4 carry private probe/decline semantics; V2/V3 executable loading fails closed.
- D9: Static refutation may omit a proven-impossible orientation; eventual decline of an entered candidate preserves observable effects.
- D10: ratified BW-175 makes the reflected `<=>` candidate `<=>(from:)` and preserves its result; `compare(_)` has no alias. The semantic registry follows this rule; the compiler, VM, primitive, and Universe migrations remain in WP8.

The user authorized inline architectural decisions for this continuation. The
canonical identity decision is that accepted typed-dispatch `Message<A,R>`
remains the source-level intrinsic generic data type; the pre-existing
runtime-only fallback invocation class is `RuntimeMessage`. Native metadata
uses a distinct `UniverseKey::RuntimeMessage` and preserves the
`universe.message` package path for that runtime class.

P3 remains separate from P2's route and incrementality work, and must finish before P2 or P14 can claim final Universe or checkpoint certification.

`LANG014-P11-PATTERN-PARITY`: the linker expands `route_patterns` into exact
linked routes that have no exact V7 provenance row. The original proposed
one-to-one parity rule is therefore false for supported pattern exports.
Consultation accepted a V8 origin on each linked route: either its exact V7
route or a V7 pattern index and the matched remote selector. Validation must
check the pattern match and public rebasing, uniqueness, exact-route coverage,
and target references without relinking. V7 provenance and its fingerprint
remain unchanged. Codec rejection cases and a source-denied pattern re-export
test are required. The P2 amendment records this distinction.

`LANG014-P11-SELECTOR-IMPORT-WIRE`: source-denied alias and patterned
re-export tests both fail in `project_package_module_world_v8` because
`import_out` requires legacy Getter-only selectors. `ImportV1` cannot preserve
the selector-aware import/re-export syntax needed to reconstruct the unlinked
interface. The initial linked-route addition did not close this gap. The
preliminary review also found that the old common-row hash omitted selector
syntax. The accepted implementation below adds a separate V8 sidecar and
schema-specific fingerprint; this earlier finding is historical.

The accepted wire contract is an additive, dense V8 selector sidecar keyed by
`(module, import_index, item_index)` for every selective-import and re-export
item. It stores exact or pattern selector syntax structurally, including bases,
kinds, slots, labels, subscript forms, and component spans. V7 and its common
V5 import rows remain unchanged. V8 validation requires one-to-one ordered
coverage and agreement with the shared import names, aliases, and ranges. The
sidecar is the authority for selector-aware syntax; loading must not fill a
missing V8 row by guessing a Getter selector or relinking from source.

New source fingerprints must include selector syntax under a distinct hash
version/domain. Stored V2–V7 fingerprint values retain their existing meaning
and must not be reinterpreted. The exact boundary between source fingerprinting
and the V8 projection remains coordinated with P11 projection/loading and P13
owners. Older schemas remain decodable for inspection and preserve their legacy
behavior; source-free materialization must fail closed when an older artifact
lacks route authority required by the requested operation.

## Active plan and next action

- Active: `LANG014.C1.P3` (executing on `next` from `1187cc442af727637f00dcf5dbb26f5f9ee129ec`); `LANG014.C1.P2` remains `IN_PROGRESS / PARTIAL / UNVERIFIED`.
- The current partial snapshot is committed on `next` after
  `59e9d73dd6631465531fa9ca4a634d60cf8ab345` (the separate collection-literal
  documentation commit), which follows baseline
  `63b3bb82ffece361e876fd95e715e17118ad0653`. Use the current branch `HEAD` as
  the handoff revision. The associated handoff says what remains open.
- Next, compile and run the f1-f6 P13 workspace matrix; resolve route-span-only
  invalidation and prove safe, bounded retirement. Then establish artifact
  dependency closure and cold/incremental equivalence.
- Run the added production package-chain/source-denied integration tests after
  the P13 work is stable. Classify the known canonical Universe blockers
  without weakening assertions.
- Continue P3 from its specification and plan in an isolated worktree. Its
  prior semantic/compiler/VM-control scaffolding is unverified and may predate
  the accepted contract. Do not claim P3, P2 final acceptance, or P14
  certification until their named gates pass. Keep the canonical Universe wire
  separate.

## Session note: Message key retirement and Universe build blockers

- `UniverseKey::Message` removed (`telos-native-meta`, `core_classes.rs`). `RuntimeMessage` is the sole native class key; `Message<A, R>` stays the `intrinsic data` form. Invariant census labels and `builtin_provider` export test updated.
- `packages/universe/src/class.telos` now declares `native +(_ other: Dynamic) -> String` so the existing `Class::+(_)` primitive has a source anchor.
- Previously verified: `cargo check -j 2 --workspace --tests` with warnings; `telos-native-surface-gen` 2/2; `telos-native-meta` 3/3; G1 plus the then-current `bilateral_plans` tests (17 total). These results predate the five newest bilateral regressions and the core lowering projection; those changes remain unverified.
- Not verified: `telos-core` `--test core` (invariants, prelude). The stale `artifacts/universe.telosc` refresh now fails at artifact validation: `delayFor(_)` in `concurrency/backoff.telos` calls undefined `exponentialDelay` (also in stale `time/backoff.telos`, unexposed). Pre-existing Universe source rot; fix before any Universe-certified claim.
- `builtin_provider::universe_functional_sources_parse_and_export_typed_computations` fails: `universe:functional` does not export `ChainIterator` (pre-existing, unrelated).

## Session note: WP3 completion slice and WP8 `<=>` migration

- WP3 plan model (`telos-semantic/src/bilateral.rs`): `CandidateBinding::{Exact, Virtual}` replaces `StaticTarget` (exact only for closed nominal receivers; final members are not yet visible at this layer); `RefutationEvidence::ClosedReceiverMiss` is the only type-level refutation and requires a `data`/`enum` receiver, a normal lookup, and a lookup that actually visited owners; `PlanValidity` carries the dependencies read while building the plan (D4), captured by `CheckingContext::capture_semantic_dependencies`.
- Fingerprint: `hash_bilateral_dispatch` hashes plan facts through portable identity plus validity dependencies (no raw `TypeId`).
- Lowering projection: `ModuleLoweringSemantics.bilateral_plans` keyed by site range. Nothing in lowering consumes it for elimination yet, so refutation has no runtime effect until WP8 finishes.
- NOT done (deferred to WP9 with `bottom_intrinsic`): carrying plans over the artifact wire; `artifact/import.rs` still publishes `bilateral_dispatch: None`.
- NOT done: runtime-preference candidate ordering, proven-never decline evidence (everything is `MayDecline`), final-member exactness.
- WP8 partial: `compile_bilateral_binary` now reads selector names, labels and the reflected selector from the registry; `bilateral_operator_spec` and the `compare`/reversed `<`/`>` spellings are gone. `ValidateOrdering` is always emitted with `reverse: false`; the `reverse` flag stays in bytecode/ABI until V4.
- `<=>` migration: Universe `Number.compare(_)` -> `<=>(_)` (source, `#[primitive]`, VM registration, `ConstNativeOperation` table, regenerated native surface), `StringIndex.compare` -> `<=>`, telogue `term-order.telos` number comparisons use `<=>`, spaceship fixture declares `<=>(from:)`. Rational/Timestamp/Instant declared no `compare` in this tree.
- Registry/VM sentinel (`SemanticRoots.unsupported`) still drives `JumpIfUnsupported`; WP2/WP5/WP4/WP6/WP7 untouched.
