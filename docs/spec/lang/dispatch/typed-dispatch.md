# Typed dispatch, call-site evidence and Message

Status: **authoritative for Telos NEXT**, ratified 2026-11-16; amended 2026-11-29.

Typed dispatch has one rule: a call either carries proof of its contract or
crosses an explicit checked boundary. No API silently converts missing proof
into Dynamic behavior.

This document owns:

- proven call keys;
- checked call-site contracts;
- selected-arm evidence;
- fixed route-generic state;
- the typed reflective `Any#send`;
- `Message<TSel, A, R>`;
- Dynamic send checks and terminal `doesNotUnderstand`.

Selectors, surfaces and route selection are defined by
[selectors.md](selectors.md), [surfaces.md](surfaces.md) and
[route-sets.md](route-sets.md).

## 1. Call-site projections

Every represented call site exposes four type facts:

```telos
intrinsic trait CallSite<S> {
  type Sel: Selector
  type Generics: PositionalPack<Type>
  type Arguments: CompletePack<Type>
  type Result
}
```

`CallSite<S>` does **not** by itself mean that the call was statically proven
against `S`. It is the common projection interface for both proven call keys
and VM-created checked boundary sites.

- **SITE-CONTRACT.** A call site retains exact selector, fixed route generic
  arguments, caller argument pack and caller result contract.
- **SITE-NO-FORGED-PROOF.** `CallSite<S>` alone never authorizes a proven
  typed send.
- **SITE-GROUND-RUNTIME.** A runtime call site exposed to interception is
  ground and reifiable.

User code cannot implement `CallSite`.

## 2. Proven call keys

A proven caller key is:

```telos
intrinsic type CallKey<
  S,
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>,
>
```

It is well formed exactly when:

```text
S |= Applies<Sel, G, A>
```

and its projections are:

```text
Sel       = Sel
Generics  = G
Arguments = A
Result    = ResultFor<S, Sel, G, A>
```

```telos
intrinsic trait Call<S> |= CallSite<S> {}
```

The compiler derives `Call<S>` exactly for proven `CallKey` forms.

- **CALL-PROVEN.** `C |= Call<S>` is proof that the static call contract is
  covered by `S`.
- **CALL-KEY-UNIQUE.** There is one canonical proven key for one
  `(S, Sel, G, A)` tuple.
- **CALL-SELECTOR-EXACT.** A rest-backed call key retains the incoming exact
  selector, never a rest pseudo-selector.
- **CALL-RESULT.** `C::Result` is the static ROUTE-RESULT for the caller's
  pack.
- **CALL-DERIVED-ONLY.** User implementations of `Call<S>` are forbidden.
- **CALL-EVIDENCE-PUBLIC.** `CallSite<S>` and `Call<S>` are publicly nameable
  intrinsic traits for generic APIs even though their evidence is compiler-owned.

## 3. Checked boundary sites

A checked boundary may know a caller contract without possessing static
`Applies` proof. Examples include:

- a send whose receiver is `Dynamic`;
- `Message#send(to:)`;
- a dynamic family activation;
- a checked reflective invocation.

The VM may construct an internal checked-site key carrying:

```text
surface S
exact selector Sel
fixed/inferred G
caller argument pack A
caller expected result R
```

Such a key conforms to `CallSite<S>` but not `Call<S>`.

- **SITE-CHECKED.** Checked-site evidence records the caller contract after the
  boundary has fixed the operation's selector/G state.
- **SITE-RESULT-NOT-PROOF.** A checked site's `Result` is the caller's expected
  result type. It need not be a supertype of the selected arm's declared
  result.
- **SITE-BOUNDARY-RESULT-CHECK.** A value leaving a checked boundary is tested
  against `Site::Result` before it is delivered to the caller.

This distinction prevents the runtime from fabricating static applicability
proof merely because one particular set of runtime values happened to pass.

## 4. Declared-arm and selected-arm evidence

Several dispatch features need to name one admitted arm contract without
claiming that the runtime route kernel selected it. Exact Method handles,
reflection, generated proxy arms and transformation source provenance all use
that weaker fact.

```telos
/// Canonical instantiated declared-arm evidence.
intrinsic trait ArmOf<S> |= CallSite<S> {}

/// Refinement proving that this declared arm was actually selected.
intrinsic trait Intercepted<S> |= ArmOf<S> {}
```

