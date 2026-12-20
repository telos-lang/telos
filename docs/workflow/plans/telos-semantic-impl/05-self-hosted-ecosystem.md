# 05 — End Goals & Fit in the Greater Self-Hosted Telos Ecosystem

## 1. End-State Vision for `packages/telos-semantic`

`packages/telos-semantic` is the **canonical self-hosted semantic model, proof engine, and analysis frontend for Telos**.

It is **not** a thin wrapper around the Rust compiler and **not** a mechanical Rust-to-Telos port. Its end goal is to independently perform all semantic frontend responsibilities required to analyze, type-check, and explain substantial Telos programs—including **itself**—while achieving verified **semantic parity** with the production Rust compiler.

### Definition of "Complete" (20-Point Capability Gate)
`packages/telos-semantic` reaches its full target state when it can independently deliver:
1. Workspace, package, module, declaration, and lexical scope indexing.
2. Core declaration roles and `universe` prelude authority binding.
3. Canonical semantic type interning (`TypeStore`) with generation-local ownership.
4. Generic parameter-domain formation and argument-domain enforcement.
5. Alias template formation, dependency-directed expansion, and canonical substitution.
6. Nominal inheritance hierarchy indexing with cycle detection and completeness authority.
7. Environment-aware subtyping (`Γ ⊢ A <: B`) with strict negative-authority contracts.
8. Dedicated semantic equivalence (`Γ ⊢ A ≡ B`) distinct from mutual subtyping.
9. Complete ordinary type algebra (unions, intersections, tuples, callables, closed/open record rows, existentials).
10. Generic and conditional trait/protocol conformance (`Γ ⊢ A |= P`) with coherence & candidate-discovery completeness.
11. Member witness substitution, compatibility checking, and associated-type binding validation.
12. Associated-type projection formation and conformance-backed normalization (`T::Item`).
13. Solver-local proper-type inference (`InferVariableId` / `SolverTerm`) that never leaks into `TypeStore`.
14. Generic callable instantiation and obligation discharge.
15. Bidirectional expression/statement/pattern body checking producing sparse syntax-keyed semantic maps.
16. Member lookup, overload resolution, and dispatch selection.
17. Context-sensitive, dependency-tracked query runtime with in-generation memoization and cross-generation invalidation.
18. Structured semantic diagnostics with source provenance and proof/refutation references.
19. First-class, arena-owned proof DAGs (`SemanticProofStore`) and certified refutations (`SemanticRefutation`), plus optional bounded execution tracing (`SemanticTraceEvent`) on an independent budget.
20. Verified differential parity against Rust `telos-semantic` over the certified language surface and **deterministic self-analysis** (`run1 == run2`) of `packages/telos-semantic` itself.

---

## 2. How `packages/telos-semantic` Fits into Greater Self-Hosted Telos

```text
                        Telos Source Files (.telos)
                                    │
                                    ▼
                        packages/telos-parser
                 (immutable syntax trees, SourceDocument,
                  Module/Declaration/Type/Expr IDs)
                                    │
                                    ▼
                       packages/telos-semantic          ◄── THIS PACKAGE
                ┌───────────────────┴───────────────────┐
                │  SemanticSession (generation boundary)│
                │  • Workspace & TypeStore authority    │
                │  • ConstraintEnvironment hierarchy    │
                │  • Unified Evaluator (decision/proof) │
                │  • Conformance, Projections, Solver   │
                │  • Sparse Body-Checking Products      │
                │  • QueryRuntime & Bounded Tracing     │
                └───────────────────┬───────────────────┘
                                    │
          ┌─────────────────────────┼─────────────────────────┐
          ▼                         ▼                         ▼
   packages/telos         packages/typing &            Future Self-Hosted
  (unified frontend       examples/telos-typing        Compiler & Tooling
   facade exposing        (proof exploration,          • IDE / LSP queries
   telos.parser +          human explanations,         • Diagnostic renderers
   telos.semantic)         pretty-printing,            • Linters / telosdoc
                           teaching demos)             • Self-hosted lowering
                                                       • Bootstrapped compiler
```

### Explicit Boundary Contracts

