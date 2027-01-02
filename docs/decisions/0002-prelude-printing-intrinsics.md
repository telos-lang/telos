---
id: TDR-0002
title: "Printing uses shadowable prelude function families"
status: accepted
basis: existing-rule
decided: "2026-12-22"
recorded: "2027-01-01"
updated: "2027-01-01"
summary: "Five console families participate in ordinary name resolution. The compiler selects an intrinsic by the identity of the resolved callable."
topics: ["prelude", "module functions", "console intrinsics"]
authority: ["../spec/lang/printing/console-printing.md#1-global-prelude-vs-auxiliary-surface", "../spec/lang/callables/functions.md#31-native-and-intrinsic-module-functions"]
related: ["TDR-0003", "TDR-0004", "TDR-0005"]
origin: "archived TDR-0112"
evidence_revision: "d4be6cac8d14bdfd7665a40ec6ba1b7fe2c4d765"
---

# TDR-0002 — Printing uses shadowable prelude function families

## Decision

**Telos makes five ordinary function names available without an import.** They are `print`, `eprint`, `dbg`, `pprint` and `epprint`. Each denotes a family of call forms declared in `universe.io.console`. A closer binding takes precedence.

After resolution, the compiler can invoke a registered console operation directly. The identity of the selected callable determines whether that optimization is legal. The spelling of a name alone cannot tell the compiler what to execute.

## Context

A library builds a report by calling a function named `print`. A user may supply a collector that returns text without touching the terminal. If the compiler treats every occurrence of `print` as a console operation, the collector is bypassed, a line appears immediately and the library receives `Unit` where it expected a string. An editor would also send the user to the wrong definition.

The former `System.print(value)` spelling imposed a receiver lookup, class-side dispatch and a native frame on a frequent operation. A shorter spelling would improve call sites. Avoiding the dispatch cost required a second decision about what the compiler does once the call has been resolved.

## Rules

### Resolve the family, then select a call form

1. Search the ordinary scopes. A parameter, local variable, captured binding, declaration or explicit import can supply the name. Preserve the language's normal implicit receiver lookup.
2. If the name remains unresolved, consult the prelude's mapping from family name to declaring module.
3. Within that module, select the callable that accepts the supplied arguments and labels. The console checker tries an exact selector before a rest form.
4. Look up the selected callable in the intrinsic registry. The identity includes the owner, selector and dispatch side. Only a registered callable can use the corresponding intrinsic.

A family is the set of call forms a module offers under one name. Other modules may define their own `print`. They cannot contribute an extra selector to the closed `universe.io.console` family. A locally chosen function is still subject to its own signature, even if the console family could have accepted those arguments.

### Results and side effects

| Family | Default destination | Representation | Returned value |
| --- | --- | --- | --- |
| `print` | Standard output | `Display` for each item | `Unit` |
| `eprint` | Standard error | `Display` for each item | `Unit` |
| `dbg` | Standard error | Source context and `Debug` | The original value, or an ordered tuple for multiple values |
| `pprint` | Standard output | Pretty `Debug` | `Unit` |
| `epprint` | Standard error | Pretty `Debug` | `Unit` |

`print` and `eprint` default to one space between items and a newline at the end. Zero items still produce the terminator. The auxiliary `format` and `pformat` families return strings. Import them explicitly from `universe.io`, along with `PrettyOptions` or `ColorMode` when needed.

### Taking a reference

`&print` captures the resolved family as a value. Its registered entries can call the same intrinsic through an indirect invocation without a generated forwarding closure.

A direct `dbg(x)` has a source location and the expression text `x`. Calling the family indirectly through `&dbg` cannot recover the caller's original expression text from the argument value. The diagnostic uses `[<dynamic>]` in that case. This difference affects the diagnostic header, while the inspected value still comes back unchanged.

## Examples

### One name, two destinations for the result

```telos
let render = || {
  let print = |n| "local " + String(n)
  print(3)
}

let line = render()
print(line)
```

**Expected standard output**

```text
local 3
```

The inner call returns a `String`. The outer call writes it once. Replacing the inner call with the console intrinsic would introduce an early write and change the type of `line`. The [shadowing fixture](../../telos-core/tests/fixtures/language/printing/custom_debug_and_shadowing.telos) combines this check with a custom debug implementation.

### Selectors, separators and terminators

```telos
print()
print("hello", 42, true)
print("a", "b", 3, separator: " | ", terminator: "!\n")
print("joined", terminator: ":", flush: true)
print("end")

let items = (1, 2, 3)
print(***items, separator: ",")
```

The [console arguments fixture](../../telos-core/tests/fixtures/language/printing/console_arguments.telos) expects the following standard output, including the first empty line.

```text

hello 42 true
a | b | 3!
joined:end
1,2,3
```

The empty call emits `"\n"`. Flushing `"joined:"` makes those bytes available without adding a newline. The next call completes the line. The final call expands the tuple into individual arguments before applying the separator.

### Get text without writing it

```telos
from universe.io import format...

let line = format("a", 2, true, separator: "/", terminator: "!")
let empty = format()
print("[" + empty + "] [" + line + "]")
```

**Expected standard output**

```text
[] [a/2/true!]
```

