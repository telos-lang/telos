# Phalcom

Phalcom is a class-based, object-oriented language implemented in Rust. It compiles source to bytecode and runs it on a stack-based VM, with a Smalltalk-style object model (classes, metaclasses, message-send dispatch). The bootstrap core library is written in Phalcom itself (`phalcom-core/core/core.ph`).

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
| `phalcom-ast` | Lexer, tokens, AST, lex and parse errors. |
| `phalcom-common` | Source ranges, ref and pointer helpers. |
| `phalcom-core` | Compiler, bytecode and VM, object model, core-class primitives, `phalcom` CLI. |
| `phalcom-repl` | Interactive REPL on `reedline`. Not LSP-backed ([PDR-0009](docs/pdr/0009-defer-lsp-backed-repl-surface.md)). |

## Build, run, test

```sh
cargo build                              # build the whole workspace
cargo run -p phalcom-core --bin phalcom  # run the phalcom CLI (interpreter)
cargo run -p phalcom-repl                # start the REPL
cargo test                               # run tests
cargo clippy --workspace                 # lints
```

Focused gates:

```sh
scripts/test.sh ast                       # AST integration target
scripts/test.sh core                      # all core tests
scripts/test.sh lang concurrency          # one language-corpus label
scripts/test.sh invariants                # object-model invariants
scripts/test.sh lsp                       # all LSP stages
scripts/test.sh repl                      # REPL integration target
scripts/test.sh workspace                 # tests + doctests + Clippy
scripts/test.sh full                      # workspace gate + ordinary build
```

Benchmarks: `scripts/bench.sh vm | criterion <filter> | perf --bench-only | wren <names> | math`. Full list in the docs file above.

## Conventions

- **Rustdoc is mandatory.** Every crate and module has a `//!` doc; every public item has a `///` doc, including fields and variants. Rules and enforcement (`#![warn(missing_docs)]`, clean `cargo doc`): [docs/rust-documentation-guidelines.md](docs/rust-documentation-guidelines.md). Undocumented public API is an incomplete change.
- Rust 2024 across all crates. Shared deps are pinned in the root `[workspace.dependencies]`.
- Errors use `thiserror`. The diagnostics renderer is in-house ([PDR-0014](docs/pdr/0014-diagnostics-renderer-is-in-house.md)). Surface spans via `phalcom-common` ranges.
- The object model is Smalltalk-style: method lookup keys on signature symbols (arity and kind encoded), so `foo` and `foo(_)` can coexist. Read [object-model.md](docs/__unstructured__/spec/current/object-model.md) for the target design and current deviations before changing class or metaclass wiring.

## graphify

`graphify-out/` holds the knowledge graph: god nodes, communities, cross-file relationships.

- Codebase questions: run `graphify query "<question>"` first. Use `graphify path "<A>" "<B>"` and `graphify explain "<concept>"` for focused lookups. Prefer these over GRAPH_REPORT.md or raw grep.
- Broad architecture: `graphify-out/wiki/index.md` if it exists, then GRAPH_REPORT.md.
- After code edits: `graphify update .` (AST only, no LLM).
