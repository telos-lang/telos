---
id: ARTF003
category: ARTF
kind: architecture
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# ARTF003 — Telos Incremental Query Compilation

Owns the separation of portable artifact authority (`.telosc`) from the compiler-private
incremental query graph, true cross-process red/green evaluation, and computation locality.

Plan: `/Users/altunhasanli/.gemini/antigravity/brain/4fd617f9-5dca-4921-8342-b63642ac0c1c/telos-incremental-compilation-plan.md`

## Slices

| Slice | Title | Depends on | Status |
|---|---|---|---|
| S0 | Baseline Instrumentation and Contract Freeze | — | IN_PROGRESS |
| S1 | Producer Fingerprint Soundness | S0 | PENDING |
| S2 | Durable Fingerprint Portability | S1 | PENDING |
| S3 | Incremental Evidence Graph Format | S2 | PENDING |
| S4 | Evidence-Only Persistence Expansion | S3 | PENDING |
| S5 | True `try_mark_green` Evaluator | S3, S4 | PENDING |
| S6 | Query Fast-Path Refactoring | S5 | PENDING |
| S7 | Declaration/Source Summary Layer | S6 | PENDING |
| S8 | Explicit Open-World Candidate Buckets | S6 | PENDING |
| S9 | `CallableBody` Incremental Evidence | S7, S8 | PENDING |
| S10 | Revisioned Live Universe Source | S9 | PENDING |
| S11 | General Package-Owned Resumption | S5, S10 | PENDING |
| S12 | Measurement-Driven Value Caching | S9 | PENDING |
| S13 | Executable Cache Reconsideration | S12 | PENDING |
