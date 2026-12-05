# Runtime optimization decisions

These are planning decisions. They constrain implementation shape but do not change language semantics.

## RTO-D001 — Release guest execution is the optimization boundary

Benchmark `BENCH ns/iter` values are the primary runtime signal. Compilation, semantic analysis, cache validation, artifact load and VM setup must be recorded separately. Debug execution is correctness/developer evidence, not a throughput target.

## RTO-D002 — Fast path means guarded semantic equivalence

Every optimization that bypasses generic runtime work must carry a guard or compiler/runtime authority proving that the bypass is valid. Guard failure returns to the existing generic semantic path. No fast path may silently reinterpret:

- method lookup;
- bilateral/reflected operator preference;
- interception;
- `doesNotUnderstand`;
- private/protected access;
- checked call boundaries;
- route selection;
- runtime generic/conformance environments;
- historical dispatch-world capture.

## RTO-D003 — Structural call metadata belongs in the executable

Selector kind, base selector, positional count, label identities/order, setter lane, call boundary classification, and known static call evidence are not properties that should be recovered from encoded text at every execution. They should be represented in chunk/prototype call-site metadata and validated during lowering/admission.

Encoded selector text remains canonical for reflection/wire identity where required. The optimization is to stop parsing it on the hot path, not to invent a second selector language.

## RTO-D004 — Static semantic proof may authorize faster execution

A compiler-proven exact callable or selected trait/route target may lower to a more direct executable operation when the artifact carries sufficient identity and world/invalidation authority. Lack of proof falls back to ordinary dynamic dispatch. This preserves Telos's dynamic model while allowing precise code to run precisely.

## RTO-D005 — Numeric specialization preserves the generic bilateral floor

Immediate integer arithmetic may use guarded specialized execution. The generic bilateral operator semantics remain authoritative when:

- either operand is not the expected immediate representation;
- core operator behavior is not covered by the optimization authority;
- reflected/subclass preference is relevant;
- overflow requires exact promotion;
- interception or another observable dynamic mechanism applies.

## RTO-D006 — Do not replace GC before proving GC is dominant

Pricing allocation pressure is a hypothesis. Fiscal is already expensive without the same object-allocation stream. RTO-011 therefore instruments allocation and GC first; collector replacement is a later consequence only if pause/trace/allocation evidence justifies it.

## RTO-D007 — Call-site predecoding precedes JIT work

A JIT should consume compact structured executable metadata. It should not spend engineering complexity optimizing around selector parsing, boxed invocation layouts, or opaque generic call preparation that the interpreter could have eliminated first.

## RTO-D008 — Optimize exact bound capabilities as capabilities

A bound exact `Family`/method reference is not treated as an ordinary source spelling that must restart discovery on every call. Its runtime representation may retain receiver, selected callable, call shape, environment and world lease required to invoke directly. Capture/history semantics remain mandatory.

## RTO-D009 — Representation optimizations are nominally transparent

Compact data/value representation must preserve:

- nominal type and behavior identity;
- reflection;
- equality/hash laws;
- generic type/conformance evidence;
- GC/root semantics;
- field/component observation;
- serialization/artifact boundaries where values can cross them.

No representation ticket is permission to erase nominal identity into raw integers.

## RTO-D010 — Performance tickets require both structural and timing gates

A timing improvement alone can be noise or a semantic shortcut. Every accepted change should have:

1. a structural counter or disassembly/source invariant showing the intended work was removed;
2. correctness/differential coverage;
3. controlled release timing on the relevant micro and Ecom workloads.


## RTO-D011 — Artifact-loaded execution must receive the same optimization as source execution

Any structured call-site, selected-target, representation or specialization metadata that affects steady-state execution must survive the portable artifact path or be deterministically reconstructed during admission.

A source-only optimization is insufficient because Archon/package execution is artifact-centered. Source-free execution is also a correctness boundary used throughout the project.

## RTO-D012 — Cache identity and semantic world authority are separate concepts

A receiver behavior key answers "what behavior class is this value?" A dispatch-world generation answers "which method publication world is authoritative?" A selected target answers "which executable did semantic/lowering evidence choose?"

These identifiers may be compared in one fast path, but they must not be collapsed into one token. Conflation makes historical captured worlds and redefinition semantics unsound.

## RTO-D013 — Quickening state is disposable execution state

Adaptive specialization may be discarded and rebuilt without changing program meaning. Portable artifacts should carry semantic/executable facts, not machine-specific or run-history-specific profile state, unless a future profile-guided format is explicitly designed.

This keeps artifact identity deterministic and prevents execution history from becoming semantic authority.

## RTO-D014 — Cold diagnostics may remain rich

The runtime does not need to make diagnostics, reflection, malformed-artifact rejection or cache-miss handling as cheap as the successful hot path. It is acceptable for slow paths to decode selector text, allocate diagnostic structures or traverse richer metadata when doing so preserves clarity.

Optimization should remove repeated cost from successful steady-state execution, not obscure every cold path.

## RTO-D015 — Representation and dispatch specialization share one metadata budget

`Value` metadata is a scarce global resource. DispatchKey, wrapper state, compact-data descriptors and future immediate representations must be designed together. No RTO ticket owns bits independently.

The first representation-changing implementation must publish an explicit bit allocation and exhaustion strategy.


## RTO-D016 — LANG005.C1.P2 owns product scalar replacement

For non-escaping `data` products, the canonical first optimization is the existing LANG005 representation-aware product optimizer.

RTO-009 does not create a parallel scalar-replacement engine. Its compact materialized representation work is residual and evidence-gated after LANG005 P2.

## RTO-D017 — Live Family and frozen BoundMethod must remain distinct

Current source establishes different semantics:

- `FamilyObject` retains live contract/publication authority and does not freeze an old Method;
- `BoundMethodObject` retains a frozen Method/route binding;
- `MethodFamilyObject` retains an immutable captured family snapshot.

RTO-005 may cache live Family resolution under world/version guards, but may not convert live Family semantics into BoundMethod semantics.

## RTO-D018 — Numeric specialization consumes LANG003 bilateral lowering

RTO-003 builds on the existing `BilateralPreferReflected`, `TryInvokeExact`, candidate-arm and Unsupported machinery.

It does not define a second operator resolver.

Compiler semantic bilateral plans remain authoritative for candidate viability.

## RTO-D019 — Direct selected calls reuse one executable target-pool architecture

The module-function `CallFunction` plan and current `ExecutableSemanticPool` provide the architectural precedent.

RTO-004 should converge on:

```text
stable semantic target identity
 -> executable target pool
 -> VM-local materialized target/cache
 -> selected activation
```

Do not create independent direct-target pool types for every feature unless their authority semantics genuinely differ.

## RTO-D020 — Data component optimization starts from existing dedicated bytecodes

`GetDataComponent` and `GetDataProductSlot` are already direct data/product operations.

RTO-006 optimizes descriptor/layout/projection cost and integrates virtual products. It does not reclassify ordinary Data component reads as a missing direct-dispatch feature.
