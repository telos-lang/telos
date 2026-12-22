# Console Printing, Pretty Printing, and Auxiliary Formatting

> **Future Location:** `docs/spec/lang/printing/console-printing.md`
> **Status:** Ratified Normative Specification
> **Canonical Module:** `universe.io.console` (re-exported by `universe.io`; prelude families promoted via `PreludeFamilyMap`)

## 1. Global Prelude vs. Auxiliary Surface

Exactly **five** closed, compiler-owned `ModuleFunctionFamily` bindings live in the global prelude (`PreludeFamilyMap`):

| Family | Stream Target | Trait / Mode | Return Type | Default Flush |
| :--- | :--- | :--- | :--- | :--- |
| **`print`** | `stdout` (or `to: TextWriter`) | `Display` (per-arg) | `Unit` | Auto-flush on `\n` when TTY; block-buffered on pipes (`flush: true` overrides) |
| **`eprint`** | `stderr` (or `to: TextWriter`) | `Display` (per-arg) | `Unit` | Immediate flush on every call |
| **`dbg`** | `stderr` | `Debug` (width-aware auto-pretty on TTY) | `T` (1-arg) / `Tuple<*Ts>` (multi-arg) | Immediate flush on every call |
| **`pprint`** | `stdout` (or `to: TextWriter`) | `Debug` (Wadler-Lindig + ANSI) | `Unit` | Auto-flush on `\n` when TTY |
| **`epprint`** | `stderr` | `Debug` (Wadler-Lindig + ANSI) | `Unit` | Immediate flush on every call |

**Auxiliary non-prelude APIs** (imported from `universe.io` or `universe.text`, NOT in the global prelude):
- `format(*items, **options) -> String` (and `to: TextWriter`)
- `pformat(_ value, **options) -> String` / `pformat(_ value, options: PrettyOptions) -> String`
- `PrettyOptions` and `ColorMode`

## 2. Canonical Full Source (`packages/universe/src/io/console.telos`)

