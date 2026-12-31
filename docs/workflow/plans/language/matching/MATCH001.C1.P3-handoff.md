# MATCH001.C1.P3 Handoff

## Established Interfaces & Invariants

- **Executable Schema / ABI:** `EXECUTABLE_SCHEMA_V50 = 50` paired with `PORTABLE_BYTECODE_ABI_V22 = 22` (`184` portable opcodes, `Bytecode::VARIANTS = 185`).
- **Selector Wildcard Wire Tags (R2):** `SelectorBaseV1::Any = 3` (tag `2` remains reserved for `PortableSurfaceRestDomainV1::Declared`), `SelectorKindPatternV1::Any = 4`.
- **8-byte `Bytecode` Invariant:** `Bytecode::MatchCharRange(PackedCharRange)` stores two 24-bit little-endian Unicode scalar values in 6 bytes, preserving `size_of::<Bytecode>() == 8`. `PortableInstructionV1::MatchCharRange { min_scalar: u32, max_scalar: u32 }` remains unpacked on the wire.
- **Pure VM Pattern Executors:** All 14 methods live in `telos-core/src/vm/pattern_ops.rs` and perform zero user message sends.
  - `exec_slice_sequence_rest` allocates a fresh mutable `Array` (R7) and re-derives `Vector<T, N - start>` via `RuntimeTypingRegistry::intern_static_int` (R6).
  - `exec_try_get_map_static_key` descends `PersistentHashNode` directly in Rust using canonical primitive hashes and `crate::value::same_value_zero` (R8).
- **Runtime Selector Matching:** `RuntimeSelectorPattern::matches_selector(&self, selector: &Selector, interner: &Interner) -> bool` is available in `telos-core/src/heap/selector_pattern.rs`.

## Known Baseline Note

- `telos-core::heap::selector_pattern::tests::test_exact_getter_setter_structural_arity` fails because `SelectorPattern::named` rejects `Exact(Getter)`/`Exact(Setter)` since C0.P1. Reconcile in C5.P1 when selector patterns are finalized.

## Next Action

Execute `MATCH001.C1.P4`:
1. Bump `SEMANTIC_WORLD_SCHEMA_V78 -> V79` and `QUERY_FINGERPRINT_ABI_V6 -> V7`.
2. Extend `CallablePatternV1` (`12..=25`), `SelectorPatternSpecV1`/`SelectorKindPatternV1`, `CallableMatchGuardV1`, `CallableMatchTestResolutionV1` (`match_test_resolutions` trailing table, R10), and `CallablePatternSiteResolutionV1::checked_dynamic_boundary` while keeping `V8..=V78` backward-decodable.
3. Wire V79 export/import/roots/fingerprinting/phase_evidence/static_callable, replacing the temporary C1.P1 bridge at `telos-semantic/src/artifact/import.rs:7570`.
4. Expand `ExecutablePattern` and `MatchTestLoweringSpec` in `telos-core/src/modules/semantic_lowering.rs` and apply the nominal `...` projection fix.
5. Do NOT regenerate `artifacts/universe.telosc` in C1 (reserved for C8.P3 per R16).
