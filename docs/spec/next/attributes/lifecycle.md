# Attribute lifecycle, composition, and freezing

Status: **candidate normative specification for Telos NEXT**, 2026-11-19.

Semantic ownership: declaration-formation phase order, atomic plan composition, attribute stacking, publication, inheritance interaction, and the prohibition on late installation.

## 1. Formation boundary

A runtime-capable attribute is not a post-definition mutation mechanism. It is executable declaration formation.

The declaration has two relevant freeze points:

1. **structural freeze** — selectors, route arms, generic binders, argument/result contracts, component identities, explicit `deriving` requests, visibility and target categories are known;
2. **publication freeze** — layout, implementation transforms/providers, registrations and runtime interception topology have been validated and committed.

Nothing after publication may attach/remove an attribute or alter the products created by these phases.

**ATTR-FROZEN-INSTALLATION.** Runtime-modifying attributes are applied only during canonical declaration formation. Their installation effects are validated and committed atomically before publication. Once published, the declaration's applied attribute set, layout plan, provided implementation set, wrapper order, registration products and interception topology are immutable.

Runtime state inside the installed behavior remains ordinary mutable state where its type permits mutation.

## 2. Required phase order

The compiler processes one declaration closure in this order:

```text
P0 parse and resolve declaration syntax
  ↓
P1 form nominal identity, logical components, selectors and callable signatures
  ↓
P2 form explicit conformance / deriving requests and pending-body obligations
  ↓
P3 construct and type-check attribute values
  ↓
P4 preflight attribute applicability against typed targets
  ↓
P5 evaluate layout / implementation derivation plans
  ↓
P6 resolve compiler-owned trait derivations over logical state
  ↓
P7 validate supplied bodies, transformed bodies and route-set invariants
  ↓
P8 evaluate registration plans
  ↓
P9 evaluate dynamic-behavior bindings
  ↓
P10 compose plans, validate effects/access/finality/world obligations
  ↓
P11 atomically commit, freeze and publish
```

P1 is deliberately before attribute effects. This is what makes `ATTR-NO-ARBITRARY-MEMBERS` enforceable: there is already a closed set of canonical callable declarations for an attribute to reference.

P5 may alter physical layout and executable implementation, but it may not reopen P1.

## 3. Static attribute construction

Attribute constructor arguments are evaluated before any privileged hook runs. The result is a canonical static attribute value included in incremental dependency/fingerprint products.

```telos
@retry(maximum: retryPolicy.standardAttempts)
fetch(_ request: Request) -> Response { ... }
```

is valid only if `retryPolicy.standardAttempts` is statically reducible in the declaration context. A runtime setting cannot choose whether the interceptor exists.

A runtime setting can still influence the installed interceptor:

```telos
@featureGate(key: "new-ranking")
rank(_ query: Query) -> Results { ... }
```

Here the key is frozen, while the runtime handler reads the current feature-gate service on each call.

## 4. Plan evaluation is transactional

Each attribute hook writes into an uncommitted declaration transaction. Context operations record requests rather than mutating the live declaration.

After all hooks have run, the compiler validates the combined transaction. Failure of any attribute invalidates the declaration; no partial layout slots, bodies, registrations or interceptors become observable.

**ATTR-ATOMIC-PUBLICATION.** Attribute effects are all-or-nothing per declaration publication unit.

Examples of transaction failure:

- two attributes both provide the same pending body;
- two storage attributes claim the same storage target;
- a transform references a callable outside its context authority;
- a runtime handler would violate a target's effect/raise contract;
- a requested slot is illegal on data;
- a derivation no longer has lawful logical evidence;
- registration keys violate a framework's declared uniqueness rule.

## 5. Attribute order

Source order is semantic.

```telos
@logged
@retry(maximum: 3)
fetch(_ request: Request) -> Response { ... }
```

The first attribute is the outermost layer. For implementation transforms and dynamic interceptors this is equivalent to:

```text
logged(retry(original))
```

so one `logged` call surrounds the complete retry operation. Reversing source order gives per-attempt logging.

**ATTR-ORDER-OUTER-FIRST.** Attribute applications are composed from top to bottom as outer-to-inner wrappers. The rule is the same for implementation transforms and runtime interception.

Passive metadata retains source order for reflection but metadata consumers must define whether that order is semantically relevant to their own domain.

## 6. Same-tier conflicts

Composition is permitted only when plans have compatible authority.

### Hidden slots

Slot keys are scoped by exact attribute application identity, not globally by textual `#state`. Two unrelated attributes may both reserve `#state` without collision.

### Storage

Only one physical representation owns one exact storage target. Multiple representation attributes on the same target are rejected unless a future representation-composition protocol explicitly defines their product.

### Implementation transforms

Transforms stack in source order because each preserves the exact callable contract.

### Providers

Exactly one provider may satisfy one pending callable. A transform may wrap the resulting provided body if order and target legality permit it.