```telos
//! Console printing, pretty-printing, debugging tap, and auxiliary formatting intrinsics.
//!
//! Prelude families: `print`, `eprint`, `dbg`, `pprint`, `epprint`.
//! Auxiliary exports (non-prelude): `format`, `pformat`, `PrettyOptions`, `ColorMode`.

from universe.text.writer import TextWriter
from universe.text.format import (
  Display,
  Debug
)

/// Controls ANSI SGR color emission for pretty-printing and `dbg`.
data ColorMode {
  /// Colorize only when writing to a TTY, `NO_COLOR` is unset/empty, and `TERM != "dumb"`.
  Auto
  /// Always emit ANSI SGR color sequences (overrides `NO_COLOR` and non-TTY detection).
  Always
  /// Never emit ANSI SGR color sequences (overrides `CLICOLOR_FORCE` and TTY detection).
  Never
}

/// Reusable configuration for `pprint`, `epprint`, and `pformat`.
///
/// Serves as the single schema source of truth for both `options: PrettyOptions` and
/// compile-time-checked flat `**options` labels on `pprint`, `epprint`, and `pformat`.
data PrettyOptions(
  /// Number of spaces per indentation level (must be >= 0). Default: `2`.
  indent: Int,
  /// Maximum line width before breaking containers (must be >= 1 when `Some`).
  /// `Option::None` auto-detects terminal width, falling back to `80` when non-TTY.
  width: Option<Int>,
  /// Maximum container nesting depth (must be >= 0 when `Some`).
  /// Deeper containers collapse to `[...]`, `{...}`, `Set(...)`, or `Type(...)`.
  depth: Option<Int>,
  /// Pack multiple elements per wrapped line up to `width`. Default: `false`.
  compact: Bool,
  /// Force multi-line layout with trailing commas even when fitting on one line.
  /// Takes precedence over `compact` when both are `true`. Default: `false`.
  expand: Bool,
  /// Sort `Map` and `Record` keys lexicographically by rendered key. Default: `false`.
  sortKeys: Bool,
  /// Truncate sequences/maps/sets after `n` items with `... (+K more)` (must be >= 0).
  maxItems: Option<Int>,
  /// Truncate strings after `n` Unicode scalars with `... (+K chars)` (must be >= 0).
  maxStringLength: Option<Int>,
  /// ANSI syntax-highlighting policy. Default: `ColorMode::Auto`.
  color: ColorMode,
)

impl PrettyOptions {
  Self.default -> PrettyOptions = PrettyOptions(
    indent: 2,
    width: Option::None,
    depth: Option::None,
    compact: false,
    expand: false,
    sortKeys: false,
    maxItems: Option::None,
    maxStringLength: Option::None,
    color: ColorMode::Auto,
  )

  Self.compact -> PrettyOptions = PrettyOptions.default.with(compact: true)
  Self.expanded -> PrettyOptions = PrettyOptions.default.with(expand: true)
  Self.plain -> PrettyOptions = PrettyOptions.default.with(color: ColorMode::Never)

  /// Returns a copy with `indent` updated. Chainable per-field builder family
  /// (`opts.with(indent: 4).with(color: ColorMode::Never)`), forward-compatible
  /// with a future multi-field `with(**options: **PrettyOptions)`.
  with(indent: Int) -> PrettyOptions =
    PrettyOptions(indent: indent, width: self.width, depth: self.depth, compact: self.compact, expand: self.expand, sortKeys: self.sortKeys, maxItems: self.maxItems, maxStringLength: self.maxStringLength, color: self.color)

  with(width: Option<Int>) -> PrettyOptions =
    PrettyOptions(indent: self.indent, width: width, depth: self.depth, compact: self.compact, expand: self.expand, sortKeys: self.sortKeys, maxItems: self.maxItems, maxStringLength: self.maxStringLength, color: self.color)

  with(depth: Option<Int>) -> PrettyOptions =
    PrettyOptions(indent: self.indent, width: self.width, depth: depth, compact: self.compact, expand: self.expand, sortKeys: self.sortKeys, maxItems: self.maxItems, maxStringLength: self.maxStringLength, color: self.color)

  with(compact: Bool) -> PrettyOptions =
    PrettyOptions(indent: self.indent, width: self.width, depth: self.depth, compact: compact, expand: self.expand, sortKeys: self.sortKeys, maxItems: self.maxItems, maxStringLength: self.maxStringLength, color: self.color)

  with(expand: Bool) -> PrettyOptions =
    PrettyOptions(indent: self.indent, width: self.width, depth: self.depth, compact: self.compact, expand: expand, sortKeys: self.sortKeys, maxItems: self.maxItems, maxStringLength: self.maxStringLength, color: self.color)

  with(sortKeys: Bool) -> PrettyOptions =
    PrettyOptions(indent: self.indent, width: self.width, depth: self.depth, compact: self.compact, expand: self.expand, sortKeys: sortKeys, maxItems: self.maxItems, maxStringLength: self.maxStringLength, color: self.color)

  with(maxItems: Option<Int>) -> PrettyOptions =
    PrettyOptions(indent: self.indent, width: self.width, depth: self.depth, compact: self.compact, expand: self.expand, sortKeys: self.sortKeys, maxItems: maxItems, maxStringLength: self.maxStringLength, color: self.color)

  with(maxStringLength: Option<Int>) -> PrettyOptions =
    PrettyOptions(indent: self.indent, width: self.width, depth: self.depth, compact: self.compact, expand: self.expand, sortKeys: self.sortKeys, maxItems: self.maxItems, maxStringLength: maxStringLength, color: self.color)

  with(color: ColorMode) -> PrettyOptions =
    PrettyOptions(indent: self.indent, width: self.width, depth: self.depth, compact: self.compact, expand: self.expand, sortKeys: self.sortKeys, maxItems: self.maxItems, maxStringLength: self.maxStringLength, color: color)
}

// --- Prelude: `print` (stdout) ---

/// Writes the `Display` representation of `value` followed by `"\n"` to standard output.
intrinsic fn print(_ value: Object) -> Unit

/// Writes zero or more `Display` values separated by `" "` and terminated by `"\n"`,
/// with optional validated labels: `separator: String = " "`, `terminator: String = "\n"`,
/// `flush: Bool = false`, `to: TextWriter`.
/// Owns the 0-slot minimum selector `print()` (single rest declaration for `print`):
/// calling `print()` writes a blank line (`"\n"`), and multi-arg `print(a, b, ...)`
/// resolves here without rest-family ambiguity.
intrinsic fn print(*items: Object, **options) -> Unit

// --- Prelude: `eprint` (stderr) ---

/// Writes the `Display` representation of `value` followed by `"\n"` to standard error.
intrinsic fn eprint(_ value: Object) -> Unit

/// Writes zero or more `Display` values to standard error (auto-flushed), separated by `" "`
/// and terminated by `"\n"`, with optional validated labels: `separator: String = " "`,
/// `terminator: String = "\n"`, `to: TextWriter`.
/// Owns the 0-slot minimum selector `eprint()` (single rest declaration for `eprint`):
/// calling `eprint()` writes a blank line (`"\n"`) and flushes immediately.
intrinsic fn eprint(*items: Object, **options) -> Unit

// --- Prelude: `dbg` (stderr expression tap) ---

/// Evaluates `value` once, writes `[file:line:col] <expr> = <debug>` to stderr, and returns `value`.
intrinsic fn dbg<T>(_ value: T) -> T

/// Evaluates `value` and `label` once, writes `[file:line:col] <label>: <debug>` to stderr, and returns `value`.
/// Uses labeled selector `dbg(_,label)` (positional before labeled per Telos parameter grammar)
/// so `dbg(str1, str2)` unambiguously selects the multi-arg tuple tap `dbg(_,_)`.
intrinsic fn dbg<T>(_ value: T, label: String) -> T

/// Multi-expression tap: writes one debug line per expression to stderr and returns them as a Tuple.
intrinsic fn dbg<*Ts>(_ first: Object, _ second: Object, *rest: Object) -> Tuple<*Ts>

// --- Prelude: `pprint` (stdout pretty-printer) ---

/// Pretty-prints `value` to stdout using default or flat-labeled `PrettyOptions` keys (plus optional `to: TextWriter`).
intrinsic fn pprint(_ value: Object, **options) -> Unit

/// Pretty-prints `value` to stdout using an explicit `PrettyOptions` configuration.
intrinsic fn pprint(_ value: Object, options: PrettyOptions) -> Unit

/// Pretty-prints `value` into `to` using an explicit `PrettyOptions` configuration.
intrinsic fn pprint(_ value: Object, options: PrettyOptions, to: TextWriter) -> Unit

// --- Prelude: `epprint` (stderr pretty-printer) ---

/// Pretty-prints `value` to stderr (auto-flushed) using default or flat-labeled `PrettyOptions` keys.
intrinsic fn epprint(_ value: Object, **options) -> Unit

/// Pretty-prints `value` to stderr using an explicit `PrettyOptions` configuration.
intrinsic fn epprint(_ value: Object, options: PrettyOptions) -> Unit

// --- Auxiliary (Non-Prelude): `format` and `pformat` ---

/// Formats zero or more `Display` values into a `String` (default `separator: " "`, `terminator: ""`).
/// Optional labels: `separator: String`, `terminator: String`, `to: TextWriter`.
intrinsic fn format(*items: Object, **options) -> String

/// Pretty-formats `value` into a `String` (default `color: ColorMode::Never`).
intrinsic fn pformat(_ value: Object, **options) -> String

/// Pretty-formats `value` into a `String` using an explicit `PrettyOptions` configuration.
intrinsic fn pformat(_ value: Object, options: PrettyOptions) -> String

export ColorMode
export PrettyOptions
export print
export eprint
export dbg
export pprint
export epprint
export format
export pformat
```

