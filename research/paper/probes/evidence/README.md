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
- `typed-interception-manifest-template.json` — v2 independently reviewed Site/Arm/Rekey/handler/caller/Proceed expectations, finite type universe when exact representation is claimed, semantic caller bounds, and concrete caller Result representation.
- `typed-interception-trace-template.json` — v2 production trace container.
- `typed-interception-run-template.json` — P3 claim/probe provenance record.
- [typed-interception-mutation-ledger.md](typed-interception-mutation-ledger.md) — required defect-injection controls.

Analysis scripts under `../analysis/` may consume these schemas. Paper-specific interpretation belongs in the paper directory.

## Historical migration

The behavior-world paper's previous evidence README, claim ledger, corpus protocol prose, and baseline run record were moved to `research/paper/behavior-world-refinement/infrastructure/evidence/`. The raw tooling remains here because it is reusable.

## Status

No evidence command was run as part of this reorganization. New or rewritten tooling documentation is descriptive only.
