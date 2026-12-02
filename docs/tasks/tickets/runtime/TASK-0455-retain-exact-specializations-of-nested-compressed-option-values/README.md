# TASK-0455 — Retain exact specializations of nested compressed Option values

## Scope

Retain exact specializations of nested compressed Option values

## Acceptance / next action

Nested Some wrapping and unwrapping preserve each exact applied Option and payload type across erasure, exactness, reflection, GC and artifact boundaries; distinguish widened inner applications without relying on payload inference.

## Evidence

Record exact reproduction, observed and expected behavior, relevant source/spec and links here.

## Working notes

See [LOG.md](LOG.md) and [ticket.json](ticket.json).
