# Structured test events

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

## 1. Event model

The common runtime defines a structured stream:

```telos
data TestEvent {
  RunStarted(_ RunStarted),
  TestStarted(_ TestStarted),
  TestPassed(_ TestPassed),
  TestFailed(_ TestFailed),
  TestSkipped(_ TestSkipped),
  TestTimedOut(_ TestTimedOut),
  TestCrashed(_ TestCrashed),
  TestCancelled(_ TestCancelled),
  TestOutput(_ TestOutput),
  Attachment(_ TestAttachment),
  Progress(_ TestProgress),
  RunFinished(_ RunFinished),
}
```

Specialized engines contribute structured progress/failure payloads without
creating another transport.

## 2. Per-test ordering

```text
TestStarted
    |
    +-- zero or more Output / Attachment / Progress
    |
    `-- exactly one terminal event
```

Parallel tests may interleave. Every event carries run and test-instance
identity.

## 3. Output

Free-form stdout/stderr remains user program output.

Output intentionally attributed to one test becomes `TestOutput` so a reporter
does not infer ownership from line order.

## 4. Attachments

Attachments can represent:

```text
snapshots
minimized counterexamples
traces
logs
generated source
images
other diagnostics
```

Attachment metadata identifies display name, media type, and payload/storage
handle.

## 5. Transport

The semantic event model is transport-independent.

Valid physical transports include:

```text
in-process event sink
VM-to-host channel
framed subprocess protocol
versioned JSON/binary encoding
```

**TEST-EVENT-TYPED-FIRST.** The structured semantic event exists before
serialization to any transport format.

## 6. Existing sentinel migration

The current:

```text
##archon-test<TAB>kind<TAB>suite<TAB>case<TAB>message
```

format remains a compatibility renderer/parser during migration.

It does not become the permanent rich event schema.

## 7. Protocol versioning

Machine event encodings have an explicit protocol version.

Unknown required event variants or required fields cause an incompatibility
error rather than being treated as ordinary user output.
