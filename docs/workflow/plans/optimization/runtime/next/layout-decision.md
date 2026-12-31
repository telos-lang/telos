# Runtime work after Priority 1

**Decision for Priority 2. Keep the current resolver in production.** The first authorized patch will measure repeated calls to `callable_generic_evidence` in a disposable build. A cache will earn a trial only if the same admitted callable repeatedly asks the same live authority for the same successful answer, and skipping those builds can repay the lookup. Low reuse will close this experiment with no runtime change.

This is a planning record for the [planner handoff](planner-handoff.md). Implementation remains paused. None of the experiments, tests or timings below has run as part of this plan.

| What the implementer will need | Where to start |
|---|---|
| Call order, ownership, writers and retirement | [Source and lifetime map](layout-authority.md) |
| First patch, measurements, capacity model and conditional patches | [Layout experiments](layout-patches.md) |
| Event order, invalidation, sample trace and expected counts | [Census and replay](layout-census.md) |
| Entry admission, memory charges and release | [Retention plan](layout-retention.md) |
| Next independent patch and exact comparison commands | [Pricing classification](pricing-classification.md) |
| Oracle comparison, adverse cases and rollback | [Correctness matrix](runtime-correctness.md) |
| Scratch inputs, focused selectors, release pairs and decision rules | [Execution runbook](runtime-runbook.md) |
| Priorities 4–8, trial selection, focused checks and comparison | [Implementation steps and commands](runtime-trials.md) |
| Independent patches and admission work | [Workload plans](runtime-alternatives.md) |

## Starting evidence

The branch is `candidate/foundational-consolidation-20261216` in `consolidation-candidate` over `201284b75064508405a0c8715d63218a615f0d39`. The [resolver digest](priority-1/candidate.txt) starts with `22a70afcede1`. The [isolated patch](priority-1/implementation.patch) already belongs in the baseline. A checkout of HEAD alone would lose it.

