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
commit flag. A partial literal or required decimal scan reports the point at
which it failed and marks the failure committed. A caller composing several
scans must also propagate commitment when earlier scans consumed input.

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
the whole input must match. Invalid offsets and invalid scanner arguments
produce uncommitted failures. `TextSpan.slice` returns `None` for invalid or
non-scalar-aligned bounds.

`ByteSet` stores ranges, byte strings, and unions as immutable descriptions.
Range membership takes constant time; a byte-string membership test scans its
contents, and a union tests its branches. This keeps construction inexpensive
when the parser runs during static evaluation.

The [HTTP URL example](examples/http-url/) demonstrates a small, intentionally
restricted grammar and a static data result. It is not a full URL parser or an
implementation of a URL standard.

## Focused checks

From the repository root, using a built repository-local Archon:

```sh
target/debug/archon test --toolchain . --manifest-path packages/parse-kernel/Archon.toml
target/debug/archon run --toolchain . --manifest-path packages/parse-kernel/tests/projects/static-consumer/Archon.toml
target/debug/archon run --toolchain . --manifest-path packages/parse-kernel/tests/projects/http-url-static/Archon.toml
```

The first command runs the scanner tests. The second checks static and runtime
results for the same input. The third checks a cross-package example, including
valid and invalid input; it prints eight `true` lines on success.
