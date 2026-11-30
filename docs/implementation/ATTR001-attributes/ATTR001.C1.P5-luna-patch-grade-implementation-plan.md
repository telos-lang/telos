---
id: ATTR001.C1.P5
category: LANG
program: ATTR001
checkpoint: ATTR001.C1
kind: implementation-plan
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
depends_on:
  - ATTR001.C1.P3
  - ATTR001.C1.P4.1
  - ATTR001.C1.P4.2
follows: ATTR001.C1.P3
supersedes: prior P5 draft upon adoption
repository: telos-lang/telos
branch: feat-attributes
prepared: 2026-11-21
prepared_against_revision: bd3a8250c04a1add674a6403e83ce35147cf211c
title: "Physical Storage Representation and Logical Observation — Luna Patch-Grade Implementation Plan"
---

# ATTR001.C1.P5 — Physical Storage Representation and Logical Observation
## Luna patch-grade implementation plan · Milestone D

## 0. Executor contract

**This is the implementation contract.** Gate G0 remains **RED** because the checkpoint reports P3 `IN_PROGRESS / PARTIAL / UNVERIFIED`; the P3 handoff still lists forwarding evidence, dynamic rest, class-side mediation, and frozen class-wide publication work. At the user's direction, P5 production work proceeds in parallel with P3 where its implementation uses already-established contracts and does not change or depend on those unresolved P3 behaviors. This is a sequencing override only: preserve P5's architecture, stop on any P3 interface conflict, and keep `AttributeRepresentationLoweringUnimplemented` until G6. Do not change compiler schema 14 or bytecode ABI 7. Revalidate each shared call/control seam against the accepted P3 handoff before integration.

**Concurrent-start record (2026-11-21):** At the user's direction, P5 implementation proceeds while P3 progresses. Preliminary T1 evidence and isolated P5-owned implementation slices may advance in parallel. The T1 census remains unsigned until rechecked against accepted P3 interfaces. No P5 patch may redesign forwarding, dynamic rest, class-side mediation, frozen publication, or another unresolved P3 contract; retain the P5 guard until the full representation and logical-observation gates pass.

The implementation agent is to deliver source/runtime physical representation for existing storage, preserve semantic logical types, prove physical GC correctness, and close all logical observation routes. Do not implement P7 artifact persistence or provenance. **Do not change compiler schema 14 or bytecode ABI 7 as a shortcut.** Before any patch, re-read head SHA and compare against this document. Re-ground any moved code symbols. The current plan is grounded in direct GitHub connector reads at `bd3a8250c04a1add674a6403e83ce35147cf211c`; no local compilation or tests were performed during plan authoring.

### 0.1 Live grounding and drift

| Fact | Live evidence / decision |
|---|---|
| Investigated ref | `feat-attributes` → `bd3a8250c04a1add674a6403e83ce35147cf211c` (GitHub branch API, 2026-11-21) |
| Requirements-analysis ref | `bf9c7dd949f58f828846e452606dc34188b24a20`; branch advanced since that analysis |
| Prior P5-plan ref | `0604df3fcc879ffbab5afb84d280b0a2f3c218a4`; stale |
| P3 | Checkpoint remains partial; `ATTR001.C1.P3-handoff.md` documents live partial evidence and remaining gaps |
| Representation staging | `AttributeRepresentationLoweringSpec` at `telos-core/src/modules/semantic_lowering.rs:1143` and projection near `:3374` |
| Compiler blocker | `telos-core/src/compiler/lib/class_decl.rs:1677–1679` invokes `AttributeRepresentationLoweringUnimplemented` |
| Primitive blocker | `telos-core/src/primitive/attribute_capability.rs:213–221` has unavailable `StorageCell` native methods |
| Data lowering | `telos-core/src/modules/semantic_lowering.rs:2331–2342` projects product slots from logical `component` type |
| Data execution | `telos-core/src/vm/dispatch.rs:4355–4387` constructs directly and synchronously reads data slots |
| Physical product substrate | `telos-core/src/product/layout.rs` has `ProductSlotRepr`; `product/storage.rs` uses raw words and layout-dependent encoding |
| Physical GC | `telos-core/src/heap/trace.rs` visits `layout.value_slot_offsets()`; physical `ProductLayout` must describe actual `P` |
| Further logical observation | `VM::semantic_same` in `telos-core/src/vm/mod.rs:646–765` directly reads product slots for data equality |

The observed changes after the requirements-analysis SHA do not, by themselves, establish a new P3 completion status. **The checkpoint remains the authoritative gate.** If the branch advances again, the executor must compare it before taking over.

### 0.2 Accepted rulings

**R1** `AttributeStorageId` is semantic storage identity; runtime offsets are physical coordinates. **R2** source/reflection/decomposition/Eq/Hash operate on logical `T`; backing stores exact `P = Rep::Physical`. **R3** physical product layout and GC tracing derive from **P**, not T. **R4** generic data may have different physical layouts for different exact specializations. **R5** `StorageCell<P>` is VM-minted, typed, activation-scoped, revocable, with raw access that never loops through logical dispatch. **R6** representation callbacks enter the standard VM call/control machinery, consuming compiler-certified witnesses. **R7** data reads issue load-only cells, and data objects remain fully built before publication. **R8** no receiver-keyed ambient side table or second VM interpreter. **R9** physical representation objects and witness states are cached and GC-rooted. **R10** the compiler guard stays until all claimed target types and observation operations are certified.

## 1. Goal and result

Implement the existing Universe contract (verified at `packages/universe/src/attribute.telos:81–97`):

```telos
export primitive class StorageCell<P> is Object {
  native load -> P
  native store(_ value: P) -> Unit
}

export trait StorageRepresentation<T> {
  type Physical
  initialize(_ logical: T) -> Self::Physical
  read(_ cell: StorageCell<Self::Physical>) -> T
  write(_ cell: StorageCell<Self::Physical>, _ value: T) -> Unit
}
```

For every supported represented **class field**, first assignment executes `initialize(T) -> P`, later reads execute `read(StorageCell<P>) -> T`, and later legal mutations execute `write(StorageCell<P>,T) -> Unit`. For every supported represented **data component**, construction produces `P` and physically lays out P; logical reads, patterns, comparison, hashing and observation return or use T. `P` and `StorageCell` are not exposed through ordinary reflection. Unrepresented storage remains direct.

## 2. Completion boundary / Milestone D

P5 owns semantic-to-runtime installation, physical layout, scoped cell authority, class and data gateway operations, logical data laws, runtime GC roots and focused source-execution acceptance. Milestone D is **not** achieved by merely invoking `initialize` while retaining a T-derived `ProductLayout`. It requires actual correct P physicalization and P-aware tracing. It excludes serialized semantic/executable attribute recipes, relocation, incremental hashes, provenance reflection and four-path equivalence, all P7-owned.

## 3. Mandatory reads and ordered research

1. `AGENTS.md`; `docs/workflow/implementation-record-lifecycle-convention.md`; `docs/workflow/luna-patch-grade-plan-schema.md`; `docs/workflow/shared-consultation-escalation-protocol.md`.
2. `docs/implementation/ATTR001-attributes/{PROGRAM.md,CHECKPOINT.md,ATTR001.C1.P3-luna-patch-grade-implementation-plan.md,ATTR001.C1.P3-handoff.md}` and P3 walkthrough **once created**; current and prior P5 plan.
3. `docs/spec/next/attributes/{layout.md,model.md,lifecycle.md,reflection.md,composition-and-materialization.md,case-representation-and-provision.md}`; `docs/implementation-spec/architecture-history/attributes/telos-attributes-completion-requirements.md`; data/Eq/Hash specs.
4. `packages/universe/src/attribute.telos`; semantic staging/context/analysis; compiler elaboration, attribute plan, semantic lowering; VM attribute/control/dispatch/data; heap/class/instance/trace; product layout/storage/registry; runtime data descriptor and tests.
5. Use repository-wide source search for `AttributeRepresentationLoweringUnimplemented`, `has_representations`, `GetField`, `SetField`, `GetDataComponent`, `GetDataProductSlot`, `semantic_same`, `load_component`, data hash/derived Eq, patterns, reflection, product layout roots; produce the T1 inventory before patches.

