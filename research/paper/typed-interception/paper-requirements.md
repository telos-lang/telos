# Paper completion requirements

## Contribution gates

### G1 — novelty
Primary-source comparison against typed aspect systems, Join Point Interfaces, trustworthy proxies/chaperones, effect handlers, and typed operation-algebra transformations. The exact dual-index/runtime-overload result must survive the comparison.

### G2 — negative theorem
Minimal reproducible caller-site-only counterexample plus mechanized formulation. Include the finite-join safety boundary, not only one example.

### G3 — positive metatheory
Mechanized Site/Arm alignment, Rekey safety, Proceed reselection, preservation, progress, and stack composition for the stated core. No central `Admitted`/sorry.

### G4 — Telos construction correspondence
Compiler/runtime evidence that Invocation capabilities are constructed only from real selected arms and that generated stubs carry exact Site information.

### G5 — dispatch agreement
Differential/generative evidence that direct dispatch, proxied dispatch, reference selection, and cache paths agree on selected arms for the covered fragment.

### G6 — opacity/finality
Attack suite for reflection, typed perform/message paths, method/family acquisition, final routes, and proxy stacks.

### G7 — performance
At minimum: allocation counts and latency for direct, no-op proxy, transformed proxy, stack, escaped Proceed, generic, rest, and final bypass. Raw samples and frozen protocol required.

### G8 — reproducibility
Pinned revision, toolchain, generators/seeds, mechanization source, raw traces, raw benchmark data, and claim ledger.

## Manuscript requirements

The paper must clearly separate:

1. static caller Site from runtime selected Arm;
2. transformed caller result from `F(Site.Result)`;
3. proxy-selected Arm from target-reselected Proceed arm;
4. fixed-world transparency from live-world type safety;
5. formal core from generic/rest implementation extensions;
6. type preservation from authority security;
7. source-only proof scripts from checked theorems;
8. model/runtime evidence from production correctness.

## Evaluation corpus

Demonstrate representative typed interceptors without casts or manual arm enumeration:

- logging/tracing;
- timing;
- retry where result type is unchanged;
- memoization/caching;
- result wrapping such as Attempted/Result-like or another admitted transform;
- async/future-like transform only if route monotonicity and language effects support it;
- capability attenuation/redaction where the result mapping remains statically valid.

For each, record casts, Dynamic usage, unsafe operations, reflection, generated boilerplate, and whether the user manually enumerates overload arms.

## Kill criteria

Reconsider or narrow the paper if any of the following holds after implementation/evidence:

- close prior work already proves the same runtime-selected-overload dual-index result;
- a sound useful transformer set collapses to join-preserving transforms, making Arm indexing unnecessary for the practical design;
- common mapped surfaces require unchecked casts/manual arm enumeration;
- the runtime cannot preserve Site/Arm identity through generic/rest dispatch;
- finality or reflection provides an untyped bypass;
- no-op interception remains above the preregistered performance threshold after intended optimization;
- the P1 live-world dependency cannot support escaped Proceed without changing the P3 contract.

Thresholds must be frozen before measurement.

## Suggested paper structure

1. Introduction and concrete bug.
2. Typed open dispatch model.
3. Why caller-site-only transformation fails.
4. Dual-index invocation evidence.
5. Core calculus.
6. Metatheory.
7. Telos realization.
8. Generic/rest/live-world extensions.
9. Evaluation.
10. Related work.
11. Limitations.
12. Conclusion.
