# Dispatch authority and capability provenance

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

Dispatch contracts and dispatch authority are separate semantic dimensions.
A surface can describe an operation without granting permission to invoke a
non-public implementation of that operation. Reflection can describe an
implementation without granting permission to acquire or execute it.

This document owns authority provenance for typed callable capabilities,
proxies, continuations, attenuation and exact implementation handles.

## 1. Contract, viewer and authority

A **contract** is a type-level statement about callable operations: selectors,
route contracts, argument/result types and structural surface membership.

A **viewer** is the lexical module whose access rules are used while proving or
reflecting a contract.

**Authority** is permission retained by an identity-bearing capability to
perform behavior that would not necessarily be accessible to a later lexical
viewer.

These are deliberately distinct.

- **AUTH-CONTRACT-NOT-AUTHORITY.** Possessing or reifying a `Protocol`,
  `SurfaceDescriptor`, `MethodDescriptor`, call key or other semantic
  descriptor does not itself grant permission to invoke non-public behavior.
- **AUTH-VIEWER-PROOF-INPUT.** Viewer identity may participate in proving
  `T <: P`, acquiring a capability or reflecting privileged metadata. A plain
  protocol type does not embed that viewer as an ambient permission token.
- **AUTH-DESCRIPTOR-NO-PERMISSION.** Descriptors are observation. They never
  become executable merely because they identify an implementation.
- **AUTH-REFLECTION-NO-TOKEN.** Ordinary reflection cannot reveal, clone or
  manufacture authority provenance.

## 2. Bare structural values do not delegate private authority

Nominal-to-protocol subsumption is ordinarily representation-preserving: the
runtime value need not be wrapped merely because its static type becomes a
protocol.

That rule does not turn private behavior into transferable ambient permission.

If a nominal-to-protocol proof relies on entries that are not accessible to a
weaker destination viewer, that proof cannot silently escape as a bare
authority-bearing structural value. Crossing that boundary requires either:

1. an independently valid proof using behavior accessible to the destination
   viewer; or
2. an explicit authority-bearing capability such as a Proxy, attenuated
   capability, Family, Method, MethodFamily or continuation.

- **AUTH-BARE-NO-DELEGATION.** Plain structural subsumption does not delegate
  non-public callable authority across a viewer boundary.
- **AUTH-PRIVATE-PROOF-LOCAL.** A proof that depends on non-public declarations
  is valid as a typing/access proof only in an authorized context unless it is
  captured by an explicit capability.
- **AUTH-EXPLICIT-DELEGATION.** Intentional cross-view delegation of non-public
  behavior is represented by an authority-bearing capability, not by a hidden
  permission inside an otherwise ordinary protocol value.

This preserves the useful equation:

```text
surface contract != execution authority
```

without requiring every protocol value to carry a runtime authority object.

## 3. Authority categories

Callable capabilities have three distinct authority categories.

### Operation authority

Operation authority permits invoking a bounded callable contract without
freezing the implementation that will service it.

Examples:

- `Family<P>` and `UnboundFamily<S,P>`;
- generated Proxy and attenuated capability stubs;
- `Proceed<S,Arm>` for its retained continuation operation.

Operation authority may remain live with respect to implementation selection.

### Snapshot authority

Snapshot authority permits retaining and routing among one captured effective
implementation inventory.

Examples:

- `MethodFamily<S,P>`;
- `BoundMethodFamily<P>`.

A snapshot may still least-arm select among captured arms, but it does not
discover later implementations.

### Implementation authority

Implementation authority permits invoking one exact implementation identity.

Examples:

- `Method<H,Sel,F>`;
- `BoundMethod<H,Sel,F>`;
- `DynamicMethod`.

The ability to invoke an operation virtually does **not** imply permission to
acquire or freeze the implementation arm that happens to service that
operation.

- **AUTH-OPERATION-NOT-IMPLEMENTATION.** Virtual operation authority does not
  imply exact implementation acquisition authority.
- **AUTH-SNAPSHOT-DISTINCT.** Snapshot authority is stronger than live virtual
  operation authority with respect to implementation retention, but does not
  automatically grant unrelated exact implementations.
- **AUTH-IMPLEMENTATION-EXACT.** An exact Method capability carries authority
  only for its captured implementation and declared receiver/route contract.

## 4. Acquisition and possession

