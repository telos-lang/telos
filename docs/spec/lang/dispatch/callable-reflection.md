# Callable reflection and Method acquisition

Status: **authoritative for Telos NEXT**, ratified 2026-11-16; amended 2026-11-29.

Callable reflection observes route/method structure without silently granting
execution authority. Exact executable Method handles are separate,
identity-bearing capabilities acquired through an authorized operation.

This document owns `MethodDescriptor`, `MethodTable`, reflected route
selection, `DynamicMethod` acquisition and runtime `Behavior` reflection.

Authority provenance is defined by [authority.md](authority.md). Route
selection itself remains defined by [route-sets.md](route-sets.md).

## 1. MethodDescriptor

A `MethodDescriptor` describes one logical declared/effective arm. It is not
an executable Method capability.

Conceptually:

```telos
intrinsic data MethodDescriptor internal(
  route: DispatchRoute,
  selector: Option<Selector>,
  holder: TypeDescriptor,
  signature: CallableSignature,
  kind: ImplementationKind,
  isConditional: Bool,
  isFinal: Bool,
  isConst: Bool,
  attributes: PositionalPack<Any>,
)
```

For an exact declaration, `selector` is that exact selector. For a symbolic
rest declaration retained in table enumeration, `selector` is `None` and
`route` carries the symbolic `RestMethod`. A resolved rest call is described
by a separate selection descriptor containing the incoming exact selector.

Generated proxy/forward arms have ordinary logical MethodDescriptors even when
multiple arms share one physical generated entry trampoline. Route heads and
physical trampolines have no MethodDescriptor identity of their own.

- **MTH-DESCRIPTOR-OBSERVATION.** MethodDescriptor is immutable observation
  data, not executable authority.
- **MTH-DESCRIPTOR-ONE-ARM.** One MethodDescriptor describes one logical arm,
  never an entire multi-arm route head.
- **MTH-DESCRIPTOR-GENERATED-LOGICAL.** Generated logical arms are reflectable;
  shared physical trampolines remain hidden dispatch machinery.
- **MTH-DESCRIPTOR-METADATA.** `final` and `const` are reflected as metadata,
  not callable-contract structure.
- **MTH-DESCRIPTOR-NO-AUTHORITY.** Possessing a MethodDescriptor never grants
  permission to acquire or execute the described implementation.

## 2. MethodTable

A MethodTable is descriptive route metadata for one declared/effective behavior
view.

```telos
intrinsic data MethodTable internal(
  entries: PositionalPack<MethodDescriptor>,
)

intrinsic data MethodSelectionDescriptor(
  method: MethodDescriptor,
  selector: Selector,
  typeArguments: PositionalPack<TypeDescriptor>,
  signature: CallableSignature,
)

intrinsic data MethodResolution(
  selection: MethodSelectionDescriptor,
  inferredTypeArguments: PositionalPack<TypeDescriptor>,
)
```

```telos
impl MethodTable {
  native lookup(
    _ selector: Selector
  ) -> PositionalPack<MethodDescriptor>

  native resolve(
    _ selector: Selector,
    typeArguments: PositionalPack<TypeDescriptor>,
    for arguments: PositionalPack<TypeDescriptor>,
  ) -> Option<MethodSelectionDescriptor>

  native resolveDynamic(
    _ selector: Selector,
    for arguments: PositionalPack<TypeDescriptor>,
  ) -> Option<MethodResolution>
}
```

`lookup` returns exact declared arms for the selector. Rest declarations are
retained once in enumeration and are considered by `resolve`.

`resolve` uses already-fixed route generics and the ordinary route kernel.
`resolveDynamic` runs the shared Dynamic generic-inference phase and then the
same fixed-G route kernel.

None of these operations acquires executable implementation authority.

- **MTH-TABLE-DESCRIPTIVE.** MethodTable contains MethodDescriptors, never
  executable DynamicMethods.
- **MTH-TABLE-SAME-KERNEL.** Reflected resolution uses the ordinary generic and
  least-arm kernels.
