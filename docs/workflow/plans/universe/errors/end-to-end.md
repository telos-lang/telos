# From an invalid byte to one useful diagnostic

A deployment tool reads the bytes `C3 A9 FF` from a manifest. The first two encode `é`. The third is invalid. A caller needs the offset **2** to highlight the bad byte. A user needs to know which file to fix. The decoder knows the offset and the application knows the file. Each supplies its part once.

Use this integration test for the first [Universe migration wave](implementation.md#t7-migrate-families-in-waves), after the [TypeError experiment](verification.md#first-experiment). Both paths below are independent of postfix `?` and G8. The examples describe target behavior.

## Preserve the evidence at the decoder

The [native decoder](../../../../../telos-core/src/primitive/bytes.rs) discards the Rust error in `bytes_raw_utf8`. Its `None` result satisfies the public [Bytes.utf8 contract](../../../../spec/universe/collection/Bytes.md). [String.fromUtf8](../../../../../packages/universe/src/string.telos) then substitutes `Utf8Error(0, Option<Int>::None)`. The [text contract](../../../../spec/universe/text.md) requires the actual valid prefix and the length of the invalid sequence when known. The existing [parsing_and_formatting fixture](../../../../../telos-core/tests/core/language/strings_text_model.rs) checks `isErr` on an input that fails at byte zero. It cannot detect this loss.

Keep [both existing constructors](../../../../../packages/universe/src/text/errors.telos) and the [public text export](../../../../../packages/universe/src/text/.telos). Add a checked positional forwarding route for the labeled data constructor. Use the following target declaration for the migration fixture. Verify the new wording and code against existing clients and the package code index before publication.

```telos
from universe.diagnostic.attributes import error

@error("invalid UTF-8 sequence at byte \(validUpTo)", code: "E_TEXT_UTF8",
       help: "check the input encoding")
export data Utf8Error(validUpTo: Int, errorLength: Option<Int>)
```

1. Change the internal [Bytes.rawUtf8](../../../../../packages/universe/src/collection/bytes.telos) result to `Result<String, Utf8Error>` in the matching source and native image. Decode once. Construct the public data error using the native decoder's `valid_up_to()` and `error_len()`. Copy the two facts before releasing the borrow on the byte storage. An incomplete final sequence has no known length. [Rust Utf8Error](https://doc.rust-lang.org/std/str/struct.Utf8Error.html)
2. Keep `String.fromUtf8` input normalization and forward the strict result. Implement `Bytes.utf8` as `self.rawUtf8.ok` using the existing [Result projection](../../../../../packages/universe/src/result.telos). Leave both lossy operations alone. Check the cost of constructing and discarding a failure on the Option path. Keep invalid list elements on the existing argument-validation path.
3. Verify bootstrap order, native type construction, the [generated surface](../../../../../telos-native-surface/src/generated.rs), [primitive inventory](../../../../../telos-core/tests/core/object_model/invariants.rs) and source-denied execution together. Reuse the internal selector. If early bootstrap cannot construct the typed result, resolve that dependency before changing the primitive. A fabricated location or a second validation pass over mutable bytes would violate the design.

| Input bytes | Strict result | `Bytes.utf8` | Lossy text |
|---|---|---|---|
| `C3 A9` | `Ok("é")` | `Some("é")` | `é` |
| `C3 A9 FF` | `Error(Utf8Error(2, Some(1)))` | `None` | `é` followed by U+FFFD |
| `C3 A9 E2 82` | `Error(Utf8Error(2, None))` | `None` | `é` followed by U+FFFD |

Mutate the buffer after decoding. The saved offset, length and rendered message must stay unchanged. No error retains the buffer or includes its contents in a diagnostic.

## Return the error to a caller

```telos
from universe.collection.bytes import Bytes
from universe.diagnostic.report import (Context, Fallible)
from universe.diagnostic.render import (eprintError..., formatError...)
from universe.text import Utf8Error

fn readManifestText(_ bytes: Bytes) -> Fallible<String> {
  String.fromUtf8(bytes)
    .withContext(|| { "reading deploy.toml" })
    .withHelp("save deploy.toml as UTF-8 and retry")
}

fn validate(_ bytes: Bytes) -> Int {
  match readManifestText(bytes) {
    Result::Ok(text) => validateText(text)
    Result::Error(report) => {
      eprintError(report)
      if report.has<Utf8Error>() { 2 } else { 1 }
    }
  }
}
```

Assume `validateText` is the application's next step. Invalid input skips it. The code remains owned by Universe. The outer hint wins because it names the file. The command returns `2` and writes the following text once to plain stderr, including a final newline.

```text
error[E_TEXT_UTF8]: reading deploy.toml
  caused by: invalid UTF-8 sequence at byte 2
  help: save deploy.toml as UTF-8 and retry
```

There is no stdout output, raise site or trace. Removing `.withHelp(…)` restores the decoder's hint. `report.find<Utf8Error>()` recovers the same fields with either hint. `eprint(report)` would show only `reading deploy.toml`. `formatError(report)` returns the three lines without writing anything or appending a newline.

## Adapt a callback that must return a String

Suppose a plugin accepts a zero-argument callback returning `String` and permits guest raises. The adapter can choose `get()` at that boundary. The outer caller wants a report with the origin if the callback fails.

```telos
from universe.collection.bytes import Bytes
from universe.diagnostic.report import (Context, Fallible, Report)
from universe.text import Utf8Error

fn readThroughPlugin(_ bytes: Bytes) -> Fallible<String> {
  let decode = || { String.fromUtf8(bytes).get() }
  let run = || {
    try {
      invokePlugin(decode)
    } on Utf8Error error, raised {
      markInvalidByte(error.validUpTo)
      raised.rethrow()
    } ensure {
      releaseLease()
    }
  }
  run.attemptRaised()
    .mapErr(|raised| { Report.fromRaised(raised) })
    .withContext(|| { "reading deploy.toml" })
}
```

For this fixture `invokePlugin` calls its argument once and returns its text. The marker and cleanup return Unit. Neither prints. The final `try` in the closure supplies its [result](handling.md#handlers), so success delivers the plugin's String. On invalid input, expect the marker to receive `2`, then release the lease once, then capture the same occurrence. The caller can inspect `report.raised` and choose the sink.

| Change one operation | Observable difference |
|---|---|
| Expand `.get()` to a match that uses `throw error` or `error.raise()` on failure | Same typed handler, same payload, fresh origin at the written raise |
| Replace `.get()` with `.unwrap` | `UnwrapError` reaches capture. The narrower handler misses. The original error is inspectable as a cause |
| Replace `raised.rethrow()` with `throw error` | The report now points to the handler's new raise |
| Add a final `catch error { "fallback" }` | The outer catch recovers the rethrow. Cleanup runs, then capture returns `Ok("fallback")` |
| Have cleanup raise a separate release error | The release error wins. Inspect the original through `raised.displaced`. Cause search and primary help exclude the displaced failure |
| Replace capture and mapping with `run.attempt()` | Context retains the concrete error. The original occurrence is discarded |

## What the tools can verify

In the first example, hover on `validUpTo` inside the string should say that it is a byte count. Rename follows the component binding. The code lookup for `E_TEXT_UTF8` leads to this declaration. The editor can display the authored hint without running the decoder. On `.get()`, show the failure type that can escape. On `.unwrap`, show the wrapper and explain why `on Utf8Error` will miss that extraction failure. Offer the change to `.get()` for review when the bound holds.

At G7 compare source, edited snapshots and a consumer denied the provider source. Assert both payload fields, handler order, report lookup, absence or presence of an occurrence, and separate output buffers. Change just the decoder hint. The overridden command output stays byte-identical while the unoverridden output and editor preview update. These observations test whether all three consumers use the same declaration.
