# SEMA010.C1.P1 — Complete Static-Evaluation Budget Architecture & Resource Invariant Enforcement

```yaml
---
id: SEMA010.C1.P1
category: SEMA
program: SEMA010
checkpoint: SEMA010.C1
kind: implementation-plan
status: COMPLETE
completion: IMPLEMENTED
verification: RELEASE_COMPLETE
depends_on:
  - 524de1436f7746914d5f61a14c43bdeb9a4b0c9a
follows: null
supersedes: null
---
```

## 0. Executor Contract

This plan is prepared for execution under constrained architectural authority in accordance with [AGENTS.md](file:///Users/altunhasanli/telos-lang/telos/AGENTS.md) and [implementation-record-lifecycle-convention.md](file:///Users/altunhasanli/telos-lang/telos/docs/workflow/implementation-record-lifecycle-convention.md).

The implementer:
- May adapt private mechanical details (helper functions, local signatures, internal data structures) to the live repository.
- Must preserve fixed architectural decisions: the dedicated [`StaticEvalBudget`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/budget.rs#L15-L55), query/static budget separation via monotonic epoch markers, shared-root call depth accounting, atomic cost charging, and cache-independent resource semantics.
- Must not improvise alternative resource models, bypass cancellation checkpoints, or introduce heuristic tolerances.
- Must follow the execution and testing budget: sparse discriminating compiler/test feedback during **BUILD MODE**, focused regressions in **STABILIZE MODE**, and release suites only during **CERTIFY MODE**.
- Must classify all failures under the A/B/C/D taxonomy; do not fix unrelated preexisting defects.
- Must **STOP AND CONSULT** if any mandatory escalation condition triggers.

---

## 1. Goal

Close all remaining unmetered execution and construction bypasses around [`StaticEvalBudget`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/budget.rs#L15-L55), introduce a centrally charged [`StaticValueBuilder`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/value_cost.rs) façade, unify source-AST and canonical static execution cost semantics, resolve memo replay report equivalence via failing cold fallback, eliminate nested memo cloning, and certify source-denied package artifact execution.

---

## 2. Checkpoint Acceptance Objective

This plan constitutes the closure plan for **SEMA010.C1** (*Static-Evaluation Resource Bounds & Deterministic Budgets*).

Following the foundational commit `524de1436` (`feat(static): bound constant evaluation work`), which separated guest execution metering from semantic query complexity, this plan completes normative compliance for:
1. `SE-DETERMINISTIC-BUDGET`: Cache and interning state never change whether evaluation exceeds budget or the resulting terminal diagnostic.
2. `SEB-SEMANTIC-FUEL`: Every guest loop, pattern search, call, and collection scan is deterministically metered.
3. `SEB-SEMANTIC-MEMORY`: Every static value produced by the evaluator is charged based on shallow semantic shape before or at construction.
4. `SE-CONST-BOUNDARY`: Source-denied `.telosc` package artifacts evaluate static callables with identical resource and value semantics.

---

## 3. Repository Grounding

- **Target commit**: `524de1436f7746914d5f61a14c43bdeb9a4b0c9a` (`feat(static): bound constant evaluation work`).
- **Subsystems affected**:
  - `telos-semantic`: [`budget.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/budget.rs), [`machine.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/machine.rs), [`pattern.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/pattern.rs), [`residual.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/residual.rs), [`value_cost.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/value_cost.rs), [`structural_reflection.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/structural_reflection.rs).
  - `telos-core`: [`static_callable_artifact.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-core/tests/core/modules/static_callable_artifact.rs).
  - `packages/parse-kernel`: static budget reproducer project.

> [!IMPORTANT]
> Verify live paths and signatures before editing. Treat architectural drift as an escalation condition.

---

## 4. Required Reads Before Implementation

1. Normative Language Specification: [static-evaluation.md](file:///Users/altunhasanli/telos-lang/telos/docs/specs/static-evaluation.md#L238-L265) (§10 *Budgets and cancellation*, §20 *Normative laws*).
2. Architecture Design Specification: [static-callable-architecture.md](file:///Users/altunhasanli/telos-lang/telos/docs/implementation-spec/type-system-and-callables/static-callable-architecture.md#L859-L930) (§17 *Memoization, cycles, and deterministic budgets*).
3. Implementation Spec: [static-value-architecture.md](file:///Users/altunhasanli/telos-lang/telos/docs/implementation-spec/type-system-and-callables/static-value-architecture.md).
4. Const Native Spec: [const-native-architecture.md](file:///Users/altunhasanli/telos-lang/telos/docs/implementation-spec/type-system-and-callables/const-native-architecture.md).
5. Existing Budget Code: [`budget.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/budget.rs), [`const_native_cost.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/const_native_cost.rs), and [`value_cost.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/value_cost.rs).

---

## 5. Normative Authority

- **Language Law `SE-DETERMINISTIC-BUDGET`**: Memoization and cache state never change outcomes or budget results ([static-evaluation.md](file:///Users/altunhasanli/telos-lang/telos/docs/specs/static-evaluation.md#L515)).
- **TDR-0090**: Structural static evaluation: Packs, Products, Sums, and binding semantics.
- **TDR-0098**: Static data is decided per-value, not per-type.
- **TDR-0100**: `const` is the static call contract across package boundaries.

---

## 6. Takeover State & Stable Interface Map

The inherited baseline from commit `524de1436` provides:

| Component | Path / Symbol | Current Owner | Invariant / Status |
|---|---|---|---|
| Static Budget | [`StaticEvalBudget`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/budget.rs#L70) | `telos-semantic::static_eval::budget` | Atomic charging, Fuel, Bytes, Residuals, Call Depth. Established. |
| Query Activity Marker | `QueryBudget::activity_marker()` | `telos-semantic::types::outcome` | Monotonic epoch preventing impure memoization. Established. |
| Native Costing | [`const_native_cost.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/const_native_cost.rs) | `telos-semantic::static_eval::const_native_cost` | Deterministic precharge for registered Int/String operations. Established. |
| Value Shallow Size | [`value_cost.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/value_cost.rs) | `telos-semantic::static_eval::value_cost` | Immediate shape sizing without recursive child recounting. Established. |
| Artifact Schema V9 | `SEMANTIC_WORLD_SCHEMA_V9` | `telos-compiler-artifact` | Tag 6 (Fuel), Tag 7 (Bytes), Tag 8 (Depth). Established. |

---

## 7. Target Architecture

```mermaid
flowchart TD
    subgraph Engine ["Static Evaluation Engine"]
        SEC["StaticExecutionContext"]
        SEB["StaticEvalBudget\n(Fuel, Bytes, Residuals, Depth)"]
        QB["QueryBudget\n(Type relations, SCC, Steps)"]
        AM["Application Memo\n(Query-Pure Scopes)"]
        CM["Callable Memo\n(Query-Pure Scopes)"]
        SEC --> SEB
        SEC --> AM
        SEC --> CM
    end

    subgraph Operations ["Evaluator Operations"]
        IR["Canonical Static Program IR / AST"]
        SBC["Unified static_binary_cost()"]
        PR["pattern.rs\n(Canonical Record Lookup + Fuel)"]
        SR["StructuralReflectionProjector\n(Materialization Plan)"]
    end

    subgraph Construction ["Value Construction Façade"]
        SVB["StaticValueBuilder<'a>\n(Precharge Size + Fuel + Cancel Check)"]
        SVS["StaticValueStore\n(Interning & Storage)"]
        SVB -->|Charged Construction| SVS
    end

    IR --> SBC
    IR --> PR
    IR --> SR
    SBC -->|Charge Fuel/Bytes| SEB
    PR -->|Charge Search Fuel| SEB
    SR -->|Materialize via Façade| SVB
    IR -->|Produce Value| SVB
```

### Key Architectural Invariants

1. **Façade Invariant**: Evaluator code never invokes raw `StaticValueStore::intern_*` to allocate newly computed guest values. All allocations pass through [`StaticValueBuilder`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/value_cost.rs), guaranteeing shallow semantic size precharging.
2. **Cold Fallback Replay Invariant**: When checking a memo hit, the evaluator executes `static_budget.can_charge_cost(cost)`. If charging would succeed, it commits the atomic charge and returns the cached value. If charging would fail, it ignores the memo entry and runs cold execution, naturally hitting and reporting the exact chronological exhaustion dimension.
3. **Execution Context Re-entrancy**: Nested evaluations borrow or transfer execution state (`std::mem::take`) rather than cloning `application_memo` ($O(n^2)$ unmetered work eliminated).

---

## 8. Ownership Boundaries

### Owns
- Metering all variable guest computation and allocation in [`telos-semantic::static_eval`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval).
- Unifying binary operation costing across AST and canonical IR.
- Façade wrapping for all static value interning.
- Precharging and bounded sorting for static residuals.
- Source-denied package artifact execution verification.

### Does Not Own
- Semantic type-relation complexity (owned by `QueryBudget`).
- Runtime VM bytecode execution or GC (owned by `telos-core`).
- Full standard library const-native catalog expansion (separate program).
- Source-level language syntax or type checking semantics.

### Source-of-Truth Table

| Fact | Canonical Owner | Consumers | Forbidden Duplicate |
|---|---|---|---|
| Static Guest Fuel & Memory | [`StaticEvalBudget`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/budget.rs) | Evaluator, Metrics, Reports | `QueryBudget.steps`, untracked loops |
| Value Shallow Semantic Size | [`value_cost.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/value_cost.rs) | [`StaticValueBuilder`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/value_cost.rs), Evaluator | Ad-hoc formula duplication |
| Int/Float Operation Cost | `static_binary_cost` | AST evaluator, Canonical evaluator | Divergent representation-specific charges |
| Replayable Memo Cost | `StaticMemoEntry.cost` | Application & Callable Memo | Result-only caching without cost |

---

## 9. Global Invariants

- **INV-01 (Precharge-Before-Mutate)**: All variable-size host operations (allocating sequences, sorting residual fields, looking up record patterns) must charge deterministic fuel and check cancellation *before* executing the host operation.
- **INV-02 (Central Value Accounting)**: Every evaluator-created [`StaticValueRef`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_value.rs) is charged to `StaticSemanticBytes` via the construction façade, independent of interner deduplication.
- **INV-03 (Representation Cost Parity)**: The same semantic operation executed via source-AST or `CanonicalStaticProgram` incurs identical fuel and semantic byte charges.
- **INV-04 (Memo Report Equivalence)**: Memoized execution and cold execution yield identical terminal classifications and identical `BudgetReport` metrics.
- **INV-05 (Zero-Clone Nested Execution)**: Entering a nested evaluator must not clone memo tables or execution maps.
- **INV-06 (Cooperative Cancellation Checkpoints)**: No static evaluation host loop or search may execute arbitrarily large work without consulting `CancellationToken`.
- **INV-07 (Checked Cost Arithmetic)**: All resource cost derivations must use checked integer arithmetic; overflow indicates budget exhaustion and must never saturate downwards.
- **INV-08 (Source-Denied Parity)**: A static callable evaluated from a compiled `.telosc` artifact without source access produces the exact same value and budget usage as from source.

---

## 10. Non-Goals

1. Expanding the const-native library beyond operations required by existing static workloads (HTTP URL, SemVer, measure, parse-kernel).
2. Replacing the AST static interpreter with full static bytecode (unifying cost models is in scope; full compiler retirement is a separate milestone).
3. Measuring physical host allocator heap overhead (semantic shape remains the deterministic definition of memory).
4. Introducing global compiler-wide multi-constant aggregate limits (covered as a post-checkpoint recommendation).

---

## 11. Expected Impact Map

### Source Areas
- `telos-semantic/src/static_eval/budget.rs`: add `can_charge_cost`.
- `telos-semantic/src/static_eval/pattern.rs`: meter Record-pattern matching and audit collection scans.
- `telos-semantic/src/static_eval/machine.rs`: integrate `StaticValueBuilder`, unify arithmetic charging, fix sequence expansion precharging, eliminate memo cloning, implement cold fallback.
- `telos-semantic/src/static_eval/value_cost.rs`: define `StaticValueBuilder` and Int result bound helpers.
- `telos-semantic/src/static_eval/residual.rs`: precharge residual record sorting, account for variable record key bytes.
- `telos-semantic/src/structural_reflection.rs`: wire reflection through budget authority.

### Expected Tests
- `telos-semantic/tests/semantic/integration/static_callable_execution.rs`: memo determinism and cold fallback parity tests.
- `telos-semantic/tests/semantic/foundations/static_constants.rs`: adversarial large pattern and value budget tests.
- `telos-core/tests/core/modules/static_callable_artifact.rs`: source-denied artifact execution tests (`parse_kernel`, `semver`, `measure`).
- `packages/parse-kernel/tests/projects/static-budget-reproducer/`: baseline profile rerun.

---

## 12. Implementer Decision Authority

### 12.1 FIXED
- `StaticEvalBudget` atomic charge semantics and limits.
- `can_charge_cost` cold fallback mechanism for memo report parity.
- Shallow semantic shape sizing in `value_cost.rs`.
- Elimination of duplicate `charge_variable_work(bits)` in canonical arithmetic.
- Prohibition of `application_memo.clone()`.

### 12.2 MECHANICALLY FLEXIBLE
- Private method names on `StaticValueBuilder`.
- Specific helper extraction for `static_binary_cost`.
- Internal sorting algorithm or ordered binary search implementation for record pattern matching.
- Exact signature of `StructuralReflectionProjector` constructor/context.

### 12.3 VERIFY-FIRST

| Assumption | Where to Verify | Action if False |
|---|---|---|
| Record fields in static values are sorted canonically by key | [`telos-semantic/src/static_value.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_value.rs) | If unsorted, sort during construction in `StaticValueBuilder`, not during pattern matching |
| `application_memo` can be moved via `mem::take` without concurrent access | [`telos-semantic/src/static_eval/machine.rs#L2280`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/machine.rs#L2280) | Evaluator is single-threaded synchronous; verify no shared borrows prevent `take` |
| `parse_kernel_static_consumer_reduces_from_source_denied_provider_artifact` compiles | [`telos-core/tests/core/modules/static_callable_artifact.rs#L478`](file:///Users/altunhasanli/telos-lang/telos/telos-core/tests/core/modules/static_callable_artifact.rs#L478) | Build test binary and check if timeout was due to budget exhaustion or compilation loop |

---

## 13. Global STOP / CONSULT Triggers

The implementer must stop and escalate if:
1. Canonical record ordering is violated or inconsistent between AST and canonical values.
2. Cold fallback for failing memo hits causes an undetectable infinite recursion or cyclic stall.
3. Consolidating integer result sizes breaks existing constant type-checking or precision requirements.
4. Source-denied artifact loading requires changes to the V9 serialization schema.
5. A test failure persists after one coherent semantic correction attempt.
6. Weakening any budget limit or invariant is required to make a test pass.

---

## 14. Debugging Budget

- **Mechanical Failures (Imports, lifetimes, borrow-checker)**: Maximum 3 coherent correction cycles before stepping back.
- **Semantic / Behavioral Failures**: Formulate explicit hypothesis (Observed, Hypothesis, Evidence, Prediction, Discriminating test). Maximum 1 serious correction cycle; then STOP AND CONSULT.
- **Architectural Failures**: 0 speculative attempts. Escalate immediately.

---

## 15. Testing Surface Analysis

| Coverage ID | Dimension | Invariant | Description |
|---|---|---|---|
| **CV-01** | Record Pattern Metering | INV-01, INV-06 | Fuel scales proportionally with record fields search; cancellation interrupts large search; small fuel fails with `BudgetExceeded`. |
| **CV-02** | Centralized Sizing | INV-02 | Every value type (Int, Float, Bool, Type, Record, Data, Variant, Pack) fails if `max_semantic_bytes` is 1 byte below shape. |
| **CV-03** | Structural Reflection Metering | INV-02, INV-06 | Reflection projection on large enum/struct charges fuel and bytes; fails gracefully under tight budget. |
| **CV-04** | AST vs Canonical Cost Parity | INV-03 | Identical expressions evaluated in AST and Canonical static IR consume exact same fuel and bytes. |
| **CV-05** | Memo Replay Report Equivalence | INV-04 | Cold run failing with `StaticSemanticBytes` produces identical `BudgetReport` on memo hit via cold fallback. |
| **CV-06** | Zero-Copy Re-entrancy | INV-05 | Deeply nested static application benchmarks do not exhibit superlinear wall-clock time from map cloning. |
| **CV-07** | Residual Precharge Order | INV-01 | Large residual record construction with unsorted keys charges fuel *before* host sorting. |
| **CV-08** | Source-Denied Artifact Parity | INV-08 | `parse-kernel`, `semver`, and `measure` static consumers reduce cleanly from `.telosc` artifacts without source code. |

---

## 16. Verification Execution Budget

### Modes
- **BUILD MODE (Tasks T1–T6)**: Run only discriminating unit tests and exact reproducers. Do NOT run full workspace tests or broad test suites.
- **STABILIZE MODE (Task T7)**: Run package suites (`parse-kernel`, `telos-semantic` static suites).
- **CERTIFY MODE (Gate G1)**: Rebuild CLI binaries, run source-denied artifact suite and static-budget reproducer profile.

### Verification Ladder
```text
T0: Exact unit test in static_eval (e.g. pattern_record_fuel)
T1: telos-semantic static integration tests (static_callable_execution.rs)
T2: Subsystem suite: cargo test -p telos-semantic --test semantic static
T3: Artifact cross-layer test: telos-core static_callable_artifact.rs
T4: Package integration: archon build static-budget-reproducer
```

---

## 17. Baseline / Unrelated Failure Policy

Classify all encountered failures:
- **A / B (Caused by change)**: Active responsibility; fix immediately within debugging budget.
- **C (Unclear)**: 1 bounded classification pass; if unrelated and non-blocking, record in ledger and defer.
- **D (Preexisting baseline)**: Record and bypass immediately. Do not spend compute fixing baseline failures.

---

# 18. Structured Tasks

````carousel
### T1 — Close Unmetered Variable-Work Paths (BUD-01)
**Priority: P0** | **Files**: `telos-semantic/src/static_eval/pattern.rs`, `machine.rs`, `residual.rs`
<!-- slide -->
### T2 — Centrally Charged Value Construction Façade (BUD-02)
**Priority: P0** | **Files**: `telos-semantic/src/static_eval/value_cost.rs`, `machine.rs`, `structural_reflection.rs`
<!-- slide -->
### T3 — Unify AST & Canonical Execution Cost Semantics (BUD-03)
**Priority: P0** | **Files**: `telos-semantic/src/static_eval/machine.rs`, `const_native_cost.rs`, `value_cost.rs`
<!-- slide -->
### T4 — Memo Determinism & Zero-Copy Re-entrancy (BUD-04)
**Priority: P0/P1** | **Files**: `telos-semantic/src/static_eval/budget.rs`, `machine.rs`
<!-- slide -->
### T5 — Harden Residual & Reflection Resource Accounting (BUD-05)
**Priority: P1** | **Files**: `telos-semantic/src/static_eval/residual.rs`, `structural_reflection.rs`
<!-- slide -->
### T6 — Host Work Bounds & Cancellation Auditing (BUD-06)
**Priority: P1** | **Files**: `telos-semantic/src/static_eval/pattern.rs`, `machine.rs`, `const_native_cost.rs`
<!-- slide -->
### T7 — Source-Denied Artifact & Reproducer Certification (BUD-07)
**Priority: P1** | **Files**: `telos-core/tests/core/modules/static_callable_artifact.rs`, `packages/parse-kernel/`
````

---

### T1 — Close Unmetered Variable-Work Paths (BUD-01)

#### Purpose
Eliminate unmetered $O(n \times m)$ host loops and precharge variable operations before memory allocation or sorting occurs.

#### Concrete Changes
1. **Record Pattern Matching** in [`telos-semantic/src/static_eval/pattern.rs#L173-L202`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/pattern.rs#L173-L202):
   - Insert cancellation check `cancellation.check()?` inside field iteration loop.
   - Charge fuel proportional to candidate fields: `budget.charge_fuel(record_fields.len() as u64)?` per pattern field (or exploit canonical record key ordering for binary search, charging $O(\log n)$ fuel).
2. **Sequence Expansion Copy-Before-Charge** in [`telos-semantic/src/static_eval/machine.rs#L3849-L3880`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/machine.rs#L3849-L3880):
   - In `Work::SequenceExpansionReady`, inspect source sequence/tuple length $O(1)$ *before* allocating `expanded`.
   - Charge `charge_variable_work(&mut self.static_budget, self.cancellation, source_len)?;`.
   - Only after charging and cancellation check, copy elements into destination vector.
3. **Residual Record Sorting** in [`telos-semantic/src/static_eval/residual.rs#L475-L485`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/residual.rs#L475-L485):
   - Precharge sorting fuel: charge `fields.len() * ceil(log2(fields.len()))` fuel to `budget` *before* calling `fields.sort_by(...)`.
4. **Residual Record Variable Key Sizing** in [`telos-semantic/src/static_eval/residual.rs#L235`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/residual.rs#L235):
   - Update `StaticResidualData::payload_work_units()` for `Record` to sum the lengths of `String` and `Symbol` keys in addition to field count.

#### Verification
- Focused test: `cargo test -p telos-semantic --test semantic pattern_record_metering`.

---

### T2 — Centrally Charged Value Construction Façade (`StaticValueBuilder`) (BUD-02)

#### Purpose
Prevent accidental unmetered static value creation by making raw calls to `StaticValueStore::intern_*` private or restricted, forcing all evaluator-created values through a single checked builder façade.

#### Concrete Changes
1. **Define `StaticValueBuilder<'a>`** in [`telos-semantic/src/static_eval/value_cost.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/value_cost.rs) (or a dedicated submodule):
   ```rust
   pub struct StaticValueBuilder<'a> {
       pub values: &'a mut StaticValueStore,
       pub budget: &'a mut StaticEvalBudget,
       pub cancellation: &'a CancellationToken,
   }
   ```
   Provide methods:
   - `int(&mut self, val: BigInt) -> Result<StaticValueRef, Stop>`
   - `float(&mut self, val: StaticFloat) -> Result<StaticValueRef, Stop>`
   - `bool(&mut self, val: bool) -> Result<StaticValueRef, Stop>`
   - `char(&mut self, val: char) -> Result<StaticValueRef, Stop>`
   - `string(&mut self, s: &str) -> Result<StaticValueRef, Stop>`
   - `symbol(&mut self, s: &str) -> Result<StaticValueRef, Stop>`
   - `type_value(&mut self, ty: TypeId, types: &TypeStore) -> Result<StaticValueRef, Stop>`
   - `tuple(&mut self, elements: Vec<StaticValueRef>) -> Result<StaticValueRef, Stop>`
   - `sequence(&mut self, ty: TypeId, elements: Vec<StaticValueRef>, types: &TypeStore) -> Result<StaticValueRef, Stop>`
   - `record(&mut self, fields: Vec<StaticRecordField>) -> Result<StaticValueRef, Stop>`
   - `data(&mut self, info: &DataDeclarationInfo, ty: TypeId, components: Vec<(DataComponentId, StaticValueRef)>, types: &TypeStore) -> Result<StaticValueRef, Stop>`
   - `variant(&mut self, info: &VariantDeclarationInfo, ty: TypeId, fields: Vec<(VariantFieldId, StaticValueRef)>, types: &TypeStore) -> Result<StaticValueRef, Stop>`
   - `pack(&mut self, positionals: Vec<StaticValueRef>, labeled: Vec<(Box<str>, StaticValueRef)>) -> Result<StaticValueRef, Stop>`
2. Each method encapsulates:
   - Cancellation checkpoint.
   - Shallow semantic byte calculation from [`value_cost.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/value_cost.rs).
   - Atomic charge to `budget.charge_semantic_bytes(...)`.
   - Interning into `values`.
3. **Refactor Call Sites in `machine.rs`**:
   - Refactor `intern_kinded_static_value` ([#L1830](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/machine.rs#L1830)) to charge shallow type value size.
   - Refactor `finish_checked_construction` ([#L2097, #L2130](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/machine.rs#L2097)) and `FinishOperationalConstruction` ([#L4917, #L4924](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/machine.rs#L4917)) to construct via `StaticValueBuilder`.
   - Charge scalar outputs (Bool, Float, Char) via builder façade.
4. **Audit and Restrict**:
   - Ensure evaluator code does not call `self.values.intern_*` directly for newly produced values.

#### Verification
- Focused test: `cargo test -p telos-semantic --test semantic static_value_cost`.

---

### T3 — Unify AST & Canonical Execution Cost Semantics (BUD-03)

#### Purpose
Eliminate representation-dependent execution costs by unifying arithmetic charging between AST `Work::ApplyBinary` and Canonical `Work::ApplyOperationalBinary`.

#### Concrete Changes
1. **Extract `static_binary_cost`** in [`telos-semantic/src/static_eval/const_native_cost.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/const_native_cost.rs) (or shared module):
   - Computes deterministic `StaticEvalCost` (fuel + semantic bytes) from operator and operand values.
   - For `Int`: compute fuel based on limb count ($div\_ceil(64)$) and multiplication/division limb products; compute semantic bytes based on logical limb bound matching `value_cost.rs`.
   - For `Float`: assign base operational fuel (1) and float scalar semantic bytes (8 + 16 overhead).
   - For `Bool`: assign base operational fuel (1) and boolean scalar semantic bytes.
   - Use checked integer arithmetic exclusively (no `saturating_*` masking overflow).
2. **Harmonize `ApplyOperationalBinary`** in [`telos-semantic/src/static_eval/machine.rs#L4676-L4740`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/machine.rs#L4676-L4740):
   - Call `self.charge_binary_operation(op, left, right)?;`.
   - **Delete** the redundant second charge `self.charge_variable_work(bits)?;` on lines 4686, 4697, 4708, 4723, 4738.
3. **Harmonize AST `ApplyBinary`** in [`telos-semantic/src/static_eval/machine.rs#L3999-L4021`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/machine.rs#L3999-L4021):
   - Replace legacy `charge_variable_work(input_bits)` and ad-hoc byte charge with the shared `static_binary_cost`.
4. **Differential Cost Tests**:
   - Add unit tests asserting that evaluating `a + b`, `a * b`, `a == b` produces identical fuel and bytes in both AST and Canonical execution.

#### Verification
- Focused test: `cargo test -p telos-semantic --test semantic static_binary_cost_parity`.

---

### T4 — Memo Determinism & Zero-Copy Re-entrancy (BUD-04)

#### Purpose
Ensure memo replays produce identical `BudgetReport` diagnostics to cold execution, and eliminate $O(n^2)$ unmetered work during nested evaluator invocations.

#### Concrete Changes
1. **Add `can_charge_cost` to `StaticEvalBudget`** in [`telos-semantic/src/static_eval/budget.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/budget.rs):
   ```rust
   pub fn can_charge_cost(&self, cost: StaticEvalCost) -> Result<(), BudgetReport> {
       let fuel = self.usage.fuel.checked_add(cost.fuel)...;
       if fuel > self.limits.max_fuel { return Err(...); }
       let bytes = self.usage.semantic_bytes.checked_add(cost.semantic_bytes)...;
       if bytes > self.limits.max_semantic_bytes { return Err(...); }
       ...
       Ok(())
   }
   ```
2. **Cold Fallback on Failing Memo Hit** in [`telos-semantic/src/static_eval/machine.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/machine.rs):
   - When looking up an application or callable memo entry:
     ```rust
     if let Some(memoized) = self.lookup_memo(&key) {
         if self.static_budget.can_charge_cost(memoized.cost).is_ok() {
             self.replay_memo_cost(memoized.cost)?;
             return Ok(memoized.result);
         }
         // If replay would exceed budget: do NOT charge, ignore memo entry,
         // and fall through to cold execution. Cold execution will chronologically
         // hit and report the exact first exhausted dimension.
     }
     ```
3. **Eliminate Memo Cloning** in [`telos-semantic/src/static_eval/machine.rs#L2280-L2295`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/machine.rs#L2280-L2295):
   - Replace `sub_evaluator.application_memo = self.application_memo.clone();` with:
     ```rust
     sub_evaluator.application_memo = std::mem::take(&mut self.application_memo);
     ```
   - Restore after sub-evaluation: `self.application_memo = sub_evaluator.application_memo;`.
   - Apply same pattern to `active_applications` and `active_application_index` if applicable.

#### Verification
- Focused test: `cargo test -p telos-semantic --test semantic memo_failure_report_parity`.

---

### T5 — Harden Residual & Reflection Resource Accounting (BUD-05)

#### Purpose
Ensure structural reflection and symbolic residual creation cannot construct unbounded unmetered semantic graphs.

#### Concrete Changes
1. **Meter Structural Reflection Projector** in [`telos-semantic/src/structural_reflection.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/structural_reflection.rs):
   - Update `StructuralReflectionProjector` to receive `&mut StaticEvalBudget` and `&CancellationToken` (or `&mut StaticValueBuilder`).
   - Every product/sum projection loop over variants or fields must check cancellation and charge fuel per item.
   - All manufactured reflection values (Pack, Variant, Symbol, Int) must be charged to semantic bytes.
2. **Consolidate Residual Costing** in [`telos-semantic/src/static_eval/residual.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/residual.rs):
   - Replace the simplistic `units * 8 + 32` formula in `StaticEvalBudget::charge_before_lookup` with explicit shape calculation:
     - Count exact bytes for String/Symbol record keys.
     - Count pack labels and labeled value vectors.
     - Count match arms and specialization environment bindings.

#### Verification
- Focused test: `cargo test -p telos-semantic --test semantic structural_reflection_metering`.

---

### T6 — Host Work Bounds & Cancellation Auditing (BUD-06)

#### Purpose
Establish cooperative cancellation guarantees for long host operations, preventing dependency code from triggering un-cancellable host computations.

#### Concrete Changes
1. **Cap Non-Cooperative Host Operations**:
   - Define a maximum single-operation operand threshold in [`const_native_cost.rs`](file:///Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/const_native_cost.rs) (e.g. max 1,000,000 bits for one-shot BigInt multiplication or decimal string conversion without intermediate chunk checkpoints).
   - If exceeded, return `StaticEvalOutcome::BudgetExceeded` or run with chunked cancellation checks.
2. **Audit Pattern Matching Cancellation**:
   - Audit `PatternResolution::Or`, `PatternResolution::List`, and candidate searches to guarantee cancellation checkpoints before recursive evaluation.

#### Verification
- Focused test: `cargo test -p telos-semantic --test semantic cancellation_long_host_ops`.

---

### T7 — Source-Denied Artifact & Reproducer Certification (BUD-07)

#### Purpose
Establish full cross-layer verification across source-denied artifact loading and fresh profile measurements.

#### Concrete Changes
1. **Verify Source-Denied Test Execution**:
   - Run [`parse_kernel_static_consumer_reduces_from_source_denied_provider_artifact`](file:///Users/altunhasanli/telos-lang/telos/telos-core/tests/core/modules/static_callable_artifact.rs#L478).
   - Add equivalent source-denied test for `semver` and `measure` static callables.
2. **Refresh Parser Reproducer Baseline**:
   - Build current `telos-cli` and `archon` binaries.
   - Run `packages/parse-kernel/tests/projects/static-budget-reproducer/` under `TELOS_STATIC_EVAL_METRICS=1`.
   - Record updated metric profile in documentation.
3. **Classify All Residual Failures**:
   - Review all failures under A/B/C/D taxonomy; verify 0 category A/B defects remain.

#### Verification
- Focused test: `RUSTFLAGS='' cargo test -p telos-core --test core static_callable_artifact`.

---

## 19. Decision Gate G1 — Checkpoint Acceptance

Upon completion of Tasks T1–T7:
1. Verify that all 8 coverage dimensions (CV-01 through CV-08) pass.
2. Confirm that no evaluator path calls unmetered `StaticValueStore::intern_*`.
3. Confirm that cold and warm memoized runs yield identical `BudgetReport` outcomes under failing limits.
4. Update implementation documentation caveats in `static-callable-architecture.md`, `static-value-architecture.md`, and `const-native-architecture.md`.
5. Generate `<PROGRAM>.C1.P1-walkthrough.md` and `<PROGRAM>.C1.P1-handoff.md`.

---

## 20. Post-Checkpoint Hardening Roadmap

### Aggregate Compile-Time Static Evaluation Limit
The current architecture bounds evaluation per static definition root. To prevent dependency denial-of-service via thousands of constants each exhausting near-maximum fuel, add a package/module-level aggregate static resource governor:
```text
Root Static Evaluation Limit (per constant/callable)
              +
Package Aggregate Static Work Governor
              +
Global Compiler Cancellation Authority
```
This is a compiler configuration policy and will be tracked for subsequent hardening checkpoints.
