# ECOM-005 — Typed exact-arm extraction and narrowing API not exposed

- Priority: P0
- Status: Source-confirmed
- Owner area: Universe / callable reflection
- Audit revision: `9c848a004` (plus local ecom changes)
- Evidence method: source inspection and explicitly identified historical observations; no new execution

## Evidence and impact

The specified frozen snapshot methodFor<A,Sel> API is absent from the current source. The legacy MethodFamily.methodFor takes only Selector and returns Method. DynamicMethod exposes descriptor and invoke, but no typed<H,Sel,F>() narrowing; Behavior lacks the separate acquire overloads (ECOM-004). Some exact erased invocation machinery exists; this record concerns the missing public contract.
Evidence: `packages/universe/src/callable/family.telos`, `packages/universe/src/reflect/routes.telos::DynamicMethod`, `packages/universe/src/behavior.telos`. Contract: `docs/spec/lang/dispatch/callable-reflection.md` §7 and `typed-callables.md` §§8–13.
Affected: historical_pricing.exactLiveUnboundAndFrozenPricingAgreeInOneWorld. Depends on ECOM-004 for its acquisition route.

## Minimal probe or reproduction target

```text
let frozen = DiscountPolicy.frozenFamily(#apply(_))
let acquired = frozen.methodFor<Pack<Money>, #apply(_)>(#apply(_))
```

The probe is a proposed reproduction target, not a newly executed result. Imports/context may need to be supplied in an isolated package.

## Resolution / closure criteria

Select a unique least arm covering the entire static pack; check separate implementation authority; return a structured Result, then allow exact typed narrowing without broadening authority. Compare exact invocation with direct dispatch in one world, and verify ambiguity/unauthorized extraction are rejected without execution. Never treat MethodDescriptor as executable authority.
