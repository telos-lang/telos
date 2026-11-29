# Checked dispatch boundaries

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

Typed Telos dispatch is proof-preserving until it crosses an explicitly erased,
Dynamic, native/foreign or reflective boundary. At such a boundary the runtime
must reconstruct the exact contract needed by the typed caller and validate it
before control/value flow re-enters proven code.

This document owns the closed catalogue of core checked dispatch boundaries.
Ordinary call evidence is specified by [typed-dispatch.md](typed-dispatch.md);
exact Method acquisition by [callable-reflection.md](callable-reflection.md);
authority by [authority.md](authority.md).

## 1. Boundary principle

- **BOUNDARY-EXPLICIT.** Missing static evidence never silently widens an
  ordinary typed operation to Dynamic. A checked path exists only where this
  document or another normative dispatch document names one.
- **BOUNDARY-CALLER-CONTRACT.** A checked boundary retains the caller's exact
  selector, fixed/inferred generic state, argument contract and result contract.
  It does not replace that caller contract with the selected arm contract.
- **BOUNDARY-SHARED-KERNEL.** Entry checks, generic inference, route selection
  and type membership use the same semantic kernels as ordinary dispatch.
  Boundaries do not define parallel overload or subtype algorithms.
- **BOUNDARY-RESULT-CHECK.** Whenever static proof does not establish
  `SelectedArm::Result <: CallerResult`, the value leaving the boundary is
  checked against the caller's reified result contract before delivery.
- **BOUNDARY-AUTHORITY.** Runtime type/route checks do not manufacture access
  authority. Boundaries that acquire or execute capabilities perform the
  authority checks specified by [authority.md](authority.md).

## 2. Closed core catalogue

| Boundary | Required runtime actions |
|---|---|
| direct send on Dynamic receiver | resolve selector/rest, infer/fix G, select admitting arm, check arguments/entry, execute, check caller result |
| Dynamic argument entering an otherwise admitted route set | ordinary least-arm runtime selection validates the Dynamic slot(s); caller result remains covered by the admitted route proof |
| `Message#send(to:)` | use fixed G when present or run the one permitted Dynamic-G inference, resolve/select, check arguments, execute, check Message R |
| `DynamicFamily` activation | ordinary checked Dynamic-send kernel under the retained family specification and authority |
| `DynamicFamily.typed<P>()` | validate runtime receiver surface/specification against P and prove no authority escalation before returning typed Family |
| `DynamicMethod.invoke` | exact-capability authority, **acquired exact-selector scope** and declaration-route match, holder/receiver, fixed/inferred method G, exact-arm arguments, exact invocation, Message R check |
| `DynamicMethod.typed<H,Sel,F>()` | validate `H` within the arm's receiver domain, declaration-route acceptance, `F` equivalent to the captured arm signature (MTH-DYNAMIC-TYPED-EXACT) and generic constraints for the already-acquired exact capability |
| `Behavior.acquire(MethodDescriptor)` / `Behavior.acquire(descriptor, for: exactSelector)` | validate descriptor membership, required exact-selector specialization for rest declarations, acquired selector scope, implementation authority and acquisition-world compatibility |
| `UnboundFrozenFamily.methodFor<A,Sel>` | unique least arm covering the entire static pack A in the frozen snapshot; separately authorize exact implementation extraction, capture Sel-only scope, return DynamicMethod or structured acquisition error |
| erased `Function` activation | recover the concrete callable contract carried by the runtime function value, validate caller arguments against it, invoke without secondary untyped redispatch, validate caller result |
| native/foreign return to a typed caller | reified caller-result membership check before delivery |
| native `doesNotUnderstand` result | reified Message R membership check before delivery |
| bilateral runtime-only candidate result | after ordinary exact-selector candidate execution, check the result against the **enclosing operator site's** R if no proven candidate-result subtype exists; result TypeError does not permit fallback |
| any future runtime typed-capability conversion explicitly added to this suite | amendment must name its entry, authority and result checks |

The catalogue is closed for core dispatch. New language/runtime entry points that
cross from erased/Dynamic state into typed dispatch must amend this document.

## 3. Dynamic receiver send

A Dynamic receiver call performs:

```text
exact selector
  → exact/rest resolution
  → fix or infer G once
  → runtime argument descriptors
  → least admitting arm
  → access check
  → invoke
  → caller-result membership check
```

A route mismatch is `TypeError`, not a selector miss and not dNU.

- **BOUNDARY-DYNAMIC-SEND.** Dynamic receiver dispatch uses the ordinary route
  kernel and checks the final value against the caller result.
- **BOUNDARY-DYNAMIC-NO-DNU-ON-TYPE.** Existing selector + no admitting arm is
  not reclassified as dNU.

## 4. Message send

`Message<TSel,A,R>` retains the initiating caller contract.

If its type-argument pack is non-empty, that exact G is used. An empty pack may
permit the one Dynamic generic-inference operation specified by
[typed-dispatch.md](typed-dispatch.md).

The runtime then checks the Message argument values, invokes the selected route
and checks the final value against R.

- **BOUNDARY-MESSAGE-CALLER.** Message A/R are never rewritten to the selected
  arm's declared A/R.
- **BOUNDARY-MESSAGE-G-ONCE.** Already-fixed route generics are never re-inferred.

## 5. DynamicMethod.invoke

`DynamicMethod` is already an acquired exact implementation capability. Its
invoke boundary does **not** perform virtual route selection to another Method.

Given:

```telos
method.invoke(message, on: receiver)
```

the runtime performs, in order:

1. verifies that possession/acquisition of the DynamicMethod still authorizes
   this exact implementation operation under its frozen capability contract;
