# Telos Buildwork — P0 Architecture Closure Requirements

> **Specification migration note (2026-11-16).** Historical references below to
> `docs/work/history/buildwork/ratified/core-traits.md` / `core-traits.md` now resolve
> semantically to [the authoritative trait corpus](../../../../spec/lang/traits/README.md)
> and its [migration-status appendix](../../../../spec/lang/traits/migration-status.md).
> Historical `core-errors.md` references resolve to
> [diagnostics](../../../../spec/lang/diagnostic/README.md), especially the
> [planned taxonomy](../../../../spec/lang/diagnostic/planned-taxonomy.md) and
> [migration status](../../../../spec/lang/diagnostic/migration-status.md). The old
> filenames are retained in historical prose/quoted evidence intentionally.


**Status:** architecture-blocking requirements analysis

**Repository:** `telos-lang/telos`

**Repository baseline inspected:** `main` at `ba7b630c1c014923b36caa73958538255462bf41`

**Inspection date:** 2026-11-07

**Scope:** seven P0 findings from the ratified buildwork audit

**Authorities compared:** `docs/work/history/buildwork/ratified`, current normative `docs/specs`, and current compiler/semantic/runtime source

---

# 1. Executive conclusion

The seven P0 findings are semantic blockers, not implementation polish.

| ID | Finding | Failure if unresolved |
|---|---|---|
| P0-01 | Conditional surface/runtime dispatch semantics | static surface and runtime behavior can disagree for applied generic types |
| P0-02 | Hash key relation, especially composite `Float` | `Hash` can exist without a valid compositional key equivalence |
| P0-03 | Final-method interception through protocol views | `final` can be bypassed by erasing the target to a protocol |
| P0-04 | Proxy `Surface` reification vs exact physical type | `TypeDescriptor.of` claims exactness while returning an attenuated view |
| P0-05 | Global arm/world-age model | loading/reloading has no complete temporal semantics |
| P0-06 | `Method.bind` loses exact arm | exact Method silently widens into a multi-arm family |
| P0-07 | Dynamic `G` inference order | `ROUTE-INSTANTIATE-FIRST` contradicts per-arm Dynamic inference |

The central recommendation is to ratify one live-dispatch pipeline:

```text
published DispatchWorld
        ↓
exact receiver runtime type / specialization
        ↓
selector lookup
        ↓
conditional applicability filtering
        ↓
one effective route set
        ↓
fix G once
        ↓
substitute G in all arms
        ↓
runtime argument-type admission
        ↓
least admitting arm
        ↓
invoke
```

Static typing, Dynamic entry checking, family activation, proxy stubs, `Proceed`, reflection and caches must agree with this ordering.

Two other decisions are equally important:

1. **Hashing needs a first-class compositional key-equivalence contract.** “Use `==`, except top-level numbers use SameValueZero” is not closed under `data` composition.
2. **A proxy's static surface and exact runtime type are distinct facts.** `Proxy.of` may return a protocol/surface type statically, while `TypeDescriptor.of(proxy)` must denote the synthesized proxy runtime type.

---

# 2. Evidence basis

## 2.1 Ratified buildwork

The contradictions primarily span:

```text
docs/work/history/buildwork/ratified/
├── core-traits.md
├── final-members.md
├── methods.md
├── reflection.md
├── reified-types.md
├── route-sets.md
├── surfaces.md
├── typed-dispatch.md
└── typed-interception.md
```

At the inspected revision, the buildwork decision log still ends at `BW-132`.

## 2.2 Current normative specs

Important current-language precedents:

- `docs/spec/lang/dispatch/README.md`: ordinary dispatch observes current behavior when the operation is performed; behavior caches must be invalidated/versioned after mutation.
- `docs/spec/lang/numeric/numeric-types.md`: keyed collections use a SameValueZero-style relation for numeric keys, distinct from ordinary `==`.
- `docs/spec/lang/reflection/runtime-typing.md`: runtime class, static type judgment and reified type form are distinct facts.
- `docs/spec/lang/objects/impl.md`: Telos already has receiver-specialized/conditional impl machinery.

## 2.3 Current implementation

The current compiler/runtime already contains useful authorities:

- `telos-semantic/src/dispatch.rs`:
  - `ConditionalDispatchSelection`;
  - `ConditionalSelectedCallCapability`;
  - `ResolvedDispatch.conditional`;
  - `ResolvedDispatch.conditional_capability`.
- Its source comments explicitly say consumers may carry the selected conditional evidence through lowering but **must not rerun the domain matcher**.
- `telos-core/src/modules/semantic_lowering.rs` carries conditional invocation/environment recipes into execution.
- `telos-core/src/primitive/ordered_hash.rs` centralizes keyed collection lookup:
  - top-level numeric keys use SameValueZero;
  - other keys use Telos `==`.
- VM dispatch already has behavior-version/cache-invalidation infrastructure.

The P0 design should reuse these mechanisms rather than create parallel semantic authorities.

---

# 3. Dependency graph

```text
P0-05 global world model
       │
       ├──────────────┐
       ▼              ▼
P0-01 conditional   P0-03 final/proxy
dispatch            interception
       │              │
       ▼              ▼
P0-07 Dynamic G     P0-04 proxy exact type

P0-06 Method.bind
    depends on route-arm identity but can be fixed independently.

P0-02 Hash/key relation
    is a separate algebraic correctness problem.
```

Recommended ratification sequence:

1. global dispatch world;
2. conditional exact-receiver dispatch;
3. Dynamic set-level `G`;
4. finality through proxies;
5. exact generated proxy type;
6. exact `Method.bind`;
7. compositional key equivalence.

P0-02 can proceed in parallel.

---

# 4. P0-01 — Conditional surface/runtime dispatch semantics

## 4.1 Ratified contradiction

`surfaces.md` says an applied type's surface contains exactly those conditional members whose `where` clauses hold at its actual type arguments. It also states `SURF-REIFIED-AGREES`: for a ground type, runtime surface reflection agrees with the static surface for the same viewer.

`route-sets.md` adds:

