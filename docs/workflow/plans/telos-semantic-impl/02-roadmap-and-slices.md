# 02 — Implementation Roadmap & Vertical Slices

This roadmap reconciles the existing `C0–C8` checkpoint framework with the current 17.7k-LOC codebase and the locked decisions in [`04-decisions-register.md`](./04-decisions-register.md). Every slice is a **vertical, testable unit** bound to an explicit program gate (`G0–G5` in [`05-self-hosted-ecosystem.md`](./05-self-hosted-ecosystem.md)).

---

## Phase Overview

| Slice | Name | Priority | Program Gate / Milestone |
|---|---|---:|---|
| **S0** | Unblock Compilation & Qualify Runtime Suite | **P0 (Now)** | **G0:** Green in-tree `archon check` + `archon test --test runtime` |
| **S1** | Unify Decision & Proof Evaluator + Authority Hardening | **P0** | **G1 / SEM-PROOF:** Single-pass proof-producing kernel |
| **S2** | Complete Ordinary Relation Algebra (Equivalence, Bounds, Records) | **P0–P1** | Full C3 relation completeness (exact Rust parity) |
| **S3** | Unified `SemanticProofStore` + Generic & Conditional Conformance | **P1** | **G2:** Environment-Aware Semantic Proof Search |
| **S4** | First-Class Refutations & Associated-Type Projections (`T::Assoc`) | **P1** | Certified negative proofs + conformance-backed normalization |
| **S5** | Solver-Local Proper-Type Inference & Generic Calls | **P2** | **G3:** C4 inference with zero `TypeStore` leakage |
| **S6** | Incremental Bidirectional Body Checking & Overload Dispatch | **P3** | C5 executable semantic frontend (profiles B1–B12) |
| **S7** | Query Runtime, Memoization & Cross-Generation Incrementality | **P4** | **G4:** C6a (in-gen memo) → C6b (incremental invalidation) |
| **S8** | Structured Diagnostics, Bounded Traces, Differential Parity & Self-Analysis | **P5–P8** | **G5:** C7 differential oracle + C8 deterministic self-analysis |

---

## Detailed Slice Breakdown

### Slice S0 — Unblock Compilation & Qualify Runtime Suite (Immediate — Gate G0)
- **Locked ADRs:** `ADR-01`, `ADR-02`.
- **Files:**
  - Package: `packages/telos-semantic/src/types/alias_template.telos`, `packages/telos-semantic/src/types/relation.telos`.
  - Compiler/Host: `telos-core/src/modules/compile.rs:2330`, `telos-semantic/src/types/outcome.rs`, `telos-semantic/src/checker/iteration.rs` (+ match pattern/exhaustiveness), `archon/src/cli.rs` & workspace loader.
- **Tasks:**
  1. Fix `candidate.key` → `candidate.ordinal` in `alias_template.telos:249`; verify whether `match.analysis.blocked` (lines 232, 250) disappears or requires a Rust match-coverage fix.
  2. Fix Rust `for`-loop / match scrutinee associated-type normalization for `I |= Iterate<Item = Relation>` with a Rust regression test; defensively qualify `Relation::*` patterns in `relation.telos`.
  3. Align `telos-core/src/modules/compile.rs:2330` package compilation budget with `semantic_lowering.rs` / `artifact/validate.rs` and expose `--semantic-budget <N>` / `TELOS_SEMANTIC_BUDGET` in `archon`.
  4. Resolve `packages/universe/Archon.toml` reserved-namespace rejection for in-tree `archon check`.
  5. Run `archon check` and `archon test --test runtime` across all 21 suites, check `packages/telos` unified facade status, and log baseline step count & timing.
- **Exit Gate (G0):** In-tree `archon check` and all 21 runtime test suites pass with zero `/tmp` workspace hacks; compiler/host fixes are in cleanly separated commits.

---

### Slice S1 — Unify Decision & Proof Evaluator + Authority Hardening (Gate G1 / SEM-PROOF)
- **Locked ADRs:** `ADR-04` (Step 1), `ADR-06`.
- **Files:** `src/types/relation.telos`, `src/types/derive.telos`, `src/types/proof.telos`, `src/constraint/environment.telos`, `src/session.telos`.
- **Tasks:**
  1. Consolidate `relation.telos` and `derive.telos` into a single internal evaluator parameterized by `EvaluationMode` (`DecisionOnly` vs `Derivation`), keeping public `SemanticSession` and low-level APIs intact.
  2. Embed `EnvironmentCompleteness` (`Complete` | `Incomplete(blockedDeclarations)`) directly in `ConstraintEnvironment` and propagate it across `extendConstraintEnvironment`.
  3. Audit every `Refuted` path (callable arity with defaults/rest, invariant args, `Error` recovery identity, nominal hierarchy completeness) and enforce that `Incomplete` environments never emit `Refuted`/`Missing`.
  4. Introduce structured `AuthorityRequirement` replacing stringly `MissingAuthority(String)` in `RelationBlock`.
  5. Add decision-vs-derivation equivalence tests + adversarial fixtures `A01`, `A02`, `A03`, `A04`, `A10`, `A11`, `A13`, `A14`.