- **MTH-TABLE-SCOPE.** Resolution searches only the represented table/snapshot.
- **MTH-TABLE-NO-AUTHORITY.** Table lookup/resolve returns observation
  descriptors only.

## 3. Root methodFor

The sealed universal `methodFor(_)` query is observational:

```telos
methodFor(_ selector: Selector) -> Option<MethodDescriptor>
```

It resolves the receiver's effective behavior visible to the query's lexical
viewer in the captured query world.

If the exact selector determines one logical arm, it returns that arm's
MethodDescriptor. If the effective selector is multi-arm and selector identity
alone cannot determine one arm, it returns `None`; callers use MethodTable or
DynamicRoute resolution with argument descriptors.

On generated proxies/capabilities it reports logical generated arms and never
the hidden target's MethodDescriptor.

- **MTH-ROOT-DESCRIPTOR.** Root `methodFor` returns metadata, never an
  executable Method capability.
- **MTH-ROOT-MULTIARM.** Selector-only methodFor never guesses one arm from a
  multi-arm route set.
- **MTH-ROOT-PROXY.** Proxy methodFor observes logical generated proxy arms only.

## 4. DynamicMethod is an acquired exact capability

`DynamicMethod` is one exact executable implementation capability whose
static route type has not yet been proven to user code.

```telos
native primitive class DynamicMethod is Object {
  native descriptor -> MethodDescriptor

  native typed<H, Sel: Selector, F>()
    -> Result<Method<H, Sel, F>, TypeError>
    where H |= Understands<Sel>

  native invoke<
    TSel <: Selector,
    A <: Pack<***: Any>,
    R,
  >(
    _ message: Message<TSel, A, R>,
    on receiver: Any,
  ) -> R
}
```

Metadata convenience accessors may delegate to `descriptor`, but they do not
change capability authority.

A DynamicMethod is created only by an authorized implementation-acquisition
operation or by extraction from an authority-bearing snapshot that already
covers the arm. Merely discovering the MethodDescriptor is insufficient.

- **MTH-DYNAMIC-ACQUIRED.** DynamicMethod possession implies one successful
  exact implementation acquisition.
- **MTH-DYNAMIC-ONE-ARM.** DynamicMethod denotes one exact implementation arm.
- **MTH-DYNAMIC-FROZEN.** Later world publication does not replace its captured
  implementation identity.
- **MTH-DYNAMIC-DESCRIPTOR.** Reflection of a DynamicMethod yields its
  MethodDescriptor without exposing hidden authority provenance.

### Checked narrowing

`typed<H,Sel,F>()` succeeds only if:

- every value of `H` is in the captured arm's receiver domain (`H` is a
  subtype of the holder applicability domain), so `invokeOn(_ receiver: H)`
  never reaches the arm with a foreign receiver (MTH-DYNAMIC-TYPED-RECEIVER);
- the declaration route accepts exact `Sel` **and** the acquired capability's
  exact selector scope includes `Sel`;
- `F` is equivalent (subtype both ways, after normalization) to the captured
  arm's declared generic signature (MTH-DYNAMIC-TYPED-EXACT); a merely wider
  `F` is rejected;
- required generic constraints are representable/provable.

The conversion does not reacquire broader authority; it returns a typed view of
the same exact implementation capability.

- **MTH-DYNAMIC-TYPED-EXACT.** `typed<H,Sel,F>()` requires `F` equivalent to the
  captured arm signature, not merely a callable supertype of it. `F` is the
  captured arm contract (MTH-ROUTE) and part of exact implementation identity
  (CALLABLE-VARIANCE-EXACT-INVARIANT), so a
  checked conversion cannot mint a wider `F` that static code could not reach.
  A wider callable contract is obtained through ordinary callable variance on
  a callable view, never through `Method`.
- **MTH-DYNAMIC-TYPED-RECEIVER.** `typed<H,Sel,F>()` fails unless `H` is a
  subtype of the arm's receiver domain; this is the checked form of
  MTH-HOLDER-BOUND.