```text
ROUTE-CONDITIONAL-GUARD:
a conditional arm is a candidate only when its where clause holds at the
receiver's reified type arguments.
```

Therefore behavior cannot be determined solely from:

```text
receiver nominal class + selector
```

because different applied types can share one nominal behavior class:

```text
Box<Int>     // condition true
Box<String>  // condition false
```

The effective runtime key must include the exact receiver specialization.

## 4.2 Current implementation precedent

Current semantic dispatch already models conditional applicability as explicit proof-bearing evidence.

Conceptually:

```rust
ConditionalDispatchSelection {
    impl_id,
    callable,
    declaring_owner,
    side,
}

ConditionalSelectedCallCapability {
    selection,
    applicability,
}
```

The current architecture explicitly forbids downstream consumers from rerunning the source-domain matcher.

Buildwork should preserve this principle:

> **Conditional applicability is canonical semantic evidence carried into lowering/runtime, not an unconditional class-table installation and not a second VM constraint solver.**

## 4.3 Required distinction

Buildwork must separate:

### Viewer-relative proof surface

```text
Surface(T, viewer)
```

Controls what a source module may prove/name/reflect.

### Executable runtime behavior

```text
Effective(T_exact, DispatchWorld)
```

Controls which linked implementation contributions are actually applicable to the exact runtime specialization.

Viewer/import visibility must not change arm selection for an otherwise identical already-linked runtime send.

## 4.4 Recommended runtime phase order

```text
1. capture operation DispatchWorld W
2. recover exact receiver type V
3. locate nominal selector family/head
4. filter conditional contributions using V and W
5. form one effective selector entry/route set
6. fix G
7. substitute G
8. select least arm by runtime argument types
9. invoke
```

This refines `ROUTE-RECEIVER-FIRST`:

> The receiver's exact runtime specialization fixes the effective route set. The nominal class may locate the candidate family, but it is not sufficient to decide conditional applicability.

## 4.5 One-arm conditional members

This is not only a route-set issue.

For:

```telos
impl<T> Box<T> where T |= Show {
  render() -> String { ... }
}
```

a Dynamic send on `Box<Opaque>` must not invoke `render` simply because the shared nominal `Box` class has a method entry.

If conditional filtering removes every contribution for the selector:

```text
effective selector absent
→ terminal selector miss / dNU
```

It is not:

```text
selector exists but no arm admits
→ TypeError
```

That distinction is required by `DSP-DNU-ONLY-ON-MISS`.

## 4.6 Proven static sends

When the checker proves a conditional member, lowering should carry its canonical selection/applicability evidence.

The runtime may instantiate the certified environment, but must not:

- rescan source impls;
- infer impl identity from selector names;
- rerun generic proof search;
- use import order as a dispatch rule.

## 4.7 Dynamic sends

Dynamic sends have no static selected conditional capability, so the runtime needs precompiled guard metadata.

Requirements:

- exact receiver type is ground;
- guard evaluation uses canonical runtime type/conformance environments;
- it returns deterministic yes/no for admitted ground programs;
- it executes no arbitrary user code;
- it is generated from the same semantic condition representation as the checker.

If a condition cannot be represented/decided at runtime, that conditional form cannot participate in Dynamic runtime dispatch yet.

## 4.8 Candidate ordering

Conditional applicability is filtered **before** `G` inference and arm least-selection:

```text
linked selector contributions
→ exact receiver guard filtering
→ effective route set
→ G
→ argument admission
→ least arm
```

A false conditional guard is not an argument mismatch.

## 4.9 Linkage, visibility and access

To remain consistent with `ROUTE-GLOBAL-ARMS`:

- linkage/world membership determines whether a contribution exists;
- exact receiver conditions determine applicability;
- ordinary access rules determine whether selected behavior is callable;
- viewer/import visibility controls static proof and reflection;
- import differences do not alter runtime arm choice among already-linked effective behavior.

Do not make the caller's reflection viewer part of runtime arm selection.

## 4.10 Cache requirements

A conditional dispatch cache must distinguish exact specializations even when their nominal class is identical.

Minimum logical guard:

```text
DispatchWorld
exact receiver TypeId/specialization
selector
```

Argument-TypeId routing adds another layer later.

## 4.11 Required invariants

```text
COND-EXACT-RECEIVER
    Conditional runtime behavior is specialized by exact reified receiver type.

COND-ONE-AUTHORITY
    Static lookup, lowering, runtime guard and reflection consume one canonical
    conditional-domain representation.

COND-PROVEN-CARRIES-EVIDENCE
    Proven conditional sends carry selected applicability evidence; runtime
    does not re-solve source constraints.

COND-DYNAMIC-GUARD
    Dynamic dispatch evaluates precompiled canonical guards over exact ground
    receiver specialization.

COND-GUARD-BEFORE-ROUTE
    Applicability filtering precedes G fixation and least-arm selection.

COND-ABSENT-IS-MISS
    If filtering removes every contribution, the selector is absent for that
    exact receiver and terminal-miss semantics apply.

COND-VIEW-NOT-SELECTION
    Viewer/import visibility affects proof/reflection, not runtime arm choice.

COND-CACHE-EXACT
    Conditional dispatch caches are guarded by exact receiver specialization
    and world.
```

## 4.12 Verification

Test:

```text
same nominal class with condition true/false
typed proven send
Dynamic send
unconditional fallback + conditional specialization
two viewers/import sets
reflection agreement
Family/bound-family paths
proxy/proceed paths
alternating specialization cache hits
```

---

# 5. P0-02 — Hash key relation must be compositional

## 5.1 Why the current rule is unsound

`core-traits.md` currently defines the collection key relation conceptually as:

```text
≈ = ==
except numbers use SameValueZero
```

It also deliberately permits:

```text
Float |= Hash
Float !|= Eq
```

and derives `Hash` for Data when every component is `Hash`.

So this may be legal:

```telos
data Point(x: Float, y: Float)
```

with:

```text
Point |= Hash
Point !|= Eq
```

But `Point` itself is not a top-level Number. If its key comparison falls back to ordinary structural `==`, a component NaN makes:

```text
Point(NaN, 1) == Point(NaN, 1)
```

false.

A hash key relation that is not reflexive is invalid.

The same compositional issue appears for signed zero and cross-numeric representations.

## 5.2 Current runtime confirms the issue

`telos-core/src/primitive/ordered_hash.rs` currently behaves conceptually as:

```text
if either top-level key is numeric:
    SameValueZero
else:
    send ==
```

This works for direct numeric keys, but cannot recursively apply SameValueZero to Float components inside a nonnumeric Data key.

The buildwork derived-Hash model therefore outruns the current key-equality architecture.

## 5.3 Required semantic product

Every valid Hash key type needs both:

```text
KeyEquivalent(a,b)
KeyHash(a)
```

with:

```text
KeyEquivalent(a,b) ⇒ KeyHash(a) == KeyHash(b)
```

Hash-table semantics cannot be defined from a hash function alone.

## 5.4 Recommended compositional rules

### Numbers

```text
KeyEquivalent = canonical numeric SameValueZero
KeyHash       = canonical SameValueZero-compatible numeric hash
```

This includes cross-representation Int/Float/LargeInt classes.

### Lawful Eq + Hash values

Where a type's Hash contract explicitly agrees with lawful Eq:

```text
KeyEquivalent(a,b) = (a == b)
```

### Identity-derived Hash classes

```text
KeyEquivalent = same allocation
KeyHash       = identity hash
```

### Data

For the same exact Data type/case:

```text
KeyEquivalent(x,y)
    iff corresponding components are KeyEquivalent

KeyHash(x)
    = structural combination of component KeyHash values
```

It must not use ordinary component `==` for Hash-but-not-Eq components.

## 5.5 Hash conformance must carry key-equivalence evidence

The precise source syntax can remain open, but semantically each `Hash` witness must contain or imply a canonical key-equivalence witness.

Possible surfaces:

1. public companion `KeyEq` capability;
2. hidden conformance witness attached to `Hash`;
3. compiler-known bridge from lawful Eq plus special built-ins/derived Data.

Recommendation:

> Ratify the hidden semantic witness first. If it cannot be represented cleanly in Telos's conformance model, expose a small `KeyEq` capability rather than retaining an unsound implicit rule.

Do not let Map/Set own a list of special cases.

## 5.6 Derived Hash

Change the semantic meaning of:

```text
D derives Hash when every component derives Hash
```

to:

```text
D derives a complete key witness when every component provides a complete key
witness; both key equivalence and hash compose structurally.
```

## 5.7 Explicit user Hash

A user-defined Hash must have a defined key relation.

Acceptable policy options:

- derive key equivalence from lawful Eq where applicable;
- require an explicit companion key-equivalence witness for Hash-without-Eq;
- compiler-provide special witnesses for kernel numeric types.

What is not acceptable is “Hash exists, so collections guess the equality relation from runtime category”.

## 5.8 `any Hash`

Heterogeneous `any Hash` keys require the key witness to survive existential erasure.

The semantic comparison operation must therefore be callable with heterogeneous exact values and decide whether they belong to the same key class.

This reinforces that key equality is part of Hash evidence, not a static-only rule.

## 5.9 Numeric hash agreement

The current runtime source also exposes a numeric implementation hazard for some large cross-representation numeric values. The P0 contract must require:

```text
same SameValueZero key class
→ exactly same key hash
```

for every numeric runtime representation.

## 5.10 Keep three relations distinct

```text
==   ordinary semantic equality
===  exact/indistinguishability relation
≈k   keyed-collection equivalence
```

They may coincide for a type but are not globally identical.

## 5.11 Required invariants

```text
KEY-EQUIVALENCE
    Every valid Hash witness defines a total key-equivalence relation.

KEY-EQUIVALENCE-LAW
    Key equivalence is reflexive, symmetric and transitive.

KEY-HASH-AGREE
    Key-equivalent values have identical key hashes.

KEY-NUMERIC-SVZ
    Numeric key equivalence is canonical SameValueZero across representations.

KEY-DATA-COMPOSES
    Derived Data key equality/hash recursively use component key witnesses.

KEY-HASH-WITNESS
    Keyed collections consume canonical key evidence rather than own category
    special cases.

KEY-EXISTENTIAL
    any Hash preserves enough evidence for heterogeneous key comparison.

KEY-NO-EQ-CONFLATION
    Key equivalence does not redefine public == or ===.
```

## 5.12 Verification

At minimum:

```text
NaN/NaN
+0/-0
Int/Float same mathematical key
large numeric cross-representation boundaries
Point(NaN, 1)
Point(+0, 1) vs Point(-0, 1)
nested Tuple/Record/Data containing Float
sum payload containing Float
any Hash heterogeneous keys
identity-derived keys
custom Eq+Hash class
```

Every positive key-equivalence pair must assert equal hashes.

---

# 6. P0-03 — Final interception must survive protocol erasure

## 6.1 Direct contradiction

`final-members.md` says final behavior cannot be replaced/intercepted.

`typed-interception.md` says finality is read from `T`'s surface and explicitly notes that a protocol-typed target has no final entries.

Therefore:

```telos
class C {
  final m() -> Int { ... }
}

protocol P { m() -> Int }

let x: P = C()
Proxy.of(x, via: interceptor)
```

can make `m` interceptable merely by erasing the target to `P`.

That violates the semantics of finality.

## 6.2 Correct authority

The static/requested surface controls:

```text
which selectors the proxy exposes
their visible call types
```

The exact target's effective runtime implementation controls:

```text
whether interception is allowed
```

Required rule:

> Proxy execution checks finality against the exact target's effective selector entry in the operation's DispatchWorld, never solely against the static/protocol surface.

## 6.3 Ordinary interceptor

For an existing proxy stub:

```text
target entry final
    → bypass handler and send directly to target

target entry not final
    → ordinary interception
```

This applies through nominal, protocol, existential and structural target views.

## 6.4 Meaning of `Intercepted<S>`

Recommended interpretation:

> `Intercepted<S>` describes the type of calls that may be delivered to the handler. It does not guarantee that every representable key is delivered.

Runtime finality may attenuate the actual delivered subset.

This keeps protocol-typed handlers useful while preserving finality.

## 6.5 Transformers

Transforming proxies are stricter.

If:

```text
source m -> R
mapped m -> F<R>
```

but the target's exact `m` is final, bypassing the transformer yields `R`, not necessarily `F<R>`.

Therefore proxy creation must validate final entries:

> Every exact target-final entry must be preserved by the transformed surface strongly enough that direct bypass satisfies the advertised transformed contract. Otherwise construction fails.

The simplest safe initial rule is exact route preservation for final entries.

## 6.6 No metadata leak required

Enforcing target finality does not require exposing concrete target finality through a protocol's public reflection.

The generated proxy/runtime can enforce bypass internally.

## 6.7 World interaction

Finality is evaluated in the send's world.

A proxy cannot keep stale “intercept” policy after a new world makes the effective target entry final.

World/generation guards or regenerated proxy policy are required.

## 6.8 Required invariants

```text
FIN-TARGET-EFFECTIVE
    Proxy finality is determined from exact target effective behavior.

FIN-VIEW-CANNOT-ERASE
    Protocol/existential/structural views cannot make final behavior interceptable.

FIN-HANDLER-POTENTIAL
    Intercepted<S> types possible handler calls; finality may bypass a key.

FIN-TRANSFORM-PRESERVES
    Transforming proxies preserve runtime-final entries or construction fails.

FIN-PROXY-WORLD
    Final-bypass policy is valid for the current behavioral world/generation.
```

---

# 7. P0-04 — Proxy static surface is not its exact runtime type

## 7.1 Ratified contradiction

`reified-types.md` states:

```text
REIFY-EXACT:
TypeDescriptor.of(v) is the exact runtime type of v.
```

`typed-interception.md` says:

```text
Proxy.of returns T::Surface, not T
proxy is synthesized as a non-inheritable class
```

but then states:

```text
TypeDescriptor.of(proxy) = Surface(...)
```

That conflates:

```text
static/result view type
exact generated runtime type
```

## 7.2 Current normative precedent

`docs/spec/lang/reflection/runtime-typing.md` explicitly distinguishes:

```text
value.class       live runtime class used for dispatch
value : T         static semantic judgment
t : Type          reified type form
```

Buildwork should retain this separation.

## 7.3 `Behavior.hasInstance` coherence

`reflection.md` defines `hasInstance` in terms of `TypeDescriptor.of`.

If `proxy.class` denotes generated class `G` while `TypeDescriptor.of(proxy)` is only `Surface(P)`, exact class membership can become incoherent.

An exact-type API must agree with the generated runtime class.

## 7.4 Recommended model

Keep:

```telos
Proxy.of(...) -> T::Surface
```

as the static result type.

But:

```text
TypeDescriptor.of(proxy)
    = exact generated proxy runtime type G
```

with:

```text
G <: T::Surface
```

The proxy is not nominally `T`.

## 7.5 Representing generated types

Two viable designs:

### Generated internal TypeConstructor

Widen `TypeConstructor` to include source-less generated runtime declarations.

### Explicit generated descriptor

Conceptually:

```telos
TypeDescriptor::Generated(
  identity: GeneratedTypeIdentity,
  surface: SurfaceDescriptor,
)
```

Recommendation: use an explicit generated-runtime type identity unless the TypeConstructor contract is intentionally widened.

Do not pretend the exact type is just `Surface`.

## 7.6 Reinterpret `REFL-NO-UNWRAP`

After the fix:

> Exact reflection identifies the generated proxy type, but reflection of that type exposes only safe synthesized proxy metadata/stubs. It never exposes the target, interceptor or continuation captures.

Attenuation is enforced by the proxy's actual generated behavior, not by falsifying exact reification.

## 7.7 Required membership facts

```text
p is target nominal T        → false
p is required protocol P     → true when G::Surface <: P
p.class.hasInstance(p)       → true
TypeDescriptor.of(p)         → G
G.surface(...)               → proxy-safe synthesized surface
```

## 7.8 Generated-type sharing

Many proxies with the same synthesis inputs may share one generated type/class.

Target object identity should not be part of the generated class TypeId.

World/finality-sensitive synthesis inputs must be guarded or included.

## 7.9 Required invariants

```text
PROXY-STATIC-SURFACE
    Proxy constructors return the requested surface/protocol statically.

PROXY-EXACT-GENERATED
    TypeDescriptor.of(proxy) is the exact generated runtime type.

PROXY-GENERATED-SUBTYPE
    Generated proxy type is a subtype of the promised surface.

PROXY-CLASS-AGREES
    proxy.class and TypeDescriptor.of(proxy) agree on runtime behavior identity.

PROXY-NO-UNWRAP
    Exact generated-type reflection never exposes target/interceptor/captures.

PROXY-NOT-TARGET
    Generated proxy is not nominally the target and does not inherit target
    trait conformances merely by wrapping it.
```

---

# 8. P0-05 — Global arm/world-age model

## 8.1 The missing temporal semantics

`ROUTE-GLOBAL-ARMS` says all linked arms are runtime candidates.

`ROUTE-LINK-CHECK` allows dev/REPL linking to merge/recheck route sets.

Loading a module can therefore change future arm selection.

The proposal does not fully define:

- when new arms become visible;
- whether running frames are pinned to an old world;
- what `Method`/`MethodFamily` snapshots do;
- what live `Family` does;
- what delayed `Proceed` does;
- how proxies observe new arms/finality;
- how old typed assumptions survive incompatible reload.

## 8.2 Current dispatch precedent

Current `docs/spec/lang/dispatch/README.md` says:

> Ordinary dispatch observes current behavior at the time the operation is performed.

This strongly supports latest-published-world semantics at each live send boundary.

## 8.3 Recommended `DispatchWorld`

Define an immutable published behavior snapshot containing:

