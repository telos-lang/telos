# Shared evidence tooling

This directory contains evidence schemas and validators used by both research papers. Paper-specific historical prose and run records are stored with the owning paper.

## Principle

Evidence tooling may validate provenance, schema integrity, preregistration, and internal consistency. It must not manufacture a scientific result. A zero exit code is not automatically a research PASS, and an expected value copied into a manifest is not an observation.

See [../EVIDENCE-CONTRACT.md](../EVIDENCE-CONTRACT.md) for the cross-paper status vocabulary and minimum provenance.

## Shared assets

- `run-record-template.json` and `validate_run_record.py` — generic run provenance.
- corpus protocol/sampling files — preregistration and deterministic sample selection.
- benchmark protocol/raw CSV schemas — acquisition contracts.
- [claim-ledger.md](claim-ledger.md) — cross-paper claim-to-evidence index.
- `typed-interception-manifest-template.json` — schema-3 independently reviewed Site/ExposedArm/SourceArm, proven-vs-checked, transformation, caller-result and Proceed expectations.
- `typed-interception-trace-template.json` — schema-3 production trace container.
- `validate_typed_interception_manifest.py` — validates authored schema-3 manifests before any production trace exists.
- `future-manifests/` — preregistered single-invocation production expectations.
- `typed-interception-experiment-plan-template.json` and `validate_typed_interception_experiment_plan.py` — schema and validator for multi-phase correspondence experiments that cannot fit one invocation trace.
- `future-experiments/` — preregistered live-world, live-handler, explicit-forward, artifact-roundtrip, and structural-surface experiments.
- `typed-interception-run-template.json` — P3 claim/probe provenance record.
- [typed-interception-mutation-ledger.md](typed-interception-mutation-ledger.md) — required defect-injection controls.

Analysis scripts under `../analysis/` may consume these schemas. Paper-specific interpretation belongs in the paper directory.

## Historical migration

The behavior-world paper's previous evidence README, claim ledger, corpus protocol prose, and baseline run record were moved to `research/paper/behavior-world-refinement/infrastructure/evidence/`. The raw tooling remains here because it is reusable.

## Status

Evidence status is recorded per run/checkpoint. The schema-3 templates and validators are current; an authored manifest that validates is still expectation data, not production evidence.

## Latest bounded extension-model run

`runs/2026-11-19-p3-extension-model/` records the 2026-11-19 exact-blob standalone run: 37/37 Python tests passed for symbolic generic families, explicit-forward authority, `LowerArguments` pack topology, evidence-role separation, and portable proxy artifact recipes. Its status is `CHECKED_MODEL` only; dispatch-dependent controls, Coq extensions, and production correspondence remain separately gated.

## Conjunctive promotion audit

`runs/2026-11-19-p3-subclaim-promotion/` records the executable parent-promotion audit for TI-P1, TI-P2, TI-P5C and TI-P8. The canonical machine-readable status is `typed-interception-subclaim-status.json`; `validate_typed_interception_subclaims.py` rejects parent over-promotion, narrower child scope masquerading as full scope, failed-parent inconsistency, and cross-ledger status divergence.

`runs/2026-11-19-p3-live-handler-structural-model/` records the exact-source 12/12 Python run for live handler requirement resolution and structural promised-surface adversarial selection. It is `CHECKED_MODEL` only; TI-P4 and structural TI-P1d remain production-open under their preregistered experiments.

Multi-phase production acquisitions use `typed-interception-experiment-result-template.json` plus `validate_typed_interception_experiment_result.py`. The validator is checked in `runs/2026-11-19-p3-experiment-result-validator/` (11/11 tests) and cryptographically binds an observed result to its exact preregistered plan and generic run record.
