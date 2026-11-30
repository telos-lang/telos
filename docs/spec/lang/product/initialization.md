# Product initialization

Status: **authoritative for Telos NEXT**, ratified 2026-11-29; amended 2026-11-30.

## 1. Exactly-once law

Every structural component has one immutable logical slot. Every such slot must be
initialized exactly once before the value is published.

No completed `data` value exists observably while any structural slot is
uninitialized.

## 2. Shared initialization machine

For every admitted ordered or unordered product construction:

1. resolve constructor admission, argument shape, defaults, authority, and typing;
2. evaluate all explicitly supplied argument expressions exactly once in ordinary
   call-site evaluation order;
3. install all explicitly supplied values into their corresponding logical slots;
4. evaluate omitted constructor defaults in declaration source order, installing
   each result when complete;
5. for ordered products, evaluate intrinsic body structural initializers in body
   structural-declaration order;
6. publish the completed data value.

An argument written as explicit default selection `_` belongs to step 4, not steps
2-3.

If initialization exits abnormally, no completed value is published.

## 3. Call-site order versus declaration order

Explicit expression order and default order are intentionally different.

For a record construction:

```telos
Config {
  second: side2()
  first: side1()
}
```

the explicit expressions execute `side2()` then `side1()`, regardless of
`FieldKey` ordering.

After every explicit value is installed, omitted defaults execute in component
declaration order.

Canonical record order and physical storage order never control expression
evaluation.

## 4. Definite initialization of constructor defaults

Before any constructor default executes, every required constructor component is
necessarily explicit and therefore initialized.

For a defaulted constructor component `c`, a direct logical-slot read is
well-formed only when the target is definitely initialized on every admitted
construction path on which `c`'s default executes.

Consequently a constructor default may read:

- any required constructor component, regardless of its declaration position; and
- any earlier defaulted constructor component.

It may not read:

- itself; or
- a later defaulted constructor component.

For a default `c`:

```text
Reads(c) subset-of RequiredConstructorComponents union EarlierDefaultedComponents(c)
```

This rule applies equally to ordered labeled defaults and record defaults.

A declaration is rejected if safety would depend on a particular call site choosing
to supply an otherwise later-defaulted dependency.

## 5. Partial self

Initialization occurs with a **partial self** representing the value under
construction.

Partial self is deliberately not an ordinary completed receiver.

An initializer may directly read a definitely initialized logical slot:

```telos
_hash: Int = hash(_key, _salt)
```

It may also project a definitely initialized component through that component's
compiler-synthesized final getter. Both explicit and implicit receiver forms are
valid:

```telos
data Credential(
  private issuer: Issuer,
  _secret: Secret,
) {
  _fingerprint: Fingerprint = fingerprint(issuer, _secret)
}
```

Here `issuer` resolves as the implicit-self projection `self.issuer`; it is not
a direct read of `_issuer`. The projection is legal because the synthesized getter
is a final faithful projection and `_issuer` is definitely initialized. An
explicit `self.issuer` is equivalent.

Lexical bindings retain ordinary precedence over implicit-self component lookup.
`self.name` remains available for explicit disambiguation.

Partial self does not admit general instance dispatch. It may not:

- read an uninitialized logical slot;
- project a synthesized component whose backing slot is not definitely initialized;
- call a user-authored getter or arbitrary instance method;
- pass partial self as a completed first-class value;
- otherwise let partial self escape publication boundaries.

Class-side or module-level helpers may be called normally when their arguments,
typing, constness, and authority permit it.

The preferred source form is the synthesized getter when a projected component has
one; direct `_name` access primarily expresses slot-only state or deliberate
structural access.

This restriction keeps definite initialization local to structural dependencies:
the compiler can prove a synthesized getter is exactly one slot projection without
requiring transitive analysis of arbitrary instance behavior.

## 6. Ordered body phase

All ordered header constructor components are complete before any ordered body
structural initializer executes.

Therefore an ordered body initializer may read:

- any header component; and
- any earlier body structural component.

It may not read a later body structural component.

Behavior declarations do not participate in the body structural initialization
sequence.

## 7. Record products

Record products use the same machine.

All explicit keyed values are installed before any omitted default. Omitted defaults
then execute in record declaration order.

Because record construction is keyed, required components may occur anywhere in
source order and are nevertheless all initialized before defaults begin.

## 8. Initializer authority

A declaration-provided default or intrinsic body initializer executes with
declaration-owner authority. This permits direct access to logical slots that are
otherwise not externally projected, subject to definite initialization.

Owner authority does not make partial self a completed receiver.

## Normative invariants

| ID | Requirement |
|---|---|
| `DATA-INIT-EXACTLY-ONCE` | Every structural slot initializes exactly once. |
| `DATA-INIT-EXPLICIT-FIRST` | All supplied values are evaluated/installed before defaults. |
| `DATA-INIT-CALL-ORDER` | Explicit expressions follow ordinary call-site order. |
| `DATA-INIT-DEFAULT-ORDER` | Omitted defaults execute in declaration order. |
| `DATA-INIT-DEFAULT-SUPPRESS` | Explicit supply suppresses the corresponding default. |
| `DATA-INIT-DEFINITE` | Initializer reads must be definitely initialized on every admitted path. |
| `DATA-INIT-PARTIAL-SELF` | Partial self permits initialized slots and synthesized final component projections, but not arbitrary instance dispatch. |
| `DATA-INIT-BODY-AFTER-HEADER` | Ordered intrinsic body initialization begins after header completion. |
| `DATA-INIT-PUBLISH-LAST` | No completed value is observable before all structural slots are initialized. |
