# Implementation Plan: Complete P1–P5 (Handoff 8 — Repository-Reconciled)

**Date:** 2026-10-31  
**Repository:** `telos-lang/telos`  
**Branch audited:** `main`  
**Latest `main` revision observed during this audit:** `e3bbd32943f1cc7854dfdd199f9f234ad051b76b`  
**Status:** execution plan / handoff; does **not** assert completion of any unverified phase.  
**Authority:** ratified `docs/specs/` and TDR-0095–TDR-0103 → active P1–P5 plans → `implementation-state.md` verified evidence → this handoff → superseded/historical handoffs and failure logs.

> **Important baseline rule:** the SHA above is an audit point, not a permanent clean baseline. At implementation start, capture `BASE_HEAD=$(git rev-parse HEAD)` and use that exact revision for later clean-worktree classification. Do not hard-code the older Handoff-7 baseline `e888e0fd9`; `main` is already five commits ahead of that point.

This plan preserves the structure and intent of **Handoff 7** while reconciling it with the current repository. It deliberately distinguishes:

- work already landed and therefore requiring only **audit/verification**;
- work still present in the live tree and requiring implementation;
- historical failure clusters already fixed and therefore **not** work items;
- owner decisions that remain true architecture gates;
- dependencies that were inverted or implicit in Handoff 7.

---

# 0. Repository Reconciliation: What Changed Since Handoff 7

## 0.1 Current implementation facts that change the plan

| Area | Current repository state | Consequence for this handoff |
|---|---|---|
| Clean baseline | Handoff 7 names `e888e0fd9`; current `main` observed at `e3bbd329...` | Never use `e888e0fd9` as the final regression baseline. Capture `BASE_HEAD` at implementation start. |
| P2 Item A / T5 value codec | **Landed.** Type graph V3 carries paired static values; metadata schema 16 includes `StaticArgumentRef::Value` and `TypeNode::Exact`; runtime `RuntimeStaticArgument::Value` exists | Do not reimplement Item A. Step 1 audits its consumers and completes the semantic cutover. |
| Metadata schema | `TYPE_METADATA_SCHEMA_VERSION = 16`; `MIN_SUPPORTED_TYPE_METADATA_SCHEMA_VERSION = 1` | Legacy-node deletion requires an explicit new schema/compatibility decision; OD-4 is still real. |
| Legacy static terms | `TypeData::{ConstInt, StaticData, StaticDomainForm}`, `StaticDomainData`, `KindData::StaticDomain`, `StaticDomainRef`, `TypeNode::{ConstInt, StaticData}`, `KindNode::StaticDomain` still exist | P2 T2/T3 cleanup remains open. |
| Value generic substitution | `GenericInstantiation::bind_value`, `TypeSubstitution.value_bindings`, and parameter-term → `StaticArgument::Value` substitution exist | Handoff 7 §1.1/§1.2 is substantially stale; make it audit-only and fix only remaining legacy consumers. |
| Value argument fitting/presentation | `types/fits.rs::value_fits` exists; `api_surface` renders values via `format_value` | Do not redo these patches. |
| Package-chain coverage | Single-package nested static `data` source-free loading already exists; cross-package static data and cross-package value-argument tests exist | Step 0 adds only the missing **single-package value-argument** test; it does not invent the first source-free data test. |
| Cross-package static bindings | Still fails because consumer publication references provider-owned callable analysis through a consumer-local binding row | Item B / OD-1 remains open and is a general imported-static-binding problem, not a `data` problem. |
| Pack static values | Current `StaticValueData` has `Pack(StaticPackId)` with O(1) slice backing; it has **no** `TypePack` variant | Handoff 7 Step 2 and active P1 T9 need reconciliation before adding a second durable pack representation. |
| Pack iteration failure | `iterative_static_type_pack_*` is now past its old parser failure and fails with `StaticValueStoreError::PackRepresentationAsType` | Step 2 should target this exact representation boundary. |
| P1 pack binder forwarding | The §4.2 `TypeArgumentKindMismatch` forwarding bug was fixed in `TypeStore::apply_kind`; selected targeted tests improved with no new failures | Do not reopen this as a Step 3 implementation item. Retain regression coverage. |
| Recursive-evaluation parse cluster | The old §4.3 fixture parse failure was fixed | Remove it from the bug-fix backlog unless it regresses. |
| P1 T3 builtin identity | `TypingBuiltins` exists, but `TypingBuiltins::from_catalog` still reconstructs Universe module paths/names; `UniverseKey` lacks `Type`, `Kind`, `Any`, `Never`, `Dynamic` | Canonical catalog/key association remains real work. |
| P1 phase 3 | `KindData::Bound`, metadata `KindNode::Bound`, `TypeData::BoundType`, and `elaborate_telescope_reference` groundwork exist | T11–T13 are **completion** tasks, not “add the variants from zero”. |
| Kind runtime/static bridge | No live `kind_to_value` / `value_to_kind` implementation found | Still required before phase-3 completion/P4. |
| P3 | AST/parser and canonical signature publication exist; body checking, interface/linking, runtime behavior classes, `CallFunction`, native/reflection closure remain open | Handoff 7 Step 5 remains broadly correct. |
| P4 | No live `ValueTag::TypeForm`, `TypeInternTable`, or `LoadTypeConst` implementation found | P4 remains implementation work after prerequisite closure. |
| P5 | P5.1 migration work exists and Universe boots; general `TypeTestPlan`/`TypeTestValue` kernel is not implemented | Finish P5.1 leftovers, then P5.2–P5.15. |
| Floor census | Census is 282 and passes in recorded evidence, but 15 rows are explicitly unratified | OD-6 remains an architectural/documentation gate. |
| Data materialization | Source-free nested static data already works; one live `MetadataPoolId(u32::MAX)` fallback remains in `semantic_lowering.rs` plus a test-only sentinel | Do not claim all `StaticValueData::Data` materialization is missing. Remove the remaining source-only sentinel path deliberately. |

## 0.2 Superseded guidance that must not be followed mechanically

`docs/implementation-spec/type-system-and-callables/plans/P2-HANDOFF.md` is explicitly marked **SUPERSEDED**. Handoff 7 copied several tasks from it after those tasks had already landed. The following are now **audit checks**, not implementation instructions:

- `StaticArgument::Value(value) => instantiation.bind_value(...)` in semantic call specialization;
- the equivalent runtime/compiler `bind_value(...)`;
- `TypeSubstitution.value_bindings`;
- parameter-term substitution into `StaticArgument::Value`;
- `value_fits`;
- API rendering through `format_value`;
- Item A type-graph value codec and metadata `Exact`/value codec.

If a current grep finds a stale `Value(_) => KindId::TYPE` or a `DynamicType | Value(_)` arm, classify it before editing:

1. **correct leaf behavior** — e.g. a dependency walk where a value has no nested type parameter;
2. **legacy static-domain path scheduled for deletion** — delete with the path rather than “fixing” it;
3. **real classifier bug** — use `value_classifier` / `argument_fits`;
4. **artifact/value graph bug** — preserve value identity and relocate through the paired graph.

---

# 1. Execution Discipline & Operating Rules

## 1.1 Two-phase execution remains correct