```text
class/metaclass hierarchy
effective selector entries
conditional impl domains
linked route arms
trait-provided executable behavior
finality
generated behavior metadata dependent on those facts
```

Loading/reloading builds a candidate, validates it, then atomically publishes it.

## 8.4 World selection rule

Recommended:

> Every ordinary/live send captures the latest published DispatchWorld at the send boundary and uses that one world for the entire send.

```text
send starts
→ capture W
→ lookup
→ conditional guards
→ G
→ arm selection
→ access/finality
→ invoke
all under W
```

A later send may see `W+1`.

## 8.5 Atomic publication

Requirements:

- build complete candidate world first;
- run link/coherence/finality checks;
- publish atomically;
- failed candidate leaves previous world untouched;
- scheduler/thread synchronization is implementation detail.

## 8.6 Frozen versus live values

### Frozen

```text
Method
DynamicMethod
MethodFamily
BoundMethodFamily
exact BoundMethod
```

retain their captured implementation(s)/world semantics.

### Live

```text
ordinary Family activation
ordinary send
Proceed
forward-to-target send
```

capture/use the current world when invoked.

An escaping `Proceed` is therefore not a frozen Method.

## 8.7 Proxy shape versus target behavior

Recommended:

```text
proxy exposed selector set
    creation-time capability shape

calls through existing stubs
    current-world target behavior
```

So a proxy does not silently gain new selectors after module load, but an already-exposed selector may reach a newly published more-specific target arm.

Current target finality is also enforced.

## 8.8 Compatibility of live publication

Already-compiled typed code has proven call contracts.

Therefore arbitrary incompatible reload cannot be published safely without recompiling/invalidation.

Recommended rule:

> Live publication without full recompilation must be behaviorally compatible with the previous world for all already-loaded/proven contracts.

At minimum:

- existing required selector coverage remains;
- new effective route set remains a subtype of old relied-on contract;
- result covariance and route monotonicity remain valid;
- final/direct-bind assumptions are invalidated/guarded as required;
- old call-site evidence remains sound.

Compatible global-arm additions are the intended case.

Incompatible removals/signature widenings require restart/recompile unless a future dependency-aware hot-reload system can invalidate all affected code.

## 8.9 Final across worlds

A source owner may publish a new body for its final method in a new world.

Within one world, no override/arm extension of final is legal.

Direct binding optimized under one world cannot run unguarded in another.

## 8.10 Cache semantics

Every behavior-sensitive cache is:

```text
world-owned
world-keyed
or world-guarded
```

including:

```text
method IC
route decision tree
selected-arm cache
conditional applicability
Dynamic G verdict
negative lookup
surface/effective reflection
proxy synthesis/finality policy
```

## 8.11 Why not frame-pinned world age

A Julia-style “running frame keeps old world for all nested sends” model is possible, but not recommended:

- it diverges from current Telos dispatch semantics;
- complicates live Family and `Proceed`;
- introduces world-age errors/visibility rules with no stated requirement.

If future concurrency semantics needs it, it should be a deliberate later change.

## 8.12 Required invariants

```text
WORLD-IMMUTABLE
WORLD-ATOMIC-PUBLISH
WORLD-SEND-LATEST
WORLD-ONE-SEND
WORLD-STATIC-COMPAT
WORLD-GLOBAL-ARM
WORLD-METHOD-FROZEN
WORLD-FAMILY-SNAPSHOT
WORLD-FAMILY-LIVE
WORLD-PROCEED-LIVE
WORLD-PROXY-SHAPE
WORLD-CACHE
```

With meanings:

- published worlds are immutable;
- candidate changes publish atomically;
- ordinary sends capture latest world;
- one send never mixes worlds;
- live publication preserves loaded static contracts or requires recompile;
- compatible new global arms affect later live sends;
- exact/snapshot callables stay frozen;
- live families and Proceed use invocation-time world;
- proxy shape is stable while target behavior is live;
- behavior caches are world-scoped.

---

# 9. P0-06 — `Method.bind` must preserve exact arm identity

## 9.1 Direct contradiction

Buildwork defines:

```telos
Method<H, Sel, A>
```

as one exact arm.

It says:

```text
MTH-EXACT-ENTRY:
invokeOn and bound activation invoke the implementation directly.
```

But:

```telos
Method.bind(receiver) -> BoundMethod<H,Sel>
```

and `BoundMethod<H,Sel>` is currently an alias for a whole one-selector `BoundMethodFamily`.

`route-sets.md` then says that on a multi-arm selector it selects among frozen arms.

So binding:

```text
Method<H,Sel,A>
```

drops `A` and widens from one arm to the whole selector family.

## 9.2 Required abstraction split

### Exact BoundMethod

```text
one receiver
one exact Method arm
no route selection
```

### BoundMethodFamily

```text
one receiver
one frozen selector/pattern family
may contain several arms
route-selects within snapshot
```

They are different abstractions.

## 9.3 Recommended type

Conceptually:

```telos
native primitive class BoundMethod<
  H,
  Sel: Selector,
  A: CompletePack<Type>
> is Function
{
  const selector -> Selector { Sel }
  native signature -> CallableSignature

  native call<G: PositionalPack<Type>>(***arguments: A)
    -> ResultFor<H, Sel, G, A>
}
```

Then:

```telos
Method<H,Sel,A>.bind(receiver: H)
    -> BoundMethod<H,Sel,A>
```

The bound value captures:

```text
receiver
exact Method/arm identity
exact environment required by the Method
```

## 9.4 Generic arms

A generic exact Method may still infer/instantiate method type parameters `G`.

That is not route selection.

```text
instantiate exact arm
≠
choose among arms
```

## 9.5 Keep BoundMethodFamily

`MethodFamily.bind(receiver)` remains the API for a frozen multi-arm/pattern family.

Remove the misleading alias that calls a whole family `BoundMethod<H,Sel>`.

## 9.6 World semantics

Exact BoundMethod is frozen like Method.

A later world may change the current effective implementation, but the existing exact bound handle continues to denote its captured implementation while alive.

## 9.7 Reification

Exact BoundMethod is one Callable, not a `Routes` type.

