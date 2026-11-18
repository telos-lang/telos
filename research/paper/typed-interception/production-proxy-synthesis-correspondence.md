# Production proxy-stub synthesis correspondence

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


**Status:** source audit/design target; executable proxy synthesis is not present in the audited production path.

**Primary claims:** TI-P5 / TI-P5b production correspondence, with dependencies on TI-P1, TI-P2, TI-P9 and TI-P10.

## 1. Current implementation boundary

Telos already contains downstream interception machinery:

```text
MethodKind::ProxyStub
InterceptionRequest
capture_intercepted_call
deliver_interception
resume_interception
RuntimeCallKey
```

The selected-method activation path also treats ProxyStub as something that must
have been diverted before ordinary activation.

Those are representation/delivery primitives, not proxy construction.

The current Universe source still implements:

```telos
Proxy.of(...) {
  target
}

Proxy.transforming(...) {
  target
}
```

and the audited compiler/module sources contain no production ProxyStub
construction/install hook and no selected-stub path that constructs
InterceptionRequest and calls deliver_interception.

Therefore Proxy.of / Proxy.transforming remain API placeholders for this
feature.

## 2. Ordinary proxy synthesis

For:

```telos
Proxy.of(target, via: interceptor) -> S
```

production must synthesize a generated proxy type/object retaining:

```text
target
interceptor
source/exposed surface S
creator lexical authority
generated proxy type identity
```

For each routable exact route entry it installs one **route-family stub**, not
one stub per overload Arm. Arm selection remains an ordinary runtime selection.

For each routable rest declaration it installs one rest stub. That stub must
forward the exact incoming selector, not the symbolic rest pseudo-selector.

The generated stub supplies only caller-owned facts:

```text
exact selector
evaluated arguments
already-fixed G, or a Dynamic-G request
caller source-Site Message contract
creator authority
target
source surface
```

It never supplies the selected Arm. capture_intercepted_call continues to
construct Arm from the actual target selection.

## 3. Entry sequence

The intended ordinary path is:

```text
generated exact/rest ProxyStub
    -> ordinary target entry selection
    -> if actual EntryTargetArm is final: direct bypass
    -> otherwise construct InterceptionRequest
    -> capture_intercepted_call
    -> deliver_interception
```

Finality must be checked on the actual target-selected Arm before handler entry,
as specified separately in production-finality-correspondence.md.

## 4. Generated type cache

Generated proxy type identity should depend on structural synthesis inputs such
as:

```text
surface recipe
viewer/creator authority context
exact/rest route shape
ordinary/transforming mode
world-sensitive member-set inputs
```

It must not depend on wrapped target object identity. Different targets with
the same generated surface shape should share a generated type while carrying
different instance payloads.

Sacred/non-routable selectors must not receive ordinary interception stubs.

## 5. Transforming proxies require two different caller contracts

For:

```telos
Proxy.transforming<T,U,X>(target: T, via transformer: X) -> U
```

let source surface S = T::Surface and exposed caller surface = U.

The handler declaration remains source-indexed:

```telos
Transformer<S,U>.around<Site,Arm>(
  invocation: Invocation<S,Site,Arm>
) -> Rekey<Arm,U>::Result

where
  Site |= Call<S>
  Arm  |= Intercepted<S>
```

But the external caller invokes the generated proxy through U, and the checker
constructs the mapped external caller Result from the mapped surface.

Therefore production needs two separate contracts.

### Source handler Site

Used for:

```text
Site |= Call<S>
Arm  |= Intercepted<S>
Proceed -> Arm.Result
```

### External mapped caller contract

Used for the generated transforming stub return:

```text
mapped caller Result
= selected mapped result
  or canonical union of mapped least-covering results
```

and handler authority is separately:

```text
Rekey<Arm,U>::Result
```

The external caller Result is not a substitute for the selected Rekey result.

## 6. Current InterceptionRequest conflates these roles

The current request has essentially:

```rust
surface: RuntimeTypeRef
site_contract: Arc<DataConstructionLoweringSpec>
```

The request comments describe site_contract as the initiating caller
Message<A,R>, while capture_intercepted_call also uses the same request state to
construct Site on surface S.

That is adequate for ordinary interception because external caller contract and
source Site contract coincide.

For a result-changing transformer it is insufficiently explicit.

If site_contract contains the mapped external Result, using it to construct
Site |= Call<S> can create the wrong source Site.

If site_contract contains the source Site Result, it no longer represents the
mapped external caller contract promised by the generated U stub.

A production transforming request therefore needs distinct state, conceptually:

```text
source_surface
source_site_contract

external_caller_surface
external_caller_result / external caller contract
```

