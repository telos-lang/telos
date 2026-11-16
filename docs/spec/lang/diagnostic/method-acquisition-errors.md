# Exact Method acquisition failures

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the structured failure value returned by exact Method
acquisition. The [callable reflection](../dispatch/callable-reflection.md)
specification owns arm identification and acquisition conditions;
[authority](../dispatch/authority.md) owns the permission check. This page
owns only error identity and its privacy-safe observability.

```telos
data MethodAcquisitionError {
  Unavailable
  NoApplicableArm
  AmbiguousArm
  IncompatibleHolder
  IncompatibleWorld
  ExactSelectorRequired
}
```

- `Unavailable`: the implementation cannot be exposed to this caller, or
  the operation cannot be disclosed through this viewer. Public failure must
  not reveal which inaccessible arm, if any, exists.
- `NoApplicableArm`: under an authorized, non-secret snapshot query the given
  selector and static pack identify no covering arm.
- `AmbiguousArm`: the authorized query does not identify one unique least
  covering declared arm.
- `IncompatibleHolder`: the requested exact holder/receiver scope cannot be
  represented by this acquisition.
- `IncompatibleWorld`: the observed descriptor or snapshot cannot be
  revalidated against the represented behavior world.
- `ExactSelectorRequired`: a declaration-only symbolic-rest descriptor was
  supplied to an acquisition API that requires an exact-selector scope.

These are recoverable structured failure values, not fatal VM invariants.
Their present representation follows the [current error model](error-model.md),
not the future `trait Error` migration. Rendered messages and optional
privileged diagnostic context are not part of the public error identity.

An acquisition failure is not a send, a route retry, or a typed result check.
It must not be substituted for ordinary `TypeError`, `AccessError` or
method-body exceptions. The implementation may redact distinct causes as
`Unavailable` where exposing the distinction would reveal non-public
declaration structure.

**METHODACQ-STRUCTURED.** Exact Method acquisition failure has one structured
data identity with the variants above.

**METHODACQ-PRIVATE-REDACTION.** Error reporting does not reveal the existence,
identity or signature of an inaccessible arm to an unauthorized caller.

**METHODACQ-NO-DISPATCH.** Acquisition failure does not initiate ordinary send,
fallback or method-body execution.