1. **Phase 1 — implementation and focused verification**
   - Complete coding slices in dependency order.
   - After each coherent slice:
     ```zsh
     RUSTFLAGS='' cargo check -j 2 --workspace --all-targets
     ```
   - Run only the focused tests required to establish that slice's invariant. One or two targeted Cargo invocations per sprint is still the right operating mode.
   - Do **not** chase unrelated pre-existing failures during Phase 1. Record them by exact test identity and baseline revision.

2. **Phase 2 — bug-fix classification and certification**
   - Regenerate a fresh Universe artifact.
   - Compare failures against the clean worktree at **captured `BASE_HEAD`**, not a historical hard-coded SHA.
   - Fix implementation-caused regressions.
   - Run complete gates only after the dependency graph is closed.

## 1.2 Capture a real implementation baseline before editing

At the beginning of the implementation session:

```zsh
BASE_HEAD=$(git rev-parse HEAD)
git status --short
git diff -- '*.rs' packages Cargo.lock > /tmp/telos-p1-p5-start.diff
shasum -a 256 /tmp/telos-p1-p5-start.diff
```

Record `BASE_HEAD` and the diff hash in `implementation-state.md` §10.

The clean comparison worktree in Phase 2 must be created from **that exact `BASE_HEAD`**.

## 1.3 Process and disk constraints

- One Cargo process at a time.
- Use:
  ```zsh
  -j 2
  RUST_TEST_THREADS=2
  RUSTFLAGS=''
  ```
- Before tests:
  ```zsh
  ps -axo pid,etime,command | grep 'target/debug/deps/'
  ```
- Kill orphaned test binaries before starting a new run.
- Reuse the existing `target/` because of disk pressure.
- If a clean worktree shares that target directory, run it **serially** with:
  ```zsh
  CARGO_INCREMENTAL=0
  ```
  and never run the dirty and clean worktrees concurrently.
- Never run repository-wide `cargo fmt`.

## 1.4 Shared dirty-worktree safety

Before editing any known high-conflict file, inspect its current diff:

```zsh
git diff -- telos-semantic/src/static_eval/machine.rs
git diff -- telos-semantic/src/types/annotation.rs
git diff -- telos-semantic/src/declarations.rs
git diff -- telos-modules/src/interface.rs
git diff -- telos-core/src/modules/semantic_lowering.rs
```

Rules:

- preserve unrelated uncommitted edits;
- never replace a whole high-conflict file from another revision;
- if the implementation depends on a concurrently edited function, isolate the new logic behind a small helper/module first;
- never weaken a validator, assertion, conservative phase-evidence fallback, or artifact referential-integrity rule merely to get a green test;
- log every real positive and negative gate in `implementation-state.md` §10.

## 1.5 Evidence discipline

Every task completion entry must state:

- repository revision / diff hash;
- exact commands;
- exact selected test names or filters;
- pass/fail counts;
- whether Universe was rebuilt;
- whether source-free artifacts were exercised;
- whether the result came from a dirty tree or clean baseline.

Do not combine historical failure counts from different tree states.

---

# 2. Owner Decision Gates

> **Rule:** independent work may continue, but do not land a slice whose representation or semantics depend on an unresolved owner gate.

| Gate | Decision | Current evidence | Recommended resolution |
|---|---|---|---|
| **OD-1 — imported static bindings** | Consumer-owned row vs cross-artifact provider reference | Consumer `ModuleStaticBindingIndex` currently retains provider `source_body`; consumer export cannot find that body in consumer `callable_analyses`; validator requires same-world row integrity | **Choose ownership separation:** consumer binding index contains consumer-owned rows only; imported visible aliases use an explicit validated route to the provider artifact/binding. If wire support is absent, add an external-reference/import-route record rather than cloning provider callable analysis. |
| **OD-2 — type-pack iteration representation** | Add durable `StaticValueData::TypePack(TypeId)` vs adapt existing pack/type-pack representations | Existing `StaticValueData::Pack(StaticPackId)` already owns first-class Pack values; type-pack `TypeId`s are intentionally rejected by `StaticValueData::Type` with `PackRepresentationAsType` | **Prefer an evaluator/view adapter first:** `StaticPackView::Values(StaticPackId) | Types(TypeId)` and a cursor/item representation that does not intern each type as a new static value. Add a durable `TypePack` value node only if a source-visible/static-value identity actually requires persistence. If this differs from active P1 T9 wording, amend P1 before landing. |
| **OD-3 — `domain_facade`** | When to remove facade machinery | P1 T10 is partial; canonical identity stopgap exists; pack/row migration remains open | Keep the flag/bridge only until T10 has migrated the last canonical facade; delete `domain_facade` and `intrinsic_static_facade_kind` together with the last consumer. No path-prefix privilege checks. |
| **OD-4 — metadata minimum schema** | Whether removal of legacy metadata nodes raises the floor | Current metadata writes v16 but claims support from v1 and still carries legacy enum variants | If the removal landing deletes the only decoders for old variants, raise `MIN_SUPPORTED_TYPE_METADATA_SCHEMA_VERSION` to the **new removal schema version** chosen at landing. If an explicit migration decoder remains, keep the lower floor only for versions that are actually decoded and tested. |
| **OD-5a — aggregate evidence** | Uniform `Assumed` vs `Established` | Recorded failures show both directions; unresolved-name provenance can be lost | Do **not** choose one global status. Use the evidence lattice: fully proven closed empty/known aggregate may be `Established`; assumed child weakens to `Assumed`; unknown child preserves `Unknown(reason)`; invalid cause remains invalid/suppressed only under the normative rule. |
| **OD-5b — imported binding target** | Provider `Declaration` vs local `Binding` | Test names and assertions disagree | Preserve **both**: local import binding for lexical/source identity and provider declaration for canonical semantic identity. Navigation APIs choose intentionally; semantic/artifact ownership uses provider identity. |
| **OD-6 — P4/P5 closure / `.is` / natives** | Four residual spec classifications, explicit `.is`, 15 unratified rows | P4/P5 core implementations remain absent; census currently passes only with 15 explicitly unratified bindings | Apply the classifications below; explicit `.is(...)` is ordinary method lookup, never compiler membership lowering; ratify the 15 floor additions with the proper decision/census record or remove them. |

## 2.1 OD-6: recommended classification of the four P4/P5 consultation items

1. **P4 semantic closure for `.type`, `exact(v)`, type values, `shape`, `display`, `Unit`:**
   - mostly **plan/implementation obligation**;
   - do not reopen settled language semantics unless the implementation finds a concrete contradiction;
   - record any truly missing semantic rule as a narrow spec amendment before ABI work.

2. **`ValueTag::TypeForm` and intern tables:**
   - primarily a **VM/internal representation specification gap + implementation obligation**;
   - `vm/values-and-objects.md` must state the representation invariants that serialized/runtime code relies on;
   - exact tag numbers are assigned/verified against landing HEAD, not assumed from an old plan.

3. **`LoadTypeConst`, `TypeTestPlan`, `TypeTestValue`:**
   - **VM bytecode specification gaps** and therefore blockers for their executable landings;
   - specify stack effects, constant/pool ownership, validation, malformed-artifact behavior, source-location behavior, and portability before adding opcodes.

