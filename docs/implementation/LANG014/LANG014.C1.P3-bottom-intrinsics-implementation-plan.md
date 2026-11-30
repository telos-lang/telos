---
id: LANG014.C1.P3
category: LANG
program: LANG014
checkpoint: LANG014.C1
kind: implementation-plan
executor: Luna
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
depends_on: []
follows: null
supersedes: null
repository: telos-lang/telos
branch: next
prepared_against_revision: 6b178fb59ac0cca983bbc07f44c76ac8ab94ef3d
prepared_at: 2026-11-11
---

# LANG014.C1.P3 — Bottom Intrinsics

## 0. Executor contract

Implement the reserved bottom calls under the accepted contract in
[Bottom Intrinsics](../../spec/lang/intrinsics/README.md). This is a cross-layer
language/runtime plan, not an extension of module-function route semantics.

The executor must recheck the live worktree and scoped diffs before editing,
preserve the committed P11/P13 snapshot, and coordinate before changing shared
semantic interfaces. Use an isolated worktree because P13 also owns session,
checker, and artifact-query files. Use the normative specification as
authority, preserve the invariants below, use focused regressions, keep
implementation and verification status distinct, and create the P3 walkthrough
and handoff.

### 2026-11-11 continuation amendment

The architecture deliverable is complete in
[`docs/spec/lang/intrinsics/README.md`](../../spec/lang/intrinsics/README.md) and
expanded in [`LANG014-C1-P3-bottom-intrinsics-completion-plan.md`](LANG014-C1-P3-bottom-intrinsics-completion-plan.md).
The parallel implementation has stopped; P3 remains `IN_PROGRESS / PARTIAL /
UNVERIFIED`. The current `next` snapshot is committed and pushed at
`1187cc442af727637f00dcf5dbb26f5f9ee129ec` on top of
`59e9d73dd6631465531fa9ca4a634d60cf8ab345`, which follows
`63b3bb82ffece361e876fd95e715e17118ad0653`; use `1187cc442` as the
continuation revision. Ratified completion decisions D1–D10 require:
candidate-frame-owned probe authority (not dynamic inheritance by ordinary
helpers), authoritative semantic bilateral planning (`BilateralDispatchPlan`)
as an explicit required task in P3, `EXECUTABLE_SCHEMA_V4` and
`PORTABLE_BYTECODE_ABI_V4`, value-free native refusal, and terminalizing fatal
`unreachable()` across all VM drive boundaries.

## 1. Goal

Implement unimplemented(), unsupported(), and unreachable() as reserved,
identity-free Never calls with their specified structured-error, private
candidate-decline, fatal-fault, artifact, closure, and fiber behavior.

## 2. Checkpoint acceptance objective

LANG014.C1 closes when module functions and their exact route, artifact,
incrementality, tooling, and runtime contracts are complete and canonical
Universe certification no longer depends on the old unsupported
singleton/declaration exception.

P3 is an independent implementation lane in that checkpoint. Completion is
required before P2 or P14 may claim final Universe or checkpoint certification.
P3 does not implement P11 linked-route persistence or P13 workspace
invalidation; those remain P2 responsibilities.

## 3. Repository grounding

Prepared against:

~~~text
repository: /Users/altunhasanli/telos-lang/.worktrees/next
branch: next
revision: 6b178fb59ac0cca983bbc07f44c76ac8ab94ef3d
~~~

The P3 plan was authored while the worktree had extensive P11/P13 changes and
partial, unverified semantic/compiler edits for bottom intrinsics. Those
changes are now part of the committed handoff snapshot. Do not reset, rewrite,
or overwrite them. This plan authoring pass ran no Cargo commands.

Current implementation facts verified while preparing this plan:

- packages/universe/src/unsupported.telos declares
  export intrinsic unsupported() -> Never and a root Unsupported data type.
- packages/universe/src/diagnostic/unsupported.telos exports a separate
  singleton class/value, and diagnostic/.telos exposes that route.
- packages/universe/src/diagnostic/unimplemented.telos defines a singleton
  class rather than the required structured payload.
- SemanticRoots.unsupported is loaded from the diagnostic singleton and traced
  as a VM root. Integer and numeric native candidate paths return that value.
- JumpIfUnsupported pops and compares a returned Value; RaiseUnsupported raises
  a host UnsupportedOperation.
- Transfer represents Returned, Raise, and NonLocalReturn. Per-fiber
  ControlStack and unique ControlIds already exist.
