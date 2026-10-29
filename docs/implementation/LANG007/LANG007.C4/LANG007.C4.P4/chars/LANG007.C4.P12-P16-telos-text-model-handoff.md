---
id: LANG007.C4.P12-P16
kind: implementation-handoff
title: "LANG007.C4.P12–P16 Telos Text Model Substrate Handoff"
status: COMPLETE
completion: COMPLETE
verification: FOCUSED_TESTED
recorded_against_revision: 11084cd9630ee77a2886f7847c210ca0a6042b47
recorded: 2026-10-08
branch: main
---

# LANG007.C4.P12–P16 — Telos Text Model Substrate Handoff

## 1. Executive Summary & Active Context

This handoff documents the completed, verified, and merged state for the Telos Text Model substrate (`LANG007.C4.P12–P16`).

- **Repository:** `aureat/telos-lang`
- **Active Branch:** `main`
- **Consolidated Revision:** `11084cd9` (`merge: consolidate Telos text model implementation`)
- **Status:** `COMPLETE / COMPLETE / FOCUSED_TESTED`

The entire text model across all 10 planned tasks has been implemented, tested, formatted, linted, and merged into `main`.

---

## 2. Established Architecture & Stable Invariants

1. **UTF-8 Boundary Safety**:
   - `String.isCharBoundary(byteOffset:)` and `String.scalarIndex(byteOffset:)` natively validate UTF-8 boundaries. Slicing with invalid boundaries raises standard panics without risking malformed UTF-8 representation.
   - Slicing strings (`text[start..end]` or `text.slice(start, end)`) yields non-allocating `Substring` views referencing the original buffer.

2. **Text & TextPattern Protocols**:
   - `Text` encapsulates shared string/substring properties (`length`, `isEmpty`, `isCharBoundary`, `chars`, `bytes`).
   - `TextPattern` defines `matchAt(text, start) -> Option<Int>`.
   - Pattern search (`contains`, `find`, `findLast`, `startsWith`, `endsWith`, `split`, etc.) dispatches polymorphically for `Char`, `String`, and `Substring`.

3. **Allocation-Efficient String Processing**:
   - `StringBuilder` aggregates text chunks in memory and constructs final strings in linear time via the host `String.rawJoin` native primitive (`PrimitiveKey { owner: UniverseKey::String, side: NativeDispatch::Class, selector: "rawJoin(_)" }`).
   - `Iterable.join(separator:)` and `List.join(separator:)` leverage `rawJoin` to avoid quadratic heap re-allocations.

4. **Decomposition & Parsing**:
   - Lazy iterators `Split`, `SplitWhitespace`, and `Lines` implement `CanonicalIterable` and `CanonicalIterator`.
   - Tooling classes `TextCursor` (cursor-based UTF-8 scanning) and `LineMap` (binary-search O(log L) `SourceLocation` line/col coordinate lookup) are fully available in `universe.text`.
   - `String.fromUtf8` / `String.fromUtf8Lossy` and typed target parsers `Int.parse`, `Float.parse`, `Bool.parse` return standard `Result` types with corresponding error variants in `universe.text`.

5. **Native Surface Authority**:
   - 411 native primitive declarations registered in `telos-native-surface/src/generated.rs`. Verified clean with `cargo run -p telos-native-surface-gen -- --root . --check`.

---

## 3. Key Files & Exports

- **Universe Scalar Modules:**
  - `telos-core/core/universe/src/scalar/string_index.telos` (`StringIndex`)
  - `telos-core/core/universe/src/scalar/string.telos` (String core operations, slice, search, trim, split, join)
  - `telos-core/core/universe/src/scalar/char.telos` (`Char.repr`, casing, `TextPattern` conformance)
  - `telos-core/core/universe/src/scalar/number.telos` (`Int.parse`, `Float.parse`, `Int.toString(radix:)`)
  - `telos-core/core/universe/src/scalar/bool.telos` (`Bool.parse`)
- **Universe Text Modules (`universe.text`):**
  - `telos-core/core/universe/src/text/substring.telos` (`Substring`, `Split`, `SplitWhitespace`, `Lines`)
  - `telos-core/core/universe/src/text/traits.telos` (`Text`)
  - `telos-core/core/universe/src/text/patterns.telos` (`TextPattern`)
  - `telos-core/core/universe/src/text/builder.telos` (`StringBuilder`)
  - `telos-core/core/universe/src/text/writer.telos` (`TextWriter`)
  - `telos-core/core/universe/src/text/cursor.telos` (`TextCursor`)
  - `telos-core/core/universe/src/text/line_map.telos` (`LineMap`, `SourceLocation`)
  - `telos-core/core/universe/src/text/errors.telos` (`Utf8Error`, `IntParseError`, `FloatParseError`, `BoolParseError`)
- **Runtime Native Primitives:**
  - `telos-core/src/primitive/string.rs` (`rawEquals`, `rawFindSlice`, `rawRFindSlice`, `rawJoin`)
  - `telos-core/src/primitive/int.rs` (`rawToStringRadix`, `rawParse`)
  - `telos-core/src/primitive/number.rs` (`rawParse`)
- **Tests:**
  - `telos-core/tests/core/language/strings_text_model.rs` (E2E integration suite)