- **Exit Gate (G1):** Zero duplicated relation logic; `DecisionOnly` and `Derivation` agree on 100% of test cases; `proofs.size == 0` after `DecisionOnly` queries.

---

### Slice S2 — Complete Ordinary Relation Algebra
- **Locked ADRs:** `ADR-03`, `ADR-05`.
- **Files:** `src/types/relation.telos`, `src/types/row.telos`, `src/types/normalization.telos` (new), `tests/record_relation_test.telos` (new).
- **Tasks:**
  1. **Parameter Bounds:** Full transitive/symmetric reasoning over `T <: U`, `T <: Foo`, `Foo <: T`, `T ≡ U` in `ConstraintEnvironment`, with cycle detection and proof emission (`Assumption` + `Transitivity`).
  2. **Semantic Equivalence (`ADR-03`):** Implement dedicated `equivalentInEnvironment` (canonical identity + alias normalization + symmetric/transitive `SemanticConstraint::Equivalent` closure + structural congruence; isolate `Dynamic`/`Error`; do NOT blindly equate with `A <: B ∧ B <: A`).
  3. **Records & Rows (`ADR-05`):** Implement Rust's exact canonical key-order merge walk (`telos-semantic/src/types/relation.rs:2255–2570`): **no width subtyping on closed records**, `Optional` vs `Required` presence checks, covariant field types, `Anonymous` open-tail key/value checks, and `Parameter`/`Projection` tail blocking.
- **Exit Gate:** Parameter-bound transitivity, dedicated equivalence, and closed/open record-row relations pass full proof-DAG and negative-authority tests with Rust parity.

---

### Slice S3 — Unified `SemanticProofStore` + Generic & Conditional Conformance (Gate G2)
- **Milestone:** **Environment-Aware Semantic Proof Search** (`Γ = { T |= Printable } ⊢ Box<T> |= Printable`).
- **Locked ADRs:** `ADR-04` (Step 2).
- **Files:** `src/proof/` (new unified arena migrating `types/proof.telos`), `src/conformance/discovery.telos` (new), `src/conformance/matching.telos` (new), `src/conformance/proof.telos`, `src/conformance/witness.telos`, `src/session.telos`.
- **Tasks:**
  1. Generalize `RelationProofStore` → `SemanticProofStore` (`SemanticProofId`, `SemanticJudgment { Subtype, Equivalent, Conforms }`, `SemanticProofRule`, `SemanticProofPremise(role, proof)`).
  2. Build indexed candidate discovery (`byTrait`, `byNominalTarget`, plus partial-header unresolved candidates) with explicit completeness metadata.
  3. Implement generic implementation pattern matching reusing `TypeSubstitution` (`impl<T> P for Box<T>` vs `Box<Int>` → `T ↦ Int`).
  4. Instantiate implementation `where` constraints and discharge them recursively through the shared evaluation context (shared cycle stack, memoization, step budget, and `EnvironmentCompleteness`).
  5. Upgrade `witness.telos` to instantiate generic trait/impl member signatures via `TypeSubstitution`, check compatibility via the relation engine, and fix the exact-witness-with-blocked-competitor completeness gap (`A07`).
  6. Wire `Concrete <: any Protocol` in the relation evaluator to delegate to conformance authority; expose `session.proveConformance(env, subject, requirement)` and `session.deriveConformance(...)`.
- **Exit Gate (G2):** Recursive conditional conformance (`List<List<Int>> |= Hash`, `Box<T> |= Printable` under `T |= Printable`) proves in `SemanticProofStore`; circular conformance (`A05`) blocks as `DependencyCycle`; coherence conflicts and unresolved competitors (`A06`, `A07`) never produce false `Proven`.

---

### Slice S4 — First-Class Refutations & Associated-Type Projections
- **Files:** `src/proof/refutation.telos` (new), `src/types/projection.telos` (new), `src/types/normalization.telos`.
- **Tasks:**
  1. Introduce first-class `SemanticRefutation` for certified negative paths (closed tuple/record mismatch, invariant argument mismatch, complete nominal hierarchy absence, necessary-premise refutation).
  2. Implement canonical associated-type projection (`T::Item`) formation, conformance-backed binding lookup, instantiation, and normalization (including `A12`: unresolved projection inside invariant generic arg returns `Blocked`, never `Refuted`).
