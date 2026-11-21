# Structured test events

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

## 1. Event model

The common runtime defines structured run, test-start, terminal, output,
attachment, progress, and run-finished events. Specialized engines contribute
structured progress/failure payloads without creating another transport.

## 2. Per-test ordering

For one runtime TestInstance:

~~~text
TestStarted
    |
    +-- zero or more Output / Attachment / Progress
    |
    \-- exactly one terminal outcome
~~~

Parallel tests may interleave. Every event carries run and test-instance
identity.

When containment fails after TestStarted, the host may synthesize the terminal
TimedOut, Crashed, or Cancelled outcome defined by execution.md.

**TEST-EVENT-TERMINAL-ACCOUNTING.** Every selected static test that starts has
exactly one terminal outcome in the final run record, whether emitted by the
guest runtime or synthesized by the supervising host.

## 3. Output and attachments

Free-form stdout/stderr remains user program output. Output intentionally
attributed to one test becomes structured TestOutput.

Attachments may represent snapshots, minimized counterexamples, traces, logs,
generated source, images, or other diagnostics and carry typed metadata plus a
payload/storage handle.

## 4. Transport

The semantic event model is transport-independent. Valid transports include an
in-process event sink, VM-to-host channel, framed subprocess protocol, and
versioned JSON/binary encoding.

**TEST-EVENT-TYPED-FIRST.** The structured semantic event exists before
serialization to any transport format.

## 5. Compatibility transport

The legacy ##archon-test tab-delimited sentinel may remain as a migration
renderer/parser, but it is not the permanent semantic schema.

## 6. Protocol versioning

Machine encodings have an explicit protocol version. Unknown required variants
or fields cause an incompatibility error rather than being treated as ordinary
user output.
