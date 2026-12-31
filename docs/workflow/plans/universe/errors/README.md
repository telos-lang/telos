# Errors in Telos

**Design RATIFIED · 11 of 11 decisions · 2026-12-30 (UTC+04)**

The [decision register](decisions.md#ratification-register) records the approved contract, tradeoffs and proof obligations. The [reference implementation](source/README.md) includes the Universe sources, Rust crate, parser patch and checks. [DIAG001.C1.P2](../../../../implementation/DIAG001-result-error-surface/C1-result-errors/CHECKPOINT.md) is in progress. The [walkthrough](../../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md) separates prior-image results from private compiler and VM checks. [Current behavior](current-state.md) remains the reference for existing programs.

A parser should be able to return a precise failure, a service should be able to add context, and a CLI should be able to print it once with a useful next step. The value should survive all three layers. A handler that needs the original byte offset should read a field, even after someone translates the message.

## The error experience

```telos
from universe.diagnostic.attributes import error

export data WireError {
  @error("needed \(needed) bytes, found \(remaining)")
  UnexpectedEof(needed: Int, remaining: Int)

  @error("expected magic \(expected:#010x), got \(actual:#010x)",
         code: "E_WIRE_002", help: "check protocol v3 and big-endian framing")
  BadMagic(expected: Int, actual: Int)
}
```

One annotation per message. A product takes the same annotation on its declaration. A sum opts in through its cases. A missing case is a diagnostic. The editor checks fields and format specifiers as the author types. No separate type marker, per-field annotations, or independent code and help annotations are needed.

Suppose `readHeader()` returns `Result<Header, WireError>`. An application can retain the concrete error while explaining what it was doing.

```telos
fn load() -> Fallible<Header> {
  readHeader().withContext(|| { "reading the handshake" })
}

match load() {
  Result::Ok(header) => useHeader(header)
  Result::Error(report) => eprintError(report)
}
```

With `expected = 0x54454c4f` and `actual = 42`, the expected plain stderr output is

```text
error[E_WIRE_002]: reading the handshake
  caused by: expected magic 0x54454c4f, got 0x0000002a
  help: check protocol v3 and big-endian framing
```

`report.find<WireError>()` can still recover the original failure. `eprint(error)` prints just its display text. `throw error` and `error.raise()` initiate the same terminating guest raise. Neither prints anything. An uncaught raise reaches the same report formatter at the host boundary.

[Follow one invalid byte from the decoder to stderr](end-to-end.md) to see how this works with an existing Universe API. The example compares a CLI that accepts a Result with a plugin that requires a String. Both callers can inspect the same byte offset. Only the plugin needs to raise.

Examples omit application helpers and unrelated imports. Ratification leaves compiler sources, Universe, accepted specifications, artifacts and tickets unchanged.

## Which operation should I reach for?

| Caller intent | Recommended spelling | What happens |
|---|---|---|
| Ordinary absence | `Option<T>`, `okOrElse` when absence gains meaning | Caller supplies the error lazily |
| Expected, classifiable failure | `Result<T, E>` and `match` | Exhaustive recovery with the concrete payload |
| Pass a result along | `map`, `mapErr`, `andThen`, or `?` (G8) | Only the failure branch returns early with `?` |
| Collect independent validation failures | `Validation<T, E>` | Accumulate using its own rules |
| Explain a failure at an application boundary | `Fallible<T>`, `withContext`, `withHelp` | Keep the error and add a reporting frame |
| Stop an operation that has no useful local recovery | `throw e` or `e.raise()` | Same witness, same guest transfer, `Never` |
| Convert a result into a raise | `result.get()` where `E` conforms to `Error` | Raise the original value |
| Assert an invariant while extracting a value | `result.expect("why this must succeed")` | Raise structured `UnwrapError` on the wrong case |
| Recover from a guest raise | `try … on … catch … ensure` or `work.on(…)` | Catch the top value by type, run cleanup once |
| Return a caught failure | `work.attempt()` or `work.attemptRaised()` | Choose the payload or the entire occurrence |
| Report once | `eprintError(report)`, `formatError(report)` | Print to stderr or return text for a chosen sink |

For each public operation, document which failures are returned, which are raised and which exits belong to the host. A single expected condition gets one channel. Calling `get()` marks a deliberate change of channel.

## Translating the initial draft

| Draft | Ratified form | Reason |
|---|---|---|
| `@errortype` + `@code` + `@error` + `@help` | `@error("…", code: "…", help: "…")` | Keep the message and recovery advice in one place |
| `@source inner: E` | `cause: #inner` on the recipe | One field reference that the editor can resolve and rename |
| `@from` | `convert: true` on a single-payload error | Consent to one checked conversion also selects the cause |
| `@error.transparent` | `@error.forward` | Forward presentation and preserve typed inspection |
| `@errortype(customDisplay: true)` | Bare `@error` or metadata-only `@error(…)` plus `impl Display` | The implementation itself states the formatting choice |
| `ensure(condition, …)` | `check(condition, …)` and explicit propagation | Avoid a fourth meaning of ensure next to cleanup, contract checks and validation |
| `report.is<ManifestError>()` | `report.has<ManifestError>()` | Searching causes and testing the current value are different operations |
| `Block#attempt` | Typed `work.attempt()` and `work.attemptRaised()` | Preserve the existing Function entry and let callers choose trace retention |

## Reading order

| Document | Review question |
|---|---|
| [Reference source and checks](source/README.md) | How do I assemble the package, run the Rust tests and inspect the compiler interfaces? |
| [Current behavior and authority](current-state.md) | What do source, decisions and specifications actually say? |
| [Design decisions](decisions.md) | Which alternatives did we consider, what did we adopt and what must implementation prove? |
| [Declaring an error](declarations.md) | How do templates, causes, transparent cases, conversions, generic witnesses and classes work? |
| [Handling and propagation](handling.md) | What happens on each return, raise, catch, cleanup and asynchronous exit? |
| [Reporting and language assistance](reporting.md) | Which message, hint and trace reach each sink, and what does the editor know? |
| [One failure through two callers](end-to-end.md) | Can an existing decoder keep its public contracts while preserving the byte offset through cleanup, capture and reporting? |
| [Five worked examples](examples.md) | How do the five supplied designs read with the ratified surface? |
| [Universe migration](migration.md) | Where does each existing class, data error, untyped constructor and broad signature go? |
| [Source inventory](inventory.md) | Which source files, tests and downstream classes need a compatibility review? |
| [Implementation sequence](implementation.md) | Which owner changes first, what can ship together, and where must work stop? |
| [Acceptance matrix](verification.md) | Which checks distinguish a working design from a plausible demo? |

## First implementation proof

Start with the [behavior baseline and specification changes](implementation.md#t1-baseline-and-specification-changes). The [first experiment](verification.md#first-experiment) takes one existing structured `TypeError` through a typed handler, a catch-all, cleanup, capture and rendering in both source and artifact execution. Include a legacy class and a fatal fault as controls. This tests the risky boundary before relying on annotation generation or moving 31 subclasses.

[Telos specifications](../../../../spec/README.md) govern current behavior. This folder is a planning workspace. The [implementation sequence](implementation.md) identifies the historical owners and the records required when execution is commissioned.
