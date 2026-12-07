# Runtime type overlay — stage and commit only newly canonicalized nodes

Date: 2026-12-02
Subplan: [OPT-T30](../01-initial-typing-performance/TASKS.md)
Status: STRUCTURAL_VERIFIED (transaction mechanism; consumer integration still partial)

## Problem

Owner specialization and other runtime type operations cloned the entire overlay to preserve failure atomicity. This makes local work depend on the total accumulated type graph.

## Implemented change

Concurrent stabilization added RuntimeTypeOverlaySink and an append-only type transaction in `typing/overlay.rs`, used in callable specialization and conformance evidence materialization. This continuation extends use to associated projection reduction (`runtime_conformance.rs`) and trait constructor descriptor preparation (`descriptor_materialize.rs`). A release-build invariant check prevents a stale delta or canonical collision silently corrupting the provisional ID sequence. Commit counters were added.

## Verification

[Source/build provenance](../01-initial-typing-performance/evidence/2026-12-02-typing-followup/provenance.txt). `cargo test -p telos-core --lib --features perf-observability type_transaction_preserves_ids_and_commits_only_new_nodes` [passed](../01-initial-typing-performance/evidence/2026-12-02-typing-followup/opt-typing-focused.log); [exact rerun passed](../01-initial-typing-performance/evidence/2026-12-02-typing-followup/opt-overlay-test.log). The regression checks base-node reuse, transaction-local deduplication, sequential stable IDs, commit visibility, and abandoned transaction no-growth behavior.

| Primitive property | Before clone/replace design | Transaction |
|---|---|---|
| Copy installed type/kind arena to stage new type | Whole arena | None |
| Number of new type nodes in regression | N/A | 2 |
| Nodes retained after abandoned transaction | N/A | 0 additional |

No timing or byte count yet. Consumer-specific correctness for associated reduction and trait descriptor materialization remains to be exercised; this log certifies the transaction mechanism, not every consumer. Structural reflection in primitive/route_reflection.rs still clones a context/overlay; full reclamation and resource limits remain open.
