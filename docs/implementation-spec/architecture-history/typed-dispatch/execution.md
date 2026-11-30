# Typed-dispatch execution architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative typed-dispatch architecture for Telos NEXT**, established 2026-11-16.

This document specifies how accepted call-site evidence and route semantics are
carried into execution. It does not redefine `CallSite`, `Call`, `Message`,
checked-boundary rules, route selection or callable capability types.

Related owners:

- `../../lang/dispatch/typed-dispatch.md`
- `../../lang/dispatch/checked-boundaries.md`
- `../../lang/dispatch/route-sets.md`
- `../../lang/dispatch/typed-callables.md`
- `../../lang/dispatch/bilateral-operators.md`
- `../../lang/dispatch/soundness.md`
- `worlds-authority.md`

## 1. Execution principle

Typed execution has two and only two entry classes:

```text
proven operation
    carries sufficient static proof
    executes without reconstructing missing caller contract facts

checked boundary
    carries a precise caller contract
    reconstructs/validates the missing proof at the named runtime boundary
```

Missing proof never silently turns an ordinary typed send into Dynamic dispatch.

Both classes consume the same entry resolution, generic-fixing, semantic
membership and least-arm kernels.

- **ARCH-EXEC-PROVEN-OR-CHECKED.** Every typed execution path is either proven
  or crosses an explicitly owned checked boundary.
- **ARCH-EXEC-SHARED-KERNEL.** Proven and checked execution differ in which
  proofs/checks are already established; they do not use different overload or
  subtype semantics.

## 2. Call-site execution record

The compiler/runtime needs an immutable operation record equivalent to the
accepted call-site projections:

```text
CallSiteRecord {
    promised_surface_or_receiver_contract
    selector: exact Selector
    generics: fixed G, or checked-boundary unfixed state before the one allowed inference
    caller_arguments: A
    caller_result: R
    proof_kind: Proven | Checked
    source/provenance attachment
}
```

This is a conceptual implementation product, not a new Telos-visible type.
`CallKey`, VM checked-site keys and `Message` remain the semantic owners of
their public forms.

The caller record describes what the initiating caller knows. It is never
rewritten to the selected arm's broader or narrower declared pack.

- **ARCH-SITE-CALLER-CONTRACT.** The execution record preserves caller
  `Sel/G/A/R` independently of the selected arm contract.
- **ARCH-SITE-EXACT-SELECTOR.** A rest-backed invocation retains the incoming
  exact selector in its call-site record.
- **ARCH-SITE-PROOF-KIND.** Proven versus checked status is explicit execution
  state and is never inferred merely from a successful runtime selection.

## 3. Execution context is separate from call contract

Information needed to execute safely but not part of `CallSite<S>` is carried
in an execution context.

Conceptually:

```text
DispatchExecutionContext {
    captured_world
    operation_authority
    initiating_viewer
    lookup_origin            // ordinary receiver, super origin, snapshot, etc.
    probe/control mode       // ordinary, bilateral candidate, etc.
}
```

The exact layout is implementation-defined.

This prevents authority, world identity or control mode from contaminating
selector/type identity while still making them explicit semantic inputs where
the owning specifications require them.

- **ARCH-EXEC-CONTEXT-SEPARATE.** World, authority, viewer, lookup origin and
  private control state are execution context, not call-key identity.
- **ARCH-EXEC-NO-AMBIENT-WORLD.** Behavior-sensitive helpers receive/capture
  the send's world explicitly; they do not reread mutable global world state
  halfway through a send.
- **ARCH-EXEC-NO-AUTHORITY-IN-TYPE.** Capability authority is not encoded by
  manufacturing a different protocol/call type.

## 4. Static lowering phases

A statically typed ordinary send follows the accepted phase order before
lowering:

```text
form exact selector
    ↓
resolve exact entry, then compatible rest
    ↓
fix G
    ↓
type/check one arm OR prove multi-arm Applies<Sel,G,A>
    ↓
compute caller result R
    ↓
check completed R against contextual expectation
    ↓
emit proven call-site record
```

The lowering must retain enough information to reproduce the exact accepted
operation without rerunning source inference at runtime.

