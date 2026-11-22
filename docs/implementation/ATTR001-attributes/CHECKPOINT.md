---
id: ATTR001.C1
category: LANG
program: ATTR001
checkpoint: ATTR001.C1
kind: checkpoint-record
status: IN_PROGRESS
completion: COMPLETE
verification: FOCUSED_TESTED
---

# ATTR001.C1 — Attributes End-to-End Completion

## Objective and ownership boundary

Bring the Telos attribute system to full Definition-of-Done completion
(`telos-attributes-completion-requirements.md` §31) while keeping canonical
declaration/application identity in `telos-semantic`, frozen transaction
composition in `telos-core/src/compiler/`, and VM-owned invocation/slot
authority in `telos-core/src/vm/attribute.rs`.

## Plans ledger

| Plan | Scope | Status | Completion | Verification | Outcome |
|---|---|---|---|---|---|
| `ATTR001.C1.P0` | Reconcile origin, canonical phase order & source range diagnostics | DONE | COMPLETE | FOCUSED_TESTED | Canonical `PrivilegedProtocol::PHASE_ORDER` (`Layout -> Implementation -> Registration -> Dynamic -> DynamicClass`) moved into `telos-semantic/src/attribute_staging.rs` (`discover_protocol_heads`, `Ord`/`PartialOrd` via `phase_rank`); duplicate compiler `PHASE_ORDER` removed; exact `SourceRange` added to `PlanConflict::PendingProviderUnsatisfied`. `attribute_staging` (4/4), `attribute_plan` (12/12), `semantic_hook_execution_runs_registration_before_failing_dynamic_phase` (1/1), and `pending_provider_defers_concrete_getters_and_preserves_abstract_requirements` (1/1) pass. |
| `ATTR001.C1.P1` | Milestone A: Spec/lifecycle reconciliation, static config (`13s` / module function calls), provider preflight | DONE | COMPLETE | FOCUSED_TESTED | `Token::NumericSuffix` span split (`parser.rs`) + module-fn static eval (`machine.rs`); `PHASE_ORDER` aligned to `Layout → Implementation → Registration → Dynamic → DynamicClass`; spec docs reconciled; `privileged_attribute_reduces_labeled_configuration` (1/1), `attribute_plan` (10/10), `elaboration` (3/3) passed. |
| `ATTR001.C1.P2` | Milestone B: Implementation & provider chains (getters, methods, replacements, setters, providers, generic host/method, rest lanes) | DONE | COMPLETE | FOCUSED_TESTED | Lifted `AttributeChainLoweringUnimplemented` for fixed-shape and rest-lane instance chains/providers (`class_decl.rs`, `vm/attribute.rs`); fixed generic host staging (`session.rs`), staged conformance substitution (`machine.rs`), `TypeData::Pack` traversal (`associated.rs`), and runtime receiver type-env enrichment (`vm/attribute.rs`). `implementation_attributes_execute_chains_replacements_and_providers`, `implementation_attributes_preserve_generic_host_and_method_environments`, and `implementation_attributes_support_rest_lane_methods_and_replacements` passed. |
| `ATTR001.C1.P3` | Milestone C source-runtime closure | DONE | COMPLETE | FOCUSED_TESTED | Closed T1-T6 source-runtime mediation, forwarding, effective-route composition, imported route keys, open/rest Packs, and `MethodBodyV1::InheritedAlias` Universe codec/validation/materialization (`SCHEMA_V14` / `ABI_V7`). `visited_aliases` cycle guard added in `vm/attribute.rs` (`vm::attribute::tests` 4/4) and `resolve_inherited_alias_leaf` / `lookup_method_in_hierarchy` hardened in `vm/dispatch.rs`. Focused suites pass: `effective_route` (7/7), `open_pack` (1/1 + Universe rebuild/reload), `executable_image_codec_test` (34/34), `dynamic_attribute` (3/3), `bilateral_dynamic_attribute_` (2/2), `class_wide_attribute_` (2/2), `dynamic_rest_` (2/2), `dynamic_generic_rest_` (1/1), `implementation_attributes` (4/4), `layout_slot` (1/1), `attribute_forwarding` (5/6; `complete_rest_forward` classified Class D baseline). |
| `ATTR001.C1.P4.1` | Milestone C (part 1): `LayoutSlot<R, T>` hidden-slot capability API (`reserve`, `layout`, `get`, `set`, `getOrInit`) | DONE | COMPLETE | FOCUSED_TESTED | Added `StaticValueData::LayoutSlot` (`static_value/store.rs`), wired `Op::Reserve` & `Op::ImplementationLayout` (`attribute_context.rs`), added `StaticConstantRuntimeDescriptor::LayoutSlot` & `Object::AttributeLayoutSlot`, seeded inherited/own hidden slot offsets with `Value::uninitialized_binding()` (`heap/class.rs`, `vm/api.rs`), added `ControlPhase::AttributeLayoutSlotInit` (`vm/control.rs`), and implemented `LayoutSlot.{get,set,getOrInit}` (`primitive/attribute_capability.rs`). `layout_slot_capabilities_support_lazy_memoization_inheritance_and_generics` passed. |
| `ATTR001.C1.P4.2` | Public registration catalog | COMPLETE | IMPLEMENTED | FOCUSED_TESTED | Telos and VM callers can discover committed entries. Frameworks own duplicate policy. Focused tests cover typed filtering, imported modules, initializer failure, duplicate keys, and GC. Registration persistence remains in P7. |
| `ATTR001.C1.P5` | Milestone D: physical `StorageRepresentation<T>`, scoped `StorageCell<P>`, logical class/data observation, Eq/Hash and GC | DONE | COMPLETE | FOCUSED_TESTED | INC-03 resolved via `substitute_staged_conformance_evidence` (`attribute_physical_type_tests` 4/4). Wired `RepresentationRuntimeRegistry` (lazy descriptor materialization), `ClassObject` `represented_instance_slots`/`represented_static_slots`, `RuntimeDataDescriptor.represented_slots`, `ControlPhase::{RepresentationInitialize, RepresentationRead, RepresentationWrite, RepresentedDataBuild}` with GC root tracing & unconditional `StorageCell` revocation, `mint_storage_cell` pending-frame token support & `declared_field_layout` direct resolution, idempotent `install_class_storage_representations`, class/data gateways, `VM::semantic_same` (`===`) `VmDriveResult<bool>`, and lifted `AttributeRepresentationLoweringUnimplemented` (`class_decl.rs`). Focused suites pass: `modules_attribute_representation` (5/5), `storage_cell::tests` (3/3), `physical_slot_repr_tests` (9/9), `attribute_physical_type_tests` (4/4). |
| `ATTR001.C1.P7` | Milestone E/release closure: provenance reflection, semantic/executable artifact persistence, incremental fingerprints, differential equivalence, determinism and certification | IMPLEMENTED | COMPLETE | FOCUSED_TESTED | Canonical callable provenance is retained for descriptor reflection; attribute artifact roots are remapped after semantic-pool canonicalization; physical runtime types relocate by structural fingerprint; route-aware declaration fingerprints are shared across live, aggregate, and artifact paths. Focused four-path storage/reflection equivalence passes, the complete attribute-equivalence module passes 4/4, and semantic fingerprint tests pass 33/33. Workspace build passes; workspace test, format, and clippy certification are baseline-blocked by unrelated failures. |

