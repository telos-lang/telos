# C4 — Membership and narrowing

## Objective

Complete runtime testability and prove that all membership surfaces use one canonical relation.

## Admission matrix

For every representation, record semantic validity, groundness, runtime representability, testability, exactness, and artifact portability:

- primitive/nominal;
- applied generic;
- tuple;
- record;
- pack;
- callable;
- union;
- intersection;
- exact case;
- structural/surface forms;
- family-dependent types;
- open generic/projection;
- Any/Never;
- higher-kinded forms where applicable.

## Intersection runtime rule

After static simplification, every unresolved constituent must have a sound runtime test. Membership is conjunctive and may short-circuit on failure.

If one unresolved member is untestable, the runtime-dependent intersection target is unsupported.

## Surface agreement

Verify equivalent inputs agree across:

- `is` / `is not`;
- `TestOf.admits`;
- `TestOf.narrow`;
- type-pattern matching;
- handler matching;
- reflective membership;
- static evaluation where runtime evidence applies.

## TestOf / SubtypeOf

Verify:

- `SubtypeOf<B>.asTest -> Option<TestOf<B>>` preserves `B`;
- plain `Type` is not implicitly a runtime `is` target;
- runtime-selected target evaluates exactly once;
- carrier identity survives source-denied artifacts;
- narrowing cannot outlive or mismatch the tested target.

## Narrow witness

Do not add blanket `TestOf<B> |= Narrow<B>` merely to simplify generic APIs. Current normative text marks that historical obligation deferred and requires actual witness evidence.

If a future implementation explicitly chooses to synthesize it, that is a separate checker capability with soundness tests.

## Exit criteria

The supported admission matrix is explicit, unsupported forms fail closed, and every executable membership surface shares the same semantic kernel.
