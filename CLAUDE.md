# Telos

Telos is a class-based, object-oriented language implemented in Rust. It compiles source to bytecode and runs it on a stack-based VM, with a Smalltalk-style object model (classes, metaclasses, message-send dispatch). The bootstrap core library is written in Telos itself (`telos-core/core/core.telos`).

## Knowledge sources: read before sweeping the tree

1. **This file**: always-loaded map of crates, commands, and conventions.
2. **graphify**: structure (where X is defined, what calls it, what a change breaks). Rules in [graphify](#graphify).
3. **claude-mem / mem-search**: intent and history (why a decision was made, whether a problem was hit before). Object-model and metaclass rationale lives there, not in code.

Rule of thumb: **structure goes to graphify, intent and decisions go to mem-search, orientation goes to this file.**

Per-file layout, benchmark commands, and graphify details: [docs/workspace-layout.md](docs/workspace-layout.md).

## Workspace

Cargo workspace, edition 2024, resolver 2.

| Crate | Role |
|---|---|
| `telos-ast` | Lexer, tokens, AST, lex and parse errors. |
| `telos-common` | Source ranges, ref and pointer helpers. |
| `telos-core` | Compiler, bytecode and VM, object model, core-class primitives. |
| `telos-cli` | The `telos` binary: resolved-world compile, check, and run; artifact tools; `telos dev` development interpreter. |
| `telos-repl` | Interactive REPL on `reedline`. Not LSP-backed ([PDR-0009](docs/pdr/0009-defer-lsp-backed-repl-surface.md)). |

## Build, run, test

```sh
cargo build                              # build the whole workspace
cargo run -p telos-cli --bin telos -- dev run <file>  # run a .telos file (development interpreter)
cargo run -p telos-repl                # start the REPL
cargo test                               # run tests
cargo clippy --workspace                 # lints
```

Focused gates:

```sh
scripts/test.sh ast                       # AST integration target
scripts/test.sh core                      # all core tests
scripts/test.sh lang concurrency          # one language-corpus label
scripts/test.sh invariants                # object-model invariants
scripts/test.sh dev                       # telos dev CLI (exit codes, tracebacks)
scripts/test.sh lsp                       # all LSP stages
scripts/test.sh repl                      # REPL integration target
scripts/test.sh workspace                 # tests + doctests + Clippy
scripts/test.sh full                      # workspace gate + ordinary build
```

Benchmarks: `scripts/bench.sh vm | criterion <filter> | perf --bench-only | wren <names> | math`. Full list in the docs file above.

## Conventions

- **Rustdoc is mandatory.** Every crate and module has a `//!` doc; every public item has a `///` doc, including fields and variants. Rules and enforcement (`#![warn(missing_docs)]`, clean `cargo doc`): [docs/rust-documentation-guidelines.md](docs/rust-documentation-guidelines.md). Undocumented public API is an incomplete change.
- Rust 2024 across all crates. Shared deps are pinned in the root `[workspace.dependencies]`.
- Errors use `thiserror`. The diagnostics renderer is in-house ([PDR-0014](docs/pdr/0014-diagnostics-renderer-is-in-house.md)). Surface spans via `telos-common` ranges.
- The object model is Smalltalk-style: method lookup keys on signature symbols (arity and kind encoded), so `foo` and `foo(_)` can coexist. Read [object-model.md](docs/__unstructured__/spec/current/object-model.md) for the target design and current deviations before changing class or metaclass wiring.

## graphify

`graphify-out/graph.json` is a navigation index for code relationships.

- For fast source navigation, use `.agents/skills/graphify/SKILL.md`: ask a focused graph question, then confirm the result in current source.
- For graph builds, updates, exports, or tooling maintenance, use `.agents/skills/graphify-maintain/SKILL.md`.
- Refresh only when requested or when a stale graph is needed for the task; do not update after every code edit.
