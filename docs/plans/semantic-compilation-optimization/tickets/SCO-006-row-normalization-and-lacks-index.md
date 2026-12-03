# SCO-006 — Cache row normalization and index lacks constraints

Priority: **P0/P1**  
State: **OPEN / source-confirmed**  
Parent: OPT-006  
Primary source: `telos-semantic/src/types/row_solver.rs`  
Depends on: SCO-014; should land after SCO-005 so cache/version state can participate in rollback correctly.

## Problem

Row normalization repeatedly follows substitutions/aliases, allocates a fresh seen set, copies fields into temporary vectors, expands tails, and reconstructs/canonicalizes a result. `lacks` constraints are also retained in a representation that can require repeated linear scanning.

These costs are acceptable for tiny rows but become multiplicative when row constraints are revisited during generic inference or structural relation solving.

## Target properties

- normalization of an unchanged row variable within one solver epoch should be reusable;
- resolving a row alias/substitution should invalidate only affected cached normal forms;
- a `lacks(var, field)` lookup should be direct/indexed rather than scanning all constraints;
- rollback from SCO-005 must restore cache/version authority correctly;
- canonical field ordering and duplicate/conflict semantics remain unchanged.

## Recommended design

### Per-variable versions

Give each row variable a monotonically changing semantic version:

```rust
struct RowVarSlot {
    parent: RowVarId,
    substitution: Option<RecordRowTerm>,
    version: u32,
    lacks: SmallVec<[FieldKey; 4]>,
}
```

Any mutation that can change the variable's normalized meaning increments the representative version.

### Normalization memo

Use a solver-local cache keyed by:

```text
(RowVarId representative, version)
```

or store:

```rust
struct CachedRowNormalForm {
    version: u32,
    value: RecordRowTerm,
}
```

on the representative slot.

Do not cache a normal form that depends on another variable without either:
- recording dependent versions, or
- invalidating/waking dependents when that variable changes.

A simple first implementation may cache only fully closed/ground normal forms and measure benefit before implementing dependency-aware open-tail caching.

## Allocation strategy

Normalization should avoid rebuilding if the input is already canonical/normalized. Add fast paths:

1. no substitution/tail expansion -> borrow/return existing canonical shape;
2. one alias hop -> resolve representative without field copy;
3. expansion that adds no fields -> preserve existing field storage where ownership permits;
4. only allocate a new field vector when actual concatenation/merge is required.

Use scratch storage reused by the solver rather than a new `HashSet`/vector per call when cycle detection is needed.

## Lacks index

Replace linear `Vec<RecordRowLacks>` membership with variable-indexed storage:

```rust
Vec<SmallVec<[FieldKey; N]>>
```

or a set per representative if measured cardinality is high. Because `RowVarId` is dense, prefer indexed ownership.

When representatives merge:
- merge lacks sets;
- detect conflicts against known fields immediately;
- wake/validate affected row constraints;
- journal changes for SCO-005 rollback.

## Required tests

- repeated normalization without mutation -> cache hit;
- mutation increments version and invalidates cached form;
- alias merge invalidates/redirects normalization authority;
- open-tail normalization with dependent tail mutation;
- recursive row cycle behavior;
- lacks insertion duplicate;
- lacks conflict after later field introduction;
- lacks merge across aliases;
- rollback restores prior lacks/cache/version state;
- 1,000-field/1,000-constraint synthetic scaling.

## Counters

- normalization requests/hits/misses;
- field elements copied during normalization;
- seen-set scratch growth;
- lacks lookups;
- lacks linear scans (target zero after migration);
- normalization cache peak entries.

## Acceptance

- repeated unchanged normalization does not repeat full tail traversal/copy;
- lacks lookup is indexed by row variable/representative;
- rollback is exact;
- row semantics and deterministic field ordering unchanged;
- memory retained by cache is bounded by solver-local state;
- synthetic row workload demonstrates reduced copied-field count and/or allocation bytes.

## Non-goals

- cross-query row normalization cache;
- changing canonical record-row representation in `TypeStore`;
- altering row-polymorphism semantics.
