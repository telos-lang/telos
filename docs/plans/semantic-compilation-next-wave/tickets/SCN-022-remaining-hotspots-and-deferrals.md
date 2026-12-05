# SCN-022 — Profile remaining solver, static evaluation, query graph and lowering hotspots

Priority: **P2 conditional**  
State: **PLANNED / not implemented by this program**  
Dependencies: 001; after 006/008/015  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [OPT-007-static-evaluation-reuse-and-cost](../../optimization/tickets/OPT-007-static-evaluation-reuse-and-cost.md)
- [SCO-013-compact-query-id-dependency-graph](../../semantic-compilation-optimization/tickets/SCO-013-compact-query-id-dependency-graph.md)
- [SCO-015-semantic-parallelism-prerequisites](../../semantic-compilation-optimization/tickets/SCO-015-semantic-parallelism-prerequisites.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

After major replay removal, remaining costs may shift. Inference still clones bound vectors, scans dirty subtype edges and deduplicates watchers; substitution memo is invocation-local; static_eval already memoizes with logical fuel replay; compile.rs attribute_forward_proofs scans callable signatures for each publication and receiver proof scans declarations. QueryKey graph overhead and internal parallelism are not measured dominant.

## Source anchors

`telos-semantic/src/checker/inference.rs`; `types/substitution.rs`; `static_eval/machine.rs`; `db/{key,dependency,scheduler}.rs`; `telos-core/src/modules/compile.rs::attribute_forward_proofs/prove_receiver_attribute_forwards`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Collect attributed data. If dominant, split follow-ups for incident subtype-edge worklists, per-slot bound validation generations and borrowed/scratch bounds, scoped rewrite reuse (coordinate 010), selector/receiver candidate indexing for lowering, or static application memo sharing only with exact authority and fuel replay. For QueryId compaction retain stable public keys and deterministic ordering; justify memory/CPU first. For semantic parallelism require local work, immutable read authority, deterministic publication, cancellation and shared global worker/memory permits from 017; no nested unbounded pools. No unconditional rewrite or claimed speedup.

## Invariants and acceptance

Each promoted optimization requires source-confirmed defect, matched baseline, bounded correctness and locality test; defer otherwise. Record rejected experiments and reasons.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
