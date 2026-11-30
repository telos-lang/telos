# LANG011.C1.P1 Continuation Handoff

Continue the B0/B1 implementation in `/Users/altunhasanli/telos-lang/.worktrees/next` on branch `next`.
The active plan is `LANG011.C1.P1` (`docs/work/history/buildwork/impl/telos-buildwork-b0-implementation-plan.md`). Checkpoint state lives in `CHECKPOINT.md`.

---

## 1. Current State & Invariants

- **Branch / Worktree:** `next` in `/Users/altunhasanli/telos-lang/.worktrees/next`.
- **Base Revision:** `869aafc4e9273b21ed6ee07b3b71fcc91e36e2ae`.
- **Status:** `IN_PROGRESS / PARTIAL / BASELINE_BLOCKED`.
- **Universe Artifact:** `artifacts/universe.telosc` is modified in this worktree. The prior build log records a fresh canonical build installed with SHA-256 `fe74cea925d83c9260c21f7be5ec610b2d7af565fa8e30ad092ca1eba06e6f2a`; the current observed file hash is `c771746ea0f30f4d42d2139111e86e666a05708834f3c3121bb160cf1a749b2f`. Preserve the current file; do not restore it to the committed artifact. Verify its provenance before making a new certification claim.
- **Architecture Invariants (`INC-4`):**
  - Existential values use VM-private carrier `ExistentialCarrierObject` (`ValueTag::Existential = 14`).
  - Dedicated opcodes: `PackExistential` (131) and `InvokeExistentialRequirement` (132).
  - Hard transparency: `.class` unwraps receiver, `===` (`Same`) unwraps operands before comparison, and ordinary sends unwrap receiver on stack.
  - Zero-cost representation-free existential upcasts (`any Child -> any Parent` emits no bytecode).
  - Precomputed complete supertrait views interned in `RuntimeExistentialEvidence`.

---

## 2. Verified Work Completed in This Session (Step 6 / B0.4)

B0.4 is completely implemented and verified:
- **VM & Carrier:**
  - Defined `ExistentialCarrierObject` and `ValueTag::Existential`.
  - Added `RuntimeExistentialEvidenceRegistry`, `RuntimeExistentialEvidence`, and `RuntimeExistentialView`.
  - Added GC tracing for existential carrier contents and runtime evidence registry.
  - Transparent `.class`, `===`, and ordinary dynamic send unwrap delegation.
- **Bytecode & Container Codec:**
  - Added `Bytecode::PackExistential` and `Bytecode::InvokeExistentialRequirement`.
  - Portable codec in `telos-compiler-artifact` (`OperandDomainV1::ExistentialPack`, `OperandDomainV1::ExistentialRequirementInvocation`).
  - Executable container image round-trip and validation rules.
- **Lowering & Compiler:**
  - Added lowering for existential packs (`Exact`, `Assumed`, `Derived`, and `Union` with runtime class discriminators).
  - Substituted generic supertrait applications (`substitute_supertrait_ref`) so parent views are specialized (`Parent<Int>` vs `Parent<T>`).
  - Synthesized nested conformance environments for trait default method invocations through existentials.
  - Hooked `emit_existential_requirement_if_present` into `Expr::Call` and `Expr::MethodCall`.
- **Verification Suite:**
  - All 13 test functions (covering 15 acceptance matrix cases) in `telos-core/tests/core/execution/existential_runtime.rs` **PASS (100%)**:
    1. `test_01_concrete_pack_and_requirement_invocation`
    2. `test_02_generic_forwarded_evidence_pack_and_invocation`
    3. `test_03_derived_conditional_conformance_pack`
    4. `test_04_union_pack_with_runtime_discriminator`
    5. `test_05_and_06_upcast_and_inherited_requirement_invocation`
    6. `test_07_exact_generic_supertrait_application`
    7. `test_08_class_through_existential_equals_underlying_class`
    8. `test_09_and_10_sameness_ignores_carrier_allocation`
    9. `test_11_ordinary_send_through_existential_delegates_to_underlying_value`
    10. `test_12_carrier_survives_gc_and_traces_underlying_value`
    11. `test_13_default_method_calling_requirement_through_existential`
    12. `test_14_source_built_vs_artifact_loaded_round_trip`
    13. `test_15_malformed_artifact_existential_metadata_fails_closed`

---

## 3. Open Issues & Next Steps

1. **Set iteration lane (RESOLVED):** The root cause of the missing `ForIterationLoweringSpec` failure was determined: test fixtures used legacy `.new()` constructors (`Set<Int>.new()`), which failed member lookup on the nominal class object, typing the receiver as `TypeKnowledge::Unknown(DynamicMessageSend)`. Because unknown bindings refuse contract assumptions, `Statement::For` skipped lane resolution, failing compiler loop lowering. Test fixtures in `telos-core/tests/core/language/iteration.rs` have been updated to canonical primary call constructors (`Set<Int>()`, `Map()`, `List<Dynamic>()`, `Box<Int>()`) and `.iter`. Conformance of all Universe collections to `iter -> Cursor` / `CanonicalIterate` is verified.
2. **Universe `Narrow<B>` conformance block (RESOLVED):** Resolved the `ImplConformanceIncomplete` cold-analysis blocker in `packages/universe/src/typing/types.telos` by providing trait defaults for `Narrow<B>` (`narrow` and `admits`) per ratified `type-forms.md`.
3. **B0.7 source-denied artifact gate:** PASS after constructor cleanup. A fresh V14 artifact compiled SlotMap and the runtime test project in a source-denied process. The canonical source build rebuilt 181 modules with 0 reused; the generated artifact at `/tmp/telos-b0-next-20261108/post-validator/universe.telosc` has SHA-256 `83be4595cde1dbb1c96f67a1609de01a94247b33cb65fe520b1841cf0e6f2615`, matching `artifacts/universe.telosc`.
4. **Constructor fingerprint parity (RESOLVED):** INC-5 approved a V15 `Fingerprint128` record with explicit V14 u64 decode compatibility. The wire round-trip, semantic artifact import, source/artifact parity (205 constructor records), V15 source-denied execution, and V14 artifact source-denied compatibility checks pass. The canonical artifact is regenerated as V15 and verifies.
5. **B0.7 remaining work:** B0.5 combined-conformance checks, B0.6 naming migration, iteration getter retirement, constructor cleanup, constructor fingerprint parity, and focused `final`/`any` LSP hover/token checks are complete. The getter is `iter`; `.iterator` has no compatibility alias or user-facing diagnostic. Finish the remaining B0 parser, source-index, documentation-rendering, and runtime certification audit before starting B1.
6. **Sequence:** Close B0, then implement B1, then begin B2. B1/B2 work has not started in this handoff.

---

## 4. Key References
- Walkthrough: [`docs/implementation/LANG011-buildwork-b0-foundations/C1-b0-language-foundations/LANG011.C1.P1-step6-walkthrough.md`](LANG011.C1.P1-step6-walkthrough.md)
- Checkpoint: [`docs/implementation/LANG011-buildwork-b0-foundations/C1-b0-language-foundations/CHECKPOINT.md`](CHECKPOINT.md)
- Integration Tests: [`telos-core/tests/core/execution/existential_runtime.rs`](../../../../telos-core/tests/core/execution/existential_runtime.rs)
