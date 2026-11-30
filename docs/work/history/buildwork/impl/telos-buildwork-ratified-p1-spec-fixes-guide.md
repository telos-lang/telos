# Telos Buildwork — P1 Ratified-Spec Fix Guide

> **Specification migration note (2026-11-16).** Historical references below to
> `docs/work/history/buildwork/ratified/core-traits.md` / `core-traits.md` now resolve
> semantically to [the authoritative trait corpus](../../../../spec/lang/traits/README.md)
> and its [migration-status appendix](../../../../spec/lang/traits/migration-status.md).
> Historical `core-errors.md` references resolve to
> [diagnostics](../../../../spec/lang/diagnostic/README.md), especially the
> [planned taxonomy](../../../../spec/lang/diagnostic/planned-taxonomy.md) and
> [migration status](../../../../spec/lang/diagnostic/migration-status.md). The old
> filenames are retained in historical prose/quoted evidence intentionally.


**Purpose:** edit guide for closing the P1 findings in `docs/work/history/buildwork/ratified`  
**Repository:** `telos-lang/telos`  
**Baseline inspected:** `main` at `0f1a9f147dc84da29807dd70e0a58dee92f8dc22`  
**Date:** 2026-11-06  
**Input analysis:** `telos-buildwork-p1-fixes-requirements-audit.md`  
**Scope:** specification changes only; no compiler/runtime implementation in this guide

---

# 1. Goal

Apply a bounded P1 consistency pass to the ratified future-proposal specifications.

The patch must close these thirteen findings:

1. Dynamic/route cache keys omit argument types.
2. `Invocation.message` loses caller-site types.
3. `Invocation` is `data` while described as non-structural.
4. Universal members moved to `Any` but stale ratified text still says `Object`.
5. Multi-arm send typing computes `RouteFor` and then incorrectly uses `RouteAt`.
6. Route-set subtyping has no explicit complexity/resource bound.
7. Reified descriptor/interner/relation-cache lifetime implies unbounded memory and possible O(N²) growth.
8. Reified generics over-prescribe “one extra `TypeId` word per generic instance”.
9. Typed interception has no allocation/escape/promotion strategy.
10. `ResourceExhausted::Memory` incorrectly suggests arbitrary host OOM is an ordinary catchable error.
11. `Bool` and private `Nil` are incorrectly placed under the proposed identity-bearing `Object` stratum.
12. Reload/finality/cache invalidation lacks one publication/version authority.
13. `Never::Surface` and `Never |= Tr` are unresolved.

The output of this edit series must be a **self-consistent future proposal**. It must not silently modify current language authority under `docs/specs`.

---

# 2. Scope boundaries

## 2.1 Files this guide expects to edit

Primary files:

```text
docs/work/history/buildwork/README.md
docs/work/history/buildwork/ratified/
├── class-tower.md
├── core-errors.md
├── core-traits.md
├── errors.md
├── families.md
├── final-members.md
├── reflection.md
├── reified-types.md
├── route-sets.md
├── surfaces.md
├── type-forms.md
├── typed-dispatch.md
└── typed-interception.md
```

Recommended new ratified file:

```text
docs/work/history/buildwork/ratified/dispatch-world.md
```

The new file is strongly recommended because the same publication/cache/finality semantics otherwise have to be duplicated in `typed-dispatch.md`, `route-sets.md`, `families.md`, `final-members.md`, `reflection.md`, and `typed-interception.md`.

## 2.2 Do not edit in this P1 patch

Do **not** migrate the current normative language specifications under:

```text
docs/specs/
```

Buildwork remains a future proposal. The ratified files may continue to list proposed future amendments to `docs/specs`, but this task does not apply them.

Do not broaden this patch into the separate higher-priority findings from the architecture audit. In particular, do not silently settle:

```text
conditional-surface runtime entry filtering
Hash key equivalence for composites
final-member interception through protocol erasure
proxy physical type versus reflective surface type
global-arm world-age policy
route-arm orphan/coherence redesign
Method.bind exact-arm loss
Dynamic generic inference's instantiate-first contradiction
```

This guide introduces the **dispatch-world substrate** needed by the world-age issue, but deliberately does not choose whether an activation uses the newest world or a pinned world. It only requires that one operation use one coherent published world and that caches never mix worlds.

## 2.3 No code implementation in this patch

Do not modify:

```text
telos-core/
telos-semantic/
telos-ast/
packages/universe/
artifacts/
```

Implementation tables in ratified documents may be updated to reflect the new requirements, but source changes belong to a later implementation program.

---

# 3. Recommended amendment order

Apply the edits in this order. The order is semantic, not merely editorial.

```text
A. dispatch-world.md
   ↓
B. typed-dispatch.md + final-members.md + families.md + reflection.md
   ↓
C. surfaces.md + route-sets.md
   ↓
D. typed-interception.md + route-set interception amendments
   ↓
E. reified-types.md + reflection cache wording
   ↓
F. class-tower.md + core-traits.md
   ↓
G. type-forms.md + surfaces.md + core-traits.md
   ↓
H. core-errors.md + errors.md
   ↓
I. README decision log/open questions + global consistency grep
```

Reason:

- cache semantics need a world/version authority first;
- interception caller/arm typing depends on the corrected route/call-key semantics;
- reification/resource wording affects route cost text;
- Bool/Nil and Never should be fixed only after the `Any`/surface language is coherent;
- the README should record the final set of decisions after the documents agree.

---

# 4. Provisional decision-log sequence

At the inspected baseline, `docs/work/history/buildwork/README.md` ends at **BW-132**.

If this patch lands immediately on that baseline, use the following provisional IDs. If the decision log has advanced, allocate the next free IDs while preserving this order.

| Proposed ID | Decision |
|---|---|
| BW-133 | Dispatch worlds: immutable published behavior worlds, atomic publication, world-scoped caches |
| BW-134 | Dynamic/route caches: argument-TypeId-sensitive selected-arm/verdict caching |
| BW-135 | Multi-arm send typing uses `Applies`/`RouteFor`/`ResultFor`; `RouteAt` is one-arm only |
| BW-136 | Interception carries both caller-site and selected-arm keys; `Message` uses caller-site key |
| BW-137 | `Invocation` is an opaque VM-constructed class, not `data` |
| BW-138 | Interception permits nonescaping virtualization and requires heap promotion on escape |
| BW-139 | Route well-formedness/subtyping consumes a deterministic bounded complexity budget |
| BW-140 | Reified TypeIds are arena/world-scoped; descriptor wrappers and relation caches are bounded/evictable |
| BW-141 | Exact runtime type must be recoverable; no mandatory extra word on every generic value |
| BW-142 | Universal behavior is owned by `Any`, never stale `Object` |
| BW-143 | `Bool` is in the Value/Data/Enum stratum; private `Nil` is outside the semantic tower |
| BW-144 | `Never` bottom-subtyping and restricted compiler-derived vacuous trait conformance |
| BW-145 | `ResourceExhausted::Memory` is managed resource exhaustion; host allocator OOM is fatal |

Do not write these rows into the README until the corresponding document edits are complete.

---

# 5. P1-12 first: add `dispatch-world.md`

Create:

```text
docs/work/history/buildwork/ratified/dispatch-world.md
```

Recommended complete semantic skeleton follows.

