# Attribute lifecycle, composition, and freezing

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

Semantic ownership: declaration-formation order, pending-provider admission,
transactional plan composition, attribute stacking, generic elaboration,
freezing and publication.

## 1. Two freeze points

Attribute execution is declaration formation, not class reopening.

A declaration passes through:

1. **structural freeze** — nominal identity, components/fields, selectors,
   route declarations, generic binders, callable contracts,
   visibility/finality and explicit derivation requests are fixed;
2. **publication freeze** — validated layout, implementation, registration and
   declaration-mediation plans are committed.

No attribute may alter either frozen product after publication.

**ATTR-FROZEN-INSTALLATION.** Applied attribute values, layout plans,
implementation transforms/providers, registration products and mediation
topology are immutable after publication.

Runtime state owned by resulting code may remain mutable.

## 2. Canonical phase order

```text
P0 parse source
  ↓
P1 form nominal declarations, logical state and callable declaration schemas
  ↓
P2 form route declarations, explicit conformance/deriving requests
   and declaration-only body obligations
  ↓
P3 resolve/type-check attribute values and statically materialize every value required by a privileged/static consumer
  ↓
P4 form legal target views, choose each application's unique most-specific
   privileged-protocol target, and identify body obligations eligible for
   providers
  ↓
P5 evaluate LayoutDerive plans
  ↓
P6 perform compiler-owned nominal derivations over logical state
  ↓
P7 evaluate ImplementationDerive plans
   and require deferred pending bodies to be satisfied
  ↓
P8 validate effective implementations and ordinary route/access/finality rules
  ↓
P9 evaluate RegistrationDerive plans
  ↓
P10 evaluate DynamicBehavior / DynamicClassBehavior plans
  ↓
P11 validate the combined transaction, freeze and atomically publish
```

The structural phase uses declaration schemas, not runtime selected-arm
evidence. In particular a generic method has one canonical declaration target
even though later calls may instantiate different route generic arguments and
arrive through different caller surfaces.

## 3. Pending-provider preflight

Current Telos rejects a declaration-only member of an ordinary concrete class
when it has no executable/native implementation.

Provider attributes extend that point narrowly.

At P4 the compiler resolves privileged applicability before executing any
hook. A callable may expose a general `CallableTarget<R,A,Out>` view plus
specialized views such as `GetterTarget<R,T>`. The compiler selects the
unique most-specific applicable view for that attribute/protocol phase.
Incomparable applicable views are rejected as
`attribute.target-ambiguous`.

Missing-body rejection is deferred only when:

- an attribute is attached directly to that callable;
- exactly one applicable `ImplementationDerive` conformance can potentially
  provide the compiler-created pending target;
- the callable is an ordinary concrete class/inherent declaration rather than
  a trait/protocol abstract requirement;
- no existing body/native/foreign/intrinsic implementation already satisfies
  it.

P7 must produce exactly one body. Failure emits the ordinary missing-
implementation result with provider provenance.

This keeps body provision closed over source-declared APIs.

## 4. Static attribute construction

Outer attribute applications use the ordinary Telos call-argument Pack grammar
as amended by [construction-and-constants.md](construction-and-constants.md):

```telos
@retry(every: 13s, maximum: 5)
fetch(_ request: Request) -> Response { ... }

@featureGate(key: "new-ranking")
rank(_ query: Query) -> Results { ... }
```

Every application selected by a privileged publication consumer must first
reduce to one closed static value under the ordinary static-evaluation rules.
Passive metadata with no privileged/static consumer may retain the existing
runtime-materialization lane.

Failure to reduce privileged configuration is
`attribute.non-static-configuration`; it never falls back to passive
attachment.

Privileged protocol hooks themselves are compiler-staged ordinary methods, not
source-level `const` requirements. Their bodies use the normal static
expression subset plus exact compiler-issued context effects. Runtime services
may be consulted only by the runtime behavior installed by the frozen plan.

## 5. Transactional planning

Every privileged context writes an uncommitted declaration transaction.

A hook cannot mutate a live method table or class descriptor while it runs.
After all phase-local plans are produced, the compiler validates their
composition. Any failure aborts the whole declaration publication.

Examples:

