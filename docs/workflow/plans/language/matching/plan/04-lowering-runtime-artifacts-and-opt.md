# Track 4 — Compiler Lowering, VM Runtime, Artifact Schema, Incremental DB & Optimization

- **Program:** Telos Pattern Matching Completion
- **Track:** Track 4 of 4 (Compiler Lowering, VM Runtime, `.telosc` Artifacts, Incremental DB & Optimizations)
- **Baseline Checkout:** `/Users/altunhasanli/telos-lang/.worktrees/consolidation-candidate` (live-verified against tree; supersedes stale December 2026 notes in `matching-old/`)
- **Status:** Patch-Grade Implementation Plan (Planning Artifact Only)

---

## 0. Scope Ownership

### 0.1 Owned Crates & Files

| Layer | Owned Files / Modules |
|---|---|
| **Semantic-to-Core Lowering** | `telos-core/src/modules/semantic_lowering.rs` (`ExecutablePattern`, `ExecutableMatchArm`, `MatchLoweringSpec`, `PatternSiteLoweringSpec`, `MatchTestLoweringSpec`, `project_match_resolution`, `project_pattern_site_resolution`, `project_match_test_resolution`, `collect_product_pattern_type_roots`) |
| **Bytecode Compiler & Opt** | `telos-core/src/compiler/lib/{patterns.rs, match_expr.rs, expr.rs, loops.rs, mod.rs, product_opt.rs, error.rs, state.rs}` |
| **Bytecode, Chunk & VM Runtime** | `telos-core/src/{bytecode.rs, chunk.rs, disasm.rs, opcode_stats.rs}`, `telos-core/src/vm/{dispatch.rs, exactness.rs, selector.rs, rest_window.rs, gc.rs}`, `telos-core/src/heap/{selector_pattern.rs, trace.rs}`, `telos-core/src/product/{view.rs, mod.rs}`, `telos-core/src/typing/{membership.rs, reify.rs}` |
| **Executable & Semantic Artifacts** | `telos-compiler-artifact/src/executable/{mod.rs, compatibility.rs, constant.rs, instruction.rs, image.rs, semantic.rs}`, `telos-compiler-artifact/src/container.rs`, `telos-compiler-artifact/src/semantic/{world.rs, world/proof.rs}`, `telos-core/src/artifact/{instruction.rs, capture.rs, materialize.rs, project.rs, semantic.rs, semantic_materialize.rs, canonicalize.rs, validate.rs, validate/case_provenance.rs, validate/tuple_flow.rs}`, `telos-core/src/modules/{canonical_artifact.rs, package_executable.rs, package_artifact.rs, universe_artifact_store.rs}` |
| **Semantic Persistence & Incremental DB** | `telos-semantic/src/types/proof.rs`, `telos-semantic/src/artifact/{export/proof.rs, import/proof.rs, roots.rs, export.rs, import.rs}`, `telos-semantic/src/db/{fingerprint.rs, dependency.rs}`, `telos-semantic/src/{phase_evidence.rs, static_callable.rs}` |

### 0.2 Owned Spec Chapters & Normative Invariants

- **Spec Chapters (Execution, Lowering, Runtime, Artifact & Incremental Authority):**
  - `evaluation-and-sites.md` (§§1–4: operational judgment, single scrutinee eval, transactional staging, static/runtime parity, `.telosc` durability, representation independence, all 7 pattern sites)
  - `literals-and-ranges.md` (§§1–2: exact scalar & `BigInt` equality without `Float` coercion, discrete `Int`/`Char` ranges)
  - `products-sums-and-collections.md` (§§1–6: `Tuple` two-lane + slicing, `Record` closed + `**rest`, nominal `data` products + `...`, closed sums, canonical `List`/`Array`/`Vector` + owner-preserving `*rest`, `Map {}` + subset lookup)
  - `type-tests-and-or-patterns.md` (§§1–2: `P is T`/`is T`/`(P is T) is U`, `TestOf<B>` runtime carrier invocation, OR-pattern left-to-right staging & rollback)
  - `guards-and-coverage.md` (§1: arm guard execution, rollback, abrupt control, fiber safety)
  - `selectors-and-interception.md` (§§1–4: runtime `Selector` decoding and `SelectorPattern` matching including wildcard bases)
  - `match-predicate.md` (§§1–4: `Expr::MatchTest` lowering, single-eval constant fast path, legacy `RelationOp::Matches` retirement)
  - `diagnostics-and-conformance.md` (§2: executable runtime, compiler-boundary, and source-denied `.telosc` parity across all `MC-*` rows)
- **Primary Owned Invariants:** `MATCH-I02`, `MATCH-I03`, `MATCH-I04`, `MATCH-I05` (runtime parity half), `MATCH-I06`, `MATCH-I11` (runtime sequence ownership & slicing), `MATCH-I12` (runtime membership kernel execution), `MATCH-I21`, `MATCH-I22`.
- **Consumed / Enforced Upstream Invariants:** `MATCH-I01`, `MATCH-I07`, `MATCH-I08`, `MATCH-I09`, `MATCH-I10`, `MATCH-I14`, `MATCH-I15`, `MATCH-I16`, `MATCH-I18`, `MATCH-I19`, `MATCH-I20`.
- **Owned Conformance Rows:** Runtime, lowering, and source-denied artifact parity for `MC-LIT-01..07`, `MC-PROD-01..09`, `MC-TYPE-01..05`, `MC-OR-01..02`, `MC-GRD-01..06`, `MC-SEL-01..06`, `MC-PRED-01..05`, `MC-COL-01..03`, `MC-SITE-01..02`, and primary ownership of `MC-ART-01`.

---

## Part I — Live-Codebase Exploration Report

### 1.1 Verified Live Inventory & Schema Baseline

Direct inspection of the live tree reveals significant advancement beyond the stale December 2026 `matching-old/STATUS.md` notes (which cited V40/V25/ABI15):

| Artifact / Runtime Surface | Live Verified Version / State | Exact Source Location |
|---|---|---|
| `SEMANTIC_WORLD_SCHEMA_CURRENT` | **`SEMANTIC_WORLD_SCHEMA_V78`** (`78`) | `telos-compiler-artifact/src/semantic/world.rs:6885-6886` |
| `EXECUTABLE_SCHEMA` (latest) | **`EXECUTABLE_SCHEMA_V49`** (`49`) | `telos-compiler-artifact/src/executable/mod.rs:124` |
| `PORTABLE_BYTECODE_ABI` (latest) | **`PORTABLE_BYTECODE_ABI_V21`** (`21`) | `telos-compiler-artifact/src/executable/mod.rs:167` |
| `OPCODE_MANIFEST_V1` count | **`170` opcodes** (tags `1..=170`) | `telos-compiler-artifact/src/executable/instruction.rs:582-607` |
| `TYPE_GRAPH_SCHEMA_CURRENT` | `TYPE_GRAPH_SCHEMA_V13` (`13`) | `telos-compiler-artifact/src/semantic/type_store.rs:34` |
| `STATIC_VALUE_GRAPH_SCHEMA` | `STATIC_VALUE_GRAPH_SCHEMA_V6` (`6`) | `telos-compiler-artifact/src/semantic/static_value.rs:20` |
| `QUERY_FINGERPRINT_ABI_CURRENT` | `QUERY_FINGERPRINT_ABI_V6` (`6`) | `telos-compiler-artifact/src/header.rs:35` |
| `SEMANTIC_ARTIFACT_ABI_CURRENT` | `SEMANTIC_ARTIFACT_ABI_V5` (`5`) | `telos-compiler-artifact/src/header.rs:45` |
| `ConstantRecipeV1` | Tags `0..=22`; **already has** `Unit` (`1`), `EmptyRecord` (`2`), `Boolean` (`4`), `Integer` (`5`), `Character` (`7`), `Symbol` (`8`), `String` (`9`), `BigInteger` (`10`), `SelectorPattern` (`15`) | `telos-compiler-artifact/src/executable/constant.rs:107-153` |
| `CallablePatternV1` | Tags `0..=11` (`Wildcard`, `Char`, `Binding`, `Variant`, `Or`, `Tuple`, `List`, `Record`, `Map`, `TupleCoordinates` ≥ V10, `Product` ≥ V33, `TypeTest` ≥ V35) | `telos-compiler-artifact/src/semantic/world/proof.rs:311-520` |
| `CallablePatternSiteKindV1` | `IfLet` (`0`), `WhileLet` (`1`), `ForLane` (`2`), `Declaration` (`3`, ≥ V34) | `telos-compiler-artifact/src/semantic/world/proof.rs:599-623` |
| `ExecutablePattern` | 11 variants (`Wildcard`, `Char`, `Binding`, `TypeTest`, `Variant`, `Product`, `Or`, `Tuple`, `List`, `Record`, `Map`) | `telos-core/src/modules/semantic_lowering.rs:715-753` |
| `LoweringSiteKind` | Has `Match`, `IfLetPattern`, `WhileLetPattern`, `ForLanePattern`, `DeclarationPattern`; **no `MatchTest`** | `telos-core/src/modules/semantic_lowering.rs:61-78` |
| Runtime `Tuple` / `TupleSlice` / `MetadataTuple` | `Object::Tuple(TupleObject)`, `Object::TupleSlice(TupleSliceObject)` (O(1) root-relative view), `Object::MetadataTuple(MetadataTupleObject)`, immediate `Value::is_unit()`; `vm.tuple_view_value()` + `retained_tuple_descriptor_type()` automatically project slice types | `telos-core/src/heap/tuple.rs:24-112`, `telos-core/src/product/view.rs:17-130, 224-269`, `telos-core/src/typing/reify.rs:59-130` |
| Runtime `Record` | `Object::Record(Box<RecordObject>)` + immediate `Value::is_empty_record()`; `vm.record_view_value()` exposes `len()`, sorted `logical_keys: &[FieldKey]`, binary-search `get()` / `get_by_value()` | `telos-core/src/heap/record.rs:6-23`, `telos-core/src/product/view.rs:133-213, 271-287`, `telos-core/src/product/shape.rs:140-209` |
| Runtime Sequences | Distinct native heap arms: `Object::List(ListObject)`, `Object::Array(ArrayObject)`, `Object::Vector(VectorObject)` (distinct from `Slice`, `Buffer`, `FrozenStorage`); exact type retained in `Heap::retained_runtime_types` | `telos-core/src/heap/object.rs:86-99`, `telos-core/src/heap/list.rs`, `array.rs`, `vector.rs`, `telos-core/src/typing/reify.rs:20, 177-205` |
| Runtime `Map` | Persistent immutable HAMT: `Object::Map(Box<PersistentKeyedObject>)` (distinct from `Object::MutMap(Box<MapObject>)`); entries are 4-element frozen arrays `[key, value, ordinal, cached_hash]` | `telos-core/src/heap/object.rs:124-135`, `telos-core/src/heap/persistent_keyed.rs:18-79`, `telos-core/src/primitive/persistent_keyed.rs:20-58` |
| Runtime `Selector` & `SelectorPattern` | `Selector` is ordinary `Object::Data` decoded zero-dispatch via `vm.decode_selector_value(val)`; `Object::SelectorPattern(Box<SelectorPatternObject>)` holds rich `SelectorPattern` + compiled `RuntimeSelectorPattern` | `telos-core/src/vm/selector.rs:95-156`, `telos-core/src/heap/selector_pattern.rs:14-142` |
| Runtime Exactness (`===`) | `VM::semantic_same` compares `Bool`, `Char`, `Int`/`LargeInt` (without `Float` coercion!), `String`, `Symbol`, `Unit`, `Option`, `AdtCase`, `Tuple`, `Record`, `Data` with zero user dispatch | `telos-core/src/vm/exactness.rs:27-328` |
| Runtime Type Membership | Single kernel `telos-core/src/typing/membership.rs`: `TypeTestClasses`, `TypeTestReified`, `TypeTestSurface`, `TypeTestRuntime` | `telos-core/src/vm/dispatch.rs:8048-8135`, `telos-core/src/compiler/lib/patterns.rs:178-216` |
| `Pack` Retirement Status (`TDR-0111`) | `Object::Pack` already deleted (`product/view.rs:289-294`, V69); zero `Pattern::Pack` exists. Legacy `FinishPack`/`BuildStaticPack`/`BuildPack` (`bytecode.rs:817-828`) remain only for outgoing call-argument assembly / pre-V45 decode compatibility — never emitted for patterns. | `telos-core/src/product/view.rs:289-307`, `telos-compiler-artifact/src/executable/mod.rs:115` |
| Universe Artifact Builder | `telos universe` (`telos-cli/src/universe.rs:21`) -> `build_universe_artifact` (`telos-core/src/modules/universe_artifact_store.rs:125`) -> `build_universe_telosc` (`telos-core/src/modules/canonical_artifact.rs:423`) | `telos-core/src/modules/universe_artifact_store.rs:125-355` |

