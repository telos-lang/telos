# Workspace layout and developer reference

Detail moved out of the root `CLAUDE.md` to keep the always-loaded file short. Structural questions still go to graphify first (see [CLAUDE.md](../CLAUDE.md#graphify)).

## Crates, file by file

### `telos-ast/src`
- `lexer.rs`, `token.rs`: lexing to a token stream.
- `ast.rs`: AST node definitions.
- `error.rs`: lex and parse diagnostics. `util.rs`, `build.rs`: support and codegen.

### `telos-common/src`
- `range.rs`: source spans and ranges. `refs.rs`: reference and handle helpers.

### `telos-core/src`
- Compiler: `compiler/` (`lib.rs`, `mod.rs`) lowers AST to bytecode.
- Bytecode and execution: `bytecode.rs`, `chunk.rs`, `vm.rs`, `frame.rs`, `interpret.rs`.
- Object model: `value.rs`, `instance.rs`, `class.rs`, `method.rs`, `signature.rs`, `callable.rs`, `closure.rs`; immediate types `boolean.rs`, `option`, `string.rs`.
- Runtime state: `universe.rs` (globals and bootstrap), `interner.rs` (symbol interning), `module.rs`, `diagnostics.rs`, `error.rs`.
- Primitives (`primitive/`): native Rust method implementations per core class. `object.rs`, `class.rs`, `method.rs`, `module.rs`, `number.rs`, `string.rs`, `symbol.rs`, `boolean.rs`, `option`, `system.rs`.
- `disasm.rs`: bytecode disassembler behind `telos dev disasm`.

### `telos-cli/src`
- The `telos` binary. `cli.rs` (argument model), `input.rs` (resolved-world compile, check, run), `dev.rs` (`telos dev`: the development interpreter over loose source).

### `telos-core/core/core.telos`
Bootstrap core library in Telos, loaded at startup to define base classes.

### `telos-repl/src`
REPL on `reedline`. `lib.rs` exposes `validator`, `snapshot`, `oracle`, `completer`, `highlighter`, `repl`. Binary: `main.rs`. Provides multi-line continuation, snapshot-oracle-backed completion, lexer-backed highlighting, and state commands such as `:reload`.

Completion and highlighting are not LSP-backed. `telos-lsp` is a declared dependency with no `use` in `telos-repl/src/`; the LSP-backed layer waits on ADR-0056 ratification ([PDR-0009](pdr/0009-defer-lsp-backed-repl-surface.md)).

## Focused developer commands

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

## Benchmarks

```sh
scripts/bench.sh vm                        # release VM baseline
scripts/bench.sh criterion bare_send       # Criterion micro-benchmark filter
scripts/bench.sh perf --bench-only         # combined timing report
scripts/bench.sh wren fib map_string       # output-verified Wren comparison
scripts/bench.sh math                      # math benchmark self-checks
scripts/bench.sh one benchmarks/wren-suite/fib.telos
```

Never quote perf numbers from memory. `SCOREBOARD.md` (perf-log) is the only source.

## Examples and specs

- Example programs: `examples/*.telos` (for example `simple.telos`, `calculator.telos`, `person*.telos`).
- Object-model design spec: `docs/__unstructured__/spec/current/object-model.md`.

## graphify details

- Community naming (`graphify label` and `cluster-only`) defaults to the `claude-cli` backend through the fish wrapper at `~/.config/fish/functions/graphify.fish`, billed to the Claude plan. A real LLM API key, if set, takes precedence. `graphify update` does no labeling and reuses existing names.
- Other subcommands: `graphify affected "<symbol>"` (reverse impact of a change).