BoundMethodFamily may carry a route-set callable type.

## 9.8 Required invariants

```text
MTH-BIND-EXACT
MTH-BOUND-EXACT-ENTRY
MTH-BOUND-A
MTH-BOUND-FAMILY-SEPARATE
MTH-BOUND-WORLD
```

Canonical test:

```telos
f(_ x: Shape) -> Shape
f(_ x: Circle) -> Circle
```

Bind the `Pack<Shape>` Method, then call it with a Circle.

The Shape arm must run.

A BoundMethodFamily for the same selector should choose Circle.

---

# 10. P0-07 — Dynamic `G` must be fixed once before arm selection

## 10.1 Ratified contradiction

`route-sets.md` says:

```text
ROUTE-INSTANTIATE-FIRST:
G is fixed once, substituted into every arm, then selection runs.
```

and:

```text
ROUTE-NO-G-SELECT:
type arguments never discriminate arms.
```

But the Dynamic bullet says:

```text
try arms in canonical order
run DSP-DYNAMIC-GENERIC-INFER separately per arm
first admitting arm runs
```

That is per-arm inference/backtracking, not instantiate-first.

It makes arm ordering part of generic semantics.

## 10.2 Required principle

Dynamic route-set generic inference must be:

```text
set-level
order-independent
before arm selection
```

Correct phase order:

```text
effective route set
→ receiver-side guard filtering
→ infer one G from set + exact runtime args
→ validate/fix G
→ substitute same G in all arms
→ least-arm selection
```

## 10.3 Why first-arm inference fails

Example:

```telos
f<T>(_ x: T)
f<T>(_ x: List<T>)
```

Runtime argument:

```text
List<Int>
```

Potential observations:

```text
first arm  → T = List<Int>
second arm → T = Int
```

Choosing the first inference based on canonical/source order contradicts `ROUTE-INSTANTIATE-FIRST`.

## 10.4 Recommended aggregate inference

### Step 0 — evaluate arguments once

Obtain exact runtime argument types.

### Step 1 — filter receiver-conditional arms

Apply receiver-specialization guards first.

Buildwork currently describes these guards as depending on receiver type arguments, so this phase does not depend on method `G`.

If future conditions may depend on route `G`, that circular case needs a separate rule; do not silently introduce it here.

### Step 2 — collect observations

For every surviving arm, structurally match uninstantiated parameter templates against runtime argument types.

The matcher:

- treats generic route parameters as inference holes;
- recursively matches known nominal/applied structure;
- does not use result types;
- performs no conversions;
- does not select an arm;
- contributes nothing from an arm whose non-generic outer structure cannot match.

Examples:

```text
List<T> vs List<Int> → observe T=Int
Set<T>  vs List<Int> → no observation from this arm
T       vs List<Int> → observe T=List<Int>
```

### Step 3 — aggregate per parameter

For each `Ti`:

```text
one unique observed exact type
    → use it

no observation
    → declared bound

multiple distinct observations
    → declared bound
```

For a dispatchable trait bound, preserve the existing fallback:

```text
T |= Tr → any Tr
```

No union synthesis.

### Step 4 — validate bounds

The chosen `G` must satisfy the uniform route bounds.

A bound failure is a Dynamic entry failure, not a reason to try another arm-specific `G`.

### Step 5 — substitute once

Apply the same `G` to every arm.

### Step 6 — least arm

Run ordinary `ROUTE-LEAST` with exact runtime argument types.

### Step 7 — failure classification

If the effective selector entry exists but no arm admits:

```text
TypeError
```

If conditional filtering removed the entry:

```text
terminal selector miss
```

## 10.5 Conflict behavior

For the generic example above, observations conflict:

```text
T=List<Int>
T=Int
```

So Dynamic inference falls back to the bound, then normal route selection runs.

This may be broader than source-typed inference, but it is deterministic and follows the existing Dynamic fallback policy.

If that fallback proves undesirable, change the Dynamic inference policy explicitly. Do not hide per-arm backtracking inside route selection.

## 10.6 Canonical order is nonsemantic

`ROUTE-CANONICAL` remains valuable for:

- reflection;
- serialization;
- deterministic traversal.

It cannot affect inferred `G`.

Permuting equivalent arm declaration order must not change `G` or selected arm.

## 10.7 Shared kernel

The same inference service must be used by:

```text
Dynamic send
Message#sendTo
MethodTable.resolveDynamic
Dynamic family invocation
proxy generic stub
```

No second algorithm.

## 10.8 Cache key

A cached Dynamic route verdict may store:

```text
G
selected arm
check plan
```

guarded by:

```text
DispatchWorld
exact receiver TypeId
runtime argument TypeIds
send-site context where relevant
```

## 10.9 Required invariants

```text
DYN-G-SET-LEVEL
DYN-G-BEFORE-SELECT
DYN-G-ORDER-INDEPENDENT
DYN-G-OBSERVE
DYN-G-AGGREGATE
DYN-G-ONE-SUBSTITUTION
DYN-G-NO-BACKTRACK
DYN-G-SHARED-KERNEL
```

---

# 11. Unified architecture after P0 closure

## 11.1 Live dispatch

```text
ordinary/live send
        ↓
capture latest published DispatchWorld
        ↓
exact receiver runtime type
        ↓
nominal selector family/head
        ↓
receiver-specialized conditional filter
        ├─ no entry → dNU/miss
        ↓
effective route set
        ↓
fix one G
        ↓
substitute G
        ↓
argument TypeIds select least arm
        ├─ no arm → TypeError
        ↓
access + current target finality/interception policy
        ↓
exact implementation
```

## 11.2 Proxy model

```text
exact target runtime type
        │
        ├── requested static surface P
        ▼
generated proxy type G
        │
        ├── static result type: P
        ├── TypeDescriptor.of(proxy): G
        ├── G::Surface <: P
        └── stubs enforce target current finality
```

## 11.3 Exact callable model

```text
Method<H,Sel,A>
   └─ bind → BoundMethod<H,Sel,A>     // exact arm

MethodFamily<P>
   └─ bind → BoundMethodFamily<P>     // frozen family, may select
```

