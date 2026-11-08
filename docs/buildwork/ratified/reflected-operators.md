# Reflected operator traits and bilateral operator dispatch

Status: proposed.

This specification defines the nominal traits, static typing rules, route selection, runtime specialization and reflection model for bilateral binary operators.

It supersedes the previous rules that core operator traits are closed over `Self` and that reflected operators have no corresponding traits.

It builds on:

- `core-traits.md`;
- `route-sets.md`;
- `selectors.md`;
- `surfaces.md`;
- `typed-dispatch.md`;
- `reified-types.md`;
- `core-errors.md`.

## 1. Goals

Binary operators are relations between two operand types, even though their implementations remain ordinary receiver-oriented Telos methods.

For an expression:

```telos
left + right
```

Telos admits two implementation orientations:

```telos
left.+(right)          // direct
right.+(from: left)    // reflected
```

The direct and reflected forms implement the **same ordered operation**. Changing the receiver does not swap the semantic order of the operands.

Reflected operators exist primarily for open-world extension. A downstream type can define how an existing upstream type operates with it without retroactively modifying the upstream type.

For example, the core `Float` type cannot know about every future numeric type:

```telos
1.0 + complex
```

The downstream `Complex` type may therefore provide:

```telos
+(from left: Float) -> Complex
```

to implement `Float + Complex`.

The type system must represent both orientations as explicit capabilities.

---

# 2. Terminology

For a binary operator expression:

```telos
left OP right
```

let:

```text
L = static type of left
R = static type of right
```

The **direct candidate** has `left` as receiver.

The **reflected candidate** has `right` as receiver while preserving the original semantic operand order.

For addition:

```text
direct:
    left.+(right)

reflected:
    right.+(from: left)
```

The expression itself is a **bilateral operator site**.

A bilateral operator site is distinct from an explicit method send:

```telos
left.+(right)
right.+(from: left)
```

Explicit sends invoke exactly the selected member and do not reconstruct bilateral operator semantics.

---

# 3. Canonical reflected selectors

A reflected binary operator has a distinct selector whose single argument slot is labeled `from`.

For example:

```telos
+(from left: Float) -> Complex
```

has canonical selector:

```telos
#+(from)
```

not:

```text
#+(from:)
```

Selector identity follows the normal Telos structural selector model: base, kind and ordered slots.

The direct selector remains:

```telos
#+(_)
```

Thus:

```text
#+(_)       !=      #+(from)
```

They are independent dispatch keys.

The same rule applies to the other reflected binary operators.

---

# 4. Direct operator traits

Binary operator traits are heterogeneous and carry an associated result type.

```telos
trait Add<R> {
  type Output
  +(_ other: R) -> Self::Output
}

trait Sub<R> {
  type Output
  -(_ other: R) -> Self::Output
}

trait Mul<R> {
  type Output
  *(_ other: R) -> Self::Output
}

trait Div<R> {
  type Output
  /(_ other: R) -> Self::Output
}

trait FloorDiv<R> {
  type Output
  ~/_ other: R) -> Self::Output
}

trait Mod<R> {
  type Output
  %(_ other: R) -> Self::Output
}

trait Pow<R> {
  type Output
  **(_ exponent: R) -> Self::Output
}

trait BitAnd<R> {
  type Output
  &(_ other: R) -> Self::Output
}

trait BitOr<R> {
  type Output
  |(_ other: R) -> Self::Output
}

trait BitXor<R> {
  type Output
  ^(_ other: R) -> Self::Output
}

trait Shl<R> {
  type Output
  <<(_ shift: R) -> Self::Output
}

trait Shr<R> {
  type Output
  >>(_ shift: R) -> Self::Output
}
```

> Note: the `FloorDiv` declaration above is intended as `~/(_ other: R)`; the parser grammar owns the exact tokenization of `~/`.

Unary operators remain unary capabilities and have no reflected counterpart:

```telos
trait Neg {
  - -> Self
}

trait BitNot {
  ~ -> Self
}
```

A later generalization may introduce associated outputs for unary operators independently of reflected dispatch.

---

# 5. Reflected operator traits

Every ordinary heterogeneous binary operator capability has a corresponding reflected capability.

