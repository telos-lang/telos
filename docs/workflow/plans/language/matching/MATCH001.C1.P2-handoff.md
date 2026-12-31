# Handoff — `MATCH001.C1.P2` -> `MATCH001.C1.P3`

- **Completed Plan:** `MATCH001.C1.P2` (Stack-Safe Coverage Core, Multi-Witness Reconstruction & Live-Matrix ORs)
- **Next Plan:** `MATCH001.C1.P3` (14 Pure Pattern VM Opcodes `tags 171..=184` & Executable Schema `V50` / `PORTABLE_BYTECODE_ABI_V22`)

---

## 1. Current State

- `CoverageEngine` is stack-safe on the default thread stack, enforces sticky `Blocked` (**R14**), collects up to 8 column-aligned witnesses, and evaluates `Pattern::Or` alternatives against the live `prior_matrix`.
- All 11 `checker::coverage` unit tests and 38 `adts::matching::exhaustiveness` integration tests pass.
- All 4 modified files (`subject.rs`, `usefulness.rs`, `pattern.rs`, `expression.rs`) are formatted cleanly.

## 2. Next Steps (`MATCH001.C1.P3`)

1. Bump `EXECUTABLE_SCHEMA` `V49 -> V50` and `PORTABLE_BYTECODE_ABI` `V21 -> V22` in `telos-compiler-artifact/src/executable/`.
2. Add the 14 pure pattern opcodes (`tags 171..=184`) to `OPCODE_MANIFEST_V1`, codec, and validator (including `MatchCharRange` surrogate/order check, `SliceTupleRest` `mode <= 2`, `MatchSequenceShape` `owner_mask in 1..=7`).
3. Add `SelectorBasePatternV1::Any = tag 3` (**R2** — reserve tag `2` forever for `PortableSurfaceRestDomainV1::Declared` with a unit test rejecting tag `2`) and `SelectorKindPatternV1::Any = 4`.
4. Implement `RuntimeSelectorBase::Any` / `RuntimeSelectorKindPattern::Any` / `RuntimeSelectorPattern::matches_selector` and the 14 VM opcodes in `telos-core` (`bytecode.rs`, `disasm.rs`, `opcode_stats.rs`, `vm/pattern_ops.rs`, `vm/dispatch.rs`) following **R6** (`Vector<T, N-start>` overlay typing), **R7** (fresh mutable `ArrayObject::from_vec`), and **R8** (pure-Rust `SameValueZero` in `TryGetMapStaticKey`).
5. Verify with `cargo test -p telos-compiler-artifact --lib executable::instruction::tests`, `cargo test -p telos-compiler-artifact --test executable_image_codec_test`, and `cargo check --workspace --all-targets`.
