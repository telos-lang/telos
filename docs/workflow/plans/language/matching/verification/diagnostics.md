# Matching diagnostics contract

Diagnostics are part of the semantic surface. This plan prefers reusing existing diagnostic families when the semantic defect is already represented.

## 1. Existing matching diagnostics

Current codes:

- `match.non_exhaustive`
- `match.arm_redundant`
- `match.pattern.or_binding_mismatch`
- `match.pattern.or_redundant`
- `match.pattern.impossible`
- `match.analysis.blocked`
- `declaration.pattern_refutable`

These remain the general arm/pattern-space diagnostics.

## 2. Existing type-test diagnostics reused by C1

Type-pattern target/evidence failures should reuse the type-test family when the defect is the same:

- invalid target kind;
- unresolved subject type where applicable;
- runtime test unavailable;
- missing type witness;
- erased specialization;
- structural test unavailable;
- dynamic target;
- proof blocked.

Constant-test diagnostics need site-sensitive treatment.

For an expression `x is T`, “always true/false” may remain a warning.

For a pattern:

- a statically false type pattern is an impossible pattern and should primarily surface through `match.pattern.impossible`;
- a statically true type pattern may make later arms redundant and should participate through ordinary coverage diagnostics;
- avoid emitting both a type-test constant warning and a matching impossibility/redundancy diagnostic for the same root cause unless the repository intentionally wants both.

C1 should make this policy explicit in tests.

## 3. Product-pattern diagnostics proposed for C3

Names are provisional until product-pattern syntax is ratified. Required semantic distinctions:

1. unknown product owner / product-vs-variant ambiguity;
2. requested component does not exist;
3. component exists but is inaccessible to this viewer;
4. component is slot-only and therefore not projectable;
5. duplicate logical component selection;
6. invalid positional/labeled coordinate for the product topology;
7. product rest form invalid for the topology;
8. pattern shape cannot be irrefutable at a declaration site.

Security/authority rule: an inaccessible-component diagnostic must not reveal additional hidden structure. Prefer “component is not available in this projection context” over listing hidden alternatives.

## 4. Blocked analysis

`match.analysis.blocked` is not equivalent to non-exhaustive.

Use blocked when the compiler cannot soundly prove coverage because semantic evidence is unavailable or a bounded proof did not complete.

The note should identify a safe high-level reason without leaking private structure.

Do not “fix” blocked analysis by inserting an implicit wildcard or assuming open-world success.

## 5. Redundancy versus impossibility

- **Impossible:** the pattern's space is disjoint from the scrutinee/residual domain by proof.
- **Redundant:** the pattern has semantic inhabitants in principle, but earlier arms/alternatives already cover all of its reachable space.

Keep those distinct for TypeTest, GADT, and Product patterns.

## 6. Runtime/compiler invariant failures

These are not source diagnostics:

- `MissingMatchLoweringSemantics`;
- `InvalidExecutablePattern`;
- runtime MatchInvariantFailure;
- certified membership plan cannot execute;
- semantic Product component cannot be projected despite a valid lowering recipe.

Tests should distinguish source rejection from internal invariant failure.

## 7. Diagnostic stability tests

For each semantic error, assert:

- code;
- primary source range;
- no duplicate equivalent code;
- notes/witnesses remain deterministic;
- hidden product information is not disclosed;
- incremental replay emits the same diagnostic as cold analysis;
- source-denied imported diagnostics do not require unavailable source text.