4. **Diagnostic catalog rows:**
   - the condition under which an error exists is a **semantic spec concern**;
   - assigning IDs, mappings, catalog text, snapshots and plumbing is **catalog/implementation work**;
   - do not block unrelated implementation on naming when semantics are already settled, but do not ship a new user-facing diagnostic without its canonical registry row.

## 2.2 Explicit `x.is(Y)` rule

TDR-0103 makes the **infix type-test operator** compiler-owned. That does not require every source method spelled `is` to become illegal.

Recommended rule:

- `x is Y` / `x is not Y` → compiler-owned membership semantics;
- `x.is(Y)` → ordinary selector/method lookup;
- canonical `Object.is` / `Object.is!` runtime membership methods do not exist;
- if no user/library method named `is(_)` exists, normal message/lookup diagnostics apply;
- reflection must not expose a synthetic membership `Method`;
- user-defined `.is(...)` can never affect the operator, catch matching, pattern matching, or `is in`.

Add an explicit regression proving the two syntaxes are semantically distinct.

---

# 3. Phase 1: Implementation Plan (`cargo check`-Driven)

## 3.0 Corrected dependency graph

Handoff 7 incorrectly placed **final P2 static-domain deletion before P1 T9/T10**, although P2 itself lists P1 T9–T10 as a hard dependency for retiring the pack/row facade domains.

Use this corrected graph:

```mermaid
flowchart TD
    S0["Step 0: Add single-package value-argument source-free test"]
    S1A["Step 1A: P2 value cutover + nested-data semantic migration (no final facade-domain deletion yet)"]
    S2["Step 2: P1 T9 pack iteration / representation (OD-2)"]
    S3A["Step 3A: P1 T3 + T10 + remaining phase-1 cleanup"]
    S3B["Step 3B: P2 T4 residuals + final legacy static-domain deletion/schema cut"]
    S3C["Step 3C: P1 T11–T13 telescopes/kind values"]
    S4["Step 4: Imported static publication (OD-1)"]
    S5["Step 5: P3.2–P3.7 module functions"]
    S6["Step 6: P4 runtime type values"]
    S7["Step 7: P5 kernel"]
    S8["Step 8: P2 phase-7 const"]
    G["Phase 2: classification + full certification"]

    S0 --> S1A
    S1A --> S2
    S2 --> S3A
    S3A --> S3B
    S3B --> S3C

    S1A --> S4

    S0 --> S5

    S3C --> S6
    S3B --> S6
    S4 --> S6

    S6 --> S7
    S5 --> S8
    S7 --> S8

    S4 --> G
    S8 --> G
```

### Parallelism rule

P3.2/P3.3 semantic/interface work is architecturally independent of P1/P2 phase-2b and may proceed in parallel **if file ownership permits**. The numbered Step 5 is retained to preserve the Handoff-7 shape; it is not a claim that P3 must sit idle until Step 4.

---

## Step 0: Immediate Package-Chain Test Adjustment

### Goal

Separate the P2 T5 value-argument codec proof from the unrelated cross-package imported-static-binding failure.

### Current state

Already present:

- `nested_static_data_survives_source_free_package_loading`;
- `imported_static_data_survives_source_free_package_chain`;
- `value_type_argument_survives_source_free_package_chain`.

Missing:

- a **single-package** source-free value-argument test that does not traverse imported module-static bindings.

### Required change

Add:

```text
value_type_argument_survives_source_free_package_loading
```

Topology:

```telos
const corner: Vector<Int, 3> = [3, 5, 7]
System.print(corner)
```

Test requirements:

1. build one package;
2. persist `.telosc`;
3. delete package source;
4. load from artifact;
5. execute in a source-free VM;
6. assert:
   ```text
   [3, 5, 7]
   ```
7. require strict Universe-artifact validation;
8. fail if the type graph's paired value graph is absent/corrupt.

Keep the cross-package test unchanged as Step 4's regression.

### Verification

```zsh
TELOS_TEST_FULL_TELOSC_PATH=<fresh-universe.telosc> \
RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-core --test core -- \
  package_chain::value_type_argument_survives_source_free_package_loading
```

### Exit condition

- single-package test passes;
- cross-package test is still allowed to fail with the Item-B error until Step 4;
- the result proves Item A's codec independently of imported binding publication.

---

## Step 1 (Items E + D): P2 Value Cutover and Nested `data` Migration — **Split into 1A and 1B**

Handoff 7 attempted to perform the entire deletion in one early step. That is unsafe because P1 T10 still owns the final pack/row facade retirement.

### Step 1A — Complete the live value cutover without deleting T10-owned facade support

#### 1.1 Audit already-landed value plumbing; do not reimplement it

Verify, rather than add:

- `GenericInstantiation::bind_value`;
- semantic call-specialization value binding;
- runtime/compiler value binding;
- `TypeSubstitution.value_bindings`;
- parameter-term → `StaticArgument::Value` substitution;
- `types/fits.rs::value_fits`;
- `api_surface` value formatting;
- metadata v16 `StaticArgumentRef::Value`;
- metadata `TypeNode::Exact`;
- type graph V3 paired value graph;
- frozen `TypeStore` preserving paired values;
- `RuntimeStaticArgument::Value`.

Use a targeted search and classify every residual suspicious arm:

```zsh
rg -n \
  'Value\(_\).*KindId::TYPE|DynamicType \| .*Value|Value\(_\).*bind_dynamic|NonExportableForm|type arguments are not decodable until P2 T5' \
  telos-semantic/src telos-core/src
```

Do not mechanically rewrite every match.

#### 1.2 Finish remaining `ConstInt` / `StaticData` producer and reader cutover

For each live producer:

- integer generic/static argument → `StaticArgument::Value(Int)`;
- exact singleton type → `TypeData::Exact(value)`;
- ordinary static `data` product/variant → `StaticValueData::{Data, Variant}`;
- generic application stores values in the paired store, not a fake type node.

For each live reader:

- use `int_argument_value` for integer value arguments;
- use `value_classifier` / `argument_fits` for classifier membership;
- do not use `kind_of(Value)` as though values themselves were type terms;
- eliminate any code that needs to synthesize `TypeData::ConstInt` merely to call an old API.

The tuple `Tuple::At<i>` projection must accept an integer **value argument** and reduce through the canonical index path. Keep the existing tuple-subscript regressions as the gate.

#### 1.3 Keep value binding in inference/substitution canonical

The fundamental machinery exists. Audit the remaining application/unification paths:

- inference `Applied` argument equality/unification;
- imported generic signatures;
- call specializations;
- associated member specialization;
- conformance identity;
- incremental fingerprints.

Required invariant:

```text
N: Int bound to static value 3
    =>
every occurrence of Parameter(N) in a static argument position
    =>
StaticArgument::Value(3)
```

Do not substitute a value into a proper-type position. `TypeMaterializationError::ValueAsType` remains correct when a caller incorrectly demands a type.

#### 1.4 Nested `data`: complete the owner-selected nominal associated representation

Owner decision already recorded in `implementation-state.md`:

> nested `data` inside class/data/trait ownership is an associated **nominal data declaration**, specialized by owner arguments; it is not `StaticDomainData::Associated`.

