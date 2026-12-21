# Implementer Handoff — `packages/telos-semantic`

## Workspace & Scope
- **Worktree:** `/Users/altunhasanli/telos-lang/.worktrees/semantic-proof-kernel`
- **Branch:** `codex/semantic-proof-kernel-20261219` (base `bfd749693`)
- **Primary Target:** `packages/telos-semantic` (11,999 src LOC + 5,683 test LOC = 17,682 LOC)
- **Full Authority:** You are authorized to fix Rust compiler and `archon` host blockers outside `packages/telos-semantic` (`telos-semantic/`, `telos-core/`, `archon/`) in **cleanly separated `fix(compiler):` / `fix(archon):` commits**, distinct from `feat(telos-semantic):` commits.
- **Authoritative Plan:** `docs/workflow/plans/packages/telos-semantic/implementation/` — read `README.md`, `04-decisions-register.md`, `00-blockers-and-triage.md`, and `02-roadmap-and-slices.md` before writing code.

---

## Locked Architectural Rules (Do Not Violate)
1. **Semantic parity, not Rust porting (`ADR-R1`):** Match Rust `telos-semantic` normative outcomes; do not mirror Rust ownership/cache internals.
2. **Single-pass evaluator (`ADR-04`):** Unify `src/types/relation.telos` and `src/types/derive.telos` under `EvaluationMode::DecisionOnly | Derivation`. `DecisionOnly` must allocate **0** proof nodes.
3. **Negative-authority soundness (`ADR-06`):** Embed `EnvironmentCompleteness` (`Complete` | `Incomplete`) inside `ConstraintEnvironment` and propagate parent incompleteness. Never emit `Refuted` or `Missing` under an `Incomplete` environment or from failed sufficient alternatives.
4. **Dedicated equivalence (`ADR-03`):** Implement `Γ ⊢ A ≡ B` with dedicated rules (identity, alias normalization, symmetric/transitive `SemanticConstraint::Equivalent`, structural congruence). Do **not** equate `A ≡ B` with `A <: B ∧ B <: A`; keep `Dynamic` and `Error` isolated.
5. **Exact Rust record-row semantics (`ADR-05`):** Mirror `telos-semantic/src/types/relation.rs:2255–2570` verbatim—**no width subtyping on closed records** (extra source fields are `Refuted` unless target tail is `Anonymous`).
6. **Pure `TypeStore` (`ADR-R4`):** Inference variables (`InferVariableId`, `SolverTerm`) are strictly solver-local and never enter `TypeStore`.
7. **Proofs ≠ Traces (`ADR-R5`):** Keep proof DAGs minimal; failed search branches belong only in bounded traces on an independent budget. Keep English prose rendering out of `packages/telos-semantic`.

---

## Execution Order (Start Immediately with S0)

### 1. Slice S0 — Unblock Compilation & Qualify Runtime Suite (Gate G0)
Do **not** add features before G0 is green:
- Fix `packages/telos-semantic/src/types/alias_template.telos:249` (`candidate.key` → `candidate.ordinal`) and check whether `match.analysis.blocked` (lines 232, 250) clears or requires a Rust fix in `telos-semantic/src/checker/exhaustiveness.rs`.
- Fix Rust `for`-loop / match scrutinee associated-type normalization (`telos-semantic/src/checker/iteration.rs` + pattern resolution) for `where I |= Iterate<Item = Relation>` (`relation.telos:62–63, 86–87`) with a Rust regression test, and qualify `Relation::*` patterns in `relation.telos`.
- Replace the dirty `outcome.rs` `100_000` hack cleanly: align `telos-core/src/modules/compile.rs:2330` package compilation budget with `semantic_lowering.rs` / `artifact/validate.rs` and expose `--semantic-budget <N>` / `TELOS_SEMANTIC_BUDGET` in `archon`.
- Fix `packages/universe/Archon.toml` reserved-namespace rejection so `archon check --manifest-path packages/telos-semantic/Archon.toml` runs in-tree without `/tmp` copies.
- **Gate G0:** In-tree `archon check` + all 21 `archon test --test runtime` suites pass; record baseline step count and `packages/telos` facade status.

### 2. Slice S1 — Unify Evaluator + `EnvironmentCompleteness` + Structured `AuthorityRequirement` (Gate G1)
- Collapse `relation.telos` + `derive.telos` into one evaluator (`DecisionOnly` vs `Derivation`).
- Add `EnvironmentCompleteness` to `ConstraintEnvironment` and structured `AuthorityRequirement` to `RelationBlock`.
- Audit all `Refuted` paths and land decision-vs-derivation equivalence tests + adversarial fixtures `A01–A04, A10–A11, A13–A14`.

### 3. Slice S2 — Complete Ordinary Relation Algebra
- Transitive/symmetric parameter bounds (`T <: U`, `T <: Foo`, `Foo <: T`, `T ≡ U`).
- Dedicated `equivalentInEnvironment` (`ADR-03`).
- Exact Rust record-row merge walk (`ADR-05`) + `tests/record_relation_test.telos`.

### 4. Slice S3 — Unified `SemanticProofStore` + Generic & Conditional Conformance (Gate G2)
- Migrate `RelationProofStore` → `SemanticProofStore` (`Subtype`, `Equivalent`, `Conforms`) before writing generic conformance (`ADR-04`).
- Implement indexed candidate discovery, generic pattern matching reusing `TypeSubstitution`, recursive conditional discharge, witness signature substitution (`A07`), and `Concrete <: any Protocol`.
- **Gate G2:** `Γ = { T |= Printable } ⊢ Box<T> |= Printable` and `List<List<Int>> |= Hash` prove in `SemanticProofStore`; circular conformance (`A05`) blocks as `DependencyCycle`.

### 5. Slices S4–S8 (In Strict Order)
- **S4:** First-class `SemanticRefutation` + conformance-backed associated projections (`T::Item`, `A12`).
- **S5 (G3):** Solver-local proper-type inference + generic callable instantiation.
- **S6:** Incremental bidirectional body checking (profiles `B1–B12`) with sparse syntax-ID maps.
- **S7 (G4):** In-generation memoization (`QueryStore`) → cross-generation invalidation (`A08`).
- **S8 (G5):** Structured diagnostics, bounded traces (`A09`), Rust-vs-Telos differential oracle, and deterministic self-analysis (`run1 == run2`).

---

## Explicit Do-Nots
- Do **not** start body checking (S6), variadic packs, or structural protocols before S1–S5 are green.
- Do **not** skip G0 or leave `/tmp` workspace workarounds in place.
- Do **not** weaken negative-authority contracts or hide compiler bugs behind fragile Telos-side hacks.