```markdown
# Dispatch worlds and behavioral publication

Status: ratified within the future proposal on 2026-11-06. Builds on
[typed-dispatch.md](typed-dispatch.md), [route-sets.md](route-sets.md),
[final-members.md](final-members.md), [families.md](families.md) and
[reified-types.md](reified-types.md).

Effective behavior can change in development environments through loading,
linking, reloading, generated proxy/proto behavior and other authorized
publication. No operation or cache may observe a partially updated behavioral
graph.

## Published worlds

- **WORLD-PUBLISHED.** A `DispatchWorld` is one immutable published snapshot of
  every fact that can affect ordinary behavioral selection:
  - class and metaclass ancestry;
  - effective selector entries;
  - effective route sets and arm metadata;
  - applicable linked impl arms;
  - finality;
  - generated behavior whose validity depends on those facts.

  A runtime may represent a world by a monotonic epoch, an immutable world
  object, per-owner generations, or an equivalent scheme. The representation
  is not observable.

- **WORLD-ONE-OPERATION.** Every behavior-dependent operation is evaluated
  against exactly one published world. It never begins lookup in one world and
  completes arm selection, finality, reflection or cache validation in another.

  This document does not decide whether a long-lived activation uses the newest
  world or a pinned world. That world-age policy is separate. Whichever world an
  operation is assigned, all of that operation's behavioral facts come from it.

- **WORLD-ATOMIC-PUBLISH.** A load, reload or mutation that changes effective
  behavior is prepared and validated against a candidate world. Route-set
  coherence, finality and other link checks run before publication. Failure
  leaves the previous world unchanged. Success publishes the new world
  atomically.

## Caches

- **WORLD-CACHE-GUARD.** Every cached result derived from effective behavior is
  scoped to, or guarded by, the world that justified it. A cache hit from a
  different world is invalid.

- **WORLD-CACHE-OPT.** Cache state is never semantic evidence. Eviction,
  rebuilding or using a slower path cannot change lookup, selected arm,
  access, finality or a reflective result.

- **WORLD-NEGATIVE-CACHE.** Cached misses and rejected arm/verdict results obey
  the same world guard as successful lookup.

## Finality

- **WORLD-FINAL.** `final` is immutable within one published world. No
  subclass, impl arm, interceptor or other same-world publication can replace
  or extend a final entry.

- **WORLD-RELOAD-FINAL.** A development reload may publish a new world
  containing a new implementation body for an owner-authored final member.
  That does not mutate the old world's final entry. A direct binding is valid
  only in the world that justified it, or behind a guard that deoptimizes into
  the operation's selected world.

## Frozen and live capabilities

- **WORLD-SNAPSHOT.** A `Method`, `MethodFamily` or other explicitly frozen
  implementation snapshot retains the implementations and world from which it
  was captured. Later publication does not rewrite it.

- **WORLD-LIVE.** A live virtual capability such as `Family` does not freeze an
  implementation merely by existing. Activation uses the dispatch world
  assigned to that activation.

## Generated behavior

- **WORLD-GENERATED.** A synthesized proxy/proto behavior whose entries depend
  on a surface, route set or finality is scoped to the world/generation of
  those inputs. Reuse across worlds is legal only when the runtime proves the
  relevant inputs unchanged.

## Invariants

| ID | Statement |
|---|---|
| WORLD-PUBLISHED | effective behavior belongs to one immutable published dispatch world |
| WORLD-ONE-OPERATION | one behavior-dependent operation never mixes worlds |
| WORLD-ATOMIC-PUBLISH | behavior changes validate before atomic publication |
| WORLD-CACHE-GUARD | behavior-dependent caches are world-scoped/versioned |
| WORLD-CACHE-OPT | cache state changes cost only |
| WORLD-NEGATIVE-CACHE | misses and negative verdicts are world-scoped too |
| WORLD-FINAL | final entries cannot be changed within one world |
| WORLD-RELOAD-FINAL | reload creates a new world; direct final bindings are world-valid/guarded |
| WORLD-SNAPSHOT | frozen reflective capabilities retain captured implementations/world |
| WORLD-LIVE | live virtual activation uses the activation's dispatch world |
| WORLD-GENERATED | synthesized behavior is reused only while its behavioral inputs remain valid |
```

### Why this file is required

Do not leave the existing phrases:

```text
behind a guard
sets can change at load
caches invalidated
```

as separate undocumented mechanisms. They all refer to the same semantic event: publication of a coherent effective behavior world.

---

# 6. P1-01: fix Dynamic and route-selection caching

## 6.1 `typed-dispatch.md`

### Replace the Dynamic row

Current intent:

```text
Dynamic ... one cached verdict per (receiver TypeId, send site)
```

Replace the runtime-cost cell with wording equivalent to:

```text
world-guarded receiver/entry cache, then an argument-type-sensitive
selection/check verdict
```

Do not imply that `(receiver TypeId, send site)` alone is sufficient once route sets exist.

### Add cache-phase rules after “The send site” or under “Cost model”

Add:

```markdown
### Dispatch caches

- **DSP-CACHE-ENTRY.** A send site may cache the effective selector entry after
  guarding the receiver's exact dispatch identity and the operation's
  `DispatchWorld`. For a one-arm selector this may directly identify the
  implementation.

- **DSP-CACHE-ARG-TYPES.** Any cached fact that depends on runtime argument
  types is additionally guarded by those exact argument `TypeId`s, or by an
  equivalent decision structure that tests every type distinction on which
  the result depends. This includes:
  - selected route arm;
  - a Dynamic generic-inference verdict;
  - the set of slots that still require entry checks;
  - a cached proven/rejected Dynamic entry verdict.

- **DSP-CACHE-G.** A route-selection verdict is scoped to the fixed route
  generic instantiation `G`. When the send site already fixes `G`, no separate
  hot-key field is required; when Dynamic inference produces `G`, the cached
  verdict may be reused only for argument types that produce the same valid
  inference.

- **DSP-CACHE-WORLD.** All behavior-dependent cache layers obey
  WORLD-CACHE-GUARD ([dispatch-world.md](dispatch-world.md)).

The expected result type never selects an arm. It may be part of a
Dynamic-to-typed result-check plan because it is a send-site constant, but it
is not a route discriminator.
```

### Replace the existing Cost model bullets

Remove:

```text
inline-cache entry keyed on (receiver TypeId, send site) stores a verdict
Subtype results are memoized per TypeId pair
```

Replace with:

```markdown
## Cost model

- A proven one-arm send performs no runtime checks.
- The receiver/entry cache is world-guarded and may be monomorphic or
  polymorphic.
- A selected-arm or Dynamic verdict that depends on runtime arguments is
  guarded by the discriminating argument `TypeId`s (DSP-CACHE-ARG-TYPES).
- Dynamic generic-inference data may be stored in that verdict, but never
  reused under a guard that omits a type distinction on which the inference
  depended.
- Subtype/membership caches are bounded optimizations under
  REIFY-RELATION-CACHE, not permanent semantic evidence.
- A cache hit allocates nothing.
- A `Message` is materialized only when required by a miss or explicit
  observation.
```

### Add invariant rows

```text
DSP-CACHE-ENTRY
DSP-CACHE-ARG-TYPES
DSP-CACHE-G
DSP-CACHE-WORLD
```

## 6.2 `route-sets.md`

The current Cost table is closer to correct than `typed-dispatch.md`, but amend it.

### Change the Dynamic row

From:

```text
Cached verdict records the arm when (receiver TypeId, argument TypeIds) fixes it
```

to:

```text
World-guarded cached verdict records the arm when receiver identity, fixed G
and the discriminating argument TypeIds fix it
```

### Change the “Generic argument” row

Remove:

```text
One TypeId load, already stored (REIFY-CONSTRUCTION)
```

because P1-08 removes the mandatory one-word representation.

Use:

```text
Exact generic specialization/type identity is read from the value's canonical
runtime metadata when selection needs it; representation is category-specific
(REIFY-EXACT-RECOVERABLE)
```

### Add cost invariants

```markdown
- **ROUTE-CACHE-WORLD.** A cached head, decision tree or selected arm is valid
  only in the world that supplied the effective route set.
- **ROUTE-CACHE-ARG-TYPES.** A cached selected arm is guarded by every runtime
  argument type distinction on which arm selection depends.
```

Cross-reference `DSP-CACHE-*` rather than creating an independent cache model.

---

# 7. P1-05: fix `RouteFor` versus `RouteAt`

## 7.1 `surfaces.md` — replace “Typing a send”

The current algorithm performs the correct multi-arm check in step 3 and then incorrectly says:

```text
4. Type the send by RouteAt<T, sel, G>.
```

Replace the whole algorithm with:

```markdown
## Typing a send

For `x.m(args)` with `x: T`:

1. Form the selector `sel` from the call shape.
2. Find the effective entry:
   - if `T |= Responds<sel>`, take that entry;
   - otherwise, if `T |= Understands<sel>`, take the compatible rest entry;
   - otherwise the send is a compile error (DSP-UNPROVEN-REJECTED).
3. If the entry is generic, infer/fix `G` by the ordinary generic-call rules
   and instantiate the entry.
4. Type the instantiated entry according to its cardinality:
   - **one arm:** require `T |= Accepts<sel, G>` and type the call by
     `RouteAt<T, sel, G>` / `ResultAt<T, sel, G>`;
   - **two or more arms:** synthesize the static argument pack `A`, require
     `T |= Applies<sel, G, A>` (ROUTE-COVER), and type the call by
     `RouteFor<T, sel, G, A>` / `ResultFor<T, sel, G, A>`.
5. Record the selector, fixed `G`, caller argument pack `A` and static result
   bound in the send-site constant.

- **SURF-MULTIARM-TYPING.** `RouteAt`, `ArgsAt`, `ResultAt`, `ArgsOf` and
  `ResultOf` apply only to a one-arm instantiated entry. A multi-arm send is
  typed exclusively through `Applies`, `RouteFor` and `ResultFor`.
- **SURF-TYPING-MATCHES-DISPATCH.** These phases match runtime dispatch:
  receiver/entry first, `G` fixed, then arm selection for a multi-arm entry.
```

Do not say that `RouteAt` reduces for a multi-arm route anywhere else in the ratified set.

## 7.2 `route-sets.md`

Under “Typing a send”, explicitly state:

```markdown
- **ROUTE-SEND-RESULTFOR.** `ResultFor<S, Sel, G, A>` is the static result of
  every multi-arm send. `ResultAt` is never used as a fallback after
  `ROUTE-COVER`.
```

Under “Type level”, keep the existing rule that `RouteAt` and related aliases do not reduce on multi-arm sets.

