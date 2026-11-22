---
id: ATTR001.C1.P3
kind: walkthrough
status: DONE
completion: COMPLETE
verification: FOCUSED_TESTED
---

# ATTR001.C1.P3 Walkthrough — Source-Runtime Closure

## Summary of Changes
1. **Canonical phase order & P0 range diagnostics (`ATTR001.C1.P0` closure):**
   - Moved canonical `PrivilegedProtocol::PHASE_ORDER` (`Layout -> Implementation -> Registration -> Dynamic -> DynamicClass`) and `Ord`/`PartialOrd` via `phase_rank` into `telos-semantic/src/attribute_staging.rs`; removed duplicate compiler `PHASE_ORDER` in `telos-core/src/compiler/attribute_elaboration.rs`.
   - Added `SourceRange` to `PlanConflict::PendingProviderUnsatisfied` (`telos-core/src/compiler/attribute_plan.rs`).
2. **`InheritedAlias` runtime cycle safety & non-attribute `OpenPack` coverage:**
   - Added `visited_aliases` cycle guard in `flatten_method_attribute_chain` (`telos-core/src/vm/attribute.rs`) and `resolve_inherited_alias_leaf` + `lookup_method_in_hierarchy` hardening (`telos-core/src/vm/dispatch.rs`).
   - Added non-attribute `open_pack_membership_validates_fixed_elements_and_typed_remainders` test (`telos-core/src/typing/membership.rs`).
3. **Inherited effective route artifact support & Universe bootstrap:**
   - Fixed pre-existing compile errors on HEAD (`FrozenDispatchImportError::DuplicateEffectiveRoute` in `telos-semantic/src/artifact/import.rs`, stale `AttributeChainLoweringUnimplemented` arm in `telos-core/src/diagnostics/compiler.rs`, type annotation in `telos-core/src/vm/interception.rs`).
   - Prevented unused inherited route aliases from introducing cross-module cycles (`telos-core/src/modules/semantic_lowering.rs`, `telos-core/src/modules/compile.rs`) by emitting inherited route aliases only when `has_local_arm || has_class_wide_mediation`.
   - Added `InheritedAliasTargetV1` and `MethodBodyV1::InheritedAlias` under `EXECUTABLE_SCHEMA_V14` / `PORTABLE_BYTECODE_ABI_V7` (`telos-compiler-artifact/src/executable/{constant.rs, image.rs}`, `telos-core/src/artifact/{capture.rs, validate.rs, materialize.rs}`).
   - Fixed `project_universe_static_constants` (`telos-core/src/artifact/materialize.rs`) to also project `effective_route_arms` and `inherited_route_aliases` so `Float::**` arm materialization resolves cleanly when loading `artifacts/universe.telosc`.

## Focused Verification Performed
- `RUSTFLAGS='' cargo test -p telos-semantic --lib attribute_staging -- --nocapture`: 4 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-semantic --lib effective_route -- --nocapture`: 7 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-core --lib attribute_plan -- --nocapture`: 12 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-core --lib vm::attribute::tests -- --nocapture`: 4 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-core --test core compiler_attribute_staging::elaboration::semantic_hook_execution_runs_registration_before_failing_dynamic_phase -- --nocapture`: 1 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-core --test core compiler_attribute_staging::pending_provider_defers_concrete_getters_and_preserves_abstract_requirements -- --nocapture`: 1 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-compiler-artifact --test executable_image_codec_test -- --nocapture`: 34 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-core --lib typing::membership::tests::open_pack -- --nocapture`: 1 passed; 0 failed (rebuilt and reloaded `artifacts/universe.telosc`).
- `RUSTFLAGS='' cargo test -p telos-core --test core modules_universe::dynamic_attribute -- --nocapture`: 3 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-core --test core modules_universe::bilateral_dynamic_attribute_ -- --nocapture`: 2 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-core --test core modules_universe::class_wide_attribute_ -- --nocapture`: 2 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-core --test core modules_universe::dynamic_rest_ -- --nocapture`: 2 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-core --test core modules_universe::dynamic_generic_rest_ -- --nocapture`: 1 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-core --test core modules_universe::implementation_attributes -- --nocapture`: 4 passed; 0 failed.
- `RUSTFLAGS='' cargo test -p telos-core --test core modules_universe::layout_slot_capabilities_support_lazy_memoization_inheritance_and_generics -- --nocapture`: 1 passed; 0 failed.

## Baseline / Deferred Failures (Class D)
- `telos-compiler-artifact --lib` (`30 passed; 1 failed`): `every_portable_opcode_variant_round_trips_and_matches_the_manifest` fails at `assert_eq!(variants.len(), 142)` due to pre-existing `143 => BuildFrozenArray`.
- `telos-core --test core attribute_forwarding` (`5 passed; 1 failed`): `complete_rest_forward_preserves_original_and_accepts_changed_shape` fails in static checking with `route.uncovered` for `*(from)` on `original * 100` (`let call: Dynamic = invocation` keeps static flow type `DeclarationInvocation`, so `call.forward` returns `Arm::Result`, `<Arm as CallSite>::4`, rather than `Dynamic`). No checker files changed after `eb20fedcf`.