### 1.2 Live Bugs & Spec Violations Found in Direct Code Audit

1. **LIVE VM BUG — `TryGetTupleLabel` reads wrong slot (`telos-core/src/vm/dispatch.rs:6339-6349`):**
   `tuple.find_label_offset(label)` returns a **labeled-lane-relative** offset `0..lab_len` (`product/shape.rs:106-119`), NOT a root storage index. `vm/dispatch.rs:6341` passes `slot_idx` directly into `tuple.load_slot_checked(slot_idx)` (which indexes `root_index` starting at positional `0`!). On `(10, a: 20)`, `TryGetTupleLabel(#a)` returns `10` instead of `20`; on a `TupleSlice` with `lab_start > 0`, it reads out-of-slice storage. Must use `tuple.get_labeled_value(slot_idx)` (or `load_total_checked(tuple.positional_len() + slot_idx)`).
2. **ZERO-DISPATCH PURITY VIOLATIONS (`MATCH-I06`, `MATCH-I12`) in `telos-core/src/compiler/lib/patterns.rs`:**
   `emit_class_test` (`465-472`) sends `.class` + global lookup; `emit_size_test` (`499-507`) sends `.size` + `==`/`>=`; `emit_element_read` (`1096-1104`) sends `.at(_)` + `.unwrapOr(nil)`; `emit_lookup_temp_at_depth` (`584-596`), `emit_option_test` (`509-514`), and `emit_option_value_temp_at_depth` (`572-582`) send `.get(_)`, `.isSome`, `.unwrapOr(nil)`; `emit_list_rest_temp_at_depth` (`598-636`) sends global `List()`, `.size`, `<`, `.at(_)`, `.append(_)`, `+`. Any subclass/override or dispatch hook breaks pattern purity.
3. **SEQUENCE `List`-ONLY & NON-OWNER-PRESERVING `*rest` BUG (`patterns.rs:424-441`, `MC-COL-01`):**
   `ExecutablePattern::List` checks `class === List` only — rejects `Array<T>` and `Vector<T>`. `*rest` always allocates a `List`, violating `MATCH-I11`, and drops `Heap::retained_runtime_type` so `tail is List<Int>` / `tail is Array<Int>` fails inside the arm body.
4. **TUPLE TWO-LANE & ORDERING BUGS (`patterns.rs:403-422`, `MC-PROD-05`, `MC-PROD-06`):**
   Checks total `size == entries.len()` only; fails to validate separate `(positional_len, labeled_len)` bounds, uses unordered `TryGetTupleLabel` instead of ordered labeled-lane prefix matching, lacks `*pos`/`**lab`/`***all`/`...`, and breaks on `MetadataTuple` (`class === Tuple` vs `is_tuple_like`).
5. **RECORD OPEN-BY-DEFAULT & SYMBOL-ONLY BUG (`patterns.rs:442-451`, `MC-PROD-01..03`):**
   Emits no exact field-count check (so `{ a }` matches `{ a: 1, b: 2 }`), only accepts `Box<str>` Symbol keys (misses `String`/`Int`/`Bool` `FieldKey`), omits `...` and `**rest` in `ExecutablePattern::Record`, and uses dynamic `.get(_)`.
6. **MAP EMPTY-CHECK & KEY-ENCODING BUG (`patterns.rs:452-461, 781-787`, `MC-COL-03`):**
   `Map {}` emits zero size check (matches non-empty Maps); `pattern_key_value` truncates `BigInt` via `i64::from_str_radix(...).unwrap_or_default()`, ignores negative signs, and lacks `Bool` keys; `Map` lookup goes through `.get(_)` -> `send_hash`/`send_eq` instead of pure Rust HAMT descent.
7. **NOMINAL PRODUCT DISCARD-REST REJECTION (`semantic_lowering.rs:10469`):**
   `product.fields.len() != info.components.iter().filter(|c| c.is_projectable()).count()` unconditionally rejects `Point(x, ...)` and `Account { id, ... }`.
8. **LEGACY AST `let` DESTRUCTURING & BROKEN `Pattern::Or` (`patterns.rs:804-1091`, `MC-SITE-01`):**
   `compile_certified_product_binding` rejects every `ExecutablePattern` other than `Product` (`patterns.rs:861`), falling back to raw AST `compile_pattern_bind_from_slot` which hardcodes `"Some"`/`"None"` by string name (`1009-1020`, violates `MATCH-I01`) and executes **all** `Pattern::Or` alternatives sequentially (`935-940`) instead of short-circuiting.
9. **VIRTUAL-VARIANT OPTIMIZATION UNSOUNDNESS (`match_expr.rs:46-97, 281-352`, `product_opt.rs:1055-1085`, `MATCH-I22`):**
   - `product_opt.rs:1064` only checks `matches!(arm.pattern, Pattern::Name { .. })` at root — misses `Pattern::TypeTest`, `Pattern::Or` containing a whole binding, and never visits `arm.guard`.
   - `emit_virtual_variant_pattern` (`match_expr.rs:319`) calls `reserve_pack_scratch` dynamically inside arm/OR loops (growing `num_locals` per OR branch instead of using `frame.temp_slots`), cannot handle guards, and errors on `Binding` / `TypeTest` / literals.
   - `loops.rs:107` inspects raw AST `!matches!(lane.pattern, Pattern::Name { .. })` instead of resolved `ExecutablePattern::Binding`, which would mis-lower `for None in opts` if bare `None` resolves to a nullary variant!
10. **LEGACY `RelationOp::Matches` & MISSING WILDCARD-BASE SELECTOR SUPPORT (`expr.rs:4230-4236`, `heap/selector_pattern.rs:14-18`, `executable/constant.rs:84-99`):**
    `RelationOp::Matches` compiles `a matches b` to `b.matches(a)` routed method send (`MC-PRED-01`). `RuntimeSelectorBase`, `SelectorBaseV1`, and `SelectorKindPatternV1` lack wildcard `Any` base/kind variants required for `#_`, `#_=(_)`, `#_(...)`, `#_...`, `#...` (`MC-SEL-04`).

### 1.3 Reuse vs Refactor vs Delete/Retire Matrix

| Component | Disposition | Concrete Action |
|---|---|---|
| `VM::semantic_same` (`vm/exactness.rs`) | **REUSE** | Already implements zero-dispatch exact equality for `Bool`, `Char`, `Int`/`LargeInt` (no `Float` coercion!), `String`, `Symbol`, `Unit`. |
| `TypeTestClasses` / `TypeTestReified` / `TypeTestSurface` / `TypeTestRuntime` (`vm/dispatch.rs`, `typing/membership.rs`) | **REUSE** | Single certified membership kernel (`TT-ONE-MEMBERSHIP-KERNEL`); reuse unchanged for general `P is T`, `is T`, `(P is T) is U`, and `TestOf<B>`. |
| `TupleSliceObject` + `TupleView` + `retained_tuple_descriptor_type` (`heap/tuple.rs`, `product/view.rs`, `typing/reify.rs`) | **REUSE** | O(1) root-relative Tuple slicing with automatic exact runtime type projection for `*pos`, `**lab`, `***all`. |
| `RecordView` + `finish_record` (`product/view.rs`, `product/mod.rs`) | **REUSE** | Sorted `logical_keys: &[FieldKey]` binary search (`get_by_value`) + canonical record construction for `**rest`. |
| `VM::decode_selector_value` (`vm/selector.rs:116`) | **REUSE** | Zero-dispatch `Selector` decoding from `Object::Data` for `MatchSelectorPattern`. |
| `ConstantRecipeV1::{Unit, EmptyRecord, Boolean, Integer, Character, Symbol, String, BigInteger, SelectorPattern}` | **REUSE + EXTEND** | Already persisted in `.telosc`; extend `SelectorBaseV1`/`SelectorKindPatternV1` with `Any` gated on V50. |
| `ExecutablePattern`, `ExecutableMatchArm`, `MatchLoweringSpec`, `PatternSiteLoweringSpec` (`semantic_lowering.rs`) | **REFACTOR** | Generalize to full pattern IR + guard metadata + `MatchTestLoweringSpec` + `checked_dynamic_boundary`. |
| `patterns.rs` (`setup_pattern_frame`, `count_pattern_temp_depth`, `emit_executable_pattern`, `compile_certified_declaration_binding`) | **REFACTOR** | Emit 100% pure compiler-owned opcodes; unify all `let`/`let mut`/`const` onto `PatternSiteLoweringSpec`; fix `TryGetTupleLabel` bug in `vm/dispatch.rs`. |
| `match_expr.rs` & `product_opt.rs` | **REFACTOR** | Add guard execution/rollback, unreachable-arm elision, `Never` empty match, sound virtual-variant gating, and `Expr::MatchTest` traversal. |
| `CallablePatternV1`, `CallableMatchArmV1`, `CallablePatternSpaceV1`, `CallableCoverageWitnessV1`, `proof.rs`, `fingerprint.rs`, `roots.rs` | **REFACTOR** | Batched `SEMANTIC_WORLD_SCHEMA_V78 -> V79` upgrade preserving backward decoding of `V8..=V78`. |
| `expr.rs:4230-4236` (`RelationOp::Matches`) | **DELETE / RETIRE** | Remove legacy chainable `RelationOp::Matches` send; replace with `Expr::MatchTest`. |
| Legacy AST destructuring in `patterns.rs` (`compile_pattern_bind_from_slot`, `contains_char_literal`, `emit_class_test`, `emit_required_class_check`, `emit_size_test`, `emit_option_test`, `emit_lookup_temp*`, `emit_element_read`, `emit_list_rest_temp*`, `emit_record_rest_temp`, `compile_list_rest_and_bind`) | **DELETE / RETIRE** | Eliminates all user-dispatchable sends and spelling-based `"Some"`/`"None"` checks in pattern execution. |

### 1.4 Blast-Radius Audit

Every consumer touched by Track 4 IR / Opcode / Schema changes (live-verified):
- **Bytecode enum (`telos-core/src/bytecode.rs`):** `BYTECODE_NAMES`, `Bytecode::index`, `Bytecode::VARIANTS`, `telos-core/src/disasm.rs`, `telos-core/src/opcode_stats.rs`, `telos-core/src/vm/dispatch.rs`, `telos-core/src/artifact/instruction.rs`, `telos-compiler-artifact/src/executable/instruction.rs` (`OPCODE_MANIFEST_V1`, `PortableInstructionV1`, `test_variants()` assertion at line 608 updating `170 -> 184`).
- **Executable Schema V50 / ABI V22:** `telos-compiler-artifact/src/executable/{mod.rs, compatibility.rs, image.rs, constant.rs}`, `telos-compiler-artifact/src/container.rs:224-273`, `telos-core/src/artifact/{validate.rs, capture.rs, materialize.rs, project.rs, semantic_materialize.rs}`, `telos-core/src/modules/canonical_artifact.rs`.
- **`PatternResolution` / `ExecutablePattern` exhaustiveness matches:**
  - `telos-core/src/modules/semantic_lowering.rs` (`project_pattern_resolution`, `collect_product_pattern_type_roots`)
  - `telos-core/src/compiler/lib/{patterns.rs, match_expr.rs, loops.rs, mod.rs (predeclare_known_globals::collect_pattern), product_opt.rs}`
  - `telos-core/src/artifact/validate/case_provenance.rs:980-1055`
  - `telos-semantic/src/types/proof.rs:405-520`
  - `telos-semantic/src/artifact/{export/proof.rs, import/proof.rs, roots.rs}`
  - `telos-semantic/src/db/fingerprint.rs:3209, 3303, 4302-4580, 5977, 6084`
  - `telos-semantic/src/phase_evidence.rs:612-700, 1975-1985`
  - `telos-semantic/src/static_callable.rs:1736-1785`
  - `telos-compiler-artifact/src/semantic/world/proof.rs` (`CallablePatternV1`, `collect_case_candidates`, `mark_wire_pattern_bindings`, `validate_proofs`)
- **`SelectorBase` / `SelectorKindPattern` wildcard-base consumers:** `telos-core/src/heap/selector_pattern.rs`, `telos-compiler-artifact/src/executable/constant.rs`, `telos-compiler-artifact/src/semantic/world.rs:3818`, `telos-core/src/artifact/{materialize.rs:1532, project.rs:316, semantic_materialize.rs:1344}`, `telos-semantic/src/artifact/{export.rs:4901, import.rs:5009, denotation_import.rs:212}`, `telos-semantic/src/metadata/{export.rs:255, import.rs:52}`.

