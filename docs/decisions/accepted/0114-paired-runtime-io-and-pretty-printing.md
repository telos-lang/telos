# ADR: Paired `RuntimeIo` Sinks, Native Pretty-Printing, and Dual `**options` / `PrettyOptions` API

> **Future Location:** `docs/decisions/accepted/paired-runtime-io-and-pretty-printing.md`
> **Status:** Accepted
> **Date:** 2026-12-22

## Context

`VM` currently owns a single `Box<dyn RuntimeOutput>` sink (`telos-core/src/vm/output.rs`), routing both standard output and unhandled scheduled-fiber failures to `stdout`, with no TTY or terminal-width awareness. Meanwhile, rich pretty-printing (`pprint`/`epprint`) requires configurable layout options (`indent`, `width`, `depth`, `compact`, `expand`, `sortKeys`, `maxItems`, `maxStringLength`, `color`) without causing a combinatorial explosion in Telos's exact-selector `ModuleFunctionTable`.

## Decision

1. **Paired `RuntimeIo` sinks**: Replace the single VM output sink with `RuntimeIo { stdout, stderr }` (`StdoutOutput`, `StderrOutput`, and dual `BufferedOutput` handles). Migrate `VM::write_unhandled_scheduler_failures` from `stdout` to `stderr`.
2. **Terminal metadata on `RuntimeOutput`**: Add `is_tty(&self) -> bool` and `terminal_width(&self) -> Option<usize>` (plus `BufferedOutput::with_terminal(tty, width)` for deterministic tests). Color precedence: explicit `color:` > `NO_COLOR` > `CLICOLOR_FORCE` > `TERM=dumb` > `is_tty()`.
3. **Native Wadler-Lindig + ANSI pretty-printer**: Implement layout wrapping, truncation, cycle detection (`<cycle #N>`), and 16-color semantic ANSI highlighting natively in `telos-core` with `indent: 2` (modern JSON/Rust/Rich convention) and auto-detected terminal width (fallback `80`).
4. **Dual `**options` + `options: PrettyOptions` API**: Define `data PrettyOptions` in `universe.io` as the single schema source of truth with named presets (`default`, `compact`, `expanded`, `plain`) and a labeled `with(<field>: ...)` chained builder family (forward-compatible with a future general `**options: **Data` RFC), and expose both flat `pprint(val, **options)` (compile-time validated against `PrettyOptions` fields, zero heap allocation) and `pprint(val, options: PrettyOptions)` for reusable configs (plus `**record` expansion via `InvokeIntrinsicPack`).
5. **I/O error handling**: Surface host sink write failures as catchable Telos `IoError`; handle uncaught `BrokenPipe` (`EPIPE`) cleanly at `telos-cli` exit.

## Consequences

- **Positive**: Clean stdout/stderr separation for pipes, `dbg`, and golden tests; zero-dependency Rich-style terminal debugging; flat ergonomic ad-hoc calls without sacrificing reusable typed configs or bloating the selector table.
- **Negative**: Requires adding terminal-width probing (`TIOCGWINSZ` / platform equivalent) in `StdoutOutput`/`StderrOutput` and schema-validated labeled rest checking in `telos-semantic`.