## 4. Normative authority hierarchy

| Priority | Authority | Interpretation |
|---|---|---|
| 1 | Accepted Telos language and attribute specs | Logical field/component state, data value semantics, equality/hash laws, representation scope |
| 2 | Universe public declarations | Exact `StorageRepresentation<T>`, `StorageCell<P>`, `PhysicalStorage<R,T,Rep>`, selectors and types |
| 3 | Compiler-certified semantic staging | Single representation per `AttributeStorageId`; exact declared `T` and checked witnesses |
| 4 | Frozen P3 contract | Ordinary invocation, caller/target evidence, continuations and nonlocal cleanup |
| 5 | Current compiler, VM, heap/product source | Mechanical seams, control phases, data descriptors, storage and GC behavior |
| 6 | Prior P5 draft / requirements analysis | Planning guidance subject to live source and higher authorities |

Where sources disagree, do **not** silently change language contracts: record a consultation and stop the conflicting patch.

## 5. Takeover state and unresolved questions

**Already built:** `AttributeEffect::Represent`; `FrozenAttributePlan` single-representation enforcement; `AttributeStorageId::{Field,DataComponent}`; committed `ModuleLoweringSemantics.attribute_representations`; three witness projections; checked exact `Physical` recipe projection, guarded generic substitution, runtime-root inclusion and metadata-pool remapping; private StorageCell payload/raw locator validation/root tracing; P-derived `ProductSlotRepr` selection and pure `ProductLayoutSpec` composition; `ClassLayout` with instance/static slot maps; `ProductLayoutRegistry` and `ProductStorage` raw-word encoding; data constructor specialization handling; attribute runtime control-phase precedents. **Not built:** P-specific runtime representation registry and specialization slot maps; represented class/data callback continuations; represented class/data gateways; runtime data physicalization; logical Eq/Hash/data observation funnel; end-to-end P-derived GC certification. **Guarded:** class lowering rejects representation plans.

Research decisions that must be answered in T0–T2 (not guessed):

- **Resolved for the pre-G0 slice:** staged evidence supplies the `Physical` associated binding and `initialize(_)` result contract. `AttributeRepresentationLoweringSpec` now carries `physical_type`; projection rejects noncanonical/ambiguous evidence, checks the associated type against the result contract, includes the type in runtime roots, applies guarded certified substitutions, and remaps the recipe. Focused helper coverage passes. The source-backed DataComponent fixture is blocked by INC-01 because the issued target cannot be passed to the current `LayoutContext.represent` API; it is not pending a test-only fix. The declared class-field fixtures now pass after binding the `PhysicalStorage` result and allowing an implicit `Unit` return (INC-02); no inference or staging guard was changed. The generic `Physical = List<T>` template-root fixture fails because its Physical type retains the hook impl parameter instead of the field owner parameter (INC-03). G1 remains incomplete until the runtime registry and specialization mappings exist.
- Whether class-side storage is legal under current `StorageTarget` construction and semantic staging. Field identity includes dispatch side, but this does not prove static target admissibility.
- Whether `GetDataProductSlot` is always physical or has source-visible consumers. Its opcode is live at `vm/dispatch.rs:4383`, so audit callers and lowerings.
- Whether native `semantic_same` is intended to stay synchronous for all data values: currently it directly reads product slots. A user-defined Telos `Rep.read` can yield/raise; if the equality contract cannot tolerate VM suspension, **STOP/CONSULT**, rather than silently compare P.
- Which data hashing implementation(s) share product raw reads; locate in T1 rather than invent a symbol.

## 6. Architecture: explicit dual schema

```text
logical declaration: FieldId / DataComponentId + logical T + source order
                      │ compiler-checked representation / witness
                      ▼
          RepresentationRuntimeId + exact T/P + static Rep + three witnesses
                      │                         │
             class physical Value slot      data exact specialization
             (+ optional rep ID)            [T0, P1, T2] physical types
                      │                         │
                      │                  ProductLayout([T0, P1, T2])
                      │                  ProductStorage(words, layout ID)
                      └───────────┬─────────────┘
                                  ▼
                  representation-aware logical gateway
                  initialize(T)→P / read(cell)→T / write(cell,T)→Unit
                                  │
                                  ▼
                  capability-checked **raw physical** access
```

For data, **logical schema `[T0,T1,T2]` is not the physical schema `[T0,P1,T2]`**. Use `DataComponentId` to bind semantics to runtime specialization; keep the logical component order and type accessible to reflection and patterns. Compute `ProductSlotRepr(P)` from the exact specialized P, including packed word width and reference-capable `Value` slots. Keep the existing `ProductLayoutRegistry` and `ProductStorage` as physical authorities; do not add a parallel encoding layer.

### 6.1 Exact runtime representation owner

Recommended shape (illustrative Rust; adapt names to existing runtime types):

```rust
struct RepresentationRuntimeRegistry {
    by_storage: Map<AttributeStorageId, RepresentationRuntimeId>,
    entries: Vec<RuntimeRepresentationEntry>,
}
struct RuntimeRepresentationEntry {
    application: AttributeApplicationId,
    storage: AttributeStorageId,
    representation: Value,      // explicitly GC rooted
    logical: RuntimeTypeRef,    // exact specialized T
    physical: RuntimeTypeRef,   // exact associated Physical = P
    initialize: RuntimeWitness,
    read: RuntimeWitness,
    write: RuntimeWitness,
}
```

The preferred owner is existing **VM-owned attribute runtime state** (`telos-core/src/vm/attribute.rs`), with per-declaration/materialization or specialization subcaches where exact type applications require it. This avoids a second owner for callable witness materialization and follows existing `trace_handles`. Class/descriptor metadata contains compact optional IDs and must preserve `AttributeStorageId` for diagnostics and structural checks. Cache static descriptor and witnesses once per exact committed/specialized plan; never materialize on every access. Explicitly trace every retained heap `Value`.

### 6.2 Physical class mapping

`ClassLayout` currently defines `field_slots`, `static_field_slots`, counts, hidden slots and immutable metadata (`telos-core/src/vm/mod.rs:146+`). Keep existing field offsets and inheritance. Add deterministic `instance slot → Option<RepresentationRuntimeId>` and `static slot → Option<RepresentationRuntimeId>` metadata in the class runtime layout/descriptor owner. The raw class instance storage remains one `Value` per field; represented values become P. The absence of a representation must branch to the current direct read/write path without allocating a cell or scanning attributes. Inherited base-field slots carry their base representation ID to subclass instances.

### 6.3 Scoped StorageCell authority

```rust
enum StorageLocator {
    InstanceField { owner: ObjRef, slot: u16 },
    StaticField { class: ClassId, slot: u16 },
    DataComponent { owner: ObjRef, logical_component: DataComponentId, physical_slot: u32 },
}
enum CellAccess { LoadOnly, LoadStore }
struct NativeStorageCell {
    activation: StorageActivationToken, // generation-bearing, VM-issued
    representation: RepresentationRuntimeId,
    locator: StorageLocator,
    exact_physical: RuntimeTypeRef,
    access: CellAccess,
}
```