Required semantics:

- nested data contributes a nominal data type to the owner's associated namespace;
- owner type parameters specialize the associated data declaration;
- cases belong to that nominal data declaration;
- imported/re-exported associated data preserves provider declaration identity;
- type-member lookup sees the associated nominal declaration without registering a fake static-domain family;
- runtime use obeys the ordinary `data` type/value rules.

Migrate tests that currently assert the representation being removed (`KindData::StaticDomain`, `StaticDomainData::Associated`) to assert the normative nominal associated type and its cases.

Do **not** “fix” this by broadening `domain_facade` so every nested `data` becomes a static domain.

#### 1.5 Parser value-argument rules: audit current parser, then land only missing forms

The historical helper name `is_value_generic_argument_ahead` is not a reliable current-code anchor. Inspect the current generic-argument parser.

For phase 2b, generic arguments must admit the non-call forms already required by P2:

- literal static values;
- qualified static data/variant constructions where the grammar already has enough information;
- parenthesized static value forms where specified.

General call expressions such as `cells(...)` remain Step 8 / P2 T11 unless the active spec explicitly moved them earlier.

#### Step 1A focused gate

```zsh
RUSTFLAGS='' cargo check -j 2 --workspace --all-targets

RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-semantic --test semantic -- \
  semantic::foundations::type_members

RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-semantic --test semantic -- \
  semantic::integration::imported_resolution
```

Add focused filters for the nested-data tests actually changed.

### Step 1B — **deferred until Step 3A/T10**: final static-domain/static-term deletion and schema cut

Do not execute the full G4 absence gate yet. Step 1B resumes after P1 T10 has removed the final pack/row facade domains.

---

## Step 2 (Item C): P1 T9 Pack Iteration

### Precondition

OD-2 resolved and `machine.rs` diff inspected.

### Current representation that must be preserved

Current store already has:

```text
StaticValueData::Pack(StaticPackId)
StaticPackBacking
StaticPackData { backing, positional/labeled slice offsets }
```

This is the canonical first-class static `Pack` value and already supports O(1) slicing.

Type-level pack representations remain `TypeData::{TypePack, LabeledTypePack, CompleteTypePack, ...}` with `PackRepr` kinds. They are intentionally **not** accepted as `StaticValueData::Type`, hence the current `PackRepresentationAsType` failure.

### Required architectural correction

Do not automatically add another durable first-class Pack representation.

Preferred internal abstraction:

```rust
enum StaticPackView {
    Values(StaticPackId),
    Types(TypeId),
}
```

with a cursor that can yield either:

```rust
enum StaticIterationItem {
    Value(StaticValueRef),
    Type(TypeId),
}
```

or an equivalent canonical internal representation.

Requirements:

- `for t in Ts` over a type pack must not intern one `StaticValueData::Type` per element merely to iterate;
- ordinary value Packs continue to use `StaticPackId`;
- type-pack iteration retains exact type identity;
- slices/rest views are O(1);
- no pack-representation `TypeId` is passed through `StaticValueData::Type`;
- the evaluator's binding path must intentionally handle a type iteration item as a kinded/static type-level entity;
- `Unknown`, `Blocked`, `Dynamic`, cancellation and budget outcomes remain distinct.

### Durable representation decision

Only if a type-pack itself must be a persistable source-visible `StaticValueData` node should the implementation add:

```text
StaticValueData::TypePack(TypeId)
```

If that path is chosen:

- update P1 plan wording explicitly;
- define structural fingerprint and equality;
- add metadata/static-value graph codec;
- validate the referenced `TypeId` has the correct `PackRepr` kind/lane;
- bump schemas per AD-8;
- prove it does not duplicate ordinary `StaticValueData::Pack`.

If the adapter-only path is sufficient, **do not bump the static-value graph schema for T9**.

### Tests

At minimum:

- `iterative_static_type_pack_algorithm_uses_checked_mode_and_finite_arguments`;
- `iterative_static_type_pack_count_scales_with_entry_count`;
- zero per-element value-store growth across type-pack iteration;
- empty/singleton/multi-element pack;
- rest/slice iteration;
- positional and labeled lanes;
- type-pack binder forwarding regression retained;
- source-free metadata/artifact round trip only if T9 adds a durable wire representation.

### Focused gate

```zsh
RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-semantic --test semantic -- \
  iterative_static_type_pack
```

---

## Step 3 (Item F — Part 1): P1 Completion + P2 T4 Residuals + Final P2 Phase-2b Deletion

### 3.1 P1 T3 — canonical builtin identity: finish the part that is still missing

Already present or apparently landed:

- `TypingBuiltins` table;
- `TypeData::Any`;
- `TypeData::TypeForm`;
- spelling-independent `TypingBuiltins::classify` consumers in several paths;
- no live code search evidence of the old dedicated `TypeAnnotationExpr::{Never, Dynamic}` variants.

Still required:

1. add canonical `UniverseKey` entries and `UNIVERSE_BINDINGS` associations for:
   - `Type`;
   - `Kind`;
   - `Any`;
   - `Never`;
   - `Dynamic`;
2. change `TypingBuiltins::from_catalog` so it consumes:
   ```text
   UniverseSourceDeclarationCatalog::declaration_for(UniverseKey)
   ```
   or the current equivalent key→declaration API;
3. remove the local reconstruction:
   ```text
   typing_module(leaf)
   DeclarationId::new(module, name)
   ```
   as semantic identity authority;
4. make missing canonical keys a bootstrap/catalog error;
5. keep user homonyms ordinary lexical declarations;
6. use the same canonical association in semantic, runtime/native, tooling and prelude code.

Do not re-add AST work already landed.

### 3.2 P1 T10 — retire Pack/Row facade spellings and the remaining facade bridge

Precondition: capture current corpus outputs before migration.

Migrate Universe to the normative owners:

- `PositionalPack<T>::View`;
- `LabeledPack<T>::View`;
- `CompletePack<T>::PositionalEntries`;
- `CompletePack<T>::LabeledEntries`;
- Tuple's distinct normative member set;
- Record reflection through Product / UnorderedProduct / UnorderedShape, not `Record::Fields`.

Remove retired public spellings:

- `TypePack`;
- `LabeledTypePack`;
- `CompleteTypePack`;
- `RecordFields`;
- `Record::Fields`;
- obsolete aliases that reconstruct those surfaces.

`domain_facade` rule:

- retain only while an actual pre-T10 facade still requires it;
- no path-prefix privilege;
- delete `domain_facade` and `intrinsic_static_facade_kind` in the same landing that removes the last real consumer;
- delete any privileged Universe-only bodyless facade escape that is no longer needed;
- user modules must still fail closed on unsupported bodyless intrinsic structural declarations.

Add/retain negative fixtures for:

```text
domain.retired-pack-kind
domain.retired-row-kind
```

### 3.3 P2 T4 residuals — fix what is actually still open

#### A. Vector spread cardinality

The P2 T5 export refusal is no longer the primary failure. Current evidence says the exposed failure is:

```text
GenericInferenceUnderconstrained:
Vector spread cardinality is not statically established
```

Implement the sound distinction:

- statically known closed positional product/vector extent → establish exact cardinality;
- symbolic-but-constrained extent → retain the constraint/residual;
- runtime-sized/open spread → do not fabricate static cardinality;
- contradictions remain diagnostics;
- incremental and cold analysis agree.

Re-run the 11 formerly export-blocked §4.1 tests.

#### B. Data/variant materialization

Do not rewrite already-working source-free static `data` paths.

Audit the remaining runtime type recipe fallback in `telos-core/src/modules/semantic_lowering.rs`:

```text
MetadataPoolId(u32::MAX)
```

Current repository search finds one live fallback there, not the four sites named by older handoffs.

Rule:

- if a portable/runtime type root exists, bind it to a real metadata pool;
- if no portable pool is available, return a typed projection/materialization error;
- never let `u32::MAX` masquerade as a valid runtime pool in production code.

The test-only sentinel in `modules/materialize.rs` may remain only if it is explicitly testing rejection/source-only behavior.

Keep existing source-free data tests green.

#### C. Static `Kind` values

P1 T11 depends on P2 T4's ability to construct/evaluate canonical `Kind` data values. Finish the static construction path required for:

```telos
Kind::Arrow(...)
Kind::Row(...)
Kind::Bound(...)
```

without forcing runtime materialization of every kind value.

### 3.4 Resume Step 1B — final legacy static-domain/static-term deletion

Only after T10 no longer needs the old facade domain machinery, delete the semantic and wire ontology coherently:

- `TypeData::ConstInt`;
- `TypeData::StaticData`;
- `TypeData::StaticDomainForm`;
- `StaticDomainData`;
- `AlgebraicStaticTerm`;
- legacy algebraic static constructor tables/IDs that exist only for `type data` domains;
- `KindData::StaticDomain`;
- `StaticDomainRef`;
- `KindNode::StaticDomain`;
- `TypeNode::{ConstInt, StaticData}`;
- `StaticValueData::StaticTerm` if still present in any branch;
- `legacy_term_classifier`;
- associated-static-domain durable identities replaced by associated nominal data identity;
- frozen/store tables used only by the deleted representation.

Do **not** delete:

- `StaticValueData::Data`;
- `StaticValueData::Variant`;
- ordinary `StaticValueData::Pack`;
- proper static constant publication;
- P2 static membership over ordinary values.

#### Schema policy

At landing:

1. inspect current live version constants;
2. choose the next free metadata/type-graph/semantic-world/static-value versions actually affected;
3. if old type-metadata enum variants are physically removed and no explicit legacy decoder remains, raise `MIN_SUPPORTED_TYPE_METADATA_SCHEMA_VERSION` to the new removal schema;
4. reject unsupported old schemas before deserializing their enum payloads;
5. regenerate `artifacts/universe.telosc` atomically.

Do not hard-code “17” in the plan: use the next free version at landing.

#### G4 absence gate

```zsh
rg -n \
  'ConstInt|StaticData\(|StaticDomainData|AlgebraicStaticTerm|KindData::StaticDomain|StaticTerm\(|StaticDomainRef' \
  telos-semantic/src telos-type-meta/src telos-core/src telos-compiler-artifact/src
```

Expected matches after closure:

- none in live production implementation;
- historical docs/tests may contain quoted legacy text only if intentionally retained and clearly scoped outside the command.

### 3.5 P1 T11–T13 — finish phase 3; do not re-add groundwork

Existing groundwork includes `KindData::Bound`, `TypeData::BoundType`, metadata bound nodes and `elaborate_telescope_reference`.

Remaining work:

1. complete `abstract_kind` / `substitute_bound` and `DOM-BOUND-CLOSED`;
2. implement canonical:
   ```text
   kind_to_value
   value_to_kind
   ```
   total over closed kinds;
3. reject out-of-scope bound levels deterministically;
4. make dependent classifier telescopes capture earlier binders without process-local/unscoped IDs;
5. lift the phase-1 classifier restriction for the accepted dependent cases;
6. implement first-order kind inference for holes as required by T12;
7. ensure value-pack classifiers in type lambdas survive:
   - interning;
   - structural fingerprinting;
   - metadata;
   - artifact relocation;
   - incremental invalidation;
8. **do not serialize an unscoped `TypeId` as a lambda binder classifier** when it can refer to an earlier binder;
9. keep `KindData::Parameter` query-local/nonportable where specified.

Required programs include:

```telos
type Const<K: Kind, A: Type, B: K>: Type = A
type Apply<D: Type, R: Type, F: (D) -> R, X: D>: R = F<X>
data Proxy<K: Kind, T: K>
type Arity<K: Kind>: Int = ...
```

### Step 3 exit gates

Run the P1 G3/G4/G5/G6/G7 gates from the active plan with current test names, plus:

```zsh
RUSTFLAGS='' cargo check -j 2 --workspace --all-targets
python3 docs/spec/lang/typing/tools/validate_registry.py
```

Do not mark P1 phase 3 complete until closed kinds round-trip source-free and incremental fingerprints behave correctly.

---

## Step 4 (Item B): Imported Static Data / Static Binding Publication

### Precondition

OD-1 owner decision confirmed.

### Root cause already established enough to constrain the fix

The missing owner is not hypothetical anymore:

- consumer `ModuleStaticBindingIndex` receives imported facts;
- imported fact retains provider `source_body`;
- consumer export looks up that source body in the **consumer** snapshot's `callable_analyses`;
- provider body analysis is not consumer-owned;
- the world validator requires visible binding rows to be internally referentially valid and module-owned.

Therefore a foreign row cannot simply be serialized as though it were a local row.

### Target architecture

Separate:

```text
OwnedModuleStaticBinding
ImportedStaticBindingRoute
```

Conceptually:

```text
consumer local visible name
    -> imported route
        -> provider artifact/module stable identity
        -> provider exported binding stable identity
        -> provider callable/body identity
```

The provider artifact remains authoritative for the provider row and callable analysis.

### Required invariants

1. consumer snapshots never clone/spoof provider callable analyses as local;
2. visible aliases still validate;
3. provider export authority is checked;
4. owner-local ordinals remain provider-local;
5. renamed imports and re-exports remain deterministic;
6. local lexical shadowing remains a consumer-local binding concern;
7. source-free resolution uses dependency artifacts only;
8. missing/tampered provider references fail at link/validation, not at runtime;
9. scalar constants and static `data` take the same route.

### Tests

Must pass:

- `imported_static_data_survives_source_free_package_chain`;
- `value_type_argument_survives_source_free_package_chain`;
- scalar-constant control reproducer;
- renamed import;
- re-export;
- two providers with same exported name;
- local shadow;
- missing provider artifact;
- provider artifact with missing binding row;
- tampered callable/body identity;
- cold and incremental consumer rebuild.

### Focused gate

```zsh
TELOS_TEST_FULL_TELOSC_PATH=<fresh-universe.telosc> \
RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-core --test core -- package_chain::
```

Do not weaken `validate_module_static_bindings`.

---

## Step 5 (Item F — Part 2): P3 Module Functions Completion (P3.2–P3.7)

### Current state

Already present:

- `Statement::Function`;
- `FunctionDef` with explicit getter-vs-method shape;
- parser/structural hashing groundwork;
- `ModuleFunctionTable`;
- canonical module-function signature publication through `CallableSignatureTable`.