- **MTH-DYNAMIC-TYPED-SAME-AUTHORITY.** The typed view carries exactly the
  authority of the DynamicMethod it came from (MTH-DYNAMIC-INVOKE-AUTHORITY).

### Checked exact invocation

`DynamicMethod.invoke(message,on:)` is the exact-method checked boundary
specified in [checked-boundaries.md](checked-boundaries.md). It never performs
virtual route selection.

Before invoking the captured implementation the runtime checks, in order:

1. the retained capability authorizes this exact implementation operation;
2. operation identity: `message.selector` equals the exact selector scope
   retained at acquisition, and the declaration route accepts it. A
   rest-backed declaration's acceptance of another exact selector does **not**
   enlarge the acquired capability's selector scope;
3. receiver membership / holder applicability;
4. fixed route generics from Message, or the one generic operation defined by
   this Method declaration when Message carries no fixed G;
5. Message argument values against this exact instantiated arm;
6. exact implementation invocation;
7. returned value membership in Message `R`.

No same-named selector fallback, route-set reselection or hidden access
escalation is permitted.

- **MTH-DYNAMIC-SELECTOR-CHECK.** Dynamic exact invocation checks both
  the acquired exact selector scope and the declaration route before argument
  invocation.
- **MTH-DYNAMIC-REST-SCOPE.** Rest declaration acceptance is not transferable
  authority for additional exact selectors; ordinary acquisition captures one
  exact selector unless a separately specified broader capability is acquired.
- **MTH-DYNAMIC-INVOKE-EXACT.** DynamicMethod.invoke calls only its captured
  implementation arm.
- **MTH-DYNAMIC-INVOKE-AUTHORITY.** Invocation cannot widen the authority
  acquired with the DynamicMethod.
- **MTH-DYNAMIC-RESULT.** The final result is checked against the initiating
  Message result contract.

## 5. Runtime Behavior API

An arbitrary runtime `Behavior` value is erased with respect to the represented
instance type. Its ordinary runtime API therefore does not allow callers to
invent an arbitrary generic `S` and receive a typed Method/UnboundFrozenFamily.

Its reflective/acquisition surface is conceptually:

```telos
native primitive abstract base class Behavior is Object {
  native methods -> MethodTable
  native effectiveMethods -> MethodTable
  native surface -> SurfaceDescriptor

  native frozenFamily(
    _ pattern: SelectorPattern
  ) -> AnyFrozenFamily

  native acquire(
    _ descriptor: MethodDescriptor
  ) -> Result<DynamicMethod, MethodAcquisitionError>

  native acquire(
    _ descriptor: MethodDescriptor,
    for selector: Selector,
  ) -> Result<DynamicMethod, MethodAcquisitionError>
}
```

`acquire` checks that the descriptor names an implementation belonging to the
represented behavior/snapshot and that the acquisition call site has exact
implementation authority under [authority.md](authority.md).

A declaration-only rest descriptor (`selector == None`) cannot be
acquired without naming an exact selector. The `acquire(_, for:)` form checks
that the declaration accepts the specified exact selector and captures
authority **only** for that specialization; it does not grant authority to
all selectors the symbolic rest declaration might accept. A matching
exact-declaration descriptor may be acquired through either form when the
supplied exact selector agrees. An incompatible or unauthorized acquisition
fails with the structured
[MethodAcquisitionError](../diagnostic/method-acquisition-errors.md).

- **BEH-ACQUIRE-REST-EXACT.** Declaration-only rest descriptors require
  explicit exact-selector acquisition, never inferred declaration-wide rights.

The former unrestricted generic runtime forms:

```text
Behavior.method<S,...>(...)
Behavior.frozenFamily<S,...>(...)
```

are not part of the erased runtime Behavior surface.

- **BEH-RUNTIME-ERASED.** Arbitrary runtime Behavior values return descriptors,
  DynamicMethod or erased snapshot capabilities, not caller-selected typed
  capabilities.
- **BEH-ACQUIRE-CHECKED.** Runtime exact implementation acquisition is explicit
  and authority-checked.
