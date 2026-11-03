---
id: LANG009.C1.P6
category: LANG
program: LANG009
checkpoint: LANG009.C1
kind: implementation-plan
status: COMPLETE
completion: IMPLEMENTED
verification: UNVERIFIED
depends_on:
  - LANG009.C1.P1
  - LANG009.C1.P4
---

# LANG009.C1.P6 — Single-line expression bodies

## Goal

Use the accepted `= expression` form for maintained callable members whose
current block contains one plainly visible expression on the same line. Keep
the declaration head, modifiers, and expression unchanged.

## Authority

TDR-0105 and the callable specifications define expression bodies. A method,
getter, or setter expression body evaluates once and returns that expression's
result. Initializers require block bodies. The parser recognizes the member
category before interpreting `=`, so this migration changes only body spelling.

## Scope

- Maintained tracked `.telos` source, excluding `**/archive/**` and
  `**/archived/**`.
- Embedded Telos snippets in maintained Rust test/example sources when the
  declaration is plainly a same-line member body.
- Pre-cutover input/output strings owned by a migration tool are excluded when
  their block shape is part of that tool's migration coverage. The C4
  mutability migration fixtures are one such case.
- Class and implementation methods, getters, and setters. Do not convert
  initializer bodies or stored-property defaults.

## Fixed rules

- Convert only when the declaration head, opening brace, single flat expression,
  and closing brace are all on one physical line.
- Preserve modifiers and the full declaration head, including `const`,
  visibility, parameters, return type, and `Self.` placement.
- Replace `{ expression }` with `= expression`; do not change the expression.
- Skip empty bodies, `return` statements, local declarations, throws, control
  statements, semicolon-separated content, comments, nested braces, closures,
  and any ambiguous field or property form.
- Keep C4 migration-tool input/output fixtures in their original block form;
  their legacy syntax and block assignments are the subject of that tool's
  coverage.
- Do not rewrite multiline bodies, initializer bodies, or `.new(...)` calls.

The line shape is a discovery heuristic. Before changing a candidate, confirm
that it is a member declaration with one expression body. When the source shape
does not make that clear, leave it unchanged and record the category.

## Work and verification

The migration is divided by disjoint source roots. Each worker owns only its
assigned paths and preserves the inherited dirty tree. The primary agent owns
the remaining source roots, checkpoint state, and integration review.

Do not add or run tests/builds in this pass. Inspect the resulting diff,
inventory the remaining ambiguous same-line bodies, and run `git diff --check`
on the changed source roots. That check establishes whitespace hygiene only.

## Acceptance

- Every confidently eligible same-line member in the assigned maintained source
  has the expression-body form.
- Each remaining same-line block candidate is either multiline in structure,
  contains statements/comments/nested braces, is an initializer/property, or is
  recorded as ambiguous or belongs to the independent C4 migration fixtures.
- No declaration head, expression, selector, side, or construction call changes.
- Update the checkpoint, walkthrough, and handoff with counts, exclusions, and
  the `IMPLEMENTED / UNVERIFIED` classification. Gate A remains open until its
  verification work completes.
