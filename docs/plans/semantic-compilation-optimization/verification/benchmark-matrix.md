# Verification and benchmark matrix

## Evidence hierarchy

1. semantic/resource correctness;
2. structural work invariant;
3. allocation/memory;
4. matched release latency.

A speedup does not compensate for a collapsed cancellation/budget outcome or stale semantic product.

## Coordination with semantic budget qualification

This workspace does not duplicate SBUD verification.

Use:
- [opt.semantic.preserve-resource-outcomes-and-budget-provenance](../../../workflow/tasks/closed/opt.semantic.preserve-resource-outcomes-and-budget-provenance.md) for resource-terminal correctness;
- [opt.semantic.work-attribution-and-budget-diagnostics](../../../workflow/tasks/closed/opt.semantic.work-attribution-and-budget-diagnostics.md) for charged-work attribution;
- [opt.semantic.scaling-regression-and-qualification](../../../workflow/tasks/open/opt.semantic.scaling-regression-and-qualification.md) for large-function/budget scaling.

SCO tests add algorithmic locality/allocation/incrementality assertions.

## Incremental edit matrix

| Scenario | Expected |
|---|---|
| no-op retained | no provider recomputation |
| comment/span | executable facts reused; presentation provenance updated |
| private body same contract | owning checker/lowering frontier only |
| inferred public contract change | exact dependent closure |
| public signature | exact import/call closure |
| generic constraint | exact inference/proof consumers |
| conformance add/remove | candidate/proof/dispatch consumers incl. negative-proof authority |
| constructor lifecycle | exact constructor consumers |
| static constant | static consumers |
| module add/remove/import | topology/interface closure |
| cancelled/budgeted/failed | no partial authoritative publication |

Compare each final incremental state against a fresh cold build.

## Inference

Workloads:
- chain;
- sparse island with 10/100/1000 unrelated constraints;
- diamond;
- alias/provenance stress;
- row/projection residual wakeup.

Counters:
- generated/evaluated/requeued constraints;
- duplicate enqueue prevention;
- queue peak;
- representative hops;
- provenance entries examined/moved;
- bound relation requests.

Also verify exact budget/cancellation outcomes under tight limits via SBUD.

## Relations

- repeated identical pair;
- shared union/intersection DAG;
- 1k tuple;
- labeled/variadic pack;
- callable variance;
- recursive relation;
- cancellation/budget.

Counters:
- requests;
- unique computations;
- memo hit/miss/in-progress;
- non-cacheable terminals;
- TypeData operand clones;
- lane/obligation temp elements;
- steps.

## Rows

- failing speculative solve after mutation;
- 1k fields;
- heavy differences;
- many lacks;
- substitution-tail chains;
- repeated normalization.

Counters:
- whole solver clones;
- checkpoint/undo;
- rolled-back fresh vars/substitutions/lacks;
- normalization hit/miss;
- fields copied;
- lacks entries examined;
- shape temp elements;
- output equations.

Budget/cancellation must remain distinct from semantic mismatch per opt.semantic.preserve-resource-outcomes-and-budget-provenance.

## Rewriting / TypeStore

- irrelevant nonempty substitution on large tree;
- one changed leaf;
- repeated rewrite;
- large structural interner repeated hit;
- historical parameter revert after 100k unrelated parameters.

Counters:
- nodes visited;
- relevance skip;
- memo hit;
- child copies;
- parents rebuilt;
- interner hit/miss/deep key copy;
- historical scan entries.

## Semantic DB transaction

Large scheduler/dirty sets + tiny successful/failing mutation.

Target after opt.semantic.semantic-db-transaction-delta-journal:
- transaction setup independent of unchanged set sizes;
- exact rollback.

## Snapshot

First replace hard-coded eight with actual named events.

Then 10k+ workspace:
- no-op;
- comment;
- private body;
- signature;
- deletion.

Target after opt.semantic.persistent-snapshot-roots:
- zero actual whole-workspace materializations on no-op/comment/private-body;
- pointer reuse for unrelated roots/shards.

## Lowering

Multi-module program:
- edit one body;
- interface edit;
- environment/trait evidence edit.

Target after opt.semantic.incremental-lowering-query-graph:
- unrelated module lowering execution = zero;
- rebuilt/reused counts reflect reality;
- cold/incremental executable semantics equal.

## Persistence

Restart:
- unchanged;
- unrelated edit;
- candidate/hierarchy change;
- producer/schema change;
- deletion;
- corruption.

Reuse fails closed.

## Parallelism

Only after readiness gates:
- 1/2/4 workers;
- randomized completion;
- cancellation/failure;
- memory cap;
- chain vs broad frontier.

Deterministic outputs + bounded memory required.

## Wall-time protocol

Follow opt.runtime.observability-and-performance-qualification: release build, exact source/toolchain/Universe identity, isolated state, successful complete runs, multiple trials, median/range, phase separation.

## Ticket closure

Link implementation commit, tests, structural before/after, memory evidence, timing if claimed, limitations, and parent/SBUD status where applicable.
