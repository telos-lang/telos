---
id: TDR-0004
title: "The destination determines how the VM prints a value"
status: accepted
basis: existing-rule
decided: "2026-12-22"
recorded: "2027-01-01"
updated: "2027-01-01"
summary: "The VM separates standard output from standard error. Pretty printing resolves width and color for the chosen destination after applying explicit options."
topics: ["runtime I/O", "pretty printing", "terminal capabilities"]
authority: ["../spec/lang/printing/console-printing.md#5-pretty-printer-layout--native-ansi-palette", "../spec/arch/intrinsic-lowering-and-vm.md#4-paired-runtimeio--terminal-metadata-telos-coresrcvmoutputrs"]
related: ["TDR-0002", "TDR-0003", "TDR-0005"]
origin: "archived TDR-0114"
evidence_revision: "d4be6cac8d14bdfd7665a40ec6ba1b7fe2c4d765"
---

# TDR-0004 — The destination determines how the VM prints a value

## Decision

**Choose the destination before laying out the value.** Each VM has separate standard output and standard error streams. Each stream reports whether it is a terminal and, when known, its width. The pretty printer combines those facts with the caller's options.

A caller can supply individual labels for one call or pass a reusable `PrettyOptions` value. Both forms describe the same layout choices.

## Context

A command pipes a report to another program while an operator watches diagnostics on a narrow terminal. With one output stream, an unhandled fiber failure can put an error message in the middle of the report. With two streams but one process-wide terminal setting, the printer can still send escape sequences to the pipe or wrap the diagnostic at the wrong width.

The command also needs a way to change one setting for a single call and to reuse a complete configuration across destinations. Giving each combination of labels its own selector would multiply the number of declarations in each closed function family.

## Rules

### Routing and flushing

| Call or event | Default destination | Behavior |
| --- | --- | --- |
| `print` | Standard output | Join items with a space and append a newline by default. Flush on a terminal newline. `flush: true` forces a flush. |
| `pprint` | Standard output | Append a console newline. Flush on a terminal. |
| `eprint`, `epprint`, `dbg` | Standard error | Flush each call to standard error. |
| Unhandled scheduler failure | Standard error | Report and flush independently of program output. |
| `pformat` | Returned `String` | Omit the console newline. Default to no color. |

The `to:` label redirects `print`, `eprint` and `pprint` to a `TextWriter`. The ordinary printers retain their terminator. A redirected `pprint` writes the formatted text without the extra console newline. `epprint` and `dbg` keep their diagnostic destination.

### Layout options

The native renderer builds a document from the structured debug representation. It measures the unstyled content before emitting ANSI sequences. Changing color alone must preserve the line breaks.

