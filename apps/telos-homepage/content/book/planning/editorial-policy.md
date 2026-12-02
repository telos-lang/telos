# Editorial and semantic policy

Status: proposed.

## Authority hierarchy

1. Current authoritative docs/spec language and package contracts.
2. Ratified decisions and applicable amendments; resolve conflicts with the owning specification.
3. Actual exported package source for concrete API spelling.
4. Compiler/runtime tests and reproducible receipts for implementation claims.
5. Developer recommendations, explicitly non-normative.

Legacy wiki and historical examples are leads, not authority. If normative material conflicts with implementation, document the gap and link a task; do not silently rewrite semantics.

## Writing rules

Use concrete problems and domain-specific identifiers. Introduce one primary idea at a time and compose it with already taught concepts. Explain identity versus equality, nominal versus structural conformance, capability evidence versus authority, and static versus runtime execution precisely. Use readable labels and consistent formatting; avoid toy examples as the only motivation. Favor ordinary direct code until a more advanced abstraction removes real complexity.

## Example classification

- Verified: complete source, pinned toolchain/checkout and successful required checks.
- Expected rejection: negative source with verified relevant diagnostic.
- Check-only: typechecked, not executed; state why.
- Spec-level: authoritative semantic example but implementation not verified.
- Design sketch: proposed application API or incomplete source, explicitly marked.
- Blocked: named failing check with recorded evidence and task reference.

Example verification and prose readiness are independent dimensions. A chapter can be editorially reviewed while its example is blocked. Never label an example verified from source presence alone.

## Code fences and documentation

Use Telosdoc's current recognized fence modes where applicable: telos, telos no_run, telos compile_fail, telos ignore. Fences identify intent; they are not proof that a runner exists or has executed. Prefer source-backed excerpts over manually maintained copies. Explain imports, context, expected output and intentionally omitted helpers.

References: [Telosdoc examples](../../../../../docs/spec/telosdoc/examples.md), [language format](../../../../../docs/spec/telosdoc/language-format.md), [semantic links](../../../../../docs/spec/telosdoc/semantic-links.md).

## Review checklist

- Is the pattern needed? Is a simpler abstraction shown?
- Does the code use current source grammar and library APIs?
- Are behavioral laws, type guarantees, and application obligations separated?
- Are effects, mutability, authority, performance assumptions and failure paths stated?
- Are runnable and negative claims backed by receipts?
- Are cross-links current and duplication avoided?

## Pattern recipes

The [pattern recipe standard](../patterns/recipe-standard.md) requires full source bundles, breakdowns and demonstrations for substantive pattern chapters. This refines the general editorial policy; it does not waive evidence requirements for advanced or unfinished features.

## Visual evidence

Follow the [visual design system](../visuals/design-system.md) and [diagram authoring workflow](../visuals/README.md). A diagram may explain semantics or source-backed organization, but is not a verification receipt.