Authority enters an ordinary program only through an authorized acquisition
operation.

At acquisition, compiler/runtime lowering records immutable provenance
sufficient to authorize later activation of the bounded capability.

- **AUTH-ACQUIRE-CHECKED.** Acquiring an authority-bearing capability checks the
  current viewer/authority against the operation, snapshot or implementation
  being acquired.
- **AUTH-PROVENANCE-IMMUTABLE.** Captured authority provenance cannot be
  replaced by wrapping, binding, storage, movement or conversion.
- **AUTH-POSSESSION.** Once a capability has been legitimately acquired,
  possession is sufficient to exercise exactly the authority represented by
  that capability. The later caller need not independently possess the
  acquisition viewer's lexical access.
- **AUTH-NO-EXPAND.** No ordinary capability operation can increase its
  authority domain.
- **AUTH-FRAGMENT-BOUND.** Captured authority is bounded by the selectors,
  receiver scope, route contracts and/or implementation identities represented
  by the capability.
- **AUTH-METHOD-SELECTOR-SCOPE.** An exact Method capability acquired from a
  symbolic rest declaration authorizes only its captured exact-selector
  specialization; acceptance of other selectors by the declaration is not an
  authority extension.
- **AUTH-IDENTITY-BEARING.** Hidden authority provenance belongs only to
  identity-bearing capability objects, not transparent structural data.

Binding an unbound capability supplies a receiver; it does not reacquire or
increase authority.

## 5. Exact Method acquisition

Method metadata and exact Method capabilities are separate.

A `MethodDescriptor` may be publicly observable while acquisition of the
corresponding `DynamicMethod` or typed `Method` is denied.

Exact acquisition must prove:

- the descriptor/arm belongs to the represented behavior or authorized
  snapshot;
- the acquisition viewer is permitted to acquire that implementation;
- holder/receiver constraints required by the capability are representable;
- no hidden implementation identity outside the authorized scope is exposed.

A `MethodFamily` carries snapshot authority sufficient to execute its
captured route set through snapshot activation. It may internally retain linked
arms whose implementation declarations were not individually nameable by the
acquisition viewer, because those arms are legitimate runtime candidates for
the public operation contract.

That does **not** make every retained arm individually acquirable.
`MethodFamily.methodFor<A,Sel>` is a separate implementation-authority
acquisition and succeeds only when the extraction viewer is authorized to
acquire that exact arm. Success yields an acquired `DynamicMethod`; typed
`Method<H,Sel,F>` is obtained by the separate checked narrowing operation.
Snapshot activation may therefore execute an internal arm that `methodFor` is
not permitted to expose as an exact executable handle.

- **AUTH-METHOD-DESCRIPTOR-SEPARATE.** Observing MethodDescriptor metadata never
  implies exact implementation authority.
- **AUTH-METHOD-ACQUIRE.** DynamicMethod/Method creation is an authority
  acquisition operation.
- **AUTH-METHOD-FAMILY-INTERNAL.** Snapshot authority may retain hidden linked
  arms needed for frozen route semantics without exporting their exact
  implementation authority.
- **AUTH-METHOD-FAMILY-EXTRACT.** Extracting an exact arm from a MethodFamily
  performs a bounded implementation-authority check and yields DynamicMethod;
  snapshot authority alone is insufficient.
- **AUTH-METHOD-ERROR-REDACTION.** Unauthorized acquisition never reveals
  inaccessible arm identities through a more specific error variant; it uses
  the privacy-safe failure of
  [MethodAcquisitionError](../diagnostic/method-acquisition-errors.md).

## 6. Proxy and attenuation authority

Proxy/attenuation creation may rely on non-public behavior visible to the
creating viewer. The generated capability therefore captures the creator's
authority needed for the hidden target operations represented by its generated
stubs.

- **AUTH-PROXY-CREATOR.** The creating call site's viewer is the source of
  proxy/attenuation target authority.
- **AUTH-PROXY-SURFACE-BOUND.** Proxy authority is bounded by the generated
  stub surface; omitted selectors cannot be recovered through that authority.
- **AUTH-PROXY-NO-UNWRAP.** Possession or reflection of a proxy cannot extract
  its hidden target or creator authority as a reusable permission object.

A generated stub is a new capability entry point. A caller of that stub need
not possess the creator's lexical access to the hidden target operation.

