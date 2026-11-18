# Runtime construction contract for `Rekey<Arm,T>`

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


**Status:** partial production implementation: canonical identity, strict mapped-result recipe grounding, and low-level ground key construction are landed; compiler-certified proxy/Transformer metadata transport and executable handler integration remain open.  
**Audited base:** `next@149746fcfcd04278359c9e54da0237af12823e4e`.  
**P3 scope:** result mapping first; argument mapping remains outside the first theorem.

## 1. Why the current pieces are insufficient

Telos already has two independently useful mechanisms:

1. runtime ground call keys:
   `RuntimeOverlayTypeNode::CallKey(RuntimeCallKey)`;
2. semantic surface mapping:
   `Protocol.MapResults<F>` / `Protocol.MapArguments<F>` normalized by
   `map_surface_arms`.

But there is no production operation connecting them as:

```text
source runtime Arm key
+ target mapped surface T
--------------------------------
corresponding target runtime call key
```

That operation is exactly the executable meaning required by:

```telos
Rekey<Arm,T> |= Call<T>
```

and by:

```telos
Rekey<Arm,T>::Result
```

inside `Transformer<S,T>.around`.

## 2. Canonical surface rows do not carry declaration identity

`SurfaceRouteArm` currently contains:

```rust
pub struct SurfaceRouteArm {
    pub signature: TypeId,
    pub is_final: bool,
    pub routable: bool,
}
```

It does **not** contain:

```text
Method identity
ArmId
binding identity
source-route provenance
```

`map_surface_arms` preserves `is_final` and `routable` and replaces the
signature with a mapped signature. `SurfaceRowData::new` may then sort/dedup
arms structurally.

Therefore this implementation strategy is invalid:

```text
normalize T
find target arm with source Method/Arm identity
```

because canonical `T` does not retain that identity.

This is not itself a flaw in structural surface typing. Extensional structural
surfaces should not necessarily carry executable declaration identities. It
does mean that `Rekey` needs an explicit correspondence witness or a
structurally unique derivation.

## 3. Result-only correspondence must be compiler-certified, not reconstructed from runtime row shape

For the first P3 theorem, `T` is a result-mapped surface and arguments are
unchanged:

```text
source Arm.Arguments = target Arm.Arguments
target Arm.Result     = F(source Arm.Result)
```

At semantic-checking time this correspondence is concrete. The compiler's
`map_surface_arms` rewrites each routable/non-final source signature using
`map_structural_payload`, and `map_structural_payload` applies the type form
through `TypeStore::apply_type_form` and normalizes the result. For a type
lambda `F`, `TypeStore::apply_static_form_with_arena` performs the
beta-reduction there.

The runtime should therefore **not rediscover** this correspondence from a
canonical target row. The minimum result-only witness should carry the
compiler-certified derivation plus a pre-lowered mapped-result template:

```text
ResultMapWitness {
    source_surface
    target_surface
    arm_parameter
    mapped_result_recipe
    derivation = MapResults
}
```

where `mapped_result_recipe` is semantically equivalent to the already
normalized mapped arm result but may still contain the handler's abstract
`Arm::Result` projection. Once `Arm` is bound to a ground runtime call key,
the existing runtime recipe instantiator can close that template.

The witness, rather than target-row similarity, is the authority that the
constructed key belongs to `T`.

## 4. Do not infer mapping provenance from the normalized target row alone

Canonical normalization can erase construction history:

```text
MapResults<S,F>  -->  canonical Surface row T
```

After that reduction, `T` may be structurally equal to a surface constructed by
another expression.

The runtime must not guess:

```text
"this looks like the mapped surface I need"
```

and thereby manufacture handler authority.

There are two sound implementation strategies.

### Strategy A — preserve a pre-lowered Rekey result recipe

When compiling a Transformer conformance or handler signature, retain a
compiler-certified recipe such as:

```text
RekeyRecipe::MapResults {
    source_surface,
    target_surface,
    arm_parameter,
    mapped_result_recipe,
}
```

The crucial change is that `mapped_result_recipe` is emitted **after** the
semantic mapper has applied and normalized `F`. The runtime does not receive a
raw transform lambda and is not asked to beta-reduce it.

At runtime, after the source `Arm` is ground:

1. validate that the witness source surface matches `Arm.surface`;
2. bind `arm_parameter -> source_arm_key` in a small runtime type environment;
3. instantiate `mapped_result_recipe` with the existing
   `instantiate_type_recipe` machinery;
4. copy the source Arm selector, fixed `G`, and argument Pack;
5. intern a target `RuntimeCallKey` using the witness target surface and
   independently instantiated mapped result.