- two providers claim one pending body;
- two storage representations claim one logical storage target;
- one implementation transform names a target outside its scoped authority;
- hidden mutable state is requested for allocation-identity-free data;
- a nominal derivation is unlawful for the declaration's logical state;
- a dynamic plan names a declaration that is not interceptable;
- a framework registration violates its own duplicate-key rules.

**ATTR-ATOMIC-PUBLICATION.** No partial attribute product is observable.

## 6. Tier precedence and source order

Attribute source order is retained globally for reflection/diagnostics, but
executable composition has **fixed phase precedence**.

The effective call path is:

```text
declaration dynamic-mediation chain
  ↓
effective implementation-transform chain
  ↓
provided/source/derived base implementation
```

A runtime declaration interceptor therefore always surrounds the effective
implementation body. Source order cannot move an implementation transform
outside runtime mediation.

Within one executable tier, source order is outer-to-inner.

For two dynamic attributes:

```telos
@timed
@retry(every: 13s, maximum: 5)
fetch(_ request: Request) -> Response { ... }
```

the dynamic chain is:

```text
timed(
  retry(
    effective implementation
  )
)
```

Reversing those two dynamic attributes changes the runtime policy.

Likewise, two `ImplementationDerive` transforms applied to the same body stack
top-to-bottom as outer-to-inner transforms.

For attributes in different tiers:

```telos
@timed
@computed
value -> Value = compute()
```

and:

```telos
@computed
@timed
value -> Value = compute()
```

both place `@timed` runtime mediation outside the computed getter's
implementation transform. The source order remains observable metadata but
does not override phase precedence.

**ATTR-TIER-PRECEDENCE.** Dynamic declaration mediation surrounds the effective
implementation chain.

**ATTR-ORDER-WITHIN-TIER.** Within one executable tier, source order is
outer-to-inner.

Passive metadata retains source order for reflection. A metadata consumer
decides whether that order matters to its own domain.

## 7. Phase-specific conflict rules

### Layout

- slot keys are scoped by exact attribute application identity;
- unrelated applications may both use textual `#state`;
- one exact logical storage target has at most one physical representation
  owner;
- data cannot acquire identity-sensitive receiver-local hidden state.

### Implementation

- transforms may stack in source order within the implementation tier when
  each preserves the same declaration contract;
- exactly one provider may satisfy one pending body;
- a transform may wrap a provided body only when target policy/source order
  admit it;
- an attribute may read only layout slots reserved by that same application.

### Registration

Registration is orthogonal to implementation/wrapper order. Registry duplicate
semantics are not dispatch route-set semantics.

### Dynamic behavior

Declaration interceptors stack in source order within the dynamic tier. Each
activation receives a hidden next-cursor, so its repeatable `proceed()` enters
the next inner mediator (or the effective implementation after the last one)
without rediscovering the current or outer mediators. They remain polymorphic
over the runtime caller surface `S`; source order does not freeze a surface.

## 8. Layout before runtime state access

A stateful declaration attribute may reserve state at P5 and obtain an opaque
dynamic slot handle at P10:

```telos
data synchronized()
impl Attribute for synchronized {}

impl<R, A: CompletePack<Type>, Out>
  LayoutDerive<R, CallableTarget<R, A, Out>>
  for synchronized
  where CallableTarget<R, A, Out> |= StatefulLayoutTarget<R>
{
  deriveLayout(
    _ target: CallableTarget<R, A, Out>,
    _ context: LayoutContext<R, CallableTarget<R, A, Out>>,
  ) -> Unit {
    context.reserve<Lock>(#lock)

  }
}

impl<R, A: CompletePack<Type>, Out>
  DynamicBehavior<R, CallableTarget<R, A, Out>>
  for synchronized
{
  bind(
    _ target: CallableTarget<R, A, Out>,
    _ context: DynamicContext<R, CallableTarget<R, A, Out>>,
  ) -> Unit {
    context.intercept(
      synchronizedIntercept<R>(context.layout<Lock>(#lock))
    )
  }
}
```

The returned `DynamicLayoutSlot<R,Lock>` cannot identify a receiver by
itself. Runtime `DeclarationInvocation<R,S,Site,Arm>` supplies the opaque
host proof needed to resolve the receiver-local cell.

## 9. Nominal derivation order

Layout planning precedes compiler-owned nominal derivation validation so representation
eligibility is known. Syntactic `deriving` request expansion may run earlier as
ordinary declaration formation, provided semantic validation consumes only
**logical declaration state**, never attribute slots or physical representation
bytes.

