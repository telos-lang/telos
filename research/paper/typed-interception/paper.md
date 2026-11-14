# Interception Must Be Indexed by the Arm

## Arm- and site-indexed evidence for typed interception over open overloaded interfaces

**Telos research manuscript seed · 14 November 2026**

**Status.** Research groundwork. The negative theorem, positive mechanization, implementation correspondence, and evaluation are requirements described by companion documents; this manuscript seed does not claim that those artifacts have been executed or completed.

## Abstract

Typed proxies are straightforward when a method name denotes one fixed function type. They become subtler when a call site denotes an open overload set whose runtime-selected arm may be more specific than the caller's static view. A result-transforming interceptor typed only by the caller's static call key can then be unsound. If a call site has static result `R1 | R2`, a site-only transformer may return a value of `F(R1 | R2)`, while the transformed overload surface promises `F(R1) | F(R2)`. For transformations that do not preserve the relevant join, the former contains values excluded by the latter.

We study a dual-index alternative. An invocation carries both a caller-site key and the actual runtime-selected arm: `Invocation<S,Site,Arm>`. The two indices share the exact selector and fixed generic instantiation, while the selected arm result refines the caller result. Ordinary interceptors return `Arm::Result`; result transformers return the result of rekeying that selected arm into the mapped surface. This preserves precise overload information without erasing calls to a universal message representation.

The paper develops a finite typed-dispatch calculus, a constructive unsoundness result for site-only result transformation, a join-preservation characterization of the site-only boundary, and a positive preservation argument for arm-indexed interception, target reselection, and stacked proxies. Telos motivates the design with structural surfaces, runtime-selected route sets, generated proxy stubs, generic calls, symbolic rest selectors, final routes, reflective descriptors, and live `Proceed`. The implementation program separates fixed-world interception soundness from the behavior-world refinement theorem needed for escaped `Proceed` across live publication.

## 1. The problem

Consider an overload family whose runtime arm depends on the exact argument type:

```telos
class Builder {
  add(_ n: Expr) -> ExprId
  add(_ n: Stmt) -> StmtId
  add(_ n: Expr & Stmt) -> ExprId & StmtId
}
```

A caller with `u: Expr | Stmt` has a static call result bounded by `ExprId | StmtId`. At runtime, however, the selected declared arm may be the `Expr -> ExprId` arm.

Suppose a mapped surface transforms every overload result through some type operator `F`. The mapped route family is armwise:

- `Expr -> F<ExprId>`;
- `Stmt -> F<StmtId>`;
- meet arm -> `F<ExprId & StmtId>` when admitted.

The transformed caller result is therefore derived from the mapped arm family. It is not generally `F<ExprId | StmtId>`.

A hypothetical handler:

```telos
around<Site>(invocation: Invocation<S, Site>) -> F<Site::Result>
```

has forgotten which arm actually ran. It may legally fabricate any value admitted by `F<ExprId | StmtId>`. If `F` does not distribute over that join in the required safety direction, some such value is not a member of `F<ExprId> | F<StmtId>`. Preservation fails at the proxy boundary.

The issue is not that overloading is dynamic or that proxies are reflective. The issue is that the type of the operation that actually ran is more precise than the caller's static call type, and result transformation is branch-sensitive.

## 2. The negative theorem

Let a static site cover arm result family `R1 ... Rn`, and write `R = join(Ri)` for the static result in the finite model. An armwise mapped surface promises:

`MappedSiteResult = join(F(Ri))`.

A site-only handler is permitted to return:

`F(R)`.

Therefore the site-only rule is safe only if:

`F(join(Ri)) <: join(F(Ri))`.

The paper will prove a constructive counterexample whenever this inclusion fails, then characterize the finite-join-preserving boundary under the transform assumptions.

The concrete witness must use a transformation that the mapped route discipline itself admits. An invariant container that already destroys route-result monotonicity would be the wrong witness: the language would reject that mapped surface before interception.

## 3. Dual-index invocation evidence

Telos's intended typed invocation shape is:

```telos
native primitive class Invocation<S, Site, Arm> is Object
  where Site |= Call<S>, Arm |= Call<S>
{
  native arguments -> Arm::Arguments
  const selector -> Selector { Site::Sel }
  native proceed() -> Arm::Result
  native proceed(with arguments: Arm::Arguments) -> Arm::Result
}
```

The indices play different roles.

| Index | Meaning | Chosen by | Used for |
|---|---|---|---|
| `Site` | caller's static call key | caller typing/compiled send | exact selector, caller view, message/static result |
| `Arm` | actual selected declared overload arm | runtime route selection | arguments accepted by selected arm, precise result, transformation |

The machine construction invariant is:

`Arm::Result <: Site::Result`.

A same-surface interceptor can therefore return `Arm::Result` safely. A transformed interceptor returns the result of the corresponding mapped Arm.

## 4. Why Rekey is arm-indexed

For result mapping `T = MapResults<S,F>`, define `Rekey<Arm,T>` as the target-surface arm corresponding to the selected source arm. It preserves selector, fixed generic descriptor, and argument pack while changing the result according to the mapped route.

The handler type is conceptually:

```telos
trait Transformer<S, T> {
  around<Site, Arm>(Invocation<S, Site, Arm>) -> Rekey<Arm, T>::Result
    where Site |= Call<S>,
          Arm |= Intercepted<S>,
          Rekey<Arm, T> |= Call<T>
}
```

