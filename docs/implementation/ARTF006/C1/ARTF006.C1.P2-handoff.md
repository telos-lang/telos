# ARTF006.C1.P2 Handoff — Stabilization Closure

## 1. Overview and Status

- **Plan:** `ARTF006.C1.P2-stabilization-closure`
- **Status:** `COMPLETE`
- **Completion:** `IMPLEMENTED`
- **Verification:** `FOCUSED_TESTED`
- **Branch:** Current working branch based on `main`
- **Predecessor Plans:** `ARTF006.C1.P1` (`COMPLETE`)

All three stabilization objectives have been implemented and verified with focused test evidence:
1. **Generic contextual realization** is exact from both artifact and source bootstrap environments (`Complex<Int>`, `Complex<Float>`).
2. **Semantic import allocation accounting** reconciles with exact ledger equality (`delta = 0`) across all sub-stages, and `N - 1` fails closed with zero committed child debit.
3. **Warm/cold presentation determinism** holds byte-for-byte across all incremental build modes (`Reassembled`, `Relowered`, `Incremental`), preserving enum variant source order.

---

## 2. Established Invariants

- **Exact Runtime Callable Metadata:** `VM::bind_detached_callable_metadata` binds exact `StableCallableRef` metadata for detached methods at materialization time without replacing existing mappings, ensuring selector compatibility.
- **Template Parameter Ownership Preservation:** `SemanticPoolProjector::type_recipe` projects template types structurally while encoding parameter owners, preventing parameter digest collisions in artifact type environments.
- **Enum Variant Root Ordering:** Enum variants and exact case type templates are registered under `CanonicalRootFamilyTag::EnumContract` (family 6) driven by AST source order (`EnumInfo.variants`), ensuring that both cold export and warm import intern enum cases in source order.
- **Uncached Import Fingerprinting:** Conformance evidence and derived conformance rules provide uncached fingerprinting paths (`alpha_equivalent_uncached`, `derived_conformance_rule_fingerprint_uncached`) used during artifact import to eliminate memo-table allocation leaks.

---

## 3. Scoped Changes by Layer

### `phalcom-core`
- `src/artifact/materialize.rs`: Bind detached callable metadata during artifact materialization.
- `src/artifact/semantic.rs`: Project template type recipes with parameter owner preservation.
- `src/compiler/lib/impl_decl.rs`: Bind detached callable metadata during source compilation.
- `src/modules/compile.rs`: Associate runtime type roots by stable module and local key rather than raw spec indexing.
- `src/modules/materialize.rs`: Add `VM::bind_detached_callable_metadata`.
- `src/typing/side_table.rs`: Add `MethodSemanticIndex::insert_if_consistent`.
- `tests/core/audit_probes/algebraic_literals.rs`: Test generic assumed receiver realization from artifact and source bootstrap.

### `phalcom-semantic`
- `src/api_surface.rs` & `src/api_surface/signature_presenter.rs`: Stable presentation constraint ordering and per-use binder name preservation.
- `src/artifact/export.rs` & `src/artifact/roots.rs`: Register enum variants and exact cases in source order under `CanonicalRootFamilyTag::EnumContract`.
- `src/artifact/import.rs`: Budget `DocumentationIndex` allocation; use uncached fingerprinting during derived conformance rule import.
- `src/conformance_identity.rs`: Add `PortableIdentity::alpha_equivalent_uncached` and `derived_rule_identity_uncached`.
- `src/derived_conformance.rs`: Add `derived_conformance_rule_fingerprint_uncached`.
- `src/types/store.rs`: Avoid allocating owner clones in `find_type_parameter_id` when the overlay map is empty.

### `artifacts`
- `artifacts/universe.telosc`: Synchronized with the fresh source-built Universe carrying source-ordered enum variants.

---

## 4. Verification Evidence

Commands to re-verify the active unit:

```sh
# Gate G1: Generic realization (artifact and source bootstrap)
RUSTFLAGS='' cargo test -p phalcom-core --test core generic_assumed_receiver_realizes_exact_complex_types

# Gate G2: Semantic import allocation exactness & N-1
RUSTFLAGS='' cargo test -p phalcom-core --features allocation-diagnostics --test artifact-allocation full_universe_telosc_load_allocation_equality_and_n_minus_one

# Gate G3: S4 incremental warm/cold byte parity
RUSTFLAGS='' cargo test -p phalcom-core --lib s4_universe_warm_modes_match_cold

# Universe artifact freshness
RUSTFLAGS='' cargo test -p phalcom-core --test core committed_universe_artifact_is_current

# Workspace crates compilation check
RUSTFLAGS='' cargo check -p phalcom-core -p phalcom-semantic -p phalcom-modules
```

---

## 5. Non-Blocking Baseline Failures

The following pre-existing baseline failures documented in `CHECKPOINT.md` remain outside the authorized scope of `ARTF006.C1.P2`:
- Full-loader stage diagnostic deltas in `tests/artifact_allocation.rs` (pre-existing `ModuleWorldV5` lift and `QueryImageV4` fingerprint validation outside semantic import).
- CLI diagnostic EOF paren formatting.
- `random.generator` typing probe.
- Selector prefix decoding in cli smoke tests.
