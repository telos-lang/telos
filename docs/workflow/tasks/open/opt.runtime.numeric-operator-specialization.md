---
ticket_code: T0069
---

# opt.runtime.numeric-operator-specialization — First measured numeric runtime-intrinsic slice

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-core/src/vm/runtime_intrinsic.rs::resolve_runtime_intrinsic and execute_complete_int_lane share numeric authority; semantic_lowering.rs selects execution lanes.

**Remaining** Measure selected numeric operations in release separately from Ecom and source-free correctness. Compare fast hits, complete-domain misses, dispatch counts and timing under identical workloads.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: **P0–P1**  
Primary workload: `signedFiscalRoundingBatch`.  
Depends on: opt.runtime.ecom-attribution; reusable implementation substrate is owned by [runtime-intrinsics-fast-path](../../plans/optimization/runtime/execution/README.md).<br>
Canonical semantic owner: LANG003 bilateral operator semantics.  
Canonical execution owner: RIF runtime-intrinsic architecture.  
Numeric kernel owner: opt.runtime.numeric-native-boundaries-and-value-operations/PERF004 numeric/value operations.

## Scope

opt.runtime.numeric-operator-specialization no longer defines an Int-only opcode subsystem.

Its responsibilities are:

1. measure which Ecom numeric operator is actually hot;
2. select the first semantically eligible single-candidate operator;
3. implement that slice through opt.proof.runtime-intrinsic-identity-and-proof/opt.bytecode.bytecode-and-vm-execution/opt.runtime.numeric-int-float-fast-paths;
4. prove structural removal of bilateral lookup/activation work;
5. decide whether broader numeric intrinsic expansion is justified.

The reusable operation vocabulary, executable-site representation, bytecode ABI, artifact persistence, Float/mixed Number expansion, standard-library intrinsic catalog, and validation model are owned by `docs/workflow/plans/runtime-intrinsics-fast-path/`.

## Current execution problem

Telos already implements bilateral cooperative operators correctly.

Current compiler/runtime machinery includes:

- `BilateralPreferReflected`;
- `ArmBilateralCandidate`;
- `TryInvokeExact`;
- `DisarmBilateralCandidate`;
- `JumpIfUnsupported`;
- `RaiseUnsupported`;
- `ValidateOrdering`;
- semantic `BilateralDispatchPlan` rows that can refute an orientation.

For a site with one semantically surviving candidate, a cheap integer operation can still pay:

```text
scratch loads
-> exact candidate invocation/probe
-> selected Method/native activation
-> cooperative numeric classification
-> exact integer kernel
```

opt.runtime.numeric-operator-specialization removes the lookup/activation portion only when semantic proof makes it redundant.

## First-candidate selection

opt.runtime.ecom-attribution decides among measured operators.

Likely candidates:

```text
*
+
-
~/
%
```

If frequencies are close, prefer `*`, `+`, or `-` because their canonical kernels are simpler than floor division/remainder.

Do not choose multiplication merely because Ecom fiscal source appears multiplication-heavy if counters show another operator dominates.

## First-slice semantic eligibility

The first implementation is deliberately stricter than "static operands are Int".

Require all of:

1. `BilateralDispatchPlan` has exactly one executable orientation;
2. that orientation is `OrientationPlan::Admitted`;
3. `binding == CandidateBinding::Exact(callable)`;
4. entry evidence is `EntryEvidence::Proven`;
5. exact callable maps through the RIF runtime-intrinsic registry;
6. site has no checked/intercepted boundary that direct kernel execution would bypass;
7. site has no invocation-dependent call environment;
8. candidate is `DeclineEvidence::ProvenNever`, or RIF explicitly certifies `TotalOnFastShape`;
9. the chosen operation supports the first fast representation shape.

Reject in the first patch:

- `CandidateBinding::Virtual`;
- `OrientationPlan::Residual`;
- two executable orientations;
- runtime entry guards;
- unresolved checked/intercepted calls;
- invocation-dependent generic/conformance environments.