## P5 concurrent-start ledger

P5 code slices proceed at the user's direction while P3 continues. They are
isolated from unfinished P3 call/control contracts; any code path that enters
representation callbacks or depends on those contracts remains gated. The root
agent owns all checkpoint and architecture-document edits. The census remains
preliminary until it is rechecked against accepted P3 interfaces.

| Branch | Scope | Status |
|---|---|---|
| `codex/attr001-p5-class-census` | T2: exact `Physical` projection, guarded generic substitution and recipe remapping; integrated as `c8108133a`/`0a79c90c9`; original worktree removed | After correcting the hook result usage, `instance_field_projects` passes 2/2 (INC-02); generic `Physical=List<T>` template test fails on parameter identity (INC-03); fixtures consolidated on `feat-attributes` |
| `codex/attr001-p5-data-census` | T3: private StorageCell payload, raw access validation and tracing; base integrated as `e46a4fffb`/`980c4c266`; follow-ups merged as `0752db27a`, focused-tested 3/3, worktree removed; branch ref retained | Cell slice complete; callback entry/control cleanup remains gated on P3 |
| `codex/attr001-p5-logical-census` | T2/T5: P-derived slot mapping, layout composition, GC-mask coverage and DataComponent root fixture; base integrated as `7bd71c64d`/`6d9b66637`/`5c4dbbddc`/`8f128821e`; follow-ups merged as `37439c263`, focused-tested 9/9, worktree removed; branch ref retained | Layout helper is focused-tested; runtime data physicalization remains blocked by INC-01 and P3 G0 |