| Option | Default | Effect |
| --- | --- | --- |
| `indent` | `2` | Spaces per nesting level. Zero is valid. |
| `width` | Automatic | Use a positive explicit width, then the chosen stream's width, then 80 columns. |
| `depth` | Unlimited | At the cutoff, display a container summary without descending. |
| `compact` | `false` | Pack multiple items on a line up to the width. See the [implementation discrepancy](#evidence-and-limits). |
| `expand` | `false` | Break containers into one item per line with trailing commas. Takes precedence over `compact`. |
| `sortKeys` | `false` | Sort map entries by key for display. |
| `maxItems` | Unlimited | Keep at most this many entries per container and report how many were omitted. |
| `maxStringLength` | Unlimited | Limit the string in Unicode scalars without splitting a UTF-8 sequence. |
| `color` | `Auto` for console output | Resolve color for the destination. `Always` and `Never` are explicit overrides. |

The three limits may be zero. During descent, a reference to an ancestor at distance `d` produces `<cycle #d>`. A shared child may appear more than once, as shown in [TDR-0003](./0003-display-and-debug-traits.md#a-cycle-and-a-shared-child-require-different-answers).

### Color precedence

Apply the first matching rule.

1. `ColorMode::Always` enables color and `ColorMode::Never` disables it.
2. A nonempty `NO_COLOR` disables color.
3. A nonempty `CLICOLOR_FORCE` other than `0` enables color.
4. `TERM=dumb` disables color.
5. Otherwise use color only when the chosen stream is a terminal.

The renderer uses a 16-color ANSI palette and resets styling after each styled token. A plain string or writer has no terminal of its own.

### Flat labels and reusable configurations

`PrettyOptions` defines the layout fields. The presets are `default`, `compact`, `expanded` and `plain`. Each `.with(...)` call returns a copy with one field changed. A flat `width: 40` corresponds to `.with(width: Option::Some(40))` on a preset. `Option::None` restores automatic width selection.

A `**record` spread contributes labels to the call. Supplying the same key explicitly and through a spread is a duplicate, even if the values agree. Use `.with(...)` to override an existing setting.

For statically known inputs, the checker must reject unknown labels, duplicates, wrong types and out-of-range literals. A dynamic record moves validation to execution. Invalid options must raise `ArgumentError`. Dynamic duplicate keys follow the product rules.

### Evaluation and failure

Evaluate all arguments and option expressions in order before formatting. Keep their values rooted on the VM stack through the write. Assemble the outer call's bytes in a buffer and submit them in one logical write. A nested call can finish before the outer line begins.

If an argument fails, the outer call writes nothing. Earlier side effects survive. Once a host write starts, the host can accept some bytes and then fail. Buffering cannot undo those bytes. The language requires a catchable `IoError` for sink write and flush failures. An uncaught broken pipe at the CLI boundary exits cleanly.

## Examples

### Pipe a report and keep diagnostics separate

```telos
print("id,total")
print(7, 15, separator: ",")
eprint("processed", 1, separator: ": ")
```

**Expected standard output**

```text
id,total
7,15
```

**Expected standard error**

```text
processed: 1
```

Now assume standard output is a pipe, standard error is a 40-column terminal and the environment contains no color overrides.

```telos
let items = ["north", "south", "east", "west", "central", "remote"]
pprint(items)
epprint(items)
```

The first rendering should fit on one plain line at the fallback width of 80. The second should wrap at the narrower destination and style the string tokens. A single global width or terminal flag cannot give both answers.

### Share a policy between a string and a writer

```telos
from universe.io import (pformat..., PrettyOptions, ColorMode)
from universe.text.builder import StringBuilder

let options = PrettyOptions.plain.with(indent: 4).with(expand: true)
let configured = pformat([1, 2], options: options)
let flat = pformat([1, 2], indent: 4, expand: true, color: ColorMode::Never)

let writer = StringBuilder()
pprint([1, 2], options: options, to: writer)

print(configured == flat)
print(writer.toString == configured)
print(configured)
```

**Expected standard output**

```text
true
true
[
    1,
    2,
]
```

The second equality would fail if `pprint` added a console newline to the writer. The [configuration fixture](../../telos-core/tests/fixtures/language/printing/pretty_options_and_destinations.telos) checks the two equalities with a plain writer preset. The [expansion fixture](../../telos-core/tests/fixtures/language/printing/pretty_expansion.telos) checks the indentation and precedence of `expand`.

### Omit entries without losing their count

```telos
from universe.io import (pformat..., ColorMode)

let limits = (maxItems: 2, color: ColorMode::Never)
print(pformat([1, 2, 3], **limits))
print(pformat([[1, 2], [3]], depth: 0, color: ColorMode::Never))
```

**Expected standard output**

```text
[1, 2, ... (+1 more)]
[...]
```

The [spread fixture](../../telos-core/tests/fixtures/language/printing/option_spreads.telos) supplies a record. The [layout fixture](../../telos-core/tests/fixtures/language/printing/pretty_layout_and_limits.telos) exercises the same item limit with a flat label. The depth limit stops before the renderer visits either child.

### Distinguish a misspelling from a computed invalid value

```telos
pprint(1, wdith: 4)
```

The [unknown option case](../../telos-core/tests/fixtures/language/printing/negative/unknown_option.telos) expects `intrinsic.invalid_option_value` during semantic checking and a suggestion to use `width`. No output call runs.

```telos
fn width() -> Int = 0
pprint(1, width: width())
```

The [computed width case](../../telos-core/tests/fixtures/language/printing/negative/dynamic_width.telos) expects a runtime failure containing `width must be >= 1` and empty standard output. The error text alone cannot identify the exception a Telos handler could catch.

### A formatter can print while it runs

```telos
from universe.text.format import Display
from universe.text.writer import TextWriter

class Message { init Self() {} }

impl Display for Message {
  format(_ writer: any TextWriter) -> Unit {
    print("inner")
    writer.write("message")
  }
}

print("before", Message(), "after")
```

The [reentrant display fixture](../../telos-core/tests/fixtures/language/printing/reentrant_display.telos) expects the following order.

```text
inner
before message after
```

Writing `before ` directly to the destination while evaluating the outer call would let `inner` split that line.

## Rationale and alternatives

The historical decision traces stream separation to misplaced failure reports. Giving each stream its own terminal metadata also lets an embedder reproduce a pipe and a terminal in one VM with two independent buffers.

A configuration object alone would keep the selector table small. It would require constructing a preset and a typed optional value for a one-off `maxItems: 2`. Flat labels save that work. Supporting both forms makes agreement between the checker, the native renderer and the Universe declaration a continuing obligation.

## Consequences

A program can compare plain strings in a test while retaining color on its diagnostic terminal. The [printing demo](../../examples/printing-demo/src/main.telos) also demonstrates the reverse choice by forcing color with a preset on both streams. Ignoring the override for a redirected stream would change the captured bytes.

If Telos gains general checking of labeled arguments against a data declaration, reconsider the dedicated handling of `PrettyOptions`. The requirement for separate output streams would survive that change.

## Evidence and limits

The 2027-01-01 review used `d4be6cac8`. Local event-delivery changes leave the failure reporter's stream selection unchanged. The following findings come from source and fixture inspection. No runtime tests were run.

| Boundary | What the source establishes | What remains uncertain or differs |
| --- | --- | --- |
| Routing | [`RuntimeIo` and `BufferedOutput::with_terminal`](../../telos-core/src/vm/output.rs) provide two destinations. [`write_unhandled_scheduler_failures`](../../telos-core/src/vm/mod.rs) uses standard error. The [routing test](../../telos-core/tests/language_corpus/output.rs) expects independent captures. | The [VM executor](../../telos-core/src/vm/console_intrinsic.rs) reads terminal width for pretty calls. Its `dbg` path uses `DynamicDebugFallback` without a terminal width, so narrow-terminal wrapping can differ. |
| Layout | [`render_doc`](../../telos-core/src/value/pretty.rs) measures a document before styling. | Its single-line condition accepts `compact` regardless of width. An overlong list can exceed the width despite the [field description](../../packages/universe/src/io/console.telos). |
| Options | The [label lists](../../telos-semantic/src/console_intrinsic.rs), [literal checks](../../telos-semantic/src/checker/expression.rs) and [field positions in `decode_pretty_options`](../../telos-core/src/vm/console_intrinsic.rs) are separate. [Lowering](../../telos-core/src/compiler/lib/expr.rs) can use `InvokeIntrinsicPack` for a nonliteral flat option. | Reordering two same-typed fields could silently affect typed configurations alone. The static label loop does not establish complete type or spread validation. Some VM failures use `PhError::StrError`. |
| Failure | [Host I/O conversion](../../telos-core/src/error.rs) distinguishes `BrokenPipe`. The [CLI](../../telos-cli/src/lib.rs) calls [`is_broken_pipe`](../../telos-cli/src/error.rs) before rendering an error. | A Telos handler around a failing injected stream or an invalid width would establish whether `IoError` and `ArgumentError` are catchable as specified. |

## History

[Archived TDR-0114](../decisions-old/accepted/0114-paired-runtime-io-and-pretty-printing.md) was accepted on 2026-12-22. It proposed a native Wadler–Lindig layout algorithm and allocation-free flat options. The current implementation builds a document tree and applies a width test. Source inspection alone establishes neither algorithmic equivalence nor an allocation bound.

## References

- [Console printing §§3–6](../spec/lang/printing/console-printing.md#5-pretty-printer-layout--native-ansi-palette) covers option validation, the palette and failure semantics. [VM architecture §§4–5](../spec/arch/intrinsic-lowering-and-vm.md#4-paired-runtimeio--terminal-metadata-telos-coresrcvmoutputrs) describes the two streams and renderer.
- [TDR-0002](./0002-prelude-printing-intrinsics.md) explains which operation a call selects. [TDR-0003](./0003-display-and-debug-traits.md) explains how values supply text and debug structure.
- [TDR-0005](./0005-interpolation-fusion-and-lint-foundation.md) carries the same evaluation and failure guarantees into interpolated writes.
