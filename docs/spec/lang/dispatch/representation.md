# Dispatch mediation representation

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

This document owns representation/allocation requirements for Invocation,
Proceed, Transformation and their argument/message views. Semantic typing is
owned by [interception.md](interception.md) and
[transformers.md](transformers.md).

## 1. Physical representation and allocation

Invocation, Proceed and Transformation have logical Object/Function semantics.
Physical allocation is an optimization concern.

- **INT-ARGUMENT-VIEW.** Already-evaluated arguments may be exposed through a
  non-owning VM view of the active call window when lifetime is proven safe.
- **INT-MESSAGE-LAZY.** `message` materializes Message data only if evaluated.
  Reading `selector` or `typeArguments` does not force Message allocation.
- **INT-NONESCAPE-VIRTUAL.** Proven nonescaping mediation capabilities may
  remain frame-local/virtual.
- **INT-ESCAPE-PROMOTE.** Escape, storage or observable identity promotes the
  required state to GC-traced storage.
- **INT-PROCEED-REPEATABLE-REP.** Representation optimization never turns
  Proceed into a one-shot continuation.
- **INT-GC-REENTRY-ROOT.** Runtime-native state remains rooted across guest
  re-entry until ordinary GC roots own it.
- **INT-NO-DEAD-STACK-REF.** Promoted capabilities never retain invalid raw
  stack pointers/indices.

A no-op nonescaping interceptor may execute without allocating Tuple, Message,
Invocation or Proceed objects. This is an optimization, not a semantic
requirement.

## 2. Representation boundary

Logical Object/Function identity and escape semantics are normative; a
particular heap object layout is not. Optimizations may virtualize or reuse
storage only while they preserve repeatability, observable identity, GC safety
and the typed lifetime of every view.
