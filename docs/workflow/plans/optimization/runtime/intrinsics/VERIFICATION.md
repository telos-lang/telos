# Runtime intrinsic verification specification

Status: **RATIFIED IMPLEMENTATION SPECIFICATION**

RIF is accepted only when semantic equivalence, artifact safety, structural work removal, allocation behavior, and timing all agree.

A faster microbenchmark alone is insufficient.

---

## 1. Verification model

Every implemented intrinsic family is tested against the ordinary Telos path as an oracle.

Verification is divided into five independent questions:

1. **Semantic parity** — does the intrinsic produce the same Telos behavior?
2. **Artifact parity** — does source-free capture/admission/materialization preserve that behavior?
3. **Structural removal** — did the intended VM/dispatch/activation work actually disappear?
4. **Resource parity** — are allocation, GC rooting, limits, and errors preserved?
5. **Performance** — does the default release build improve without whole-program regressions?

All five are required for broad rollout.

---

## 2. Path forcing

Tests must be able to force/observe both:

```text
intrinsic path
generic oracle path
```

for the same semantic operation.

Accepted techniques include:

- compiling one fixture with RIF publication enabled and one with an intentionally ineligible-but-equivalent route;
- a test-only feature flag that disables runtime-intrinsic emission while preserving semantics;
- direct canonical-kernel/primitive comparisons;
- hand-constructed bytecode for VM-level stack-contract tests.

Do not rely on “the generic path probably ran” without structural evidence.

---

## 3. Semantic parity dimensions

Compare:

- result value;
- result runtime type/representation where semantically observable;
- exact integer value;
- Float behavior/bit pattern where required;
- Boolean/Ordering behavior;
- thrown error family;
- error payload;
- source span/call-site attribution;
- private `Unsupported`/decline behavior;
- checked/intercepted boundary behavior;
- caller authority behavior;
- source execution vs artifact-loaded execution.

---

## 4. First immediate Int matrix

For add/sub/mul:

| Case | Expected |
|---|---|
| small positive immediate pair | fast intrinsic hit |
| negative values | fast intrinsic hit |
| zero | fast intrinsic hit |
| min/max nonoverflow boundary | fast intrinsic hit |
| positive overflow | intrinsic promotion slow path |
| negative overflow | intrinsic promotion slow path |
| multiply sign combinations | exact result |
| result fits immediate | zero allocation |
| result requires LargeInt | one semantic result allocation, no temporary operand BigInts |
| lhs LargeInt, fast-shape-only site | representation miss -> generic fallback |
| rhs LargeInt, fast-shape-only site | representation miss -> generic fallback |
| LargeInt under complete-domain site | intrinsic semantic slow lane |
| unrelated numeric/custom value | no eligible site or genuine miss |

Overflow must never increment generic fallback merely because i64 overflowed.

---

## 5. i128 promotion differential

During kernel migration, compare new i128-based overflow normalization against the previous canonical BigInt route for:

- `i64::MIN`;
- `i64::MAX`;
- `MAX + 1`;
- `MIN - 1`;
- `MAX * MAX`;
- `MIN * -1`;
- mixed signs;
- zero multiplication;
- configured bit limits immediately below/at/above result width.

Require identical value or error.

---

## 6. Immediate comparison matrix

For `<`, `<=`, `>`, `>=`:

- equal values;
- negative/positive crossing;
- min/max;
- zero;
- LargeInt fallback/slow-lane policy;
- source/artifact parity.

Expected successful immediate lane:

```text
allocation = 0
overflow path = 0
result = immediate Bool
```

---

## 7. Float matrix

For each Float operation:

- +0.0;
- -0.0;
- NaN;
- ±Infinity;
- smallest/largest finite;
- smallest subnormal;
- representative normal values;
- signed-zero-sensitive cases;
- unordered comparison behavior;
- total ordering separately where applicable.

Use bitwise comparison where Telos semantics require exact payload/sign preservation.

Do not assume all Float comparison APIs share the same NaN law.

