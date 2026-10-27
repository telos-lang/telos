---
id: CLIT002
category: CLIT
kind: implementation
status: COMPLETE
completion: COMPLETE
verification: FOCUSED_TESTED
---

# CLIT002 — Telos Artifact Inspection & Observability Interface

This program owns the read-only observability interface for Telos compiler artifacts (`.telosc`), exposed via the `telos inspect` command-line suite and underlying inspection engines.

## Scope and Responsibilities

1. **Read-only developer observability:** Answering developer and tooling questions about `.telosc` artifacts in Telos terminology (structure, ABI, dependencies, public API, retained authority, queries, bytecode, metadata, source maps, diffs).
2. **Dual output formats:** Rich, width-aware, colored terminal output via `phalcom-diagnostics` primitives and typed, deterministic machine-readable JSON under `telos.artifact-inspection/v1`.
3. **Lazy, demand-driven decoding:** Only decoding the physical sections required by the invoked subcommand to preserve sub-second response times on multi-megabyte artifacts.
4. **Consistency and safety guarantees:** Parsing bounded untrusted bytes without executing bytecode, mutating state, or running implicit registry or package resolution.

## Checkpoint Map

- **CLIT002.C1 — Read-Only Artifact Observability Interface (`telos inspect`)** [COMPLETE]
  Complete implementation of all 28 subcommands, shared diagnostics primitives, lazy section loader, JSON protocol, and golden integration testing.