Implementation derivation follows nominal derivation. It may transform a
derivation-owned callable only when that derivation's owner explicitly permits
the target; it cannot decide whether conformance exists.

## 10. Inheritance

A member attribute belongs to the declaration where it is written. Ordinary
inheritance decides which declaration/implementation becomes effective in a
descendant.

Reflection distinguishes:

- attributes owned by the source declaration;
- inherited effective behavior whose provenance includes an attribute;
- attributes applied by the descendant itself.

A class-wide dynamic plan is formed over the effective interceptable
declarations in that class's publication closure. A descendant gets its own
publication transaction. The base declaration is never mutated later.

## 11. External impl and publication closure

Where Telos admits external inherent/conformance contributions, class-wide
attribute planning observes exactly the declarations admitted by the ordinary
link/coherence publication model.

`interceptAll` does not mean “whatever someone might install later”.
Attributes introduce no runtime reopening mechanism.

## 12. Generic declarations

A generic declaration elaborates one parametric attribute plan.

```telos
class cache<K, V> {
  @synchronized
  get(_ key: K) -> Option<V> { ... }
}
```

The canonical target records the declaration schema:

```text
host       cache<K,V>
arguments  Pack<K>
result     Option<V>
```

Later exact applications/substitutions instantiate that validated plan through
ordinary generic machinery. Arbitrary attribute source is not rerun for every
runtime specialization.

## 13. Runtime surface variability

One decorated nominal declaration may be called through several certified
surfaces.

Dynamic installation therefore freezes the **declaration target**, not one
`S`. Each mediated runtime activation supplies its actual
`DeclarationInvocation<R,S,Site,Arm>`.

This preserves:

- viewer-relative surface authority;
- actual caller Site evidence;
- actual selected Arm evidence;
- fixed route generic arguments;
- declaration-specific repeatable next-cursor semantics;
- accepted fresh-send semantics for explicit forwarding.

Route/Arm selection occurs before declaration mediation. A declaration
`proceed()` does not repeat route selection; it advances from the mediator's
frozen next-cursor into the remaining declaration chain and then the effective
implementation.

## 14. No first-use topology

Runtime laziness is allowed for state:

```text
first call → initialize hidden cache/breaker/reactive state
```

It is forbidden for declaration topology:

```text
first call → decide whether interceptor exists       // invalid
first instance → add hidden storage                  // invalid
config reload → attach @retry                        // invalid
```

## 15. Incremental/artifact identity

A frozen attribute product fingerprint includes at least:

- resolved attribute declaration identity;
- canonical static attribute value;
- canonical nominal target identity and declaration schema;
- selected privileged-protocol conformance identity;
- normalized phase plan;
- static dependencies observed during elaboration;
- relevant nominal derivation dependencies.

Cold, incremental and artifact-loaded builds of equivalent semantic inputs
must reconstruct equivalent plans independent of process-local IDs or map
iteration order.

## 16. Lifecycle invariants

| ID | Rule |
|---|---|
| ATTR-STRUCTURE-FIRST | nominal declaration schemas are fixed before privileged effects |
| ATTR-TARGET-MOST-SPECIFIC | each application/protocol phase selects one unique most-specific legal target view |
| ATTR-PENDING-PREFLIGHT | missing-body rejection is deferred only for a uniquely applicable provider candidate |
| ATTR-TIER-PRECEDENCE | dynamic mediation surrounds the effective implementation chain |
| ATTR-ORDER-WITHIN-TIER | source order is outer-to-inner within one executable tier |
| ATTR-PLAN-TRANSACTION | privileged contexts write private plan state |
| ATTR-ATOMIC-PUBLICATION | no partial plan publishes |
| ATTR-LAYOUT-FIRST | later phases may use only approved layout products |
| ATTR-DERIVE-LOGICAL | nominal derivation consumes logical state |
| ATTR-DECL-SURFACE-SEPARATE | publication targets nominal declarations; caller surface evidence is runtime call evidence |
| ATTR-GENERIC-ONCE | generic declarations elaborate one parametric plan |
| ATTR-FROZEN-INSTALLATION | no late attach/remove/rebind/reinstall |
| ATTR-NO-FIRST-USE-TOPOLOGY | runtime first use cannot change declaration topology |