Compiler-certified correspondence evidence authorizes membership in the target
surface. The runtime need not reconstruct or scan the semantic target row.

### Strategy B — preserve compiler-derived correspondence evidence

During semantic checking, construct an evidence record for:

```text
Rekey<Arm,T> |= Call<T>
```

whose associated bindings are recipes parameterized by the runtime `Arm`.

The runtime instantiates that evidence once `Arm` is ground. The evidence, not
target-row shape guessing, authorizes the resulting key.

Either strategy is compatible with the paper. Strategy B fits Telos's existing
derived-conformance architecture more naturally if `Rekey` is promoted to the
same compiler-derived dispatch-capability registry as `Call` and
`Intercepted`.

## 5. Runtime type-evaluation boundary

This implementation seam matters because the semantic and runtime type
evaluators deliberately have different capabilities.

At semantic time:

```rust
map_structural_payload(...)
    -> store.apply_type_form(transform_fn, &[payload])
    -> normalize_type(...)
```

and `TypeStore::apply_static_form_with_arena` beta-reduces
`TypeData::Lambda`. Thus `F(R)` is already reduced while the mapped surface
is built.

At runtime, `instantiate_type_ref` is primarily a **grounding/substitution**
engine. It can recursively instantiate ordinary `Applied`, tuple, callable,
pack, and associated-projection forms. In particular,
`AssociatedProjection` can reduce `Arm::Result` through
`call_key_projection` when `Arm` is bound to a ground `RuntimeCallKey`.

The same runtime engine intentionally fails closed on a raw type lambda in
ground mode:

```text
RuntimeOverlayTypeNode::TypeLambda -> None in Ground mode
```

and base `TypeNode::TypeLambda` / `TypeNode::StaticApplication` likewise
fall through the ground-mode unsupported case. There is no general runtime
beta-reduction path equivalent to the semantic `TypeLambdaArena`.

That is not a blocker for result-only Rekey if the compiler transports a
pre-lowered mapped-result template. Existing route execution already proves
the relevant mechanism: `instantiate_route_arm` obtains an
`arm_result_template` and grounds it through
`RuntimeTypeRecipe::Template` under the arm environment.

There is a second reason not to reconstruct `T` in the VM:
`telos-type-meta::TypeNode` does not carry `SurfaceRowData` as a portable
runtime type node. Canonical semantic surface rows exist in the semantic store,
but the audited runtime type graph is not a transported surface-row evaluator.

Therefore the minimal P3 implementation should add **provenance and recipe
transport**, not a general runtime type-level evaluator or runtime surface-row
normalizer.

## 6. Recommended ground runtime result

After successful reduction, `Rekey<Arm,T>` should become an ordinary ground
`RuntimeCallKey`:

```text
RuntimeCallKey {
    surface    = T,
    selector   = Arm.selector,
    generics   = Arm.generics,
    pack       = mapped target pack,
    result     = mapped target result,
    intercepted = false,
}
```

The target key need only satisfy `Call<T>`. It should not automatically inherit
`Intercepted<T>` authority.

Reducing Rekey to an ordinary call key is preferable to inventing a second
parallel key representation because existing runtime associated-type
projections already know how to obtain:

```text
Call<T>::Result
Call<T>::Pack
Call<T>::Arguments
```

from a `RuntimeCallKey`.

The `Sel` and `Generics` value-level projection limitations remain separate.

## 7. Result-only runtime algorithm

For an admitted result-mapping witness:

```text
rekey_result_arm(source_arm_key, target_surface, witness):
    require source_arm_key.intercepted

    require witness.derivation == MapResults
    require witness.source_surface == source_arm_key.surface
    require witness.target_surface == target_surface

    env = {
        witness.arm_parameter -> source_arm_key
    }

    mapped_result =
        instantiate_ground(
            witness.mapped_result_recipe,
            env,
        )

    return RuntimeCallKey(
        surface = target_surface,
        selector = source_arm_key.selector,
        generics = source_arm_key.generics,
        pack = source_arm_key.pack,
        result = mapped_result,
        intercepted = false,
    )
```

The independently emitted witness is the proof that this target key corresponds
to the mapped surface. The VM must not use the handler's resolved return type as
the witness itself: that would make handler authority circular.

The resolved `around` result is instead checked **after** Rekey construction:

```text
handler_resolved_result == rekey.Result
```

or, if the implementation deliberately permits covariance at that boundary,
against the exact documented subtype direction.

For exact-selector rest dispatch, the concrete incoming selector remains the
key selector; symbolic rest patterns are declaration metadata only.

## 8. Why the source selected Method identity still matters

`InterceptionCall.arm` retains the actual selected Method object. This is
valuable production evidence for:

```text
Arm = actual selected declared source arm
```

but it cannot by itself identify the target mapped arm in a canonical
structural surface because that surface has no Method identity.

The source Method identity should therefore be retained for source provenance
and traceability, while the target Rekey witness uses the mapping derivation
described above.

These are different jobs.

## 9. Handler delivery integration

Current handler delivery computes:

```rust
let expected =
    resolved.instantiated.result_type.unwrap_or(call.result_type);
```

A transformer-safe path must instead distinguish handler kind.

Conceptually:

```text
ordinary Interceptor:
    expected = Arm.Result

Transformer<S,T>:
    rekey = reduce Rekey<Arm,T>
    expected = rekey.Result

    require resolved around result type is ground
    require resolved around result type == rekey.Result
```

For a transformer, failure to ground/reduce Rekey must be a typed/runtime
construction failure. It must **not** fall back to `Arm.Result`.

This is the production meaning of research mutant TI-M31.

## 10. Caller Result integration

A successful per-Arm Rekey reducer solves handler authority. The concrete
ground caller Result representation is now separately located in
[production-caller-result-correspondence.md](production-caller-result-correspondence.md).

For result-only mapping the current checker constructs:

```text
statically selected arm i:
    F(R_i)

residual least-covering result-arm set L:
    Union { F(R_i) | i in L }
```

Therefore the implementation order is now:

```text
1. preserve compiler-certified per-Arm mapped-result provenance/recipe
2. ground Rekey<Arm,T> from the actual source Arm runtime key
3. establish mapped handler return against Rekey<Arm,T>.Result
4. certify the already-located concrete caller Result against the
   SafeResultRepresentation / ExactResultRepresentation relations
```

The caller Result cannot substitute for step 2: it may describe multiple
reachable mapped arms, while handler authority is indexed by the one actually
selected source Arm.

## 11. Argument mapping is deliberately not solved by this recipe

For `MapArguments<S,F>`:

```text
target Arguments = map F over source Arguments
target Result    = source Result
```

The target arm can no longer be found by equality of source/target argument
domains.

Moreover, if `F` is non-injective, multiple source arms can collapse onto the
same target argument domain.

A general argument-mapping Rekey therefore requires stronger correspondence
evidence and collision/formation rules. P3's first theorem should not acquire
those obligations accidentally.

The production reducer should initially reject or leave symbolic argument-map
Rekey unless that stronger evidence is implemented.

## 12. Compiler/runtime data that should be emitted for evidence

A mapped interception trace should expose independent values:

```text
source_arm_method_identity
source_arm_runtime_key

target_surface_identity
rekey_derivation_kind = result-map
transform_identity/fingerprint
target_rekey_runtime_key

handler_resolved_result
concrete_transformed_caller_result
```

The oracle must then check:

```text
target_rekey.selector  == source_arm.selector
target_rekey.G         == source_arm.G
target_rekey.Arguments == source_arm.Arguments
target_rekey.Result    == independently expected mapped result
handler_result         <: target_rekey.Result
```

It must not derive its expected target key by copying the runtime-emitted
Rekey key.

## 13. Metadata ownership and artifact transport

The mapping witness is owned by the **proxy/transform construction
relationship**, not by a declared route Arm.

The detailed placement design is in
[rekey-metadata-placement.md](rekey-metadata-placement.md). The production
source audit is
`probes/analysis/interception_rekey_metadata_audit.py`.

The minimum durable path is:

```text
checker / semantic MapResults proof
    -> proxy-construction lowering product
         source/target stable synthesis identity
         abstract source Arm parameter
         pre-lowered mapped-result RuntimeTypeRecipe
         exact Transformer trait-invocation witness
         viewer/creator authority inputs

    -> ExecutableSemanticPool proxy-construction entry

    -> PortableSemanticPoolV1 proxy-construction entry
         mapped_result uses PortableRuntimeTypeRecipeV1
         no ObjRef/ClassId/RuntimeCallKey/overlay IDs

    -> artifact materialization

    -> generated proxy class/stub immutable descriptor

    -> InterceptionRequest transform witness

    -> runtime Rekey construction
```

This deliberately reuses:

- `RuntimeTypeRecipe` / `PortableRuntimeTypeRecipeV1` for mapped-result
  type transport;
- existing executable/portable trait-invocation machinery for the exact
  Transformer conformance witness;
- existing semantic-pool schema-version migration patterns.

It deliberately does **not** put Rekey metadata on
`RouteArmLoweringSpec`. One declared source Arm can participate in many
different proxy transformations, so declaration-arm metadata has the wrong
ownership and multiplicity.