These intrinsic evidence traits are public language-level type vocabulary: generic code may name them, constrain on them and project their associated types where defined. Their evidence remains compiler/VM-derived and sealed. User source cannot implement them, construct an arbitrary declared-arm key, or assert that one was selected.

For a declared arm instantiated under exact selector `Sel` and fixed `G`:

```text
Arm::Sel       = Sel
Arm::Generics  = G
Arm::Arguments = the instantiated declared argument pack of that arm
Arm::Result    = the instantiated declared result of that arm
```

This is intentionally not defined as `ResultFor<S, Sel, G, Arm::Arguments>`.
`ArmOf<S>` names the admitted declaration contract itself. `Intercepted<S>`
adds the runtime fact that this particular declared arm was selected for the
current mediation event.

Conceptually the compiler may represent the canonical evidence by an interned
arm key:

```text
ArmKey<S, Sel, G, DeclaredArguments, DeclaredResult, DeclarationIdentity>
```

The source-level trait form does not expose or make that representation
constructible.

### Mapped-arm provenance

Uniform surface mapping also retains a compiler-owned relation from each mapped
arm back to the source declared arm from which it was formed:

```telos
intrinsic trait MappedArmOf<
  S,
  FA: Type -> Type,
  FR: Type -> Type,
> |= ArmOf<TransformedSurface<S, FA, FR>>
{
  type Source |= ArmOf<S>
}
```

`MappedArmOf` is publicly nameable intrinsic derivation evidence, but remains compiler-derived and sealed against user implementation. It is not a structural property inferred from
the exposed protocol row alone. Two independently derived mapped surfaces may
normalize to the same transparent protocol type without thereby sharing source
provenance. A transforming proxy retains the mapping derivation that created
its logical generated arms.

For mapped arm `M` with `Source = A`, the mapping derivation guarantees that
`M` has the same exact selector and fixed generic binder as `A`, its
argument contract is the slotwise `FA` mapping of `A::Arguments`, and its
result is `FR<A::Result>`.

- **ARM-DECLARED-EVIDENCE.** `ArmOf<S>` denotes one canonical instantiated
  admitted declared arm without implying runtime selection.
- **ARM-SELECTED-EVIDENCE.** `Intercepted<S>` refines `ArmOf<S>` with proof
  that the route kernel actually selected that arm.
- **ARM-INTERNAL-CONSTRUCTION.** User source cannot forge declared-arm,
  selected-arm or mapped-arm provenance evidence.
- **ARM-DECLARED-CONTRACT.** Arm argument/result projections are the arm's
  instantiated declared contract.
- **ARM-MAPPED-PROVENANCE.** `MappedArmOf` retains source-arm correspondence
  from the canonical mapping derivation and is never reconstructed by reverse
  lookup from a structurally equal row.
- **ARM-SAME-OPERATION.** For one intercepted call, Site and selected Arm have
  the same exact selector and fixed `G`.
- **ARM-PROVEN-SITE-RESULT.** If `Site |= Call<S>`, then the selected arm
  satisfies `Arm::Result <: Site::Result` by route coverage and monotonicity.
- **ARM-CHECKED-SITE-RESULT.** If Site is checked-only, no such subtype equation
  is invented; SITE-BOUNDARY-RESULT-CHECK remains the caller guarantee.

This layering lets handlers refine to the actual selected declaration while
Method/reflection/transformation machinery can carry declared-arm identity
without fabricating a selection event.

## 5. Refinement of keys

For a proven call key:

```telos
match C::Sel {
  #render(_) => ...
}
```

refines only the selector equality unless the surface facts prove more.

For selected-arm evidence, an exact selector plus exact arm identity may reduce
the arm's declared arguments/result directly.

- **CALL-MATCH-SEL.** Matching `C::Sel` contributes selector equality.
- **CALL-MATCH-PACK.** Matching a proven call key's `Arguments` may refine the
  caller pack and therefore its `ResultFor`.
- **ARM-MATCH-DECLARED.** Refining selected-arm evidence may expose the exact
  declared arm pack/result.
- **CALL-NO-ARM-CONFLATION.** A one-arm selector does not retroactively rewrite
  the caller's static pack to the declaration's broader parameter pack.

For single-arm vs multi-arm `Site::Sel` refinement, `S::Pick<P>` pattern
narrowing, and `ROOT-PROXY-LOCAL` closed-surface exhaustiveness over
`CallSite<S>` (excluding reserved `Any` root selectors), see
[../matching/selectors-and-interception.md](../matching/selectors-and-interception.md).

## 6. Fixed route generic state

