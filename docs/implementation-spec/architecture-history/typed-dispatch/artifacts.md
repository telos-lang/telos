# Typed-dispatch artifact architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative typed-dispatch architecture for Telos NEXT**, established 2026-11-16.

This document specifies how typed-dispatch semantic products cross the portable
`.telosc` boundary. It does not define container tags, section schemas,
bytecode encodings or hashing algorithms; those remain owned by
`docs/spec/compiler/telosc.md`.

Related owners:

- `../../compiler/telosc.md`
- `../../lang/dispatch/README.md`
- `../../lang/dispatch/route-sets.md`
- `../../lang/dispatch/typed-dispatch.md`
- `../../lang/dispatch/worlds.md`
- `semantic-kernel.md`
- `behavior-kernel.md`
- `worlds-authority.md`

## 1. Portable artifacts transport semantics, not process state

A portable artifact carries stable semantic identities, artifact-local graph
references, admitted compiler products and portable executable recipes.

It does not serialize a live VM or a current DispatchWorld.

The architectural boundary is:

```text
producer process
  canonical semantic/declaration products
        ↓ portable projection
.telosc
        ↓ bounded decode + relocation + compatibility validation
receiver process
  fresh canonical semantic identities
        ↓
  fresh runtime/world/index materialization
```

- **ARCH-ART-SEMANTIC-NOT-SNAPSHOT.** Portable typed-dispatch data is semantic
  declaration/proof/executable data, not a raw heap, dispatch-table or world
  snapshot.
- **ARCH-ART-FRESH-PROCESS-STATE.** Runtime stores, object IDs, caches and
  worlds are reconstructed fresh in the receiving process.
- **ARCH-ART-NO-SOURCE-FALLBACK.** Artifact validation/materialization never
  repairs missing semantic authority by rediscovering or reanalyzing provider
  source.

## 2. Portable versus process-local identity

Portable typed-dispatch references may use:

```text
stable package/module/declaration/callable identity
stable selector encoding
stable generated semantic recipe where the owner permits it
portable semantic fingerprints under their owning ABI
artifact-local graph/reference ordinals
```

They must not use the raw numeric values of:

```text
TypeId / TypeStoreId / arena slot
StaticValueRef / StaticValueStoreId
ClassId / ObjRef / heap address
DispatchWorldId / world pointer
runtime Method object identity
route-head/decision-tree pointer
inline-cache entry/index
authority token/provenance object
MetadataPoolId
session-local identity without its portable stable owner
```

- **ARCH-ART-PORTABLE-IDENTITY.** Every cross-process identity is stable by
  specification or qualified artifact-local data that is relocated.
- **ARCH-ART-NO-RAW-RUNTIME-ID.** Raw process-local semantic/runtime IDs never
  become durable identity merely because they are compact.
- **ARCH-ART-AUTHORITY-NONPORTABLE.** Live capability authority/provenance is
  never serialized as a reusable permission token.

## 3. Artifact-local references

Portable graphs should use deterministic artifact-local coordinates for
internal sharing and cycles.

Conceptually:

```text
ArtifactTypeRef
ArtifactStaticRef
ArtifactDeclarationRef
ArtifactCallableRef
ArtifactArmRef
ArtifactCallSiteRef
```

The exact concrete types/tables belong to `.telosc`.

An artifact-local ordinal has meaning only within its owning section/artifact
schema and is always relocated before normal runtime semantic use.

- **ARCH-ART-LOCAL-REF-SCOPED.** Artifact-local numeric references are qualified
  by the graph/section that owns their interpretation.
- **ARCH-ART-LOCAL-REF-NOT-TYPEID.** An artifact type ordinal is never directly
  installed as a runtime `TypeId`.
- **ARCH-ART-DETERMINISTIC-COORDINATES.** Portable coordinate assignment must be
  independent of hash-map iteration and producer-process allocation order where
  the owning artifact schema requires deterministic publication.

## 4. Type graph relocation

Portable type graphs are decoded and relocated through the canonical semantic
kernel.

```text
portable type node/ref
    ↓ validate tag/edge/binder/kind structure
    ↓ resolve stable declaration owners
    ↓ recursively relocate dependencies
    ↓ canonical formation / interning
    ↓ receiving-process semantic type identity
```

The loader does not invent a parallel "artifact subtype system".