Still explicitly unsupported:

- interface extraction returns `ModuleFunctionUnsupported`;
- core executable lowering returns `ModuleFunctionUnsupported`;
- no live `CallFunction` implementation was found.

### 5.1 P3.2 — body checking and semantic resolution

Implement:

- body scheduling/checking;
- no source `self`/`super`;
- unqualified exact-selector module-function lookup;
- implicit-receiver ambiguity diagnostics;
- canonical direct-call semantic target;
- qualified module-object typing to the same canonical method;
- body dependencies and aggregate readiness;
- remove forced `Partial` only when all function products are ready.

Retain getter `f` vs zero-arg method `f()` selector distinction.

### 5.2 P3.3 — interfaces, linking, imports, exports

Replace the current `InterfaceError::ModuleFunctionUnsupported` fail-closed branch with:

- function-family interface rows;
- exact selector-aware export authorization;
- selective imports;
- re-exports;
- qualified static typing;
- artifact export/import;
- stable provider ownership;
- no runtime `Family` global for an imported bare function name.

### 5.3 P3.4 — runtime module behavior classes

Implement one synthetic behavior class per module object:

```text
ModuleKind::Module  -> direct superclass Module
ModuleKind::Package -> direct superclass Package
```

Requirements:

- `Package` remains a `Module` through ancestry;
- source functions are receiverless;
- runtime activation may carry a hidden defining-module object;
- install compiled function Methods on the behavior class;
- `Value::class(module)` returns the synthetic behavior class;
- ordinary modules are sealed;
- REPL openness follows the spec;
- direct method dispatch precedes legacy export fallback.

### 5.4 P3.5 — `CallFunction`

Before implementation:

- inspect current bytecode enum and portable opcode registry;
- retain the existing `size_of::<Bytecode>() == 8` assertion/AD-7 compaction;
- use next free opcode/tag at landing;
- do not encode raw method table indices.

Add:

- `ExecutableModuleFunctionTarget`;
- canonical target pool;
- compiler emission;
- VM activation with hidden module receiver;
- portable instruction;
- validator;
- disassembly;
- artifact round trip;
- source-free execution.

### 5.5 P3.6–P3.7 — native/reflection and migration

Complete:

- canonical native association;
- Method reflection;
- implementation provenance;
- Universe-only native/intrinsic restrictions;
- P2/P4 `const` metadata hooks without implementing general const execution prematurely;
- migrate `packages/universe/src/numerics/special.telos` to top-level `fn`;
- performance and allocation gates.

### P3 exit condition

Local/imported/qualified/reflected calls all converge on **one canonical Method identity**.

---

## Step 6 (Item F — Part 3): P4 Runtime Type Values

### Preconditions

Hard gates:

- P1 T3 complete;
- P1 T9/T10 complete;
- P1 phase-3 kind-value/telescope requirements required by P4 complete;
- P2 phase 2b semantic cutover complete;
- source-free static/value-argument relocation green enough to support P4 artifact tests;
- OD-6 VM spec gaps closed before new ABI/opcode landings.

### 6.1 T1–T3 — shared closed type algebra and persistent intersection

Implement one closed algebra in `telos-type-meta`:

- `TypeGraphView` / build adapter or final equivalent;
- canonical union;
- canonical intersection;
- closed subtype;
- semantic equivalence;
- kind-checked application;
- stable canonical order independent of process-local IDs.

Add `Intersection` across semantic, metadata and artifact graphs.

The open inference/evidence solver remains in `telos-semantic`; it delegates closed subproblems.

### 6.2 T4–T6 — Universe facades, immediate type values and overlay redesign

Finalize:

- `TypeShape`;
- runtime/static `Argument`;
- `Testable<B>`;
- `TypeTest<B>` conformance surface from TDR-0103;
- removal of obsolete public descriptor classes.

Add the runtime type identity layer:

- `CanonicalTypeId`;
- VM-wide type intern table;
- immediate `TypeForm` representation **only after checking the live `Value` tag layout**;
- non-generic nominal type values bridge to their class object where the spec requires;
- dynamically built types use bounded hash-consed overlays;
- fingerprint collision always receives structural confirmation.

Do not blindly reserve “tag 14” if the live ABI has moved.

### 6.3 Runtime heterogeneous application

Consume the already-landed P2 static-value argument capability.

Runtime application must handle:

- type arguments;
- static value arguments;
- record rows;
- `Dynamic` where admitted.

The current `RuntimeStaticArgument::Value { pool, node }` must participate in:

- classifier validation;
- identity/fingerprint;
- application canonicalization;
- artifact/runtime type recipes;
- GC/ownership as applicable.

If P2's final naming is `RuntimeStaticArgument::Type` rather than current `Term`, perform that rename as one mechanical semantic-clarity cut after old static-term meaning is gone.

### 6.4 `.type`, exact evidence and type constants

Implement:

- universal `.type`;
- exact runtime specialization evidence for generic instances;
- no reconstruction of erased generics from class identity;
- type constants/materialization;
- `LoadTypeConst` or the final specified equivalent.

Before `LoadTypeConst` lands, amend `vm/bytecodes.md` with:

- operands;
- stack effect;
- pool ownership;
- materialization/cache behavior;
- validation;
- malformed artifact behavior;
- source-free semantics.

### 6.5 Authority-safe observation

Identity/equality/hash/subtyping/membership are authority-neutral.

Observation APIs (`shape`, `display`, reflection details) apply current authority at observation time.

Caches must never leak a privileged shape into a less-authorized context.

### 6.6 Type-value protocol natives

Register the canonical protocol operations with exact callable identities and static/runtime agreement:

```text
kind
shape
display
==
hash
isSubtype
isEquivalent
|
&
apply
constructor
testable
```

If P4 requires only the **authorization/registry substrate** of P2 `const native`, factor that substrate earlier without prematurely enabling general P2 phase-7 static calls.

### P4 exit condition

P5 must not need to redesign:

- runtime type identity;
- generic specialization evidence;
- intersection normalization;
- type application;
- authority-safe reflection;
- GC ownership of overlay type values.

---

## Step 7 (Item F — Part 4): P5 Membership Kernel

### 7.0 Finish P5.1 leftovers before P5.2

P5.1 is **partial**, not “not started”.

Already established in recorded evidence:

- Universe can boot after substantial `is` migration;
- override-immunity regression exists for handler selection;
- several source fixtures migrated;
- static P2 membership helper exists.

Still close:

1. inventory remaining `.is(...)` sends and classify:
   - ordinary user method;
   - legacy membership;
   - exact-class check;
   - reflection;
2. resolve the duplicate `CompilerGeneratedRead` linking incident (`scalar.string` → `text.substring`) **before** general kernel work; do not bury it in P5.14;
3. locate/amend the normative owner for the already-selected tuple-only, override-immune `is in` semantics;
4. resolve explicit `.is(...)` diagnostic/ordinary-method rule per OD-6;
5. retain `TypeTestClasses` only until the replacement plan path is verified; do not delete the old executable authority first.

### 7.1 P5.2 — certify P4 evidence

Create a matrix for every runtime-testable form:

