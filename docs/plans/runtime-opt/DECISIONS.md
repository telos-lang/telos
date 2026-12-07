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

## RTO-D003 — Prepared call metadata belongs in the in-memory executable, but need not duplicate portable selector data

Selector kind, base selector, positional count, label identities/order, setter lane and call-boundary classification are not properties that should be recovered from encoded text at every execution.

opt.call.predecoded-call-sites stores them in a sparse in-memory invoke-site pool.

For the first implementation, source-free materialization reconstructs that prepared shape once from the already-durable selector + instruction arity. Do not add redundant portable shape fields or a schema bump solely for derived hot metadata.

Encoded selector identity remains canonical for artifact/reflection purposes.

## RTO-D004 — Static semantic proof may authorize faster execution

A compiler-proven exact callable or selected trait/route target may lower to a more direct executable operation when the artifact carries sufficient identity and world/invalidation authority. Lack of proof falls back to ordinary dynamic dispatch. This preserves Telos's dynamic model while allowing precise code to run precisely.

## RTO-D005 — Numeric specialization starts with one exact single-candidate runtime intrinsic

The first opt.runtime.numeric-operator-specialization implementation specializes only a bilateral site whose semantic plan proves one exact executable orientation and `CandidateBinding::Exact`.

It is implemented through the shared RIF `TryRuntimeIntrinsic` path. The first Int lane distinguishes semantic `Int × Int` from the narrower `ImmediateInt × ImmediateInt` fast representation. LargeInt inputs miss to the unchanged bilateral path; overflow from immediate inputs remains a hit and may promote through the canonical BigInt kernel.

An exact closed/final callable does not require an artificial per-execution world-generation lookup merely because activation is bypassed. World/generation guards belong to later virtual/current-world authority classes.

Two-candidate adaptive quickening is follow-on work, not the first implementation.

## RTO-D006 — Do not replace GC before proving GC is dominant

Pricing allocation pressure is a hypothesis. Fiscal is already expensive without the same object-allocation stream. opt.heap.ecom-allocation-gc-pressure therefore instruments allocation and GC first; collector replacement is a later consequence only if pause/trace/allocation evidence justifies it.

## RTO-D007 — Call-site predecoding precedes JIT work

A JIT should consume compact structured executable metadata. It should not spend engineering complexity optimizing around selector parsing, boxed invocation layouts, or opaque generic call preparation that the interpreter could have eliminated first.

## RTO-D008 — Live Family is cached live; BoundMethod remains frozen

Current runtime semantics are explicit:

- an exact `FamilyObject` retains receiver/selector/access publication authority and resolves against live dispatch semantics;
- a `BoundMethodObject` retains a frozen Method/route binding.

opt.call.bound-exact-call-fast-path may retain a prepared shape and a disposable `{method, world_generation}` cache on an exact live Family. Generation mismatch must execute the existing live resolver.

It may not freeze the first selected Method merely to make repeated calls cheaper.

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

## RTO-D015 — Current Value bits 40–63 are Some specialization, not reserved

On the current branch:

```text
meta 0..7   = ValueTag
meta 8..39  = Some depth
meta 40..63 = Some specialization (SPEC_MASK)
```

There are no free reserved metadata bits.

opt.runtime.dispatch-key-inline-cache-guard therefore uses bits 40–63 as a depth-discriminated union: Some specialization when wrapped, optional DispatchKey only when unwrapped. opt.data.compact-immutable-values's recommended compact one-field Data representation uses payload bits, not these metadata bits.

Any future representation plan must preserve this ownership explicitly.


## RTO-D016 — LANG005 scalar replacement is already complete; opt.data.compact-immutable-values owns only attribution/residual representation

Current LANG005 checkpoint records C0–C5 complete and production `ProductOptimizationMode::Enabled`.

opt.data.compact-immutable-values therefore begins by counting existing `Virtualize` / `Materialize(MaterializationReason)` decisions on Ecom. It does not implement another scalar-replacement engine.

Only residual materialized values may justify the later compact representation.

## RTO-D017 — Live Family and frozen BoundMethod must remain distinct

Current source establishes different semantics:

- `FamilyObject` retains live contract/publication authority and does not freeze an old Method;
- `BoundMethodObject` retains a frozen Method/route binding;
- `MethodFamilyObject` retains an immutable captured family snapshot.

opt.call.bound-exact-call-fast-path may cache live Family resolution under world/version guards, but may not convert live Family semantics into BoundMethod semantics.

## RTO-D018 — Numeric specialization consumes LANG003 bilateral lowering

opt.runtime.numeric-operator-specialization builds on the existing `BilateralPreferReflected`, `TryInvokeExact`, candidate-arm and Unsupported machinery.

It does not define a second operator resolver.

Compiler semantic bilateral plans remain authoritative for candidate viability.

## RTO-D019 — Direct selected calls reuse one executable target-pool architecture

The module-function `CallFunction` plan and current `ExecutableSemanticPool` provide the architectural precedent.

opt.call.statically-selected-direct-invoke should converge on:

```text
stable semantic target identity
 -> executable target pool
 -> VM-local materialized target/cache
 -> selected activation
```

Do not create independent direct-target pool types for every feature unless their authority semantics genuinely differ.

## RTO-D020 — Data component optimization starts from existing dedicated bytecodes

`GetDataComponent` and `GetDataProductSlot` are already direct data/product operations.

opt.data.component-field-access-specialization optimizes descriptor/layout/projection cost and integrates virtual products. It does not reclassify ordinary Data component reads as a missing direct-dispatch feature.


## RTO-D021 — Invoke-site metadata uses sparse per-site storage

opt.call.predecoded-call-sites should replace the dense per-instruction `Chunk::caches: Vec<Cell<Option<InlineCache>>>` with:

```text
compact instruction -> invoke-site index
+
sparse invoke-site pool containing prepared shape + mutable IC
```

This removes hot selector/layout reconstruction and also stops paying a full IC cell for non-invoke instructions.

The first implementation keeps bytecode operands and portable selector identity unchanged.

## RTO-D022 — Interpreter frame optimization begins with full-copy elimination, not local IP

opt.bytecode.interpreter-frame-registerization Stage A removes the source-level full `CallFrame` copy and retains canonical `frame.ip` updates.

Local IP/registerized frame state is a second stage only if optimized assembly/profile still shows material frame/IP traffic after opt.runtime.safepoint-polling-fast-path.

The existing closure-only callable-hoist guard is never extended to IP.

## RTO-D023 — Reactor optimization is event/cadence driven, not one monolithic pending-work word

opt.runtime.safepoint-polling-fast-path keeps three contracts distinct:

- execution control;
- GC safepoint legality;
- reactor ingress.

The first optimization gives worker/external completions an atomic ingress signal and polls timers/pollables on a bounded bytecode cadence. Execution-control deadline/cancellation semantics are unchanged in the first patch.

## RTO-D024 — DispatchKey optimization metadata is semantically invisible

A Value carrying an embedded DispatchKey and the otherwise identical UNKNOWN-key Value must compare identically under guest-visible equality, hashing and exact-sameness semantics.

In particular, `Value::same_bits`/`===` behavior must mask DispatchKey bits when `some_depth == 0`; while wrapped, the same bits remain Some-specialization data and retain current wrapper semantics.


## RTO-D025 — Runtime intrinsic fast paths have one reusable architecture

opt.runtime.numeric-operator-specialization remains the first measured numeric specialization slice, but reusable intrinsic identity, guard bytecode, kernel execution, Float/mixed Number expansion, standard-library intrinsic catalog and portable validation are owned by [`docs/plans/runtime-intrinsics-fast-path/`](../runtime-intrinsics-fast-path/README.md).

opt.call.statically-selected-direct-invoke remains the path for exact selected calls that still require callable activation semantics. Runtime intrinsics are used only when semantic proof authorizes bypassing activation and executing the canonical kernel directly.


## RTO-D026 — Static Int and immediate Int are different facts

Telos `Int` includes immediate integers and heap LargeInt values. Numeric runtime specialization must therefore separate semantic type/domain proof from physical fast-shape proof.

The first RIF/opt.runtime.numeric-operator-specialization integer lane is `ImmediateInt × ImmediateInt`; LargeInt operands fall back. An immediate-operation overflow may still create a LargeInt result through the canonical kernel without deoptimizing.
