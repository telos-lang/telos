# 01 — Target Architecture

## 1. Architectural Thesis

`packages/telos-semantic` already has ~12k LOC of strong foundational semantic representations (workspace indexing, canonical `TypeStore`, parameter domains, alias templates, substitution, hierarchy, signatures, constraints, implementations, witnesses, `SemanticSession`, and proof DAG groundwork).

The next architectural leap is **horizontal composition**: turning independent formation authorities into a single **compositional, environment-aware semantic proof engine** where relations, conformance, normalization, inference, and checking share one evaluation kernel, one proof store, one resource budget, and one query runtime.

```text
                      Parsed Telos Source (telos-parser)
                                     │
                                     ▼
                     WorkspaceIndex + WorkspaceAuthority
                                     │
                                     ▼
                              SemanticSession
              (generation boundary: owns TypeStore, Analysis,
               QueryRuntime, SemanticProofStore, Budgets)
                                     │
                                     ▼
                        SemanticEvaluationContext
           ┌─────────────────────────┼─────────────────────────┐
           ▼                         ▼                         ▼
   ConstraintEnvironment       Authority Bundle          Resource & Memo
   (lexical parent chain,      (hierarchy, signatures,   (active query stack,
    assumptions, subst,         implementations,          cycle detection,
    completeness)               witnesses)                step/proof/trace budgets)
           └─────────────────────────┼─────────────────────────┘
                                     │
                                     ▼
                         Unified Semantic Evaluator
                ┌────────────────────┼────────────────────┐
                ▼                    ▼                    ▼
           Relations            Conformance         Normalization
        (Γ ⊢ A <: B,          (Γ ⊢ A |= P,        (alias expansion,
         Γ ⊢ A ≡ B)            generic/cond,       T::Assoc projection)
                               witnesses)
                └────────────────────┼────────────────────┘
                                     │
                       ┌─────────────┼─────────────┐
                       ▼             ▼             ▼
                   Decision      Proof DAG     Bounded Trace
               (Proven/Refuted/ (SemanticProof (SemanticTraceEvent,
                   Blocked)         Store)      independent budget)
                                     │
                                     ▼
                       Constraint Solver (Inference)
                  (solver-local InferVariableId / SolverTerm;
                   NEVER leaks into canonical TypeStore)
                                     │
                                     ▼
                      Bidirectional Body Checking
                 (sparse maps keyed by syntax identity:
                  ExpressionTypeMap, ResolvedCallMap, FlowEnv)
```

---

## 2. Core Invariants (Non-Negotiable)

1. **Single-Pass Decision & Proof Evaluator:** `session.subtype(...)` and `session.deriveSubtype(...)` MUST run the exact same evaluator with an optional evidence sink (`EvaluationMode::DecisionOnly | EvaluationMode::Derivation | EvaluationMode::Trace`). Never maintain two parallel evaluators that can disagree.
2. **A Failed Proof Search Is Never a Refutation:** `Refuted` (and later `SemanticRefutation`) may only be emitted when an explicit semantic rule and complete negative authority prove the proposition definitively false. Missing/incomplete authority or exhausted budgets ALWAYS yield `Blocked`.
3. **Environment-Qualified Identity Everywhere:** Every relation, conformance, and projection memo key MUST include `ConstraintEnvironmentId` (and belong to one `SemanticSession` generation). Caching `(A, B)` without `Γ` is unsound.
4. **Canonical `TypeStore` Purity:** Inference variables (`InferVariableId`, `SolverTerm`) are strictly solver-local and NEVER enter `TypeStore`. Only materialized, obligation-discharged solutions are interned into `TypeStore`.
5. **Proofs ≠ Traces:** A proof DAG records the minimal valid mathematical derivation of a `Proven` judgment. A trace records the search history (including failed branches) under an independent trace budget whose exhaustion NEVER alters the semantic decision.
6. **Structured Authority Over Strings:** Replace stringly `MissingAuthority("...")` / `Unsupported("...")` with typed `AuthorityRequirement` variants so diagnostics, tests, and incremental dependency tracking can inspect them programmatically.
7. **Sparse Body-Checking Products:** Never clone the parser AST into a giant typed AST. Key semantic outputs (`ExpressionTypeMap`, `ResolvedNameMap`, `ResolvedCallMap`, `SelectedMemberMap`) by `telos-parser` syntax IDs.

---

## 3. Subsystem Designs

### 3.1 `SemanticSession` (Generation Ownership Boundary)
- Already introduced in `src/session.telos`.
- Owns: `WorkspaceIndex`, `WorkspaceAuthority`, `TypeStore`, `SemanticConfig`, `WorkspaceAnalysis`, `RelationAuthority`, `SemanticProofStore`, and (in S7) `QueryRuntime`.
- **Ownership Invariant:** Raw `SemanticTypeId` equality (`left.raw == right.raw`) is valid only within a single `TypeStore` / `SemanticSession` generation. Published artifacts carry generation identity so cross-store IDs can never be conflated.

