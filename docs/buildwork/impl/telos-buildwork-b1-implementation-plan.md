# Telos Buildwork — B1 Implementation Plan

**Program:** Buildwork structural upgrade  
**Phase:** B1 — Error model cutover and compatibility bridge  
**Target branch:** `next`  
**Repository:** `telos-lang/telos`  
**Planning-time remote HEAD:** `c578b21e24ac1d19e81bfd741ac7f99decf219b0`  
**Implementation prerequisite:** B0 complete on `next`  
**Status:** Implementation plan  
**Primary downstream consumer:** B2 — class tower and core placement

---

# 1. Purpose

B1 changes the semantic meaning of an error in Telos.

The current repository models catchable errors as a nominal class hierarchy rooted at the native `Error` class. The Buildwork target instead defines an error as **any value whose type conforms to the nominal trait `Error`**. Error hierarchies become supertrait hierarchies, ordinary errors become structural `data` values, closed error families become `data` sums, and the runtime wraps a raise in a VM-owned `Raised` envelope rather than storing operational metadata in the error value itself.

B1 must establish that new model without destabilizing the entire runtime in one cut.

The central migration strategy is therefore:

```text
old semantic root:
    native class Error

        ↓ rename / quarantine

compatibility bridge:
    native class ErrorObject
    impl Error for ErrorObject

        + new canonical semantic root:

    trait Error
    type AnyError = any Error
```

`ErrorObject` is temporary compatibility machinery. It is **not** the new public definition of an error, and B1 does not require every legacy native/core error class to be converted to `data` before the phase may close.

B1 closes when the **trait model is authoritative**, throwing and catching are typed in terms of that model, legacy throwable classes participate only by explicit conformance, representative structural errors can travel through the complete raise/catch pipeline, and the remaining legacy runtime error inventory has an explicit disposition for later conversion.

---

# 2. Ratified target model

The Buildwork error proposal defines the canonical surface as:

```telos
/// Behavioral contract of every raisable value.
trait Error {
    /// One-line human-readable description.
    message -> String

    /// The error that led to this one.
    cause -> Option<AnyError> = None

    /// Raise this error.
    final native raise() -> Never
}

/// A value together with its reified type, where that type |= Error.
type AnyError = any Error

/// Error categories are expressed as supertraits.
trait NetworkError |= Error {}
```

An ordinary product error is therefore:

```telos
data ConfigError(message: String)

impl Error for ConfigError {}
```

A category is not a superclass:

```telos
trait ParseFailure |= Error {
    position -> TextPosition
}
```

A closed family is a sum:

```telos
data UnwrapError {
    EmptyOption(note: Option<String>)
    ErrResult(error: Any, note: Option<String>)
}

impl Error for UnwrapError {
    message -> String { ... }
}
```

The runtime raise envelope is non-structural:

```telos
native class Raised {
    native error -> AnyError
    native origin -> SourceLocation
    native traceback -> Traceback
    native help -> Option<String>
}
```

Operational metadata belongs to `Raised`, not to the error value.

---

# 3. Planning-time repository facts

The following facts were reverified against remote branch `next` at planning time.

## 3.1 Current `Error` is a native class

Current source:

```text
packages/universe/src/errors/error.telos
```

defines:

```telos
native class Error is Object {
    native message -> String
    native raise() -> Dynamic

    mut _message
    mut _kind
    mut _cause
    mut _displaced
    ...
}
```

and legacy subclasses including:

```telos
native class MessageNotUnderstood is Error {}
native class CannotYieldAcrossNativeFrame is Error {}
native class UseAfterCloseError is Error {}
class UnwrapError is Error {}
class TimeoutError is Error {}
```

This means the source surface, bootstrap runtime and Rust runtime all currently assume class-rooted error identity.

## 3.2 `Result` still uses the `Error` variant name

Current:

```telos
native data Result<T, E> {
    Ok(_ value: T)
    Error(_ error: E)
}
```

The Buildwork target is:

```telos
data Result<T, E> {
    Ok(_ value: T)
    Err(_ error: E)
}
```

The variant rename must happen early because retaining `Result::Error` after `Error` becomes a trait creates unnecessary semantic and human ambiguity.

## 3.3 Semantic `throw` checking is currently incomplete

Current semantic checking performs:

```rust
Statement::Throw { expr, .. } => {
    analyze_expression(ctx, expr, &ExpectedType::None);
    ctx.record_throw_exit_and_terminate();
    StatementControl::Throw
}
```

It does **not** prove that the operand conforms to `Error`.

## 3.4 Compiler lowering currently compensates with a syntactic heuristic

Compiler lowering rejects only obviously non-error literals through `is_non_error_literal`, then lowers:

```telos
throw e
```

as an ordinary:

```telos
e.raise()
```

send.

Therefore today:

```telos
throw someVariable
```

may pass semantic checking regardless of the variable's known type and fail only later through runtime dispatch.

B1 must remove this semantic/compiler split.

## 3.5 Runtime bootstrap is coupled to the class hierarchy

`telos-core/src/universe/core_classes.rs` and related native metadata create and validate a primordial `Error` class under `Object`, and multiple Rust construction paths refer to the canonical error class.

This is why B1 needs the `ErrorObject` bridge rather than deleting the class immediately.

---

# 4. B1 architectural boundary

B1 is a **semantic authority cutover with a runtime compatibility bridge**.

It is not yet the exhaustive conversion of every existing error construction site to a new structural `data` type.

The authoritative rule after B1 is:

```text
raisable(value)
    ⇔
exact type of value conforms to Error
```

not:

```text
raisable(value)
    ⇔
value is an instance of Error or a subclass of Error
```

Legacy class instances remain raisable only because their class receives explicit trait conformance during migration.

This distinction is critical because Telos trait conformance is not inherited through nominal class inheritance.