Add `ROUTE-SEND-RESULTFOR` to the invariant table.

## 7.3 Cross-check

Search the entire ratified directory for:

```text
RouteAt<
ResultAt<
ArgsAt<
ArgsOf<
ResultOf<
```

For every occurrence, verify one of:

- the entry is explicitly one-arm; or
- the text is explaining that the alias does not reduce on route sets.

Any general send/family/proxy rule using these aliases without a one-arm premise is stale.

---

# 8. P1-02: preserve caller-site types without losing selected-arm typing

This fix needs more care than the audit's shorthand “make the call key caller-typed”.

A caller-only key is sufficient for `Message`, but **not** for `Transformer`: transformation is defined per selected arm, and `F<ResultFor<caller-pack>>` is not generally equal to the union of `F<arm-result>` values.

The correct fix is to preserve two distinct typed facts:

```text
Site = caller-site CallKey
Arm  = selected-arm CallKey
```

The caller key is authoritative for `Message`. The arm key is authoritative for per-arm interception/transformation.

## 8.1 `route-sets.md` — replace `ROUTE-STUB-ENTRY`

Replace:

```text
A stub selects among the surface's arms, then forms
CallKey<S, sel, G, armPack> and calls the handler.
```

with:

```markdown
- **ROUTE-STUB-ENTRY.** A proxy has one stub per routable entry, not per arm.
  The stub preserves two keys:
  - `Site = CallKey<S, sel, G, A>` where `A` is the initiating send site's
    static argument pack;
  - `Arm = CallKey<S, sel, G, P>` where `P` is the exact pack of the selected
    runtime arm.

  `Site` records what the caller knew. `Arm` records the per-arm type needed
  by interception and surface transformation. The two have the same selector
  and `G`, and the selected arm's result is a subtype of `Site::Result` by
  ROUTE-RESULT/ROUTE-MONOTONE.

  A Dynamic send with no admitting arm raises `TypeError` at the stub without
  calling the handler.
```

Add:

```markdown
- **ROUTE-CALLER-KEY-PRESERVED.** Runtime arm selection never rewrites the
  initiating send site's call key. `Message` reflection always uses `Site`.
```

Update the invariant-table summary from:

```text
ROUTE-STUB-ENTRY | ... keys by arm
```

to:

```text
ROUTE-STUB-ENTRY | a proxy has one stub per entry and preserves caller Site plus selected Arm keys
```

## 8.2 Keep `ROUTE-REKEY` arm-specific

Do **not** change `Rekey` into caller-call-space mapping.

Its purpose is per-arm transformation.

Clarify:

```markdown
- **ROUTE-REKEY.** `Rekey<Arm, T>` maps the selected source arm to its
  corresponding arm in `T`. It does not rewrite or replace the caller `Site`
  key. The proxy stub subsumes the transformed arm result into the static
  result bound of the transformed caller send.
```

This retains the existing useful equation for `MapResults`:

```text
mapped selected arm result = F<Arm::Result>
```

without incorrectly claiming:

```text
F<Site::Result> == union(F<each candidate arm result>)
```

for arbitrary `F`.

## 8.3 `typed-interception.md` — dual-key Invocation

Change all interception generics from one call key `C` to:

```text
Site
Arm
```

Recommended type shape:

```telos
/// VM-constructed typed interception capability.
///
/// Site is the initiating caller call key.
/// Arm is the exact arm selected by the proxy stub.
native primitive class Invocation<S, Site, Arm> is Object
  where Site |= Call<S>
{
  /// Checked view at the selected arm's parameter pack.
  native arguments -> Arm::Arguments

  const selector -> Selector { Site::Sel }
  const typeArguments -> PositionalPack<TypeDescriptor> { … }

  native proceed() -> Arm::Result
  native proceed(with arguments: Arm::Arguments) -> Arm::Result
  native forward(to target: S) -> Arm::Result

  /// Caller-site message; selected-arm narrowing never changes it.
  native message -> Message<Site::Arguments, Site::Result>
}
```

The prose must define an intrinsic VM-only well-formedness condition on `Arm`:

```text
INT-SITE-ARM
```

Recommended wording:

```markdown
- **INT-SITE-ARM.** `Invocation<S, Site, Arm>` is VM-constructible only when:
  - `Site |= Call<S>`;
  - `Site::Sel == Arm::Sel`;
  - `Site::Generics == Arm::Generics`;
  - `Arm::Pack` is the declared pack of the route arm selected for the actual
    argument types;
  - `Arm::Result <: Site::Result`.

  This is construction-time/compiler evidence, not a user-implementable
  conformance. User code cannot forge an `Invocation`.
```

If the type checker requires a named intrinsic proposition to express this generic relation, add an **internal compiler proposition**, not a public ordinary trait. Do not add user-extensible conformance.

## 8.4 Update Interceptor/Transformer signatures

Use:

```telos
trait Intercept<S> {
  intercept<Site, Arm>(around invocation: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= Call<S>
}

trait TransformSend<S, T> {
  transformSend<Site, Arm>(around invocation: Invocation<S, Site, Arm>)
    -> Rekey<Arm, T>::Result
    where Site |= Call<S>, Rekey<Arm, T> |= Call<T>
}
```

The implicit VM-only `INT-SITE-ARM` well-formedness condition applies to every call of `around`.

Why return `Arm::Result`, not `Site::Result`:

- it preserves the existing per-arm parametricity;
- `proceed` and `forward` naturally return the selected arm's result bound;
- the proxy stub can subsume `Arm::Result` to `Site::Result`;
- transformers can map the selected arm exactly.

## 8.5 Update `Invocation.message`

Replace:

```telos
message -> Message<C::Arguments, C::Result>
```

with:

```telos
message -> Message<Site::Arguments, Site::Result>
```

Add:

```markdown
- **INT-MESSAGE-CALLER.** `Invocation.message` is indexed by the initiating
  caller's static argument/result types. Selecting a narrower runtime arm does
  not change `argumentTypes` or `expects`.
```

`MSG-CALLER-TYPED` in `typed-dispatch.md` remains unchanged and becomes the governing rule.

## 8.6 Update examples

Every example:

```telos
around<C>(_ inv: Invocation<S, C>) -> ...
```

becomes structurally:

```telos
around<Site, Arm>(_ inv: Invocation<S, Site, Arm>) -> ...
```

For `Interceptor` examples, return `Arm::Result`.

For `Transformer` examples, map `Arm::Result`.

For example:

```telos
data Catching()

impl<S> Transformer<S, MapResults<S, Attempted>> for Catching {
  around<Site, Arm>(_ inv: Invocation<S, Site, Arm>)
    -> Attempted<Arm::Result>
  {
    { inv.proceed() }.attempt()
  }
}
```

Do not write `Attempted<Site::Result>`; that loses per-arm transformation semantics.

## 8.7 Update invariants

Replace/extend:

```text
INT-MESSAGE-TYPED
INT-REIFIED
INT-PARAMETRIC
INT-STUB-PER-ROUTE
```

with wording that mentions both Site and Arm.

Add:

```text
INT-SITE-ARM
INT-MESSAGE-CALLER
ROUTE-CALLER-KEY-PRESERVED
```

---

# 9. P1-03: make `Invocation` an opaque class, not “non-structural data”

This is applied together with the dual-key edit above.

## 9.1 `typed-interception.md`

Delete:

```telos
/// Not structural (it holds a callable).
data Invocation...
```

Do not introduce a special “non-structural data” exception.

Use:

```telos
native primitive class Invocation<S, Site, Arm> is Object
```

with a VM-only constructor/creation path.

Add:

```markdown
- **INT-INVOCATION-OPAQUE.** `Invocation` is an identity-bearing,
  VM-constructed capability object. Its target, interceptor, selected-route
  metadata and continuation captures are runtime-private state. Only declared
  typed accessors are reflectable.

- **INT-INVOCATION-INTERNAL-CONSTRUCTION.** User source cannot construct an
  `Invocation` or choose its `Site`/`Arm` indices.

- **INT-INVOCATION-NO-UNWRAP.** Reflection never exposes the continuation's
  captures, target or interceptor.
```

Keep `Proceed` as an opaque Function-class capability.

## 9.2 Why not keep it as `data`

Do not write:

```text
data but non-structural because it contains a callable
```

The proposal's own `Data` semantics allow an Object-valued component; structural traversal simply stops at that Object's allocation identity. A callable component is not an exception to `data`.

The design here chooses the capability-object model because the logical state includes hidden continuation/authority state and because escape promotion is part of the runtime model.

## 9.3 `class-tower.md`

If any examples/table text later lists `Invocation` among Data values, remove it. `Invocation` and `Proceed` belong to the Object stratum with Function/capability objects.

No special tower node is needed.

---

# 10. P1-09: add interception allocation and escape semantics

Add a new section to `typed-interception.md` after the Proxy semantics and before invariants.

Recommended text:

```markdown
## Runtime representation and allocation

`Invocation` and `Proceed` have logical object semantics, but their physical
representation is not required to allocate on every intercepted send.

- **INT-ARGUMENT-VIEW.** A proxy stub may expose the invocation arguments
  through an allocation-free view of the active call window. The runtime does
  not materialize a `Pack` solely because `Site::Arguments` or
  `Arm::Arguments` is pack-shaped.

- **INT-MESSAGE-LAZY.** `Invocation.message` materializes a `Message` only if
  the getter is evaluated. Ordinary interception does not allocate a Message.

- **INT-NONESCAPE-VIRTUAL.** While an `Invocation`/`Proceed` is proven not to
  escape the active interception, the implementation may virtualize its object
  representation or keep it in VM-frame/stack state.

- **INT-ESCAPE-PROMOTE.** If the invocation or continuation escapes, the
  runtime promotes every required part of its state to GC-traced storage.
  Promotion copies stable values/metadata; it never preserves a raw pointer or
  stack index whose lifetime ends with the intercepted call.

- **INT-PROCEED-REPEATABLE.** `Proceed` remains callable zero or more times.
  Promotion/virtualization may not turn it into a one-shot continuation.

- **INT-TARGET-RESELECTS.** Each `proceed`/`forward` performs the ordinary
  target send. It does not directly invoke the proxy's initially selected arm.
  The target may select a more-specific arm; ROUTE-MONOTONE keeps
  `Arm::Result` sound.

- **INT-GC-REENTRY-ROOT.** If a fresh heap representation is held only by
  runtime-native state while guest execution re-enters the VM, it is protected
  by the runtime's temporary-root mechanism until reachable from ordinary GC
  roots.

A no-op nonescaping interceptor is therefore permitted to execute with zero
Pack, Message, Invocation and Proceed heap allocations. This is a performance
freedom, not a semantic difference.
```

Add the invariant rows listed above.

### Important interaction with object identity

Because P1-03 makes `Invocation` an Object, a virtualized logical invocation must be materialized if its allocation identity becomes observable, for example through `===` or escape.

Do not claim that every invocation has no identity merely because the fast path avoids an allocation.

---

# 11. P1-04: finish the `Any` universal-member migration

## 11.1 `typed-dispatch.md`

Replace:

```telos
impl Object {
  perform...
}
```

with:

```telos
impl Any {
  perform...
}
```

Replace:

```telos
impl Object {
  doesNotUnderstand...
}
```

with:

```telos
impl Any {
  doesNotUnderstand...
}
```

The surrounding prose should say “every value” / `Any`, not `Object`, when describing universal terminal miss behavior.

Do **not** move Object-only identity APIs.

## 11.2 `reflection.md`

Replace:

```text
Object#class -> Behavior is unchanged.
Object#class=(_) is tooling-only.
```

with:

```text
Any#class -> Behavior is universal.
Object#class=(_) is tooling/debug-only and remains restricted to the
identity-bearing Object stratum (REIFY-CLASS-CHANGE).
```

If the future design ultimately removes public `class=`, preserve that existing restriction; this P1 fix only corrects the owner of the universal getter.

## 11.3 Audit all ratified files for stale “Object means any value”

Search:

```text
impl Object
Object#class
Object#toString
Object#==
Object#!=
Object#matches
Object#understands
Object#perform
Object#respondsTo
Object#doesNotUnderstand
Object#methodFor
```

For each occurrence, classify it:

### Change to `Any` when it means universal surface

Canonical universal set from `class-tower.md`:

```text
class
toString
==
!=
matches
understands
perform
respondsTo
doesNotUnderstand
methodFor
name
```

plus the bodyless intrinsic facades:

```text
is
===
```

### Keep `Object` when identity-bearing semantics are intended

Examples:

```text
class=(_)
identityHash
weak-reference/finalizer operations
dynamic attributes
identity-specific runtime/debug operations
Clone's Object bound
```

## 11.4 Add invariant

To `class-tower.md`:

```markdown
- **ANY-UNIVERSAL-SURFACE.** A member promised for every surface value is
  owned by `Any`, not by the identity-bearing `Object` stratum.

- **OBJECT-IDENTITY-SURFACE.** A member owned specifically by `Object` must
  depend on, or be valid under, Object's allocation/identity laws.
```

Add both to the invariant table.

---

# 12. P1-06: bound route-set subtyping and link-time route algebra

This P1 item requires one explicit project decision that must not be hand-waved: **the fixed numeric admission budget/ceiling**.

The existing `ROUTE-SPLIT-LIMIT` is `64` call atoms. Route-set subtyping and link-time pairwise coherence can still multiply work across arms.

Do not merge a final spec that merely says “decidable” without a deterministic resource limit.

## 12.1 `route-sets.md` — add “Complexity and admission”

Place after “Subtyping”.

Recommended semantic text:

```markdown
## Complexity and admission

Route-set algebra is semantically finite and operationally bounded.

- **ROUTE-RELATION-BUDGET.** Route well-formedness, overlap/meet checking,
  coverage and ROUTE-SUB consume a deterministic semantic complexity budget.
  The budget charges route-arm comparisons, domain-region/atom expansion and
  recursive type-relation work. It never uses elapsed wall time or host
  allocation counts.

- **ROUTE-SPLIT-LIMIT.** The existing 64-atom send limit remains the maximum
  materialized caller split. Route-relation algorithms may use an equivalent
  symbolic region representation instead of eagerly constructing the
  Cartesian product.

- **ROUTE-ADMISSION-LIMIT.** An effective route set whose declaration/link
  relation cannot be proved within the ratified route-relation limit is
  rejected at compile/link/load time with a deterministic complexity
  diagnostic. It is never accepted with an unknown relation.

- **ROUTE-LINK-BOUNDED.** `ROUTE-LINK-CHECK` applies the same admission policy
  when independently compiled arms are merged.

- **ROUTE-RUNTIME-ADMITTED.** Runtime route descriptors are published only
  after the effective route set has passed well-formedness and complexity
  admission. Ground runtime `<:` therefore never changes a semantic answer
  merely because an implementation cache was evicted or a query budget was
  exhausted.

- **ROUTE-BUDGET-NO-GUESS.** Exceeding a compile/link admission budget is a
  diagnostic, never an invented `true`/`false` subtype result.
```

### Required numeric decision before final ratification

Add a fixed constant for route relation admission.

Do **not** leave:

```text
implementation-defined
reasonable
bounded
```

without a value.

The constant should be chosen from benchmark/stress evidence. It can be expressed as a maximum charged relation-node count rather than a simplistic maximum-arm count.

In this guide, refer to it symbolically as:

```text
ROUTE_RELATION_LIMIT
```

Before the spec patch is considered complete, replace that symbol with the chosen numeric value and record it in the BW decision row.

## 12.2 Amend `ROUTE-SUB`

Current wording:

```text
decidable and memoized per TypeId pair
```

Replace with:

```text
decidable for admitted route sets; checker and VM use the same relation.
Memoization is a bounded optimization under REIFY-RELATION-CACHE and does not
define the relation.
```

## 12.3 Amend `ROUTE-LINK-CHECK`

Add:

```text
The candidate merged set is checked before WORLD-ATOMIC-PUBLISH. A complexity
failure rejects the candidate world and leaves the previous world unchanged.
```

## 12.4 Add invariant rows

```text
ROUTE-RELATION-BUDGET
ROUTE-ADMISSION-LIMIT
ROUTE-LINK-BOUNDED
ROUTE-RUNTIME-ADMITTED
ROUTE-BUDGET-NO-GUESS
```

---

# 13. P1-07: fix TypeId, descriptor, interner and relation-cache lifetime

The current ratified wording conflates:

```text
canonical semantic type identity
materialized TypeDescriptor value
process-lifetime TypeId
relation cache entry
```

Separate them.

## 13.1 `reified-types.md` — replace `REIFY-INTERNED`

Current:

```text
Descriptors are hash-consed, so == on descriptors is identity, and each
descriptor has a stable TypeId.
```

Replace with:

```markdown
- **REIFY-INTERNED.** Canonical semantic type nodes are hash-consed within
  their owning runtime type arena/world and have compact `TypeId` handles.
  `TypeId` is stable for that owner's lifetime and is never rebound to a
  different type.

  A materialized `TypeDescriptor` value denotes that canonical semantic type;
  descriptor materialization/cache identity is not semantic type identity.
  Equivalent descriptor values compare by semantic type identity even if a
  wrapper/value representation is recreated.
```

## 13.2 Add an “Identity and lifetime” section

Recommended text:

```markdown
## Runtime type identity and lifetime

- **REIFY-ID-OWNER.** Every runtime `TypeId` belongs to an explicit canonical
  type arena/world. A raw numeric ID has no meaning without that owner.

- **REIFY-ID-NO-REUSE.** While a type handle may be observed by a live value,
  frame, cache or descriptor, its owner never rebinds that handle to another
  semantic type.

- **REIFY-DESCRIPTOR-WEAK.** Materialized descriptor values/wrappers may be
  weakly cached and recreated. Keeping a descriptor wrapper alive is not
  required to keep the represented semantic type valid.

- **REIFY-INTERNER-BOUNDED.** Runtime construction of new type forms is
  subject to an explicit node/byte resource policy. A user can never grow a
  process-global unbounded type interner merely by repeatedly constructing
  distinct reflective forms.

- **REIFY-RELATION-CACHE.** Subtype/membership memoization is sparse and
  bounded. At minimum, one query may memoize visited pairs for termination and
  repeated work; a shared hot cache is optional and evictable. Eviction changes
  only cost.

- **REIFY-RELATION-WORLD.** A cached relation whose result depends on
  behavioral surfaces/route sets is scoped to the relevant `DispatchWorld`.
```

## 13.3 Replace `REIFY-ONE-RELATION` memoization wording

Keep:

```text
Runtime subtyping is the checker's subtype relation.
```

Replace:

```text
Results are memoized per pair of TypeIds.
```

with:

```text
The relation may memoize TypeId pairs using REIFY-RELATION-CACHE. Cache
presence/lifetime is not semantic, and behavior-sensitive results are
world-scoped.
```

## 13.4 `reflection.md` — replace `REFL-INTERNED`

Current:

```text
Descriptors are hash-consed, and leaf descriptors are preallocated, so
reifying a type on a hot path doesn't allocate.
```

Replace with:

```markdown
- **REFL-INTERNED.** Reflection consumes canonical semantic type handles
  (REIFY-INTERNED). Materialized descriptor values may be cached, recreated or
  pre-materialized. Their allocation identity is not semantic type identity.
  Implementations should keep common/hot materialization allocation-free on a
  cache hit, but permanent wrapper retention is not a language requirement.
```

Add:

```markdown
- **REFL-WORLD-CACHE.** Cached surfaces/effective-member observations obey
  WORLD-CACHE-GUARD. Authority-sensitive observations also obey REFL-VIEWER;
  a cache never smuggles a more privileged viewer's result into another view.
```

## 13.5 `typed-dispatch.md` and `route-sets.md`

Remove unconditional statements that permanent subtype results are:

```text
memoized per TypeId pair
```

Use `REIFY-RELATION-CACHE`.

---

# 14. P1-08: replace the mandatory generic-value `TypeId` word

This is a semantic-spec correction, not a choice of final physical layout.

## 14.1 Keep `REIFY-CONSTRUCTION`

Do not weaken:

```text
construction fixes exact generic instantiation
```

The problem is only the hard-coded storage strategy.

## 14.2 Add exact recoverability

After `REIFY-CONSTRUCTION`, add:

```markdown
- **REIFY-EXACT-RECOVERABLE.** Every runtime value whose semantic type is
  reified carries or reaches enough canonical runtime metadata to recover its
  exact ground type without consulting the static reference through which the
  value is currently viewed.

  The representation is category-specific. The metadata may be:
  - the runtime class/specialization descriptor;
  - a data/variant specialization descriptor;
  - an interned generic environment;
  - immediate tag metadata;
  - another canonical representation preserving the same exact type.
```

Add:

```markdown
- **REIFY-NO-UNIVERSAL-WORD.** Reified generics do not require one dedicated
  machine word on every generic value.

- **REIFY-SHARED-SPECIALIZATION.** Multiple values of one exact specialization
  may share an interned descriptor/environment carrying the generic type
  arguments.

- **REIFY-IMMEDIATE-SPECIALIZATION.** An immediate/nullary generic value must
  preserve its exact specialization without requiring heap allocation merely
  because the value is generic. The concrete encoding is an implementation
  choice.
```

## 14.3 Replace the entire `## Cost` section

Remove:

```text
A generic instance stores one extra word...
Inline caches for generic receivers key on the TypeId...
<: and membership results are memoized...
```

Replace with:

```markdown
## Cost and representation freedom

- Exact runtime type recovery is required (REIFY-EXACT-RECOVERABLE); a
  universal per-value `TypeId` field is not.
- Generic specialization metadata should be shared when possible. A runtime
  representation may store a specialization descriptor/environment ID only
  where that category needs one.
- Immediate and nullary generic representations remain legal when they retain
  the exact specialization (REIFY-IMMEDIATE-SPECIALIZATION).
- Dispatch caches use the value's exact dispatch/type identity, however that
  identity is represented; they do not require a particular object layout.
- Relation caches follow REIFY-RELATION-CACHE.
```

## 14.4 Add an explicit implementation gate

Under `Implementation` or `To confirm` add:

```markdown
Before freezing the runtime ABI, benchmark/validate exact reification for at
least:

- `Option<Int>::None`;
- `Option<Any>::Some(Int)`;
- `Result<T,E>`;
- a nullary generic `data`;
- a one-field generic `data`;
- small tuples/records;
- `List<T>` and `Map<K,V>`;
- a generic identity class;
- generic callable values.

The probe must record `Value` size, heap-object size, allocations and exact
`TypeDescriptor.of` behavior. No representation is ratified merely from the
old “one extra word” assumption.
```

## 14.5 `route-sets.md`

As noted above, delete the cost claim:

```text
Generic argument | One TypeId load, already stored
```

Use representation-neutral exact-type lookup.

---

# 15. P1-12 continued: wire dispatch worlds through owning specs

After adding `dispatch-world.md`, amend each dependent document.

## 15.1 `typed-dispatch.md`

Add `dispatch-world.md` to the “Builds on” list.

Add:

```markdown
- **DSP-WORLD.** Lookup, route selection, Dynamic checking and every
  behavior-dependent cache for one send use the same `DispatchWorld`.
```

Do not decide current-versus-pinned world here.

## 15.2 `route-sets.md`

Amend:

```text
ROUTE-LINK-CHECK
ROUTE-GLOBAL-ARMS
Cost: telos dev / REPL
```

Use candidate/published-world language.

Recommended additions:

```markdown
- **ROUTE-WORLD.** The effective route set used by one selection belongs to
  the operation's `DispatchWorld`. Loading/reloading arms creates a candidate
  world, rechecks merged sets, and publishes only on success.

- **ROUTE-CACHE-WORLD.** Decision trees and selected-arm caches are scoped to
  the effective set's world/generation.
```

Do not change the separate controversial rule that all linked arms are runtime candidates.

## 15.3 `final-members.md`

Add after `FIN-DISPATCH`:

```markdown
- **FIN-WORLD.** Finality is immutable within one published
  `DispatchWorld`. A candidate world that would add or shadow an existing final
  entry is rejected before publication.

- **FIN-DIRECT-WORLD.** Direct binding/devirtualization of a final entry is
  valid only for the world that proved the binding. In a mutable dev/REPL
  environment the implementation guards/deoptimizes that binding, or otherwise
  prevents it from executing against a different world.

- **FIN-RELOAD-BODY.** Reloading an owner-authored final member may publish a
  new world containing a new implementation body; it does not mutate the old
  world's entry or permit a same-world override.
```

Add invariant rows.

## 15.4 `families.md`

Add:

```markdown
- **FAM-SNAPSHOT-WORLD.** `MethodFamily`/bound snapshot values retain the
  implementations and world captured at creation. Later publication does not
  rewrite the snapshot.

- **FAM-LIVE-WORLD.** A virtual/live Family activation is an ordinary send in
  the dispatch world assigned to that activation. The Family's existence does
  not freeze an implementation.
```

Amend `FAM-SNAPSHOT-FROZEN` explanation accordingly.

## 15.5 `reflection.md`

Add:

```markdown
- **REFL-WORLD-SNAPSHOT.** A surface/effective-method observation describes
  one published dispatch world. Cached reflection never combines entries from
  multiple worlds.
```

A returned `SurfaceDescriptor` may remain a frozen value after a new world is published; a later query may return a different descriptor.

## 15.6 `typed-interception.md`

Change proxy synthesis cache wording.

Current concept:

```text
cached per (TypeId of T::Surface, viewing module)
```

Replace with:

```text
cached per (surface identity, viewing module, behavioral generation/world),
unless the surface identity itself is proven world-unique for every effective
input used by synthesis
```

Add:

```markdown
- **INT-PROXY-WORLD.** A synthesized proxy class is reused only while the
  route/finality inputs that produced its stubs remain valid in the operation's
  dispatch world.
```

This is P1 cache correctness only. It does not fix the separate P0 question about finality hidden by protocol typing.

---

# 16. P1-11: fix `Bool` and private `Nil`

## 16.1 `class-tower.md` — placement

Current table contains:

```text
Bool, Nil | Object, unchanged
```

Replace with two separate facts:

```text
Bool | Enum → Data → Value
private VM Nil sentinel | outside the surface semantic tower
```

Recommended normative rules:

```markdown
- **TOWER-BOOL-SUM.** `Bool` is the closed two-variant value sum `True |
  False`. Semantically it sits under `Enum`. The VM may keep its immediate
  boolean representation and exact `True`/`False` behavior classes.

- **TOWER-PRIVATE-SENTINEL.** The runtime's private `Nil`/uninitialized
  sentinel is not a surface value and has no semantic position under `Any`,
  `Object` or `Value`. A VM-only `nil_class` or equivalent implementation
  mapping does not create a source type or language-level class identity.
```

