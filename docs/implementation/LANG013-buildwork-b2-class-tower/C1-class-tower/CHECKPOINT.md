---
id: LANG013.C1
category: LANG
program: LANG013
checkpoint: LANG013.C1
kind: checkpoint-record
status: IN_PROGRESS
completion: IN_PROGRESS
verification: FOCUSED_TESTED
branch: next
starting_revision: 869aafc4e9273b21ed6ee07b3b71fcc91e36e2ae
current_revision: 869aafc4e9273b21ed6ee07b3b71fcc91e36e2ae
created: 2026-11-08
last_updated: 2026-11-08
active_plan: LANG013.C1.P5
latest_completed_plan: LANG013.C1.P4
next_action: >
  Execute LANG013.C1.P5 (Complete VALUE-EGAL two-stratum equality in VM):
  Implement Value/Object stratum separation for ==, deep structural egalitarian equality for Value types,
  identity equality for Object types, and reject cross-stratum equality cleanly.
---

# LANG013.C1 — Class Tower, Value Stratum, Core Placement, and Exact Sameness

## Objective and ownership

Implement the ratified Buildwork B2 contract defined in [`telos-buildwork-b2-corrected.md`](../../../../buildwork/impl/telos-buildwork-b2-corrected.md):
- Universal `Any` as runtime root and static `TypeData::Any`
- Disjoint `Object` and `Value` strata
- `Data` and `SumData` categories
- Opaque kernel values (`Int`, `Float`, `String`, `Symbol`, `Char`, private `Nil`) under `Value`
- Universal surface on `Any`; `===` as compiler-owned intrinsic exact sameness
- `Bool` as canonical two-variant closed semantic sum while retaining immediate representation
- Parallel metaclass law for all classes including exact sum variants
- Source and artifact parity; fail-closed missing descriptor handling

## Takeover state packet (Section 7 / G0 Gate)

- **Repository:** `telos-lang/telos`
- **Branch:** `next` (worktree: `/Users/altunhasanli/telos-lang/.worktrees/next`)
- **HEAD Revision:** `869aafc4e9273b21ed6ee07b3b71fcc91e36e2ae`
- **Working Tree Status:** 32 modified files (staged and unstaged) representing active, uncommitted B0 (`LANG011.C1.P1`) progress.
- **Predecessor B0 (LANG011.C1) Status:** `IN_PROGRESS / PARTIAL / BASELINE_BLOCKED`
  - B0.4 Step 6 (`any Tr` existential runtime) completed and verified (13/13 tests pass in `execution_existential_runtime`).
  - INC-2 audit completed and verified: `unbound_impl_parameters` and exact substitution checks pass (67/67 tests pass in `impls::queries`).
  - Combined conformance (B0.5) completed and verified: multi-head wire round trip (`semantic_world_round_trips_multiple_conformance_heads_for_one_impl`), 13/13 semantic tests, and runtime dispatch (`combined_generic_conformance_dispatches_each_head`) all pass.
  - Constructor runtime baseline classified: pre-existing failures (`<class Box> does not understand 'new(_)'`) are confirmed test-fixture syntax debt from TDR-0105 (`Type.new(...)` -> `Type(...)`); tests pass with modern syntax.
  - Open B0 work remaining: B0.6 mechanical naming migration (`TestOf`, `Narrow`, `Add`, `Sub`, etc.) and B0.7 artifact regeneration & source-denied verification.
- **Predecessor B1 Status:** `NOT_STARTED`
  - B1 implementation plan exists (`docs/work/history/buildwork/impl/telos-buildwork-b1-implementation-plan.md`), but no B1 program/checkpoint scaffolding exists in `docs/implementation/`. B1 is an explicit semantic prerequisite.
- **Tracked Universe Artifact:**
  - Path: `artifacts/universe.telosc`
  - SHA-256: `39ee28764ee0b5033b45ae1504344f64ad65c8dcbfec2090538062e3a81f68e4`
  - Size: 33,108,147 bytes
- **Universe Artifact Mode:** `live` (`target/debug/telos -V --verbose` reports `Universe: live`)
- **Artifact Schema Versions:**
  - Type metadata schema: `17` (`telos_type_meta::TYPE_METADATA_SCHEMA_VERSION`)
  - Semantic model version: `1` (`telos_type_meta::SEMANTIC_MODEL_VERSION`)
  - Native surface schema: `2` (`telos_type_meta::NATIVE_SURFACE_SCHEMA_VERSION`)
  - Executable container schema: `2` (`telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V2`)
  - Container format: `telosc/2`
  - Section versions: `MODULE_WORLD v4`, `SEMANTIC_WORLD v8`, `QUERY_IMAGE v4`, `METADATA v1`, `PRESENTATION v2`, `EXECUTABLE v2`