---

## 8. Bool/Char immediate matrix

Verify:

- raw Bool recognition;
- True/False semantic result;
- Char scalar boundaries;
- invalid/non-Char carriers miss or remain ineligible;
- zero allocation.

If Bool class identity distinguishes `True`/`False`, confirm intrinsic result construction preserves that value-level behavior without calling `Value::class()` on the hot path.

---

## 9. Structural read matrix

For length/index/projection operations:

- empty storage;
- singleton;
- large storage;
- first/last index;
- negative-index semantics where supported;
- out-of-range;
- nested Option wrapping;
- heap object element;
- immediate element;
- source/artifact parity.

Option-producing reads must allocate zero wrapper objects.

---

## 10. `TryRuntimeIntrinsic` stack contract

### Hit

Before:

```text
[..., lhs, rhs]
```

After:

```text
[..., result]
```

### Genuine miss

Before:

```text
[..., lhs, rhs]
```

At miss target:

```text
[..., lhs, rhs]
```

No kernel side effect may occur before a genuine miss is committed.

No operand may be consumed.

---

## 11. `RuntimeIntrinsic` stack contract

Before:

```text
[..., operands]
```

After successful execution:

```text
[..., result]
```

A forged/mismatched representation must be rejected by admission or reported as an internal invariant failure in direct VM construction tests; it must not silently route to generic dispatch.

---

## 12. Cold fallback CFG tests

Compiler tests must inspect emitted bytecode and assert the baseline shape:

```text
main body:
  operand producers
  TryRuntimeIntrinsic
  hot continuation
  ...
  Return

cold region:
  ReserveScratchLocal
  ReserveScratchLocal
  generic candidate
  ReleaseScratchLocal
  ReleaseScratchLocal
  Jump continuation
```

The hot main region must not contain bilateral scratch preservation for an eligible intrinsic site.

---

## 13. Hot structural zero-count requirements

For a successful immediate scalar bilateral hit:

```text
ReserveScratchLocal        = 0
ReleaseScratchLocal        = 0
bilateral preservation SetLocal/Pop = 0
bilateral reload GetLocal  = 0

BilateralPreferReflected   = 0
ArmBilateralCandidate      = 0
TryInvokeExact             = 0
DisarmBilateralCandidate   = 0

selector decode/intern     = 0
inline-cache probe         = 0
method lookup              = 0
MethodObject lookup        = 0

source CallFrame push      = 0
native activation          = 0
NativeMethodContext        = 0
InvocationLayout           = 0
ArgumentView               = 0
argument Vec allocation    = 0
```

These are acceptance assertions.

---

## 14. Representation guard tests

For guarded immediate binary Int execution:

- both immediate -> hit;
- lhs non-immediate -> miss/slow lane;
- rhs non-immediate -> miss/slow lane;
- Some(Int) wrapper metadata -> not raw immediate Int;
- existential carrier -> baseline miss;
- Float -> miss.

The guard must not consult `Value::class()`.

Add instrumentation/test hooks sufficient to assert class lookup count stays zero.

---

## 15. Guaranteed representation tests

For a `Guaranteed` site:

- opt.proof.guaranteed-representation-proofs has published an explicit verifiable guarantee basis;
- the first accepted basis is `CanonicalDomain`;
- artifact admission independently proves the exact operation/callable domain has the claimed unique physical representation;
- compiler/admission emits `RuntimeIntrinsic`;
- release execution contains no normal representation eligibility branch;
- debug/internal checks may assert invariant without changing release path;
- source-free capture/admission reconstructs the proof without source text;
- forged portable guaranteed proof is rejected unless semantically valid.

Negative representation-proof fixtures must reject or keep `TryRuntimeIntrinsic` for:

- any Int domain claiming `CanonicalDomain -> ImmediateInt`;
- existential/Option-wrapped domains not covered by the claimed canonical carrier;
- any operation/callable whose trusted domain descriptor reports variable representation;
- any compiler-local range/dataflow claim lacking a separately admitted stable evidence basis.

