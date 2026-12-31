# C4 — Proof, coverage, artifact, and tooling closure

## Objective

Turn the expanded matching subsystem into one stable semantic capability: recursive proof composition, precise-but-conservative coverage, durable artifacts, deterministic incremental behavior, and semantically correct tooling.

C4 is not a feature grab bag. It closes cross-cutting correctness after C1–C3.

## Preconditions

- C1 TypeTest semantics implemented.
- C2 live pattern parity closed.
- C3 syntax is ratified; Product closure requires completed C3 implementation. Non-Product closure may proceed independently.

## C4.P1 — General recursive proof aggregation

Current proof collection is primarily Variant/Or aware.

Refactor around a recursive operation conceptually:

```text
proof(patternResolution) -> BranchProofEnvironment | Blocked
```

Rules:

- Wildcard/Binding/Char: no new type equations.
- Variant: candidate proof + recursively certified child proofs.
- TypeTest: positive membership/refinement facts represented through the flow/type system.
- Tuple/List/Record/Map/Product: recursively collect child proofs only where a child logically applies on every successful execution.
- Or: commonize across successful alternatives.

Contradictory candidate proofs make that candidate impossible; blocked proof remains blocked.

## C4.P2 — Proof merge laws

Define/test:

- commutativity where semantic conjunction applies;
- idempotence;
- contradiction handling;
- blocked propagation;
- local rigid/equality stability;
- no existential escape.

Do not compare printed types to decide proof equality.

## C4.P3 — Coverage constructor audit

For every CoveragePattern form document:

- domain decomposition;
- subtraction/specialization rule;
- witness rule;
- blocked rule;
- complexity bound.

TypeTest and Product additions need the same documentation.

Record/Map may remain predicates/opaque if a finite constructor algebra is not sound.

## C4.P4 — Residual-space differential tests

Build tests that compare coverage-engine judgments against a slower reference enumerator for finite domains:

- Bool;
- small closed sums;
- nested small sums/Tuples;
- finite combinations of exact Char samples where full Char enumeration is unnecessary;
- GADT cases with finite applicable set.

Purpose: validate redundancy/exhaustiveness subtraction, not runtime matching.

## C4.P5 — Witness quality

Improve `CoverageWitness` only where necessary to represent precise missing spaces.

Requirements:

- deterministic;
- authority-safe;
- serializable/fingerprintable where persisted;
- convertible to valid source only when a ratified pattern form exists.

Avoid carrying full arbitrary type graphs into diagnostics if a compact stable identity/reference suffices.

## C4.P6 — Artifact schema round-trip

For each PatternResolution variant:

1. construct/analyze source;
2. freeze;
3. export;
4. import;
5. compare semantic meaning;
6. project to executable pattern;
7. compile source-denied where supported.

Add targeted round-trip tests rather than relying only on giant artifact suites.

## C4.P7 — Incremental invalidation

Create edit tests for:

- case added/removed;
- case payload label/type edited;
- GADT result equation edited;
- type alias target edited;
- type-test runtime evidence availability edited;
- product visibility/component edit;
- Record row edit.

Compare final incremental snapshot to cold final analysis.

## C4.P8 — Fingerprint minimality

Prove:

- semantically meaningful pattern edits change fingerprints;
- irrelevant branch-body edits do not invalidate pattern semantic products unnecessarily;
- equivalent qualification/contextual spelling resolving to same identity does not perturb canonical semantic fingerprint unless source-range ownership intentionally includes it.

## C4.P9 — Tooling canonical formatter

Introduce/reuse a canonical pattern syntax formatter for semantic candidates/witnesses.

Eliminate placeholder pseudo-syntax such as `[...]`.

Every generated edit should pass a parse + semantic round-trip test.

## C4.P10 — Generate Match

Verify:

- exact applied sum type;
- GADT applicability;
- nullary getter-shaped cases;
- labeled constructor fields;
- contextual qualification policy;
- imported owner handling.

Do not generate impossible cases.

## C4.P11 — Missing case actions

Use actual residual witnesses, not “all enum cases minus seen names.”

For blocked exhaustiveness, tooling should explain inability to generate a complete set rather than pretend wildcard is a precise missing case.

## C4.P12 — Diagnostics consistency

Apply `verification/diagnostics.md`.

Specifically test no double-report between TypeTest constant classification and match impossibility/redundancy.

## C4.P13 — Source index/editor products

If editor/source-index layers expose pattern binding types or exact-case facts, extend them for new pattern nodes.

Do not derive editor types from syntax when semantic PatternBindingResolution already exists.

## Performance constraints

Coverage analysis should remain bounded by repository control budgets.

Add stress tests for:

- wide sums;
- nested or-patterns;
- nested GADTs;
- TypeTest intersections;
- product recursion.

A budget exhaustion must become Blocked, not false/exhaustive.

## Exit gate

The same program has semantically equivalent match products under cold analysis, incremental replay, artifact import, and source-denied compilation; tooling generated code round-trips to those same identities.
