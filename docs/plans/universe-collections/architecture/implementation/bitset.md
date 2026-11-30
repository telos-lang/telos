# BitSet implementation specification

## v1 representation

Mutable Object with:

```text
words: List<Int>
count: Int
```

Use 63 payload bits per word initially so public behavior does not depend on whether signed Int bit operations expose/sign-extend bit 63.

```text
wordIndex = value ~/ 63
bitIndex  = value % 63
mask      = 1 << bitIndex
```

## Operations

- contains: O(1);
- insert/remove: amortized O(1);
- clear: O(1) logical + List storage release;
- union/intersection/difference: O(max words);
- iteration: O(number of words + members), later accelerated with trailing-zero primitives if available.

## Runtime-assistance decision

Start with List<Int>. Only add packed native word storage if measurement shows List's Value boxing/object overhead is significant.

General numeric primitives such as popcount/countTrailingZeros are acceptable language/runtime additions because they benefit broad integer code.

A native BitSet object implementing set algebra in Rust is not the preferred architecture.

## Persistent peer

Do not add one automatically.

If persistent BitSet is needed, FrozenStorage<Int> gives an obvious immutable representation after C02, but API semantics should be motivated by real use.
