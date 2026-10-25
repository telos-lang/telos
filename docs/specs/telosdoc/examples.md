# Telosdoc Examples

**Status:** Proposed normative specification

Telosdoc recognizes structured Telos code examples embedded in fenced code blocks.

In v1, **example recognition is normative; execution is deferred**.

---

## 1. Recognized Telos fence forms

The canonical Telos language tag is:

````text
```telos
...
```
````

Telosdoc v1 recognizes these execution-intent modes:

```text
telos
telos no_run
telos compile_fail
telos ignore
```

A parser MUST preserve the example source and recognized mode.

---

## 2. `telos`

A plain `telos` fence represents a normal Telos example.

````telos
/// Returns the first item.
///
/// ```telos
/// let xs = [1, 2, 3]
/// xs.first()
/// ```
first() {
    ...
}
````

The v1 core does not require the example to execute.

A future doctest runner may interpret plain `telos` as runnable.

---

## 3. `telos no_run`

`no_run` indicates that the example is intended to be valid Telos code but should not be executed by a future doctest runner.

````telos
/// Opens a server.
///
/// ```telos no_run
/// let server = Server.new(8080)
/// server.start()
/// ```
start() {
    ...
}
````

Typical uses include:

- long-running examples;
- networking;
- environment-dependent code;
- code whose behavior should not run during documentation testing.

In v1, the mode is retained as structured presentation metadata.

---

## 4. `telos compile_fail`

`compile_fail` marks an example intended to demonstrate invalid Telos code.

````telos
/// Demonstrates a type error.
///
/// ```telos compile_fail
/// let x: Int = "not an integer"
/// ```
example() {}
````

A future doctest system may require such an example to fail compilation.

The v1 parser must recognize and preserve the mode but does not need to execute a compiler.

---

## 5. `telos ignore`

`ignore` marks an example that documentation tooling should retain but a future automated doctest runner should skip.

````telos
/// Platform-specific usage.
///
/// ```telos ignore
/// platform_specific_api()
/// ```
example() {}
````

The example remains presentation content.

---

## 6. Legacy `phalcom` compatibility

Historical documentation may use:

````text
```phalcom
...
```
````

During migration, a conforming Telosdoc parser MAY accept `phalcom` as a compatibility alias for `telos`.

Tools SHOULD prefer canonical `telos` when formatting new documentation.

If compatibility diagnostics are enabled, tools MAY report the legacy language tag without rejecting the documentation.

The alias does not imply a separate documentation language.

---

## 7. Fence parsing

The complete fence info string determines the example language and optional mode.

Canonical forms are:

```text
telos
telos no_run
telos compile_fail
telos ignore
```

Unknown Telos example modes SHOULD produce a documentation diagnostic.

A parser MUST NOT treat words inside the code body as mode declarations.

---

## 8. Directives inside examples are inert

Telosdoc directives inside a fenced example are example source/text.

They are not directives belonging to the surrounding document.

Example:

````telos
/// Shows raw documentation syntax.
///
/// ```text
/// /// @param value This is displayed as text.
/// ```
show() {}
````

Likewise semantic-link syntax inside a fence is inert.

Fence awareness is part of the normative Telosdoc structural grammar.

---

## 9. Example source fidelity

A parser MUST preserve the authored example source sufficiently for:

- rendering;
- future doctest execution;
- diagnostics;
- artifact retention where configured.

Telosdoc normalization of `///`/`//!` markers may remove the documentation prefix, but the remaining code block content SHOULD retain authored indentation and characters.

A formatter MAY separately reformat Telos code examples only under an explicit formatting policy.

---

## 10. Execution boundary

Telosdoc v1 does not require example execution.

Ordinary compilation, LSP hover, completion, or documentation rendering MUST NOT execute Telosdoc examples merely because they are present.

A future doctest specification must define execution separately, including:

- module/import context;
- visibility;
- dependency world;
- resource limits;
- isolation;
- compile-fail expectations;
- runtime behavior;
- failure reporting.

Until then, the example mode is presentation metadata only.

---

## 11. Relationship to semantic authority

Examples MAY illustrate:

- valid APIs;
- contracts;
- error handling;
- types;
- control flow;
- package usage.

They MUST NOT establish those facts.

If an example contradicts actual Telos semantics, the semantic program remains authoritative.

A future doctest system may detect the contradiction as a documentation failure.

---

## 12. Examples

### Runnable-intent example

````telos
/// Adds two numbers.
///
/// ```telos
/// add(2, 3)
/// ```
add(_ a, _ b) {
    a + b
}
````

### Compile-only-intent example

````telos
/// Starts a listener.
///
/// ```telos no_run
/// Listener.bind("127.0.0.1:8080").serve()
/// ```
serve() {
    ...
}
````

### Expected compilation failure

````telos
/// Generic values must satisfy the declared constraint.
///
/// ```telos compile_fail
/// constrained_call(Unrelated.new())
/// ```
constrained_call<T: Required>(_ value: T) {
    ...
}
````

### Ignored example

````telos
/// Demonstrates platform integration.
///
/// ```telos ignore
/// NativePlatform.current().special_operation()
/// ```
special_operation() {
    ...
}
````

---

## 13. Non-goals

This document does not define:

- a doctest command;
- sandboxing;
- runtime execution;
- expected output syntax;
- hidden setup lines;
- test harness injection;
- automatic imports.

Those features are deferred and must build on the example representation defined here.
