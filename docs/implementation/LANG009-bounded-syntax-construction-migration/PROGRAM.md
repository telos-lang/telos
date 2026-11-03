---
id: LANG009
category: LANG
kind: migration
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# LANG009 — bounded syntax and construction migration

This program establishes one coherent source and semantic model for member
placement, initialization, properties, derivation, and product punning. It has
two cutover gates: declaration syntax and semantic authority first, then public
construction selectors and parent initialization.

The source AST records semantic intent directly. New syntax is not lowered back
into `@class`, `@constructor`, or `@construct`, and compiler or tooling
consumers do not infer canonical member/property/construction identity from
spelling.

## Checkpoints

| Checkpoint | Gate | Acceptance objective | Status |
| --- | --- | --- | --- |
| `LANG009.C1` | A — declarations | New declaration/property/derivation/punning grammar is canonical; legacy attributes have no semantic authority; maintained source is migrated. | IN_PROGRESS |
| `LANG009.C2` | B — construction | Class construction uses ordinary `call(...)`; initializer selection is product-based; `new` has no constructor privilege; parent initialization uses `super(...)`. | PROPOSED |

The program excludes structural `data class`, general `Eq`/`Hash` derives,
structural class updates, cached getters, procedural derive hooks, generalized
field-type inference, and exact numeric pattern syntax.
