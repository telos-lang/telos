---
ticket_code: T0111
---

# opt.compile.remaining-hotspots-and-deferrals — Profile remaining solver, static evaluation, query graph and lowering hotspots

Priority: **P2 conditional**  
State: **OPEN — remaining hotspot profiling is conditional and incomplete**\
Dependencies: 001; after 006/008/015  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.compile.static-evaluation-reuse-and-cost](opt.compile.static-evaluation-reuse-and-cost.md)
- [opt.semantic.compact-query-id-dependency-graph](opt.semantic.compact-query-id-dependency-graph.md)
- [opt.semantic.parallelism-prerequisites](../planned/opt.semantic.parallelism-prerequisites.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

After major replay removal, remaining costs may shift. Inference still clones bound vectors, scans dirty subtype edges and deduplicates watchers; substitution memo is invocation-local; static_eval already memoizes with logical fuel replay; compile.rs attribute_forward_proofs scans callable signatures for each publication and receiver proof scans declarations. QueryKey graph overhead and internal parallelism are not measured dominant.

## Source anchors

`telos-semantic/src/checker/inference.rs`; `types/substitution.rs`; `static_eval/machine.rs`; `db/{key,dependency,scheduler}.rs`; `telos-core/src/modules/compile.rs::attribute_forward_proofs/prove_receiver_attribute_forwards`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Collect attributed data. If dominant, split follow-ups for incident subtype-edge worklists, per-slot bound validation generations and borrowed/scratch bounds, scoped rewrite reuse (coordinate 010), selector/receiver candidate indexing for lowering, or static application memo sharing only with exact authority and fuel replay. For QueryId compaction retain stable public keys and deterministic ordering; justify memory/CPU first. For semantic parallelism require local work, immutable read authority, deterministic publication, cancellation and shared global worker/memory permits from 017; no nested unbounded pools. No unconditional rewrite or claimed speedup.

## Invariants and acceptance

Each promoted optimization requires source-confirmed defect, matched baseline, bounded correctness and locality test; defer otherwise. Record rejected experiments and reasons.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Promotion rules and candidate backlog

This is a profiling/decision ticket, not permission to bundle unrelated rewrites. Promote one separately scoped child ticket only after actual attributed cost, reproducible fixture and correctness contract. Candidate anchors:

| Candidate | Concrete inspection | Promotion evidence |
|---|---|---|
| Inference bounds/edges | [inference.rs](../../../../telos-semantic/src/checker/inference.rs) dirty subtype edges, bound-vector clones, watcher merge | repeated work per dirty variable, cloned bytes; preserve provenance and SCC termination |
| Substitution | [substitution.rs](../../../../telos-semantic/src/types/substitution.rs) per-invocation memo | repeated same substitution across roots, exact authority/dependency replay; coordinate 010 |
| Static evaluator | [machine.rs](../../../../telos-semantic/src/static_eval/machine.rs) application/call memo and logical fuel | repeated pure application work; preserve effects, authority and logical fuel |
| Attribute forwarding | [compile.rs](../../../../telos-core/src/modules/compile.rs) attribute_forward_proofs/prove_receiver_attribute_forwards | signature/declaration scans and fresh control census; selector/side/rest-base and receiver descendant index only if complete |
| Compact QueryId | db/key.rs, dependency.rs, scheduler.rs | rich-key allocation/comparison profile; deterministic stable keys remain external |
| Semantic parallelism | session/provider graph | actual independent CPU work after locality; worker-local state, deterministic merge, shared worker/memory permits |

For attribute forwarding, audit exact selector matching including rest signatures, receiver hierarchy, generic specialization/authority and negative candidates. Index candidate discovery, not selection semantics. Any default CheckerControl in authoritative proof path is a opt.semantic.remaining-budget-coverage correctness audit, independent of profiling. For compact graph distinguish local integer IDs from stable portable identity; no serialization of process-local IDs. Parallelism cannot use shared Rc<RefCell<CheckerControl>> across workers; define explicit parent cancellation/resource allocation and deterministic failure semantics before changing concurrency. Defer speculative JIT/runtime-only changes. opt.semantic.retained-session-delta-floor covers retained-session root copy floor and opt.artifact.executable-cache-decision covers executable caching decision separately.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/incremental/green.rs::IncrementalRevision exposes providers_executed, green_without_provider and early_cutoff. telos-core/src/modules/compile.rs has separate lowering reuse.

Promote only a measured remaining hotspot after the prerequisite locality gates. The counters do not alone establish end-to-end savings. No tests or builds were run for this review.
