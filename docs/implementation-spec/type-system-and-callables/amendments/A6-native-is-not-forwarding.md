# A6 — `native` Is Implementation Provenance, Not Forwarding or Optimization

**Status:** Temporary amendment instruction  
**Disposition:** Apply the changes below, then delete this amendment file.  
**Primary normative targets:** `docs/specs/callables/functions.md`, `docs/specs/source-declarations.md`  
**Related decision:** TDR-0089  
**Implementation targets:** `docs/implementation-spec/type-system-and-callables/module-functions.md`, future `plans/P3-module-functions.md`  
**Migration target:** `packages/numerics/src/special/.telos` and related pseudo-module class patterns

## 1. Purpose

Prevent `native fn` from acquiring a second, misleading meaning during the migration to
real module functions.

The desired distinction is:

```text
native
    implementation is supplied by the native/host runtime substrate

ordinary fn
    implementation is Telos code
```

It must **not** become:

```text
native
    compiler may directly call some other Telos callable
```

or:

```text
native
    this function is merely a zero-cost forwarding alias
```

Forwarding, direct binding, devirtualization, inlining, and tail-call elimination are
lowering/optimization choices. They do not alter declaration provenance.

---

## 2. Amend `docs/specs/callables/functions.md`

In the new implementation-kind section introduced by A5, add the following normative
paragraph:

```markdown
`native` denotes implementation provenance. It does not mean forwarding, aliasing,
devirtualization, direct binding, inlining, or “implemented elsewhere in Telos.”

A declaration whose behavior is defined by calling another Telos callable remains a
Telos-bodied `fn`, even when the compiler can prove that the forwarding call can be
lowered without dynamic dispatch or can be inlined away.
```

Add examples:

```telos
fn erf(_ x: Float) -> Float {
    SpecialKernel.erf(x)
}
```

is a Telos function.

By contrast:

```telos
native fn erf(_ x: Float) -> Float
```

means the canonical native registry supplies the implementation of `erf` itself.

These declarations are not interchangeable merely because an optimizer could make the
first one as cheap as the second.

---

## 3. Add an explicit invariant

Add to `functions.md`:

```markdown
**`FN-NATIVE-PROVENANCE`**

> `native` means that the callable's implementation is provided by the canonical native
> substrate. A Telos callable that forwards to another callable remains `Telos`
> implementation kind regardless of optimization.
```

This invariant should be referenced by P3 migration work.

---

## 4. Preserve TDR-0089 semantics

Do not amend TDR-0089's core distinction:

```text
Native
    host/native runtime binding

Intrinsic
    compiler/semantic intrinsic implementation
```

If the applying agent updates TDR cross-references, ensure the language remains aligned
with this decision.

In particular, do not introduce a third interpretation such as:

```text
Native = “compiler-known implementation”
```

That would collapse the existing native/intrinsic distinction.

---

## 5. Do not broaden native placement for `numerics`

The current `functions.md` rule restricting `native` / `intrinsic` module functions to
the canonical Universe project must remain.

Do **not** solve the `numerics.special` migration by making package-local Telos algorithms
legal `native fn`s.

A future general native-extension mechanism would need its own specification for:

- native library/package association;
- ABI stability;
- host symbol or registration discovery;
- artifact portability;
- trusted-code policy;
- package distribution;
- implementation-version compatibility;
- static-evaluation availability;
- linking and load failure.

That is outside P3.

---

## 6. Amend P3 migration guidance for `numerics.special`

The current implementation draft identifies this workaround:

```telos
let erf = &SpecialKernel.erf(_)
let erfc = &SpecialKernel.erfc(_)
let logErfc = &SpecialKernel.logErfc(_)
let logFactorial = &SpecialKernel.logFactorial(_)
let logChoose = &SpecialKernel.logChoose(_, _)
```

The immediate P3 migration should be:

```telos
fn erf(_ x: Float) -> Float {
    SpecialKernel.erf(x)
}

fn erfc(_ x: Float) -> Float {
    SpecialKernel.erfc(x)
}

fn logErfc(_ x: Float) -> Float {
    SpecialKernel.logErfc(x)
}

fn logFactorial(_ n: Int) -> Float {
    SpecialKernel.logFactorial(n)
}

fn logChoose(_ n: Int, _ k: Int) -> Float {
    SpecialKernel.logChoose(n, k)
}
```

These are ordinary Telos functions.

### 6.1 Why this is preferable to bound-method aliases

The function declarations provide:

- an exact module-function identity;
- an explicit signature;
- exact selector-family participation;
- direct-call lowering for unqualified/imported calls;
- module-class method reflection;
- future `const` declaration if the implementation becomes static-eligible;
- documentation as functions rather than values containing callable references.

