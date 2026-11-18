# Exact interception handler witness correspondence

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


Status: implementation correspondence design; source audit only, not executed.

Scope: exact execution of Interceptor<S>.around<Site,Arm> and
Transformer<S,T>.around<Site,Arm> after source Site and Arm runtime keys exist.

This note answers one implementation question: how should typed interception
invoke the exact handler conformance selected by the compiler while still
binding Site and Arm, which become concrete only after runtime arm selection?

The answer is to reuse the existing ExecutableTraitInvocationSpec pipeline and
add interception-specific late ground type bindings. The VM should not discover
the handler by ordinary around(_) lookup.

## 1. Existing exact trait machinery

The compiler already projects a checked trait invocation into an
ExecutableTraitInvocationSpec. It retains the selected executable target,
requirement identity and slots, antecedent selections, type-binding recipes, and
the call-environment recipe.

At runtime, materialize_trait_environment_in_world already:

1. materializes compiler-projected type recipes;
2. reconstructs antecedent and requirement conformance slots;
3. resolves the already-selected callable identity in the current dispatch
   world;
4. validates specialized call metadata;
5. returns the world binding, runtime type environment, and runtime conformance
   environment.

invoke_trait_selected then executes that selected binding.

This is the correct execution architecture for an Interceptor or Transformer
witness.

## 2. Current interception is weaker

deliver_interception currently interns around(_) and calls
resolve_interception_target with GenericSupply::Handler. The handler generic
arguments are supplied as Site/Arm or Surface/Site/Arm according to route binder
arity.

That does ground the handler types, but it does not prove that the executed
around method is the exact Interceptor or Transformer conformance selected when
the proxy was checked. Any ordinary same-selector lookup remains part of
handler selection.

## 3. Construction-time proof versus call-time keys

The exact conformance exists at proxy construction time. Concrete Site and Arm
do not.

The lifetimes are:

- proxy construction: exact conformance and selected handler callable identity;
- interception: actual Site RuntimeCallKey and actual selected Arm
  RuntimeCallKey.

These facts must be combined without generic inference.

## 4. Stable late-binding roles

**Compiler projection landed:** `project_interception_handler_ground_bindings` now recognizes only canonical `Interceptor`/`Transformer` instance `around(_)` selections, requires the exact selected trait application, separately loads the selected witness callable's canonical signature, checks the already-proven requirement/candidate callable-generic correspondence remains exactly two kind-compatible binders, requires those selected binders to be owned by the selected callable, and exports their stable identities as `site_parameter` / `arm_parameter`. This is projection only; no proxy/stub/executable product transports the roles yet.

Runtime correctness should not depend on guessing handler generic roles from
parameter names or from the current two-versus-three binder-arity convention.

The compiler should project exact stable parameter identities, conceptually:

    InterceptionHandlerGroundBindings {
        site: StableTypeParameterRef,
        arm: StableTypeParameterRef,
        surface: Option<StableTypeParameterRef>,
    }

Callable-owned generic parameters already have StableTypeParameterRef identity.

Trait or impl parameters such as S and T should normally be closed by the
selected conformance's existing type bindings. The optional surface role is
only for the executable ABI if the selected callable actually publishes it as a
late call binder.

The compiler decides these roles. The VM must not infer them from spelling,
count, selector, expected result, or Invocation's runtime class.

The existing witness-compatibility proof already supplies the required
candidate/requirement generic correspondence. witness_generic_contract verifies
equal generic arity and kind contracts, and callable_generic_alpha_substitution
pairs each candidate generic parameter with the corresponding requirement
parameter in canonical generic-signature order.

For the canonical Interceptor/Transformer around requirement, the compiler can
therefore project roles in two stages:

1. recognize the canonical trait requirement by declaration identity and
   requirement identity;
2. use the validated requirement-to-selected-candidate generic correspondence
   to translate the canonical requirement roles Site and Arm to the selected
   callable's own stable parameter identities.

The use of generic ordinal correspondence here is compiler proof projection,
not runtime positional guessing. The generic-signature compatibility check is
what makes the mapping authoritative. If the candidate generic signature does
not match the requirement, witness selection already fails.

The projected runtime record should contain the selected callable-owned stable
parameter references, not the requirement-side TypeParameterId values, because
the runtime handler environment is keyed by the selected callable's stable
binder identities.


## 5. Ground-binding materialization helper

