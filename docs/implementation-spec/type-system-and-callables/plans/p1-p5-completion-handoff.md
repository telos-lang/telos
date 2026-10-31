# Execution Handoff 3: P1–P5 Handoff 8 — Step 1A §1.4 Implementation 90% Complete

**Date:** 2026-10-31
**Plan:** `docs/implementation-spec/type-system-and-callables/plans/P1-P5-Handoff-8-reconciled-implementation-plan.md`
**Predecessor handoff:** `docs/implementation-spec/type-system-and-callables/plans/P1-P5-Handoff-8-execution-handoff-1.md`
**Session scope:** §7 item 4 (Step 1A §1.4 nested-data as nominal TypeMember) — core implementation landed, test migrations and final verification remain.
**Build status:** `RUSTFLAGS='' cargo check -j 2 --workspace --all-targets` CLEAN (only two pre-existing unused-import warnings in `annotation_elaboration.rs:11`, `core_surface/conformance.rs:3`).

---

## 0. Quick-Start for Next Implementer

All core implementation is landed and compiles. To finish §1.4:

1. **Migrate 3 test files** — rewrite assertions in `kinds.rs` (lines 298, 318, 339) from `KindData::StaticDomain` to `KindId::TYPE` + `value_classifier`. Exact replacement code is in §4.1 and §4.2 below.
2. **Classify `coll006` tests** — run them, confirm they are unchanged baseline failures (category D), leave as-is. Details in §4.3.
3. **Run verification gate** — commands in §4.4.
4. **Update `implementation-state.md`** — §4.5.
5. **Proceed to Step 2** — §6.

Estimated time to complete §1.4: 20-30 minutes.

---

## 1. Repository State

