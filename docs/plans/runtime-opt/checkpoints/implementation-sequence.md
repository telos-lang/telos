# Runtime optimization implementation sequence

This checkpoint document converts the ticket graph into bounded implementation batches. It is not a replacement for canonical implementation-program lifecycle metadata.

## Checkpoint 0 — Baseline and attribution

Tickets: RTO-001.

Deliverables:

- same-revision release Ecom baseline;
- opcode/send/operator/frame/allocation counters;
- observer overhead measurement;
- ranked profile hypotheses.

Exit gate:

- can explain the dominant work of both pricing and fiscal with counters plus profiler evidence.

## Checkpoint 1 — Structured invocation site

Tickets: first slice of RTO-002.

Target one ordinary fixed-arity method call.

Implementation:

1. define runtime invocation-site shape;
2. lower it from selector once;
3. serialize/reconstruct through artifact path;
4. validate at admission;
5. teach `invoke_at` to use it;
6. preserve current cache/miss/Family semantics.

Exit gate:

- warmed fixed call performs zero selector decode/layout construction;
- source and source-free execution agree;
- Ecom/microbench measured.

Do not include direct selected targets yet unless schema design makes the field unavoidable.

## Checkpoint 2 — Numeric specialization proof

Tickets: first slice of RTO-003.

Implementation:

1. select highest-count fiscal operator;
2. document exact bilateral authority/invalidation rule;
3. add one quickening/specialization state;
4. use existing numeric exact kernel for overflow;
5. force fallback cases in tests.

Exit gate:

- fiscal generic bilateral resolution count drops by the exact expected amount;
- semantics unchanged under overrides/reflection/overflow cases;
- measurable release benefit or ticket re-evaluation.

## Checkpoint 3 — Selected call activation

Tickets: RTO-004.

Start with one existing exact executable target category, preferably one already represented in `ExecutableSemanticPool`.

Implementation:

1. resolve/install exact target once;
2. attach target to structured site;
3. guard authority;
4. call existing selected activation seam;
5. skip hierarchy/IC lookup.

Exit gate:

- zero ordinary lookup/IC probe for that category;
- checked/environment behavior unchanged;
- source-free artifact works.

## Checkpoint 4 — Exact bound callable

Tickets: RTO-005.

Before code, resolve Q1 in `QUESTIONS.md`.

Implementation:

1. trace acquisition object;
2. distinguish exact from pattern Family;
3. retain/reuse selected target/layout/world;
4. direct repeated `call` to activation.

Exit gate:

- Ecom `apply` path confirmed exact;
- repeated calls do zero candidate enumeration/selector reconstruction;
- historical/current-world behavior has focused tests.

## Checkpoint 5 — Data/component execution and product virtualization

Tickets: RTO-006 plus canonical LANG005.C1.P2 qualification.

Implementation:

1. verify current LANG005 P2 state against the active branch;
2. measure which Ecom Data constructions can remain virtual;
3. use scalar component slots for virtualized products;
4. eliminate duplicate descriptor/layout/component mapping work for materialized GetDataComponent;
5. route exact trait-selected DataComponent through the same projection substrate;
6. preserve represented-slot Rep.read semantics and getter dispatch as distinct behavior.

Exit gate:

- virtualizable Ecom product constructions do not allocate;
- materialized Rate/Money component reads avoid redundant descriptor work;
- incompatible/represented layout behavior remains exact.

## Checkpoint 6 — Reprofile

Before RTO-007 through RTO-011, rerun RTO-001.

Required decision:

- is remaining cost dominated by interpreter loop/frame, polling, allocation, or representation?

The original ticket priority is allowed to change here.

## Checkpoint 7A — Interpreter state

Ticket: RTO-007.

Only execute if frame/IP mechanics remain visible.

## Checkpoint 7B — Safepoint polling

Ticket: RTO-008.

Can proceed independently if per-opcode polling remains measurable and latency contract is known.

## Checkpoint 7C — DispatchKey

Ticket: RTO-010.

Only after Value metadata budget is coordinated with RTO-009.

## Checkpoint 8 — Residual allocation and representation

Tickets: RTO-011, then the residual compact-materialization portion of RTO-009 only if justified.

LANG005 P2 scalar replacement should already have been qualified at Checkpoint 5.

Order:

1. profile remaining materialized Data allocations and GC;
2. classify why each hot product still materializes;
3. prefer call/inlining/escape improvements when materialization is caused by call boundaries;
4. evaluate one compact materialized representation only if residual allocation remains dominant;
5. broaden representation only after differential tests.

## Checkpoint 9 — Post-M2 architecture review

Evaluate whether Telos has reached the structured-executable interpreter target:

- predecoded sites;
- numeric specialization;
- direct selected calls;
- cheap exact bound calls;
- direct components;
- measured interpreter loop;
- coherent Value metadata.

Only then revisit RTO-012.

## Checkpoint 10 — Tiering/JIT spike

Ticket: RTO-012.

A spike is authorized only if remaining steady-state overhead justifies native compilation and the deoptimization metadata is stable.