Implement with the existing native object/capability infrastructure; do not expose constructors. Token scope must outlive callback suspension while that same activation is live, but revoke deterministically on normal return, raise, nonlocal exit, cancellation and abandoned continuation. Nested callbacks receive distinct tokens. A stale escaped cell can stay allocated but must fail closed. `StorageCell.load` verifies native kind, token ownership/liveness, representation, locator and exact P membership, then performs **raw** load. `StorageCell.store` additionally requires `LoadStore` and exact P membership. Data reads issue `LoadOnly`; represented class read/write may issue `LoadStore` where contract allows hidden physical maintenance. No global `vm.in_representation_callback` boolean. Root the owner object/class, representation object and transient values for the active scope. Never call `GetField` or `GetDataComponent` inside `cell.load`.

### 6.4 Callback control/lifecycle

Use ordinary P3-certified method selection, call-environment/witness recipes and control stack. Add P5 control phases equivalent to `RepresentationInitialize`, `RepresentationRead`, `RepresentationWrite`, `RepresentedDataBuild`, with discriminated result expectations and explicit cleanup. `ControlPhase::AttributeHiddenSlotInit` (`vm/control.rs`) and current attribute invocation execution are precedents, not a separate interpreter. Record locator, logical T, P, representation ID, active token, pending callback result, suspended data-build index and rooted transient values. On callback completion validate `P` for initialize, `T` for read and `Unit` for write. On any abrupt exit revoke capabilities, discard unpublished build state, and preserve existing exception semantics.

### 6.5 Class read/write/first initialization

`GetField` and `GetFieldChecked` currently read raw instance/static slots; `SetField` writes raw slots (`vm/dispatch.rs:3789–3900`). Branch using optional representation metadata. First represented assignment must call `initialize(T)` and **only after successful exact P check** commit physical P and mark initialized. If conversion raises, maintain unreadable/uninitialized sentinel. Subsequent logical assignment calls `write(cell<P>, T)`, checks Unit and preserves assignment-expression result conventions. Read of represented uninitialized storage must preserve current checked-uninitialized diagnostics rather than call `read` on an invalid cell. The class path must work through inherited base fields. Static storage follows this flow **only if** semantic admission allows static targets; otherwise document and retain the rejection.

### 6.6 Data specialization, construction, read

`ConstructData` currently drains logical args and invokes `construct_data_value_with_mapping` synchronously (`vm/dispatch.rs:4355–4377`). Preserve current evaluation/mapping contract; after argument evaluation, stage `initialize` in **canonical declaration-component order** for represented components. Retain descriptor, exact generic specialization, logical values, physical output values, next component index and pending call state in a rooted VM control record. For unrepresented components transfer T directly. For represented components validate `initialize` result as exact P. Once all complete, allocate `ProductStorage::from_values` with a **P-derived exact ProductLayout**, then publish one fully formed `DataObject`. Failed intermediate initialization must not publish any partially built object. No post-construction logical write.

The existing type recipe/template handling in `ConstructData` avoids reusing one descriptor across distinct generic invocations. Preserve and extend this: cache physical layout by **exact data specialization + exact physical representations** (or an equivalent canonical exact descriptor key), not declaration name. Resolve P from certified associated-type evidence, never from a returned runtime value. If an exact physical P requires `Value` representation, ensure GC traces it; if P is primitive, use the primitive packing policy. Audit `ProductSlotRepr::{Int64,Float64,Bool,Symbol,Value}` and the actual type projection (`semantic_lowering.rs:6597+`).

A represented logical component read resolves `DataComponentId`, specialization-local physical slot and optional representation ID. Unrepresented components retain direct `ProductStorage::load_component`; represented components issue `LoadOnly StorageCell<P>` and invoke `Rep.read`, validate logical T, then return it via ordinary VM continuation. `GetDataProductSlot` and any other opcode or helper that is source-visible must use this funnel, even if its name sounds low-level. Raw product access is private to GC and validated capability operations.

### 6.7 Logical Eq/Hash/pattern/reflection

The live `VM::semantic_same` path in `vm/mod.rs:746–763` compares `DataObject` components by direct `ProductStorage::load_component`; it would compare **P**, violating Telos logical laws. Do not leave it untouched. Audit exact callers of `semantic_same` and distinguish intrinsic identity/semantic sameness from language-level Eq. Where a legal equality route requires `read(T)` and can suspend/raise, route through the ordinary VM continuation or seek architectural review if a synchronous API makes that impossible. Data Hash must use the **same logical T projection** as Eq; hash/equality consistency is acceptance-critical. Pattern matching, destructuring, generated component accessors, `GetDataProductSlot` and value reflection must be enumerated and switched to logical observation. Descriptor-only reflection that already reads semantic T may remain unchanged. No public reflection of P, layout offsets or representation registry IDs in P5.

### 6.8 GC and memory safety

`heap/trace.rs` walks `ProductLayout.value_slot_offsets()` for raw-word products: this is **physical trace authority**. Never allow T-derived slot repr to label stored P. Verify the `Object::Data` trace branch and all product variants using the same substrate. Class slots are traced as `Value`s; registry-held values, native cells and pending callback control frames need explicit roots. GC correctness must be proven both ways: nonreference T → reference P (reference retained) and reference-like T → numeric P (numeric bits never traced as a Value). Verify replacement, transient callback suspension, nested reentry and stale escaped cells. A layout mismatch is a memory-safety defect, not merely wrong output.

## 7. Ownership table

| Concern | Canonical owner | P5 change |
|---|---|---|
| Storage identity and target view | `telos-semantic/src/attribute_analysis.rs`, `attribute_staging.rs`, `attribute_context.rs` | preserve FieldId/DataComponentId and T; if necessary publish checked P recipe |
| Composition/conflict | `telos-core/src/compiler/attribute_plan.rs` | reuse uniqueness check, no new conflict policy |
| Executable representation recipe | `telos-core/src/modules/semantic_lowering.rs` | extend exact P evidence, physical layout recipe, no runtime trait search |
| Compiler installation/guard | `compiler/lib/class_decl.rs`, `compiler/lib/data_decl.rs`, `compiler/attribute_elaboration.rs` | connect plan only after gates; narrow guard last |
| VM representation state/witness | `vm/attribute.rs`, `vm/control.rs` | registry, rooting, continuation and cleanup |
| Cell native methods | `primitive/attribute_capability.rs`, native heap object owner | load/store scoped capability and validation |
| Class slots | `vm/mod.rs`, `vm/dispatch.rs`, `heap/class.rs`, `heap/instance.rs` | compact slot→rep map, gateway, inheritance |
| Data descriptor/construction | `data.rs`, `vm/data.rs`, `vm/dispatch.rs` | P specialization and staged build |
| Physical product storage | `product/layout.rs`, `product/storage.rs`, `product/registry.rs` | P-derived layout and same existing word-packing engine |
| GC | `heap/trace.rs`, VM root management | P-based tracing, registry/cell/control roots |
| Logical comparison | `vm/mod.rs::semantic_same` plus T1-discovered Eq/Hash owners | logical T only; no synchronous bypass |
| Reflection/pattern | T1-discovered lowering/runtime consumers | preserve T; remove any P leak |

## 8. Source of truth and runtime lookup

| Question | Sole authority | Forbidden substitute |
|---|---|---|
| What logical storage? | exact `AttributeStorageId` | field name / offset |
| What logical type? | semantic declaration/component T | runtime P |
| Which representation applies? | frozen plan and runtime registry mapping | attribute scan per access |
| What exact P? | compiler-certified `StorageRepresentation<T>::Physical` evidence under exact specialization | type of first returned value |
| Which callback? | staged `AttributeProtocolWitnessLoweringSpec` materialized per accepted runtime call model | runtime trait proof search |
| Which physical data offset/trace mask? | P-derived `ProductLayout` keyed by exact specialization | T-derived layout |
| Who may access P? | live VM-issued `StorageCell<P>` / initializing commit | user-created pointer |
| How Eq/Hash behave? | logical T and accepted law | raw P words |

