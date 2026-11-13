# P14 — Direct calls, inlining, finality, and absence assumptions

**Status:** NOT RUN. Requires emitted optimization assumptions and publication support; finite exact-binding tests belong to P02.

## Reasoning

A new arm can preserve every caller result type yet require a different executable target. If an unguarded optimized caller keeps invoking the old body, it violates live-dispatch semantics without necessarily violating typing. Finality, unique target, stable arm identity, immutable body identity, and absence of a more-specific arm are different assumptions.

## Experiment matrix

Compile the same call four ways: ordinary dispatch; captured-world-guarded direct binding; exact unguarded binding with a registered certificate; inlining with all consumed assumptions recorded. Inspect emitted products to confirm the optimization actually happened. Do not infer inlining from faster execution.

Apply these candidates separately:

1. Add a compatible `Dog` arm below `Animal`. Ordinary/guarded calls should select it. An exact binding to the old target must reject publication unless the implementation atomically replaces/deoptimizes all dependent code under a separately proved protocol.
2. Replace the body of the same stable arm ID with observably different behavior of the same result type. A stable arm ID is not evidence of stable body content.
3. Add an override or extension under an entry certified final. Reject according to finality semantics even if the new result is covariant.
4. Insert the first more-specific arm into a previously empty lookup frontier. Confirm the negative dependency catches insertion despite no existing arm being modified.
5. Change a folded reflective answer or compile-time constant consumed by the body. If the optimization relied on it, require its explicit assumption or withdraw the unsupported optimization.
6. Change an unrelated selector. It should not invalidate a narrow assumption merely because the global world identity changed; a conservative guard miss is allowed but must be measured separately.

## Oracle and controls

Use distinct visible body markers alongside exact identities. The oracle is canonical uncached selection in the send's captured world. A mutant that compares only return signatures must be caught by cases 1–2. A mutant that indexes only positive selected-arm dependencies must be caught by case 4. A guarded slow path must use the original captured world after a guard miss, not capture again.

## Acceptance

PASS requires observational target agreement for every admitted update, exact rejection reasons for persistent assumptions, and no missing assumption in inspected optimized products. Save source, semantic evidence, optimized disassembly, dependency records, guards, and target traces. Recompilation is allowed only in a separately labeled comparison arm; it cannot be used to satisfy P08's no-recompilation claim.

This probe does not prove arbitrary optimizer correctness. It identifies the transformation set for which world-relative assumptions have been audited and exercised.
