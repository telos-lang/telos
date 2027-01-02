# Brace-less `then` forms

Status: **authoritative for Telos NEXT**, ratified and implemented 2026-11-15; promoted 2026-11-16.

Semantic ownership: brace-less control-flow/body expressions for `let`, `if`, `if let`, `while`, `while let`, and `for`; the `then` separator; binding-position reservation of `then` and `in`; and brace-block versus record-literal disambiguation.

## Forms

```telos
let P = E1 then E2              // let expression; P is bound only in E2
let P: T = E1 then E2
if C then A else B               // branches are any expressions
if let P = E then A else B
while C then E
while let P = E then E
for P in E then E
```

A braced body in any of these positions is an expression written with
braces (`{ ... }`). `if c { ... } else { ... }` is the braced spelling of
the same conditional and needs no separate production.

## Rules

- **THEN-LET-ONCE.** `E1` is evaluated exactly once, before any binding of
  `P` exists. `P` is in scope only in `E2`, never in `E1`. The value of the
  whole form is the value of `E2`. Shadowing an outer name is allowed and
  ends after `E2`.
- **THEN-IF-BRANCH.** Each branch is an ordinary expression. `else if` is an
  `if` expression as the `else` branch. `else` may start the next line.
  Without `else`, both `if` and `if let` discard any `then`-branch value and
  evaluate to `Unit`.
- **THEN-LOOP-BODY.** The body of `while`, `while let`, and `for` is any
  expression. Its value is discarded; `while` and `while let` evaluate to
  `Unit`.
- **THEN-BRACE-BLOCK.** A `{` in expression position is a lexical block,
  except when it is `{}` or a labelled record literal (`{ k: v }`,
  `{ **r, k: v }`, `{ "s": v }`, `{ [k]: v }`, `{ label, ... }`). Those stay
  record or map literals, so `Map.from({})` is unchanged.
- **THEN-KEYWORD.** `then` is a keyword. `in` stays the `for` and membership
  keyword. Neither may name a binding: not a `let` or `for` pattern name, not
  a parameter name, not a pattern variable.
- **THEN-SELECTOR.** `then` and `in` remain legal as selectors after `.` and
  as keyword labels in calls: `Pipeline().then(1)`, `Bag().in(1)`.
- **THEN-DANGLING.** A form with a missing part is a syntax error:
  `let x = value then`, `let x = then body`, `if condition then`.

## Decisions

- `for let P = E then E` has no grammar. The form `while let P = E then E`
  is the one that takes a `let` pattern.
- The old `in`-contextual body form (`let P = E in B`) is not accepted.
  Source using it migrates to `let P = E then B`.

## Migration

- `packages/universe/src/bool.telos`: `ifTrue(_ then: Dynamic)` renamed the
  parameter to `thenValue`. The argument label `_` is unchanged.

## Implementation correspondence (non-normative)

- Parser: `telos-ast/tests/parser.rs`, `bare_brace_block_*`, `let_then_*`,
  `if_then_else_*`, `if_let_then_else_*`, `loop_then_forms_*`,
  `in_and_then_*`, `in_is_reserved_*`, `dangling_then_*`, `then_and_in_*`,
  `empty_braces_*`.
- Runtime corpus: `telos-core/tests/fixtures/language/control-flow/control_flow_then_forms.telos`
  and `telos-core/tests/fixtures/language/bindings/binding_let_then_single_eval.telos`.