Include a hostile artifact mutation that flips a valid guarded Int site to `Guaranteed { ImmediateInt..., CanonicalDomain }`; admission must reject it before execution.

---

## 16. Assembly/codegen verification

Source code that appears cheap may compile poorly.

For the guarded pair helper, inspect release assembly/IR and verify the common path is equivalent to:

```text
metadata operations
one common miss branch
machine arithmetic/comparison
overflow branch where applicable
```

Reject regressions that accidentally introduce:

- repeated helper calls;
- Option-heavy branching;
- class projection;
- heap access for immediate tags;
- multiple unpredictable guard branches without justification.

Record representative assembly snapshots or machine-instruction counts in perf notes, not in the portable ABI spec.

---

## 17. Native metadata tests

Test:

- macro accepts `runtime_intrinsic`;
- generated surface preserves it;
- accessor returns expected operation;
- exact typed arm identity is retained;
- duplicate conflicting mapping fails;
- illegal operation/arity/arm fails;
- native catalog fingerprint changes when mapping changes;
- existing `NativeIntrinsicId` behavior is unchanged.

---

## 18. Semantic negative tests

No intrinsic publication for:

- virtual callable;
- residual bilateral orientation;
- two live orientations;
- unresolved entry guard;
- checked/intercepted boundary;
- required call environment;
- unresolved caller authority;
- unrelated user method with same selector;
- unrelated type with same method name;
- unsupported fast shape;
- source wrapper without certificate;
- representation guarantee that cannot survive lowering.

---

## 19. Bytecode tests

Test:

- `BYTECODE_NAMES`;
- `Bytecode::VARIANTS`;
- dense indices;
- 8-byte size assertion;
- portable tag round-trip;
- portable ABI bump;
- control-flow classification;
- operand domain;
- stack transfer;
- relative miss branch target;
- backward cold rejoin branch;
- disassembly;
- opcode histogram inclusion.

If tags 157/158 are no longer free at landing, tests use final allocated tags.

---

## 20. Artifact hostile tests

Mutate valid artifacts to create:

- out-of-range intrinsic site;
- unknown operation tag;
- illegal shape;
- invalid `Guaranteed` proof;
- invalid coverage;
- wrong stable callable;
- callable mapped to another operation;
- missing native anchor;
- wrong native anchor;
- wrong typed arm;
- anchor operation mismatch;
- wrong operand count;
- invalid miss target;
- stack-underflow edge;
- `RuntimeIntrinsic` pointing to a guarded fallback-requiring site;
- old-schema downgrade with non-empty intrinsic rows.

All must fail formal admission before execution.

---

## 21. Source-free parity

For every implemented family:

```text
compile source
  -> inspect intrinsic proof/bytecode
  -> capture executable
  -> encode
  -> make source unavailable
  -> decode
  -> formal admission
  -> materialize
  -> inspect resolved intrinsic
  -> execute
```

Require identical semantic results/errors and equivalent structural RIF behavior.

---

## 22. Deferred cold-block validation

Test multiple RIF sites in one function.

Verify:

- each miss branches to correct cold stub;
- stubs are unreachable by normal fallthrough;
- each stub uses the active local depth captured at its original site;
- scratch slots do not corrupt later lexical locals;
- cold success releases all scratch slots before rejoin;
- result stack at continuation matches hot path;
- closure/open-upvalue relocation remains correct.

Include nested scopes and captured locals.

---

## 23. Bilateral dispatch-world regression

Because scratch reservation currently manages bilateral dispatch-world lifetime, add targeted loop tests:

1. one iteration reaches generic fallback;
2. a later operand evaluation mutates/publishes method state;
3. next iteration misses RIF;
4. cold reservation clears stale lease before candidate capture;
5. candidate sees current post-operand world.

Also test:

- repeated RIF hits after one generic fallback;
- frame return/non-local unwind prunes stale owner;
- unsupported exhaustion still clears the world.

---

