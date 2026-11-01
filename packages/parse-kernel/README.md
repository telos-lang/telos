# parse-kernel

`parse-kernel` supplies byte-oriented scanner operations that can run both at
runtime and during Telos static evaluation. Use it to build parsers that return
ordinary immutable Telos data, such as values produced from literal strings.
The package does not require parser objects, escaping closures, or a parser
native in the compiler.

Offsets and spans count UTF-8 bytes. A span is a half-open interval into its
source; it does not retain the source. Byte scanning can stop inside a
multibyte scalar. Materializing a span as a `String` requires both endpoints to
be valid scalar boundaries, as required by `String.byteSlice`.

This package is separate from [`parse`](../parse/README.md), whose `Rule`
values support dynamic, closure-based parser composition. Higher-order const
combinators and full URL conformance are outside this kernel's current scope.

## Scanning

Import `Text`, `ByteSet`, `TextSpan`, and `ParseStep` from `parse_kernel`.
A scanner takes a source string and a starting byte offset. Success carries a
value and the next offset; failure carries a structured `ParseError` and a
commit flag. A primitive mismatch remains recoverable even when its error
points beyond the starting offset. Inspection alone does not consume input.

`ParseControl.afterProgress(step, start, current)` propagates a later step and
commits its failure when an earlier successful step advanced from `start` to
`current`. `ParseControl.commit(step)` commits a failure; `attempt(step)` makes
it recoverable again without changing the error. Both leave success unchanged.
A choice retries from the original offset only after a recoverable failure.
To implement a cut, apply `commit` to the subsequent parser result; the helper
does not store state across successful steps. Repetition must reject successful iterations
that do not advance; empty literal and zero-width numeric scans are legal
primitives.

`ParseError.expecting` creates an error with one structured expectation.
`merge` keeps the furthest error; ties merge distinct expectations in
left-to-right order and retain the left context. `withContext` pushes an outer
frame, preserving inner frames and suppressing adjacent duplicates. Contexts
and expectations are immutable data.

```telos
from parse_kernel import ParseStep, Text

const scan = Text.decimal("007tail", 0, 1, 3)
const value = match scan {
  ParseStep::Success(number, _) => number
  ParseStep::Failure(_, _) => 0
}
```

`Text.byte` and `Text.literal` match exact bytes. `takeWhile` and `takeWhile1`
recognize bytes in a `ByteSet` and return a span; `fixedDecimal` and `decimal`
parse ASCII digits; `hexadecimal` scans bounded hexadecimal digits; `end` checks
for trailing input. The maximum digit count is
a scan bound: it leaves additional digits for the next scanner. Use `end` when
the whole input must match. Invalid offsets, byte values, numeric bounds, and
byte-set ranges raise `ArgumentError`: they describe parser misuse rather
than a grammar mismatch. `byteAt` is an optional lookup and returns `None`
for an out-of-range offset. `TextSpan.slice` returns `None` for invalid or
non-scalar-aligned bounds.

`ByteSet` stores ranges, byte strings, and unions as immutable descriptions.
Range membership takes constant time; a byte-string membership test scans its
contents, and a union tests its branches. This keeps construction inexpensive
when the parser runs during static evaluation.

The [HTTP URL example](examples/http-url/) demonstrates a small, intentionally
restricted grammar and a static data result. It is not a full URL parser or an
implementation of a URL standard.

## Static evaluation cost

The HTTP fixture includes a 33-byte path (52-byte URL) and checks both static
and runtime results. In focused probes with the same example, a 49-byte path
passed, while 65-, 129-, and 257-byte paths each exceeded the evaluator's
10,000-step limit during lowering. These observations are specific to this
parser and toolchain; they do not establish a general input-size limit. Further
work needs evaluator cost measurements before changing the byte-set representation
or adding scanner primitives.

## Focused checks

From the repository root, using a built repository-local Archon:

```sh
target/debug/archon test --toolchain . --manifest-path packages/parse-kernel/Archon.toml
target/debug/archon run --toolchain . --manifest-path packages/parse-kernel/tests/projects/static-consumer/Archon.toml
target/debug/archon run --toolchain . --manifest-path packages/parse-kernel/tests/projects/http-url-static/Archon.toml
packages/parse-kernel/scripts/check-invalid-config.sh
```

The first command runs the scanner tests. The second checks static and runtime
results for the same input. The third checks a cross-package example, including
valid and invalid input. The script checks that an invalid scanner offset
produces a `static.raise` diagnostic.