- **BEH-NO-CALLER-S.** A caller cannot manufacture a typed Method by supplying an
  unrelated type argument `S`.
- **BEH-REFLECTION-KERNEL.** `methods`, `effectiveMethods`, `surface`,
  `frozenFamily` and the two `acquire` forms constitute the canonical low-level
  Behavior reflection/acquisition kernel. Higher-level family building,
  filtering and instrumentation APIs compose over this kernel rather than
  introducing alternate reflection authority.

## 6. Static Behavior refinement

When the compiler statically knows the represented behavior, it may refine the
result of the same semantic acquisition.

For a statically known represented instance type `S` and static pattern `P`:

```text
S.frozenFamily(P)
    : UnboundFrozenFamily<S, PickOf<S,P>>
```

Here `S` is the class object governing instances of `S`; `S.class` is its metaclass and therefore reflects behavior on the class object itself. Acquisition remains authority-checked.

Likewise, a statically resolved exact implementation acquisition may refine the
result to its exact `Method<S,Sel,F>` type after proving the same holder,
route and authority conditions. This is compile-time refinement of a valid
acquisition, not an erased Behavior method accepting arbitrary caller-chosen
generic parameters.

Exact typed acquisition can also proceed through an already-typed
`UnboundFrozenFamily.methodFor`; the family bounds the candidate inventory, while the
returned exact Method still requires the separate implementation-authority
check specified below.

- **BEH-STATIC-REFINE.** Statically known Behavior identity may refine erased
  acquisition results to precise typed capability types.
- **BEH-STATIC-SAME-CHECKS.** Refinement never skips authority/holder/route
  obligations merely because the receiver is statically known.
- **BEH-STATIC-NOT-RUNTIME-GENERIC.** Static refinement is compiler evidence,
  not a generic hole in the runtime Behavior API.

## 7. Frozen-family public reflection and exact-arm extraction

A UnboundFrozenFamily internally retains the exact executable arm capabilities needed
to activate its frozen snapshot. Public enumeration remains observational:

```telos
UnboundFrozenFamily.methods -> PositionalPack<MethodDescriptor>
```

A UnboundFrozenFamily may internally retain linked arms that are valid runtime
candidates for the frozen route set even when their implementation declarations
are not individually nameable by the acquisition viewer. Public enumeration is
therefore viewer/authority-filtered descriptive metadata; it is not necessarily
a verbatim dump of every internal executable arm retained for routing.

Typed `UnboundFrozenFamily.methodFor` performs a separate exact implementation
acquisition for the selected arm and therefore returns an acquired
`DynamicMethod`:

```telos
methodFor<
  A: CompletePack<Type>,
  Sel: Selector,
>(
  _ selector: Sel
) -> Result<DynamicMethod, MethodAcquisitionError>
```

`A` supplies the argument-pack evidence needed to identify one arm in a
multi-arm snapshot. A caller that needs a typed exact handle then uses
`DynamicMethod.typed<H,Sel,F>()`; when holder/route facts are static the
compiler may refine the acquisition sequence accordingly.

**Exact arm identification.** Resolve `Sel` in the frozen family
inventory using ordinary exact-before-rest resolution. A candidate declared
arm *covers* the complete static pack `A` only if every value admitted by
`A` satisfies its instantiated argument domain and all required generic
constraints/conditional certificates are established. Among covering arms,
acquisition identifies the unique least (most-specific) arm according to the
admitted route-domain relation. A union pack that is covered only by a
combination of multiple arms does not identify one exact Method. A runtime
sample value must never be used to guess an arm for the static pack.

If no arm covers `A`, acquisition fails with `NoApplicableArm`; if
there is no unique least covering arm or no unique valid generic fixing,
it fails with `AmbiguousArm`. Unauthorized arm identity must be redacted as
`Unavailable`. After arm identification, the current acquisition context
must independently authorize extraction of that exact implementation. No
failed acquisition executes or falls back to another arm.