## 24. Allocation verification

Feature-gated allocator/heap counters should verify:

### Must allocate zero

- small Int add/sub/mul;
- Int comparisons;
- Float arithmetic;
- Float predicates;
- Bool/Char operations;
- length queries;
- String byte count/raw equality;
- immediate-result hash;
- tuple/data projection;
- Option-producing indexed reads.

### May allocate

- Int overflow to LargeInt;
- String construction operations;
- other semantically allocating results.

For overflow promotion, verify no temporary heap LargeInt operands are allocated from two immediate inputs.

---

## 25. GC/rooting verification

For allocating intrinsic slow paths:

- force GC due before result allocation where test infrastructure permits;
- use object-valued operands/elements;
- verify operands remain live;
- verify result is rooted/published correctly;
- verify no stale borrowed heap reference survives mutation/collection boundary;
- compare with ordinary primitive path.

---

## 26. LargeInt borrow verification

When complete-domain lanes land:

- use object identity/debug counters to detect operand cloning if practical;
- compare very large positive/negative values;
- exercise allocation during result normalization;
- ensure borrowed operands are released before mutable heap access;
- comparison/hash lanes allocate no result BigInt.

---

## 27. Error/provenance parity

For every raising kernel, compare:

- error enum/family;
- payload;
- source span;
- call/operator site;
- traceback location;
- any user-visible message normalization.

Intrinsic execution must not expose internal helper/native source locations.

---

## 28. Wrapper certificate tests

When opt.runtime.source-wrapper-intrinsics lands:

- valid trivial wrapper certifies;
- body edit invalidates;
- delegated callable change invalidates;
- normalization version change invalidates;
- added side effect invalidates;
- added error translation invalidates;
- added authority/boundary behavior invalidates;
- source-free artifact revalidates certificate.

---

## 29. Post-emission CFG/branch-inventory tests

Before quickening/fusion acceptance, opt.bytecode.cfg-transform-safety must prove the in-memory independent-entry inventory includes every implementation-time relative branch form.

At the audited baseline this includes at least:

```text
Jump
JumpIfFalse
JumpIfNone
Loop
GuardBool
GuardBlock
TryInvokeExact
JumpIfUnsupported
ArmBilateralCandidate
TryRuntimeIntrinsic
```

plus any new branch-bearing bytecode present when implemented.

Tests must demonstrate the existing superinstruction pass refuses to fuse across an interior instruction targeted by each applicable branch family.

---

## 30. Quickening tests

For local/local and local/constant input plans:

- only statically adjacent eligible producer patterns quicken;
- opt.bytecode.cfg-transform-safety reports no independent entry into the producer/intrinsic interior;
- debugger/exact-step mode can disable quickening;
- stack/provenance remains equivalent;
- portable artifact unchanged;
- result/error parity exact;
- physical producer dispatch is not skipped unless the opt.runtime.safepoint-polling-fast-path batching/service-cadence contract authorizes it;
- when batching is disabled/service is due, execution falls back to ordinary physical opcode boundaries.

Add a control fixture that requests/observes execution-control service between logical producer/intrinsic operations and prove quickening does not make that service observably late under the accepted opt.runtime.safepoint-polling-fast-path policy.

---

## 31. Predicate/branch fusion tests

Verify:

- Bool has exactly one control-flow consumer;
- fused and unfused branches choose identical targets;
- no Bool allocation/materialization counter on fused path;
- source span/error provenance remains at comparison/branch site as specified;
- NaN/unordered Float predicates preserve semantics;
- exact stepping disables or expands fusion where required;
- opt.bytecode.cfg-transform-safety reports no independent entry into the fused predicate/branch interior;
- physical branch dispatch is skipped only under the opt.runtime.safepoint-polling-fast-path batching/service-cadence contract;
- when batching is not legal, the same artifact executes the unfused logical instructions.

---

## 32. Execution-lane contract tests

For every operation that has more than one representation lane, verify trusted behavioral flags are lane-specific.

