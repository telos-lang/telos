# Structured test events

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

## 1. Event model

The common runtime defines structured run, test-start, terminal, output,
attachment, progress, and run-finished events. Specialized engines contribute
structured progress/failure payloads without creating another transport.

Every per-test event identifies the exact TestInstanceIdentity, not merely a
suite/case display string.

## 2. Per-test ordering

For one runtime TestInstance:

~~~text
TestStarted
    |
    +-- zero or more Output / Attachment / Progress
    |
    \-- exactly one terminal outcome
~~~

Parallel tests may interleave.

When containment fails after TestStarted, the host may synthesize the terminal
TimedOut, Crashed, or Cancelled outcome defined by execution.md.

**TEST-EVENT-TERMINAL-ACCOUNTING.** Every selected static test instance that
starts has exactly one terminal outcome in the final run record.

## 3. Planned accounting

Run reporting distinguishes:

~~~text
selected/planned
started
terminal
cancelled-before-start
not-run because of infrastructure/fail-fast policy
~~~

A normal completed run reconciles every planned instance into one explicit final
accounting category.

Missing or duplicate terminal outcomes are protocol/runner errors rather than
implicit passes.

## 4. Output and attachments

Free-form stdout/stderr remains user/target output.

Output intentionally attributed to one test becomes TestOutput associated with
TestInstanceIdentity. Parallel ownership is not inferred from line order.

Attachments carry instance identity, display name, media type, and
payload/storage handle.

## 5. Transport

The semantic event model is transport-independent. Valid transports include
in-process sinks, VM-to-host channels, framed subprocess protocols, and
versioned JSON/binary encodings.

**TEST-EVENT-TYPED-FIRST.** The structured semantic event exists before
serialization.

## 6. Compatibility transport

The legacy ##archon-test tab-delimited sentinel may remain as a migration
renderer/parser, but it is not the permanent schema and lacks the full identity
surface.

Adapters must enrich legacy records using the target/run context available to
Archon rather than treating suite/case text as stable TestId.

## 7. Protocol versioning

Machine encodings have an explicit protocol version. Unknown required variants
or fields cause incompatibility failure rather than being treated as ordinary
user output.
