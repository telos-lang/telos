# MATCH001.C1.P3 Walkthrough — 14 Pure Pattern VM Opcodes & Executable Schema V50 / ABI V22

- **Plan:** `MATCH001.C1.P3`
- **Completion State:** `IMPLEMENTED`
- **Verification State:** `FOCUSED_TESTED`

## Summary of Changes

1. **`telos-compiler-artifact` (Executable Schema V50 / `PORTABLE_BYTECODE_ABI_V22`):**
   - `src/executable/mod.rs`: Added `EXECUTABLE_SCHEMA_V50 = 50` and `PORTABLE_BYTECODE_ABI_V22 = 22`.
   - `src/executable/constant.rs`: Added `SelectorBaseV1::Any = 3` (R2; tag `2` reserved for `PortableSurfaceRestDomainV1::Declared`) and `SelectorKindPatternV1::Any = 4`.
   - `src/executable/instruction.rs`: Added all 14 Fallthrough opcodes (`171..=184`) to `PortableInstructionV1` and `OPCODE_MANIFEST_V1`.
   - `src/executable/compatibility.rs`, `src/executable/image.rs`, `src/container.rs`: Added `current_v50`, `requires_executable_schema_v50()`, V50/ABI22 pairing, downgrade rejection, and V50 admission.

2. **`telos-core` (Bytecode, Validation, Typing Helper, Selector Pattern Matching & Pure VM Executors):**
   - `src/bytecode.rs`: Added all 14 opcodes (`tags 171..=184`, `Bytecode::VARIANTS = 185`). Added `PackedCharRange` (6 bytes, two 24-bit little-endian scalars) so `Bytecode::MatchCharRange(PackedCharRange)` preserves the `assert!(size_of::<Bytecode>() == 8)` invariant.
   - `src/artifact/instruction.rs`: Wired bidirectional `Bytecode <-> PortableInstructionV1` for `171..=184`, packing/unpacking `PackedCharRange`.
   - `src/artifact/validate.rs`: Admitted V50/ABI22, gated `requires_executable_schema_v50()`, added stack-effect and operand-domain checks (`MatchCharRange` ordering/non-surrogate, `SliceTupleRest` mode `<= 2`, `MatchSequenceShape` `owner_mask` in `1..=7`), and added `ExecutableValidationError::MalformedInstruction`.
   - `src/artifact/{project.rs, materialize.rs, semantic_materialize.rs, capture.rs}`: Wired `SelectorBaseV1::Any` / `SelectorKindPatternV1::Any` and V50 capture selection.
   - `src/heap/selector_pattern.rs`: Added `RuntimeSelectorPattern::matches_selector(&self, selector: &Selector, interner: &Interner) -> bool` (supporting `Any` base/kind, `Subscript`, `Named`, prefix/suffix/gap) using `interner.lookup`, plus unit test `matches_selector_checks_base_kind_and_wildcards`.
   - `src/typing/registry.rs`: Added `RuntimeTypingRegistry::intern_static_int(&mut self, value: i64)` so `SliceSequenceRest` on `Vector<T, N>` can always intern `N - start` even when no existing metadata pool contains `StaticInt::Small(new_len)`.
   - `src/vm/pattern_ops.rs` (**NEW**): Implemented all 14 pure VM methods (`exec_match_int_range`, `exec_match_char_range`, `exec_match_selector_pattern`, `exec_match_tuple_shape`, `exec_check_tuple_label_at`, `exec_slice_tuple_rest`, `exec_match_record_shape`, `exec_try_get_record_field`, `exec_slice_record_rest`, `exec_match_sequence_shape`, `exec_get_sequence_element`, `exec_slice_sequence_rest`, `exec_match_map_shape`, `exec_try_get_map_static_key`) with zero user sends, `vm.temp_roots` rooting across allocations, fresh mutable `Array` slicing (R7), `Vector<T, N - start>` overlay re-derivation (R6), and pure-Rust HAMT lookup with `SameValueZero` (R8).
   - `src/vm/dispatch.rs`: Wired all 14 dispatch arms, unpacking `PackedCharRange` and widening `u16 -> u32` for sequence ops.

## Verification Performed

- `cargo test -p telos-compiler-artifact --lib executable::instruction::tests` — **4 passed; 0 failed**
- `cargo test -p telos-compiler-artifact --test executable_image_codec_test` — **59 passed; 0 failed**
- `cargo test -p telos-core --lib heap::selector_pattern` — **6 passed; 1 failed** (pre-existing baseline failure `test_exact_getter_setter_structural_arity`: C0.P1's `SelectorPattern::named` rejects `Exact(Getter)`/`Exact(Setter)` with `IncompatiblePatternKind`; our new `matches_selector_checks_base_kind_and_wildcards` passed)
- `cargo check --workspace --all-targets` — **exit 0** (0 errors)
- Selective `rustfmt --edition 2024 --config skip_children=true` applied to touched `telos-core` files.

## Residual / Baseline Failures

- `telos-core::heap::selector_pattern::tests::test_exact_getter_setter_structural_arity`: Class D (pre-existing C0.P1 selector algebra tightening; unrelated to C1.P3).
