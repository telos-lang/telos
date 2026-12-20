# 04 — Architectural Decisions Register (ADRs)

All architectural decisions below are **locked in and grounded in live source inspection** of both `packages/telos-semantic` and the normative Rust compiler (`telos-semantic/`, `telos-core/`, `archon/`). Implementers should treat Part A and Part B as authoritative contracts.

---

## Part A — Foundational Invariants (Ratified)

| ID | Decision | Implementer Contract |
|---|---|---|
| **ADR-R1** | Semantic parity with Rust, not line-by-line Rust porting. | Match Rust's normative semantic outcomes; do not copy Rust ownership/cache structures or compiler-driver plumbing. |
| **ADR-R2** | Enrich existing abstractions (`TypeStore`, `SemanticType`, `Analysis<T>`, `Relation`, `ConformanceProof`, `SemanticSession`, `ConstraintEnvironment`). | Do not introduce parallel duplicate ADTs (e.g., no second `TypingProposition` enum alongside `SemanticConstraint`). |
| **ADR-R3** | Typed, arena-owned proof DAG with `PremiseRole` edges. | Never return recursively owned proof trees or positional `List<ProofId>` arrays; always use typed premise roles. |
| **ADR-R4** | `InferVariableId` / `SolverTerm` are strictly solver-local. | Never intern transient inference variables into `TypeStore`. Only materialized, verified solutions enter `TypeStore`. |
| **ADR-R5** | Proofs and traces are separate products with separate budgets. | Failed search branches go to `TraceRecorder`, never into a `Proven` proof DAG. Trace exhaustion never alters a semantic decision. |
| **ADR-R6** | Sparse syntax-ID-keyed body-checking products. | Never clone `telos-parser` ASTs into a giant typed AST. Key maps (`ExpressionTypeMap`, `ResolvedCallMap`, etc.) by parser syntax IDs. |

---

## Part B — Locked Implementation Decisions (`ADR-01`–`ADR-06`)

### ADR-01: Compiler & Host Fixes Scope — **LOCKED: Fix In-Branch in Cleanly Separated Commits**

- **Context & Live Evidence:**
  Unblocking `packages/telos-semantic` requires fixes outside `packages/telos-semantic`:
  1. `packages/telos-semantic/src/types/alias_template.telos:249` has a genuine package bug: `const dependent = (ordinal: candidate.key, definition: definition)` where `candidate` is `(ordinal: Int, definition: TypeAliasDefinition)` (no `.key` field). Meanwhile lines `232` and `250` emit `error[match.analysis.blocked]`.
  2. `packages/telos-semantic/src/types/relation.telos:62–63` and `86–87` emit `error[match.pattern_unresolved]` on `Blocked(reason)` inside `for relation in source` where `I |= Iterate<Item = Relation>`. Because `I::Item` is not normalized to `Relation` before match-pattern owner resolution, bare `Proven`/`Refuted` silently decay into catch-all pattern variables while `Blocked(reason)` errors.
  3. `packages/universe/Archon.toml` declares `namespace = "universe"`, triggering `ARCHON-MANIFEST-RESERVED-NAMESPACE` (`archon/src/cli.rs:1287`, `archon/src/scaffold.rs:153`) when running `archon check` from the repository workspace root.
- **Decision:** Fix compiler and Archon host blockers directly on `codex/semantic-proof-kernel-20261219` in **cleanly separated commits** (`fix(compiler): ...`, `fix(archon): ...`) distinct from `feat(telos-semantic): ...` commits.
- **Why Not Workarounds Only:** Working around `Iterate<Item = Enum>` in Telos source leaves a real associated-type normalization bug in the Rust compiler and forces unnatural idioms across all self-hosted Telos packages; keeping `/tmp` workspace hacks prevents fast, reliable CI/dev iteration.
- **Implementer Checklist:**
  - [ ] Fix `candidate.key` → `candidate.ordinal` in `alias_template.telos:249`; re-run `archon check` to see if `match.analysis.blocked` resolves or requires a fix in `telos-semantic/src/checker/exhaustiveness.rs`.
  - [ ] Fix `for`-loop / match scrutinee associated-type normalization (`telos-semantic/src/checker/iteration.rs` + pattern resolution) so `I |= Iterate<Item = Enum>` resolves enum variants cleanly; add a Rust unit regression test.
  - [ ] Defensively qualify `Relation::Proven`, `Relation::Refuted`, and `Relation::Blocked(reason)` in `relation.telos:59–90`.
  - [ ] Fix Archon workspace check so `archon check --manifest-path packages/telos-semantic/Archon.toml` succeeds in-tree without rejecting unrelated `packages/universe`.

