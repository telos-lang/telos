# Status

**IMPLEMENTATION_IN_PROGRESS / SOURCE_IMPLEMENTED / UNVERIFIED / NOT_RUNTIME_VERIFIED**

Updated: 2026-12-05 on `feat/const-data`.

The active replacement candidate remains isolated in:

```text
packages/weave-composable-api/
```

The original `packages/weave/` remains untouched. Do not cut over, rename, or delete it yet.

## Current implementation state

The candidate is substantially beyond the original direct-transform planning
snapshot. Source implementation now includes:

- direct result-transform façades `catching<S>`, `quieting<S>`,
  `measuring<S>`, and `deferring<S>`, with target `T` inferred;
- public `ResultSurface<S, F>` composition vocabulary;
- targetless semantic layer factories and reusable policy/attachment separation;
- zero-layer `weave(target) -> T` identity;
- immutable observation surfaces and detached collection observations;
- tracing, memoization, retry, circuit, rate-limit, quota, contract, reflection,
  registry, and multimethod hardening described in the package handoff;
- a narrowed semantic root API rather than promotion of implementation machinery.

The compatibility `Weave.of(...).with(...).build` path remains intentionally
available as a behavior/order oracle.

## Ordinary Proxy gate

The ordinary Proxy source/spec mismatch has now been implemented in source.
The relevant implementation series includes:

```text
5bf20622a2  proxy: make ordinary source surface explicit
3045e259b9  weave: verify explicit proxy source surface
88451d58a3  weave: consume explicit proxy source surfaces
8ff9bada60  weave: align proxy verification handoff
```

Ordinary Proxy now has the intended conceptual contract:

```telos
Proxy<S, T, I>(of target: T, via interceptor: I) -> S
  where S |= Protocol,
        T <: S,
        I |= Intercept<S>
```

The semantic checker implements **PROXY-S-SELECT-ONCE** with this precedence:

```text
1. explicit S
2. contextual expected protocol S
3. creator-view T::Surface
```

After selection, `T <: S` and `I |= Intercept<S>` validate the frozen source
surface. Lowering projects creation evidence from `S`; ordinary `S` remains
available in the runtime generic environment, and `rawSynthesize` reifies
generic slot 0 as `S`.

Focused regressions cover explicit narrowing, contextual selection, generic
wrapper forwarding, invalid targets, and Dynamic-target rejection. The
compatibility builder and `Grant.revocable<T>` now consume explicit source
surfaces so ordinary package verification exercises symbolic source forwarding.

**None of this is execution-proven yet.** No successful local compile/runtime
result has been recorded for this series.

## Static correctness follow-up

A concurrent static audit closed five immediate source-surface gaps: runtime
preservation of structural source identity, generic contextual-`S` selection,
runtime recovery of a generic structural selector scope, fail-closed ordinary
native S transport, and transforming-proxy runtime transport of source S rather
than target T. Creation no longer adds a second structural membership proof
under the Universe native viewer.

Three larger runtime seams remain intentionally open because partial fixes would
be unsound during the optimizer merge: exact source route-domain/arm synthesis
(including rest-pattern narrowing), semantic generated-proxy type identity
independent of creator/world state, and creator-authority-aware runtime
structural membership. The package handoff contains the exact code seams and
required direction.

## Mandatory next gate

Because the Universe callable ABI changed, refresh the local toolchain and
canonical Universe artifact before interpreting package failures:

```sh
packages/weave-composable-api/scripts/probe.sh tools
packages/weave-composable-api/scripts/verify.sh
```

The first command rebuilds Archon/Telos and runs the canonical Universe
`ensure` path. The second now includes both:

```text
proxy_creation --run
direct_transforms --run
```

in addition to package check/tests/examples/bench compile validity and the
negative attribute probes.

Repair compile/type/runtime failures in the explicit-S Proxy path before
starting another major API slice.

## Layered composition boundary

Do **not** add layered `weave(target, layer...)` overloads yet.

Once the explicit-S Proxy gates are green, implement direct behavior-preserving
composition conservatively, beginning with one and two layers (fixed arities are
acceptable). Preserve:

```text
weave(target)                  == target
weave(target, outer)           == outer(target)
weave(target, outer, inner)    == outer(inner(target))
```

Each layer must be an actual explicit-source ordinary Proxy; the composition
helper must not add a façade proxy. Keep the compatibility builder until direct
composition matches its call order, behavior, generated surface, error
propagation, fresh-attachment semantics, and explicit shared-resource behavior.

## Verification status

No current package verification result is recorded. In particular, this status
does **not** claim:

- canonical Universe rebuild success;
- `archon check` success for `weave-composable-api`;
- runtime or transformations test success;
- executable-artifact explicit-S Proxy success;
- direct-transform runtime success;
- layered `weave` readiness.

Record exact commands and results here and in
`packages/weave-composable-api/docs/HANDOFF.md` after the focused gates run.
