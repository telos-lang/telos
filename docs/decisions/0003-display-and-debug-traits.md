---
id: TDR-0003
title: "Display and Debug serve different audiences"
status: accepted
basis: existing-rule
decided: "2026-12-22"
recorded: "2027-01-01"
updated: "2027-01-01"
summary: "Display supplies text for users. Debug describes structure for inspection. The ability to inspect fields does not imply a Display conformance."
topics: ["formatting", "trait conformance", "structural inspection"]
authority: ["../spec/lang/printing/formatting-traits.md", "../spec/lang/printing/console-printing.md#41-per-argument-heterogeneous-checking--dynamic-fallback"]
related: ["TDR-0002", "TDR-0004", "TDR-0005"]
origin: "archived TDR-0113"
evidence_revision: "d4be6cac8d14bdfd7665a40ec6ba1b7fe2c4d765"
---

# TDR-0003 — Display and Debug serve different audiences

## Decision

**Use `Display` when the type author chooses the text a user should see. Use `Debug` when the caller wants to inspect a value.** Implementing one trait creates no general obligation to implement the other.

A user-defined class needs an explicit `Display` conformance to appear directly in a statically checked `print` call. Telos can still inspect that class through its stored fields. That ability alone proves neither a `Display` conformance nor a generic `Debug` constraint.

## Context

Consider a string containing a line break. In a message, the reader expects the second part on a new line. In a list of values under inspection, the reader needs to see the quotes and the escape that distinguish one string with a newline from two separate strings.

A single `toString` getter receives no indication of which result the caller wants. Returning a finished string at every level also erases the boundaries between field names, values and punctuation. The enclosing renderer then has little information left to decide where to wrap a line or apply color.

## Rules

### The caller chooses the representation

| Operation | Statically known value | `Dynamic` value |
| --- | --- | --- |
| `print`, `eprint`, `format`, ordinary interpolation | Check `Display` independently for each item. | Try `Display`, then `Debug`, then structural rendering. |
| `dbg`, `pprint`, `epprint`, `pformat`, `:?`, `:#?` | Use `Debug` or the permitted structural fallback. | Try `Debug`, then structural rendering. |

The checker must preserve the types of heterogeneous arguments. For a homogeneous spread the element type determines the requirement. For a tuple spread each position has its own obligation. Treating the entire group as `Dynamic` would hide one statically invalid argument among valid ones.

### The type author chooses the content

Both traits belong to `universe.text.format` and are available through the type prelude.

- **Display.** Implement `format(_ writer: any TextWriter) -> Unit`. The method writes directly to its caller's writer. The default `toString` gathers those writes in a `StringBuilder`. Merely declaring a getter named `toString` does not establish conformance.
- **Debug.** Implement `debugFormat(_ formatter: DebugFormatter) -> Unit`. The formatter accepts classified tokens and builders for structures, tuples, lists, sets and maps. An author can give the renderer fields to visit recursively, supply an opaque token or omit a field entirely.

The renderer decides where to wrap, how far to descend and whether to color a token. An author's representation can therefore work on a narrow terminal and in a plain string.

### Derivation, fallback and disclosure

