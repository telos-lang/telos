# Evaluation roadmap and controls

The first qualified pilot is B05, comparing direct two-worker calls plus
pair construction with a typed replication decorator. Both produce the
same result shape and exactly two source invocations per logical operation.
This is a harness smoke test: not a performance claim.

| ID | Workload | Matched comparison / controlling observation |
|---|---|---|
| B01 | direct monomorphic | one worker invocation, one observed artifact |
| B02 | heterogeneous overload | identical request sequence and arm-correlated result observations |
| B03 | transparent interception | one handler entry, one source invocation |
| B04 | single result transform | one source call, same result wrapper |
| B05 | two-receiver replication | implemented pilot: direct pair vs typed decorator |
| B06 | nonidentity arguments | same normalized request, same lowering count, two effects |
| B07 | generic retrieval | same key types and payloads |
| B08 | dispatch diamond | all four applicability regions, identical chosen result |
| B09 | continuation capture | retain equivalent receiver/arguments/result authority, no execution |
| B10 | continuation activation | repeated captures vs repeated replays, equal effects |
| B11 | nested transformation | fixed nesting depth and equivalent wrapper counts |
| B12 | admission | same quota and rejection distribution, count admitted calls |
| B13 | replacement/forwarding | same replacement and receiver sets |
| B14 | overload family scaling | 3/4/8/16/32/64/128, uniform selected-arm distribution |
| B15 | maintenance and compile | source and generated declarations, exact added arm and artifact stages |

Use language-specific unmediated matched baselines rather than interpreting
raw Java/Python/Telos speed as interception cost. Use separate result families
for broad, checked, handwritten typed, generated and native mechanisms. A
failed static or runtime qualification is not a timing sample. Compilation
time includes explicit stage and cache state; never mix debug and release
results. Track native/explicit allocation counts, peak RSS, runtime counters,
tool versions, source/artifact hashes and repeated independent processes.

The pilot uses short warmup and measurement rounds on a shared development
host, so its ratios are sensitive to scheduling, JIT and thermal effects.
Do not cite these values as paper results. Qualification on an idle host,
optimized Telos builds and robust process-level uncertainty are later stages.

The mediated B05 variant is now qualified on the preserved toolchain.
Prioritize phase-level measurement of source-surface membership, arm
resolution and reification, call-key/environment construction, handler
activation, continuation resolution, and result checks. These are source-
identified candidates, not measured cost attribution. Preserve checked and
proven boundaries and live dispatch semantics in any optimization.
