# Matching verification strategy

Verification is part of each checkpoint, not a final testing phase.

Use [matrix.md](matrix.md) as the completion ledger and [diagnostics.md](diagnostics.md) for error-surface requirements.

## Verification layers

### 1. Syntax

- parser acceptance/rejection;
- recursive nesting;
- precedence;
- source ranges;
- structural hash;
- generated syntax round-trip.

### 2. Semantic resolution

- canonical identities;
- binding types/local types;
- contextual owner resolution;
- GADT specialization;
- authority filtering;
- blocked evidence.

### 3. Coverage/proofs

- usefulness;
- impossibility;
- redundancy;
- residual subtraction;
- exhaustiveness;
- witness determinism;
- branch proof composition.

### 4. Static execution

- match/no-match;
- bindings;
- budget/cancellation;
- semantic parity with runtime.

### 5. Runtime execution

- staged binding commit;
- source order;
- evaluation once;
- site-specific failure behavior;
- representation independence.

### 6. Persistence/incremental

- freeze/export/import;
- roots/fingerprints;
- source-denied lowering;
- relevant invalidation;
- cold/incremental equivalence.

### 7. Tooling

- completion;
- Generate Match;
- missing cases;
- authority-safe suggestions;
- parse/resolve round-trip.

### 8. Performance

Only after correctness:

- coverage compile cost;
- runtime arm selection;
- scratch slots;
- rest allocation;
- projection count;
- artifact size;
- incremental latency.

## Mandatory regression cases from the audit

1. Type pattern missing -> C1 end-to-end corpus.
2. Array/Vector semantic acceptance versus List-only runtime test -> C2.
3. Record `**rest` lost from resolved/executable IR -> C2.
4. static Map unconditional NoMatch -> C2.
5. static List non-wildcard rest unsupported -> C2.
6. Static Data product handled through Variant -> C3.
7. tooling `[...]` placeholder -> C2/C4.
8. virtual Variant matcher narrower than generic matcher -> C5 differential.

These regressions should get narrow tests before the fixes, so the reason for each patch remains visible.

## Focused command families

Exact test names may evolve, but expected families include:

```sh
RUSTFLAGS='' cargo test -p telos-ast --test parser
RUSTFLAGS='' cargo test -p telos-ast --test match_patterns
RUSTFLAGS='' cargo test -p telos-semantic
RUSTFLAGS='' cargo test -p telos-core --test core
```

Use narrower filters during implementation, then run the repository-required broader checks at checkpoint boundaries.

## Checkpoint receipt evidence

A receipt must include:

- commands;
- result counts;
- ignored/gated tests and why;
- diagnostic snapshots/codes where changed;
- artifact/incremental tests;
- static/runtime parity tests;
- performance evidence for C5.

Do not report “verified” if only a subset was run; state exactly what was exercised.