---

## Part II — Architectural & Patch-Grade Implementation Plan

### 2.1 Plan Contract (`FIXED` / `MECHANICALLY FLEXIBLE` / `VERIFY-FIRST`)

- **FIXED (Must Preserve):**
  1. **Zero user dispatch during pattern execution (`MATCH-I06`, `MATCH-I12`):** Every scalar check, discrete range check, selector/selector-pattern check, Tuple/Record/Sequence/Map shape check, element/key lookup, and rest slice executes exclusively through compiler-owned VM opcodes and `typing/membership.rs`. Zero `.class`/`.size`/`.at(_)`/`.get(_)`/`.isSome`/`.unwrapOr(_)`/`==`/`<`/`hash` sends during pattern matching.
  2. **Single membership kernel (`TT-ONE-MEMBERSHIP-KERNEL`):** `P is T`, `is T`, `(P is T) is U`, and `P is t` (`TestOf<B>`) reuse `TypeTestClasses`/`TypeTestReified`/`TypeTestSurface`/`TypeTestRuntime` with zero duplicated runtime typing logic.
  3. **Transactional staging & rollback (`MATCH-I04`, `MATCH-I15`):** Scrutinee evaluates once; pattern bindings stage into arm-local scratch slots; guards see pattern bindings as immutable locals; guard failure closes captured upvalues on visible slots and rolls back all arm scratch slots before attempting arm `i+1` against the snapshotted scrutinee.
  4. **Batched minimal schema/ABI bump budget (`MATCH-I21`):** Exactly **one** `SEMANTIC_WORLD_SCHEMA` bump (`V78 -> V79`) and **one** `EXECUTABLE_SCHEMA` / `PORTABLE_BYTECODE_ABI` bump (`V49 -> V50` / `V21 -> V22`) for the entire program; all older readable schemas (`V8..=V78`, `V1..=V49`) remain backward-decodable; `artifacts/universe.telosc` is regenerated at most once at certification.
  5. **No `Pack` patterns (`TDR-0111`) and no lossy `Blocked` degradation (`MATCH-I16`):** Missing or non-`Proven` lowering products fail closed (`ProjectionError` / `CompilerError`), never falling back to AST destructuring or weaker runtime checks.
  6. **GC rooting safety across allocations & fiber yields:** Every heap-allocating pattern opcode (`SliceTupleRest`, `SliceRecordRest`, `SliceSequenceRest`) roots source operands via `vm.temp_roots` before allocating and preserves `retained_runtime_type`.
- **MECHANICALLY FLEXIBLE (Implementer May Adapt Locally):**
  - Exact helper function names, private module splits (e.g., splitting `patterns.rs` into `patterns.rs` + `pattern_ops.rs` or splitting VM pattern opcode handlers into `vm/pattern_ops.rs`), exact enum field ordering within internal non-wire Rust structs, and choice of local stack-balancing helper idioms.
  - Exact numeric opcode tag numbering if another concurrent feature claims `171` before merge (as long as tags remain contiguous and strictly registered in `OPCODE_MANIFEST_V1` under `PORTABLE_BYTECODE_ABI_V22`).
- **VERIFY-FIRST (Check Before Implementation):**
  1. Confirm Track 1's exact `SelectorPattern` / `BasePattern` / `SelectorKindPattern` Rust representation in `telos-common/src/selector.rs` before writing `RuntimeSelectorPattern` and `SelectorBaseV1` codecs.
  2. Confirm Track 2's exact `PatternResolution` / `MatchArmResolution` (guard field) / `MatchTestResolution` types in `telos-semantic/src/match_semantics.rs` before finalizing `semantic_lowering.rs` and `world/proof.rs`.
  3. Confirm Track 3's exact `PatternSpaceSummary` and `CoverageWitness` variants before locking `CallablePatternSpaceV1` / `CallableCoverageWitnessV1` wire tags in `SEMANTIC_WORLD_SCHEMA_V79`.
  4. Confirm no unrelated commit advanced `SEMANTIC_WORLD_SCHEMA_CURRENT`, `EXECUTABLE_SCHEMA_V49`, or `PORTABLE_BYTECODE_ABI_V21` on the target branch before cutting `V79`/`V50`/`V22`.

---

### 2.2 Complete Executable Lowering IR Design (`telos-core/src/modules/semantic_lowering.rs`)

#### 2.2.1 `ExecutablePattern` and Supporting Types

```rust
/// Canonical discrete map pattern key (MATCH-I06, products-sums-and-collections.md §5.2).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExecutableMapKey {
    Symbol(Box<str>),
    String(Box<str>),
    Int(num_bigint::BigInt),
    Bool(bool),
}

/// Bitmask of recognized canonical sequence owners (`MATCH-I11`).
/// Bits: 1 = List, 2 = Array, 4 = Vector, 7 = AnyRecognized.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExecutableSequenceOwnerMask(pub u8);
impl ExecutableSequenceOwnerMask {
    pub const LIST: Self = Self(1);
    pub const ARRAY: Self = Self(2);
    pub const VECTOR: Self = Self(4);
    pub const ANY_RECOGNIZED: Self = Self(7);
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExecutableRestPlan {
    /// Exact/closed lane: no surplus elements/keys allowed.
    Closed,
    /// Open lane (`...`): surplus elements/keys allowed and discarded (zero allocation).
    Discard,
    /// Open lane (`*P`, `**P`, `***P`): capture remaining lane as fresh value and match child.
    Capture(Box<ExecutablePattern>),
}

/// Runtime `TestOf<B>` carrier source inside `P is target` (`type-tests-and-or-patterns.md §1.2`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExecutableCarrierTarget {
    /// Lexical local / upvalue / linked / global binding.
    Binding { name: Box<str>, range: SourceRange },
    /// Qualified path / property chain (e.g. `mod.shapeTest` or `holder.test`), evaluated once when reached.
    Path { segments: Box<[Box<str>]>, range: SourceRange },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExecutablePattern {
    Wildcard,
    Bool(bool),
    Char(char),
    Int(num_bigint::BigInt),
    String(Box<str>),
    Symbol(Box<str>),
    Unit,
    /// Discrete Int interval (`..b`, `..=b`, `a..`, `a..b`, `a..=b`). Never matches Float.
    IntRange {
        lower: Option<num_bigint::BigInt>,
        upper: Option<num_bigint::BigInt>,
        inclusive_upper: bool,
    },
    /// Normalized closed inclusive Unicode scalar range `[min_scalar, max_scalar]`
    /// (surrogates excluded by normalization at projection time; `..b`, `a..`, `a..b`, `a..=b` all collapse here).
    CharRange {
        min_scalar: u32,
        max_scalar: u32,
    },
    /// Exact Selector or wildcard/named/subscript SelectorPattern (both match `Selector` values via `MatchSelectorPattern`).
    SelectorPattern(telos_common::selector::SelectorPattern),
    Binding {
        binding_index: u32,
        name: Box<str>,
    },
    /// General positive type-test pattern `P is T` (`is T` lowers with `inner = Wildcard`;
    /// `(P is T) is U` lowers as nested `TypeTest(U, inner: TypeTest(T, inner: P))`).
    TypeTest {
        inner: Box<ExecutablePattern>,
        target_carrier: Option<ExecutableCarrierTarget>,
        operation: TypeTestLoweringOperation,
    },
    Variant {
        candidates: Box<[ExecutableVariantCandidate]>,
    },
    /// Nominal `data` product. Exactness over viewer-visible surface (or `...` discard) is certified statically;
    /// `fields` contains only the matched visible `(component_slot, child)` projections.
    Product {
        owner: DeclarationId,
        membership: Option<Arc<crate::typing::membership::ReifiedTypeTestSpec>>,
        fields: Box<[(u16, ExecutablePattern)]>,
    },
    Or {
        alternatives: Box<[ExecutablePattern]>,
    },
    /// Two-lane ordered anonymous Tuple (`MATCH-I07`, `MATCH-I08`).
    /// Invariant: if `complete_rest` is `Some`, both `pos_rest` and `lab_rest` are `Closed`.
    Tuple {
        positionals: Box<[ExecutablePattern]>,
        pos_rest: ExecutableRestPlan,
        labeled: Box<[(Box<str>, ExecutablePattern)]>,
        lab_rest: ExecutableRestPlan,
        complete_rest: Option<Box<ExecutablePattern>>,
    },
    /// Unordered anonymous Record keyed by full `FieldKey` (`Symbol | String | Int | Bool`).
    Record {
        entries: Box<[(telos_semantic::field_key::FieldKey, ExecutablePattern)]>,
        rest: ExecutableRestPlan,
    },
    /// Canonical recognized sequence (`List`, `Array`, `Vector`) with owner-preserving `*rest`.
    Sequence {
        owners: ExecutableSequenceOwnerMask,
        elements: Box<[ExecutablePattern]>,
        rest: ExecutableRestPlan,
    },
    /// Canonical persistent `Map`: `empty_only == true` for `Map {}`, `false` for `Map { ... }` and `Map { k: p }`.
    Map {
        empty_only: bool,
        entries: Box<[(ExecutableMapKey, ExecutablePattern)]>,
    },
}
```