Normalization/canonicalization rules that are semantic are applied by the same
authorities as source-built types, subject to the artifact owner's guarantee
that completed products are source-independent.

- **ARCH-ART-TYPE-RELOCATE-CANONICAL.** Portable type construction enters the
  canonical receiving-process type formation authority.
- **ARCH-ART-TYPE-NO-PARSEBACK.** Type relocation never depends on display
  strings or source syntax.
- **ARCH-ART-TYPE-CROSS-SECTION-CHECKED.** Declaration/signature/binder
  references are validated against the relocated semantic products before
  publication.

## 5. Persist declared behavior, not process route heads

The durable behavioral layer is declaration/generated-arm semantics and the
accepted compiler products that prove/admit those contributions.

Portable records may retain the semantic equivalents of:

```text
stable holder/origin
stable callable/declaration identity
dispatch side / exact or symbolic-rest route
generic binder/signature
parameter/result type graph references
access/attributes/finality/const metadata
conditional/admission evidence where portable
implementation/prototype/native anchor recipe
generated-arm/source-map provenance where required
```

A symbolic rest declaration is persisted once.

A route head, PIC, decision tree, selected-arm cache verdict or machine
trampoline address is derived process state and is not portable semantic
identity.

- **ARCH-ART-DECLARED-BEHAVIOR.** Portable behavior records identify logical
  declarations/generated arms and their admitted contracts.
- **ARCH-ART-REST-ONCE.** Symbolic rest-capable declarations are encoded as
  declarations, not expanded exact-selector sets.
- **ARCH-ART-NO-ROUTE-HEAD.** Process route heads/decision trees/caches are not
  authoritative artifact data.
- **ARCH-ART-LOGICAL-GENERATED-ARMS.** Generated behavior persists logical arm
  semantics/recipes rather than physical trampoline identity.

## 6. Effective behavior is receiver/world materialization

An artifact may carry completed canonical semantic products and fingerprints
needed for source-independent loading, but the receiving runtime still creates
its own behavior-world representation.

The materialization sequence is conceptually:

```text
relocated declarations + completed admission products
+ loaded dependency behavior
+ generated semantic recipes
        ↓
validate cross-section/dependency/ABI compatibility
        ↓
construct receiving effective behavior representation
        ↓
verify/consume transported admission/coherence authority
        ↓
candidate DispatchWorld
        ↓
persistent-proof compatibility
        ↓
atomic publication
```

"Verify/consume" does not require source reanalysis. If the artifact schema
carries a completed canonical admission product, the loader may validate and
materialize it directly. If receiving-environment composition requires a
link-time semantic check, that check uses canonical semantic authority rather
than source fallback.

- **ARCH-ART-EFFECTIVE-RECONSTRUCTED.** Process-local effective tables/world
  indexes are materialized fresh from relocated completed products and loaded
  dependencies.
- **ARCH-ART-COMPLETED-PRODUCTS-RESPECTED.** Source-independent canonical
  products carried by `.telosc` are not discarded merely to repeat source
  compilation.
- **ARCH-ART-PUBLISH-AFTER-VALIDATE.** No artifact-provided behavior becomes
  current executable state before all required relocation, compatibility and
  world-publication checks succeed.

## 7. Route admission authority

Executable route sets must enter the receiver with evidence that their
coherence/coverage/monotonicity/testability obligations are satisfied.

A conforming artifact strategy can:

```text
transport canonical admission products/certificates
and validate them against relocated identities
```

or, where the artifact owner permits receiver-side source-independent validation,

```text
re-run the canonical source-independent relation/admission operation
over the relocated semantic products
```

It must never accept an executable route set solely because the producer file
claims "trusted compiler".

- **ARCH-ART-ROUTE-ADMISSION-AUTHORITY.** Executable route sets have validated
  route-admission authority in the receiver before world publication.
- **ARCH-ART-NO-TRUSTED-BYPASS.** Producer provenance alone does not bypass
  structural/bounds/ABI/admission validation.
- **ARCH-ART-ADMISSION-NO-SOURCE.** Any receiver-side route validation uses
  transported semantic products, never provider source recovery.

## 8. Call-site contract persistence

Portable executable code that needs typed-dispatch call-site facts must retain
the semantic equivalent of the accepted caller contract:

```text
exact selector Sel
fixed route generics G when statically fixed
caller argument pack A
caller expected/static result R
proven-versus-checked operation class
stable proof/dependency reference needed to justify proven execution
```

