# Target runtime execution model

## Goal

Reduce steady-state Telos execution to operations that are proportional to the values actually changing at runtime. Compilation, lowering, artifact validation and method/world publication should prepare immutable execution structure once.

## 1. Structured executable call sites

Introduce a canonical executable call-site record conceptually equivalent to:

```rust
struct ExecutableCallSite {
    selector: Symbol,
    base_selector: Symbol,
    layout: ExecutableInvocationLayout,
    kind: ExecutableCallKind,
    boundary: SendBoundaryKind,
    static_target: Option<ExecutableInvocationTarget>,
    flags: CallSiteFlags,
}
```

This is conceptual; implementation should reuse existing `ExecutableSendSite`, semantic-lowering target records, `InvocationLayout`, selector metadata and artifact schema rather than duplicate them.

Required predecoded facts include:

- exact selector symbol;
- base selector identity;
- method/getter/setter/subscript kind;
- positional count;
- labels in physical order;
- setter-value lane;
- whether Family gateway behavior is possible/required;
- checked/proven/unrecorded boundary;
- optional compiler-selected exact callable/route/trait target;
- environment recipe identity where needed.

Hot execution must not allocate strings or label vectors to rediscover these facts.

## 2. Warm dynamic send

Target:

```text
load site
load receiver
derive cheap behavior key
probe IC(site, behavior key, world generation)

hit:
  apply site-known boundary policy
  activate cached selected method

miss:
  generic dispatch using the same structured site
  refill cache
```

The slow path is still allowed to inspect hierarchy, rest methods, Family behavior, interception and dNU.

## 3. Guarded specialized operators

Generic operator bytecode/call sites may quicken after observing a stable built-in immediate shape:

```text
Add -> GuardedIntAdd
Mul -> GuardedIntMul
FloorDiv -> GuardedIntFloorDiv
Rem -> GuardedIntRem
Compare -> GuardedIntCompare
```

Each quickened form must encode the invalidation authority required to prove that direct built-in numeric behavior is currently equivalent to generic bilateral semantics.

On failure:

```text
dequicken or execute generic operator slow path
```

Overflow must promote through the exact shared integer kernel; it must not wrap.

## 4. Compiler-selected direct activation

When semantic analysis has already selected an exact callable and the artifact carries stable identity/evidence, lowering may emit a direct selected invocation form.

Conceptually:

```text
InvokeSelected {
    target,
    site,
    environment_recipe,
    guard/world authority
}
```

Execution:

1. evaluate receiver/arguments exactly as today;
2. validate minimal required world/identity guard;
3. materialize only environment evidence the target actually needs;
4. activate the known method/closure;
5. preserve checked-return/interception behavior when the call site requires it.

This is not a source-level static-call semantic. It is an optimization of a call whose dynamic result is already proven under explicit authority.

## 5. Exact bound callable representation

A repeatedly invoked acquired exact callable should retain sufficient execution state:

```text
receiver
selected executable method/callable
structured invocation layout
environment/evidence
viewer/access authority if required
dispatch-world lease/generation if capture semantics require it
```

Then `call` can enter the selected target without rediscovering method families.

Pattern/wildcard Family values remain a separate, potentially dynamic path.

## 6. Direct component access

Lower component reads to compact descriptor/slot operations when:

- the component identity is compiler-proven;
- representation descriptor is known;
- foreign/transplanted layout guards remain satisfied;
- no user-visible getter dispatch is required by semantics.

The generic reflection/getter path remains available.

## 7. Interpreter hot state

Move toward a loop-local hot execution state:

```rust
struct HotFrameState {
    frame_identity: FrameTokenOrGeneration,
    callable: Rc<Callable>,
    ip: usize,
    stack_offset: usize,
}
```

Do not key IP hoisting only by closure identity: two fibers/frames may execute the same closure at different IPs.

Synchronize hot state at all frame/fiber/reentry transitions. Rich diagnostic/authority metadata may remain in the canonical `CallFrame` or a cold sidecar.

## 8. Safepoint fast predicate

The legal safepoint boundary remains. The common path should become close to:

```rust
if unlikely(self.pending_runtime_work != 0) {
    self.service_runtime_work();
}
```

GC pressure, cancellation/resource control and reactor readiness can set bits/epochs. Exact step accounting remains exact where enabled.

## 9. Virtual products first; compact materialized values only as a residual optimization

The canonical first strategy for immutable `data` is LANG005.C1.P2:

```text
semantic product
 -> prove non-escaping/local use
 -> scalar component frame slots
 -> direct scalar projection
 -> materialize through ProductLayout/ProductStorage only on escape
```

This avoids aggregate representation entirely.

Only residual values that must materialize should be considered for a compact runtime representation.

Any compact materialized representation must preserve:

- nominal behavior identity;
- exact runtime type/generic evidence where required;
- reflection;
- equality/hash laws;
- GC tracing;
- canonical descriptor/product-layout semantics.

`Money(Int)` is a benchmark case for measuring residual materialization, not a type to special-case.

## 10. Deoptimization/invalidation model

Every specialization must name its invalidation authority. Possible authorities include:

- immutable artifact-selected callable identity;
- dispatch-world generation;
- per-class behavior epoch if introduced;
- frozen historical-world lease;
- sealed core numeric behavior contract;
- representation descriptor generation.

Never use a guard that is only heuristically correlated with validity.

## 11. JIT boundary

After the above, a baseline/JIT tier can consume:

- structured call sites;
- explicit quickened opcodes;
- stable deoptimization IDs;
- exact selected invocation targets;
- compact representation descriptors;
- source-span/logical-frame metadata.

That is the point at which native inlining, scalar replacement, loop optimization and escape analysis can be added without rebuilding the semantic model inside the JIT.


## 12. Authority lattice for optimized execution

Every fast path should be described in terms of the strongest authority it possesses.

From weakest to strongest:

```text
observed monomorphic receiver
  < behavior-key + world-generation cache
  < compiler-proven call-site shape
  < installed stable callable identity
  < selected executable target with runtime guard
  < frozen historical-world selected target
```

The stronger authority may skip work performed by weaker layers, but only within its scope.

For example:

- RTO-010 gives a cheap receiver behavior guard but does not prove the selected method.
- RTO-002 proves call shape but does not prove receiver method identity.
- RTO-004 may prove target identity but still require a world/invalidation guard.
- RTO-005 may retain a frozen historical target whose semantics intentionally differ from current-world lookup.

This lattice should be documented in types/APIs. Avoid helpers that accept an ambiguous "already resolved" boolean.

## 13. Hot-path API shape

The current VM helpers are semantically comprehensive and therefore parameter-rich. As structured sites become available, prefer explicit prepared structures over ever-longer argument lists.

A conceptual split:

```rust
struct PreparedInvocation<'a> {
    site: &'a ExecutableInvocationSite,
    receiver_idx: usize,
    receiver: Value,
    authority: CallerAuthority,
    world: DispatchWorldCapture,
}

enum ResolvedTarget {
    Cached(MethodRef),
    Selected(SelectedExecutableTarget),
    Bound(BoundExecutableTarget),
}
```

Then activation consumes a prepared invocation plus resolved target.

This is not a required exact API. The rule is that "prepared call shape", "dispatch resolution", and "activation" should become distinct seams so each can be optimized and tested independently.

## 14. Miss path must refill, not duplicate

When a specialized/IC guard fails:

```text
fast path miss
  -> generic semantic resolution
  -> validate result
  -> publish/refill cache or specialization
  -> invoke
```

Do not maintain a separate second implementation of lookup inside the fast path. One generic resolution function should remain the source of truth for misses.

This is especially important for:

- method redefinition;
- rest fallback;
- Family gateway behavior;
- bilateral operators;
- route heads;
- interception/dNU.

## 15. Artifact validation responsibilities

The artifact validator/admission layer must reject malformed optimized metadata before execution.

Examples:

- invocation-site index outside pool;
- selector symbol inconsistent with encoded structural shape;
- label count inconsistent with arity;
- setter lane on a non-setter;
- selected target whose stable owner/callable identity is not admitted;
- call-environment recipe from another prototype/pool;
- representation descriptor that does not match the data constructor;
- impossible quickening seed state.

Runtime hot paths may use unchecked indexing only if existing project safety policy and prior validation justify it; this plan does not itself authorize unsafe operations.

## 16. Performance budget layering

After M2 specialization, a useful conceptual budget for one ordinary monomorphic call is:

```text
receiver/key guard
+ world/version guard
+ stack/frame activation
+ callee bytecodes
+ semantically required argument/result checks
```

Selector parsing, label allocation, hierarchy search, generic environment synthesis and diagnostic construction should not appear in that budget on a successful stable hit unless the call's semantics genuinely require them.

For one immediate integer operation, the target budget is:

```text
operand tag/key checks
+ machine operation
+ overflow/policy branch
```

with exact kernel or generic bilateral semantics only on exceptional/fallback lanes.
