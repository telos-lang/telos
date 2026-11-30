# I5 — Typed Interception Runtime and Proceed Capability

**Status:** Proposed implementation specification.
**Prerequisites:** I1 exact arm evidence, I2 shared route kernel, I3 call-key descriptors, and the existing VM send/access boundaries. Proxy stubs and the typed `Invocation`/`Proceed` runtime are new implementation work; they are specified by ratified documents but are not present in current source.
**Open dependency:** O1 forwarding placement must be resolved before final public API cleanup; existing `forward(to:)` remains functional until then.

## 1. Objective

Implement interception with capability-oriented public semantics, preserving the ratified typed behavior and fast-path allocation requirements. The current source does not contain a typed interception runtime to refactor.

Implement:

```text
Proceed<S,Arm> capability semantics
Invocation provides Proceed
Intercept<S> / Transform<S,T> exact witness delivery
frame-local logical Invocation/Proceed
escape/identity promotion
stacked-proxy Site rebasing
fresh-world target reselection
```

## 2. Proxy entry pipeline

A proxy route entry should execute approximately:

```text
incoming exact send
    ↓
proxy exact/rest route entry
    ↓
resolve target-effective finality in the target-send world
    ├── final/sacred → bypass handler as already specified
    ▼
fix/inherit G for this call
    ↓
select proxy exposed Arm using I2
    ↓
construct/identify exact Site key
construct/identify exact Arm key (`Intercepted<S>`)
    ↓
create logical interception frame
    ↓
invoke exact Intercept/Transform conformance witness
    ↓
intercept<Site,Arm>(Invocation view)
```

No Dynamic lookup of the handler selector is part of this path.

### 2.1 Sealed proceed authority

`Proceed<S,Arm>` conformance is compiler/VM-owned and unforgeable by ordinary user `impl`. Generic middleware may consume `P |= Proceed<S,Arm>` but cannot fabricate it. Add a negative compile test for any attempted user implementation.

## 3. Interception frame

A conceptual internal structure:

```rust
struct InterceptionFrame {
    site: RuntimeCallKeyId,
    arm: ResolvedRouteArmKey,
    selector: SelectorId,
    fixed_generics: RuntimeTypeArgumentSlice,
    argument_window: StackWindow,
    target_or_next_layer: Value,
    authority: RuntimeAccessAuthority,
    continuation_recipe: RuntimeProceedTarget,
}
```

Names/fields are illustrative. The requirements are:

- enough typed state for `Invocation` projections;
- enough authority/path state for fresh target sends;
- no requirement to store an exact target method as continuation semantics;
- no stale stack location after escape.

## 4. Nonescaping fast path

When escape/identity analysis proves the invocation capability does not outlive the frame and no observable `===` identity requires materialization:

- `Invocation` may be a virtual/compiler value;
- `Proceed` may be an intrinsic capability over the frame;
- `arguments` may view the call window;
- `selector`/`typeArguments` derive from call-key/frame metadata;
- `message` remains unmaterialized unless read.

Target: zero mandatory heap allocations for a no-op nonescaping interceptor.

## 5. Escape promotion

If the invocation/proceed capability escapes, is stored, returned, captured by an escaping closure, or otherwise requires durable observable identity:

1. allocate/promote a traced capability object or equivalent durable storage;
2. root/copy target/next-layer references;
3. copy or durably reference original arguments;
4. retain exact selector, fixed G, arm/site type identity, and creator authority;
5. do **not** retain the interception-time world as the future send world;
6. sever all raw stack-window pointers/indices that could become invalid.

Repeated proceed calls remain legal after promotion.

## 6. Proceed lowering

`inv.proceed()`:

```text
obtain captured original arguments
    ↓
start fresh target/next-layer send
    ↓
capture latest compatible world at send boundary
    ↓
use exact selector + fixed G
    ↓
ordinary target declaration resolution
    ↓
I2 target arm selection
    ↓
invoke selected target method
    ↓
check/return within Arm::Result contract
```

`inv.proceed(with: exprs)`:

```text
evaluate exprs first under ordinary semantics
    ↓
validate/build Arm::Arguments values
    ↓
then capture target send world
    ↓
perform the same fresh send
```

Do not implement proceed as `invoke(captured_resolved_arm_key)` or exact captured-method invocation.

## 7. Repeated worlds

Test an escaping proceed capability:

```text
P captured in W17
P.proceed() -> W17 behavior
publish compatible W18
P.proceed() -> W18 behavior
```

