# Rekey metadata ownership and artifact placement

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


**Status:** implementation correspondence design; no production metadata path exists yet.  
**Scope:** result-only `Rekey<Arm,T>` for typed transforming proxies.  
**Companion notes:** [runtime-rekey-correspondence.md](runtime-rekey-correspondence.md), [production-caller-result-correspondence.md](production-caller-result-correspondence.md).

This note answers a narrower implementation question:

> Where should the compiler-certified result-map derivation and pre-lowered
> mapped-result recipe live, and how should that evidence survive executable
> artifact loading without serializing semantic surface rows or world-local VM
> objects?

The answer is **not** ordinary route-arm metadata. The evidence belongs to the
proxy/transform construction relationship and should be transported through a
dedicated executable semantic product.

## 1. Current ownership boundaries

The audited implementation already separates several semantic products.

### 1.1 Route-arm lowering is declaration-arm metadata

`ModuleLoweringSemantics.route_arms` maps a declared callable arm to
`RouteArmLoweringSpec`:

```rust
pub struct RouteArmLoweringSpec {
    pub rank: u16,
    pub arm_count: u16,
    pub slots: Box<[(u16, Box<[DeclarationId]>)]>,
    pub expected: Arc<[RouteExpectedSlotLoweringSpec]>,
}
```

This product answers:

- where one declared arm ranks in its route;
- which discriminating runtime slots admit it;
- what certified diagnostic lattice accompanies route selection.

It does **not** describe a relationship between two protocol surfaces. A
`MapResults` witness is therefore not naturally owned by
`RouteArmLoweringSpec`.

Putting the Rekey recipe there would create the wrong multiplicity:

```text
declared source Arm
    × every possible target result transform / target protocol
```

and would conflate ordinary source-route identity with one particular proxy
construction.

### 1.2 Runtime method objects have no proxy payload today

`MethodKind::ProxyStub` exists, but it is only a tag:

```rust
pub enum MethodKind {
    ...
    RouteHead,
    ProxyStub,
}
```

`MethodObject` has a route payload for typed routes:

```rust
pub route: Option<Box<MethodRoute>>
```

but no proxy-specific field.

Therefore the present object model can identify a method as a proxy stub but
cannot tell that stub:

- which proxy synthesis relationship it belongs to;
- which source/target surface relation it represents;
- whether it is ordinary or transforming;
- which mapped-result recipe corresponds to a selected source Arm;
- which exact handler conformance witness should be invoked.

That missing payload/side-table reference is part of the production gap.

### 1.3 The executable semantic pool is the existing durable side-table pattern

`ExecutableSemanticPool` already owns runtime-only projections of compiler
proof products, including:

- call-environment recipes;
- exact runtime value-type recipes;
- reified type-test specs;
- source semantic trait invocations;
- `ExecutableTraitInvocationSpec`, the VM projection of a proven trait
  invocation.

The pool is the natural home for an immutable proxy-construction semantic
product. Generated proxy classes/stubs can reference one pool entry rather than
copying semantic evidence into every method object.

### 1.4 Trait invocation already demonstrates proof-product projection

`ExecutableTraitInvocationSpec` is a particularly useful precedent.

The source semantic product retains full checker proof state for artifact
capture. The executable projection retains only what the VM needs:

```text
selected executable target
requirement identity / slots
type bindings
call-environment recipe
```

This is the right architecture for Transformer handler selection as well:
checker search/proof should happen before execution; the VM should receive an
exact executable witness rather than dynamically rediscovering the
`Transformer<S,T>` implementation by selector.

The new proxy product can therefore **reference or embed an executable
trait-invocation projection** for the handler requirement rather than invent a
second generic conformance runtime.

## 2. Surface rows are not ordinary runtime type recipes

Semantic mapped protocols are represented in the checker by
`SurfaceRowData`, but durable type metadata explicitly rejects scoped surface
forms:

```text
ScopedTypeData::Surface
ScopedTypeData::SurfaceRow
ScopedTypeData::RecursiveSurface
ScopedTypeData::SurfaceSelf
    -> MetadataExportError::QueryOnlyTypeProjection
```

Likewise the portable `TypeNode` graph used by ordinary
`RuntimeTypeRecipe` does not contain a semantic `SurfaceRowData` node.

Therefore this design is invalid:

```text
ResultMapRekeySpec {
    source_surface: RuntimeTypeRecipe,   // raw SurfaceRowData
    target_surface: RuntimeTypeRecipe,   // raw SurfaceRowData
}
```

The mapped-result type recipe **is** exportable. The structural surface
relationship requires a different identity/transport.

## 3. Runtime structural-surface precedent

The runtime already has a separate certified structural representation for
membership:

```rust
SurfaceTestSpec
SurfaceRowSpec
SurfaceEntrySpec
SurfaceArmSpec
SurfaceTypeTerm
```

This is evidence that structural surfaces do not need to masquerade as
ordinary runtime type nodes.

However, the audited executable artifact semantic pool does not currently
serialize `SurfaceTestSpec` / `SurfaceRowSpec` as a reusable general
surface identity. It is therefore a **representation precedent**, not a
drop-in durable identity for Rekey.

For result-only Rekey the VM does not need to reconstruct or scan the entire
target surface at all. The compiler can certify the source/target mapping
relationship once and transport only the stable synthesis identity plus the
mapped-result recipe needed by execution.

## 4. Recommended semantic product

Introduce a dedicated semantic lowering product conceptually equivalent to:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProxySynthesisMode {
    Intercept,
    Transform(ResultMapRekeyLoweringSpec),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResultMapRekeyLoweringSpec {
    /// Stable identity/fingerprint of the source exposed protocol shape.
    pub source_surface_key: ProxySurfaceKey,

    /// Stable identity/fingerprint of the generated target protocol shape.
    pub target_surface_key: ProxySurfaceKey,

    /// Handler generic parameter that denotes the selected source Arm.
    pub arm_parameter: StableTypeParameterRef,

    /// Pre-lowered target Arm result. Semantic MapResults has already applied
    /// and normalized F; this recipe may contain Arm::Result.
    pub mapped_result: RuntimeTypeRecipe,

    /// Closed enum for proof provenance, initially result mapping only.
    pub derivation: RekeyDerivationKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RekeyDerivationKind {
    MapResults,
}

#[derive(Clone, Debug)]
pub struct ProxyConstructionLoweringSpec {
    pub mode: ProxySynthesisMode,

    /// Exact executable Interceptor/Transformer requirement selection.
    pub handler_invocation: ExecutableTraitInvocationSpec,

    /// Creator/viewer authority that owns target sends made by the proxy.
    pub viewer: ModuleId,

    /// Any additional stable synthesis inputs required by generated proxy type
    /// identity/caching.
    pub synthesis_key: ProxySynthesisKey,
}
```

Names are illustrative. The ownership split is the important part.

### 4.1 Why this belongs to proxy construction

The same source route can participate in:

- no proxy;
- ordinary interception;
- `MapResults<Box>`;
- `MapResults<Future>`;
- another target protocol with a different transform.

The Rekey derivation exists only because a particular
`Proxy.transforming<T,U,X>` construction relates `T::Surface` to `U`.
That relationship is construction/synthesis metadata.

### 4.2 Why the handler witness belongs here

The ratified design requires the handler to be selected as an exact
`Interceptor<S>` or `Transformer<S,T>` conformance, not rediscovered by a
Dynamic `around` send.

The proxy construction is where:

- target/source surface;
- target mapped surface;
- handler value;
- exact conformance proof;
- viewer authority

all coexist.

That is the natural point to lower the exact handler witness.

## 5. Surface identity: stable synthesis key, not world-local handle

The durable record must not serialize:

```text
ClassId
ObjRef
RuntimeCallKey
RuntimeOverlayTypeId
current dispatch-world version
```

Those are world/process-local runtime identities.

A portable `ProxySurfaceKey` should instead be derived from the same stable
inputs used for generated proxy type synthesis. Depending on the final proxy
implementation, this can be:

1. a stable structural surface fingerprint computed by the semantic
   projection/synthesis layer; or
2. an index into a dedicated portable proxy-surface table whose entries use a
   structural representation analogous to `SurfaceRowSpec`.

For the first result-only implementation, option 1 is sufficient if execution
never needs to enumerate the surface. The VM needs:

- a runtime source surface handle for membership / Invocation indexing;
- a runtime target generated surface/type handle for the returned proxy;
- proof that the two handles instantiate the stable synthesis relationship.

Those runtime handles should be **constructed during proxy synthesis from the
portable spec**, not serialized directly.

## 6. Mapped result recipe is ordinary portable recipe data

Unlike surface rows, the mapped result fits the existing recipe machinery.

The portable executable schema already has:

```rust
PortableRuntimeTypeRecipeV1::{
    Closed { ty },
    Template { ty },
}
```

and artifact materialization already converts it to:

```rust
RuntimeTypeRecipe::{
    Closed(...),
    Template(...),
}
```

through `runtime_type_recipe`.

The semantic canonicalizer also already knows how to remap every embedded type
recipe ID through `remap_runtime_type_recipe`.

Therefore a new portable Rekey record should use:

```rust
mapped_result: PortableRuntimeTypeRecipeV1
```

rather than inventing another type-expression encoding.

That gives the mapped-result recipe the same relocation/canonicalization
semantics as:

- data construction exact types;
- anonymous product exact types;
- reified type-test targets;
- exact retained runtime value types;
- trait invocation type bindings.

## 7. Portable artifact shape

A plausible portable addition is:

```rust
record!(PortableResultMapRekeyV1 {
    source_surface_key: PortableProxySurfaceKeyV1,
    target_surface_key: PortableProxySurfaceKeyV1,
    arm_parameter: PortableTypeParameterRefV1,
    mapped_result: PortableRuntimeTypeRecipeV1,
});

tagged!(PortableProxySynthesisModeV1 {
    0 => Intercept,
    1 => Transform { rekey: PortableResultMapRekeyV1 },
});

record!(PortableProxyConstructionV1 {
    mode: PortableProxySynthesisModeV1,
    handler_invocation: PortableTraitInvocationId,
    viewer: StableModuleRef,
    synthesis_key: PortableProxySynthesisKeyV1,
});
```

and:

```rust
record!(PortableSemanticPoolV1 {
    ...
    proxy_constructions: Vec<PortableProxyConstructionV1>,
    ...
});
```

The exact ID strategy should follow the existing semantic-pool conventions.
If the handler witness is embedded instead of indexed, it should still reuse
the same portable trait-invocation shape.

## 8. Artifact schema versioning is mandatory

`PortableSemanticPoolV1` has explicit compatibility structs for older
executable schemas, including:

- pre-exact-value-types;
- pre-reified;
- pre-existential layouts.

Adding `proxy_constructions` changes the semantic-pool wire layout.

Therefore implementation must:

1. increment the executable artifact schema;
2. add a pre-proxy-construction compatibility record for older schemas;
3. initialize `proxy_constructions = Vec::new()` when loading older
   artifacts;
4. reject down-conversion to an older schema when the new vector is nonempty;
5. include the new field in semantic-pool validation/canonicalization;
6. include every embedded `PortableRuntimeTypeRecipeV1` in type-recipe ID
   remapping.

Skipping the schema migration would make source-free artifact loading silently
lose Rekey authority.

## 9. Executable pool shape

At runtime the semantic pool should contain a projection such as:

```rust
pub struct ExecutableResultMapRekeySpec {
    pub source_surface_key: ProxySurfaceKey,
    pub target_surface_key: ProxySurfaceKey,
    pub arm_parameter: StableTypeParameterRef,
    pub mapped_result: RuntimeTypeRecipe,
}

pub struct ExecutableProxyConstructionSpec {
    pub mode: ExecutableProxySynthesisMode,
    pub handler_invocation: ExecutableTraitInvocationSpec,
    pub viewer: ModuleId,
    pub synthesis_key: ProxySynthesisKey,
}
```

and:

```rust
ExecutableSemanticPool {
    ...
    proxy_constructions: Vec<Arc<ExecutableProxyConstructionSpec>>,
}
```

The runtime product contains no checker search state.

## 10. How generated stubs should refer to the product

Do not copy the entire product into every `MethodObject`.

Two viable layouts are:

### A. proxy-stub side-table index

Extend proxy methods with a small index:

```rust
MethodKind::ProxyStub(ProxyStubSpecId)
```

where `ProxyStubSpecId` resolves to generated-class/proxy semantic state.

This is the cleanest if `MethodKind` is allowed to stop being `Copy` only
if needed; an integer ID remains Copy.

### B. generated-class-owned proxy descriptor

Keep `MethodKind::ProxyStub` as a tag and attach one immutable proxy
descriptor to the generated class. The stub discovers the descriptor from its
holder.

This can be attractive because all stubs of one synthesized proxy type share:

- requested exposed surface;
- synthesis mode;
- viewer authority;
- Rekey derivation.

Per-instance target and handler values still live on the proxy instance.

The architecture should prefer **B** if generated class/type identity is
already the cache key owner. Prefer **A** if runtime method dispatch needs a
direct constant-time reference and class payload extension would be more
invasive.

What must not happen is per-call rediscovery of the semantic relationship.

## 11. Per-class versus per-instance state

The split should be:

### Shared generated-class/synthesis state

```text
exact exposed protocol shape
ordinary vs transform mode
source/target stable surface keys
mapped-result recipe
exact handler requirement identity
stub family shape
viewer/synthesis authority identity
```

### Per-proxy-instance state

```text
wrapped target Value
handler/transformer Value
creator runtime authority values as required
```

Target allocation identity must not enter the generated type cache key.

This matches the ratified generated-proxy semantics: multiple proxy values with
the same synthesis inputs share one generated exact type while retaining
different target/handler values.

## 12. Runtime flow

A transforming proxy call should eventually execute:

```text
generated ProxyStub receives exact incoming selector + evaluated args
    |
    +-- capture fresh target dispatch world
    |
    +-- resolve/select actual target Arm
    |
    +-- if actual target Arm final/sacred:
    |       direct bypass; no Invocation
    |
    +-- construct source Site/Arm evidence
    |
    +-- obtain generated-class ProxyConstructionSpec
    |
    +-- ground mapped_result recipe with:
    |       arm_parameter -> actual source Arm RuntimeCallKey
    |
    +-- construct target Rekey RuntimeCallKey
    |
    +-- invoke exact preselected Transformer witness
    |       with Site / source Arm / mapped Rekey authority
    |
    +-- validate handler result against Rekey.Result
    |
    +-- validate external returned value against mapped caller Result
```

The two caller contracts remain distinct:

1. source `Site |= Call<S>` for Invocation/Proceed;
2. external mapped caller contract on the generated proxy surface.

The implementation must not overwrite one with the other.

## 13. InterceptionRequest implications

The current `InterceptionRequest` has one:

```rust
site_contract: Arc<DataConstructionLoweringSpec>
```

which is the initiating source `Message<A,R>` contract.

A transforming proxy needs additional state, but that state should not be
encoded by mutating `site_contract`.

A future request should conceptually carry:

```rust
pub struct InterceptionRequest {
    ...
    pub source_site_contract: Arc<DataConstructionLoweringSpec>,
    pub transform: Option<RuntimeTransformInvocation>,
}
```

where `RuntimeTransformInvocation` references:

- the exact executable Transformer witness;
- the generated proxy construction/Rekey spec;
- the external caller contract or external result recipe needed at the return
  boundary.

The exact struct split is implementation-specific. The semantic separation is
mandatory.

## 14. Handler invocation should reuse exact trait evidence

The current VM `deliver_interception` resolves `around` by ordinary method
lookup using:

```text
GenericSupply::Handler { surface, site, arm }
```

That is useful as an implementation scaffold but weaker than the ratified
exact-witness model.

The compiler/runtime already has `ExecutableTraitInvocationSpec`, which
contains an exact selected executable target plus requirement/type-binding and
conformance-slot state. The transforming proxy should reuse that machinery.

The remaining adaptation is described in
[transformer-witness-correspondence.md](transformer-witness-correspondence.md):
the proxy construction product must also carry compiler-projected stable
parameter identities for the handler's late `Site` and `Arm` bindings
(and `Surface` only if the executable ABI requires it). At interception time
the VM materializes the ordinary trait recipes, merges these direct ground
`RuntimeTypeRef` bindings with conflict rejection, preserves the existing
antecedent/requirement conformance environment, and activates the
compiler-selected trait binding in the current dispatch world.

This avoids:

- dynamic selector rediscovery of `around`;
- generic inference of `Site` or `Arm`;
- positional/arity guessing of handler generic roles;
- choosing a different implementation at execution time;
- dropping conformance evidence required by the selected handler body.

This does not mean a proxy spec must literally store a full
`ExecutableTraitInvocationSpec` value. It may store an index into the
semantic pool. The important invariant is that execution consumes the
compiler-proven exact witness plus explicit stable late-binding roles.

## 15. Why not put Rekey on InterceptionCall?

`InterceptionCall` is one dynamic invocation instance.

It is appropriate for:

- actual source target;
- exact incoming selector;
- actual fixed G;
- actual selected source Arm;
- captured source Site/Arm runtime keys;
- authority needed by Proceed.

It is too late to make `InterceptionCall` the **origin** of mapping proof.
The mapping proof existed when the transforming proxy was constructed.

The call may retain a reference to the generated proxy/Rekey spec for
convenient handler delivery, but that is consumption of prior authority, not
creation of it.

## 16. Why not put Rekey on the handler method?

The same Transformer method is generic over `Site` and `Arm`; one method
body handles many selected source Arms.

Storing one concrete mapped result on the method would either:

- be too broad;
- require per-Arm method cloning;
- or collapse back to Site-only result authority.

The correct recipe stays abstract in `Arm` until the VM binds the actual
runtime Arm key.

## 17. Minimum implementation sequence

The production implementation can be staged without a broad metadata redesign.

### Stage M1 — semantic product

Add a compiler-owned proxy/transform semantic product that records:

- stable source/target synthesis identities;
- exact handler conformance witness;
- Arm parameter identity;
- pre-lowered mapped-result `RuntimeTypeRecipe`;
- viewer/creator authority inputs.

Do not add this to `RouteArmLoweringSpec`.

### Stage M2 — executable semantic pool

Add the runtime projection and indexed storage in
`ExecutableSemanticPool`.

Use the same source-semantic/runtime-projection split as trait invocations.

### Stage M3 — artifact schema

Add portable proxy/Rekey records, schema migration, validation, capture,
materialization, and recipe-ID remapping.

### Stage M4 — generated proxy descriptor

Implement generated proxy class/type synthesis and cache identity. Give each
generated stub constant-time access to its immutable proxy semantic descriptor.

### Stage M5 — exact handler witness

Replace Dynamic/ordinary rediscovery of `around` with the compiler-selected
Interceptor/Transformer executable witness.

### Stage M6 — runtime Rekey

Bind the actual source Arm key into the mapped-result recipe, construct the
target CallKey, and validate the handler result against that independent key.

### Stage M7 — dual return boundary

Preserve source Site semantics for Invocation/Proceed while separately checking
the transformed proxy's external caller result contract.

Only after M1–M7 should transformed proxy production correspondence be
promoted.

## 18. Certification invariants

A future implementation audit should require all of the following.

### Ownership

```text
Rekey mapping evidence belongs to proxy/transform construction
not RouteArmLoweringSpec
not handler return typing
not dynamic InterceptionCall invention
```

### Artifact durability

```text
pre-lowered mapped-result recipe survives .telosc round trip
stable synthesis identity survives .telosc round trip
exact handler witness survives .telosc round trip
no world-local ObjRef/ClassId/RuntimeCallKey is serialized
```

### Execution

```text
actual selected source Arm
    -> binds mapped-result recipe
    -> constructs target Rekey key

handler result
    -> checked against independently constructed Rekey.Result

external proxy result
    -> checked against mapped caller contract
```

### Reflection/authority

```text
generated proxy reflection exposes synthesis-safe shape only
target/handler/captured Rekey authority remains opaque
portable metadata cannot be converted by source reflection into a live
Invocation/Proceed/CallKey capability
```

## 19. Current production status

At the audited branch:

- `RouteArmLoweringSpec` has no mapping field — correctly, for this design;
- `ExecutableSemanticPool` has no proxy/Rekey construction vector;
- `PortableSemanticPoolV1` has no proxy/Rekey construction vector;
- artifact type-recipe transport is reusable;
- explicit schema-compatibility machinery exists and will require a schema
  bump;
- `MethodKind::ProxyStub` exists but carries no spec ID/payload;
- `MethodObject` has no proxy descriptor field;
- `Proxy.of` / `Proxy.transforming` synthesis remains incomplete;
- `InterceptionRequest` carries no transform/Rekey witness;
- handler delivery still rediscovers `around`;
- runtime Rekey construction remains absent.

The blocker is therefore not a lack of a place to invent another type
evaluator. It is a missing **compiler-to-runtime authority transport path** for
proxy transformation semantics.