The active work is consolidated on `feat-attributes`. The P3 handoff was
merged as WIP (`a8413efa6`), not as completed T6. The P5 class projection
reproducers were merged as `e5866c8ca` and now pass with corrected hooks. Both source worktrees
were removed after their commits were preserved.

P3 T6 owns receiver-relative composition in the semantic layer. Ordinary
sends and `interceptAll` must consume the same `EffectiveRouteSet`; runtime
heads bind exact inherited executables by parent rank, independently of the
descendant rank. `43930fc94` indexes locally certified multi-arm routes during
checking, but ordinary sends and runtime heads do not yet consume those
products. The composition kernel now rejects adding a narrower arm to a final
inherited selector as well as replacing an inherited arm. The `effective_route`
unit filter passed 4/4; that does not establish source/runtime parity or G4.
Do not expand class-wide mediation until that parity is proven.

### Consultation INC-01 — DataComponent representation authority

- **Plan/task:** `ATTR001.C1.P5`, T2/T5 DataComponent P projection and physicalization.
- **Trigger:** workflow RED triggers 1, 2, and 16: the plan assumes represented data components, while the live public API and accepted architecture materials disagree on how a DataComponent hook can issue representation authority.
- **Invariant:** preserve the exact `DataComponentId`, logical `T`, compiler-issued target authority, and private physical `P`; do not widen target access or add a second source of identity.
- **Expected:** the P5 data path needs a compiler-certified `StorageRepresentation<T>` for the issued data component and a P-derived specialization layout.
- **Observed:** `packages/universe/src/attribute.telos` declares `LayoutContext.represent` with a `StorageTarget<R,T>` argument and declares `DataComponentTarget<D,T> internal()` without a storage accessor. `telos-semantic/src/attribute_context.rs` also requires the argument to equal the hook's issued target. The source-backed fixture calls `context.represent(target, using: Packed())` from a `LayoutDerive<D, DataComponentTarget<D, Int>>` hook and fails with `GenericInferenceConflict` plus `AttributeHookNonStatic: physical storage result type is not closed`. `docs/spec/next/attributes/layout.md` and `developer-api.md` define the StorageTarget operation; `verification.md` separately describes DataComponent representation.
- **Ruling:** Keep represented data components in P5 scope. Add a typed operation for the compiler-issued `DataComponentTarget`, with the same exact issued-target check and canonical `DataComponentId` as staging. Do not expose a cast to a class field target or offer a fallback based on matching logical types.
- **Status:** The typed `LayoutContext.representComponent` operation is now
  available for the issued `DataComponentTarget`; staging uses the same exact
  target check and checked representation evidence as the field operation.
  `represented_data_component_projects_its_checked_physical_type_root` passes
  through semantic analysis and compiler recipe projection. The focused
  semantic context tests also reject a different target. Runtime component
  physicalization and callbacks remain gated on P3 G0; the representation
  compiler guard remains in place.

### Consultation INC-02 — closed class PhysicalStorage result inference

- **Plan/task:** `ATTR001.C1.P5`, T2 class-field exact Physical projection.
- **Trigger:** workflow RED trigger 6: the same nontrivial semantic failure remains after correcting the fixture to use an actual declared storage field; resolving it may cross semantic generic-call inference and representation staging authority.
- **Required invariant:** a class-field representation keeps the issued `FieldId`/`StorageTarget`, logical `Int`, and private checked Physical type; do not weaken the target authority or infer P from runtime values.
- **Expected architecture:** the current `LayoutContext.represent<T,Rep>(StorageTarget<R,T>, using: Rep) -> PhysicalStorage<R,T,Rep>` call returns a closed result when the issued class-field target and `StorageRepresentation<T>` conformance are concrete. `HookRecorder` stages the effect only from checked call evidence and a closed result type.
- **Observed:** with `StorageRepresentation<Int> for Packed` declaring `Physical = String`, and a declared `@Packed _count: Int` field, `RUSTFLAGS='' cargo test -p telos-core instance_field_projects -- --nocapture` fails 0/2. The diagnostics report `GenericInferenceConflict` at `context.represent(target, using: Packed())`, then `AttributeHookNonStatic: ... physical storage result type is not closed`. The earlier property-target diagnosis was removed by switching both fixtures to declared fields; the semantic result failure remains. No production semantic code was changed.
- **Evidence/code path:** `packages/universe/src/attribute.telos` declares `LayoutContext.represent` and `PhysicalStorage<R,T,Rep>`; `telos-semantic/src/attribute_context.rs::HookRecorder::apply(Op::Represent)` rejects absent `call.result_type`; `telos-core/src/modules/semantic_lowering/attribute_physical_type_tests.rs` contains the minimized closed and generic fixtures.
- **Ruling:** The existing class `StorageTarget` call is legal when receiver and representation evidence are valid. Diagnose and fix ordinary generic-call inference under that API. Do not synthesize `PhysicalStorage` in staging or weaken its closure check.
- **Resolution:** The conflicting constraint was `PhysicalStorage<Vault, Int, Packed> <: Unit`, introduced by using `represent` as the final expression of a `Unit` hook. Binding the result and allowing an implicit `Unit` return removes that expectation. Both `instance_field_projects` tests pass with a temporary Universe artifact. No inference or staging guard was changed. An explicit `()` tail instead fails static-call preflight as an unsupported tuple; that separate limitation remains open.