Semantic `SurfaceRowData` is also not serialized as an ordinary type recipe:
durable metadata explicitly treats scoped Surface/SurfaceRow forms as
query-only. Stable source/target surface correspondence must therefore be part
of proxy synthesis identity or a dedicated structural proxy-surface product.
For result-only Rekey, the VM does not need to enumerate the full target row.

A normalized target-surface comparison remains valuable as an independent
compiler/test oracle:

```text
emitted result-map witness
    agrees with semantic MapResults target row
```

but that comparison is certification of emitted authority, not the runtime
operation that mints the target CallKey.

## 14. Minimal production implementation sequence

1. **LANDED:** register canonical `Rekey` identity in `DispatchUniverseIds` as a compiler-owned intrinsic type identity distinct from trait capabilities. The remaining operation/reducer semantics are owned by steps 2–8.
2. During semantic `MapResults`/Transformer checking, emit compiler-certified
   result-map correspondence evidence plus a **pre-lowered mapped-result
   RuntimeTypeRecipe** parameterized by the handler/source `Arm`.
3. Project that evidence into a dedicated proxy-construction semantic product.
   Reuse the existing exact trait-invocation projection for the Transformer
   witness; do not attach the mapping to `RouteArmLoweringSpec`.
4. Add executable and portable semantic-pool entries for proxy construction.
   Reuse `PortableRuntimeTypeRecipeV1` for the mapped result, update recipe-ID
   remapping/validation, and perform an executable schema migration.
5. Give every generated proxy stub constant-time access to its immutable
   synthesis descriptor, while target/handler values remain per proxy instance.
6. Extend the interception handoff with an explicit transform/Rekey witness and
   keep the source Site contract separate from the external mapped caller
   contract.
7. **GROUNDING HELPER LANDED:** `ground_result_rekey_witness` validates an actual intercepted source Arm/surface, conflict-checks the compiler-projected stable Arm parameter into an existing exact `RuntimeTypeEnvironment` via `with_binding_checked`, and calls strict `instantiate_ground_type_recipe` to produce the crate-private ground witness. A missing/wrong stable Arm parameter or non-ground recipe fails closed. The helper deliberately does not establish mapping provenance; compiler-certified proxy/Transformer metadata must still supply its recipe/parameter/surface inputs. No general runtime type-lambda evaluator was added.
8. **LOW-LEVEL CONSTRUCTOR LANDED:** `RuntimeTypingOverlay::rekey_result_call_key` now constructs the target `RuntimeCallKey` from an actual intercepted source Arm plus a crate-private ground `RuntimeResultRekeyWitness`. It preserves selector, fixed `G`, and Pack, installs the witness target surface/result, rejects source-surface mismatch/non-intercepted keys, and clears `intercepted` on the target. This does **not** close provenance transport: steps 2–7 must still produce the trusted ground witness from compiler-certified proxy/MapResults metadata.
9. Invoke the exact compiler-proven Transformer witness; do not rediscover
   `around` by ordinary selector lookup.
10. Reuse existing `Call<T>` associated projections on the Rekey key.
11. Remove source-Arm fallback from mapped handler result validation and require
    the resolved handler result to agree with the independently constructed
    Rekey result.
12. Add positive and negative implementation tests:
    - one-arm result map;
    - overloaded source route selecting two different Arms;
    - mapped results differ by selected Arm;
    - caller Site result differs from selected Arm result;
    - wrong Site-derived mapping rejected;
    - artifact round-trip preserves the mapping recipe/witness;
    - recipe-ID canonicalization remaps the embedded mapped-result recipe;
    - no world-local runtime handle is serialized;
    - compiler/oracle target-surface comparison catches a corrupted emitted
      witness;
    - final route not transformed;
    - exact rest selector preserved;
    - fixed G preserved.
13. Only after those pass, certify the already-located transformed caller Result
    representation and connect production trace evidence.

## 15. Promotion gate

Canonical `Rekey` identity, strict source-Arm recipe grounding, and the low-level ground key constructor are now available in production. TI-P2/TI-P4 production correspondence remains blocked until compiler-certified proxy/Transformer metadata is transported into that grounding path and the resulting Rekey key is used by exact handler delivery:

```text
Rekey<actual selected Arm,T>
    = target RuntimeCallKey constructed from
        compiler-certified proxy/MapResults provenance
        + pre-lowered mapped-result recipe
        + actual selected source Arm
```

and the emitted proxy/Rekey witness has independent compiler/test evidence that
it agrees with the normalized mapped target surface.

The VM does not need to reconstruct or scan semantic `SurfaceRowData` to
perform that reduction. A resolved handler return type alone is not the witness,
and artifact-loaded code must retain exactly the same mapping authority as
source execution.