---

# 5. Preconditions from B0

B1 must not start until the B0 branch has working implementations of:

```telos
final native ...
trait Child |= Parent
type X = any Trait
impl A + B for T
```

Specifically B1 requires:

- independent `intrinsic`/`native`/`final` modifier representation;
- ordinary final-member enforcement;
- supertraits;
- dispatchable existentials `any Tr`;
- combined conformance blocks;
- the B0 canonical naming migration;
- source Universe and freshly generated artifact gates passing.

B1 must begin by rerunning the B0 acceptance fixtures on the actual starting revision.

If any prerequisite is only syntactically present but semantically incomplete, fix B0 rather than embedding a second implementation inside B1.

---

# 6. B1 exit definition

B1 is complete only when all of the following are true:

1. the public/canonical `Error` name denotes a **trait**, not a class;
2. `type AnyError = any Error` is operational;
3. `Result<T,E>` uses `Err`, not `Error`;
4. the old native class has been renamed to `ErrorObject`;
5. every still-live legacy throwable class has **explicit** `Error` conformance;
6. `throw e` statically requires evidence that `e` conforms to `Error`;
7. the compiler no longer relies on `is_non_error_literal` as the language's error-type checker;
8. `Error.raise()` has return type `Never` and executes through a canonical native raise path;
9. a structural `data` error can be raised, wrapped, unwound, caught and inspected;
10. grouping error traits work through supertrait conformance;
11. catch-all error handling binds an `AnyError`;
12. the runtime uses a raise envelope conceptually separate from the structural error value;
13. fatal VM failures remain outside the Error model;
14. every remaining `RuntimeError` variant has a recorded target disposition;
15. canonical Universe source bootstrap, fresh artifact generation and source-denied artifact bootstrap all pass.

B1 does **not** require deletion of `ErrorObject`.

---

# 7. Implementation sequence

Recommended sequence:

```text
B1.0  Baseline + spec adoption + migration census
  │
  ├── B1.1  Result::Error → Result::Err
  │
  ├── B1.2  Error class → ErrorObject compatibility bridge
  │
  ├── B1.3  Canonical Error trait + AnyError + native raise kernel
  │
  ├── B1.4  Semantic throw cutover
  │
  ├── B1.5  Raised envelope + catch/membership cutover
  │
  ├── B1.6  Representative structural error migration
  │
  ├── B1.7  RuntimeError disposition and bridge cleanup
  │
  └── B1.8  Universe/artifact/tooling certification
        │
        ▼
       B2
```

The order matters.

Do not introduce the `Error` trait while the primordial class still owns the same canonical name. Rename/quarantine the class first.

Do not migrate large families of errors to `data` until arbitrary trait-conforming values have passed the full raise/catch pipeline.

---

# 8. B1.0 — baseline, specification adoption and migration census

## Objective

Freeze the exact B1 starting point and convert the ratified proposal into narrowly adopted current-spec rules.

## 8.1 Baseline record

Record:

```text
branch: next
starting revision: <actual B0-complete SHA>
B0 completion revision: <SHA>
Universe artifact provenance: <revision/schema/fingerprint>
```

The planning-time SHA `c578b21e...` is evidence for current architecture, not the expected implementation start once B0 lands.

## 8.2 Adopt the owning current specifications

Amend the current specifications governing:

- errors and raise semantics;
- `throw`;
- catch/`Block#on`;
- trait/supertrait membership used by catches;
- Result variant spelling;
- Never-returning raise;
- runtime error envelope;
- fatal VM failures;
- Dynamic boundary failures where affected.

Do not adopt all future core-error conversions merely because `core-errors.md` lists them.

B1 owns the semantic root and representative conversion. Exhaustive conversion can continue after the root is stable.

## 8.3 Create an exhaustive error census

Inventory:

### Universe declarations

- every class inheriting current `Error`;
- every source constructor of those classes;
- every catch site naming those classes;
- every source reference to `Result::Error`;
- every `.raise()` call;
- every `throw`.

### Rust runtime

- `CoreClasses.error_class`;
- `UniverseKey::Error` or equivalent;
- native metadata relation for Error;
- all direct allocation/construction of Error instances;
- all RuntimeError → Telos Error conversion paths;
- exception unwind payload representation;
- handler matching code;
- primitive registration for `raise`;
- MessageNotUnderstood construction;
- VM APIs returning or synthesizing errors.

### Artifacts/tooling

- Error declaration identity persisted in artifacts;
- class-table indices/keys;
- prelude exports;
- source index;
- runtime/native surface fingerprints;
- diagnostics naming Error.

Classify every usage as:

```text
semantic Error trait
legacy ErrorObject bridge
specific structural error target
fatal VM-only failure
obsolete after typed semantics
```

## Exit gate

There is a committed or reviewable migration ledger with zero unclassified canonical Error dependencies.

---

# 9. B1.1 — `Result::Error` → `Result::Err`

This cut should happen before the canonical `Error` trait takes the name.

## 9.1 Source migration

Change:

```telos
native data Result<T, E> {
    Ok(_ value: T)
    Error(_ error: E)
}
```

to:

```telos
native data Result<T, E> {
    Ok(_ value: T)
    Err(_ error: E)
}
```

Update every occurrence:

```text
Result::Error(...)
Error(...) patterns in Result matches
variant selector metadata
documentation
examples
tests
package source
compiler special cases
reflection metadata
CoreDeclarationIds or equivalent
```

## 9.2 Do not preserve a permanent alias variant

`Result::Error` should not survive as a second variant identity.

If a temporary source compatibility alias is absolutely required by migration tooling, it must lower to the same `Err` identity and be explicitly scheduled for deletion before B1 closes.

Preferred policy: hard repository-wide source cut.

## 9.3 Result semantics