## 11.4 Key model

```text
Hash evidence
    ├── KeyEquivalent witness
    └── KeyHash witness

numeric        → SameValueZero + canonical numeric hash
Data           → recursive component key witnesses
identity class → allocation identity + identity hash
```

---

# 12. Required ratified-document amendments

This is a requirements report, not the final patch, but closure necessarily changes these owners.

## `surfaces.md`

Clarify:

```text
viewer-relative proof surface
vs exact-receiver/world effective runtime behavior
```

Add conditional exact-receiver and view-not-selection rules.

## `route-sets.md`

Amend:

```text
ROUTE-RECEIVER-FIRST
ROUTE-CONDITIONAL-GUARD
ROUTE-GLOBAL-ARMS
ROUTE-LINK-CHECK
ROUTE-INSTANTIATE-FIRST Dynamic bullet
ROUTE-BOUND-METHOD
proxy final/stub wording
```

## `typed-dispatch.md`

Replace per-route/per-arm ambiguous Dynamic G wording with one set-level kernel.

Tie Dynamic sends to exact-receiver conditional behavior and one captured world.

## `core-traits.md`

Replace:

```text
key equivalence = == except top-level numbers
```

with a compositional Hash/key-equivalence contract.

Amend at least:

```text
HASH-AGREE
HASH-DATA
DERIVE-HASH
ANY-KEY-RELATION
```

## `class-tower.md`

Clarify that Data's public structural `==` and its derived key-equivalence witness are distinct when components are Hash-but-not-Eq.

## `final-members.md`

Make exact target effective finality authoritative for interception, rather than relying on the static surface's final flag.

## `typed-interception.md`

Amend:

```text
finality read from T::Surface
TypeDescriptor.of(proxy) = Surface
proxy synthesis cache
```

Transformer creation must validate runtime-final entries.

## `reified-types.md`

Preserve `REIFY-EXACT`; add a generated runtime type representation rather than weakening exactness.

## `reflection.md`

Make:

```text
proxy.class
TypeDescriptor.of(proxy)
Behavior.hasInstance(proxy)
```

coherent.

## `methods.md` / `families.md`

Make exact `BoundMethod<H,Sel,A>` distinct from `BoundMethodFamily`.

---

# 13. Current implementation seams to preserve

## Conditional dispatch

Reuse:

```text
telos-semantic/src/dispatch.rs
telos-semantic/src/impls.rs
telos-core/src/modules/semantic_lowering.rs
runtime conditional selection/environment machinery
```

No second constraint solver.

## Hash/key relation

Converge implementation through:

```text
telos-core/src/primitive/ordered_hash.rs
```

but replace its category-owned top-level numeric equality switch with canonical key witness semantics.

Numeric hash implementation must satisfy the same equivalence classes.

## Worlds

Generalize existing VM behavior versioning into one world/publication authority for route sets, conditional behavior, proxy policy and Dynamic route verdicts.

## Exact methods

Keep exact Method/BoundMethod identity separate from family snapshots.

## Proxy exact type

Design generated runtime type identity before proxy ABI is frozen.

---

# 14. Required test programs

## Conditional dispatch

```text
COND-01 same nominal class, conditional true/false specialization
COND-02 typed proven send
COND-03 Dynamic send
COND-04 false condition → miss, not arm TypeError
COND-05 unconditional fallback + conditional contribution
COND-06 two viewers/import sets produce same runtime selection
COND-07 reflected surface agrees per viewer
COND-08 receiver-TypeId cache isolation
COND-09 Family path
COND-10 proxy/Proceed path
```

## Hash

```text
KEY-01 NaN/NaN
KEY-02 +0/-0
KEY-03 Int/Float equivalent numeric keys
KEY-04 large cross-representation numeric keys
KEY-05 Data(Float NaN)
KEY-06 nested Data/Tuple/Record
KEY-07 variant payload Float
KEY-08 any Hash heterogeneous
KEY-09 identity-derived Hash
KEY-10 custom lawful Eq+Hash
```

## Final/proxy

```text
FIN-PX-01 concrete final target
FIN-PX-02 protocol-erased final target
FIN-PX-03 existential-erased final target
FIN-PX-04 ordinary handler never sees final
FIN-PX-05 result transformer preserve/reject
FIN-PX-06 argument transformer preserve/reject
FIN-PX-07 stacked proxy
FIN-PX-08 finality after world publication
```

## Proxy exact type

```text
PX-TYPE-01 static result is surface
PX-TYPE-02 TypeDescriptor.of is generated exact type
PX-TYPE-03 proxy.class.hasInstance(proxy)
PX-TYPE-04 proxy !is nominal target
PX-TYPE-05 proxy is protocol
PX-TYPE-06 exact reflection cannot unwrap target
```

## World

```text
WORLD-01 later live send sees newly published compatible arm
WORLD-02 one send does not mix worlds
WORLD-03 failed link publishes nothing
WORLD-04 Method frozen
WORLD-05 MethodFamily frozen
WORLD-06 live Family sees new world
WORLD-07 delayed Proceed sees invocation-time current world
WORLD-08 proxy shape stable
WORLD-09 proxy target behavior live
WORLD-10 stale caches deopt/miss
WORLD-11 incompatible hot reload rejected without recompile
```

## Method.bind

```text
BIND-01 bind broad exact arm, pass narrow runtime arg → broad arm still runs
BIND-02 BoundMethodFamily with same arg → narrow arm may run
BIND-03 generic exact Method retains A and only instantiates G
BIND-04 subclass receiver does not redispatch
BIND-05 exact bound handle remains frozen after publication
```

## Dynamic G

```text
DG-01 source-order invariant
DG-02 canonical-order invariant
DG-03 unique observation
DG-04 no observation → bound
DG-05 conflict → bound
DG-06 trait bound → any Tr
DG-07 incompatible outer form contributes nothing
DG-08 false conditional arm excluded before inference
DG-09 one G substituted into all arms
DG-10 no per-arm backtracking
DG-11 Message#sendTo agrees
DG-12 proxy generic stub agrees
```

