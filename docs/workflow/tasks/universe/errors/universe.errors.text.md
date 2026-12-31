---
ticket_code: T0262
status: planned
priority: P1
work_unit: T7
gate: G7
wave: 1
decisions: [D2, D3, D4, D10, D11]
depends_on: [T0260]
---

# Return accurate UTF-8 and scalar parse failures through all text entry points

Planned · P1 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D2, D3, D4, D10, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Verify disclosure and reporting](universe.errors.disclosure.md).

## Scope

Replace lossy failure construction at the first strict decoder with preserved byte evidence. Keep scalar parse failures separately catchable and keep optional, strict and lossy APIs distinct.

## Implementation

1. Carry validUpTo and errorLength through the native Bytes.rawUtf8 signature, bootstrap metadata, both Utf8Error constructors and the public callers. Separate guest decoding failure from a host allocation or boxing failure.
2. Build the Int, Float and Bool products before discarding parser state. Preserve radix, target identity, optional index compatibility, reason and available position. Audit numeric text failures at native conversion boundaries.
3. Share only proven group membership. For text coordinates count UTF-8 bytes from zero and lines and code points from one. Keep binary byte ranges separate. Exercise Result return, get and a callback that must raise.

## Acceptance criteria

- [ ] Bytes `C3 A9 FF` yield `validUpTo = 2` and `errorLength = Some(1)`. Mutating the input after failure leaves the captured fields unchanged. Truncated `E2 82` yields `validUpTo = 0` and an absent length. Valid, Option and replacement-character paths retain their contracts.
- [ ] Invalid radix, invalid digit, empty input, invalid Boolean spelling, invalid Float literal and out-of-range input have distinct expected results where supported. A Float-only handler misses an integer failure.
- [ ] The strict caller receives the original product before a raise. The callback and the returning caller report the same prefix, code and hint. Neither host output nor Debug echoes rejected input.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Run decoder unit vectors, both public caller paths and the imported parsing fixtures with a non-ASCII prefix and multiline input. Save raw field assertions separately from diagnostic snapshots.

## References

- Telos source · [`text/.telos`](../../../plans/universe/errors/source/universe/src/text/.telos) · [`text/errors.telos`](../../../plans/universe/errors/source/universe/src/text/errors.telos) · [`collection/bytes.telos`](../../../plans/universe/errors/source/universe/src/collection/bytes.telos) · [`string.telos`](../../../plans/universe/errors/source/universe/src/string.telos) · [`int.telos`](../../../plans/universe/errors/source/universe/src/int.telos) · [`float.telos`](../../../plans/universe/errors/source/universe/src/float.telos) · [`bool.telos`](../../../plans/universe/errors/source/universe/src/bool.telos)
- Telos tests · [`errors/scenarios.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos) · [`errors/experience.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Guest fixtures · [`strictOptionAndLossyDecodingAgreeOnTheSameInput`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L29) · [`writerReceivesOneDiagnosticAndOneTerminalNewline`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L44)
- Rust reference · [`native.rs · utf8`](../../../plans/universe/errors/source/rust/src/native.rs#L10) · [`native.rs · Utf8Error`](../../../plans/universe/errors/source/rust/src/native.rs#L6) · [`native.rs · TextPosition`](../../../plans/universe/errors/source/rust/src/native.rs#L18) · [`native.rs · box_result`](../../../plans/universe/errors/source/rust/src/native.rs#L87) · [`runtime.rs · native_decode_is_strict_and_keeps_byte_offsets`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L30) · [`recipes.rs · real_utf8_attribute_projects_both_live_and_frozen_reports_from_the_decoder`](../../../plans/universe/errors/source/rust/tests/recipes.rs#L228)
- Integration points · [`telos-core/src/primitive/bytes.rs`](../../../../../telos-core/src/primitive/bytes.rs) · [`telos-core/src/primitive/string.rs`](../../../../../telos-core/src/primitive/string.rs) · [`telos-core/src/primitive/int.rs`](../../../../../telos-core/src/primitive/int.rs) · [`telos-core/src/primitive/float.rs`](../../../../../telos-core/src/primitive/float.rs) · [`telos-core/src/primitive/boolean.rs`](../../../../../telos-core/src/primitive/boolean.rs) · [`packages/universe/src/text/errors.telos`](../../../../../packages/universe/src/text/errors.telos) · [`packages/universe/src/collection/bytes.telos`](../../../../../packages/universe/src/collection/bytes.telos)
- Design and evidence · [preserve the evidence at the decoder](../../../plans/universe/errors/end-to-end.md#preserve-the-evidence-at-the-decoder) · [return the error to a caller](../../../plans/universe/errors/end-to-end.md#return-the-error-to-a-caller) · [adapt a callback that must return a string](../../../plans/universe/errors/end-to-end.md#adapt-a-callback-that-must-return-a-string) · [class ledger](../../../plans/universe/errors/migration.md#class-ledger)
