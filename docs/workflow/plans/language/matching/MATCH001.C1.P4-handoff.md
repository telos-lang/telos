# MATCH001.C1.P4 Handoff (`MATCH001.C1` Complete)

## Established Interfaces & Invariants

- **Single Schema Cut Locked (R16):**
  - `SEMANTIC_WORLD_SCHEMA_CURRENT = V79` (`telos-compiler-artifact/src/semantic/world.rs`)
  - `QUERY_FINGERPRINT_ABI_CURRENT = V7` (`telos-compiler-artifact/src/header.rs`)
  - `EXECUTABLE_SCHEMA_V50 = 50` / `PORTABLE_BYTECODE_ABI_V22 = 22` (`telos-compiler-artifact/src/executable/mod.rs`)
  - Backward decoding preserved for `V8..=V78` (`CallableMatchGuardFieldV1`, `CallableDynamicBoundaryFlagV1`, `CallableMatchTestTableV1` decode as `None`/`false`/empty on `< V79`).
- **Selector Wildcard Tags (R2):** `SelectorBasePatternV1::Any = 3` (tag `2` reserved forever for `PortableSurfaceRestDomainV1::Declared`), `SelectorKindPatternV1::Any = 4`.
- **Match-Test Persistence (R10):** `CallableAnalysisRecordV1/V2::match_test_resolutions` (`CallableMatchTestTableV1`) round-trips end-to-end into `CallableAnalysis::match_test_resolutions`; the C1.P1 `Arc::new(Default::default())` bridge in `telos-semantic/src/artifact/import.rs` is removed.
- **Nominal Product `...` Projection:** Fixed in `telos-core/src/modules/semantic_lowering.rs` (`!product.has_rest` check + duplicate component rejection).
- **`artifacts/universe.telosc`:** Untouched in C1; regenerate once in `MATCH001.C8.P3` per R16.

## Remaining Note for Feature Checkpoints

- In `telos-semantic/src/artifact/export/proof.rs`, `GeneralTypeTest`, `TupleV2`, `RecordV2`, `Sequence`, and `MapV2` wire tags are defined and imported in `import/proof.rs`; switch the remaining legacy export arms (`export/proof.rs`) onto those V79 variants alongside the feature checkpoints `C2`–`C4` (along with `ExecutablePattern` expansion in `semantic_lowering.rs` and `compiler/lib/patterns.rs`).
- Pre-existing baseline test failure `telos-core::heap::selector_pattern::tests::test_exact_getter_setter_structural_arity` (C0.P1 `IncompatiblePatternKind`) should be reconciled in `C5.P1`.

## Next Action

Begin **`MATCH001.C2`** (Literals, Ranges & ORs end-to-end):
- `C2.P1`: Semantic checking & static evaluation for literals, integer/char ranges, and OR patterns.
- `C2.P2`: `Bool` / `BigInt` / `Char` interval coverage integration.
- `C2.P3`: Expand `ExecutablePattern` and emit pure `MatchIntRange` / `MatchCharRange` / literal / OR bytecode in `telos-core`.