- **Exit Gate:** Mixed subtype + conformance proofs and certified refutations live in one inspectable arena; `T::Item` resolves strictly through conformance authority.

---

### Slice S5 — Solver-Local Proper-Type Inference & Generic Calls (Gate G3)
- **Files:** `src/inference/` (`variable.telos`, `term.telos`, `constraint.telos`, `solver.telos`, `materialize.telos`).
- **Tasks:**
  1. Introduce `InferVariableId` and `SolverTerm` strictly outside `TypeStore`.
  2. Implement deterministic proper-type constraint solver (equality, occurs check, rigid/flexible distinction, lower/upper bounds, deferred conformance obligations).
  3. Materialize solved substitutions into canonical `TypeStore` and verify every discharged obligation through the semantic kernel.
  4. Implement generic callable instantiation (`identity(42)`, `parse<T>(x) where T |= Parseable`).
- **Exit Gate (G3):** Generic call inference solves and verifies obligations with zero `InferVariableId` leakage into `TypeStore`.

---

### Slice S6 — Incremental Bidirectional Body Checking & Overload Dispatch
- **Files:** `src/checking/` (`context.telos`, `expression.telos`, `statement.telos`, `callable.telos`, `invocation.telos`, `pattern.telos`, `flow.telos`, `product.telos`).
- **Tasks:** Implement in strict profile order:
  - **B1–B4:** Literals, identifiers, local bindings, blocks, returns, explicitly typed calls.
  - **B5–B7:** Generic calls (via S5), member access, constructors/data variants.
  - **B8–B10:** Branches/control-flow joins, pattern matching + `FlowEnvironment` narrowing, closures/contextual typing.
  - **B11–B12:** Overloaded calls & dispatch ranking, remaining executable constructs.
- **Exit Gate:** Sparse typed products (`ExpressionTypeMap`, `ResolvedCallMap`, `SelectedMemberMap`) check substantial functions without cloning parser ASTs.

---

### Slice S7 — Query Runtime, Memoization & Incrementality (Gate G4)
- **Files:** `src/query/` (`key.telos`, `context.telos`, `budget.telos`, `store.telos`, `dependency.telos`, `invalidation.telos`).
- **Tasks:**
  - **S7a (In-Generation):** Session-owned `QueryStore` with active stack, cycle detection, dependency tracking, and authority-aware memoization (`A03`: budget exhaustion never poisons larger-budget queries).
  - **S7b (Cross-Generation):** Stable source identities, input/dependency fingerprints, selective invalidation including negative-authority invalidation (`A08`: adding a new `impl` invalidates prior `Missing`).
- **Exit Gate (G4):** Incremental re-analysis after single-file edits agrees 100% with fresh cold analysis.

---

### Slice S8 — Diagnostics, Bounded Tracing, Differential Parity & Self-Analysis (Gate G5)
- **Files:** `src/trace/`, `src/diagnostic.telos`, differential oracle harness, self-analysis qualification suite.
- **Tasks:**
  1. Add structured diagnostics referencing proof/refutation IDs and source spans (`A15`).
  2. Add optional bounded `SemanticTraceEvent` recording with an independent `traceBudget` (`A09`).
  3. Build Rust-vs-Telos normalized semantic differential oracle across micro-fixtures → `packages/telos-parser` → `packages/telos-semantic` → `packages/http` / `examples/ecom` → selected `packages/universe` modules.
  4. Verify `packages/telos` unified facade integration and run deterministic self-analysis (`run1 == run2` on `packages/telos-semantic`).
- **Exit Gate (G5):** Zero unresolved `SemanticDisagreement` against Rust on the certified profile; deterministic self-analysis passes byte-identically.

---

## Explicit Non-Goals (Deferred Until Prerequisites Mature)

- **Do NOT start body checking (S6)** before S1–S5 are stable.
- **Do NOT implement variadic packs (`*Ts`, `**Ls`, `***Cs`) or open tuple/rest callable relations** until ordinary proper-type inference (S5) is rock-solid.
- **Do NOT implement structural protocols** before generic/conditional conformance (S3) is complete.
- **Do NOT embed English prose rendering in `packages/telos-semantic`:** keep structured evidence in the kernel; explanation/pretty-printing belongs in `packages/typing` / `examples/telos-typing`.
- **Do NOT prematurely rewrite `Nominal` arguments to `SemanticArgument`** until a concrete static-value or pack vertical slice requires it.
- **Do NOT add compiler-migration FFI or Rust-lowering coupling** until Gate G5 (differential parity + deterministic self-analysis) is certified.
