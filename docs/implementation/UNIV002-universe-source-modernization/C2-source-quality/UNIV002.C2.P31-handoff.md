---
id: UNIV002.C2.P31
kind: handoff
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# UNIV002.C2.P31 handoff

## State anchor

- Worktree: `/Users/altunhasanli/dev/telos/telos/.worktrees/collections`
- Branch: `feat/telos-collections`
- P31 source commit: `4645c926365758f1c3127e2b4ff755cf97dd8fe5`.
- Source: one comment above `IntegerMath.risingFactorial` in
  `packages/universe/src/math/integer.telos`.
- Inventory: 174 MOD1 `.telos` paths and 20 changed hashes reconciled through
  P31's committed source tree; `math/integer.telos` is recorded in
  `packages/universe/docs/modernization/INVENTORY.md`.

## Inherited decisions and limits

- `docs/spec/universe/math.md` is normative for `universe.math` integer
  algorithms. The live rising-factorial method matches its exact-product and
  boundary contracts.
- Shadow Universe remains non-production. C2 owns source-only modernization;
  do not change provider, bootstrap, native mapping, compiler, semantic, or VM
  ownership.
- Preserve the user's shadow-layout plus normative-spec decision for
  Option/Result/Unit identity in separate architect-guided work.
- Preserve concurrent MODL001 P4 and UNIV002 C3 crypto work. The current
  worktree has uncommitted C3 crypto source additions and a
  `packages/universe/src/.telos` edit; neither is part of P31.
- Shadow linking remains unverified and runtime parity remains blocked.
  STDL001.C9.P1 source/runtime acceptance remains unverified.

## Next bounded action

P32 may document `FloatMathKernel.hypot` with a one-line Category A comment
stating that it computes `hypot(x, y)` under the Float backend's binary64
semantics. Ground the comment in the live declaration and
`docs/spec/universe/math.md` §2 before preparing its plan. Keep it independent
of Option identity, C3 crypto, and MODL001 P4.

## Must-read files

- `docs/implementation/UNIV002-universe-source-modernization/C2-source-quality/CHECKPOINT.md`
- `docs/spec/universe/math.md`
- `packages/universe/src/math/float_kernel.telos`
- `packages/universe/docs/modernization/INVENTORY.md`
- `packages/universe/docs/modernization/VALIDATION-LEDGER.md`
