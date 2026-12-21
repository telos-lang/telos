# Runtime intrinsic risks, failure modes, and stop conditions

Status: **RATIFIED RISK REGISTER**

The optimization is accepted only while semantic correctness remains primary. Most risks here come from accidentally reintroducing generic VM work into the fast path or, conversely, deleting language behavior that callable activation used to provide.

---

## R1 — Static Int mistaken for immediate Int

### Failure

Compiler treats semantic `Int` as physical i64 and emits unconditional machine arithmetic for values that may be LargeInt.

### Mitigation

- semantic domain and physical shape remain separate;
- representation proof is explicit;
- baseline Int sites use `Guarded(ImmediateInt...)`;
- `Guaranteed` requires a durable representation proof.

### Stop condition

Any LargeInt value reaches an unconditional immediate executor without admission/compiler invariant failure.

---

## R2 — Selector spelling used as intrinsic authority

### Failure

A user-defined `+(_)`, `size`, or similarly named method receives builtin semantics.

### Mitigation

Exact `CallableId` → canonical registry binding only.

No compiler/VM selector table.

---

## R3 — Native intrinsic channels conflated

### Failure

Existing `NativeIntrinsicId` semantics become coupled to runtime performance metadata.

### Mitigation

Separate `runtime_intrinsic` field and `RuntimeIntrinsicOperation`.

Fingerprint the new channel independently through the existing native compatibility stream.

---

## R4 — Guard becomes a second VM dispatch

### Failure

```text
GuardIntPair
AddInt
```

turns a few machine comparisons into another interpreter instruction and shared per-op prefix.

### Mitigation

Guard + kernel are fused in `TryRuntimeIntrinsic`.

Operation-specific guarded executor is runtime-local metadata, not a portable opcode.

---

## R5 — Guard redoes semantic dispatch

### Failure

Fast path calls `Value::class()`, probes method tables, checks world generations, or otherwise re-proves selected-call identity.

### Mitigation

Runtime guard checks physical representation only.

Semantic authority is admitted before execution.

### Stop condition

Successful scalar hit performs class/method/selector/IC lookup.

---

## R6 — Generic operation switch becomes a hot secondary dispatcher

### Failure

One giant operation/shape match inside the interpreter erodes savings and bloats code layout.

### Mitigation

- materialize compact `RuntimeIntrinsicExecutor`;
- fold shape into executor identity;
- keep operation dispatch out of `run_until_inner`;
- benchmark function-pointer dispatch only later if enum dispatch is material.

---

## R7 — Interpreter layout regression

### Failure

Adding opcode arms changes code placement/branch-target behavior enough to regress unrelated workloads.

Historical Telos measurements show this risk is real, although exact magnitude is layout/build dependent.

### Mitigation

- only two generic portable opcodes;
- microscopic interpreter arms;
- outline executor/cold logic;
- preserve 8-byte bytecode size;
- use layout-controlled perf comparisons;
- avoid opcode families.

### Stop condition

Whole-program regression remains material after layout-controlled measurement and cannot be recovered by outlining/reordering.

---

## R8 — Bilateral scratch still paid on hit

### Failure

Compiler inserts RIF after the current scratch spill/reload sequence, eliminating method dispatch but retaining substantial VM overhead.

### Mitigation

RIF is emitted before scratch reservation.

Cold generic fallback owns all `ReserveScratchLocal`/`ReleaseScratchLocal`.

### Stop condition

Successful bilateral hit executes any scratch preservation instruction.

---

## R9 — Cold fallback corrupts local layout

### Failure

Deferred scratch slots use the compiler's final ambient local depth instead of the active depth at the original site, shifting/corrupting lexical locals or captured upvalues.

### Mitigation

- capture active local depth with deferred fallback record;
- reserve/release scratch dynamically in cold stub;
- account for maximum referenced slot;
- nested-scope/open-upvalue tests.

---

## R10 — Deferred cold block becomes normally reachable

### Failure

Main-body fallthrough enters a fallback stub appended to code.

### Mitigation

Emit cold region only after the normal terminal path and validate CFG reachability.

Each cold block is entered only through explicit `TryRuntimeIntrinsic` miss.

---

## R11 — Bilateral dispatch-world lease semantics change

### Failure

