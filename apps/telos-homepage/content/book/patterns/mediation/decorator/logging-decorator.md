# Logging Decorator

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Record an invocation's useful metadata while preserving its business result.

## Design

Use a typed interceptor, a dedicated sink and a minimized observation record. CallRecord and CallSink in Weave give a concrete recording vocabulary; tracing illustrates around-call collection.

## Implementation reading

Read the [source module](../../../../../../../packages/weave/src/intercept/record.telos) as part of its owning package, with its actual dependencies. The excerpt or module is an implementation reference, not a dedicated runnable recipe bundle.

The following bounded excerpt is from packages/weave/src/intercept/record.telos (line 64). It is **not** a complete standalone program. The linked file supplies the surrounding declarations and imports.

```telos
trait CallSink {
  /// Called once per completed intercepted call.
  record(_ call: CallRecord) -> Unit
}

/// A `CallSink` that keeps every record in arrival order.
class Recorder {
  _records: List<CallRecord>

  /// Creates an empty recorder.
  init Self() {
    _records = List<CallRecord>()
  }

  /// Appends one record.
  record(_ call: CallRecord) -> Unit {
```

## Demonstration and verification obligations

Expected behavior to establish: One successful call produces one result and one permitted record; an exceptional exit follows the documented logging policy.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Logging is an external effect. Avoid full argument/result capture by default, including payment credentials; define sink-failure behavior.

## Alternatives and trade-offs

Use tracing when nested relationships matter; metrics when counts and timings suffice.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Full repository source](../../../../../../../packages/weave/src/intercept/record.telos) — locate `trait CallSink`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
