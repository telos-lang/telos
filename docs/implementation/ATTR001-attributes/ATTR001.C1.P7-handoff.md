---
id: ATTR001.C1.P7
kind: handoff
status: IN_PROGRESS
completion: PARTIAL
verification: PARTIAL
head_commit: feat-attributes working-tree closure commit (see `git log`)
branch: feat-attributes
next_action: Resolve the remaining storage/reflection provenance lookup failure, then rerun the focused equivalence suite before expanding Phase 9 coverage or attempting certification.
---

# ATTR001.C1.P7 Continuation Handoff — Attribute Artifact and Reflection Closure

- **Master plan:** [plan.md](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/docs/spec/arch/attributes/plan.md)
- **Owning checkpoint:** [CHECKPOINT.md](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/docs/implementation/ATTR001-attributes/CHECKPOINT.md)
- **Pre-existing unrelated working-tree files (leave untouched):**
  - [lru.telos](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/packages/weave/src/attributes/lru.telos)
  - [memoize.telos](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/packages/weave/src/intercept/memoize.telos)

---

## 1. Current Status Summary

Phases 7 and 8 are implemented in the working tree. The artifact codec and
static-hook publication blockers have been repaired, and the Phase 9
integration suite is now 3 of 4 tests passing. The remaining failure is a
runtime reflection-provenance lookup in the storage/representation path, not
the original artifact wire decoder failure.

- `hostile_attribute_artifact_matrix_rejects_before_vm_mutation` — **PASSED**
- `attribute_artifact_build_is_deterministic_and_preserves_undecorated_fast_path` — **PASSED**
- `four_path_equivalence_implementation_dynamic_and_hidden_slots` — **PASSED**
- `four_path_equivalence_storage_representation_and_reflection_provenance` — **FAILED** at clean source execution during `MethodDescriptor.attributeApplications`

The current source tree is being closed on `feat-attributes`. Preserve the
committed changes and do not reset or clean the worktree while continuing the
remaining investigation.

### Verified since the previous handoff

- `ATTRIBUTES` decoding now supplies `SEMANTIC_WORLD_SCHEMA_V16`; the prior
  bogus vector-count/resource-limit failure is gone without increasing limits.
- Privileged provider hooks are statically lowered and exported as
  `ReachableHelper` lanes rather than replayed downstream.
- Bootstrap declaration-surface fingerprints include callable signatures and
  effective receiver-relative routes.
- Hostile artifact rejection, deterministic artifact construction, and
  implementation/dynamic/hidden-slot equivalence pass.
- The scratch `weave` package check passes:
  `checked weave 0.1.0: no errors`.
- `packages/weave/scripts/probe.sh attribute-negative` passes all 17 negative
  probes, including `cached_on_method`.
- `RUSTFLAGS='' cargo check -p telos-core -p telos-compiler-artifact -p telos-semantic`
  passes.
- `git diff --check` passes.

---

## 2. Known Remaining Failures (Active Work)

