# Verification and qualification matrix

Use existing opt.runtime.observability-and-performance-qualification, opt.runtime.allocation-and-memory-observability and opt.semantic.scaling-regression-and-qualification infrastructure; no competing benchmark framework. Baseline on exact revision, release and instrumented release; isolate Universe, package state, artifact output and host Rust builds. At least five comparable repetitions, median/dispersion and raw logs, failed/censored attempts recorded. Cold clears package cache only; unchanged uses identical generation; changed-process edit uses prior generation and new process; retained edit uses same session. Record CPU/hardware/OS, jobs, feature flags, producer/source/Universe digests, exit codes, cache mode. Report phase times, wall/user/sys, peak/retained RSS, allocation samples and output digests. Do not compare old debug results to current release.

| Fixture / experiment | Tickets | Required observation |
|---|---|---|
| Cold Universe, parser, HTTP, Ecom, CLI | 001,023 | successful compile separate guest runtime, semantic/encoding/admission timings |
| unchanged CLI; corrupted projection; forced cold; incompatible producer | 014–016 | exact read/admit counts and no unnecessary prior load; unchanged still authentic |
| one body edit in retained and new process, inferred return change, signature/import edit, add/delete/revert | 002–006,013 | unaffected providers zero when eligible, cold parity, actual available values |
| matching/unrelated/blanket/conditional conformance add/remove, visibility changes | 004–006 | precise bucket invalidation incl. negative results, cold parity |
| loop/nested-loop, unsplit CLI scanner, abrupt branches, GADT, static for | 007–012 | local transfer counts, exact outcomes, same diagnostics and normal budget |
| relation repeated pairs / authority mutation / recursion / cancellation | 009–010 | exact cache hits/misses and no terminal laundering |
| large scheduler with one mutation, rollback failpoints | 013 | zero whole snapshot, exact queue restoration |
| malicious/forged receipt, changed authority/limits, artifact corruption and source-denied | 014–016 | strict rejection or full validation, no forged trust |
| package chain, diamond, wide DAG, jobs 1/2/4, dependency failure | 016–017 | exact closure, one task per node, aggregate RSS, deterministic outputs |
| long binder history, wide rows, large locals, rewindable parser | 018–021 | structural counters and matched speed/RSS |
| repeated edit/revert, cache absent/corrupt, independently cold build | all | history-independent semantic outputs and artifact bytes |

## Acceptance thresholds

Existing ARTF003 provisional targets after certified value reuse: >=90% representative prior nodes green without provider, warm semantic provider time <=25% of cold, cost proportional to actual dependency closure. Existing opt.runtime.observability-and-performance-qualification provisional package targets remain subject to same-hardware release validation; see [acceptance](../../optimization/01-initial-typing-performance/ACCEPTANCE.md). No-op latency and cold throughput improvements must be reported numerically, not inferred from structural counters. Record observer overhead and RSS changes. Budget fixtures must pass without raised defaults or source helper extraction; exact cancellation and BudgetReport preserved. Any deviation requires explanation, not silent threshold changes.

## Evidence layout

For each SCN task store raw stdout/stderr, commands, exit status, environment fingerprint, metrics and comparison summary in a task-specific evidence directory when executed. Link original OPT/SCO/SBUD and canonical implementation checkpoints. Separate STRUCTURAL_VERIFIED from MEASURED_VERIFIED. This file specifies future gates; it contains no new executable evidence.

## Expanded matrix and operational protocol

See [benchmark protocol](benchmark-protocol.md), [delivery order](../architecture/delivery-order.md) and [review record](plan-review-2026-12-05.md).

| Case | Tickets | Gate |
|---|---|---|
| Recomputed-equal then green again; evidence-only missing value | 001–006 | distinct settlement/actual provider/value counters |
| Corrupt/forged incomplete graph and stale proof | 004–006 | conservative recompute under defined trust model |
| Grant cumulative overflow and retry; same key differing extent | 012 | no ledger or quota partial commit |
| Retained one edit at varying total module count and held prior snapshot | 024 | copied entries/time and rollback parity |
| Two live roots; edit/revert and concurrent edit | 025 | exact source isolation and coherent snapshot |
| Lowering-only/container-only producer, exact module reuse | 014,026 | actual lowering counts, parity; S13 decision justified |

Canonical S6 structural gate covers signature/shell work once available; full body-provider gate after S9 dependency certification and usable values. Record canonical >=90% denominator as all prior nodes plus eligible subset (separately); do not silently redefine target. Any no-go on value reuse leaves S9 performance gate blocked or explicitly ratified change. Conditional task deferral needs evidence, not synthetic success.
