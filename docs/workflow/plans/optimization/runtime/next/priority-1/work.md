# Work removed by identity reuse

[Production patch](implementation.patch) · [Probe generator](probe.py) · [Raw observations](differential.jsonl) · [Counts](work.csv) · [Comparison log](differential-summary.txt)

The original resolver converted the same stable callable twice on every visit that reached layout construction. The [first conversion](../../../../../../../telos-core/src/typing/runtime_conformance.rs#L1264) still happens after method installation. Pool selection borrows the optional result. The [layout path](../../../../../../../telos-core/src/typing/runtime_conformance.rs#L1308) now consumes it. The saved identity belongs to this activation. There is no cache to invalidate and no change to world capture, dispatch, generic evidence, receiver authority or collection policy. [The intervening reads](protocol.md#why-a-local-move-can-work) explain why the reuse is local.

## Direct evidence

The diagnostic copy performed 2,521,865 equality comparisons in the 14 original-path windows. Every optional identity agreed, including owner, selector, side and local ID. Each original window has a matching reuse window with the same number of visits. The reuse setting recorded zero second conversions. In both settings every observed visit used artifact authority and reached the layout. There were no absent identities or early returns in these guests. The two [new Rust tests](../../../../../../../telos-core/src/typing/runtime_conformance.rs#L2541) exercise behavior the timed guests miss.

These are **conversions removed per invocation**, each equal to the number remaining at this resolver. Dispatch counts and guest allocations are per invocation too. The last three columns describe guest activity that remained identical between the two settings of the probe at a fixed policy.

| Workload | Supervised removed | Unrestricted removed | Supervised dispatches | Unrestricted dispatches | Guest allocations |
|---|---:|---:|---:|---:|---:|
| Parse kernel scan | 8,323 | 8,323 | 949,434 | 815,285 | 258 |
| Generic dispatch | 0 | 0 | 229,417 | 229,416 | 1 |
| State cell | 4,103 | 4,103 | 131,171 | 102,494 | 3 |
| Fiscal rounding | 10,007 | 10,007 | 1,168,484 | 1,017,714 | 1 |
| Slotmap | 9,754 | 9,753 | 300,605 | 299,315 | 2,061 |
| Enterprise pricing | 20,000 | 20,000 | 950,041 | 870,038 | 30,004 |
| Stress pricing | 200,000 | 200,000 | 9,500,041 | 8,700,038 | 300,004 |

The two policies can execute different physical instructions. Slotmap made 10,785 source pushes under supervision and 10,784 unrestricted. The single-visit difference agrees with the [earlier wrapper observation](../packages/reconciliation.csv). Generic dispatch made 38,235 source pushes per invocation without entering this resolver. Any change in its timing needs an explanation outside the saved conversions.

[Counter comparison](observations.py) matched every reported VM field, site row and heap field except elapsed GC time, which remains in the raw records. Enterprise triggered 16 collections and stress 163 per five measured entries in each policy and setting. No other guest collected. The probe compares execution paths in an instrumented copy. The release binaries contain neither the switch nor the observer. Guest allocation totals cannot measure Rust allocations for the projected identity.

## Correctness checks

* [Seven library tests](focused-lib.txt) cover projected evidence with a missing identity, the bounded-call error without authority, type environment error precedence, failure at layout, definition-first selection across competing pools, exact receiver specialization, zero-slot constraints, parent validation, return integrity and replacement under a captured dispatch world.
* [Three integration tests](focused-core.txt) execute an exact variant descriptor, value-classified type arguments and an inherited generic method after source removal. The [fixture record](replay.md#test-fixtures-and-failures) retains both failed setup attempts. The final fixture asserts the presence of an accepted definition before testing pool selection.
* The primary proof of ordering combines the unchanged control flow with exact error variants and messages in the new test. It does not establish source-range equivalence for every guest error. There was no change to span construction. None of the seven guest benchmarks exercises an unconvertible identity.

## Scanner profiles after the change

The longer 6,144-scan consumer exposes enough steady execution to sample. The [before](profiles/before/stack-paths.csv) and [after](profiles/after/stack-paths.csv) captures use distinct relinks. Counts here mean one hit per main-thread stack containing the named region. A child can count toward its parent. Read identity and layout as two observations inside the resolver. The receiver row uses the [before](profiles/before/stack-work.csv) and [after](profiles/after/stack-work.csv) counts outside the two typing paths.

| Region | Supervised before / 763 | Supervised after / 802 | Unrestricted before / 797 | Unrestricted after / 805 |
|---|---:|---:|---:|---:|
| Conformance resolver | 291 (38.1%) | 227 (28.3%) | 274 (34.4%) | 240 (29.8%) |
| Identity inside resolver | 91 (11.9%) | 41 (5.1%) | 81 (10.2%) | 44 (5.5%) |
| Selector decode inside resolver | 35 (4.6%) | 12 (1.5%) | 34 (4.3%) | 20 (2.5%) |
| Evidence layout inside resolver | 122 (16.0%) | 104 (13.0%) | 96 (12.0%) | 113 (14.0%) |
| Receiver type outside typing paths | 100 (13.1%) | 148 (18.5%) | 149 (18.7%) | 144 (17.9%) |

The first supervised attempt on each build started too early for the conservative window test, by 286 ms and 181 ms respectively. The [attempt log](profile-progress.txt) includes both exclusions and all four accepted captures. The raw compressed stacks and sampler metadata are in the [baseline](profiles/before/) and [candidate](profiles/after/) directories. The one-second samples support a smaller identity share. They cannot assign a duration to the eliminated call. The hard count comes from the independent differential probe.

Evidence layout accounts for 104 of 227 supervised and 113 of 240 unrestricted resolver samples after reuse. Count distinct callable and snapshot pairs next, then classify successful empty layouts separately from no proof, marker-only obligations and nonempty evidence. Do this before adding storage. Receiver type construction remains a strong scanner-specific alternative. A rising share after removing other work does not establish a slowdown.