Using `Rekey<Site,T>` would recreate the negative result because Site may summarize several runtime arms.

## 5. Proceed does not freeze target selection

The Arm index describes the arm selected to enter the interceptor. It is a result contract, not a permanent target binding.

`proceed()` performs an ordinary target send. The target may have a more-specific runtime route than the proxy's retained Arm. Route-result monotonicity gives:

`TargetArm::Result <: Arm::Result`.

This permits forwarding to remain open and live while preserving the interceptor's return type.

### 5.1 Fixed-surface control semantics

The first positive machine separates the source invocation contract from the caller/handler contract.

For an ordinary handler:

```text
HandlerBound = Arm::Result
Arm::Result <: Site::Result
```

For a result-mapped handler:

```text
HandlerBound = Rekey<Arm,T>::Result
caller_accepts(HandlerBound)
```

The caller may expose a broader concrete static Result so long as that type safely contains every armwise mapped outcome. Exact caller-result representation is a precision property. The unsound rule is to reuse the broad caller/Site-derived Result as the handler bound; that is not repaired by merely choosing a broad-but-safe caller type.

The small-step control states are generated-stub entry, handler execution, target send, and completion. Handler `proceed` performs an ordinary target selection and resumes the handler with a result bounded by the selected target Arm. A direct handler return must remain below the handler bound and be accepted by a downward-closed caller-result contract, while final target routes skip handler entry and take the direct target path. In the finite result-mapping proof this caller contract is the armwise set of reachable mapped result alternatives; production Telos must relate that semantic contract to its concrete transformed static Result type.

The authored calculus contains local preservation and progress theorem source for this fixed-surface fragment. A concrete finite bridge now derives source invocation and Proceed evidence from the shared finite selector/route laws rather than postulating those relations independently. Those theorem sources are not certified until the proof-assistant gate is run.

For escaped Proceed across later behavior worlds, the paper depends on the behavior-world refinement result: a later compatible world may select a different/new target arm, but publication must preserve the retained result obligation.

## 6. Stacking

For same-surface proxies:

`Proxy.of(Proxy.of(x, inner), outer)`

execution enters outer, then inner, then the target. The crucial entry relation is:

`Site_inner = Arm_outer`.

The return relation is equally important: an inner completion resumes the suspended outer handler only with a result below `Arm_outer.Result`. The authored finite stack theorem iterates this invariant through arbitrary depth, so the deepest result remains below every enclosing selected Arm and the original outer Site. This prevents both broad-Site reuse on entry and result widening during unwind. Transformed stacks require a corresponding Rekey composition theorem. The theorem should be stated only for surface mappings that preserve route well-formedness and have unique corresponding arms.

## 7. Generics, rest selectors, and finality

Generic inference is outside overload-arm discrimination. The initiating call first obtains one ground `G`; Site and Arm share that `G`.

A symbolic rest declaration may generate one proxy stub, but every invocation key uses the exact incoming selector. Rest is a declaration/synthesis compression mechanism, not a wildcard call identity.

Stub entry classifies finality using the ordinary target-selected Arm, which may be more specific than the retained proxy/source Arm. Final target routes bypass interception. A narrow/protocol view cannot erase target finality, and a result transform cannot rely on a handler that never runs to change a final route's direct result. These rules belong in both the implementation correspondence and the formal extension set.

## 8. No erasure and no forgery

The typed path should not lower ordinary intercepted calls through an untyped `Message -> Object` boundary. Message views may exist, but they retain the static Site argument/result types.

Invocation evidence is an opaque capability. Source code cannot choose an arbitrary Arm. Reflection may expose the generated proxy descriptor while withholding target/interceptor/captured capability state.

Because Telos reifies types, the paper does not claim unrestricted relational parametricity. The soundness claim is type preservation plus a scoped no-forgery property.

## 9. Formal/evaluation program

The companion theorem plan defines a parameterized base dispatch calculus and the TI-N*/TI-P* theorem families. The shared probe architecture defines negative witnesses, key construction, Rekey, Proceed, stacking, generic/rest, finality/opacity, allocation, differential fuzzing, and mutation controls.

The implementation study should evaluate useful interceptors without casts or manual overload enumeration and measure the no-op path separately from escaping/identity-observing paths that must materialize runtime objects.

## 10. Limitations

The initial theorem does not cover argument-changing surface mappings. In such a transform, the exposed caller Site belongs to the transformed surface while the target Arm belongs to the source surface; one `Invocation<S,Site,Arm>` constraint with both indices over the same surface is insufficient without an additional bridge.

Fixed-world no-op transparency also does not imply identical behavior under arbitrary live-publication schedules. The live claim is that later target selection remains within the retained type contract.

## 11. Intended contribution

The intended contribution is fourfold:

1. a precise unsoundness result for caller-site-only result transformation over runtime-selected overloads;
2. a finite-join characterization of when site-only transformation happens to be safe;
3. a dual-index Site/Arm design with preservation, target reselection, stack composition, finality, and no-forgery properties;
4. a no-erasure Telos realization with generated structural operation indices and empirical evidence about expressiveness and allocation cost.

These remain research targets until the companion gates are satisfied.