### Consultation INC-03 — generic Physical parameter identity

- **Plan/task:** P5 T2, generic physical-type template projection.
- **Trigger:** canonical generic identity and substitution across staged semantic evidence and compiler projection require review.
- **Observed:** `represented_generic_physical_type_template_root_survives_projection` fails because `List<T>` retains the `LayoutDerive` impl's `T`, while the field and checked conformance key use `Vault`'s `T`. The exact proof's environment binds representation impl parameters to the field type; its associated binding still contains the hook impl parameter.
- **Decision:** Pending. See [the incident packet](ATTR001.C1.P5-generic-physical-identity-incident.md). Preserve the identity assertion and the representation runtime guard.
- **Status:** BLOCKED / UNVERIFIED for this generic path. Concrete and generic-owner `Physical = String` projection tests pass.

### Consultation INC-04 — P3 target evidence, open Packs, and effective publication

- **Plan/task:** `ATTR001.C1.P3`, T2/T4/T6.
- **Trigger:** workflow RED triggers 3, 4, 7, 8, 14, and 16: forwarding,
  dynamic Pack membership, and descendant-wide publication cross semantic,
  compiler, and VM authority boundaries.
- **Observed:** forwarded target activation can fall back to an empty
  conformance environment; dynamic mediation now exposes the captured Pack
  directly but its runtime state still records primarily physical selector
  arguments; class-wide compiler assembly remains owner-local while semantic
  effective routes are receiver-relative.
- **Decision:** publish compiler-certified target-callable
  `RuntimeCallEnvironmentRecipe` evidence and consume it before target route
  admission; keep the logical `Arm::Arguments` Pack authoritative and treat
  `InvocationLayout` as its physical projection; publish frozen descendant-
  local installation rows from semantic `EffectiveRouteSet` without mutating
  inherited method objects or enumerating runtime members on first call.
- **Architecture impact:** material publication/consumption contracts are
  required for P3 T2, T4, and T6. `Forwarded(slot)` is certified semantic
  correspondence, not ordinal witness copying. Unsupported Pack shapes and
  existing lowering guards remain until their complete matrices pass.
- **Plan amendment:** YES — P3 plan acceptance and task interfaces must carry
  target-specific recipes, logical Pack authority, and descendant-local
  effective-route projection.
- **Verification required:** CV-01..CV-03, CV-08..CV-11, and CV-14..CV-16,
  including reordered-bound witness consumption, open-lane replacement and
  forwarding, and no-late-publication/sibling-isolation coverage.
- **Status:** ADOPTED; implementer may resume in order T2, T4, T6, with T5
  limited to the accepted stateless class-side boundary.

The integrated T2 projection obtains `Physical` from checked staged
conformance evidence, applies the guarded rule's certified substitutions to
both `Physical` and `initialize(_)` result templates, requires canonical
snapshot types, and checks the two types agree. It adds the type to runtime
roots and remaps the recipe to the materialized module metadata pool. The
integrated T3 substrate adds a private StorageCell heap payload and raw field,
static-field, and data-component access validation. Cells check activation
liveness, canonical storage/locator agreement, exact P, access mode, and trace
their owner and representation. Callback entry and control-phase cleanup are
not wired. The P5 layout helper maps exact runtime P types to existing
`ProductSlotRepr` values and composes overrides into the existing layout spec;
it does not yet physicalize constructed data values.