Only the last call writes. `format()` produces the empty string, whereas `print()` emits its default newline. The [writer fixture](../../telos-core/tests/fixtures/language/printing/format_and_writers.telos) checks this distinction.

### Inspect a value in the middle of a computation

```telos
let mut count = 0
let once = || {
  count = count + 1
  42
}

let amount = dbg(once())
let (number, valid) = dbg(1, true)
print(amount, number, valid, count)
```

**Expected standard output** is `"42 1 true 1\n"`. Standard error receives one diagnostic for `once()` and one for each of `1` and `true`. The final count distinguishes inspecting an already evaluated value from reevaluating the expression to print it. The [debug fixture](../../telos-core/tests/fixtures/language/printing/debug_taps.telos) checks the count and the returned values.

### Inspect the family itself

The [Telos parser package](../../packages/telos-parser/src/main.telos) uses the following pattern to ask whether the one-argument selector belongs to the family.

```telos
from universe.callable import Family
from universe.selector import Selector

let printFamily: Family<_> = &print
let selector = Selector.parse(#print(_))
print(printFamily.spec.pattern.matches(selector.unwrap))
```

Taking the reference does not write anything. The last line is the console call. Its expected result on standard output is `true`. A keyword expansion at the call site would still need a way to give this program an inspectable family value.

## Rationale and alternatives

The historical rationale identifies two costs of `System.print`. A prelude binding removes the need for an explicit receiver in source. An intrinsic removes the ordinary receiver send on the direct execution path. Keeping the declarations in the Universe lets the checker, editor and compiler agree on the target.

Consider two alternatives against the collector example. A keyword would keep the call short, but would require additional rules for shadowing and `&print`. A normal forwarding function would respect scope and support references, but could retain the receiver send inside the wrapper. Neither alternative explains all three behaviors as directly as resolving a family and specializing its registered entries. These comparisons are present-day analysis.

## Consequences

The Universe declarations, snapshot family table and compiler registry must agree. A missing selector can leave a name visible while making a particular call or family reference unusable. A tool that treats every `print` token as a prelude reference will misidentify the collector.

Adding another prelude family changes the set of names available in every module. Reconsider the five-name boundary when an operation needs the same ubiquity and a review of lookup conflicts supports it. Helpers used only to construct text can remain explicit imports.

## Evidence and limits

The 2027-01-01 source review used `d4be6cac8`. Concurrent scheduler edits to `System` leave its console surface unchanged. Constructor and guard changes in the checker do not alter the printing checks cited here.

| Boundary | Evidence | Finding |
| --- | --- | --- |
| Declaration | [Console source](../../packages/universe/src/io/console.telos) and [`PreludeFamilyMap`](../../telos-semantic/src/prelude.rs) | Fifteen intrinsic declarations include the auxiliary functions. Five names map to the console module. |
| Snapshot | [Canonical image initialization](../../telos-semantic/src/canonical_image.rs) | `initialize_from_snapshot` checks that each required family is present and nonempty. |
| Resolution | [`synthesize_unqualified_call` and `try_resolve_prelude_family_call`](../../telos-semantic/src/checker/expression.rs) | The checker considers nearer bindings before selecting a console callable. [`ConsoleIntrinsicRegistry`](../../telos-semantic/src/console_intrinsic.rs) keys operations by `CallableId`. |
| Direct call | [`try_compile_console_intrinsic`](../../telos-core/src/compiler/lib/expr.rs) | Direct arguments can use `InvokeIntrinsic`. Spreads, computed labels and some nonliteral options require `InvokeIntrinsicPack`. |
| Family value | [`MakeAssociatedFamily` lowering](../../telos-core/src/compiler/lib/associated.rs) and [indirect execution](../../telos-core/src/vm/send.rs) | The family descriptor carries intrinsic targets. The [VM](../../telos-core/src/vm/console_intrinsic.rs) uses dynamic site metadata for indirect `dbg`. |

The [`universe.io` export list](../../packages/universe/src/io/.telos) includes `format` and `pformat`. The console specification also names `universe.text` as an import source. Its [current export list](../../packages/universe/src/text/.telos) exposes the traits and omits both functions. The examples use `universe.io`.

The sources and fixture expectations were inspected without executing them. They establish no timing measurement or allocation bound for arbitrary call shapes.

## History

[Archived TDR-0112](../decisions-old/accepted/0112-prelude-printing-intrinsics.md) was accepted on 2026-12-22. It specified a temporary deprecation period for `System.print` and `System.write` followed by removal. The [current System declaration](../../packages/universe/src/system.telos) contains neither operation.

## References

- [Console printing §§1–4](../spec/lang/printing/console-printing.md#1-global-prelude-vs-auxiliary-surface) defines the five families, lookup and return values. [Module functions §31](../spec/lang/callables/functions.md#31-native-and-intrinsic-module-functions) governs intrinsic declarations.
- [TDR-0003](./0003-display-and-debug-traits.md) explains which representation each argument requires.
- [TDR-0004](./0004-paired-runtime-io-and-pretty-printing.md) explains destination selection and flushing.
- [TDR-0005](./0005-interpolation-fusion-and-lint-foundation.md) covers direct interpolation and the release warning on `dbg`.