### 2.1 Artifact decoder and implementation/dynamic equivalence — RESOLVED
- **Location:** [attribute_artifact_equivalence.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/tests/core/modules/attribute_artifact_equivalence.rs#L117-L118)
- **Original observed failure:** Path A (clean source) and Path B (incremental edit) passed, then `build_full_package_telosc(&provider_dir, &universe, &[], &limits)` panicked with:
  ```text
  Artifact(LimitExceeded("module payload item budget exceeded"))
  ```
- **Diagnostic findings:**
  - The error string `"module payload item budget exceeded"` is emitted only at [module_world.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-compiler-artifact/src/module_world.rs#L115) inside `impl<T: Wire> Wire for Vec<T>::read` when `count > T::collection_limit(&input.limits) || count > input.reader.remaining() || count > input.items_left`.
  - During `build_full_package_telosc` -> `freeze_full_package` ([package_executable.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/package_executable.rs#L313)), `AttributeArtifactSectionV1::decode` decodes `existing_attributes` (encoded via `AttributeArtifactSectionV1::encode_with_project_inventory` in [package_artifact.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/package_artifact.rs#L200)).
  - Simpler attribute packages (`hostile_attribute_artifact_matrix_rejects_before_vm_mutation` and `attribute_artifact_build_is_deterministic_and_preserves_undecorated_fast_path`) decode cleanly, so the failure is specific to what `attrprov.lib` encodes in `semantic_modules` (`MemoCount` with `LayoutSlot` static value, `AddOffset`, `ScaleArg`, and `DynamicBump` with constrained `DeclarationIntercept` conformance evidence).
- **Resolution:** The decoder was reading current indexed conformance-head records without semantic schema context because `semantic_world_schema` was `None`. Setting it to `SEMANTIC_WORLD_SCHEMA_V16` restored wire alignment. Temporary decoder and dependency diagnostics were removed. No resource limit was changed.

### 2.2 `four_path_equivalence_storage_representation_and_reflection_provenance` — ACTIVE
- **Location:** [attribute_artifact_equivalence.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/tests/core/modules/attribute_artifact_equivalence.rs#L346-L365)
- **Observed failures before latest edit:**
  1. `MethodTable::lookup` / `resolve` requires `Selector` (`Selector.parse("balance").unwrap`), not `Symbol` (`#balance`).
  2. `Pack` in [pack.telos](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/packages/universe/src/pack.telos#L38-L48) exposes `positionalSize` and `positionalView`, not `positionalAt(_)` or `positionalCount`.
  3. Matching on `Account.methods.lookup(...).positionalView` made `m` and `m.descriptor.attributeApplications` `Dynamic`, triggering `Error match.analysis.blocked: match analysis could not establish executable coverage` on the inner `match` (and `panic` was unresolved in the default prelude).
- **Current fixture edits:** The reflective consumer has explicit fallback
  arms for both `PositionalPackView` and the reflected `Option`, preventing
  checker `match.analysis.blocked` diagnostics. These are fixture-shape
  corrections, not a relaxation of runtime provenance validation.
- **Current runtime failure:** Every focused rerun reaches clean source Path A
  and fails at `m.descriptor.attributeApplications` with:
  ```text
  missing authoritative attribute reflection provenance for attribute-bearing target
  ```
- **Root-cause investigation completed:**
  1. The failure is emitted by
     `telos-core/src/primitive/route_reflection.rs::construct_attribute_application_descriptors`
     only when runtime-retained attributes are non-empty and no lowering specs
     are supplied.
  2. The descriptor holder is a reflected `TypeDescriptor::Applied`, not the
     `Nominal`/`Singleton` forms handled by the original lookup.
  3. Property selector lookup must compare the decoded selector name (for
     example `balance`) with `StorageMemberReflectionLoweringSpec.name`, not
     the encoded selector text.
  4. The resolver now accepts `Applied` holders, projects the constructor
     through the canonical descriptor projection path, and normalizes property
     selector names. The code compiles, but the focused runtime test still
     reports missing provenance; therefore the declaration-reflection identity
     match remains unproven.
- **Important invariant:** Do not replace the missing-spec path with synthesized
  ordinal/effect metadata or an unconditional empty list. The runtime guard is
  intentional: reflection must consume authoritative semantic lowering data.
- **Exact next investigation:** Instrument only the resolver (and remove the
  instrumentation immediately afterward) to establish which `?` returns `None`:
  `holder` projection, `TypeConstructor` projection, runtime module identity,
  module registry lookup, `DeclarationId` construction, declaration-reflection
  map lookup, callable identity match, or storage-member name match. Compare
  this path against `method_callable_reflection_apps`, which resolves the same
  declaration reflection through the method's stable callable metadata.
- **Discriminating commands:**
  ```sh
  RUSTFLAGS='' cargo test -p telos-core --test core \
    modules_attribute_artifact_equivalence::four_path_equivalence_storage_representation_and_reflection_provenance \
    -- --nocapture
  RUSTFLAGS='' cargo check -p telos-core
  git diff --check
  ```
- **Do not broaden testing** until this focused test passes. Do not run full
  workspace certification as evidence while this active failure remains.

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
    - Resolve the one active failure in §2.2.
    - Preserve the now-passing artifact decoder and implementation/dynamic equivalence paths.
   - Expand coverage for remaining Phase 9 items:
     - Production `telosc` `QueryKey::AttributePublication` round-trip via `CanonicalSemanticQueryImage` freeze and source-free import.
     - Remaining T1–T15 features across `A = B = C = D` (generic mediator + conformance witness, rest/open `Pack`, forwarding & nested forwarding, bilateral direct/reflected orientation, class-side & class-wide inherited mediation, registration catalog, generic represented field, represented data component, logical `Eq`/`Hash`, generic logical type reflection, viewer-filtered declaration/storage reflection).
     - Remaining T19 hostile cases (resource-limit exceedance on `ATTRIBUTES`, bad `AttributeArtifactSectionV1` source ordinal / digest / fingerprint / application identity).
     - Explicit undecorated fast-path assertion on emitted bytecode/prototype (`AttributeInvocation` not constructed on undecorated sends).
2. **Run serial workspace certification only after the focused gate is green:**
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

## 5. Working-tree file map

The authorized implementation changes currently touch:

- `packages/weave/scripts/probe.sh` — corrected `@cached` diagnostic quoting.
- `telos-compiler-artifact/src/attribute.rs` — semantic schema context for
  `ATTRIBUTES` decoding.
- `telos-core/src/primitive/route_reflection.rs` — applied-holder and decoded
  property-selector reflection lookup; this is the active investigation area.
- `telos-core/tests/core/modules/attribute_artifact_equivalence.rs` — explicit
  reflection fallback match arms.
- `telos-semantic/src/artifact/operational.rs` — privileged hook artifact
  lanes.
- `telos-semantic/src/canonical_image.rs` — canonical dependency fingerprint
  handling.
- `telos-semantic/src/db/mod.rs` — removed temporary dependency logging.
- `telos-semantic/src/db/query.rs` — declaration-surface fingerprint inputs.
- `telos-semantic/src/session.rs` — privileged-hook static lowering and
  declaration-surface publication.

Do not overwrite unrelated pre-existing working-tree changes. Before any
further edit, run `git status --short` and inspect the scoped diff.