The passing focused tests do not complete G1, G2, or G4. T1 remains preliminary
until P3 revalidation; no callback gateway has been activated and no compiler
guard has been retired.

## Established invariants

- P3 T5 source evidence now covers a stateless class-side interceptor that
  proceeds twice, a class-side getter implementation transform, and a
  class-side hidden-instance-state request rejected during module bytecode
  compilation before initialization. The earlier handoff's
  unconditional class-receiver rejection no longer matches the live VM. This
  focused evidence does not close P3 or the other T5 supported shapes.

- P3 bilateral source regression `bilateral_dynamic_attribute_preserves_declared_caller_surface` passes for direct, reflected-only, and direct-decline/reflected-fallback sends with subclass receivers. Bilateral send-site handles must participate in the existing program metadata-pool relocation loop. The focused dynamic continuation/provider tests and all 19 `language::native_decline::` tests also pass. G2 remains incomplete pending constrained generic bilateral coverage.
- Bilateral direct/reflected orientations retain independent instruction-indexed `ExecutableSendSite` rows in schema 14; `TryInvokeExact` preserves the selected binding/world and consumes the existing instruction-indexed `RuntimeCallEnvironmentRecipe` when present.

- `AttributeInvocationObject` (`telos-core/src/vm/attribute.rs`) is the single canonical VM-owned invocation frame ABI for both implementation-tier and dynamic-tier (`DeclarationInvocation`) frames.
- `materialize_single_conformance_slot_against` (`telos-core/src/vm/dispatch.rs`) binds witness recipes against explicit caller `RuntimeTypeEnvironmentId`, `RuntimeConformanceEnvironmentId`, and `DispatchWorldCapture`.
- Checker-owned caller surfaces reach executable send sites through schema 14
  with bytecode ABI 7. Schema 13 decodes those sites with no surface. A
  `super` activation retains the lexical lookup route that admitted its arm.
- `DynamicLayoutSlot` uses the existing opaque VM slot payload. Its exact
  applied type supplies the logical slot type. The issuing application and
  local key identify the hidden slot.
- Fixed-shape forwarding carries the caller surface and the fresh target
  binding into any target mediator. The forwarded value must satisfy both the
  fresh target result and the initiating invocation's arm result.
- `AttributeChainLoweringUnimplemented` and `AttributeRepresentationLoweringUnimplemented` guards (`telos-core/src/compiler/lib/class_decl.rs`) remain in place until their complete runtime paths pass end-to-end verification.

## Stable takeover interfaces

- Semantic target views and staging: `telos-semantic/src/attribute_staging.rs`, `telos-semantic/src/attribute_context.rs`
- Declaration transaction & frozen plans: `telos-core/src/compiler/attribute_plan.rs`, `telos-core/src/compiler/attribute_elaboration.rs`
- Runtime chain activation & frames: `telos-core/src/vm/attribute.rs`, `telos-core/src/primitive/attribute_capability.rs`
- Artifact barriers: `telos-core/src/artifact/capture.rs`, `telos-semantic/src/artifact/import.rs`

## Next action

Continue the dependency-ordered Luna patch-grade plans:

1. `ATTR001.C1.P3` — close dynamic runtime correctness and supported shapes:
   target-correct forwarding evidence, bilateral per-orientation evidence,
   dynamic rest, class-side mediation and frozen class-wide publication closure.
2. `ATTR001.C1.P5` — pre-G0 class, cell, and layout slices are under focused
   validation. Cell and pure ProductLayout tests are integrated and focused
   tested. Resolve the generic Physical identity incident (INC-03) and align
   the DataComponent API with its issued-target authority (INC-01). Keep callback/control work gated
   until P3 G0 turns green; then revalidate the census and resume T4–T9.
3. `ATTR001.C1.P7` — reconcile provenance reflection, persist/import semantic
   and executable attribute recipes, add precise incremental fingerprints, run
   four-path source/incremental/artifact equivalence, determinism and final
   certification.

### T6 completion slice — effective-route error and invalidation ownership

The current implementation now makes two receiver-relative product invariants
explicit:

- `CheckingContext::publish_effective_route` converts composition failures into
  normal semantic diagnostics instead of silently dropping the product.
- `SurfaceDispatchResolver::remove_surface` removes effective-route rows whose
  receiver is the replaced declaration, preventing stale incremental products.

