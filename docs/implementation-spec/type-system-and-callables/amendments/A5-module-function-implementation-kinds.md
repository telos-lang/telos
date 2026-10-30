# A5 — Module Function Implementation Kinds

**Status:** Temporary amendment instruction  
**Disposition:** Apply the changes below to the normative specifications and related implementation draft/plan, then delete this amendment file.  
**Primary normative target:** `docs/specs/callables/functions.md`  
**Secondary normative targets:** `docs/specs/static-evaluation.md`, `docs/specs/source-declarations.md`  
**Related decisions:** TDR-0089 (`intrinsic` implementation kind), TDR-0099 (module functions), TDR-0100 (`const` contract)  
**Implementation target:** `docs/implementation-spec/type-system-and-callables/module-functions.md` and future `plans/P3-module-functions.md`

## 1. Purpose

Make the implementation provenance of a module function explicit and align top-level
`fn` declarations with the declaration implementation-kind model already established for
methods and other declaration categories.

The current module-function grammar already admits:

```text
[const] [implementation] fn
```

and already states that `native` and `intrinsic` functions are legal only in the
canonical Universe project. What is still underspecified is the exact semantic meaning
of each implementation form and its interaction with:

- a Telos body;
- runtime execution;
- compiler-provided intrinsic semantics;
- native registration;
- the `const` contract;
- reflection;
- module-function identity.

The amendment should make these distinctions normative before P3 is implemented.

---

## 2. Preserve the existing implementation-kind model

TDR-0089 defines the canonical implementation categories:

```text
Telos
Native
Foreign
Intrinsic
```

For module functions, only the implementation kinds explicitly admitted by the module
function grammar are legal.

For the initial module-function feature, the intended set is:

```text
Telos
Native
Intrinsic
```

Do **not** infer that `foreign fn` is valid merely because `ImplementationKind::Foreign`
exists globally. If `foreign fn` is desired later, it requires an explicit module-function
grammar and FFI contract.

---

## 3. Amend `docs/specs/callables/functions.md`

### 3.1 Add a new section immediately after “Declaration”

Add:

```markdown
## Function implementation kinds

A module function has one implementation kind. The implementation kind is declaration
provenance; it does not change the function's selector identity, holder, visibility,
generic signature, or status as a module function.

| Source form | Implementation | Body |
|---|---|---|
| `fn f(...) { ... }` | `Telos` | required |
| `native fn f(...)` | `Native` | absent |
| `intrinsic fn f(...)` | `Intrinsic` | absent |
| `const fn f(...) { ... }` | `Telos` plus the public static-call contract | required |
| `const native fn f(...)` | `Native` plus a registered static implementation | absent |

A Telos function executes its checked Telos body.

A `native fn` is implemented by a canonical host/runtime native binding associated with
the function's exact declaration identity.

An `intrinsic fn` is implemented directly by compiler/semantic intrinsic behavior. It is
not a host-native runtime binding and must be admitted only where the owning specification
defines executable intrinsic function semantics.

`native` and `intrinsic` are distinct implementation kinds. Neither is an optimization
annotation.
```

### 3.2 Add body legality

Add:

```markdown
Implementation kind determines body legality:

- `Telos` functions require a body;
- `native` and `intrinsic` functions do not contain a Telos body;
- a declaration with both a Telos body and `native` / `intrinsic` is invalid;
- absence of a body on an ordinary `fn` is invalid.

The compiler must diagnose an invalid implementation/body combination at the declaration,
before lowering.
```

Suggested diagnostic names:

```text
declaration.function-body-required
declaration.implementation-body-forbidden
declaration.function-implementation-not-supported
```

Reuse existing declaration diagnostics instead if equivalent canonical codes already
exist.

### 3.3 Clarify identity independence

Add:

```markdown
Implementation provenance is not part of selector identity. Two declarations in one
module with the same exact selector conflict even if one is `native` and the other is
Telos-bodied. A function cannot use implementation kind as an overload dimension.

Canonical callable identity includes the module-function holder and exact selector; the
implementation association is metadata attached to that callable identity.
```

This means the following is invalid:

```telos
native fn parse(_ text: String) -> Value

fn parse(_ text: String) -> Value {
    ...
}
```

because both declare the same module function.

### 3.4 Reflection requirement

Extend the existing Reflection section with:

```markdown
Callable reflection reports implementation provenance separately from selector identity.
A reflected function can therefore report that it is Telos, native, or intrinsic without
changing the `Method` / callable identity through which it is observed.

Reflection of implementation provenance remains subject to the ordinary reflection
authority rules where those rules distinguish public signature metadata from
implementation metadata.
```

### 3.5 Preserve Universe placement rule

Keep the existing sentence:

```markdown
`native` and `intrinsic` functions are legal only in the canonical Universe project.
```

Do not broaden native placement as part of P3.

Add:

```markdown
This restriction is a placement/authority rule, not a statement that module functions
cannot be native in principle. Third-party native extensions, if introduced later,
require a separate ABI, linking, trust, and package-distribution specification.
```

---

## 4. Amend `docs/specs/static-evaluation.md`

The static-evaluation specification already distinguishes `const fn` and
`const native`.

Add a short cross-reference in §15.4 after the callable target table:

```markdown
For module functions, `native` describes runtime implementation provenance and `const`
describes the static-call contract. `const native fn` therefore requires both:

1. a canonical runtime native implementation; and
2. a registered static implementation that satisfies `SE-CONST-AGREEMENT`.

`native fn` without `const` is not statically callable merely because its runtime
implementation is native.
```

No other static-call semantics need to change.

---

## 5. Amend `docs/specs/source-declarations.md` if needed

Where declaration modifier ordering or implementation kinds are enumerated, ensure module
functions use the canonical ordering:

```text
[visibility] [const] [implementation] fn
```

with:

```text
implementation ::= native | intrinsic
```

for this declaration category.

Do not add `foreign` unless another normative amendment explicitly admits it.

The modifier slots remain orthogonal:

```text
visibility       access authority
const            static-call contract
implementation   implementation provenance
fn               declaration category
```

---

## 6. Amend the module-functions implementation draft

In:

```text
docs/implementation-spec/type-system-and-callables/module-functions.md
```

add a subsection defining how implementation kind is retained when a `FunctionDef`
becomes a module-held method declaration.

The lowering/collection model should preserve:

```rust
struct FunctionDef {
    ...
    implementation: ImplementationKind,
    is_const: bool,
}
```

or the existing shared method-declaration representation.

Do not add a second module-function-specific implementation-kind enum if the existing
declaration system already has `ImplementationKind`.

### 6.1 Native registration

For:

```telos
native fn f(...)
```

P3 must associate the native implementation with the same canonical callable identity
used for the synthesized method on `Module⟨m⟩`.

Conceptually:

```text
module function declaration
    -> canonical MethodDecl / CallableId
    -> Native implementation association
```

not:

```text
base name string
    -> native function table
```

Selector labels and overload families therefore remain exact.

### 6.2 Intrinsic registration

If module-level `intrinsic fn` remains admitted, P3 must either:

1. identify existing canonical compiler intrinsic semantics that can implement such a
   function; or
2. explicitly defer executable module-level intrinsic functions and reject declarations
   until an owning specification defines them.

Do not silently route `intrinsic fn` through the native registry.

---

## 7. Required semantic examples

The amended specification should make the following meanings clear.

### Ordinary Telos function

```telos
fn clamp(_ x: Int, min: Int, max: Int) -> Int {
    if x < min { return min }
    if x > max { return max }
    x
}
```

Implementation:

```text
Telos body
```

### Publicly static Telos function

```telos
const fn cells(rows: Int, columns: Int) -> Int {
    rows * columns
}
```

Implementation:

```text
Telos body + declared static-call contract
```

### Native function

```telos
native fn platformName -> String
```

Implementation:

```text
canonical runtime native binding
```

### Const native function

```telos
const native fn integerBitWidth(_ value: Int) -> Int
```

Implementation:

```text
runtime native binding
+
registered static implementation
+
CONST-AGREEMENT
```

### Intrinsic function

Only show an `intrinsic fn` example if a canonical intrinsic function is actually owned
by a current specification. Do not invent one merely to demonstrate syntax.

---

## 8. Invariants to add to `functions.md`

Add:

```markdown
**`FN-IMPLEMENTATION-KIND`**

> A module function has exactly one implementation kind. Telos, native, and intrinsic
> implementation provenance does not alter holder or selector identity.

**`FN-NATIVE-IDENTITY`**

> Native implementation lookup is keyed by the canonical callable identity of the module
> function, never only by source spelling or base name.

**`FN-CONST-ORTHOGONAL`**

> `const` is the static-call contract and is orthogonal to implementation provenance.
> A native function is not statically callable unless it also satisfies the `const native`
> contract.
```

---

## 9. Non-goals

This amendment does not:

- broaden `native` declarations beyond the canonical Universe project;
- define a third-party native extension ABI;
- make arbitrary native functions compile-time evaluable;
- make implementation kind part of overload resolution;
- add `foreign fn`;
- change module-function holder or selector semantics;
- define forwarding aliases as native declarations;
- prescribe Rust function names or native registry storage layout.

Forwarding/aliasing is addressed separately by A6.

---

## 10. Required tests

Add or preserve tests equivalent to:

```text
module_function_telos_body_required
module_function_native_body_forbidden
module_function_intrinsic_body_forbidden
module_function_native_outside_universe_rejected
module_function_const_native_requires_static_registration
module_function_implementation_kind_not_overload_dimension
module_function_native_identity_uses_exact_selector
module_function_reflection_reports_implementation_kind
```

If module-level intrinsic functions are implemented:

```text
module_function_intrinsic_uses_intrinsic_registry_not_native_registry
```

otherwise:

```text
module_function_intrinsic_rejected_until_owned_semantics_exist
```

---

## 11. Completion checklist

- [ ] `functions.md` defines Telos/native/intrinsic module-function implementation semantics.
- [ ] Body legality is explicit.
- [ ] Implementation kind is not part of function identity or overload selection.
- [ ] Native registration is keyed by canonical callable identity.
- [ ] `const` is explicitly orthogonal to implementation kind.
- [ ] Native/intrinsic placement remains Universe-only.
- [ ] `static-evaluation.md` clarifies `const native fn`.
- [ ] P3 is required to preserve shared `ImplementationKind`.
- [ ] Reflection reports implementation provenance without redefining callable identity.