B1 should align the core APIs with the ratified model where those APIs already exist.

General extraction remains valid for unconstrained `E`:

```telos
unwrap() -> T
expect(note: String) -> T
```

and raises a structured `UnwrapError::ErrResult`.

Direct propagation requires:

```telos
where E |= Error
```

for operations such as:

```telos
get() -> T
```

Do not constrain `Result<T,E>` itself to `E |= Error`.

## 9.4 Required gates

- no active `Result::Error` identity remains;
- generic Result API tests pass;
- pattern matching and construction use `Err`;
- artifact/reflection variant identity is canonical `Err`.

---

# 10. B1.2 — rename the old class to `ErrorObject`

## Objective

Free the canonical name `Error` for the trait while preserving current runtime machinery long enough to migrate safely.

## 10.1 Source rename

Current:

```telos
native class Error is Object { ... }
```

becomes an explicitly transitional class:

```telos
native class ErrorObject is Object {
    ...
}
```

Legacy classes temporarily become:

```telos
native class MessageNotUnderstood is ErrorObject {}
native class CannotYieldAcrossNativeFrame is ErrorObject {}
native class UseAfterCloseError is ErrorObject {}
class UnwrapError is ErrorObject {}
class TimeoutError is ErrorObject {}
```

These declarations are bridge-state only.

## 10.2 Rename internal Rust identities too

Do not leave misleading field names such as:

```rust
error_class
```

pointing to a class named `ErrorObject` unless there is a compelling compatibility reason.

Prefer:

```rust
error_object_class
```

and equivalent canonical metadata names.

Audit at least:

```text
telos-core/src/universe/core_classes.rs
telos-core/src/universe/invariants.rs
telos-native-meta/src/universe.rs
telos-core/src/primitive/
telos-core/src/vm/
telos-core/src/error.rs
telos-core/src/compiler/
artifact/bootstrap code
```

## 10.3 Canonical metadata

Rename the class key consistently:

```text
UniverseKey::Error
    →
UniverseKey::ErrorObject
```

if such a key is present.

Do not leave one subsystem resolving `Error` as the class while semantic lookup resolves it as the trait.

## 10.4 Bridge visibility

`ErrorObject` should be treated as compatibility infrastructure.

Unless a current migration requirement mandates public source compatibility, do not make it the recommended public error base class.

New code in B1 must use `data + impl Error`.

## 10.5 Invariant updates

Rewrite bootstrap invariants from:

```text
Error.superclass == Object
```

to:

```text
ErrorObject.superclass == Object
```

and keep all field-layout invariants needed by legacy native constructors.

This is temporary compatibility, not target architecture.

## Exit gate

The name `Error` is unoccupied by a class at every semantic/native/bootstrap identity layer.

---

# 11. B1.3 — canonical `Error` trait, `AnyError`, and native raise kernel

This is the pivotal B1 step.

## 11.1 Add the trait

Canonical source:

```telos
trait Error {
    message -> String

    cause -> Option<AnyError> = None

    final native raise() -> Never
}

type AnyError = any Error
```

If source declaration-order machinery cannot resolve the alias from the provided member during the initial implementation, fix declaration collection/forward resolution rather than weakening the public model.

A temporary implementation may spell the internal member as:

```telos
cause -> Option<any Error>
```

only if `AnyError` is proven to canonicalize to precisely the same existential and the final source form is restored before B1 exit.

## 11.2 Hard preflight: native provided trait member

Before migrating error types, prove the runtime/compiler supports this exact combination:

```text
provided trait member
+
native implementation
+
final
+
Never result
+
dispatch through a concrete conformer
+
dispatch through any Error
```

This is a **B1 blocker**.

The current baseline has class-oriented native primitives and incomplete/transitioning trait-default lowering. Do not assume the combination works because the parser accepts it.

Required acceptance fixture:

```telos
data ProbeError(message: String)
impl Error for ProbeError {}

fn probe(e: ProbeError) -> Never {
    e.raise()
}
```

and:

```telos
fn probeExistential(e: AnyError) -> Never {
    e.raise()
}
```

Both must enter the same canonical native raising kernel.

## 11.3 Minimal implementation rule

If native provided trait members are not yet executable, implement only the general mechanism necessary to make a trait-owned provided native member dispatchable.

Do not build future route sets or DispatchWorld machinery in B1.

The semantic owner must remain the trait member.

Avoid a workaround where every conformer gets a synthetic source-visible `raise()` method; that destroys the intended final-trait-member authority and creates migration debt.

## 11.4 `Never`

`raise()` returns `Never`.

This must be visible to:

- flow analysis;
- branch convergence;
- return checking;
- unreachable-code analysis where applicable;
- type inference;
- callable signature reflection available at this stage.

No Dynamic result.

## 11.5 Bridge conformance

Add explicit:

```telos
impl Error for ErrorObject {
    ...
}
```

or the equivalent canonical native/Universe conformance.

Because conformance is non-inherited, this does **not** make subclasses conform automatically.

Every still-live legacy subclass must receive explicit conformance:

```telos
impl Error for MessageNotUnderstood { ... }
impl Error for CannotYieldAcrossNativeFrame { ... }
...
```

If a subclass obtains `message` behavior nominally from ErrorObject, the conformance checker must still prove the Error contract for that exact type under the language's normal member satisfaction rules.

Do not introduce inherited conformance as a convenience for migration.

## 11.6 Component satisfaction

Implement/verify the ratified error rule:

```telos
data ConfigError(message: String)
impl Error for ConfigError {}
```

The generated component getter satisfies:

```telos
message -> String
```

when the selector and type match exactly.

A conflicting component:

```telos
data BadError(message: Symbol)
impl Error for BadError {}
```

must fail as a contract clash, not silently use some other member.