Moving `ReserveScratchLocal` after operand evaluation causes a stale dispatch-world lease to be reused for generic lookup or leak across frame lifetime.

### Mitigation

Cold reservation clears matching stale lease before candidate capture.

Intrinsic hit never consults the lease.

Add loop tests with method/world mutation during operand evaluation and repeated hit/miss transitions.

---

## R12 — Hidden `Unsupported` decline behavior skipped

### Failure

Intrinsic returns a result where canonical candidate would privately decline and try another semantic path.

### Mitigation

Require:

- `DeclineEvidence::ProvenNever`; or
- trusted `TotalOnFastShape`/`TotalOnSemanticDomain` descriptor.

Two-live-orientation sites remain generic initially.

---

## R13 — Checked/intercepted activation semantics skipped

### Failure

Kernel bypass omits a checked boundary, proxy/interceptor, caller authority, capability transition, or result contract.

### Mitigation

Semantic eligibility excludes sites with activation-dependent semantics unless equivalent behavior is part of the trusted intrinsic contract.

Use opt.call.statically-selected-direct-invoke/direct selected call instead.

---

## R14 — Call-environment evidence skipped

### Failure

Generic/conformance environment required by the selected callable is never materialized.

### Mitigation

Baseline RIF excludes invocation-dependent `RuntimeCallEnvironmentRecipe`.

Later support requires an explicit equivalent evidence contract.

---

## R15 — Duplicate numeric semantics drift

### Failure

VM executor copies overflow/modulo/NaN/resource-limit logic and eventually disagrees with primitive execution.

### Mitigation

Primitive and RIF call the same canonical kernel.

RIF executor only handles representation extraction/lane routing.

---

## R16 — Overflow treated as deoptimization

### Failure

Immediate i64 overflow falls back to method dispatch.

### Mitigation

Overflow is an intrinsic semantic slow path.

Use exact i128 promotion for add/sub/mul and normalize result canonically.

---

## R17 — Overflow optimization changes numeric policy

### Failure

i128 promotion bypasses `max_integer_bits`, normalizes differently, or changes error family.

### Mitigation

Differential old-BigInt/new-i128 tests across all boundaries and configured limits.

---

## R18 — Temporary BigInt allocation remains

### Failure

Fast path avoids dispatch but creates two temporary BigInts from immediate operands on overflow.

### Mitigation

Compute exact i128 result and convert only the final result.

Allocation counters verify behavior.

---

## R19 — LargeInt fast-shape misses remain permanent redispatch

### Failure

Hot numeric sites spend most time alternating between immediate intrinsic hits and full generic dispatch for LargeInt.

### Mitigation

Measure miss rate; add complete-domain intrinsic slow lanes when material.

Borrow LargeInt operands rather than cloning them.

---

## R20 — LargeInt borrow crosses heap mutation

### Failure

A borrowed heap integer reference survives allocation/mutation that invalidates borrowing/GC assumptions.

### Mitigation

Bound borrow scope tightly and end it before mutable heap access/result insertion.

GC stress tests are mandatory.

---

## R21 — Artifact trusts compiler-authored behavioral flags

### Failure

Forged artifact claims “nonallocating”, “total”, or “nonreentrant” and gains unsafe fusion/quickening.

### Mitigation

Derive flags from trusted runtime operation descriptors.

Portable artifact persists semantic identity/proof only.

---

## R22 — Artifact callable/native mismatch

### Failure

Forged or stale site references correct operation but wrong callable/typed native arm.

### Mitigation

Formal admission checks stable callable, exact native anchor, exact `PrimitiveKey` typed arm, operation mapping, catalog fingerprint, and executable ABI.

---

## R23 — Stale schema/ABI reservation

### Failure

Plan hard-codes V37/V19 or tags already consumed by concurrent work.

### Mitigation

Ratified plan records implementation-time rule, not stale fixed reservation.

At the current `feat/const-data` baseline schema is V36, ABI V18, max tag 156; reserve V37/V19 and recheck at landing.

---

## R24 — Bytecode size grows beyond 8 bytes

### Failure

Adding conditional site fields expands every bytecode value and regresses instruction/cache footprint.

### Mitigation

Preserve compile-time `size_of::<Bytecode>() == 8`.

If direct fields do not fit, compact/indirect the operand encoding.

Increasing bytecode size is out of scope.