## 9. Global invariants

| ID | Invariant | Mechanical acceptance |
|---|---|---|
| INV-01 LOGICAL-TYPE | source signatures and reflection remain T | semantic descriptors unchanged |
| INV-02 PHYSICAL-PRIVATE | P never leaks through ordinary observation | all observation routes censused |
| INV-03 UNIQUE-REPRESENTATION | one rep per exact storage identity | frozen-plan conflict test |
| INV-04 INIT-FIRST | first class storage value produced by initialize | one callback before publish |
| INV-05 INIT-ATOMIC | failed initialize leaves unreadable state | error/rollback test |
| INV-06 READ-LOGICAL | represented reads call read and validate T | field/data read tests |
| INV-07 WRITE-LOGICAL | legal later writes call write and validate Unit | field mutation tests |
| INV-08 RAW-NONRECURSIVE | cell.load/store bypass logical gateway | recursion adversarial test |
| INV-09 CELL-SCOPED | cell is activation-scoped and revocable | escaped cell test |
| INV-10 CELL-TYPED | stored/returned physical value satisfies exact P | wrong-P test |
| INV-11 DATA-IMMUTABLE | no logical data mutation after publication | negative compiler/runtime test |
| INV-12 DATA-READONLY-CELL | data read cannot store P | load-only rejection |
| INV-13 DATA-LOGICAL-DECOMPOSITION | patterns/accessors see T | destructuring tests |
| INV-14 EQ-LOGICAL | equality uses T | equivalent T/different P cases |
| INV-15 HASH-LOGICAL | logical Eq implies equal hash | map key/hash test |
| INV-16 PHYSICAL-LAYOUT-FROM-P | ProductSlotRepr is derived from P | primitive/reference layout check |
| INV-17 GENERIC-LAYOUT-SPECIALIZED | exact specializations cannot share incompatible layouts | two specialization test |
| INV-18 GC-PHYSICAL | GC traces actual P slots | both tracing directions |
| INV-19 REPRESENTATION-CACHED | static Rep/witnesses materialized once | instrumentation/assertions |
| INV-20 UNREPRESENTED-FAST | common path has no cell/callback/allocation | structural call path inspection |
| INV-21 NO-AMBIENT-SIDETABLE | storage stays in class/data backing | ownership audit |
| INV-22 SOURCE-ORDER | data args evaluated normally, physicalization canonical order | observable callback-order test |
| INV-23 ARTIFACT-DEFERRED | P5 adds no durable encoding/relocation | diff and scope review |
| INV-24 GC-ACTIVATION-ROOTS | live owner/Rep/control values survive GC | forced-GC tests |
| INV-25 NO-RUNTIME-PROOF | all callbacks use compiler-selected evidence | runtime call tracing |
| INV-26 P3-CALL-CORRECT | forwarding/caller surfaces obey P3 | constrained/reentrant calls |
| INV-27 GUARDED-UNTIL-CLOSED | no unsupported represented source path admitted | guard audit |
| INV-28 INHERITANCE-IDENTITY | base represented slot remains base-owned on subclass | subclass test |
| INV-29 NO-PARTIAL-DATA | no half-built data object published | throwing component test |
| INV-30 STALE-REJECTS | invalid token fails deterministically on all exits | raise/yield/cancel/reuse tests |

## 10. Non-goals

No layout attributes changing multiple logical storage identities, bitfields, multi-field compression, public physical introspection, user-defined cell constructors, new lifetime syntax, runtime trait search, second control kernel, global receiver side tables, P7 persistence/relocation/fingerprints, or widening currently illegal static or other targets. Do not redesign data object value identity or packed storage internals unless an unavoidable P representation makes it unsafe; that condition is a consultation stop.

## 11. Expected impact and change boundaries

**Likely:** `telos-core/src/modules/semantic_lowering.rs`, `compiler/lib/class_decl.rs`, `vm/{attribute.rs,control.rs,dispatch.rs,data.rs,mod.rs}`, `primitive/attribute_capability.rs`, heap object registration/trace/class, `data.rs`, `product/{layout.rs,storage.rs,registry.rs}` and semantic staging only where exact P evidence is missing. **Discovery-dependent:** Eq/Hash, pattern, reflection and generated accessor lowering owners. **Avoid unnecessary changes:** Universe public contract, bytecode ABI, artifact serializers, semantic source T declarations, unrelated interpreter paths. Verify actual test filenames first; do not invent a test owner.

## 12. Implementer authority

May choose internal Rust type names, compact tables vs sparse maps, reuse current root and control infrastructure, add focused non-public runtime helpers and tests, and refine task boundaries so long as no invariant is weakened. Must not redefine semantics, broaden accepted targets, assume P from dynamic values, alter schema/ABI, or remove compiler guards ahead of gate G6. All architectural changes affecting P3 or data value laws require consultation.

## 13. STOP / CONSULT triggers

Stop before the affected patch when: (1) T would need to be rewritten to P; (2) exact P cannot be obtained from checked associated-type evidence; (3) generic layout must guess P; (4) `semantic_same`/Hash law cannot accommodate ordinary `read` control; (5) immutable data needs hidden mutable identity or read-time P writes; (6) cell revocation needs public lifetime syntax; (7) representation callback needs a nested interpreter; (8) trait proof search would happen at runtime; (9) multiple storage identities need one aggregate representation; (10) a receiver-keyed side table is necessary; (11) source execution requires persisted artifact schema changes; (12) GC would trace T rather than physical P; (13) ProductStorage cannot safely encode chosen P; (14) P3 Milestone C remains incomplete for any callback/control-dependent integration (the three isolated pre-gate slices recorded in G0 remain authorized); (15) static representation needs new semantic target admission; (16) any invariant must be weakened to make a test pass. Record a concise evidence-rich consultation request with affected files and alternatives.

## 14. Debugging and iteration budget

Use bounded, owning-layer loops. For a failing case: reproduce with one command, inspect the lowest failing owner (staging → recipe → descriptor → VM phase → layout → GC), instrument only targeted metadata/control state, fix one causal defect, rerun the same case, then nearest neighboring tests. If three consecutive local patches or two contradictory architectural theories fail to converge, stop and document a focused escalation. Do not interpret preexisting unrelated failures as P5 regressions without a comparison baseline. Keep production guard closed until full logical observation census is signed off.

## 15. Coverage matrix (retained CV-01..CV-28)