---

# 15. Ratification gates

## Gate P0-A — route/runtime dispatch

Before route sets become runtime-ready, ratify:

```text
P0-05 world model
P0-01 exact-receiver conditional dispatch
P0-07 set-level Dynamic G
```

A route head cannot be correct until the runtime knows:

```text
which world
which exact receiver specialization
which G
```

determines its arm set.

## Gate P0-B — proxies

Before implementing `Proxy.of`/`Proxy.transforming`, ratify:

```text
P0-03 exact target finality
P0-04 generated proxy exact type
```

## Gate P0-C — Hash

Before treating:

```text
derived Data Hash
any Hash heterogeneous keys
```

as sound, ratify P0-02.

## Gate P0-D — callable reflection

Before exposing `Method<H,Sel,A>` as exact-arm reflection, ratify P0-06.

---

# 16. Weaker alternatives and why they are rejected

## Install conditional methods directly on the shared nominal class

Rejected: applied specializations with different conditions would share behavior the type system says differs. If runtime guards are still required, the class table is only a candidate index anyway.

## Require `Eq` as a Hash supertrait

Too restrictive: it eliminates the deliberate Float design and Hash types whose key relation differs from public `==`.

## Keep top-level numeric special-case and forbid composite Float keys

Coherent only if Telos abandons recursive Hash derivation for wrappers containing Float. It is possible, but it defeats the stated compositional Data design and spreads non-compositional exceptions.

## Let static/protocol surface decide finality

Rejected: protocol erasure trivially bypasses final.

## Redefine `TypeDescriptor.of` as “safe view”

Rejected: breaks `REIFY-EXACT`, class membership coherence and cache/type-test semantics.

## Pin all nested sends to a frame's old world

Viable but not recommended: diverges from current Telos “current behavior at operation time” semantics and complicates live Family/Proceed with no stated benefit.

## Document that `Method.bind` intentionally widens

Rejected: `Method` is explicitly one exact implementation. Whole-family binding already has a separate abstraction.

## Per-arm Dynamic generic inference

Rejected: makes arm order semantic and directly contradicts `ROUTE-INSTANTIATE-FIRST`.

---

# 17. Recommended P0 decisions

1. **Exact-specialization conditional dispatch.** Nominal class locates a candidate family; exact receiver type/world decides conditional applicability.
2. **Compositional key witness.** Every valid Hash conformance supplies key equivalence plus compatible hash; Data composes both recursively.
3. **Target-effective finality.** Proxy interception checks exact target effective finality, not the static protocol view.
4. **Generated proxy exact type.** Proxy static type is a surface; exact reification is the generated proxy runtime type.
5. **Latest published world per live send.** Ordinary/live sends capture current immutable world; exact/snapshot callables remain frozen.
6. **Exact BoundMethod.** `Method<H,Sel,A>.bind` produces `BoundMethod<H,Sel,A>`.
7. **Set-level Dynamic G.** Aggregate observations, fix one `G`, substitute everywhere, then select least arm.

These decisions are mutually compatible.

---

# 18. Proposed invariant summary

## Conditional dispatch

```text
COND-EXACT-RECEIVER
COND-ONE-AUTHORITY
COND-PROVEN-CARRIES-EVIDENCE
COND-DYNAMIC-GUARD
COND-GUARD-BEFORE-ROUTE
COND-ABSENT-IS-MISS
COND-VIEW-NOT-SELECTION
COND-CACHE-EXACT
```

## Hash/key

```text
KEY-EQUIVALENCE
KEY-EQUIVALENCE-LAW
KEY-HASH-AGREE
KEY-NUMERIC-SVZ
KEY-DATA-COMPOSES
KEY-HASH-WITNESS
KEY-EXISTENTIAL
KEY-NO-EQ-CONFLATION
```

## Final/proxy

```text
FIN-TARGET-EFFECTIVE
FIN-VIEW-CANNOT-ERASE
FIN-HANDLER-POTENTIAL
FIN-TRANSFORM-PRESERVES
FIN-PROXY-WORLD

PROXY-STATIC-SURFACE
PROXY-EXACT-GENERATED
PROXY-GENERATED-SUBTYPE
PROXY-CLASS-AGREES
PROXY-NO-UNWRAP
PROXY-NOT-TARGET
```

## World

```text
WORLD-IMMUTABLE
WORLD-ATOMIC-PUBLISH
WORLD-SEND-LATEST
WORLD-ONE-SEND
WORLD-STATIC-COMPAT
WORLD-GLOBAL-ARM
WORLD-METHOD-FROZEN
WORLD-FAMILY-SNAPSHOT
WORLD-FAMILY-LIVE
WORLD-PROCEED-LIVE
WORLD-PROXY-SHAPE
WORLD-CACHE
```

## Method.bind

```text
MTH-BIND-EXACT
MTH-BOUND-EXACT-ENTRY
MTH-BOUND-A
MTH-BOUND-FAMILY-SEPARATE
MTH-BOUND-WORLD
```

## Dynamic G

```text
DYN-G-SET-LEVEL
DYN-G-BEFORE-SELECT
DYN-G-ORDER-INDEPENDENT
DYN-G-OBSERVE
DYN-G-AGGREGATE
DYN-G-ONE-SUBSTITUTION
DYN-G-NO-BACKTRACK
DYN-G-SHARED-KERNEL
```

---

# 19. Final recommendation

Do not implement the ratified route/proxy layer until these P0 decisions are merged into their owning specifications.

The architecture must preserve four distinctions:

```text
nominal runtime class
≠ exact applied receiver specialization

static proxy surface
≠ exact generated proxy runtime type

public ==
≠ keyed equivalence
≠ ===

exact Method
≠ MethodFamily
```

With those distinctions, the runtime model becomes coherent:

```text
latest published world
→ exact receiver specialization
→ applicable selector entry
→ one G
→ least arm
→ current target finality/interception policy
→ exact implementation
```

That is the recommended P0 closure target for Telos buildwork.