A static arm/generic-coverage obligation that remains deferred or lacks
admitted ground evidence cannot silently count as a unique covering arm at
runtime; acquisition must first establish the required facts or return the
applicable structured acquisition failure.

A returned `DynamicMethod` captures `Sel` as its **exact selector scope**
even when the selected declaration is backed by symbolic rest. Its
`descriptor.route` continues to describe the original declaration, not
additional executable permission.

- **FAM-METHODFOR-UNIQUE-COVER.** Exact acquisition uses the unique least
  declared arm covering all of the static pack A, not a runtime-value sample
  or the union of several arms.
- **FAM-METHODFOR-EXACT-SELECTOR.** UnboundFrozenFamily extraction retains the
  requested exact selector as the only authorized selector for the acquired
  DynamicMethod.

Returning DynamicMethod here keeps `UnboundFrozenFamily<-S,+P>` variance sound:
contravariant `S` and covariant `P` do not appear inside invariant exact
`Method<...>` result parameters.

Snapshot activation itself does not require this exact-arm acquisition; it may
execute an internally retained arm through the already-authorized snapshot
route set.

- **FAM-FROZEN-DESCRIPTORS.** Public snapshot enumeration exposes only
  MethodDescriptor metadata authorized for reflection.
- **FAM-FROZEN-INTERNAL-ARMS.** Executable captured arms needed for routing
  remain internal capability state and may include non-nameable linked arms.
- **FAM-METHODFOR-AUTHORITY.** Exact arm extraction performs an
  implementation-authority check and yields DynamicMethod; frozen-family authority
  alone does not export every retained arm. Typed Method narrowing is separate.

## 8. Reflection safety

Callable reflection may expose selectors, declaration routes, callable
signatures, holder descriptors, implementation kind, const/final metadata,
attributes and snapshot membership.

It does not expose:

- source closure environment;
- bytecode as ordinary language data;
- bound receiver;
- creator/acquisition authority tokens;
- hidden proxy target/interceptor;
- continuation captures.

Tooling/debugger privilege is a separate authority.

## Invariants

| ID | Statement |
|---|---|
| MTH-DESCRIPTOR-OBSERVATION | MethodDescriptor is observation, not execution |
| MTH-DESCRIPTOR-ONE-ARM | one descriptor denotes one logical arm |
| MTH-TABLE-DESCRIPTIVE | MethodTable stores descriptors, not DynamicMethods |
| MTH-TABLE-SAME-KERNEL | reflected resolution shares the ordinary route kernel |
| MTH-ROOT-DESCRIPTOR | methodFor returns a descriptor |
| MTH-DYNAMIC-ACQUIRED | DynamicMethod is an acquired exact implementation capability |
| MTH-DYNAMIC-FROZEN | DynamicMethod retains its acquired implementation |
| MTH-DYNAMIC-TYPED-EXACT | typed<H,Sel,F> requires F equivalent to the captured arm signature |
| MTH-DYNAMIC-TYPED-RECEIVER | typed<H,Sel,F> requires H within the arm's receiver domain |
| MTH-DYNAMIC-TYPED-SAME-AUTHORITY | the typed view carries exactly the DynamicMethod's authority |
| MTH-DYNAMIC-SELECTOR-CHECK | DynamicMethod.invoke checks exact acquired selector scope and declaration route |
| MTH-DYNAMIC-REST-SCOPE | rest declarations do not expand acquired exact Method permission |
| FAM-METHODFOR-UNIQUE-COVER | static pack identifies one least covering arm |
| MTH-DYNAMIC-INVOKE-EXACT | DynamicMethod.invoke never route-selects another arm |
| BEH-RUNTIME-ERASED | runtime Behavior cannot manufacture caller-selected typed handles |
| BEH-ACQUIRE-CHECKED | runtime exact Method acquisition is explicit and authority-checked |
| BEH-STATIC-REFINE | statically known behaviors may refine acquisition results |
| FAM-FROZEN-DESCRIPTORS | public UnboundFrozenFamily enumeration is descriptive |