2. verifies operation identity: `message.selector` is the **acquired exact
   selector scope**, and the declaration route (exact or symbolic rest)
   accepts it. Rest acceptance alone cannot authorize an additional selector;
3. verifies receiver membership/holder applicability;
4. uses Message fixed G when present, otherwise performs only the generic
   operation defined by this Method declaration;
5. validates Message arguments against this exact arm after substitution;
6. invokes this exact captured implementation;
7. validates the returned value against Message R.

No step may select another arm or rediscover a same-named selector.

- **BOUNDARY-DYNAMIC-METHOD-SELECTOR.** Exact invocation checks the acquired
  exact selector scope **and** declaration-route compatibility before argument
  invocation.
- **BOUNDARY-DYNAMIC-METHOD-EXACT.** DynamicMethod.invoke invokes only the
  acquired arm.
- **BOUNDARY-DYNAMIC-METHOD-AUTHORITY.** Runtime invocation does not expand the
  implementation authority captured at acquisition.
- **BOUNDARY-DYNAMIC-METHOD-RESULT.** The final value is checked against the
  Message caller result.

## 6. Erased Function activation

Typed subclasses of `Function` have their own callable contracts. Converting
or storing such a value as erased `Function` loses the compile-time proof, not
the runtime concrete callable identity.

An erased call therefore:

1. reads the concrete callable contract carried by the runtime function value;
2. validates the attempted call shape/arguments against that contract;
3. invokes the concrete callable directly according to its capability
   semantics;
4. validates the final value against the caller's expected result contract.

It does **not** first invoke an untyped universal `Function#call` that then
performs another dispatch.

- **BOUNDARY-FUNCTION-ERASED.** Erased Function activation is an explicit
  checked boundary.
- **BOUNDARY-FUNCTION-CONCRETE.** The runtime checks against the actual concrete
  callable contract, not a fabricated universal Dynamic signature.
- **BOUNDARY-FUNCTION-NO-DOUBLE-DISPATCH.** Recovery/checking does not introduce
  a second selector dispatch layer.

## 7. Runtime Behavior acquisition

`Behavior.acquire(MethodDescriptor)` crosses from descriptive metadata to an
executable exact implementation capability.

Success requires:

- the descriptor identifies a logical arm belonging to the represented
  behavior/view;
- the acquisition call site has implementation authority for that exact arm;
- holder/receiver constraints are representable for the returned capability;
- any world-relative observation used by the descriptor is still compatible or
  revalidated.

Success returns `DynamicMethod`; typed `Method` narrowing is a separate
checked conversion.

- **BOUNDARY-BEHAVIOR-ACQUIRE.** Descriptor observation never implicitly
  becomes executable authority.
- **BOUNDARY-BEHAVIOR-WORLD.** World-relative descriptors are revalidated when
  needed before acquisition.
- **BOUNDARY-FROZEN-FAMILY-EXTRACT.** UnboundFrozenFamily exact extraction is an
  authority-acquisition boundary distinct from its authorized snapshot
  activation; only an authorized unique exact arm is exported.

### Adjacent typed-data recovery (not a dispatch activation)

`Message.decode<B>()` is owned by [typed dispatch](typed-dispatch.md). It
checks complete pack shape and each represented argument value against `B`
and returns `Result<B, ArgumentError>`. It neither performs route selection,
creates persistent `Call<S>` evidence nor grants executable authority. It is
a typed-data recovery check, not an omitted alternate Dynamic send.

- **BOUNDARY-MESSAGE-DECODE-CLASS.** Message decoding performs checked pack
  recovery without route selection or proof/authority fabrication.

### Bilateral operator-site result boundary

A bilateral expression may execute a runtime-only exact-selector candidate
that was not the orientation establishing its static proof. The enclosing
operator-site result `Rsite` is preserved separately from the candidate's own
selected-arm result. When no subtype proof establishes the latter is within
`Rsite`, the returned value is checked against reified `Rsite` before typed
delivery. Failure is structured `TypeError` at `TypeCheckSite::Result` for
the canonical direct operator-site selector, not a private decline or a
reason to try another orientation. This check does not weaken ordinary
proven-send result guarantees.

- **BOUNDARY-BILATERAL-SITE-RESULT.** A runtime-only bilateral candidate lacking
  a static result-subtype proof must pass a checked result-membership boundary
  before returning to typed code; failure cannot backtrack.

## 8. Native and foreign boundaries

Native/foreign code may internally use representations not expressible as a
proven Telos value. Before returning to a typed Telos caller, the runtime checks
the value against the exact reified caller result type unless the native ABI
contract itself has already established an equivalent proof.

Native dNU follows the same rule for `Message::R`.

- **BOUNDARY-NATIVE-RESULT.** Native implementation trust does not bypass the
  typed caller result contract.
- **BOUNDARY-DNU-RESULT.** Native dNU cannot return a value outside Message R.

## Invariants

| ID | Statement |
|---|---|
| BOUNDARY-EXPLICIT | erased-to-typed transitions exist only at specified boundaries |
| BOUNDARY-CALLER-CONTRACT | checked sites retain caller Sel/G/A/R |
| BOUNDARY-SHARED-KERNEL | checked and proven dispatch share semantic kernels |
| BOUNDARY-RESULT-CHECK | unchecked result relationships are validated before typed delivery |
| BOUNDARY-DYNAMIC-METHOD-SELECTOR | exact Method invocation validates operation identity |
| BOUNDARY-DYNAMIC-METHOD-EXACT | DynamicMethod invocation never redispatches to another arm |
| BOUNDARY-FUNCTION-ERASED | erased Function activation is explicitly checked |
| BOUNDARY-BEHAVIOR-ACQUIRE | metadata-to-executable acquisition is checked and authorized |
| BOUNDARY-NATIVE-RESULT | native/foreign returns respect caller result contracts |
