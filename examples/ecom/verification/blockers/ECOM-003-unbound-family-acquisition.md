# ECOM-003 — Unbound Family references explicitly rejected

- Priority: P0
- Status: Source-confirmed
- Owner area: Compiler / semantic checker
- Audit revision: `9c848a004` (plus local ecom changes)
- Evidence method: source inspection and explicitly identified historical observations; no new execution

## Evidence and impact

The CallableReferenceTarget::Unbound branch analyzes the receiver, unconditionally emits DiagnosticCode::AnalysisBlocked, and returns InferenceBlocked. This is not inferred from absent tests.
Evidence: `telos-semantic/src/checker/expression.rs::synthesize_callable_reference` (branch around lines 2753–2764); `telos-semantic/src/diagnostic.rs` maps AnalysisBlocked to analysis.blocked. Contract: `docs/spec/lang/callables/references.md`, `docs/spec/lang/dispatch/typed-callables.md` §4.
Affected: dispatch_pricing.callableRoutesAgreeWithDirectMultiDispatch and historical_pricing.exactLiveUnboundAndFrozenPricingAgreeInOneWorld.

## Minimal probe or reproduction target

```text
data Policy()
impl Policy {
  apply(_ amount: Int) -> Int = amount + 1
}
let ref = &Policy#apply(_)
let result = ref.bind(Policy())(10)
```

The probe is a proposed reproduction target, not a newly executed result. Imports/context may need to be supplied in an isolated package.

## Resolution / closure criteria

Analyze the unbound receiver domain, selector fragment and acquisition authority, retain typed evidence through lowering/artifact loading, then bind a receiver without freezing implementation identity. Result must be 11. Test invalid receiver, authority preservation, direct/bound/unbound agreement and source-free loading.
