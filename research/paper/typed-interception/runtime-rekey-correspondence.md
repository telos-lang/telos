# Runtime construction contract for `Rekey<Arm,T>`

**Status:** implementation correspondence design; no production Rekey reducer exists in the audited runtime slice.  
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

## 3. Result-only correspondence is structurally recoverable under a strict gate

For the first P3 theorem, `T` is a result-mapped surface and arguments are
unchanged:

```text
source Arm.Arguments = target Arm.Arguments
target Arm.Result     = F(source Arm.Result)
```

If the target surface is known to be the result-map of the source surface and
the source route obeys unique parameter domains, a target arm can be identified
structurally by:

```text
same exact selector
same ground G
same argument pack/domain
routable/interceptable correspondence
```

and then its target result can be read from the mapped callable signature.

However, **the premise that T is the corresponding result-mapped surface must
itself be evidence**. Merely finding an arm in an arbitrary surface with the
same argument pack does not establish Rekey correspondence.

The minimum result-only witness is therefore:

```text
ResultMapWitness {
    source_surface
    target_surface
    transform
    proof/derivation target_surface = MapResults<source_surface, transform>
}
```

plus the selected source Arm key.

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

### Strategy A — preserve a Rekey recipe

When compiling a Transformer conformance or handler signature, retain a recipe:

```text
RekeyRecipe::MapResults {
    source_surface_recipe,
    target_surface_recipe,
    transform_recipe,
}
```

At runtime, after `Arm` and all handler generic bindings are ground:

1. instantiate the source Arm runtime key;
2. instantiate/normalize the target surface;
3. instantiate the transform;
4. compute the mapped source Arm result;
5. verify the corresponding target-surface arm exists with unchanged
   arguments and that exact mapped result;
6. intern a target `RuntimeCallKey`.

This preserves semantic provenance explicitly.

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

## 5. Recommended ground runtime result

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

## 6. Result-only runtime algorithm

For an admitted result-mapping witness:

```text
rekey_result_arm(source_arm_key, target_surface, map_witness):
    require source_arm_key.intercepted

    require map_witness.source_surface == source_arm_key.surface
    require map_witness.target_surface == target_surface

    mapped_result =
        instantiate F(source_arm_key.result)

    mapped_pack =
        source_arm_key.pack

    verify target_surface contains one routable arm at:
        selector = source_arm_key.selector
        arguments = mapped_pack
        result = mapped_result

    return RuntimeCallKey(
        surface = target_surface,
        selector = source_arm_key.selector,
        generics = source_arm_key.generics,
        pack = mapped_pack,
        result = mapped_result,
        intercepted = false,
    )
```

The verification step prevents the transform function alone from inventing a
key that is not actually a member of `T`.

For exact-selector rest dispatch, the concrete incoming selector remains the
key selector; symbolic rest patterns are declaration metadata only.

## 7. Why the source selected Method identity still matters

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

## 8. Handler delivery integration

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

## 9. Caller Result integration

A successful per-Arm Rekey reducer solves only handler authority.

It does not by itself choose the transformed caller's one concrete static
Result representation.

The compiler still needs:

```text
semantic caller alternatives
    = { Rekey<reachable source Arm_i,T>.Result }
```

and a concrete caller Result type `Rcaller` satisfying:

```text
for every semantic bound B:
    B <: Rcaller
```

That is TI-P2's safe-representation obligation.

Therefore the implementation order should be:

```text
1. ground per-Arm Rekey correctly
2. establish mapped handler return against Rekey<Arm,T>.Result
3. compute/represent transformed caller semantic alternatives
4. prove concrete caller Result safely contains them
```

Doing step 4 first cannot repair incorrect handler authority.

## 10. Argument mapping is deliberately not solved by this recipe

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

## 11. Compiler/runtime data that should be emitted for evidence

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

## 12. Minimal production implementation sequence

1. Add compiler-recognized Rekey identity/operation to the dispatch intrinsic
   registry.
2. Emit/preserve result-map correspondence evidence or a runtime Rekey recipe.
3. Teach runtime type instantiation to reduce a ground result-only
   `Rekey<Arm,T>` to a target `RuntimeCallKey`.
4. Reuse existing `Call<T>` associated projections on that key.
5. Remove source-Arm fallback from mapped handler result validation.
6. Add positive and negative runtime tests:
   - one-arm result map;
   - overloaded source route selecting two different Arms;
   - mapped results differ by selected Arm;
   - caller Site result differs from selected Arm result;
   - wrong Site-derived mapping rejected;
   - missing target corresponding arm rejected;
   - final route not transformed;
   - exact rest selector preserved;
   - fixed G preserved.
7. Only after those pass, connect transformed caller Result representation and
   production trace evidence.

## 13. Promotion gate

TI-P2/TI-P4 production correspondence remains blocked until the implementation
can produce a concrete ground witness satisfying:

```text
Rekey<actual selected Arm,T> = actual ground target RuntimeCallKey
```

with independently checked mapped-surface membership.

A resolved handler return type alone is not that witness.
