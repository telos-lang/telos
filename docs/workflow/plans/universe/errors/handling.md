# Handling, propagation and cleanup

## Keep the channels visible

| Outcome | Produce | Consume | Catchable by `on(Error)`? |
|---|---|---|---|
| No value | `Option::None` | `match`, defaulting, `okOrElse`, `context` | No |
| Expected failure | `Result::Error(e)` | `match`, `mapErr`, `orElse`, `?` | No, even when `e` conforms to Error |
| Ordinary guest raise | `throw e`, `e.raise()`, `result.get()`, native guest producer | `on`, `catch`, `attempt`, host | Yes |
| Control transfer | Return, private bilateral decline, suspension | Owning activation or scheduler | No |
| Host termination | Cancellation, hard budget, process exit or fatal fault | VM driver or host | No |

A library should name recoverable domain conditions in `E`. A failed precondition, a strict subscript or an uncaught callback may still raise when the specific API promises that behavior. Document this separately. A provider must never both reject a future and deliver an inner error for the same event.

## Result and Option

Preserve the ordinary `Result<T, E>` data family. `E` may be a string, an enum, a validation record or a real error. Keep `match(ok:err:)`, `map`, `mapErr`, `mapBoth`, `andThen`, `orElse`, `zipWith`, predicates, inspection, defaults, `flatten`, `transpose`, `ok` and `err`. Preserve existing selector kinds. A `Result<T, E>` that contains another Result remains nested until an explicit flattening operation.

| Operation | Expected case | Other case under D3 |
|---|---|---|
| `r.unwrap` / `r.expect(note)` | `Ok(t) → t` | Raise `UnwrapError::ErrResult(error: e, note: …)` |
| `r.unwrapErr` / `r.expectErr(note)` | `Error(e) → e` | Raise `UnwrapError::OkResult(value: t, note: …)` |
| `option.unwrap` / `option.expect(note)` | `Some(t) → t` | Raise `UnwrapError::EmptyOption(note: …)` |
| `r.get()`, statically witnessed raisable `E` | `Ok(t) → t` | Raise the exact contained `e` |
| `r.unwrapOrElse(f)` | `Ok(t) → t` | Invoke `f(e)` once, no implicit raise |
| `option.okOrElse(make)` | `Some(t) → Ok(t)` | Construct `Error(make())` once |

Use `Option<String>` for the note. `ErrResult` and `OkResult` carry the offending value as `Any`. On `ErrResult`, expose a cause only when a sound runtime opening supplies an Error witness for the payload. Preserve a packed witness through erasure. A successful payload that happens to be an error is never a cause of `OkResult`. Do not reveal arbitrary values in the public summary. Examples are `expected a value, found None` and `expected success, found a failure`, with an authored expectation note when present. Provide explicit safe Debug for the wrapper.

`get()` requires a statically selected Error witness or the verified elimination rule for a packed `AnyError` or group existential. This is a constrained extension, not an unconditional method with an internal dynamic check. Do not add a second `unwrap()` method beside the getter. A caller migrating a catch around `r.unwrap` needs `r.get()` if the intention is to catch `E` itself.

### When a failure goes unobserved

Warn at a discarded expression whose resolved type is the canonical Result, including an alias such as `Fallible<T>`. Check discarded statement values and the ignored return of cleanup. Point to the original expression before any conversion to Unit. If `work.attempt()` wraps a returned Result, handling the outer failure still leaves a Result on the success branch. Warn if that branch discards it. A value returned to the caller, passed to another operation, stored or matched has a consumer. Do not infer that a method handles a failure merely from its name.

Use `let _ = operation()` for a deliberate discard, following the [test harness](../../../../../packages/universe/src/testing/harness.telos). Offer this only as a labeled choice alongside handling the error. In cleanup, explain that `let _ = file.close` ignores the returned failure **and still allows a raise to escape**. Never apply this edit automatically. Do not report speculative warnings for an unconstrained type parameter or Dynamic.

