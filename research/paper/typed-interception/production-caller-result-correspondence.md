# Production transformed caller-Result correspondence

> **Pre-ratification document** (written before the dispatch suite ratified 2026-11-16). Its Rekey and final-bypass material is superseded: transforming proxies select in the admitted exposed route set and project the source arm from `MappedArmOf` provenance (XFORM-NO-REKEY), and final routes are mediated (FINAL-INHERITANCE-ONLY). Current statements: [paper.md](paper.md); evidence: `../probes/evidence/claim-ledger.md`. Source-audit findings about structures the ratified design keeps (Site/Arm construction, Proceed re-selection, continuation tokens, authority) remain informative but predate commit `70371773a`.


**Status:** source audit recorded; execution/proof-assistant certification remains separate.

This note answers one previously open P3 production question:

> What concrete static Result type does the current Telos compiler expose for a
> call through a result-mapped protocol surface?

For the ground, result-only `MapResults` case, the answer is now identifiable
directly in the semantic implementation. This does **not** imply that executable
`Proxy.transforming` or runtime `Rekey<Arm,T>` construction is complete.

## 1. Scope

This audit covers:

- ground protocol rows;
- result-only `Protocol::MapResults<F>`;
- exact selectors and the existing typed-route application algorithm;
- static route selection and residual multi-arm selection;
- the concrete canonical `TypeId` returned to the caller.

It does not claim:

- general `MapArguments` correspondence;
- symbolic/open-row normalization before the row becomes ground;
- executable transformed proxy synthesis;
- runtime `Rekey<Arm,T>` construction;
- proof-assistant certification of the production implementation.

## 2. Surface mapping is already concrete

`telos-semantic/src/types/projection.rs` normalizes
`ProtocolMapResults` over a ground `SurfaceRowData`.

For every exact and rest entry it calls `map_surface_arms`. For an
interceptable arm whose callable signature is:

```text
A_i -> R_i
```

result mapping rebuilds the signature as:

```text
A_i -> F(R_i)
```

using the ordinary type-form application/normalization path.

The argument domain is unchanged.

Final or non-routable arms are deliberately copied unchanged:

```text
if arm.is_final || !arm.routable {
    mapped.push(*arm)
}
```

Therefore the result-only transformed surface has the same selector and
argument partition for interceptable arms, with only their result components
mapped.

## 3. Normal call checking computes the concrete caller Result

`telos-semantic/src/checker/call.rs::apply_route_call` applies a certified
typed route using argument types only. Its own documentation states that the
expected result never participates in arm selection.

There are two successful cases.

### 3.1 Static arm

When route application returns:

```rust
RouteApplication::Static { arm }
```

the checker takes that arm's specialized signature and checks the call exactly
as an ordinary call to that arm.

For a mapped interceptable arm, the signature return is already:

```text
F(R_arm)
```

Hence the concrete static caller Result is:

```text
C = F(R_arm)
```

for a statically selected arm.

This is both preservation-safe and maximally precise relative to that selected
arm.

### 3.2 Residual multi-arm selection

When route application cannot prove one arm for every admitted runtime state,
it returns:

```rust
RouteApplication::Residual {
    candidates,
    results,
    ...
}
```

The checker explicitly constructs the residual return type from the
least-covering result-arm indices:

```rust
let result_types = results
    .iter()
    .filter_map(|&arm|
        arm_signatures[arm].return_type.ty())
    .collect::<Vec<_>>();

residual.return_type =
    TypeKnowledge::assumed(
        ctx.store.union(&result_types),
        ...
    );
```

After `MapResults<F>`, those arm signatures contain mapped returns.
Consequently the concrete caller Result is:

```text
C = union { F(R_i) | i in least-covering result arms }
```

not:

```text
F(union { R_i })
```

and not an arbitrary nominal common supertype.

That distinction is exactly the one required by the P3 negative result.

## 4. Canonical union representation

`TypeStore::union` provides the concrete representation.

It:

1. flattens nested unions;
2. removes duplicate members;
3. lets `Any` absorb other proper members;
4. removes `Never` when other members exist;
5. canonicalizes member order by store-local `TypeId`;
6. returns `Never`, one member directly, or a `TypeData::Union`.

These rewrites preserve ordinary union denotation. Therefore, for the current
ground finite route application, the residual concrete Result is not merely a
safe nominal envelope: it is the compiler's canonical union representation of
the mapped least-covering result family.

