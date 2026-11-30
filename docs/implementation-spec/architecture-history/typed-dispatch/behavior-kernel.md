# Behavioral kernel architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative typed-dispatch architecture for Telos NEXT**, established 2026-11-16.

This document specifies the shared internal behavioral model that realizes the
accepted selector, surface and route-set specifications. It does not redefine
selector syntax, protocol subtyping, route-set coherence or generated
mediation. Those semantic rules remain owned by the dispatch suite.

Related owners:

- `../../lang/dispatch/selectors.md`
- `../../lang/dispatch/surfaces.md`
- `../../lang/dispatch/route-sets.md`
- `../../lang/dispatch/typed-dispatch.md`
- `../../lang/dispatch/bilateral-operators.md`
- `../../lang/dispatch/worlds.md`

## 1. One behavioral intermediate model

Every ordinary typed dispatch feature reduces to the same conceptual chain:

```text
exact operation selector
        ↓
effective surface entry
        ↓
admitted route set
        ↓
instantiated route arms
        ↓
least admitting arm
        ↓
implementation
```

Methods, families, reflection, Dynamic boundaries, bilateral operators,
forwarding and proxy/interception machinery consume this model. They do not
define parallel selector or overload systems.

- **ARCH-BEHAVIOR-CHAIN.** One selector-entry-route-arm chain is the canonical
  typed-dispatch behavioral model.
- **ARCH-BEHAVIOR-CONSUMERS.** Higher-level callable and mediation features
  consume the canonical route kernel rather than reproducing its selection
  rules.

## 2. Selector identity

The selector subsystem owns the exact structural identity of an operation.
The behavioral kernel treats an exact selector as an internable semantic key;
it never augments that key with parameter types, route-arm identity or
implementation identity.

The implementation may use a compact selector handle after canonical selector
formation. The compact handle is a representation of the accepted selector
identity, not a new identity definition.

```text
Selector
  base
  kind
  ordered slot shape
```

Parameter and result types live in route contracts, not selectors.

- **ARCH-SELECTOR-CANONICAL-KEY.** Dispatch tables key exact entries by the
  canonical selector identity defined by the selector specification.
- **ARCH-SELECTOR-NO-TYPES.** Parameter/result types and generic substitutions
  never become part of selector identity.

## 3. Exact entries and symbolic rest declarations

The behavioral representation keeps exact and rest-capable declaration routes
separate.

Conceptually:

```text
BehaviorSurface {
    exact: Selector -> SurfaceEntry
    rest: ordered symbolic RestSurfaceEntry[]
    tail: Open | Closed | Captured(...)
    implicit_root: ReservedRoot
}
```

A symbolic rest declaration is stored once. It is not expanded into all exact
selectors it might accept.

Resolution order is:

```text
incoming exact selector
      ↓
exact entry lookup
      ↓ miss
compatible symbolic rest declarations
      ↓
specialize winning declaration to the incoming exact selector shape
```

The incoming selector itself never changes.

- **ARCH-REST-SYMBOLIC-ONCE.** A rest-capable declaration has one symbolic
  semantic record regardless of how many exact selectors it can accept.
- **ARCH-EXACT-BEFORE-REST.** All consumers share exact-first, compatible-rest
  resolution.
- **ARCH-REST-SPECIALIZATION-NONIDENTITY.** Exact specialization of a rest
  declaration creates the call contract for the incoming selector; it does
  not create a new source declaration identity.

## 4. Surface representation

A surface is a structural contract, not an implementation table. The internal
surface product must preserve all semantic distinctions required by the
accepted surface rules while remaining independent of executable method
objects.

An exact entry needs at least the semantic equivalents of:

```text
SurfaceEntry {
    selector
    presence
    admitted route contract
    routable
}
```

A rest entry needs:

```text
RestSurfaceEntry {
    declaration route
    presence
    route contract
    routable
}
```

Finality and constness are declaration/implementation metadata and therefore
must not be smuggled into structural surface equality or subtyping.