**Production increment:** `RuntimeTypeEnvironment::with_binding_checked` is landed, and `VM::materialize_trait_environment_with_ground_bindings_in_world` now integrates it into the exact trait-invocation materializer. Compiler recipe bindings are materialized first, late stable ground bindings are then merged conflict-safely, and the existing conformance slots plus selected callable/current-world realization are preserved. Ordinary trait invocation delegates with an empty ground-binding slice, so existing behavior is unchanged. `ground_result_rekey_witness` uses the same primitive to add the actual source Arm without discarding its base environment. The remaining handler-witness work is to transport the authoritative `Site`/`Arm` stable parameter roles and have interception call this exact materializer instead of ordinary `around(_)` lookup.

The clean runtime extension is conceptually:

    materialize_trait_environment_with_ground_bindings(
        receiver,
        spec,
        dispatch_world,
        ground: [(StableTypeParameterRef, RuntimeTypeRef)],
    )
        -> (conformance_environment, binding, type_environment)

It should refactor and reuse materialize_trait_environment_in_world rather than
forking its proof-materialization logic.

The type environment has three sources:

A. spec.type_bindings;
B. spec.call_environment_recipe.bindings;
C. interception-time closed runtime types for Site, Arm, and optional Surface.

The correct order is:

1. instantiate A and B against the current parent environment;
2. merge the materialized A/B results;
3. merge C as direct RuntimeTypeRef bindings;
4. reject any duplicate parameter whose values disagree;
5. intern one RuntimeTypeEnvironment.

Ground Site and Arm values are already closed CallKey runtime types. They do not
need fake inference or a transform through expected result typing.

## 6. Binding conflict rule

For a stable parameter P:

    compiler recipe gives P = X
    runtime interception binding gives P = Y

X equal to Y is accepted. X different from Y fails closed.

Silently overwriting either binding would permit ABI or proof drift.

## 7. Preserve the conformance environment

Selected callable identity alone is insufficient. ExecutableTraitInvocationSpec
can carry antecedent evidence, trait-default requirement targets, nested
conformance slots, and a call-environment recipe.

The interception helper must preserve the existing conformance-slot
materialization. Activating the selected callable with an empty conformance
environment would be incorrect for a handler body that depends on trait
evidence.

The selected handler therefore receives both the combined runtime type
environment and the runtime conformance environment derived from the original
compiler proof.

## 8. Current-world resolution is not trait rediscovery

The existing exact trait pipeline resolves the selected stable callable in the
current dispatch world. That is compatible with Telos live-world semantics.

There is a critical distinction:

Allowed:
- compiler-selected conformance callable identity;
- materialize its compatible current-world binding.

Forbidden:
- lookup any receiver method named around(_) and let that lookup choose which
  conformance is meant.

The exact witness fixes semantic identity. Current-world lookup only realizes
that identity.

## 9. Handler delivery path

Once proxy-construction metadata exists, delivery should be:

1. capture Invocation and construct source Site and Arm keys;
2. load the proxy-construction descriptor;
3. load its exact ExecutableTraitInvocationSpec and stable late-binding roles;
4. bind Site to call.site_key and Arm to call.arm_key;
5. bind Surface only if the selected callable ABI requires it;
6. materialize the exact trait environment in the current world;
7. activate the selected trait binding with the Invocation argument and the
   exact type/conformance environments;
8. validate the runtime result against the independently determined result
   contract.

No handler generic inference occurs. No expected result participates in handler
selection. No arbitrary same-selector method substitutes for the selected
conformance.

## 10. Ordinary Interceptor result

For Interceptor<S>, the retained source Arm already supplies Arm.Result.
Exact-witness execution can validate the returned value against the retained
Arm result.

The main improvement over current deliver_interception is handler identity, not
ordinary result typing.

## 11. Transformer result

For Transformer<S,T>, exact witness identity and Rekey authority are separate:

- exact Transformer witness answers which implementation executes;
- Rekey<Arm,T> answers what result contract the actual selected source Arm maps
  to.

Rekey must be independently constructed from compiler-preserved proxy mapping
evidence. The handler declaration must not certify its own Rekey result.

After Rekey construction, the resolved handler result type must agree with the
independently constructed Rekey result, and the runtime value must satisfy that
contract.

## 12. Proxy-construction metadata

The proxy-construction semantic product described in
rekey-metadata-placement.md should carry either an
ExecutableTraitInvocationSpec or a same-pool index to it, plus
InterceptionHandlerGroundBindings.