### Dynamic behavior

Interceptors stack in source order. They retain the same exact promised surface and typed Site/Arm semantics.

## 7. Layout before dynamic binding

Dynamic binding occurs after layout so a dynamic attribute can obtain a receiver-bound view of a slot it reserved during its layout phase.

```telos
data synchronized()
impl Attribute for synchronized {}

impl<S, C> LayoutDerive<S, CallableTarget<S, C>> for synchronized
  where C |= ArmOf<S>
{
  derive(_ target: CallableTarget<S, C>, _ context: LayoutContext<S, CallableTarget<S, C>>)
    -> LayoutPlan<CallableTarget<S, C>>
  {
    context.reserve<lock>(#lock)
    context.finish
  }
}

impl<S, C> DynamicBehavior<S, C> for synchronized
  where C |= ArmOf<S>
{
  bind(_ target: CallableTarget<S, C>, _ context: DynamicContext<S, C>)
    -> DynamicPlan<S, C>
  {
    context.intercept(
      synchronizedIntercept(context.boundLayout<lock>(#lock))
    )
  }
}
```

`boundLayout` succeeds only for a slot owned by the same exact attribute application. One attribute cannot guess another attribute's textual slot key.

## 8. Trait derivation ordering

Trait derivation consumes the logical declaration after attribute layout planning has established representation facts but before dynamic behavior is installed.

This ordering allows the compiler to know that a component is physically represented by, for example, an atomic word or packed bit range, while still deriving `Eq`/`Hash` from the component's logical type/value.

Hidden class slots never become derivation components. A storage adapter contributes a logical projection, not a new field.

Attributes do not invoke `deriving` themselves. See [deriving.md](deriving.md).

## 9. Inheritance

An attribute applied to a member belongs to that declared arm. Ordinary inheritance determines whether descendants inherit/reuse that behavior according to the same callable implementation rules as the underlying member.

The attribute metadata value itself is not automatically re-attached to a descendant declaration. Reflection distinguishes:

- declaration-owned attributes;
- inherited effective behavior whose implementation provenance includes an attribute;
- descendant-owned attribute applications.

A class-level `DynamicClassBehavior<S>` is bound against the class's effective interceptable surface at publication. A later descendant gets its own publication/formation process. The base attribute does not mutate the descendant after the fact.

## 10. External impl and link closure

Where an authorized external `impl` contributes behavior to a declaration, the publication unit must include all contributions required by the language's ordinary link/coherence model before class-wide attribute surface binding is frozen.

A class-wide attribute cannot mean "whatever methods somebody may add in the future". It means the effective surface admitted in the publication world for that declaration.

## 11. Generic declarations

An attribute on a generic declaration applies once to the canonical generic declaration and elaborates parametrically.

```telos
class cache<K, V> {
  @synchronized
  get(_ key: K) -> Option<V> { ... }
}
```

The compiler does not rerun arbitrary attribute source for every runtime specialization. It specializes the validated generic layout/implementation plan using ordinary generic substitution.

Any attribute constraint must therefore be expressible parametrically. A plan that requires `K |= Hash` must place that requirement in the applicable conformance or declaration constraints.

## 12. No first-use initialization of declaration topology

Declaration topology must not depend on the first instance, first call, load order, thread/fiber scheduling, reflection, or runtime registry state.

Lazy **runtime state** is fine:

```text
first call → initialize hidden cache state
```

Lazy **installation** is not:

```text
first call → decide whether method is wrapped     // invalid
```

## 13. Incrementality

An attribute application fingerprint includes at least:

- resolved attribute declaration identity;
- canonical static constructor arguments/value;
- exact target identity;
- selected protocol conformance identity;
- normalized layout/implementation/registration/dynamic plan;
- dependencies consumed by attribute elaboration;
- applicable derivation dependencies.

Cold and incremental compilation of the same semantic inputs must produce equivalent frozen plans.

## 14. Lifecycle invariants

| ID | Rule |
|---|---|
| ATTR-STRUCTURE-FIRST | callable/member structure is fixed before attribute effects |
| ATTR-ORDER-OUTER-FIRST | source order is outer-to-inner for wrappers/interceptors |
| ATTR-PLAN-TRANSACTION | contexts write an uncommitted plan |
| ATTR-ATOMIC-PUBLICATION | no partial attribute effect is published |
| ATTR-LAYOUT-BEFORE-DYNAMIC | layout exists before dynamic slots are bound |
| ATTR-DERIVE-LOGICAL | trait derivation observes logical state, never hidden physical slots |
| ATTR-GENERIC-ONCE | generic declarations elaborate one parametric plan |
| ATTR-FROZEN-INSTALLATION | no post-publication attach/remove/rebind/reinstall |
| ATTR-NO-FIRST-USE-TOPOLOGY | first runtime use cannot decide declaration topology |