This should use the general trait-requirement satisfaction model rather than an Error-only special case.

## Exit gate

The `Error` trait and `AnyError` are canonical and both structural and bridge-class conformers can invoke the same `raise()` kernel.

---

# 12. B1.4 — make `throw` semantically typed

## Objective

Replace syntactic/compiler heuristics with real trait evidence.

## 12.1 Required rule

For:

```telos
throw e
```

the semantic checker must establish:

```text
type(e) |= Error
```

or an explicitly specified Dynamic-boundary obligation.

For statically known non-errors:

```telos
let n: Int = 1
throw n
```

emit a compile-time type/conformance diagnostic.

This must be true even though `n` is not a literal.

## 12.2 Semantic checker

Replace the current:

```rust
analyze_expression(ctx, expr, &ExpectedType::None);
```

only behavior with a relation/conformance proof against canonical `Error`.

Record evidence in the checked semantic product so the compiler does not re-infer throw legality syntactically.

The existing terminal-flow behavior remains:

```text
throw terminates normal control flow
```

but the result derives naturally from the `Never` result of `raise()`.

## 12.3 Dynamic rule

Do not silently bless Dynamic as Error.

If the adopted Dynamic semantics allow:

```telos
throw dynamicValue
```

the checker must record a runtime boundary obligation that validates Error conformance before raising.

Failure should produce the canonical typed boundary failure, not a missing-method accident.

If current adopted B1 specs do not allow Dynamic throw, reject it.

The implementation must follow one explicit rule.

## 12.4 Compiler lowering

Keep the elegant existing surface lowering:

```telos
throw e
```

→

```telos
e.raise()
```

provided semantic checking has already established/recorded the required authority.

Remove `is_non_error_literal` from language semantics.

The compiler should not maintain an independent approximation of Error membership.

## 12.5 Error diagnostics

Replace `ThrowNonError` literal-specific wording with semantic diagnostics such as:

```text
cannot throw value of type Int: Int does not conform to Error
```

or the project's canonical conformance diagnostic.

## Required tests

```telos
throw ConfigError("x")      // valid
throw errorObject           // valid via explicit bridge conformance
throw 1                     // compile error
throw someIntVariable       // compile error
throw nonErrorData          // compile error
```

Plus generic:

```telos
fn fail<E>(_ e: E) -> Never
where E |= Error
{
    throw e
}
```

and existential:

```telos
fn fail(_ e: AnyError) -> Never {
    throw e
}
```

## Exit gate

There is one authoritative rule for throw legality: trait conformance.

---

# 13. B1.5 — `Raised` envelope and catch/membership cutover

## 13.1 Separate error value from raise metadata

Old Error objects currently carry:

```text
_message
_kind
_cause
_displaced
```

The target model removes operational metadata from the structural value.

B1 must introduce or normalize a VM-owned envelope equivalent to:

```telos
native class Raised {
    native error -> AnyError
    native origin -> SourceLocation
    native traceback -> Traceback
    native help -> Option<String>
}
```

The exact internal Rust representation may be optimized, but the semantics must distinguish:

```text
error value identity/equality
```

from:

```text
a particular act of raising that value
```

## 13.2 Envelope invariants

Two raises of the same structural error value may have different:

- origin;
- traceback;
- help;
- displaced/runtime context.

These differences must not affect structural equality of the error value.

## 13.3 `cause`

Cause is structural application-level data:

```telos
cause -> Option<AnyError>
```

and therefore belongs to the Error contract.

Origin/traceback/help do not.

Legacy bridge objects may keep old slots temporarily, but new structural errors must not store envelope metadata.

## 13.4 Catch-all

A catch-all Error handler binds:

```telos
AnyError
```

not `ErrorObject`.

Existing catch syntax should retain its surface shape where possible.

## 13.5 Concrete type matching

Catching a concrete structural error:

```telos
on(ParseError) { e -> ... }
```

must use the runtime membership/type-test kernel rather than class-subclass assumptions.

## 13.6 Trait-group matching

Catching:

```telos
on(ParseFailure) { e -> ... }
```

must test runtime conformance to the trait.

The bound type is conceptually:

```telos
any ParseFailure
```

and:

```text
any ParseFailure <: any Error
```

follows from supertrait elaboration.

## 13.7 Exact variant matching

A handler for:

```telos
on(IndexingError::Key(_)) { ... }
```

must match the exact variant/case according to the existing type-membership kernel.

Do not invent a separate Error-specific pattern engine.

## 13.8 Handler order

Preserve the language's existing handler-order semantics.

B1 changes membership authority, not control-flow ordering.

## 13.9 Bridge-class catch behavior

During B1, legacy `ErrorObject` descendants may still be caught by their nominal type **and** by Error/group traits where explicit conformance exists.

Do not infer trait matches solely from their ErrorObject superclass.

## Exit gate

One catch mechanism handles:

```text
structural error product
structural error sum variant
grouping error trait
legacy ErrorObject bridge instance
catch-all AnyError
```

through canonical membership/conformance rules.

---

# 14. B1.6 — representative structural error migration

Do not convert every error family immediately.

B1 needs a deliberately chosen migration wave proving all major shapes.

## 14.1 Required representative set

Migrate at least:

1. one simple product error;
2. one grouping-trait error;
3. one closed sum/family error;
4. preferably `UnwrapError`, because Result semantics directly exercise it.

A good target set is:

```text
ParseError / ParseFailure
UnwrapError
one straightforward leaf such as Timeout → Timeout or another low-coupling error
```

Avoid making `MessageNotUnderstood` the first structural migration.

It is deeply coupled to dispatch terminal-miss behavior and is a poor proof-of-concept target.

## 14.2 Product example

```telos
data ParseError(
    position: TextPosition,
    reason: String,
)

impl Error + ParseFailure for ParseError {
    message -> String {
        "\(position.line):\(position.column): \(reason)"
    }
}
```