`routable` is derived from the accepted reserved-root/compiler-owned rules. It
is not a user-settable flag and there is no open-ended sacred-selector
registry.

- **ARCH-SURFACE-CONTRACT-NOT-TABLE.** Surface storage contains structural
  callable contracts; executable implementation tables are separate products.
- **ARCH-SURFACE-ROUTABLE-DERIVED.** Routability is derived from accepted
  selector/root semantics and cannot be mutated independently.
- **ARCH-SURFACE-NO-FINAL-CONST-IDENTITY.** `final` and `const` metadata do not
  alter structural surface identity.

## 5. Declared contributions and effective behavior

Source declarations, inherited declarations, trait/impl contributions,
generated arms and module-owned contributions enter linking as **declared
contributions**.

They are not themselves the effective route set of a receiver.

Conceptually:

```text
declared contributions
    + inheritance
    + applicable trait/impl contributions
    + generated behavior
    + conditional applicability
        ↓
candidate effective entry
        ↓
route admission/coherence/monotonicity
        ↓
published effective entry in DispatchWorld
```

Module functions remain scoped to their owning module and never merge merely
because another module uses the same source name.

- **ARCH-DECLARED-VS-EFFECTIVE.** Declaration records are inputs to linking;
  effective route sets are world-relative admitted products derived from them.
- **ARCH-EFFECTIVE-WORLD-OWNED.** Executable effective entries belong to an
  immutable published `DispatchWorld`.
- **ARCH-MODULE-ROUTES-OWNED.** Module-function contributions are partitioned by
  canonical module behavior identity.

## 6. Route-arm records

One route arm represents one callable declaration/implementation contribution
after any required receiver/world specialization.

The internal arm product must preserve the semantic equivalents of:

```text
RouteArm {
    declaration identity
    declaration route
    generic binder
    parameter pack
    result type
    holder/origin
    access metadata
    conditional guard/certificate, if any
    implementation identity
    implementation metadata
}
```

This is a conceptual inventory, not a prescribed Rust struct. Individual
fields may be normalized, shared or referenced through canonical tables.

Arm identity must not depend on canonical presentation order. An implementation
may assign dense world-local arm indices for efficient tables, but those
indices are not source or portable semantic identity.

- **ARCH-ARM-DECLARATION-IDENTITY.** Logical arm identity is anchored in the
  declaration/generated-arm semantic identity and instantiated contract, not
  its ordinal in a sorted vector.
- **ARCH-ARM-ORDINAL-LOCAL.** Dense arm ordinals are world/table-local
  representation and may change when the effective set changes.

## 7. Route heads are execution machinery

A multi-arm effective entry may have a runtime route head: a decision tree,
cache root, bytecode/native trampoline or equivalent executable selection
mechanism.

That head is deliberately below reflection identity.

```text
route arm        source/generated semantic implementation
route head       machinery for choosing an arm
```

A one-arm entry need not have a route head at all.

- **ARCH-ARM-HEAD-SEPARATE.** A route head never substitutes for an arm's
  declaration/Method identity.
- **ARCH-HEAD-NONPORTABLE.** Process-local route heads and decision trees are
  derived execution products and are not portable semantic identity.
- **ARCH-SINGLE-ARM-DIRECT.** One-arm entries may execute directly without
  materializing synthetic multi-arm machinery.

## 8. Generic fixing precedes arm selection

One routed call has one route-generic state `G`.

The kernel phase order is:

```text
resolve exact entry
    ↓
fix/infer G once
    ↓
substitute G through every candidate arm
    ↓
obtain runtime argument semantic types
    ↓
least-admitting-arm selection
```

Arm selection cannot pick a different `G`, and result context cannot feed
back into `G` inference.

Every adjacent capability that represents the same operation—Message,
Invocation, Method resolution, proxy mediation, Proceed/forward state—must
preserve already-fixed `G`.

- **ARCH-G-ONCE.** Generic fixing is one operation-level phase preceding
  selection.
- **ARCH-G-NO-ARM-BACKTRACK.** Selection never retries with alternative generic
  arguments.
