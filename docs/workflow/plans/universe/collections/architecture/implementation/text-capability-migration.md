# Text / ContiguousText migration for segmented text

## Problem

Current `Text` requires:

```telos
asSubstring -> Substring
```

`Substring` is explicitly a zero-copy contiguous view into one String.

This makes contiguous representation a hidden requirement of every Text and prevents Rope from conforming honestly.

## Proposed capability split

### General Text

```telos
trait Text {
  type Chars
  type Bytes

  byteCount -> Int
  isEmpty -> Bool
  charCount -> Int
  chars -> Self::Chars
  utf8 -> Self::Bytes
}
```

### ContiguousText

```telos
trait ContiguousText
  where Self |= Text
{
  asSubstring -> Substring
}
```

`String` and `Substring` conform to both.

Rope conforms to Text after its streaming chars/utf8 iterators are implemented.

## Existing consumer audit

The current repository use of `asSubstring` through generic Text is narrow:

- `TextCursor` converts non-Substring Text to `source.asSubstring`;
- `LineMap` does the same;
- String itself uses its own `asSubstring` extensively;
- Substring is already contiguous.

This makes the migration tractable but not purely additive: TextCursor/LineMap semantics must be redesigned.

## TextCursor options

### A — generic byte/char iterator cursor

Cursor stores a Text-specific iterator and logical offsets.

Pros: general.

Cons: random retreat/peek and stable byte offsets may be harder.

### B — associated View type

Text exposes a generalized view type capable of slicing/navigating.

Pros: expressive.

Cons: larger trait redesign and generic complexity.

### C — separate cursors

Keep existing `TextCursor` for ContiguousText; introduce RopeCursor/SegmentedTextCursor.

Pros: smallest migration.

Cons: duplicated higher-level algorithms.

Preferred planning direction: first retarget existing TextCursor to `ContiguousText`, then design a general streaming cursor only when Rope/parser/editor consumers need it. Do not force an over-general cursor API prematurely.

## LineMap

LineMap construction fundamentally scans text once and does not require one contiguous view.

It should be generalized to consume Text bytes/chars directly.

This is a good first consumer proving general Text usefulness.

## Pattern/search APIs

Many String/Substring pattern APIs take Substring today.

Do not make Rope automatically participate until a segmented search strategy exists.

Possible future design:

- TextPattern over general byte/char cursor;
- Rope search traversing chunks without flattening;
- specialized fast contiguous path for String/Substring.

## Compatibility

Changing `Text` conformance surfaces may affect reflective/protocol dispatch.

Specification and tests must verify:

- String remains Text;
- Substring remains Text;
- methods previously generic over Text that need asSubstring become generic over ContiguousText;
- reflective type tests update predictably;
- no accidental broadening of APIs that assume contiguous byte indexing.

## Compiler opportunities

A capability split can improve optimization:

- ContiguousText statically authorizes direct raw byte access/slice specialization;
- general Text preserves streaming abstraction;
- Rope's chunk iterator can specialize separately.

## Ratification

This is a core Universe trait contract change and remains R004 until formally accepted.