| CV | Case / expected result | Task | Gate | Principal invariants |
|---|---|---|---|---|
| CV-01 | class first assignment runs initialize once | T4 | G3 | 04,05 |
| CV-02 | represented class read returns T | T4 | G3 | 01,06 |
| CV-03 | subsequent class write runs write | T4 | G3 | 07 |
| CV-04 | throwing initialize leaves slot unreadable | T4 | G3 | 05 |
| CV-05 | throwing read unwinds and revokes cell | T3,T4 | G2,G3 | 09,30 |
| CV-06 | escaped StorageCell is stale after return | T3 | G2 | 09,30 |
| CV-07 | cell.store rejects incorrect P | T3 | G2 | 10 |
| CV-08 | static storage works if already semantically legal | T1,T4 | G3 | 01,07 |
| CV-09 | data initialize canonical component order | T5 | G4 | 22 |
| CV-10 | data read returns T, cell load-only | T3,T6 | G2,G5 | 06,12 |
| CV-11 | patterns/decomposition see T | T6 | G5 | 13 |
| CV-12 | data equality compares T | T7 | G5 | 14 |
| CV-13 | data Hash agrees with logical Eq | T7 | G5 | 15 |
| CV-14 | mixed represented/unrepresented keeps logical order | T5,T6 | G4,G5 | 13,22 |
| CV-15 | generic representation resolves exact P | T2,T5 | G1,G4 | 16,17 |
| CV-16 | base represented field on subclass receiver | T4 | G3 | 28 |
| CV-17 | heap reference reachable only via P survives GC | T8 | G6 | 18 |
| CV-18 | representation runtime Value survives GC | T2,T8 | G1,G6 | 19,24 |
| CV-19 | unrepresented storage stays fast | T4,T6 | G6 | 20 |
| CV-20 | reflection reports T | T7 | G5 | 01,02 |
| CV-21 | duplicate representation rejected | T2,T9 | G5 | 03 |
| CV-22 | no post-construction logical data write | T5,T7 | G5 | 11 |
| CV-23 | physical ProductSlotRepr derives from P not T | T2,T5 | G4 | 16 |
| CV-24 | generic specializations with differing P/layout do not share layout | T5 | G4 | 17 |
| CV-25 | GC follows physical P-based layout | T5,T8 | G4,G6 | 18 |
| CV-26 | GetDataProductSlot never source-leaks raw P | T1,T6 | G5 | 02,13 |
| CV-27 | throwing represented data initialize publishes no DataObject | T5 | G4 | 29 |
| CV-28 | nested represented reentry keeps independent tokens | T3,T8 | G6 | 09,24,30 |
| CV-29 | reference-like T / primitive P does not trace primitive bits | T8 | G6 | 18 |
| CV-30 | equal logical T with different valid P encodings has consistent Eq/Hash | T7 | G5 | 14,15 |
| CV-31 | constructor arg side effects precede canonical conversion side effects | T5 | G4 | 22 |
| CV-32 | uninitialized checked field diagnostic preserved | T4 | G3 | 05,27 |
| CV-33 | yielding / nonlocal exit closes or suspends cell correctly | T3,T8 | G6 | 24,30 |
| CV-34 | represented callback consumes compiler-certified generic evidence | T2,T8 | G6 | 25,26 |
| CV-35 | GC during staged data build retains transient P and T | T5,T8 | G6 | 24,29 |
| CV-36 | all discovered value-reflection/accessor paths return T | T1,T7 | G5 | 02,13 |

Test fixtures must use supported actual Telos syntax, legal representation implementations and existing test harness conventions. Negative tests must distinguish semantic rejection from runtime capability rejection. Treat CV-08 as `N/A—semantically illegal` only with a cited staging audit and a regression proving rejection.

## 16. Focused verification budget

| Level | When | Suggested command / evidence |
|---|---|---|
| V0 | after small Rust changes | `cargo check -p telos-core` only when type signatures/module wiring changed; do not run reflexively for docs-only work |
| V1 | after new substrate/cell | exact Rust unit filters for registry/cell/layout; add owning tests where none exist |
| V2 | class and data slices | `cargo test -p telos-core --test core <new_exact_test_filter> -- --nocapture` and directly neighboring attribute/data tests |
| V3 | logical law/GC | targeted tests for Eq, Hash, patterns, reflection, forced GC and escaped capability |
| V4 | final Milestone D | bounded `telos-core` owning integration group, affected Universe cases if needed, and focused regressions from P3 |
| V5 | P7 / release | artifact roundtrips, persisted fingerprints, workspace-wide tests/clippy, four-path equivalence, release certification: **not routine P5 loop** |

Use `RUSTFLAGS=''` only if reproducibility with the P3 focused baseline requires it. Record exact commands, test counts and SHA in walkthrough. Do not declare tests passed from static inspection.

## 17. Baseline-failure policy

Before changing code, record baseline status for the exact relevant filters and P3 handoff tests; distinguish new failures from known P3 or corpus failures. `CHECKPOINT.md` records historical Universe failures and partial P3 work, but those are **not** a blanket allowance to ignore newly affected cases. A newly failing test in a P5 owner is a blocker until classified and addressed. No workspace-wide test run required to establish a local change's validity.

## 18. Dependency-ordered execution tasks

### T0 — Pre-execution takeover / P3 gate

**Purpose:** Re-pin the live branch and identify which P5 seams are independent of unfinished P3 work. **Preconditions:** none for audit or the three user-authorized isolated code slices; runtime callback/control integration requires G0. **Consume:** checkpoint, P3 plan/handoff/walkthrough, branch SHA, relevant workflow rules. **Produce:** dependency verdict, exact API notes, baseline receipts, and a pre-gate slice map. **Files/symbols:** checkpoint; `vm/attribute.rs`, `vm/control.rs`, `vm/dispatch.rs`, P3 documents. **Implementation shape:** compare branch with this plan; confirm forwarding witness/selected target recipes, bilateral independent caller surfaces, rest Pack, class mediation/publication and continuation cleanup; record schema/ABI. The pre-gate code slices may project exact checked `Physical` evidence, implement capability-only native mechanics that do not assume an unfinished callback lifecycle, and derive `ProductSlotRepr` from an exact physical runtime type. **Forbidden:** treating one bilateral passing test as full Milestone C; implementing P3 work inside P5; entering or publishing P5 callback behavior through an unsettled P3 seam. **Coverage:** CV-34 precursor. **Verification:** inspect P3 acceptance receipts; focused P3 tests only if needed. **Exit:** G0 green for callback/control integration, or a bounded pre-gate slice map exists and no P3 contract is changed. **Checkpoint:** retain P5 `IN_PROGRESS / PARTIAL / UNVERIFIED` while G0 is red.

### T1 — Source-visible storage observation census

**Purpose:** make the raw/logical boundary exhaustive before code exposure. **Preconditions:** T0 source/API inventory; census gathering may proceed pre-G0, but sign-off waits for accepted P3 call/control interfaces. **Consume:** lowering opcodes, runtime helpers, Eq/Hash, patterns, reflection, generated accessors and data product shared storage. **Produce:** preliminary per-operation table, then a signed table after P3 revalidation: logical operation, exact caller, raw access, chosen gateway, regression filter, legal target category. **Files/symbols:** `vm/dispatch.rs::{GetField,GetFieldChecked,SetField,ConstructData,GetDataComponent,GetDataProductSlot}`; `vm/mod.rs::semantic_same`; `vm/data.rs`; `modules/semantic_lowering.rs`; reflection/pattern/hash owners discovered by source search. **Implementation:** classify read/write sites (including static, inheritance and checked/uninitialized reads), distinguish logical observation from internal raw/GC operations, record all `ProductStorage::load_component` consumers; classify class-side semantic legality, equality semantics and error-control constraints. **Forbidden:** assuming GetDataComponent is the only read or assuming `semantic_same` can safely stay synchronous. **Coverage:** CV-08,11–13,20,26,30,36. **Verification:** static callsite census plus very small existing coverage cases. **Exit:** zero unclassified source-visible paths; sign-off remains pending until P3 revalidation; otherwise STOP. **Checkpoint:** root records the census in the architecture specification and later handoff.

### T2 — Exact P evidence, registry, runtime layout recipes