## A deliberate bridge in each direction

| Target API | Success | Ordinary guest failure | Information retained |
|---|---|---|---|
| `work.attempt()` | `Ok(t)` | `Error(e)` | Exact value and witness in `Result<T, AnyError>` |
| `work.attemptRaised()` | `Ok(t)` | `Error(raised)` | `Result<T, Raised>` including origin, trace, occurrence-specific hint and displacement |
| `Report.fromRaised(raised)` | — | Build one report | Occurrence plus its existing payload. No new stack walk |
| `raised.rethrow() -> Never` | — | Resume the saved error as an outward transfer | Same originating occurrence and trace, no new origin |
| `throw e` or `e.raise()` | — | Begin a new occurrence | Same value, fresh location even if `e` was once caught |

Prove the zero-argument callable shape before invoking. Use the actual closure or callable result `T`. Keep a checked dynamic bridge for genuinely erased `Function` values with `T = Dynamic`. Reject a known nonzero required arity before installing an activation. Preserve the original `Function.attempt` entry for migration. Do not require a new concrete `Block<T>` class. A closure returning `Result<T, E>` yields `Result<Result<T, E>, AnyError>` under `attempt()`. A normal return of an Error object is still a success.

`attempt().get()` deliberately loses the old occurrence. Use `attemptRaised()` and `raised.rethrow()` when that matters. `Raised` does not conform to Error, so `Result<T, Raised>.get()` cannot silently throw a wrapper. Never attach mutable "last trace" state to the payload. The same immutable value may be raised concurrently or at several locations.

## One operation behind throw and raise

1. Resolve the operand once. For a concrete type, type parameter or group require canonical conformance or a checked existential opening. Reject known non-errors and unproven generic `E`, including classes with a coincidental `raise` method. A broad `Any` needs narrowing. A `Dynamic` operand crosses one runtime membership check and produces the established structured boundary `TypeError` on failure.
2. For `throw` and a send resolved to the Error member, select the same checked route and retain the written range. Require the exposed `raise() -> Never` contract. A conformer cannot override or shadow that final member. Preserve [ordinary mediation](../../../../spec/lang/objects/final-members.md) for both forms. Finality alone cannot justify reaching through a proxy, an existential or a restricted capability. A transformed receiver that hides the member or changes its result to a returning type cannot use that route to prove a terminating raise. An unrelated `raise()` remains an ordinary send.
3. When the native implementation runs, package the value and witness, record a cheap origin and transfer control. Do not eagerly send user `message`, `help`, `cause`, `toString` or Debug while unwinding. No printing and no automatic context frame. Compiler, interpreter, artifact and native producers agree on the exact operation.
4. During static evaluation a reached raise terminates that evaluation according to its existing diagnostic policy. It cannot synthesize a runtime envelope, do I/O or prove an arbitrary proposition by assuming success. Record the same abrupt effect in advisory flow and operational artifacts without making them proof authorities.

## Handlers

D6 keeps statement-leading `try` and contextual `on`, `catch` and `ensure`. Each handler may bind its occurrence as the second name. The direct closure API uses an ordinary one- or two-argument callback.

```telos
try {
  refresh()
} on Timeout timeout {
  retryLater(timeout.after)
} on AuthFailure failure, raised {
  audit(failure.realm, raised.origin)
  raised.rethrow()
} catch error, raised {
  eprintError(raised)
} ensure {
  releaseLease()
}
```

The final catch in this example handles the explicit rethrow. To propagate to the caller, omit that catch or rethrow there too. The equivalent direct composition for two clauses must wrap the preceding **result-producing call** in a new zero-argument closure.

```telos
let protectedWork = || { refresh() }
let withTimeout = || {
  protectedWork.on(Timeout) |timeout| { retryLater(timeout.after) }
}
let handled = || {
  withTimeout.on(AuthFailure) |failure, raised| {
    audit(failure.realm, raised.origin)
    raised.rethrow()
  }
}
handled.ensure || { releaseLease() }
```

