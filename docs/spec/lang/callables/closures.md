# Closures

> **Status:** Draft normative specification; labeled Closure parameter semantics ratified 2026-11-05 and promoted 2026-11-29
> **Semantic ownership:** Closure literal forms, lexical capture, Closure parameter restrictions, `self` and `super` capture, local return, and Closure activation.
> **Related specifications:** [Callable Values and Function](callable-values.md), [Arguments and Parameters](arguments.md), [Closure Labeled Parameters](closure-labels.md), [Execution Contexts](execution-contexts.md), [Typed Dispatch](../dispatch/typed-dispatch.md).

A `Closure` is a first-class `Function` containing executable code together with the lexical environment required by that code.

A brace-delimited region is not, by itself, a Closure value.

Closure creation is explicit through Closure literal syntax or another syntactic form defined to produce a Closure.

## Literal forms

Canonical Closure forms include:

```telos
|| { body }

|value| { body }

|first, second| {
  body
}

|value| expression

|head, *tail| {
  body
}
```

The parameter list is part of the Closure literal.

A body written as a single expression produces that expression's semantic value unless control transfers earlier.

A braced Closure body follows ordinary callable-body completion rules.

## Block syntax and Closure values

A brace-delimited block may introduce lexical scope without producing a first-class callable value.

For example, ordinary control-flow bodies are lexical blocks but are not automatically Closures.

A Closure literal explicitly allocates or denotes a first-class callable value whose execution may be deferred, stored, returned, or invoked later.

This distinction prevents lexical grouping from being conflated with first-class deferred execution.

## Trailing Closure syntax

Where the grammar admits contextual trailing Closure syntax:

```telos
resource.withLock {
  work()
}
```

the trailing block is syntax for passing a zero-argument Closure in that position.

It does not make every brace expression a Closure.

Explicit parameterized trailing Closures may likewise be written where the grammar permits:

```telos
users.any where: |user| {
  user.active
}
```

Generic type applications (such as `Generator<Int, ()>`) also accept trailing
Closures — both braced and single-expression bodies — desugaring to the same
`.call(...)` invocation as parenthesized calls:

```telos
Generator<Int, ()> |out| { out.yieldAll([1, 2, 3]) }
Generator<Int, ()> |out| out.yieldAll([1, 2, 3])
```

When a generic type application is immediately followed by `{`, record and map
construction forms (`Box<Int> { value: 1 }`, `Map<String, Int> {}`) take
precedence over a bare zero-argument trailing Closure. Bare non-generic
identifiers remain ordinary expressions, so `flags | READ | WRITE` is still
bitwise OR.

### Multiple labeled trailing Closures

A member send or generic type application may be followed by several labeled trailing Closure arguments.
Each subsequent labeled Closure appears on its own line, optionally separated by
a comma, and the entire sequence is parsed as a single call:

```telos
r.packOrElse
    name: |rec| {
        expr1(rec)
    }
    age: |_| {
        expr2
    }
    address: |rec| {
        expr3(rec)
    }
```

This is syntactically equivalent to the parenthesized form:

```telos
r.packOrElse(name: |rec| { expr1(rec) }, age: |_| { expr2 }, address: |rec| { expr3(rec) })
```

The selector is derived from the ordered label sequence in the usual way:

```text
packOrElse(name, age, address)
```

A bare positional trailing Closure (no label) may appear first, followed by any
number of labeled trailing Closures:

```telos
predicate.ifTrue || { 1 }
    ifFalse: || { 2 }
```

After a labeled Closure argument begins the trailing sequence, all further
arguments in that sequence must also be labeled.

### Concise expression-body trailing Closures

A trailing Closure may use a single expression body without curly braces:

```telos
users.map |user| user.fullName

users.iter
  .filter |user| user.followers > 1_000_000
  .group by: |user| user.role
  .fold(0) using: |x, y| x + y
```

These desugar to standard parenthesized calls:

```telos
users.map(|user| user.fullName)
users.iter
  .filter(|user| user.followers > 1_000_000)
  .group(by: |user| user.role)
  .fold(0, using: |x, y| x + y)
```

#### Newline termination rule

An expression-body trailing Closure is bounded by the first physical newline
following the body expression. A method send on the subsequent line (`.group by:...`)
always attaches to the outer call chain, never to the inner closure body:

```telos
// `.filter` and `.map` chain on the outer iterator, not inside `filter`'s body:
users.iter
  .filter |user| user.followers > 1_000_000
  .map |user| user.role
```

#### Trailing Closure precedence and bitwise OR

Following a member send or generic type application that accepts trailing
arguments, a token sequence beginning with `|` that forms a valid closure
parameter list is parsed with closure precedence.

In an ambiguous expression where bitwise OR is intended immediately after such a
target, the expression must be parenthesized:

```telos
(obj.flags) | READ | WRITE    // bitwise OR: (obj.flags | READ) | WRITE
obj.flags | READ | WRITE      // trailing closure call: obj.flags(|READ| WRITE)
flags | READ | WRITE          // non-member send: ordinary bitwise OR
```

#### Single-level scope

Expression-body trailing Closures are single-level: inside an unbraced body,
trailing closures are disabled so that inner `|` is parsed as bitwise OR.
For nested closures inside a body, use parenthesized closures or a braced block:

```telos
// Nested inner closure via parentheses:
groups.map |group| group.members.filter(|m| m.active)

// Or using a braced body:
groups.map |group| {
  group.members.filter |m| m.active
}
```

Ambiguous collection/block literals must be disambiguated according to the expression grammar rather than by treating braces as universally callable.

## Closure parameters

Closure parameter syntax is intentionally narrower than ordinary Method parameter syntax, but it supports both positional and fixed labeled lanes.

A Closure supports:

```text
fixed positional parameters
optional positional *rest
fixed labeled parameters
```

Examples:

```telos
|| { ... }
|x| { ... }
|x: Int, y: Int| { ... }
|head, *tail| { ... }
|doc: Document, debug flag: Bool| { ... }
|doc: Document, _ debug: Bool| { ... }
|doc: Document, debug _: Bool| { ... }
|head, *tail, _ debug: Bool| { ... }
```

The detailed labeled-parameter grammar and acceptance rules are authoritative in
[Closure Labeled Parameters](closure-labels.md).

### Positional parameters and `_`

Existing Closure positional syntax is unchanged:

```telos
|doc: Document| { ... }   // positional
|_| { ... }               // positional discard
|_: Document| { ... }     // typed positional discard
|*_| { ... }              // positional-rest discard
```

For positional Closure parameters, `_` remains a discard marker and creates no local binding. Multiple positional parameters may independently use `_` without a redeclaration conflict.

### Labeled parameters

A labeled Closure parameter uses two tokens:

```text
external-label local-name
external-label local-name: Type
```

For example:

```telos
|doc: Document, debug flag: Bool| {
  render(doc, debug: flag)
}
```

uses external label `debug` and local binding `flag`.

When external and local names should be identical, Closures use `_` in the external-label position:

```telos
|doc: Document, _ debug: Bool| {
  if debug { ... }
}
```

Here `_` means **derive the external label from the local binding**, so both external and local names are `debug`. This is equivalent to the verbose spelling:

```telos
|doc: Document, debug debug: Bool| { ... }
```

When the labeled value should be accepted but not bound locally, `_` appears in the local-binding position instead:

```telos
|doc: Document, debug _: Bool| { ... }
```

Thus `_` is directional in labeled Closure syntax: `_ name` infers the external label from `name`, while `label _` discards the local binding. `_ _: T` is invalid as a labeled pair because there is no identifier from which to infer the external label. The one-token `_: T` remains positional discard.

### Ordering and rest

Closure parameter lanes are ordered as:

```text
fixed positionals
optional positional *rest
fixed labels
```

Thus `*rest` is terminal within the positional lane, but fixed labeled parameters may follow it. Closures still do not support `**rest`, `***rest`, multiple positional rest captures, or fixed positional parameters after `*rest`.

Closure `*rest` follows the general `Tuple`-native rest rules in
[Arguments and Parameters](arguments.md):

```text
Closure *rest -> positional Tuple
```

The empty rest value is `()` (`Unit = Tuple<>`). Proper `Pack` (`Pack() != Unit`) is retired per TDR-0111.

### Acceptance

For fixed positional count `F`, ordered fixed labels `K`, incoming positional count `P`, and incoming ordered labels `L`:

```text
without *rest:  P == F and L == K
with *rest:     P >= F and L == K
```

The labeled lane is exact because Closures do not support labeled or complete rest capture.

