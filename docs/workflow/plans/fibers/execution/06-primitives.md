# The execution primitive interface

[Design index](../README.md) · 06 · Proposed contract

## Proposed public minimum

Package authors must be able to construct and drive a suspension without calling an internal Universe scheduler. The signatures below describe the proposed source surface. Names are provisional. `Raised` stands for the [diagnostic owner's occurrence](../universe/27-failures.md), pending its availability. This design does not grant permission to invent a second error envelope.

```telos
export primitive class Execution is Object {
  primitive Self.create(_ body: () -> Unit) -> Continuation
  primitive Self.suspend() -> Unit
}

export primitive class Continuation is Object {
  primitive resume() -> Result<ExecutionStop, ResumeError>
  primitive discontinue(_ cause: Raised) -> Result<ExecutionStop, ResumeError>
}

export data ExecutionStop {
  Suspended(_ next: Continuation)
  Returned
  Failed(_ cause: Raised)
}
```

A continuation has no user constructor. The initial handle can start one execution. A successful pause supplies a fresh handle. The VM may use a stable fiber plus checked generation internally. A live handle cannot be recreated from a number, an execution snapshot or reflection.

## Operation contracts

| Operation | Entry and result | Refusal or exceptional path |
|---|---|---|
| `create` | Validate a complete zero-argument entry, root it and produce a fresh start right. Execute no user body. | An invalid dynamic argument fails at the existing checked boundary before a live execution is published. |
| `resume` | Consume the current right, save the driver and enter the body or deliver `Unit` at the paused call. Return one stop to that driver. | Wrong owner, stale handle, illegal native boundary and reentry return a typed refusal before moving any stack. |
| `suspend` | Save the running execution and return `Suspended(next)` to its driver. A later normal resume completes this call. | Outside a driven execution, or under an unsupported native call, raise the applicable guest condition before switching. |
| `discontinue` | Consume a live suspended right and inject the saved guest failure at the suspended call. Further cleanup can produce any stop. | Reject a fresh start, wrong owner or consumed right. A scope may drop unstarted work without entering the body. |

A refusal lives in the outer `Result`. An uncaught guest failure after entry is `Ok(Failed(...))`. A fatal VM fault goes to the host. A driver may drive another distinct execution while it owns the current turn, subject to the same native boundaries. The VM restores the direct driver on stop and makes no queue selection.

## Authority and composition

A raw handle is a bearer right within its execution domain. Copying the handle does not create another successful attempt. A custom driver that gives a client its raw handle has delegated control. Managed wrappers keep handles private and publish only reply or observation rights. Validate the VM identity, generation and legal driver destination at entry. The owning executor additionally validates its issued runnable. A guessed task ID grants neither right.

A driver can run its selection and wait installation callbacks on a control path that has no active guest suspension destination. At a nested driver boundary save the outer destination and prevent a callback from accidentally suspending its caller. If an ordinary library driver cannot guarantee this dynamically, use a separate driven callback with a checked stop and explicit cleanup on an unexpected suspension. Prove the chosen path in an ordinary package before freezing this interface. No callable is statically assumed incapable of suspending.

## Why use Unit?

Closure captures already carry typed arguments and results. Passing only control across this boundary avoids a generic result slot on every native switch. [Universe wrappers](../typing/13-typed-execution.md) pay for storage when needed. Compare a generic primitive implementation only if profiling shows that the storage costs dominate. Exposing an unchecked dynamic operand would move proof obligations to every consumer.

A library binding ports to a running execution needs an identity comparison. Use existing `Fiber.current` identity only if the managed execution rejects all legacy attempts to enter it. Otherwise expose a read-only identity projection with no constructor or control selectors. This observation is separate from the four transfer operations. Clock and polling operations have a separate [event contract](../scheduling/19-events.md). The four operations should be sufficient for a manual generator without any event machinery.

## Checks

Drive a fresh computation that pauses twice and returns. Save all three handles. Exercise each alias after consumption. Verify that rejection leaves the newest handle usable. Repeat with an uncaught raise and with cleanup that pauses during discontinuation. A package outside Universe must pass the same cases.
