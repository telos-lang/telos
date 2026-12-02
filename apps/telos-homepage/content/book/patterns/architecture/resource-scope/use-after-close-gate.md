# Use-After-Close Gate

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Reject operation activation after a resource or lease has been closed.

## Design

The coordinator owns resource creation and release; delegates a narrow capability coupled to shared state. Revoker/Gate illustrates a dynamic admission check that remains meaningful even if a reference escapes.

### Resource transaction lifecycle

![Resource transaction lifecycle](diagrams/transaction-lifecycle.diagram.svg)

Illustrative resource protocol, not an implementation of a Telos transaction API. Commit and rollback finish the transaction; the coordinator must define exceptions, cancellation and cleanup.

## Implementation reading

Read the [source module](../../../../../../../packages/weave/src/intercept/gate.telos) as part of its owning package, with its actual dependencies. The excerpt or module is an implementation reference, not a dedicated runnable recipe bundle.

The following bounded excerpt is from packages/weave/src/intercept/gate.telos (line 12). It is **not** a complete standalone program. The linked file supplies the surrounding declarations and imports.

```telos
class Revoker {
  mut _revoked: Bool
  mut _denied: Int

  /// Creates an active revoker.
  init Self() {
    _revoked = false
    _denied = 0
  }

  /// True after `revoke`.
  isRevoked -> Bool {
    _revoked
  }

  /// Calls rejected because of revocation.
```

## Demonstration and verification obligations

Expected behavior to establish: An operation before closure is admitted; an escaped handle used afterward is rejected.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

No automatic linear lifetime proof is claimed. Concurrent in-flight operations need a separate close/drain/cancel policy.

## Alternatives and trade-offs

Use a lexical callback scope to reduce exposure, and a shared gate where escaped references remain possible.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/capabilities.md)
- [Full repository source](../../../../../../../packages/weave/src/intercept/gate.telos) — locate `class Revoker`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