- `BASE_HEAD` at session start: `8a7dd41ce` (concurrent doc agent landed on top of previous base).
- `artifacts/universe.telosc` modified by concurrent agent — **do not touch, stage, or "fix"**.
- All changes are uncommitted.
- Modified files (this session's work only — excludes prior handoff-1/handoff-2 files):

  | File | Change |
  |------|--------|
  | `telos-semantic/src/types/type_member.rs` | Added `associated_data: Option<DeclarationId>` to `TypeMemberSignature` |
  | `telos-semantic/src/types/annotation.rs` | Associated-data resolution shortcut in `resolve_type_member_projection` |
  | `telos-semantic/src/session.rs` | +207 lines: surface registration, nominal declaration, product creation for nested data |
  | `telos-semantic/src/artifact/associated_import.rs` | `associated_data: None` in constructor |
  | `telos-semantic/src/artifact/import.rs` | `associated_data: None` in two constructors |
  | `telos-semantic/src/checker/type_member_declaration.rs` | `associated_data: None` in constructor |
  | `telos-semantic/tests/semantic/foundations/type_members.rs` | `associated_data: None` in three constructors |
  | `telos-semantic/tests/semantic/incremental/type_members.rs` | (from prior handoff — unchanged this session) |
  | `telos-semantic/tests/semantic/integration/source_index.rs` | `associated_data: None` in constructor |
  | `telos-semantic/tests/semantic/integration/type_member_closure.rs` | `associated_data: None` in constructor |

---

## 2. What Was Implemented

### 2.1 `TypeMemberSignature` Extension (`type_member.rs:263`)

Added field:
```rust
pub associated_data: Option<DeclarationId>,
```
All 8 existing construction sites received `associated_data: None`. No fingerprint/codec impact — the field is not serialised to artifact metadata (that belongs to Step 3B schema-cut).

### 2.2 Surface Registration (`session.rs`)

New free function `associated_nested_data_shell` (after `associated_static_domain_shell`) produces an `AssociatedMemberShell` with:
- `kind: AssociatedFamilyKind::TypeMember`
- `member: AssociatedMemberId::TypeMember(TypeMemberDeclarationId::new(owner, Named(name)))`

Called in three surface-building sites:
1. Class arm, line ~11440: `associated_static_domain_shell(...).or_else(|| associated_nested_data_shell(...))`
2. Impl arm in `recompute_associated_surfaces`, line ~11389: same fallback pattern
3. Data-owner's surface building uses impl shells collected from #2

Gate: `!definition.domain_facade && definition.generic_parameters.is_empty() && definition.where_clause.is_none()`.

### 2.3 Nominal Declaration + TypeMemberDeclarationProduct (`session.rs` structural work loop)

Three parallel code sites (class-body, class-impl, data-impl) in the loop at ~6524 now handle non-facade `associated_type_data`:

1. **Surface admission check** with `TypeMember(member_id)` (not `StaticDomain`).
2. **Nested data `DeclarationId`**: `DeclarationId::new(module, "Owner::Name")` — the `::` separator cannot collide with user identifiers.
3. **Kind computation**: For generic owners, `arrow_kind_from_kinds(&header.parameter_kinds, TYPE)`. For non-generic owners, plain `TYPE`.
4. **Nominal form**: `store.nominal_form(nested_decl, nested_kind)`.
5. **Shell publication**: `declarations.refresh_shell_preserving_registered_projections(...)`.
6. **TypeMemberDeclarationProduct**: parameters `[]`, result `Kind(TYPE)`, `associated_data: Some(nested_decl)`.
7. **DB query**: `query_type_member_declaration` → inserts into `type_member_declarations_table`.

The resolver gets updated at `session.rs:6901` after the structural work loop, making the new TypeMember product available to annotation resolution.

### 2.4 Resolution Shortcut (`annotation.rs` `resolve_type_member_projection`)

After argument validation succeeds and the product is selected, when `product.signature.associated_data` is `Some(nested_decl)`:

1. `store.nominal_form(nested_decl, TYPE)` to get the base form.
2. If subject has owner arguments (via `store.applied_nominal_static_parts(subject_ty)`), call `store.apply_static_form(nested_form, &owner_args)`.
3. Return `TypeFormResolution::Ready(result)` directly — **no symbolic projection is created**.

For non-generic owners or bare nominal subjects, returns the bare nominal form.

---

## 3. Critical Analysis: Why the §4.5 Flagship Test Will Pass

Test source:
```
data Shape { Scalar }
class Container<T: Type> { data State { Ready } }
data Holder<S: Container<Int>::State>()
```

Resolution path for `S: Container<Int>::State`:

1. `resolve_generic_binder_header_with_context` calls `resolve_contextual_binder_classifier_at` (NOT the legacy `elaborate_binder_classifier`).
2. `elaborate_classifier` resolves `Container<Int>::State`:
   - `resolve_static_form` → `resolve_type_form` on `Container<Int>::State`
   - Parser produces `AssociatedTypeProjection { subject: Container<Int>, name: "State" }`
   - `resolve_associated_type_projection` → `source_type_member_owner(Applied(Container, [Int]))` → owner `Container`
   - `resolver.resolve_associated_type_member(&Container, &Named("State"))` → finds the TypeMember product
   - `resolve_type_member_projection` → associated_data shortcut → `apply_static_form(nominal(Container::State, Arrow([TYPE], TYPE)), [Term(Int)])` → `Applied(Container::State, [Int])`
   - `resolve_static_form` returns `StaticValueDomain::ValueType(Applied(Container::State, [Int]))`
   - `classifier_of_domain` returns the applied nominal type
3. Back in `resolve_contextual_binder_classifier_at` at line 4548:
   - `split_classifier(applied_nominal)` → `ValueType(applied_nominal)`
   - `kind_of(applied_nominal)` → `TYPE` (result of the arrow kind application)
   - **Line 4554**: `actual_kind == KindId::TYPE` → returns `(TYPE, Some(Applied(Container::State, [Int])))`
4. Parameter S gets `kind = TYPE`, `value_classifier = Some(Applied(Container::State, [Int]))`.

The handoff-1 claim "consumer side is already value-model-ready" is **confirmed correct**. The `resolve_contextual_binder_classifier_at` function (lines 4512-4586) already handles TYPE-kinded value classifiers at line 4554.

---

## 4. Remaining Work

### 4.1 §4.5 Flagship Test Migration (5 minutes)

File: `telos-semantic/tests/semantic/foundations/kinds.rs:339`

Test: `source_generic_binder_resolves_associated_static_domain_kind_through_type_form`

Current assertions (lines 354-361):
```rust
let KindData::StaticDomain(domain) = store.get_kind(kind) else { panic!(...) };
assert!(matches!(store.static_domain(*domain),
    Some(StaticDomainData::Associated { declaration, owner_arguments })
        if declaration.owner.name.as_ref() == "Container" && owner_arguments.len() == 1));
```

New assertions:
```rust
assert_eq!(kind, KindId::TYPE, "S should have kind TYPE, got {}", store.format_kind(kind));
let value_classifier = store.type_parameter(signature.parameters[0]).value_classifier
    .expect("S should have a value classifier");
let (decl, args) = store.applied_nominal_static_parts(value_classifier)
    .expect("value_classifier should be an applied nominal");
assert_eq!(decl.name.as_ref(), "Container::State");
assert_eq!(args.len(), 1, "owner arguments should carry the Int specialisation");
```

Also rename the test to `source_generic_binder_resolves_associated_nested_data_as_nominal_type_member` (or similar).

### 4.2 §4.6 Top-Level Data Test Migrations (5 minutes each)

**`kinds.rs:298` — `source_type_data_publishes_a_static_domain_kind`**

Source: `data Width(_ value: Int)`. Top-level non-facade data already gets `KindId::TYPE`.

Current failing assertions:
```rust
assert!(matches!(store.get_kind(store.kind_of(form)), KindData::StaticDomain(_)));
assert!(!store.is_proper_type(form));
assert_eq!(store.static_constructor_count(), 1);
```

New assertions:
```rust
assert_eq!(store.kind_of(form), KindId::TYPE);
assert!(store.is_proper_type(form));
// Drop static_constructor_count — top-level data no longer publishes static catalogs.
```

Rename to `source_type_data_publishes_a_nominal_type_kind`.

**`kinds.rs:318` — `source_generic_binder_resolves_named_static_domain_kind`**

Source: `data Shape { Scalar }\ndata Tensor<T: Type, S: Shape>()`.

The parameter S has bound `Shape`, which is a top-level data declaration with `kind = TYPE`. Through `resolve_contextual_binder_classifier_at`, this produces `(TYPE, Some(nominal(Shape)))`.

Current assertion:
```rust
assert!(matches!(store.get_kind(store.type_parameter(signature.parameters[1]).kind), KindData::StaticDomain(_)));
```

New assertions:
```rust
let s_param = store.type_parameter(signature.parameters[1]);
assert_eq!(s_param.kind, KindId::TYPE);
assert!(s_param.value_classifier.is_some(), "S should have a value classifier");
```

Rename to `source_generic_binder_resolves_named_data_bound_as_value_classifier`.

### 4.3 §4.6 `coll006_c1_p3_static_generics.rs` — Classify, Do Not Blindly Migrate

These tests use `class Sized<T: Type, N: Int>` where `Int` is the Universe domain facade.

**Analysis:** N's bound is `Int`, which is the intrinsic domain facade. Through `resolve_contextual_binder_classifier_at` (line 4526-4533), the simple reference `Int` is first checked against `intrinsic_static_domain_kind`. If the `Int` facade's static domain kind is properly wired, this path returns `(static_domain_kind, None)` and the `StaticDomain` assertion should still hold. The failures at line 76 (`StaticDomain` assertion) and line 23 (`Sized application`) are therefore likely **pre-existing baseline failures** caused by incomplete Int domain facade wiring in the single-module fixture, not by §1.4 changes.

**Action:** Investigate before migrating. Run:
```sh
RUSTFLAGS='' cargo test -j 2 -p telos-semantic --test semantic -- coll006_c1_p3_static_generics::static_domain_generic_binder 2>&1 | head -30
```

- If the failure message is unchanged from the baseline evidence, these are **category D** (clearly unrelated). Leave as-is.
- If the failure message changed, classify A/B/C/D per AGENTS.md and act accordingly.

### 4.4 Focused Verification Gate

```sh
# 1. Workspace check
RUSTFLAGS='' cargo check -j 2 --workspace --all-targets

# 2. Flagship test (after migration)
RUSTFLAGS='' cargo test -j 2 -p telos-semantic --test semantic -- kinds::source_generic_binder_resolves_associated

# 3. §4.6 migrated tests
RUSTFLAGS='' cargo test -j 2 -p telos-semantic --test semantic -- kinds::source_type_data_publishes
RUSTFLAGS='' cargo test -j 2 -p telos-semantic --test semantic -- kinds::source_generic_binder_resolves_named

# 4. Existing passing type_member tests (regression check)
RUSTFLAGS='' cargo test -j 2 -p telos-semantic --test semantic -- foundations::type_members
RUSTFLAGS='' cargo test -j 2 -p telos-semantic --test semantic -- incremental::type_members
RUSTFLAGS='' cargo test -j 2 -p telos-semantic --test semantic -- type_member_closure

# 5. Baseline comparison: run targeted semantic and compare with comm
RUSTFLAGS='' cargo test -j 2 -p telos-semantic --test semantic 2>&1 | grep 'FAILED' | sort > /tmp/current-failures.txt
comm -23 /tmp/current-failures.txt docs/implementation-spec/type-system-and-callables/evidence/semantic-full-failures-2026-10-31.txt
# Should show 0 NEW failures and the migrated tests should no longer appear
```

### 4.5 Update `implementation-state.md` §10

Add an entry for the §1.4 slice with:
- Revision (uncommitted)
- Verification commands and results
- Counts: X passed, Y failed (baseline), 0 new
- Note: nominal nested data replaces legacy `StaticDomainData::Associated`

---

## 5. Explicitly Out of Scope (from handoff-1)

- Legacy static-case catalog cluster tests — deleted wholesale in Step 3B.
- `Shape::Scalar` alias syntax tests — Step 3B territory.
- `snapshot_metadata_round_trip` — Step 3B schema-cut territory.
- `coll006_c1_p3_static_generics` tests if they remain baseline failures unrelated to §1.4.

---

## 6. Next Actions After §1.4 Completion (plan §7 continued)

1. **Step 2**: `StaticPackView::{Values(StaticPackId), Types(TypeId)}` + cursor (OD-2, adapter-first, no schema bump). Inspect `static_eval/machine.rs` diff first (concurrent WIP).
2. **Step 3.1**: `UniverseKey` entries Type/Kind/Any/Never/Dynamic + `TypingBuiltins::from_catalog`.
3. **Step 3.2**: T10 pack/row facade retirement, then Step 3B legacy deletion + schema cut.
4. **Step 4**: OD-1 imported static bindings (unblocks cross-package tests).

---

## 7. Process Constraints (binding, inherited from handoff-1)

- One cargo process at a time; `-j 2`, `RUST_TEST_THREADS=2`, `RUSTFLAGS=''`.
- Kill orphaned `target/debug/deps/` binaries before runs.
- Never repo-wide `cargo fmt`.
- Classify every unexpected failure with `comm` against baseline evidence files.
- Preserve concurrent doc-agent edits; stage only own work unit when asked to commit.
- `/tmp/telos-p1p5/universe.telosc` may need rebuild if /tmp was wiped (plan §G.1 command).
