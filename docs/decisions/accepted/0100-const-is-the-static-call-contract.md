# TDR-0100 — `const` is the static-call contract: inferred within a package, declared across packages

- Proposed: 2026-10-30
- Ratified: 2026-10-30
- Status: Accepted
- Date: 2026-10-30
- Supersedes: none
- Amends: [TDR-0090](./0090-structural-static-evaluation-packs-products-sums-and-binding-semantics.md) ("C4 does not add const functions or const methods"); [TDR-0088](./0088-native-type-operations-use-closed-compiler-normalization.md) §8 (eligible Telos-bodied callables run in static evaluation; the intrinsic operation set stays closed); [TDR-0082](./0082-declaration-modifiers-and-identity-based-access-domains.md) and [TDR-0094](./0094-primitive-is-a-declaration-classification.md) (modifier slot order)
- Depends on: [TDR-0095](./0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md), [TDR-0098](./0098-static-data-is-decided-per-value.md), [TDR-0099](./0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md)
- Related specifications: [Static Evaluation](../../spec/lang/typing/static-evaluation.md), [Module Functions](../../spec/lang/callables/functions.md), [Source Declarations](../../spec/lang/objects/source-declarations.md), [`.telosc`](../../spec/compiler/telosc.md), [`type.static-value`](../../spec/lang/typing/type/type.static-value.md)
- Implementation draft: [Static data and the `const` contract](../../implementation-spec/type-system-and-callables/static-data-and-const-contract.md)

## Context

Static computation exists only in `type` declarations and `const` initializers. Static
`data` ([TDR-0098](./0098-static-data-is-decided-per-value.md)) gives static values real
types, but their methods cannot run statically. Every helper must be duplicated as a
`type` function with `<>` application, and the runtime version cannot reuse the `type`
body.

A static call into another module makes the callee's body part of the caller's
compilation. The body must be published (serialized static IR in the artifact), and its
hash must enter the API fingerprint. Across packages, it also becomes part of the version
contract: a body edit that adds a log line would break a dependent's compile-time
computation without any API diff showing it. Rust rejected inferred `const fn` for this
reason. Swift requires `@inlinable` before it publishes a body. Telos already requires
declared contracts where facts cross a boundary.

## Decision

### 1. Static eligibility is a strict body property

A callable is **static-eligible** when its body is in the static subset on every path. A
path that ends in `throw` is allowed. The static subset is ordinary static evaluation plus
calls to eligible callables, non-escaping closure literals, and static `is` and type
patterns. It excludes class instantiation, field mutation, escaping closures, sends on
`Dynamic`, dispatch that cannot be resolved exactly, natives that are not `const native`,
`try`/`catch`, fibers, and reads of module runtime bindings.

### 2. Inferred within a package, declared across packages

- An undeclared callable's eligibility is inferred lazily, memoized by stable method
  identity. Mutual recursion takes the greatest fixpoint over the strongly connected
  component.
- A static call whose callee is in another **package** requires the callee to be declared
  `const` (`static.callee-not-const`, with a fix-it when the callee is editable).
- A declared `const` is checked at the definition. It publishes the body as static IR in
  the artifact and adds the body's hash to the public API fingerprint. Calls between
  modules of one package use a static-code section internal to the package; that section
  is not public API.

### 3. Where `const` is legal

| Target | Rule |
|---|---|
| module function | `const fn` |
| instance method of `data` or an enum | legal; the receiver is closed and final, so resolution is exact |
| class-side method (`Self.name` with `const`) | legal; the receiver is a class value. Overrides of a `const` class-side method must be `const` (CONST-OVERRIDE) |
| instance method of a class | `const.no-static-receiver`; class instances are never static values |
| trait requirement | deferred; calls on symbolic trait-bound receivers stay residual until specialization |
| `native` | `const native`, only in the canonical Universe project, and only with a registered static implementation (CONST-NATIVE) |

Modifier order is visibility, then `const`, then implementation, then `primitive`, for
example `private const fn` or `const native primitive`.

### 4. Compile-time and runtime results agree (CONST-AGREEMENT)

