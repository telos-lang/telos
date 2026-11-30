# Bilateral operator orchestration

Status: **authoritative for Telos NEXT**, consolidated 2026-11-16.

**Semantic ownership:** orchestration of operator-expression candidates, orientation
priority, static operator-site evidence, and preservation of site result contracts.
This page does **not** own selector identity, operator traits, general route
formation/selection, intrinsic decline, checked-call kernels, or interception.
Those belong respectively to
[selectors](selectors.md), [operator traits](../traits/operators.md),
[route sets](route-sets.md), [unsupported()](../intrinsics/unsupported.md),
[typed dispatch](typed-dispatch.md), and
[typed interception](interception.md).

## 1. Operator expression versus send

For an ordinary bilateral binary operator such as addition:

```telos
left + right                // bilateral operator expression
left.+(right)              // explicit ordinary send: #+(_)
right.+(from: left)        // explicit ordinary send: #+(from)
```

The expression is compiler-owned orchestration of ordinary **exact-selector**
candidates. It neither introduces an untyped message nor a second overload
or trait-dispatch system. The explicit sends are never bilateral sites and
cannot start fallback to the other operand.

Both source operand expressions are evaluated once, in source order, before
candidate orchestration. The operands retain their original semantic roles
even when the reflected implementation is a method of the right-hand value.
For subtraction, `left - right` through `right.-(from: left)` must still
compute left-minus-right, not right-minus-left.

**BIL-EXPRESSION.** Only operator-expression syntax creates bilateral
orchestration; explicitly sending either candidate selector is an ordinary send.

**BIL-ORDERED-OPERANDS.** Changing the receiver orientation never reverses
the source operation's semantic operand order.

## 2. Operator registry

The compiler owns the finite mapping of operator syntax to exact candidate
selectors. Ordinary heterogeneous arithmetic, bitwise, and shift operators
use a direct positional selector and a distinct reflected `from` selector.
For example, addition uses `#+(_)` and `#+(from)`.

The `<=>` comparison operator follows the **current**
[ordering specification](../traits/ordering.md): its direct candidate is
`#<=>(_)`, and its reflected candidate is
`#<=>(from)`. The latter returns the ordering for the original expression.
The VM does **not** reverse that result afterward. In particular, the older
buildwork proposal to reuse the direct `<=>(_)` selector with swapped arguments
and reverse its result is superseded by `ORD-REFLECTED-FROM`.

Unary operators and the short-circuit logical forms do not gain reflected
candidates from this specification. Equality and identity remain governed by
their dedicated specifications; no `REq` or reflected `===` is introduced.

**BIL-REGISTRY.** Only a compiler-registered operator expression has the
corresponding bilateral strategy; ordinary sends do not infer one.

**BIL-COMPARISON-OWNER.** The accepted ordering contract controls `<=>`
candidate shape and result interpretation over conflicting older sketches.

## 3. Static admission and result

The checker establishes admissibility for a bilateral operator from the
ordinary typed surfaces and/or appropriate nominal capability evidence,
independently for direct and reflected orientations. For addition, those
capabilities can be `L |= Add<R, Output = OD>` and
`R |= RAdd<L, Output = OR>`. Trait witnesses constrain existing routes;
they never install or select routes.

A typed site with neither orientation admissible is rejected. Its proof
orientation is conceptually **direct**, **reflected**, or **bilateral**.
This is checker evidence, not a new surface value or runtime dispatch key.

A site with direct-only proof has the direct result contract, and one with
reflected-only proof has the reflected result contract. Where both orientations
are statically established, the direct result is the primary site contract;
the statically known reflected output must satisfy `OR <: OD` (with
`OD` the direct result and `OR` the reflected result), rather than silently
widening the site to a union. A more precise result may
be established only by the ordinary checker contract, never by guessing which
runtime candidate will win.

Static proof orientation does not necessarily identify the actual selected
runtime orientation: exact runtime subclasses, applicable entries and selected
arms may differ from those establishing the static proof. A runtime-selected
candidate must preserve the established site result. Where static proof of
the output relationship is unavailable for a runtime-only specialization,
the [typed-dispatch result expectation](typed-dispatch.md) applies.

**BIL-STATIC-ADMISSION.** A bilateral typed expression needs static direct
or reflected evidence and rejects neither-oriented sites.

**BIL-PROOF-NOT-ROUTE.** The orientation proving legality is not a promise
of the runtime orientation.

**BIL-RESULT-PRESERVATION.** Runtime specialization and fallback cannot
widen the operator site's already-established result contract.

### Operator-site checked result boundary

The operator expression carries its own static result type `Rsite` and proof
orientation. Each attempted exact-selector candidate has ordinary send-site
and selected-arm facts, but those facts do not replace the **enclosing**
operator site's result contract. If the selected candidate's result is proven
a subtype of `Rsite`, no additional outer check is necessary. Otherwise the
runtime checks the returned value against reified `Rsite` **before** delivery
to the typed continuation, using the checked result boundary in
[checked boundaries](checked-boundaries.md).

If a potentially selected runtime-only candidate cannot be statically
shown to preserve `Rsite` and a ground membership check for `Rsite` cannot
be represented, the typed operator site is not admissible as an unchecked
promise. The checker must reject that path or supply an equivalent retained
semantic certificate; the VM must never approximate an unreifiable result
contract from class names.