The [derivation rule](../spec/lang/printing/formatting-traits.md#41-auto-derived-debug-for-data-and-enum) supplies `Debug` for `data` and `enum` declarations unless the declaring module provides an explicit implementation. A type parameter used in a stored field or payload must satisfy `Debug`. For instance, `Option<T>` can use its conditional implementation when `T` supports the required representation.

For a plain class without an explicit implementation, the structural renderer visits stored fields in declaration order, beginning with the superclass. It can expose sensitive field values. An explicit representation can limit what inspection reveals. The Universe's [`ErrorDetails`](../../packages/universe/src/diagnostic/protocol.telos) prints the summary and emits `<opaque>` for the underlying error.

During traversal, the renderer tracks ancestors on the **current path**. A reference to an ancestor at distance `d` emits `<cycle #d>`. Once traversal leaves a child, the same object can be visited again in a sibling position.

## Examples

### One string, two presentations

```telos
let message = "a\nb"
print(message)
print("\(message:?)")
```

**Expected standard output**

```text
a
b
"a\nb"
```

The first call presents a newline to the terminal. The second asks for debug text inside an interpolation. Its result contains the two visible characters `\` and `n` inside quotes. The [built-in rendering fixture](../../telos-core/tests/fixtures/language/printing/builtin_rendering.telos) also checks escaping inside a quoted string.

### Give a domain type a short public name

```telos
from universe.text.format import Display
from universe.text.writer import TextWriter

data Service(name: String, region: String, requests: Int)

impl Display for Service {
  format(_ writer: any TextWriter) -> Unit {
    writer.write(self.name)
    writer.write(" in ")
    writer.write(self.region)
  }
}

let service = Service(name: "gateway", region: "eu-west", requests: 18420)
print(service)
print("\(service:?)")
```

**Expected standard output**

```text
gateway in eu-west
Service(name: "gateway", region: "eu-west", requests: 18420)
```

Changing `requests` changes the inspection result. The message still contains only the name and region. The [printing demo](../../examples/printing-demo/src/main.telos) uses this distinction for a service nested inside a deployment. The [product fixture](../../telos-core/tests/fixtures/language/printing/derived_and_structural.telos) separately illustrates the field and variant syntax.

### Inspect a value that has no public text

```telos
from universe.text.format import (Debug, DebugFormatter, DebugToken)
from universe.io import pformat...

class Secret { init Self() {} }

impl Debug for Secret {
  debugFormat(_ formatter: DebugFormatter) -> Unit {
    formatter.writeToken("<redacted>", DebugToken::Keyword)
  }
}

let secret = Secret()
print("\(secret:?)")
print(pformat([secret, secret]))
```

The [custom debug fixture](../../telos-core/tests/fixtures/language/printing/custom_debug_and_shadowing.telos) expects the following two lines.

```text
<redacted>
[<redacted>, <redacted>]
```

Both outer calls receive strings. Now keep the declarations and replace the two calls with this one.

```telos
print("token", secret)
```

**Expected rejection.** The checker sees a statically known `Secret` in the second position. It has no `Display` implementation. The call fails before the first item can be written. The [missing Display fixture](../../telos-core/tests/fixtures/language/printing/negative/missing_display.telos) expects `type.generic.constraint_unsatisfied` for a single unsupported argument. The mixed call adds the independent check on the second argument.

### Follow an actual dynamic boundary

```telos
fn render(_ value: Dynamic) -> String = "\(value)"
fn inspect(_ value: Dynamic) -> String = "\(value:?)"

print(render("hello"))
print(inspect("hello"))
print(render(()))
```

**Expected standard output**

```text
hello
"hello"
()
```

The runtime can display the string directly. The second call requests its quoted representation. The third reaches a value whose type, `Unit`, supports inspection without `Display`. The [dynamic formatting fixture](../../telos-core/tests/fixtures/language/printing/dynamic_formatting.telos) covers dynamic scalar formatting and explicit debug rendering of `Unit`. The last line above specifically exercises the fallback from ordinary interpolation.

### A cycle and a shared child require different answers

```telos
from universe.io import (pformat..., ColorMode)

let cycle = List<Dynamic>()
cycle.append(cycle)

let shared = [1, 2]
let siblings = List<Dynamic>()
siblings.append(shared)
siblings.append(shared)

print(pformat(cycle, color: ColorMode::Never))
print(pformat(siblings, color: ColorMode::Never))
```

The [cycle and sharing fixture](../../telos-core/tests/fixtures/language/printing/cycles_and_sharing.telos) expects the following output.

```text
[<cycle #1>]
[[1, 2], [1, 2]]
```

A global set of visited objects would incorrectly replace the second sibling with a cycle marker. An ancestor stack distinguishes the two cases.

## Rationale and alternatives

The historical decision identified three costs of the universal getter. It mixed the two audiences, encouraged a temporary string per nested value and required the VM to track whether scalar conversions had been replaced.

Two independent string getters would separate the audiences and make simple types easy to implement. Consider the nested service example on a narrow terminal. A finished string hides the points where the renderer could break a line between fields. A structured formatter retains those choices. The cost falls on authors of custom debug implementations, who must describe the structure instead of returning one string.

## Consequences

Adding a stored field can change diagnostic text without affecting a hand-written user message. A test that compares debug strings depends on the type's shape. Neither representation guarantees a stable serialization format.

Structural inspection also makes disclosure a design consideration for new fields. Reconsider the fallback if an application needs proof that every visible field has been explicitly approved. That would affect ordinary classes and dynamic values even if all existing `Display` implementations remained unchanged.

## Evidence and limits

The source review on 2027-01-01 used `d4be6cac8`. The examples state expected behavior. No Telos fixtures were executed for this review.

| Question | Source finding | Limit |
| --- | --- | --- |
| What does the Universe declare? | [Formatting declarations](../../packages/universe/src/text/format.telos) define `DebugFormatter` as a native class. The `Debug` trait declares `debugFormat`. | The specification describes a formatter trait and a default `toDebug` getter. The current declaration lacks that getter. |
| Which collection implementations exist? | The same module supplies conditional `Debug` implementations for `List`, `Map`, `Set`, `Option` and `Result`, and `Display` for scalars, text, ranges and time types. | Those declarations alone do not establish every specified collection `Display` conformance. |
| What does the checker prove? | [`console_type_conforms_to_format_trait`](../../telos-semantic/src/checker/expression.rs) accepts `Debug` for the type shapes it handles and treats `Option` and `Array` specially for `Display`. | Printing a product successfully cannot distinguish a synthesized witness from structural output. Passing it to a generic function requiring `Debug` would test that distinction. The positional argument loop alone does not establish spread coverage. |
| Which fallback runs? | [`write_value_with_plan`](../../telos-core/src/vm/console_intrinsic.rs) handles scalars directly. On some dynamic paths it also tries [`to_display_string`](../../telos-core/src/value/render.rs), which sends `toString`, before structural rendering. | A custom legacy getter could affect the result. `try_display_format` also creates a builder, so the writer interface alone gives no allocation bound. |

## History

[Archived TDR-0113](../decisions-old/accepted/0113-display-and-debug-traits.md) was accepted on 2026-12-22. It placed the deprecated `toString` bridge on `Object`. The current [`Any` declaration](../../packages/universe/src/any.telos) owns the getter and [`Object`](../../packages/universe/src/object.telos) inherits it. The old scalar `*_tostring_pristine` flags no longer appear in the VM source.

## References

- [Formatting traits §§2–5](../spec/lang/printing/formatting-traits.md) defines the protocols, built-in representations and derivation rules. [Console printing §4.1](../spec/lang/printing/console-printing.md#41-per-argument-heterogeneous-checking--dynamic-fallback) defines the per-argument and dynamic checks.
- [TDR-0002](./0002-prelude-printing-intrinsics.md) identifies the callers. [TDR-0004](./0004-paired-runtime-io-and-pretty-printing.md) explains how the destination turns structured tokens into bytes.
- [TDR-0005](./0005-interpolation-fusion-and-lint-foundation.md) covers numeric traits and the choice of format inside interpolation.
