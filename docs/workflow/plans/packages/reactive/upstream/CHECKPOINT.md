---
id: REACTUP.C1
category: packages
program: REACTUP
kind: checkpoint
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
---

# REACTUP.C1 — Full reactive consumer support

## Ledger

| Plan | Completion | Verification | Next action |
|---|---|---|---|
| [REACTUP.C1.P1](REACTUP.C1.P1.md) | NOT_STARTED | UNVERIFIED for upstream changes | When assigned, run T1 and record G1 decisions |

No upstream plan is active. [PROGRAM.md](PROGRAM.md) defines scope. The user kept the implementation inside reactive and requested a separate plan for upstream work. The [package record](../STATUS.md) owns the current Telos implementation results.

## Baseline and takeover

On 2026-12-29 at `201284b75` plus existing changes, four of 33 independent consumer contracts reached the intended outcome. The rest include accepted invalid writes, blocked providers and compiler or VM failures. Use [the replay ledger](REACTUP.C1.P1.md#3-starting-evidence-and-exact-replay) for full toolchain identities, commands and diagnostics. A selector deletion succeeded in warm and cold checks. Its previous failure has no current reproducer beyond the preserved experiment.

The implementation modules are under [proxy](../pkg/src/proxy/README.md), [transform](../pkg/src/transform/README.md) and [attr](../pkg/src/attr/README.md). The [surface selector](../pkg/tests/surfaces.py) adds exports to disposable builds. It does not supply replacement bodies. Promote the ordinary exports at T19 after the producers can compile them.

On 2026-12-30 the package stopped depending on T7, T8 and T11 for `signalize` and `@reactive`. See the [current results](../STATUS.md). No upstream source changed.

## Decisions still needed

1. Establish where a generic attenuation obligation can be discharged while retaining the creation viewer and a finite closed shape. The existing core test expects rejection.
2. Resolve the package's bare trait map against the language's value-type requirement and confirm the variance and meet of the explicit existential map.
3. Confirm missing-selector diagnostics on constrained receivers, component authority for mutable property hooks and the result judgment of trailing `ensure`.

No decision in this record authorizes a change to accepted semantics. Preserve INV-01 through INV-08 in the [plan](REACTUP.C1.P1.md#9-invariants). A reflected, erased or missing-proof fallback cannot establish conformance.

## Open gates

G1 covers the baseline and rulings. G2 covers the read capabilities. G3 covers forwarding and selector transport. G4 covers typed transformations. G5 covers attribute staging and composition. G6 covers the independent runtime regressions. G7 covers incremental and source-denied execution plus heap measurements. G8 covers ordinary exports, package execution, benchmarks and the release boundary. All upstream gates remain open.
