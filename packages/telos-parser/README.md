# Telos self-hosted parser

`telos-parser` (namespace `telos_parser`) is a native Telos frontend library
for the future self-hosted compiler. It preserves source syntax independently
of type elaboration, dispatch, lowering and execution. It replaces the old
conceptual `examples/telos-parser` draft, which remains in Git history.

## Public API

```telos
from telos_parser import (
  SourceDocument,
  lex(_),
  parseModule(_),
  parseExpression(_),
  parseType(_),
  parsePattern(_),
  parseSelector(_),
)

let result = parseExpression(SourceDocument("a + b * c"))
let node = result.arena.get(result.root)
```

All parse entry points return source, a lossless physical token store, typed
syntax arena, root, diagnostics and parsed interpolation fragments. The five
nominal syntax-ID categories cannot be interchanged accidentally. IDs are local
to their arena; source ownership is documented rather than enforced by a
generative type.

Spans are half-open UTF-8 byte ranges. The outer token store includes trivia
and one EOF sentinel. The logical-trivia projection suppresses continuation newlines without altering physical token identity or span. Interpolation expressions use separate token stores and
arenas, with absolute outer-source spans and parent/string-part identities.
Their diagnostics are rebased into the outer parse result.

## Architecture

```text
src/
  .telos                  Public package facade
  source.telos            UTF-8 coordinates, source documents and spans
  token.telos             Physical alphabet, token store, string payloads
  diagnostic.telos        Source-ranged diagnostics
  lexer.telos             Lossless scanner and literal decoding
  lexical/
    punctuation.telos     Pure longest-match punctuation recognizer
  operators.telos         Pratt binding powers and associativity
  result.telos            Parse outputs and interpolation fragment ownership
  parser.telos            Concrete session and public fragment entry points
  grammar/
    state.telos           Cursor, contextual flags, checkpoints and recovery
    context.telos         Typed cross-domain recursion contract
    expressions.telos     Prefix, postfix, Pratt and relation grammar
    products.telos        Arguments, collections, tuples and records
    closures.telos        Closure parameter lanes and attachment
    control.telos         Conditional, loop, match and exception grammar
    selectors.telos       Selectors and callable acquisition
    types.telos           Type forms, generic arguments and projections
    patterns.telos        Pattern lanes and structural capture
    headers.telos         Modifiers, attributes, parameters and constraints
    members.telos         Nominals, members, protocols and implementations
    data.telos            Product/sum candidates and phase validation
    items.telos           Bindings, module directives and item sequences
  syntax/
    .telos                Stable syntax facade
    identity.telos        Nominal IDs and generic node envelope
    arguments.telos       Argument lanes, products and closure parameters
    selectors.telos       Selector and reference syntax
    control.telos         Match arms and handlers
    expressions.telos     Expression sum
    types.telos           Type forms and record keys
    patterns.telos        Pattern sum and entries
    headers.telos         Shared declaration metadata
    members.telos         Member syntax
    declarations.telos    Data, nominal, function and implementation syntax
    modules.telos         Module dependencies and selections
    items.telos           Item sum
    arena.telos           Typed allocation and rollback
tests/
  .telos
  main.telos
  lexer_test.telos
  parser_test.telos
  declaration_test.telos
  conformance_test.telos
  normalize_expression.telos
  differential_test.telos
  lexer_differential_test.telos
```

### Dependency and ownership rules

The grammar modules do not reopen a foreign nominal class. Instead, each
production is a normal generic module function constrained by
`C |= GrammarContext`. The context gives it shared `ParserState` access
and typed recursive routes for productions owned by other modules. The
concrete session implements those routes by delegation. Local grammar helpers
call each other directly.

Cursor mutation, token splitting, rollback and recovery remain owned by
`ParserState`. Cross-domain grammar recursion is explicit. Syntax modules
depend on nominal IDs and smaller syntax products rather than one another's
recursive arena values. The root syntax module re-exports the stable API;
grammar implementation details are not exposed as package-root child modules.

### Source preservation and formation

The parser intentionally does not perform name lookup, type elaboration,
dispatch or semantic construction. Braced data bodies retain ordered neutral
candidates. Ambiguous result-only variant/behavior heads are not classified
by capitalization or speculative type lookup. Their authoritative grammar
distinction remains an open specification/formation issue.

## Verification

From the repository root, after a coherent compiler and Universe are published:

```sh
target/debug/archon check --toolchain "$PWD" \
  --manifest-path packages/telos-parser/Archon.toml --offline --plain

target/debug/archon test --toolchain "$PWD" \
  --manifest-path packages/telos-parser/Archon.toml --offline --plain --test runtime
```

Independent checks that do not require Universe bootstrap:

```sh
p=packages/telos-parser
python3 "$p/verification/check-layout.py"

# Replace <hash> with the actual compatible local rlib suffix.
"$p/verification/check-source-syntax.sh" \
  target/debug/deps/libtelos_ast-<hash>.rlib

"$p/verification/check-source-syntax.sh" \
  target/debug/deps/libtelos_ast-<hash>.rlib \
  "$p"/verification/probes/*.telos "$p"/verification/fixtures/reference/*.telos
```

The source audit verifies syntax in all nested implementation and test modules.
The layout check verifies relative module paths, acyclic local dependencies,
test registration and context/delegation route structure. Neither performs
semantic compilation.

### Corpus verification

```sh
python3 packages/telos-parser/verification/run-corpus.py \
  --rlib target/debug/deps/libtelos_ast-<hash>.rlib \
  --corpus all --reference-only
```

Remove `--reference-only` to execute isolated, time-bounded native Testkit
batches. The runner compares acceptance on reference-valid inputs and
lossless token coverage, not normalized AST equality. Ratified grammar
fixtures remain separate from the current Rust acceptance oracle.

See [completion gates](verification/completion.md), [coverage](verification/coverage.md),
[blockers](verification/blockers.md), and [verification results](verification/results.md).
Source syntax acceptance is not a certification of self-hosted parity.

### Differential verification

Two independent Rust oracles generate checked-in native Testkit expectations. The expression oracle normalizes a shared pre-lowering expression subset, preserving operator and operand order, relation chains, call lanes, ranges and membership particles. The lexical oracle compares logical token categories and UTF-8 spans. Native EOF remains at the physical document endpoint, unlike Rust's last-significant-token endpoint.

```sh
p=packages/telos-parser
python3 "$p/verification/generate-differential.py" --rlib target/debug/deps/libtelos_ast-<hash>.rlib
python3 "$p/verification/generate-lexer-differential.py" --rlib target/debug/deps/libtelos_ast-<hash>.rlib
python3 "$p/verification/check-syntax-shapes.py"
```

The generators verify fixture drift without running Telos; use `--write` only for intentional, reviewed expectation updates. The static syntax-shape audit checks package-owned qualified case names and explicit constructor/pattern lane counts. None substitutes for semantic compilation or native runtime comparisons.