## 7. Proceed and explicit redirect authority

`Proceed` is a continuation for the proxy's hidden original target. It is
therefore permitted to use the creator/stub authority captured for that hidden
target operation.

An explicit redirect to a caller-supplied target is different.

```telos
invocation.forward(to: other)
transformation.forward(to: other, with: args)
```

must **not** spend the proxy creator's hidden-target authority on arbitrary
targets selected by the interceptor/transformer.

The explicit target send uses authority legitimately available for that target
at the forwarding call site, including authority carried by the target if it is
itself a capability. Merely having type `S` is a contract proof, not such an
authority grant.

- **AUTH-PROCEED-HIDDEN-TARGET.** Proceed may use captured creator/stub
  authority only for its hidden original target and retained operation.
- **AUTH-FORWARD-EXPLICIT-TARGET.** `forward(to:)` uses the handler's ordinary
  authority for the explicit target, or authority carried by that target
  capability; it does not inherit hidden-target creator authority.
- **AUTH-NO-CONFUSED-DEPUTY.** Mediation APIs never turn a proxy into a deputy
  that can apply the creator's private authority to an arbitrary third-party
  target.
- **AUTH-FORWARD-TYPED.** A typed explicit forward is accepted only when the
  required target-send authority is proven for that use. A dynamic/reflective
  form, if provided, must expose an explicit checked access boundary.

## 8. Delegation diagnostics

Authority-bearing capabilities may intentionally cross module/package
boundaries. Passing, returning, storing or capturing such a capability is valid
delegation once the capability was legitimately acquired; the recipient
exercises only the immutable bounded authority already carried by the value.

Tooling may diagnose suspicious delegation, especially public returns, exported
storage, serialization attempts or long-lived captures of capabilities
containing non-public authority. A security profile may promote such diagnostics
to build errors as project policy.

Those diagnostics do not participate in language safety or capability
well-formedness. The semantic boundary is controlled acquisition plus immutable,
non-expanding provenance.

- **AUTH-DELEGATION-DIAGNOSTIC.** Escape diagnostics audit explicit capability
  delegation and may be promoted by project/security policy.
- **AUTH-DELEGATION-POSSESSION.** Legitimately delegated possession remains
  sufficient to exercise exactly the capability's captured authority.
- **AUTH-LINT-NOT-SAFETY.** No warning/annotation is required for semantic
  soundness; safety comes from AUTH-ACQUIRE-CHECKED,
  AUTH-PROVENANCE-IMMUTABLE and AUTH-NO-EXPAND.
- **AUTH-DIAGNOSTIC-NO-SEMANTICS.** Enabling or disabling delegation diagnostics
  never changes program dispatch, subtype or authority semantics.

## Invariants

| ID | Statement |
|---|---|
| AUTH-CONTRACT-NOT-AUTHORITY | structural contracts/descriptors do not grant execution authority |
| AUTH-BARE-NO-DELEGATION | bare protocol subsumption does not export non-public authority |
| AUTH-OPERATION-NOT-IMPLEMENTATION | virtual invocation does not imply exact implementation acquisition |
| AUTH-ACQUIRE-CHECKED | authority-bearing capabilities are checked when acquired |
| AUTH-PROVENANCE-IMMUTABLE | captured authority provenance never mutates |
| AUTH-POSSESSION | legitimate possession suffices within the captured authority bound |
| AUTH-NO-EXPAND | capability operations cannot widen authority |
| AUTH-METHOD-DESCRIPTOR-SEPARATE | method observation and method execution are separate |
| AUTH-PROCEED-HIDDEN-TARGET | continuation authority applies to the hidden original target |
| AUTH-FORWARD-EXPLICIT-TARGET | explicit redirect does not borrow hidden-target authority |
| AUTH-NO-CONFUSED-DEPUTY | mediation cannot spend creator authority on arbitrary targets |
| AUTH-REFLECTION-NO-TOKEN | reflection cannot extract authority provenance |
| AUTH-DELEGATION-POSSESSION | legitimate delegation preserves bounded capability authority |
| AUTH-LINT-NOT-SAFETY | delegation diagnostics are policy, not the semantic safety boundary |
| AUTH-DIAGNOSTIC-NO-SEMANTICS | diagnostic policy never changes authority semantics |
