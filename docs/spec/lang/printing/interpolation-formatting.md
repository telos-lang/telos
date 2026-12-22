# String Interpolation Formatting & Sink Fusion

> **Future Location:** `docs/spec/lang/printing/interpolation-formatting.md`
> **Status:** Ratified Normative Specification (Display lowering + sink fusion in Phase 5; `:spec` grammar in Phase 6)

## 1. Overview

Telos string interpolation (`"Hello, \(name)!"`) unifies onto the same `Display`/`Debug` traits and `InvokeIntrinsic` machinery as `print`, `eprint`, `dbg`, and `pprint`. This eliminates intermediate `String` concatenations (`+`), retires legacy `Object#toString` interpolation desugaring, introduces compile-time-verified format specifiers (`\(pi:.2)`, `\(id:#06x)`, `\(u:#?)`), and enables **zero-allocation sink fusion** when an interpolated string is passed directly to `print`, `eprint`, or `TextWriter#write`.

## 2. Formal Grammar & Parser Disambiguation

### 2.1 EBNF Grammar

```ebnf
interpolated_string := '"' ( string_text | escape_seq | interpolation_hole )* '"'
interpolation_hole  := "\(" expr ( ":" format_spec )? ")"

format_spec := alignment? sign? "#"? "0"? width? ( "." precision )? fmt_type?

alignment   := fill? ( "<" | "^" | ">" )
fill        := <any Unicode scalar except ')', '\n', '\r'>
sign        := "+" | "-"
width       := [1-9] [0-9]*
precision   := [0-9]+
fmt_type    := "?" | "x" | "X" | "b" | "o" | "e" | "E"
```

- Raw string literals do **not** process `\(` interpolation holes.
- Escaping a literal `\(` inside a normal string uses `\\(`.
- Nested interpolated strings are permitted inside `expr` (`"outer \("inner \(x)")"`).

### 2.2 Top-Level Colon Disambiguation Rules
Inside `\(` ... `)`, the parser tracks delimiter nesting depth for `(...)`, `[...]`, `{...}`, and nested string literals:
1. A `:` at **nesting depth > 0** belongs to the expression (e.g., `\(User(id: 1, name: "Ada"))` or `\({a: 1})` has **no** format specifier).
2. A double colon `::` at depth 0 is an associated path lookup (`\(Option::None)` or `\(ColorMode::Auto:?)` where only the trailing single `:` starts `format_spec`).
3. The **first single `:` at nesting depth 0** terminates `expr` and begins `format_spec`.
4. Any expression that itself contains a bare `:` at depth 0 must be parenthesized (`\((expr):>10)`), whereas colons inside `(...)`, `[...]`, or `{...}` (such as `\(User(id: 1))` or `\({a: 1}:#?)`) are already at depth > 0 and never collide.
5. `format_spec` contains no unquoted interior whitespace; unrecognized characters emit a `SyntaxError` pointing at the exact byte offset inside the hole.

## 3. Compile-Time Trait Binding & Flag Legality Matrix

### 3.1 Specifier -> Trait Mapping

| `fmt_type` | Alternate `#` | Required Trait | Semantics |
| :--- | :---: | :--- | :--- |
| *(omitted)* | **Illegal** | `Display` | Standard `Display::format`. Precision `.N` on `Float` formats `N` fixed fractional digits; on `String`/`Display`, truncates to at most `N` Unicode scalars. |
| `?` | No | `Debug` | Single-line uncolored `Debug::debugFormat`. |
| `?` | Yes (`#?`) | `Debug` | Multi-line uncolored pretty `Debug::debugFormat` (`PrettyOptions.plain`, `indent: 2`, `width: 80`). |
| `x` | Optional (`0x`) | `LowerHex` | Lowercase hexadecimal; `#` prepends `0x`. |
| `X` | Optional (`0X`) | `UpperHex` | Uppercase hexadecimal; `#` prepends `0X`. |
| `b` | Optional (`0b`) | `Binary` | Binary; `#` prepends `0b`. |
| `o` | Optional (`0o`) | `Octal` | Octal; `#` prepends `0o`. |
| `e` | **Illegal** | `LowerExp` | Lowercase scientific notation (`3.14e0`). |
| `E` | **Illegal** | `UpperExp` | Uppercase scientific notation (`3.14E0`). |

### 3.2 Flag Compatibility Matrix