- Admit one or more `on` clauses, an optional final catch-all and one optional final cleanup, or cleanup alone. At least one clause is required. A bare catch-all is sufficient. Migrate repeated catch-alls or handlers following a catch-all to nested `try` blocks before enforcing the grammar. A flat chain of eager `.on` calls targets the previous return value and is generally wrong.
- Resolve a concrete target, a fully applied generic, an exact visible variant or a dispatchable grouping trait. A trait in this position is contextual shorthand for testing the corresponding existential. `on Error` and `catch` use the canonical catch-all proof. Generated catch-all syntax cannot be captured by a local name `Error`. Normal explicitly written names still resolve lexically.
- Use the same admitted test plan as [type tests](../../../../spec/lang/typing/type-tests.md) and [exact cases](../../../../spec/lang/objects/enums.md). A selector such as `IndexingError::Key(key: _)` must denote an authorized exact case. An ambiguous base or partial application requires disambiguation. No payload destructuring syntax in the handler head. Use `match` inside. Dynamic test targets require a validated witness before the protected work begins. A missing test proof is an error, never a false result or class-name fallback.
- Match only the raised value. Do not search causes, parse text, invoke user predicates or reveal inaccessible cases. Bind the concrete refined type, `any AuthFailure` or `AnyError`. A second binding always has type `Raised` and its `error` denotes the same value. Invalid callback arity or a mismatched payload type is a diagnostic. No handler retries on a callback arity error.
- The body and each recovering callback contribute to the checked result join. A `Never` branch contributes no returning value. A missed handler propagates the unchanged occurrence. A matched handler executes after the protected frames unwind, outside its own protection. A later outer clause may handle a *new* failure. Advise on redundant targets only when the analyzer can justify the claim about both body and handler exits.
- Cleanup is outermost and runs once. A handler's `return` remains local to the [closure activation](../../../../spec/lang/callables/closures.md). When `try` is the last statement of a closure, preserve the result of its expanded send as the closure's tail value. The [parser](../../../../../telos-ast/src/parser.rs) produces a `Statement::Expr` and the [closure checker](../../../../../telos-semantic/src/checker/expression.rs) analyzes that tail with the expected return type. This rule leaves `try` statement-leading. Use the callback API for an expression such as the initializer of a binding.

## Cleanup is an exit rule

| Saved outcome | Cleanup returns normally | Cleanup itself raises `c` |
|---|---|---|
| Body or recovering handler returns `v` | Deliver `v` | Raise `c` |
| A guest raise `b` escapes | Propagate the same `b` | Raise `c` with `b` retained in `c`'s occurrence as displaced |
| Live non-local VM transfer | Resume its exact destination | Raise `c`, abandon the pending transfer |
| Private bilateral decline | Resume only its owning probe | Raise `c`, suppress the fallback attempt |
| Non-root fiber abort represented as guest raise | Follow ordinary guest rules | Follow the two-raise rule |
| Suspension | Wait for resumption. Suspension alone does not run cleanup | If already in cleanup, resume it once and apply the saved rule |
| Fatal VM fault, including `unreachable()` | Guest cleanup is bypassed | No recoverable occurrence |
| Host cancellation, hard budget or controlled exit | Preserve owner-specific termination policy. No guest-cleanup guarantee | Never convert termination to a guest error |

Preserve the established rule for a genuine abrupt non-raise transfer from cleanup. It supersedes the saved transfer and cannot be packaged as a guest cause. A local `return` from the cleanup closure is ordinary completion. Nested cleanups run inside out. If two successive cleanups raise, each winning occurrence points to the immediately displaced occurrence. If the winning occurrence was rethrown with a displacement history of its own, retain that history first and append the newly displaced occurrence at its tail. Reject self-links by occurrence identity, including a cleanup that rethrows the same pending occurrence. Share the unchanged segments and bound traversal. Publish a new immutable view for an added displacement without mutating a previously observed `Raised`.

