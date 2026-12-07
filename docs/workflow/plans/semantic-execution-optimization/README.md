# Semantic execution optimization

State: **PLANNED / NOT AUTHORIZED**  
Branch: `feat/const-data`  
Audit baseline: [5e18f8cfc8](https://github.com/telos-lang/telos/commit/5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff)  
Date: 2026-12-07

## Mission

After runtime intrinsics and the current runtime/data optimization campaign, improve cold semantic analysis, retained checking, and independent-process compilation by eliminating work amplification: unrelated search, global propagation, source replay, speculation copies, repeated proof evaluation, unnecessary structural rewriting and unnecessary provider execution. Do not weaken language semantics or replace the existing semantic engine.

The ten ranked tickets are tracked in the lifecycle registry at [planned/semantic-execution-optimization](../../tasks/planned/semantic-execution-optimization/). No ticket files or duplicate ticket register live beneath this plan. Existing SCO, SBUD, SCN and ARTF003 programs retain their original authority. This plan prioritizes and coordinates residual execution slices; it is not authorization to implement or to relabel prior evidence.

## Governing documents

- [ARCHITECTURE.md](ARCHITECTURE.md) — fixed contracts, source findings, ownership and dependency ordering.
- [VERIFICATION.md](VERIFICATION.md) — baseline gate, structural scaling and semantic/release qualification.
- [STATUS.md](STATUS.md) — planning ledger; no implementation or measurements claimed.

## Ranked tickets

Rank is architectural priority, not a measured speedup or strict execution sequence. SCN-001 is the mandatory rank-zero baseline gate, not a duplicate planned ticket.

| Rank | Ticket | Expected benefit | Effort |
|---:|---|---|---|
| 1 | [opt.semantic.cfg-transfer](../../tasks/planned/semantic-execution-optimization/opt.semantic.cfg-transfer.md) | Very high on flow-heavy code; unmeasured | L–XL |
| 2 | [opt.semantic.inference-edge-worklist](../../tasks/planned/semantic-execution-optimization/opt.semantic.inference-edge-worklist.md) | High structural confidence; package impact unmeasured | M |
| 3 | [opt.semantic.candidate-transaction](../../tasks/planned/semantic-execution-optimization/opt.semantic.candidate-transaction.md) | High when inherited solver size and speculative frequency are material | L |
| 4 | [opt.semantic.candidate-pruning](../../tasks/planned/semantic-execution-optimization/opt.semantic.candidate-pruning.md) | High for search-heavy applications; frequency unmeasured | M–L |
| 5 | [opt.semantic.goal-memoization](../../tasks/planned/semantic-execution-optimization/opt.semantic.goal-memoization.md) | Very high potential for repeated proofs; duplication unmeasured | L–XL |
| 6 | [opt.semantic.substitution-deps](../../tasks/planned/semantic-execution-optimization/opt.semantic.substitution-deps.md) | High potential on generic-heavy compilation | M–L |
| 7 | [opt.semantic.candidate-index](../../tasks/planned/semantic-execution-optimization/opt.semantic.candidate-index.md) | Very high structural confidence; enables persistence | L |
| 8 | [opt.compile.pre-provider-reuse](../../tasks/planned/semantic-execution-optimization/opt.compile.pre-provider-reuse.md) | Very high for independent-process edits; not a cold speed claim | XL |
| 9 | [opt.semantic.snapshot-delta](../../tasks/planned/semantic-execution-optimization/opt.semantic.snapshot-delta.md) | High for small edits in large workspaces | M–L |
| 10 | [opt.compile.lazy-semantic-import](../../tasks/planned/semantic-execution-optimization/opt.compile.lazy-semantic-import.md) | High potential on dependency-heavy cold starts; cost unmeasured | L–XL |

## Execution sequence

1. **G0 — Baseline:** complete [SCN-001](../../tasks/open/semantic-compilation-next-wave/SCN-001-qualification-baseline.md) with release compile/check matrix, phase attribution and structural counters. Runtime timing is not semantic baseline evidence. Revalidate all source anchors on current HEAD.
2. **Wave A — bounded checker work:** [opt.semantic.inference-edge-worklist](../../tasks/planned/semantic-execution-optimization/opt.semantic.inference-edge-worklist.md); cold lookup and selector slices of [opt.semantic.candidate-index](../../tasks/planned/semantic-execution-optimization/opt.semantic.candidate-index.md); existing-hit-path slice of [opt.semantic.goal-memoization](../../tasks/planned/semantic-execution-optimization/opt.semantic.goal-memoization.md); closed/disjoint substitution slice of [opt.semantic.substitution-deps](../../tasks/planned/semantic-execution-optimization/opt.semantic.substitution-deps.md). These can advance independently where interfaces permit.
3. **Wave B — execution architecture:** [opt.semantic.cfg-transfer](../../tasks/planned/semantic-execution-optimization/opt.semantic.cfg-transfer.md) starts with attachment and solver terminal contracts; [opt.semantic.candidate-transaction](../../tasks/planned/semantic-execution-optimization/opt.semantic.candidate-transaction.md) follows stabilized inference scheduler; [opt.semantic.candidate-pruning](../../tasks/planned/semantic-execution-optimization/opt.semantic.candidate-pruning.md) follows indexed discovery (structural filters may precede transactional migration). Extend goal and specialization reuse only after exact environment authority.
4. **Wave C — work avoidance:** finish candidate-bucket authority together with SCN-004; execute [opt.compile.pre-provider-reuse](../../tasks/planned/semantic-execution-optimization/opt.compile.pre-provider-reuse.md) through SCN-002–006 in their existing dependency order. Structural pre-provider work may proceed before full candidate authority; open-world proof/body reuse may not. [opt.semantic.snapshot-delta](../../tasks/planned/semantic-execution-optimization/opt.semantic.snapshot-delta.md) proceeds independently after baseline. [opt.compile.lazy-semantic-import](../../tasks/planned/semantic-execution-optimization/opt.compile.lazy-semantic-import.md) remains measure-first; coordinate with admission and value acquisition.
5. **G1 — integrated qualification:** reconcile SCN-023, SBUD-010, OPT-010 and ARTF003. Parallel body workers, broad canonical solver coverage, compact evidence and a daemon are later decisions, not part of this ten-ticket scope.

## Existing program authority

| Program | Ownership |
|---|---|
| [SCO](../../../plans/semantic-compilation-optimization/STATUS.md) | Existing inference, relation, row, substitution, interner, snapshot and lowering infrastructure |
| [SBUD](../../../plans/semantic-analysis-budget-optimization/STATUS.md) | Resource authority, loop/CFG replay, probe reuse and scaling |
| [SCN](../../../plans/semantic-compilation-next-wave/STATUS.md) | Qualification, residual execution, persistence and retained-session locality |
| [ARTF003](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md) | Portable authority, evidence, value acquisition and artifact persistence |

Where an overlapping ticket is already open, execute through its owning contract and cross-link the evidence. Do not create a competing scheduler, proof authority, artifact protocol or closure ledger. Preserve historical focused-tested dispositions.
