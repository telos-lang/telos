# Architecture: Intrinsic Lowering, VM Fast Paths, Pretty-Printer Engine, and Paired `RuntimeIo`

> **Future Location:** `docs/spec/arch/intrinsic-lowering-and-vm.md`
> **Status:** Ratified Architectural Specification
> **Affected Crates:** `telos-core`, `telos-cli`, `telos-repl`, `telos-test-support`

## 1. Semantic-to-Codegen Lowering (`telos-core/src/modules/semantic_lowering.rs`)

### 1.1 Lowering Site & Executable Specifications

Add `LoweringSiteKind::IntrinsicInvoke` and `LoweringSiteKind::InterpolatedString` to `LoweringSiteKind`. Every checked intrinsic call and interpolated string lowers into an immutable, serializable `ExecutableIntrinsicSpec` stored in `chunk.executable_semantics.intrinsics`:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum IoStreamTarget {
    Stdout,
    Stderr,
    /// Top-most option slot on the operand stack holds a `TextWriter` value.
    StackWriter,
    /// Returns a newly allocated `Object::Str` (`format`, `pformat`, standalone interpolation).
    ReturnString,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ArgFormatDispatch {
    // Canonical Universe witnesses — formatted directly in Rust, zero Telos frame,
    // zero `native_reentry_depth` increment, zero heap allocation.
    FastString,
    FastSubstring,
    FastInt,
    FastFloat,
    FastBool,
    FastChar,
    // Statically resolved user or conditional conformance witnesses.
    DisplayWitness(CallableId),
    DebugWitness(CallableId),
    SpecializedWitness { callable: CallableId, spec: FormatSpec },
    // Plain `class` without explicit `impl Debug`.
    StructuralDebug,
    // Runtime `Dynamic` boundary dispatch.
    DynamicDisplayFallback, // Display -> Debug -> StructuralDebug
    DynamicDebugFallback,   // Debug -> StructuralDebug
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugSiteMetadata {
    pub file: Box<str>,
    pub line: u32,
    pub column: u32,
    pub expr_sources: Box<[Box<str>]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutablePrettyConfig {
    pub indent: u32,
    pub width: Option<u32>,
    pub depth: Option<u32>,
    pub compact: bool,
    pub expand: bool,
    pub sort_keys: bool,
    pub max_items: Option<u32>,
    pub max_string_length: Option<u32>,
    pub color: ExecutableColorMode, // Auto | Always | Never
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExecutableIntrinsicSpec {
    Print {
        stream: IoStreamTarget,
        /// `Some(s)` when constant-folded; `None` when passed dynamically on stack.
        separator: Option<Box<str>>,
        terminator: Option<Box<str>>,
        force_flush: Option<bool>,
        discard_result: bool,
        arg_plans: Box<[ArgFormatDispatch]>,
    },
    PrintFused {
        stream: IoStreamTarget,
        /// Literal text segments surrounding interpolation holes (`len == holes.len() + 1`).
        literals: Box<[Box<str>]>,
        holes: Box<[(ArgFormatDispatch, FormatSpec)]>,
        terminator: Box<str>,
        force_flush: bool,
        discard_result: bool,
    },
    FormatInterpolated {
        literals: Box<[Box<str>]>,
        holes: Box<[(ArgFormatDispatch, FormatSpec)]>,
    },
    WriteFused {
        /// Receiver on stack (`vm.stack[base]`) statically conforms to `TextWriter`.
        write_witness: CallableId,
        literals: Box<[Box<str>]>,
        holes: Box<[(ArgFormatDispatch, FormatSpec)]>,
    },
    Dbg {
        site: DebugSiteMetadata,
        has_label: bool,
        arg_plans: Box<[ArgFormatDispatch]>,
    },
    Pretty {
        stream: IoStreamTarget,
        base_config: ExecutablePrettyConfig,
        /// Names of non-constant option values pushed onto the operand stack.
        runtime_option_keys: Box<[Box<str>]>,
        has_options_struct: bool,
        arg_plan: ArgFormatDispatch,
        discard_result: bool,
    },
}
```

### 1.2 Canonical Witness Specialization
During lowering (`semantic_lowering.rs`), `ArgFormatPlan::DisplayWitness { conformance }` inspects the canonical `CallableId` of the witness:
- `universe.scalar.string::String` -> `ArgFormatDispatch::FastString`
- `universe.text.substring::Substring` -> `ArgFormatDispatch::FastSubstring`
- `universe.scalar.int::Int` -> `ArgFormatDispatch::FastInt`
- `universe.scalar.float::Float` -> `ArgFormatDispatch::FastFloat`
- `universe.scalar.bool::Bool` -> `ArgFormatDispatch::FastBool`
- `universe.scalar.char::Char` -> `ArgFormatDispatch::FastChar`
- Any other conformance (user `impl Display` or conditional collection conformance) -> `ArgFormatDispatch::DisplayWitness(callable)`.

Because Universe conformances are coherent and non-overridable, this specialization is **100% sound at compile time**, allowing full retirement of the legacy mutable VM flags (`int_tostring_pristine`, `float_tostring_pristine`, `symbol_tostring_pristine`, `str_tostring_pristine`).

### 1.3 First-Class `&family` Values (`ExecutableInvocationTarget::Intrinsic`)
Extend `ExecutableInvocationTarget` (`semantic_lowering.rs`) with:

```rust
ExecutableInvocationTarget::Intrinsic {
    callable: CallableId,
    intrinsic: RuntimeIntrinsicId,
}
```

When `&print`, `&eprint`, `&dbg`, `&pprint`, or `&epprint` is compiled (`compiler/lib/associated.rs`), it emits the existing `Bytecode::MakeAssociatedFamily(desc_idx)`. Calling the resulting `AssociatedFamily` value via `InvokeAssociatedFamilyStatic`, `InvokeAssociatedFamilyPack`, or `Function#call` dispatches directly to the VM's intrinsic executor—no `System` receiver, no method-table lookup, no synthetic closure allocation. For indirect `&dbg`, `DebugSiteMetadata` uses `file = "<dynamic>"` and empty `expr_sources`, rendering `[<dynamic>] <debug>\n`.

### 1.4 Sink Fusion Eligibility (`compiler/lib/expr.rs`)
During lowering of `Expr::UnqualifiedCall` / `Expr::MethodCall`:
1. **`print(interp)` / `eprint(interp)`**: When a direct unshadowed `print` or `eprint` call has a single positional argument that is an `Expr::InterpolatedString` (and constant `terminator`/`flush`), emit hole expressions left-to-right onto `vm.stack` followed by `InvokeIntrinsic { spec: PrintFused(...), arity: hole_count }`.
2. **`writer.write(interp)`**: When a `MethodCall` targets `TextWriter#write(_)` with a single `Expr::InterpolatedString` argument, compile `writer` then the hole expressions onto `vm.stack`, and emit `InvokeIntrinsic { spec: WriteFused(...), arity: 1 + hole_count }`.
3. **Zero intermediate `Object::Str`**: Both paths stream directly into a stack-local byte buffer without allocating the interpolated string on the VM heap.

## 2. Bytecode Extensions (`telos-core/src/bytecode.rs`)

Add two general-purpose opcodes to `Bytecode`, `BYTECODE_NAMES`, `Bytecode::index`, and `disasm.rs`:

```rust
/// Executes a compiler-owned runtime intrinsic directly on the top `arity`
/// operand stack slots. `spec` indexes `chunk.executable_semantics.intrinsics`.
InvokeIntrinsic {
    spec: u16,
    arity: u8,
},

/// Executes a compiler-owned runtime intrinsic consuming a dynamically assembled
/// `ArgumentPack` on top of the operand stack (`*spread` or `**record` calls).
InvokeIntrinsicPack {
    spec: u16,
},
```

## 3. VM Execution State Machine, GC Safety & Re-Entrancy (`telos-core/src/interpret.rs`)

### 3.1 Stack Discipline & GC Rooting Invariant
For `Bytecode::InvokeIntrinsic { spec, arity }`:
1. Let `base = self.stack.len() - usize::from(arity)`.
2. **Invariant (GC Root Safety)**: All `arity` operand values remain untouched on `self.stack[base..]` for the **entire duration** of argument formatting. If a user `Display::format` or `Debug::debugFormat` triggers `System.gc()` or heap allocation, every unformatted and already-formatted argument remains a live GC root on `self.stack`.
3. **Invariant (Re-Entrancy Isolation)**: Assemble output into a **stack-local `Vec<u8>`** (never a shared mutable `vm.io_scratch` field).
   - `Fast*` arguments write UTF-8 bytes directly into the local `Vec<u8>` without calling `send_dynamic` and without incrementing `native_reentry_depth`.
   - `DisplayWitness` / `DebugWitness` arguments invoke the witness method with a lightweight VM-backed `TextWriter` / `DebugFormatter` adapter writing into a fresh local buffer, then append to the outer `Vec<u8>`.
   - If a user's `Display::format` calls `print("inner")`, `"inner\n"` writes and flushes atomically during the nested call; the outer `print` then writes its complete assembled line in one single `RuntimeOutput::write(&buf)` call.
4. **Cooperative `Fiber` Invariant (`ADR-0030`)**:
   - `Fast*` formatting never increments `native_reentry_depth`.
   - User `Display::format` / `Debug::debugFormat` calls execute through the standard re-entrant VM call boundary, preserving `ADR-0030`'s restricted-yield guard (`native_reentry_depth > 0`).
5. **Stack Epilogue**:
   - `Print` / `PrintFused` / `Pretty(Stdout|Stderr|StackWriter)`: truncate `self.stack` to `base`; push `self.unit_value()` iff `!discard_result`.
   - `WriteFused`: invoke `TextWriter#write` (or direct `StringBuilder` fast-append if receiver is a canonical `StringBuilder`!), truncate to `base`, push `self.unit_value()`.
   - `FormatInterpolated` / `Print(ReturnString)` / `Pretty(ReturnString)`: truncate to `base`, allocate one `Object::Str` from `buf`, push it.
   - `Dbg` (1-arg): write to `self.io.stderr` + flush; **leave `self.stack[base]` in place** (zero copy!).
   - `Dbg` (labeled — `dbg(value, label: "...")`): write to `self.io.stderr` + flush; **leave `self.stack[base]` (`value`) in place** and truncate `self.stack` to `base + 1` (popping `label`, zero copy!).
   - `Dbg` (multi-arg): write each line to `self.io.stderr` + flush; construct `Tuple` from `self.stack[base..]`, truncate to `base`, push tuple.

### 3.2 `InvokeIntrinsicPack` Execution
For dynamic `*spread` or `**record` calls (`print(*xs, separator: "-")`, `pprint(tree, **cfg)`):
1. Pop the `ArgumentPack` handle (keep rooted in a local stack slot while formatting).
2. Extract `pack.positionals()` and `pack.labeled_entries()`.
3. Validate dynamic option keys/types/numeric bounds and reject duplicate labels (raising `ArgumentError` on unknown key, duplicate label, wrong type, or out-of-range int).
4. Execute the exact same formatting + atomic-write core as `InvokeIntrinsic`.

## 4. Paired `RuntimeIo` & Terminal Metadata (`telos-core/src/vm/output.rs`)

```rust
pub trait RuntimeOutput: Send {
    fn write(&mut self, bytes: &[u8]) -> io::Result<()>;
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
    fn is_tty(&self) -> bool { false }
    fn terminal_width(&self) -> Option<usize> { None }
}

pub struct StdoutOutput; // Uses std::io::stdout(), IsTerminal, and TIOCGWINSZ / terminal width probe
pub struct StderrOutput; // Uses std::io::stderr(), IsTerminal, and TIOCGWINSZ / terminal width probe

pub struct RuntimeIo {
    pub stdout: Box<dyn RuntimeOutput>,
    pub stderr: Box<dyn RuntimeOutput>,
}
```

- **`BufferedOutput::with_terminal(tty: bool, width: Option<usize>)`**: Returns a test-injectable sink with deterministic `is_tty()` and `terminal_width()` responses plus an `OutputHandle` for byte inspection.
- **VM methods**:
  - `VM::new_native()` -> `RuntimeIo { stdout: Box::new(StdoutOutput), stderr: Box::new(StderrOutput) }`.
  - `VM::new_native_with_io(stdout, stderr)` -> dual-sink injection for tests, `telos-repl`, and embedders.
  - `VM::write_stdout` / `VM::flush_stdout` / `VM::write_stderr` / `VM::flush_stderr`.
  - `VM::write_unhandled_scheduler_failures` (`telos-core/src/vm/mod.rs`) routes to `self.write_stderr` + `self.flush_stderr`.
- **CLI `BrokenPipe` handling (`telos-cli`)**: When top-level VM execution returns `PhError::Io(e)` with `e.kind() == io::ErrorKind::BrokenPipe`, `telos-cli` exits cleanly (status 0) without printing a traceback.

## 5. Native Pretty-Printer Engine (`telos-core/src/value/pretty.rs`)

### 5.1 `PrettyDoc` Intermediate Representation
```rust
pub enum PrettyDoc {
    Token { text: String, kind: DebugToken },
    Group {
        open: &'static str,
        prefix: Option<(String, DebugToken)>, // e.g., "User" or "Set"
        items: Vec<PrettyEntry>,
        close: &'static str,
        non_exhaustive: bool,
        truncated_count: Option<usize>,
    },
    Ellipsis(&'static str),
    CycleRef(usize),
}

pub enum PrettyEntry {
    Value(PrettyDoc),
    NamedField { name: String, value: PrettyDoc },
    KeyValue { key: PrettyDoc, value: PrettyDoc },
}
```

### 5.2 Layout & Rendering Pipeline
1. **Build phase** (drives `DebugFormatter` native builders `DebugStruct`, `DebugTuple`, `DebugList`, `DebugMap`, `DebugSet` and structural fallback):
   - Maintains `active_ancestors: SmallVec<[ObjRef; 16]>` for O(depth) cycle detection (`<cycle #d>`).
   - Enforces `depth`, `max_items`, `max_string_length` (UTF-8 scalar-boundary safe), and `sort_keys` during construction so deep/huge subtrees are never fully materialized.
2. **Measure & layout phase (Wadler-Lindig)**:
   - Computes flat visible width (ignoring ANSI escape bytes) for each `Group`.
   - If `!config.expand` and `col + flat_width <= target_width`, renders on one line.
   - Else breaks container onto indented lines (`config.indent` spaces per level); if `config.compact && !config.expand`, packs multiple items per line up to `target_width`; if `config.expand`, always emits trailing commas.
3. **Color emission phase**:
   - Resolves `use_color` via precedence: `config.color` -> `NO_COLOR` -> `CLICOLOR_FORCE` -> `TERM=dumb` -> `sink.is_tty()`.
   - Wraps each `DebugToken` in its SGR sequence + `\x1b[0m` iff `use_color == true`.

## 6. Canonical Artifact Serialization (`telos-core/src/artifact/`)

- Extend `ExecutableSemanticsArtifact` (`telos-core/src/artifact/semantic.rs`) with a deterministic `intrinsics: Vec<ExecutableIntrinsicSpec>` pool and `ExecutableInvocationTarget::Intrinsic` encoding.
- Extend `artifact/validate.rs` to verify that every `InvokeIntrinsic { spec }` / `InvokeIntrinsicPack { spec }` opcode index is in bounds of `chunk.executable_semantics.intrinsics` and that `arity` matches the spec's expected operand count.