```telos
trait RAdd<L> {
  type Output
  +(from left: L) -> Self::Output
}

trait RSub<L> {
  type Output
  -(from left: L) -> Self::Output
}

trait RMul<L> {
  type Output
  *(from left: L) -> Self::Output
}

trait RDiv<L> {
  type Output
  /(from left: L) -> Self::Output
}

trait RFloorDiv<L> {
  type Output
  ~/(from left: L) -> Self::Output
}

trait RMod<L> {
  type Output
  %(from left: L) -> Self::Output
}

trait RPow<L> {
  type Output
  **(from left: L) -> Self::Output
}

trait RBitAnd<L> {
  type Output
  &(from left: L) -> Self::Output
}

trait RBitOr<L> {
  type Output
  |(from left: L) -> Self::Output
}

trait RBitXor<L> {
  type Output
  ^(from left: L) -> Self::Output
}

trait RShl<L> {
  type Output
  <<(from left: L) -> Self::Output
}

trait RShr<L> {
  type Output
  >>(from left: L) -> Self::Output
}
```

The `R` prefix means **reflected**.

It does not mean that the operands have been semantically reversed.

For example:

```telos
impl RSub<Float> for Complex
```

means that `Complex`, while occupying the right-hand side, implements:

```text
Float - Complex
```

not:

```text
Complex - Float
```

Likewise:

```telos
impl RMul<Scalar> for Matrix
```

means that the receiver `Matrix` implements:

```text
Scalar * Matrix
```

---

# 6. Trait witness meaning

A direct conformance:

```telos
L |= Add<R, Output = O>
```

means:

> Every value admitted by `R` is supported as the right operand of the direct `+` capability of `L`, producing a result compatible with `O`.

A reflected conformance:

```telos
R |= RAdd<L, Output = O>
```

means:

> Every value admitted by `L` is supported as the left operand of the reflected `+` capability owned by `R`, producing a result compatible with `O`.

The same law applies to the other operator pairs.

Trait conformance is therefore a stronger claim than the mere existence of one conditionally applicable route.

A route set witnesses a conformance only when its effective admitted domain covers the trait operand type and all corresponding results satisfy the associated output requirement.

For example:

```telos
data Complex(re: Float, im: Float) {
  +(_ other: Complex) -> Complex { ... }

  +(from left: Float) -> Complex {
    Complex(left + re, im)
  }
}

impl Add<Complex> for Complex {}
impl RAdd<Float> for Complex {}
```

---

# 7. Static bilateral typing

For an operator site:

```telos
left + right
```

with static operand types `L` and `R`, the checker independently determines whether it has:

```text
D = statically admissible direct route
F = statically admissible reflected route
```

Nominal trait conformances provide one source of such evidence:

```text
D from:
    L |= Add<R, Output = OD>

F from:
    R |= RAdd<L, Output = OR>
```

Concrete route-set or surface evidence may also establish an admissible route where ordinary Telos member typing permits it.

The operator expression is rejected only when neither orientation is statically admissible.

---

# 8. Static proof orientation

Every well-typed bilateral operator site records how its static validity was established.

Conceptually:

```text
OperatorProof =
    Direct
  | Reflected
  | Bilateral
```

This is compiler/type-system metadata. It need not be a source-instantiable `data` type.

The states mean:

| Direct proof | Reflected proof | Static proof |
|---|---|---|
| yes | no | `Direct` |
| no | yes | `Reflected` |
| yes | yes | `Bilateral` |
| no | no | ill-typed |

`Reflected` therefore has a precise static meaning:

> The operator site is well typed because the right-hand operand provides the required reflected capability.

For example:

```telos
scale<M>(_ scalar: Scalar, _ matrix: M)
  -> <M as RMul<Scalar>>::Output
  where M |= RMul<Scalar>
{
  scalar * matrix
}
```

The static proof for `scalar * matrix` is reflected.

The type system therefore knows that the expression does not depend on:

```telos
Scalar |= Mul<M>
```

---

# 9. Static proof is not always runtime route identity

The static proof orientation and the eventual runtime implementation are separate concepts.

Telos uses open-world subtype and route specialization.

A static proof of:

```text
Reflected
```

means that reflection proves the expression legal.

It does not universally guarantee that the reflected method must execute when runtime subtypes can introduce a more-specific direct candidate.

Likewise, a static direct proof does not prohibit an eligible more-specific reflected runtime candidate.

Therefore Telos distinguishes:

```text
static capability proof
```

from:

```text
runtime candidate selection
```

When exact/final operand information proves that no runtime specialization can introduce the opposite orientation, the compiler may lower a site directly to the statically known orientation.

Otherwise the site retains bilateral runtime semantics.

---

# 10. Site result type

Every operator site has one static result type.

Let:

```text
OD = direct static output
OR = reflected static output
```

The following rules apply.