- **CLO-POSITIONAL-UNCHANGED.** `name` and `name: T` remain positional in Closures.
- **CLO-LABEL-FORM.** Distinct labeled Closure bindings use `label local`.
- **CLO-LABEL-INFER-EXTERNAL.** In labeled Closure syntax, `_ name` derives the external label from `name`.
- **CLO-LABEL-DISCARD-LOCAL.** In labeled Closure syntax, `label _` preserves the label and discards locally.
- **CLO-LABEL-DOUBLE-UNDERSCORE-INVALID.** `_ _: T` cannot denote a labeled Closure parameter.
- **CLO-LABEL-SLOT-ORDER.** Fixed labels follow the complete positional lane.
- **CLO-LABELS-IN-TYPE.** Labels are part of the Closure callable contract.

## Lexical capture

A Closure captures the lexical bindings referenced by its body.

Captured immutable values remain available after the creating activation returns.

Captured mutable bindings retain shared binding-cell semantics: mutation through one lexical path is observed by other references to the same captured binding.

**Invariant — `CLO-CAPTURE-LEXICAL`**

> A Closure retains the lexical bindings required by its body, and mutable captured bindings preserve shared binding identity rather than being copied into independent value snapshots.

The exact storage strategy for captured bindings is implementation-private.

## Captured `self`

When a Closure is created in an execution context with a current `self`, the Closure captures that value when its body refers to `self`.

For example:

```telos
class Box {
  callback() {
    || { self }
  }
}
```

the returned Closure continues to yield the original `Box` receiver after `callback()` has returned.

Captured `self` is lexical Closure state, not an explicit Closure argument.

## `super` in a Closure

A Closure does not establish a new Method holder merely because it is callable.

Where Closure code contains a `super` send lexically nested within a Method context, the send retains the corresponding lexical Method super anchor.

Capturing a different runtime `self` does not rewrite that anchor.

This follows the execution-context model in [Execution Contexts](execution-contexts.md).

## Closure activation

A Closure is a complete `Function`.

Application transports the complete incoming argument shape through the common Function gateway.

The Closure then validates that shape against its positional-only parameter model and binds fixed/rest parameters.

A non-empty labeled lane is rejected.

After binding, the Closure executes in its captured lexical environment.

## Return

`return` inside a Closure is local to that Closure activation.

```telos
const f = || {
  return 10
}
```

calling `f()` returns `10`.

It does not return from the Method or Closure that created `f`.

**Invariant — `CLO-RETURN-LOCAL`**

> A Closure `return` exits only the current Closure activation and never implicitly unwinds an enclosing callable activation.

Bare:

```telos
return
```

returns `Unit`.

An empty Closure body also produces `Unit`.

A trailing `;` after a Closure block's final expression statement discards that expression's value and completes with `Unit` (unless it diverges with `Never`), following the same normal body completion rule as other blocks (`EXEC-RETURN-LOCAL` / [execution-contexts.md](execution-contexts.md)).

## Closure boundaries and control flow

A real Closure creates a new callable boundary.

Lexical control-flow operations inside the Closure cannot target loops or lexical control constructs in an outer callable activation.

For example, a `break` inside a Closure cannot break a loop executing in the creating Method.

The detailed loop semantics belong to the control-flow specification.

## Closure identity

Two Closure values created by separate evaluations of the same literal are not required to be the same runtime object merely because they share source code.

Their captured environments may differ.

Structural equality of Closures is not implied by identical code or parameter shape.

Any equality rule beyond ordinary object identity must be specified elsewhere.

## Invariants defined by this specification

**`CLO-CAPTURE-LEXICAL`**

> A Closure retains the lexical bindings required by its body, and mutable captured bindings preserve shared binding identity rather than being copied into independent value snapshots.

**`CLO-RETURN-LOCAL`**

> A Closure `return` exits only the current Closure activation and never implicitly unwinds an enclosing callable activation.

The parameter invariants `CLO-POSITIONAL-UNCHANGED`, `CLO-LABEL-FORM`, `CLO-LABEL-INFER-EXTERNAL`, `CLO-LABEL-DISCARD-LOCAL`, `CLO-LABEL-SAME-NAME`, `CLO-LABEL-DOUBLE-UNDERSCORE-INVALID`, `CLO-LABEL-SLOT-ORDER`, `CLO-LABELS-IN-TYPE`, and `CLO-LABEL-ACCEPTANCE` are defined by [Closure Labeled Parameters](closure-labels.md).
