---
id: TDR-0005
title: "Check formatting and issue warnings before fusing output"
status: accepted
basis: existing-rule
decided: "2026-12-22"
recorded: "2027-01-01"
updated: "2027-01-01"
summary: "Check each format against its expression and warn at resolved uses. Combining interpolation with a write must preserve evaluation order, failures and diagnostics."
topics: ["interpolation", "intrinsic lowering", "deprecation", "lints"]
authority: ["../spec/lang/printing/interpolation-formatting.md", "../spec/lang/printing/deprecation-and-lints.md"]
related: ["TDR-0002", "TDR-0003", "TDR-0004"]
origin: "archived TDR-0115"
evidence_revision: "d4be6cac8d14bdfd7665a40ec6ba1b7fe2c4d765"
---

# TDR-0005 — Check formatting and issue warnings before fusing output

## Decision

**Check each interpolation expression while its source and type are available.** If the compiler combines formatting and writing into a single operation, that operation must preserve the order of evaluation, the effects of failure and the diagnostics a caller would receive. This optimization is called *fusion*.

Issue migration warnings at the resolved use site. A deprecated declaration and a prelude `dbg` call retained in a release or unchecked build each produce a warning. Both keep their original behavior.

## Context

Consider `print("id=\(next():#06x)")`. After converting the result of `next()` to decimal text, a printer can no longer tell whether its original type supported hexadecimal formatting. Writing `id=` as soon as the literal is available introduces another problem. If `next()` fails, the output already contains the first part of a line.

The migration from the old conversion method raised a similar question about missing information. The expression `value.toString` can resolve to a deprecated getter or to the default getter provided by `Display`. A spelling-based warning would flag both. Waiting for an ordinary method call at runtime could miss operations the compiler had already replaced with intrinsics.

## Rules

### Locate the format inside a string

A hole is the `\(expression)` part of an interpolated string. In `\(expression:spec)`, the first single colon at the outer level begins the format. The parser tracks nested parentheses, brackets, braces and strings. Colons inside those constructs stay in the expression. A double colon always stays with the associated path.

| Source fragment | Expression | Format |
| --- | --- | --- |
| `\(User(id: 7))` | `User(id: 7)` | Default |
| `\(ColorMode::Auto:?)` | `ColorMode::Auto` | `?` |
| `\("a:b":>5)` | `"a:b"` | `>5` |
| `\((price * quantity):.2)` | `(price * quantity)` | `.2` |

Parenthesize an expression that needs its own bare outer colon. Raw strings do not process interpolation holes. In an ordinary string, `\\(` escapes the start of a hole.

### Check type and flags independently

The format has the shape `[[fill]align][sign][#][0][width][.precision][type]`. Parsing determines whether a suffix is well formed. Semantic checking determines whether the expression supports that representation and its flags.

| Suffix | Requirement | Effect |
| --- | --- | --- |
| Omitted | `Display` | User-facing text |
| `?` or `#?` | `Debug` or permitted fallback | Single-line or expanded inspection, both uncolored |
| `x`, `X` | `LowerHex`, `UpperHex` | Hexadecimal digits, with a radix prefix when `#` is present |
| `b`, `o` | `Binary`, `Octal` | Binary or octal digits, with an optional prefix |
| `e`, `E` | `LowerExp`, `UpperExp` | Scientific notation |

Width is a minimum measured in Unicode scalars. A value wider than the field keeps all its characters. For numeric zero padding, the sign and radix prefix precede the zeros. Precision can limit string length or set the number of fractional digits on a float. An integer rejects precision.

