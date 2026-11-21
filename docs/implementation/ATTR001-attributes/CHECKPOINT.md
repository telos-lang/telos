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
| `ATTR001.C1.P0` | Reconcile `origin/feat-attributes` (`97e866519`), establish clean baseline, and land `codex/attributes-dynamic-slice-3` after fix round 1 | IN_PROGRESS | PARTIAL | FOCUSED_TESTED | Origin merge completed (`97e866519`, pushed to `origin/feat-attributes`); `dispatch.rs` target-env witness isolation verified; stale local WIP backed up (`scratch/wip-before-merge.patch`) and cleared; Slice 3 fix round 1 pending merge from `codex/attributes-dynamic-slice-3`. |
| `ATTR001.C1.P1` | Milestone A: Spec/lifecycle reconciliation, static config (`13s` / module function calls), provider preflight | DONE | COMPLETE | FOCUSED_TESTED | `Token::NumericSuffix` span split (`parser.rs`) + module-fn static eval (`machine.rs`); `PHASE_ORDER` aligned to `Layout → Implementation → Registration → Dynamic → DynamicClass`; spec docs reconciled; `privileged_attribute_reduces_labeled_configuration` (1/1), `attribute_plan` (10/10), `elaboration` (3/3) passed. |
| `ATTR001.C1.P2` | Milestone B: Implementation & provider chains (getters, methods, replacements, setters, providers, generic host/method, rest lanes) | DONE | COMPLETE | FOCUSED_TESTED | Lifted `AttributeChainLoweringUnimplemented` for fixed-shape and rest-lane instance chains/providers (`class_decl.rs`, `vm/attribute.rs`); fixed generic host staging (`session.rs`), staged conformance substitution (`machine.rs`), `TypeData::Pack` traversal (`associated.rs`), and runtime receiver type-env enrichment (`vm/attribute.rs`). `implementation_attributes_execute_chains_replacements_and_providers`, `implementation_attributes_preserve_generic_host_and_method_environments`, and `implementation_attributes_support_rest_lane_methods_and_replacements` passed. |
| `ATTR001.C1.P4.1` | Milestone C (part 1): `LayoutSlot<R, T>` hidden-slot capability API (`reserve`, `layout`, `get`, `set`, `getOrInit`) | DONE | COMPLETE | FOCUSED_TESTED | Added `StaticValueData::LayoutSlot` (`static_value/store.rs`), wired `Op::Reserve` & `Op::ImplementationLayout` (`attribute_context.rs`), added `StaticConstantRuntimeDescriptor::LayoutSlot` & `Object::AttributeLayoutSlot`, seeded inherited/own hidden slot offsets with `Value::uninitialized_binding()` (`heap/class.rs`, `vm/api.rs`), added `ControlPhase::AttributeLayoutSlotInit` (`vm/control.rs`), and implemented `LayoutSlot.{get,set,getOrInit}` (`primitive/attribute_capability.rs`). `layout_slot_capabilities_support_lazy_memoization_inheritance_and_generics` passed. |
| `ATTR001.C1.P4.2` | Public registration catalog | COMPLETE | IMPLEMENTED | FOCUSED_TESTED | Telos and VM callers can discover committed entries. Frameworks own duplicate policy. Focused tests cover typed filtering, imported modules, initializer failure, duplicate keys, and GC. Registration persistence remains in P7. |

## Established invariants

- `AttributeInvocationObject` (`telos-core/src/vm/attribute.rs`) is the single canonical VM-owned invocation frame ABI for both implementation-tier and dynamic-tier (`DeclarationInvocation`) frames.
- `materialize_single_conformance_slot_against` (`telos-core/src/vm/dispatch.rs`) binds witness recipes against explicit caller `RuntimeTypeEnvironmentId`, `RuntimeConformanceEnvironmentId`, and `DispatchWorldCapture`.
- `AttributeChainLoweringUnimplemented` and `AttributeRepresentationLoweringUnimplemented` guards (`telos-core/src/compiler/lib/class_decl.rs`) remain in place until their complete runtime paths pass end-to-end verification.

## Stable takeover interfaces

- Semantic target views and staging: `telos-semantic/src/attribute_staging.rs`, `telos-semantic/src/attribute_context.rs`
- Declaration transaction & frozen plans: `telos-core/src/compiler/attribute_plan.rs`, `telos-core/src/compiler/attribute_elaboration.rs`
- Runtime chain activation & frames: `telos-core/src/vm/attribute.rs`, `telos-core/src/primitive/attribute_capability.rs`
- Artifact barriers: `telos-core/src/artifact/capture.rs`, `telos-semantic/src/artifact/import.rs`

## Next action

1. Integrate Slice 3 on `feat-attributes` and finish fix round 1 there. The original worktree is preserved.
2. Complete P3 (dynamic mediation), then implement physical storage and artifact closure using the approved designs below.

## Design approvals

- **P5.** The VM issues a receiver-and-slot `StorageCell<P>` scoped to the
  checked `read` or `write` activation. `initialize` produces the physical
  value before the slot becomes readable.
- **P7.** Executable schema 14 retains bytecode ABI 7. A new versioned
  module-owned semantic section preserves exact application and argument
  identities.
