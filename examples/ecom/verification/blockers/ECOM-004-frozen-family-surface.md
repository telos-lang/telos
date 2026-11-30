# ECOM-004 — Specified frozen-family API absent from Universe source

- Priority: P0
- Status: Source-confirmed
- Owner area: Universe / callable acquisition
- Audit revision: `9c848a004` (plus local ecom changes)
- Evidence method: source inspection and explicitly identified historical observations; no new execution

## Evidence and impact

Behavior exposes methods, effectiveMethods, >>, and metadata but no frozenFamily or acquire declarations. The legacy Family/MethodFamily/BoundMethodFamily definitions do not declare the new snapshot API. This establishes a public-surface mismatch, not proof that all lower-level snapshot machinery is absent.
Evidence: `packages/universe/src/behavior.telos`, `packages/universe/src/callable/family.telos`. Contract: `docs/spec/lang/dispatch/typed-callables.md` §§10–12 and `callable-reflection.md` §§5–7.
Affected: historical_pricing.capturePrice and its replay tests. ECOM-003 is a separate gate.

## Minimal probe or reproduction target

```text
data Policy()
impl Policy {
  apply(_ amount: Int) -> Int = amount + 1
}
let snapshot = Policy.frozenFamily(#apply(_))
let result = snapshot.bind(Policy())(10)
```

The probe is a proposed reproduction target, not a newly executed result. Imports/context may need to be supplied in an isolated package.

## Resolution / closure criteria

Expose the canonical authority-checked acquisition surface and static refinement, bind the typed snapshot, and activate captured arms. Then check immutable snapshot inventory across world publication; do not substitute legacy MethodFamily or live Family lookup. Result is 11 in the initial world.