---

### ADR-02: Rust Host `QueryBudget` Policy — **LOCKED: Align Package Compilation Budget + Add CLI/Env Override**

- **Context & Live Evidence:**
  `telos-semantic/src/types/outcome.rs:169` sets `QueryBudget::default().max_steps = 10_000` (temporarily bumped to `100_000` in the dirty working tree). However, inspecting `telos-core` reveals an internal inconsistency:
  - `telos-core/src/modules/semantic_lowering.rs:3934` already uses `QueryBudget::new(1_000_000)`.
  - `telos-core/src/artifact/validate.rs:1087` already uses `QueryBudget::new(1_000_000)`.
  - `telos-core/src/modules/compile.rs:2330` and `telos-semantic/src/session.rs:2316/2338/2483` still pass `QueryBudget::default()` (`10_000`), which exhausts at `10001` on 12k-LOC `packages/telos-semantic`.
- **Decision:**
  1. Align package-level compilation (`telos-core/src/modules/compile.rs:2330`) with a realistic package budget (e.g., `100_000`–`1_000_000`, consistent with `semantic_lowering.rs` and `artifact/validate.rs`) rather than relying on an ad hoc dirty edit to `outcome.rs`.
  2. Expose `--semantic-budget <N>` (and `TELOS_SEMANTIC_BUDGET` env var) in `archon` CLI (`check`, `test`, `build`) so large packages, benchmarks, and tight-budget tests can configure budgets explicitly without recompiling Rust.
  3. Capture actual step count when checking `packages/telos-semantic` in S0 to confirm linear scaling and rule out accidental quadratic query loops.
- **Implementer Checklist:**
  - [ ] Revert the ad hoc `outcome.rs` edit or set an intentional documented default while updating `compile.rs:2330` to accept the configured package budget.
  - [ ] Thread `--semantic-budget` / `TELOS_SEMANTIC_BUDGET` from `archon` CLI into package compilation.
  - [ ] Record the actual step count for `packages/telos-semantic` (`check` and `test --test runtime`) in S0 verification notes.

---

### ADR-03: Semantic Equivalence Semantics (`Γ ⊢ A ≡ B`) — **LOCKED: Dedicated Equivalence Relation (No Blind Mutual Subtyping)**

- **Context & Live Evidence:**
  - In Rust `telos-semantic/src/types/relation.rs:2145–2188`, `Dynamic` does **not** return `Proven` in subtyping; it returns `RelationOutcome::DynamicBoundary(DynamicBoundaryObligation)`.
  - In `packages/telos-semantic/src/signature/constraint_semantic.telos`, `SemanticConstraint::Equivalent(left, right)` is already a first-class proposition.
  - Currently `equivalentInEnvironment` only checks `store.same(left, right)` and direct lexical assumption lookup, blocking on everything else.
- **Decision:** Define semantic equivalence (`Γ ⊢ A ≡ B`) through **dedicated equivalence rules**, NOT `A <: B ∧ B <: A`:
  1. **Canonical identity:** `store.same(left, right)` → `Proven(CanonicalEquivalent)` (except `SemanticType::Error`, whose recovery identity must be tracked separately from certified theorems).
  2. **`Dynamic` / `Error` isolation:** If either side is `Dynamic`, never return `Proven` or `Refuted`; return `Blocked(Unsupported("dynamic boundary"))` (or a dedicated dynamic-boundary outcome when modeled).
  3. **Lexical assumption closure:** Symmetric + transitive closure over `SemanticConstraint::Equivalent` in `ConstraintEnvironment`, guarded by the active query stack (cycle detection) and emitting `EquivalentAssumption` / `EquivalentSymmetry` / `EquivalentTransitivity` proof nodes.
  4. **Alias normalization & structural congruence:** Recursively check congruence across `Tuple`, `Callable`, `Record` (canonical keys + presence + tails), and `Nominal` (same declaration + pairwise `equivalent` type arguments), without falling back to one-way subtyping.
  5. Defer gated mutual-subtyping equivalence (`A <: B ∧ B <: A` on pure proper-type fragments) unless S8 differential testing reveals a normative case requiring it.