## 3. Selector Resolution, Option Validation & Shadowing Rules

### 3.1 Lexical Shadowing & Sealing
1. **Closed families**: Because `ModuleFunctionTable` is closed per module, external modules cannot declare additional selectors for `universe.io.console`'s families.
2. **Normal lexical shadowing**: `print`, `eprint`, `dbg`, `pprint`, and `epprint` are **not** reserved keywords. Resolution order is strictly:
   1. Lexical locals, parameters, and upvalues (`let print = ...`)
   2. Current module bindings, local `fn` families, and explicit imports (`from foo import print`)
   3. `PreludeFamilyMap` (`universe.io.console`)
   4. `PreludeTypeMap`
3. **First-class family values**: `&print`, `&eprint`, `&dbg`, `&pprint`, and `&epprint` produce first-class `Family` values implementing `Function`. Passing `&print` to `["a", "b"].each(&print)` dispatches to the intrinsic executor without receiver lookup or synthetic user-space closures.

### 3.2 Option Validation Rules (Compile-Time & Runtime)
For `**options` calls, `telos-semantic` validates every static label key and value type against the intrinsic's closed schema:
- **Unknown label**: Compile error with edit-distance suggestion (`unknown option 'wdith' for 'pprint'; did you mean 'width'?`).
- **Duplicate label**: Compile error (`duplicate option 'indent'`).
- **Invalid numeric bounds** (compile error if constant literal; `ArgumentError` at runtime if dynamic):
  - `indent < 0` -> invalid (`ArgumentError("indent must be >= 0")`)
  - `width <= 0` -> invalid (`ArgumentError("width must be >= 1")`)
  - `depth < 0` -> invalid (`ArgumentError("depth must be >= 0")`)
  - `maxItems < 0` -> invalid (`ArgumentError("maxItems must be >= 0")`)
  - `maxStringLength < 0` -> invalid (`ArgumentError("maxStringLength must be >= 0")`)
