# Allocation, complexity and performance qualification

**Status:** Draft normative qualification specification.
**Depends on:** 09-structural-accessor-lowering.md, 12-runtime-intrinsic-tuple-members.md, 14-runtime-tuple-physical-representations.md, 15-o1-tuple-views-and-slicing.md, 16-tuple-realization-materialization-and-escape.md, 17-invocation-windows-and-tuple-rest-capture.md, 18-private-argument-assembly-and-forwarding.md, 22-lazy-metadata-backed-reflection-tuples.md, 23-reflection-tuple-projection-fusion.md, 25-tuple-lookup-and-slice-shape-calculus.md, 36-virtual-product-provenance-and-scalar-replacement.md, 37-tuple-operation-fusion-and-elision.md, 38-rematerialization-and-product-optimizer-integration.md, 39-allocation-and-storage-transfer-optimization.md, 40-functional-conformance-and-observational-expectations.md, 41-source-free-artifact-and-incremental-qualification.md.
**Owns:** Physical acceptance protocol, complexity measurements, allocation/reification attribution, benchmark reproducibility and optimization promotion criteria. Existing semantic and physical contracts remain owned by their respective specifications.

## Purpose

The performance objective is pay for the dynamism, observation and lifetime actually required. Separate evidence of semantic correctness, eliminated work, asymptotic complexity and net elapsed-time benefit. A correct result is not evidence of allocation elimination. A lower allocation count is not evidence of lower total memory or runtime latency.

No benchmark speedup, timing threshold or implementation completion is asserted here. Required per-operation physical contracts come from 09/12/14–18/22/23 and 36–39. Optional aggressive optimizations may be deferred with explicit disposition; do not defer required contracts by renaming them optional.

## Evidence lanes and existing infrastructure

| Lane | Required product |
| --- | --- |
| Semantic differential | Ordinary checked products, effects/errors, actual runtime type parity with optional product optimization off/on (40) |
| Emission | Actual bytecode, recipe and proof/operand mapping for selected fast path and fallback |
| Dynamic work | Runtime counters at actual allocation, copy, lookup, reification and realization boundaries |
| Complexity | Operation-local work vs visible/backing arity and key magnitude, with worst-case design inspection |
| Timing | Matched observer-off release runs, raw samples and uncertainty |
| Memory | Frame high-water, guest and host allocation bytes, live/retained backing, GC behavior |

Existing compiler modes and tests reside in telos-core/src/compiler/lib/product_opt.rs and telos-core/tests/core/compiler/product_optimization.rs. Runtime counters live in telos-core/src/vm/runtime_counters.rs; telos-core/Cargo.toml specifies the runtime-counters and perf-observability features and prohibits wall-clock publication from runtime-counters builds. telos-observability/src/metric.rs contains compiler product decision and semantic acquisition counters. Do not assume proposed Tuple-specific counter families already exist. Map each metric to actual instrumented code, document missing coverage and add counters in implementation where needed.

Use the existing docs/workflow/plans/archon-check-performance-qualification/MEASUREMENT-PROTOCOL.md for CLI timing/state nomenclature, scripts/archon_check_benchmark.py for isolated package benchmark samples, and the existing attribution summarizers. Runtime hot-loop tests need their own appropriate runner/measurement boundaries, not an assumption that the CLI check harness measures runtime throughput.

## Semantic differential prerequisite

Run ordinary source with matched compiler/Universe/VM and optional product optimization disabled and enabled. Verify canonical checked type, selected operation, lookup facts, errors and effect traces before physical claims. Disabled mode must actually disable optional ephemeral and composed product paths (36/38). Record independent runtime intrinsic and other optimization settings; neither mandatory type refinement nor canonical Unit representation is turned off.

Expectation instrumentation may force stable Value realization. Use it for functional observations where appropriate, but compile the unmodified ordinary performance input for emission and physical evidence. Do not add assertion calls, debug prints, runtimeType queries or reflection to a hot nonescaping path just to observe it. Consume results in a semantically equivalent non-eliminable workload and validate checksum/effect output outside the timed region.

