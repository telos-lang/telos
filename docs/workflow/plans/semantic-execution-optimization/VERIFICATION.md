# Semantic execution verification protocol

## G0 — release baseline

Use the existing [SCN-001](../../tasks/open/semantic-compilation-next-wave/SCN-001-qualification-baseline.md), [SBUD-010](../../tasks/open/semantic-analysis-budget-optimization/SBUD-010-scaling-regression-and-qualification.md) and [SCN-023](../../tasks/open/semantic-compilation-next-wave/SCN-023-final-qualification.md) protocols. Record exact source revision, release build/feature flags, toolchain, hardware, input and Universe digests, artifact/state isolation and raw logs. Exclude Rust build time and distinguish Universe preparation. At least five matched repetitions per representative timing arm; report median, dispersion and every failure. Compare observer-off/on and verify structural counters against known fixtures.

Workloads: Universe, Ecom, original monolithic CLI scanner, Weave composable API, Numbers; add disconnected inference graphs, trait/conformance population scaling, candidate ambiguity, nested loops, structural substitution and retained workspace edit/revert. Verify fixture paths and commands at implementation HEAD; no historical debug or runtime timings are current semantic release evidence.

Separate clean check, clean build, dependency import, no-op fresh process, body edit, signature/guard edit, matching/unrelated conformance edit, dependency implementation edit, retained-session edit, repeated history and lowering. Record wall/CPU, peak/retained RSS, allocations, stage time and actual providers.

## Structural counters

Extend existing telos-observability and query metrics; do not introduce duplicate control or recorder.

| Family | Counters / distribution |
|---|---|
| Inference | edges/constraints visited, no-change visits, bound deltas, copied entries, queue peak |
| Candidate | bucket reads, contributions and trait requirements visited, head matches, pruned reasons, probes, fork/journal bytes, solver replays |
| Flow | source replays, semantic transfers, unchanged skips, key entries, joins, edge retractions, final publication passes |
| Goals/substitution | unique authority-qualified goals, hits/misses, key cost, dependency replay, rewrite visits, skipped subtrees, summary/cache bytes |
| Publication | changed vs copied/scanned entries per root, retired products, rollback journal entries |
| Persistence/import | provider entry, evidence-only green, served typed value, early cutoff, validation/decode/relocation/materialization times and bytes, rejection reason |

Do not sum overlapping metrics or count green evidence as a served value. Attribute observer overhead separately. Structural counts may differ legitimately with avoided work; preserve exact authoritative terminal behavior under agreed resource policy.

## G1 — semantic parity

Compare old/new or reference/optimized using stable canonical identities: expression and binding types, selected/ambiguous callable, generic substitutions/residuals, witnesses/proofs, flow and abrupt edges, static values, diagnostics/causality, source attachments and lowering/executable semantics. Include invalid inputs and cancellation/resource boundaries. Numeric arena indices can differ only with valid relocation. Exercise rollback failpoints and held snapshots where applicable.

## G2 — structural scaling

| Ticket | Vary | Hold fixed | Acceptance |
|---|---|---|---|
| [opt.semantic.cfg-transfer](../../tasks/planned/semantic-execution-optimization/opt.semantic.cfg-transfer.md) | Invariant loop work | Changed facts | No production replay on certified lanes; count final publication separately |
| [opt.semantic.inference-edge-worklist](../../tasks/planned/semantic-execution-optimization/opt.semantic.inference-edge-worklist.md) | Disconnected edges | Affected component | No unrelated edge visits after initialization |
| [opt.semantic.candidate-transaction](../../tasks/planned/semantic-execution-optimization/opt.semantic.candidate-transaction.md) | Inherited solver size | Candidate mutations | Rollback cost follows mutation count |
| [opt.semantic.candidate-pruning](../../tasks/planned/semantic-execution-optimization/opt.semantic.candidate-pruning.md) | Definitely incompatible candidates | Viable candidates | Full probes limited to viable alternatives |
| [opt.semantic.goal-memoization](../../tasks/planned/semantic-execution-optimization/opt.semantic.goal-memoization.md) | Repeated goals | Distinct certified goals | No repeated solving for eligible goals under same authority |
| [opt.semantic.substitution-deps](../../tasks/planned/semantic-execution-optimization/opt.semantic.substitution-deps.md) | Unaffected type size | Affected binder path | No traversal on certified disjoint subtrees |
| [opt.semantic.candidate-index](../../tasks/planned/semantic-execution-optimization/opt.semantic.candidate-index.md) | Unrelated traits/conformances | Applicable buckets | No unrelated enumeration |
| [opt.compile.pre-provider-reuse](../../tasks/planned/semantic-execution-optimization/opt.compile.pre-provider-reuse.md) | Unchanged prior bodies | Edited bodies | Usable values served without provider |
| [opt.semantic.snapshot-delta](../../tasks/planned/semantic-execution-optimization/opt.semantic.snapshot-delta.md) | Untouched modules/history | Changed body | No full-root copy for optimized roots |
| [opt.compile.lazy-semantic-import](../../tasks/planned/semantic-execution-optimization/opt.compile.lazy-semantic-import.md) | Unreferenced exports | Referenced products | Optional materialization follows demand; mandatory validation separate |

## G3 — matched integrated release qualification

Use existing OPT-010/SBUD-010/SCN-023 gates rather than inventing independent campaign thresholds. For SCN-006 use its documented provisional ARTF003 targets (eligible nodes green before provider >=90%, warm provider time <=25% cold, actual values available) and record exclusions and all-node denominator. No timing target for a ticket may be claimed achieved without matched measurements. If no material net gain or authority blocked, retain partial/deferred status with evidence and owner reconciliation.

## Evidence record

For each slice record source/commit, owner, baseline/optimized commands and configuration, fixtures, output equivalence, structural counts, time/dispersion, memory, failures, unimplemented paths and exact gate disposition. Evidence belongs with the existing owning program or its linked evidence directory; the plan ledger links rather than duplicates. Planning changes alone do not require compiler test execution and are not implementation evidence.