## Static Int is not immediate Int

This is a critical representation rule.

Telos `Int` includes both:

- immediate machine-sized Int values;
- heap LargeInt values.

Therefore the first fast lane is:

```text
semantic domain:
    Int × Int

runtime intrinsic fast shape:
    ImmediateInt × ImmediateInt
```

A LargeInt input is still a valid Int. It simply misses the first fast representation lane and executes the unchanged generic candidate path.

Do not emit an unconditional machine-integer operation from static `Int` type information alone.

## Bytecode shape

The first implementation uses the shared RIF instruction:

```rust
TryRuntimeIntrinsic {
    site,
    operands: 2,
    miss_offset,
}
```

not a ticket-local Int-only opcode.

The successful path performs representation guard + exact kernel in one interpreter dispatch.

### Hit

```text
receiver/argument are ImmediateInt
exact callable authority is valid
    -> consume two operands
    -> execute shared exact integer helper
    -> push result
    -> fall through to success jump
```

### Miss

```text
representation/authority fast guard fails
    -> leave both operands unchanged
    -> branch to existing emit_bilateral_candidate path
```

The unchanged stack on miss is important: the compiler's existing `emit_bilateral_candidate` already expects receiver + argument on the stack.

## Exact-callable authority versus world guards

Do not require a world-generation lookup merely because the optimization bypasses method dispatch.

The current semantic model explicitly distinguishes:

```rust
CandidateBinding::Exact(callable)
CandidateBinding::Virtual { declared }
```

`Exact` means the receiver is closed or the member is final so no override can intervene.

For the first opt.runtime.numeric-operator-specialization/RIF slice:

- only `CandidateBinding::Exact` is accepted;
- artifact/native identity is validated;
- the runtime fast guard checks representation shape;
- no per-execution world-generation lookup is required solely for this exact authority.

A later optimization for `Virtual` or otherwise current-world-selected callables **does** require world/generation authority and must miss to generic resolution on invalidation.

This distinction prevents an unnecessary guard from consuming much of the gain of a trivial arithmetic intrinsic.

## Compiler integration

Current insertion point:

```text
Compiler::compile_bilateral_binary
  -> evaluate lhs once into $bilateral_left
  -> evaluate rhs once into $bilateral_right
  -> detect one surviving orientation
  -> GetLocal(receiver_slot)
  -> GetLocal(argument_slot)
  -> [INSERT TryRuntimeIntrinsic]
  -> generic emit_bilateral_candidate fallback
```

Recommended CFG:

```text
GetLocal receiver
GetLocal argument
TryRuntimeIntrinsic site, miss -> generic
Jump cleanup

generic:
    <existing emit_bilateral_candidate>
    [ValidateOrdering when applicable]
    Jump cleanup

unsupported:
    <existing RaiseUnsupported>

cleanup:
    <existing scratch release>
```

Operands are evaluated exactly once. Intrinsic miss does not re-evaluate source expressions.

Do not modify the two-candidate `BilateralPreferReflected` path in the first implementation.

## Shared numeric kernel

Do not reimplement arithmetic in the opcode handler.

For add/sub/mul, factor an exact immediate-Int helper from `telos-core/src/primitive/number.rs`, for example:

```rust
pub(crate) fn exact_int_mul_i64(
    vm: &mut VM,
    left: i64,
    right: i64,
) -> PhResult<Value>
```

Both:

- ordinary `number_mul` `PromotedPair::Int` arm; and
- runtime intrinsic handler

call the same helper.

### Overflow

Overflow of two immediate inputs is **not** a fast-path miss.

The shared helper:

```text
checked machine operation
  -> if representable: Value::int
  -> otherwise: existing BigInt kernel
                 -> enforce numeric bit/resource limit
                 -> normalize/push LargeInt
```

This preserves exact Int semantics.

### LargeInt input

LargeInt **input** misses the first fast shape and reaches ordinary Number semantics.

This is intentionally different from overflow promotion of an immediate-input result.

## Private decline