- Bilateral lowering has proven and runtime lookup lanes in addition to
  TryInvokeExact. All candidate lanes must retain probe semantics.
- Executable artifacts validate and encode explicit opcode tags.

Re-read the live source before editing. Adapt mechanical drift locally. If an
architecture premise above is false, stop and consult.

## 4. Required reads

- Root AGENTS.md and docs/workflow/implementation-record-lifecycle-convention.md.
- The coordinator-amended LANG014.C1 checkpoint and current P2 handoff.
- This plan and docs/specs/bottom-intrinsics.md.
- Normative pages: name-resolution, callables/functions,
  callables/dispatch, vm/bytecodes, vm/vm-execution-model,
  compiler-artifacts/telosc, and universe.
- telos-semantic/tests/semantic/README.md and telos-core/tests/README.md.
- Exact source and test paths named by the active task.

Do not re-audit P11/P13 beyond files directly shared with P3.

## 5. Normative authority

docs/spec/lang/intrinsics/README.md owns exact source forms, recognition
precedence, Never and non-continuation facts, structured Universe errors,
bilateral decline, closure/fiber behavior, fatal unreachable(), private VM
state, source/native parity, artifact limits, and the minimum proof.

Other owners compose with it:

- name-resolution.md owns ordinary lookup and defers the three exact bare call
  forms before that lookup.
- callables/functions.md owns ordinary module functions and bodyless intrinsic
  fn behavior. These calls are not declarations or module functions.
- callables/dispatch.md owns ordinary selector dispatch. Candidate decline
  follows the bottom-intrinsic contract.
- vm/bytecodes.md owns instruction effects and bilateral lowering.
- vm/vm-execution-model.md owns generic transfers, control activations, unwind,
  fiber storage, and execution drives.
- compiler-artifacts/telosc.md owns portable tags, executable schema, and
  compatibility versions.
- universe.md owns canonical builtin identity; Universe source owns the error
  payload shapes.

The Buildwork proposal and earlier P2 instructions are historical. Do not
restore the singleton implementation or treat every bodyless intrinsic as
executable.

## 6. Takeover state and interface map

| Concept | Current owner/path | Required invariant |
|---|---|---|
| Source call classification | telos-semantic/src/checker/expression.rs | Exact bare calls classify before ordinary lookup |
| Published expression facts | telos-semantic/src/checker/typed_expr.rs and flow products | Closed kind, Never, no normal successor, no ordinary callable identity |
| Source-to-bytecode projection | telos-core/src/modules/semantic_lowering.rs and compiler/lib/expr.rs | Consume semantic kind; preserve probe semantics in every lane |
| Bilateral opcodes | telos-core/src/bytecode.rs and vm/dispatch.rs | No Telos Value carries decline |
| Per-fiber control/unwind | telos-core/src/vm/control.rs, vm/mod.rs, vm/dispatch.rs | Probe uses fiber-local ControlId |
| Native candidates | telos-core/src/primitive/int.rs and primitive/number.rs | Source/native refusal shares one private channel |
| Roots/bootstrap | telos-core/src/vm/mod.rs, vm/bootstrap.rs, vm/gc.rs | No singleton decline root remains |
| Catchable errors | Universe unsupported/unimplemented declarations and telos-core/src/error.rs | Universe owns structured Error data |
| Portable executable | telos-core/src/artifact/ and telos-compiler-artifact/src/executable/ | No live ControlId or decline marker |
| Semantic proof | telos-semantic/tests/semantic/capabilities/ | Formal type, flow, resolution, and identity facts |
| Runtime proof | telos-core/tests/core/language/ and core/modules/ | Runtime, GC, closure, fiber, error, artifact facts |

Recheck each path at task start; helper names may have drifted.

## 7. Architecture and ownership

The authority path is:

~~~text
source CallExpr
    ↓ exact reserved-call recognition
closed BottomIntrinsic kind
    ↓ semantic product: Never + no normal continuation + no CallableId
compiler lowering
    ↓ versioned intrinsic instruction and candidate-probe boundary
per-fiber VM control state
    ├── catchable Universe Error for ordinary refusal/stub
    ├── private decline consumed by the matching bilateral probe
    └── fatal VM-drive fault for reached unreachable()
portable executable
    └── operation tags and probe instructions only; no live decline state
~~~

One closed registry owns spelling, zero-argument shape, semantic kind, and
executable meaning. The semantic checker publishes its kind; compiler, VM,
and artifact consumers must not re-resolve spelling or keep parallel lists.
No intrinsic CallableId, binding, selector route, export, reflection entry,
or runtime module method is created.