This validates:

- combined conformance;
- grouping supertrait;
- structural fields;
- derived/provided message;
- trait catch.

## 14.3 Sum example

```telos
data UnwrapError {
    EmptyOption(note: Option<String>)
    ErrResult(error: Any, note: Option<String>)
}

impl Error for UnwrapError {
    message -> String { ... }

    cause -> Option<AnyError> {
        ...
    }
}
```

This validates:

- sum value as Error;
- exact variant handlers;
- `Any` payload;
- conditional cause;
- Error existential.

## 14.4 Error component rules

Verify:

**ERR-COMPONENT-SATISFIES**

```telos
data ConfigError(message: String)
impl Error for ConfigError {}
```

**ERR-COMPONENT-CLASH**

```telos
data Wrong(message: Symbol)
impl Error for Wrong {}
```

must fail.

## 14.5 Structural equality

New Error values remain ordinary `data`.

Raising them must not change their equality.

No hidden traceback/origin field may enter structural components.

## Exit gate

At least one product and one sum Error have passed:

```text
construction
→ conformance
→ raise
→ envelope
→ unwind
→ concrete catch
→ trait catch
→ catch-all
→ inspection
```

---

# 15. B1.7 — RuntimeError disposition and bridge cleanup

B1 must not blindly convert every host/runtime failure into a catchable Error.

## 15.1 Required classification

Every current Rust `RuntimeError` variant must be assigned one of:

```text
A. catchable structured Error target
B. temporary ErrorObject bridge
C. typed-away / Dynamic-boundary surface error
D. compile/link/tooling diagnostic
E. fatal VM invariant
```

The ratified `core-errors.md` provides the target mapping.

B1 should record that mapping in implementation documentation and implement enough of it to prove the new raise architecture.

## 15.2 Critical classifications

### Raise

Current RuntimeError raise/unwind path becomes the `Raised` envelope path.

### Fatal

Examples that must remain outside ordinary Error handling:

```text
Internal
invalid registered variant id/slot
unrecoverable host/global OOM
stale executable invariant failures where no surface recovery exists
```

They must not allocate `Raised`.

### Typed-away

Failures impossible in valid typed code should not retain bespoke public runtime error classes merely because the old VM had a variant.

Dynamic/reflective paths should map to canonical surface errors such as:

```text
TypeError
ArgumentError
MessageNotUnderstood
```

as specified.

## 15.3 Managed memory versus host OOM

Preserve the ratified distinction:

```text
managed runtime allocation budget failure
    → ResourceExhausted::Memory

unrecoverable host/global allocator failure
    → fatal path
```

Do not attempt to allocate a rich Error/envelope after the host allocator has failed catastrophically.

## 15.4 Remaining legacy classes

For every class still under `ErrorObject` at B1 close, record:

```text
current constructors
explicit Error conformance
target structural replacement
owning future migration task
```

There must be no anonymous “we'll migrate this later” group.

## Exit gate

The runtime error inventory is exhaustive and the bridge has a finite deletion plan.

---

# 16. `MessageNotUnderstood` policy in B1

`MessageNotUnderstood` is special.

The final Buildwork target is structural:

```telos
data MessageNotUnderstood(
    receiver: Any,
    sent: AnyMessage,
)

impl Error for MessageNotUnderstood {
    message -> String { ... }
}
```

However B1 should not make this the first data conversion.

Recommended B1 policy:

1. rename its superclass to `ErrorObject`;
2. give it explicit `Error` conformance;
3. retain current terminal-dispatch construction path initially;
4. prove trait-based raise/catch architecture elsewhere;
5. migrate MNU structurally only if the terminal dispatch path is sufficiently isolated and the change remains bounded;
6. otherwise record it as a post-B1 structural migration item.

This keeps B1 from accidentally expanding into B6/B7 typed dispatch work.

The semantic rule already holds after B1:

```text
MessageNotUnderstood is catchable because it conforms to Error,
not because it subclasses ErrorObject.
```

---

# 17. `ErrorObject` compatibility rules

During B1 the bridge must obey strict rules.

## 17.1 It is not a semantic root

Never define:

```text
T is error ⇔ T <: ErrorObject
```

after the trait cutover.

## 17.2 Conformance is explicit

Each bridge class must have its own `Error` evidence.

Do not special-case subclasses of ErrorObject as automatically conforming.

## 17.3 No new code should subclass it

Add documentation and, if appropriate, a compiler/Universe restriction preventing new user error definitions from choosing `ErrorObject` as a base.

If making it inaccessible would break existing bootstrap code, keep it accessible only as long as required and mark it deprecated/internal.

## 17.4 No new runtime features should depend on it

Any new B1 runtime API should traffic in:

```text
AnyError
Error conformance
Raised
```

not `ErrorObject`.

## 17.5 Removal criterion

`ErrorObject` can be deleted only after:

- all direct constructors are gone;
- all subclasses are structurally migrated or deleted;
- no native primitive expects its field layout;
- no bootstrap invariant references it;
- no artifact identity references it;
- no catch path relies on nominal subclassing.

Deletion is **not** a B1 exit requirement.

---

# 18. `raise()` kernel design

The native raise operation needs one canonical implementation.

## 18.1 Logical signature

```telos
Error.raise(self) -> Never
```

where `self` is any exact value carrying Error evidence.

## 18.2 Runtime inputs

The kernel receives enough information to preserve:

```text
exact value
exact/reified type
Error evidence/conformance
current source location/frame
traceback context
optional help/displacement metadata
```

## 18.3 Runtime action

Conceptually:

```text
pack self as AnyError
construct/record Raised envelope
start unwind
never return normally
```

The implementation may lazily materialize expensive traceback/rendering data.