**Closing resources.** A plain `ensure { file.close }` discards a returned failure. When close failure should win, use `ensure { file.close.get() }` with a witnessed close error. When both outcomes need explicit policy, capture the body with `attemptRaised()`, close once, then match both results. If close itself can raise, capture it too. A body `Result::Error` is normal completion, so it will not be recorded as a displaced raise. A value-oriented API must specify how it returns two failures. Keep the body error primary and store the close failure in an explicit domain product when callers need both. Do not silently flatten `Future<Result<…>>` or pretend scheduling a flush completed it.

## Propagation without unwinding

D8 adopts postfix `?` as a separately deliverable feature. The following pair defines its acceptance test. The expanded form works independently of G8.

```telos
fn header(_ bytes: Bytes) -> Result<Header, WireError> {
  let version = readVersion(bytes)?
  Result::Ok(Header(version: version))
}

fn expanded(_ bytes: Bytes) -> Result<Header, WireError> {
  let version = match readVersion(bytes) {
    Result::Ok(value) => value
    Result::Error(error) => { return Result::Error(error) }
  }
  Result::Ok(Header(version: version))
}
```

- Accept only a canonical Result operand and a known, compatible Result return target in the current callable. Resolve aliases such as `Fallible`. Evaluate the operand once in normal left-to-right order. On failure, skip later argument expressions and return one failure. No raise, catch, trace, synthetic panic or evaluation of a success-only callback.
- Select identity first, then a verified existential injection for `AnyError`, then `Report.of` for a report destination, otherwise one coherent `FromError<S>` witness. The built-in destinations reserve these conversions. No hidden downcast, multi-hop conversion, runtime registration or conversion by constructor name. Generic conversions require explicit evidence. A user conversion that raises follows the ordinary raise path. Such effects remain visible in its contract.
- Target the nearest actual callable. A nested closure returning Result can use `?` locally. It cannot return from its creator. The first release rejects `?` directly inside synthetic `try` body, handler and cleanup callbacks, where the return target would be surprising. Give a fix to extract a named Result-returning helper or use an explicitly typed closure. A nested real callable establishes its own target. In `work.ensure(cleanup)` a propagated local failure is a normal returned Result, so cleanup still runs once.
- Keep existing tokens `?.` and `??`, optional labels and type syntax. Parse a standalone postfix `?` at the call/index precedence with no separating newline. Spell a subsequent member access `(read()?).field`. Reject `?` on Option with `okOrElse` or `context` guidance, and on Future with explicit await guidance. No propagation from top level, constructors, getters with incompatible results, or unconstrained Dynamic values.
- The success path adds no report or trace allocation. Diagnostics for absent or ambiguous conversions must show the source and target and give a specific `mapErr` edit. Useless `?` at a tail requiring the original Result merits a fix that returns the result directly.

## Async handoff

`Fiber.try` remains a low-level protected resume. Preserve yield and return delivery, including successful Error values. Record terminal failure as an occurrence, expose `fiber.error` as a value projection and add `fiber.raised` for the occurrence. `Fiber.call` propagates the existing occurrence across a boundary. Capture each hop before clearing parked frames. Keep root-abort rejection and native reentry restrictions.

`Future<T>` stores one authoritative terminal outcome. Its failure record retains the original value and an optional occurrence when rejection came from an actual raise. `outcome` and `allSettled` project `Result<T, AnyError>`. `catch` recovers with `T` and `recoverWith` adopts a future. Preserve single settlement, callback ordering, self-adoption rejection, timeout races and cancellation ownership. On `await` of a rejected future, propagate its existing occurrence with a boundary annotation or start one at await for a plain rejected value. Do not create an occurrence each time an observer reads `outcome`. Repeated awaiters must not mutate each other's trace. A scheduler-owned cancellation remains distinct from a guest `Timeout`.