A private per-fiber candidate-probe activation is identified by ControlId and
covers every candidate lane, including statically proven and specialized
invocations. unsupported() declines the active activation and abandons the
selected orientation. It does not return a value or raise a catchable decline.
Missing candidates and failed admission checks use the same outcome; access
failures and errors from entered candidates remain ordinary failures. An
explicit receiver send is not a probe.

Nested closures retain lexical member context, not probe identity. A decline
from a nested closure exits the active candidate. An escaped closure or one
running on another fiber sees no foreign/dead probe and raises ordinary
Unsupported::Member using retained context.

Decline and fatal fault remain distinct from the general VM Transfer set.
Decline unwinds through handlers, runs ensure cleanup, and is consumed only by
its matching probe; a cleanup error replaces it. unreachable() propagates as a
distinct fatal drive failure through nested `run_until` and native re-entry.
The root driver stops scheduler/reactor work, returns its diagnostic to the
host, and marks the VM terminal; later drives fail without guest execution.

| Fact | Owner | Forbidden duplicate |
|---|---|---|
| Intrinsic spelling/kind | One exhaustive BottomIntrinsic registry | Compiler/runtime spelling switches |
| Type/termination | Semantic checker product | Compiler-reconstructed flow facts |
| Lexical member context | Closure lowering and runtime frame metadata | Parallel selector stack or captured probe |
| Probe identity/lifetime | Current fiber VM control state | Heap value, exception, static value, serialized marker |
| Catchable payloads | Canonical Universe data | Rust-only surface error type |
| Fatal boundary | VM drive result and terminal VM state | Guest `Error`, `PhError`, `Transfer::Raise`, resumable fiber result |
| Portable authority | Telosc schema and bytecode ABI V4 | Source repair, legacy V2/V3 execution, or persisted ControlId |

## 8. Global invariants

- INV-01 — Reserved calls: exact unqualified zero-argument forms without a
  trailing closure; recognition precedes lexical and module callable lookup.
- INV-02 — No identity: no binding, callable identity, value form, public
  route, or reflection entry.
- INV-03 — Bottom: each form has type Never and no normal successor; static
  evaluation does not execute it.
- INV-04 — Ordinary errors: unimplemented() raises catchable Unimplemented;
  ordinary unsupported() raises catchable Unsupported::Member.
- INV-05 — Bilateral decline: only a current-fiber active probe changes
  unsupported() into private decline.
- INV-06 — Deterministic selection: a selected arm's decline abandons its
  orientation and never retries a less-specific arm there.
- INV-07 — Isolation: decline carries no Telos value, roots no heap object,
  is not caught as Error, and cannot escape its matching probe unchanged.
- INV-08 — Closure context: closures may retain lexical receiver, holder, and
  selector for errors; they never capture ControlId.
- INV-09 — Native parity: native refusal uses the source decline channel.
- INV-10 — Fatal unreachable: it propagates separately from guest errors
  through nested drives; the root driver stops scheduler/reactor work, reports
  the fault through `VmDriveError::Fatal(FatalVmFault)`, and terminalizes the
  VM. `VmDriveError::Guest(PhError)` remains the distinct guest-error result.
- INV-11 — Artifact portability: ABI V4 carries the private probe meaning;
  V2/V3 images fail closed for execution. Artifacts contain operations and
  probe boundaries, never a decline marker or live probe ID.
- INV-12 — Exact authority: only the closed registry grants these operations
  executable meaning; unknown bodyless intrinsic declarations remain
  incomplete.

## 9. Non-goals and impact

Do not change bilateral preference, selector mapping, overload ranking,
general intrinsic authority, exception policy, or unrelated P11/P13 work. Do
not route intrinsics through implicit receiver/DNU lookup, add a Never or
decline value, turn explicit sends into bilateral operators, retain the old
singleton, or certify P2/P14 from this plan.

Expected source areas include:

- telos-semantic checker, typed-expression, flow, static-evaluation, and
  semantic capability tests;
- core semantic lowering, compiler expression lowering, bytecodes, VM control,
  dispatch, frames, GC, bootstrap, and integer/numeric primitives;
- Universe Unsupported and Unimplemented declarations and diagnostic exports;
- core artifact instruction conversion/validation and compiler-artifact
  executable tags;
- semantic capability tests, core language tests, and core module tests.

Coordinate before editing any file also modified by P2/P11/P13. Integrate with
the live diff and preserve its work. Stop before changing shared route or
semantic authority.

## 10. Implementer authority and consultation

