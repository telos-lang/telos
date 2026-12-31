# Handoff to the runtime performance planner

**Planning only. Implementation is paused at Priority 1.** The next agent should produce a detailed decision and implementation plan under this directory. Keep source changes, new benchmarks and work on compiler blockers deferred until the user authorizes execution. No plan item below is a claim that an optimization already works.

## Starting point

Use the `consolidation-candidate` worktree. The measured branch was `candidate/foundational-consolidation-20261216` at `201284b75064508405a0c8715d63218a615f0d39` plus substantial working changes. Recheck the branch and relevant diff. The commit alone cannot reconstruct either binary. Preserve the user's work, including changes that predate these patches.

1. Read the [result and uncertainty](priority-1/README.md), [counts and residual samples](priority-1/work.md) and [decision targets](implementation.md#what-would-count-as-progress). The [source and build comparison](priority-1/candidate.txt) identifies the measured resolver. The [isolated diff](priority-1/implementation.patch) excludes older changes in the same file.
2. Use the [earlier execution investigation](../execution/README.md) for history. The [corrected labels](priority-0/labels.csv), [writer coverage](packages/coverage.csv) and [cross-package profiles](packages/profile-summary.csv) supersede historical claims based on incorrect names or counters with no writer. The [cross-runtime research](runtime-research.md) explains what can be learned from other runtimes and which assumptions need Telos-specific proof.
3. Consult the [log index](../../../../logs/opt/README.md). The individual records cover [opcode labels](../../../../logs/opt/2026-12-29-runtime-opcode-histogram-labels.md), [counters](../../../../logs/opt/2026-12-29-runtime-counter-writers-and-coverage.md), [Ecom](../../../../logs/opt/2026-12-29-runtime-ecom-policy-benchmarks.md), [package probes](../../../../logs/opt/2026-12-29-runtime-package-execution-probes.md) and [local reuse](../../../../logs/opt/2026-12-29-runtime-callable-identity-reuse.md).

## What to carry forward

| Established observation | Planning consequence |
|---|---|
| [Priority 0](priority-0/README.md) preserved all 185 numeric IDs, fixed 28 labels and supplied 30 missing writers. Twenty-seven repaired fields have positive evidence. | Keep observers out of timed builds. Obtain witnesses before drawing conclusions from the remaining three zeros. |
| [Local reuse](priority-1/work.csv) removed 8,323 scanner, 4,103 cell, 10,007 fiscal, 9,754 or 9,753 Slotmap, 20,000 enterprise and 200,000 stress conversions per invocation. Generic dispatch recorded none. | Keep the first option borrowed for snapshot choice. Consume it only where layout requires it. Treat generic dispatch as a control for this path. A conversion count gives no estimate of distinct layout keys. |
| [Two release sessions](priority-1/times.csv) favored reuse on all six exposed workloads in both modes by median paired ratio. Supervised scanning fell 7.93% then 4.27%. The second interval was 0.9375–1.3946. | Keep the observed structural improvement separate from the unconfirmed speed target. Budget a quiet repeat with its own noise controls before using a percentage in a forecast. |
| The [long scanner](priority-1/work.md#scanner-profiles-after-the-change) still spent 104/802 supervised and 113/805 unrestricted samples in layout inside resolution. Outside both typing paths, receiver construction appeared in 148/802 and 144/805. | Layout has evidence across packages. Receiver work competes for first place on scanning alone. Fresh profiles are needed for pricing, State and Slotmap after Priority 1. |
| [Pricing stress](priority-0/README.md#where-the-pricing-samples-landed) originally spent about half its samples in method classification and invoked one million generated getters. Other consumers had different costs. | Keep pricing classification separate from completion. Do not sum overlapping sampled shares or infer that getters explain the entire pricing cost. |

## First planning deliverable

Write a decision document for whether and where to reuse canonical callable evidence layouts. Give each proposed patch an owner, precise symbols, preconditions, behavior on failure, retained memory bound, expected count change, measured comparator and a reason to stop. Leave all implementation steps in the future tense.

### 1. Specify the diagnostic experiment

Trace [conformance resolution](../../../../../../telos-core/src/typing/runtime_conformance.rs#L1210), [snapshot selection](../../../../../../telos-core/src/typing/runtime_conformance.rs#L100), [layout construction](../../../../../../telos-core/src/modules/compile.rs#L1918) and [inherent domain lookup](../../../../../../telos-core/src/modules/compile.rs#L1840). Separate the selected artifact aggregate from a defining pool or signature fallback. Determine where identity, snapshot and callable definition are already available. Use the original builder as the oracle.

Design a disposable measurement for requests, distinct exact callable and authority pairs, repeat distances, successful empty layouts, trait-default surfaces, marker-only constraints, nonempty layouts, failures, competing pools and replacements. Count inherited and conditional-domain lookups separately. Record per-key memory and first-use cost. Report distributions per workload, not one aggregate hit rate. A pointer reused after retirement cannot identify an authority. Specify how observations remain local to one live generation.

### 2. Decide which work can be skipped

| Evidence a future run could find | Smallest candidate to plan | Rejection condition |
|---|---|---|
| Repeated successful empty constraints and no trait-default surface | Associate the already-proven empty outcome with the exact immutable authority and callable. Return the supplied projected environment at the existing branch. | An empty witness vector alone, missing authority or unresolved marker proof would be treated as success. |
| Repeated nonempty layouts dominate | Reuse the builder's immutable ordered layout only. Materialize receiver and invocation evidence for each activation. | The key omits an owner, side, local ID, variant, inherent domain, selected authority or generation that can change the layout. |
| Low repetition, invalidation churn, large retained cost or uncertain lifetime | Leave the resolver as it is. Scope the pricing predicate or a scanner-specific receiver experiment independently. | Avoid adding a general cache merely because a builder appears on many stacks. |

Inspect [pool registration](../../../../../../telos-core/src/typing/registry.rs#L153), [artifact authority publication](../../../../../../telos-core/src/typing/registry.rs#L394), [module identity binding](../../../../../../telos-core/src/typing/registry.rs#L479), composed snapshots, source snapshot replacement, alias resolution and method semantic installation. List writers and lifetimes explicitly. Determine whether an existing immutable semantic product already supplies the answer. Compare eager preparation, an authority-owned lazy value and leaving the code untouched against the same costs. Do not assume any current epoch covers every writer.

Keep one source of semantic truth. A proposed accelerator must be disposable and must not root a world, receiver, local overlay, witness, borrowed environment or proof transaction. Do not cache failures across publication. Never carry caller or receiver coordinates into another callable's layout by index. Preserve type and projection validation, constructor evidence, definition-first lookup, error ordering, source range, checked return integrity, reflection, replacement semantics and control observations.

### 3. Specify the future verification sequence

* First define a shadow comparison that checks layout contents, order and provenance against the original builder before any use. Include a rejection and rollback rule for the first divergence. Exercise invalid IDs, missing authority with and without projected evidence, zero-slot constraints, trait defaults, competing pools, conditional members, exact variants, source-denied providers and replacement with captured worlds. Reuse the [seven library and three integration checks](priority-1/focused.sh) as a starting set.
* For any future authorized timing campaign, rebase the baseline on Priority 1. Keep all seven [guest inputs](priority-1/guest-inputs.json) and [same-policy comparisons](priority-1/protocol.md). Fix how to handle host interference in advance. Separate release, counter, histogram and sampling binaries. Keep stage scripts immutable during execution. Preserve raw failures, process load, power, registration, lock and artifact checks, order splits, per-pair ratios and repeat controls.
* Report package preparation, first result, warmed direct execution, guest heap, process peak RSS and host allocation volume separately. Include invalidation cost, retained bytes and the call count at which preparation pays for itself. Plan larger timing windows for high-variance guests. Five-entry means cannot establish p95 or p99 service latency.
* Apply the earlier targets as proposed engineering thresholds. For a cache, seek a repeatable 10% improvement on its target plus a second appropriate workload, exact semantic agreement and accounted memory. Investigate any recurring control slowdown above 2%, a paired interval wholly above 1, persistent memory growth above 5% or first-result regression above 3%. Define what would reject the proposal even if one benchmark improves.

## Alternatives to rank separately

1. Pricing. [Split method classification](calls.md#experiment-a-separate-fixed-metadata-from-receiver-evidence) into facts fixed by an admitted reference and conditions that depend on this receiver. Identify all lazy and replacement paths before proposing storage. Keep actual receiver, constructor, world, viewer and interception checks live.
2. State and Slotmap. Attribute host allocation to environment, recipe and owner clones. Compare borrowing existing interned payloads with the current call-entry path. Any borrowed value must end before registry mutation, reentry or collection. Keep Slotmap's native wrapper differences visible.
3. Scanner. Identify repeated exact-case receiver construction and the required enclosing specialization. Rule out loss of exact receiver identity or accidental retention across overlay transactions.
4. Generated getters. Use [provenance and site eligibility](getters.md) before any projection. Keep controller observations, access rules, represented reads, source locations and fallback before effects. Defer wider [interpreter](interpreter.md) and [allocation](products.md) changes until residual evidence supports them.

## Scope and stopping point

The full Ecom [Tuple projection failure](priority-0/investigation.md#failure-boundary) is a separate compiler issue. The timed library retained 38 modules. [URI, Numerics and package integration limitations](packages/record.md) remain separate. Plan admission work independently. Do not relax validation or treat a zero-selection run as a pass. The [last campaign](priority-1/README.md#stop-and-handoff) ended after two complete sessions. No queued experiment, open build or deferred implementation should auto-resume.

Return a ranked planning document, a source and ownership map, a correctness matrix, exact future commands, and criteria for proceeding or rejecting each candidate. Preserve this history. Stop before implementation.
