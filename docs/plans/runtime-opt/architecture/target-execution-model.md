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

## 9. Compact nominal immutable values

Eligible small immutable data may use a compact representation if it can preserve nominal behavior identity and generic evidence.

Candidate eligibility should be explicit and conservative:

- immutable;
- fixed small payload;
- payload representable without heap indirection or with shared compact backing;
- no hidden identity semantics;
- reflection can reconstruct the nominal descriptor;
- GC can correctly determine whether payload contains references.

`Money(Int)` is an archetypal benchmark candidate, not a special-cased type.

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