## 18.4 No class allocation assumption

The kernel must not assume:

```text
self is InstanceObject
self.class <= ErrorObject
self has _message/_cause fields
```

because structural errors may be:

- product data;
- sum variants;
- other future Value-stratum types conforming to Error.

## 18.5 Native exception channel

Prefer one VM-level unwind representation carrying the raised value/envelope.

Do not translate a structural Error into a synthetic ErrorObject simply to reuse old unwinding.

That would preserve the old ontology underneath the new surface and make exact error identity/reflection incorrect.

---

# 19. Semantic checking requirements

## 19.1 Error conformance is ordinary trait conformance

No bespoke `is_error_type()` predicate should become semantic authority if it merely checks declaration names or class ancestry.

A convenience helper may exist only if it delegates to canonical trait conformance.

## 19.2 Generic constraints

Valid:

```telos
fn raiseIt<E>(_ error: E) -> Never
where E |= Error
{
    error.raise()
}
```

## 19.3 Existentials

Valid:

```telos
fn reroute(_ error: AnyError) -> Never {
    error.raise()
}
```

## 19.4 Supertrait groups

If:

```telos
trait ParseFailure |= Error {}
```

then:

```text
T |= ParseFailure
⇒
T |= Error
```

and:

```text
any ParseFailure <: any Error
```

must be reflected consistently in throw/catch checking.

## 19.5 Result

`Result<T,E>` stays unconstrained.

Only APIs that raise `E` require:

```text
E |= Error
```

---

# 20. Runtime membership and catch typing

B1 should use the same membership authority as the rest of the type system.

## 20.1 Concrete error type

```telos
on(ParseError)
```

tests the concrete type.

## 20.2 Exact variant

```telos
on(UnwrapError::EmptyOption(_))
```

tests exact variant membership.

## 20.3 Trait group

```telos
on(ParseFailure)
```

tests runtime conformance.

## 20.4 Catch all

Catch-all error handler binds `AnyError`.

## 20.5 Handler variable type

The static type should follow the matched domain:

```text
on(ParseError)      → ParseError
on(ParseFailure)    → any ParseFailure
catch-all Error     → AnyError
```

The optional envelope binding receives `Raised`.

---

# 21. Diagnostics

Required B1 diagnostics include:

## Static throw

```text
cannot throw Int: Int does not conform to Error
```

## Missing Error requirements

```text
ConfigError does not satisfy Error.message -> String
```

## Component clash

```text
component `message` has type Symbol but Error requires String
```

## Invalid grouping trait

If the hierarchy declaration is invalid, use the ordinary supertrait diagnostic rather than an Error-specific parser rule.

## Dynamic boundary

If Dynamic throw/catch membership is allowed, failed runtime validation must report the canonical boundary/type failure rather than `doesNotUnderstand("raise")`.

## Legacy bridge

Do not expose internal wording such as “not a subclass of ErrorObject” as the raisability error after B1.

---

# 22. File-level implementation workset

This is a required census area, not a promise that every file changes.

## 22.1 Universe source

```text
packages/universe/src/errors/error.telos
packages/universe/src/result.telos
packages/universe/src/...
```

Work:

- Result `Err`;
- ErrorObject bridge;
- Error trait;
- AnyError;
- grouping traits;
- representative structural errors;
- bridge conformances.

## 22.2 Semantic checker/type system

```text
telos-semantic/src/checker/statement.rs
telos-semantic/src/checker/
telos-semantic/src/traits.rs
telos-semantic/src/types/
telos-semantic/src/typing_builtins.rs
telos-semantic/src/source_index/
telos-semantic/src/db/
```

Work:

- canonical Error trait identity;
- throw conformance proof;
- Never flow;
- catch binding types;
- existential/supertrait interactions;
- diagnostics.

## 22.3 Compiler

```text
telos-core/src/compiler/lib/mod.rs
telos-core/src/compiler/lib/error.rs
telos-core/src/modules/semantic_lowering.rs
```

Work:

- remove literal-only throw authority;
- consume semantic proof;
- preserve `throw → raise()` lowering;
- catch lowering membership changes;
- Result variant identity if compiler-known.

## 22.4 Runtime / VM

```text
telos-core/src/error.rs
telos-core/src/vm/
telos-core/src/primitive/
telos-core/src/universe/core_classes.rs
telos-core/src/universe/invariants.rs
```

Work:

- ErrorObject rename;
- native raise kernel;
- arbitrary Value error payload;
- Raised envelope;
- unwind/catch;
- fatal/catchable split;
- transitional legacy constructors.

## 22.5 Native metadata

```text
telos-native-meta/src/universe.rs
telos-native-surface/
```

Work:

- ErrorObject class identity;
- Error trait/native member identity;
- native raise registration;
- Result Err variant if represented.

## 22.6 Artifact/bootstrap

Audit:

```text
Universe declaration keys
class keys
trait identities
variant identities
native-surface fingerprints
semantic artifact type/conformance products
runtime executable metadata
```

A stale artifact that encodes the old Error class as semantic root must not silently bootstrap as if compatible.

---

# 23. Artifact migration policy

B1 changes canonical semantic identities:

```text
Error: class → trait
old class Error → ErrorObject
Result::Error → Result::Err
```

This is artifact-significant even if the byte encoding of an individual table remains unchanged.

At minimum, artifact compatibility must guarantee that an artifact cannot pair:

```text
new compiler semantics
+
old Error class identity
```

without rejection.

If existing schema versioning/fingerprints already detect these identity changes, document that proof.

Otherwise bump the appropriate semantic/native/Universe artifact schema.

Fresh-artifact validation is mandatory.

---

# 24. Recommended test matrix

## 24.1 Result

