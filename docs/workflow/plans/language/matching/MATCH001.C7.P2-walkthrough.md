# MATCH001.C7.P2 Walkthrough — Compiler-Owned `understands` & Guard Flow Refinement (`MC-GRD-04`, `R11`)

- **Program / Plan:** `MATCH001.C7.P2`
- **Completion State:** `IMPLEMENTED`
- **Verification State:** `FOCUSED_TESTED`

## What Changed

1. **Compiler-owned RHS validation (`telos-semantic/src/checker/expression.rs`):**
   - `RelationOp::Understands` in `synthesize_comparison_chain` validates that the RHS type is `Selector`, `SelectorPattern`, `Symbol`, `Any`, `Never`, or a union of valid RHS types; concrete non-selector RHS types (e.g., `Int`, `String`) emit `DiagnosticCode::TypeMismatch`.
   - Always produces `Bool` type (`EvidenceOrigin::Flow`).
2. **Positive `Understands` flow tracking (`telos-semantic/src/checker/flow/{predicate,transfer}.rs`, `checker/context.rs`):**
   - Added `FlowPredicate::Understands { binding: BindingId, selector: Box<str> }`.
   - `refine_flow_for_condition` extracts `Expr::ComparisonChain` `RelationOp::Understands` links on `truth == true` when the LHS is a local binding and the RHS is a static selector/symbol literal, applying `FlowPredicate::Understands` into `ctx.flow.facts` (automatically invalidated on binding mutation).
3. **Zero-dispatch runtime lowering (`telos-core/src/compiler/lib/expr.rs`, `vm/dispatch.rs`, `primitive/object.rs`):**
   - Replaced ordinary `emit_operator_send("understands", 1, ...)` with `emit_compiler_internal_operator_send("understands", 1, ...)`.
   - Intercepted `InvokeCompilerInternal(1, "understands(_)")` directly in `VM::invoke_compiler_internal_at` to call `crate::primitive::object::object_understands` without user method dispatch (`SURF-UNDERSTANDS-INTRINSIC`), preserving V50/ABI22 with zero new opcodes.
   - Extended `object_understands` to also accept `SelectorPattern` objects by matching against the receiver's class hierarchy via `Selector::try_decode_exact`.
4. **Bonus closure of residual `patterns/` fixtures (`84/86 -> 86/86`):**
   - Fixed fixed-length `Vector<T, N>` coverage inhabitation in `telos-semantic/src/checker/coverage/domain.rs` (use `declarations.form(&origin_decl)` instead of `store.nominal_type` when decrementing `N -> N - 1`, eliminating false `Uninhabited` / `MatchUnreachableArm` on `Vector<Int, 3>`).
   - Fixed opaque pattern child fallback in `telos-semantic/src/checker/pattern.rs` (`conservative_pattern_type`, tuple/sequence/symbolic-vector fallbacks use `ctx.store.any()` instead of `Object` so nested `TypeTest`s like `{ a: x is Int, b: is String }` on `Any` are not spuriously proven disjoint from `Object`).

## Verification Performed

- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::patterns::vector_sequence_pattern_remainder_stages_tuple_construction` — **PASS**
- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::patterns::record_pattern_with_nested_type_tests_on_any_scrutinee` — **PASS**
- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::patterns::understands_rejects_non_selector_rhs_and_accepts_selector_and_symbol` — **PASS**
- `patterns/type_tests/recursive_type_tests.telos` — **PASS**
- `patterns/collections/sequences_list_array_vector.telos` — **PASS**
- `patterns/guards/` (all 8 fixtures, including `guard_understands_refinement.telos` with `HostileSpoofer` override, `guard_closure_upvalue_rollback.telos`, `guard_flow_refinement_is_and_matches.telos`, `guard_abrupt_return_and_throw.telos`, `guard_mutation_invalidation_runtime.telos`, `guard_non_trivial_proven_true_side_effect.telos`, `guard_or_pattern_and_nested_bindings.telos`, `rollback_and_order.telos`) — **8/8 PASS**