**Purpose:** establish one compiler-certified physical-schema authority. **Preconditions:** T1 census may be preliminary for the isolated recipe/projection slice; P3 witness model must be frozen before runtime callback materialization or activation. **Consume:** `AttributeRepresentationLoweringSpec` and `AttributeProtocolWitnessLoweringSpec`, `StagedCallEvidence`, `AttributeStorageId`, exact type/template environment. **Produce:** exact P type recipe or certified reification mechanism, then (after G0) `RepresentationRuntimeId`, rooted runtime registry, slot/component mappings, physical data-layout recipe, specialization key. **Files/symbols:** `telos-semantic/src/attribute_{staging,context}.rs`, `telos-core/src/modules/semantic_lowering.rs:1143,3374,6597`, `vm/attribute.rs`, `vm/mod.rs::ClassLayout`, `data.rs`, product registry. **Implementation:** determine exact associated `Physical` projection using staged evidence; if lacking, extend lowering to carry an explicit checked recipe. The pre-gate portion is limited to this checked recipe and its metadata remapping. After G0, materialize Rep and witnesses eager-once/lazy-once per exact plan; GC-root values; class slot and data component carry optional representation ID. Compute `ProductSlotRepr` from exact P, and build/cache `ProductLayoutSpec` for exact generic specialization. **Forbidden:** runtime trait lookup, first-return type guessing, per-read materialization, T-derived product layout, storing live runtime IDs as artifact identity, using P5 callback execution to bypass G0. **Coverage:** CV-15,18,21,23,24,34. **Verification:** owning representation/layout unit tests, `cargo check -p telos-core` after type changes. **Exit:** G1; exact P and layout producible without source-visible reads. **Stop:** associated type evidence unavailable or untraced roots. **Checkpoint:** registry/evidence contract recorded.

### T3 — VM-scoped StorageCell<P>

**Purpose:** make physical access a checked capability. **Preconditions:** T2 exact P recipe; live mint/revocation tied to representation callback entry requires G0 and the accepted P3 activation/control lifecycle. **Consume:** existing native capability object pattern and control activation identities. **Produce:** private native StorageCell payload and raw load/store validation mechanics, then (after G0) generation-bearing activation mint/revocation, locator, access mode, tracing and errors. **Files/symbols:** `primitive/attribute_capability.rs:213+`, `vm/attribute.rs`, `vm/control.rs`, heap object enum and trace code. **Implementation:** the pre-gate slice may establish only capability representation and raw access checks that use existing stable activation/root APIs. Mint only on representation callback entry once G0 is green; active token can survive suspension, revoke on all exits; validate owner, representation, exact P, access mode and locator; raw load/store only; `LoadOnly` for data. Root owner and transient P. **Forbidden:** public constructor, ambient boolean, raw pointer bypass, logical getter recursion, storing P for data read, inventing lifecycle guarantees around an unfinished P3 frame. **Coverage:** CV-05–07,10,28,33. **Verification:** native capability owning tests and negative escaped/wrong-P cases. **Exit:** G2 and deterministic stale-cell behavior. **Stop:** uncancellable token or unsafe rooting. **Checkpoint:** capability lifetime diagram and receipts.

### T4 — Represented class/static gateway

**Purpose:** convert class storage to true P while preserving T source behavior. **Preconditions:** T2/T3. **Consume:** class slot metadata, field instruction handlers, normal VM call/control, uninitialized sentinel. **Produce:** represented init/read/write continuations, inherited mapping, static path if legal. **Files/symbols:** `compiler/lib/class_decl.rs` (guard stays), `vm/dispatch.rs:3789–3900`, `vm/mod.rs::ClassLayout`, `heap/class.rs`, `heap/instance.rs`, `vm/control.rs`, `vm/attribute.rs`. **Implementation:** O(1) optional representation lookup; raw fast path; first set calls initialize and commits P after check, later set calls write, read issues scoped cell; preserve checked-field diagnostics, mutability and assignment expression semantics; propagate metadata on subclass layout formation. Static follows same gateway where semantic admission is already legal. **Forbidden:** writing T before initialize, remapping base offsets, lifting guard for unproven paths, second static representation system. **Coverage:** CV-01–05,08,16,19,32. **Verification:** narrowly filtered class/attribute tests; one inheritance and one failure case. **Exit:** G3. **Stop:** first-assignment detection conflicts with current field lifecycle and cannot be reconciled without spec change. **Checkpoint:** class slice accepted only after failures/GC roots covered.

### T5 — Represented data physicalization and ProductLayout

**Purpose:** store actual P under the correct packed physical layout. **Preconditions:** T2 exact P/physical layout, T3 callback pattern, T1 data map. The pure `ProductLayoutSpec` composition helper may be implemented before G0, but runtime construction must wait for G0. **Consume:** `DataConstructionLoweringSpec`, runtime specialization descriptor, constructor arg/component map, `ProductLayoutSpec`, registry, `ProductStorage`. **Produce:** staged represented data construction, exact specialization-specific `ProductLayoutId`, all-or-nothing data object, correct reference trace mask. **Files/symbols:** `vm/dispatch.rs:4355+`, `vm/data.rs`, `data.rs`, `modules/semantic_lowering.rs:2331+`, `product/{layout,storage,registry}.rs`, `vm/control.rs`, heap trace. **Implementation:** evaluate constructor args in existing order; reorder to canonical logical components as existing mapping defines; initialize represented components sequentially in declaration order through Telos VM callbacks; retain all values as roots; for each component choose T if unrepresented, exact P if represented; derive `ProductSlotRepr` and offsets/GC from that physical sequence; allocate final ProductStorage/DataObject once. Cache only by compatible exact specialization. **Forbidden:** T-derived layout, reusing a single layout for incompatible generic instantiations, half-created DataObject, guessing P from returned values. **Coverage:** CV-09,14,15,22–25,27,31,35. **Verification:** directly owning data filters + forced GC layout tests. **Exit:** G4 including actual physical width and Value slot tracing. **Stop:** substrate cannot encode P safely. **Checkpoint:** diagram and physical schema examples for at least two P types.

### T6 — Data logical read/decomposition funnel

**Purpose:** eliminate source-visible P leaks. **Preconditions:** T5 physical storage, T1 census. **Consume:** `GetDataComponent`, `GetDataProductSlot`, product raw loads, descriptor mapping, patterns/accessors. **Produce:** logical component gateway and private physical raw helper. **Files/symbols:** `vm/dispatch.rs:4378–4387`, `vm/data.rs`, semantic lowering associated targets and discovered pattern/accessor files. **Implementation:** resolve logical DataComponentId, use exact physical slot/optional rep ID, issue LoadOnly cell and call read via continuation, check T; for unrepresented retain direct raw load. Migrate every source-visible decomposition/opcode/accessor consumer, including product-slot opcode when applicable. **Forbidden:** exposing `ProductStorage::load_component` as a public logical read for represented components, recursion through cell.load. **Coverage:** CV-10,11,14,26,36. **Verification:** focused projection/destructuring tests with T ≠ P. **Exit:** no observed P leaks, G5 partial. **Stop:** source-visible consumers bypass any interceptable VM logical path.

### T7 — Logical Eq, Hash and reflection closure

**Purpose:** enforce data value laws and type identity. **Preconditions:** T6; equality/hash execution model classified in T1. **Consume:** semantic data equality and Hash, `VM::semantic_same`, reflection descriptors/value access, logical read control. **Produce:** Eq and Hash from logical T, semantic comparison policy reconciled with VM suspension, reflection logical T and values. **Files/symbols:** `vm/mod.rs::semantic_same` (currently raw at lines 746–763), T1-located derived method/hash and reflection owners. **Implementation:** ensure all semantic law paths project T consistently; preserve valid intrinsic raw identity operations only where specified; avoid comparing/hashing raw P. For VM calls requiring suspension, use standard control continuation; if `semantic_same` is required to remain synchronous, raise STOP/CONSULT for an explicit language/runtime ruling. **Forbidden:** opportunistically redefining Eq as physical identity, physical hash, exposing P via reflection. **Coverage:** CV-11–13,20–22,30,36. **Verification:** equal T/different P, negative mismatched T, key consistency, type reflection. **Exit:** G5 (all logical laws). **Stop:** unsatisfiable sync/purity contract. **Checkpoint:** equality/Hash route diagram and unresolved policy recorded.

### T8 — GC, lifetime and nested-control hardening