| Test | Expected |
|---|---|
| `Result::Err(x)` | valid |
| match `Result::Err(e)` | valid |
| `Result::Error(x)` | rejected after hard cut |
| generic `Result<T,E>` with non-Error `E` | valid |
| `get()` with `E |= Error` | valid |
| `get()` without Error evidence | rejected |

## 24.2 Error conformance

| Shape | Expected |
|---|---|
| product with `message: String` | can satisfy Error |
| product with `message: Symbol` | clash |
| explicit message method | valid |
| omitted cause | default `None` |
| grouping supertrait | inherits Error requirement |
| legacy ErrorObject descendant without explicit conformance | not Error |

## 24.3 Throw

| Operand | Expected |
|---|---|
| structural Error product | valid |
| structural Error sum | valid |
| AnyError | valid |
| generic `E where E |= Error` | valid |
| ErrorObject bridge conformer | valid |
| Int literal | compile error |
| Int variable | compile error |
| arbitrary non-Error data | compile error |

## 24.4 Catch

| Handler | Expected |
|---|---|
| concrete product | catches exact/member domain |
| sum root | catches variants per membership rules |
| exact sum variant | catches exact variant |
| grouping trait | catches all conformers |
| Error catch-all | binds AnyError |
| legacy bridge concrete type | still works during migration |
| unrelated trait | does not match |

## 24.5 Envelope

Verify:

- error value preserved exactly;
- origin captured;
- traceback captured or lazily available;
- help optional;
- equality of error value unaffected by two different raises;
- cause remains structural;
- fatal errors create no Raised.

## 24.6 Flow

```telos
fn f(e: AnyError) -> Int {
    e.raise()
}
```

is valid because `raise()` is `Never`.

Likewise:

```telos
fn f(e: AnyError) -> Int {
    throw e
}
```

is valid.

---

# 25. Source/bootstrap/artifact gates

B1 must run all three canonical gates.

## Gate G1 — Universe from source

Bypass committed Universe artifact.

Prove the compiler can bootstrap:

```text
Error trait
AnyError
ErrorObject bridge
explicit bridge conformances
Result::Err
representative data errors
```

from source.

## Gate G2 — fresh artifact generation

Generate a new Universe artifact from that source.

Record:

```text
source revision
artifact schema/fingerprint
native surface version
```

## Gate G3 — source-denied bootstrap

Boot exclusively from the new artifact with Universe source unavailable/disabled.

This proves:

- trait identity serialized;
- ErrorObject identity serialized separately;
- Result Err identity serialized;
- conformances serialized;
- existential Error representation survives artifact loading;
- native raise binding survives artifact loading.

B1 cannot pass with only G1 or only normal artifact-backed `VM::new()`.

---

# 26. Suggested implementation commits

Recommended review/bisect structure:

```text
1. buildwork/b1: adopt trait-rooted error semantics
2. buildwork/b1: rename Result failure variant to Err
3. buildwork/b1: quarantine native Error class as ErrorObject
4. buildwork/b1: introduce Error trait and AnyError
5. buildwork/b1: enable native final Error.raise and Never flow
6. buildwork/b1: type-check throw by Error conformance
7. buildwork/b1: introduce Raised envelope and trait-based catch matching
8. buildwork/b1: migrate representative structural error families
9. buildwork/b1: classify RuntimeError inventory and close bridge ledger
10. buildwork/b1: regenerate Universe artifact and certify B1
```

If the repository convention prefers spec+implementation in the same commit, pair the narrow spec adoption with its implementation slice.

Do not land one giant error migration commit.

---

# 27. Risk register

| Risk | Severity | Mitigation |
|---|---:|---|
| canonical Error trait added while old Error class still owns identity | Critical | rename/quarantine class first |
| trait conformance accidentally inherited by ErrorObject subclasses | Critical | explicit conformance tests; no migration special case |
| native provided trait member unsupported | Critical | B1.3 preflight gate before broad migration |
| raise kernel assumes InstanceObject/class Error | Critical | accept arbitrary Value + Error evidence |
| structural error converted to ErrorObject before unwind | Critical | envelope carries exact original Error value |
| compiler literal heuristic remains semantic authority | High | move check into semantic conformance; delete heuristic |
| catch continues matching Error subclasses | Critical | membership/conformance kernel is authority |
| traceback/origin stored in data components | High | VM-owned Raised envelope |
| B1 attempts full core-error conversion | High | representative migration only; ledger remaining work |
| MessageNotUnderstood drags in dispatch redesign | High | keep bridge representation until bounded migration |
| old artifact pairs class Error with new trait semantics | Critical | schema/fingerprint rejection + fresh artifact gates |
| Result `Error` alias survives indefinitely | Medium | hard cut to `Err` |
| Dynamic throw degrades to dNU | High | explicit Dynamic boundary rule |
| host OOM tries to allocate Error/envelope | Critical | fatal path remains outside Error |
| ErrorObject becomes permanent new public API | High | compatibility-only rules and removal criteria |

---

# 28. Stop / escalation conditions

Stop and resolve architecture rather than improvising if:

1. B0's `any Trait` cannot carry the evidence necessary for `AnyError`;
2. a native provided trait member cannot execute without introducing a full future dispatch architecture;
3. `Never` cannot flow through native trait members correctly;
4. catch matching is hard-wired to class ancestry with no reusable membership kernel;
5. runtime unwind payload can store only Error-class instances rather than arbitrary Values;
6. artifact loading cannot distinguish old `Error`-class identity from new `Error`-trait identity;
7. structural Error values require hidden runtime fields that would contaminate data equality;
8. Dynamic throw semantics are unspecified;
9. MessageNotUnderstood migration requires typed-dispatch/DispatchWorld implementation;
10. a remaining RuntimeError has no defensible classification as catchable, typed-away, tooling, bridge or fatal.

---

# 29. B1 completion checklist