## 16.2 Remove the Bool open question

Delete from `class-tower.md#Open`:

```text
Bool as a sum...
```

It is now decided.

## 16.3 Tower diagram

Update the diagram so Bool appears under `Enum`, for example:

```text
Value
└── Data
    └── Enum
        ├── Bool
        │   ├── Bool::True
        │   └── Bool::False
        └── Option<T>
            ...
```

Use the project's chosen exact variant spelling consistently with `sums-and-variants.md` (`Variant`, not legacy “Case” terminology in new prose).

The physical VM class names `True`/`False` may remain an implementation detail.

## 16.4 `core-traits.md` — `HASH-KERNEL`

Current:

```text
Number, String, Symbol, Bool and Nil keep native hash and conform explicitly.
```

Replace with:

```markdown
- **HASH-KERNEL.** `Number`, `String` and `Symbol` keep their kernel/native
  hashing rules and explicit conformance. `Bool`, as a `data` sum, receives
  `Eq`/`Hash` through the ordinary derived-data rules. The private `Nil`
  sentinel is not a language type and has no trait conformance.
```

If Bool's native representation still uses a specialized hash primitive, describe that as an implementation of the derived behavior, not as a tower/conformance exception.

## 16.5 `core-traits.md` derived rules

Clarify that sum `data` is included:

```text
The data derivation rules apply to product and sum data, including nullary variants.
```

This makes Bool's derivation explicit and avoids reintroducing a kernel exception.

## 16.6 Global grep

Search ratified files for standalone language-level references to `Nil`.

Every occurrence must be classified as either:

- private VM sentinel/internal discussion; or
- stale surface-type/class prose that must be removed.

Do not leave statements such as:

```text
Nil conforms to Hash
Nil is under Object
Nil is a surface class
```

---

# 17. P1-13: close `Never::Surface` and vacuous trait conformance

This fix must preserve three existing laws:

```text
Never has no inhabitants.
Never has no class or members.
User impls targeting Never are illegal.
```

Do not “solve” protocol subtyping by inventing fake members.

## 17.1 `type-forms.md` — add bottom-first surface rule

Under `## Never`, after `NEVER-NO-IMPL`, add:

```markdown
- **NEVER-BOTTOM-FIRST.** `Never <: T` is decided by the primitive bottom law
  before nominal, protocol, surface or route decomposition. Therefore
  `Never <: P` holds for every well-formed protocol `P` without constructing a
  surface for `Never`.

- **NEVER-NO-SURFACE.** `Never` is not behavior-bearing and does not derive
  `Behavioral`. `Never::Surface` and `Never::Associated` are therefore not
  ordinary projections. A generic use of `T::Surface` requires the ordinary
  behavior-bearing premise; bottom subtyping alone does not supply it.

- **NEVER-NO-MEMBERS.** Bottom subtyping never derives `Responds`,
  `Understands`, `Accepts`, `Applies`, a route, or a runtime member for
  `Never`.
```

This resolves the `Never::Surface` Open item without adding a `BottomSurface` type.

If a later concrete use case proves that total `SurfaceOf<Never>` is required, that is a separate amendment. Do not add it preemptively.

## 17.2 Restricted vacuous trait conformance

Add:

```markdown
### Vacuous trait conformance

`Never` cannot be a user `impl` target (NEVER-NO-IMPL). The compiler may,
however, derive conformance to a trait whose complete elaborated contract
requires no type-level/class-side witness.

- **NEVER-VACUOUS-TRAIT.** The compiler derives `Never |= Tr` exactly when,
  after supertrait elaboration:
  - `Tr` has no class-side requirement;
  - `Tr` has no associated type requiring a binding;
  - `Tr` has no associated value/static witness requirement;
  - every supertrait satisfies the same condition.

  Instance-side requirements do not block the derivation because no runtime
  value can inhabit `Never`.

- **NEVER-VACUOUS-EVIDENCE.** The resulting evidence is compiler-derived
  vacuous evidence, not a user impl and not a fabricated runtime member table.

- **NEVER-VACUOUS-NO-MEMBERS.** Vacuous conformance never adds entries to
  `Never::Surface` and never makes a runtime receiver possible.

Examples:
- `Hash` is eligible if its elaborated contract remains instance-only.
- `Zero` and `Default` are not eligible because they require class-side values.
- a trait with an associated `Output` binding is not eligible.
```

Do not hard-code `Hash` by declaration identity; eligibility follows from trait shape.

## 17.3 Remove the Open items

Delete:

```text
Never::Surface
Never |= Tr
```

from `type-forms.md#Open`.

Leave trait-parameter variance open.

## 17.4 Add invariants

```text
NEVER-BOTTOM-FIRST
NEVER-NO-SURFACE
NEVER-NO-MEMBERS
NEVER-VACUOUS-TRAIT
NEVER-VACUOUS-EVIDENCE
NEVER-VACUOUS-NO-MEMBERS
```

## 17.5 `surfaces.md`

Add near `Behavioral`:

```markdown
- **SURF-NEVER-NOT-BEHAVIORAL.** `Never` does not derive `Behavioral`.
  Protocol subtyping from `Never` is handled by NEVER-BOTTOM-FIRST, not by a
  synthetic bottom row.
```

Add invariant row.

## 17.6 `core-traits.md`

In the keyed-collection discussion, add a short consequence:

```markdown
`Map<Never, V>` may satisfy its `Hash` key bound through
NEVER-VACUOUS-TRAIT when `Hash`'s elaborated contract is eligible. This is
compiler-derived evidence; it does not give `Never` a `hash` member.
```

Under supporting traits note:

```text
Zero and Default are not vacuously satisfied by Never because their Self.*
requirements require class-side witnesses.
```

---

# 18. P1-10: make memory exhaustion non-recursive and semantically precise

## 18.1 `core-errors.md`

Keep:

```telos
data ResourceExhausted {
  Memory(requested: Int)
  ...
}
```

but redefine its meaning.

Add immediately after the declaration:

```markdown
- **RESOURCE-MEMORY-BUDGET.** `ResourceExhausted::Memory` means that a
  Telos/runtime-managed memory or allocation budget rejected a request while
  the runtime still has enough reserved capacity to construct and raise the
  structured error. It does not promise recovery from arbitrary host allocator
  exhaustion.

- **MEMORY-HOST-OOM-FATAL.** Failure of the host/global allocator outside the
  managed resource policy is fatal under ERR-FATAL-NOT-ERROR. The runtime does
  not recursively attempt to allocate `ResourceExhausted`, a traceback,
  rendered strings or a raise envelope after such a failure.

- **RAISE-MEMORY-DEGRADED.** A managed memory-exhaustion raise may use a
  bounded/degraded envelope path: structured error identity and minimal origin
  are authoritative; human rendering and full traceback materialization may be
  deferred or omitted when the resource policy requires it.
```

### VM mapping table

Split the current broad row.

Map predictable/fallible capacity/resource-policy failures to:

```text
ResourceExhausted
```

Add an explicit row:

```text
host allocator / unrecoverable allocation failure | fatal (ERR-FATAL-NOT-ERROR)
```

Do not claim every existing Rust allocation failure is catchable until the runtime actually routes it through a managed/fallible budget.

## 18.2 `errors.md`

Under “Raising and catching”, add one paragraph:

```markdown
Fatal VM failures are not `Error` values and do not construct `Raised`.
In particular, MEMORY-HOST-OOM-FATAL terminates through the runtime's fatal
path rather than attempting an ordinary catchable raise.
```

This keeps the Error model honest.

## 18.3 `requested: Int`

Add a note:

```text
The managed memory policy records requests in a bounded domain representable
as Int. The fatal host-OOM path never allocates a larger numeric value merely
to report the failed size.
```

Do not add BigInt allocation to the OOM path.

## 18.4 Add invariants

To `core-errors.md`:

```text
RESOURCE-MEMORY-BUDGET
MEMORY-HOST-OOM-FATAL
RAISE-MEMORY-DEGRADED
```

---

# 19. P1-04/P1-11 interaction: update class-tower implementation and amendment prose

After the semantic edits, update the non-normative planning tables in `class-tower.md`.

## 19.1 Implementation table

Add/adjust items so it says:

```text
- create/reparent Any, Value, Data, Enum;
- migrate universal members from Object to Any;
- migrate Bool from the Object hierarchy to the value/sum model;
- preserve immediate Bool representation if desired;
- keep the private Nil sentinel outside surface tower/reflection;
- regenerate Universe artifacts only during later implementation, not this spec patch.
```

## 19.2 Proposed amendments table

Ensure future `docs/specs` amendment notes mention:

- English “object” versus nominal `Object` distinction;
- Bool sum/value placement;
- private Nil remains outside surface values.

---

# 20. P1-07/P1-08 interaction: fix reflection prose completely