- **`compact` vs. `expand` precedence**: When both `compact: true` and `expand: true` are supplied, **`expand: true` takes precedence** (containers always break onto multiple lines with trailing commas).
- **Dynamic `**record` spread**: Allowed via `pprint(x, **cfgRecord)`. Closed static row types are validated at compile time; `Dynamic` records are validated at runtime, raising `ArgumentError` on unknown keys or mismatched types. Consistent with Telos's current pack/record duplicate-label rules, supplying an explicit label that overlaps a key already present in `**cfgRecord` is a duplicate-option error (compile error when statically known, `ArgumentError` / `DuplicateProductLabel` when dynamic); for reusable configs with overrides, use `PrettyOptions` presets with `.with(<field>: ...)` and `options:`.

## 4. Exact Semantics of `print`, `eprint`, and `dbg`

### 4.1 Per-Argument Heterogeneous Checking & `Dynamic` Fallback
- **Static types**: `print(a, b, c)` proves `A: Display`, `B: Display`, `C: Display` independently. Failing on any argument emits a compile error naming the offending type and offering a `help:` hint to implement `Display` or use `dbg(...)` / `:?`.
- **Dynamic spreads**: `print(*xs)` checks `E: Display` when `xs` has static element type `E`, per-lane `T_i: Display` when `xs` is a static `Tuple<*Ts>`, and runtime dispatch when `Dynamic`.
- **`Dynamic` fallback**: For any `Dynamic` argument to `print`, `eprint`, or `format`:
  1. Check `Display` conformance on runtime `ClassId` -> invoke `Display::format`.
  2. Else check `Debug` conformance on runtime `ClassId` -> invoke `Debug::debugFormat` (single-line uncolored).
  3. Else invoke the VM structural debug renderer.

### 4.2 `dbg` Output Specification
- **Direct 1-arg call (fits within terminal width)**:
  `[path/to/file.telos:14:13] price * qty = 120\n`
- **Direct 1-arg call (exceeds terminal width)**:
  ```text
  [path/to/file.telos:14:13] user =
    User(
      id: 42,
      name: "Ada",
    )
  ```
- **Labeled 2-arg call** (`dbg(net, label: "after tax")`):
  `[path/to/file.telos:15:13] after tax: 105\n`