- nominal;
- applied nominal with full specialization;
- exact class/case/value;
- tuple;
- record;
- union;
- intersection;
- supported structural forms;
- callable only if evidence is truly total;
- open/symbolic forms;
- `Dynamic` boundaries.

Missing evidence means **not testable / diagnostic**, never runtime `false`.

### 7.2 P5.3–P5.6 — one semantic plan DAG and one evaluator

Implement:

- canonical `TypeTestPlan` algebra;
- deterministic plan interning;
- `compile_membership_plan`;
- portable versioned plan pool;
- validation for bounds/cycles/depth/fanout;
- iterative/nonrecursive runtime evaluator:
  ```text
  typing::membership::value_in_plan
  ```
- zero allocation for already-materialized hot paths.

One kernel owns:

- infix `is`;
- runtime RHS `is`;
- type patterns;
- catch matching;
- `Testable`/`TypeTest` methods;
- reflection matching;
- P2 static/runtime agreement.

### 7.3 P5.7–P5.8 — bytecode lowering

Before adding opcodes, specify them in `vm/bytecodes.md`.

Add landing-HEAD-free opcode values for:

- static target plan;
- runtime type-test value.

Required behavior:

- evaluate subject once;
- evaluate runtime RHS once;
- preserve language evaluation order;
- validate RHS capability;
- malformed plan/value refs fail before VM dispatch;
- static always-true/false optimizations preserve side effects.

### 7.4 P5.9–P5.13 — flow, patterns, handlers, capability/reflection, static bridge

Implement:

- positive `A & B` refinement;
- conservative negative refinement;
- mutation invalidation;
- type-pattern parity;
- catch matching through the plan evaluator, not selector send;
- `.testable`, `.admits`, `.narrow`;
- `Testable<B> |= TypeTest<B>`;
- no existential `TypeTest<B>` proper type;
- static evaluator bridge using the same semantic plan laws.

### 7.5 P5.14–P5.15 — legacy retirement and release closure

After the new kernel is fully green:

- remove `TypeTestClasses` producer/consumer;
- remove canonical runtime `Object.is` / `Object.is!` membership methods;
- remove semantic builtin membership selector injection;
- remove legacy plan/opcode paths;
- prove catch/pattern/operator paths cannot dispatch user `is`;
- run allocation, GC, artifact, corpus and benchmark gates.

### P5 exit condition

Search + runtime tests prove there is **one membership authority**.

---

## Step 8 (Item F — Part 5): P2 Phase-7 `const` Contract (T7–T15)

### Preconditions

- P3 module functions support canonical `const fn` identity/body execution;
- P5 provides the final membership operation used by static IR;
- P2 phase 2b is complete;
- any P4-required minimal const-native registry substrate is reconciled with this full implementation.

### 8.1 T7 — modifier

Parse/validate `const` for:

- methods;
- getters;
- index methods;
- module functions.

Keep top-level/class `const x = ...` binding syntax unambiguous.

Diagnostics:

```text
const.no-static-receiver
const.override-not-const
```

### 8.2 T8 — static program lowering and eligibility

Add:

- `static_eval/lower.rs`;
- `static_eval/call_graph.rs`;
- callable static-program query;
- SCC eligibility;
- blocking-site provenance;
- `const.body-not-static`;
- `static.callee-not-const`.

Within-package inference and cross-package declaration rules must match TDR-0100.

### 8.3 T9 — calls, closures, raise, memo, deterministic budget

Extend the evaluator with explicit guest call frames, not host recursion.

Support:

- static calls;
- allowed closures;
- static raise;
- memoization;
- deterministic cost replay;
- memory budget;
- escaping-closure diagnostics.

Cold/warm/incremental runs must emit byte-identical budget diagnostics.

### 8.4 T10 — `const native` registry and shared kernels

Create/finish:

- exact `CallableId` authorization registry;
- semantic adapter;
- deterministic lower primitive kernel crate/module;
- runtime adapters using the same kernels;
- Universe `const native` declarations only for admitted operations;
- `native-surface` verification.

Keep type algebra in `telos-type-meta`, not the scalar primitive kernel.

### 8.5 T11–T12 — calls in type positions and static bodies

Add general call generic-argument syntax only here if still absent:

```telos
Vector<Float, cells(rows: R, columns: C)>
```

Support residual call specialization/reduction.

Add source-independent `STATIC_BODIES` artifact section plus static-use records.

At landing:

- choose unused section tag/schema;
- validate size limits;
- use stable identities only;
- source maps remain non-semantic;
- semantic hashes change only with semantic body changes.

### 8.6 T13–T15 — lint, docs, agreement

Implement:

- advisory `type.value-function`;
- docs migration;
- deterministic 10,000-case static/runtime agreement corpus;
- budget determinism;
- source-free cross-package const call tests.

### P2 phase-7 exit condition

Every declared/inferred static call accepted by the compiler produces the same semantic result as runtime execution for admitted operations, with deterministic budgets and portable source-free bodies.

---

# 4. Phase 2: Bug-Fix, Clean-Baseline Classification & Certification (Item G)

## G.1 Regenerate a fresh Universe artifact

Prefer a fresh state/output path for certification:

```zsh
T=$(mktemp -d)

RUSTFLAGS='' \
cargo run -j 2 -q -p telos-cli --bin telos -- \
  universe ensure \
  --state "$T/universe-state" \
  --output "$T/universe.telosc"
```

Use the produced artifact consistently for package-chain tests.

Regenerate tracked `artifacts/universe.telosc` only in the landing that intentionally changes the committed artifact/schema, then confirm the diff is expected.

## G.2 Classify against captured `BASE_HEAD`, not Handoff-7's `e888e0fd9`

### Current-tree run

Before starting:

```zsh
git diff -- '*.rs' packages Cargo.lock > /tmp/current-before.diff
shasum -a 256 /tmp/current-before.diff
```

Run:

```zsh
RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-core --lib --no-fail-fast

RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-core --test core --no-fail-fast
```

Re-hash afterward. If the diff hash changed during the run, classify the run as contaminated and do not use it as release evidence.

### Clean `BASE_HEAD` run

Create:

```zsh
WT=$(mktemp -d)/head-wt
git worktree add --detach "$WT" "$BASE_HEAD"
```

Run serially with the shared target:

```zsh
CARGO_TARGET_DIR="$PWD/target" \
CARGO_INCREMENTAL=0 \
RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 --manifest-path "$WT/Cargo.toml" \
  -p telos-core --lib --no-fail-fast

CARGO_TARGET_DIR="$PWD/target" \
CARGO_INCREMENTAL=0 \
RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 --manifest-path "$WT/Cargo.toml" \
  -p telos-core --test core --no-fail-fast
```

Then compare sorted failing test names:

```zsh
comm -23 current.failed base.failed   # implementation-introduced
comm -12 current.failed base.failed   # shared baseline
comm -13 current.failed base.failed   # baseline failures now fixed
```

Remove the temporary worktree only after the logs and classification are saved.

## G.3 Bug-fix sweep — use the **current** unresolved list

Do not blindly carry every cluster from `semantic-targeted-failures-2026-10-31.md`.

Already resolved or superseded and therefore **not default backlog**:

