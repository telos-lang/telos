# Pattern matching conformance cases

Each source declares its test phase (`@!phase.parse`, `@!phase.check`,
`@!phase.compile`, or `@!phase.run`) and carries its own TelosDoc expectations.

The suite mirrors the structure of the pattern matching specification:

| Directory | Scope | Status |
|---|---|---|
| `literals/` | Exact discrete literals (`Bool`, `Char`, `Int`, `String`, `Symbol`), normalization, `Int` vs `Float`, zero-dispatch equality | Active |
| `ranges/` | Discrete `Int` and `Char` ranges (`a..b`, `a..=b`, `..b`, `..=b`, `a..`), arbitrary-precision bounds, surrogate-gap exhaustiveness, zero-dispatch ordering | Active |
| `or_patterns/` | Top-level and nested `P1 \| P2`, left-to-right priority, union binding type joins, reachable-only proof intersection | Active |
| `warnings/` | Non-fatal semantic warning fixtures (`match.unreachable-arm`, `pattern.singleton-range`, etc.) | Active |
| `negative/` | Parse, semantic, compile, and runtime rejections covering normative diagnostic codes | Active |
| `products/` | Nominal products, closed sums, `Tuple`, and `Record` patterns | Active |
| `collections/` | Canonical `List`/`Array`/`Vector` sequences and `Map` patterns | Active |
| `type_tests/` | General `P is T` / `is T` / `TestOf<B>` patterns | Active |
| `selectors/` | Selector and selector-pattern matching and interception routing | Active |
| `guards/` | Match guards, rollback, and trusted guard refinements | Active |
| `predicate/` | Compiler-owned `matches` / `not matches` predicates | Active |
| `sites/` | Unified `let`, `let mut`, `const`, `for`, `if let`, and `while let` sites | Active |
| `static_eval/` | Compile-time `const` evaluation / runtime parity (`MATCH-I05`) | Active |

Run focused subjects with `TELOS_CORPUS_CASE`:

```sh
export TELOS_UNIVERSE_ARTIFACT=''
export RUST_MIN_STACK=33554432

# All pattern matching cases
cargo test -p telos-core --test language-corpus corpus::patterns -- --exact --nocapture

# One subject directory
TELOS_CORPUS_CASE=patterns/literals cargo test -p telos-core --test language-corpus corpus::patterns -- --exact --nocapture
TELOS_CORPUS_CASE=patterns/ranges cargo test -p telos-core --test language-corpus corpus::patterns -- --exact --nocapture
TELOS_CORPUS_CASE=patterns/or_patterns cargo test -p telos-core --test language-corpus corpus::patterns -- --exact --nocapture
TELOS_CORPUS_CASE=patterns/warnings cargo test -p telos-core --test language-corpus corpus::patterns -- --exact --nocapture
TELOS_CORPUS_CASE=patterns/negative cargo test -p telos-core --test language-corpus corpus::patterns -- --exact --nocapture

# One exact driver
TELOS_CORPUS_SINGLE=1 TELOS_CORPUS_CASE=patterns/literals/booleans.telos \
  cargo test -p telos-core --test language-corpus corpus::run_selected_case -- --exact --nocapture
```
