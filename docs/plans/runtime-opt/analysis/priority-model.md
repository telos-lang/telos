# Runtime optimization priority model

## Purpose

The RTO ticket order is not a promise that every item should be implemented. This document ranks work by **expected leverage**, **confidence that the mechanism exists**, **semantic risk**, and **dependency value**.

No percentage speedup is asserted before RTO-001.

## Scoring dimensions

### Leverage

- **Very high** — repeated in nearly every hot iteration and can remove multiple VM operations.
- **High** — frequent in one major workload or enables multiple later optimizations.
- **Medium** — measurable but narrower or depends on workload shape.
- **Low/deferred** — useful only after earlier work.

### Confidence

- **Confirmed** — current source directly shows repeated work.
- **Strong hypothesis** — source supports it but runtime frequency is unmeasured.
- **Measurement-only** — mechanism may be small in current release.

### Risk

- **Low** — immutable/predecoded metadata, instrumentation.
- **Medium** — caches/representation-preserving refactors.
- **High** — semantics/world authority/control-flow/GC.
- **Very high** — Value representation/JIT.

## Current ranking

| Rank | Ticket / program | Leverage | Confidence | Risk | Why |
|---:|---|---|---|---|---|
| 1 | RTO-001 | foundational | confirmed gap | low | every later decision needs attribution |
| 2 | RTO-002 | very high | confirmed source work | medium | selector/layout work occurs before warm IC hits |
| 3 | RTO-003 | very high for fiscal | confirmed bilateral machinery; cost unmeasured | high | many bytecodes/lookup/activation can surround tiny Int ops |
| 4 | RTO-005 | very high for pricing if Ecom uses live exact Family | strong | high | bound callable executed 10k/100k times |
| 5 | LANG005.C1.P2 / RTO-009 P1 | high for pricing | canonical plan exists | medium-high | can eliminate Data materialization entirely |
| 6 | RTO-006 | high if component reads frequent | confirmed direct path + repeated descriptor work possible | medium | Money/Rate/Policy fields are hot |
| 7 | RTO-004 | high strategic leverage | exact target infrastructure confirmed | high | static proof can remove lookup across rich typed calls |
| 8 | RTO-007 | medium-high possible | historical + source suspicion | high | whole-interpreter tax, but LLVM may already optimize it |
| 9 | RTO-008 | medium-high possible | source-confirmed polling | high concurrency risk | per-opcode service path can tax every workload |
| 10 | RTO-010 | medium/enabling | design exists | medium-high | cheap warm IC guard; benefit clearer after RTO-002 |
| 11 | RTO-011 collector changes | evidence dependent | allocation hypothesis | high | fiscal proves GC is not the only bottleneck |
| 12 | RTO-009 compact materialized Value | residual | evidence dependent | very high | scalar replacement should run first |
| 13 | RTO-012 JIT | highest ultimate ceiling | architecture future | very high | premature until M2 executable model is stable |

## Why RTO-002 remains near the top

Current `invoke_at` performs immutable call-shape reconstruction before the ordinary cache can hit.

That means an inline cache hit does not imply a cheap call.

RTO-002 is attractive because:

- work is source-confirmed;
- semantics are mostly immutable;
- it improves ordinary calls, Family calls and selected calls;
- it simplifies future JIT input;
- it reduces host allocation from selector/label construction.

Its main cost is compiler/artifact/schema breadth, not semantic uncertainty.

## Why RTO-003 is ahead of frame/GC work

Fiscal spends ~17.8 µs/application despite relatively little domain-object churn.

Current compiler source confirms bilateral operators can execute a multi-bytecode state machine before reaching immediate numeric primitives.

Therefore numeric/operator execution is a more direct first target than collector replacement.

If RTO-001 shows fiscal operator dispatch is already mostly eliminated by semantic bilateral plans, demote RTO-003 and promote RTO-007/008.

## Why RTO-005 is pricing-specific

Pricing binds a callable once and invokes it for every order.

The exact performance impact depends on what `&policy.apply(_)` lowers to.

If it is a live exact Family and each invocation decodes selector shape + resolves current-world method, RTO-005 is extremely high leverage.

If it is already a frozen/direct BoundMethod with cheap activation, RTO-005 should be narrowed or closed.

This is why the disassembly/object-kind trace is a gate, not optional documentation.

## Why LANG005 P2 precedes compact Data Value work

The strongest optimization for short-lived immutable products is not "smaller allocation." It is **no aggregate allocation**.

LANG005 P2 already defines the canonical product virtualization strategy.

Only values forced to cross materialization boundaries remain candidates for compact materialized representation.

## Why RTO-004 is strategically high but not necessarily first

Direct selected invocation turns Telos's rich type system into runtime performance evidence.

It matters broadly for future workloads, but the three current Ecom microbench registrations may not exercise many trait/associated exact targets.

Therefore implement an existing exact target category after call-site structure is ready, then use broader workloads to quantify value.

## Why RTO-010 is not top-three

The DispatchKey proposal is architecturally sound, but current warm calls pay selector/layout/world work before or around the cache guard.

Remove larger call-site reconstruction first. Then class derivation becomes a cleaner standalone target.

## Re-ranking rule

After each major checkpoint, recompute ranking from:

```text
counter frequency
× measured/sample cost
× amount of removable work
÷ semantic/implementation complexity
```

Do not preserve the original order for project-management convenience.

## Suggested first implementation campaign

A high-confidence campaign is:

```text
RTO-001 instrumentation
 -> RTO-002 fixed ordinary call-site shape
 -> RTO-003 one numeric operator
 -> trace and optimize Ecom exact Family under RTO-005
 -> qualify LANG005 P2 + RTO-006
 -> reprofile
```

Only then choose among frame, polling, DispatchKey, GC or broader selected calls.
