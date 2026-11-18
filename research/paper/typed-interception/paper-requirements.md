# Paper completion requirements

## Contribution gates

### G1 — novelty
Primary-source comparison against typed aspect systems, Join Point Interfaces, trustworthy proxies/chaperones, effect handlers, and typed operation-algebra transformations. The exact dual-index/runtime-overload result must survive the comparison.

### G2 — negative theorem
Minimal reproducible caller-site-only counterexample plus mechanized formulation. Include the finite-join safety boundary, not only one example.

### G3 — positive metatheory
Mechanized Site/Arm alignment, exposed-arm selection with MappedArmOf provenance, Proceed reselection, proven/checked site delivery, fixed-world preservation/progress/termination, identity transparency, and arbitrary-depth ordinary same-surface stack unwind for the stated core. **Met** by run `probes/evidence/runs/2026-11-18-p3-ratified/`. No central `Admitted`/sorry. The finite instantiation must derive source/target selection from `FiniteDispatchCore`. Production transformed caller Result packaging must satisfy at least the safe containment contract; exact representation is required only for a precision claim.

### G4 — Telos construction correspondence
Compiler/runtime evidence that Invocation capabilities are constructed only from real selected source arms, generated stubs carry exact Site information, no final-route bypass exists, transforming stubs select in the admitted exposed route set and carry MappedArmOf provenance, mapped handlers are bounded by the selected exposed arm rather than the concrete broad caller Result, the transformed static Result safely contains every armwise caller outcome, and Proceed performs fresh ordinary target selection. Any exact-result precision claim requires the stronger no-spurious-inhabitant representation check.

### G5 — dispatch agreement
Differential/generative evidence that direct dispatch, proxied dispatch, reference selection, and cache paths agree on selected arms for the covered fragment.

### G6 — opacity/finality
Attack suite for reflection, typed perform/message paths, method/family acquisition, final routes, and proxy stacks. Finality probes must show that a final target route, including a final more-specific target arm under a broad nonfinal source arm, still enters the handler (PROXY-FINAL-MEDIATED).

### G7 — performance
At minimum: allocation counts and latency for direct, no-op proxy, transformed proxy, stack, escaped Proceed, generic, rest, and final target routes (mediated). Raw samples and frozen protocol required.

### G8 — reproducibility
Pinned revision, toolchain, generators/seeds, mechanization source, raw traces, raw benchmark data, and claim ledger.

## Manuscript requirements

The paper must clearly separate:

1. static caller Site from runtime selected Arm;
2. transformed caller result from `F(Site.Result)`;
3. selected exposed arm from its derivation source arm and from later target-reselected Proceed arms;
4. semantic armwise caller-result bounds from the concrete static caller Result type, and safe representation from exact representation;
5. fixed-world transparency from live-world type safety;
6. formal core from generic/rest implementation extensions;
7. type preservation from authority security;
8. source-only proof scripts from checked theorems;
9. model/runtime evidence from production correctness.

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
- a final target route bypasses mediation, or reflection provides an untyped bypass;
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
