---
id: LANG009.C1.P7
kind: implementation-walkthrough
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# LANG009.C1.P7 walkthrough — explicit callable signatures and inferred stored-property heads

## Outcome

P7 implements the clarified member-category grammar and extends the explicit
public-signature rule to top-level module functions. P7 is
`IN_PROGRESS / PARTIAL / UNVERIFIED`. LANG009.C1 is not accepted, and
LANG009.C2 remains proposed.

## Rules recorded

- `name = expr` and `Self.name = expr` are stored properties, never getters.
  Their type comes from the initializer expression. Later assignments do not
  revise it.
- An implicit property with neither a type nor an initializer is rejected. A
  `via` property may use its canonical backing field's type.
- `name: T [= expr]` is typed storage. `name -> T = expr` is a getter.
- Methods require typed parameters and an explicit result type. Index accessors
  follow the same explicit-signature rule.
- Top-level `fn` module functions follow the same public-signature rule: every
  parameter is typed, and every function or getter-form function declares
  `-> T`. This includes native and intrinsic declarations. The rule is recorded
  as AMEND-07 (scope expansion) in the functions specification, TDR-0105, the
  P7 plan, and the checkpoint.
- Local closure inference and the initializer's class-result contract remain
  separate rules.
- `.new(...)` and `super.new(...)` are preserved for Gate B. C2's switch to
  `Type(...)` and `super(...)` waits until C1 is accepted.

The normative rules for these points are in `source-declarations.md` and
`bindings-and-fields.md`.

## Work completed

- The parser and semantic layer classify bare assignment heads as properties.
  Field types are inferred through the canonical field-signature query.
- Acyclic property dependencies are evaluated dependency-first. Cyclic inferred
  properties remain unknown.
- The parser rejects untyped implicit properties without an initializer.
- The module-function parser requires typed parameters and a result annotation
  before it parses the body. Validation order: modifiers, name and generics,
  typed parameters, required result, where clause, body, then body-required and
  body-forbidden checks. Parameter errors span the parameter. Missing-result
  errors span the function name.
- Source migrations covered core fixtures, LSP and VS Code fixtures, semantic
  fixtures, package, example and benchmark sources, and embedded Rust-hosted
  Telos snippets.
- The same-line expression migration converted flat single-expression `{ expr }`
  bodies to `= expr`. The first pass converted 178 `.telos` bodies and 50
  Rust-hosted declarations. A later sweep covered Archon, semantic and core
  sources.
- `telos-ast/tests/module_functions.rs` was reconciled. Result types were added
  to the affected inputs, and the new test
  `module_functions_require_typed_parameters_and_an_explicit_result` was added.
- A read-only architecture review of the canonical inference path found no
  blocking issue. This was an architecture review only, not behavioral
  verification.

## Module-function corpus sweep

The sweep was completed in this session.

- `.telos` files: no top-level `fn` module-function declaration remains. A
  search of every `.telos` file, including gitignored paths, found none. The
  maintained `.telos` source already uses method syntax such as
  `Self.approx(_ a: Number, _ b: Number) -> Bool`.
- Rust-hosted Telos sources: four declarations lacked a parameter type or a
  result type, and all four were fixed. Three Rust files were touched.
  - `telos-semantic/tests/semantic/integration/advisory_analysis.rs`: two
    `fn pi() { 1 }` snippets became `fn pi() -> Int { 1 }`, in
    `module_functions_mark_aggregate_products_partial_without_losing_other_facts`
    and `module_function_interface_extraction_remains_explicitly_unsupported`.
  - `telos-ast/tests/impl_syntax.rs`: in
    `test_parse_impl_rejects_nested_in_block`, `fn foo() {` became
    `fn foo() -> Int {`. The nested-impl rejection assertion is unchanged.
  - `telos-doc-site/src/highlight.rs`: in `output_without_spans_is_the_source`,
    `fn f() { ... }` became `fn f() -> Int { ... }`. The test only checks a
    lexical round trip, so its assertion is unchanged.
- Rust test assertions updated: none. No assertion depended on the text of a
  changed function.
- Intentional negatives left intact in `telos-ast/tests/module_functions.rs`:
  lines 151 to 154 and 159 (nested and member-body function rejection), and
  lines 166 to 171 (missing parameter type and missing result annotation). That
  file was already reconciled and was not edited in this pass.
- Ambiguous, left unchanged: `telos-ast/tests/lexer.rs:43`
  (`fn add(a, b) { return a + b }`). It is a lexer snapshot input. Changing it
  would require regenerating an insta snapshot, and that needs a test run this
  phase forbids.

## Verification

- No tests, builds, formatters, or scripts were run in P7. Verification remains
  `UNVERIFIED`.
- `git diff --check` passed for the earlier parser, spec, and migration slices.
  Checks for this closeout pass are scoped to the paths edited here.

## Follow-up

See `LANG009.C1.P7-handoff.md` for open items and the next action.