Search `reflection.md`, `reified-types.md`, `route-sets.md`, `typed-dispatch.md` for these phrases:

```text
stable TypeId
one extra word
already stored
memoized per TypeId pair
descriptor identity
preallocated so ... doesn't allocate
```

After this patch, allowed meanings are:

### `stable TypeId`

Only:

```text
stable within its owning canonical runtime type arena/world and never rebound
```

### “descriptor identity”

Must mean semantic type identity, not allocation identity of a wrapper.

### memoization

Must be:

```text
bounded, evictable optimization
```

unless it is a query-local visited set needed for termination.

### hot-path allocation

May say:

```text
a cache hit should allocate nothing
```

but must not require permanent strong retention of every descriptor ever reified.

---

# 21. P1-12 interaction: update route-set and proxy cache prose

Search for:

```text
behind a guard
sets can change at load
cache
cached
interned proxy class
```

Every behavior-dependent cache claim needs one of:

```text
world-scoped
world-guarded
input identity proven world-unique
```

Specific required edit in `typed-interception.md`:

Current:

```text
class is cached per (TypeId of T::Surface, viewing module)
```

New:

```text
class is cached per (surface identity, viewing module, behavioral world/generation)
unless surface identity itself proves all synthesis inputs unchanged
```

Specific required edit in `route-sets.md`:

Current dev/REPL cost row:

```text
same analysis, behind a guard, since sets can change at load
```

New:

```text
same optimized binding may be used under WORLD-CACHE-GUARD; publication of a
new effective set invalidates/deoptimizes the old-world binding
```

---

# 22. P1-02/P1-09 interaction: exact `Message` materialization rules

The dual-key model creates three distinct things. Keep them explicit.

```text
actual values
    ├── caller static view: Site::Arguments
    └── selected-arm checked view: Arm::Arguments

Message
    uses Site::Arguments / Site::Result

proceed / transformer
    use Arm::Arguments / Arm::Result
```

Add this explanatory diagram to `typed-interception.md` if useful.

The runtime does **not** need to duplicate the values. The two views are type-level facts over the same evaluated argument values.

`Invocation.message` may materialize those values into a `Message` carrying the caller-site reified `A/R`.

This resolves the P1 caller-type bug without weakening per-arm transformer typing.

---

# 23. P1-06/P1-07 interaction: relation budget versus relation cache

The specs must make this distinction explicit.

```text
semantic admission budget
    controls whether a route type/world is accepted

relation cache
    only makes an accepted relation faster
```

Do not make a cache miss capable of changing:

```text
subtype true → budget failure
```

for a previously admitted ground runtime type.

Recommended cross-reference in `reified-types.md` under `REIFY-ONE-RELATION`:

```markdown
Route-set relation complexity is admitted under ROUTE-RELATION-BUDGET before
runtime publication. Runtime relation caches are evictable; cache eviction
does not make an admitted ground relation semantically undecidable.
```

---

# 24. `README.md` changes after all spec edits

## 24.1 Decision rows

Append the actual BW rows corresponding to the decisions that landed. Use the provisional BW-133–BW-145 mapping if still free.

Each row should name the principal invariant IDs rather than summarizing only implementation intent.

Example:

```text
BW-133 | ... | WORLD-PUBLISHED, WORLD-ONE-OPERATION, WORLD-ATOMIC-PUBLISH,
WORLD-CACHE-GUARD, WORLD-FINAL: effective behavior belongs to immutable
published dispatch worlds; mutation validates and publishes atomically.
```

Keep rows concise but explicit.

## 24.2 Open questions

### Class tower

Current open line includes Bool.

Change from conceptually:

```text
Bool as a sum, immutable collection classes, Object#name, ...
```

to:

```text
immutable collection classes, Object#name, functional update and default inheritability
```

Bool is no longer open.

### Type forms

Change from:

```text
Never::Surface, Never |= Tr and variance on trait parameters
```

to:

```text
variance on trait parameters
```

### Dispatch/world age

Because this P1 patch intentionally does not resolve the P0 policy of which world an already-running activation uses, add or retain an explicit open question such as:

```text
- **Dispatch world age.** `dispatch-world.md` defines coherent immutable worlds
  and cache validity, but whether long-lived activations are pinned or always
  use the newest published world remains to be ratified.
```

Do not let the new world substrate accidentally make the P0 issue disappear from tracking.

## 24.3 Ratified-file index / links

If README has a list/table of ratified design documents, add:

```text
ratified/dispatch-world.md
```

in the dispatch/runtime cluster.

---

# 25. Proposed invariant additions by file

Use this as an editorial checklist.

## `dispatch-world.md`

```text
WORLD-PUBLISHED
WORLD-ONE-OPERATION
WORLD-ATOMIC-PUBLISH
WORLD-CACHE-GUARD
WORLD-CACHE-OPT
WORLD-NEGATIVE-CACHE
WORLD-FINAL
WORLD-RELOAD-FINAL
WORLD-SNAPSHOT
WORLD-LIVE
WORLD-GENERATED
```

## `typed-dispatch.md`

```text
DSP-CACHE-ENTRY
DSP-CACHE-ARG-TYPES
DSP-CACHE-G
DSP-CACHE-WORLD
DSP-WORLD
```

Existing:

```text
MSG-CALLER-TYPED
```

remains authoritative.

## `surfaces.md`

```text
SURF-MULTIARM-TYPING
SURF-NEVER-NOT-BEHAVIORAL
```

## `route-sets.md`

```text
ROUTE-SEND-RESULTFOR
ROUTE-CALLER-KEY-PRESERVED
ROUTE-CACHE-WORLD
ROUTE-CACHE-ARG-TYPES
ROUTE-WORLD
ROUTE-RELATION-BUDGET
ROUTE-ADMISSION-LIMIT
ROUTE-LINK-BOUNDED
ROUTE-RUNTIME-ADMITTED
ROUTE-BUDGET-NO-GUESS
```

Amend semantics of:

```text
ROUTE-STUB-ENTRY
ROUTE-REKEY
```

rather than replacing their names.

## `typed-interception.md`

```text
INT-SITE-ARM
INT-MESSAGE-CALLER
INT-INVOCATION-OPAQUE
INT-INVOCATION-INTERNAL-CONSTRUCTION
INT-INVOCATION-NO-UNWRAP
INT-ARGUMENT-VIEW
INT-MESSAGE-LAZY
INT-NONESCAPE-VIRTUAL
INT-ESCAPE-PROMOTE
INT-PROCEED-REPEATABLE
INT-TARGET-RESELECTS
INT-GC-REENTRY-ROOT
INT-PROXY-WORLD
```

Update existing:

```text
INT-PARAMETRIC
INT-REIFIED
INT-TRANSFORM-KEYS
INT-STUB-PER-ROUTE
INT-MESSAGE-TYPED
```

to Site/Arm terminology.

## `reified-types.md`

```text
REIFY-ID-OWNER
REIFY-ID-NO-REUSE
REIFY-DESCRIPTOR-WEAK
REIFY-INTERNER-BOUNDED
REIFY-RELATION-CACHE
REIFY-RELATION-WORLD
REIFY-EXACT-RECOVERABLE
REIFY-NO-UNIVERSAL-WORD
REIFY-SHARED-SPECIALIZATION
REIFY-IMMEDIATE-SPECIALIZATION
```

Amend:

```text
REIFY-INTERNED
REIFY-ONE-RELATION
```

## `reflection.md`

```text
REFL-WORLD-CACHE
REFL-WORLD-SNAPSHOT
```

Amend:

```text
REFL-INTERNED
```

and stale `Object#class` prose.

## `class-tower.md`

```text
ANY-UNIVERSAL-SURFACE
OBJECT-IDENTITY-SURFACE
TOWER-BOOL-SUM
TOWER-PRIVATE-SENTINEL
```

## `core-traits.md`

Amend:

```text
HASH-KERNEL
```

and add explanatory consequence for `Map<Never,V>`.

## `type-forms.md`

```text
NEVER-BOTTOM-FIRST
NEVER-NO-SURFACE
NEVER-NO-MEMBERS
NEVER-VACUOUS-TRAIT
NEVER-VACUOUS-EVIDENCE
NEVER-VACUOUS-NO-MEMBERS
```

## `final-members.md`

```text
FIN-WORLD
FIN-DIRECT-WORLD
FIN-RELOAD-BODY
```

## `families.md`

```text
FAM-SNAPSHOT-WORLD
FAM-LIVE-WORLD
```

## `core-errors.md`

```text
RESOURCE-MEMORY-BUDGET
MEMORY-HOST-OOM-FATAL
RAISE-MEMORY-DEGRADED
```

---

# 26. Exact stale phrases that must disappear

Run text search after edits. These patterns should no longer survive in their old semantic meaning.

## Cache-key contradiction

```text
one cached verdict per (receiver `TypeId`, send site)
inline-cache entry keyed on (receiver `TypeId`, send site) stores a verdict
```