Include negative and effect-sensitive cases: invalid/static key demand, safe and raising lookup, duplicate-before-payload behavior, nested projection mapping, represented Data effects, generic exact reification, escaped captures, reentry, GC and exceptional cleanup. The benchmark cannot silently choose a different semantic contract.

## Physical metric definitions

Count a guest root, view, metadata carrier or private builder once at its successful allocation boundary. Count host backing/temporary allocations separately, with bytes and capacities where available. Do not conflate Rust allocation, arena entry, word encoding and GC retention. Use deltas within the measured operation or activation, separating setup, warmup and teardown.

| Domain | Required attribution |
| --- | --- |
| Carrier | Tuple root/view/metadata carrier, Unit (no carrier allocation), private builder |
| Storage | Inline/heap words, initialized words, encoded components, copied bytes |
| Access | Logical component reads, visible-coordinate translation, label lookup/comparison/index builds, checked branch path |
| Reflection | Metadata acquisition/validation, sequence carrier, selected element reification and memoized hit |
| Rest/transport | Captures, mapping/forwarding, staging and argument movement, selector admission |
| Realization | Actual reason, view versus dense realization, reuse and repeated materialization |
| Registry | Shape/layout/descriptor lookup/register, exact recipe instantiation |
| Compiler | Candidate count, eligibility rejection, plan size, query/analysis work and emitted code |
| Memory | Frame/scratch high-water, rooted temporary buffers, retained root size and collection |

Document event ownership, unit, enabled feature, sampling/reset method and whether metric is cumulative or live. A compile-time CompilerProductVirtualized decision is not a dynamic carrier count. No double counting wrapper/kernel or repeated snapshots. Counts of reifications avoided require an explicit baseline or a defined opportunity count; do not invent a counter by subtracting unrelated workloads.

## Mandatory physical scenarios

The P01–P13 ledger below is the single mandatory physical scenario inventory. The operation semantics remain owned by the referenced specifications; the ledger is their measurable positive-path realization, not another semantic contract.

These are operation-local requirements under the proof/capability and lifetime conditions specified by their owners. Eligibility is not a release escape hatch: each mandatory scenario below has a positive witness that must actually select the required path, plus an ineligible or contrasting control. Reject-all optimization cannot satisfy the gate. Freeze exact workload/case IDs, mode, authority and counter boundaries before measurement; report Fail if a ready positive witness selects fallback, Blocked if a prerequisite is absent. Optional variants outside mandatory witnesses remain subject to eligibility and measured profitability. A required receiver/key evaluation, actual payload construction, error, result Option carrier or unrelated consumer allocation is not a failure of a Tuple-only allocation claim. Record these costs rather than subtract them without justification. For an ineligible optimization, ordinary checked fallback must preserve all semantics; do not claim the fast-path requirement has passed from fallback execution.

The existing fixtures/optimization/tuple-fusion.telos and README provide scalar, guaranteed, nestedSize, RestConsumer.count, descriptorCount and descriptorLast inputs. Extend them and the direct host test matrix with stable backing slices, fixed sends, escaped views, dynamic assembly/transfer, repeated forwarding, larger metadata and nested products. Preserve semantic fixture integrity and separately measure physical inputs.

### Mandatory witness ledger

The following is the minimum positive physical witness set, extending the existing optimization/tuple-fusion.telos inputs. Values are illustrative workload shapes, not new language syntax requirements. Production case IDs and counter bindings are assigned before execution. Counter targets concern only the indicated operation, not unrelated payload or result allocations. Negative controls must exercise correct ordinary behavior or the contrasting work and never count as passing the positive witness.

