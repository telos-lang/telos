# Comparative Research Report: Gleam (`gleam-lang/gleam` Rust LSP)

**Date:** 2026-12-23  
**Ecosystem:** `gleam-lang/gleam` (`compiler-core/src/language_server`)  
**Primary Telos Parallels:** Single Rust binary embedding an IO-free compiler directly inside the LSP, labeled arguments (`fn(label: value)`), label shorthand/punning (`name:` / `_: name`), algebraic sum types (`case`/`match` exhaustiveness), record fields, multi-target `typeDefinition`, and snapshot-tested LSP harnesses.

---

## 1. Architecture, Incremental Pipeline & Snapshot Test Harness

- **Single Rust Binary, Pure IO-Free Core:**
  - `gleam lsp` embeds the pure, IO-free `compiler-core` crate alongside `language-server`, wrapped by `compiler-cli` for filesystem IO (with the same core reusable in `compiler-wasm` for browser playgrounds) ([docs/compiler/README.md](https://github.com/gleam-lang/gleam/blob/main/docs/compiler/README.md), [Gleam LSP Reference](https://gleam.run/language-server/)).
  - **Pipeline:** Parser -> Untyped AST -> Dependency sorter -> Type checker (consuming `.cache` binary metadata for unchanged dependencies) -> Typed AST.
  - **LSP Fast Path:** Skips codegen and target (Erlang/JS) compilation entirely (no arbitrary code execution on workspace open), and feeds unsaved in-memory editor buffers directly into compilation.
  - *Telos Parallel:* Matches `telos-lsp`'s architecture closely; reinforces persisting compact dependency/Universe metadata (like Telos's `canonical_universe_formal_image`) so startup and incremental updates never re-check unchanged libraries.
- **Gold-Standard Rust LSP Snapshot Testing (`cargo-insta`):**
  - `compiler-core/src/language_server/tests/completion.rs` and `tests/signature_help.rs` use `cargo-insta` snapshot tests with ergonomic cursor-marker macros (`assert_completion!`) so every completion item's `label`, `kind`, `detail`, `sort_text`, `insert_text`, and `additional_text_edits` is locked against regressions in readable diffs ([gleam#3961](https://github.com/gleam-lang/gleam/issues/3961), [gleam#3515](https://github.com/gleam-lang/gleam/issues/3515), [docs/compiler/README.md](https://github.com/gleam-lang/gleam/blob/main/docs/compiler/README.md)).

---

## 2. Labeled-Argument Completion, Priority Tiers & AST-Rewriting Code Actions

- **Explicit `sort_text` Priority Tiers (`compiler-core/src/language_server/completer.rs`):**
  - Assigns deterministic numeric priority buckets formatted as `"{priority}_{label}"` ([gleam#3961](https://github.com/gleam-lang/gleam/issues/3961)):
    - `0` — `CompletionKind::Label` (labeled arguments inside call sites, rendered with trailing colon `wibble:`, `kind: Field`, `detail: Int`)
    - `1` — `FieldAccessor` (receiver fields / getters)
    - `2` — `LocallyDefined`
    - `3` — `ImportedModule`
    - `4` — `Prelude`
    - `5` — `ImportableModule` (auto-import candidates)
- **Critical Fault-Tolerance Lesson for Labeled Arguments ([gleam#3961](https://github.com/gleam-lang/gleam/issues/3961), fixed via `#4490`, merged Apr 20, 2025 for v1.11.0):**
  - Labeled-argument completion initially worked inside an empty call `Wibble(|)`, **but broke the moment the user typed a prefix** (`Wibble(w|)`) because the partial identifier inside the call parsed as an invalid expression on the incomplete AST!
  - **Second testing trap noted in `#3961`:** VS Code's built-in word-based suggestions can masquerade as LSP label completions when the label name happens to appear elsewhere in the same file. Always test labeled-argument completion against **cross-file** declarations!
- **Rich AST-Rewriting Code Actions (`code_action.rs`, 3,953+ lines as of Dec 2025, 40+ refactors, [Gleam LSP Reference](https://gleam.run/language-server/)):**
  - *Pattern match*: Generates exhaustive `case` arms with `todo` from the scrutinee's sum type.
  - *Add missing patterns*: Fills only the missing arms in an existing `match`.
  - *Fill labels*: `Date()` -> `Date(year: todo, month: todo, day: todo)`.
  - *Add omitted labels*: Converts positional arguments to explicit labeled arguments.
  - *Use label shorthand syntax*: `name: name` -> `name:` (exact analog of Telos `name: name` <-> `_: name` label punning!).
  - *Fill unused fields*: `Pokemon(..)` -> `Pokemon(id:, name:, moves:)`.

---

## 3. Go-to-Definition & Multi-Target Type Definition

- **Comprehensive AST Definition Coverage ([Gleam LSP Reference](https://gleam.run/language-server/)):**
  - Go-to-definition uniformly covers: constants, custom type variants, functions, import statements (including unqualified values and types), modules, record fields, type annotations, and variables.
  - Direct benchmark for Telos's `P0-12` (`G1`–`G11`) coverage matrix: users expect zero "dead zones" across patterns, type annotations, variants, and expressions.
- **Multi-Target `textDocument/typeDefinition`:**
  - Triggering Go-to-Type-Definition on an expression collects **all** nominal types participating in that expression's type (e.g., `Result<Bool, CliError>` -> `Result`, `Bool`, `CliError`) and returns all of their declaration locations so VS Code opens a quick picker!
  - *Telos Fit:* Extremely useful for Telos generic types, union types (`A | B`), and typed-route expressions.

---

## 4. Hover & Signature Help

- **Broad Hover Coverage:**
  - Shows types, documentation, and contextual details on: constants, import statements (including unqualified items), module functions, module qualifiers, patterns, record fields, `..` (showing the remaining ignored fields in a record pattern!), type annotations, and values ([Gleam LSP Reference](https://gleam.run/language-server/)).
- **Labeled Signature Help:**
  - Displays each parameter's type alongside its external label for labeled-argument calls, verified with dedicated `tests/signature_help.rs` snapshot suites ([gleam#3515](https://github.com/gleam-lang/gleam/issues/3515)).

---

## 5. Concrete Telos Design Blueprint & Verification Tests

| Pattern Adopted | Target Telos Crate / File | Concrete Implementation Spec | Verification Test |
|---|---|---|---|
| Explicit `"{tier}_{label}"` `sort_text` tiers | `telos-lsp/src/completion.rs` | Rank `0_Label` > `1_ExactType` > `2_OwnMember` > `3_TraitMember` > `4_Local` > `5_ImportedPrelude` > `6_UniversalObject` > `9_Operator`. | `completion_sort_text_enforces_tier_ordering` |
| Partial-prefix labeled-arg recovery (`foo(to|)`) | `telos-lsp/src/completion.rs`, `telos-parser` | Recover partial labeled-arg prefixes inside calls (`foo(to|)` and `foo(a, env|)`) and verify against **cross-file** callables so VS Code word suggestions cannot mask failures. | `cross_file_labeled_arg_completion_with_partial_prefix` |
| Multi-target `typeDefinition` | `telos-lsp/src/navigation.rs` | Collect all constituent nominal types of generic/union/route expression types and return `GotoDefinitionResponse::Array(locations)`. | `type_definition_returns_all_generic_and_union_targets` |
| High-ergonomics AST code actions | `telos-lsp/src/code_action.rs` | Add *Fill match arms*, *Add missing match arms*, *Fill selector labels*, *Toggle label punning (`name: name` <-> `_: name`)*, and hover on `..` rest patterns. | `code_action_fill_labels_and_match_arms` |
| Snapshot-driven LSP test harness | `telos-lsp/tests/` | Add cursor-marker snapshot helper (`assert_completion!`, `assert_signature_help!`) locking full `label`, `sort_text`, `insert_text`, `detail`, and `LabelOffsets` output. | `ide_experience_regression` snapshot suite |