- **ARCH-G-PRESERVED.** Once fixed, route generic state is carried unchanged
  through derived dispatch capabilities.

## 9. Admission and selection are separate phases

Route-set admission is a build/link/publication operation. Runtime selection
runs only over admitted sets.

Admission establishes at least the properties owned by `route-sets.md`:

- unique least admitting arm for every admitted runtime argument tuple;
- explicit meet coverage where unordered domains overlap;
- runtime-testable discriminating domains;
- result monotonicity;
- generic uniformity/rigidity;
- inheritance/impl coherence;
- deterministic semantic limits.

Runtime selection therefore does not perform coherence repair.

- **ARCH-ROUTE-ADMIT-BEFORE-EXECUTE.** An executable route set enters a
  published world only after route admission succeeds.
- **ARCH-RUNTIME-NO-COHERENCE-SEARCH.** Runtime dispatch selects within an
  admitted set; it never synthesizes meet arms, repairs ambiguity or interprets
  admission-budget exhaustion as a runtime type answer.

## 10. Selection kernel

For one exact receiver specialization, captured world, exact selector, fixed
`G`, and evaluated argument values, the conceptual algorithm is:

```text
entry = resolve(receiver, selector, world)
arms  = instantiate(entry.arms, G)
types = reify(argument values)
admitting = { arm | types <: arm.parameters }
selected = unique least arm under parameter-pack subtyping
invoke(selected)
```

Real implementations may test only discriminating slots and may use guarded
decision caches.

Selection uses certified semantic membership only. It cannot invoke arbitrary
user code as a type discriminator. Arguments have already been evaluated once
in source order before this phase.

Expected result types and implicit conversions are not selection inputs.

- **ARCH-SELECTION-SEMANTIC-TYPES.** Runtime discrimination uses canonical
  reified semantic argument types/membership tests.
- **ARCH-SELECTION-NO-USER-CODE.** Route discrimination cannot execute ordinary
  guest code.
- **ARCH-SELECTION-NO-RESULT.** Expected result context cannot choose an arm.
- **ARCH-SELECTION-NO-CONVERSION.** Implicit conversion is never overload
  discrimination.

## 11. Conditional contributions

A conditional contribution is represented as an arm/entry contribution plus a
guard product sufficient to decide applicability for the exact receiver
application under the captured world.

The guard must be suitable for deterministic runtime evaluation through the
semantic kernels. It is not an arbitrary closure supplied by guest code.

A false guard removes that conditional contribution before effective
selection. A true guard exposes the same declared target/contract that was
admitted for that condition.

Guard-sensitive caches must include or prove every receiver/generic/world fact
that affected the result.

- **ARCH-CONDITIONAL-GUARD-PRODUCT.** Conditional behavior is represented by
  semantic guard/certificate data, not an opaque user callable embedded in
  route-selection machinery.
- **ARCH-CONDITIONAL-SAME-SEMANTICS.** Static proof, runtime lookup, surface
  queries, family acquisition and reflection consume the same conditional
  applicability semantics.
- **ARCH-CONDITIONAL-CACHE-GUARDED.** Conditional cache entries are invalid
  outside the exact semantic facts under which their guard verdict was
  established.

## 12. Reserved root behavior

The behavioral kernel treats the closed reserved-root set from
`surfaces.md` as a distinguished implicit surface base.

Reserved entries remain operations on the receiving capability/proxy value.
Generated proxy/forwarding machinery does not synthesize target delegation for
them. Compiler-owned `is`, `===` and `understands` remain outside ordinary
surface entries entirely.

The architecture therefore has no separate "sacred selector" subsystem.

- **ARCH-ROOT-ONE-SOURCE.** Reserved/sealed/root-local behavior is derived from
  the accepted surface specification, not duplicated in a VM-private registry.
- **ARCH-ROOT-NO-DELEGATION-STUB.** Generated target-delegation stubs are formed
  only for routable extension entries.
- **ARCH-ROOT-NO-SACRED-LAYER.** No additional open-ended selector category may
  silently alter routability or interception.

## 13. Reflection consumes logical arms