## Normative

- [ ] Error-as-trait adopted in current specs
- [ ] Error grouping through supertraits adopted
- [ ] `AnyError = any Error` adopted
- [ ] `raise() -> Never` adopted
- [ ] Raised envelope adopted
- [ ] Result `Err` adopted
- [ ] fatal-not-Error rule adopted
- [ ] Dynamic throw behavior explicitly ruled

## Result

- [ ] `Result::Err` canonical
- [ ] `Result::Error` removed
- [ ] generic `Result<T,E>` remains unconstrained
- [ ] direct propagation APIs use `E |= Error`

## Bridge

- [ ] native class renamed `ErrorObject`
- [ ] Rust/native metadata names updated
- [ ] bootstrap invariants updated
- [ ] ErrorObject is compatibility-only
- [ ] every remaining subclass has explicit Error conformance
- [ ] no semantic Error test uses ErrorObject ancestry

## Error trait

- [ ] `message -> String`
- [ ] `cause -> Option<AnyError> = None`
- [ ] `final native raise() -> Never`
- [ ] AnyError operational
- [ ] native provided trait member dispatch works
- [ ] component getter can satisfy message
- [ ] component clash diagnosed

## Throw

- [ ] semantic checker proves Error conformance
- [ ] Int variable rejected, not only literals
- [ ] generic Error accepted
- [ ] AnyError accepted
- [ ] Dynamic rule implemented
- [ ] compiler heuristic removed
- [ ] lowering remains canonical `.raise()`

## Runtime

- [ ] raise accepts arbitrary conforming Value
- [ ] Raised stores AnyError
- [ ] origin separated from error value
- [ ] traceback separated from error value
- [ ] help separated from error value
- [ ] cause remains structural
- [ ] fatal failures bypass Raised
- [ ] host OOM fatal behavior preserved

## Catch

- [ ] concrete data error
- [ ] exact variant
- [ ] grouping trait
- [ ] catch-all AnyError
- [ ] bridge concrete class
- [ ] trait handler binds `any Tr`
- [ ] supertrait handler catches child conformers

## Representative migration

- [ ] at least one product Error
- [ ] at least one grouping-trait Error
- [ ] at least one sum Error
- [ ] full construction→raise→catch pipeline proven

## RuntimeError inventory

- [ ] every variant classified
- [ ] structural target recorded
- [ ] bridge cases recorded
- [ ] fatal cases recorded
- [ ] typed-away cases recorded
- [ ] deletion owner/follow-up recorded

## Certification

- [ ] focused semantic tests
- [ ] compiler tests
- [ ] VM unwind tests
- [ ] catch tests
- [ ] workspace build
- [ ] Universe source bootstrap
- [ ] fresh Universe artifact
- [ ] source-denied artifact bootstrap
- [ ] stale incompatible artifact rejected

---

# 30. B1 acceptance fixtures

The following fixtures should be maintained as compact end-to-end B1 proofs.

## 30.1 Product Error

```telos
data ConfigError(message: String)

impl Error for ConfigError {}

fn fail() -> Never {
    throw ConfigError("invalid configuration")
}
```

## 30.2 Grouping trait

```telos
trait ParseFailure |= Error {
    position -> TextPosition
}

data ParseError(
    position: TextPosition,
    reason: String,
)

impl Error + ParseFailure for ParseError {
    message -> String {
        "\(position.line):\(position.column): \(reason)"
    }
}
```

A handler for `ParseFailure` must catch `ParseError`.

## 30.3 Existential

```telos
fn reroute(_ error: AnyError) -> Never {
    error.raise()
}
```

## 30.4 Generic

```telos
fn reroute<E>(_ error: E) -> Never
where E |= Error
{
    throw error
}
```

## 30.5 Non-error rejection

```telos
fn invalid(_ n: Int) -> Never {
    throw n
}
```

must fail statically.

## 30.6 Legacy bridge

A still-live `ErrorObject` descendant with explicit Error conformance must successfully raise and be caught as:

```text
its concrete class
Error
AnyError
```

without relying on inherited trait conformance.

---

# 31. Handoff condition to B2

B2 may begin when the runtime class tower can be changed without ambiguity over what constitutes an Error.

That means B2 must receive these settled facts from B1:

```text
Error is a trait.
ErrorObject is only a temporary ordinary Object-stratum class.
Structural data errors are first-class raisable values.
A raise carries AnyError in a VM envelope.
Catch membership is type/conformance-based.
Fatal VM failures are not Errors.
Result's failure variant is Err.
```

This is important for B2 because the future class tower places structural errors under:

```text
Value
  └── Data
      └── product/sum error values
```

while the compatibility `ErrorObject` remains, temporarily, an ordinary identity-bearing `Object`.

B2 therefore must not be forced to preserve a false ontology in which all errors are Objects.

---

# 32. Recommended implementation stance

B1 should be treated as an **authority migration**, not as a bulk source rewrite.

The highest-value implementation decisions are:

1. free the canonical `Error` name by renaming the old class to `ErrorObject`;
2. make ordinary trait conformance the only definition of raisability;
3. prove `final native` provided trait dispatch before broad error conversion;
4. make semantic checking, not compiler syntax heuristics, enforce `throw`;
5. make the raise kernel accept arbitrary conforming values;
6. separate structural error data from the VM-owned `Raised` envelope;
7. make catch matching use the ordinary type/conformance membership kernel;
8. convert enough representative errors to prove products, sums, supertraits and existentials;
9. classify every remaining runtime failure, but defer exhaustive conversion rather than destabilizing B1;
10. preserve `ErrorObject` only until its construction sites and subclasses have been deliberately retired.

If B1 closes with those properties, B2 can safely reparent data values and establish the `Any / Object / Value / Data / SumData` tower without reopening error semantics.
