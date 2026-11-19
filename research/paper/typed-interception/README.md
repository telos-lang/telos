# Arm- and site-indexed typed interception

This directory owns the second paper (C3 / P3): typed interception for runtime-selected overloaded operations without erasing invocation types.

## Central research claim

A result-transforming interceptor cannot in general be typed by the caller's call site alone. Runtime overload selection may choose a strictly narrower arm. If the result map does not preserve the route-derived finite join, a site-only handler can construct a value admitted by `F(Site::Result)` that no selected arm's mapped contract admits, and an unchecked proven delivery hands it to a caller whose static type excludes it.

The repair, as ratified in the Telos dispatch suite on 2026-11-16, indexes the handler by the selected arm:

- plain interception: `Invocation<S, Site, Arm>`, handler returns `Arm::Result`, proven sites get `Arm::Result <: Site::Result`;
- transforming mediation: the VM selects `ExposedArm` in the admitted exposed route set, `MappedArmOf` provenance names `ExposedArm::Source`, the handler returns `ExposedArm::Result = FR<Source::Result>`, Proceed retains the source arm. There is no Rekey lookup and no final-route bypass.

## Status

The negative results, the mediation calculus and its metatheory, and the finite instantiation are **CHECKED_PROOF** (runs `../probes/evidence/runs/2026-11-18-p3-ratified/` and `../probes/evidence/runs/2026-11-19-p3-extension-formal/`: 20 audited libraries, 236/236 theorems closed, mutation controls fail as required; the four post-ratification extensions are scoped models). The Python reference model and the schema-3 trace oracle implement the ratified semantics and are **CHECKED_MODEL** (run `../probes/evidence/runs/2026-11-18-p3-model/`: bounded exhaustive sweep with no finding, model equivalents of the Coq mutation controls rejected). Production correspondence holds for plain, stacked, final-route and checked-reject traces; the transforming path, live handler overrides, rest stubs, artifact portability and the evaluation are not done. See [CHECKPOINT.md](CHECKPOINT.md).

## Documents

Current:

- [paper.md](paper.md) — manuscript.
- [CHECKPOINT.md](CHECKPOINT.md) — status and next steps.
- [theorem-plan.md](theorem-plan.md) — theorem families with Coq names.
- [operational-semantics.md](operational-semantics.md) — what changed in the calculus and why.
- [negative-result.md](negative-result.md) — the safety inclusion and join characterization.
- [research-contract.md](research-contract.md) — claims, nonclaims, acceptance gates.
- [paper-requirements.md](paper-requirements.md) — publication/evaluation checklist.
- [live-proceed-composition.md](live-proceed-composition.md), [reflection-authority-correspondence.md](reflection-authority-correspondence.md) — TI-P8 and TI-P11 companions.

Pre-ratification (bannered; Rekey and final-bypass material superseded, source-audit findings predate `70371773a`):

- [implementation-correspondence.md](implementation-correspondence.md), [production-correspondence-149746fc.md](production-correspondence-149746fc.md), [production-caller-result-correspondence.md](production-caller-result-correspondence.md), [production-continuation-correspondence.md](production-continuation-correspondence.md), [production-finality-correspondence.md](production-finality-correspondence.md), [production-proxy-synthesis-correspondence.md](production-proxy-synthesis-correspondence.md);
- [runtime-rekey-correspondence.md](runtime-rekey-correspondence.md), [rekey-metadata-placement.md](rekey-metadata-placement.md), [transformer-witness-correspondence.md](transformer-witness-correspondence.md);
- [finite-kernel-correspondence.md](finite-kernel-correspondence.md), [result-representation.md](result-representation.md), [transformed-stack-boundaries.md](transformed-stack-boundaries.md), [model-contract.md](model-contract.md), [trace-contract.md](trace-contract.md), [probe-plan.md](probe-plan.md).

Shared model/proof/evidence infrastructure lives in [../probes/](../probes/). Reproduce the proofs with `../probes/formal/gate-p3.sh all` (Coq 8.20.1).
