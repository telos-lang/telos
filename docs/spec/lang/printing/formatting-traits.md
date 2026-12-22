# Formatting Traits (`Display`, `Debug`, `DebugFormatter`, and Numeric Formatting)

> **Future Location:** `docs/spec/lang/printing/formatting-traits.md`
> **Status:** Ratified Normative Specification
> **Canonical Module:** `universe.text.format` (re-exported by `universe.text`; `Display` and `Debug` promoted to global prelude via `PreludeTypeMap`)

## 1. Design Philosophy & Scope

Telos cleanly separates three distinct formatting concerns that traditional object-oriented languages conflate under `Object#toString`:

1. **`Display`** — Human-readable, user-facing textual presentation used by `print`, `eprint`, auxiliary `format`, and default string interpolation (`"\(value)"`). Opt-in for user-defined types so internal state, credentials, or opaque runtime handles never leak into user output by accident.
2. **`Debug`** — Unambiguous, developer-facing structural inspection used by `dbg`, `pprint`, `epprint`, auxiliary `pformat`, REPL echo, error tracebacks, and `\(value:?)` / `\(value:#?)`. Driven by a layout- and token-aware **`DebugFormatter`** so every `Debug` type automatically supports indentation, width wrapping, depth cutoffs, compact/expanded layouts, cycle detection, and terminal syntax highlighting.
3. **Radix & Scientific Traits (`LowerHex`, `UpperHex`, `Binary`, `Octal`, `LowerExp`, `UpperExp`)** — Specialized numeric formatting traits backing compile-time interpolation format specifiers (`\(n:#06x)`, `\(x:.2e)`).

All formatting traits stream directly into sink abstractions (`TextWriter` or `DebugFormatter`), avoiding bottom-up intermediate `String` allocations on nested structures.

## 2. Canonical Full Source (`packages/universe/src/text/format.telos`)

