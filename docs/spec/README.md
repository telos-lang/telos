# Telos specifications

Status: **authoritative root for Telos NEXT**, established 2026-11-16.

`docs/spec/` is the home of accepted, normative Telos specifications. New
semantic authority lands here. A document elsewhere may be design history,
implementation evidence, a migration source, or a fallback for a domain that
has not yet been promoted, but it does not override an owner under
`docs/spec/`.

## Authority and precedence

When documents overlap, apply these rules in order:

1. A `docs/spec/` document that explicitly owns a semantic concept governs
   that concept.
2. `docs/specs/` is the legacy specification corpus during migration. A
   legacy page may remain the current fallback only where no `docs/spec/`
   owner has been established for that semantic domain.
3. `docs/buildwork/` contains proposals, decision history, probes, and design
   work. A buildwork decision becomes current language authority only when it is
   adopted into `docs/spec/`.
4. Implementation plans, checkpoints, tests, and source code are evidence about
   implementation status; they do not silently redefine an accepted
   specification.
5. Where implementation and an accepted specification disagree, record the
   discrepancy explicitly rather than creating a second normative owner.

A promoted specification supersedes conflicting legacy text for its owned
domain even when old links remain during migration.

## Current accepted areas

| Area | Canonical location |
|---|---|
| Callable syntax and callable values | [lang/callables/](lang/callables/INDEX.md) |
| Dispatch, route sets, surfaces, callable capabilities, interception | [lang/dispatch/](lang/dispatch/README.md) |
| Current implemented architecture (attributes, testing, dispatch) | [arch/](arch/README.md) |
| Object/value/class semantics | [lang/objects/](lang/objects/) |
| Product `data`, components, construction, initialization, behavior, recognized products and `const data` | [lang/product/](lang/product/README.md) |
| Closed sums and exact variants | [lang/product/sums-and-variants.md](lang/product/sums-and-variants.md), [lang/objects/enums.md](lang/objects/enums.md) |
| Type forms and reified type values | [lang/typing/type-values.md](lang/typing/type-values.md) |
| Runtime typing, route, and metadata reflection | [lang/reflection/](lang/reflection/README.md) |
| Product/Sum structural reflection | [lang/reflection/structural.md](lang/reflection/structural.md) |
| Core traits and capabilities | [lang/traits/](lang/traits/README.md) |
| Diagnostics, errors, and guest raises | [lang/diagnostic/](lang/diagnostic/README.md) |
| Ellipsis value semantics | [lang/objects/ellipsis.md](lang/objects/ellipsis.md) |
| Bottom-producing intrinsics | [lang/intrinsics/](lang/intrinsics/README.md) |
| `then` control-flow forms | [lang/control-flow/then-forms.md](lang/control-flow/then-forms.md) |
| Collection literal syntax and typing | [lang/collection/sequence-literals.md](lang/collection/sequence-literals.md) |
| Universe collection families and APIs | [universe/collection/collection-families.md](universe/collection/collection-families.md) |
| Numeric language specifications already promoted | [lang/numeric/](lang/numeric/) |
| Portable compiler artifacts | [compiler/telosc.md](compiler/telosc.md) |
| Toolchain | [toolchain/](toolchain/README.md) |
| Telosdoc | [telosdoc/](telosdoc/README.md) |

This table is an index, not an exhaustive ownership registry. Individual
specification pages state their semantic ownership.

## Legacy migration

`docs/specs/` still contains substantial current material for domains not yet
promoted, including the deeper type algebra/solver registry, static evaluation,
full structural product/sum typing, generic constraints, I/O, text, numerics,
randomness, and VM semantics. Those pages remain migration inputs and fallback owners only until a
corresponding accepted owner is established here.

Do not add new normative documents to `docs/specs/`. When a legacy domain is
resolved sufficiently to become authoritative:

1. move or rewrite its semantic owner under `docs/spec/`;
2. remove proposal-only claims that are not part of the accepted contract;
3. update cross-references to the new owner;
4. replace unavoidable legacy entry points with a short non-normative redirect;
5. remove obsolete buildwork copies when no unresolved proposal residue remains.

## Promotion standard

Language specification promotion requires a settled semantic contract.
Implementation differences are recorded explicitly; accepted language rules
are not silently rewritten to match incomplete code.

Architecture promotion is stricter: `docs/spec/arch/` describes completed
implementation slices with current source evidence and available verification
receipts. Implementation requirements, assignments, handoffs, prospective
certification matrices and unresolved target designs belong outside this
tree, even when their design was approved. A source map is not itself a
passing test receipt. Do not infer subsystem completeness from a focused
slice. See [architecture authority](arch/README.md).
