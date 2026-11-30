# TASK-0121 — Fiber-floor failure capture drops the live stack without closing open upvalues

## Scope

Fiber-floor failure capture drops the live stack without closing open upvalues. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Historical disposition retained; reopen only if new evidence invalidates it.

## Imported evidence

- [E002-fiber-floor-upvalue-crash.md](../../../evidence/imported/errors/E002-fiber-floor-upvalue-crash.md)
  - **Status:** FIXED — `a265684` (2026-07-20). `run_until`'s fiber-floor `Err` arm now closes the originating fiber's live open upvalues (`close_upvalues_from(0)`, against the still-live `VM::stack`, before any switch repoints it) and each intermediate `Call`-mode resumer's parked open upvalues (new fiber-scoped `close_fiber_upvalues_from`, against that resumer's own parked `FiberObject::stack`) before either is cleared. Regression coverage: `tests/lang/concurrency/concurrency_fiber_floor_upvalue_close.telos` (originating fiber) and `concurrency_fiber_floor_upvalue_close_cascade.telos` (intermediate `Call`-mode resumer); both confirmed to panic on the pre-fix tree and pass post-fix.
  - **Severity:** blocker — deterministic crash (`index out of bounds` panic)

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
