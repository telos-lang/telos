# Typed-interception research checkpoint

**Branch:** `next` · **Updated:** 2026-11-19 · **Base revision:** `203c95dd8` (clean)

## Done

**Formal (CHECKED_PROOF, run `../probes/evidence/runs/2026-11-18-p3-ratified/`).** `gate-p3.sh all`: 18/18 libraries compile, 215/215 theorems closed under the global context; base kernel gate 8/8, 217/217. Mutation controls on the calculus fail as required; an injected axiom fails the audit.

- TI-N1 (order level and operational), TI-N2, TI-N3.
- Mediation calculus aligned with the ratified suite: Site / ExposedArm / Source keys, proven and checked sites, no finality bypass, live re-selecting Proceed. Preservation, progress, strong normalization, termination, arm-contract integrity, proven-site no-rejection, identity transparency (TI-P7), continuation-result leakage.
- Finite instantiation over `FiniteDispatchCore`: TI-P1 construction, TI-P3 re-selection, selection naturality, result-only exposed selection equals the image of source selection, exposed-arm provenance, finite transformation theorem, finite total correctness with every machine premise discharged.
- Composition: TI-P6 stacks, TI-P6T staged transformed stacks, TI-P8 live Proceed over the P1 seed, TI-P9 rest/fixed G, TI-P11 scoped authority.

**Manuscript.** [paper.md](paper.md) rewritten against the ratified design and the checked proofs; Section 9 reports the ratified production re-audit.

## Findings of this revision

1. The paper and the formal model predated the dispatch suite ratified 2026-11-16 (final-route bypass, Rekey-indexed transformer bound, no checked sites, argument maps excluded). All four are corrected.
2. The previous progress theorem rested on `final_direct_progress`, quantified over every contract; in any nontrivial model it forces finality to be empty, so the final branch was vacuous and no bridge discharged it. Removed with the bypass.
3. `one_symbolic_rest_stub_has_selector_independent_identity` proved only `x = x`; replaced.
4. The Python reference model and the trace oracle (now schema 3) implement the ratified semantics; model controls ran in `probes/evidence/runs/2026-11-18-p3-model`.

## Not done

- **Production implementation.** Implementation pass done ([production-correspondence-p3-implementation.md](production-correspondence-p3-implementation.md), run `../probes/evidence/runs/2026-11-19-p3-production-trace/`): site modes, surface-route Site/Arm, live per-send handler resolution, `Invocation.continuation`, continuation tokens, escaped-continuation leases and a schema-3 trace recorder. Oracle PASS for plain, stacked and final-route traces; FAIL for checked-reject. Open, in order: (1) Dynamic sends lose their caller contract before the proxy stub, so checked sites are classified proven (TI-P5C); the same probe without a proxy also skips DSP-RESULT-EXPECTS; (2) a subclass `impl Intercept<S>` is never reached because detached impl methods resolve before the receiver class (TI-P4); (3) ratified transforming path (`Transformation`, `MappedArmOf`, exposed-arm selection) and Rekey removal; two Rekey-era tests still fail to compile; (4) TI-E1; (5) package artifacts cannot carry proxy-creation evidence.
- **Formal extensions.** `LowerArguments` pack-shape theorem (SOUND-XFORM-LOWER-SHAPE); explicit-forward deputy rule in the authority model; generic route families and symbolic transformed surfaces in the finite instantiation.
- **Evaluation.** Interceptor corpus, dispatch-agreement differential, opacity attack suite, allocation and latency protocol (gates G5–G7).
- **Novelty.** Primary-source comparison against Join Point Interfaces and typed operation-algebra transformations (gate G1).