Expected result context is validation after the operation contract is complete;
it cannot feed backwards into route selection or multi-arm generic inference.

- **ARCH-LOWER-PHASE-ORDER.** Lowering records the product of the accepted
  selector → G → coverage/result phase order.
- **ARCH-LOWER-NO-RUNTIME-REINFER.** A proven call never reruns source-level
  overload/generic proof search merely because it reaches the VM.
- **ARCH-LOWER-RESULT-VALIDATION-ONLY.** Contextual result expectations do not
  select an arm or infer route generics.

## 5. Proven send execution

A proven send begins with `Call<S>`-equivalent evidence.

The runtime may still need to select a more-specific arm from an admitted
route set, but route coverage and result monotonicity already prove that such a
selection stays within the caller result.

Conceptually:

```text
evaluate receiver/arguments once
capture world at the target send boundary
resolve effective entry in captured world
use already-fixed G
select least admitting arm when needed
perform access/authority rules appropriate to the proven capability
invoke
deliver result under the proven route theorem
```

No dynamic outer result check is introduced solely because runtime arm
selection occurred.

- **ARCH-PROVEN-NO-REDUNDANT-BOUNDARY.** A proven send does not become a
  checked boundary merely because a multi-arm route selects at runtime.
- **ARCH-PROVEN-RESULT-THEOREM.** Execution relies on accepted route
  monotonicity to preserve the caller result contract.
- **ARCH-PROVEN-ARGUMENT-ONCE.** Receiver/arguments are evaluated once in
  language-defined order before world capture and selection, as required by
  WORLD-SEND-LATEST. The checked boundary uses the same timing. An already
  captured bilateral operator frame supplies its retained world instead of
  recapturing between candidates.

## 6. Checked boundary execution

A checked boundary retains the exact caller contract but lacks some static
proof. The accepted boundary catalogue determines which checks are required.

The general shape is:

```text
evaluate receiver/arguments once
capture world at the target send boundary
retain exact caller Sel/A/R
resolve exact/rest entry
fix supplied G OR perform the one permitted Dynamic inference
reify runtime argument semantic types
select/check admitting arm
enforce access/authority
invoke
check result against caller R when static subtype proof is absent
```

A successful selection does not retroactively turn the checked site into
`Call<S>` proof.

- **ARCH-CHECKED-CALLER-RETAINED.** Runtime validation never replaces caller
  argument/result contracts with selected-arm contracts.
- **ARCH-CHECKED-RESULT-BARRIER.** When the owning boundary lacks a static
  selected-result subtype proof, the value is checked before reentering typed
  code.
- **ARCH-CHECKED-NO-FORGED-PROOF.** Runtime success is an event result, not
  persistent compiler `Call<S>` evidence.
- **ARCH-CHECKED-CATALOGUE-CLOSED.** Core erased-to-typed transitions must be
  named by the accepted checked-boundary catalogue.

## 7. Fixed generic state

The execution representation distinguishes:

```text
UnfixedForCheckedBoundary
Fixed(G)
```

for generic state before the operation is resolved.

A proven send always enters execution with `Fixed(G)`. A checked operation may
enter unfixed only where the owning boundary explicitly permits Dynamic generic
inference. That operation executes once and transitions permanently to
`Fixed(G)` for the represented operation.

Any `Message`, `Invocation`, transformation state or continuation materialized
after fixing receives the exact same `G`.

- **ARCH-EXEC-G-STATE.** Unfixed-versus-fixed generic state is explicit and
  cannot be confused with an empty-but-already-fixed generic pack.
- **ARCH-EXEC-G-TRANSITION-ONCE.** A checked operation performs at most one
  permitted transition from unfixed to fixed.
- **ARCH-EXEC-G-CAPABILITY-PRESERVED.** Derived callable/mediation state copies
  the fixed operation generic state exactly.

## 8. Exact Method and snapshot activation

First-class callable capabilities change how the implementation set is
obtained, not the semantic meaning of invocation.

### Exact Method

`Method`, `BoundMethod` and `DynamicMethod` retain one acquired implementation.

```text
exact capability
    ↓ validate only checks required by its proven/checked capability kind
invoke captured arm
```

They never route-select a same-named replacement.

### Snapshot family