The ordinary Number cooperative primitives can return `NativeDecline` outside supported numeric pairings.

The fast path may skip private decline only when its exact fast shape is certified total for the exact callable.

Therefore first implementation requires either:

- semantic `DeclineEvidence::ProvenNever`; or
- RIF registry `TotalOnFastShape` for the exact operation + representation lane.

Do not treat `MayDecline` as equivalent to non-declining.

## Source-free artifacts

opt.runtime.numeric-operator-specialization consumes opt.artifact.artifact-validation-and-parity.

At current planning HEAD the portable executable is schema V32 / bytecode ABI V18. RIF reserves V33/V19 and opcode tags 157/158 if still free at implementation time.

Portable intrinsic authority carries stable facts such as:

- operation;
- stable callable;
- fast shape;
- authority category;
- exact native anchor for native L1 sites.

It never carries:

- ObjRef;
- ClassId;
- world generation;
- host function pointer;
- run-history quickening state.

Formal admission revalidates operation/callable/native-anchor/shape consistency.

## Counters

Per operation report:

| Metric | Fast-hit target |
|---|---:|
| semantic operator executions | unchanged |
| `TryRuntimeIntrinsic` attempts | one per eligible execution |
| intrinsic hits | common immediate lane |
| intrinsic shape misses | LargeInt/non-fast representations only |
| `TryInvokeExact` | 0 on intrinsic hit |
| exact method lookup | 0 on intrinsic hit |
| source/native activation | 0 on intrinsic hit |
| numeric kernel execution | exactly one |
| bilateral preference op | 0 for single-candidate site |

Overflow-to-LargeInt remains an intrinsic **hit**, not a shape miss.

## Mandatory correctness tests

- positive/negative immediate Int;
- zero;
- immediate min/max boundaries;
- overflow result promoting to LargeInt;
- configured integer bit/resource limit;
- LargeInt lhs miss;
- LargeInt rhs miss;
- user-defined numeric type remains generic;
- reflected custom numeric type remains generic;
- virtual candidate remains generic;
- two-candidate subtype/reflected preference remains generic;
- private Unsupported decline remains generic unless total-on-fast-shape is certified;
- checked/intercepted call remains generic;
- source-free artifact parity;
- malformed intrinsic artifact rejection;
- source span/error equivalence.

## Performance gates

1. chosen operator microbenchmark;
2. `signedFiscalRoundingBatch`;
3. pricing benchmarks as regression controls.

Implementation and matched Ecom evidence for the immediate-Int `*`, `+`, `-`, comparison, `~/`, and `%` lanes are recorded in [rank 18](../../logs/planning/optimization/program/evidence/post-weave/rank-18-opt.runtime.numeric-operator-specialization.md) and [rank 19](../../logs/planning/optimization/program/evidence/post-weave/rank-19-RIF-phaseG-ProductStorage.md). Keep this ticket open until the isolated operator microbenchmark and explicit source-free/malformed-artifact acceptance evidence are recorded.

Use default release build timings and feature-enabled builds only for structural counts.

Report:

- bytecodes/operator;
- hit/miss counts;
- method/native activation reduction;
- median/dispersion;
- Ecom whole-benchmark delta.

## Acceptance

Keep the first slice when:

- semantic differential tests pass;
- source-free artifact parity passes;
- structural counters prove lookup/activation disappeared on hit;
- default release timing improves outside normal noise.

If structural work disappears but timing is neutral, retain only when the shared RIF substrate is demonstrably needed by the next measured intrinsic family at negligible steady-state cost.

## Stop conditions

- If opt.runtime.ecom-attribution shows few exact single-candidate sites, demote this ticket.
- Do not add every Number operator in one patch.
- Do not add a second bilateral resolver.
- Do not make LargeInt input support part of the first patch without evidence.
- Do not add current-world/virtual quickening until exact-callable specialization is measured.

## Planning links

- [optimization/runtime/execution/checkpoints/implementation-sequence.md](../../plans/optimization/runtime/execution/checkpoints/implementation-sequence.md)
