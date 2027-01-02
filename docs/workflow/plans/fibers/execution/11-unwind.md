# Discontinuation and cleanup

[Design index](../README.md) · 11 · Proposed contract

## Losing interest and stopping execution

A detached listener releases its interest. It cannot abandon the execution that owns a resource. Every managed suspension must have a live owner responsible for normal resumption or an attempted discontinuation followed through to its next stop. A driver that loses the last right can strand cleanup. Treat that as an ownership error.

A raw continuation is a low-level obligation. Package authors must document who closes it. Collection may reclaim abandoned storage, but no language guarantee runs arbitrary cleanup during GC. Use scoped wrappers when callers require deterministic release. [Resource semantics](../../../../../docs/spec/universe/io.md) already require explicit closure.

## Discontinuation

1. Validate the suspended right as for resume. On refusal, leave all ownership unchanged. Retire pending wait interests before injecting a competing failure. A committed resource transfer follows [cancellation precedence](../universe/30-cancellation.md).
2. Restore the suspended execution and inject the guest occurrence at the suspension expression, with its original trace and a local boundary. The normal operand is never delivered on this path.
3. Apply ordinary guest handler selection and `ensure` ordering. Close open upvalues once as their stack regions unwind. A handler can recover. A cleanup can raise or suspend. Preserve the in-flight transfer and any displaced failure according to the diagnostic owner.
4. Return the resulting suspension, normal return or uncaught occurrence to the driver. A suspension during cleanup grants fresh authority. The owner must service it. An attempted stop alone never implies terminal success or cancellation.
5. On terminal exit, revoke obsolete control rights and publish one result after cleanup. A fatal VM exit follows the host contract and cannot promise guest cleanup.

A driver cannot fabricate a thrown occurrence to close a resource. The diagnostic owner must supply a checked way to capture the guest condition at the request site or a supported operation for injecting a fresh guest failure. Until that bridge exists, gate public discontinuation on a proven representation. A driver that already owns a captured occurrence preserves it.

A fresh task can be cancelled before entry. Discontinuation of an unstarted raw handle is a refusal because there is no suspension site. Existing `Fiber.abort` retains its own guest behavior. No operation here kills arbitrary running code.

## Costs and discriminators

Allowing cleanup to wait keeps resource protocols composable. It also means a shutdown deadline may expire before a scope can finish. [Shutdown](../scheduling/24-shutdown.md) must surface unfinished obligations. A silent forced drop would hide a leaked resource and invalidate the scope's lifetime promise.

Exercise nested cleanups that append distinct markers, suspend in the inner cleanup, then raise in the outer one. Verify the order, displaced occurrence, one final publication and closed captured locals. Include recovery after discontinuation, a repeated stale right, and a raw unstarted handle. A foreign or dead non-local return destination must follow existing frame-token checks.
