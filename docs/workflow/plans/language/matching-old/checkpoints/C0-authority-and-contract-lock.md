# C0 — Authority and contract lock

Status: planning gate.

## Objective

Eliminate every ambiguity that would force an implementer to invent language semantics while coding.

C0 does not add matching functionality. It converts open semantic questions into either:

- accepted implementation contracts; or
- explicit deferred gates that later checkpoints are forbidden to cross.

## Inputs

- authoritative specs under `docs/spec/lang`;
- accepted decisions relevant to destructuring, type tests, products, exact types, proof refinement;
- live parser/AST;
- current semantic/runtime behavior recorded in `analysis/current-state.md`;
- `architecture/invariants.md`.

## Required decisions

### C0.D1 — Sequence pattern domain

Ratify whether refutable List syntax is intentionally admitted against:

- List only;
- List + Array + Vector, with `*rest : List<T>` as today;
- another recognized sequence family.

Do not generalize through duck-typed `size` / `at(_)`.

Implementation evidence currently recognizes List, Array, Vector semantically while the executable pattern emitter performs an exact List class test. That mismatch must be resolved before C2 can be called parity-complete.

### C0.D2 — Record pattern exactness

Specify:

- whether `{a}` means “required field a, ignore other visible fields” or exact visible key set;
- behavior for open Record rows;
- optional fields;
- symbol/string keys;
- `**rest` result row/value;
- declaration destructuring differences.

### C0.D3 — Map pattern exactness

Specify whether `Map {k: p}` means required-key subset or exact key set.

No Map rest capture exists in the AST; do not add one inside C2 unless separately ratified.

### C0.D4 — Nominal product pattern spelling

**Ratified 2026-12-01.** See
[authoritative decomposition](../../../../../spec/lang/product/decomposition-and-reflection.md)
and [sum payload patterns](../../../../../spec/lang/product/sums-and-variants.md).
Contextual, qualified ordered/unordered and applied nominal patterns are
admitted. Canonical semantic owner resolution distinguishes Product from
Variant; ambiguous source targets are diagnosed. No constructor/getter
invocation or hidden-state extraction is admitted.

The syntax gate is closed; C3 implementation and its remaining dependencies
are not certified. Q1–Q3 and Q5 are unaffected.

### C0.D5 — Existing `for` failure policy

Record current behavior as authoritative for this implementation program: a failed lane pattern raises. Filtering semantics are deferred.

If language authority disagrees, create a separate specification task before C2; do not silently change loops while fixing matching.

### C0.D6 — Exact literal domains

Keep Char as the only dedicated exact literal pattern unless another domain is explicitly ratified.

Bool remains matchable through canonical sum cases.

## Deliverables

1. Updated `DECISIONS.md` with accepted D1–D6 outcomes.
2. Updated `QUESTIONS.md` moving resolved items out of blocking status.
3. Updated requirements traceability.
4. A short implementation-facing contract for sequence/Record/Map patterns.
5. Tickets under `docs/tasks` for any unresolved blocker that prevents C2/C3.
6. No source code changes required by this checkpoint itself.

## Stop conditions

Stop C0 and do not proceed into the affected checkpoint if:

- authoritative specs conflict with each other;
- current implementation behavior cannot be classified as conforming or legacy;
- product spelling remains ambiguous;
- Record/Map semantics would require a new public pattern form.

## Acceptance

C0 passes when every C1/C2 task can be implemented without a language-design choice and C3 has exactly one ratified surface or remains explicitly gated.
