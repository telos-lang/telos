---
id: ATTR001.C1.P7
kind: handoff
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
next_action: Broaden Phase 6 Path-D regression checks, then implement Phase 7 (AttributePublication query product reconstruction), Phase 8 (runtime hardening and caching), and Phase 9 (A=B=C=D equivalence, hostile matrix, determinism, and release certification)
---

# ATTR001.C1.P7 Continuation Handoff & Integrated Execution Plan (Phases 0-6 Complete -> Phases 7-9 Remaining)

Active plan: [plan.md](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/docs/spec/arch/attributes/plan.md)
Owning checkpoint: [CHECKPOINT.md](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/docs/implementation/ATTR001-attributes/CHECKPOINT.md)
Branch: `feat-attributes`

## 1. Current State & Verification

- **Phases 0 through 6 of `ATTR001.C1.P7` are implemented in the working tree.**
- **Universe `.telosc` rebuild and Path-D execution are unblocked and verified:**
  - `RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --lib artifact::validate::tests::executable_attribute_section_validator_rejects_hostile_mutations` passed (`1 passed; 0 failed`).
  - `RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --test core modules_universe::dynamic_attribute_mediates_` passed (`2 passed; 0 failed`), rebuilding and reloading `artifacts/universe.telosc` end-to-end through the `ATTRIBUTES` capture, validation, and relocation pipeline.
  - Earlier focused checks: `RUSTFLAGS='' cargo check -p telos-core --tests` (`exit 0`), `RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --lib vm::attribute::tests` (`4 passed; 0 failed`), and `cargo test -p telos-compiler-artifact --test executable_image_codec_test executable_schema_` (`7 passed; 0 failed`).
- **Workspace hygiene constraint:** [plan.md](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/docs/spec/arch/attributes/plan.md) has pre-existing git status `AM`. Do not modify or overwrite it.

---

## 2. Completed Work Inventory (Phases 0-6)

### Phase 0: V14 Compatibility Fix
- [capture.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/artifact/capture.rs): Restored the `else if self.image.requires_executable_schema_v14()` compatibility branch in `finish_with_attributes` so V14-only executable images without attributes are not emitted as V13.

