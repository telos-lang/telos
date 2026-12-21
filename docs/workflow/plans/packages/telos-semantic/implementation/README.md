# `telos-semantic` Implementation Plan

**Branch:** `candidate/foundational-consolidation-20261216` (integrated from `codex/semantic-proof-kernel-20261219` in `425009662` / `7bfcc44ab` / `274366fcd` / `4eeab6adc`)
**Worktree:** `/Users/altunhasanli/telos-lang/.worktrees/consolidation-candidate`
**Base Revision:** `23c48eff8` (S0 library compilation green across all 68 modules; `packages/telos` facade checks cleanly; remaining S0 gate is the 21+ runtime test suites)
**Scope Authority:** Primary target is `packages/telos-semantic`, with full authority to fix compiler/host blockers (Rust `telos-semantic`, `telos-core`, `archon`, workspace tooling) in cleanly separated commits where needed to qualify and advance the self-hosted frontend.

---

## Charter & End Goal

`packages/telos-semantic` is the **canonical, proof-producing, authority-aware, query-driven self-hosted semantic frontend for Telos** (also re-exported through `telos.semantic` in `packages/telos`).

It is **not** a line-by-line port of the Rust `telos-semantic` crate. Its relationship to the production Rust compiler is **normative semantic parity verified by differential qualification**:

- Every significant semantic fact has an identifiable **judgment** ($\Gamma \vdash P$), explicit **authority**, a **decision** (`Proven` / `Refuted` / `Blocked`), optional **first-class evidence** (arena-owned proof DAG / certified refutation), and optional **bounded execution tracing** on an independent budget.
- Downstream packages (`packages/typing`, `examples/telos-typing`, future IDE/LSP and static analyzers) consume structured proofs and traces rather than re-implementing semantic evaluation.
- The Rust compiler remains the production executable frontend and differential oracle until `packages/telos-semantic` passes differential parity and deterministic self-analysis (`run1 == run2` on itself).

---

## Live Baseline (Updated 2026-12-20)

| Metric / Component | Measured State |
|---|---|
| Source LOC (`packages/telos-semantic/src/**/*.telos`) | **11,999 lines** (42 files) |
| Test LOC (`packages/telos-semantic/tests/*.telos`) | **5,683 lines** (21 files) |
| Total package LOC | **17,682 lines** |
| Already implemented in working tree | `SemanticSession`, `ConstraintEnvironment` hierarchy (parent + nearest-scope-first assumptions), typed `RelationProofPremiseRole` edges, environment-qualified `QueryKey::Relate`, direct & transitive lexical subtype assumptions, cycle detection & query-local memoization, exact conformance with `exact.size == 1 and genericCouldMatch` coherence guard |
| Current verification status | **Gate G0 PASSED (110/110 across all 16 runtime test groups)** against rebuilt V76 `artifacts/universe.telosc` (`11c990c7e2540f454ddb99cd65fa00b74594959fa423f49037f5ceb1e15f5020`). Next: Slices **S1–S8**. |
| Uncommitted host diff | None (`QueryBudget::default().max_steps` replaced by `--semantic-budget` / `TELOS_SEMANTIC_BUDGET` in `274366fcd`). |

---

## Document Map

| Document | Purpose |
|---|---|
| [`00-blockers-and-triage.md`](00-blockers-and-triage.md) | Root-cause analysis and concrete fix plan for the 4 compilation/qualification blockers (`QueryBudget`, `universe` namespace, `alias_template.telos`, `relation.telos`) so `archon check` and `archon test --test runtime` go green first (`Slice S0`). |
| [`01-architecture.md`](01-architecture.md) | Target system architecture: `SemanticSession`, unified single-pass evaluator, `SemanticProofStore` DAG, `ConstraintEnvironment` hierarchy, structured `AuthorityRequirement`, solver-local inference, sparse body-checking products, and context-sensitive query runtime. |
| [`02-roadmap-and-slices.md`](02-roadmap-and-slices.md) | Ordered vertical implementation slices (`S0` through `S8`) with file touchpoints, entry/exit gates (`G0–G5`), implementer checklists, and explicit non-goals. |
| [`03-verification-and-parity.md`](03-verification-and-parity.md) | Law-based testing, adversarial regression suite (`A01–A15`), zero-overhead performance contracts, Rust-vs-Telos differential oracle, and self-analysis determinism gate. |
| [`04-decisions-register.md`](04-decisions-register.md) | **Locked** Architectural Decision Records (`ADR-R1–R6` and `ADR-01–06`) with exact Rust/Telos source evidence, data-structure contracts, and per-ADR checklists. |
| [`05-self-hosted-ecosystem.md`](05-self-hosted-ecosystem.md) | 20-point completion definition, how `packages/telos-semantic` fits into greater self-hosted Telos (`telos-parser`, `universe`, `packages/telos`, `packages/typing`, `examples/telos-typing`, future compiler/tooling), boundary contracts, and program gates `G0–G5`. |

---

## Current execution boundary

The December 21 [integration checkpoint](../../../../integration/checkpoints/2026-12-21-consolidation-closure.md)
records 133 passing runtime tests and a passing facade check for its debug
binary. The [December 20 checkpoint](../../../../integration/checkpoints/2026-12-20-promotion-readiness.md)
records the preceding package state. These results establish the S0 debug
baseline for those inputs; they do not establish differential parity, release
qualification or deterministic self-analysis.

Use [HANDOFF.md](HANDOFF.md) to select the remaining work. Read the locked
decisions and the relevant slice of the roadmap before changing semantic
authority. Run the affected package and facade gates against the current
binary and Universe when qualifying a new slice.

