# Telos legacy specifications

Status: **migration corpus**.

The authoritative home for accepted Telos specifications is now
[`docs/spec/`](../spec/README.md).

This `docs/specs/` tree is retained while semantic owners are migrated. It
contains substantial current material for areas that do not yet have an
accepted owner under `docs/spec/`, plus historical paths that other documents
and tooling may still reference.

## Precedence

- If a semantic domain has an owner under `docs/spec/`, that owner is
  authoritative and supersedes conflicting text here.
- If no `docs/spec/` owner exists yet, the relevant normative page here
  remains the compatibility fallback until migration.
- Buildwork, implementation plans, tests, and source code do not override an
  accepted `docs/spec/` owner.

No new normative specification should be introduced under `docs/specs/`.
Promotions should land under `docs/spec/`, with legacy paths reduced to
redirects when needed.

## Frequently used promoted owners

- [Callables](../spec/lang/callables/INDEX.md)
- [Typed dispatch](../spec/lang/dispatch/README.md)
- [Type forms and reified type values](../spec/lang/typing/type-values.md)
- [Runtime reflection](../spec/lang/reflection/README.md)
- [Structural reflection](../spec/lang/reflection/structural.md)
- [Core traits and capabilities](../spec/lang/traits/README.md)
- [Diagnostics, errors, and guest raises](../spec/lang/diagnostic/README.md)
- [Ellipsis](../spec/lang/objects/ellipsis.md)
- [Class tower](../spec/lang/objects/class-tower.md)
- [Final members](../spec/lang/objects/final-members.md)
- [`unimplemented()`](../spec/lang/intrinsics/unimplemented.md)
- [`unsupported()`](../spec/lang/intrinsics/unsupported.md)
- [`unreachable()`](../spec/lang/intrinsics/unreachable.md)
- [`then` control-flow forms](../spec/lang/control-flow/then-forms.md)
- [Collections](../spec/lang/collection/)
- [Toolchain](../spec/toolchain/README.md)
- [Telosdoc](../spec/telosdoc/README.md)

For the authority and promotion rules, use
[`docs/spec/README.md`](../spec/README.md).
