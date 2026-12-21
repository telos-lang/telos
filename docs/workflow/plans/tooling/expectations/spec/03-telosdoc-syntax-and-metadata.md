# TelosDoc syntax and metadata

**Depends on:** 00. **Owns:** directive grammar, lexical payloads and metadata.

Ordinary TelosDoc remains Markdown with existing param, typeparam, returns, raises and see semantics. Extend the directive parser, not the executable expression parser, for expectation directives. Module docs use //!; local/declaration docs use ///. Recognize directives only at the existing directive boundary, not inside ordinary fenced Markdown examples, inline code, strings, or issue URLs.

~~~ebnf
DirectiveHead = "@" Identifier { "." Identifier } ;
Expectation = "@expect" { "." Identifier } [ Arguments ] Payload ;
Arguments = "(" [ LabeledArgument { "," LabeledArgument } ] ")" ;
LabeledArgument = Identifier ":" OptionValue ;
~~~

Unqualified @expect aliases @expect.value. Names are case sensitive. Dotted segments select a registered namespace; parentheses configure the chosen contract. Canonical spellings:

| Namespace | Payload |
| --- | --- |
| value | restricted structural pattern |
| value.static | restricted static product pattern |
| type | independently resolved canonical type |
| type.runtime | independently resolved canonical runtime type |
| type.binding | independently resolved binding type |
| class | canonical class reference |
| stdout | string |
| stderr | string, only when independently captured |
| diagnostic | exact diagnostic code string |
| error | runtime-language error identity/message contract |
| tuple.lookup.presence | checked presence category |
| tuple.lookup.slot | checked fixed coordinate or explicit None |

~~~telos
/// @expect 42
/// @expect.type Int
/// @expect.type.runtime Int
/// @expect.class Int
40 + 2
~~~

Options use namespace-specific schemas, not arbitrary executable expressions. Initial options: value(tolerance: nonnegative finite numeric literal), stdout/stderr(exact: Bool), diagnostic(severity: error|warning, phase: parse|semantic|compile, message: String), error(type: TypeReference) as defined in 07. Unsupported options, duplicates, malformed payloads, unknown namespaces and invalid target kinds are verification errors. No catch-all reflective path syntax. Keep domain extensions explicit and versioned.

Use ordinary Telos literal tokenization for single-line strings and structural patterns; expected types use the actual type grammar. A triple-quoted doc string spans contiguous documentation lines of the same kind. Strip the comment prefix plus its optional single formatting space, then remove only common structural indentation of nonblank payload lines. Opening and closing delimiter lines contribute no content; join interior lines with LF. Preserve relative indentation, blank lines, and spaces within payload content. An explicit final empty interior line denotes a terminal LF. The initial block form is literal (no interpolation and no escape expansion); a single-line escaped string permits exact byte/text control. Delimiter must be on its own line after opening directive; an embedded closing delimiter requires quoted escaped representation. Do not normalize interior line breaks beyond the defined doc block line separator; use escaped string for CRLF and exact edge cases.

~~~telos
/// @expect.stdout """
/// Hello
/// Telos
/// """
System.print("Hello\nTelos")
~~~

A multiline argument list may continue within the same contiguous documentation block; parser balances delimiters and quoted strings without executing payload. Require complete consumption and retain directive/payload spans. A directive-looking line inside a multiline literal is content. No attachment across a blank source line separating doc blocks.

## Messages and descriptive metadata

~~~telos
/// Verifies the eviction policy.
/// @issue [memo.key_churn](https://...)
@test
fn eviction() -> Unit {
  /// @expect 4936
  /// @msg Every overflow must evict exactly one entry.
  memo.stats.evictions
}
~~~

@issue takes a Markdown link, retaining label and destination; repeatable, no network fetch, no registration or identity effect. @msg is Markdown text attached to the immediately preceding expectation in the same doc block; no orphan, duplicate or cross-block association. It supplements the structured mismatch, never changes the comparison. @note is optional descriptive Markdown, with no operational effect; existing @see remains unchanged. Descriptions belong to ordinary prose. Tags, timeouts, skip and isolation are language attributes, not TelosDoc alternatives.

A normal compile recognizes well-formed expectation syntax as documentation without executing/validating semantic payloads against the subject. Existing doc syntax diagnostics remain intact; expectation-specific failures are reported under verification and must not alter source language acceptance. Syntax retention must not manufacture semantic evidence. Do not include expected results in ordinary semantic type identity. Existing source hashing may still invalidate on comments.

## Compatibility

Canonical grammar is dotted only in new source. The existing Stable Tuples spellings @expect(type), @expect(runtimeType), @expect(staticValue), @expect(tuple.lookup.presence), @expect(tuple.lookup.slot) are migration inputs, not competing permanent spellings. Convert deterministically to @expect.type, @expect.type.runtime, @expect.value.static and corresponding dotted Tuple names. A temporary explicitly selected compatibility reader may support historical fixtures; never silently fall back after malformed new syntax. Existing docs not using expectations are unchanged.