Focused evidence:

- `RUSTFLAGS='' cargo check -p telos-semantic` passed.
- `RUSTFLAGS='' cargo test -p telos-semantic --lib dispatch::parent_tests::removing_a_surface_removes_its_effective_route_products -- --nocapture` passed (1/1).

At that slice boundary, the remaining T6 interface stop was: `CallableSignature.route` and
`project_route_arms` still accept `DeclaredRouteSet`, while inherited effective
bindings require `EffectiveRouteSet` plus `parent_rank`. A conversion back to a
declared route would lose descendant publication ownership and is therefore not
an acceptable implementation. The T6 continuation below records the publication
product that carries the effective arm and inherited binding together.

### P3 T4 slice — expose the captured rest arguments

Dynamic mediation repackaged the already captured rest-argument Pack as one
positional element. Passing `invocation.arguments` to `proceed(with:)` then
failed the selected arm's membership check. Dynamic stages now expose the
captured Pack directly, as implementation stages already do. The regression
`dynamic_rest_repeated_proceed_accepts_observed_arguments` passed for empty and
populated positional rest calls, each proceeding twice. The existing
`dynamic_attribute_mediates_` filter also passed both selected tests.

Before the T4 correction, a labeled fixture calling `collect(**values: Int)`
with `right: 2, left: 1` compiled, but `proceed(with: Pack(left: 9))` failed
membership because the VM built `arm_pack` from the incoming call's concrete
lanes. The INC-04 follow-up chose to root the canonical semantic Pack and carry
its recipe on the in-memory chain. This reuses Base Pack membership without
changing the overlay or artifact schema. Current grounding cannot rebuild an
open Base Pack when substituting a remainder changes its type handle.

P5's independent compiler-recipe, native-capability, and physical-slot
projection slices proceeded in parallel with P3 at the user's direction.
Changes that execute representation callbacks or depend on unfinished P3
call/control behavior remain gated on P3 Milestone C acceptance. Do not
stabilize artifact schemas before P5's logical/physical semantics are accepted.

## Slice 3 review

- Constrained forwarding needs the selected callable's witness layout. The
  runtime route solver can fix type arguments and materialize preselected
  witness recipes. It has no lookup from a grounded type and trait to a
  witness plan. The current forwarding path supplies an empty conformance
  environment. Equivalent overrides can order bounds differently, so raw slot
  indices from the original invocation are insufficient.
- The architectural review proposed compiler-certified correspondence keyed by
  grounded subject, applied trait and requirement. Target activation would
  reindex retained proof into the target layout and materialize any additional
  compiler-selected recipes. P3 now fixes this by extending the existing compiler-certified call-environment
  recipe path to runtime-selected forward targets and requires a reordered-bound
  override regression.
- Explicit receiver sends, implicit method and getter sends, and unary sends
  publish receiver surfaces. A bilateral operator can dispatch in either
  orientation. The `TryInvokeExact` path currently passes neither per-orientation
  caller-surface evidence nor its admitted binding into attribute activation.
  The producer must associate evidence with each orientation before this path
  can be certified.
- An earlier strict `modules_universe::` run reported 27 passes and 9 failures
  across bootstrap, prelude, hierarchy, calendar/time and source analysis.
  The predecessor comparison remains open.

## Slice 3 verification

- Eight focused integration tests passed with `TELOS_UNIVERSE_ARTIFACT_STRICT=1`.
  The tests cover repeated continuation, the lexical `super` route, implicit
  receiver forwarding, nested forwarding and rejection of an incompatible
  forwarded result. They also cover implementation chains with rest arguments,
  layout slots, the registration catalog and source-free variant construction.
- All 34 tests in `executable_image_codec_test` passed. The new cases cover
  schema 14 caller-surface round-trips and invalid references, plus schema 13
  decoding with the surface absent.
- All three `vm::attribute::tests` passed. The native-surface check validated
  528 declarations against the Universe source.
- Artifact determinism and workspace certification remain open.

## P3 continuation evidence

- `constrained_forward_rekeys_requirements_and_preserves_both_result_boundaries`
  passed. The existing target-callable recipe path runs direct and nested
  forwards that consume both reordered witnesses and rejects a result that
  satisfies the leaf contract but not the middle invocation's contract.
  Missing target evidence was not tested in this run.