**Purpose:** prove safety of P-layout tracing and callback lifetimes. **Preconditions:** T2–T7 integrated. **Consume:** registry roots, class/data storage, value slot tracing, suspended builds and cells. **Produce:** exhaustive root walkthrough, tests across GC and unwind, unrepresented cost evidence. **Files/symbols:** `heap/trace.rs`, `vm/attribute.rs`, `vm/control.rs`, `vm/gc.rs` or actual root owner, `product/layout.rs`. **Implementation:** trace only actual physical Value slots; root registry Rep, active cells, owners, transient T/P, pending builds; revoke on normal/abrupt exit; test nested reentry, GC during initialize/read/write, replacement and generic layout differences. **Forbidden:** logical T trace mask, unrooted Rust map of `Value`, unbounded token lifetime, per-unrepresented allocation. **Coverage:** CV-17–19,25,28,29,33–35. **Verification:** targeted forced-GC and stress filters. **Exit:** G6. **Stop:** any suspect lost reference or invalid raw bits interpreted as Value. **Checkpoint:** GC reachability graph and trace receipts.

### T9 — Guard retirement, Milestone D certification and P7 handoff

**Purpose:** release only verified represented target categories. **Preconditions:** G0–G6 complete, T1 census signed, affected regression tests green. **Consume:** all task receipts and guard inventory. **Produce:** narrowed/removed `AttributeRepresentationLoweringUnimplemented` only for supported targets, complete walkthrough, P7 handoff and truthful checkpoint. **Files/symbols:** `compiler/lib/class_decl.rs:1677–1679`, any other T1-discovered guard, `CHECKPOINT.md`, new P5 walkthrough/handoff. **Implementation:** retire guards at the final integration commit; preserve explicit rejection of unresolved target categories; run focused representation matrix and directly affected P3/class/data filters; document exact revision, commands, test counts, evidence and deferred P7 work. **Forbidden:** blanket lifting, claiming artifact parity, marking implemented on static reasoning alone. **Coverage:** all CVs; CV-08 may be documented N/A only under verified semantic rejection. **Verification:** final focused gate and production diff audit. **Exit:** Milestone D `IMPLEMENTED / FOCUSED_TESTED`. **Stop:** any remaining raw source-visible route or GC ambiguity. **Checkpoint:** amend P5 ledger and next-action ownership only after gates pass.

## 19. Verification gates

| Gate | Input | Must prove | Blocking cases |
|---|---|---|---|
| **G0 — RED presently** | P3 | `IMPLEMENTED / FOCUSED_TESTED`, Milestone C complete, handoff/walkthrough, frozen P3 semantics | representation callback/control integration, any cell lifetime tied to callback frames, class/data gateway execution, and guard retirement; isolated checked-recipe, capability-mechanics, P-derived slot-projection, and pure layout-spec composition slices may proceed |
| G1 | T2 | exact T/P, cached checked witnesses, rooted registry, O(1) mapping, generic layout recipe | CV-15,18,21,23,24,34 |
| G2 | T3 | live typed cell load/store; load-only/stale/wrong-P rejection; owner roots | CV-05–07,10,28,33 |
| G3 | T4 | class init/read/write/failure/inheritance/static scope | CV-01–05,08,16,32 |
| G4 | T5 | P-derived packed layout, specialization safety, total publication, GC mask | CV-09,14,15,23–25,27,31,35 |
| G5 | T6–T7 | all source-visible data observation, logical Eq/Hash/reflection, duplicate/data-write negatives | CV-10–14,20–22,26,30,36 |
| G6 | T8–T9 | physical-only references traced, registry/control roots, reentrancy, fast path, final guard audit | CV-17–19,25,28,29,33–35 |

Gate rules: no `PARTIAL` subgate can be reported as COMPLETE; no guard lift before all applicable G1–G6 evidence. If static targets are illegal, G3 requires an explicit supported-target map and negative regression, not an ungrounded exemption.

## 20. Final focused acceptance sequence

1. Confirm branch SHA, P3 G0 and no unresolved consultation.
2. Verify all CV-01..CV-36 with exact named tests/receipts, including allowed static N/A adjudication.
3. Run affected class/data/attribute filters and relevant existing P3 continuation and witness regressions.
4. Inspect `GetDataProductSlot`, `VM::semantic_same`, Hash, decomposition, reflection, optimizer and remaining raw product access for any source-visible P leak.
5. Confirm both physical P reference-tracing directions and generic physical specialization correctness; inspect GC roots for every new runtime Value.
6. Confirm default unrepresented path is direct, has no cell allocation, per-access attribute scan or witness rematerialization.
7. Retire only supported-target guard(s), audit diff and record source-runtime scope. Do not run artifact certification as P5 acceptance.

## 21. Performance / resource evidence

No benchmark suite required; provide structural evidence. Unrepresented GetField/SetField and unrepresented product reads take a cheap optional representation lookup and retain raw fast path; there is no cell allocation, reification or trait search. Represented read incurs one O(1) representation lookup and exactly one ordinary callback activation. Runtime Rep and witness materialization are amortized once per exact committed/specialized plan; ProductLayout caches distinguish incompatible P specializations; all roots are explicit. A global receiver→representation state map is forbidden.

## 22. Checkpoint bookkeeping

During work, keep `CHECKPOINT.md` accurately `P5 = IN_PROGRESS / PARTIAL / UNVERIFIED` until focused tests establish otherwise. For each accepted slice record commit SHA, files, source/semantic invariants, filtered commands/results, newly discovered observation paths, stops, and follow-on dependencies. Keep P3 and P7 statuses independent. Only T9 changes P5 to `IMPLEMENTED / COMPLETE / FOCUSED_TESTED` and Milestone D to COMPLETE, using the repository's precise status vocabulary.

## 23. P5 walkthrough deliverable

Create `docs/implementation/ATTR001-attributes/ATTR001.C1.P5-walkthrough.md` after execution: starting/ending SHAs; per-task patch summary; exact `Physical` type recipe and generic specialization behavior; runtime registry owner/root graph; StorageCell issuance/revocation; class init/read/write lifecycle; data logical/physical schema examples and ProductLayout/GC trace proof; observation census with final migrations; Eq/Hash/suspension resolution; CV-to-test table with exact commands and pass counts; retained restrictions and guard changes. Do not write a fictional walkthrough before code/tests.

## 24. P7 handoff deliverable

Create `docs/implementation/ATTR001-attributes/ATTR001.C1.P5-handoff.md` recording the stable in-memory representation recipes and **semantic** identities that P7 may serialize, the actual runtime representation IDs that P7 must never persist, how static Rep/witness recipes relocate, source-run acceptance, remaining artifact capture/import/provenance/fingerprinting/equivalence gaps, schema 14/ABI 7 posture, and known open risks. Explicitly forbid persistence of live cell, token, heap pointer, value identity, slot offset or live registry ID. Do not implement P7 in P5.

## 25. Completion truth table

| State | Evidence | Allowed claim |
|---|---|---|
| P3 incomplete | checkpoint partial | P5 plan READY FOR AUTHORING, **execution blocked** |
| G0 green only | P3 accepted | P5 callback/control integration may start; isolated pre-gate slices may already be implemented; P5 remains IN_PROGRESS / PARTIAL until its own gates pass |
| T2–T4 focused passed | representation registry and class only | P5 IN_PROGRESS / PARTIAL |
| T5 physical layout passed | represented data stores P correctly | P5 IN_PROGRESS / PARTIAL; observation/GC laws still open |
| G1–G6 passed, guards scoped | all source/runtime invariants and CV receipts | P5 IMPLEMENTED / FOCUSED_TESTED; Milestone D COMPLETE |
| P7 artifact tests pass | persisted source/artifact equivalence | P7-owned release milestone, not P5 |

## 26. Executor first commands / starting sequence