if the calls occur on the corresponding sides of publication.

This must coexist with I4 frozen `DynamicRoute` semantics.

## 8. Exact handler witness invocation

At proxy construction, retain/compile the exact conformance witness needed for:

```text
I |= Intercept<S>
```

or:

```text
X |= Transform<S,T>
```

At each handler call:

- `Site` and `Arm` are explicit ground generic arguments;
- no handler generic inference is performed;
- no handler route arm is selected based on those types;
- the generic body is the one conformance implementation checked parametrically.

If the runtime representation of generic trait methods currently relies on dynamic lookup, introduce a dedicated exact witness call lowering rather than weakening this rule.

## 9. `Site` rebasing through stacked proxies

For outer proxy `B` wrapping inner proxy `A`:

1. incoming caller forms `Site0` against B's exposed surface;
2. B selects `OuterArm` and invokes B's handler;
3. B's `proceed()` is a new send to A;
4. A's initiating site is formed from that new call:

```text
CallKey<
  InnerSurface,
  OuterArm::Sel,
  OuterArm::Generics,
  OuterArm::Arguments,
>
```

5. A selects its own `InnerArm`.

Add explicit tests proving inner `Invocation.message` reflects the rebased site rather than original `Site0`.

## 10. Message projection

`Invocation.message`:

- uses `Site::Arguments` and `Site::Result`;
- uses the already-fixed `Site::Generics`;
- preserves exact selector;
- materializes only on demand;
- never changes because `Arm` is narrower.

No typed handler delivery path constructs `Message` eagerly.


### Handler witness exactness negative test

Give a handler type additional ordinary `intercept`-named overloads/route arms that would be more specific for a concrete `Site`/`Arm`. Proxy delivery must still invoke the single `Intercept<S>`/`Transform<S,T>` conformance witness with explicit ground type arguments; the extra overloads must not participate in a second route selection.

## 11. Reflection opacity

Ensure runtime reflection on `Invocation` / proceed-capable promoted objects cannot enumerate private native fields that reveal:

```text
target
next proxy
interceptor/transformer object when not otherwise exposed
current/previous world
route planner pointer
exact hidden implementation
creator authority token internals
argument backing storage
frame id/pointer
```

Conformance/type reflection may reveal the public `Proceed<S,Arm>` relationship and ground call-key descriptors.

## 12. Finality and transform preservation

Preserve existing target-effective finality rules:

- final target entry bypasses handler;
- finality decision and target invocation use the same captured target-send world;
- transformed proxies must preserve semantically identical mapping for target-final entries;
- compatible world publication must preserve existing proxy assumptions or reject the update.

Do not move finality into `Intercepted` evidence.

## 13. Forwarding decision

Until O1 is resolved, preserve the ratified `Invocation.forward(to:)` behavior and implement it through the same fresh-send boundary principles:

```text
fixed selector/G/Arm contract
chosen explicit target
latest world at forward call boundary
ordinary route resolution/reselection
```

Do not accidentally remove it during `Proceed` class-to-trait migration.

## 14. GC stress tests

Add stress cases where:

- handler invokes guest code before proceeding;
- GC occurs during that guest re-entry;
- invocation escapes through a closure;
- target and original arguments are otherwise unrooted;
- repeated proceed occurs after multiple GCs/world publications.

Verify no stale stack references and no premature collection.

## 15. Allocation tests

Measure:

```text
no-op nonescaping handler
handler reading selector only
handler reading arguments without escape
handler reading message
escaping invocation
escaping proceed capability
stacked proxies
```

Expected qualitative results:

- first three: zero mandatory heap allocations attributable to Pack/Message/Invocation/Proceed wrappers;
- reading message: allocation permitted if message representation requires it;
- escape: bounded promotion allocation;
- stacked proxies: no mandatory message allocation.

## 16. Acceptance gate

I5 is complete when:

- handler delivery uses exact conformance witnesses;
- user source cannot implement/fabricate `Proceed<S,Arm>`;
- public proceed semantics no longer require a standalone primitive `Function` class;
- fresh live target reselection is proven by tests;
- fixed G is preserved;
- stacked-site rebasing is implemented/tested;
- no-erasure/lazy-message semantics remain;
- escape promotion and GC stress pass;
- finality/authority behavior remains unchanged;
- extra handler `intercept` overloads cannot create a second delivery-selection dimension;
- forwarding is either explicitly migrated by O1 or preserved unchanged.
