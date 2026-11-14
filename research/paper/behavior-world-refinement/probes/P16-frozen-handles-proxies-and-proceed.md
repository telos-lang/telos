# P16 — Reflection, frozen snapshots, proxies, and live continuations

**Status:** NOT RUN. Bounded Python exact-handle, frozen-family, proxy-shape/live-forwarding, and `Proceed` semantics are authored. Production `MethodFamily` snapshots acquire one immutable behavior world and freeze typed-route arm arrays/direct method identities, `BoundMethod` objects and conformance/existential witness slots retain capture-time frozen route-arm arrays, and ordinary live `Family` activation is world-threaded. Formal extension proofs, copy-on-write route heads for bare `Method` handles, and proxy/`Proceed` runtime correspondence remain pending.

## Why a separate extension proof is needed

“Callable” does not determine temporal semantics. An acquired exact method retains its implementation, a frozen family retains its arms, and an ordinary virtual activation is live. A proxy retains its external shape while forwarding/proceed can initiate new live sends. Collapsing these distinctions either breaks snapshots or freezes behavior that is supposed to evolve.

## Production MethodFamily increment

The production `MethodFamily` representation now uses the same frozen-binding
shape as immutable dispatch worlds. Direct entries retain exact method identity;
typed-route entries retain both the route head and the capture-time canonical
arm array. Bound MethodFamily activation selects against that retained array,
and GC tracing roots every retained arm. Consequently, later in-place mutation
of a route head cannot change an older MethodFamily snapshot or collect an arm
that the snapshot can still invoke.

MethodFamily acquisition now captures one immutable `DispatchWorld` before
enumerating behavior. Exact entries and rest candidates are copied from that
world rather than from mutable heap dictionaries, so a snapshot cannot combine
rows from different publications. Reflection APIs continue to expose the
captured route head as the Method identity for `selectors`/`methodFor`; the
frozen arm array is execution metadata, not a new public selector.

Ordinary live `Family` activation is separately world-threaded at its
invocation boundary, preserving the temporal distinction between live Family
and frozen MethodFamily. `BoundMethod` handles (created via `Method#bind`,
`MakeResolvedBoundMethod`, or `MakeTraitBoundMethod`) and materialized
conformance/existential witness slots likewise capture and trace frozen
typed-route arm arrays (`FrozenMethodBinding`) rather than selecting against a
mutable route head later. These increments are source-authored only and were not
executed in this continuation. Copy-on-write route heads for bare `Method`
handles and proxy/`Proceed` production retention remain unimplemented.

## Current model artifact

The bounded reference model now distinguishes exact frozen handles, frozen
family snapshots, and ordinary live sends. The authored controls in
`model/test_handles_model.py` acquire a Dog exact handle and family snapshot in
W0, publish the compatible Dog specialization W1, and require the exact handle
and frozen family to keep the W0 target while ordinary live resolution uses W1.
A separate control enters an old frozen caller body after publication and
requires its nested ordinary send to capture W1.

The bounded model now also includes `model/proxy.py`. Proxy creation freezes a
set of exposed stubs and emits one retained Call certificate per stub. An
existing stub does not retain W0: invocation creates a fresh lease in the
invocation-time current world, so the canonical Dog proxy forwards to the old
binding in W0 and the compatible Dog specialization in W1 without changing its
external shape. A proxy retention owner keeps those Call obligations alive
after the original caller owner unloads.

`Proceed` retains its receiver, argument values, and Call certificate but not a
world. Invoking an escaped token after W1 publication therefore creates a new
live W1 send. Single-shot is the default and a second invocation is rejected;
multi-shot requires an explicit policy. Direct proxy-return values are checked
against the stub's frozen result bound.

Authored controls cover frozen shape/live target selection, incompatible-update
rejection through a retained proxy root, result-bound checking, post-publication
Proceed selection, single-shot replay rejection, and explicit multi-shot
permission. None was executed in this continuation.

This remains model-level source only. It does not implement arbitrary
interceptor code, generic continuation substitution, production reflection
descriptors, or the separate formal extension lemmas required by this packet.

## Scenarios

Acquire an exact method and a frozen family in W0. Replace an existing body and add a compatible arm in W1. Invoke the exact handle: it must use its old body. Select through the snapshot: it must use the snapshot's arms and bindings. Activate an ordinary virtual family: it must capture W1. Inside the old body, execute a nested ordinary send: it must observe W1. Log body identity and send IDs separately.

Create a proxy exposing surface S in W0. Add a member to the target in W1. The old proxy must not acquire a new exposed stub. Its existing stub may choose a new compatible target arm. Attempt an incompatible target/result update and require rejection against the old proxy's retained obligations. Test two proxy shapes sharing one target and two targets with the same selector.

Capture a `Proceed` and invoke it after publication, including after its original interceptor frame exits. Preserve required captured invocation data and contract, but start the target send in its invocation-time world. Test argument rekeying, result transformation, generic parameters, repeated calls if allowed by the declared continuation policy, and errors. Do not assume multi-shot permission when the language's continuation rules forbid it.

## Oracles and controls

The temporal table in paper §9.2 is the oracle, refined by the actual accepted owner when implemented. Use old/new bodies with different identities and outputs. A mutant that pins every callable to W0 must fail live-activation cases; a mutant that re-resolves every callable must fail frozen cases. A result-compatible but wrong target remains a failure.

## Acceptance and evidence

PASS requires each operation to obey its specified temporal category, caller/result contracts to survive forwarding, and all escaped values to retain necessary code/dependencies. Save acquisition metadata, public shape before/after, world/arm/body identities, send boundaries, errors, and GC/root records. Missing source-owned reflective descriptors are BLOCKED, not permission to substitute legacy objects silently.

This packet does not extend the core theorem by assertion. Add separate typing, continuation-substitution, retention, and runtime-correspondence lemmas before claiming full reflection/interception soundness.