`UnboundFrozenFamily`/`FrozenFamily` route-select only among their captured
effective arm inventory.

### Live family

`Family` activation (including a bound `UnboundFamily`) is a new ordinary
live send. `AssociatedFamily` enters its associated activation path;
`DynamicFamily` enters the explicit checked live-family boundary. Each uses
the current world at its target-send boundary, subject to the existing
operator-frame rule.

- **ARCH-CALLABLE-EXACT-NO-REDISPATCH.** Exact implementation capability
  activation never performs virtual route selection.
- **ARCH-CALLABLE-FROZEN-ROUTES.** Snapshot families select only among
  their captured inventory.
- **ARCH-CALLABLE-LIVE-SEND.** Live families enter the ordinary send pipeline
  and capture a fresh world per activation.

## 9. Message execution

`Message<TSel,A,R>` is a materialized checked caller contract.

Execution architecture must preserve:

- exact selector type/value;
- caller pack `A`;
- caller result `R`;
- fixed route generic arguments if already present;
- argument values.

`Message#send(to:)` enters the accepted checked-boundary pipeline. It does not
call an untyped universal send and then redispatch.

A user-created Message with no fixed route arguments may trigger the one
permitted Dynamic-G inference at the destination. A Message produced after an
operation fixed `G` must retain that `G`.

- **ARCH-MESSAGE-DIRECT-BOUNDARY.** Message resend enters the shared checked
  dispatch kernel directly.
- **ARCH-MESSAGE-NO-DOUBLE-DISPATCH.** Message delivery does not introduce an
  extra untyped selector dispatch layer.
- **ARCH-MESSAGE-CALLER-FACTS.** Message introspection reflects caller facts,
  never selected-arm narrowing.

## 10. Bilateral operator execution

Bilateral operator syntax is an orchestration frame around ordinary exact
candidate sends.

The frame:

1. evaluates operands once;
2. captures one world for the bilateral site;
3. orders candidate orientations according to the operator specification;
4. attempts each candidate through the ordinary route kernel in probe mode;
5. interprets only the private decline outcome as permission to try another
   orientation;
6. delivers a successful candidate result only after proving its subtype
   relationship to the enclosing operator-site result or performing the
   checked result-membership boundary required by `BIL-SITE-RESULT-CHECK`.
   A result mismatch is an ordinary TypeError and cannot trigger fallback.

All behavior-sensitive stages of the candidate attempts belong to the same
captured operator-send world unless the accepted operator specification
explicitly defines a nested send.

Ordinary raised errors do not trigger fallback. A selected arm's private
decline does not retry a less-specific arm.

- **ARCH-OPERATOR-ONE-WORLD.** Candidate orchestration and each
  behavior-sensitive candidate phase use the operator site's captured world.
- **ARCH-OPERATOR-SITE-RESULT.** Candidate exact-selector call evidence
  does not replace the enclosing bilateral site's static result contract;
  unchecked subtype relationships are validated before typed delivery.
- **ARCH-OPERATOR-PROBE-MODE.** Bilateral decline is private execution control,
  not a Telos value/error or an alternate route relation.
- **ARCH-OPERATOR-NO-ARM-BACKTRACK.** Candidate fallback never causes
  same-orientation overload backtracking.

## 11. Interception and generated trampoline execution

A generated proxy trampoline is an ordinary routed entry with extra mediation
after the exposed route kernel has selected one logical generated arm.

Conceptually:

```text
incoming caller Site
    ↓
generated proxy entry
    ↓
ordinary G/route selection
    ↓
selected logical Arm
    ↓
construct/event-view Invocation or Transformation
    ↓
live handler send
```

Caller `Site` and selected `Arm` stay distinct. The selected arm may have a more
specific declared argument pack; that does not rewrite the initiating caller
pack.

Mediation objects may be virtualized when nonescaping, but their semantic
state must be reconstructible if materialization becomes observable.

- **ARCH-MEDIATION-AFTER-SELECTION.** Typed interception begins after ordinary
  exposed-route selection has established selected-arm evidence.
- **ARCH-MEDIATION-SITE-ARM-SEPARATE.** Caller contract and selected declared
  arm are stored as distinct facts.
