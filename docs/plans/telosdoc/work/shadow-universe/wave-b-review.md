# Wave B shadow audit

## Scope

`wave-b/` mirrors the current Universe files for:

- `Option` and `Result`;
- `Iter` and `Iterate`;
- equality/hash/order traits and `Ordering`;
- base `Error`;
- `Unit`;
- `Bool`.

`wave-b.patch` is the normalized diff against production source.

## Non-comment source changes

Automated patch filtering found only the three Bool branch signatures:

```diff
- native ifTrue(_ thenValue: Dynamic) -> Dynamic
+ native ifTrue<R>(_ thenValue: () -> R) -> Option<R>

- native ifFalse(_ otherwise: Dynamic) -> Dynamic
+ native ifFalse<R>(_ otherwise: () -> R) -> Option<R>

- native ifTrue(_ thenValue: Dynamic, ifFalse: Dynamic) -> Dynamic
+ native ifTrue<R>(_ thenValue: () -> R, ifFalse: () -> R) -> R
```

These changes are supported by both the accepted sacred-selector decision and current runtime primitives:

- selected branches are activated as zero-argument callables;
- one-armed forms return `Some(result)` when taken and `None` when untaken;
- the two-armed form returns the selected branch result directly.

No Option, Result, iteration, trait, Ordering, Error, or Unit executable body was changed.

## Deliberately unstaged source work

### Conditional/inherent hashing cleanup

The Wave B blocker audit confirms that having an inherent member named `hash` does not imply `T |= Hash`. Several generic/value types still need their hash surface reconciled with actual conditional/derived `Hash` evidence.

This shadow does **not** guess that cleanup. It improves the Hash/KeyEq Telosdoc and leaves existing concrete hash members untouched until the conformance model is implemented coherently.

### Error model migration

Current accepted `Error.kind`, `cause`, and `displaced` behavior is documented. Planned future diagnostics work is not staged into this shadow.

## Documentation corrections captured by the shadow

- `Option.flatMap` uses the live current spelling.
- `Result.andThen` remains the result-producing success-chain operation.
- `Result.unwrap` raises the contained failure value; it does not construct `UnwrapError`.
- `Result.unwrapErr` raises a fresh generic `Error` on `Ok`.
- `expect` / `expectErr` are the extraction operations that construct `UnwrapError` with diagnostic context.
- sticky iterator exhaustion is documented as a normative Iter law.
- `Iterate` does not promise repeatable/fresh traversal by itself.
- PartialOrd documents `Ordering::Unordered`.
- Hash documentation distinguishes canonical key equivalence from both `==` and `===`.
- Unit documentation avoids physical bit-width claims.
- Bool public docs remove VM-immediate representation detail.

## Promotion requirements

Before production use:

1. implement/verify the typed Bool branch signatures through compiler/native surface generation;
2. run source/typechecker tests for one- and two-armed Bool helpers;
3. keep the broader hash-conformance cleanup separate unless it is ready to land coherently;
4. run Telosdoc reference/example checks and inspect generated docs;
5. refresh the shadow against then-current production source before applying `wave-b.patch`.