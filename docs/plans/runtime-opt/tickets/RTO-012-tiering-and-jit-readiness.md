# RTO-012 — Stabilize Tier-1 executable specialization; use a Cranelift baseline spike only after readiness

Priority: **P2 / deferred**  
State: **DEFERRED — no production JIT implementation now**  
Depends on: RTO-002/003/004/005/006 and post-M2 reprofile.

## Problem

A native tier can eventually remove interpreter dispatch and enable cross-call scalar replacement, but implementing it before the interpreter has a structured executable model would duplicate unresolved semantics in native code.

The runtime first needs stable representations for:

- prepared invocation sites;
- exact selected targets;
- guard/world invalidation;
- live Family versus frozen binding;
- Data/product materialization;
- numeric specialization;
- deoptimization/source identity.

## Recommended solution — normative

Treat the optimized interpreter as **Tier 1** and make its metadata explicitly reusable by a future native tier.

Do **not** start a general JIT now.

When readiness gates are satisfied, the first native experiment should be a **small baseline Cranelift tier spike**, not an optimizing compiler.

Cranelift is the preferred spike backend because the first goal is fast compilation and straightforward runtime-helper calls, not maximum optimization. Revalidate the backend choice against the then-current dependency/toolchain before implementation.

## Tier model

```text
Tier 0 — canonical generic bytecode interpreter
Tier 1 — prepared/quickened interpreter
         RTO-002 sites
         RTO-003 guarded numeric ops
         RTO-004 selected targets
         RTO-005 exact Family cache
         RTO-006 prepared product access

Tier 2 — baseline native compilation
         bytecode/basic blocks -> native
         same runtime helpers/guards
         explicit safepoints
         side exits to Tier 0/1

Tier 3 — optimizing native compiler
         inlining
         escape analysis
         scalar replacement
         guard elimination
         LICM
         representation specialization
```

RTO-012 only prepares/validates Tier 2 architecture.

## Readiness gate

Do not begin the native spike until all are true:

1. RTO-002 prepared invocation-site representation is stable;
2. selected executable targets have stable source-free identity;
3. live-world/frozen-target invalidation is explicit;
4. Tier-1 numeric guards have a generic side exit;
5. product materialization is representation-independent;
6. post-M2 profiles still show interpreter dispatch/activation as substantial;
7. benchmark hotness is high enough to amortize compilation.

If one is missing, keep optimizing/cleaning Tier 1.

## First native spike scope

Compile exactly two synthetic/real functions:

### A. Fiscal-like closed integer loop

Properties:

- locals;
- branches/backedge;
- immediate integer arithmetic;
- no dynamic method miss on the hot path.

Purpose: prove Value/register mapping, safepoints and side exit.

### B. Monomorphic prepared method-call loop

Properties:

- one RTO-002 invocation site;
- one cache/target guard;
- selected activation/runtime helper;
- guard-failure side exit.

Purpose: prove executable-site reuse and world invalidation.

Do not start with full Ecom.

## Baseline compiler architecture

Translate bytecode basic blocks directly.

Do not introduce an optimizing SSA pipeline in the first spike.

Conceptually:

```text
verified bytecode CFG
 -> native basic blocks
 -> Value locals in machine registers/stack slots
 -> runtime helper calls for rich semantics
 -> explicit guard branches
 -> safepoint calls at required boundaries
 -> side exit reconstructs interpreter state
```

The baseline tier is successful if it removes opcode dispatch while reusing runtime semantics.

If native code needs to reimplement selector resolution, bilateral semantics or Data typing, the executable substrate is not ready.

## Deoptimization/side-exit state

Every side exit must reconstruct:

- callable/prototype;
- bytecode IP;
- operand stack height/values;
- locals;
- runtime type environment;
- conformance environment;
- home-frame/non-local-return identity;
- fiber identity;
- checked/callee return boundary state required by the logical frame.

Use stable executable site/IP coordinates.

The first baseline tier may restrict compilation to frames/functions whose state map is straightforward rather than pretending arbitrary deoptimization is already solved.

## World invalidation

For direct/quickened operations:

- native code compares the same world/behavior guards as Tier 1;
- mismatch side-exits or calls the generic runtime helper;
- do not patch raw Method pointers without a dependency/invalidation model.

Historical/frozen BoundMethod semantics remain distinct from live Family/current-world sends.

## GC

Native code must expose exact guest roots at safepoints.

The spike may use conservative placement of safepoints at:

- calls;
- allocation;
- backward branches;
- explicit runtime service.

But root maps for Telos Values must be precise enough for the existing collector contract.

Backend stack-map capability is a mandatory production criterion.

## Product optimization relationship

LANG005 already proves intraprocedural virtual products in the bytecode compiler.

Tier 3 should generalize the same rule across inlined calls:

```text
Money values
 -> inline DiscountPolicy.apply/Money.plus
 -> prove non-escape
 -> retain minorUnits scalar
 -> materialize only on deopt/escape/reflection
```

Do not build a separate product semantics in the JIT.

## Hotness/tiering policy — deferred until spike succeeds

Only after correctness:

- count loop backedges/callable entries;
- compile after threshold;
- cap code-cache memory;
- measure compile-time amortization for CLI workloads.

Do not add hotness counters to production before a native tier exists.

## Production backend decision

Before committing to Cranelift for production, compare the spike against alternatives on:

- compile latency;
- generated-code quality;
- stack maps/GC integration;
- side-exit/deopt support effort;
- platform coverage;
- binary footprint;
- maintenance burden.

The ticket recommends Cranelift for the first spike, not as an irrevocable language architecture decision.

## Acceptance for the spike

The spike is successful when:

- both workloads execute correctly under native code;
- source-free executable metadata is sufficient;
- world-guard failure returns to correct generic semantics;
- GC and errors work at supported safepoints;
- native tier is materially faster after including compilation cost at a documented hotness level.

## Stop conditions

- No production JIT before readiness gates.
- No LLVM/Cranelift backend choice encoded in portable Telos artifacts.
- No second method/type resolver in native code.
- No optimizing tier before the baseline side-exit/root-map model is correct.
