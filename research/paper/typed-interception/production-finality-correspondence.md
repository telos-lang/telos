# Production target-finality correspondence

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


**Status:** source audit authored; current VM path is not yet production-correspondent to TI-P10.  
**Audited branch:** `next` after `149746fcfcd04278359c9e54da0237af12823e4e` and subsequent research-only commits.

## 1. Required semantic rule

Typed interception classifies finality on the actual ordinary target selection at
stub entry:

```text
source/proxy Site
    -> selected source Arm
    -> ordinary target selection
    -> EntryTargetArm

if EntryTargetArm is final:
    bypass handler
    execute target directly
else:
    construct Invocation
    enter around
```

The retained source Arm is not sufficient evidence. A broad non-final source
Arm may route to a more-specific final target Arm.

This distinction is already represented by the P3 finite machine and formal
source.

## 2. Finality exists in semantic surface metadata

Canonical structural surface rows retain:

```rust
pub struct SurfaceRouteArm {
    pub signature: TypeId,
    pub is_final: bool,
    pub routable: bool,
}
```

Thus the type/surface layer knows the required property.

`MapResults` and `MapArguments` also use finality/routability to skip arms that
must not be transformed.

## 3. Finality is currently lost in executable route lowering

The executable route-arm lowering record is:

```rust
pub struct RouteArmLoweringSpec {
    pub rank: u16,
    pub arm_count: u16,
    pub slots: ...,
    pub expected: ...,
}
```

It does not contain `is_final` or `routable`.

`project_route_set` constructs one `RouteArmLoweringSpec` for each certified arm
but does not project finality into that runtime artifact.

## 4. Selected runtime method does not retain finality

The selected executable method object retains:

```text
MethodObject
    kind
    signature
    holder
    visibility/authority
    contracts/attributes
    route
```

and route-arm runtime metadata retains rank/count/predicates/diagnostic state.

No target-final bit was identified on:

```text
MethodObject
RouteArmRuntime
MethodRoute
```

in the audited runtime representation.

Therefore after ordinary target selection, the VM currently lacks a direct
selected-method finality witness.

## 5. Interception delivery has no final-bypass gate

`capture_intercepted_call` performs ordinary target selection and retains the
actual selected Method identity. It then constructs Site/Arm evidence and
allocates Invocation.

`deliver_interception` unconditionally calls `capture_intercepted_call` and then
resolves/executes `around`.

No executable check for:

```text
selected target is final
target_final
final_bypass
```

was identified in either function.

This means the existing research runtime oracle's final-bypass event contract
is a **target requirement**, not a description of the current VM path.

## 6. ProxyStub does not presently close the gap

`MethodKind::ProxyStub` exists, and the selected-method dispatcher treats a
ProxyStub reaching ordinary activation as an internal error because proxy stubs
are expected to be diverted to interception earlier.

However, the audited method/compiler/module/interception/send sources did not
show a finality transport or target-final check associated with that diversion.

The source-level `Proxy.of` / `Proxy.transforming` definitions alone are not
evidence of final bypass; they merely express the language surface.

Therefore TI-P10 must not be promoted by assuming that generated proxy stubs
perform a check that is not represented in executable metadata.

## 7. Minimal implementation fix

Finality should be transported with the selected executable arm.

A minimal path is:

```text
SurfaceRouteArm.is_final
    ↓ semantic projection
RouteArmLoweringSpec.is_final
    ↓ method installation
RouteArmRuntime.is_final
    ↓ ordinary target selection
ResolvedTarget.is_final
    ↓ interception entry
EntryTargetFinality
```

Then `deliver_interception` (or the earlier proxy-stub diversion) must branch
**before** constructing Invocation/entering the handler:

```text
resolved = ordinary target selection

if resolved.is_final:
    execute selected target directly
    verify result against caller contract
    return

capture Invocation
deliver around
```

If finality is checked inside `capture_intercepted_call` only after Invocation
allocation, the semantic bypass may be correct but the stronger zero-work/no
interception-lifecycle expectation would still be violated. Prefer the gate
before capability construction.

## 8. Source Arm versus entry target

Do not add:

```text
InterceptionCall.source_arm_is_final
```

and use it as the bypass decision.

The correct property belongs to the independently selected target:

```text
EntryTargetArm.is_final
```

For example:

```text
source Arm:
    add(Node) -> Result
    non-final

actual target selection:
    add(Expr) -> ExprId
    final
```

must bypass.

This is production mutant TI-M16 in concrete form.

## 9. Direct-result contract

Bypass removes the handler, so the target result must itself satisfy the caller
contract.

For ordinary interception the VM already has the required chain ingredients:

```text
EntryTarget.Result <: retained source Arm.Result
source Arm.Result  <: Site.Result
```

The bypass path should preserve the actual dynamic-result check:

```text
R <: EntryTarget.Result
```

then return directly.

For a result-mapped transformer, a nonidentity transform cannot justify
changing the result of a handler that was never entered. The first P3 model
therefore requires final paths to preserve the relevant result identity or
otherwise be excluded by the mapped-surface formation rule.

## 10. Trace instrumentation

The production trace must record independently:

```text
source Arm identity
entry target Arm identity
entry target finality
bypass decision
direct target result
```

The expected entry target Arm/finality must come from compiler/runtime metadata,
not from a test manifest copied from the emitted trace.

A final trace must contain:

```text
final_bypass
target_return(return_to=caller)
```

and contain no:

```text
interception_enter
rekey
proceed_select
handler_return
```

for that invocation.

## 11. Reproducible source audit

`probes/analysis/interception_finality_audit.py` checks whether:

- semantic surface finality exists;
- route lowering retains it;
- runtime selected-arm metadata retains it;
- interception capture/delivery has an executable finality check;
- the interception state identifies the entry target rather than merely the
  source Arm.

`test_interception_finality_audit.py` contains synthetic controls showing that:

- current-like metadata transport fails;
- retaining metadata without gating delivery is insufficient;
- source-Arm finality is insufficient;
- entry-target finality transport plus pre-handler gating satisfies the static
  source-shape audit.

These are source-shape controls, not execution evidence.

## 12. Current claim status

The proper TI-P10 production disposition is:

```text
model/formal/oracle: authored
semantic finality metadata: present
runtime selected-arm finality transport: missing
pre-handler final-bypass gate: missing
production final-bypass trace: unrun/unavailable
```

Therefore:

```text
TI-P10 = BLOCKED on production finality transport/bypass
```

until executable metadata, gate, tests, and traces exist.