#### 2.2.2 Arm, Match, Pattern-Site & Match-Test Lowering Specs

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExecutableGuardDisposition {
    /// Statically proven true (T1077); guard expression still checked if pure, body reachable.
    AlwaysTrue,
    /// Statically proven false; arm body is dead/unreachable and MUST NOT be compiled.
    AlwaysFalse,
    /// Runtime `Bool` expression evaluated once after pattern succeeds.
    Runtime,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableMatchArm {
    pub arm_index: u32,
    pub pattern: ExecutablePattern,
    pub bindings: Box<[ExecutableBindingSpec]>,
    pub guard: Option<ExecutableGuardDisposition>,
    /// True iff semantic usefulness is `Useful` and `guard != Some(AlwaysFalse)`.
    /// Dead arms skip body compilation because the checker does not populate lowering facts for dead bodies.
    pub reachable: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PatternSiteLoweringSpec {
    pub pattern: ExecutablePattern,
    pub bindings: Box<[ExecutableBindingSpec]>,
    /// True for `let P = dynVal` on explicit `Dynamic` boundary (`evaluation-and-sites.md §4.5`).
    pub checked_dynamic_boundary: bool,
}

/// Certified lowering spec for `x matches P` and `x not matches P` (`MATCH-I19`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchTestLoweringSpec {
    pub negated: bool,
    /// If statically proven constant (`Some(observed_bool)` already incorporating `negated`),
    /// subject still evaluates once (`MATCH-I02`, `MC-PRED-05`), is popped, and `observed_bool` is pushed.
    pub constant_result: Option<bool>,
    /// Strictly binding-free pattern (verified empty bindings at projection time).
    pub pattern: ExecutablePattern,
}
```

- Add `LoweringSiteKind::MatchTest` (`semantic_lowering.rs:61-78`) and `pub match_tests: BTreeMap<LoweringSite, MatchTestLoweringSpec>` on `ModuleLoweringSemantics` (`semantic_lowering.rs:2256`).
- Remove the bug in `project_pattern_resolution` for `PatternResolution::Product` (`semantic_lowering.rs:10469`): validate that every projected `field.component` is projectable and unique (dropping the `fields.len() != projectable_count` rejection so `Point(x, ...)` and `Account { id, ... }` lower cleanly!).
- Update `collect_product_pattern_type_roots` (`semantic_lowering.rs:6802-6855`) to recurse through `TypeTest.inner`, `Tuple.{positionals, pos_rest, labeled, lab_rest, complete_rest}`, `Record.{entries, rest}`, `Sequence.{elements, rest}`, `Map.entries`.
- `CharRange` normalization at projection time: convert half-open `a..b` or `..b` to closed inclusive `[min, max]` over Unicode scalar values (stepping across the `U+D800..=U+DFFF` surrogate gap: `prev_scalar('\u{E000}') == 0xD7FF`). Empty ranges already rejected by checker; projection re-asserts `min_scalar <= max_scalar` fail-closed.

---

### 2.3 Bytecode & VM Opcode Strategy (Minimal-Churn, 100% Pure, Single ABI Bump)

All pattern matching lowers onto **existing opcodes + exactly 14 new linear fallthrough opcodes (`tags 171..=184`)** introduced in a single `PORTABLE_BYTECODE_ABI_V21 -> V22` (`EXECUTABLE_SCHEMA_V49 -> V50`) cut. Zero new semantic pool tables are required!

#### 2.3.1 Reused Existing Opcodes (Zero Churn)

| Pattern Construct | Reused Bytecode Sequence | Purity / Exactness Verification |
|---|---|---|
| `Bool(b)` | `GetLocal(v); True/False; Same; JumpIfFalse` | `VM::semantic_same`: immediate bit compare. |
| `Char(c)` | `GetLocal(v); Constant(Char(c)); Same; JumpIfFalse` | Immediate scalar compare. |
| `Int(n)` (both `i64` & `BigInt`) | `GetLocal(v); Constant(Int/BigInteger(n)); Same; JumpIfFalse` | `vm/exactness.rs:146-160`: compares `Int`/`LargeInt` mathematically, **rejects `Float` (`1` != `1.0`)**, zero user dispatch (`MC-LIT-01`, `MC-LIT-04`). |
| `String(s)` | `GetLocal(v); Constant(Str(s)); Same; JumpIfFalse` | `vm/exactness.rs:162-167`: exact UTF-8 string compare. |
| `Symbol(s)` | `GetLocal(v); Constant(Symbol(s)); Same; JumpIfFalse` | Immediate interned `Symbol` ID compare. |
| `Unit` | `GetLocal(v); Constant(Unit); Same; JumpIfFalse` | Immediate `Value::unit()` compare. |
| `P is T` / `is T` / `P is t` | `GetLocal(v); [load carrier]; TypeTest{Classes,Reified,Surface,Runtime}(negated: false); JumpIfFalse; <emit inner P on v>` | Single certified membership kernel (`MATCH-I12`). |
| `Variant` | `GetLocal(v); IsVariant(var_idx); JumpIfFalse; GetVariantPayload(slot)` | Preserves all `CaseProvenanceAnchor` IP registrations (`case_provenance.rs`). |
| `Product` | `GetLocal(v); TypeTestClasses/TypeTestReified; JumpIfFalse; GetDataComponent(slot)` | Preserves nominal & applied generic ownership checks. |
| `Tuple` slot reads | `GetLocal(v); GetTupleSlot { labeled: false/true, index }` | Existing opcode (`vm/dispatch.rs:6301`) handles `Tuple`, `TupleSlice`, `MetadataTuple`, `Unit` with zero dispatch! |

#### 2.3.2 New Compiler-Owned Pattern Opcodes (`PORTABLE_BYTECODE_ABI_V22`, Tags `171..=184`)

Every new opcode has `ControlFlowKindV1::Fallthrough`, static linear stack effect, zero user dispatch, and explicit existential unwrapping (`self.unwrap_existential(val)`):

| Tag | Opcode & Operands | Stack Effect | Runtime Semantics & Invariants |
|---|---|---|---|
| `171` | `MatchIntRange { has_lower: bool => Flag, has_upper: bool => Flag, inclusive_upper: bool => Flag }` | `pop (1 + has_lower + has_upper), push 1 (Bool)` | Unwraps existential on `value`. Rejects `Float` and non-`Int` immediately (`false`). Immediate `i64` fast path when all present operands are immediate `Int`; `BigInt` compare when any operand is `Object::LargeInt` (`MC-LIT-01`, `MC-LIT-04`, `MATCH-I06`). Lower/upper constants use existing `ConstantRecipeV1::{Integer, BigInteger}`. |
| `172` | `MatchCharRange { min_scalar: u32 => Count, max_scalar: u32 => Count }` | `pop 1, push 1 (Bool)` | Validator checks `min_scalar <= max_scalar <= 0x10FFFF` and neither is a surrogate. Unwraps existential; checks `value.as_char().is_some_and(|c| { let u = c as u32; u >= min_scalar && u <= max_scalar })`. Zero constant pool entries, O(1). |
| `173` | `MatchSelectorPattern { pattern: u16 => SelectorSpecification }` | `pop 1, push 1 (Bool)` | Constant must be `ConstantRecipeV1::SelectorPattern`. Unwraps existential; calls `vm.decode_selector_value(val)` (`vm/selector.rs:116`). If `None` -> `false`. Otherwise tests `RuntimeSelectorPattern::matches_selector(&sel)` supporting `BasePattern::Any` and `SelectorKindPattern::Any` (`MC-SEL-01..06`). |
| `174` | `MatchTupleShape { min_pos: u16 => Count, pos_open: bool => Flag, min_lab: u16 => Count, lab_open: bool => Flag }` | `pop 1, push 1 (Bool)` | Unwraps existential. Handles `Unit` `(0, 0)`, `Object::Tuple`, `Object::TupleSlice`, and `Object::MetadataTuple` `(meta.len, 0)` (rejects non-Tuple with `false`). Verifies `(if pos_open { pos >= min_pos } else { pos == min_pos }) && (if lab_open { lab >= min_lab } else { lab == min_lab })`. |
| `175` | `CheckTupleLabelAt { index: u16 => Count, label: u16 => SymbolConstant }` | `pop 1, push 1 (Bool)` | Verifies ordered label lane (`MATCH-I08`, `MC-PROD-05`): returns `true` iff `tuple_view.labels().get(index) == Some(&expected_sym)` (`false` on `MetadataTuple` or `Unit`). Paired with existing `GetTupleSlot { labeled: true, index }` for O(1) value extraction. |
| `176` | `SliceTupleRest { pos_skip: u16 => Count, lab_skip: u16 => Count, mode: u8 => Count }` | `pop 1, push 1 (Tuple/Unit)` | `mode`: `0 = PositionalTail` (`[pos_skip..], []`), `1 = LabeledTail` (`[], [lab_skip..]`), `2 = CompleteTail` (`[pos_skip..], [lab_skip..]`). Validator checks `mode <= 2`. Roots source via `vm.push_temp_root`. If resulting `(pos_len, lab_len) == (0, 0)` pushes `Value::unit()`. For `Tuple`/`TupleSlice`: composes O(1) root-relative `TupleSliceObject` (automatically retaining exact projected type via `reify.rs:59-130`!). For `MetadataTuple`: slices `MetadataTupleObject` in O(1) (`MC-PROD-06`). |
| `177` | `MatchRecordShape { min_fields: u16 => Count, open: bool => Flag }` | `pop 1, push 1 (Bool)` | Unwraps existential; calls `vm.record_view_value(val)` (`EmptyRecord` or `Object::Record`, rejects non-Record with `false`). Checks `if open { view.len() >= min_fields } else { view.len() == min_fields }` (`MC-PROD-01`, `MC-PROD-02`). |
| `178` | `TryGetRecordField` | `pop 2 (record, key), push 2 (val_or_nil, found_bool)` | Calls `RecordView::get_by_value(self, key)` (`product/view.rs:179`) — O(log n) binary search over sorted `logical_keys: &[FieldKey]` supporting `Symbol`, `String`, `Int`/`LargeInt`, `Bool` with zero user dispatch. |
| `179` | `SliceRecordRest { excluded_count: u16 => Count }` | `pop (1 + excluded_count), push 1 (Record)` | Pops `excluded_count` `FieldKey` values + `record`. Roots `record` and keys via `vm.temp_roots`. Collects `(FieldKey, Value)` from `RecordView` excluding matched keys; if 0 remain pushes `Value::empty_record()`, else constructs canonical `Record` via `crate::product::finish_record` (`MC-PROD-03`). Zero user dispatch. |
| `180` | `MatchSequenceShape { min_len: u16 => Count, open: bool => Flag, owner_mask: u8 => Count }` | `pop 1, push 1 (Bool)` | Validator checks `owner_mask in 1..=7`. Unwraps existential. Checks heap arm directly: `Object::List` (bit `1`), `Object::Array` (bit `2`), `Object::Vector` (bit `4`). Never matches `Slice`/`Buffer`/`FrozenStorage`/user classes (`MC-COL-01`, `MATCH-I11`). Checks `(bit & owner_mask) != 0` and length (`>=` if `open` else `==`). |
| `181` | `GetSequenceElement { index: u16 => Count }` | `pop 1, push 1 (Value)` | Direct O(1) bounds-checked read from `Object::List`, `Object::Array`, or `Object::Vector` without sending `.at(_)` or `.unwrapOr(nil)`. |
| `182` | `SliceSequenceRest { start: u16 => Count }` | `pop 1, push 1 (List/Array/Vector)` | Roots source via `vm.push_temp_root`. Allocates fresh tail preserving exact owner family (`MC-COL-01`, `MATCH-I11`): `Object::List` -> `ListObject`, `Object::Array` -> `ArrayObject` (see Escalation E5 on frozen bit), `Object::Vector` -> `VectorObject`. Propagates `Heap::retained_runtime_type` (`List<T>` / `Array<T>` copied directly; `Vector<T, N>` re-instantiated to `Vector<T, N - start>` via overlay helper!). |
| `183` | `MatchMapShape { empty_only: bool => Flag }` | `pop 1, push 1 (Bool)` | Unwraps existential; checks `matches!(heap.get(id), Object::Map(_))` ONLY (never `MutMap`). If `empty_only`, requires `map.is_empty()` (`MC-COL-03`). |
| `184` | `TryGetMapStaticKey` | `pop 2 (map, static_key), push 2 (val_or_nil, found_bool)` | Pure Rust HAMT descent on `Object::Map` (`PersistentKeyedObject`): computes canonical scalar hash in Rust (`Symbol`/`Bool`/`String`/`Int`/`LargeInt` matching `primitive/{symbol,boolean,string,number}.rs`), descends `Branch` by `fragment(hash, shift)`, compares `Leaf`/`Collision` key in pure Rust with zero `send_hash`/`send_eq` (see Escalation E1 for `Int` vs `Float` key policy). |

**Live Bugfix Included in Same Runtime Slice:**
- Fix `Bytecode::TryGetTupleLabel` (`telos-core/src/vm/dispatch.rs:6339-6349`): replace `tuple.load_slot_checked(slot_idx)` with `tuple.get_labeled_value(slot_idx).ok_or_else(...)` so existing callers and pre-V50 bytecode read the labeled lane instead of positional slot `0`.

**Runtime `SelectorPattern` Wildcard Extension (`telos-core/src/heap/selector_pattern.rs`):**
- Extend `RuntimeSelectorBase` with `Any` (alongside `Named(Symbol)` and `Subscript`) and `RuntimeSelectorKindPattern` with `Any` (for `#...`).
- Add `RuntimeSelectorPattern::matches_selector(&self, selector: &Selector, interner: &Interner) -> bool` (checking base, kind, prefix, suffix, gap cleanly — unlike `matches_call` which assumes caller checked base!). Keep `matches_call` intact for Family dispatch.

---

### 2.4 Transactional Staging, Guards, OR-Rollback, `matches` & All Pattern Sites

#### 2.4.1 `PatternExecutionFrame` & `count_pattern_temp_depth` (`patterns.rs`)

Because `TryGetRecordField` and `TryGetMapStaticKey` return `(value, found_bool)` directly on the stack (just like `TryGetTupleLabel`) and `SliceSequenceRest`/`SliceRecordRest`/`SliceTupleRest` are single opcodes with zero loop-counter locals, `count_pattern_temp_depth` simplifies cleanly:

```rust
pub(crate) fn count_pattern_temp_depth(pattern: &ExecutablePattern) -> usize {
    match pattern {
        Wildcard | Bool(_) | Char(_) | Int(_) | String(_) | Symbol(_) | Unit
        | IntRange { .. } | CharRange { .. } | SelectorPattern(_) | Binding { .. } => 0,
        TypeTest { inner, .. } => count_pattern_temp_depth(inner),
        Variant { candidates } => candidates.iter().flat_map(|c| c.fields.iter()).map(child_temp_depth).max().unwrap_or(0),
        Product { fields, .. } => fields.iter().map(|(_, c)| child_temp_depth_pat(c)).max().unwrap_or(0),
        Or { alternatives } => alternatives.iter().map(count_pattern_temp_depth).max().unwrap_or(0),
        Tuple { positionals, pos_rest, labeled, lab_rest, complete_rest } => {
            let p = positionals.iter().map(child_temp_depth_pat).max().unwrap_or(0);
            let l = labeled.iter().map(|(_, c)| child_temp_depth_pat(c)).max().unwrap_or(0);
            let pr = rest_temp_depth(pos_rest);
            let lr = rest_temp_depth(lab_rest);
            let cr = complete_rest.as_deref().map_or(0, child_temp_depth_pat);
            p.max(l).max(pr).max(lr).max(cr)
        }
        Record { entries, rest } => {
            let e = entries.iter().map(|(_, c)| 1 + count_pattern_temp_depth(c)).max().unwrap_or(0);
            e.max(rest_temp_depth(rest))
        }
        Sequence { elements, rest, .. } => {
            let e = elements.iter().map(child_temp_depth_pat).max().unwrap_or(0);
            e.max(rest_temp_depth(rest))
        }
        Map { entries, .. } => entries.iter().map(|(_, c)| 1 + count_pattern_temp_depth(c)).max().unwrap_or(0),
    }
}
// where child_temp_depth_pat(Wildcard | Binding) = 0 (direct stage into staging_slot!), else 1 + count_pattern_temp_depth(c)
// and rest_temp_depth(Closed | Discard) = 0, Capture(c) = child_temp_depth_pat(c)
```

Notice the optimization built right into staging: when a child of `Variant`, `Product`, `Tuple`, `Sequence`, or `Capture` is `ExecutablePattern::Binding`, we write the extracted value directly into `frame.staging_slots[binding_index]` with zero intermediate temp copy, and when it is `Wildcard` we skip emitting extraction/slicing completely!

#### 2.4.2 Arm Execution with Guards (`match_expr.rs`, `MATCH-I02`, `MATCH-I04`, `MATCH-I15`, `MC-GRD-01..06`)

Exact bytecode layout for `match subject { P_i [if G_i] => B_i }`:

1. **Empty `Never` match (`node.arms.is_empty()`):**
   Compile `node.value` once (diverges), emit `Bytecode::Pop` + `Bytecode::MatchInvariantFailure`, return.
2. **Normal match:**
   - Evaluate `node.value` once -> store in `$match_scrutinee`; reserve `$match_result`.
   - For each arm `(arm_idx, arm)`:
     - **Dead arm skip:** If `!arm_spec.reachable` (either `usefulness != Useful` or `guard == Some(AlwaysFalse)`):
       - If `arm_spec.guard == Some(AlwaysFalse)` and `arm_spec.usefulness == Useful`: we do **not** compile `arm.branch` (checker skips dead arm bodies, matching `mod.rs:1164`). Do **not** evaluate dead arm code!
       - Continue to next arm!
     - `begin_scope()` -> `frame = setup_pattern_frame(&arm_spec.bindings, &arm_spec.pattern, arm.range)` (visible locals initially bound under synthetic `$pattern_visible` names with `mutable = false`, preventing `target is target` self-shadowing!).
     - Emit `emit_executable_pattern[_for_case](&arm_spec.pattern, scrutinee_slot, &frame, &mut pattern_failures, arm.range)`.
     - Compute `arm_scratch_count = num_locals - frame.scope_start`. (Verify `num_locals` did not grow during `emit_executable_pattern` — debug-assert `temp_slots` never overflowed!)
     - `commit_pattern_frame(&frame, arm.range)` — copies `staging_slots` -> `visible_slots` and exposes real source names as **immutable** locals (`mutable = false`).
     - Push `CaseWitnessScope` onto `case_witness_scopes`.
     - **If `arm.guard` is `Some(guard_expr)`:**
       - Compile `guard_expr` (sees committed immutable pattern bindings + `CaseWitnessScope`).
       - Emit `guard_fail = emit_forward_jump(Bytecode::JumpIfFalse, guard_range)`.
       - Note on closures capturing pattern bindings inside `guard_expr`: we track whether any `visible_slot` became `is_captured` during `guard_expr` (or body) — on the `guard_fail` path, emit `CloseUpvalue(slot)` for any captured visible slot BEFORE releasing scratch locals!
       - Note on fiber yield in `guard_expr`: `$match_scrutinee` and `visible_slots` are active frame stack slots -> traced by `VM::trace_roots` (`vm/gc.rs:197`). Abrupt control (`throw`/`return`/`break`/`continue`) unwinds directly through `control_stack`/`ensure` without reaching `guard_fail`.
     - Compile `arm.branch` -> `SetLocal(result_slot); Pop`.
     - Pop `CaseWitnessScope`.
     - `end_scope(arm.range)` (closes upvalues for captured arm locals) + `emit_release_scratch_range(frame.scope_start, arm_scratch_count, arm.range)`.
     - Emit `jump_end = emit_forward_jump(Bytecode::Jump, arm.range)`.
     - **Failure / rollback label (`next_arm_label`):**
       - Patch `guard_fail` (if any) to a tiny stub that closes captured visible slots (if any) and falls through to `next_arm_label`.
       - Patch all `pattern_failures` to `next_arm_label`.
       - Emit `emit_release_scratch_range(frame.scope_start, arm_scratch_count, arm.range)` — **transactional rollback**: `$match_scrutinee` and outer scope are 100% untouched!
   - Emit `Bytecode::MatchInvariantFailure` after last arm.
   - Patch `end_jumps` -> `GetLocal(result_slot)` -> release `$match_scrutinee` & `$match_result` -> `end_scope`.

#### 2.4.3 `x matches P` and `x not matches P` (`expr.rs`, `MATCH-I19`, `MC-PRED-01..05`)

- **Retire `RelationOp::Matches`:** Delete `telos_ast::ast::RelationOp::Matches` arm in `telos-core/src/compiler/lib/expr.rs:4230-4236`.
- **Add `Expr::MatchTest(test)` arm in `expr.rs`:**
  1. Look up `MatchTestLoweringSpec` via `LoweringSiteKind::MatchTest` at `test.range`.
  2. `begin_scope()`; compile `test.subject` **exactly once** (`MATCH-I02`, `MC-PRED-05`).
  3. If `let Some(observed) = spec.constant_result`:
     - Emit `Bytecode::Pop` (preserving subject side effects/throws/divergence!), then `Bytecode::True` or `Bytecode::False`; `end_scope()`; return!
  4. Otherwise:
     - Store subject in `$match_test_subject` scratch slot.
     - `frame = setup_pattern_frame(&[], &spec.pattern, test.pattern.range())` (zero bindings!).
     - `emit_executable_pattern(&spec.pattern, subject_slot, &frame, &mut failures, test.pattern.range())`.
     - Success path: release `frame` + `subject_slot` -> emit `if spec.negated { False } else { True }` -> `Jump(end)`.
     - Failure path (patch `failures`): release `frame` + `subject_slot` -> emit `if spec.negated { True } else { False }`.
     - `end`: `end_scope()`. Stack delta = `+1` (`Bool`).

#### 2.4.4 Unified Pattern Sites (`if let`, `while let`, `for`, `let`/`let mut`/`const`)

| Site | Live File & Exact Change |
|---|---|
| `if let` | `expr.rs:5035-5078`: Already consumes `PatternSiteLoweringSpec` + `emit_executable_pattern`. Automatically supports all new pattern kinds (ranges, literals, selectors, `P is T`, closed Tuple/Record, `List`/`Array`/`Vector`, `Map {}`, nested OR). |
| `while let` | `expr.rs:5133-5195`: Already consumes `PatternSiteLoweringSpec` + `emit_executable_pattern`. Verify `frame` re-stages freshly each iteration (yes — `setup_pattern_frame` reserves slots once before `loop_start`, `emit_executable_pattern` overwrites `staging_slots`, `commit_pattern_frame` overwrites `visible_slots`, and `CloseUpvalue` runs at `step`). **Subtle check:** on iteration `k >= 2`, `visible_slots` already have their source names bound from iteration `1`, so `commit_pattern_frame` must NOT fail if called with `deferred_visible_names` already installed — and inside iteration `k`, `target is target` could shadow outer `target` if `visible_slots` keep source names across loop iterations! **Fix:** keep `visible_slots` scoped inside the loop body (or rename `visible_slots` back to synthetic before compiling `node.value` and `emit_executable_pattern` — note compile-time local name table is mutated at compile time, NOT runtime, so `setup_pattern_frame` executes once before `emit_executable_pattern`, meaning `target is target` resolves outer `target` during compile of `emit_executable_pattern` and sees bound `target` during compile of `node.body`! Verified sound!). |
| `for` lanes | `loops.rs:88-358`: Fix line 107! Replace `!matches!(for_stmt.lanes[0].pattern, Pattern::Name { .. })` with checking the `ForLanePattern` spec (`!matches!(spec.pattern, ExecutablePattern::Binding { .. })`), so `for None in opts` (contextual nullary variant) routes through `compile_canonical_for_lanes` and raises `"for pattern did not match iterable value"` on mismatch (`MC-SITE-02`) instead of binding a variable named `None`! |
| `let` / `let mut` | `patterns.rs:804-913`: Replace `compile_certified_product_binding` with generalized `compile_certified_declaration_binding` accepting **every** `ExecutablePattern` (proven-total OR `let (Ok(x) \| Error(x)) = res`, closed `Tuple`, closed `Record`, nominal `Product`, single-variant sum, AND explicit `Dynamic` checked-boundary destructuring `let (a, b) = dynVal`, `let { a, b } = dynVal`, `let [h, *t] = dynVal`, `MC-SITE-01`). Retain only the zero-overhead fast path for bare `let x = e` / uninitialized `let mut x`. **Delete** legacy AST `compile_pattern_bind_from_slot` and all user-dispatch helpers! |
| `const` | `mod.rs:1178-1210` & `predeclare_known_globals::collect_pattern` (`mod.rs:1060-1111`): For destructured `const P = e`, look up `DeclarationPattern` spec and register every leaf binding name from `spec.bindings` into `global_static_constants` / `static_const_scopes` (relying on static evaluation to materialize each constant leaf value). Update `collect_pattern` for every new AST `Pattern` variant. |

---

### 2.5 Optimization Soundness Audit & Phase-4 Stabilization (`product_opt.rs`, `match_expr.rs`, `rest_window.rs`)

#### 2.5.1 Mandatory Soundness Fixes (Must Land BEFORE Guards / New Patterns Enable)

1. **`product_opt.rs::visit_match_expr` (`1055-1085`):**
   - Visit every `arm.guard` with `UseContext::Value` so guard reads/captures/mutations are visible to `decide_product_optimization`.
   - Replace `let has_root_whole_binding = match_expr.arms.iter().any(|arm| matches!(arm.pattern, Pattern::Name { .. }))` with a strict recursive predicate `pattern_requires_materialized_scrutinee(pattern: &Pattern) -> bool`:
     - Returns `false` **only** for `Pattern::Wildcard`, `Pattern::Variant(_)`, or `Pattern::Or { alternatives }` where every alternative returns `false`.
     - Returns `true` for `Pattern::Name`, `Pattern::TypeTest`, `Pattern::Tuple`, `Pattern::Record`, `Pattern::List`, `Pattern::Map`, `Pattern::QualifiedProduct`, literals, ranges, selectors!
   - Also visit `Expr::MatchTest(test)` in `visit_expression` (`product_opt.rs:904`): `self.visit_expression(&test.subject, UseContext::Value)` (forces materialization).
2. **`match_expr.rs::emit_virtual_variant_pattern` (`281-352`):**
   - Eliminate dynamic `self.reserve_pack_scratch("$variant_child", range)` at line 319 — claim `frame.temp_slots` via `claim_pattern_temp_at_depth` (fixing the OR-branch local-slot growth bug!).
   - Support arm guards (`if cond`) identically to the materialized path (stage -> commit immutable visible slots -> eval guard -> `JumpIfFalse` closes captured visible upvalues + releases scratch -> next arm) and skip dead arms (`!arm_spec.reachable`).
   - Fail closed (materialize via `product_opt` check above) if any arm pattern is outside `{Wildcard, Variant, Or(Variant|Wildcard)}`.
3. **`ActiveRestWindow` (`product_opt.rs:1686-1760`, `vm/rest_window.rs`):**
   - Verified sound: `collect_elided_rest_params` uses `_ => eligible.clear()`, so any rest parameter entering `match`, `if let`, `while let`, `for`, or `matches` forces materialization into a real `Tuple`. Add explicit unit tests verifying `match *args` / `args matches (1, ...)` never hits `"missing ActiveRestWindow"`!

#### 2.5.2 Planned Phase-4 Optimizations (`MATCH-I22` Strictly Preserved)

1. **Zero-Allocation Discard Rest:** `ExecutableRestPlan::Discard` (`...`, `*_`, `**_`, `***_`) never emits `SliceTupleRest`, `SliceRecordRest`, or `SliceSequenceRest`.
2. **Direct Slot Staging:** `Wildcard` children emit zero projection opcodes; `Binding` children of `Variant`/`Product`/`Tuple`/`Sequence` write straight to `staging_slots` with zero temp copy.
3. **Constant `matches` Fast Path:** `constant_result: Some(b)` evaluates subject once, pops, pushes `b` (zero pattern-frame allocation).
4. **Consecutive Unguarded Discriminant Factoring (Phase 4 slice):** When a contiguous run of unguarded arms matches the same scrutinee against disjoint exact `VariantId`s, `Bool`s, or `Int`/`Char` literals (with no `case_trait_invocations` invalidating `CaseProvenanceAnchor` IP mappings), lower via a compact factored test / switch ladder while strictly preserving arm order, exact single evaluation, and `case_provenance` validation invariants (`validate/case_provenance.rs`).

---

### 2.6 Artifact Schema / ABI Bump Budget, Persistence, GC Roots & Incremental DB (`MATCH-I21`)

#### 2.6.1 Batched Bump Schedule (Minimum Churn)

| Surface | Live Baseline | Target Bump | Count Across Entire Program | Backward Compatibility |
|---|---|---|---|---|
| `SEMANTIC_WORLD_SCHEMA_CURRENT` | `V78` (`world.rs:6886`) | **`V79`** | **1 bump** (batched across Tracks 2/3/4) | `V8..=V78` decoders remain intact; new tags/fields gated on `schema >= SEMANTIC_WORLD_SCHEMA_V79`. |
| `QUERY_FINGERPRINT_ABI_CURRENT` | `V6` (`header.rs:35`) | **`V7`** | **1 bump** (paired with `V79` proof hashing) | Cold-cache rebuild on ABI mismatch; incremental DB detects deterministically. |
| `EXECUTABLE_SCHEMA` | `V49` (`executable/mod.rs:124`) | **`V50`** | **1 bump** | `V1..=V49` images remain decodable & runnable; `requires_executable_schema_v50()` activates only when V50 opcodes (`171..=184`) or `SelectorBaseV1::Any`/`SelectorKindPatternV1::Any` appear. |
| `PORTABLE_BYTECODE_ABI` | `V21` (`executable/mod.rs:167`) | **`V22`** | **1 bump** (paired with `EXECUTABLE_SCHEMA_V50`) | Paired `V50 <-> ABI V22` in `executable/image.rs:765` and `executable/compatibility.rs`. |
| `artifacts/universe.telosc` | Checked-in V78/V49/ABI21 | Rebuild **once** at CERTIFY gate via `telos universe build` | **≤ 1 regeneration** | Existing V49 `universe.telosc` loads cleanly throughout BUILD & STABILIZE! |

#### 2.6.2 `SEMANTIC_WORLD_SCHEMA_V79` Wire Additions (`telos-compiler-artifact/src/semantic/world/proof.rs` & `world.rs`)

1. **`CallablePatternV1` new schema-gated tags (`>= V79`, preserving legacy tags `0..=11`):**
   - `12 => Bool { value: bool }`
   - `13 => Int { negative: bool, magnitude: Vec<u8> }`
   - `14 => String { value: Box<str> }`
   - `15 => Symbol { value: Box<str> }`
   - `16 => Unit`
   - `17 => IntRange { lower: Option<WireBigIntV1>, upper: Option<WireBigIntV1>, inclusive_upper: bool }`
   - `18 => CharRange { min_scalar: u32, max_scalar: u32 }`
   - `19 => ExactSelector { selector: ExactSelectorV1 }`
   - `20 => SelectorPattern { pattern: SelectorPatternSpecV1 }` (extending `SelectorPatternSpecV1` base with `Any` and `SelectorKindPatternV1` with `4 => Any` gated on `>= V79`)
   - `21 => GeneralTypeTest { inner: Box<CallablePatternV1>, subject_type: ArtifactTypeId, target_type: ArtifactTypeId, classification: Result<CallableTypeTestClassificationV1, CallableBlockReasonV1>, target_carrier_expr: Option<u32> }`
   - `22 => TupleV2 { positionals: Vec<CallablePatternV1>, pos_rest: CallableRestPlanV1, labeled: Vec<(Box<str>, CallablePatternV1)>, lab_rest: CallableRestPlanV1, complete_rest: Option<Box<CallablePatternV1>> }`
   - `23 => RecordV2 { fields: Vec<(FieldKeyV1, CallablePatternV1)>, rest: CallableRestPlanV1 }`
   - `24 => Sequence { owners: u8, prefix: Vec<CallablePatternV1>, rest: CallableRestPlanV1 }`
   - `25 => MapV2 { empty_only: bool, entries: Vec<(CallableMapPatternKeyV2, CallablePatternV1)> }`
2. **`CallableMatchArmV1` trailing field (`>= V79`):** `guard: CallableMatchGuardFieldV1(Option<CallableMatchGuardV1>)` where `CallableMatchGuardV1 { guard_expr: u32, disposition: CallableGuardDispositionV1, proof: CallableBranchProofV1 }` (decodes as `None` on `< V79`, mirroring `CallableMatchScrutineeExpressionV1` at `world/proof.rs:572-587`!).
3. **`CallableMatchTestResolutionV1` table (`>= V79`):** trailing `Vec<CallableMatchTestResolutionV1>` on `CallableAnalysisRecordV1/V2` (decodes as empty on `< V79`): `{ expression: u32, negated: bool, subject: TypeKnowledgeV1, pattern: CallablePatternV1, constant_result: Option<bool>, positive_refinement: Option<TypeKnowledgeV1>, negative_refinement: Option<TypeKnowledgeV1> }`. (See Escalation E2.)
4. **`CallablePatternSiteResolutionV1` trailing field (`>= V79`):** `checked_dynamic_boundary: CallableDynamicBoundaryFlagV1(bool)` (decodes as `false` on `< V79`).
5. **`CallablePatternSpaceV1` & `CallableCoverageWitnessV1` (`>= V79`):** Extend tags in lockstep with Track 3's finalized space & authority-filtered witness algebra (preserving existing tags `0..=7` and `0..=5`).

#### 2.6.3 Complete Consumer & GC Root Census Checklist

| Consumer File | Required Update |
|---|---|
| `telos-semantic/src/types/proof.rs` | Freeze every new `PatternResolution` variant, arm `guard` proof (`BranchProofEnvironment`), and `MatchTestResolution` into `FrozenMatchTestResolutionIndex`. |
| `telos-semantic/src/artifact/export/proof.rs` & `import/proof.rs` | Bidirectional wire conversion for `CallablePatternV1` (`12..=25`), `CallableMatchGuardV1`, `CallableMatchTestResolutionV1`, `CallablePatternSpaceV1`, `CallableCoverageWitnessV1`, `checked_dynamic_boundary`, and wildcard `SelectorPatternSpecV1`. Validate all expression/binding ordinals fail-closed. |
| `telos-semantic/src/artifact/roots.rs` | Trace every `TypeId`/`DeclarationId`/`VariantId`/`FieldKey` inside `GeneralTypeTest.inner`, `TupleV2`, `RecordV2`, `Sequence`, `MapV2`, arm guard proofs, and `MatchTestResolution` so provider `.telosc` exports include every reachable type/declaration root (`MC-ART-01`). |
| `telos-semantic/src/db/fingerprint.rs` & `db/dependency.rs` | Hash every new `PatternResolution` variant (distinct discriminant tags, `BigInt` sign+bytes, range bounds/inclusivity, `Sequence` owner mask, `Map` `empty_only`, `TupleV2` lanes + rest plans, `RecordV2` `FieldKey` + rest plan, `SelectorPattern` canonical encoding), arm guard disposition + proof, and `MatchTestResolution`. Verify editing a guard, range bound, record closedness (`...`), or `matches` pattern invalidates the owning callable's semantic fingerprint and dependent lowered artifacts (`MATCH-I21`). |
| `telos-semantic/src/phase_evidence.rs` | Walk `GeneralTypeTest.inner`, `TupleV2`, `RecordV2`, `Sequence`, `MapV2`, guard proofs, and `MatchTestResolution` for phase-evidence completeness. |
| `telos-semantic/src/static_callable.rs` | Update `collect_pattern_bindings` (`1736-1785`) for all new `PatternResolution` variants (especially `GeneralTypeTest.inner`, `TupleV2` rests, `RecordV2` rest, `Sequence` rest). |
| `telos-core/src/artifact/validate.rs` & `validate/case_provenance.rs` | Register stack effects and operand-domain checks for opcodes `171..=184`, `SelectorBaseV1::Any`/`SelectorKindPatternV1::Any` V50 gating, and `CallablePatternV1` V79 validation in `world/proof.rs` (`mark_wire_pattern_bindings`, `collect_case_candidates`, `validate_proofs`). |
| **GC Root Census (`vm/gc.rs`, `heap/trace.rs`, `vm/dispatch.rs`)** | (1) `Object::LargeInt` & `Object::SelectorPattern` constants live in `Chunk::constants` -> already traced via `trace.rs` closure/method traversal. (2) `ReifiedTypeTestSpec` & `RuntimeTestCarrierSpec` live in `ExecutableSemanticPool` -> hold `RuntimeTypeRecipe` handles (nominal roots traced via `Heap::retained_runtime_types`). (3) `SliceTupleRest`, `SliceRecordRest`, `SliceSequenceRest` **must** push source & key `Value`s onto `vm.temp_roots` before any heap allocation (`alloc_tuple_slice`, `finish_record`, `alloc_list`, `alloc_array`, `alloc_vector`) and truncate via RAII/scoped depth guard. (4) Staged bindings, visible bindings, and `$match_scrutinee` occupy active frame slots on `vm.stack` -> automatically traced across allocations, guard execution, and cooperative fiber yields (`vm/gc.rs:197`). |

---

### 2.7 Ordered Implementation Tasks (`T1..T14`) & File Touch Map

Grouped into 4 coherent buildable slices.

#### Slice 1 — VM Pattern Primitives, Bugfixes & Executable ABI V22 / Schema V50 Foundation
- **T1 (`MODIFY`):** Fix live `TryGetTupleLabel` labeled-lane offset bug (`vm/dispatch.rs:6339-6349`). Extend `RuntimeSelectorPattern` (`heap/selector_pattern.rs`) with `RuntimeSelectorBase::Any`, `RuntimeSelectorKindPattern::Any`, and `matches_selector(&Selector, &Interner)`.
- **T2 (`MODIFY`):** Add the 14 pure pattern opcodes (`tags 171..=184`) to `telos-core/src/bytecode.rs`, `disasm.rs`, `opcode_stats.rs`, and implement their VM handlers in `telos-core/src/vm/dispatch.rs` (helper module `telos-core/src/vm/pattern_ops.rs` `NEW` optional) with full `vm.temp_roots` rooting and `retained_runtime_type` propagation (including `Vector<T, N-k>`).
- **T3 (`MODIFY`):** Wire `EXECUTABLE_SCHEMA_V50` + `PORTABLE_BYTECODE_ABI_V22` and `SelectorBaseV1::Any` / `SelectorKindPatternV1::Any` across `telos-compiler-artifact/src/executable/{mod.rs, compatibility.rs, constant.rs, instruction.rs, image.rs}`, `container.rs`, and `telos-core/src/artifact/{instruction.rs, capture.rs, materialize.rs, project.rs, semantic_materialize.rs, validate.rs}`.

#### Slice 2 — Semantic-World V79 Persistence, Proof Freezing & Incremental DB
- **T4 (`MODIFY`):** Bump `SEMANTIC_WORLD_SCHEMA_V78 -> V79` and `QUERY_FINGERPRINT_ABI_V6 -> V7` in `telos-compiler-artifact/src/semantic/{world.rs, world/proof.rs}` and `header.rs`; add V79 wire variants for `CallablePatternV1` (`12..=25`), `CallableMatchGuardV1`, `CallableMatchTestResolutionV1`, `CallablePatternSiteResolutionV1::checked_dynamic_boundary`, `CallablePatternSpaceV1`, `CallableCoverageWitnessV1`, and `SelectorPatternSpecV1` wildcard bases + proof validators (`mark_wire_pattern_bindings`, `collect_case_candidates`, `validate_proofs`).
- **T5 (`MODIFY`):** Update `telos-semantic/src/types/proof.rs`, `artifact/{export/proof.rs, import/proof.rs, roots.rs, export.rs, import.rs}`, `phase_evidence.rs`, `static_callable.rs`, and `db/{fingerprint.rs, dependency.rs}` for complete round-trip and incremental invalidation parity.

#### Slice 3 — Lowering IR, Bytecode Compiler, Guards, `matches` & Unified Sites
- **T6 (`MODIFY`):** Generalize `ExecutablePattern`, `ExecutableMatchArm`, `PatternSiteLoweringSpec`, add `MatchTestLoweringSpec` + `LoweringSiteKind::MatchTest`, fix nominal product `...` projection (`semantic_lowering.rs:10469`), and update `collect_product_pattern_type_roots` in `telos-core/src/modules/semantic_lowering.rs`.
- **T7 (`MODIFY`):** Rewrite `telos-core/src/compiler/lib/patterns.rs`:
  - Update `count_pattern_temp_depth` and `emit_executable_pattern` to emit 100% pure opcodes for every `ExecutablePattern` variant (scalars, `BigInt`, `IntRange`, `CharRange`, `SelectorPattern`, general `P is T`/`is T`/`TestOf<B>` path carrier, `Product` with `...`, two-lane `Tuple` with `*`/`**`/`***`/`...`, closed `Record` with full `FieldKey` and `**rest`/`...`, `Sequence` `List`/`Array`/`Vector` with owner-preserving `*rest`/`...`, `Map {}` + static-key subset, nested `Or`).
  - Unify `let`/`let mut` onto `compile_certified_declaration_binding` (`DeclarationPattern`, incl. proven-total `Or` and checked `Dynamic` boundary); delete legacy AST `compile_pattern_bind_from_slot` and all user-dispatch helpers.
- **T8 (`MODIFY`):** Update `telos-core/src/compiler/lib/match_expr.rs` for arm guards (`P if cond => body`), immutable guard-visible bindings, captured-upvalue closure on guard rollback, dead-arm body skipping, and empty `Never` matches. Fix `product_opt.rs::visit_match_expr` & `emit_virtual_variant_pattern` soundness (`MATCH-I22`).
- **T9 (`MODIFY`):** Retire `RelationOp::Matches` in `telos-core/src/compiler/lib/expr.rs:4230-4236` and implement `Expr::MatchTest` lowering (single scrutinee evaluation, constant fast path, binding-free pattern execution). Update `product_opt.rs::visit_expression` for `Expr::MatchTest`.
- **T10 (`MODIFY`):** Fix `telos-core/src/compiler/lib/loops.rs:107` (use `ForLanePattern` spec instead of raw AST `Pattern::Name` for contextual nullary variants in `for`), update `mod.rs` (`predeclare_known_globals::collect_pattern` + destructured `const` binding registration), and verify `case_provenance.rs` compatibility.

#### Slice 4 — Conformance Parity, Source-Denied `.telosc`, Incremental Tests & Phase-4 Opt
- **T11 (`NEW` / `MODIFY`):** Add comprehensive runtime & compiler-lowering tests in `telos-core/tests/core/language/` (new `matching.rs` module registered in `language/mod.rs`) covering every `MC-LIT-*`, `MC-PROD-*`, `MC-TYPE-*`, `MC-OR-*`, `MC-GRD-*`, `MC-SEL-*`, `MC-PRED-*`, `MC-COL-*`, `MC-SITE-*` scenario (including user `==`/`<`/`is`/`matches`/`.class`/`.size`/`.get` override hostility tests, GC-stress slicing tests, and fiber yield-in-guard tests).
- **T12 (`MODIFY`):** Add `MC-ART-01` source-denied provider->consumer `.telosc` round-trip tests in `telos-core/tests/core/modules/package_acceptance.rs` (or `executable_serialization.rs`) + `telos-compiler-artifact/tests/{executable_image_codec_test.rs, semantic_world_callable_analysis_test.rs}` + incremental invalidation tests in `telos-semantic/tests/semantic/incremental/match_analysis.rs`.
- **T13 (`MODIFY`):** Phase-4 behavior-preserving optimization pass (`MATCH-I22`): verify zero-allocation discard rest, direct slot staging, and optional consecutive unguarded discriminant factoring (preserving `CaseProvenanceAnchor` invariants) with optimizer-on vs optimizer-off equivalence tests in `telos-core/tests/core/compiler/product_optimization.rs`.
- **T14 (`MODIFY` — CERTIFY ONLY):** Regenerate `artifacts/universe.telosc` once (if Universe sources or default emission schema target V79/V50) and run full `CERTIFY` verification gates.

#### File Touch Map Summary

| Action | Files |
|---|---|
| **NEW** | `telos-core/src/vm/pattern_ops.rs` (optional clean split from `dispatch.rs`), `telos-core/tests/core/language/matching.rs` |
| **MODIFY** | `telos-core/src/{bytecode.rs, disasm.rs, opcode_stats.rs}`, `telos-core/src/vm/dispatch.rs`, `telos-core/src/heap/selector_pattern.rs`, `telos-core/src/modules/semantic_lowering.rs`, `telos-core/src/compiler/lib/{patterns.rs, match_expr.rs, expr.rs, loops.rs, mod.rs, product_opt.rs, error.rs}`, `telos-core/src/artifact/{instruction.rs, capture.rs, materialize.rs, project.rs, semantic_materialize.rs, validate.rs, validate/case_provenance.rs}`, `telos-compiler-artifact/src/{container.rs, header.rs}`, `telos-compiler-artifact/src/executable/{mod.rs, compatibility.rs, constant.rs, instruction.rs, image.rs}`, `telos-compiler-artifact/src/semantic/{world.rs, world/proof.rs}`, `telos-semantic/src/types/proof.rs`, `telos-semantic/src/artifact/{export/proof.rs, import/proof.rs, roots.rs, export.rs, import.rs}`, `telos-semantic/src/db/{fingerprint.rs, dependency.rs}`, `telos-semantic/src/{phase_evidence.rs, static_callable.rs}`, `telos-core/tests/core/language/mod.rs`, `telos-core/tests/core/modules/{executable_serialization.rs, package_acceptance.rs}`, `telos-core/tests/core/compiler/product_optimization.rs`, `telos-compiler-artifact/tests/{executable_image_codec_test.rs, semantic_world_callable_analysis_test.rs}`, `telos-semantic/tests/semantic/incremental/match_analysis.rs` |
| **DELETE (Functions/Code)** | `RelationOp::Matches` arm (`expr.rs:4230-4236`); legacy AST destructuring & user-dispatch helpers in `patterns.rs` (`compile_pattern_bind_from_slot`, `contains_char_literal`, `emit_class_test`, `emit_required_class_check`, `emit_size_test`, `emit_option_test`, `emit_lookup_temp*`, `emit_element_read`, `emit_list_rest_temp*`, `emit_record_rest_temp`, `compile_list_rest_and_bind`). |

---

### 2.8 Cross-Boundary Interface Contracts

#### Provides To Other Tracks

| Consumer Track | Contract Track 4 Provides |
|---|---|
| **Track 1 (Surface / AST / Selector Algebra)** | Runtime & wire persistence for `BasePattern::Any` / `SelectorKindPattern::Any` (`RuntimeSelectorPattern::matches_selector`, `SelectorBaseV1::Any`, `SelectorKindPatternV1::Any`, `MatchSelectorPattern` opcode). Complete removal of `RelationOp::Matches` consumer in `telos-core` and consumption of `Expr::MatchTest`. |
| **Track 2 (Semantic Resolution / Flow / Sites / Static Eval)** | Complete lowering projection (`semantic_lowering.rs`), frozen proof persistence (`types/proof.rs`, `export/proof.rs`, `import/proof.rs`, `roots.rs`), incremental fingerprinting (`db/fingerprint.rs`), and 100%-parity VM execution for every `PatternResolution`, arm guard, `MatchTestResolution`, and `PatternSiteResolution` (including checked `Dynamic` `let` and destructured `const`). |
| **Track 3 (Coverage / Selectors / Witness & Tooling)** | `SEMANTIC_WORLD_SCHEMA_V79` wire codecs & validators for extended `CallablePatternSpaceV1` and authority-filtered `CallableCoverageWitnessV1`, plus fail-closed lowering gate requiring `ExhaustivenessResult::Proven` (never lowering `Blocked` or `Missing`). |

#### Expects From Other Tracks

| Provider Track | Contract Track 4 Expects |
|---|---|
| **Track 1 (Surface / AST / Selector Algebra)** | (1) `Expr::MatchTest { subject, pattern, negated, range }` AST node and removal of `RelationOp::Matches`. (2) `MatchArm.guard: Option<Box<Expr>>`. (3) Full AST `Pattern` variants (literals, ranges, selectors, two-lane `Tuple` rests, `Record` `FieldKey` + rests, `Sequence` rests, `Map` empty/open/keys, general `TypeTest`). (4) `telos_common::selector::SelectorPattern` extended with `BasePattern::Any` / `SelectorKindPattern::Any` and exact `SelectorPattern::matches(&Selector)` law. |
| **Track 2 (Semantic Resolution / Flow / Sites / Static Eval)** | (1) Canonical `PatternResolution` variants carrying normalized `BigInt`s, normalized `String`s, `FieldKey`s, `MapPatternKey` (`Symbol|String|Int(BigInt)|Bool`), `SequenceOwnerMask`, `RestPlan`, `GeneralTypeTest` (with `inner` + carrier target binding/path + `TypeTestClassification`), and disambiguated `Symbol` vs `Selector`/`SelectorPattern`. (2) `MatchArmResolution` carrying `guard: Option<MatchGuardResolution>` (`guard_expr: ExpressionId`, `disposition: AlwaysTrue|AlwaysFalse|Runtime`, `proof: BranchProofEnvironment`). (3) `MatchTestResolution` recorded per `Expr::MatchTest` (`ExpressionId`, `negated`, `pattern`, `constant_result: Option<bool>`, positive/negative refinements, zero bindings). (4) `PatternSiteResolution` recorded for **every** non-bare-name `let`/`let mut`/`const` declaration (including proven-total `Or` and `checked_dynamic_boundary: true` on `Dynamic`) AND every `for` lane (even bare identifiers that resolve to nullary variants). (5) Static evaluation (`static_eval/machine.rs`) agreeing with Track 4 VM semantics on every construct (`MATCH-I05`). |
| **Track 3 (Coverage / Selectors / Witness & Tooling)** | (1) Finalized `PatternSpaceSummary` and authority-filtered `CoverageWitness` enum shapes before locking `SEMANTIC_WORLD_SCHEMA_V79` wire tags. (2) Guaranteed `ExhaustivenessResult::Proven` iff `R_final == Never` (with `Blocked` / `Unrepresentable` never collapsing to `Proven`), so Track 4's `project_match_resolution` gate remains airtight. |

---

## Part III — Diagnostics, Conformance & Verification Plan

### 3.1 Diagnostic & Compiler-Error Reconciliation (Live vs Spec)

Track 4 primarily enforces fail-closed lowering/artifact errors and consumes semantic diagnostics across `.telosc` boundaries, but live inspection of `telos-semantic/src/diagnostic.rs:510-577` uncovered **critical code-string discrepancies** between live Rust strings and `diagnostics-and-conformance.md §1` that affect artifact round-trip tests and diagnostic transport (`telos-core/tests/diagnostic_transport.rs`):

| Spec Code (`diagnostics-and-conformance.md §1`) | Live Code in `telos-semantic/src/diagnostic.rs` | Status / Action Needed |
|---|---|---|
| `match.non-exhaustive` | `"match.non_exhaustive"` (`diagnostic.rs:510`) | **DISCREPANCY** (hyphen vs underscore) — **Escalation E4** |
| `match.unreachable-arm` | `"match.arm_redundant"`, `"match.pattern.impossible"`, `"match.pattern.or_redundant"` (`diagnostic.rs:511, 518, 519`) | **DISCREPANCY** — **Escalation E4** |
| `match.coverage-blocked` | `"match.analysis.blocked"` (`diagnostic.rs:520`) | **DISCREPANCY** — **Escalation E4** |
| `pattern.duplicate-binding` | `"match.pattern.duplicate_binding"` (`diagnostic.rs:516`) | **DISCREPANCY** — **Escalation E4** |
| `pattern.or-binding-mismatch` | `"match.pattern.or_binding_mismatch"` (`diagnostic.rs:517`) | **DISCREPANCY** — **Escalation E4** |
| `declaration.pattern_refutable` | `"declaration.pattern_refutable"` (`diagnostic.rs:521`) | **EXACT MATCH** |
| `proof.refinement.escape` | `"proof.refinement.escape"` (`diagnostic.rs:575`) | **EXACT MATCH** |
| `proof.refinement.open_runtime_condition` | `"proof.refinement.open_runtime_condition"` (`diagnostic.rs:576`) | **EXACT MATCH** |
| All other spec codes (`pattern.float-literal-unsupported`, `matches.*`, `match.guard-*`, etc.) | **Not yet present** in `diagnostic.rs` | Owned by Tracks 1–3; Track 4 ensures `telos-semantic/src/artifact/import/diagnostic.rs` & `diagnostic_transport.rs` preserve every new code verbatim across `.telosc`. |

**Track 4 Owned Compiler / Runtime Errors (`telos-core/src/compiler/lib/error.rs` & `vm/`):**
- Add `CompilerError::MissingMatchTestLoweringSemantics(SourceRange)` (fail-closed when `MatchTestLoweringSpec` is absent).
- Runtime mismatch errors (`evaluation-and-sites.md §§4.4–4.5`):
  - `for` mismatch: raises `Error("for pattern did not match iterable value")` (`loops.rs:312`, `MC-SITE-02`).
  - Checked `Dynamic` `let` mismatch: raises `Error("dynamic destructuring pattern did not match value")` (`patterns.rs`, `MC-SITE-01`).
  - Exhaustive `match` internal fallthrough trap: `Bytecode::MatchInvariantFailure` -> `RuntimeError::Internal("statically exhaustive match reached runtime fallthrough")` (`vm/dispatch.rs:6867`).

### 3.2 Conformance & Invariant Traceability Matrix

| Conformance / Invariant | Implementation Tasks | Concrete Verification Test Target |
|---|---|---|
| `MC-LIT-01..07`, `MATCH-I06` | T2, T6, T7, T11 | `telos-core --test core language::matching::literals_and_ranges` (incl. `1.0 as Number` vs `1`, `BigInt` > `i64::MAX`, `Char` surrogate bounds, overridden `==` / `<` hostility) |
| `MC-PROD-01..09`, `MATCH-I07..I10` | T1, T2, T6, T7, T11 | `telos-core --test core language::matching::products_tuples_records_sums` (incl. `TryGetTupleLabel` mixed-tuple regression, ordered Tuple labels, `*`/`**`/`***` O(1) slicing + GC stress, closed Record + `**rest` with non-symbol `FieldKey`s, nominal `Point(x, ...)`, nested rollback) |
| `MC-TYPE-01..05`, `MATCH-I12` | T6, T7, T11 | `telos-core --test core language::matching::type_tests` (`[h is Int, *t] is List<Int>`, `(P is T) is U`, `is T`, runtime `TestOf<B>` local & path carrier, overridden `.is`) |
| `MC-OR-01..02`, `MATCH-I03`, `MATCH-I04`, `MATCH-I14` | T7, T11 | `telos-core --test core language::matching::or_patterns` (left-to-right order, partial-alt rollback, nested ORs, `let (Ok(x) \| Error(x)) = res`) |
| `MC-GRD-01..06`, `MATCH-I02`, `MATCH-I04`, `MATCH-I15` | T6, T8, T11 | `telos-core --test core language::matching::guards` (single scrutinee eval, guard effect order, guard-false rollback + captured upvalue close, abrupt `throw`/`return` in guard, fiber yield in guard, dead `AlwaysFalse` arm skip) |
| `MC-SEL-01..06`, `MATCH-I18` | T1, T2, T3, T6, T7, T11 | `telos-core --test core language::matching::selectors_and_interception` + `language::typed_interception` (wildcard-base `#_`, `#_=(_)`, `#_(...)`, `#_...`, `#...`, unary `#-` vs binary `#+( _)`, closed-surface `Store` & multi-arm `Formatter` interception) |
| `MC-PRED-01..05`, `MATCH-I19` | T6, T9, T11 | `telos-core --test core language::matching::match_predicate` (`matches` / `not matches`, overridden `.matches(_)` ignored, `.matches(_)` dot-send untouched, constant `sideEffect() matches _` once-eval) |
| `MC-COL-01..03`, `MATCH-I11` | T2, T6, T7, T11 | `telos-core --test core language::matching::sequences_and_maps` (`List`/`Array`/`Vector` owner check + owner-preserving `*tail` + `tail is Array<Int>` retained type check + duck-typed rejection; `Map {}` vs `Map { k: p }` with `Symbol`/`String`/`Int`/`BigInt`/`Bool` keys and zero user dispatch) |
| `MC-SITE-01..02`, `MATCH-I20` | T7, T10, T11 | `telos-core --test core language::matching::pattern_sites` (`if let`, `while let`, `for` mismatch raise + `for None`, total `let` OR, `let mut` destructure, checked `Dynamic` `let`, destructured `const`) |
| `MC-ART-01`, `MATCH-I21` | T3, T4, T5, T12 | `telos-compiler-artifact --test executable_image_codec_test` + `--test semantic_world_callable_analysis_test` + `telos-core --test core modules_executable_serialization` + `modules_package_acceptance` (provider with all new pattern forms exported to `.telosc`, compiled & executed source-denied!) + `telos-semantic --test semantic incremental::match_analysis` |
| `MATCH-I22` | T8, T13 | `telos-core --test core compiler_product_optimization` (virtual variant + guards + rest-window materialization + opt-on vs opt-off parity) |

### 3.3 Focused Verification Commands (`BUILD` / `STABILIZE` / `CERTIFY`)

All commands verified against live test targets (`Cargo.toml`, `telos-core/tests/core/mod.rs`, `telos-compiler-artifact/tests/`, `telos-semantic/tests/semantic/mod.rs`). Run Cargo commands **serially**.

#### `BUILD` Mode (Narrowest Discriminator Per Slice)
```sh
# Slice 1 (VM opcodes + ABI V22 / Schema V50)
RUSTFLAGS='' cargo test -p telos-compiler-artifact --test executable_image_codec_test
RUSTFLAGS='' cargo test -p telos-compiler-artifact --lib executable::instruction::tests
RUSTFLAGS='' cargo test -p telos-core --lib heap::selector_pattern::tests

# Slice 2 (Semantic World V79 + Proof Freeze + Fingerprints)
RUSTFLAGS='' cargo test -p telos-compiler-artifact --test semantic_world_callable_analysis_test
RUSTFLAGS='' cargo test -p telos-semantic --lib types::proof
RUSTFLAGS='' cargo test -p telos-semantic --test semantic incremental::match_analysis

# Slice 3 (Lowering + Compiler + Runtime Sites)
RUSTFLAGS='' cargo test -p telos-core --lib compiler::lib::patterns
RUSTFLAGS='' cargo test -p telos-core --test core language::matching
RUSTFLAGS='' cargo test -p telos-core --test core compiler_product_optimization
```
> **DO NOT RUN during `BUILD`:** `cargo test --workspace`, `cargo clippy --workspace`, `telos-core --test core modules_package_chain`, or `telos universe build` (avoid regenerating `artifacts/universe.telosc` until `STABILIZE`/`CERTIFY`).

#### `STABILIZE` Mode (Coherent Cross-Layer Acceptance Gate)
```sh
RUSTFLAGS='' cargo test -p telos-compiler-artifact --test round_trip_test
RUSTFLAGS='' cargo test -p telos-compiler-artifact --test hostile_matrix_test
RUSTFLAGS='' cargo test -p telos-semantic --test semantic incremental::fingerprints
RUSTFLAGS='' cargo test -p telos-core --test core language::algebraic_data
RUSTFLAGS='' cargo test -p telos-core --test core language::typed_interception
RUSTFLAGS='' cargo test -p telos-core --test core language::data_e2e
RUSTFLAGS='' cargo test -p telos-core --test core language::iteration
RUSTFLAGS='' cargo test -p telos-core --test core modules_executable_serialization
RUSTFLAGS='' cargo test -p telos-core --test core modules_package_acceptance
RUSTFLAGS='' cargo test -p telos-core --test core modules_canonical_artifact
RUSTFLAGS='' cargo test -p telos-core --test incremental
```

#### `CERTIFY` Mode (Checkpoint / Release Gate Only)
```sh
# 1. Regenerate artifacts/universe.telosc once if default emission schema bumped to V79/V50:
#    RUSTFLAGS='' cargo run -p telos-cli -- universe build --fresh
# 2. Full workspace release gates:
cargo fmt --all -- --check
RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --workspace --all-targets
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test --workspace --all-targets
RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy --workspace --all-targets -- -D warnings
```

---

### 3.4 Open Decisions & Escalations for Coordinator

1. **E1 — `Map` Static `Int` Key Matching Against `Float` Keys (`SameValueZero` vs Strict Exactness):**
   - *Tension:* `products-sums-and-collections.md §5.2` states `Map { k1: p1 }` tests presence "using `Map`'s canonical key equivalence" (which in Telos `primitive/ordered_hash.rs:103` is `SameValueZero`, where `Map { 1.0: "x" }.get(1) == Some("x")` because `1.hash == 1.0.hash` and `1 == 1.0`). Meanwhile `literals-and-ranges.md §1.1` / `MATCH-I06` states pattern matching uses exact scalar identity without `Int`/`Float` coercion (`1` never matches `1.0`).
   - *Decision Requested:* In `TryGetMapStaticKey` (and `static_eval/machine.rs`), should `Map { 1: v }` match `Map { 1.0: "x" }` (pure-Rust `SameValueZero` on numeric keys, matching `Map.get(1)`) or require exact `Int` key identity (rejecting `1.0`)? Both are zero-user-dispatch pure Rust; Track 4 and Track 2 (`static_eval`) must agree identically (`MATCH-I05`).
2. **E2 — `MatchTestResolution` Wire Placement (`SEMANTIC_WORLD_SCHEMA_V79`):**
   - *Options:* (A) Dedicated trailing `match_test_resolutions: Vec<CallableMatchTestResolutionV1>` on `CallableAnalysisRecordV1/V2` (keyed by `ExpressionId`, carrying `negated`, `constant_result`, and positive/negative refinements cleanly with zero binding overhead); vs (B) Variant `4 => MatchTest` on `CallablePatternSiteKindV1` (reusing `pattern_site_resolutions` keyed by `SourceRange` with empty `bindings`).
   - *Recommendation:* Option (A) — matches `match_resolutions` (`ExpressionId`-keyed) and avoids coupling expression-level `matches` flow refinements to range-keyed statement/binding sites. Needs Coordinator sign-off with Track 2.
3. **E3 — `Vector<T, N>` Retained Runtime Type on `*rest` Slicing (`SliceSequenceRest`):**
   - *Detail:* `Object::List` and `Object::Array` have `List<T>` / `Array<T>` retained runtime types that copy verbatim onto the sliced tail. `Vector<T, N>` includes a static dimension `N` (`RuntimeStaticArgument::Value`), so `[h, *t]` on `Vector<Int, 3>` produces a `Vector<Int, 2>`.
   - *Decision Requested:* Confirm `SliceSequenceRest` on `Object::Vector` derives `Vector<T, N - start>` in `runtime_typing_context.overlay` (using the existing `RuntimeOverlayTypeNode::Applied` + static int value node) when the source carries a retained `Vector<T, N>` type, so `t is Vector<Int, 2>` holds inside the arm body!
4. **E4 — Diagnostic Code String Reconciliation (`diagnostic.rs` vs Spec Catalog):**
   - *Live Conflict:* Live `telos-semantic/src/diagnostic.rs:510-520` emits underscores (`match.non_exhaustive`, `match.arm_redundant`, `match.pattern.duplicate_binding`, `match.pattern.or_binding_mismatch`, `match.analysis.blocked`) while `diagnostics-and-conformance.md §1` specifies hyphens (`match.non-exhaustive`, `match.unreachable-arm`, `pattern.duplicate-binding`, `pattern.or-binding-mismatch`, `match.coverage-blocked`), EXCEPT `declaration.pattern_refutable`, `proof.refinement.escape`, and `proof.refinement.open_runtime_condition` which use underscores in both!
   - *Decision Requested:* Should Tracks 1–3 migrate live `diagnostic.rs` codes to the spec's hyphenated strings (updating existing golden tests) or align the spec catalog to the repository's existing underscore convention for those 5 pre-existing codes?
5. **E5 — `Array` `*rest` Mutability When Source `ArrayObject` Is Frozen:**
   - *Detail:* `Object::Array(ArrayObject)` has a `frozen: bool` flag (`heap/array.rs:15`, true for `const`-materialized arrays). When `[h, *t]` slices a frozen `Array<Int>`, `evaluation-and-sites.md` / `README.md` says captured rest materializes a fresh immutable/owned value. Should `SliceSequenceRest` on `Object::Array` always allocate a fresh mutable `ArrayObject::from_vec` (matching ordinary `Array` values) or preserve `source.is_frozen()`? Track 4 recommends `ArrayObject::from_vec` (fresh owned `Array` value, matching `Array::slice` / literal construction) unless `const`-frozen propagation is required.
6. **E6 — Runtime `TestOf<B>` Path Expressions Inside Patterns (`P is mod.shapeTest`):**
   - *Live Constraint:* Both `Expr::TypeTest` (`expr.rs:4096-4104`) and `ExecutablePattern::TypeTest` (`semantic_lowering.rs:10409-10415`) currently restrict `RuntimeCarrier` targets to a bare binding (`reference.is_bare()`), whereas `type-tests-and-or-patterns.md §1.2` admits "a runtime lexical binding or path expression whose static type is `TestOf<B>`".
   - *Decision Requested:* Confirm Track 2 will record `target_carrier_expr: Option<ExpressionId>` (or resolved path binding/member target) in `TypeTestRuntimeEvidence::RuntimeCarrier` so both `Expr::TypeTest` and `ExecutablePattern::TypeTest` lower path carriers cleanly via one shared helper without duplicating bare-name resolution.