Reflection enumerates admitted logical arms and route contracts, never
decision-tree nodes.

A `DynamicRoute.resolve*` query calls the same generic-fixing and least-arm
selection kernel as a normal send. It may return descriptive selection data;
executable Method acquisition remains a separate authority boundary.

Canonical most-specific-first arm ordering is a deterministic reflection/
presentation order. It does not turn ordinal position into identity.

- **ARCH-REFLECT-LOGICAL-ARMS.** Route reflection projects admitted logical arms
  and declarations, not physical heads/trampolines.
- **ARCH-REFLECT-SAME-SELECTION.** Reflective route resolution calls the shared
  route-selection kernel.
- **ARCH-REFLECT-ORDER-NONIDENTITY.** Canonical reflected ordering is not arm
  identity.

## 14. Bilateral operators are orchestration clients

A bilateral operator expression supplies an ordered list of exact-selector
candidate orientations according to `bilateral-operators.md`.

Each attempted orientation then enters the ordinary route kernel.

```text
operator orchestration
        ↓ candidate exact selector
ordinary entry/rest resolution
        ↓
ordinary G fixing
        ↓
ordinary least-arm selection
        ↓
ordinary implementation invocation
```

The operator subsystem may interpret the private `unsupported()` decline
outcome and move to another orientation, but it does not retry a less-specific
arm or define a second overload relation.

- **ARCH-BILATERAL-CONSUMER.** Bilateral dispatch orchestrates ordinary
  selector candidates and consumes the canonical route kernel.
- **ARCH-BILATERAL-NO-SECOND-OVERLOAD.** Candidate orientation priority never
  changes arm specificity/coherence inside an orientation.

## 15. Generated behavior integration

Generated proxy behavior must enter the same logical model:

```text
one physical trampoline per routable entry
one logical generated arm per exposed route arm
```

The physical trampoline may service many arms. Logical generated arms carry the
contracts/reflection identities required by the dispatch suite.

Transforming proxies first select in the mapped exposed route set; source-arm
provenance comes from the canonical mapping derivation, not reverse search.

- **ARCH-GENERATED-LOGICAL-ARMS.** Generated behavior contributes logical arms
  to the ordinary admitted route relation.
- **ARCH-TRAMPOLINE-NONIDENTITY.** Shared machine-code trampolines have no
  callable semantic identity.
- **ARCH-MAPPED-PROVENANCE.** Transforming behavior retains explicit
  source-to-mapped derivation evidence.

## 16. Required implementation interfaces

Physical APIs are implementation-defined, but all conforming implementations
need equivalent authorities for:

```text
resolve_entry(receiver_type, selector, world)
resolve_rest(surface_or_behavior, exact_selector, world)
fix_generics(entry, caller/fixed state)
instantiate_arms(entry, G)
select_arm(instantiated_set, runtime_argument_types)
project_surface(type, viewer, world)
project_route_set(entry, viewer/world context)
```

The first five operations form the executable behavioral kernel. Reflection,
families and mediation must call these authorities or mechanically share their
implementation.

## 17. Certification requirements

This slice is complete only when tests demonstrate at least:

1. static `Applies` coverage and runtime selection agree for the same admitted
   route sets;
2. direct send, Dynamic send, `DynamicRoute.resolve*` and Family activation
   select the same arm when supplied equivalent receiver/selector/G/argument
   facts;
3. symbolic rest declarations are stored/reflected once but exact calls retain
   their incoming selector;
4. one-arm entries execute without requiring a reflective/route-head heap
   object;
5. route-head optimization cannot change Method/reflection arm identity;
6. conditional behavior gives the same presence result in static/runtime/
   reflection paths under equivalent receiver/world facts;
7. reserved-root operations remain proxy-local and never gain generated target
   stubs;
8. bilateral operators select exactly the arm ordinary explicit sends would
   select for each attempted orientation;
9. generated proxy reflection reports logical arms rather than physical
   trampoline identity;
10. cache eviction or decision-tree rebuilding never changes selected-arm
    semantics.