```bash
# In the existing feat-attributes worktree only after verifying its state:
git fetch origin feat-attributes
git rev-parse origin/feat-attributes
git status --short
rg -n 'AttributeRepresentationLoweringUnimplemented|has_representations|attribute_representations|StorageCell|StorageRepresentation' telos-core telos-semantic packages/universe
rg -n 'GetDataProductSlot|GetDataComponent|ConstructData|semantic_same|load_component|ProductSlotRepr|value_slot_offsets' telos-core
# Read the checkpoint and accepted P3 handoff and walkthrough before any source patch.
# If G0 is red, limit implementation to the isolated pre-gate slices recorded
# in the checkpoint: exact checked Physical recipe/remapping, capability-only
# native mechanics on stable activation APIs, P-derived ProductSlotRepr, and
# pure ProductLayoutSpec composition.
# Do not execute or publish representation callbacks or remove the guard.
```

Then audit exact source-visible operations (T1), prove P recipe from staged associated-type evidence (T2), choose registry/cell layout based on existing VM ownership, and write smallest test harness for CV-23/25 **before** attempting represented data execution. Do not blindly cherry-pick prior P5 draft assumptions.

## 27. Plan self-review / resolution ledger

- **Corrected prior draft:** class-only `Value` representation is not sufficient for data; exact physical P changes `ProductLayout`, packed width and GC mask. This plan elevates P layout to T2 and T5 hard gates and adds CV-23..36.
- **Corrected stale revision:** prior P5 draft anchored to `0604df3f`; requirements analysis to `bf9c7dd9`; live branch observed at `bd3a8250`.
- **Confirmed repository-specific hazard:** `VM::semantic_same` directly compares raw DataObject product slots; T7 requires architectural reconciliation with ordinary callback control, not generic prose about equality.
- **Confirmed runtime substrate:** `ProductStorage` stores `Box<[u64]>` with `ProductSlotRepr`, and GC uses `ProductLayout.value_slot_offsets()`; an incorrect P projection is potentially memory-unsafe.
- **Confirmed incomplete runtime:** `StorageCell` raw helpers and primitive entry points exist but callback execution does not yet issue or consume cells; the class representation guard is active; data constructor and component opcodes remain synchronous raw operations.
- **Not yet resolved by evidence:** DataComponent representation target/context authority (INC-01); closed class `PhysicalStorage` result inference for `LayoutContext.represent` (INC-02); class-side target legality; complete Hash/pattern/reflection callgraph; `semantic_same` suspension contract; runtime registration timing relative to static attribute materialization. Exact `Physical` recipe derivability is resolved for the isolated pre-G0 projection slice, but runtime registration/caching is not. These remaining items are deliberately **T1/T2 proof obligations and potential consultation stops**, not fabricated settled facts.
- **Verified planning consistency:** each CV maps to a task/gate; G0 precedes callback/control integration and guard retirement; the user's concurrent-start directive permits only isolated checked-recipe, capability-mechanics, P-derived slot-projection, and pure layout-spec composition slices while G0 is red; T2 precedes physical layout; T3 precedes field/data callback cells; T5 precedes logical reads; T6 precedes logical laws; T8 precedes guard retirement; P7 remains excluded.

## 28. Final Definition of Done

- [ ] P3 handoff accepted, Milestone C complete, P5 grounded against execution SHA.
- [ ] Canonical FieldId/DataComponentId and logical T remain source-visible; representation uniqueness preserved.
- [ ] Exact P recovered from certified associated-type evidence without runtime guessing or proof search.
- [ ] Representation static values/witnesses cached, rooted and mapped O(1) to supported storage.
- [ ] StorageCell VM-issued, exact-P checked, activation-scoped, revoked and rooted; data cells load-only.
- [ ] First class assignment initializes P atomically; subsequent read/write uses checked ordinary Telos callbacks; inherited and admitted static cases work.
- [ ] Represented data construction initializes in canonical order and publishes only a fully formed DataObject.
- [ ] ProductLayout and GC trace mask derive from actual specialized P, with mismatched generic layouts never conflated.
- [ ] Every source-visible data read/decomposition/pattern/accessor returns T and no `GetDataProductSlot` path exposes P.
- [ ] Eq/Hash/semantic comparison and reflection logical laws are reconciled and proven without raw P semantics.
- [ ] GC safely traces P-only references, registry values, active cells, pending data builds and nested callbacks.
- [ ] Unrepresented fast paths remain direct; no ambient side table, second VM kernel or runtime trait search.
- [ ] All applicable CV-01..CV-36 pass; tests and exact commands documented; no active STOP/CONSULT issue.
- [ ] Representation guard removed/narrowed only for fully certified supported targets.
- [ ] P5 walkthrough and P7 handoff exist; checkpoint truthfully records `IMPLEMENTED / FOCUSED_TESTED` and Milestone D COMPLETE.
- [ ] Artifact persistence, relocation, provenance and equivalence remain assigned to P7.

**Final invariant:** the semantic world remains **T**; the physical world stores **P**; only the validated representation gateway crosses that boundary.

---

## Appendix A — Direct GitHub source references (investigated head)

All links below point to the branch as inspected on 2026-11-21; use the pinned SHA in source URLs for immutable audit evidence when reviewing after further branch movement.

- [Checkpoint](https://github.com/telos-lang/telos/blob/bd3a8250c04a1add674a6403e83ce35147cf211c/docs/implementation/ATTR001-attributes/CHECKPOINT.md)
- [Partial P3 handoff](https://github.com/telos-lang/telos/blob/bd3a8250c04a1add674a6403e83ce35147cf211c/docs/implementation/ATTR001-attributes/ATTR001.C1.P3-handoff.md)
- [Universe contract](https://github.com/telos-lang/telos/blob/bd3a8250c04a1add674a6403e83ce35147cf211c/packages/universe/src/attribute.telos#L81-L97)
- [Representation projection](https://github.com/telos-lang/telos/blob/bd3a8250c04a1add674a6403e83ce35147cf211c/telos-core/src/modules/semantic_lowering.rs#L3357-L3390)
- [Representation lowering spec](https://github.com/telos-lang/telos/blob/bd3a8250c04a1add674a6403e83ce35147cf211c/telos-core/src/modules/semantic_lowering.rs#L1138-L1155)
- [Class representation guard](https://github.com/telos-lang/telos/blob/bd3a8250c04a1add674a6403e83ce35147cf211c/telos-core/src/compiler/lib/class_decl.rs#L1677-L1679)
- [Raw field and data opcodes](https://github.com/telos-lang/telos/blob/bd3a8250c04a1add674a6403e83ce35147cf211c/telos-core/src/vm/dispatch.rs#L3789-L3900)
- [Raw ConstructData/GetDataComponent/GetDataProductSlot](https://github.com/telos-lang/telos/blob/bd3a8250c04a1add674a6403e83ce35147cf211c/telos-core/src/vm/dispatch.rs#L4355-L4387)
- [Product layout](https://github.com/telos-lang/telos/blob/bd3a8250c04a1add674a6403e83ce35147cf211c/telos-core/src/product/layout.rs)
- [Physical product storage](https://github.com/telos-lang/telos/blob/bd3a8250c04a1add674a6403e83ce35147cf211c/telos-core/src/product/storage.rs)
- [GC physical Value slot tracing](https://github.com/telos-lang/telos/blob/bd3a8250c04a1add674a6403e83ce35147cf211c/telos-core/src/heap/trace.rs)
- [Synchronous raw DataObject sameness](https://github.com/telos-lang/telos/blob/bd3a8250c04a1add674a6403e83ce35147cf211c/telos-core/src/vm/mod.rs#L740-L765)
- [StorageCell unavailable primitives](https://github.com/telos-lang/telos/blob/bd3a8250c04a1add674a6403e83ce35147cf211c/telos-core/src/primitive/attribute_capability.rs#L213-L221)