The exact wire representation belongs to `.telosc` and may be shared/deduped.

A rest-backed send persists the incoming exact selector, never a rest
pseudo-selector.

A checked Dynamic site does not serialize a fabricated static generic
instantiation; runtime inference remains a checked-boundary operation unless an
already-fixed operation is being represented.

- **ARCH-ART-SITE-CALLER-CONTRACT.** Portable executable sites retain caller
  contract facts needed by execution.
- **ARCH-ART-SITE-EXACT-SELECTOR.** Rest-backed call sites persist the exact
  incoming selector.
- **ARCH-ART-SITE-NO-FORGED-G.** Artifact publication does not invent fixed `G`
  for an operation whose owning semantics leave `G` to checked runtime
  inference.
- **ARCH-ART-SITE-NO-ARM-REWRITE.** Caller `A/R` are not replaced by a selected
  arm's declaration pack/result.

## 9. Persistent proof dependency records

If an executable optimization or typed capability can outlive the world/query
that established a fact, the artifact must preserve enough stable dependency
information to validate that fact in the receiving environment.

Examples include dependencies on:

```text
callable/route contract
surface coverage
result monotonicity
conditional implementation evidence
selected static callable/witness identity
generated mapping recipe
exported surface proof dependency, including destination visibility policy
exact Method acquisition scope when represented by executable compiled code
native semantic kernel identity
```

Process-local proof object pointers are not portable. The artifact uses stable
owners, semantic fingerprints, completed query products or other portable
evidence owned by its schemas.

- **ARCH-ART-PROOF-DEPS-PORTABLE.** Persistent proof dependencies cross the
  artifact boundary only through stable/relocatable semantic references.
- **ARCH-ART-PROOF-DEPS-VALIDATED.** Loaded proof-dependent code/capabilities
  are published only after dependency identities/fingerprints/products match.
- **ARCH-ART-PROOF-POINTER-NONPORTABLE.** In-memory proof/cache object identity
  is never treated as artifact authority.

## 10. Conditional behavior

Conditional route/impl contributions may be persisted only if all semantic
inputs required to decide their applicability are portable or can be
reconstructed from loaded canonical dependencies.

The artifact may retain a canonical conditional proof/guard recipe or a
stable reference to a completed semantic product.

It must not serialize an arbitrary live closure, viewer capability token or
world pointer as the guard.

- **ARCH-ART-CONDITIONAL-PORTABLE.** Portable conditional behavior uses
  stable/relocatable semantic guard/evidence products.
- **ARCH-ART-CONDITIONAL-NO-LIVE-CLOSURE.** Live runtime capability state is not
  serialized as conditional semantic evidence.

## 11. Generated behavior

Generated runtime proxy *instances* are not portable heap state.

Portable code may persist the stable/canonical synthesis recipe needed to form
a generated semantic type or may recreate that recipe when the source
operation executes.

The recipe must follow the accepted generated-type identity rules and never
embed target/interceptor allocation identity, authority provenance or current
world ID.

- **ARCH-ART-GENERATED-RECIPE.** Portable generated-type references are semantic
  synthesis recipes/stable identities, not generated class object pointers.
- **ARCH-ART-GENERATED-NO-CAPTURES.** Target, interceptor, continuation and
  authority captures are runtime state and are not artifact type identity.
- **ARCH-ART-GENERATED-ABI.** Changes to generated-stub semantics that affect
  recipe identity or executable behavior require the owning artifact/semantic
  ABI discriminator.

## 12. Reflection metadata

Artifacts may transport canonical reflection metadata required by the declared
RuntimePublic/metadata capability.

They do not transport:

```text
live TypeDescriptor wrapper allocation
SurfaceDescriptor object from a producer world
MethodTable object
DynamicMethod/Method capability
ReflectionCapability/authority token
```

The receiving process projects/materializes those values from relocated
semantic/world state.

- **ARCH-ART-REFLECTION-PROJECTED.** Portable metadata feeds receiving-process
  reflection projection; it does not preserve producer wrapper identity.
- **ARCH-ART-NO-METHOD-CAPABILITY.** Executable Method authority is acquired in
  the receiving runtime rather than deserialized as a permission-bearing
  object.

## 13. Native and intrinsic anchors

Portable executable references to native/intrinsic behavior resolve through
stable catalog/semantic identities owned by `.telosc` and the corresponding
language/runtime specifications.

