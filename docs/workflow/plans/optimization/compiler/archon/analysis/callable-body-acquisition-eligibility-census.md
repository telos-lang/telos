# Callable-body acquisition eligibility census

2026-12-08; ACQ-034, T0094/T0095. Dirty feat/const-data at 89fa9338f45d5be29527602568db8453853e3abb. [Evidence](../../../../../logs/planning/optimization/compiler/archon/evidence/acq-034-20261208/). This is diagnostic profiling, not a reusable-value certificate.

## Instrumentation and protocol

Added opt-in TELOS_CALLABLE_ACQUISITION_CENSUS=1 under perf-observability detailed request spans in db/query.rs. Record source shape, primary source getter (including admitted PrimaryDeclaration/SourceBody), class side, owner generic context, source mode; on Ready return record completeness/currentness/source presence, expression/binding/diagnostic counts, explicit declared return contract with zero parameters, known importer-omitted source fields, actual published dependency-family counts and nonstructural/stale edges, input/product fingerprints. No change to checker decisions, query graph, cache policy, or artifact schema. Feature-off compilation and observer-off cost not qualified in this slice. First build passed; corrected initial classification which excluded primary declaration source bodies with admitted definition rows; final debug build passed.

Reused ACQ-033 isolated Ecom root-edit build matrix, one cold build and one root-body-edit incremental build, fresh process per command, same original Universe and separate writable state. Both pass. Analyzer joins checker spans through parent ancestry to requests, groups by native callable key within each run, uses latest Ready return for classification (not final-session snapshot), aggregates all checker invocations per key including repeated/blocked attempts; no orphan checker spans. Diagnostic overhead and single samples prohibit timing qualification. The 1183 cold checker invocations include 2 blocked requests; successful recompute count 1181. No whole-package population claim: only observed source bodies in this workload.

## Results

| Metric | Cold closure | Root edit |
|---|---:|---:|
| Distinct observed callable keys | 960 | 298 |
| Requests | 1215 | 346 |
| Checker invocations | 1183 | 329 |
| Summed checker span ms | 5772.569 | 1943.309 |
| Single-literal bodies | 49 | 3 |
| Strict diagnostic primary getter candidates | 4 | 0 |
| Strict candidate checker ms | 0.391 | 0 |
| Known importer omission present | 848 | 287 |
| Nonstructural dependency edge present | 790 | 289 |
| Relaxed intersection: no known omission and no nonstructural edge | 85 | 2 |
| Relaxed intersection checker ms | 14.838 | 0.741 |
| Module function checker ms | 1873.139 | 1653.353 |
| Top 50 body checker ms | 3137.306 | 1070.058 |

Strict screen: one primitive literal expression (expression body, expression statement or explicit return), primary source getter, nongeneric owner, ordinary formal source context/no overrides, explicit canonical source return annotation/zero parameters/nonintrinsic Telos contract, complete/current/retained source and no diagnostics, no known omitted field, nonempty current structural frontier and input/product identity present. A pass does NOT prove semantic completeness, authentic artifact relocation, no unobserved dependencies or parity. Candidates in cold closure: EventWire.channel, ArbitraryDefaults.intMax/maxTextLength/maxListLength; none in Ecom itself. Even relaxed intersection is not certified and is worth less than 1 ms in edited root. 99.65% of cold checker time is in statements and other single expressions; 85.08% of edited-root checker time is attributed to module functions. Known omission incidence dominates cost: 5731.297/5772.569 ms cold and 1934.635/1943.309 ms edited. Nonstructural edges similarly cover 5675.994 ms cold and 1930.870 ms edited. These are summed span durations, not additive wall-clock savings.

## Revised implementation direction

Do not invest in a persistent cache whose only supported population is literal getters. A fixture of that family may prove mechanics, not performance. Ecom module functions are the priority performance population. Start with a compiler-private complete checked-body value contract and in-memory roundtrip/parity oracle before disk publication. Audit source-only fields by actual occurrence: call_boundary (3011 edited), caller_surface (1710), bilateral_dispatch (140); cold additionally interpolation_site (81). Existing portable export/import lacks these fields; identify independent stable payload and relocation for each, along with callable-local/source attachments and original input/product fingerprints plus exact observed edge frontier. No reuse from importer defaults. Validate and preserve zero/negative lookup observations, especially module behavior routes, trait/derived dispatch, conformance, associated and static/lifecycle authorities. For body-local IDs, preserve identity and cross-index references, not just equal counts. Compare original vs reconstructed typed facts, diagnostics, lowered artifact bytes, exact edge fingerprints, and actual provider avoidance. Use manufacturing.requirements, query.sortOrders, properties.reserveThenReleaseRestoresEverySmallStockState as representative expensive Ecom module-function probes (140.62/77.43/69.96 ms edited checker sums). Top 50 account for 55.06% of edited checker work; do not extrapolate from trivial probes.

Next ACQ-035: establish typed source-only checked-body completeness and relocation roundtrip for module functions, starting with call boundary/caller surface and bilateral dispatch. No global policy promotion; no default enabling changed-source checks. Continue precise authority certification in parallel. T0095 provider avoidance, original/imported field equality, per-value capture/admission/validation exclusive cost, cross-process parity and release qualification remain outstanding. ACQ-002 Phase B and ACQ-024 remain open. Do not close tasks from census results.
