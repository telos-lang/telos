# Handoff: bottom intrinsics

## Current continuation status: 2026-11-11

The architecture deliverable is complete. The normative contract is
[`docs/spec/lang/intrinsics/README.md`](../../spec/lang/intrinsics/README.md), and the
implementation contract is
[`LANG014.C1.P3-bottom-intrinsics-implementation-plan.md`](LANG014.C1.P3-bottom-intrinsics-implementation-plan.md).
The user authorized all three forms; no TDR is required. The parallel
implementation has stopped. P3 remains `IN_PROGRESS / PARTIAL / UNVERIFIED`.

The `next` worktree snapshot is committed and pushed on top of
`59e9d73dd6631465531fa9ca4a634d60cf8ab345`, which follows baseline
`63b3bb82ffece361e876fd95e715e17118ad0653`; use the current `HEAD` and confirm
the tree is clean. Continue P3 in an isolated worktree. P3's completeness and
artifact work can touch `telos-semantic/src/session.rs`, checker files, and
semantic artifact query policy, which also have P13 changes. VM/compiler work
has separate ownership, but the interface between semantic intrinsic identity,
probe control, native dispatch, and bytecode must follow the P3 contract.

Do not repeat the architecture phase unless live evidence contradicts the
normative contract. The implementation plan's T1-T6 and G1-G4 are the active
task and acceptance matrix. Existing semantic/compiler/VM-control scaffolding
is from the baseline and has not passed the new contract's focused gates. The
old Universe declaration and singleton path remain to be removed and migrated.

## Original architect mission (completed)

Design the semantics, feature, and implementation of `unsupported()`,
`unreachable()`, and `unimplemented()`. The user explicitly requested all
three despite the specification gap. The original deliverables were a canonical
specification and implementable plan; they are now present above. **A TDR is
not required.**

The design reconciles the requested language behavior with the existing
specifications and assigns ownership to the name-resolution, callable,
dispatch, VM, artifact, and Universe documents. The Buildwork proposal remains
design history; the canonical specification now controls current behavior.

The implementation agent may consult the supplied analysis at
`/Users/altunhasanli/.codex/attachments/0f71837d-9b00-48df-82c4-88ccd70778c1/Pasted text.txt`,
especially sections 25–45 and 50–53, for the originating constraints. The
Buildwork proposal at `docs/work/history/buildwork/ratified/bottom-intrinsics.md` is design
history. `docs/spec/lang/intrinsics/README.md` now owns the adopted contract.

## State and authority

- The P3 design was prepared on `/Users/altunhasanli/telos-lang/.worktrees/next`,
  branch `next`. Its source snapshot follows
  `63b3bb82ffece361e876fd95e715e17118ad0653`. A separate documentation
  commit `59e9d73dd6631465531fa9ca4a634d60cf8ab345` precedes the current
  continuation commit at `HEAD`.
- `docs/spec/README.md` defines specification precedence. The design phase
  amended the relevant name-resolution, callable, dispatch, VM, artifact, and
  Universe owners. The earlier conflict between ordinary `intrinsic fn`
  declarations and these reserved calls is resolved by the owning
  `bottom-intrinsics.md` specification.
- No bottom-intrinsic runtime semantics or private decline channel have passed
  implementation gates. The normative rules for `Never`, structured errors,
  fatal faults, non-local candidate decline, and non-first-class behavior do
  not prove that the current implementation behaves that way. Do not mark the
  old bodyless declaration complete without exact executable authority.

## Current implementation evidence

- `packages/universe/src/unsupported.telos` contains
  `export intrinsic unsupported() -> Never` and an `Unsupported` surface.
  `packages/universe/src/diagnostic/unsupported.telos` separately exports an
  `unsupported` singleton value. Check their live contents and ownership.
- `telos-core/src/vm/bootstrap.rs` loads the singleton into semantic roots;
  `telos-core/src/vm/gc.rs` traces it. `telos-core/src/vm/dispatch.rs` compares
  a returned value with that root for `JumpIfUnsupported`, and
  `RaiseUnsupported` currently returns `RuntimeError::UnsupportedOperation`.
- `telos-core/src/primitive/int.rs` and `telos-core/src/primitive/number.rs`
  return the singleton to decline some operand combinations. Any replacement
  must account for native and source implementations as well as root removal.
- `telos-core/src/compiler/lib/expr.rs` lowers bilateral dispatch using
  `TryInvokeExact`, `JumpIfUnsupported`, and `RaiseUnsupported`; their current
  definitions are in `telos-core/src/bytecode.rs` and execution is in
  `telos-core/src/vm/dispatch.rs`. Existing nested closure and non-local-return
  machinery must be traced before deciding how a decline exits a candidate.
- `telos-semantic/src/checker/expression.rs` and `checker/call.rs` handle
  unqualified calls. `checker/body.rs` already uses bottom-type facts for
  non-continuation in some paths; verify the full flow and typing contract.
- The earlier LANG014 focused baseline found canonical Universe publication
  incomplete with the bodyless `unsupported` declaration, and separate source
  indexing/semantic artifact failures. These are historical observations in
  `CHECKPOINT.md`, not fresh certification of the current tree.

## Contract dimensions settled by the specification

The design addressed the following dimensions. Treat the normative specification
as authority and validate the existing implementation against each one:

1. Exact source forms, name resolution, shadowing, declaration ownership,
   first-class/reflection behavior, and relation to module export routes for all
   three intrinsics.
2. Static `Never` typing and continuation/effect facts, including closures,
   reachability, branch joins, and callable completeness.
3. Observable behavior of ordinary calls, bilateral probes, absent candidates,
   explicit sends, nested closures, and escaped or dead home frames; specify
   whether and how errors are catchable and when a trap is fatal.
4. Private decline representation and propagation across VM frames and native
   calls, including rooting/GC, fibers, and exception boundaries. The supplied
   requirements forbid representing decline as a Telos `Value`, exposing a
   singleton, or serializing a decline marker.
5. Error construction and ownership, including the proposed distinction between
   `Unsupported::Member` and `Unsupported::Operands`, and its compatibility with
   the current Universe, runtime error mapping, and accepted specifications.
6. Compiler/bytecode and artifact contracts, source-free loading, and the
   migration of existing Universe and native users of the old sentinel.
7. Exact implementation authority for known intrinsics. Unknown bodyless
   intrinsic declarations must not become complete merely due to their modifier.

## Implementation reads and acceptance evidence

1. Read `docs/spec/README.md`, the normative bottom-intrinsics specification,
   the P3 implementation plan, and the current checkpoint/P2 handoff.
2. Trace the listed source paths and focused tests. Separate behavior already
   implemented from behavior required by the contract; do not repeat completed
   module-function work outside shared files.
3. Execute P3 plan tasks T1-T6 and gates G1-G4. No TDR is required. Coordinate
   shared semantic/session/artifact-policy interfaces with the P13 owner.
4. Focused coverage must include normal/error/probe/nested-closure/native
   behavior, bottom typing, public-route absence, source-free artifacts, and
   Universe bootstrap. Require workspace and source/artifact parity evidence
   before claiming checkpoint certification.

The current P11/P13 verification work does not certify any intrinsic behavior.
