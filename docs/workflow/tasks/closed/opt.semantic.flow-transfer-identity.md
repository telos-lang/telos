---
ticket_code: T0096
---

# opt.semantic.flow-transfer-identity — Complete executable CFG transfer attachment

Priority: **P0 cold/changed body**  
State: **CLOSED / FOCUSED_TESTED — [rank 13 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-13-opt.semantic.flow-transfer-identity-and-cfg-dirty-worklist.md)**\
Dependencies: 001  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.semantic.cfg-worklist-loop-fixed-point-analysis](../open/opt.semantic.cfg-worklist-loop-fixed-point-analysis.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

FlowGraph has FlowTransferSource with node category/range, but source ranges are not unique executable transfer identities and solve_loop_header still invokes source callbacks. Attachment alone does not establish dirty-worklist execution.

## Source anchors

`telos-semantic/src/checker/flow/graph.rs::FlowTransferSource`; `checker/loop_analysis.rs`; `checker/control.rs`; `checker/statement.rs`; `checker/expression.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Reuse the existing source FlowGraph. Define stable callable-local AST-operation identity plus synthetic transfer kinds and abrupt output lanes, scope enter/exit and pattern binding setup. Resolve to actual AST operations through a checker-local index (range is diagnostic metadata only). Build attachments during existing graph construction; avoid new serialized CFG authority. Inventory all loop forms and nested regions; preserve imported frozen graphs. Validate one-to-one mapping where meaningful, predecessor/successor integrity and deterministic IDs.

## Invariants and acceptance

Graph coverage tests for same-range synthetic nodes, nested loops, branch/while-let/for and abrupt edges; no change to artifact graph schema unless separately authorized; every supported source node executable by the next ticket.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Attachment and scope inventory

Start from [FlowGraph](../../../../telos-semantic/src/checker/flow/graph.rs), not a new exported graph. Inspect graph builder's node/source mapping and checker statement/expression routing before choosing identity. Stable here means within a single immutable callable AST analysis, not cross-process source-stable. Use source AST node handle or deterministic callable-local preorder path with synthetic operation discriminant; never source range or allocated checked ExpressionId alone. Two synthetic operations can share a range and source statement.

| Operation | Required semantic transfer |
|---|---|
| Entry/scope entry | Initialize parameters, rigid and local environment |
| Ordinary statement | Flow state, local declarations, terminal outcome |
| Branch condition / pattern test | distinct true/false/refined lanes, binding scope |
| Loop header / iterator advance | join/widen input; preserve iterable/pattern semantics |
| Scope exit | discard locals and branch proof authority |
| Break/continue/return/throw | explicit target/exit lane and cleanup |
| Join/exit/unreachable | deterministic merge/no transfer/terminal summary |

Track lexical environment and allocation identity separately from flow facts. opt.semantic.cfg-dirty-worklist may use checker-local immutable descriptors and a transfer interpreter invoking existing semantic primitives. Ensure branch-local binding IDs remain consistent between probes and final publication without leaking speculative IDs. If construct cannot yet be represented, retain legacy path behind explicit unsupported reason and add fixture; never silently approximate. Graph integrity tests include empty block, nested loops, labelled/nearest exits where applicable, pattern guards and same-span generated nodes. No change to normative artifact graph representation required unless separately reviewed.
