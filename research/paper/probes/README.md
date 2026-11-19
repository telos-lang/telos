# Shared paper probes and formal research substrate

This directory is the common semantic and evidence workspace for the behavior-world-refinement and typed-interception papers.

## What is shared

The common substrate is the typed open-dispatch core:

- finite exact runtime types and subtyping;
- exact receiver/selector/argument/generic call tuples;
- route arms and componentwise admission;
- unique-least runtime arm selection;
- route-result monotonicity;
- static call-domain coverage and result bounds;
- exact call-key identity and structural provenance;
- deterministic reference selection and independent checking;
- machine-readable evidence records and mutation controls.

P1 adds immutable worlds, dependency certificates, publication, retention, and mixed-world execution. P3 adds caller-site keys, runtime-arm keys, dual-index invocation evidence, exposed transformed-route selection with `MappedArmOf` provenance, `Transformation`, `Proceed`, stacking, rest-selector exactness, finality, and no-erasure/opacity obligations. Historical files may retain `Rekey` in their names for reproducibility, but executable Rekey lookup is not part of the ratified design.

## Directory roles

- `model/` — executable finite reference models. Shared dispatch belongs in `core.py` and related modules. Paper extensions import that substrate instead of cloning it.
- `formal/` — Coq/Rocq sources. `FiniteDispatchCore.v` is the shared base. Behavior-world files form one extension; `TypedInterceptionSeed.v` seeds the second.
- `runtime/` — offline trace/history oracles. They validate acquired traces but do not generate truth from runtime claims.
- `evidence/` — schemas, preregistration templates, validators, and the cross-paper claim ledger.
- `analysis/` — reproducible result summarizers.
- [PROOF-ARCHITECTURE.md](PROOF-ARCHITECTURE.md) — theorem dependency graph and proof boundaries.
- [PROBE-ARCHITECTURE.md](PROBE-ARCHITECTURE.md) — probe families, IDs, mutation policy, and cross-paper reuse.
- [EVIDENCE-CONTRACT.md](EVIDENCE-CONTRACT.md) — status vocabulary and result provenance requirements.

## Shared-kernel rule

A paper-specific model may introduce new state, evidence, or transitions, but it must not redefine the meaning of subtyping, arm admission, least-arm selection, or route-result monotonicity unless the shared kernel itself is deliberately revised. Any such revision is a cross-paper semantic change and requires both claim ledgers to be reviewed.

## Current execution status

The shared probe tree now contains checked historical evidence plus newer authored paper-side extensions. Individual run records and checkpoints are authoritative for execution status; newly authored Coq extensions remain `AUTHORED_NOT_RUN` until the P3 proof gate and assumption audit are actually executed.


## Fast typed-interception authoring check

For the post-ratification non-Rust extension controls, use:

```bash
python3 research/paper/probes/quick_typed_interception_checks.py
```

This deliberately runs only the focused transformed-model, schema-3 oracle, ratified-surface-audit, and artifact-portability-audit unit modules. It does **not** invoke Cargo, the full model suite, the Coq gate, benchmarks, or CI. A pass is not proof or production evidence.


For a zero-build structural snapshot of the remaining production blockers:

```bash
python3 research/paper/probes/report_typed_interception_readiness.py
```

Use `--strict` only when the ratified source/API and artifact-portability migrations are expected to be complete. The reporter performs source audits only.