- **Current Focused Tower Tests:**
  - `telos-core/tests/core/object_model/invariants.rs` (`cargo test -p telos-core --test core object_model_invariants`): 36 passed, 16 failed.
  - Failures are classified:
    - 14 failures from missing constructor semantic products / `Type.new()` removal (TDR-0105 migration baseline).
    - 2 failures from runtime raise unwinding expecting legacy representation.
    - Baseline invariants (`object_has_no_superclass`, `object_class_class_is_metaclass`, `core_classes_have_correct_metaclass_and_superclass`, `parallel_rule_holds_for_all_ordinary_rows`) reflect the pre-B2 Object-root topology.
- **Current Exact-Sameness Tests:**
  - `telos-semantic/tests/semantic/adts/native_core.rs`: 7 passed, 1 failed (`test_bool_remains_primitive_not_enum` passes, confirming Bool is currently primitive, not enum).
- **Source Bootstrap Result:** PASS (`telos universe build --fresh` passes in clean scratch).
- **Artifact-Only Bootstrap Result:** `BASELINE_BLOCKED` (pre-existing issue where source denial triggers unexpected source-provider lookup).

## G0 Takeover Gate Evaluation

| Criterion | Requirement | Live Tree State | Evaluation |
|---|---|---|---|
| B0 completed | Must be COMPLETED and verified | `IN_PROGRESS / PARTIAL / BASELINE_BLOCKED` | **FAIL (BLOCKED)** |
| B1 completed | Must be COMPLETED and adopted | `NOT_STARTED` | **FAIL (BLOCKED)** |
| Branch/worktree | Cleanly understood, protect ongoing work | 32 modified files in worktree | PASS (protected) |
| Spec amendments | Adopted in ratified specs | In progress | PENDING |
| Exact-sum architecture | Bounded & frozen | Described in plan | PENDING |

**Gate Result:** `BLOCKED_ON_PREDECESSORS`.

Per Section 7, Section 27 (G0), and Section 36 of `telos-buildwork-b2-corrected.md`, implementation must not begin. `LANG013.C1` is marked `BLOCKED`.
*(Note: Explicitly overridden by User directive to implement B2 immediately in this worktree).*

## Plan Ledger

| Plan | Status | Verification | Summary |
|---|---|---|---|
| `LANG013.C1.P0` | COMPLETED | RATIFIED | G0 override recorded, ratified class-tower.md specs. |
| `LANG013.C1.P1` | COMPLETED | FOCUSED_TESTED | Any apex, Object/Value disjoint strata, subtyping. |
| `LANG013.C1.P2` | COMPLETED | FOCUSED_TESTED | Universal surface on Any, compiler-owned `===` / `is`, kernel Value cut. |
| `LANG013.C1.P3` | COMPLETED | FOCUSED_TESTED | Product/Sum placement, Collection elimination, variant metaclasses. |
| `LANG013.C1.P4` | COMPLETED | FOCUSED_TESTED | Bool 2-variant closed sum with NativeBool immediate layout & generic sum specialization. |
| `LANG013.C1.P5` | QUEUED | UNVERIFIED | Complete `VALUE-EGAL` two-stratum equality in VM. |
| `LANG013.C1.P6` | QUEUED | UNVERIFIED | Nil sentinel privacy, universe rebuild, final certification gates. |

## Established Invariants (P4)

1. **`Bool` Algebraic Sum & Representation:**
   - Static semantics models `Bool` as a 2-variant closed sum with variants `True` and `False`.
   - Runtime representation remains unboxed immediate (`NativeBool` / `Value::bool(true | false)`).
   - Metaclass parallel rule holds for `True` and `False`: superclasses are `Bool`, metaclasses subclass `Bool.class`, and stratum is `Value`.
2. **Exact Generic Sum Specialization:**
   - Variant construction call sites track exact constructed type recipes and resolve/bind `RuntimeSumSpecializationId`.
   - Both direct variant construction and constructor thunk reference (`&Option<Int>::Some(_)`) share the exact constructed return type and produce identical `RuntimeSumSpecializationId`.
   - Construction metadata and specialization caches are indexed per instruction offset (`ip`), avoiding collision across different calls to the same variant with different type arguments.

## Established Invariants (P3)

1. **Category Superclasses:**
   - `Data.superclass == Some(Value)` (`Value` stratum)
   - `SumData.superclass == Some(Data)` (`Value` stratum)
2. **Product Types:**
   - `Tuple`, `Pack`, `Record` inherit from `Data` (`Value` stratum).
3. **Sum Types:**
   - `Option`, `Result`, `Ordering` and general enums inherit from `SumData` (`Value` stratum).
4. **Collection Taxonomy:**
   - `Collection` class completely eliminated from universe metadata, bindings, and source.
   - `Range`, `Vector`, `Bag`, `Bijection`, `RangeMap` inherit from `Value` (`Value` stratum).
   - `List`, `Array`, `Map`, `Set`, `MutableBag`, `IndexedDict`, `OrderedSet`, `Bytes`, `Slice`, `Buffer` inherit from `Object` (`Object` stratum).
5. **Variant Metaclass Parallel Rule:**
   - Every variant case class has `variant.superclass == sum_root`.
   - Every variant metaclass has `variant.class.superclass == sum_root.class`.
   - Every variant case class has `stratum == Value`.

