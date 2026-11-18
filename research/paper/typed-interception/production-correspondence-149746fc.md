# Production typed-interception correspondence at `next@149746fc`

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


**Status:** source audit recorded; executable validation remains separate.  
**Production revision audited:** `149746fcfcd04278359c9e54da0237af12823e4e`.  
**Research continuation base:** `78ec3418d4def09b4bf0d6d8ad61e0ae2d3e0e38`.

This note records only facts visible in the production source at the audited
revision. It is intentionally narrower than the language proposal and narrower
than the paper theorem. It exists to prevent the research model from silently
assuming implementation capabilities that are not yet present.

## 1. Concrete runtime objects

The production VM has an explicit runtime-only call-key representation:

```rust
RuntimeOverlayTypeNode::CallKey(Box<RuntimeCallKey>)
```

with fields:

```text
surface
selector
generics
pack
result
intercepted
```

The key is not portable artifact metadata. It is interned in the runtime typing
overlay and is therefore appropriate as a concrete witness for ground Site/Arm
types during interception.

The intercepted call itself is retained in:

```text
InterceptionCall
```

whose relevant fields are:

```text
target
selector
arguments
type_arguments
arm
argument_types
result_type
surface
site_key
arm_key
site_contract
access_class
access_origin
```

`Invocation` and escaped `Proceed` objects share the same
`Arc<InterceptionCall>`.

## 2. Site construction

`capture_intercepted_call` receives an `InterceptionRequest` containing the
caller-owned exact selector, evaluated arguments, optional already-fixed
generic arguments, exposed surface, and a caller `Message<A,R>` construction
contract.

The runtime then:

1. performs ordinary route lookup;
2. fixes `G` once over the route;
3. selects the least admitting arm;
4. instantiates that arm;
5. extracts the selected arm result;
6. closes the caller message contract under the initiating runtime type
   environment;
7. extracts the caller pack and caller result from that closed message type;
8. checks the selected result against the caller result;
9. constructs a ground Site call key.

The resulting Site correspondence is therefore concretely:

```text
Site.surface   = request.surface
Site.selector  = request.selector
Site.G         = resolved.generics
Site.pack      = closed caller Message A
Site.result    = closed caller Message R
```

This is substantially stronger than a trace-only assertion because the same
constructor performs the subtype check:

```text
selected Arm result <: caller Site result
```

before creating the capability.

## 3. Arm construction

The selected Arm identity is the exact method object returned by ordinary route
selection:

```rust
resolved.arm
```

The production `InterceptionCall` retains that object identity in `arm`.

The instantiated arm contributes:

```text
argument_types
result_type
environment
```

The VM constructs an Arm call key using the same:

```text
surface
exact selector
fixed G
```

as Site, but with a Pack synthesized from the selected-arm argument lanes and
with `result = result_type`.

The Arm key is marked:

```text
intercepted = true
```

while the Site key is not.

## 4. Important representation drift: Arm Pack enum variant

The runtime typing overlay documents:

```text
RuntimeCallKeyPack::Caller
    initiating caller static complete pack

RuntimeCallKeyPack::Lanes
    instantiated selected-arm lanes
```

However, the audited `capture_intercepted_call` implementation currently
constructs **both** Site and Arm with `RuntimeCallKeyPack::Caller`.

For Arm it first synthesizes a concrete runtime `Pack` node from the selected
lanes, then stores that Pack in the `Caller` variant.

This is not presently a type-safety failure. In fact, the current
`call_key_projection` implementation only reduces:

```text
Call<S>::Pack
Call<S>::Arguments
```

when the call-key Pack variant is `Caller`. A `Lanes` Arm would currently
make those projections unrepresentable.

Therefore the concrete representation today is:

```text
Arm.pack = Caller(selected_arm_pack_node)
```

despite the enum comment saying otherwise.

This must be treated as an implementation/documentation mismatch. The research
bridge records it explicitly and does not rewrite the production fact into the
documented representation.

A future cleanup has two coherent options:

1. rename/generalize `Caller` to mean a ground complete Pack node usable for
   either Site or Arm; or
2. teach `call_key_projection` to materialize/reduce `Lanes` into a proper
   Pack and switch Arm construction to `Lanes`.

The paper does not depend on which representation is chosen. It depends only on
the semantic distinction between caller Site pack and selected Arm pack.

## 5. Runtime associated-type reduction

The runtime type environment has a specific call-key projection path.

For a runtime call key it can reduce:

```text
Call<S>::Result
Call<S>::Pack
Call<S>::Arguments
```

with `Result` coming directly from `RuntimeCallKey.result`.

`Sel` and `Generics` are currently value-level requirements and are not
reduced as ordinary runtime type terms.

This is sufficient for the existing handler test:

```telos
arguments is Arm::Arguments
result is Arm::Result
```

because `Arm::Arguments` and `Arm::Result` can be grounded in the handler
frame.

## 6. Proceed correspondence

`capture_proceed` does not retain a stack frame pointer. It creates a
source-owned capability object containing the same `Arc<InterceptionCall>`.

`resume_interception` then:

1. recovers the captured call;
2. optionally validates a replacement target against `S`;
3. optionally validates replacement arguments against selected Arm argument
   types;
4. performs a **fresh ordinary target lookup and arm selection**;
5. uses the captured fixed `G`;
6. executes the newly selected target arm;
7. checks the returned value against the retained source
   `InterceptionCall.result_type`.

This is a direct production correspondence for the paper rule:

```text
Proceed target result <: retained source Arm.Result
```

The target-selected method object is not retained as the source Arm and may be
more specific.

## 7. Escape and GC correspondence

The current representation is already promoted rather than frame-local.

`Invocation` and `Proceed` are heap objects. Their captured state owns:

```text
Box<[Value]> arguments
Arc<InterceptionCall>
runtime type refs
selected method ObjRef
authority metadata
```

The heap tracer for `Object::Interception` traces:

- the capability class;
- lazily materialized message, if present;
- captured target;
- selected arm method object;
- all captured argument values;
- access authority class/module/package.

No raw stack pointer is part of `InterceptionCall`.

Therefore the audited representation gives useful evidence for the
**no-dead-activation-pointer** part of escaped Proceed safety. It does not by
itself prove live-world publication compatibility; that remains the P1
composition obligation.

## 8. Lazy Message correspondence

`Invocation.message` is genuinely lazy in the audited runtime.

The payload stores:

```rust
Invocation {
    call: Arc<InterceptionCall>,
    message: Option<Value>,
}
```

The getter returns the cached value if present. Otherwise it materializes a
message from the retained exact selector, arguments, fixed type arguments, and
closed caller `site_contract`, then caches it.

Thus:

```text
Invocation creation
    does not imply Message materialization
```

is supported by the implementation structure.

This is source-level correspondence only; an allocation benchmark is still
required for an empirical claim.

## 9. Current allocation reality

The stronger no-op zero-allocation target is **not implemented by this VM path
today**.

`capture_intercepted_call` unconditionally performs:

```rust
heap.alloc(Object::Interception(...Invocation...))
```

before handler delivery.

`capture_proceed` likewise allocates a `Proceed` object when that capability
is explicitly captured.

Consequently the current ordinary `deliver_interception` path cannot support
the paper claim:

```text
zero heap allocations for Invocation
```

without a future virtualization/escape-analysis optimization.

The correct current disposition for TI-E1 is therefore an **implementation
gap**, not merely missing benchmark evidence.

Lazy Message construction remains independently true.

## 10. Mapped/Rekey production boundary

The language surface declares:

```telos
Transformer<S,T>
Rekey<C,T>
```

and the compiler already implements the surface-level mapping operators.
`Protocol.MapResults<F>` and `Protocol.MapArguments<F>` are normalized over
ground protocol rows in `telos-semantic/src/types/projection.rs`.
`map_surface_arms` rewrites interceptable arm signatures armwise and skips
final/non-routable arms. Therefore the missing capability is **not** surface
mapping in general.

The missing link is the arm-specific mapped key:

- `RuntimeCallKey` has no mapped-surface/rekey field;
- `DispatchUniverseIds` identifies `CallKey`, `Call`, and `Intercepted`
  but does not identify `Rekey` as a compiler-derived dispatch capability;
- `call_key_projection` reduces `Call<S>` requirements only;
- canonical `Rekey` declaration identity is registered in `DispatchUniverseIds`;
- `ground_result_rekey_witness` now binds a compiler-supplied stable Arm parameter to the actual intercepted source key and strictly grounds a pre-lowered mapped-result recipe;
- `RuntimeTypingOverlay::rekey_result_call_key` constructs the target ground key while preserving selector/fixed G/pack and clearing intercepted authority;
- no compiler-certified proxy/Transformer metadata transport currently reaches these helpers, so there is still no executable language-level `Rekey<Arm,T>` path.

