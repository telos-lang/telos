# `unreachable()`

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the reserved `unreachable()` source form, its bottom
typing, and its fatal runtime invariant-failure semantics.

## 1. Meaning

`unreachable()` states that reaching the call contradicts an invariant assumed
by the program.

It is not an ordinary recoverable error, an unsupported-operation answer, or a
placeholder for unfinished work.

```telos
match state {
  State::Ready => run()
  State::Impossible => unreachable()
}
```

## 2. Source form

The canonical form is exactly:

```telos
unreachable()
```

It accepts no explicit arguments.

The unqualified spelling is compiler-owned in callable position. It is not an
ordinary module function or first-class value.

Therefore:

- `let f = unreachable` is invalid;
- locals, parameters, and module functions cannot shadow/redeclare the
  reserved unqualified form;
- `unreachable(1)` and labeled-argument variants are invalid;
- `object.unreachable()` remains ordinary receiver dispatch.

Unlike `unimplemented()` and `unsupported()`, no enclosing member context
is required. The intrinsic is valid in executable top-level contexts.

**UNREACHABLE-RESERVED.** Only the unqualified zero-argument call form is
intrinsic.

**UNREACHABLE-NO-MEMBER-CONTEXT.** The intrinsic does not require an enclosing
member/module-function context.

## 3. Static type and flow

`unreachable()` has static type `Never`.

A reached call has no normal source-level continuation and therefore acts as
bottom for branch joins, definite-return/assignment analysis, match typing,
refinement, and reachability.

**UNREACHABLE-NEVER.** `unreachable() : Never`.

**UNREACHABLE-TERMINATES.** A reached intrinsic has no normal continuation.

## 4. Fatal runtime fault

Reaching `unreachable()` at runtime enters the VM fatal-fault control plane.

It does not construct a guest `Error`/data value and does not use the
ordinary raise/unwind plane. The separation from guest raises is specified by
[Runtime errors and guest raises](../diagnostic/error-model.md).

The VM records a fatal `Unreachable` fault, marks its lifecycle terminal, and
returns a fatal host-facing execution outcome.

After the VM becomes terminal, later attempts to resume guest execution return
the terminal fatal outcome rather than running more guest bytecode.

**UNREACHABLE-FATAL.** Runtime execution is an unrecoverable VM fault.

**UNREACHABLE-TERMINAL.** Observing the fault makes the VM terminal for guest
execution.

## 5. No catch, cleanup, or fallback

A fatal unreachable fault bypasses ordinary guest control machinery.

It is not delivered to:

- `on(...)` handlers;
- ordinary catch/error matching;
- `ensure` cleanup execution;
- bilateral operator candidate decline/fallback.

Pending guest control activations are not allowed to turn the fault into a
recoverable transfer.

**UNREACHABLE-NO-CATCH.** Guest error handlers cannot catch the fault.

**UNREACHABLE-NO-ENSURE.** Pending `ensure` cleanup does not intercept or
resume from the fault.

**UNREACHABLE-NO-DECLINE.** Bilateral dispatch never interprets it as candidate
refusal.

## 6. Diagnostic context

The fatal fault is built from VM metadata, not by executing guest code.

A diagnostic can retain:

- the source span of the faulting intrinsic;
- the executing member/callable when available;
- a bounded activation trace.

The exact presentation is tooling policy.

## 7. Deterministic trap, not undefined behavior

Reaching `unreachable()` deterministically enters the fatal fault path.

It does not grant permission for arbitrary language-level undefined behavior.

The compiler may exploit the `Never` type and terminating control-flow fact
when optimizing, and it may remove a path proven impossible. If execution does
reach the intrinsic, however, the fatal behavior above is required.

**UNREACHABLE-TRAP.** A reached intrinsic deterministically faults; it is not an
unchecked undefined-behavior primitive.

## 8. Appropriate use

Use `unreachable()` only for an internal state that the program claims cannot
occur.

Expected bad input, validation failures, ordinary precondition failures,
unsupported capabilities, and unfinished implementations should use their
respective mechanisms instead.

## 9. Static evaluation

If static evaluation reaches `unreachable()`, no static value is produced.
The current static evaluator reports a static raise. An untaken branch that
contains `unreachable()` remains valid.

## 10. Relationship to the other bottom intrinsics

- [`unimplemented()`](unimplemented.md) raises structured missing-
  implementation information.
- [`unsupported()`](unsupported.md) raises an ordinary refusal or privately
  declines an owning bilateral candidate.

Neither shares `unreachable()`'s fatal VM control plane.

## 11. Normative invariants

| ID | Rule |
|---|---|
| UNREACHABLE-RESERVED | only the unqualified zero-argument call form is intrinsic |
| UNREACHABLE-NO-MEMBER-CONTEXT | no enclosing member context is required |
| UNREACHABLE-NEVER | the intrinsic has static type `Never` |
| UNREACHABLE-TERMINATES | a reached intrinsic has no normal continuation |
| UNREACHABLE-FATAL | runtime execution enters the VM fatal-fault plane |
| UNREACHABLE-TERMINAL | the VM becomes terminal for guest execution |
| UNREACHABLE-NO-CATCH | guest handlers cannot catch the fault |
| UNREACHABLE-NO-ENSURE | guest ensure cleanup does not intercept the fault |
| UNREACHABLE-NO-DECLINE | operator dispatch never treats it as refusal |
| UNREACHABLE-TRAP | reached execution deterministically faults, never UB |