The exact representation is flexible; the authorities may not be collapsed.

## 7. Invocation.message exposes the same design seam

The current Universe API declares:

```telos
Invocation<S,Site,Arm>.message
    -> Message<Site::Arguments, Site::Result>
```

while requiring Site |= Call<S>.

For ordinary interception this is coherent.

For a result-changing transformer, message cannot simultaneously be:

```text
the source-Site message with Site.Result
```

and:

```text
the external mapped caller message with mapped Result
```

unless those results happen to coincide.

The lowest-risk resolution for the current P3 model is:

```text
Invocation.message remains the source-Site message
```

and the transformed external caller contract remains separate runtime/compiler
metadata. A richer design could add another explicit caller-contract type
index, but that expands the language theorem/API surface.

## 8. Transforming return path

For result-only mapping:

```text
source Site / selected source Arm
    -> Transformer.around
    -> require result <: Rekey<Arm,U>::Result
    -> return under mapped external caller contract
```

The generated stub must never type the handler from F(Site.Result).

It must use the actual selected source Arm plus the concrete runtime Rekey
construction described in runtime-rekey-correspondence.md.

## 9. Rest, authority and stacking

InterceptionRequest already carries:

```text
exact selector
fixed type arguments
access_class
access_origin
```

and the target resolver can perform exact lookup followed by rest lookup while
retaining the exact selector. These are useful VM inputs; synthesis still has
to feed them correctly.

Creator authority must be captured from proxy creation and reused for target
sends. It must not silently become interceptor-class or target-class authority.

If the target is another proxy, Proceed performs an ordinary fresh send to that
proxy. Synthesis must preserve the stack rather than flattening handlers.
Ordinary and transformed stack correspondence remains governed by TI-P6/TI-P6T.

## 10. Current production disposition

```text
[yes] ProxyStub method-kind representation
[yes] interception request/delivery VM machinery
[yes] exact selector input
[yes] fixed-G input
[yes] creator authority fields
[yes] fresh target/rest selection machinery

[no] native Proxy.of synthesis entry
[no] native Proxy.transforming synthesis entry
[no] generated ProxyStub installation path located
[no] selected ProxyStub -> InterceptionRequest diversion located
[partial] `InterceptionRequest.handler` can now carry `ExecutableInterceptionHandlerSpec`, and exact ordinary handler delivery consumes it; no generated stub supplies it yet
[no] transformer source-Site/external-caller state split
[partial] runtime Rekey: canonical identity + strict Arm recipe grounding + ground target-key constructor; proxy metadata transport/integration still missing
[no] production target-final bypass
```

MethodKind::ProxyStub is therefore latent infrastructure, not evidence that
generated proxies execute.

## 11. Reproducible source audit

probes/analysis/interception_proxy_synthesis_audit.py separates:

```text
ordinary_ready
transforming_ready
```

It records existing VM inputs but rejects readiness when:

- Proxy methods remain target-return placeholders;
- no stub construction is found;
- no dispatch diversion is found;
- transformer source Site and external caller contracts are conflated;
- no runtime Rekey hook is visible.

Synthetic controls are in
test_interception_proxy_synthesis_audit.py.

## 12. Minimal implementation sequence

### Ordinary proxy first

1. Make Proxy.of a real native/compiler synthesis entry.
2. Define generated proxy instance payload: target, interceptor, source surface,
   creator authority.
3. Build/cache a generated proxy type from visible routable surface shape.
4. Synthesize one route-family ProxyStub per exact entry and one per rest
   declaration.
5. Add selected ProxyStub -> InterceptionRequest dispatch diversion.
6. Preserve exact selector and fixed G.
7. Carry target finality into entry selection and bypass before handler entry.
8. Run identity/progress/rest/authority probes.

### Transforming proxy second

9. Separate source Site contract from external mapped caller contract.
10. Implement result-only runtime Rekey<Arm,U>.
11. Check handler result against the Rekey result.
12. Return under the checker-produced mapped external caller Result.
13. Run overloaded non-join-preserving controls proving handler authority stays
    Arm-indexed.
14. Add transformed-stack and mapped-caller trace evidence.

Do not implement transforming synthesis by only changing the stub static return
type. That would leave source Site/Arm construction and handler authority
unresolved.

## 13. Claim impact

This gap principally blocks executable production correspondence for:

- TI-P5 proxy extension preservation;
- TI-P5b production progress.

It also blocks end-to-end production evidence for TI-P1, TI-P2, TI-P7, TI-P9
and TI-P10 through real generated proxies.

The model/formal statements remain meaningful independently of production
proxy synthesis.