## 10.1 Direct-only proof

If only the direct route is statically admitted:

```text
Result(left + right) = OD
```

## 10.2 Reflected-only proof

If only the reflected route is statically admitted:

```text
Result(left + right) = OR
```

## 10.3 Both routes admitted

When both routes are statically admitted, the direct route defines the site's primary result contract:

```text
Result(left + right) = OD
```

and the reflected route must satisfy:

```text
OR <: OD
```

If that relationship cannot be established, the bilateral site is rejected.

Telos does not implicitly widen the site to an arbitrary union or least common supertype merely because two dispatch orientations exist.

This preserves useful generic result precision and keeps runtime candidate selection substitutable with the static contract.

---

# 11. Runtime specialization and result preservation

A runtime candidate introduced through a more-specific exact runtime type may execute only if its result satisfies the already-established site result type.

Conceptually:

```text
runtimeCandidate.Result <: site.Result
```

When the compiler can establish this relationship statically, it must do so.

Where a candidate is reached only through dynamic runtime specialization, the existing typed-dispatch result expectation check applies.

A reflected fallback can therefore change **which implementation runs**, but never widen the static type of:

```telos
left OP right
```

---

# 12. Candidate ordering

A bilateral operator site may have a direct candidate, reflected candidate, or both.

The default candidate precedence is:

1. reflected specialization when the right-hand runtime type is a strict nominal subtype of the left-hand runtime type and an applicable reflected candidate exists;
2. otherwise direct;
3. then the remaining reflected candidate when direct is absent or declines.

The strict-subtype preference preserves downstream subtype specialization: a generic base implementation must not automatically suppress an operation specifically supplied by the more-specialized right-hand value.

For unrelated operand types with both candidates applicable, direct orientation has precedence.

Exact candidate-order rules form part of the operator ABI and must not depend on source declaration order.

---

# 13. Route-set selection

Direct and reflected selectors each have their own route set.

For:

```telos
left + right
```

the direct candidate performs route selection for:

```telos
left.+(right)
```

The reflected candidate independently performs route selection for:

```telos
right.+(from: left)
```

Each candidate performs the normal exact-selector and route-selection process:

1. exact selector lookup;
2. generic instantiation;
3. conditional applicability;
4. route admission;
5. most-specific arm selection;
6. argument entry checks;
7. invocation.

The route set is selected independently for each orientation.

---

# 14. Candidate absence and decline

Within bilateral dispatch, either of the following declines the current orientation:

- no applicable selector entry;
- no route arm admits the operand;
- an entry check fails in probe mode;
- the selected implementation executes `unsupported()`.

A candidate decline is not an `Error`.

It is an internal bilateral-dispatch control result.

If the direct candidate declines, dispatch may continue with the reflected candidate.

If the reflected candidate declines and no further candidate remains, bilateral dispatch is exhausted.

---

# 15. No overload fallthrough after `unsupported()`

Suppose a direct route set contains:

```telos
+(_ other: Float) -> Number { ... }
+(_ other: Number) -> Number { ... }
```

and the `Float` arm is selected.

If that selected arm executes:

```telos
unsupported()
```

Telos does **not** continue by selecting the less-specific `Number` arm.

Instead:

```text
selected direct arm
        ↓
unsupported()
        ↓
decline entire direct candidate
        ↓
try reflected candidate
```

The same rule applies to reflected route sets.

`unsupported()` is therefore not exception-driven overload backtracking.

Route selection happens once per orientation.

---

# 16. Trait conformance and `unsupported()`

An explicit conformance such as:

```telos
impl Add<R> for L
```

is a semantic promise that the direct capability covers its declared operand domain.

Similarly:

```telos
impl RAdd<L> for R
```

promises reflected coverage.

An implementation that executes `unsupported()` for an operand admitted by that conformance violates the trait's capability law.

The compiler is not required to prove the absence of every such runtime path.

Runtime behavior remains defined: `unsupported()` declines the candidate according to bilateral dispatch semantics.

This distinction is intentional:

```text
trait conformance
    = static semantic promise

unsupported()
    = safe operational decline mechanism
```

Tooling may diagnose an obviously unconditional `unsupported()` implementation used as the sole witness for an operator conformance.

---

# 17. Explicit sends

These expressions are ordinary sends:

```telos
left.+(right)
right.+(from: left)
```

They do not create a bilateral operator site.

Consequently:

```telos
left.+(right)
```

never automatically invokes:

```telos
right.+(from: left)
```

and vice versa.

