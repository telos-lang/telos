---
id: ATTR001.C1.P7
kind: handoff
status: IN_PROGRESS
completion: PARTIAL
verification: PARTIAL
head_commit: c0fc3fe92
branch: feat-attributes
next_action: Resolve the two remaining failures in attribute_artifact_equivalence.rs, expand Phase 9 coverage, and run serial workspace certification.
---

# ATTR001.C1.P7 Continuation Handoff — Known Remaining Failures

- **Master plan:** [plan.md](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/docs/spec/arch/attributes/plan.md)
- **Owning checkpoint:** [CHECKPOINT.md](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/docs/implementation/ATTR001-attributes/CHECKPOINT.md)
- **Pre-existing unrelated working-tree files (leave untouched):**
  - [lru.telos](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/packages/weave/src/attributes/lru.telos)
  - [memoize.telos](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/packages/weave/src/intercept/memoize.telos)

---

## 1. Current Status Summary

Phases 7 and 8 are implemented in the working tree, and Phase 9's integration suite ([attribute_artifact_equivalence.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/tests/core/modules/attribute_artifact_equivalence.rs), wired in [mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/tests/core/mod.rs)) has 2 of 4 tests passing:

- `hostile_attribute_artifact_matrix_rejects_before_vm_mutation` — **PASSED**
- `attribute_artifact_build_is_deterministic_and_preserves_undecorated_fast_path` — **PASSED**
- `four_path_equivalence_implementation_dynamic_and_hidden_slots` — **FAILED**
- `four_path_equivalence_storage_representation_and_reflection_provenance` — **FAILED** (latest edit unverified; run cancelled before completion)

---

## 2. Known Remaining Failures (Active Work)

