# RIF-004 — Immediate-value runtime intrinsics

Priority: **P1**  
State: **OPEN**  
Depends on: stable RIF-001/RIF-002 substrate.

## Goal

Use direct Value tag/payload operations for exact canonical Bool, Char, and Option operations.

## Candidate order

1. `Float.isFinite/isNaN` may arrive through RIF-003 first.
2. `Bool.not`.
3. `Char.codePoint` / ASCII predicates.
4. `Option.isSome/isNone`.

## Bool

Do not intrinsic-lower lazy `and`/`or` as eager scalar calls.

Existing compiler-owned control lowering remains authoritative.

## Char

Fast shape is immediate Char.

Kernel helpers use current Value/Char representation APIs rather than raw bit masks duplicated in VM code.

## Option

Nested Some representation has depth/specialization metadata. Use existing `option_case_value`/Value helpers.

Do not assume "non-None" means Some without canonical Option representation handling.

First candidates:

```text
OptionIsSome
OptionIsNone
```

Then consider `unwrapOr` only after eager fallback evaluation semantics are mapped exactly.

## Semantic proof

The call must select the exact canonical callable or certified source wrapper.

No method name matching.

## Artifact

All operations use the same V33 runtime intrinsic site form; do not add Option-specific artifact rows.

## Tests

- Bool true/false;
- every Char boundary/classification category;
- Option None;
- Some immediate;
- nested Some;
- Some values carrying specialization bits;
- exact-sameness behavior unaffected.

## Exit criteria

At least one immediate-value operation skips callable activation with no representation-law regression.