### FIXED

Preserve INV-01 through INV-12. Remove the unsupported module-function
declaration and diagnostic.unsupported singleton route. Keep one canonical
structured Unsupported type. Preserve general intrinsic fn handling and exact
authority for completeness. Keep decline private, fiber-local, and targeted by
ControlId. Probe every language-level candidate regardless of lookup
optimization. Preserve the differences among Member, Operands, Unimplemented,
and fatal unreachable(). Retain lexical error context in escaped closures
without retaining probe state. Bump the portable-bytecode ABI to V4 and fail
closed on executable loading of V2/V3 images; legacy decoding, if supported,
is inspection-only.

### MECHANICALLY FLEXIBLE

Private helper/type names, activation storage within fiber-owned control state,
bytecode decomposition/tag allocation under version rules, registry file
placement within one semantic authority, and test helper decomposition.

### VERIFY-FIRST

| Assumption | Verify at | If false |
|---|---|---|
| One early call-expression classification point exists | Semantic checker and call-resolution helpers | Adapt locally; consult if ownership splits |
| Frames expose receiver, holder, selector across invocation lanes | core frame, dispatch, native context | Reuse canonical identity; consult if reconstruction is needed |
| Ensure uses the shared control reducer | vm/control.rs and vm/dispatch.rs | Consult before adding another unwind path |
| Universe artifact has an executable ABI gate | Telosc spec and core artifact code | Version the change; never repair from source |
| P2 has not claimed a listed file | Current status and diff | Coordinate; do not overwrite |

Stop if decline must enter Value/guest Error, probe identity must be captured
by a closure, fiber state does not own the probe, ensure precedence cannot be
preserved, unreachable() becomes catchable or allows another fiber to run,
lexical metadata requires duplicate selector authority, Universe error
construction violates GC rules, or compatibility requires guessing an old
artifact. Collect the failing path, observation, invariant, alternatives, and
decision requested; do not add a workaround.

Allow up to three concrete mechanical correction cycles. Before one serious
semantic correction, record:

~~~text
Observed:
Causal hypothesis:
Evidence:
Predicted effect:
Discriminating test:
~~~

Allow one serious attempt per semantic failure, then stop and consult.
Architectural failures allow no speculative fix attempt.

## 11. Testing surface

| Coverage | Invariant | Required observation |
|---|---|---|
| CV-01 Reserved resolution | INV-01, INV-02 | Calls precede bindings and have no callable identity; wrong arity, value use, shadowing, declarations, imports fail |
| CV-02 Bottom flow | INV-03 | Never/no continuation affect completion, joins, assignment, match, reachability |
| CV-03 Ordinary errors | INV-04 | Catchable Member and Unimplemented carry exact lexical receiver/holder and selector |
| CV-04 Bilateral outcome | INV-05, INV-06 | Direct decline tries reflected; exhaustion raises Operands; explicit send raises Member; selected arm is not replaced by a less-specific arm |
| CV-05 Admission/native | INV-05, INV-09 | Shape/type admission and native refusal decline; access failure and candidate errors do not |
| CV-06 Closure/fiber | INV-05, INV-08 | Nested closure exits candidate; escaped closure retains context; foreign fiber cannot decline; yield/resume preserves its probe |
| CV-07 Cleanup | INV-07 | Handlers do not catch decline; ensure runs; cleanup error supersedes; orphan decline becomes Member |
| CV-08 Fatal fault | INV-10 | Public drive result uses a distinct fatal case, not `PhError`; not catchable, skips ensure, terminalizes the VM, and does not continue another fiber |
| CV-09 Collection | INV-07, INV-08 | Error construction survives allocation/collection; lexical receiver is traced; decline adds no root |
| CV-10 Artifact/authority | INV-02, INV-11, INV-12 | Source-free behavior matches source; no marker/ControlId/root/constant/route; unknown intrinsic remains incomplete |

Each row needs a positive regression. For INV-02, INV-07, INV-11, and
INV-12 also prove the old singleton root/comparison, serialized marker, public
route, and broad completeness shortcut are absent.

Test formal identities and flow in telos-semantic. Test compiler projection,
runtime, GC, and artifact execution in telos-core. Keep semantic proof out of
runtime assertions.

## 12. Verification budget

### BUILD MODE

After T1, run only:

~~~sh
RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::bottom_intrinsics
~~~

Do not run runtime tests while semantic products or error shapes are
intentionally incomplete. Do not run workspace tests/clippy, the full language
corpus, or P14 certification during BUILD.

