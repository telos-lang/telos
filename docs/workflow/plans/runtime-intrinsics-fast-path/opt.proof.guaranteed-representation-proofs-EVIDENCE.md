# opt.proof.guaranteed-representation-proofs — Canonical-domain publication and remaining provenance gate

## Implemented

Selected call lowering publishes Guaranteed { shape, basis: CanonicalDomain } only when the existing exact canonical callable binding independently proves its unary receiver domain, and the proven call boundary, attribute/interception, specialization, caller-authority and environment gates all pass. Four Float-owned getters, Bool.not and twelve Char-owned getters/predicates have this qualification. Number-owned typed Float arms, Int operations and structural storage operations stay guarded. No new portable schema or representation tags are introduced.

The compiler emits RuntimeIntrinsic without a normal miss continuation. Portable semantic rows retain the explicit basis. Artifact admission checks exact callable identity, operation, shape, coverage, authority, authenticated Universe anchor and opcode/proof agreement. The VM publishes the same result as the guarded lane.

## Important distinction: domain versus operand provenance

A callable's canonical domain is necessary but not sufficient to establish the physical representation of an arbitrary operand in a source-free executable. The existing stack validator validates stack height and control flow, not the type or tag of every producer. The package hostile-mutation fixture demonstrates this concretely: a well-formed FloatIsFinite canonical proof attached to a Nil producer is accepted by the metadata validator. A direct invocation of the unconditional runtime handler with the corresponding non-Float operand rejects it, preserving the stack.

Consequently the unconditional opcode retains the physical tag/depth check in release builds. It has no normal fallback edge; an invalid operand is an internal representation invariant error. This is a conservative intermediate implementation, not fulfillment of opt.proof.guaranteed-representation-proofs's zero-guard performance target. The unchecked extraction helpers remain unused for these sites.

Removing that last check requires independently establishing operand-domain membership at each opcode use. The next design must cover parameter admission (including host and native entry), instruction producers, local/upvalue aliasing, branch merges, resumed frames, wrappers/existentials, and formal source-free verification or explicit runtime boundary checks. A portable canonical callable row alone cannot serve as that certificate. Do not silently substitute a producer/range proof under the CanonicalDomain label.

## Checked-entry zero-guard slice (2026-12-07)

A narrow zero-guard execution slice now runs for unary `Float`, `Bool`, and `Char` `Guaranteed(CanonicalDomain)` sites whose operand is loaded by `GetLocal(slot)` from an immutable callable entry local.

- **Scope and fail-closed rules**: `materialize_runtime_intrinsic_entry_guards` authorizes a site only when `entry_slots > 0` (module initializers use `0`), the chunk contains no `Bytecode::Closure`, the intrinsic IP is not an independent CFG entry (`ip > 0 && !cfg.is_independent_entry(ip)`), the preceding instruction is `GetLocal(slot)` inside `callable_entry_slots()`, and `slot` has no `SetLocal(slot)` or `ReserveScratchLocal`/`ReleaseScratchLocal` at `<= slot`. It runs after `fuse_superinstructions()`, `prepare_invoke_sites()`, and `materialize_runtime_intrinsics()` in both source compilation and source-free artifact materialization. No portable schema or certificate was added.
- **Activation boundary and per-IP privilege**: `VM::push_frame` calls `validate_runtime_intrinsic_entry_guards(&frame)` before appending the frame and rejects mismatched host carriers with `RuntimeError::Type`. `execute_runtime_intrinsic_at` (and opt.bytecode.predicate-branch-fusion fused execution) checks `chunk.runtime_intrinsic_unchecked_shape_at(ip)` before calling the allowlisted unchecked unary extractors (`FloatIsFinite`, `FloatIsNaN`, `FloatIsInfinite`, `FloatAbs`, `BoolNot`, and the 12 `Char` operations). Calling `execute_runtime_intrinsic` without IP provenance keeps the defensive carrier check.
- **Safety audit**: `ParameterShape::callable_entry_slots()` (`1 + fixed_positionals + fixed_labels.len() + rest.is_some()`) matches receiver/argument slot layout; slot `0` is always reserved for the receiver in `compiler/lib/mod.rs`; `bytecode.rs` has no other slot-mutating or slot-shifting opcodes besides `SetLocal`, `ReserveScratchLocal`, and `ReleaseScratchLocal`; `Bytecode::Closure` prototypes are excluded conservatively; jumping to `ip - 1` (`GetLocal(slot)`) still loads the immutable entry local.

## Verification

- `entry_domain_local_provenance_is_narrow_and_fail_closed`: passed (constant, `SetLocal`, `ReserveScratchLocal`, `Closure`, non-entry local, and independent CFG entry all fail closed).
- `entry_domain_guard_rejects_wrong_host_carrier_before_frame_execution`: passed (`push_frame` rejects `Int` on `Bool` entry slot with `Runtime(Type { expected: "Bool", found: "int" })`; valid `Bool` records `guaranteed_guard_elisions == 1`).
- `canonical_domain_unconditional_execution_rejects_wrong_operand_carriers`: passed (direct `execute_runtime_intrinsic` without per-IP provenance still rejects wrong carriers).
- Float unary selected-getter differential (`m8_float_unary_selected_getters_differential`): passed (`guaranteed_guard_elisions == attempts` across all four getters).
- Bool/Char immediate differential (`m8_bool_char_immediate_differential`): passed (`guaranteed_guard_elisions == attempts` across all 13 operations).
- Float source-free package (`m8_float_intrinsics_survive_source_free_package_loading`): passed (4 unary operations show `guaranteed_guard_elisions == 1`; binary operations stay `0`).
- Bool/Char source-free package (`canonical_bool_char_intrinsics_survive_source_free_package_loading`): passed (`attempts == 13`, `fast_hits == 13`, `representation_misses == 0`, `generic_fallbacks == 0`, `allocations == 0`, `guaranteed_guard_elisions == 13` for both source and source-free artifact execution).
- Hostile admission matrix: canonical Float domain accepted; wrong shape, forged Int guarantee, and opcode/proof mismatch rejected.

## Remaining

General arbitrary-producer operand provenance (non-entry locals, constants, upvalues, branch merges, resumed frames) is still open. Release-mode assembly inspection and guarded/unconditional timing on a quiet host remain open. Keep opt.proof.guaranteed-representation-proofs open and do not claim M11 or M6 performance gates are closed.
