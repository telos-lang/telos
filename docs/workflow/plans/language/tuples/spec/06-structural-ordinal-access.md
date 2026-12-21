# Structural ordinal Tuple access

**Status:** Draft normative proposal  
**Depends on:** `01-canonical-tuple-value-semantics.md`, `05-tuple-type-member-algebra.md`
**Owns:** Ordinal syntax, lexical disambiguation, fixed-coordinate admission and diagnostics.

## Purpose

This document defines the dot-ordinal syntax and semantics for statically proven Tuple component access.

Given:

```telos
let t = ("a", "b", other: "c")
```

the language supports:

```telos
t.0
t.1
t.2
```

with exact component types and direct structural lowering.

## Syntax

After `.`, a non-negative decimal ordinal may denote a structural Tuple property.

The ordinal grammar is deliberately narrower than the general numeric-literal grammar:

```text
ordinal := "0" | nonzero-decimal-digit decimal-digit*
```

It has no sign, radix prefix, decimal point, exponent, or numeric suffix. Parse digit magnitude losslessly before any bounded coordinate conversion. An ordinal outside an implementation's encodable coordinate range must be rejected explicitly, never truncated; an impossible ordinal is a source error under the shape proof. This representation constraint does not change the abstract Int lookup calculus. Dot ordinals are therefore stable structural coordinates rather than arbitrary numeric expressions.

### Lexical disambiguation from leading-dot Float literals

The current lexer recognizes `.5` as a leading-dot Float literal before the parser sees a `Dot` token. Therefore `t.0` cannot be implemented only by extending `parse_property_name`; the lexical layer must distinguish a postfix ordinal from a leading-dot Float.

The Stable Tuples rule is context sensitive only at the token-boundary level:

- when `.` followed by decimal digits occurs in postfix-continuation context after an expression-ending token in the same logical statement, lex it as property-dot plus ordinal;
- when the same bytes occur where an expression may begin, `.5` retains its existing leading-dot Float meaning;
- a statement-terminating newline ends postfix-continuation context, so `value\n.5` does not become `value.5`;
- operators/openers that require a following expression likewise keep `.5` as a Float, e.g. `x + .5`.

The lexer already carries token/newline state for continuation handling; the implementation may add a dedicated postfix-eligibility bit rather than asking the lexer to understand Tuple types.

The parser then distinguishes ordinal property syntax from ordinary selector/property syntax.

The current AST stores `GetPropertyExpr.property` as a `String`; Stable Tuples must generalize that representation or introduce a dedicated ordinal-access AST node. Conceptually:

```rust
enum PropertyKey {
    Named(String),
    Ordinal(u32),
}
```

The exact AST type name is implementation-defined.

An ordinal is never converted into a getter selector string such as `"0"`.

## AST and parser propagation

The current `GetPropertyExpr` carries `property: String`, and postfix parsing assumes a named property may immediately participate in method-type-argument and method-call parsing. Introducing an ordinal property key therefore requires all consumers to branch on the key kind rather than stringify the ordinal.

In particular:

- ordinal access cannot acquire method type arguments;
- ordinal access cannot become an ordinary method call selector;
- assignment rewriting may construct `SetPropertyExpr` only from a named property; `t.0 = value` must be rejected as assignment to immutable/non-assignable structural state rather than converted into a numeric setter;
- record-construction/path extraction may treat only named properties as path segments; an ordinal property is never a declaration/path name;
- trailing-closure attachment may convert only named properties into method calls; an ordinal property cannot become a method merely because a closure follows it;
- every existing `Expr::GetProperty` consumer must branch on property-key kind rather than assume a `String`;
- source ranges must retain the exact digit span for diagnostics;
- AST normalization/printing and source indexing must preserve ordinal syntax;
- interpolation-synthesized named getters remain named-property nodes and are unaffected;
- optional-send syntax is not implicitly extended to ordinal access by this specification.

The parser should construct the ordinal form directly after lexical disambiguation; it must not round-trip through a String selector.

## Domain

Dot-ordinal access is defined for statically recognized Tuple receivers.

It is not a general mechanism for sending numeric getter names to arbitrary objects.

For a non-Tuple receiver, `value.0` is a type/semantic error rather than a dynamic send.

## Coordinate

The ordinal uses Tuple's canonical total order.

For:

```telos
("a", "b", other: "c")
```

the coordinates are:

```text
0 → first positional entry
1 → second positional entry
2 → labeled entry #other
```

Labeled entries therefore participate in ordinal access.

## Exact result type

Only when the receiver type proves a guaranteed fixed lane-relative component at ordinal `I`, the result type is exactly:

```text
ReceiverType::At<I>
```

For example:

```telos
let t: (Int, String, ready: Bool) = ...
```