Route generic arguments have three phases:

```text
unfixed
  -> fixed by explicit arguments or ordinary static inference
  -> OR fixed once by checked Dynamic inference
  -> preserved
```

After `G` becomes fixed, it remains part of the represented operation.

- **DSP-G-PRESERVED.** No Message, proxy, Invocation, Transformation, family,
  reflective handle, proceed or forward path silently re-infers already-fixed
  route generic arguments.
- **DSP-G-EMPTY.** An empty carried type-argument pack means no route generic
  arguments are fixed for a future generic send. It is not an encoding of
  "infer again even though this operation already fixed G".
- **DSP-G-INFER-ONCE.** A checked boundary with no fixed `G` invokes the
  shared Dynamic generic-inference kernel at most once before arm selection.
- **DSP-G-BEFORE-ARM.** Fixed/inferred `G` is validated and substituted into
  every candidate arm before least-arm selection.

Explicit and inferred generic arguments are semantically identical after they
are fixed.

## 7. Static send typing

For `receiver.sel(arguments)` with static receiver type/surface `S`:

1. form the exact selector;
2. resolve exact entry, then compatible rest declaration;
3. fix route generic arguments `G`;
4. for a one-arm entry, type/check the ordinary callable contract;
5. for a multi-arm entry, synthesize static pack `A` and require
   `S |= Applies<Sel, G, A>`;
6. compute `ResultFor<S, Sel, G, A>`;
7. check/subsume that completed result into any contextual expected type;
8. retain `Sel/G/A/R` as the call-site contract where runtime reification is
   required.

- **DSP-UNPROVEN-REJECTED.** A static send whose selector is not proven in the
  static surface is a compile error regardless of dNU.
- **DSP-TYPING-PHASE-ORDER.** Static typing follows the same entry → G → arm
  order as runtime dispatch.
- **DSP-NO-RESULT-INFER.** Contextual expected result never selects an arm or
  infers multi-arm `G`.
- **DSP-PROVEN-NO-TYPEERROR.** A fully proven send cannot fail its entry/result
  contract merely because runtime dispatch selects a more-specific admitted
  arm. Language-level effects/errors from the method body remain ordinary
  behavior.
- **DSP-NEVER-CLASS-SIDE.** If a runtime-reified class-side operation attempts
  to operate on a `Never` type value where no value can exist, the dedicated
  type boundary fails closed rather than manufacturing a receiver.

## 8. Access and source-operation boundaries

Dispatch access is checked after the operation/route has been semantically
identified. Failure of that access check is not a selector miss and cannot be
used to search for a different implementation.

- **DSP-ACCESS-NOT-MISS.** Existing but inaccessible behavior produces an
  access violation. It does not continue exact/rest lookup, choose another arm,
  or enter `doesNotUnderstand`.
- **DSP-CONTRACT-NOT-AUTHORITY.** A surface/call proof establishes a callable
  contract but is not itself permission to invoke non-public target behavior.
  Authority provenance is specified by [authority.md](authority.md).
- **DSP-PROCEED-AUTHORITY.** A continuation may use captured creator/stub
  authority only for its hidden original target and retained operation.
- **DSP-FORWARD-AUTHORITY.** Explicit forwarding to a caller-supplied target
  uses authority legitimate for that explicit target. It never borrows hidden
  proxy-target creator authority merely because the operation contract is the
  same.
- **DSP-NAMED-KINDS-DISTINCT.** Getter, nullary Method, Setter and unary Method
  selectors remain distinct. A Getter read never falls back to `()`, and a
  Setter never falls back to a unary Method.
- **DSP-NO-IMPLICIT-GET-CALL.** `receiver.callback(x)` requests the Method
  selector `#callback(_)`. It never means "read Getter `#callback`, then
  apply its result". Getter-then-call requires explicit grouping such as
  `(receiver.callback)(x)`.
- **DSP-SUBSCRIPT-ORDINARY.** Subscript get/set syntax forms ordinary exact
  selectors and then uses the same surface, access and route-set semantics as
  other operations.
- **DSP-CLASS-OBJECT-ORDINARY.** Class objects are runtime objects. Dot sends to
  a class object are ordinary class-side dispatch. Associated/type-member
  `::` lookup is a distinct type/namespace operation and does not enter
  runtime dot dispatch.
- **DSP-ACCESS-BEFORE-DNU.** An access violation, route mismatch, raised error or
  ordinary returned value is never reclassified as a terminal message miss.