| ID / owner | Positive witness and selected path | Required operation-local evidence | Contrasting control |
| --- | --- | --- | --- |
| P01 / 04,14 | Unit construction and empty slice | zero root/view/backing allocations | positive-arity escaping root |
| P02 / 17,18 | ordinary fixed non-rest send | zero argument Tuple/builder allocations | runtime-expanded dynamic send |
| P03 / 09,16,36–38 | scalar fixture, direct nested constructors with observable selected leaves | scalar plan selected, zero Tuple carriers, correct span/slot; Disabled ordinary control | escaping/unsupported path, represented child |
| P04 / 06–09,15 | fixed labeled dot on existing mixed root/view | direct lane-relative load, zero label resolution and temporary Vec | runtime Symbol lookup |
| P05 / 12,25 | guaranteed variable-coordinate fixture plus canonical dynamic at(Int) on supported root/view with immediate Int key | actual visible coordinate, no user-visible miss branch for guaranteed case, no fake fixed slot; TupleAt intrinsic selected for eligible dynamic case and typed safe result preserved | conditional lookup misses; non-immediate Int/guard failure ordinary fallback |
| P06 / 14,15 | mixed root lane/range slice, tiny and large selected intervals | O(1) mapping, zero component/label copy, root layout has no added per-view range fields | dense visible realization; root size/layout baseline |
| P07 / 12,15 | repeated nested slices, indexed read, labelAt, size/positionalSize/labeledSize and lane projections | ultimate-root mapping, O(1) per normalized operation independent of history; no hot temporary Vec or dense intermediate; exact canonical TupleSize/TuplePositionalSize/TupleLabeledSize/TupleLabelAt intrinsic positive witnesses on supported carrier/operand | arbitrary invalid index, hidden-label lookup, unsupported carrier/guard or noncanonical same-name callable |
| P08 / 17,18,37 | RestConsumer.count and immediate/repeated forwarding with stable admitted windows | zero unnecessary capture carrier, no capture-expand cycle, necessary movement only | escaping or unstable/overlapping window with staging/promotion |
| P09 / 18 | genuinely dynamic argument expansion with private assembly | zero intermediate immutable Tuple for invocation; builder attributable to dynamic topology | ordinary fixed send P02 |
| P10 / 22,23 | descriptorCount over committed indexable metadata | zero element reifications, zero intermediate carrier on fused path; acquisition measured separately | escaping descriptor sequence |
| P11 / 22,23 | descriptorLast / selected lookup, then k selected entries | only selected reifications on fresh observation, zero unobserved elements; scaling with observed subset | full traversal, memoized repeated selection |
| P12 / 19,20,28 | static root plus repeated visible slices | shared backing, no selected-child copies on view creation; typed identity independent of hidden backing | authorized compact serialization / different visible typed identity |
| P13 / 18,39 | completed dynamic Tuple assembly into canonical root | no intermediate guest product; one required publication; exact reservation order; attribute staging, encoding and validation separately | duplicate or invalid label, ordinary checked finalizer |

P13's positive witness is a completed rooted mixed-lane builder with validated unique labels and representable capacity. Require direct lane-separated finalization with zero intermediate zipped labeled-entry Vec and no re-splitting of that Vec; any further duplicate-check elision requires validated uniqueness authority. Record actual encoding passes and temporary allocation bytes separately. P13 requires elimination of redundant intermediate work where the completed transfer proof is available; a specific zero-copy or unsafe backing strategy is not required. P06 also requires ordinary compact root size/offset/layout evidence and nonregression measurement, not merely a counter for views. P03 tests actual nested span/offset and disabled ephemeral paths; P04 also includes admitted ordinal dot (no TupleAt send). P05/P07 collectively qualify every mandatory intrinsic identity in 12, including ordinary activation avoidance, result/error parity and no proper Pack allocation. No new mandatory Symbol intrinsic is implied. represented Data effects must remain intact whether nested virtualization is selected or rejected. P08 covers a stable forwarding case as well as required fallback under reentry. P10/P11 distinguish fresh from memoized observation; neither asserts that initial acquisition is O(1).

Each ledger row binds its owner/invariant, exact positive/negative cases, eligibility predicate, expected selected path and counters with units, acceptable fallback reason for the control, emitted proof, measured work, complexity evidence and result under 43. Include planner budgets, frame/code-size and retained root memory; record actual timings with predeclared budgets below. A positive witness may not be changed into an easier workload after a failed run without versioning its contract and preserving the failure.

## Complexity qualification