Required forcing examples:

```text
NumberMul + ImmediateIntImmediateInt
    may_allocate = true
    because overflow can promote

NumberMul + FloatFloat
    may_allocate = false
```

Also verify:

- operation structural descriptor reports the same operand/result count for both lanes;
- artifact cannot forge `may_allocate`, `may_reenter`, fusion or micro-run eligibility;
- materialized `ResolvedRuntimeIntrinsic.flags` match the exact operation/shape/coverage lane contract;
- micro-run/fusion selection consumes resolved lane flags, not operation-wide defaults.

---

## 33. Runtime counters

Development/performance builds expose at least:

```text
intrinsic_attempts[op]
intrinsic_fast_hits[op]
intrinsic_slow_lane_hits[op]
intrinsic_representation_misses[op]
intrinsic_generic_fallbacks[op]
intrinsic_overflow_promotions[op]
intrinsic_allocations[op]
intrinsic_wrapper_elisions[op]
intrinsic_branch_fusions[op]
intrinsic_quickened_sites[op]
```

Counters are diagnostic only and must not participate in authority.

---

## 34. Counter build versus timing build

Do not report counter-instrumented timings as performance results.

Use:

### Structural build

Counters/instrumentation enabled for deterministic work counts.

### Timing build

Default release configuration with counters disabled.

Both builds must use equivalent source/artifacts/toolchain configuration apart from instrumentation.

---

## 35. Performance benchmark protocol

For every major phase:

1. warm up;
2. run repeated samples;
3. record median and dispersion;
4. compare same benchmark input;
5. separate source compile time from runtime where needed;
6. run both micro and whole-program controls;
7. record opcode retirement/counter differences separately from wall time.

Do not infer whole-program benefit from a single tight loop.

---

## 36. Interpreter-layout control

Telos has historical evidence that source/code layout changes in the interpreter can move benchmark results materially even when a new opcode is never executed.

Therefore every opcode-bearing RIF performance decision must include a layout-control protocol.

At minimum compare:

- baseline;
- baseline with semantically inert/layout-control change where existing perf methodology provides one;
- RIF implementation;
- previous known-good build.

Do not attribute a ±few-percent movement exclusively to RIF semantic work removal without controlling layout noise.

---

## 37. Minimum first-slice benchmark set

1. isolated forcing Int operation loop;
2. mixed arithmetic loop;
3. comparison loop once predicates land;
4. Ecom fiscal/pricing workload relevant to numeric sends;
5. generic dispatch regression control;
6. source-free artifact execution;
7. workload with frequent LargeInt misses;
8. workload with almost-all immediate hits.

This separates best-case fast path from miss-heavy behavior.

---

## 38. Guard hit-rate acceptance

A guarded site should have a high expected hit rate.

Record:

```text
fast_hits / attempts
representation_misses / attempts
generic_fallbacks / attempts
```

If a hot site repeatedly alternates immediate/LargeInt and generic fallback dominates, prioritize complete-domain semantic slow lanes rather than accepting branch-miss overhead indefinitely.

---

## 39. Regression stop conditions

Stop expansion if:

- semantic parity fails;
- artifact parity fails;
- error provenance differs;
- hot path still activates callable/native ABI;
- hot bilateral path still runs scratch machinery;
- zero-allocation lane allocates;
- guard miss rate invalidates expected workload model;
- interpreter layout causes material whole-program regression;
- cold fallback corrupts locals/upvalues/dispatch world;
- source wrapper cannot be certified cleanly.

Fix before adding another family.

---

## 40. Acceptance definition

An intrinsic family is accepted only when:

```text
semantic differential       PASS
artifact hostile tests      PASS
source-free parity          PASS
stack/CFG validation        PASS
allocation/rooting contract PASS
structural counters         show intended removal
release timing              improves beyond noise or is a necessary,
                            negligible-cost substrate for the next measured family
whole-program controls      show no material regression
```

A microbenchmark speedup with a whole-program regression is not acceptance.