gives:

```text
t.0 : Int
t.1 : String
t.2 : Bool
```

The result is not widened to `Tuple::Element`.

## Open Tuple types

Dot-ordinal access is permitted only when the receiver type establishes the addressed component unambiguously.

The semantic analyzer consumes the shared lookup facts from `25-tuple-lookup-and-slice-shape-calculus.md`. `At<I>` alone is not structural authority: a union of possible components may normalize to one payload type without establishing one fixed coordinate.

A fixed prefix may still be projected through an open tail:

```telos
value: (Int, *: String)
value.0
```

is exactly Int.

An ordinal hidden behind an open positional remainder may be indeterminate.

For example, if the number of preceding values is not statically known, the checker must not guess which fixed labeled entry occupies a total-order index.

An indeterminate ordinal structural projection is rejected as a structural access. The programmer may use explicit runtime indexing when dynamic behavior is intended.

## Bounds

A provably out-of-range ordinal is a compile-time error.

For:

```telos
t: (Int, String)
```

`t.2` is invalid.

The compiler must not lower a provably invalid dot-ordinal into a runtime bounds check.

## Negative indexes

Dot-ordinal syntax does not include negative indexes.

```text
t.-1
```

is not an ordinal property.

Negative indexing is supported by the explicit integer access contract in spec 13, such as `t[-1]`.

This keeps dot-ordinal syntax a stable static structural coordinate.

## No behavioral dispatch

A successful dot-ordinal access must not require:

- selector interning;
- selector lookup;
- method-table dispatch;
- `doesNotUnderstand`;
- generic subscript dispatch;
- user-visible lookup bounds checking (defensive executable validation remains required by 09);
- runtime label lookup.

The semantic analysis resolves the ordinal using spec 25's fixed-slot proof to the exact lane-relative Tuple slot (`Positional(i)` or `Labeled(i)`) and result type. For a union, all inhabited applicable alternatives must authorize the same coordinate; equal payloads alone do not suffice. For a closed mixed Tuple, an ordinal addressing a labeled entry canonicalizes to the same `Labeled(i)` slot used by named access.

## Virtual-product interaction

When the receiver is an active scalar-replaced Tuple, `t.I` should lower directly to the corresponding scalar/local slot.

No Tuple object is created merely to project it.

For:

```telos
let t = (expensiveA(), expensiveB())
use(t.0)
```

the optimizer must preserve evaluation semantics of the constructor but may keep both results in scalar slots and load slot 0 directly.

## Materialized Tuple interaction

For an ordinary materialized Tuple, the compiler emits a dedicated or equivalent exact product-slot projection.

The final design should prefer a Tuple-specific operation such as:

```text
GetTupleSlot { lane, index }
```

rather than a runtime type-discriminating generic product operation when the checker has proven Tuple.

## Slice/view interaction

If the receiver is a Tuple slice/view, the runtime implementation translates the checked view-relative lane coordinate to the backing root coordinate in O(1).

No copy or rematerialization is required.

## Metadata-backed interaction

If the receiver is a metadata-backed Tuple, ordinal access may reify only the addressed metadata element.

The Tuple as a whole need not be materialized.

## Diagnostics

Diagnostics should report Tuple structure and the invalid/indeterminate ordinal.

They should distinguish:

- provably out of bounds;
- receiver is not Tuple;
- coordinate is indeterminate because of an open lane.

The diagnostic should not describe a missing getter named `0`.

## Source tooling

Source indexing, IDE hover, and semantic inspection should expose the projected component type and logical coordinate.

No synthetic callable declaration is necessary for the ordinal property.

## Conformance examples

```telos
let a = (1, "x")
a.0        // Int
a.1        // String

let b = (1, name: "x")
b.0        // Int
b.1        // String

let c: (Int, *: String) = ...
c.0        // Int
```

Tests must also lock the lexical boundary: `.5` remains a leading-dot Float at expression start and after expression-requiring operators/openers, while `tuple.0` in postfix context parses as ordinal access. A statement-terminating newline must prevent the preceding expression from capturing a following leading-dot Float.

A lowering test should prove that generated bytecode for the closed Tuple cases contains no ordinary Invoke at the access site.

### Postfix chain qualification

In a postfix ordinal token context the decimal digits must terminate before the next property dot, rather than being rescanned as a decimal Float. Thus t.0.1 is two structural accesses; t.0.call(...) invokes the projected callable through its ordinary callable interface. Keep 1.0 as a numeric literal, and .5 in expression-start context. Preserve the ordinary language statement/continuation and whitespace rules; no optional ordinal access is added by this feature. Test the distinct token/AST forms and immutable assignment diagnostics before publishing structural evidence.