- **Implementer Checklist:**
  - [ ] Add `EquivalentSymmetry`, `EquivalentTransitivity`, and structural equivalence proof rules to `RelationProofRule` (later `SemanticProofRule`).
  - [ ] Add cycle-safe transitive equivalence tests (`T ≡ U`, `U ≡ V` ⇒ `T ≡ V`; `T ≡ U`, `U ≡ T` terminates cleanly; `Dynamic ≡ Int` blocks).

---

### ADR-04: Unifying `RelationProofStore` → `SemanticProofStore` — **LOCKED: Single-Pass Evaluator in S1, Unified Proof Arena at S2→S3 Boundary**

- **Context & Live Evidence:**
  - `src/types/relation.telos` (797 LOC) and `src/types/derive.telos` (839 LOC) currently run **two separate traversals** (decision first, then proof reconstruction).
  - `src/conformance/proof.telos` returns a flat `ConformanceEvidence` (`Assumed` | `Implementation`), which cannot represent recursive generic/conditional conformance derivations (`Box<T> |= Printable` via `impl<U>` + `T |= Printable`).
- **Decision:** Execute a clean two-step evolution with zero throwaway code:
  1. **Step 1 (Slice S1):** Unify `relation.telos` and `derive.telos` into one parameterized evaluator (`EvaluationMode::DecisionOnly | EvaluationMode::Derivation`) writing to `RelationProofStore`. `DecisionOnly` allocates **0** proof nodes.
  2. **Step 2 (S2→S3 boundary, before implementing generic conformance):** Generalize `RelationProofStore` → `SemanticProofStore` in `src/proof/`:
     ```telos
     export data SemanticProofId(_ raw: Int)

     export data SemanticJudgment {
       Subtype(_ env: ConstraintEnvironmentId, _ lower: SemanticTypeId, _ upper: SemanticTypeId)
       Equivalent(_ env: ConstraintEnvironmentId, _ left: SemanticTypeId, _ right: SemanticTypeId)
       Conforms(_ env: ConstraintEnvironmentId, _ subject: SemanticTypeId, _ requirement: TraitRequirementRef)
     }

     export data SemanticProofPremise(
       _ role: SemanticProofPremiseRole,
       _ proof: SemanticProofId,
     )

     export data SemanticProofNode(
       _ judgment: SemanticJudgment,
       _ rule: SemanticProofRule,
       _ premises: List<SemanticProofPremise>,
     )
     ```
  3. Generic/conditional conformance (S3) and existential subtyping (`Concrete <: any Protocol`) emit directly into `SemanticProofStore` from day one—no throwaway `ConformanceProofStore`.
- **Implementer Checklist:**
  - [ ] In S1, delete duplicated rule-matching loops in `derive.telos` by routing both `session.subtype` and `session.deriveSubtype` through the unified evaluator.
  - [ ] Add a decision-vs-derivation equivalence test asserting identical `Proven`/`Refuted`/`Blocked` outcomes across every relation test case, plus `proofs.size == 0` after `DecisionOnly` queries.
  - [ ] Before starting S3 conformance matching, migrate `RelationProofStore` → `SemanticProofStore` with `SemanticJudgment::Conforms`.

---

### ADR-05: Record-Row Subtyping Semantics — **LOCKED: Exact Normative Parity with Rust `telos-semantic/src/types/relation.rs:2255–2570`**

- **Context & Live Evidence:**
  Direct inspection of Rust `telos-semantic/src/types/relation.rs:2255–2570` (`check_record_row_subtype`, `check_fixed_field_against_tail`, `check_absent_optional_field`, `check_record_tail_subtype`) establishes Telos's exact normative contract. **Crucially, Telos does NOT have width subtyping on closed records.**