A `Dynamic` hole defers the required conformance check until execution. Ordinary display and debug requests follow the [dynamic rules in TDR-0003](./0003-display-and-debug-traits.md#the-caller-chooses-the-representation). A numeric request with an incompatible runtime value must raise a catchable `TypeError`.

### Preserve evaluation when combining operations

1. Evaluate every hole once, from left to right. Finish all hole expressions before formatting any of their results.
2. Keep the results rooted during formatting. Interleave literal text and formatted values in source order.
3. Return a string for a standalone expression. For an eligible direct output call, send the completed bytes to the selected destination.
4. If a hole fails, omit the outer write. Preserve effects that earlier expressions already produced.

The [fusion rule](../spec/lang/printing/interpolation-formatting.md#5-zero-allocation-sink-fusion-rules) requires eliminating the intermediate Telos string when a literal feeds the unshadowed prelude `print` or `eprint`, or a `write` call on a receiver known to conform to `TextWriter`. A local function named `print` still receives an ordinary string. The current writer implementation has a [documented gap](#evidence-and-limits).

### Attach warnings to the resolved use

| Condition | Diagnostic | Observable behavior |
| --- | --- | --- |
| A reference selects a declaration marked `@deprecated` | `lint.deprecated` at the reference | The original declaration still runs. The replacement is advice. |
| The enclosing declaration or callable is itself deprecated | Suppress that deprecation warning | The deprecated implementation can use other deprecated declarations. |
| A release or unchecked build retains a prelude `dbg` call | `lint.dbg_in_release` at the call | Evaluate arguments, write diagnostics and return the inspected values. |

The attribute accepts `@deprecated`, `@deprecated("message")` or labeled string literals for `message` and `replacement`. Mixing positional and labeled forms or repeating a label is an error. Valid targets include types, aliases, variants, members, fields and module functions. Locals and parameters are illegal targets.

Store the advice with the declaration so that importers and editors can identify deprecated uses across package boundaries. The editor can mark the reference and show the message and replacement on hover. These warnings do not establish a general policy for `@allow`, `@warn`, `@deny`, lint groups or manifest settings.

## Examples

### Separate literal syntax, padding and type requirements

```telos
print("\(255:x) \(255:#06x) \(255:X)")
print("\(10:#b) \(8:#o) \(-7:04) \(42:+05)")
print("\(3.14159:.2) \((-0.0):.2) \(125.0:.2e)")
print("[\("é🙂abc":.2)][\("x":*>4)][\("longer":>2)]")
```

**Expected standard output**

```text
ff 0x00ff FF
0b1010 0o10 -007 +0042
3.14 -0.00 1.25e2
[é🙂][***x][longer]
```

The hexadecimal prefix uses two of the six positions in `#06x`. The minus sign precedes the zeros in `-007`. In the last line, precision limits the first string to two scalars, while width leaves `longer` intact. Compare the [numeric](../../telos-core/tests/fixtures/language/printing/interpolation_numbers.telos) and [text fixtures](../../telos-core/tests/fixtures/language/printing/interpolation_text_and_debug.telos).

### Isolate three different rejections

Treat each line as an independent program.

```telos
print("\(1:z)")
print("\(12:.2)")
print("\("hello":x)")
```

| Line | Phase | Reason and fixture expectation |
| --- | --- | --- |
| 1 | Parser | `z` is outside the grammar. The [malformed suffix fixture](../../telos-core/tests/fixtures/language/printing/negative/malformed_spec.telos) expects `syntax.invalid_format_spec`. |
| 2 | Checker | `.2` parses, but an integer rejects precision. The [invalid flag fixture](../../telos-core/tests/fixtures/language/printing/negative/invalid_format_flag.telos) expects `intrinsic.invalid_option_value`. |
| 3 | Checker | A string lacks `LowerHex`. The [missing witness fixture](../../telos-core/tests/fixtures/language/printing/negative/missing_radix_witness.telos) expects `type.generic.constraint_unsatisfied`. |

Now change only what the checker knows about the value.

```telos
fn render(_ value: Dynamic) -> String = "\(value:x)"
print(render("hello"))
```

The rejection moves to execution. The [dynamic radix fixture](../../telos-core/tests/fixtures/language/printing/negative/dynamic_radix.telos) expects the message `radix format specifier requires an Int` and no standard output. It does not inspect the exception class.

### Compare direct output, a stored string and a writer

```telos
from universe.text.builder import StringBuilder

let mut counter = 0
let next = |name| {
  print(name)
  counter = counter + 1
  counter
}

print("\(next("first")):\(next("second"))")

counter = 0
let text = "\(next("first")):\(next("second"))"
print(text)

counter = 0
let writer = StringBuilder()
writer.write("\(next("first")):\(next("second"))")
print(writer.toString)
```

The [evaluation fixture](../../telos-core/tests/fixtures/language/printing/evaluation_and_fusion.telos) expects this block three times.

```text
first
second
1:2
```

The two calls to `next` must finish before the formatter writes `1:2`. Repeating a hole would change the counter. Writing the first result immediately would put bytes before `second`. The trace detects either error, but cannot tell whether the compiler allocated a temporary string.

### Fail before the outer write

```telos
fn fail() -> Int = 1 ~/ 0
print("never \(fail())")
```

The [failed hole fixture](../../telos-core/tests/fixtures/language/printing/negative/failed_hole.telos) expects division by zero and empty standard output. If an earlier hole had itself printed a line, that complete line would remain visible. Only the outer write is withheld.

### A warning preserves the program

```telos
@deprecated(message: "Use the new formatter.", replacement: "render")
fn oldRender(_ value: Int) -> Int = value

print(oldRender(7))
```

The [deprecation fixture](../../telos-core/tests/fixtures/language/printing/deprecated_formatting.telos) expects `lint.deprecated` at `oldRender` and `"7\n"` on standard output. There is no `render` declaration in this program. An automatic rewrite would break it.

```telos
let subtotal = dbg(6 * 7, label: "subtotal")
print(subtotal + 3)
```

A release build should warn at `dbg`, report the labeled value `42` on standard error and print `45` on standard output. A compiler that removed the entire call would also remove the value used in the addition.

## Rationale and alternatives

The archived decision chose interpolation instead of a separate formatting macro. One expression can serve a stored message, a console call and a writer. Always building a string first would simplify lowering and preserve the trace above. It would also allocate a result solely for an output operation that may already have a buffer.

The same decision deferred general lint configuration. A warning keeps an old program runnable while the author decides how to migrate. Treating every deprecated use as an error would prevent the `oldRender` example from running. Matching names alone would flag legitimate uses of the `Display` getter.

## Consequences

An executable must preserve each hole's format. A semantic artifact must retain deprecation advice by declaration identity. A changed replacement message can invalidate a caller's diagnostic without changing any output bytes.

The [writer interface](../../packages/universe/src/text/writer.telos) accepts `write(_ text: String)`. A custom writer may count calls or retain the string. Sending literals and holes as separate writes would change both observations. A way to deliver the complete buffer in one call would justify revisiting writer fusion.

Removing `dbg` from release builds would require a separate decision about effects and result values. The current warning leaves both observable.

## Evidence and limits

The 2027-01-01 source review used `d4be6cac8`. The inspected examples and fixture expectations were not executed.

| Boundary | Implementation evidence | Limit or discrepancy |
| --- | --- | --- |
| Parsing | [`split_interpolation_format_spec`](../../telos-ast/src/parser.rs) separates the suffix. The parser marks each synthetic `toString` or `toDebug` access with an `InterpolationSiteId` and joins the pieces with `+`. | [`extract_interpolation_template`](../../telos-core/src/compiler/lib/expr.rs) uses the mark to distinguish a hole from an ordinary conversion written by the programmer. |
| Checking | [`validate_interpolation_format_spec`](../../telos-semantic/src/checker/expression.rs) checks known types. | The [specification's diagnostic examples](../spec/lang/printing/interpolation-formatting.md#6-compile-time-diagnostic-examples) name `type.invalid_format_flag` and `type.missing_conformance`. The two semantic fixtures above expect different codes. |
| Lowering | [`try_compile_console_intrinsic`](../../telos-core/src/compiler/lib/expr.rs) selects `PrintFused` for one positional interpolation without a dynamic argument pack. A stream field distinguishes console destinations. | `is_text_writer_write_call` tests a resolved selector and the short owner names `TextWriter` and `StringBuilder`. Those names alone cannot establish conformance for an unrelated type of the same name. |
| Execution | [`execute_console_intrinsic`](../../telos-core/src/vm/console_intrinsic.rs) creates a string for `FormatInterpolated` and emits a buffer for `PrintFused`. | **`WriteFused` still calls `alloc_string_value` before sending `write(_)`.** The writer path therefore retains the intermediate string. `write_value_with_spec` also extracts built-in numeric values directly. Custom numeric formatting and catchable type failures remain unverified. |
| Diagnostics | The [semantic session](../../telos-semantic/src/session.rs) invokes [`emit_use_site_warnings`](../../telos-semantic/src/deprecation.rs). The [console checker](../../telos-semantic/src/checker/expression.rs) emits the release warning. | The language server [tags deprecated references](../../telos-lsp/src/diagnostics.rs) and [adds a callable hover notice](../../telos-lsp/src/backend.rs). This review did not exercise every target or completion ranking. |

The [executable artifact codec](../../telos-core/src/artifact/console_intrinsic.rs) stores hole formats. The [semantic artifact codec](../../telos-semantic/src/artifact/deprecation.rs) stores deprecation metadata. Building a caller with only the dependency artifact available would test whether the warning reaches that caller unchanged.

## History

[Archived TDR-0115](../decisions-old/accepted/0115-interpolation-fusion-and-lint-foundation.md) was accepted on 2026-12-22. It named separate fused operations for standard output and standard error. The current VM uses one operation with a stream field. The original migration targets `System.print` and `System.write` have been removed. The deprecated conversion getter now lives on [`Any`](../../packages/universe/src/any.telos).

## References

- [Interpolation §§2–6](../spec/lang/printing/interpolation-formatting.md) defines grammar, trait requirements and fusion. [Deprecation and lints §§2–4](../spec/lang/printing/deprecation-and-lints.md) defines attribute targets, suppression and editor behavior.
- [TDR-0002](./0002-prelude-printing-intrinsics.md) explains why a local `print` is ineligible for console fusion.
- [TDR-0003](./0003-display-and-debug-traits.md) covers the two general representations. [TDR-0004](./0004-paired-runtime-io-and-pretty-printing.md) describes the write boundary and reentrancy.