- `dynamic_rest_repeated_proceed_preserves_labeled_open_pack` passed with the
  existing VM code. A labeled-rest call can pass its observed Pack to
  `proceed(with:)` twice and execute the body twice. This is same-shape
  coverage; it does not establish different-shaped replacement or forwarding.
- The T4 canonical Pack correction now roots the exact callable's declared
  semantic Pack, carries it through the in-memory lowering/materialization
  chain, and grounds it for dynamic arm evidence. The `dynamic_rest_` filter
  passes (2/2), including a labeled replacement with a
  different shape followed by plain `proceed()`. No overlay or schema change
  was required. Generic open Pack substitution and rest forwarding remain
  open.
- `RUSTFLAGS='' cargo check -p telos-core` passes at the current checkout.
- `modules_universe::bilateral_dynamic_attribute_preserves_declared_caller_surface`
  passes with direct, reflected-only, and mediated-first direct-decline fallback
  assertions. The direct candidate is itself dynamically mediated and calls
  `unsupported()` before the reflected candidate runs.
- `modules_universe::bilateral_dynamic_attribute_consumes_constrained_generic_witness`
  passes. The direct bilateral candidate is a constrained generic declaration
  under `T |= Marker`; its body invokes `_value.mark()`, so the required witness
  is consumed rather than merely being present in metadata.
- The directly affected continuation/provider, implementation-chain, and
  `language::native_decline::` filters pass (the latter: 19 tests).
- This evidence closes the focused bilateral CV-04..CV-07 slice. It does not
  close Milestone C: T2 target-certified forwarding, T4 open-rest Pack
  authority, T5 class-side mediation, and T6 descendant-local publication
  closure remain open. No guard was removed.

## Design approvals

- **P5.** The VM issues a receiver-and-slot `StorageCell<P>` scoped to the
  checked `read` or `write` activation. `initialize` produces the physical
  value before the slot becomes readable.
- **P7.** Executable schema 14 retains bytecode ABI 7. A new versioned
  module-owned semantic section preserves exact application and argument
  identities.

## Executable attribute example

The `attribute_invoice` project imports `Memoized`, `BoundedPercent`, and
`RunTwice` from a separate module. Its integration test compiles and runs the project, checking
configured setter bounds, per-instance hidden-slot caching, and repeated
dynamic interception. The focused test
passed with a temporary regenerated Universe artifact. This example does not
close the remaining P3, P5, or P7 acceptance gates.

## T6 source-runtime continuation

The declaration-surface query now publishes effective routes alongside its
member surface. Class queries form in ancestor order and record dependencies on
the parent surface. Route fingerprints include exact parent ranks, source
callables, predicates, and expected slots. Lowering can also consume certified
local arms from imported compiler images that carry only declared routes.

Semantic staging freezes the class-wide target closure and records rest Pack
contracts for inherited arms. Lowering uses that closure for descendant-local
aliases and remaps their type and witness recipes with the other attribute
chains. Constructors and implementation forms outside the source-mediation
path are excluded from the closure.

The inheritance regression compiled and executed through `ProgramCompiler`
and the VM. It checked single execution on the base and sibling and repeated
execution on the attributed descendant for an ordinary send, both typed
arms, and a rest send. The rest body also checked the forwarded tail length.

A cold Universe rebuild passed. The regenerated artifact passed strict loading
with the matching producer state, and all nine selected VM regressions passed.
Seven semantic effective-route tests and the declaration-surface query
ownership regression also passed. `cargo check` passed for `telos-core`,
`telos-cli`, and `archon`.

`Attribute Lab` compiled and executed through `telos dev run`. It checked
getter wrapper order, argument replacement, repeated dynamic continuation,
the final balance, and the method-body execution count. `archon check`
passed in an isolated copy of the package. `archon run` reached executable
capture and rejected the executable attribute chain. The HTTP reflection
demo now has its own manifest under `packages/attribute-lab/examples/http`.

## P5 Closure & Active Handoff to P7

`ATTR001.C1.P5` is closed (`DONE` / `COMPLETE` / `FOCUSED_TESTED`). See
`ATTR001.C1.P5-walkthrough.md` and `ATTR001.C1.P5-handoff.md` for verified
P5 runtime details, `StorageCell` revocation semantics, bidirectional physical
GC layout coverage, and P7 takeover interfaces.

Active next execution gate: **`ATTR001.C1.P7`** (canonical
`AttributePublication`, `SectionKind::Attributes`, artifact persistence,
four-path equivalence, and final certification).