- §4.2 pack-binder forwarding bug;
- §4.3 recursive-evaluation parse failure;
- the old P2 value-export `NonExportableForm(TypeId::DUMMY)` root cause;
- the stale duplicate `EmptyRecord` test override;
- phase-evidence regressions already closed in the ledger.

Still explicitly open / decision-gated:

- §4.4 evidence lattice/provenance — OD-5a;
- §4.5/§4.6 associated/static-domain tests — expected to be resolved by Step 1/3 representation migration, then rewrite stale representation assertions;
- §4.7 tuple subscript value argument;
- §4.8 dual import binding/provider identity — OD-5b;
- §4.9 old `TypeOnlyRuntimeValue` tests — determine which disappear with `type data` retirement and which remain valid runtime-value errors;
- §4.10 incremental/cold parity rows still failing after the new representation;
- native-surface/conformance rows;
- metadata pack representation rows;
- singleton/static constant rows that remain red;
- vector spread cardinality;
- Item B package-chain cases.

For every residual test, ask first:

```text
Is the assertion still testing a normative representation?
```

If the old representation was intentionally deleted, migrate the test to the new semantic invariant rather than preserving obsolete internal nodes.

## G.4 Baseline exceptions are not permanent exemptions

Handoff 7 names:

- `telos-type-meta::stable_hash::tests::golden_digests_are_pinned`;
- two `telos-compiler-artifact` tests;

as known clean-HEAD failures.

Those classifications were made against older snapshots. In Handoff 8 they are **reclassified against captured `BASE_HEAD`**. Do not automatically exempt them if current `main` has changed or fixed them.

## G.5 Final verification gates

Run serially and log exact results:

```zsh
# AST
RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-ast --test integration

# Metadata / artifact
RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-type-meta

RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-compiler-artifact

# Semantic
RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-semantic --lib

RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-semantic --test semantic --no-fail-fast

# Core
RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-core --lib --no-fail-fast

RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-core --test core --no-fail-fast

# Static-data corpus
RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-core --test language-corpus -- static_data

# P1 kinds / relevant corpus labels actually present at landing
RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-core --test language-corpus -- kinds

# Incremental
RUST_TEST_THREADS=2 RUSTFLAGS='' \
cargo test -j 2 -p telos-core --test incremental

# Native surface / registry
cargo run -j 2 -p telos-native-surface-gen -- --root . --check
python3 docs/spec/lang/typing/tools/validate_registry.py

# Workspace lint only after tests are stable
RUSTFLAGS='' cargo clippy -j 2 --workspace --all-targets -- -D warnings
```

Also run active P3/P4/P5 performance/allocation/GC gates from their plans before marking those plans complete.

## G.6 Documentation and state closure

Update:

- `docs/implementation-spec/type-system-and-callables/implementation-state.md`;
- each P1–P5 task/gate state;
- actual schema versions selected;
- actual opcode/tag numbers selected;
- accepted owner decisions;
- evidence file links / command outputs;
- native floor ratification/removal outcome;
- specification/diagnostic registry changes.

If `graphify update .` remains part of the current repository workflow, run it only after verifying the command/tool still exists; do not treat a stale handoff command as authoritative.

---

# 5. Step-Level Definition of Done

| Step | Done only when |
|---|---|
| **0** | Single-package value-argument source-free test passes independently of Item B. |
| **1A** | New producers/readers use static values; nested `data` uses associated nominal data semantics; already-landed value plumbing is preserved. |
| **2** | Type-pack iteration succeeds without `PackRepresentationAsType`, per-element value-store growth, or a duplicated first-class Pack ontology. |
| **3A/T10** | Canonical builtins use key→declaration identity; retired pack/row facade spellings and bridge are gone. |
| **3B/P2 cut** | Legacy static-domain/static-term production and wire representation are gone; new schema policy is coherent; G4 absence gate passes. |
| **3C/P1 phase 3** | Closed kinds ↔ Kind data values round-trip; dependent classifiers are capture-safe and portable. |
| **4** | Imported static bindings retain provider authority and consumer aliases across source-free artifact chains without weakening validators. |
| **5** | Module functions have one canonical Method identity across local/imported/qualified/runtime/reflection paths. |
| **6** | Runtime type identity, algebra, overlays, `.type`, application, type constants and authority-safe observation are complete and portable. |
| **7** | Every membership surface uses one certified kernel; no selector can alter operator/pattern/catch truth. |
| **8** | Static call contract, `const native`, static IR publication and static/runtime agreement are complete. |
| **G** | Full current-tree gates are classified against captured `BASE_HEAD`, implementation-caused regressions are fixed, and ledger/specs reflect reality. |

---

# 6. Highest-Risk Invariants to Protect During Implementation

## 6.1 No second semantic authority

Do not create parallel “temporary” identity systems for:

- types;
- static values;
- module functions;
- imported static bindings;
- membership plans;
- Pack values.

Adapters may be temporary; canonical identities may not.

## 6.2 No process-local identity on wire

Never serialize as durable identity:

- `TypeId`;
- `KindId`;
- `StaticValueId`;
- `CallableId`;
- arena indices;
- raw method table indices;
- VM-local type IDs.

Use stable refs or section-local IDs validated against a stable owner.

## 6.3 Preserve source-free behavior

A green source execution test is insufficient for:

- P2 value arguments;
- imported static constants;
- P3 module functions;
- P4 type values;
- P5 plans;
- P2 static bodies.

Each relevant feature requires at least one source-free artifact round trip.

## 6.4 Do not replace missing evidence with `Dynamic` or `false`

For classifiers, generic evidence, testability and static evaluation:

- unknown remains unknown;
- unsupported remains a diagnostic/typed failure;
- missing runtime evidence does not mean a failed membership test;
- a static value does not become `Dynamic` because a legacy API expects a type.

## 6.5 Schema changes are atomic landings

Writer + reader + validator + tests + version + Universe artifact move together.

No mixed-schema “it compiles locally” landing.

---

# 7. Recommended Immediate Work Order

The next implementation session should execute exactly this short sequence before broadening scope:

1. **Capture `BASE_HEAD` and worktree diff hash.**
2. **Step 0:** add and pass `value_type_argument_survives_source_free_package_loading`.
3. **Step 1A audit:** mark already-landed value plumbing as satisfied; produce a current grep list of remaining legacy static-domain/value consumers.
4. **Step 1A nested-data migration:** implement the associated nominal data representation and migrate its tests.
5. **Step 2:** resolve OD-2 and fix the two `iterative_static_type_pack_*` failures using the view/cursor model.
6. **Step 3.1/3.2:** finish canonical builtin key identity and T10 pack/row facade retirement.
7. **Step 3.3/3.4:** close vector spread/materialization residuals, then execute the final legacy-domain schema deletion.
8. **Step 3.5:** finish P1 telescopes/kind value bridge.
9. In parallel where file ownership permits, continue **P3.2/P3.3**.
10. Resolve **OD-1** and land Step 4 before P4 source-free acceptance work.
11. Only then proceed through P4 → P5 → P2 phase 7.

This order minimizes representation churn: it prevents P2 from deleting facade-domain support before P1 has removed its last consumers, avoids reimplementing Item A, and makes the P4/P5 runtime work start from the final P1/P2 semantic model rather than a transitional one.