### 2.1 `four_path_equivalence_implementation_dynamic_and_hidden_slots`
- **Location:** [attribute_artifact_equivalence.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/tests/core/modules/attribute_artifact_equivalence.rs#L117-L118)
- **Observed failure:** Path A (clean source) and Path B (incremental edit) pass, then `build_full_package_telosc(&provider_dir, &universe, &[], &limits)` panics with:
  ```text
  Artifact(LimitExceeded("module payload item budget exceeded"))
  ```
- **Diagnostic findings:**
  - The error string `"module payload item budget exceeded"` is emitted only at [module_world.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-compiler-artifact/src/module_world.rs#L115) inside `impl<T: Wire> Wire for Vec<T>::read` when `count > T::collection_limit(&input.limits) || count > input.reader.remaining() || count > input.items_left`.
  - During `build_full_package_telosc` -> `freeze_full_package` ([package_executable.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/package_executable.rs#L313)), `AttributeArtifactSectionV1::decode` decodes `existing_attributes` (encoded via `AttributeArtifactSectionV1::encode_with_project_inventory` in [package_artifact.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/package_artifact.rs#L200)).
  - Simpler attribute packages (`hostile_attribute_artifact_matrix_rejects_before_vm_mutation` and `attribute_artifact_build_is_deterministic_and_preserves_undecorated_fast_path`) decode cleanly, so the failure is specific to what `attrprov.lib` encodes in `semantic_modules` (`MemoCount` with `LayoutSlot` static value, `AddOffset`, `ScaleArg`, and `DynamicBump` with constrained `DeclarationIntercept` conformance evidence).
- **Next step:** Pinpoint which `Vec<T>::read` in `AttributeArtifactSectionV1::decode` trips [module_world.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-compiler-artifact/src/module_world.rs#L114-L116) (check wire round-trip symmetry or `semantic_world_schema: None` at [attribute.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-compiler-artifact/src/attribute.rs#L629) for any embedded `semantic/world.rs` wire types).

### 2.2 `four_path_equivalence_storage_representation_and_reflection_provenance`
- **Location:** [attribute_artifact_equivalence.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/tests/core/modules/attribute_artifact_equivalence.rs#L346-L365)
- **Observed failures before latest edit:**
  1. `MethodTable::lookup` / `resolve` requires `Selector` (`Selector.parse("balance").unwrap`), not `Symbol` (`#balance`).
  2. `Pack` in [pack.telos](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/packages/universe/src/pack.telos#L38-L48) exposes `positionalSize` and `positionalView`, not `positionalAt(_)` or `positionalCount`.
  3. Matching on `Account.methods.lookup(...).positionalView` made `m` and `m.descriptor.attributeApplications` `Dynamic`, triggering `Error match.analysis.blocked: match analysis could not establish executable coverage` on the inner `match` (and `panic` was unresolved in the default prelude).
- **Latest unverified edit:** Updated `consumer_main` in [attribute_artifact_equivalence.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/tests/core/modules/attribute_artifact_equivalence.rs#L346-L365) to use `Account.methods.resolve(Selector.parse("balance").unwrap, typeArguments: Pack(), for: Pack())` (returning `Option<DynamicMethod>` per [dynamic_route.telos](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/packages/universe/src/reflect/dynamic_route.telos#L63-L67)) so `m.descriptor.attributeApplications` is statically typed as `PositionalPack<AttributeApplicationDescriptor>`. The test run was cancelled before completion, so this edit is **unverified**.
- **Next step:** Run:
  ```sh
  RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --test core attribute_artifact_equivalence
  ```

---

## 3. Known Pre-Existing Baseline Failures (Class D — Do Not Fix Unless Regressed)

- `language::compiler_lowering_scenarios::undeclared_assignment_cannot_add_a_field_layout_slot` — observed failing with `Error field.not_declared: field '_inferred' is not declared on 'Missing'` during `cargo test -p telos-core --test core layout_slot`.
- Prior handoff / checkpoint also notes pre-existing baseline failures in:
  - `modules_universe::` (`boot_01`, `builtin_client`, `curated_prelude`, `attribute_reflection_exposes_`, `late_code`, `class_wide_inherited_forward_preserves_reordered_generic_evidence`)
  - `attribute_forwarding::complete_rest_forward`
- During final workspace certification, verify that no new failures appear outside this baseline set.

---

## 4. Remaining Phase 9 & Certification Checklist

1. **Fix & verify `attribute_artifact_equivalence.rs`:**
   - Resolve the 2 failures in §2.
   - Expand coverage for remaining Phase 9 items:
     - Production `telosc` `QueryKey::AttributePublication` round-trip via `CanonicalSemanticQueryImage` freeze and source-free import.
     - Remaining T1–T15 features across `A = B = C = D` (generic mediator + conformance witness, rest/open `Pack`, forwarding & nested forwarding, bilateral direct/reflected orientation, class-side & class-wide inherited mediation, registration catalog, generic represented field, represented data component, logical `Eq`/`Hash`, generic logical type reflection, viewer-filtered declaration/storage reflection).
     - Remaining T19 hostile cases (resource-limit exceedance on `ATTRIBUTES`, bad `AttributeArtifactSectionV1` source ordinal / digest / fingerprint / application identity).
     - Explicit undecorated fast-path assertion on emitted bytecode/prototype (`AttributeInvocation` not constructed on undecorated sends).
2. **Run serial workspace certification:**
   ```sh
   cargo fmt --all -- --check
   RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --workspace --all-targets
   RUSTFLAGS='' RUSTC_WRAPPER='' cargo test --workspace --all-targets
   RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy --workspace --all-targets -- -D warnings
   git diff --check
   ```
3. **Close out maintenance & records:**
   - Run `graphify update .` after final code edits.
   - Apply `.agents/skills/sloptrim/SKILL.md` to final prose deliverables.
   - Update [CHECKPOINT.md](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/docs/implementation/ATTR001-attributes/CHECKPOINT.md), write `docs/implementation/ATTR001-attributes/ATTR001.C1.P7-walkthrough.md`, and finalize this handoff.
