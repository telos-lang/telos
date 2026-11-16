# Reflection, callable capabilities and artifacts

## Reflection

- **IMPL-TD-REFL-PROJECTION.** `MethodDescriptor`, `MethodTable`,
  `SurfaceDescriptor`, `DynamicRoute` and `TypeDescriptor` are projections of
  semantic state and the captured world. `primitive/route_reflection.rs` must
  obtain route answers from `route_kernel.rs` (same selection as dispatch) and
  type answers from the shared relation. No descriptor is parsed back into a
  semantic type.
  *Owners:* ARCH-REFLECTION-PROJECTION, ARCH-DYNAMIC-ROUTE-SHARED-KERNEL,
  ARCH-DESCRIPTOR-NO-PARSEBACK, ARCH-VERIFY-REFLECTION-NO-SECOND-ALGORITHM.
- **IMPL-TD-REFL-LOGICAL-ARMS.** Reflection lists logical arms. Generated types
  report one logical arm per surface arm with generated provenance; physical
  trampolines (`MethodKind::ProxyStub` objects) never appear in `methods`,
  `effectiveMethods`, `methodFor` or `MethodTable`.
  *Owners:* DSP-GENERATED-ARMS, ARCH-REFLECT-LOGICAL-ARMS,
  ARCH-TRAMPOLINE-NONIDENTITY.
- **IMPL-TD-REFL-NO-UNWRAP.** No reflection API returns a generated value's
  target, handler, continuation capture or creator authority.
  *Owners:* DSP-CAPABILITY-NO-UNWRAP, ARCH-GENERATED-REFL-NO-UNWRAP.
- **IMPL-TD-REFL-AUTH.** Viewer-sensitive projections (non-public entries) are
  filtered by the authority of the current operation; reflection caches are
  keyed by viewer and never act as permission.
  *Owners:* ARCH-AUTH-CACHE-NONCAPABILITY, ARCH-REFL-CACHE-PROJECTION-SAFE.
- **IMPL-TD-REFL-VIEWS.** Descriptor packs may be arena or stack views and are
  materialized on demand; the hot send path never allocates a descriptor.
  *Owners:* ARCH-REIFY-NO-MANDATORY-OBJECT, ARCH-REFL-MATERIALIZE-ON-DEMAND,
  ARCH-EXEC-HOT-NO-DESCRIPTOR.

## Callable capabilities

- **IMPL-TD-REFL-METHOD-EXACT.** `Method<H,Sel,F>.invokeOn` and `BoundMethod`
  activate exactly the acquired arm: the receiver is checked against the holder
  `H` (a generated proxy never satisfies a nominal holder), no re-dispatch.
  *Owners:* typed-callables.md, ARCH-CALLABLE-EXACT-NO-REDISPATCH.
- **IMPL-TD-REFL-FAMILIES.** `Family`/`BoundMethodFamily` are live operation
  capabilities (each call is a live send in a fresh world lease);
  `MethodFamily` snapshot semantics freeze the route set at acquisition per
  `worlds.md` and retain that world.
  *Owners:* ARCH-CALLABLE-LIVE-SEND, ARCH-CALLABLE-SNAPSHOT-ROUTES-FROZEN,
  ARCH-WORLD-SNAPSHOT-INVENTORY, ARCH-VERIFY-CAPABILITY-LIFETIME.
- **IMPL-TD-REFL-ACQUIRE.** `Behavior.acquire`, `MethodFamily.methodFor` and
  `DynamicMethod.typed` follow the staged meaning (observation, resolution,
  exact-arm acquisition, typed narrowing). Acquisition checks implementation
  authority once; `typed<H,Sel,F>()` narrows the same capability and never
  widens authority. `typed` succeeds only when `F` is equivalent to the
  captured arm signature and `H` is within the arm's receiver domain; a merely
  wider `F` is a `TypeError`.
  *Owners:* DSP-METHODFOR-STAGED, MTH-DYNAMIC-TYPED-EXACT,
  MTH-DYNAMIC-TYPED-RECEIVER, MTH-DYNAMIC-TYPED-SAME-AUTHORITY, ARCH-AUTH-ACQUIRE-ONCE,
  ARCH-VERIFY-TYPED-NARROW-SAME-CAPABILITY.
- **IMPL-TD-REFL-DYNAMIC-INVOKE.** `DynamicMethod.invoke(_:on:)` and
  `DynamicFamily` activation are checked boundaries from the catalogue: entry
  check of receiver against holder and arguments against the arm, result check
  against `R`.

## Artifacts

- **IMPL-TD-ART-TYPE-PARAM-IDENTITY.** A type-parameter reference is encoded as
  `(owner declaration identity, index)` in export, relocation and fingerprints.
  Loading from source and loading source-free produce identical runtime
  witnesses and identical generated-type recipes.
  *Owners:* ARCH-ART-PORTABLE-IDENTITY, ARCH-ART-TYPE-RELOCATE-CANONICAL,
  ARCH-REIFY-EXACT-GENERICS.
  *Done when:* the source/source-free parity test over a generic intercepted
  surface passes (ARCH-VERIFY-ARTIFACT-SEMANTIC-PARITY).
- **IMPL-TD-ART-SURFACE.** Surface rows, `CallKey`/arm evidence, `MapPack` and
  type-map recipes are portable type forms: exported by
  `telos-semantic/src/metadata/export.rs`, imported by `artifact/type_import.rs`
  through canonical formation. Remove any export-side rejection of
  `TypeData::Surface`.
- **IMPL-TD-ART-SITE.** Persist the call-site record (exact selector, caller
  contract, proof kind, fixed `G`). Loading validates it against the
  reconstructed world; a site record is never rewritten to another arm.
  *Owners:* ARCH-ART-SITE-CALLER-CONTRACT, ARCH-ART-SITE-EXACT-SELECTOR,
  ARCH-ART-SITE-NO-FORGED-G, ARCH-ART-SITE-NO-ARM-REWRITE.
- **IMPL-TD-ART-DECLARED-ONLY.** Persist declared behavior and generated-type
  recipes; never route heads, inline-cache verdicts, generated class objects or
  authority tokens. Effective behavior is rebuilt and admitted on load inside
  one load transaction that publishes atomically or fails without a partial
  world.
  *Owners:* ARCH-ART-NO-ROUTE-HEAD, ARCH-ART-GENERATED-RECIPE,
  ARCH-ART-GENERATED-NO-CAPTURES, ARCH-ART-AUTHORITY-NONPORTABLE,
  ARCH-ART-LOAD-NO-PARTIAL-WORLD.
- **IMPL-TD-ART-NATIVE-ANCHOR.** Native/intrinsic dispatch members
  (`send`, `methodFor`, `Proxy`, `Capability`, `Invocation`, `Proceed`,
  `Transformation`, `Message`) bind by stable anchor identity, never by name
  guessing.
  *Owners:* ARCH-ART-NATIVE-STABLE-ANCHOR, ARCH-ART-NATIVE-NO-NAME-GUESS.