### STABILIZE MODE

After runtime/compiler slices are coherent, run serially:

~~~sh
RUSTFLAGS='' cargo test -p telos-core --test core language::bottom_intrinsics
RUSTFLAGS='' cargo test -p telos-core --test core modules::bottom_intrinsics
RUSTFLAGS='' cargo check -p telos-semantic -p telos-core
~~~

Register test modules under those filters and confirm each selects at least
one test. Run the three focused commands after all CV rows have regressions.
Add only a directly affected existing test module when it answers an open
question. Do not broaden after a focused PASS.

Defer workspace tests/clippy, full language-corpus, broad Universe
certification beyond source/artifact parity, and unrelated P11/P13 blockers.
The coordinator records those results in the shared checkpoint.

## 13. Baseline and shared-state policy

Classify unexpected failures A (caused), B (probably caused), C (unclear), or
D (unrelated/baseline). A/B remain active. Make one bounded pass on C; if it
is nonblocking and remains unclear, record and continue. Record D and continue.

The coordinator has added P3 to the checkpoint ledger and made its completion a
prerequisite for final P2/P14 certification. The P2 plan now delegates bottom
intrinsic semantics to this plan while retaining route, artifact, tooling, and
incrementality work. Existing semantic/compiler edits are partial and
unverified; reconcile them with this contract before extending implementation.

At completion, the checkpoint owner records P3 status, focused evidence,
remaining failures, and handoff. Do not create competing state.

## 14. Tasks

### T1 — Publish identity-free semantic products

Read the semantic checker, typed-expression product, flow/static-evaluation
paths, and capability tests. Modify the single canonical BottomIntrinsic
registry/product, early call checker, typed product, and focused tests.

Recognize only unqualified zero-argument calls without trailing closure.
Reserve the names against lexical/module/imported values, declarations, and
shadowing; keep explicit receiver and associated lookup ordinary. Publish
Never, no normal successor, no CallableId, and the exact intrinsic kind
together. Feed termination into return, branch, assignment, match, and
reachability. Preserve lexical receiver, holder, and selector for error
construction, never a probe token. Static evaluation that reaches an
intrinsic must fail without producing runtime effects.

Do not create a dummy binding/CallableId/route or re-match syntax in core.
Add CV-01/CV-02 regressions and run the semantic filter in §12. Acceptance
requires exact-call, negative-name, flow, explicit-send, and static-evaluation
assertions to pass.

### T2 — Canonicalize Universe errors and retire the singleton

Read the root Unsupported source, diagnostic Unsupported/Unimplemented
sources, diagnostic module declaration, and focused imports/bootstrap uses.

Retain one structured Unsupported data type with Member and Operands. Change
the canonical Unimplemented declaration to the required holder/selector
payload. Remove the unsupported module-function declaration and the old
diagnostic.unsupported singleton/expose/export route. Migrate direct sentinel
consumers. Keep exact-authority rules for unrelated bodyless intrinsics.

Add source-level CV-01, CV-03, and CV-10 coverage. Do not run broad Universe
artifact tests before T3/T4 provide construction and bytecode support. If two
incompatible public Unsupported identities are required, stop and resolve
identity before editing.

### T3 — Add fiber-local probes and one decline channel

Read vm/control.rs, vm/dispatch.rs, vm/mod.rs, frame.rs, integer/numeric
native paths, closure construction/tracing, and native invocation context.

Use the existing fiber-owned control stack and ControlId domain or an
equivalent per-fiber record. Push a probe for every candidate orientation and
invocation lane, whether selection used proof, specialization, native
dispatch, or runtime lookup. Missing candidates and failed admission decline;
access failures
and entered-candidate errors remain ordinary.

On unsupported() within a probe, unwind through handlers, run ensure cleanup,
and terminate that candidate. Only the matching probe consumes decline; a
cleanup error replaces it. Closures consult the current fiber dynamically and
never store ControlId. An orphan decline becomes ordinary Member behavior.
Native refusal uses this same channel. Remove the singleton root from
bootstrap/GC; retain and trace lexical receiver context needed after its home
frame returns.

Add CV-04 through CV-07 and CV-09. Defer compiler/artifact integration tests
until T5. Stop if closure exit requires captured probe identity or the shared
reducer cannot preserve ensure precedence.

### T4 — Construct catchable errors and fatal unreachable()

Read core error conversion, VM raise construction, runtime descriptors, GC
roots, public drive APIs, native re-entry call sites, and entry-drive/fiber-
failure boundaries.