| Flag | Default `Display` | `Float` `.N` / `e` / `E` | `Int` (`x`/`X`/`b`/`o`) | `Debug` (`?`/`#?`) | Non-Numeric `Display` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **`alignment` (`<`, `^`, `>`)** | Yes | Yes | Yes | Yes | Yes |
| **`width` (`N`)** | Yes | Yes | Yes | Yes | Yes |
| **`sign` (`+`, `-`)** | Numeric only | Yes | Yes | Compile error | Compile error |
| **Zero-pad (`0`)** | Numeric only | Yes | Yes | Compile error | Compile error |
| **Alternate (`#`)** | Compile error | Compile error | Yes (`0x`/`0X`/`0b`/`0o`) | Yes (`#?` pretty) | Compile error |
| **Precision (`.N`)** | `Float` or `String` | Yes (fractional digits) | Compile error | Compile error | Truncates scalars |

## 4. Exact Formatting Rules & Numeric Edge Cases

1. **Width & alignment**:
   - Width is measured in Unicode scalar count (`charCount`).
   - Default fill is `' '` (ASCII space).
   - Default alignment is right (`>`) for numeric types (`Int`, `Float`, `Number`) and left (`<`) for all other types.
   - Center alignment (`^`) places the extra pad character on the **right** when total padding is odd (e.g., `"\("a":^4)"` -> `" a  "`).
   - If formatted length `>= width`, output is never truncated by `width`.
2. **Sign & zero-padding**:
   - `+` prepends `+` to non-negative finite numbers (including `+0.0`); `-` is the default (sign only for negative numbers, including `-0.0`).
   - `0` zero-padding places sign (`+`/`-`) and alternate prefix (`0x`, `0X`, `0b`, `0o`) **before** the zeros:
     - `"\(255:#06x)"` -> `"0x00ff"`
     - `"\(-7:04)"` -> `"-007"`
   - If an explicit alignment (`<`, `^`, `>`) is also given alongside `0`, explicit alignment overrides `0`-padding (`"\(7:0>4)"` uses `'0'` as fill character).
3. **IEEE 754 `Float` edge cases**:
   - Rounding for `.N` fixed-point and scientific notation uses **IEEE 754 round-half-to-even**.
   - Negative zero preserves its sign: `"\((-0.0):.2)"` -> `"-0.00"`.
   - Non-finite values (`NaN`, `Infinity`, `-Infinity`) **never receive zero-padding** (they space-pad to `width`): `"\(Float::nan:05)"` -> `"  NaN"`, `"\(Float::infinity:+06)"` -> `"  +inf"` / `"+Infinity"` (consistent with `Float::Display`, i.e., `"Infinity"` / `"-Infinity"` / `"+Infinity"`).
4. **`Dynamic` holes**:
   - `\(d)`: Runtime `Display` -> `Debug` -> VM structural fallback.
   - `\(d:?)` / `\(d:#?)`: Runtime `Debug` -> VM structural fallback.
   - `\(d:x)` / `\(d:.2)` / etc.: Runtime conformance check for the required trait; raises a catchable `TypeError` if the runtime value does not conform.

## 5. Zero-Allocation Sink Fusion Rules

### 5.1 Standalone Interpolation
`"User \(u) scored \(score:.2)%"` evaluates `u`, then `score` onto `vm.stack` and executes a single `InvokeIntrinsic(FormatInterpolated)`, streaming literal slices and formatted holes into a stack-local `Vec<u8>` and allocating **one** `Object::Str`.

### 5.2 Eligible Fusion Sites
When an interpolated string literal is passed directly as an argument to:
1. Unshadowed prelude `print("...\(x)")`
2. Unshadowed prelude `eprint("...\(x)")`
3. `TextWriter#write("...\(x)")` (where receiver statically conforms to `TextWriter`)

The compiler **fuses** the interpolation directly into `PrintFused`, `EprintFused`, or `WriteFused`:
- **Zero intermediate `Object::Str` allocation**.
- Evaluation order is strictly preserved: all hole expressions evaluate left-to-right before any formatting or sink write occurs.
- If a hole expression raises an error, zero bytes are emitted to the sink.
- Re-entrancy and GC safety match `console-printing.md` §6 (hole values stay rooted on `vm.stack` until formatting completes into a stack-local buffer).

## 6. Compile-Time Diagnostic Examples

| Condition | Code | Message Template |
| :--- | :--- | :--- |
| Malformed format spec | `syntax.invalid_format_spec` | `invalid format specifier '<spec>' in string interpolation` |
| Missing trait for spec | `type.missing_conformance` | `type '<T>' does not conform to '<Trait>' required by format specifier ':<spec>'` |
| Illegal flag for spec/type | `type.invalid_format_flag` | `format flag '<flag>' is not supported for type '<T>' with specifier ':<spec>'` |
| Bare colon inside unparenthesized expr | `syntax.invalid_format_spec` | `invalid format specifier ...; wrap expressions containing ':' in parentheses '\((...))'` |