- **Decision:** Implement the exact Rust merge-walk specification in Slice S2:
  1. **Canonical merge walk** over `sub_row.fields` and `sup_row.fields` (already sorted by canonical `SemanticFieldKey`):
     - **Equal key (`sub.key == sup.key`):**
       - If `sup.presence == Required` and `sub.presence == Optional` → **`Refuted`**.
       - Otherwise check field value types **covariantly**: `sub.fieldType <: sup.fieldType`.
     - **Source-only key (`sub.key < sup.key`, or trailing `sub` fields):**
       - `sup.tail == Closed` → **`Refuted`** (no width subtyping on closed records!).
       - `sup.tail == Anonymous(remainder)` → check key-domain membership (`sub.key ∈ remainder.keyType`); if `Unconstrained`, `Proven`; if `Typed(expected)`, check `sub.fieldType <: expected`.
       - `sup.tail == Parameter(_) | Projection(_)` → **`Blocked`**.
     - **Target-only key (`sub.key > sup.key`, or trailing `sup` fields):**
       - If `sup.presence == Required` → **`Refuted`**.
       - If `sup.presence == Optional`:
         - `sub.tail == Closed` → **`Proven`**.
         - `sub.tail == Anonymous(remainder)` → check key-domain membership: if `Refuted` (key excluded from remainder), **`Proven`**; if `Proven` and `Typed(val)`, check `val <: sup.fieldType`; if `Proven` and `Unconstrained`, **`Refuted`**; otherwise propagate `Blocked`.
         - `sub.tail == Parameter(_) | Projection(_)` → **`Blocked`**.
  2. **Tail compatibility (`check_record_tail_subtype`):**
     - `sup.tail == Closed`: `sub.tail == Closed` → `Proven`; any other `sub.tail` → `Refuted`.
     - `sup.tail == Anonymous(supRem)`: `sub.tail == Closed` → `Proven`; `sub.tail == Anonymous(subRem)` → `subRem.keyType <: supRem.keyType` AND value-type compatibility (`Typed <: Typed`, `Typed <: Unconstrained`, `Unconstrained <: Unconstrained` ⇒ `Proven`; `Unconstrained <: Typed` ⇒ `Refuted`); `Parameter | Projection` → `Blocked`.
     - `sup.tail == Parameter(p)` / `Projection(p)`: identical `sub.tail` → `Proven`; otherwise `Blocked`.
  3. **Proof Rules:** Emit `RecordCompatibility` with typed premise roles `RecordField(key)` and `RecordTail`.
- **Implementer Checklist:**
  - [ ] Implement canonical key-order merge walk in `src/types/relation.telos` (using `src/types/row.telos`).
  - [ ] Add dedicated `tests/record_relation_test.telos` covering: closed exact match (`Proven`), closed extra source field (`Refuted`), closed optional target absent (`Proven`), optional source vs required target (`Refuted`), open anonymous tail admitting extra source fields (`Proven`), and parameter/projection tails (`Blocked`).

---

### ADR-06: `ConstraintEnvironment` Completeness & Negative Authority — **LOCKED: Embed `EnvironmentCompleteness` Directly**

- **Context & Live Evidence:**
  `src/constraint/environment.telos:123–145` filters `SemanticConstraintAuthority` to `Analysis::Ready` entries and drops `Blocked`/`Invalid` entries, relying on callers to separately remember to check `SemanticConstraintAuthority` before publishing `Refuted` or `Missing`.
- **Decision:** Make negative-authority soundness self-enforcing by embedding completeness directly into `ConstraintEnvironment`:
  ```telos
  export data EnvironmentCompleteness {
    Complete
    Incomplete(_ blockedDeclarations: List<DeclarationId>)
  }

  export data ConstraintEnvironment(
    _ id: ConstraintEnvironmentId,
    _ owner: DeclarationId,
    _ parent: Option<ConstraintEnvironmentId>,
    _ assumptions: List<ConstraintAssumption>,
    _ completeness: EnvironmentCompleteness,
  )
  ```
  - `declarationConstraintEnvironment` inspects all entries for `owner`; any `Analysis::Blocked(_)` or `Analysis::Invalid(_)` entry sets `Incomplete([owner])`.
  - `extendConstraintEnvironment` merges `parent.completeness` with the child declaration's entries so incompleteness always propagates downward through lexical scopes.
  - The unified evaluator checks `environment.completeness` before any parameter-bound or conformance query may return `Refuted` or `Missing`: if `Incomplete`, it returns `Blocked(MissingAuthority(AuthorityRequirement::ConstraintCompleteness(...)))`.
- **Implementer Checklist:**
  - [ ] Add `EnvironmentCompleteness` to `src/constraint/environment.telos` and propagate it in `declarationConstraintEnvironment` and `extendConstraintEnvironment`.
  - [ ] Update `tests/constraint_environment_test.telos` with a regression test proving that an incomplete parent environment propagates `Incomplete` to a child environment and prevents a premature negative result.