A failure is structured `TypeError` with `TypeCheckSite::Result` for the
canonical direct operator-site selector. It is not a private probe decline,
is never converted into `unsupported()`, and never retries the opposite
orientation. Already-proven ordinary multi-arm sends do not acquire a
redundant result check merely because runtime selected a more-specific arm.

Each orientation fixes/infer its own generic arguments `G` using its own
selector and route binder. Once fixed within a candidate's invocation those
arguments are preserved exactly. A declined candidate's `G` is not reused
or transferred to another orientation.

**BIL-SITE-RESULT-CHECK.** A runtime-only selected candidate lacking a proven
result-subtype relationship to the enclosing operator-site result performs a
checked result-membership validation before typed delivery; mismatch is an
ordinary result `TypeError`, never an orientation decline.

**BIL-CANDIDATE-G-INDEPENDENT.** Each candidate fixes its own generic binder
once; fallback cannot borrow or re-infer a previous candidate's `G`.

## 4. Runtime orientation priority

Candidate priority uses the operands' exact runtime classes in the captured
[DispatchWorld](worlds.md). If the right-hand exact class is a strict
nominal subclass of the left-hand exact class, an applicable reflected candidate
is considered first, followed by direct. Otherwise direct is considered first,
followed by reflected. For unrelated classes, this means direct priority. Candidate priority is
independent of declaration source order and is part of the operator ABI.

Each orientation uses its own ordinary selector entry and effective route set.
Applicability, generic instantiation, route admission, and least admitting-arm
selection follow [route sets](route-sets.md); a bilateral site does not
create a new ordering among arms. A candidate with no applicable entry or
no admitting arm declines under the bilateral probe protocol rather than
causing an immediate ordinary member-miss diagnostic. An entry check that
rejects the candidate's operand can similarly decline before entering its body.

**BIL-RHS-SUBCLASS-PRIORITY.** Applicable reflected specialization has
priority for an exact RHS class strictly below the LHS class; direct has
priority otherwise.

**BIL-ONE-ARM-PER-ORIENTATION.** Ordinary least-arm selection occurs at
most once per attempted orientation, not as overload backtracking.

### One world for the enclosing operator

After evaluating both operands exactly once and in source order, the operator
expression captures one immutable `DispatchWorld` lease **before** priority,
entry resolution or candidate selection. Both candidate attempts, including
a second orientation after `unsupported()` decline, use that same world for
all behavior-sensitive stages. A newly initiated nested ordinary send in a
candidate body may separately capture a newer world; the enclosing operator
frame does not switch worlds as a consequence. The next independent operator
expression may capture the newer published world.

**BIL-WORLD-PINNED.** A bilateral expression captures exactly one operator
world after operand evaluation, and retains it across candidate priority,
lookup, admission, selection, activation and fallback; nested independent
sends remain ordinary live sends.

## 5. Candidate outcomes

Once an orientation's selected body executes, ordinary errors propagate;
they are not evidence for retrying the other candidate. Only the dedicated
private probe decline, including a live owning call to `unsupported()`,
permits fallback to the next orientation. A selected arm's decline abandons
its **whole orientation**; a less-specific arm is never retried.

The exact ownership, non-local closure semantics and VM-only representation
of decline are governed exclusively by
[unsupported()](../intrinsics/unsupported.md). When every candidate is absent,
inadmissible, or declined, that specification owns
`Unsupported::Operands` with the original operands' type descriptors and
canonical direct selector. Explicit sends that reach `unsupported()`
instead raise `Unsupported::Member`.

**BIL-NO-ERROR-BACKTRACK.** Ordinary failures from an invoked candidate do
not trigger reflected fallback.

**BIL-NO-ARM-RETRY.** Refusal by the selected arm declines its orientation;
it never selects a less-specific arm of the same route set.

## 6. Reflection, interception, and optimization

Reflection and callable acquisition observe exact constituent selectors and
routes. Observing or sending `#+(_)` or `#+(from)` does not synthesize a
`left + right` site. Interception and proxy mediation retain the same
selector, typed call-site/arm evidence, world, and authority rules as any
other routed send. Operator orchestration grants no additional reflection
or invocation authority.

A compiler may optimize away general bilateral probing only when equivalence
is proved under the captured dispatch world, including candidate priority,
entry decline, output checks, error identity, and interception behavior.
Static proof orientation alone is insufficient if open-world runtime
specialization remains possible.

**BIL-NO-REFLECTIVE-RECONSTRUCTION.** An exact-selector reflective send
does not implicitly reconstruct bilateral evaluation.

**BIL-OPT-EQUIVALENT.** Lowering may bypass orchestration only when all
observable bilateral semantics are preserved.

## 7. Retired proposals and implementation lag

The former `docs/work/history/buildwork/ratified/operators.md` and
`docs/work/history/buildwork/ratified/reflected-operators.md` have been retired after
their accepted semantic rules were assigned to the normative owners linked
above. An auditable, **non-normative**
[migration matrix](../../../implementation/spec-consolidation/bilateral-operators-2026-11-16.md)
records the individual rule disposition and historical comparison conflict.

The old same-selector/reversed-result `<=>` proposal conflicts with the
accepted [ordering owner](../traits/ordering.md) and is superseded.
The still-relevant possible unary-trait associated-`Output` generalization
is preserved in [trait migration status](../traits/migration-status.md).
No old proposal document remains a parallel normative authority.

Source-level discrepancies noted in the migration audit are implementation
certification work, not permission to weaken this accepted specification.
