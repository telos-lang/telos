# Claim-to-evidence ledger template

Status: NOT RUN. The rows identify required evidence, not achieved results.

| Claim | Probe set | Needed evidence | Current status |
|---|---|---|---|
| Unique, covered, covariant finite dispatch | P01–P03, P05–P07 | Independent finite oracle, checker proof, counterexamples | NOT RUN |
| Sound incremental reuse | P04, P22 | Locality proof and cold/incremental equivalence | NOT RUN |
| Old active caller selects new compatible arm without recompilation | P08–P10 | Actual unchanged-code execution trace and atomic history | BLOCKED on runtime world support |
| Portable complete assumptions | P11–P14 | Extraction/optimization audit and source-free round trips | BLOCKED on certificate pipeline |
| Correct cached/reflected behavior and retention | P15–P19 | Runtime conformance, boundary checks, lifetime evidence | NOT RUN |
| Honest theorem scope | P20, P25 | Hypothesis/implementation/prose audit | NOT RUN |
| Useful and affordable updates | P21–P24 | Preregistered corpus and reproducible measurements | NOT RUN |
| Defensible novelty | P25 | Primary-source property matrix | Further audit required |

Add a row per concrete claim when executed. Include artifact paths, version, sample/case counts, failures, uncertainty, exclusions, and an approved replacement sentence if a claim must be narrowed. Do not combine model results with runtime results in one status cell.