A digest/fingerprint mismatch is incompatibility, not permission to bind a
"similar" native by name.

Private VM control state such as bilateral decline markers and live probe IDs
is never serialized.

- **ARCH-ART-NATIVE-STABLE-ANCHOR.** Native/intrinsic executable binding uses
  stable catalog identity and ABI compatibility.
- **ARCH-ART-NATIVE-NO-NAME-GUESS.** Loader fallback by display/source name is
  forbidden.
- **ARCH-ART-CONTROL-NONPORTABLE.** Live VM control outcomes/tokens are never
  artifact values.

## 14. Load transaction

Typed-dispatch artifact loading is part of the broader `.telosc` load
transaction.

The architecture requires this ordering:

```text
bounded container/section decode
    ↓
integrity + ABI/schema/native-catalog checks
    ↓
stable owner/dependency resolution
    ↓
type/static/callable graph relocation
    ↓
cross-section semantic validation
    ↓
portable executable/static product validation
    ↓
effective runtime behavior/candidate-world materialization
    ↓
persistent-proof/world compatibility validation
    ↓
atomic publication
```

Failure at any stage must leave previously published runtime state usable.

- **ARCH-ART-LOAD-FAIL-CLOSED.** Unknown/invalid/mismatched semantic references
  fail loading rather than approximate or source-fallback.
- **ARCH-ART-LOAD-NO-PARTIAL-WORLD.** Failed artifact loading cannot publish a
  partial behavior world.
- **ARCH-ART-LOAD-BOUNDED.** Decode/relocation obeys deterministic resource
  bounds owned by the artifact/semantic specifications before untrusted
  counts/depths can cause unbounded construction.

## 15. Cache rebuilding

Every receiving VM starts with fresh process caches unless a focused artifact
schema explicitly defines a portable semantic cache product.

Ordinary dispatch inline caches, TypeId-pair relation caches, descriptor
wrapper caches, decision trees and generated machine trampolines are rebuilt
locally.

The reconstructed result must be semantically equivalent regardless of cache
warmth.

- **ARCH-ART-CACHE-COLD-OK.** A cold receiver cache state is semantically
  complete.
- **ARCH-ART-CACHE-NONAUTHORITY.** No serialized cache shortcut may replace
  canonical validation/proof authority unless the artifact owner explicitly
  specifies it as a validated portable semantic product.

## 16. Package and linked-generation authority

Package artifacts own their declared contributions and dependency-qualified
evidence. An effective route that depends on contributions from other
packages is valid only for the linked semantic generation establishing
those facts. A package-local record cannot assert globally closed behavior
where additional contributions are permitted.

- **ARCH-ART-COMPOSITION-SCOPE.** Evidence is not promoted from package-local
  to linked-generation authority without validating its dependency basis.

Query-image non-authority, negative route dependencies, layered fingerprints
and edit invalidation are owned by
[incremental-dependencies.md](incremental-dependencies.md), not repeated here.
See the [current implementation map](../../../spec/arch/typed-dispatch/implementation-map.md) for source evidence
and certification limits.

## 17. Certification requirements

This slice is complete only when tests establish at least:

1. artifact round-trip reconstructs semantically equivalent type/selector/
   callable identities while all raw producer TypeIds/world IDs differ;
2. generated portable numbering is deterministic across different producer
   hash-map/intern allocation orders;
3. symbolic rest declarations survive as one declaration and rest-backed send
   sites retain their exact selector;
4. executable multi-arm routes cannot be published from malformed/unadmitted
   portable products;
5. caller `Sel/G/A/R` contracts round-trip without arm-contract rewriting;
6. checked generic sites do not gain fabricated fixed `G`;
7. Method/descriptor/world/authority runtime objects are not accepted as
   portable identity;
8. stale persistent proof dependencies reject/rebuild/deopt before execution;
9. native catalog/semantic-kernel mismatch fails closed rather than name-bound
   fallback;
10. generated type recipe round-trip excludes target/interceptor/authority/world
    captures;
11. failed relocation/cross-section/world validation preserves the previously
    published runtime world;
12. loading a valid source-free artifact requires no provider source discovery
    or semantic reconstruction from raw syntax;
13. cold versus warmed receiving-process caches produce identical dispatch and
    reflection results;
14. package-local evidence is not reused as final linked coherence when its
    contribution universe changes.
