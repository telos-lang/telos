---
id: ARTF006
category: ARTF
kind: program
status: COMPLETE
completion: IMPLEMENTED
verification: BASELINE_BLOCKED
---

# ARTF006 — Telosdoc semantic presentation reclosure

## Purpose

Close the semantic presentation gaps left after ARTF005's renderer and Type
System explorer were consolidated onto `main`. The compiler remains the owner
of semantic facts; the portable presentation wire transports them; the site
bundle derives navigation and search data; the React app renders those products.

## Scope

- Enrich the canonical `PRESENTATION` wire and validate its identities,
  references, shapes, signatures, and relationships.
- Project declaration, member, and graph facts from canonical semantic products.
- Derive deterministic bundle indexes and references from typed presentation
  data.
- Consume the typed bundle in the docs app and verify accessibility,
  determinism, performance, and real-Universe behavior.

This program does not change Telos language semantics, runtime metaclass rules,
or the canonical presentation type graph.

## Checkpoints

| Checkpoint | Objective | Status |
|---|---|---|
| [ARTF006.C1](C1/CHECKPOINT.md) | Reclose the compiler-to-docsite semantic presentation pipeline | COMPLETE — implemented; workspace format check remains blocked by six unchanged baseline files |

## Predecessor

ARTF005.C1 records the renderer, bundle, and explorer work inherited by this
program. Its history remains authoritative for that work; ARTF006.C1 owns the
follow-up implementation and verification described in its plan.