Establish algorithmic bounds by inspecting actual kernels, loop/iteration bounds, allocations and dataflow, then test geometric size families. A flat timing curve over small inputs does not prove asymptotic complexity. Separate acquisition, materialization and observation; do not hide linear work in the setup of a purported O(1) operation.

| Family | Independent variables | Target contract |
| --- | --- | --- |
| Count/fixed slot | visible and backing arity | Constant observation work for qualified indexed providers |
| Root view construction | root arity, selected arity | Constant coordinate work; no label/component scan or copy |
| Nested view | chain depth, visible p/l | Constant normalized mapping, not recursive chain traversal |
| Dynamic Symbol lookup | labeled cardinality, lookup index state | Existing specified policy (15); report cold index build and warm lookup separately |
| Int/Range geometry | key bit length, shape/cardinality, breakpoints | No work proportional to numeric coordinate magnitude; account for BigInt arithmetic |
| Rest forwarding | residual/outgoing count, repetitions | Necessary operand movement only, no repeated carrier construction where qualified |
| Metadata count/access | total sequence size, visited elements | Count independent of element count after acquisition; reification proportional to observed elements |
| Dense materialization | visible components and encoded words | Work proportional to required visible contents; no hidden-root traversal |
| Planner | source size, use count, nesting, aliases, composition depth | Bounded configured budgets and ordinary checked fallback; no arity enumeration for compact provenance |

For example, choose multiple increasing arities within actual representable capacity and hold the selected visible subset constant, then vary the subset independently. Report actual size, element types, lane mix, root/view state and layout. Include zero, one, inline-word boundary, label index threshold, scalar leaf budget and capacity edge cases; these implementation thresholds are not semantic boundaries. Exercise huge signed coordinates without creating huge arrays; preserve actual arbitrary-precision input cost, not a claim of constant BigInt arithmetic.

Verify root retention separately: a tiny slice of a huge root can retain the large root. An optional detachment policy may reduce retained bytes but trades copying and allocation. Measure actual lifetime and collection, not only allocation totals. Do not require detachment merely to pass an O(1) view test.

## Benchmark protocol

Use exact source/workload digests, compiler and VM binaries, Universe/dependency artifacts, feature/profile flags, host architecture/OS, Rust toolchain, command, output validation, raw samples and run identity. Dirty revisions require relevant content hashes beyond HEAD. Keep baseline and candidate in isolated equivalent environments. Never clean live developer state for a benchmark. For CLI use established state-cold/state-warm plus fresh-process/retained-session distinction; for runtime record load/compile/warmup versus measured execution.

Run paired matched comparisons with order balanced where practical. Use enough independent samples to assess noise and report median, MAD, min, max and raw values, following the existing measurement protocol. Record warmup and iteration counts, thermal/load conditions where relevant and any justified exclusions before interpreting. Report ratio and absolute difference; do not assert precision below observed noise. Counter-enabled or detailed perf-observability runs explain work, not absolute observer-off timing.

Include small and large positional/labeled/mixed values, nested/escape-heavy and mostly nonescaping uses, generic/opaque fallback, fixed ordinary sends and representative affected package checks. Compare compiler planning cost and frame/code-size growth as well as runtime. An optimization that reduces guest allocations but regresses representative throughput or increases retained memory must be reviewed against the measured target benefit.

## Qualification and promotion

For each required physical contract record semantic pass, positive selection and negative control, proof/emission pass, counter/complexity pass, relevant memory evidence and timing disposition in 43's common evidence manifest. A failed positive selection cannot be turned into a pass by correctness of fallback. Optional optimization promotion additionally requires demonstrated net benefit on representative target workloads and no unexplained material regression on controls. Set workload-specific regression budgets and sample protocol before collecting acceptance measurements, using existing project policy or explicit approval; this draft does not invent a universal numeric threshold.

Separate focused G7 path qualification from complete G8 release qualification. A semantic gate may land before physical improvements when the delivery graph permits it; final release must satisfy the required physical contracts or an explicitly ratified scope amendment. Do not trade correctness for speed. No new counters, benchmarks or performance certification have been executed by this specification.