---

## R25 — Hot path touches cold proof metadata

### Failure

Every execution loads callable IDs, primitive keys, source strings, or certificate data.

### Mitigation

Separate `ExecutableRuntimeIntrinsicProof` from compact `ResolvedRuntimeIntrinsic`.

Materialize once; execute compact site.

---

## R26 — Error provenance diverges

### Failure

Intrinsic reports helper/native source location or a different error category/payload.

### Mitigation

Canonical kernel returns semantic error; instruction site supplies original source/call-site provenance.

Differential traceback tests.

---

## R27 — Allocation appears in zero-allocation lanes

### Failure

Convenience wrapper, temporary collection, boxed Option, or metadata conversion allocates.

### Mitigation

Explicit zero-allocation acceptance tests/counters for immediate arithmetic, comparisons, Float, predicates, lengths, raw equality, projections, and Option-producing reads.

---

## R28 — Option read allocates wrapper object

### Failure

RIF ignores current Some-depth metadata representation and boxes `Some`.

### Mitigation

Use canonical `Value` wrapping helpers.

Allocation count must remain zero.

---

## R29 — Structural kernel duplicates bounds/index rules

### Failure

List/Tuple/String fast path handles negative/out-of-range indices differently from canonical primitive.

### Mitigation

Factor one storage/index helper and use it from both paths.

---

## R30 — Mutation bypasses accounting or GC barriers

### Failure

Direct backing-storage mutation skips heap live-byte accounting, write barriers, rooting, resource limits, or alias/version semantics.

### Mitigation

Mutation RIF is explicitly deferred until those contracts are solved.

---

## R31 — Source-wrapper certificate becomes a hidden general inliner

### Failure

Hand-maintained wrapper recognition expands into arbitrary source optimization.

### Mitigation

Certificates are limited to exact stable callables with semantic/body digests and strict equivalence.

General source optimization belongs to a real inliner.

---

## R32 — Wrapper body changes without invalidation

### Failure

Artifact continues bypassing activation after source wrapper acquires new behavior.

### Mitigation

Certificate binds body/semantic digest and normalization versions; admission rejects mismatch.

---

## R33 — Quickening skips observable producer behavior

### Failure

Materializer replaces producer bytecodes that are branch targets, step-visible, or effectful.

### Mitigation

Quickening only covers statically adjacent pure loads/constants with CFG/debugger checks.

Portable stream remains canonical fallback.

---

## R34 — Predicate/branch fusion changes semantics

### Failure

Transient Bool has another consumer or Float unordered behavior differs in fused branch.

### Mitigation

Fuse only sole-consumer predicates with trusted Boolean contract; exact-step mode may disable fusion.

---

## R35 — RIF invents its own safepoint model

### Failure

Micro-optimization skips cancellation/deadline/GC service in ways inconsistent with VM semantics.

### Mitigation

Baseline RIF is one ordinary VM instruction boundary.

opt.runtime.safepoint-polling-fast-path owns shared polling optimization.

Micro-runs are post-baseline and gated on service-due/step state.

---

## R36 — Over-inlining bloats interpreter

### Failure

`#[inline(always)]` pulls promotion/storage/error logic into the dispatch loop and worsens layout.

### Mitigation

Inline only tiny hot representation/kernel helpers based on assembly/perf evidence.

Outline cold paths.

---

## R37 — Counters distort timing

### Failure

Instrumentation overhead is reported as RIF performance.

### Mitigation

Use separate structural and timing builds.

Counters are never enabled for reported release timing.

---

## R38 — Guard hit rate is poor

### Failure

Guard branch frequently misses and generic fallback dominates, adding branch cost on top of existing dispatch.

### Mitigation

Measure per-operation hit/miss ratio.

Promote hot mixed-representation operations to complete-domain intrinsic lanes or stop emitting RIF at low-value sites.

---

## R39 — Post-emission branch inventory is incomplete

### Failure

Quickening/fusion physically skips an instruction that is independently reachable through a branch form omitted from the optimizer's target inventory.

This is not hypothetical: the audited pre-RIF `Chunk::branch_targets()` omits live control-transfer forms such as `TryInvokeExact`, `JumpIfUnsupported`, and `ArmBilateralCandidate`.

### Mitigation