**Use the frozen inputs for an exact comparison.** During planning for Priorities 4–8, 33 of the 3,398 listed build files differed in the shared checkout and the freeze scope contained 32 additional files. The resolver still matched. VM changes now include [operator world capture](../../../../../../telos-core/src/vm/send.rs#L94). The three classifier call sites still perform the same inquiries at different line numbers. The [original scratch root](priority-1/start.txt) still held all 3,398 [release inputs](priority-1/inputs-after.csv) and 363 [guest inputs](priority-1/guest-inputs.json) with matching hashes and no extra files in either inventory. That temporary path can disappear. The [runbook](runtime-runbook.md#freeze-priority-1) will copy and check it before use or start a separately identified series.

[Priority 0](priority-0/README.md) corrected 28 opcode labels while preserving 185 numeric IDs. Only 27 of the 30 repaired counters have [positive witnesses](packages/coverage.csv). The [three missing checks](runtime-trials.md#three-counters-without-positive-witnesses) cover bound methods, symbolic proxy rest arguments and nonlocal returns. The [earlier investigation](../execution/README.md) explains the historical priorities. The corrected counters and profiles will govern new estimates.

[Priority 1](priority-1/work.md) removed one conversion per qualifying visit. All 2,521,865 differential comparisons agreed. In two sessions supervised scanning improved by paired medians of 7.93% and 4.27%. The [second ratio interval](priority-1/times.csv) was 0.9375–1.3946. The work reduction stands. The speed claim remains open. A confirmation of that claim would require its own older baseline and quiet comparison, outside this plan.

The post-change long scanner still has 104/802 supervised and 113/805 unrestricted stacks in layout inside resolution. Receiver construction outside the two typing paths appears in 148/802 and 144/805. The [earlier cross-package profiles](packages/profile-summary.csv) also put layout on pricing, State and Slotmap stacks. Those three need fresh profiles on Priority 1. Samples overlap and come from different scales. They cannot be converted into a guaranteed saving or a count of distinct keys.

## Cost targets from the two sessions

These estimates use the [archived probe records](priority-1/differential.jsonl) and [release medians](priority-1/times.csv). They measure the saving a patch would need. The cost of a lookup or a layout build is still unknown.

For each row and policy, take the two `[runtime-counters-json]` records from the matching shadow and reuse processes. Check both windows, divide `vm.send.environment_checks` and `environment_required` by `iterations` and compare with [qualifying resolver visits](priority-1/work.csv). The following rates agree between arms. They also agree between policies except for Slotmap, shown supervised first.

| Guest | Counted checks per entry | True decisions | Layout requests | Net ns per request for 10% on layout | Net ns per counted check for 3% on classification |
|---|---:|---:|---:|---:|---:|
| Scan | 8,454 | 8,323 | 8,323 | 448 / 444 | 132 / 131 |
| Generic dispatch | 38,235 | 0 | 0 | No exposure | 18 / 18 |
| State | 4,107 | 4,103 | 4,103 | 451 / 443 | 135 / 133 |
| Fiscal | 55,258 | 10,007 | 10,007 | 759 / 736 | 41 / 40 |
| Slotmap | 10,528 / 10,527 | 9,754 / 9,753 | 9,754 / 9,753 | 629 / 623 | 175 / 173 |
| Enterprise | 120,002 | 20,000 | 20,000 | 776 / 743 | 39 / 37 |
| Stress | 1,200,002 | 200,000 | 200,000 | 757 / 745 | 38 / 37 |

The two cost columns use **supervised main / repeat**. Multiply that session's `after_ms` by 1,000,000 and the proposed target fraction, then divide by the corresponding count. Round only at the end. These are reference scales for prioritization. The [release gates](runtime-runbook.md#decision-rules) apply the target to the declared primary and use paired ratios. They do not require every row to reach the primary target.

* If 50% of scan requests hit, the repeat session would require about 888 ns saved **per hit** after accounting for the work on misses too. First-use, invalidation and lookup costs increase the gross saving required. Substitute the [bounded replay](layout-census.md#worked-replay) hit count before deciding.
* If every counted stress check qualified, the repeat session would require about 37 ns saved per check for the local pricing patch. A 10% storage patch would need about 124 ns per check at that coverage. Use the [actual caller and eligible-row counts](pricing-classification.md#t1-count-the-three-callers) for the trial. The send counters exclude one proxy caller.
* Generic dispatch exercises the classifier even though it never requests a layout. Its 38,235 false answers could include absent records. Establish how many reach the duplicate read before using it as a second exposed workload. Equal totals for true decisions and layout requests on other rows establish no one-to-one call relationship.

## Ranked work

Each comparison will change one mechanism. Each new experiment will start from Priority 1 or a newly frozen, explicitly accepted successor with a recorded delta. A losing patch will stay out of the next baseline.

| Rank | Owner and first action | Primary and independent check | Decision that will end the work |
|---|---|---|---|
| 2 | Runtime typing will count exact layout requests, then trial at most one of the two outcomes below. | Supervised `scanDigits`, then `replaceCell`. Generic dispatch will control for zero resolver exposure. | A bounded trial will need a credible 10% opportunity and repeated work on the second guest. Otherwise the resolver will stay unchanged. |
| 3 | [Pricing classification](pricing-classification.md) will share the existing record read inside one predicate. Definition facts will need a separate trial. | Supervised stress, enterprise at a second scale, then fiscal or another exposed guest. | The predicate must still agree on every receiver. If fixed work is small, the plan will stop at attribution. |
| 4 | [Generic entry](generic-call-entry.md) will locate host allocations before trying a shorter borrow. | State cell, Slotmap. Scanner and pricing will control for regressions. | No clone saving will justify a new binding authority or a borrow across VM mutation. |
| 5 | [Scanner receivers](scanner-receivers.md) will test removing the descriptor copy. | Supervised scan, long scan and an independent exact-case consumer. | This will become the next scanner experiment if layout has little headroom. Failure to preserve exact cases will end the trial. |
| 6 | [Generated getters](getter-projection.md) will count eligible sites after pricing classification. | Unrestricted stress and enterprise, then fiscal or slots. Supervised execution must decline. | Absent provenance or observable frames will keep ordinary activation. |
| 7 | [Slotmap misses](slotmap-dispatch.md) and [Family activation](family-activation.md) will have separate censuses. | Slots for misses, pricing for Family. | Neither experiment will start with a wider cache or freeze a live method. |
| 8 | [Interpreter](interpreter-trials.md), [allocation](allocation-trials.md) and [numeric](numeric-trials.md) trials will each need a fresh profile and a single demonstrated cost. | The affected guest and an independent application. | Broader interpreter, value, numeric and collector work will stay deferred. |

## What will qualify for reuse

The initial scope will be the **currently published composed artifact authority only**. Every measured Priority 1 layout request took that branch. Defining pools, signature fallbacks and metadata-only calls will remain live controls. The resolver will still perform alias resolution, installation, identity projection, authority selection, constructor reads and validation in their existing order on every visit. The [builder](../../../../../../telos-core/src/modules/compile.rs#L1918) will remain the only way to produce a layout.

| Outcome in the census | Trial | What will still run |
|---|---|---|
| Successful empty constraints and absent trait-default surface account for enough avoidable work | **Empty result first.** One positive fact for the complete callable in that immutable publication will allow the existing return of the supplied projected ID. | The instance trait-surface condition will be checked again. A missing projection, empty slot list, empty signature or failed build will never establish this fact. |
| Repeated nonempty successes carry the cost and the empty trial cannot clear the target | **Ordered environment only, conditional on [a complete byte charge](layout-retention.md#ordered-environments).** No such bound has been established. A qualifying trial would share the original immutable lexical environment and its origins. | Substitution, marker proof, header planning, constructor and receiver evidence, materialization, world capture and checks will run for this activation. Trait defaults will stay on the builder in the first trial. |
| Sparse repeats, ambiguous provenance, high churn, unsafe retention, inadequate savings or a missing authority dependency | **No storage.** The record will identify the limiting factor per guest. | Pricing or the scanner experiment will proceed independently if authorized. |

A success with no executable slots can still impose a conformance, subtype or equivalence obligation. An instance trait default can require receiver work even with empty constraints. The two cases will have their own negative tests.

## Comparing preparation strategies

The comparison will use the same process trace, publication boundaries, callable population, first-result clock, two policies and memory accounting. Let `R` be layout requests, `H` eligible hits under the proposed limit and `P` the number of eager preparation attempts, including unused callables.

| Strategy | Builder calls, including setup | Retention and costs to charge | Verdict |
|---|---|---|---|
| Current code | `R` | No extra retained state. Each request pays its own build. | Default and rollback path. |
| Eager preparation | `P + R - H` | Enumeration, composition, unused work, discarded failures, duplicate records, bytes before first use and rebuilding on publication. | Model only. Installation can precede final identity binding and would force lazy composition. No new admission failures or eager publication will be allowed. |
| Lazy under the selected authority | `R - H` with one build on a miss | Lookup on each eligible request, positive inserts, per-key bytes, collision or capacity declines, teardown and refills. | Only proposed storage trial. A miss will consume its original result once. Every failure will keep its original path. |

The comparison will report realized hits and the unbounded best case by outcome. Equality of layout bytes across authorities will never permit reuse. The [runbook](runtime-runbook.md#decision-rules) defines the two-session targets, cold cost, break-even and regression vetoes.

## What each gate will deliver

The implementer will reserve a fresh run directory for each attempt and retain it before scratch cleanup. These are future outputs. The existing Priority 0 and Priority 1 directories will remain read-only.

| Gate | Required record | Next action |
|---|---|---|
| G1, opportunity | `requests.csv` by workload, policy, phase and outcome, `reuse.csv` by authority and capacity, `costs.csv` with first use, allocation and retirement, plus raw streams and profile exclusions | Select empty, ordered or neither. Only one storage design will advance. |
| G2, shadow | `shadow.jsonl` with cold, hit, bypass and invalidation counts, test names, first divergence or zero mismatches and complete writer coverage | Any disagreement will block use. A pass will permit an enabled diagnostic. |
| G3, enabled | Paired off/enabled VM, site, heap, identity and error records with predicted and actual work deltas, memory bound tests and a scoped candidate patch | Only an explained work reduction with exact agreement will justify timing. |
| G4, release | Both raw sessions, A/A review, hashes, order splits, time intervals, host and guest costs, break-even and residual exclusions | The owner will record retain, narrow, reject or inconclusive and identify the next independent patch. |

At each gate the executor will record the first failure and compare it with the frozen base. A mechanical repair will get a focused rerun only. A semantic repair will require a cause, predicted change and discriminating test before one serious attempt. A surviving discrepancy or change to authority will trigger consultation. Unrelated baseline failures will remain separate with their original diagnostics.

## Scope and ownership

[Call preparation](../../../../tasks/open/opt.call.preparation-and-conformance-reuse.md) owns this slice. Its [typing authority prerequisite](../../../../tasks/open/opt.runtime.typing-authority.md) remains open. The census can proceed independently. Authority-dependent promotion will require the owner to establish the covered selection and replacement contract, including source-denied competing pools. Any unresolved dependency will stay explicit. [Metadata lifetime](../../../../tasks/open/opt.runtime.metadata-memory-and-resource-lifetime.md) and [qualification](../../../../tasks/open/opt.runtime.observability-and-performance-qualification.md) retain their broader acceptance criteria.

**Fixed.** The selected snapshot, canonical builder, evidence coordinates, checks, observations and execution policy will remain authoritative. No proof cache, artifact change, new semantic database, compiler repair or new benchmark belongs in the first patch.

**Verify first.** The executor will check the live writers, observed outcomes, manifests, guest identities and first-use costs before choosing a storage patch. Private helper names, instrumentation locations and file splits may follow mechanical drift. If a change needs new authority, GC roots, lifetime, control semantics or weaker validation, work on it will stop under the [consultation protocol](../../../../../agents/shared-consultation-escalation-protocol.md).

At execution start the implementer will link the authorized slice to its existing implementation owner and checkpoint under the [record convention](../../../../../agents/implementation-record-lifecycle-convention.md). The checkpoint will record the comparison base, decisions, consultations, actual gates, exclusions and next action. A numbered plan will finish with its walkthrough and handoff. The [optimization log](../../../../logs/opt/README.md) will receive an achievement only after implementation and supporting evidence. This plan closes no tickets.