Lexical `super` changes the lookup origin while preserving the dynamic
receiver, as specified by
[Execution Contexts](../callables/execution-contexts.md). Source-level
unqualified-call resolution happens before this dispatch layer and is owned by
[Module Functions](../callables/functions.md).

## 9. One typed reflective send on Any

`Any` exposes exactly one typed reflective send:

```telos
send<C>(
  _ selector: C::Sel,
  with arguments: C::Arguments,
) -> C::Result
  where C |= Call<Self>
```

The concrete receiver surface used for `Self` is the static receiver's
proven behavioral surface.

This operation is semantically the same send as direct syntax. It is not a
Dynamic gateway.

```telos
x.send(#render(_, debug), with: (node, debug: true))
```

- **DSP-TYPED-SEND.** `Any#send` requires proven `Call<Self>` evidence.
- **DSP-TYPED-SEND-PACK.** Arguments are supplied as one complete pack under
  the `with` label.
- **DSP-TYPED-SEND-SAME.** For the same receiver, selector, `G`, arguments and
  world, typed `send` selects the same arm and has the same result contract as
  direct call syntax.
- **DSP-NO-UNTYPED-ANY-SEND.** There is no
  `send(_: Dynamic, ***args: Dynamic) -> Dynamic` on `Any`.
- **DSP-NO-MESSAGE-OVERLOAD.** There is no duplicate `Any#send(message:)`.
  Erased/checked message delivery is `Message#send(to:)`.

## 10. Message

A Message is immutable typed data representing a call boundary.

```telos
intrinsic data Message<
  +TSel <: Selector,
  +A <: (***: Any),
  +R,
> internal(
  selector: TSel,
  typeArguments: PositionalPack<TypeDescriptor>,
  arguments: A,
)

type AnyMessage =
  Message<Selector, (***: Any), Any>
```

The selector parameter remains part of the type. The fixed route generic
arguments are a value component because they can change the behavior of a
future re-send even when selector and ordinary arguments are identical.

- **MSG-SELECTOR-TYPED.** `TSel` records the exact selector type where known.
- **MSG-CALLER-TYPED.** VM-built Messages use the initiating caller's
  `A`/`R`, not the runtime-selected arm pack/result.
- **MSG-CALLER-R-DEFAULT.** Every send site fixes its `R` at compile time. A
  proven site's `R` is its computed `ResultFor<S, Sel, G, A>` (§7 step 6). A
  checked site's `R` is its contextual expected type, or `Dynamic` when it has
  no static expectation (statement position, Dynamic context, reflective
  send). A send
  executed inside an erased `Function` activation is its own site with its own
  `R`. The VM never derives `R` from a selected arm, a dNU override or a
  runtime value.
- **MSG-G-STATE.** `typeArguments` stores already-fixed route `G`; empty
  means no `G` is fixed for a future generic destination.
- **MSG-IMMUTABLE.** Selector, fixed generic arguments and argument pack are
  immutable semantic state.
- **MSG-ASSIGNED-IN-PACK.** Setter/subscript-setter assigned value is carried in
  `arguments` even though it is not a selector slot.

### Construction

User source cannot invoke the internal data constructor directly.

A checked factory validates selector/pack shape:

```telos
Message(
  for selector: TSel,
  with arguments: A,
) -> Result<Message<TSel, A, R>, ArgumentError>
```

When `R` is not fixed by context or an explicit type argument, it defaults to
`Any`.

User-created Messages begin with empty `typeArguments`; they do not claim that
a route generic instantiation has already happened.

- **MSG-OF-CHECKED.** The public construction path validates positional/label
  shape and setter assigned-value placement.
- **MSG-OF-NO-FORGED-G.** Ordinary Message construction cannot invent fixed
  route generic arguments.
- **MSG-R-DEFAULT-ANY.** Unconstrained source construction defaults `R` to
  `Any`.

### Introspection

```telos
impl Message {
  native argumentTypes -> PositionalPack<TypeDescriptor>
  native expects -> TypeDescriptor
  native assigned -> Option<Any>
  native decode<B: (***: Any)>() -> Result<B, ArgumentError>
}
```

`argumentTypes` reflects the caller pack `A`, preserving labels/lanes.
`expects` reflects `R`.

`decode<B>()` succeeds only when the represented arguments can be checked
against `B` with the same complete shape, including positional, labeled,
rest and assigned-value topology and the membership of each represented
argument in its requested type. It reports `ArgumentError` on failure,
performs no selector lookup or invocation, and never treats runtime arm
narrowing as caller proof. Successful decoding grants no operation or exact
Method authority and does not create persistent `Call<S>` evidence.

