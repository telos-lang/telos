# telos-parser corpus analysis

## Purpose

`packages/telos-parser` is the first large-package stress target for the staged self-hosted semantic frontend.

This analysis is based on GitHub source inspection of the current `feat/const-data` branch. Counts below are lexical/source census evidence, not semantic golden results.

## Corpus shape

The package contains **38 Telos source modules** under `packages/telos-parser/src`.

Representative architecture:

- root facade `src/.telos`;
- source/token/diagnostic/result products;
- syntax arena and category-separated AST modules;
- lexer/operators/parser entry points;
- grammar package containing context, state, headers, types, items, expressions, patterns, control, closures and related parser functions.

The semantic pressure is dominated by:

- numerous `data` declarations for syntax values;
- many top-level grammar functions;
- callable parameter/result annotations;
- relative imports and facade exposure;
- one central generic trait, `GrammarContext<S>`;
- large trait and implementation member surfaces;
- generic `where` constraints such as `C |= GrammarContext`.

The source census found little direct pressure from class inheritance, protocols or source type aliases. This is why the parser is a better first stress target for indexing/signature authority than for the full nominal/proof system.

## Required semantic coverage

### Package indexing

The index must correctly model:

- all logical modules;
- local and facade imports/exports;
- top-level declarations;
- trait/implementation member declarations;
- overload-compatible member scopes;
- generic binder identities;
- deterministic package metrics.

### Declaration signatures

The next layer must form:

- top-level function callables;
- behavior-member callables;
- owner-generic references inside trait methods;
- parameter labels and rest modes;
- result types;
- `where` constraint source obligations.

Conformance does not need to be proved for this gate.

## Expected blocker classes

If parser stress produces Blocked signature entries, classify them by capability:

- unresolved canonical Universe/prelude dependency;
- semantic constraint-target formation;
- pack/static generic domain;
- unsupported storage/type-member signature;
- projection/associated type;
- genuinely missing source authority.

Do not convert these into Invalid diagnostics.

## Metrics

The corpus run should publish at minimum:

### C1

- module count;
- declaration count;
- owned member count;
- scope count;
- root/member binding count;
- module-surface binding count;
- local dependency edge count;
- external binding count;
- syntax diagnostic count;
- semantic indexing diagnostic count.

### C2 signatures

- top-level function signature total/ready/blocked/invalid;
- member signature total/ready/blocked/invalid;
- retained constraint obligation count;
- TypeStore node/row count;
- interning hit/miss counts.

## Acceptance sequence

1. Build real workspace inputs from the compiler/package graph.
2. Index parser + canonical Universe authority.
3. Require deterministic C1 metrics across repeated runs and input-order permutations.
4. Investigate every semantic diagnostic; no capability gap may masquerade as a source error.
5. Build function/member signatures.
6. Classify every Blocked result by missing capability.
7. Only then implement semantic constraint targets and conformance proof required to improve readiness.

This staged sequence keeps the parser useful as a performance/correctness stress corpus before the self-hosted checker is feature-complete.