Ordinary unsupported() raises catchable Unsupported::Member.
unimplemented() always raises catchable Unimplemented, even in a bilateral
candidate. Exhaustion raises Unsupported::Operands using original operand
descriptors and the canonical direct operator selector. Root receivers,
operands, descriptors, and partial errors across allocation.

Reached unreachable() reports source/member/stack context, bypasses guest
handlers and ensure, propagates unchanged through nested `run_until` and
native re-entry, and reaches the root host driver as
`VmDriveError::Fatal(FatalVmFault)`. The public `VM::run` and
`VM::run_until(...)` results must use a tagged `VmDriveError` with a separate
`Guest(PhError)` case; the existing `PhResult<Value>` cannot represent both
outcomes without collapsing the fatal fault into a guest error. The root
driver stops scheduler/reactor work, returns the diagnostic, and marks the VM
terminal; later drives fail without guest execution. Do not route it through
an adapter that converts it to a catchable `PhError`. Any native callback that
can call `run_until(...)` must propagate the same fatal-capable result; a
`PhResult` callback is valid only when it cannot re-enter guest execution.
Migrate re-entrant legacy/shape-aware callbacks so neither can collapse
`VmDriveError::Fatal` into `PhError`, `Value`, or `CallOutcome`.

Complete CV-03, CV-08, and CV-09. Acceptance requires catch/ensure and
other-fiber negative observations.

### T5 — Lower, encode, and validate execution

Read compiler expression lowering, bytecode definitions, core artifact
conversion/validation, and executable instruction schema.

Lower from the semantic kind. Preserve probe semantics even when lookup was
optimized away. JumpIfUnsupported branches on private probe outcome and never
pops or compares a Telos marker; preserve successful result stack shape.
RaiseUnsupported constructs the structured Universe error.

Encode operations/probe behavior as versioned executable instructions or
metadata. Never serialize ControlId, pending decline, singleton, fake
constant, or source-reconstruction recipe. Bump the portable-bytecode ABI to
V4 for the private-state meaning of `JumpIfUnsupported`. Executable loading
must reject ABI V2/V3; a decoder may retain inspection-only support but must
not execute those images through legacy behavior or translate them to V4.
Source-denied loading uses receiving-VM canonical authority and matches
source behavior.

Add CV-10 to core module tests, including positive source-free execution and
negative marker/root/constant/route assertions. Acceptance requires source and
artifact behavior to agree and unsupported tags/schemas to fail closed.

### T6 — Close the focused gate

Review the scoped diff. Search for SemanticRoots.unsupported, sentinel
comparisons/returns, host UnsupportedOperation surface construction, and
diagnostic.unsupported imports. Confirm the registry is exhaustive, unknown
intrinsic declarations remain incomplete, no Value/constant encodes decline,
and all candidate lanes are covered.

Run the three §12 commands serially. Every CV row needs a regression and the
negative proofs must pass. Record actual results and failures in the walkthrough
and shared checkpoint. P3 does not certify P2/P14.

## 15. Verification gates

### G1 — Semantic recognition and flow

Run the semantic filter in §12 after T1. PASS only if it selects at least one
test and CV-01/CV-02 hold.

### G2 — Source/native runtime control

Run the core language filter after T2–T4. PASS only if CV-03 through CV-09
cover errors, fallback, selected-arm behavior, closures, fiber isolation,
cleanup precedence, rooting, and fatal propagation through nested re-entry,
host reporting through `VmDriveError::Fatal`, terminal VM state, and rejection
of later drives; ordinary escaped guest errors retain the `Guest(PhError)`
case.

### G3 — Portable executable and authority

Run the core module filter after T5. PASS only if source-free execution matches
source under ABI V4, ABI V2/V3 executable loading fails closed, and CV-10 proves
there is no live decline state, singleton root, public intrinsic route, or
broad completeness shortcut. Any legacy decoding support must be inspection
only.

### G4 — P3 focused acceptance

Run all three §12 commands after all tasks. Review the diff and verify the
checkpoint records P3 as IMPLEMENTED / FOCUSED_TESTED. Confirm the fatal VM
terminal boundary and V4-only executable compatibility decision are included
in the proof. P2/P14 owns broader certification.

## 16. Completion records

The walkthrough records implementation paths, test counts/results, deferred
suites, negative-proof results, amendments/consultations, and residual
failures.

The handoff records the stable registry/product, probe and fatal-control
interfaces, Universe error identities, portable ABI decision, focused
evidence, unresolved work, and the remaining P2/P14 certification dependency.
