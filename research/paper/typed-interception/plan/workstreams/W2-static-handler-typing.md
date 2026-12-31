# W2. Static handler typing

**Goal:** `Arm::Result` means at compile time what the paper says it means. If that cannot land in time, the paper says so.
**Due:** M2. **Depends on:** W1.1. **Background:** [finding F1](../baseline.md#f1-the-checker-accepts-ill-typed-handlers).

This is a general type-checker problem that affects the paper. It is not an interception feature, and it needs the type-system owner's review.

## Tasks

### W2.1 Find the cause
Trace the relation outcome for `String <: T`, `String <: Arm::Result` and `Dual<BuildResult> <: ExposedArm::Result` inside a generic body. Confirm or reject the suspected cause: a `Blocked` outcome that is never reported.

*Done when:* a short note names the outcome and the code that drops it.

### W2.2 Measure the fallout
Add a report-only mode that counts return and binding positions where the relation is neither proven nor dynamic. Run it over the Universe and all packages. Group results by cause: a real error, missing evidence, or a limit of the solver.

*Done when:* counts per package and cause are recorded. This census drives decision [D2](../decisions.md#d2-static-enforcement-of-the-handler-rule).

### W2.3 Enforce the rule (if D2 says fix)
Report an error when a declared result that mentions a type parameter or projection is not proven. Start with handler conformances of `Intercept` and `TransformSend`, then widen to all generic bodies.

Do not enforce it only for interceptors and call the matter closed. The general hole lets a handler launder a value through any generic helper.

*Done when:* the negative fixtures below fail `check`, the positive ones pass, and the Universe and packages still build.

### W2.4 Add fixtures either way

| Fixture | Handler returns | Expected after the fix |
|---|---|---|
| plain identity | `inv.proceed()` | accepted |
| plain wrong value | `"nope"` | rejected |
| transform correct | `Dual(result, result)` | accepted |
| transform mixed pair (TI-N1) | `Dual<BuildResult>(ExprResult(), StmtResult())` | rejected |
| transform unmapped (Theorem 7) | `result` | rejected |
| laundered | a generic helper that returns the wrong value as `T` | rejected |
| refined arm | a typed value built after a selector match | accepted |

If D2 says narrow, commit the same fixtures with today's behavior: accepted by `check`, rejected at run time.

### W2.5 Keep and measure the runtime check
Keep the check in `finish_interception_handler` in either case. [W6](W6-evaluation.md) measures its cost. That turns "the check is unnecessary" into a number.

*Done when:* the check can be switched off for measurement in a build that is clearly marked as an experiment.