### Phase 1: Compiler Send-Site Authority & Attribute Call Evidence
- [bilateral.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-semantic/src/bilateral.rs#L318-L320), [context.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-semantic/src/checker/context.rs#L3656), [call.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-semantic/src/checker/call.rs#L5365), [expression.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-semantic/src/checker/expression.rs#L6287-L6399), [fingerprint.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-semantic/src/db/fingerprint.rs#L4223-L4256), [expr.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/compiler/lib/expr.rs#L3072): Populated exact per-orientation `direct_boundary` and `reflected_boundary` on `BilateralDispatchPlan` and emitted `ExecutableSendSite::Proven` at bilateral invoke sites.
- [attribute.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/attribute.rs#L700): Removed runtime `attribute_proven_route_site` synthesis; required compiler-emitted `ExecutableSendSite::Proven` with `caller_contract: Some(...)`.
- [semantic_lowering.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/semantic_lowering.rs#L1676), [modules/materialize.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/materialize.rs#L442), [capture.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/artifact/capture.rs#L1744): Replaced raw `StagedCallEvidence` on representations, registrations, chain mediators, and provided bodies with `AttributeCallEvidenceLoweringSpec` / `AttributeConformanceBindingLoweringSpec` and projected real `PortableExecutableCallEvidenceV1` into executable artifacts.

### Phases 2-4: Semantic & Executable `ATTRIBUTES` Transport, Staging, and Import
- [attribute.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-compiler-artifact/src/attribute.rs#L593): Added `AttributeArtifactSectionV1::encode_with_project_inventory`.
- [canonical_artifact.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/canonical_artifact.rs#L385), [bootstrap.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/bootstrap.rs#L218), [package_artifact.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/package_artifact.rs#L188-L200), [package_executable.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/package_executable.rs#L238): Emitted `SectionKind::Attributes` (`SectionFlags::REQUIRED`) and `TeloscCapabilities::ATTRIBUTE_PUBLICATION` across Universe and package compiler/full artifacts, merging executable attribute recipes into the single `ATTRIBUTES` section.
- [telosc_staging.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/telosc_staging.rs#L38), [telosc_compiler_wire.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/telosc_compiler_wire.rs#L52): Staged and budget-decoded `SectionKind::Attributes`, routed Universe and package semantic generation construction through `validate_and_import_semantic_world*_with_attributes_*`, and retained `executable_attributes` on `StagedArtifactSemanticGeneration`.
- **Minor follow-up note in [telosc_compiler_wire.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/telosc_compiler_wire.rs#L641):** `stage_package_semantic_generation` ([L563](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/telosc_compiler_wire.rs#L563)) and `stage_package_semantic_generation_into_shared_stores` ([L720](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/telosc_compiler_wire.rs#L720)) pass `self.attributes.as_ref()`, while the `#[allow(dead_code)]` helper `stage_package_semantic_generation_into_type_store` ([L641](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/telosc_compiler_wire.rs#L641)) still calls `validate_and_import_semantic_world_into_type_store_with_module_world_and_project_universe_and_allocation_budget` without attributes. Thread `self.attributes.as_ref()` there if needed for completeness.

### Phase 5: Executable Validation & Wiring
- [validate.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/artifact/validate.rs#L5536-L6380): Hardened `validate_executable_attribute_section` across `attr.semantic_pool`, `attr.hidden_layouts` (owned module, superclass duplicate `(application, key)` rejection, dense `0..N` `reservation_ordinal`s, publication agreement), `attr.method_chains` (`entry.callable == entry.chain.target`, selector match for non-rest methods, `Declared` vs `Provided` matching `MethodBodyV1::AttributeProvided`, descriptors, call evidence, protocol witnesses, publication effect checks, `rest_arm_pack`, `forward_recipes`), `attr.representations`, `attr.registrations` (fixed owner-module check on `portable_owner_module(&spec.application.owner) == &module_row.module`), and `attr.reflections` (fixed declaration-vs-member application count check and verified `(source_ordinal, stage, effects)` against `AttributePublicationProduct.applications`). Added hostile validator unit test at [validate.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/artifact/validate.rs#L8004-L8208).
- [canonical_artifact.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/canonical_artifact.rs#L696-L703) & [L1053-L1074](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/canonical_artifact.rs#L1053-L1074), [package_executable.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/package_executable.rs#L299-L306) & [L628-L685](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/package_executable.rs#L628-L685): Connected `ValidatedExecutableImage::with_attributes` on Universe relower/load and package freeze/admit paths, failing closed if executable attributes appear on a compiler-only artifact.

### Phase 6: Source-Free Executable Relocation & Installation
- [semantic_materialize.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/artifact/semantic_materialize.rs#L1354-L1966): Added `RelocatedExecutableAttributeSection` and `materialize_executable_attribute_section(vm, attr)` which relocates `attr.semantic_pool` once via `SemanticPoolRelocator` and reconstructs `method_chains`, `representations`, `registrations`, and `reflections`.
- [artifact/materialize.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/artifact/materialize.rs#L216-L218), [L316-L366](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/artifact/materialize.rs#L316-L366), [L933-L942](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/artifact/materialize.rs#L933-L942): Ordered `self.install_class_authority()?` before `self.install_executable_attribute_lowering()?` so nominal classes are registered in `vm.typing_registry` before `SemanticPoolRelocator` resolves `PortableTypeRecipeV1::Nominal` / `SelfType`; merged relocated attribute representations, registrations, and reflections into `ModuleLoweringSemantics`; installed class storage representations for preallocated classes in ancestor-first order; and attached `MethodAttributeChain::Pending(plan)` onto materialized `MethodObject`s in `materialize_constant`.

---

## 3. Integrated Execution Plan for Remaining Work (Phases 7-9)

### Step 0: Broaden Phase 6 Path-D Verification
Before starting Phase 7 edits, run the focused `telos-core` attribute and package executable suites to verify all recipe families across source and artifact paths:
```sh
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --test core package_executable
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --test core modules_attribute_representation
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --test core implementation_attributes
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --test core layout_slot
```

---

### Phase 7: Reconstruct `AttributePublication` Query Products

**Goal:** Make source-free semantic artifact import incrementally equivalent by reconstructing `SemanticProduct::AttributePublication` with its dependency edges and publishing dependencies topologically before dependents.

1. **Extend `ImportedReadyQueryProduct` in [query_product_import.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-semantic/src/artifact/query_product_import.rs#L37):**
   ```rust
   #[derive(Clone, Debug)]
   pub(crate) struct ImportedReadyQueryProduct {
       pub key: QueryKey,
       pub input_fingerprint: InputFingerprint,
       pub product_fingerprint: ProductFingerprint,
       pub product: SemanticProduct,
       pub dependencies: Vec<(QueryKey, ProductFingerprint)>,
   }
   ```
   Update `ready(...)` ([L465](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-semantic/src/artifact/query_product_import.rs#L465)) to initialize `dependencies: Vec::new()` for zero-dependency structural products (`DataDeclaration`, `EnumDeclaration`, `AssociatedSurface`, `TypeMemberDeclaration`, `CallableDefinition`), and add `ready_with_dependencies(...)` for `AttributePublication`.

2. **Reconstruct `PortableQueryKindV1::AttributePublication` roots and `DeclarationShell` dependency evidence in [query_product_import.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-semantic/src/artifact/query_product_import.rs#L114):**
   - Check how `AttributePublication` roots are exported in [export.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-semantic/src/artifact/export.rs#L6887) and how `reconstruct_query_image_v4_with_owner_catalog_and_allocation_budget` in [query.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-semantic/src/artifact/query.rs#L800-L818) reconstructs `QueryKey::AttributePublication(declaration)`.
   - Pass imported attribute authority (`&super::attribute_import::ImportedSemanticAttributes` or `&SemanticSnapshot` / `attribute_publications`, `attribute_analyses`, `privileged_attributes`, `attribute_argument_packs`, `class_wide_attribute_targets`, `pending_attribute_providers`, `static_values`) into `reconstruct_structural_query_products` (and stage `AttributeArtifactSectionV1` in `ArtifactImportTransaction` in [telos-semantic/src/artifact/mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-semantic/src/artifact/mod.rs#L618) if present, or pass a slice/map of imported publications).
   - For each `Kind::AttributePublication` root in `image.supported_roots`:
     - Relocate the owner via `QueryKey::from_portable_owner(root.key.kind, &root.key.owner, owners)?` to `QueryKey::AttributePublication(owner)`.
     - Look up the already-imported `Arc<AttributePublicationProduct>` for `owner` (never build a second copy).
     - Recompute `product_fingerprint = attribute_publication_product_fingerprint(&product)` and `input_fingerprint` (matching [query.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-semantic/src/artifact/query.rs#L806-L816) or verifying against `root.product_fingerprint` / `root.input_fingerprint`).
     - Resolve each index in `root.dependency_indices` against `image.dependency_evidence` (and/or `image.supported_roots`), relocate the dependency `QueryKey`, verify its `ProductFingerprint` matches the reconstructed evidence/root product fingerprint, and require every dependency to exist in the closed imported graph (promoting reachable validated evidence products into `ready`).
     - Construct `SemanticProduct::AttributePublication(product)` with its `dependencies: Vec<(QueryKey, ProductFingerprint)>`.
   - Also check whether `Kind::DeclarationShell` (or any other structural dependency kind that `AttributePublication` depends on) needs an evidence reconstructor in `reconstruct_structural_query_products` so every dependency in `root.dependency_indices` is present in the closed imported graph.

3. **Topological dependency-first publication in `ImportedQueryProducts::publish_into_empty_db` ([query_product_import.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-semantic/src/artifact/query_product_import.rs#L75)):**
   - Validate that all keys in `self.ready` (including promoted reachable evidence) are unique, every dependency `(dep_key, expected_fp)` in `ready.dependencies` resolves to an entry in `self.ready` with `entry.product_fingerprint == expected_fp`, and the dependency graph is acyclic.
   - Topologically sort entries (deterministic tie-breaking by `QueryKey::cmp`) so dependencies are published before dependents.
   - Call:
     ```rust
     db.publish_product_ready(
         ready.key.clone(),
         revision,
         ready.input_fingerprint,
         ready.product_fingerprint,
         ready.product.clone(),
         ready.dependencies.iter().cloned(),
     )
     ```

4. **Phase 7 Verification (Gate P7.G7):**
   - Add tests in `telos-semantic` (`query_product_import` and `attribute_import`) covering:
     - `AttributePublication` query product import with dependencies;
     - rejection of missing dependency, dependency fingerprint mismatch, duplicate relocated key, and dependency cycle;
     - incremental cache reuse on no-op rebuild and unrelated method-body edit (`Arc::ptr_eq` / cache-hit verification);
     - selective invalidation on attribute argument edit, attribute ordering edit, and attribute removal.
   - Run:
     ```sh
     RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-semantic attribute_import
     RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-semantic query_product_import
     ```

---

### Phase 8: Runtime Hardening and Hot-Path Caching

**Goal:** Close reentrancy on `LayoutSlot.getOrInit` / dynamic hidden-slot initialization and cache immutable runtime lookups without weakening receiver or authority validation.

1. **`LayoutSlot.getOrInit` Initialization Claim & Abnormal Exit Cleanup:**
   - **Files:** [telos-core/src/vm/attribute.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/attribute.rs#L1149-L1262), [L1568-L1682](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/attribute.rs#L1568-L1682), [telos-core/src/vm/control.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/control.rs#L132-L145), [L250-L262](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/control.rs#L250-L262), [L921-L929](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/control.rs#L921-L929), [L985-L1004](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/control.rs#L985-L1004), and VM struct / GC root tracing in `telos-core/src/vm/mod.rs`.
   - **State machine:**
     - Define `HiddenSlotInitializationKey { receiver: ObjRef, slot: u16 }` (`#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]`) and store `initializing_hidden_slots: HashSet<HiddenSlotInitializationKey>` on `VM` (trace `key.receiver` during GC root scanning so the `ObjRef` stays live while in the set).
     - Before starting initialization in `attribute_layout_slot_get_or_init` ([vm/attribute.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/attribute.rs#L1221)) and `attribute_invocation_layout_get_or_init` ([vm/attribute.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/attribute.rs#L1590)):
       1. Resolve `(receiver_obj, physical_slot)` via hidden-slot resolution and `validate_hidden_attribute_receiver`.
       2. Check if already initialized (`!value.is_uninitialized_binding()`); if so, return `CallOutcome::Returned(current)`.
       3. Check if `HiddenSlotInitializationKey { receiver: receiver_obj, slot: physical_slot }` is in `self.initializing_hidden_slots`. If present, reject deterministically with `RuntimeError::NotAllowed(format!("reentrant initialization of hidden layout slot {:?}", key))`.
       4. Insert `HiddenSlotInitializationKey { receiver: receiver_obj, slot: physical_slot }` into `self.initializing_hidden_slots`.
       5. If `activate_function` / `enter_callable_activation` returns synchronously (`Err(...)` or `Ok(CallOutcome::Returned(val))`), remove the claim immediately (before writing the slot on `Ok(Returned)`).
     - In `write_hidden_attribute_slot` (or `attribute_layout_slot_set` / `attribute_invocation_layout_set`), reject `set` while `HiddenSlotInitializationKey { receiver: receiver_obj, slot: physical_slot }` is in `self.initializing_hidden_slots` with `RuntimeError::NotAllowed(...)`.
     - In [vm/control.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/control.rs#L921-L929) (`ControlPhase::AttributeLayoutSlotInit`) and [L985-L1004](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/control.rs#L985-L1004) (`ControlPhase::AttributeHiddenSlotInit`):
       - Release the `(receiver_obj, physical_slot)` claim on **every** exit (`Transfer::Returned`, `Transfer::Raise`, `Transfer::NonLocalReturn`, `Transfer::OperatorDecline`), before calling `write_attribute_layout_slot` / `finish_attribute_hidden_slot_init` on `Transfer::Returned`.
     - Also clear `self.initializing_hidden_slots` (or release claims for active control records) in `clear_control_stack_revoking_cells` ([vm/attribute.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/attribute.rs#L1667)) and any control-stack unwind/truncation paths (`unwind_to`, fiber/error resets).

2. **Cache Hidden-Slot Resolution on `AttributeLayoutSlotObject`:**
   - **File:** [telos-core/src/vm/attribute.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/attribute.rs#L328-L332) and [L1128-L1166](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/attribute.rs#L1128-L1166).
   - Add `pub(crate) resolved: std::cell::OnceCell<ResolvedHiddenAttributeSlot>` to `AttributeLayoutSlotObject` (and trace `resolved.get().map(|r| r.declaring_class)` in GC object tracing for `Object::AttributeLayoutSlot`).
   - When reading/writing/initializing via `AttributeLayoutSlotObject`, resolve once via `slot_obj.resolved.get_or_try_init(|| self.resolve_hidden_attribute_slot(&slot_obj.application, &slot_obj.key))` (or `get()` + `set()`), then always run `self.validate_hidden_attribute_receiver(receiver, resolved)` on the resolved `ResolvedHiddenAttributeSlot`.

3. **Cache Resolved Method Attribute Activation Plan (`ResolvedAttributeActivationPlan`):**
   - **Files:** [telos-core/src/method/object.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/method/object.rs#L658-L677) and [telos-core/src/vm/attribute.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/vm/attribute.rs#L403-L565).
   - Define `ResolvedAttributeActivationPlan` holding:
     - `body_method: ObjRef`
     - `rest_arm_pack: Option<RuntimeTypeRecipe>`
     - `mediators: Arc<[RuntimeAttributeMediator]>`
     - `body: RuntimeAttributeChainBody`
     - `forward_recipes: Arc<AttributeForwardRecipes>`
     - `has_dynamic: bool`
   - Store `resolved_activation_plan: Option<Arc<ResolvedAttributeActivationPlan>>` on `MethodObject` (or inside `MethodAttributeChain::Ready`), and trace all `ObjRef` / `Value` handles inside `ResolvedAttributeActivationPlan` during `MethodObject` GC tracing (`body_method`, `mediators[*].value`, `mediators[*].witness`, `body` value/witness).
   - In `flatten_method_attribute_chain(selected)`: return the cached `Arc<ResolvedAttributeActivationPlan>` on hit; on miss, compute the flattened plan once, store it on `selected`, and return it. Clear/invalidate only if method/alias topology is mutated.

4. **Reflection Projection Caching:**
   - **Files:** [telos-core/src/modules/reflection_cache.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/modules/reflection_cache.rs#L29) and [telos-core/src/primitive/route_reflection.rs](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/telos-core/src/primitive/route_reflection.rs#L2880-L3111).
   - Cache viewer-independent method reflection descriptors (`MethodDescriptor` / `MethodDescriptor.attributeApplications` for direct `Method` objects once `attributes_frozen` is true, or viewer-independent `AttributeStage` / `AttributeEffectDescriptor` ADT variant values) in `ReflectionCache` (remembering to trace any cached `Value` / `ObjRef` entries in `ReflectionCache::trace_roots`), without sharing viewer-filtered `DeclarationMetadata` across incompatible visibility origins.

5. **Phase 8 Verification (Gate P7.G8):**
   - Add unit/integration tests verifying:
     - recursive same-slot `getOrInit` rejects with `NotAllowed`;
     - `set` on the same slot during `getOrInit` rejects;
     - initializer exception releases claim and permits later retry;
     - initializer non-local return releases claim;
     - two different slots on the same receiver or same slot on two different receivers initialize independently;
     - second `LayoutSlot` access uses cached `ResolvedHiddenAttributeSlot`;
     - second attributed send reuses cached `ResolvedAttributeActivationPlan`.
   - Run:
     ```sh
     RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --lib vm::attribute::tests
     RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --test core layout_slot
     RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --test core implementation_attributes
     ```

---

### Phase 9: Four-Path Equivalence, Hostile Artifacts, Determinism, Performance & Release Certification

1. **Four-Path Equivalence Integration Suite (`A = B = C = D`):**
   - Create or extend `telos-core/tests/core/modules/attribute_artifact_equivalence.rs` (wired into `telos-core/tests/core/modules/mod.rs` or `telos-core/tests/core.rs`).
   - Verify equivalence across:
     - `Path A`: clean source compilation and execution;
     - `Path B`: incremental source session reuse/invalidation;
     - `Path C`: source-free semantic `.telosc` artifact consumed by downstream compilation;
     - `Path D`: source-free full executable `.telosc` artifact loaded and executed directly.
   - Cover T1–T15 from [plan.md §13](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/docs/spec/arch/attributes/plan.md#L2970-L3070):
     - passive retained attribute;
     - hidden state (`reserve`, `get`, `set`, `getOrInit`, multi-level inheritance `Base -> Middle -> Child`);
     - implementation transform & provider (methods, getters, setters);
     - dynamic mediator & repeated `proceed()` with argument replacement;
     - constrained generic mediator consuming its witness;
     - rest/open `Pack` mediation;
     - forwarding & nested forwarding;
     - bilateral direct and reflected orientations;
     - class-wide inherited mediation;
     - registration catalog & failed initializer rollback;
     - represented class field, generic represented field, and represented `data` component (including logical `Eq`/`Hash`);
     - reflection (`MethodDescriptor.attributeApplications`, `declarationMetadata(viewedFrom:)`, storage/component logical types, ordinals, stages, effects).

2. **Hostile Artifact Matrix (T19):**
   - Ensure container, semantic publication, hidden layouts, method chains, representations, registrations, reflections, and query-product corruption cases from [plan.md §9.3](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/docs/spec/arch/attributes/plan.md#L2445-L2552) are covered and fail closed before VM mutation.

3. **Deterministic Rebuild Proof (T20):**
   - Build the same attributed package from two distinct temporary directory paths; assert `ATTRIBUTES` section bytes, full `.telosc` bytes, and `ArtifactDigest` are byte-for-byte identical.

4. **Undecorated Dispatch No-Scan Proof (§9.5):**
   - Assert/verify that ordinary undecorated sends perform zero attribute publication lookups, zero chain flattenings, and zero attribute invocation allocations.

5. **Workspace Release Certification Gates (§9.6):**
   Run serially:
   ```sh
   cargo fmt --all -- --check
   RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --workspace --all-targets
   RUSTFLAGS='' RUSTC_WRAPPER='' cargo test --workspace --all-targets
   RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy --workspace --all-targets -- -D warnings
   git diff --check
   ```
   Also run `graphify update .` per `.agents/rules/graphify.md` after code edits complete.

6. **Implementation Records Closure:**
   - Apply `.agents/skills/sloptrim/SKILL.md` to prose deliverables.
   - Update [CHECKPOINT.md](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/docs/implementation/ATTR001-attributes/CHECKPOINT.md) with final durable invariants, verification evidence, and plan status.
   - Create `docs/implementation/ATTR001-attributes/ATTR001.C1.P7-walkthrough.md`.
   - Update this handoff ([ATTR001.C1.P7-handoff.md](file:///Users/altunhasanli/telos-lang/.worktrees/feat-attributes/docs/implementation/ATTR001-attributes/ATTR001.C1.P7-handoff.md)) to final `COMPLETED` status.