The forwarding body is not an architectural defect. The compiler may inline or directly
bind it.

### 6.2 Follow-up cleanup is separate from P3

After module functions exist, review whether `SpecialKernel` is still useful as a
conceptual class namespace.

Pure private helpers that exist only because Telos previously lacked top-level functions
may become private module functions, for example:

```telos
private fn correction(_ x: Float) -> Float {
    ...
}

fn logFactorial(_ n: Int) -> Float {
    ...
    correction(x)
}
```

Where practical, public algorithms may eventually own their implementation directly:

```telos
fn erf(_ x: Float) -> Float {
    // implementation
}
```

This is a source cleanup, not a requirement for the first P3 patch.

Keep meaningful domain namespaces such as `Gamma`, `Beta`, `Normal`, or
`Combinatorics` where their grouped API is intentional rather than an artifact of the
missing-function workaround.

---

## 7. P3 lowering requirement: forwarding must be optimizable without changing provenance

P3 should state that a Telos function body such as:

```telos
fn erf(_ x: Float) -> Float {
    SpecialKernel.erf(x)
}
```

may lower through the ordinary Telos callable pipeline.

If the target is statically exact, the compiler may use:

```text
direct method/function call
tail call
inlining
constant propagation
```

subject to ordinary optimization correctness.

The compiler must not rewrite the declaration metadata from:

```text
ImplementationKind::Telos
```

to:

```text
ImplementationKind::Native
```

merely because the call becomes direct or disappears after inlining.

Reflection/debug metadata should still describe the declaration as Telos-authored.

---

## 8. No forwarding implementation kind

Do not add:

```rust
ImplementationKind::Forward
ImplementationKind::Alias
ImplementationKind::Delegating
```

for this use case.

A declaration that semantically executes Telos code remains an ordinary Telos function.
A trivial body is still a body.

If a future language feature explicitly declares callable aliases, it should have its own
source semantics and identity rules rather than overloading `native`.

---

## 9. Bound callable values remain legitimate

This amendment does **not** outlaw:

```telos
let callback = &worker.handle(_)
```

or:

```telos
let mapper = &transform(_)
```

Bound method/family values remain first-class values.

P3 migration should convert only bindings whose intended API is genuinely a module
function.

A mechanical migration should classify a top-level binding before rewriting it:

```text
exported/documented as function API?
    yes -> candidate for fn

used intentionally as a stored/captured callable value?
    yes -> keep value binding

mutable/reassigned?
    yes -> not a function declaration

receiver chosen dynamically?
    yes -> usually keep callable value
```

Do not globally rewrite every `let x = &receiver.method(_)`.

---

## 10. Documentation/tooling implications

Generated docs should distinguish:

```text
fn erf(...)                   Telos function
native fn platformName        native function
```

A forwarding Telos function should not be rendered as native merely because the compiler
optimized it to a direct call.

Reflection implementation provenance should therefore be based on declaration metadata,
not final bytecode shape.

---

## 11. Required tests

Add or preserve tests equivalent to:

```text
forwarding_module_function_remains_telos_implementation_kind
native_function_requires_native_registry_entry
optimizer_may_inline_forwarder_without_changing_reflection_provenance
module_function_alias_migration_preserves_selector
bound_callable_value_is_not_automatically_rewritten_as_function
native_outside_universe_still_rejected
```

For `numerics.special`, add a migration test or package-level compile test proving that:

```text
erf
erfc
logErfc
logFactorial
logChoose
```

are real module functions after P3 rather than top-level `let` aliases.

---

## 12. Non-goals

This amendment does not:

- require the `SpecialKernel` class to be deleted in P3;
- move numerical algorithms to Rust;
- add a native extension ABI;
- promise that trivial forwarders are always inlined;
- change callable identity when a forwarder is optimized;
- prohibit bound methods or callable values;
- define a general callable-alias declaration feature.

---

## 13. Completion checklist

- [ ] `functions.md` explicitly states that `native` means implementation provenance.
- [ ] Forwarding/aliasing/direct binding are explicitly excluded from the meaning of `native`.
- [ ] `FN-NATIVE-PROVENANCE` is added.
- [ ] Universe-only native placement remains unchanged.
- [ ] P3 migrates `numerics.special` function-like aliases to ordinary `fn` declarations.
- [ ] P3 permits ordinary optimization of forwarding bodies without altering declaration provenance.
- [ ] No `Forward` / `Alias` implementation kind is introduced for this migration.
- [ ] First-class bound callable values remain valid and are not mechanically rewritten indiscriminately.
