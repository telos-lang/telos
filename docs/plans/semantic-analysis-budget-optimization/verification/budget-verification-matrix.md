# Semantic budget verification matrix

The verification strategy has four independent gates:

1. **terminal correctness** — resource failure is never semantic rejection;
2. **authority correctness** — child work cannot mint hard capacity or ignore cancellation;
3. **structural scaling** — work removal is visible in deterministic counters;
4. **performance qualification** — matched release runs validate practical latency/memory.

Wall time alone cannot close a ticket.

## A. Terminal propagation matrix

| Origin | Forced condition | Required top-level result |
|---|---|---|
| body statement charge | zero/tiny Steps | exact `BudgetExceeded` |
| call inference | tiny Steps/SCC | callable/query `BudgetExceeded`, not fallback semantic error |
| subtype relation | tiny Steps/RelationPairs/Depth | structured budget terminal |
| flow contract reconciliation | tiny relation budget | budget terminal, not `Refuted`/`Blocked` by loss |
| row solve | zero Steps | `BudgetExceeded`, not `KindMismatch` |
| row solve | cancelled token | `Cancelled`, not `KindMismatch` |
| coverage | tiny Steps | budget terminal, no impossible/redundant arm fabricated |
| GADT proof | tiny Steps/Depth | budget terminal, no owner conflict fabricated |
| sequence spread relation | tiny Steps | budget terminal, no initializer mismatch fabricated |
| enum requirement relation | tiny Steps | budget terminal, no incompatible requirement fabricated |
| trait generic constraint relation | tiny Steps | budget terminal, no constraint-unsatisfied fabricated |

Also assert the query report retains the actual `BudgetKind`, `limit` and low-level `used` count instead of reconstructing `Steps(max,max)`.

## B. Cancellation propagation matrix

Cancel the root token before or during:

- loop probe;
- flow-state join reconciliation;
- relation recursion;
- inference propagation;
- projection normalization;
- generic conformance proof;
- coverage/GADT work;
- row solve;
- static semantic operation.

Every child must observe the root cancellation. Fresh dummy/default tokens are allowed only at documented standalone roots/tests.

## C. Hard-authority anti-bypass tests

Construct equivalent semantic work in multiple shapes:

~~~text
one large callable
same operations split into two helper callables
same operations split into N helper callables
same dependency preflight performed through extra provider boundary
~~~

The local/query allowance may differ according to documented policy, but total hard capacity must not multiply simply because the graph has more callable/provider nodes.

Add direct tests for `fork_query_scope`: local counters reset, shared hard usage does not.

## D. Finite grant tests

For one exact static iteration site, force loop stabilization to take:

- 1 probe;
- 2 probes;
- maximum normal probes;
- exhausted-convergence path.

Assert the total local grant for the site is identical in every case.

Test nested exact static iterations with different `StaticIterationPathStep` identities: each genuine semantic instance can receive its grant, while all consume the same hard ledger.

Test arithmetic overflow and enormous finite extent; neither may saturate into effectively unlimited hard work.

## E. Scanner regression

Preserve the branch's monolithic `packages/cli/src/scanner.telos::scan` shape as a fixture.

Collect:

- total hard/query work;
- work by `SemanticWorkKind`;
- outer loop probe iterations;
- nested loop transfer counts;
- relation/inference/projection/coverage counts;
- flow join/widen/fixpoint structural counts;
- finite grants, if any;
- terminal source/work site.

Acceptance after opt.semantic.cfg-worklist-loop-fixed-point-analysis/005: normal policy completes without helper extraction and without raising the baseline global threshold as the fix.

## F. Synthetic scaling families

Recommended sizes: 16, 32, 64, 128, 256, 512 where compilation cost is practical.

| Family | Independent variable | Primary signal |
|---|---|---|
| straight-line statements/calls | N | general callable scaling |
| one runtime loop | body N | replay elimination |
| sibling loops | loop count | additive overhead |
| nested loops | depth | invariant-work multiplication |
| match | arm count | coverage |
| nested/payload/GADT match | shape depth | coverage + GADT |
| generic calls | constraints/variables | inference |
| relation DAG | repeated pair structure | relation reuse |
| projection chain | associated depth | normalization/proof |
| row inference | fields/row vars | row solver |
| live-flow loop | live bindings/fields | join/widen/memory |
| exact static for | item count | finite-grant policy |

Do not require one universal asymptotic bound for every expressive type feature. Require that ordinary families do not exhibit avoidable whole-body replay or repeated unchanged proof work.

## G. Provisional engineering envelope

These are **qualification probes, not language limits**:

- ~2,000 executable AST nodes in one ordinary callable;
- ~512 CFG nodes;
- ~1,000 ordinary call sites;
- ~256 non-pathological match arms;
- four nested runtime loops;
- ~250 simultaneously live flow bindings.

Why keep an initial envelope: without a target, “large function” is untestable. After instrumentation, replace these values with repository percentiles plus explicit headroom. Never make them syntax restrictions.

## H. Cold/incremental parity

For each optimization compare a retained session with a fresh analysis after:

- no-op update;
- comment/range-only edit;
- private body edit;
- loop condition/body edit;
- public signature edit;
- generic bound edit;
- enum/data shape edit;
- conformance add/remove;
- imported overload/candidate change.

Compare stable/canonical outputs:

- callable completion status;
- expression type knowledge;
- call/dispatch resolution;
- pattern resolution;
- diagnostics;
- flow/return facts;
- semantic dependency fingerprints;
- proof/conformance dependencies;
- lowering-relevant products.

Do not compare ephemeral IDs across unrelated stores unless stability is guaranteed.

## I. Structural metrics

Required budget-specific counters:

- root hard work;
- query-local work;
- work by category;
- query scopes forked;
- finite grants requested/applied/deduplicated;
- budget exhaustions by dimension/work kind;
- loop solver invocations/probe iterations/exhaustions;
- CFG blocks transferred/requeued;
- flow bindings/fields/proofs visited in joins/widens/keys;
- authoritative relation requests and terminal outcomes.

Reuse opt.runtime.allocation-and-memory-observability/opt.runtime.observability-and-performance-qualification counters for solver/allocation details rather than duplicating telemetry.

## J. Repository guard checks

After opt.semantic.bounded-authoritative-relation-calls:

~~~text
rg 'relation::is_subtype\(|\bis_subtype\('   telos-semantic/src/checker   telos-semantic/src/traits.rs   telos-semantic/src/impls.rs   telos-semantic/src/enum_requirements.rs
~~~

Every remaining production hit must be explicitly classified as non-authoritative or migrated.

After opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes, audit:

~~~text
rg 'QueryBudget::default\(\)|QueryBudget::new\(|CancellationToken::new\(\)'   telos-semantic/src telos-core/src
~~~

Maintain an allowlist of explicit root/service constructors and tests; transitive semantic operations must not appear.

## K. Closure rule

A ticket is VERIFIED only with:

- focused correctness tests;
- exact source revision;
- relevant structural counters;
- cold/incremental equivalence where applicable;
- no blanket budget increase;
- any memory/latency claim backed by matched performance evidence.
