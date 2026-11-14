# Arm- and site-indexed typed interception

This directory owns the second paper (C3 / P3): typed interception for runtime-selected overloaded operations without erasing invocation types.

## Central research claim

A result-transforming interceptor cannot in general be typed only by the caller's static call site. Runtime overload selection may choose a strictly narrower arm. If the result transformer does not preserve the relevant finite joins, a site-only handler can construct a value admitted by `F(Site::Result)` that is not admitted by the runtime-selected transformed Arm and lies outside the exact armwise semantic result envelope. A concrete caller Result may safely be broader than that envelope; the unsoundness is using the broad Site-derived type as the handler bound.

The proposed repair carries both indices:

`Invocation<S, Site, Arm>`

where `Site` records the caller's static call key and `Arm` records the actual selected declared arm. The core invariant is `Arm::Result <: Site::Result`. Result transformation is keyed by `Arm`, not by `Site`.

## Documents

- [paper.md](paper.md) — manuscript seed with the negative example and contribution structure.
- [negative-result.md](negative-result.md) — precise safety inclusion, join-preservation characterization, and admitted canonical witness.
- [model-contract.md](model-contract.md) — finite reference-model authority and nonclaims.
- [finite-kernel-correspondence.md](finite-kernel-correspondence.md) — derivation of P1/P2/P3/P6 finite evidence and same-surface unwind from the shared dispatch kernel.
- [result-representation.md](result-representation.md) — safe versus exact transformed caller Result packaging and why caller precision is distinct from handler authority.
- [operational-semantics.md](operational-semantics.md) — fixed-surface small-step machine, handler typing, preservation/progress boundary.
- [trace-contract.md](trace-contract.md) — v2 independent manifest/runtime-trace correspondence contract.
- [CHECKPOINT.md](CHECKPOINT.md) — current authored status and next execution/implementation sequence.
- [research-contract.md](research-contract.md) — exact claims, nonclaims, novelty threats, and acceptance gates.
- [theorem-plan.md](theorem-plan.md) — formal objects, theorem dependency order, and mechanization requirements.
- [probe-plan.md](probe-plan.md) — P3-specific implementation/model/evaluation probes.
- [implementation-correspondence.md](implementation-correspondence.md) — compiler/runtime obligations connecting Telos to the calculus.
- [paper-requirements.md](paper-requirements.md) — publication/evaluation checklist and completion gates.

Shared model/proof/evidence infrastructure lives in [../probes/](../probes/).

## Current status

Groundwork only. The new P3 model/formal seed and documents are authored without executing tests, proof assistants, formatters, scripts, benchmarks, or Telos binaries.
