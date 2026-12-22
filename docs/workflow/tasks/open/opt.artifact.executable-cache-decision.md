---
ticket_code: T0115
---

# opt.artifact.executable-cache-decision — Qualify incremental lowering and reconsider executable persistence (ARTF003 S13)

Priority: **P2 decision gate; P0 parity**  
State: **OPEN — incremental lowering qualification and S13 decision remain**\
Dependencies: 006; 001; coordinate 015/016  
Review baseline: `2c6cce5e0994daae51f56980eff5a280ebaa32bf` (2026-12-05).

## Existing ownership

- [opt.semantic.incremental-lowering-query-graph](../closed/opt.semantic.incremental-lowering-query-graph.md)
- [opt.compile.package-build-scheduling-and-incrementality](opt.compile.package-build-scheduling-and-incrementality.md)
- [opt.semantic.package-owned-incremental-reconstruction](../closed/opt.semantic.package-owned-incremental-reconstruction.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md).

## Defect and context

Existing lowering reuse is not a blank slate. compile_session.rs has ModuleLoweringCache and calls ProgramCompiler::compile_analyzed_with_cache; package resumption carries prior image/graph. Actual lowering vs loaded module count is currently blurred by execute.rs BuildStats. S13 is a decision gate, not an instruction to build a second executable cache.

## Source and implementation scope

[compile_session.rs](../../../../telos-core/src/modules/compile_session.rs), [compile.rs](../../../../telos-core/src/modules/compile.rs), [semantic_lowering.rs](../../../../telos-core/src/modules/semantic_lowering.rs), [package_image.rs](../../../../telos-core/src/modules/package_image.rs), [package_executable.rs](../../../../telos-core/src/modules/package_executable.rs), [execute.rs](../../../../telos-core/src/toolchain/execute.rs). Inventory exact current cache key and reused module products, retained-session versus new-process behavior, dependency image/authority, relocation, lowering producer, target/profile, compiler schema and source attachment sensitivity.

## Patch sequence

1. Correct actual lowering metrics (opt.compile.qualification-baseline) and run clean/one-body/signature/import/dependency-implementation/dependency-interface edits after semantic locality; distinguish lowering, projection/capture, encoding and admission.
2. Prove existing cache invalidates on all consumed checked products, referenced runtime identities, capabilities, static values, source maps and producer changes. If a correctness gap exists, fix and add parity regression independent of measured benefit.
3. Evaluate whether admitted prior executable modules can be reused safely under exact authority without extra private cache. Preserve source-denied and admission checks; current runtime artifacts remain authoritative. Measure read/decode/relocation and reassembly overhead versus fresh lowering. Verify no-op and relowered/reassembled disposition distinctions.
4. Only if material cost remains, propose bounded compiler-private module-value persistence with complete key, relocation inventory, producer invalidation, immutable bytes, admission/authority and atomic fallback; review with ARTF003/opt.semantic.incremental-lowering-query-graph before implementation. Do not weaken exact final artifact validation or duplicate module lowering cache.

## Acceptance

Publish decision record: current reuse by scenario, counters, cold/warm output parity, measured bottleneck, proposed incremental benefit, risk/memory tradeoff, and GO/NO-GO. If no benefit, close decision as DEFERRED_WITH_EVIDENCE / existing cache sufficient, not a new implemented optimization. Test removal/addition, overload/trait/attribute authority changes, producer lowering-only, container-only, stale prior, missing/corrupt cache, deterministic byte output, and unchanged modules not lowered when eligibility holds. S13 follows measured value caching (S12), not earlier speculation.

Record source revision, changes, regression evidence, timing and remaining gaps in STATUS and existing owner ticket. No claim of measured improvement from source inspection.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/modules/compile.rs::ModuleLoweringCache and compile_analyzed_with_cache_and_options reuse ModuleLoweringSemantics by module and input fingerprint. The cache is retained in compile_session.rs. package_executable.rs has CheckClosure admission and resume.

Qualify the full fingerprint authority, actual lowering versus reuse counters, and cold/warm parity before an S13 persistence decision. No new executable cache is justified by source inspection. No tests or builds were run for this review.