A receiver/site cache may still exist as the **entry/head** tier, but not as the complete selected-arm/Dynamic-verdict key.

## Caller-key loss

```text
CallKey<S, sel, G, armPack> and calls the handler
```

It must say the stub preserves caller `Site` and selected `Arm`.

## Nonstructural Data exception

```text
data Invocation
Not structural (it holds a callable)
```

`Invocation` is now an opaque class.

## Stale universal owner

```text
impl Object { perform
impl Object { doesNotUnderstand
Object#class -> Behavior is unchanged
```

Use `Any` for universal behavior.

## RouteAt fallback

```text
A multi-arm route ... RouteFor...
Type the send by RouteAt...
```

No multi-arm path ends in `RouteAt`.

## Permanent relation matrix

```text
Results are memoized per pair of TypeIds
Subtype results are memoized per TypeId pair
```

Replace with bounded/evictable cache semantics.

## Mandatory generic word

```text
A generic instance stores one extra word
One TypeId load, already stored
```

Remove.

## Bool/Nil tower exception

```text
Bool, Nil | Object, unchanged
```

Remove.

## Nil trait conformance

```text
Bool and Nil keep native hash and conform explicitly
```

Remove.

## Open Never items

```text
Never::Surface
Never |= Tr
```

Remove from Open after the new rules are present.

---

# 27. Cross-document consistency tests

Before considering the P1 spec patch complete, perform these manual semantic checks.

## 27.1 One send, one phase order

Every ordinary typed multi-arm send must read conceptually:

```text
receiver/effective entry
→ fix G
→ synthesize caller A
→ Applies/RouteFor/ResultFor
→ runtime least-arm selection
```

No document may say:

```text
runtime argument type chooses receiver route set
expected result chooses an arm
RouteAt types a multi-arm send
```

## 27.2 One caller-message model

Every `Message<A,R>` must mean:

```text
A/R = caller-site static types
```

including:

```text
terminal dNU
Message#sendTo
Invocation.message
proxy interception
```

Selected arm narrowing never rewrites `Message`.

## 27.3 One interception model

Every interceptor must have access to:

```text
Site caller key
Arm selected-arm key
```

with:

```text
Message → Site
proceed/transform → Arm
```

No example should revert to a single ambiguous `C` whose meaning changes by paragraph.

## 27.4 One cache invalidation authority

These must all reference `DispatchWorld`:

```text
ordinary send IC
route arm decision cache
Dynamic verdict cache
final direct binding
surface/effective-member cache
proxy synthesized class cache
family snapshot/live behavior
negative lookup cache
```

## 27.5 One runtime type identity model

The ratified set must consistently say:

```text
exact type recoverable
canonical type handle arena-scoped
descriptor wrapper identity nonsemantic
relation cache bounded/evictable
```

and must not reintroduce a process-global forever-growing descriptor/matrix assumption.

## 27.6 One tower classification

After edits:

```text
Any
├── Object   identity-bearing
└── Value
    └── Data
        └── Enum
            ├── Bool
            └── Option<T>
```

Private VM `Nil` is outside this language-semantic tree.

## 27.7 One bottom rule

After edits:

```text
Never <: every proper type/protocol
```

because it is bottom, not because it has a maximal/fake surface.

And:

```text
Never |= Tr
```

only through restricted compiler-derived vacuous evidence, never by user impl or automatic “all traits” conformance.

## 27.8 One memory-error model

After edits:

```text
managed memory budget exhaustion → ResourceExhausted::Memory
unrecoverable host allocator OOM → fatal
```

No document may promise a catchable structured error after the runtime can no longer allocate the error/envelope itself.

---

# 28. Suggested document-edit commit sequence

For an implementer/editor, use small semantic commits rather than one giant prose diff.

## Commit 1 — dispatch-world substrate

```text
add dispatch-world.md
amend final-members.md
amend families.md
amend reflection.md
```

No route cache details yet.

## Commit 2 — send typing and caches

```text
typed-dispatch.md
surfaces.md
route-sets.md
```

Close:

```text
P1-01
P1-05
minimum P1-12 cache/world wiring
```

## Commit 3 — interception model

```text
typed-interception.md
route-sets.md interception/REKEY section
```

Close:

```text
P1-02
P1-03
P1-09
proxy part of P1-12
```

## Commit 4 — route relation bounds

```text
route-sets.md
reified-types.md relation cross-reference
```

Do not merge until `ROUTE_RELATION_LIMIT` is an actual ratified numeric value.

## Commit 5 — reification lifetime and representation

```text
reified-types.md
reflection.md
typed-dispatch.md cost wording
route-sets.md cost wording
```

Close:

```text
P1-07
P1-08
```

## Commit 6 — tower and bottom closure

```text
class-tower.md
core-traits.md
type-forms.md
surfaces.md
```

Close:

```text
P1-04 remaining universal-owner drift
P1-11
P1-13
```

## Commit 7 — memory failure model

```text
core-errors.md
errors.md
```

Close P1-10.

## Commit 8 — README bookkeeping and global audit

```text
docs/work/history/buildwork/README.md
```

Add decisions, remove closed open questions, add dispatch-world age question, run final grep.

---

# 29. Final grep checklist

From repository root, an implementer should conceptually verify these searches.

The exact command syntax is not normative; the point is the expected semantic residue.

## Should have no stale hits in ratified semantics

```text
"Not structural (it holds a callable)"
"data Invocation"
"one extra word: its interned type-argument"
"One `TypeId` load, already stored"
"Object#class -> Behavior is unchanged"
"CallKey<S, sel, G, armPack>"
"Bool`, `Nil` | `Object"
"Never::Surface" under Open
"Never |= Tr" under Open
```

## `impl Object` hits require manual classification

Any remaining `impl Object` must be an identity-stratum API, not a universal method.

## `memoized per TypeId pair` hits require manual classification

No permanent/all-pairs semantic requirement should remain. Query-local memoization is fine; bounded shared cache is fine.

## `cache` hits require manual classification

Every effective-behavior cache must have:

```text
WORLD-CACHE-GUARD
```

or a clear proof that its key is world-unique/behavior-independent.

---

# 30. Acceptance criteria

The P1 spec-fix series is complete only when all of the following are true.

## Semantic correctness

- `typed-dispatch.md` and `route-sets.md` describe compatible cache keys.
- `Message` retains caller-site types through interception.
- `Invocation` has one coherent value category.
- all universal APIs are under `Any`;
- multi-arm typing never ends in `RouteAt`;
- route relation complexity has a deterministic admission policy and fixed ratified limit;
- TypeId/descriptor/cache lifetimes are explicit and bounded;
- exact reification is representation-independent;
- interception can be optimized without making allocation strategy semantic;
- memory exhaustion has a non-recursive failure model;
- Bool obeys Value laws and Nil is outside the semantic tower;
- every behavior-dependent cache/final direct binding has world validity;
- Never bottom subtyping does not fabricate behavior and vacuous conformance is restricted.

## Cross-document coherence

No invariant in one ratified file is contradicted by another.

In particular:

```text
MSG-CALLER-TYPED
ROUTE-STUB-ENTRY
INT-MESSAGE-CALLER
```

must agree.

And:

```text
REIFY-INTERNED
REFL-INTERNED
REIFY-ID-OWNER
REIFY-DESCRIPTOR-WEAK
```

must agree.

And:

```text
WORLD-FINAL
FIN-WORLD
ROUTE-FINAL-UNIFORM
INT-PROXY-WORLD
```

must agree.

## Scope discipline

The patch must still explicitly leave the separate P0/P2 issues open rather than accidentally “resolving” them through vague prose.

---

# 31. Resulting architecture after the P1 fixes

After these amendments, the ratified proposal should have the following clean separation.

```text
caller static semantics
    CallKey Site
    Message<Site::Arguments, Site::Result>
              │
              ▼
published DispatchWorld
    receiver → effective selector entry
              │
              ▼
multi-arm selection
    runtime argument types → selected Arm
              │
              ├── interception/transform uses Arm
              ├── caller reflection/message keeps Site
              └── target proceed may reselect under ordinary send
```

Runtime type metadata becomes:

```text
canonical type arena/world
    TypeId / exact specialization handles
            │
            ├── live values reach exact type metadata
            ├── descriptor values may be weakly materialized
            └── relation caches are bounded and evictable
```

The class/value tower becomes:

```text
Any
├── Object
│   └── identity-bearing classes/capabilities
└── Value
    ├── opaque kernel values
    └── Data
        ├── structural products
        └── Enum
            ├── Bool
            └── other sums

private VM Nil sentinel
    └── outside the surface semantic tower
```

And bottom remains:

```text
Never
    no inhabitants
    no class
    no members
    no Surface projection
    <: every proper type by the primitive bottom law
    |= only vacuous-eligible traits through compiler-derived evidence
```

That is the P1 closure target.

It removes the current internal contradictions without prematurely fixing representation, forcing unbounded caches, inventing fake bottom behavior, or conflating caller types with runtime-selected arms.