If a `const` call reduces to `v` statically, the same call at runtime returns a value
static-equivalent to `v`. `const native` is therefore limited to operations with bit-exact
specified semantics: arbitrary-precision `Int` operations, correctly rounded IEEE
operations with no fused-multiply-add contraction, and byte-level `String`/`Symbol`
operations. A transcendental `Float` function becomes `const` only when Telos ships one
implementation that compile time and runtime both use. Host natives are never executed at
compile time.

### 5. Functions passed as arguments are evaluated where applied

A `const` callable may call its function-typed parameters. In a compile-time call, an
argument must be a non-escaping closure literal or an `&` reference to an eligible callable.
It is evaluated when applied. An argument that cannot run statically ends the evaluation as
`Invalid`, with the call chain. Returning a closure from a static call is forbidden.

### 6. Static raise

Reaching `throw e` in a static activation ends the evaluation with `Invalid(StaticRaise)`.
The error object is not constructed. The diagnostic renders the constructor shape and any
static arguments.

### 7. Runtime calls stay ordinary

A `const` callable is an ordinary runtime callable. A runtime call whose arguments are
static may be folded only as an unobservable optimization. The result stays a runtime
value under T0259; `const x = f(…)` is how to demand a static one.

### 8. Memoization and budgets are deterministic

Static calls may be memoized by callable identity and canonical arguments. The budget is
charged as if no cross-query cache existed, so cold and incremental builds produce the same
`BudgetExceeded` results. The budget counts memory as well as steps. Compile-time execution
of dependency code is free of effects by construction; the budget is its only resource
bound.

### 9. Static calls in type positions

- A call returning a value (for example `Vector<Float, cells(rows: R, columns: C)>`) that
  cannot reduce stays an **opaque residual**, identified by callee and canonical
  arguments. It unfolds only once its arguments are concrete.
- A call returning `Type` in a type position must reduce fully. An opaque *type* has no
  structure, so subtyping and inference would be stuck; such generic code uses a `type`
  declaration instead.

### 10. `type` and `const fn` keep separate roles

A `type` declaration is a kinded type-level function, applied with `<>`, valid as a kinded
argument such as `Map<F>`, and normalized as a type term. A `const fn` is a value-level
callable with no kind, applied with `()`, and also callable at runtime. A `type` body may
call `const fn`. The lint `type.value-function` suggests `const fn` for a `type` whose
parameters and result are all `Values(_)` and which is never used at type level.

## Consequences

- Static `data` gets behavior. Universe declares the operations static code may use
  (`const native` arithmetic, `const` methods on intrinsic data) explicitly.
- `.telosc` gains a static-body section and fingerprint inputs for `const` declarations.
- Static evaluation can call user code under an explicit, checked contract. The intrinsic
  type-operation set of TDR-0088 remains closed.
- `numerics.special`'s `erf` stays a non-`const` function until a shared deterministic
  kernel exists.

## Rejected alternatives

### `type` as the only static abstraction

Rejected. It needs two call spellings for one computation, duplicates logic between runtime
and static code, and leaves static data without methods.

### `const` required everywhere, with no inference

Rejected. Every local helper used at compile time would need marking, with no versioning
benefit inside one package.

### Inference everywhere

Rejected. Dependents could rely on bodies their authors never published, so a body edit
would break downstream builds invisibly.

### The module, rather than the package, as the inference boundary

Rejected. The versioning hazard exists only across packages. Inside one package a single
author builds every module together.

### Rust-style conditional const (`~const`) or no function parameters

Rejected. The first is heavy; the second removes the higher-order helpers most wanted at
compile time.

### Documented static/runtime divergence, or host natives at compile time

Rejected. Divergence breaks static identity laws, and executing host natives fails under
cross-compilation.

### Symbolic unfolding of residual calls

Rejected. Type identity would depend on unfolding depth and budget.

### `@static`, `static`, or `pure` as the marker

Rejected. Static eligibility is an API contract and belongs with declaration modifiers.
`static` reads as class-side, and purity is not static eligibility.
