# Design decisions and open questions

## Accepted planning directions (not language or artifact authority changes)

- Prioritize eliminating work at provider, transfer, transaction and artifact granularity; defer internal parallelism until duplicate work and shared resource policy are addressed.
- Reuse ARTF003 and existing SemanticDb; evidence-only and checked value availability are distinct. Never persist an open-world negative without complete candidate authority. Separate source range changes from semantic identity.
- CFG stabilization and final authoritative publication remain separate. No cache keyed only by counts, source range or expression identity. Local memo caches hold definitive outcomes only; preserve cancellation and bounded work.
- Existing admission boundary remains authoritative. In-process typed receipts can avoid duplicate admissions; a persistent unsigned cache claim cannot confer trust. Any durable optimization requires an approved threat model, exact immutable bytes/authority and independently trusted provenance. Otherwise perform full validation.
- Preserve exact binder identity and stable output, use delta journals and immutable backing rather than global copies. Budget authority is not a performance knob; static logical fuel differs from semantic work charges.

## Decisions requiring evidence or ratification

- Whether checked body values already available in admitted image can cover required query values; if not, design portable private cache with relocation and schema approval (006).
- Whether trusted cross-process admission receipts can be supported at all (015); no-op fast path must retain full admission if not.
- Granularity of flow transfer read-set projection and relation/rewrite authority keys (007–010); start conservatively exact.
- Memory permit policy and coordination across package/compiler workers (017/022).
- Actual impact of row/parameter/parser/lexical/QueryId/attribute-proof optimizations; promote only after evidence.

## Follow-up clarifications

- A persisted evidence graph itself can be stale or forged; graph shape validation and digest do not prove dependency completeness. Establish cache trust or recompute; replay dependency reads on exact semantic memo hits.
- Distinguish a green verdict from first provider-free settlement and actual value service. Early cutoff after execution is not avoided provider work.
- opt.compile.scheduler-delta-journal is conditional on real use; a test-only scheduler path is not a measured retained-edit bottleneck. opt.semantic.retained-session-delta-floor measures actual copied maps and scans, not root handle clones.
- S10 live source revisions and S13 executable-cache decision are explicit tasks, not assumed completed by package resumption. Do not replace immutable embedded/artifact source with live state.
- Grant ledger and quota mutation must commit atomically; distinguish per-instance allowance from root policy. No default budget increase.