```telos
//! Textual formatting protocols: `Display`, `Debug`, `DebugFormatter`,
//! and specialized radix/scientific formatting traits.

from universe.text.writer import TextWriter
from universe.text.builder import StringBuilder
from universe.collections.iteration import Iterable

/// Human-readable, user-facing text formatting.
///
/// Used by `print`, `eprint`, auxiliary `format`, and default string interpolation.
/// User-defined `class`, `data`, and `enum` declarations do not conform to `Display`
/// unless they provide an explicit `impl Display`.
trait Display {
  /// Streams this value's human-readable UTF-8 representation into `writer`.
  format(_ writer: TextWriter) -> Unit

  /// Allocates and returns this value's human-readable `String` representation.
  ///
  /// Conformers only need to implement `format(_)`.
  toString -> String {
    let builder = StringBuilder()
    self.format(builder)
    builder.toString
  }
}

/// Semantic token role emitted by [`DebugFormatter`] for terminal syntax highlighting.
///
/// Uncolored sinks (pipes, files, `StringBuilder`, `ColorMode::Never`) ignore the token
/// classification and emit plain UTF-8 bytes.
data DebugToken {
  TypeName
  FieldName
  String
  Number
  Bool
  None
  Keyword
  Punctuation
  Ellipsis
  CycleRef
  Plain
}

/// Layout-aware, cycle-safe, color-aware structured debug formatter.
///
/// Drives single-line `Debug` (`\(x:?)`, `toDebug`), multi-line pretty `Debug` (`\(x:#?)`),
/// `dbg(...)`, `pprint(...)`, `epprint(...)`, and `pformat(...)`.
trait DebugFormatter {
  /// Writes a single semantic token directly (scalars, opaque markers, literals).
  writeToken(_ text: String, _ token: DebugToken) -> Unit

  /// Begins formatting a nominal type with named fields: `Name(a: 1, b: "x")`.
  struct(_ name: String) -> DebugStruct

  /// Begins formatting a nominal tuple-struct or positional enum variant: `Name(1, "x")`.
  tuple(_ name: String) -> DebugTuple

  /// Begins formatting a bracketed sequence: `[a, b, c]`.
  list() -> DebugList

  /// Begins formatting a braced key-value mapping: `{k: v, ...}`.
  map() -> DebugMap

  /// Begins formatting a set collection: `Set(a, b, ...)`.
  set() -> DebugSet

  /// Returns `true` when formatting in multi-line pretty mode (`pprint`, `epprint`, `#?`).
  isPretty -> Bool

  /// Returns the current 0-based container nesting depth.
  currentDepth -> Int

  /// Returns the configured maximum nesting depth, or `None` if unlimited.
  maxDepth -> Option<Int>
}

/// Structured builder for nominal named-field debug output (`Type(a: 1, b: 2)`).
native class DebugStruct is Object {
  /// Appends a named field whose value is formatted recursively via `Debug`.
  native field(_ name: String, _ value: Debug) -> DebugStruct

  /// Appends a named field with a pre-formatted opaque token (e.g. `"<redacted>"`).
  native fieldToken(_ name: String, _ text: String, _ token: DebugToken) -> DebugStruct

  /// Closes the struct group. Must be called exactly once.
  native finish() -> Unit

  /// Closes the struct group with a trailing `..` omission marker.
  native finishNonExhaustive() -> Unit
}

/// Structured builder for positional tuple-like debug output (`Some(42)` or `(1, 2)`).
native class DebugTuple is Object {
  /// Appends a positional field formatted recursively via `Debug`.
  native field(_ value: Debug) -> DebugTuple

  /// Closes the tuple group. Must be called exactly once.
  native finish() -> Unit
}

/// Structured builder for sequence debug output (`[1, 2, 3]`).
native class DebugList is Object {
  /// Appends one element formatted recursively via `Debug`.
  native entry(_ value: Debug) -> DebugList

  /// Appends all elements from `values` in iteration order.
  native entries(_ values: Iterable<Debug>) -> DebugList

  /// Closes the list group. Must be called exactly once.
  native finish() -> Unit
}

/// Structured builder for key-value mapping debug output (`{"a": 1, "b": 2}`).
native class DebugMap is Object {
  /// Appends one key-value pair formatted recursively via `Debug`.
  native entry(_ key: Debug, _ value: Debug) -> DebugMap

  /// Closes the map group. Must be called exactly once.
  native finish() -> Unit
}

/// Structured builder for set debug output (`Set(1, 2, 3)`).
native class DebugSet is Object {
  /// Appends one element formatted recursively via `Debug`.
  native entry(_ value: Debug) -> DebugSet

  /// Closes the set group. Must be called exactly once.
  native finish() -> Unit
}

/// Developer-facing structural representation.
///
/// Automatically derived for `data` and `enum` declarations. Plain `class` declarations
/// may implement `Debug` explicitly or rely on the VM structural debug fallback.
trait Debug {
  /// Emits this value's structured debug representation into `formatter`.
  debugFormat(_ formatter: DebugFormatter) -> Unit

  /// Allocates and returns a single-line, uncolored debug `String`.
  toDebug -> String {
    __debugToString(self)
  }
}

/// Lowercase hexadecimal integer formatting (`\(n:x)`, `\(n:#x)`).
trait LowerHex {
  formatLowerHex(_ writer: TextWriter, alternate: Bool) -> Unit
}

/// Uppercase hexadecimal integer formatting (`\(n:X)`, `\(n:#X)`).
trait UpperHex {
  formatUpperHex(_ writer: TextWriter, alternate: Bool) -> Unit
}

/// Binary integer formatting (`\(n:b)`, `\(n:#b)`).
trait Binary {
  formatBinary(_ writer: TextWriter, alternate: Bool) -> Unit
}

/// Octal integer formatting (`\(n:o)`, `\(n:#o)`).
trait Octal {
  formatOctal(_ writer: TextWriter, alternate: Bool) -> Unit
}

/// Lowercase scientific notation formatting (`\(x:e)`, `\(x:.2e)`).
trait LowerExp {
  formatLowerExp(_ writer: TextWriter, precision: Option<Int>) -> Unit
}

/// Uppercase scientific notation formatting (`\(x:E)`, `\(x:.2E)`).
trait UpperExp {
  formatUpperExp(_ writer: TextWriter, precision: Option<Int>) -> Unit
}

export Display
export Debug
export DebugToken
export DebugFormatter
export DebugStruct
export DebugTuple
export DebugList
export DebugMap
export DebugSet
export LowerHex
export UpperHex
export Binary
export Octal
export LowerExp
export UpperExp
```

## 3. Exact Rendering Rules for Primordial & Built-In Types

### 3.1 Scalars & Text

| Type | `Display` Output | `Debug` Output | `DebugToken` | Edge Cases |
| :--- | :--- | :--- | :--- | :--- |
| **`Bool`** | `true` / `false` | `true` / `false` | `Bool` | Exact lowercase literals. |
| **`Int` / `LargeInt`** | Base-10 signed decimal (`0`, `-42`, `100000000000000000000`) | Same as `Display` | `Number` | Never emits leading `+` unless requested by format spec. |
| **`Float`** | Shortest round-trip decimal (`1.0`, `-0.0`, `3.14`, `NaN`, `Infinity`, `-Infinity`) | Same as `Display` | `Number` | Integral floats always include `.0` (`1.0`, `0.0`, `-0.0`) so `Float` stays visually distinct from `Int`. |
| **`Char`** | Raw UTF-8 scalar (`a`, `\n`, `🔥`) | Single-quoted escaped (`'a'`, `'\n'`, `'🔥'`) | `String` | Escapes: `\'`, `\\`, `\0`, `\t`, `\r`, `\n`, and `\u{XXXX}` (uppercase hex, 4–6 digits) for C0/C1 control chars (`U+0000..=U+001F`, `U+007F..=U+009F`). |
| **`String`** | Raw UTF-8 bytes (no quotes, no escapes) | Double-quoted escaped (`"hello\n\"world\""`) | `String` | Escapes: `\"`, `\\`, `\0`, `\t`, `\r`, `\n`, and `\u{XXXX}` for C0/C1 control chars. Subject to `maxStringLength` in `Debug`/`pprint`. |
| **`Substring`** | Raw UTF-8 slice | Double-quoted escaped (identical to `String`) | `String` | Zero-copy slice read; never allocates an intermediate `String` for `Display`. |
| **`Unit`** | *(Does not implement `Display`)* | `()` | `Punctuation` | In `Dynamic` `print`, falls back to `Debug` (`()`). |
| **`Symbol`** | *(Does not implement `Display`)* | `Symbol("foo")` | `TypeName` + `String` | Symbol name escaped with `String` debug rules. |

### 3.2 Collections, Wrappers, Tuples, and Ranges

| Type | `Display` Condition & Output | `Debug` Condition & Output | Special Edge Cases |
| :--- | :--- | :--- | :--- |
| **`Option<T>`** | If `T: Display`: `Some(v)` / `None` | If `T: Debug`: `Some(v)` / `None` | `None` tagged `DebugToken::None`. |
| **`Result<T, E>`** | If `T: Display, E: Display`: `Result::Ok(v)` / `Result::Error(e)` | If `T: Debug, E: Debug`: `Result::Ok(v)` / `Result::Error(e)` | Variant names tagged `DebugToken::TypeName`. |
| **`Tuple<*Ts>`** | If every `T_i: Display`: `(a, b)` | If every `T_i: Debug`: `(a, b)` | **1-tuple** renders with mandatory trailing comma `(a,)` to distinguish from parenthesized grouping; 0-tuple (`Unit`) is `Debug`-only `()`. |
| **`List<T>`** | If `T: Display`: `[a, b, c]` | If `T: Debug`: `[a, b, c]` | Empty list: `[]`. Elements use `Display` inside `Display` and `Debug` inside `Debug`. |
| **`Array<T>`** | If `T: Display`: `Array([a, b])` | If `T: Debug`: `Array([a, b])` | Empty: `Array([])`. |
| **`Slice<T>`** | If `T: Display`: `Slice([a, b])` | If `T: Debug`: `Slice([a, b])` | Empty: `Slice([])`. |
| **`Buffer<T>`** | If `T: Display`: `Buffer([a, b], capacity: N)` | If `T: Debug`: `Buffer([a, b], capacity: N)` | Shows live element count + capacity. |
| **`Vector`** | `Vector([1.0, 2.0])` | `Vector([1.0, 2.0])` | Numeric vector elements formatted as numbers. |
| **`Set<T>` / `OrderedSet<T>`** | If `T: Display`: `Set(a, b)` / `OrderedSet(a, b)` | If `T: Debug`: `Set(a, b)` / `OrderedSet(a, b)` | Empty: `Set()` / `OrderedSet()`. |
| **`Map<K, V>` / `IndexedDict<K, V>`** | If `K: Display, V: Display`: `{k: v, ...}` / `IndexedDict({k: v, ...})` | If `K: Debug, V: Debug`: `{k: v, ...}` / `IndexedDict({k: v, ...})` | Empty: `{}`. In `pprint` with `sortKeys: true`, entries sort lexicographically by rendered key. |
| **`Range`** | `a..b`, `a..=b`, `..b`, `a..`, `..` | Same as `Display` | Open bounds omit the absent endpoint. |
| **`Duration` / `Timestamp` / `Error`** | Human-readable canonical form (`PT150000000NS`, ISO-8601, error message) | Structured form (`Duration(nanos: ...)`, `ArgumentError(message: "...")`) | All `Error` subclasses inherit `Display` via `Error`'s conformance unless overridden. |

### 3.3 `Debug`-Only Primordials

| Type | `Debug` Output | Notes |
| :--- | :--- | :--- |
| **`Bytes`** | `Bytes(len: 4, [0xde, 0xad, 0xbe, 0xef])` | Respects `maxItems` (default cap 32 bytes in single-line `toDebug`, `... (+K bytes)`). |
| **`Record`** | `{field: val, ...}` | Structural named-field output; respects `sortKeys`, `depth`, `width`, `expand`. |
| **`Pack`** | `Pack(1, 2, label: "x")` | Positionals first, then labeled entries. |
| **`Fiber` / `Future`** | `<fiber state=Running>` / `<future state=Pending>` | Opaque runtime state summary; never leaks internal pointers. |
| **`Closure` / `Block` / `Method` / `Family` / `MethodFamily` / `BoundMethodFamily`** | `<closure>`, `<method Type#sel>`, `<family print>` | Tagged `DebugToken::Keyword`. |
| **`Class` / `Module`** | `<class User>`, `<module universe.io.console>` | Uses canonical module/class name. |

## 4. Auto-Derivation, Structural Fallback & Cycle Detection

### 4.1 Auto-Derived `Debug` for `data` and `enum`
Every `data` and `enum` declaration automatically receives a compiler-synthesized `impl Debug` unless the declaring module provides an explicit `impl Debug` for that type:
- **Named-field `data`**: `data Point(x: Int, y: Int)` synthesizes `formatter.struct("Point").field("x", self.x).field("y", self.y).finish()` -> `Point(x: 1, y: 2)`.
- **Zero-field `data` / `enum` singleton**: `data Ordering { Less ... }` emits `formatter.writeToken("Ordering::Less", DebugToken::TypeName)`.
- **Positional `data` variant**: `Node(_ value: Int, _ next: Tree)` synthesizes `formatter.tuple("Node").field(value).field(next).finish()`.
- **Named `data` variant**: `User(id: Int, name: String)` synthesizes `formatter.struct("User").field("id", id).field("name", name).finish()`.
- **Generic `data` / `enum`**: Synthesizes a conditional conformance requiring `T: Debug` for each type parameter `T` referenced in any stored field/payload.

### 4.2 Plain `class` Structural Fallback
When a plain `class` does not declare an explicit `impl Debug`:
- `dbg`, `pprint`, `epprint`, `pformat`, `\(x:?)`, `\(x:#?)`, and `Dynamic` fallback invoke the VM's structural debug renderer.
- Fields are emitted in deterministic declaration order: superclass stored fields first (base-to-derived), then subclass stored fields, using `formatter.struct(className)`.
- Uninitialized immutable fields (if ever inspected defensively) render `<uninitialized>` tagged `DebugToken::Keyword`.
- Classes containing sensitive fields (passwords, tokens, keys) should implement `impl Debug` explicitly using `fieldToken("secret", "<redacted>", DebugToken::Keyword)` or `finishNonExhaustive()`.

### 4.3 Cycle Detection Semantics
During `DebugFormatter` traversal, the runtime maintains an active ancestor stack of heap `ObjRef`s currently being entered:
- Before descending into a heap container (`List`, `Array`, `Buffer`, `Map`, `Set`, `Record`, `Pack`, `Instance`), the formatter checks whether `obj_ref` is already in the ancestor stack.
- If found at distance `d` from the top of the stack (1-based: immediate self-reference `a.append(a)` has `d = 1`; mutual cycle `a -> b -> a` has `d = 2`), the formatter emits `<cycle #d>` tagged `DebugToken::CycleRef` and does **not** recurse.
- Sibling references (DAG sharing without cycles, e.g., `[shared, shared]`) are **not** cycles and render normally both times because `obj_ref` is popped from the ancestor stack upon leaving the first sibling.

## 5. Coherence, Method Resolution & `Object#toString` Bridge

1. **Coherence**: Canonical Universe conformances (`Int`, `Float`, `String`, `Bool`, `Char`, collections, etc.) are final and cannot be overridden or shadowed by user modules.
2. **Method lookup precedence for `.toString`**:
   - If the receiver's static type `T` conforms to `Display`, `x.toString` resolves directly to `Display#toString` with **zero deprecation warning**.
   - If `T` does **not** conform to `Display`, `x.toString` resolves to the temporary `@deprecated` inherent `Object#toString` and emits `LintCode::Deprecated` (`DiagnosticSeverity::Warning`).
   - On `Dynamic` receivers, `d.toString` checks `Display` at runtime -> falls back to `Object#toString` (no compile-time deprecation warning on `Dynamic`, though `print(d)` / `"\(d)"` is preferred).
3. **Deprecation declaration on `packages/universe/src/object/object.telos`**:
   ```telos
   @deprecated(
     message: "Object#toString is deprecated; conform to `Display` for user-facing formatting or `Debug` for inspection.",
     replacement: "Display::toString"
   )
   native toString -> String
   ```
   `Object#toString` is retained only as a temporary migration bridge and will be removed in the post-transition cleanup milestone after all Universe internals and tests conform to `Display`/`Debug`.