The stronger paper term **exact representation** should still be promoted only
after the proof/test gate checks this against the finite semantic acceptance
relation. Source inspection identifies the construction but is not itself the
certification result.

## 5. Why mapping and route application align

For result-only mapping, `map_surface_arms` changes no argument type.

The ordinary route application therefore sees the same argument domains before
and after mapping. Since selection is argument-driven, the source and mapped
route use the same admissibility/leastness partition for interceptable arms;
only the selected/result arm return types differ.

Conceptually:

```text
source route:
    A_1 -> R_1
    ...
    A_n -> R_n

MapResults<F>:
    A_1 -> F(R_1)
    ...
    A_n -> F(R_n)

same caller arguments
    -> same static arm, or same least-covering result-arm set
    -> mapped return(s)
```

Thus the concrete caller Result produced by the checker contains every mapped
result associated with the route alternatives that the checker admits for that
call.

This is the production source counterpart of the paper's
`SafeResultRepresentation` obligation.

## 6. Static and residual cases

The production representation can be summarized as:

| Call-check result | Concrete transformed caller Result |
|---|---|
| one statically selected interceptable arm `i` | `F(R_i)` |
| residual typed route with least-covering result set `L` | `Union(F(R_i) for i in L)` |
| mapped final/non-routable arm | unchanged original result, because mapping skips that arm |
| unresolved/symbolic surface | no ground representation claim from this audit |

This is more precise than the earlier research placeholder that allowed a
broad nominal supertype such as `BoxResult`. Such a broad type remains a
sound *possible design*, but it is not what the audited ground route checker
constructs in the ordinary residual path.

## 7. Handler authority remains separate

Locating the caller Result does not solve mapped handler typing.

The caller may have:

```text
Union(F(R_1), F(R_2), ...)
```

while the runtime-selected handler must still be bounded by:

```text
F(R_selected)
```

through:

```text
Rekey<Arm,T>::Result
```

The current runtime still lacks a concrete arm-specific `Rekey` reduction.
Therefore this source audit closes the **caller representation** question but
does not close TI-P2/TI-P4 production correspondence.

In particular, the current `deliver_interception` fallback:

```rust
resolved.instantiated.result_type.unwrap_or(call.result_type)
```

cannot use the broad/static caller Result as replacement authority for a
missing mapped Arm result.

## 8. Executable transformed proxy boundary

The executable path is materially less complete than the static type
representation.

The current Universe declaration:

```telos
Self.transforming<T, U, X>(
  _ target: T,
  via transformer: X,
) -> U
  where U |= Protocol,
        X |= Transformer<T::Surface, U>
{
  target
}
```

is still a source-level placeholder body returning `target`.

No dedicated `primitive/proxy.rs`, `UniverseKey::Proxy`, or equivalent
compiler/native proxy-synthesis hook was identified in this audit.

`packages/weave` is already written against the intended API:

```telos
transforming<U, X>(_ transformer: X) -> Weaver<U>
...
build -> P
```

and its transformer examples use `MapResults`, but those source programs are
not evidence that production transformed proxy execution exists.

Accordingly there are two distinct implementation states:

```text
static mapped-surface result typing:
    materially implemented

executable transformed proxy + arm-specific Rekey:
    incomplete / not established
```

The paper and evidence ledger must not collapse them.

## 9. What is now closed versus open

### Source-level question now answered

For a ground result-mapped typed route, the compiler's concrete caller Result is
constructed directly from mapped arm signatures:

```text
static arm:
    F(R_i)

residual:
    Union_i F(R_i)
    over least-covering result arms
```

### Still open

- proof-assistant/test certification that this implementation realizes the
  paper's safe/exact representation relation;
- a concrete runtime `Rekey<Arm,T>` key/result;
- executable `Proxy.transforming` synthesis;
- transformed handler delivery using that Rekey result;
- production trace evidence joining static caller Result, selected source Arm,
  mapped Arm result, and returned runtime value.

## 10. Instrumentation target

When executable transformation lands, the trace adapter should record both:

```text
caller_result_members
caller_result_type
```

For a residual call it should additionally record the route application's
least-covering result-arm identities. The oracle can then verify:

```text
caller_result_type
    == canonical_union(mapped result of each least-covering arm)
```

for an exact-representation claim.

For a static call it should verify:

```text
caller_result_type
    == selected mapped arm result
```

without deriving handler authority from that equality.