- **ARCH-MEDIATION-NO-MESSAGE-ERASURE.** Interception does not lower through an
  untyped Message/dNU path.

## 12. Proceed and explicit forward

A `Proceed` activation is a new live send to the hidden original target. It
retains source declared-arm selector/G/argument/result contract and the bounded
hidden-target authority defined by the authority owner.

A later world may select a more-specific target arm; route monotonicity and
persistent-proof stability preserve the retained result contract.

Explicit `forward(to:)` is also a fresh target send, but its target authority
comes from the explicit forwarding context/capability, not the hidden target's
creator authority.

- **ARCH-PROCEED-RESELECT.** Proceed retains a declared contract, not a stale
  future arm-selection verdict.
- **ARCH-FORWARD-RESELECT.** Explicit forward enters ordinary live dispatch for
  the supplied target.
- **ARCH-PROCEED-FORWARD-AUTH-SEPARATE.** Hidden-target continuation authority
  and arbitrary explicit-target authority are never conflated.

## 13. Internal control channels

Execution needs internal control outcomes that are not Telos values. Examples
include bilateral operator decline and ordinary VM frame-control mechanics.

These channels remain separate from guest `Error`/raise values. A private
control marker cannot be stored in `Any`, reflected, serialized as an artifact
constant or caught as an ordinary Telos error.

The architecture does not prescribe one Rust enum or VM ABI for these channels.

- **ARCH-CONTROL-NOT-VALUE.** Private dispatch/control outcomes are not
  fabricated Telos values.
- **ARCH-CONTROL-NOT-ERROR.** Private control outcomes are not guest errors
  unless an owning semantic specification explicitly converts the exhausted
  operation into one.

## 14. Hot-path representation

Execution must not require reflection objects merely to recover semantic facts.

A cached send may retain compact handles to:

```text
captured/world-compatible effective entry
fixed generic specialization
discriminating argument type facts
selected logical arm / executable entry
```

subject to world/argument guards.

Argument packs may remain frame/stack views when no first-class pack object is
observed. Descriptor projection is cold-path work unless the program explicitly
requests it.

- **ARCH-EXEC-HOT-NO-DESCRIPTOR.** Normal dispatch does not allocate
  `TypeDescriptor`, `SurfaceDescriptor`, `Message` or Method metadata merely to
  execute a typed call.
- **ARCH-EXEC-HOT-NO-PACK.** Runtime selection may inspect evaluated argument
  slots without materializing a heap pack when value semantics remain
  unobserved.
- **ARCH-EXEC-CACHE-GUARDED.** Cached selected-arm verdicts retain every
  world/receiver/G/argument-type distinction required to justify reuse.

## 15. Required implementation interfaces

Physical APIs are implementation-defined, but a conforming execution layer
needs equivalents of:

```text
lower_proven_site(semantic call proof) -> executable call-site record
begin_live_send(site, receiver, authority/viewer) -> captured execution context
run_proven_send(site, context, values)
run_checked_boundary(site, context, values)
invoke_exact(capability, site/message, receiver, values)
activate_snapshot(snapshot_family, site, receiver, values)
materialize_message(site, fixed_G, values)
materialize_selected_arm_event(site, arm, values)
```

These operations must call the canonical semantic/behavior kernels rather than
reimplement them.

## 16. Certification requirements

Execution architecture is not complete until tests demonstrate at least:

1. proven direct syntax and typed reflective `Any#send` select the same arm and
   return the same contract for equivalent inputs;
2. checked Dynamic send and `Message#send(to:)` agree on exact/rest resolution,
   generic fixing and least-arm selection;
3. a proven multi-arm send performs no redundant outer result check solely due
   to runtime selection;
4. a checked result that violates caller `R` is rejected before entering typed
   code;
5. fixed `G` survives Message, Invocation, transformation, proceed and forward
   materialization without reinference;
6. exact Method activation never selects another arm;
7. live Family activation observes the latest compatible world while
   UnboundFrozenFamily remains on its frozen inventory;
8. bilateral candidate fallback occurs only on the private decline channel and
   never on arbitrary raised errors;
9. proxy interception retains caller Site separately from selected Arm;
10. cached hot sends require no descriptor/Message/heap-pack materialization
    when the program does not observe those values.