### 3.2 `ConstraintEnvironment` (Lexical Assumption Hierarchy)
- Current state (`src/constraint/environment.telos`): already has `id`, `owner`, `parent: Option<ConstraintEnvironmentId>`, and nearest-scope-first `assumptions: List<ConstraintAssumption>`.
- **Required Evolution:**
  - Add `completeness` status (tracks whether any constraint on `owner` or an ancestor was `Blocked` or `Invalid`, so negative queries know whether the assumption set is complete).
  - Add optional `substitution: Option<TypeSubstitution>` for instantiated generic member/impl environments.
  - Expose indexed lookup helpers for `Subtype`, `Equivalent`, and `Conformance` assumptions.

### 3.3 Unified Semantic Proof Arena (`SemanticProofStore`)
Currently `RelationProofStore` handles `Subtype` and `Equivalent`, while `ConformanceProof` holds a shallow `ConformanceEvidence` enum (`Assumed` / `Implementation`).

Once generic and conditional conformance land (S3), conformance proofs become recursive DAGs that can depend on subtype/equivalence proofs (and vice versa for `Concrete <: any Protocol`). Therefore, generalize `RelationProofStore` into a unified `SemanticProofStore`:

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

Keep `ConformanceEvidence` as a compact reference inside `SemanticProofRule` (`ConformanceAssumed`, `ConcreteImplementation`, `GenericImplementation`, `ConditionalImplementation`).

### 3.4 Unified Evaluator & Evidence Sink
Replace the current two-pass `deriveSubtype` (which calls `isSubtypeWithAuthority` and then re-walks the types in `derive.telos`) with a single parameterized evaluator:

```telos
export data EvaluationMode {
  DecisionOnly
  Derivation
  Trace
}
```
- In `DecisionOnly` mode, the evaluator allocates zero proof nodes and zero trace events.
- In `Derivation` mode, successful rules append to `SemanticProofStore` and return `SemanticProofId`; failed/blocked branches discard speculative work without polluting the published proof.
- In `Trace` mode, events are appended to a bounded `TraceRecorder` with its own `traceBudget`.

### 3.5 Structured `AuthorityRequirement`
Migrate `RelationBlock::MissingAuthority(String)` and `AnalysisBlock::MissingAuthority(String)` to structured variants:
```telos
export data AuthorityRequirement {
  ParameterBounds(_ parameter: TypeParameterId)
  NominalHierarchy(_ declaration: DeclarationId)
  NominalCompleteness(_ declaration: DeclarationId)
  Conformance(_ subject: SemanticTypeId, _ requirement: TraitRequirementRef)
  CandidateDiscovery(_ traitDeclaration: DeclarationId)
  GenericVariance(_ declaration: DeclarationId)
  RecordRowCompleteness(_ row: RecordRowId)
  AssociatedBinding(_ subject: SemanticTypeId, _ member: DeclarationId)
  CoreDeclaration(_ role: String)
}
```

### 3.6 Generic & Conditional Conformance Pipeline
1. **Indexed Candidate Discovery:** Index `ImplementationConformanceAuthority` by `traitDeclaration` and `targetNominalDeclaration`, plus track unresolved (`Blocked`) candidates with whatever partial header identity is available.
2. **Pattern Matching (Reuse `TypeSubstitution`):** Match `impl<T> P for Box<T>` against `Box<Int>` to derive `TypeSubstitution { T ↦ Int }`. Reject incompatible nominal heads or conflicting bindings; block on unresolved projections/packs.
3. **Condition Instantiation & Recursive Discharge:** Apply `TypeSubstitution` to the impl's `where` constraints and discharge each obligation recursively through the same `SemanticEvaluationContext` (sharing cycle detection, memoization, and step budget).
4. **Witness Substitution & Compatibility:** Instantiate trait and impl member signatures under the matched substitution and check callable/member compatibility via the relation engine (not just exact identity).
5. **Coherence & Uniqueness:** Preserve the strict rule already established in `conformance/proof.telos`: never declare a unique `Proven` implementation if an unresolved/generic competitor could still match.

### 3.7 Solver-Local Inference & Bidirectional Body Checking
- **Inference (`src/inference/`):** `InferVariableId`, `SolverTerm` (`Known(SemanticTypeId)` | `Variable(InferVariableId)` | structured partial terms), `InferenceContext` with occurs check, rigid/flexible distinction, lower/upper bounds, deferred conformance obligations, and post-solve verification against the semantic kernel.
- **Body Checking (`src/checking/`):** Bidirectional `synthesize(expr, env)` and `check(expr, expected, env)`, plus separate `LexicalEnvironment` vs `FlowEnvironment` (for pattern/branch narrowing), publishing sparse maps keyed by parser syntax IDs.
