---
ticket_code: T0121
---

# opt.semantic.row-normalization-and-lacks-index — Make row normalization reusable and lacks lookup variable-local

Priority: **P0/P1**  
State: **CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)**  
Parent: [opt.compile.inference-and-proof-work](../open/opt.compile.inference-and-proof-work.md)  
Primary source: `telos-semantic/src/types/row_solver.rs`  
Order: after opt.semantic.row-solver-transaction-journal transaction semantics; coordinate opt.semantic.row-streaming-diff.

## Verified source behavior

`normalize_term`:

- allocates a new `HashSet<RecordRowVarId>`;
- copies `term.fields.to_vec()`;
- recursively follows substitutions;
- extends the field vector with normalized substituted fields.

`add_lacks`, `propagate_lack_alias`, and `propagate_lacks` scan `self.lacks` linearly. `propagate_lacks` additionally allocates a temporary `Vec<FieldKey>`.

The current solver has no separate alias parent map; aliases are represented through substitution tails.

## Stage 1 — direct lacks index

Because `RecordRowVarId` is dense, add variable-indexed lacks ownership or an auxiliary index.

Simplest acceptable shape:

```text
Vec<Vec<FieldKey>>
```

with canonical ordering/de-duplication if required.

If FieldKey counts are large, a set may be warranted; measure before choosing.

Maintain compatibility with any flat serialized/debug view only at boundaries.

## Stage 2 — normalization versioning

A substitution mutation changes the meaning of a row variable. Maintain a version/epoch per variable or representative tail.

Cache only when validity is obvious.

Safe initial strategy:

- cache fully normalized closed rows;
- cache simple unresolved-tail result with the exact substitution-version chain fingerprint;
- or conservatively cache only direct variable normalizations whose transitive substitution versions are recorded.

Do not return stale normal forms after rollback. opt.semantic.row-solver-transaction-journal must journal version/cache changes or invalidation state.

## Stage 3 — allocation fast paths

- if term has no variable tail/substitution expansion, return/clone with minimal work;
- reuse cycle-detection scratch rather than allocating a HashSet per call;
- do not copy fixed fields until an expansion actually requires concatenation;
- if normalization makes no semantic change, preserve existing canonical row identity where the surrounding API supports it.

## Substitution-chain compression

Do not introduce hidden union-find assumptions. A safe optimization may rewrite a variable substitution to its normalized tail only if:

- semantics are unchanged;
- rollback journals the rewrite;
- lacks propagation remains correct;
- occurs/cycle behavior remains correct.

Treat as optional after cache wins are measured.

## Tests

- repeated normalization unchanged -> hit/reduced copied fields;
- substitution mutation invalidates;
- open tail dependent mutation invalidates;
- cycle handling unchanged;
- lacks duplicate;
- lacks conflict introduced later;
- lacks propagation through substitution-tail alias;
- rollback restores cache/version/lacks index;
- 1k unrelated lacks entries do not affect lookup for one variable.

## Metrics

- normalization requests/hits/misses;
- fields copied;
- cycle-scratch allocations/growth;
- lacks lookups;
- lacks entries examined;
- temporary propagated-field elements;
- cache entries/peak.

## Closure

Repeated unchanged normalization should avoid full recursive traversal/copy, and lacks lookup should depend on one variable's own constraints rather than total solver lacks state.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)
