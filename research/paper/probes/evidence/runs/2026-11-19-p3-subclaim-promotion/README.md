# 2026-11-19 P3 conjunctive subclaim promotion audit

| Key | Value |
|---|---|
| paper | `typed-interception` |
| evidence_kind | evidence-bookkeeping / promotion audit |
| source revision | `70c1929cc69e840f7d63cab16b13d1aebb22b43b` on branch `next` |
| execution environment | Python 3.13.5, sequential |
| status | PASS |
| canonical parents | 4 |
| aligned cross-ledger parent rows | 4 |
| deliberate mutants killed | 4 |

## Purpose

The typed-interception parent claims TI-P1, TI-P2, TI-P5C and TI-P8 are conjunctive. A representative passing trace must not promote a parent while another required child is blocked, failed, inconclusive, or only checked under narrower scope.

This run validates the canonical machine-readable record `typed-interception-subclaim-status.json` and cross-checks the production status token in the cross-paper `claim-ledger.md`.

## Exact-source integrity

The validator, canonical JSON, and readiness audit wrapper were reconstructed from the GitHub connector's current `next` contents. Their Git blob SHA-1 values were recomputed locally and matched GitHub exactly:

```text
361237c05243b4adaf488ec2ce65e907b63541d7  validate_typed_interception_subclaims.py
333256892215497f55485d1debc348b564699bdc  typed-interception-subclaim-status.json
2666a52061be5882c95605928874af6b73d06089  typed_interception_claim_promotion_audit.py
```

For the cross-paper ledger, the four current parent-row status cells were extracted from GitHub and supplied to the validator; the validator intentionally ignores the other evidence/prose cells.

## Observed result

```text
TI-P1:INCONCLUSIVE:3/6-children-promotable
TI-P2:BLOCKED:0/8-children-promotable
TI-P5C:FAILED:1/5-children-promotable
TI-P8:INCONCLUSIVE:2/5-children-promotable

TI-P1:claim-ledger-aligned:INCONCLUSIVE
TI-P2:claim-ledger-aligned:BLOCKED
TI-P5C:claim-ledger-aligned:FAILED
TI-P8:claim-ledger-aligned:INCONCLUSIVE

PASS
```

Four deliberate controls were also killed:

1. promote TI-P1 to `CHECKED_IMPLEMENTATION` while required children remain non-promotable;
2. mark all TI-P1 children checked but keep nominal-only TI-P1d narrower than the structural parent;
3. retain parent TI-P5C = `FAILED` after removing all failed children;
4. advertise cross-ledger TI-P1 = `CHECKED_IMPLEMENTATION` while canonical TI-P1 = `INCONCLUSIVE`.

## Correction discovered by this tranche

Before this pass, the cross-paper claim ledger still advertised parent TI-P1 production as `CHECKED_IMPLEMENTATION (proven sites, plain proxies)`. That contradicted the already-ratified conjunctive parent rule because TI-P1a, TI-P1c, and structural TI-P1d remain open.

The ledger is now corrected to:

```text
production INCONCLUSIVE
```

while retaining the narrower checked subset in prose.

## Boundary

This is an evidence-consistency audit. It does not change any production implementation result, prove a semantic theorem, or substitute for missing child-level evidence.
