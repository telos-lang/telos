# `universe.text`

This package provides UTF-8 text views and utilities, including `Substring`,
`TextPattern`, `TextCursor`, `StringBuilder`, `TextWriter`, `Split`, `Lines`,
`LineMap`, and `SourceLocation`. It also defines the `Text` protocol and
errors for UTF-8 decoding and numeric parsing.

Byte offsets and character iteration are separate concepts. A substring
retains its source; `LineMap` maps source offsets to line and column
coordinates.

```telos
from universe.text import Substring, StringBuilder, LineMap
```

The source-visible string and text contract is specified in
[`text.md`](../../../../../../../spec/universe/text.md).