| Neighbor | Direction | Boundary Contract |
|---|---|---|
| **`packages/telos-parser`** | Upstream dependency | Supplies immutable syntax products (`SourceDocument`, `TypeId`, expression/declaration syntax IDs). `telos-semantic` **never** clones or mutates parser ASTs; all body-checking outputs are sparse maps keyed by parser syntax IDs. |
| **`packages/universe`** | Semantic contract dependency | Defines canonical core traits and types (`Iterate`, `Iter`, `Option`, `List`, `IndexedDict`, primitives). `WorkspaceAuthority` binds core declaration roles without hardcoding brittle syntax paths. |
| **`packages/telos`** | Re-export facade | Exposes `telos.semantic` alongside `telos.parser` as the unified self-hosted frontend entry point. Any public API change in `packages/telos-semantic` must remain compatible with `packages/telos` (verified in S0/S8). |
| **`packages/typing` & `examples/telos-typing`** | Downstream consumers | **Kernel vs Presentation split:** `telos-semantic` owns *what a proof, refutation, or trace means* (typed IDs, rules, premise roles, structured authority requirements). `telos-typing` owns *how to render, explain, traverse, or demonstrate* those proofs in human prose or interactive visuals. Never embed English sentence templates into the semantic kernel. |
| **`packages/testkit`** | Dev/test harness | Executes all 21+ runtime test suites (`archon test --test runtime`), law-based tests, and adversarial fixtures (`A01–A15`). |
| **Rust `telos-semantic` (compiler crate)** | Production compiler & differential oracle | Remains the authoritative executable compiler until parity is proven. Used as a **behavioral specification and differential oracle** (comparing normalized judgments), never as a template for Rust-specific memory/cache layouts. |

---

## 3. Strategic Role in Compiler Self-Hosting

`packages/telos-semantic` is designed to unlock self-hosting in **three deliberate stages** without forcing premature compiler-migration coupling:

1. **Stage 1 — Authoritative Self-Hosted Semantic Library (Current Focus: S0–S6):**
   Becomes a complete, independently usable, proof-producing semantic analyzer written in Telos that powers `packages/telos`, `examples/telos-typing`, static analysis tools, and corpus experiments.
2. **Stage 2 — Differential Parity & Self-Analysis (S7–S8):**
   Proves deterministic agreement with Rust `telos-semantic` across micro-fixtures, `packages/telos-parser`, `packages/telos-semantic` itself, `packages/http`, `examples/ecom`, and selected `packages/universe` modules.
3. **Stage 3 — Future Compiler Integration (Post-S8, Separate Decision):**
   Only *after* Stage 2 is certified does the compiler decide whether/how to replace parts of the Rust semantic frontend with the self-hosted Telos implementation (or share serialized semantic artifacts). Do **not** distort the clean kernel architecture today with premature Rust-lowering FFI or compiler-driver plumbing.

---

## 4. Cross-Cutting Program Gates

| Gate | Trigger | Non-Negotiable Requirement |
|---|---|---|
| **G0 — Build & Runtime Green** | End of S0 (and every PR thereafter) | `archon check` and `archon test --test runtime` pass directly in-tree with zero `/tmp` workspace hacks. |
| **G1 — Single-Evaluator Soundness** | End of S1 | `DecisionOnly` and `Derivation` execute the exact same code path, agree on 100% of queries, and allocate 0 proof nodes in `DecisionOnly` mode. |
| **G2 — Environment-Aware Proof Search** | End of S3 | Both transitive lexical parameter bounds (`Γ ⊢ U <: Animal`) and recursive conditional conformance (`Γ = { T |= Printable } ⊢ Box<T> |= Printable`) prove through the unified evaluator with structured DAG evidence. |
| **G3 — Canonical Purity** | End of S5 | Zero `InferVariableId` / `SolverTerm` values ever enter `TypeStore`; every materialized inference solution discharges its obligations via the semantic kernel. |
| **G4 — Incremental Equivalence** | End of S7 | Single-edit incremental re-analysis produces 100% identical positive and negative semantic facts to cold analysis. |
| **G5 — Parity & Deterministic Self-Analysis** | End of S8 | Zero unresolved `SemanticDisagreement` against Rust on the certified profile, and two fresh runs over `packages/telos-semantic` produce byte-identical normalized summaries (`run1 == run2`). |