### Sending a Message

```telos
native send(to receiver: Any) -> R
```

`Message#send(to:)` is an explicit checked boundary:

1. resolve selector on the runtime receiver;
2. if `typeArguments` is nonempty, validate/use that exact fixed `G`;
3. otherwise infer one `G` through the shared Dynamic kernel;
4. substitute `G`;
5. check/select using runtime argument values;
6. invoke the selected arm;
7. check the returned value against reified `R`;
8. return or raise the structured boundary error.

- **MSG-SEND-CHECKED.** Message delivery never trusts its ordinary arguments
  merely because the Message object is typed.
- **MSG-SEND-FIXED-G.** Nonempty `typeArguments` are preserved exactly and
  never re-inferred.
- **MSG-SEND-INFER-G.** Empty `typeArguments` permit one Dynamic-G inference
  for a generic destination.
- **MSG-SEND-RESULT.** The result is checked against reified `R`.
- **MSG-SEND-NO-DNU-ON-ARM-MISS.** An existing selector whose route set admits
  no arguments raises `TypeError`; dNU is only for terminal selector miss.

## 11. Dynamic receiver sends

A direct send whose receiver is `Dynamic` is a checked boundary.

The compiler still knows the source call's exact selector, static argument pack
and contextual result type where available. The runtime:

1. resolves the exact runtime receiver entry;
2. infers/fixes `G`;
3. checks arguments/selects the arm;
4. invokes;
5. checks the result against the caller's expected type.

- **DSP-DYNAMIC-GENERIC-INFER.** Dynamic generic inference uses exact runtime
  argument type information and declared bounds; it does not infer from the
  expected result.
- **DSP-DYNAMIC-INFER-SHARED.** Every unchecked path uses one generic-inference
  service.
- **DSP-DYNAMIC-ENTRY-CHECKED.** Entry arguments are checked against substituted
  route contracts.
- **DSP-ROUTE-MISS-TYPEERROR.** Existing selector + no admitting arm is
  `TypeError`.
- **DSP-RESULT-EXPECTS.** Dynamic-to-typed results are checked against the
  caller's expected result.
- **DSP-DYNAMIC-SITE.** If such a call is intercepted after entry resolution,
  its Invocation preserves a checked `CallSite` rather than pretending the
  caller possessed `Call<S>` proof.

## 12. doesNotUnderstand

`doesNotUnderstand` handles only terminal selector miss after exact and rest
resolution fail.

Its typed form is generic over the Message contract:

```telos
doesNotUnderstand<
  TSel <: Selector,
  A <: (***: Any),
  R,
>(
  _ message: Message<TSel, A, R>
) -> R
```

A source override is type-checked at that signature. A native override is
checked by the VM before its result reaches the caller.

- **DNU-ONLY-ON-MISS.** dNU is entered only when no exact/rest selector entry
  resolves.
- **DNU-NOT-ROUTE-FAILURE.** Argument/arm mismatch never reaches dNU.
- **DNU-RESULT-TYPED.** dNU returns the caller's `R` contract.
- **DNU-GENERIC-FORM.** Every override preserves the typed Message parameters.
- **DNU-G-STATE.** A terminal miss Message retains any `G` that was already
  fixed before the selector miss could be established; when no route existed
  from which to fix `G`, the carried pack is empty.
- **DNU-LINT.** General application code may be linted for dNU overrides; that
  is policy/tooling, not a type rule.

## 13. Checked boundaries

The closed catalogue of erased/Dynamic/native transitions is normative in
[checked-boundaries.md](checked-boundaries.md).

This document retains the call-site rule that makes those boundaries sound:
a checked `CallSite<S>` preserves the caller's exact Sel/G/A/R contract even
when no static `Call<S>` applicability proof exists. The selected arm remains
separate evidence, and the boundary validates any result relationship not
established statically.

- **DSP-BOUNDARIES-CLOSED.** A new core untyped-to-typed dispatch transition
  requires an explicit amendment to
  [checked-boundaries.md](checked-boundaries.md).
- **DSP-BOUNDARY-SHARED-KERNEL.** Checked boundaries reuse ordinary type
  membership, generic inference and route-selection semantics.
- **DSP-BOUNDARY-CALLER-CONTRACT.** Boundary lowering never normalizes the
  initiating caller contract to the selected arm contract.