If an explicit send executes `unsupported()`, ordinary `unsupported()` semantics apply and `Unsupported::Member` is raised.

Only operator syntax creates bilateral candidate-decline behavior.

---

# 18. Example: `Float + Complex`

```telos
data Complex(re: Float, im: Float) {
  +(_ other: Complex) -> Complex {
    Complex(re + other.re, im + other.im)
  }

  +(from left: Float) -> Complex {
    Complex(left + re, im)
  }
}

impl Add<Complex> for Complex {}
impl RAdd<Float> for Complex {}
```

Then:

```telos
let z = Complex(2.0, 3.0)

z + Complex(4.0, 5.0)
```

has a direct implementation.

But:

```telos
1.0 + z
```

may be proven statically through:

```text
Complex |= RAdd<Float, Output = Complex>
```

and has result type:

```telos
Complex
```

The core `Float` implementation does not need to mention `Complex`.

---

# 19. Example: non-commutative reflection

Reflection does not imply operand swapping.

```telos
data Complex(re: Float, im: Float) {
  -(from left: Float) -> Complex {
    Complex(
      left - re,
      -im,
    )
  }
}

impl RSub<Float> for Complex {}
```

Then:

```telos
10.0 - Complex(2.0, 3.0)
```

means:

```text
10.0 - (2.0 + 3.0i)
```

and produces:

```telos
Complex(8.0, -3.0)
```

It does not compute:

```text
Complex(2.0, 3.0) - 10.0
```

---

# 20. Generic direct capability

Generic code that specifically requires direct ownership writes:

```telos
add<L, R>(_ left: L, _ right: R)
  -> <L as Add<R>>::Output
  where L |= Add<R>
{
  left + right
}
```

The `Add<R>` bound is a direct capability proof.

The operator expression still retains normal bilateral runtime specialization where the language's open dispatch rules permit it.

---

# 21. Generic reflected capability

Generic code can explicitly require right-hand ownership:

```telos
prepend<L, R>(_ left: L, _ right: R)
  -> <R as RAdd<L>>::Output
  where R |= RAdd<L>
{
  left + right
}
```

This is one of the primary reasons reflected traits exist.

Without `RAdd<L>`, generic code could observe only that a selector named `+(from)` happens to exist.

With the trait, it can express the stronger semantic fact that `R` participates as the right-hand implementation of `L + R`.

---

# 22. Structural surfaces remain available

Nominal operator traits do not replace Telos's structural surface machinery.

A program may still ask whether a type structurally provides:

```telos
#+(_)
```

or:

```telos
#+(from)
```

using the normal surface and route operators.

The distinction is:

```text
surface evidence
    "this callable route exists"

trait conformance
    "this type declares the semantic operator capability"
```

Both direct and reflected operator selectors participate normally in:

- `Behavioral.Surface`;
- `Lookup`;
- `Responds`;
- `Accepts`;
- `Applies`;
- method reflection;
- route reflection;
- typed interception.

---

# 23. Comparison operators

`<=>` is intentionally different.

`PartialOrd` continues to define:

```telos
<=>(_ other: Self) -> Ordering
```

Its reflected candidate reuses the same selector:

```telos
#<=>(_)
```

with the operands swapped and the result reversed:

```text
Less     ↔ Greater
Equal    ↔ Equal
Unordered ↔ Unordered
```

There is no:

```telos
RPartialOrd
```

and no:

```telos
<=>(from ...)
```

because comparison reversal has a complete, canonical semantic transformation.

Introducing a second reflected selector would duplicate every ordering implementation without adding expressive power.

The relational operators derived from `<=>` follow the same ordering model.

---

# 24. Equality

This specification does not introduce:

```telos
REq
```

or a reflected equality selector.

Equality retains its independently specified semantics.

`===` is likewise unaffected.

---

# 25. Logical and unary operators

No reflected traits exist for:

```text
-
~
not
and
or
```

when used as unary or short-circuit logical operations.

`and` and `or` remain language-level short-circuit constructs rather than bilateral method protocols.

---

# 26. Static optimization

The compiler may avoid general bilateral probing when it can prove the runtime orientation.

For example, if:

- only a reflected route is statically admitted;
- both operand types are exact/final for the purposes of operator dispatch;
- no runtime specialization can introduce a direct candidate;

then:

```telos
left + right
```

may lower directly to the reflected route.

Likewise for a provably fixed direct route.

Such optimization must preserve:

- operator diagnostics;
- source location;
- result checking;
- `unsupported()` semantics;
- interception/dispatch-world rules.

