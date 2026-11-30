# K04 Specialization, Associated-Type Projection & Conformance Evidence Receipt

**Date:** 2026-11-30  
**Scope:** K04 continuation — behavior-specialized reflection resolution, trait `TypeConstructor` materialization, interception conformance-evidence transport, and checked-entry / dynamic dispatch stabilization.

## Summary of Changes

1. **Behavior-specialized `MethodTable` / `DynamicRoute` observation**
   - Retained `behavior: ClassId` on `Heap` (`MethodTableMetadata`, GC-traced alongside captured arms) and `behavior: Option<ClassId>` on `DynamicRouteSnapshot` (GC-traced in `heap/trace.rs`).
   - Threaded `receiver_type = class_behavior_runtime_type(vm, behavior)` through `resolve_observed_methods`, `fix_descriptor_route_generics`, `route_arm_environment_with_receiver`, and `instantiated_selection_signature`, and validated conformance constraints on admitted observational candidates.
2. **Trait `TypeConstructor` / `BoundDescriptor::Conforms` materialization**
   - Registered trait declarations from `SemanticSnapshot::trait_headers` into `RuntimeTypingRegistry` during module materialization (`modules/materialize.rs`), Universe artifact materialization (`artifact/materialize.rs`), and source bootstrap (`vm/bootstrap.rs`).
   - Added `Materializer::build_trait_constructor` in `typing/descriptor_materialize.rs` to materialize `TypeConstructor` with `DeclarationForm::Trait(supertraits)` and trait generic parameters/bounds from loaded semantic snapshot `TraitSurface` / `TraitHeader` authority while preserving bundle-only `plan_constructor` behavior.
3. **Interception & dynamic dispatch stabilization**
   - Fixed `VM::interception_proceed` (`vm/interception.rs`) to pass `resolved.conformance_environment` instead of `RuntimeConformanceEnvironmentId::EMPTY` when activating the target arm.
   - Mapped `TypeData::Callable` receivers to `Closure` in `specialize_callable_ref_environment` (`typing/runtime_conformance.rs`).
   - Scoped runtime environment synthesis in `vm/send.rs` so unchecked native sends and unsaturated intrinsic capabilities (`Transformation`, `Proceed`) with empty environments do not falsely fail polymorphic witness-free constraints, and guarded `value_contract_admits` in `check_checked_entry_arguments` with `contract.has_lanes()`.
   - Cleaned up unused migration helpers (`instantiate_route_arm`, `instantiate_route_arm_against`, `select_instantiated_route_arm`, `plan_runtime_base_node`, `SpecializedCallableEnvironment::leaf_method`, and `#[cfg(test)]` on `install_semantic_metadata_bundle`).
4. **K04 test coverage**
   - Fixed `User` field/initializer and labeled `Pack` syntax in `telos-core/tests/core/language/k04_specialization_conformance.rs` and added `interception_preserves_specialized_owner_and_conformance_evidence`.

## Verification Performed

All commands run serially with `RUSTFLAGS=''` and `-- --test-threads=1`:
- `cargo test -p telos-core --test core language::k04_specialization_conformance`: **6 passed, 0 failed**
- `cargo test -p telos-core --lib descriptor_plan`: **26 passed, 0 failed**
- `cargo test -p telos-core --lib primitive::message`: **5 passed, 0 failed**
- `cargo test -p telos-core --lib primitive::route_reflection`: **1 passed, 0 failed**
- `cargo test -p telos-core --test core reflection_conformance`: **10 passed, 0 failed**
- `cargo test -p telos-core --test core typed_dispatch`: **11 passed, 0 failed**
- `cargo test -p telos-core --test core language::typed_interception::transforming_proxy_returns_the_selected_exposed_arm_result`: **1 passed, 0 failed**
- `cargo test -p telos-core --test core language::typed_interception::checked_generic_send_checks_the_instantiated_caller_result`: **1 passed, 0 failed**
- `cargo test -p telos-core --test core language::typed_interception::escaped_continuation_runs_fresh_target_sends_after_the_handler_returned`: **1 passed, 0 failed**