opt.bytecode.cfg-transform-safety centralizes the complete in-memory relative-branch inventory and migrates existing/RIF transforms to it.

Adding a branch opcode must fail control-flow consistency tests until the inventory/portable manifest are both updated.

---

## R40 — Quickening/fusion skips mandatory execution-control service

### Failure

Physically skipping `GetLocal`, `Constant`, or branch opcode dispatch also skips the main loop's ordinary `check_execution_control()` / `service_gc_safepoint()` opportunities, changing cancellation/deadline/reactor/GC/stepping behavior.

### Mitigation

opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion/opt.runtime.intrinsic-micro-runs consume opt.runtime.safepoint-polling-fast-path's shared batching/service-cadence contract.

Before that contract is available, candidate discovery may exist but physical dispatch elision stays disabled.

---

## R41 — Guaranteed representation is inferred ad hoc

### Failure

An operation ticket treats semantic `Int`, `Float`, or another type spelling as proof of the raw executor carrier and emits unconditional `RuntimeIntrinsic`.

### Mitigation

opt.proof.guaranteed-representation-proofs owns durable physical representation proof, conservative merges/invalidation, and source-free preservation.

All other sites remain `Guarded` unless an explicitly equivalent proof product exists.

---

## R42 — Deferred cold scratch corrupts compiler lexical state

### Failure

Finalization-time cold-block emission calls ordinary `reserve_pack_scratch`, which invokes `add_local` and mutates `locals`, `num_locals`, `local_names`, or scope suffix invariants after the original source scope is gone.

### Mitigation

opt.bytecode.scratch-free-hot-lowering uses a dedicated low-level deferred scratch emitter:

- historical `num_locals` captured at the source site;
- raw runtime reserve/release instructions;
- `max_slots` updated;
- lexical compiler state untouched;
- cold blocks flushed before `FunctionState` pop/fusion.

---

## R43 — Executable bytecode/pool surface lands without artifact support

### Failure

RIF adds `Bytecode` or `ExecutableSemanticPool` variants while live artifact capture/materialization still exhaustively matches the old forms, yielding an unbuildable or source-only intermediate executable format.

### Mitigation

Land the executable surface atomically with opt.artifact.artifact-validation-and-parity portable conversion/admission/materialization, or add explicit fail-closed support in the same buildable change.

Do not maintain a long-lived source-only executable representation.

---

## R44 — Behavioral flags are modeled at operation scope instead of lane scope

### Failure

A single `RuntimeIntrinsicOperation` contract is reused for all physical lanes even though allocation, totality, raising, reentrancy or fusion eligibility differs.

Example:

```text
NumberMul / ImmediateIntImmediateInt
    may allocate on overflow

NumberMul / FloatFloat
    nonallocating
```

An operation-wide `may_allocate = false` is unsafe; `true` makes Float unnecessarily ineligible for micro-runs and other optimizations.

### Mitigation

Use:

- operation structural descriptor for operand/result counts;
- trusted exact execution-lane contract keyed by exact binding + shape + coverage for behavioral flags;
- resolved runtime flags derived from that lane contract;
- hostile artifact cannot author flags.

### Stop condition

Any optimizer/materializer decides allocation/reentrancy/fusion/micro-run eligibility from operation identity alone.

---

# Stop conditions

Pause implementation/catalog expansion when any of these holds:

- semantic differential fails;
- artifact/source-free parity fails;
- error provenance differs;
- successful scalar hit still performs class/method/native activation;
- successful bilateral hit still executes scratch machinery;
- zero-allocation lane allocates;
- deferred cold fallback corrupts locals/upvalues/world state;
- guard hit rate is materially lower than expected;
- a post-emission transform cannot prove complete independent-entry safety;
- dispatch elision would bypass the shared opt.runtime.safepoint-polling-fast-path execution-control service contract;
- a claimed `Guaranteed` site lacks durable physical representation proof;
- deferred cold emission mutates lexical compiler state;
- behavioral optimization flags are derived at operation scope rather than exact execution-lane scope;
- interpreter layout regression overwhelms the measured structural win;
- artifact complexity grows without measured runtime value;
- enabling a site requires broad new language semantics merely for performance;
- a mutation path cannot prove accounting/GC correctness.

The optimization program remains subordinate to Telos semantics and executable safety.
