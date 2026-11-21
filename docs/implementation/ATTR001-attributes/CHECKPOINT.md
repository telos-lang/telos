---
id: ATTR001.C1
category: LANG
program: ATTR001
checkpoint: ATTR001.C1
kind: checkpoint-record
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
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
| `ATTR001.C1.P0` | Reconcile origin and land Dynamic Slice 3 | IN_PROGRESS | PARTIAL | FOCUSED_TESTED | Origin reconciliation landed at `97e866519`. Slice 3 is integrated through the merge of `512fb3357` into `2337ce8da`. Git integration is complete and the corrected fixed-shape path is verified. Forwarding witness authority and caller evidence for bilateral sends remain open acceptance items. |
| `ATTR001.C1.P1` | Milestone A: Spec/lifecycle reconciliation, static config (`13s` / module function calls), provider preflight | DONE | COMPLETE | FOCUSED_TESTED | `Token::NumericSuffix` span split (`parser.rs`) + module-fn static eval (`machine.rs`); `PHASE_ORDER` aligned to `Layout → Implementation → Registration → Dynamic → DynamicClass`; spec docs reconciled; `privileged_attribute_reduces_labeled_configuration` (1/1), `attribute_plan` (10/10), `elaboration` (3/3) passed. |
| `ATTR001.C1.P2` | Milestone B: Implementation & provider chains (getters, methods, replacements, setters, providers, generic host/method, rest lanes) | DONE | COMPLETE | FOCUSED_TESTED | Lifted `AttributeChainLoweringUnimplemented` for fixed-shape and rest-lane instance chains/providers (`class_decl.rs`, `vm/attribute.rs`); fixed generic host staging (`session.rs`), staged conformance substitution (`machine.rs`), `TypeData::Pack` traversal (`associated.rs`), and runtime receiver type-env enrichment (`vm/attribute.rs`). `implementation_attributes_execute_chains_replacements_and_providers`, `implementation_attributes_preserve_generic_host_and_method_environments`, and `implementation_attributes_support_rest_lane_methods_and_replacements` passed. |
| `ATTR001.C1.P3` | Milestone C source-runtime closure: forwarding target evidence, bilateral caller/admission evidence, dynamic rest, class-side mediation, frozen class-wide publication closure | IN_PROGRESS | PARTIAL | UNVERIFIED | Started at `50a76699a` (documentation-only commit rebased onto `origin/feat-attributes`). T1 regressions reproduce: CV-01 forward fails with `BoundUndecided { constraint: 0 }` while resolving the target route; CV-04/06 loses the `BaseLeft` caller surface and falls back to dynamic `RuntimeLeft`. The P3 plan retains canonical call-environment recipes, schema 14/ABI 7, and all guards until focused source-runtime acceptance. |
| `ATTR001.C1.P4.1` | Milestone C (part 1): `LayoutSlot<R, T>` hidden-slot capability API (`reserve`, `layout`, `get`, `set`, `getOrInit`) | DONE | COMPLETE | FOCUSED_TESTED | Added `StaticValueData::LayoutSlot` (`static_value/store.rs`), wired `Op::Reserve` & `Op::ImplementationLayout` (`attribute_context.rs`), added `StaticConstantRuntimeDescriptor::LayoutSlot` & `Object::AttributeLayoutSlot`, seeded inherited/own hidden slot offsets with `Value::uninitialized_binding()` (`heap/class.rs`, `vm/api.rs`), added `ControlPhase::AttributeLayoutSlotInit` (`vm/control.rs`), and implemented `LayoutSlot.{get,set,getOrInit}` (`primitive/attribute_capability.rs`). `layout_slot_capabilities_support_lazy_memoization_inheritance_and_generics` passed. |
| `ATTR001.C1.P4.2` | Public registration catalog | COMPLETE | IMPLEMENTED | FOCUSED_TESTED | Telos and VM callers can discover committed entries. Frameworks own duplicate policy. Focused tests cover typed filtering, imported modules, initializer failure, duplicate keys, and GC. Registration persistence remains in P7. |
| `ATTR001.C1.P5` | Milestone D: physical `StorageRepresentation<T>`, scoped `StorageCell<P>`, logical class/data observation, Eq/Hash and GC | PROPOSED | NOT_STARTED | UNVERIFIED | Luna patch-grade plan depends on P3. Physical `P` remains private; source/reflection/Eq/Hash observe logical `T`; artifacts remain deferred to P7. |
| `ATTR001.C1.P7` | Milestone E/release closure: provenance reflection, semantic/executable artifact persistence, incremental fingerprints, differential equivalence, determinism and certification | PROPOSED | NOT_STARTED | UNVERIFIED | Luna patch-grade plan depends on P3/P5. Persists normalized recipes rather than live VM state, replays registration publication atomically, preserves schema 14/ABI 7, and owns final source/incremental/artifact equivalence. |
| `ATTR001.C1.P3` | Milestone C source-runtime closure: forwarding evidence, bilateral sends, dynamic rest, class-side and class-wide mediation | IN_PROGRESS | PARTIAL | UNVERIFIED | Started from `0604df3fcc879ffbab5afb84d280b0a2f3c218a4`. T1 regressions reproduce: CV-01 forward fails with `BoundUndecided { constraint: 0 }` while resolving the target route; CV-04/06 loses the `BaseLeft` caller surface and falls back to dynamic `RuntimeLeft`. T2 is stopped because no selected-target recipe is available at route admission; T4 is stopped because runtime overlay Packs are closed and cannot express the open rest contract; T6 is stopped because inherited-callable closure has no runtime projection that preserves descendant ownership. |

## Established invariants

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

Continue the three dependency-ordered Luna patch-grade plans:

1. `ATTR001.C1.P3` — close dynamic runtime correctness and supported shapes:
   target-correct forwarding evidence, bilateral per-orientation evidence,
   dynamic rest, class-side mediation and frozen class-wide publication closure.
2. `ATTR001.C1.P5` — implement physical storage representation and the
   logical-observation funnel, including scoped `StorageCell<P>`, data
   decomposition, Eq/Hash and GC.
3. `ATTR001.C1.P7` — reconcile provenance reflection, persist/import semantic
   and executable attribute recipes, add precise incremental fingerprints, run
   four-path source/incremental/artifact equivalence, determinism and final
   certification.

Do not begin P5 before P3's Milestone C gates pass, and do not stabilize artifact
schemas before P5's logical/physical semantics are accepted.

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

## Design approvals

- **P5.** The VM issues a receiver-and-slot `StorageCell<P>` scoped to the
  checked `read` or `write` activation. `initialize` produces the physical
  value before the slot becomes readable.
- **P7.** Executable schema 14 retains bytecode ABI 7. A new versioned
  module-owned semantic section preserves exact application and argument
  identities.