- **Multi-arg call** (`let (a, b) = dbg(x, y)`):
  Evaluates `x`, then `y` left-to-right; prints one `[file:line:col] <expr_i> = <debug_i>` line per argument to `stderr`; returns `(x, y)` (`Tuple<X, Y>`).
- **Indirect first-class call** (`items.map(&dbg)`):
  Because no static call-site expression text exists, emits `[<dynamic>] <debug>\n` to `stderr` and returns each element unchanged.
- **Release mode (`CompileMode::Release` / `Unchecked`)**:
  Still executes and prints to `stderr`, and emits `LintCode::DbgInRelease` (`DiagnosticSeverity::Warning`).

## 5. Pretty-Printer Layout & Native ANSI Palette

### 5.1 Color Resolution Precedence (Highest to Lowest)
1. Explicit `color: ColorMode::Always` (enable) or `color: ColorMode::Never` (disable)
2. `NO_COLOR` environment variable set and non-empty -> disable
3. `CLICOLOR_FORCE` environment variable set and non-zero -> enable
4. `TERM == "dumb"` -> disable
5. `sink.is_tty()` -> enable on TTY; disable on pipes, files, `StringBuilder`, `pformat`, and non-TTY `BufferedOutput`

### 5.2 Default 16-Color ANSI SGR Palette (Light/Dark Theme Safe)

| `DebugToken` | ANSI SGR Sequence | Visual Role |
| :--- | :--- | :--- |
| `TypeName` | `\x1b[36m` (cyan) | Class, data, enum, variant names (`User`, `Some`) |
| `FieldName` | `\x1b[34m` (blue) | Struct/record field labels (`id`, `name`) |
| `String` | `\x1b[32m` (green) | Quoted strings and chars (`"Ada"`, `'a'`) |
| `Number` | `\x1b[33m` (yellow) | Integers and floats (`42`, `3.14`) |
| `Bool` | `\x1b[35m` (magenta) | `true`, `false` |
| `None` | `\x1b[35m` (magenta) | `None` |
| `Keyword` | `\x1b[35;2m` (dim magenta) | `<closure>`, `<fiber>`, `<redacted>` |
| `Punctuation` | `\x1b[2m` (dim) | `(`, `)`, `[`, `]`, `{`, `}`, `,`, `:`, `[file:line:col]` |
| `Ellipsis` | `\x1b[2m` (dim) | `[...]`, `{...}`, `... (+K more)` |
| `CycleRef` | `\x1b[31;1m` (bold red) | `<cycle #1>` |
| `Plain` | *(no code)* | Default terminal foreground |
| *(Reset)* | `\x1b[0m` | Emitted after every styled token |

### 5.3 Truncation Rules
- **`depth: Some(d)`**: Containers at depth `>= d` emit `[...]`, `{...}`, `Set(...)`, or `TypeName(...)` without descending.
- **`maxItems: Some(n)`**: Emits at most `n` entries followed by `... (+K more)` where `K = total - n`.
- **`maxStringLength: Some(n)`**: Emits at most `n` Unicode scalars (never splitting a multi-byte UTF-8 sequence) followed by `... (+K chars)` inside the closing quote.

## 6. Evaluation Order, Re-Entrancy, GC & I/O Error Semantics

1. **Strict left-to-right evaluation**: All arguments and option expressions evaluate before any formatting or sink I/O begins. If any argument raises an error, **zero** bytes are written to the sink.
2. **Atomic line writes (re-entrancy safety)**: Formatting assembles into a stack-local byte buffer before issuing a single `RuntimeOutput::write`. If a user's `Display::format` calls `print("inner")`, `"inner\n"` flushes cleanly on its own line before the outer line is written—never torn mid-line.
3. **GC safety**: Arguments remain rooted on the VM operand stack throughout formatting until the final write completes.
4. **I/O errors & `BrokenPipe`**: Sink write/flush errors raise a catchable Telos `IoError`. Uncaught `BrokenPipe` (`EPIPE`) at the top-level CLI boundary exits cleanly without a panic traceback.
5. **Retirement of `System.print` / `System.write`**: Temporarily marked `@deprecated` during migration, then **completely removed** before plan completion.