The source semantic product should retain the full TraitInvocationSpec required
for artifact projection. Runtime should reuse the normal
TraitInvocationSpec -> ExecutableTraitInvocationSpec split rather than inventing
proxy-specific trait proof machinery.

## 13. Artifact implications

StableTypeParameterRef is already portable metadata. The late-binding role
record can therefore be serialized by stable parameter identity.

Artifact validation should verify that every role parameter:

- belongs to the selected handler callable ABI;
- has the required type kind;
- is unique across roles.

Artifact loading must not reconstruct Site and Arm roles from names or
positions.

## 14. Current production correspondence

Present:
- compiler-proven trait selection;
- executable selected callable identity;
- portable trait invocation;
- runtime type-recipe materialization;
- runtime conformance-environment materialization;
- selected callable materialization in the current dispatch world.

Missing:
- conflict-safe late direct `RuntimeTypeRef` merge **and exact trait-invocation materializer support landed**;
- compiler-projected stable Site/Arm role record;
- proxy construction product carrying the exact handler witness;
- interception consumption of that exact witness.

`deliver_interception` now has an optional exact-handler branch: when `InterceptionRequest.handler` carries `ExecutableInterceptionHandlerSpec`, the VM conflict-binds the real Site/Arm call keys by stable selected-callable identity, materializes the exact trait witness/conformance environment in the current world, and activates that selected binding under the proxy creator authority. Exact ordinary Interceptor results are checked against retained `Arm.Result`. Exact Transformer delivery fails closed before handler entry until independently certified Rekey-result metadata is transported. The legacy ordinary `around(_)` lookup remains as a compatibility path when `handler` is absent; generated proxies must not use it.

Therefore exact handler delivery is an adaptation of an existing
proof-execution path, not a new dispatch subsystem.

## 15. Minimum implementation sequence

1. At proxy construction, retain the exact TraitInvocationSpec proving the
   Interceptor or Transformer conformance.
2. Project exact late-binding stable parameter roles for Site and Arm, plus
   Surface only if the executable ABI requires it.
3. Include those roles in the proxy-construction semantic product and portable
   artifact record.
4. Refactor materialize_trait_environment_in_world so recipe materialization
   can be extended with direct ground parameter -> RuntimeTypeRef bindings.
5. Reject duplicate binding disagreements.
6. Preserve all requirement and antecedent conformance-slot construction.
7. Add a VM helper that activates the selected trait binding with Invocation
   and the combined environments.
8. **OPTIONAL EXACT PATH LANDED:** interception can consume `ExecutableInterceptionHandlerSpec` and activate the exact witness with stable Site/Arm bindings. The remaining cut is to make generated proxy/stub requests always carry the descriptor, then retire the compatibility ordinary `around(_)` path for generated interception.
9. For ordinary handlers, check against source Arm.Result.
10. For transformers, construct Rekey independently, require handler result
    typing to agree with Rekey, and check the returned value against
    Rekey.Result.
11. Add artifact round-trip tests for selected callable, late-binding role
    identities, and mapped-result recipe.
12. Add live-world tests proving current-world realization of the selected
    conformance callable without same-selector rediscovery.

## 16. Certification invariants

HANDLER-WITNESS-EXACT:
The executed handler originates from the compiler-selected Interceptor or
Transformer conformance.

HANDLER-LATE-BINDINGS:
Runtime Site and Arm are bound by exact stable parameter identity.

HANDLER-NO-INFERENCE:
No generic inference chooses Site, Arm, or handler implementation.

HANDLER-BINDING-CONFLICT:
Compiler-recipe versus runtime-ground disagreement fails closed.

HANDLER-EVIDENCE-PRESERVED:
Antecedent, default, and nested conformance environments are retained.

HANDLER-LIVE-WORLD:
The selected stable callable may realize its compatible current-world binding;
selector lookup does not choose a different conformance.

HANDLER-REKEY-INDEPENDENT:
Transformer result authority comes from independently constructed Rekey, never
from the handler declaration itself.

## 17. Current blocker

The VM already has enough machinery to execute an exact handler witness once
late ground bindings exist.

The missing seam is:

    proxy construction
      -> exact trait invocation witness
      -> stable Site/Arm late-binding roles
      -> runtime merge of ground CallKey bindings
      -> selected trait activation

Until that path replaces ordinary resolve_interception_target around(_) lookup,
TI-P4 and TI-P5 production handler correspondence remain incomplete.