## 14. Reification

Ground call-site, declared-arm and selected-arm evidence is reifiable.

A descriptor for call evidence includes:

```text
receiver/promised surface
evidence kind: proven site | checked site | declared arm | selected arm
exact selector
fixed generic arguments
argument pack
result type
```

Mapped-arm provenance additionally records the canonical mapping recipe and
source declared-arm descriptor when such evidence is reified. Mapping-recipe
identity is the closed intensional identity specified by
[type-map-recipes.md](type-map-recipes.md), never an extensional comparison of
type functions.

- **CALL-REIFIED.** Ground proven call keys have canonical descriptors.
- **SITE-REIFIED.** Checked runtime sites exposed to language code have total
  descriptors.
- **ARM-DECLARED-REIFIED.** Ground `ArmOf<S>` evidence has a total descriptor
  for the instantiated declared arm contract.
- **ARM-REIFIED.** Selected-arm evidence exposed to a handler has the same
  declared-arm descriptor plus its selected-evidence kind.
- **ARM-MAPPED-REIFIED.** Reified mapped-arm provenance identifies its source
  declared arm and canonical map recipes; recipe identity is specified by the
  reified-type authority.
- **CALL-DESCRIPTOR-NO-AUTHORITY.** A descriptor is observation, not permission
  to invoke private behavior; executable acquisition is governed by
  [authority.md](authority.md).
- **CALL-PORTABLE-PROVEN.** Proven call-key recipes stored in artifacts are
  portable semantic recipes, not process-local runtime overlay identities.
- **ARM-RUNTIME-OWNED.** Selected-arm evidence is created from the current
  admitted runtime route set; source code cannot materialize an arbitrary one
  from a descriptor.

## 15. Soundness statements

For a proven site:

```text
Site |= Call<S>
selected Arm |= Intercepted<S>
Site::Sel == Arm::Sel
Site::Generics == Arm::Generics
Arm::Result <: Site::Result
```

For a checked site:

```text
Site |= CallSite<S>
selected Arm |= Intercepted<S>
Site::Sel == Arm::Sel
Site::Generics == Arm::Generics
boundary checks returned value against Site::Result
```

No false `Arm::Result <: Site::Result` equation is introduced in the second
case.

This distinction is consumed directly by
[interception.md](interception.md) and consolidated by
[soundness.md](soundness.md).

## Invariants

| ID | Statement |
|---|---|
| SITE-CONTRACT | call sites retain exact Sel/G/A/R |
| SITE-NO-FORGED-PROOF | CallSite alone does not authorize typed send |
| CALL-PROVEN | Call<S> is compiler-derived static applicability proof |
| CALL-KEY-UNIQUE | one proven key exists per S/Sel/G/A |
| ARM-DECLARED-EVIDENCE | ArmOf<S> is canonical declared-arm evidence without selection |
| ARM-SELECTED-EVIDENCE | Intercepted<S> refines ArmOf<S> with compiler/VM selection evidence |
| ARM-MAPPED-PROVENANCE | mapped-arm evidence retains its source ArmOf<S> from the mapping derivation |
| ARM-DECLARED-CONTRACT | Arm projections are the instantiated declared arm contract |
| CALL-NO-ARM-CONFLATION | caller packs are never rewritten to arm parameter packs |
| DSP-G-PRESERVED | already-fixed route G is never silently re-inferred |
| DSP-TYPED-SEND | Any#send is a proven typed send |
| DSP-TYPED-SEND-PACK | typed reflective arguments use one pack under with |
| DSP-NO-UNTYPED-ANY-SEND | Any exposes no Dynamic send gateway |
| MSG-SELECTOR-TYPED | Message retains selector precision in TSel |
| MSG-CALLER-TYPED | Message A/R belong to the initiating caller contract |
| MSG-CALLER-R-DEFAULT | every site fixes R statically; Dynamic when no expectation; VM never derives R |
| MSG-G-STATE | Message stores fixed route generic state |
| MSG-SEND-CHECKED | Message delivery is an explicit checked boundary |
| DSP-DYNAMIC-ENTRY-CHECKED | Dynamic sends check entry values |
| DSP-RESULT-EXPECTS | Dynamic results are checked against caller R |
| DNU-ONLY-ON-MISS | dNU handles terminal selector miss only |
| DSP-BOUNDARIES-CLOSED | every core Dynamic boundary is explicitly specified |
| CALL-REIFIED | ground call evidence is totally reifiable |