Optimization must not observably change which legal candidate wins.

---

# 27. Reflection and interception

Operator syntax is not itself a reflected `Method`.

Reflection exposes its constituent selectors and routes:

```telos
#+(_)
#+(from)
```

A `Method`, `MethodFamily`, surface, proxy or typed interceptor observes those individual call routes.

An explicit reflected invocation:

```telos
right.+(from: left)
```

is an ordinary reflected-selector send.

No general reflection operation reconstructs:

```telos
left + right
```

merely from observing one selector.

Bilateral orchestration belongs to operator syntax and the compiler/VM operator machinery.

---

# 28. Diagnostics

If neither orientation is statically admissible, a typed operator expression is rejected.

A diagnostic should identify both failed capabilities where useful:

```text
operator `+` is not defined for `L` and `R`

no direct capability:
    L does not provide Add<R>

no reflected capability:
    R does not provide RAdd<L>
```

At runtime, when a previously admitted bilateral site exhausts every applicable candidate through runtime absence or decline, the VM raises:

```telos
Unsupported::Operands(
  operator: #+(_),
  left: TypeDescriptor.of(left),
  right: TypeDescriptor.of(right),
)
```

The operator field always names the ordinary/direct operator selector.

The corresponding reflected selector is derivable from the compiler's finite operator registry.

---

# 29. Normative rules

- **OP-HETEROGENEOUS.** Binary operator traits are parameterized by the opposite operand type and carry an associated `Output`.

- **OP-REFLECTED-TRAIT.** Every ordinary reflected binary operator has a corresponding nominal `R*` trait.

- **OP-REFLECTED-ORDER.** A reflected implementation preserves the original semantic operand order.

- **OP-REFLECTED-SELECTOR.** A reflected operator uses a distinct selector with the single label `from`.

- **OP-STATIC-PROOF.** Every well-typed bilateral operator site records whether its static proof is direct, reflected or bilateral.

- **OP-STATIC-REJECT.** A typed bilateral operator site with neither direct nor reflected evidence is rejected.

- **OP-RESULT-DIRECT.** A direct-only site has the direct output type.

- **OP-RESULT-REFLECTED.** A reflected-only site has the reflected output type.

- **OP-RESULT-BILATERAL.** When both orientations are statically admitted, the direct output is the site result and the reflected output must be its subtype.

- **OP-RUNTIME-RESULT.** Every runtime-specialized candidate must satisfy the already-established site result type.

- **OP-PROOF-NOT-ROUTE.** Static proof orientation does not necessarily identify the runtime candidate when open subtype specialization remains possible.

- **OP-ROUTE-DECLINE.** No admitting route arm in a bilateral probe declines that orientation.

- **OP-ROUTE-NO-FALLTHROUGH.** `unsupported()` in the selected arm declines the entire orientation; dispatch never tries a less-specific arm of the same route set.

- **OP-CONFORMANCE-TOTAL.** An `Add<R>` or `RAdd<L>` conformance promises semantic coverage of its declared operand domain.

- **OP-EXPLICIT-SEND.** Explicit direct or reflected selector sends do not reconstruct bilateral operator dispatch.

- **OP-ORDERING-SAME-SELECTOR.** `<=>` retains its single-selector swapped-and-reversed reflected semantics and has no `RPartialOrd`.

---

# 30. Amendments to existing specifications

## `core-traits.md`

Withdraw:

```text
OP-CLOSED
OP-TRAIT-DIRECT
```

where those rules assert that operator traits are closed over `Self` or that reflected traits do not exist.

Replace the binary operator declarations with the heterogeneous direct and reflected trait families in this document.

Retain the independently specified `<=>` reflection model.

## `route-sets.md`

Retain:

```text
OP-ROUTE-DECLINE
OP-ROUTE-NO-FALLTHROUGH
OP-ROUTE-REFLECTED
OP-ROUTE-STATIC
```

but update their terminology so both direct and reflected routes may be witnessed by explicit nominal traits.

Withdraw the statement that `OP-CLOSED` stands.

## `selectors.md`

Document the canonical reflected selector spellings:

```text
+(from)
-(from)
*(from)
/(from)
~/(from)
%(from)
**(from)
&(from)
|(from)
^(from)
<<(from)
>>(from)
```

Source declarations continue to use normal labeled-parameter syntax.

## `core-errors.md`

Retain the existing bilateral decline and `Unsupported::Operands` semantics.

The dedicated bottom-intrinsics specification owns the detailed semantics of `unsupported()`.