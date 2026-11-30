# Collection and product literal surface

**Status:** source-reviewed migration, 2026-11-30. Homogeneous sequence
selection is owned by [Sequence Literals](sequence-literals.md); structural
product identity is owned by [Recognized products](../product/recognized-products.md).
The parser evidence is telos-ast/src/parser.rs (parse_record_literal,
parse_map_literal, parse_range, parse_paren_or_tuple).

| Syntax | Meaning |
| --- | --- |
| `[1, 2]` | Context-selected homogeneous sequence |
| `(1, 2)`, `(1,)`, `()` | Ordered Tuple; the empty Tuple is Unit |
| `{name: value}`, `{}` | Unordered Record, including its empty form |
| `Map {name: value}` | Explicit Map literal head |
| `Map<String, Int> {[key]: value}` | Explicit generic Map head and computed key |
| `#{1, 2}` | Set literal syntax |
| `a..b`, `a..=b` | Range with exclusive or inclusive upper bound |

A single parenthesized expression without a comma or label is grouping.
A bare brace group that is neither the empty Record nor a labeled Record
is a lexical block. A Map literal is distinguished by its explicit head;
a bare key denotes a Symbol and a computed key is bracketed. Both Record
and Map support labeled expansion with double asterisks. The Range tier
is non-associative; a lower or exclusive upper bound may be absent, but
an inclusive operator requires an upper bound. The old description of
Set and Range syntax as reserved/inactive and of bare braces as Map
literals is retired. Parsing alone does not certify every semantic
construction path.

See the library contracts for [Map](../../universe/collection/Map.md),
[Set](../../universe/collection/Set.md), [Range](../../universe/collection/Range.md),
and [Tuple and Record typing](../typing/tuple-and-record-typing.md).