Handler delivery makes this boundary operationally important. After executing
`around`, `deliver_interception` currently checks:

```rust
let expected =
    resolved.instantiated.result_type.unwrap_or(call.result_type);
```

For an ordinary `Interceptor<S>`, falling back to the retained source
`Arm.Result` agrees with the ordinary handler contract. For a
`Transformer<S,T>`, however, an unavailable transformed return type must **not**
be interpreted as evidence for `Rekey<Arm,T>::Result`. Falling back to the
source Arm result collapses the mapped boundary precisely where the P3 theorem
requires arm-specific mapped authority.

This audit does not claim that the fallback is reachable for every well-formed
transformer program; that requires execution/compiler evidence. It establishes
that the fallback itself is not a valid Rekey construction and therefore cannot
be used to promote mapped correspondence.

An additional representation constraint is now explicit: canonical `SurfaceRouteArm` carries only `signature`, `is_final`, and `routable`; it does not carry selected Method/Arm identity. `MapResults` rewrites signatures and reconstructs the structural row. A runtime Rekey reducer therefore cannot recover target correspondence by looking for the same declaration identity in `T`. For result-only mapping it can use a compiler-preserved result-map derivation plus unchanged argument-domain correspondence; general argument mapping needs stronger evidence. See `runtime-rekey-correspondence.md`.

Production ordinary Site/Arm correspondence is consequently materially ahead
of production mapped/Rekey correspondence. The research bridge requires both:

1. a grounded `resolved.instantiated.result_type` for mapped handler delivery;
2. an independent concrete witness that this type is exactly the runtime
   reduction of `Rekey<Arm,T>::Result`.

Without both, TI-P2/TI-P4 mapped production correspondence remains blocked.

## 11. Caller Result representation

For ordinary interception, the concrete Site caller result is not hypothetical.

It is the runtime type extracted from the closed initiating
`Message<A,R>` contract:

```text
site_result
```

and is stored verbatim in:

```text
RuntimeCallKey.result
```

The VM checks:

```text
selected_arm_result <: site_result
```

before capability construction.

For transformed calls, this audit does **not** establish what concrete static
caller Result Telos exposes after surface mapping. That remains the production
safe-representation question in TI-P2.

## 12. Specification/source skew observed

The new buildwork document proposes selector-indexed:

```telos
Message<TSel,A,R>
```

and an `Invocation.message` result indexed by `Site::Sel`.

The currently shipped Universe declaration and ratified typed-interception
spec still use the older:

```telos
Message<Site::Arguments, Site::Result>
```

shape.

This skew is orthogonal to the P3 Site/Arm result theorem, but correspondence
artifacts must state which message schema a production trace came from. The
paper must not use the proposed selector-indexed message as evidence for a
runtime revision still exposing the older schema.

## 13. Production extraction map

A future instrumented trace should obtain fields directly from these owners:

| Research field | Production owner |
|---|---|
| Site surface | `InterceptionCall.surface` / Site `RuntimeCallKey.surface` |
| exact selector | `InterceptionCall.selector` |
| fixed G | `InterceptionCall.type_arguments` |
| Site pack | Site `RuntimeCallKey.pack` |
| Site result | Site `RuntimeCallKey.result` / closed caller message R |
| selected source Arm identity | `InterceptionCall.arm` |
| Arm pack | Arm `RuntimeCallKey.pack` |
| Arm result | `InterceptionCall.result_type` / Arm `RuntimeCallKey.result` |
| interceptable evidence | Arm `RuntimeCallKey.intercepted` |
| Proceed target arm | fresh `ResolvedTarget.arm` inside `resume_interception` |
| Proceed result bound | `InterceptionCall.result_type` |
| handler expected result | resolved `around` arm instantiated result |
| mapped Rekey result | **not yet identified as concrete runtime evidence** |

Trace instrumentation should serialize these values before converting them to
human-readable type names so that identity/equality checks do not depend on
pretty-printing.

## 14. Promotion boundary after this audit

The source audit supports authoring production correspondence controls for:

- TI-P1 Site/Arm construction;
- TI-P3 Proceed reselection/result check;
- lazy-message structure;
- escaped-capability GC ownership.

It does **not** promote those claims as executed evidence.

It specifically does not close:

- mapped Rekey construction;
- transformed caller Result safe containment;
- reflection/no-forgery;
- live-world P1 composition;
- zero-allocation interception.

The finite production-structure checker in
`probes/model/interception_production_bridge.py` encodes this exact boundary.
