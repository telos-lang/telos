# 03 — Verification, Adversarial Suite & Differential Parity

## 1. Verification Layers

Every slice in `02-roadmap-and-slices.md` must pass four concentric verification gates before advancing:

1. **Package Compilation & Runtime Tests:** `archon check` + `archon test --test runtime` in-tree with zero `/tmp` workarounds.
2. **Law-Based Invariant Tests:** Algebraic properties checked across the supported type/relation/conformance domains.
3. **Adversarial Regression Suite (`A01–A15`):** Permanent tests specifically designed to break soundness, completeness, memoization, and cycle handling.
4. **Differential & Self-Analysis Qualification (S8):** Normalized semantic comparison against Rust `telos-semantic`, culminating in deterministic self-analysis of `packages/telos-semantic`.

---

## 2. Semantic Laws to Enforce

| Domain | Required Invariants |
|---|---|
| **Identity** | Same-store `SemanticTypeId` equality; zero cross-store identity conflation. |
| **Canonicalization** | Idempotence (`canon(canon(T)) == canon(T)`); permutation invariance for unions/intersections. |
| **Substitution** | Identity substitution is a no-op; composition consistency; capture avoidance for nested binders. |
| **Relations** | Reflexivity (`A <: A` for non-error types), lattice bounds (`Never <: A <: Any`), variance laws, transitivity over lexical assumptions. |
| **Equivalence** | Symmetry (`A ≡ B ⇔ B ≡ A`), reflexivity, admitted transitivity; explicit isolation of `Dynamic`/`Error`. |
| **Decision/Proof Equivalence** | `DecisionOnly` and `Derivation` MUST return the exact same `Proven` / `Refuted` / `Blocked` outcome on every query. |
| **Negative Authority** | Every `Refuted` result has an explicit rule + complete authority; failed sufficient alternatives NEVER refute. |
| **Conformance** | Candidate discovery completeness; coherence conflicts never resolve to `Proven`; unresolved competitors block unique selection. |
| **Inference** | Zero `InferVariableId` leakage into `TypeStore`; every materialized solution discharges its obligations under the semantic kernel. |
| **Incrementality** | Cold analysis and single-edit incremental re-analysis produce identical semantic facts (including invalidated negatives). |

---

## 3. Adversarial Regression Fixtures (`A01–A15`)

| ID | Fixture Scenario | Required Outcome | Target Slice |
|---|---|---|---|
| **A01** | Same raw `SemanticTypeId(n)` allocated in two distinct `TypeStore`s | Generation/store boundary prevents cross-store identity match | S1 |
| **A02** | Same relation `T <: Animal` queried under `Γ₁` (assumed) then `Γ₂` (unassumed) | `Proven` under `Γ₁`, `Blocked` under `Γ₂`; no cache bleed | S0 / S1 |
| **A03** | Query exhausts small budget (`BudgetExhausted`), then re-runs with larger budget | Larger-budget query succeeds; small budget never poisons cache | S1 / S7 |
| **A04** | Cyclic nominal hierarchy or cyclic parameter bounds (`T <: U`, `U <: T`) | Terminates deterministically without infinite recursion | S0 / S1 |
| **A05** | Circular conditional conformance (`A |= P` requires `B |= P` requires `A |= P`) | Returns `Blocked(DependencyCycle)`, never self-justifying `Proven` | S3 |
| **A06** | Exact concrete `impl` plus unresolved/generic competitor for same trait | Returns `Blocked`, never premature unique `Proven` (already guarded in `proof.telos`) | S0 / S3 |
| **A07** | Exact member witness plus same-name member with `Blocked` signature | Blocks witness selection until competitor is resolved | S3 |
| **A08** | `Missing` conformance query followed by edit adding a matching `impl` | Negative query is invalidated and becomes `Proven` | S7 |
| **A09** | Execution trace exceeds `traceBudget` during a valid proof | Semantic decision remains `Proven`; trace is explicitly marked truncated | S8 |
| **A10** | Diamond proof structure reusing shared sub-proof `C` across branches | DAG reuses `SemanticProofId` without duplicating derivation nodes | S1 / S4 |
| **A11** | Generic superclass with substituted type parameters (`class Sub<A> is Base<List<A>>`) | Correct instantiated inheritance & proof premises | S1 |
| **A12** | Unresolved associated projection inside invariant generic argument (`Box<T::Item> <: Box<Int>`) | Returns `Blocked`, not premature `Refuted` | S4 |
| **A13** | Necessary conjunction (`allRelations`) with one `Blocked` premise followed by a `Refuted` premise | Returns `Refuted` (necessary failure dominates) | S0 / S1 |
| **A14** | Sufficient disjunction (`sufficientRelation`) where all examined alternatives are `Refuted` | Returns `Blocked`, not `Refuted` | S0 / S1 |
| **A15** | Malformed user source vs unsupported analyzer feature in the same workspace | Distinct `Invalid(diagnostics)` vs `Blocked(Unsupported(...))` | S1 / S8 |

---

## 4. Performance & Overhead Contracts

Track deterministic counters on `SemanticSession`:
- `relationQueries`, `uniqueRelationKeys`, `relationMemoHits`
- `conformanceCandidatesExamined`, `candidateMatchAttempts`, `instantiatedConditions`
- `maxActiveQueryDepth`, `proofNodesAllocated`, `sharedProofReuses`, `traceEventsRecorded`
- `blockedDistribution` (grouped by structured `AuthorityRequirement`)

**Zero-Overhead Gate for S1:** `DecisionOnly` mode MUST allocate **0** proof nodes and **0** trace events, with negligible runtime overhead compared to the pre-unification decision path.

---

## 5. Differential Parity & Self-Analysis Gate (S8)

### Corpus Progression
1. Focused semantic micro-fixtures (subtyping, variance, parameter bounds, records, generic/conditional conformance, inference).
2. `packages/telos-parser` (generic traits, functions, module surface).
3. `packages/telos-semantic` itself (recursive ADTs, arenas, constraints, sessions).
4. Practical packages (HTTP / application examples) and selected `universe` modules.

### Differential Outcome Classification
Normalize internal IDs from both Rust `telos-semantic` and Telos `packages/telos-semantic` into canonical comparable judgments and classify each case as:
- `Equal` — both agree on the normalized semantic outcome.
- `Unsupported` — Telos reports `Blocked(Unsupported(...))` on a feature outside the certified profile.
- `Blocked` — Telos conservatively blocks due to missing authority.
- `InvalidSource` — both reject malformed source.
- `SemanticDisagreement` — **release-blocking bug** (either in Telos `packages/telos-semantic` or a confirmed bug in Rust `telos-semantic`, never silently papered over).

### Self-Analysis Determinism Gate
Running `SemanticSession` over `packages/telos-semantic` twice in fresh processes MUST produce byte-identical normalized summaries:
- Declaration counts, canonical type counts, query results, diagnostics, selected implementations, and proof summaries (`run1 == run2`).
