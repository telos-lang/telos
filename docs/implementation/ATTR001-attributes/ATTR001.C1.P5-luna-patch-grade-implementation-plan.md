---
id: ATTR001.C1.P5
category: LANG
program: ATTR001
checkpoint: ATTR001.C1
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
depends_on:
  - ATTR001.C1.P3
  - ATTR001.C1.P4.1
  - ATTR001.C1.P4.2
follows: ATTR001.C1.P3
supersedes: null
repository: telos-lang/telos
branch: feat-attributes
prepared: 2026-11-21
prepared_against_revision: 0604df3fcc879ffbab5afb84d280b0a2f3c218a4
title: "Physical Storage Representation and Logical Observation — Luna Patch-Grade Implementation Plan"
---

# ATTR001.C1.P5 — Physical Storage Representation and Logical Observation
## Luna Patch-Grade Implementation Plan

## 0. Executor contract

This is the ATTR001 **Milestone D** implementation plan. It turns the already-staged \`StorageRepresentation<T>\` products into real physical storage while preserving Telos's logical declaration semantics.

The architecture is constrained:

- source declarations, semantic signatures, structural reflection, equality, hashing and decomposition continue to describe the logical type \`T\`;
- the representation protocol may change only the physical backing \`P\`;
- \`StorageCell<P>\` is a VM-issued capability scoped to one validated storage activation, never a durable raw pointer or public receiver/offset handle;
- all represented logical reads/writes pass through one runtime representation gateway;
- data values remain allocation-identity-free and component-complete in logical semantics;
- the compiler's existing \`AttributeRepresentationLoweringSpec\` and its initialize/read/write witness recipes are the source of executable authority;
- the \`AttributeRepresentationLoweringUnimplemented\` guard is removed only after class/data construction, logical observation, GC and focused laws are complete;
- no reflection/artifact persistence work is pulled forward from P7.

The implementer may adapt internal representations, control-phase naming and helper decomposition. It must STOP AND CONSULT rather than weaken logical-state semantics, add an ambient side table keyed only by receiver identity, or let physical \`P\` leak into source/reflection identity.

### 0.1 Architectural rulings adopted by P5

**P5-R1 — one logical storage identity, one physical representation plan.**

The semantic \`AttributeStorageId\` remains the canonical logical storage identity. A committed representation attaches one executable plan to that identity; physical offsets are layout/runtime details.

**P5-R2 — representation is a physical layer, not a source type rewrite.**

If source declares \`T\` and representation chooses \`P\`, then:

\`\`\`text
source type                    = T
field/component reflection     = T
constructor/decomposition      = T
Eq/Hash semantics              = T
physical slot                  = P
GC traces                       P's runtime references
\`\`\`

No semantic signature becomes \`P\`.

**P5-R3 — initialize owns the first logical-to-physical transition.**

Represented storage begins in the private uninitialized sentinel state. The first canonical initialization performs:

\`\`\`text
T --Rep.initialize--> P --checked raw store--> slot
\`\`\`

The slot becomes readable only after successful initialization. A failed/abrupt initialize does not publish a readable physical value.

**P5-R4 — read/write are ordinary Telos calls behind a VM capability.**

A logical read performs \`Rep.read(StorageCell<P>) -> T\`. A logical mutation performs \`Rep.write(StorageCell<P>, T) -> Unit\`. These calls may enter Telos frames, raise, yield or otherwise use ordinary call/control semantics, so bytecode handlers must use VM control continuations rather than assuming synchronous native-only execution.

**P5-R5 — \`StorageCell<P>\` is activation-scoped authority.**

A cell carries an opaque activation identity and exact storage locator. \`load\` / \`store\` validate that the cell is used inside the live representation activation that issued it. Escaped cells remain inert after the activation ends. No source code can construct a valid cell.

**P5-R6 — raw access is separate from logical access.**

The runtime has explicit raw physical load/store helpers used only by a validated \`StorageCell\` or the initialization completion path. Source \`GetField\`, \`SetField\`, data component loads, decomposition and derived logical operations use representation-aware logical access. This prevents recursive \`Rep.read -> StorageCell.load -> Rep.read\`.

**P5-R7 — data component representation is immutable in logical semantics.**

Data construction may initialize a physical \`P\`; later data component observation invokes \`read\`. Data values never invoke \`StorageRepresentation.write\` because source data components are immutable. A data-issued read cell is load-only: \`StorageCell.store\` fails closed for that activation. If accepted specifications are found to require mutating physical data state during read, STOP AND CONSULT because it conflicts with the current value/identity model.

**P5-R8 — represented class/static storage may allow read-time physical maintenance only through the scoped cell.**

For identity-bearing class storage, \`read\` may call \`cell.store(P)\` if the representation chooses to maintain physical state. Such mutation remains hidden physical state and must not change the logical \`T\` observed by Eq/reflection.

**P5-R9 — runtime representation descriptors are cached/rooted, not rematerialized per access.**

Static representation values and witness capabilities are materialized once per committed representation plan (or lazily once) and retained in an explicitly GC-traced runtime registry/owner. Per-read materialization of static descriptors is forbidden.

**P5-R10 — logical observation is centralized before guard removal.**

Every compiler/runtime path that observes a represented field/component must be audited and routed through the logical representation layer before \`AttributeRepresentationLoweringUnimplemented\` is retired. No direct physical read may remain in Eq/Hash/decomposition/reflection-visible paths.

---

## 1. Goal

Implement \`StorageRepresentation<T>\` end to end for legal class storage and data components: physical layout installation, VM-scoped \`StorageCell<P>\`, initialization/read/write control, logical observation, data decomposition, Eq/Hash correctness, GC safety and focused representation acceptance.

## 2. Checkpoint acceptance objective

P5 is the **Milestone D closure plan**.

P5 completes when:

1. committed \`AttributeRepresentationLoweringSpec\` values are installed as runtime representation plans;
2. represented storage holds physical \`P\`, not logical \`T\`;
3. construction initializes via the exact checked \`initialize\` witness;
4. logical reads execute exact checked \`read\`;
5. legal logical writes execute exact checked \`write\`;
6. \`StorageCell<P>\` load/store authority is scoped to one VM activation and cannot escape usefully;
7. data decomposition, pattern/component access, Eq and Hash observe logical values;
8. reflection continues to report logical types (public provenance itself belongs to P7);
9. GC traces physical references and transient cells safely;
10. the representation compiler guard is removed only for completely supported targets.

P5 does not persist representations across artifacts; source execution is the acceptance boundary.

## 3. Repository grounding

Prepared against:

\`\`\`text
repository: telos-lang/telos
branch: feat-attributes
revision: 0604df3fcc879ffbab5afb84d280b0a2f3c218a4
predecessor: ATTR001.C1.P3
\`\`\`

Verified facts at the planning revision:

- \`packages/universe/src/attribute.telos\` already declares \`StorageCell<P>\`, \`StorageRepresentation<T>\` with \`Physical\`, \`initialize\`, \`read\`, \`write\`, and \`PhysicalStorage<R,T,Rep>\`.
- semantic attribute contexts already stage \`LayoutContext.represent(storage,using:)\`.
- \`FrozenAttributePlan\` enforces one representation owner per exact \`AttributeStorageId\`.
- \`ModuleLoweringSemantics.attribute_representations\` already maps \`AttributeStorageId\` to \`AttributeRepresentationLoweringSpec\`.
- each lowering spec already contains the static representation descriptor plus exact initialize/read/write \`AttributeProtocolWitnessLoweringSpec\` values.
- \`checked_attribute_plan\` currently rejects every plan with representations via \`AttributeRepresentationLoweringUnimplemented\`.
- \`StorageCell.load\` and \`StorageCell.store\` primitives currently return \`unavailable()\`.
- class field bytecodes currently load/store raw \`InstanceObject.slots\` / \`ClassObject.static_slots\`.
- data construction currently builds \`ProductStorage\` directly from logical constructor values.
- \`VM::get_data_component\` and \`get_data_product_slot\` currently load raw product storage synchronously.
- the data runtime already separates declaration component identity from specialization-local physical component slots, providing a useful representation seam.
- hidden attribute-slot initialization already demonstrates a VM control continuation that publishes a value only after an initializer completes; P5 should reuse that control style rather than inventing ad hoc nested-drive semantics.

> Re-read these paths after P3 lands. P3 may move helper signatures but must not change the representation architecture.

## 4. Required reads before implementation

\`\`\`text
AGENTS.md
docs/workflow/implementation-record-lifecycle-convention.md
docs/workflow/luna-patch-grade-plan-schema.md
docs/workflow/shared-consultation-escalation-protocol.md

docs/implementation/ATTR001-attributes/CHECKPOINT.md
docs/implementation/ATTR001-attributes/ATTR001.C1.P3-walkthrough.md
docs/implementation/ATTR001-attributes/ATTR001.C1.P3-handoff.md

docs/spec/next/attributes/layout.md
docs/spec/next/attributes/model.md
docs/spec/next/attributes/reflection.md
docs/spec/next/attributes/composition-and-materialization.md
docs/spec/next/attributes/case-representation-and-provision.md
docs/spec/arch/attributes/telos-attributes-completion-requirements.md
docs/spec/lang/objects/data-objects.md
docs/spec/lang/traits/equality.md
docs/spec/lang/traits/hashing.md

packages/universe/src/attribute.telos

telos-core/src/compiler/attribute_plan.rs
telos-core/src/compiler/lib/class_decl.rs
telos-core/src/compiler/lib/data_decl.rs
telos-core/src/modules/semantic_lowering.rs
telos-core/src/vm/attribute.rs
telos-core/src/vm/dispatch.rs
telos-core/src/vm/data.rs
telos-core/src/vm/control.rs
telos-core/src/primitive/attribute_capability.rs
telos-core/src/heap/instance.rs
telos-core/src/heap/class.rs
telos-core/src/heap/trace.rs
telos-core/src/data.rs
telos-core/src/product.rs
telos-core/src/bytecode.rs

semantic/runtime implementations of data Eq/Hash/decomposition identified by T1
focused data/attribute integration tests
\`\`\`

## 5. Normative authority

| Authority | P5 dependency |
|---|---|
| \`layout.md\` | representation changes physical backing only; logical type remains T; data state remains component-complete |
| \`model.md\` | nominal hosts, logical-vs-physical state separation |
| data-object spec | data values have complete logical component state and no identity-sensitive hidden mutation |
| equality spec | Eq observes logical values/laws |
| hashing spec | Hash is consistent with logical Eq/key equivalence |
| \`attribute.telos\` | exact public StorageRepresentation/StorageCell signatures |
| P5 checkpoint approval | VM-issued receiver+slot cell scoped to one checked activation; initialize before readable storage |

Current raw field/data bytecode is implementation evidence and may change internally.

## 6. Takeover state

| Concept | Current symbol/path | Owner | P5 invariant |
|---|---|---|---|
| representation effect | \`AttributeEffect::Represent\` | attribute transaction | exact existing storage only |
| representation exclusivity | \`FrozenAttributePlan.representations\` | compiler plan | one representation per storage |
| executable spec | \`AttributeRepresentationLoweringSpec\` | semantic lowering | static descriptor + exact three witnesses |
| storage identity | \`AttributeStorageId::{Field,DataComponent,...}\` | semantic attribute analysis | logical source identity |
| class layout | \`ClassLayout.field_slots/static_field_slots\` | compiler/runtime layout | sole physical offset authority |
| instance physical storage | \`InstanceObject.slots\` | heap | traces stored Values |
| static physical storage | \`ClassObject.static_slots\` | heap | traces stored Values |
| data physical storage | \`ProductStorage\` + runtime descriptor component slots | product/data runtime | specialization-local physical layout |
| hidden-slot control precedent | \`ControlPhase::AttributeHiddenSlotInit\` | VM control | commit only after successful nested call |
| protocol witness materialization | attribute runtime witness machinery | VM | no runtime conformance search |

## 7. Architecture

### 7.1 Representation installation

Introduce one runtime representation registry owned by the VM (exact name mechanically flexible):

\`\`\`rust
AttributeRepresentationRuntimeRegistry {
    by_storage: Map<AttributeStorageId, RepresentationRuntimeId>,
    entries: Vec<RepresentationRuntimeState>,
}

enum RepresentationRuntimeState {
    Pending(Arc<AttributeRepresentationLoweringSpec>),
    Ready(Arc<RuntimeAttributeRepresentation>),
}

struct RuntimeAttributeRepresentation {
    application: AttributeApplicationId,
    storage: AttributeStorageId,
    value: Value,
    initialize_witness: RuntimeConformanceSlot,
    read_witness: RuntimeConformanceSlot,
    write_witness: RuntimeConformanceSlot,
    logical_type: RuntimeTypeRef,
    physical_type: RuntimeTypeRef,
}
\`\`\`

Exact fields may differ. The required properties are:

- exact logical storage identity;
- static representation value rooted by a GC-traced owner;
- exact associated \`Physical\` type reified from checked conformance evidence;
- exact protocol witnesses;
- lazy-once or eager-once materialization;
- no repeated static descriptor materialization per field access.

Class/data layouts hold compact representation IDs or a deterministic mapping from physical/logical slot to the registry entry. They do not duplicate the representation object.

### 7.2 Storage locator and cell capability

A cell needs a private locator, not a public offset:

\`\`\`rust
enum AttributeStorageLocator {
    InstanceField { object: ObjRef, slot: u16 },
    StaticField   { class: ClassId, slot: u16 },
    DataComponent { object: ObjRef, slot: u32 },
}

enum StorageCellAccess {
    LoadOnly,
    LoadStore,
}

struct StorageCellObject {
    class: ClassId,
    activation: StorageActivationToken,
    representation: RepresentationRuntimeId,
    locator: AttributeStorageLocator,
    physical_type: RuntimeTypeRef,
    access: StorageCellAccess,
}
\`\`\`

\`StorageActivationToken\` must be VM-minted and validated against an active control/native representation scope. A generation-bearing control/frame token is preferable to a global boolean.

Cell operations:

\`\`\`text
load:
  validate class/native payload
  validate live activation token
  validate representation id and P
  raw_load(locator)
  membership-check raw value : P
  return P

store(P):
  same validation
  require LoadStore
  membership-check new value : P
  raw_store(locator,new)
  return Unit
\`\`\`

### 7.3 Logical class field flow

Construction/initial assignment:

\`\`\`text
SetField(logical T)
    ↓ representation? yes
slot is uninitialized?
    yes:
      invoke Rep.initialize(T)
      ↓ completion control
      check returned P
      raw_store(P)
      return assignment semantics
    no:
      invoke Rep.write(cell,T)
      ↓ completion control
      require Unit
\`\`\`

Read:

\`\`\`text
GetField
    ↓ representation? yes
validate raw slot initialized
issue scoped StorageCell<P>
invoke Rep.read(cell)
    ↓ completion control
check T
deliver logical T
\`\`\`

Nonrepresented fields keep the current fast raw path.

### 7.4 Static field flow

Use the same logical representation gateway with \`StaticField\` locator and \`ClassObject.static_slots\`. Do not special-case the protocol or create a second representation registry.

If semantic target legality currently excludes static fields, keep them excluded and record that fact; do not widen target categories silently. If static \`AttributeStorageId::Field\` is already legal, P5 must support it.

### 7.5 Data construction flow

Because \`initialize\` may execute Telos code, \`ConstructData\` cannot synchronously convert all represented components.

Use a staged control record:

\`\`\`text
AttributeDataRepresentationBuild {
  descriptor/spec
  logical components
  next component index
  physical components/output slots
}
\`\`\`

Algorithm:

\`\`\`text
for each declaration component in canonical order:
  if unrepresented:
      physical[i] = logical[i]
  if represented:
      call Rep.initialize(logical[i])
      suspend
      on return:
        check P
        physical[i] = P
        continue
after all:
  ProductStorage::from_values(physical)
  allocate DataObject
  deliver
\`\`\`

Evaluation order of constructor arguments is already complete before this phase; representation initialization order is canonical declaration-component order and must be documented/tested.

For generic/specialized data, representation mapping is by \`DataComponentId\`, then relocated to the specialization's component slot. Never key solely by raw slot number.

### 7.6 Data logical read flow

Existing synchronous \`get_data_component\` must be split into raw and logical responsibilities.

Conceptual API:

\`\`\`rust
fn raw_data_product_slot(...) -> Result<Value,...>
fn begin_logical_data_component_read(...) -> VmDriveResult<CallOutcome>
\`\`\`

A represented logical component:

1. resolves exact \`DataComponentId\`;
2. resolves specialization physical slot;
3. issues a load-only \`StorageCell<P>\`;
4. invokes \`Rep.read\`;
5. checks returned \`T\`;
6. delivers \`T\`.

\`GetDataProductSlot\` is a low-level exact product-slot operation. T1 must classify its semantic callers. If any source-visible decomposition/reflection/Eq/Hash path uses it, those consumers must switch to the logical component operation. Keep a raw product-slot operation only for implementation paths that explicitly require physical representation.

### 7.7 Logical observation funnel

Before guard removal, audit all component/field consumers and establish one rule:

\`\`\`text
source getter/field read
constructor projections
pattern/data decomposition
derived Eq
derived Hash
descriptive reflection values
framework logical component APIs
    ↓
logical storage read gateway
\`\`\`

Only:

\`\`\`text
StorageCell.load/store
GC tracing
artifact physical reconstruction (P7)
low-level debugger implementation view (future)
\`\`\`

may observe physical \`P\`.

## 8. Ownership boundaries

### Owns

- physical representation installation for legal storage targets;
- runtime representation registry/lifetime/rooting;
- class/static/data logical initialize/read/write gateways;
- \`StorageCell<P>\` native payload and validation;
- data component logical observation;
- Eq/Hash/decomposition integration;
- representation GC tests;
- removing the representation compiler guard for supported targets.

### Does not own

- new storage target categories;
- aggregate/bitfield multi-component layout protocol;
- public physical storage reflection;
- artifact persistence;
- optimizer-specific unboxed layouts;
- FFI/endian specialized storage semantics;
- late attribute mutation.

### Source-of-truth table

| Fact | Canonical owner | Consumers | Forbidden duplicate |
|---|---|---|---|
| logical storage identity/type | semantic field/data component signature | attribute plan, reflection, Eq/Hash | physical slot metadata redefining T |
| representation selection | FrozenAttributePlan / lowering spec | runtime registry | per-access attribute lookup |
| physical slot offset | ClassLayout/ProductLayout | raw storage locator | serialized/public attribute offset |
| Physical associated type | checked StorageRepresentation evidence | runtime representation | infer from first returned value |
| representation object | static runtime descriptor | runtime registry | reconstruct on every read |
| logical read semantics | representation gateway | source/data/Eq/Hash | direct raw slot reads |
| cell authority | VM activation token | StorageCell primitives | receiver+offset alone |

## 9. Global invariants

- **INV-01 — LOGICAL-TYPE.** Representation never changes source/reflected logical type \`T\`.
- **INV-02 — PHYSICAL-PRIVATE.** Physical type \`P\`, offsets and cell locators are not ordinary source/reflection state.
- **INV-03 — UNIQUE-REP.** One exact logical storage identity has at most one committed representation owner.
- **INV-04 — INIT-FIRST.** A represented slot is unreadable until \`initialize(T)\` returns a valid \`P\`.
- **INV-05 — INIT-ATOMIC.** Failed/abrupt initialization publishes no readable physical value.
- **INV-06 — READ-LOGICAL.** Every source-visible read returns a checked \`T\` produced by \`Rep.read\`.
- **INV-07 — WRITE-LOGICAL.** Every legal source mutation passes logical \`T\` to \`Rep.write\`.
- **INV-08 — RAW-NONRECURSIVE.** \`StorageCell.load/store\` perform raw physical access and never re-enter representation dispatch.
- **INV-09 — CELL-SCOPED.** An escaped/stale \`StorageCell\` cannot load/store after its issuing activation ends.
- **INV-10 — CELL-TYPED.** Raw loads/stores satisfy the exact associated \`P\`.
- **INV-11 — DATA-IMMUTABLE.** Data component storage is initialized once; no logical write path exists after construction.
- **INV-12 — DATA-READONLY-CELL.** A cell issued to data \`read\` cannot store.
- **INV-13 — DATA-LOGICAL-DECOMPOSITION.** Data pattern/decomposition observes \`T\`, never \`P\`.
- **INV-14 — EQ-LOGICAL.** Derived/structural equality compares logical component values.
- **INV-15 — HASH-LOGICAL.** Hashing hashes logical values and remains consistent with Eq.
- **INV-16 — GC-PHYSICAL.** GC traces actual physical stored references and live representation/cell values.
- **INV-17 — REPRESENTATION-CACHED.** Runtime descriptor/witness materialization is once per representation plan, not per access.
- **INV-18 — UNREPRESENTED-FAST.** Unrepresented storage retains the current direct fast path.
- **INV-19 — NO-AMBIENT-SIDETABLE.** Receiver-local representation state remains in declared physical storage, not a global receiver-keyed dictionary.
- **INV-20 — SOURCE-ORDER.** Representation initialization preserves the defined canonical component/field initialization order.

## 10. Non-goals

- Aggregate representation spanning several logical fields/components.
- New packed-bit layout syntax.
- Representation-specific compiler intrinsics.
- Unboxing/JIT optimization.
- Public physical-value reflection.
- Persisting representation plans in artifacts (P7).
- General transactional memory/atomicity semantics beyond the representation protocol.
- Changing data Eq/Hash laws.

## 11. Expected impact map

### Expected source areas

- \`telos-core/src/vm/attribute.rs\` — runtime representation registry/materialization helpers.
- \`telos-core/src/primitive/attribute_capability.rs\` — StorageCell load/store.
- \`telos-core/src/vm/control.rs\` — representation call continuations.
- \`telos-core/src/vm/dispatch.rs\` — field bytecode logical gateway.
- \`telos-core/src/vm/data.rs\` — represented data construction and logical component reads.
- \`telos-core/src/data.rs\`, \`product.rs\` — representation IDs/component mapping if needed.
- \`telos-core/src/compiler/lib/class_decl.rs\` — represented slot layout metadata and guard retirement.
- \`telos-core/src/compiler/lib/data_decl.rs\` / semantic lowering — data component representation mapping.
- \`telos-core/src/heap/trace.rs\` — runtime registry/cell references if heap rooted.
- Eq/Hash/decomposition runtime owners identified in T1.
- focused tests.

### Expected documentation/state

- checkpoint
- P5 walkthrough
- P5 handoff

### Unexpected-touch rule

STOP AND CONSULT before changing the public StorageRepresentation signatures, data identity model, type-system equality laws, or artifact schemas.

## 12. Implementer decision authority

### 12.1 FIXED

- logical/physical separation;
- scoped cell capability;
- no per-access descriptor materialization;
- initialize-before-readable;
- data immutable logical semantics;
- Eq/Hash logical semantics;
- one runtime representation gateway;
- no public physical offsets;
- no ambient receiver side table.

### 12.2 MECHANICALLY FLEXIBLE

- registry struct/module location;
- compact runtime ID type;
- exact storage locator enum fields;
- control-phase names;
- eager vs lazy-once representation descriptor materialization;
- whether logical field gateway is in \`dispatch.rs\` or \`attribute.rs\`;
- private raw helper names.

### 12.3 VERIFY-FIRST

| Assumption | Verify | If false |
|---|---|---|
| field \`AttributeStorageId\` distinguishes instance/static semantics sufficiently | semantic attribute analysis/field signatures | adapt locator mapping; STOP if public target meaning changes |
| represented mutable fields can be seeded uninitialized without breaking constructor lifecycle | class allocation/field lifecycle | use a representation-specific initialization bitmap/sentinel; do not guess |
| all data source-visible reads can be funneled through a logical component helper | bytecode + patterns + Eq/Hash | reroute consumers; STOP if an intrinsic immutable raw layout contract forbids it |
| Eq/Hash for data ultimately consume component values through identifiable helpers | semantic derived conformance + VM | centralize there; do not duplicate representation reads |
| runtime witness helper can invoke initialize/read/write with exact evidence | existing attribute protocol witness runtime | reuse; STOP if proof architecture must change |
| ProductStorage can hold arbitrary physical \`Value\` representation compatible with GC | \`product.rs\`, tracing | extend slot repr mechanically; STOP if non-Value native layout is required |
| current scoped representation excludes aggregate multi-field packing | spec/checkpoint | keep non-goal |

## 13. Global STOP / CONSULT triggers

Stop if:

1. physical representation requires changing logical field/component type identity;
2. \`StorageCell\` cannot be made activation-scoped without a public lifetime model;
3. representation callbacks require a second VM execution kernel;
4. data representation requires persistent mutable identity to satisfy \`read\`;
5. Eq/Hash can only be made correct by comparing physical \`P\`;
6. a global receiver-keyed state table becomes necessary;
7. generic \`Physical\` cannot be obtained from checked evidence without runtime type guessing;
8. aggregate/multi-slot layout is required to pass scoped examples;
9. representation must alter public reflection identity before P7;
10. the same semantic failure persists after one serious correction;
11. an invariant above must be weakened;
12. artifact changes become necessary merely to make source execution work.

## 14. Debugging budget

Mechanical: up to three coherent correction cycles.

Semantic: record Observed/Hypothesis/Evidence/Prediction/Test, then one serious correction. Persisting failure => consult.

Architectural: zero speculative fixes.

Nested control-flow bugs involving raise/yield/non-local exit are semantic for this plan, not "just plumbing".

## 15. Testing surface analysis

| Coverage ID | Dimension | Invariant(s) | Required case |
|---|---|---|---|
| CV-01 | class init | INV-04/05 | logical constructor T initializes physical P once |
| CV-02 | class read | INV-06/08/10 | read uses cell and returns T |
| CV-03 | class write | INV-07/08 | second logical assignment invokes write |
| CV-04 | init failure | INV-05 | thrown initialize leaves unreadable/unpublished slot |
| CV-05 | read failure | INV-06/09 | thrown read unwinds and invalidates cell |
| CV-06 | stale cell | INV-09 | escaped cell fails after activation |
| CV-07 | wrong P store | INV-10 | cell rejects incompatible physical value |
| CV-08 | static storage | INV-01/06/07 | legal represented static field if target category permits |
| CV-09 | data init | INV-11/20 | each represented component initializes in canonical order |
| CV-10 | data read | INV-06/12 | logical component read returns T; cell.store rejected |
| CV-11 | data decomposition | INV-13 | tuple/record/pattern decomposition sees T |
| CV-12 | equality | INV-14 | equal logical T with different acceptable physical form compares equal where Rep permits |
| CV-13 | hash | INV-15 | equal logical values hash equivalently |
| CV-14 | mixed components | INV-01/13 | represented + unrepresented data components preserve order/names |
| CV-15 | generic data | INV-01/10 | generic component representation resolves P correctly |
| CV-16 | inheritance | INV-01/03 | represented base field works on subclass receiver |
| CV-17 | GC physical reference | INV-16 | reference stored only in P remains alive; replacement releases old ref when legal |
| CV-18 | representation root | INV-16/17 | materialized representation value/witness survives GC |
| CV-19 | fast unrepresented | INV-18 | ordinary field/data read remains direct path |
| CV-20 | reflection type | INV-01/02 | existing reflection reports T, not P/offset |
| CV-21 | double representation negative | INV-03 | existing transaction rejection remains |
| CV-22 | data write negative | INV-11/12 | no source/data cell mutation after construction |

## 16. Verification execution budget

### BUILD MODE

Use \`cargo check -p telos-core\` for cross-cutting control-signature changes and one exact test at a time.

### STABILIZE MODE

Run representation-focused class/data tests and directly affected data Eq/Hash/decomposition tests.

### CERTIFY MODE

P5 may run \`cargo test -p telos-core --test core <attribute/data filters>\`; full workspace/artifact certification is P7.

### Verification ladder

\`\`\`text
T0 — exact StorageCell/representation unit or integration test
T1 — representation feature tests
T2 — data/class owning filters
T3 — Eq/Hash/pattern/GC integration
T4 — telos-core focused broader gate if needed
T5 — deferred to P7
\`\`\`

### Explicitly deferred during BUILD

\`\`\`text
cargo test --workspace
artifact round-trip tests
semantic artifact import tests
reflection provenance tests
full Universe corpus
performance benchmark suite
\`\`\`

## 17. Baseline / unrelated failure policy

Use A/B/C/D classification. P5 owns failures caused by changing field/data observation and GC. It does not own pre-existing dynamic, artifact or broad Universe failures unless a focused representation case proves causality.

# 18. Tasks

## T1 — Audit every logical storage observation path and pin representation target scope

### Purpose

Prevent partial representation implementation from leaking raw \`P\`.

### Preconditions

- P3 complete/focused-tested.

### Consumes

- bytecode field/data operations;
- semantic data Eq/Hash derivation;
- pattern/decomposition lowering;
- reflection field/component readers;
- target-view/storage IDs.

### Produces

A checkpoint ledger listing every logical read/write/init path and whether it currently reads raw storage.

### Files and symbols

Read \`bytecode.rs\`, \`vm/dispatch.rs\`, \`vm/data.rs\`, pattern/match data access, derived Eq/Hash execution, reflection primitives, \`AttributeStorageId\` definitions.

### Required implementation shape

Record a table:

\`\`\`text
logical operation | current raw owner | represented gateway after P5 | test
\`\`\`

Also classify supported storage targets:

- instance field/stored-property backing;
- static field if semantic target already permits it;
- data component;
- anything else = explicit non-goal/illegal target.

### Forbidden approaches

No production representation code until this census is complete. Do not assume \`GetDataComponent\` is the only data read.

### Tests to run now

None beyond a focused existing data Eq/Hash/decomposition control if needed to locate behavior.

### Acceptance

Every source-visible storage observation has an identified future logical gateway.

### Checkpoint update

Record census and target scope.

---

## T2 — Install runtime representation plans and physical layout metadata

### Purpose

Turn lowering specs into stable runtime plans without changing reads yet.

### Preconditions

- T1 census complete.

### Consumes

- \`ModuleLoweringSemantics.attribute_representations\`;
- class/data layout identities;
- protocol witness materialization.

### Produces

- runtime representation registry;
- storage→representation mapping;
- class/data layout compact representation IDs;
- once-only materialization/rooting.

### Files and symbols

Modify likely \`vm/attribute.rs\`, \`vm/mod.rs\`, \`modules/materialize.rs\`, class/data layout structs, trace roots.

### Required implementation shape

Registration occurs while materializing/defining the owning declaration. Validate:

- storage identity belongs to owner;
- field/component physical slot exists;
- no duplicate plan;
- logical type agrees with semantic signature;
- Physical associated type and witness recipes are closed/materializable.

Do not yet remove \`AttributeRepresentationLoweringUnimplemented\`; create lower-level/unit tests if production source cannot reach the path while the guard remains.

### Forbidden approaches

- storing raw \`Value\` in an untraced Rust map;
- keying by field name alone;
- copying representation plans into every method/accessor.

### Tests to run now

Focused runtime-registry unit tests + \`cargo check -p telos-core\`.

### Acceptance

A representation plan can be materialized exactly once and survives GC rooting, while ordinary source compilation remains guarded.

### Checkpoint update

Record registry/ID ownership.

---

## T3 — Implement scoped \`StorageCell<P>\` raw capability

### Purpose

Create the only sanctioned physical load/store authority.

### Preconditions

- runtime plan exposes exact physical type and storage locator.

### Consumes

- representation runtime ID;
- raw instance/static/data storage helpers;
- VM control/frame generation infrastructure.

### Produces

- \`StorageCellObject\` native payload;
- activation token registry/validation;
- \`StorageCell.load\`;
- \`StorageCell.store\`;
- stale/wrong-type/access-mode failures;
- GC tracing.

### Files and symbols

Modify \`primitive/attribute_capability.rs\`, heap object enum/payload/trace as needed, \`vm/attribute.rs\`, control/runtime state.

### Required implementation shape

A cell must not be authorized merely because its receiver/slot still exists. Validation requires the exact live representation activation. End the activation on every control exit path.

Use a generation/token model analogous to frame/control capabilities. A cell may be heap allocated; its authority is still revocable by token lifetime.

### Forbidden approaches

- public receiver/offset accessors;
- global "current representation cell" singleton;
- thread-local ambient authority;
- no-op stale checks;
- using logical GetField/GetDataComponent from cell.load.

### Tests to run now

CV-06, CV-07 and a live load/store unit test.

### Acceptance

Live cells work only in the issuing activation; escaped cells fail deterministically.

### Checkpoint update

Record capability lifetime invariant.

---

## T4 — Implement represented class/static initialization, reads and writes

### Purpose

Route ordinary field bytecodes through the logical representation gateway.

### Preconditions

- T3 raw cell capability stable.

### Consumes

- represented slot map;
- uninitialized sentinel/lifecycle;
- representation initialize/read/write witnesses;
- VM control stack.

### Produces

- asynchronous representation controls for field initialize/read/write;
- direct fast path for unrepresented slots;
- subclass/static locator support where legal.

### Files and symbols

Modify \`vm/dispatch.rs\`, \`vm/control.rs\`, \`vm/attribute.rs\`, class allocation/layout seeding.

### Required implementation shape

Represented slots are seeded uninitialized even when ordinary mutable-field defaults would otherwise use a normal value, unless compiler lowering supplies a canonical initializer first.

Control phases should retain only continuation-critical values:

\`\`\`text
FieldRepresentationInitialize {
  receiver/locator,
  representation,
  expected P,
  assignment destination semantics
}

FieldRepresentationRead {
  cell activation,
  expected T,
  destination
}

FieldRepresentationWrite {
  cell activation,
  expected Unit,
  assignment result semantics
}
\`\`\`

Names may differ.

Ensure all abrupt exits invalidate the cell activation.

### Forbidden approaches

- synchronous \`run_until\` from bytecode handler if ordinary call control already supports nested frame entry;
- treating initialize and write as the same operation;
- writing logical T into the physical slot before initialize returns.

### Tests to run now

CV-01..CV-08, CV-16.

### Acceptance

Represented class storage behaves logically through source code, including failure/unwind cases and subclass receivers.

### Checkpoint update

Record class storage path complete.

---

## T5 — Implement represented data construction

### Purpose

Produce physical component storage while keeping logical constructor semantics.

### Preconditions

- representation runtime and callback controls work.

### Consumes

- \`DataConstructionLoweringSpec\`;
- \`DataComponentId\`→specialization slot mapping;
- constructor-evaluated logical arguments.

### Produces

A staged data-build control that initializes represented components and allocates \`ProductStorage\` only after all conversions succeed.

### Files and symbols

Modify \`vm/data.rs\`, \`vm/dispatch.rs\` ConstructData case, control state, data runtime descriptors.

### Required implementation shape

Preserve:

- constructor argument evaluation order from the compiler;
- canonical component identity/order during representation conversion;
- exact specialization slot mapping;
- no partially allocated/published DataObject on failure.

The control roots all logical/physical intermediate values across nested calls and GC.

### Forbidden approaches

- constructing DataObject first then mutating components through identity;
- calling \`write\` after construction;
- keying generic components by raw ordinal without \`DataComponentId\` validation.

### Tests to run now

CV-09, CV-14, CV-15 plus initialization failure.

### Acceptance

Data construction stores physical \`P\` and remains all-or-nothing.

### Checkpoint update

Record data construction path complete.

---

## T6 — Implement logical data reads and decomposition funnel

### Purpose

Ensure all source-visible component observation executes \`Rep.read\`.

### Preconditions

- represented DataObject can exist.

### Consumes

- T1 observation census;
- data descriptor component identity/slot mapping;
- load-only StorageCell.

### Produces

A representation-aware logical component read operation and migrated consumers.

### Files and symbols

Modify \`vm/data.rs\`, bytecode dispatch, pattern/match/decomposition helpers and any data accessor primitives identified in T1.

### Required implementation shape

Keep a raw physical slot helper private. Source-visible \`GetDataComponent\` becomes activation-capable if necessary. Any helper that must remain synchronous may only be used for unrepresented/raw-internal operations and must assert its contract.

Data \`read\` receives a \`StorageCell\` whose store operation is rejected.

### Forbidden approaches

- returning physical P through \`GetDataComponent\`;
- bypassing \`read\` in pattern matching;
- duplicating representation callback logic in each consumer.

### Tests to run now

CV-10, CV-11, CV-14 and data-read failure.

### Acceptance

Every T1 source-visible component observation returns logical T.

### Checkpoint update

Record logical observation funnel.

---

## T7 — Route Eq, Hash and membership/reflection-visible logical operations through T

### Purpose

Close the semantic-law consequences of physical representation.

### Preconditions

- logical class/data reads work.

### Consumes

- T1 census;
- derived Eq/Hash implementation;
- data/component reflection type/value paths.

### Produces

- logical Eq;
- logical Hash;
- no physical P in ordinary type/value reflection;
- membership/decomposition consistency.

### Files and symbols

Modify only the canonical Eq/Hash/component observation owners identified in T1. Prefer reuse of the logical component gateway rather than representation-specific branches.

### Required implementation shape

If Eq/Hash already call a component abstraction, make that abstraction logical. Do not add:

\`\`\`rust
if represented { ... }
\`\`\`

to every derived operation.

Reflection type descriptors continue to originate from semantic field/component type T. If a reflection primitive reads a value, it uses the logical gateway.

### Tests to run now

CV-12, CV-13, CV-20 plus ordinary unrepresented Eq/Hash controls.

### Acceptance

Physical representation is semantically invisible to equality, hashing and ordinary reflection.

### Local STOP / CONSULT triggers

If correct Eq/Hash would require making \`Rep.read\` pure/const when the public protocol does not require that, consult: repeated logical observation with effectful read has law implications that must be explicit.

### Checkpoint update

Record Eq/Hash law closure.

---

## T8 — GC and lifecycle hardening

### Purpose

Prove physical references and transient capabilities have correct lifetime.

### Preconditions

- all source paths operational.

### Consumes

- runtime registry roots;
- instance/static/product tracing;
- cell payload tracing;
- control cleanup.

### Produces

GC regressions for CV-17/18 and stale cells across normal/abrupt completion.

### Required implementation shape

Trace the actual physical stored Value as ordinary storage already does. Trace representation static values from the registry. A live cell traces whatever receiver/value references are needed to finish its activation; after activation ends, authority is invalid even if the object remains alive.

### Tests to run now

Focused GC tests only.

### Acceptance

No premature collection, leaked permanent authority, or hidden root survives beyond intended ownership.

### Checkpoint update

Record GC gate.

---

## T9 — Remove representation blocker and stabilize Milestone D

### Purpose

Open source publication only after the complete logical/physical path is proven.

### Preconditions

- CV-01..22 pass for supported targets.

### Consumes

- \`checked_attribute_plan\`;
- target legality;
- representation runtime mapping.

### Produces

Removal/narrowing of \`AttributeRepresentationLoweringUnimplemented\`, focused integration gate, walkthrough and handoff.

### Required implementation shape

If some representation target category remains intentionally unsupported, narrow the guard to that exact category and document the owner/reason. Do not delete all protection indiscriminately.

### Tests to run now

Focused representation matrix + directly affected class/data/Eq/Hash/GC tests + \`cargo check -p telos-core\`.

### Acceptance

Milestone D source-runtime checklist is true.

## 19. Verification gates

### G1 — StorageCell capability

CV-06/07 + live cell control.

### G2 — Class storage

CV-01..08 and CV-16.

### G3 — Data representation

CV-09..11, CV-14/15/22.

### G4 — Logical laws

CV-12/13/20/21.

### G5 — GC/lifetime

CV-17/18/19.

### G6 — P5 integration

All focused representation tests and affected data/class tests pass; compiler guard is appropriately retired.

## 20. Final focused acceptance

Map every CV ID to a named test in the walkthrough. P5 may be marked \`IMPLEMENTED / FOCUSED_TESTED\` only if all supported-target obligations pass. Artifact round-trip remains explicitly unverified until P7.

## 21. Performance/resource evidence

Required structural evidence:

- unrepresented fields/components do not materialize representation metadata or cells;
- represented access performs O(1) representation lookup by compact ID/slot mapping;
- static representation values/witnesses materialize once;
- no receiver-keyed global hash lookup is used for hidden physical state.

Optional microbenchmarking is not required.

## 22. Checkpoint bookkeeping

At start: mark P5 active after P3.

During: record representation registry, cell lifetime, class/data gateway completion, any target category restriction.

At completion: record focused tests, remaining P7 artifact/reflection barriers and exact next action.

## 23. Walkthrough deliverable

Create:

\`\`\`text
docs/implementation/ATTR001-attributes/ATTR001.C1.P5-walkthrough.md
\`\`\`

Include logical/physical dataflow diagrams, raw-vs-logical helper map, control phases, GC/rooting and tests actually run.

## 24. Handoff deliverable

Create:

\`\`\`text
docs/implementation/ATTR001-attributes/ATTR001.C1.P5-handoff.md
\`\`\`

P7 must inherit these stable facts:

- runtime representation plans are canonical executable products;
- physical P is intentionally not public reflection identity;
- artifact reconstruction must restore pending plans/mappings, not serialize live cells/activations;
- source behavior is the oracle for artifact equivalence.

## 25. Completion truth table

\`\`\`text
representation lowering product exists       already true before P5
StorageCell implemented                      P5 task
class/data source execution                   P5 task
Eq/Hash logical laws                          P5 task
artifact representation round trip            P7
public provenance reflection                  P7
workspace/release certification               P7
\`\`\`

Do not call P5 release-complete.

## 26. Plan self-review

Confirm:

- every physical access is either raw-capability-only or logical-gateway;
- cells are revocable/scoped;
- data remains logically immutable;
- Eq/Hash observe T;
- generic Physical comes from evidence;
- GC roots are explicit;
- unrepresented fast path remains;
- no artifact/public-reflection scope leaked into P5;
- guard removal is acceptance-driven.
