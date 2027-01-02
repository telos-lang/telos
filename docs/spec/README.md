# Telos specifications

Status: **authoritative root for Telos NEXT**, established 2026-11-16.

`docs/spec/` is the home of accepted, normative Telos specifications. New
semantic authority lands here. A document elsewhere may be design history,
implementation evidence, or a historical migration source, but it does not override an owner under
`docs/spec/`.

## Authority and precedence

When documents overlap, apply these rules in order:

1. A `docs/spec/` document that explicitly owns a semantic concept governs
   that concept.
2. Candidate specifications under `docs/spec/next/` are not accepted contracts
   merely by relocation. Retained older language contracts are subordinate to
   explicitly superseding owners.
3. `docs/work/history/buildwork/` contains proposals, decision history, probes, and design
   work. A buildwork decision becomes current language authority only when it is
   adopted into `docs/spec/`.
4. Implementation plans, checkpoints, tests, and source code are evidence about
   implementation status; they do not silently redefine an accepted
   specification.
5. Where implementation and an accepted specification disagree, record the
   discrepancy explicitly rather than creating a second normative owner.

The retired historical corpus is not a second source of normative authority.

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
| Pattern matching, guards, coverage, selectors, and `matches` | [lang/matching/](lang/matching/README.md) |
| Core traits and capabilities | [lang/traits/](lang/traits/README.md) |
| Diagnostics, errors, and guest raises | [lang/diagnostic/](lang/diagnostic/README.md) |
| Ellipsis value semantics | [lang/objects/ellipsis.md](lang/objects/ellipsis.md) |
| Bottom-producing intrinsics | [lang/intrinsics/](lang/intrinsics/README.md) |
| `then` control-flow forms | [lang/control-flow/then-forms.md](lang/control-flow/then-forms.md) |
| Collection literal syntax and typing | [lang/collection/sequence-literals.md](lang/collection/sequence-literals.md) |
| Universe collection families and APIs | [universe/collection/collection-families.md](universe/collection/collection-families.md) |
| Cooperative execution, futures, tasks, channels and synchronization | [universe/concurrency.md](universe/concurrency.md) |
| Generator, receiver and bounded concurrent traversal | [universe/concurrent-iteration.md](universe/concurrent-iteration.md) |
| Universe iteration library and reusable cursors | [universe/iteration.md](universe/iteration.md) |
| Numeric language specifications already promoted | [lang/numeric/](lang/numeric/) |
| Portable compiler artifacts | [compiler/telosc.md](compiler/telosc.md) |
| Toolchain | [toolchain/](toolchain/README.md) |
| Telosdoc | [telosdoc/](telosdoc/README.md) |

This table is an index, not an exhaustive ownership registry. Individual
specification pages state their semantic ownership.

## Consolidated domains

The former legacy specification directory is retired. Existing semantic
contracts have been relocated, preserving their scope and status. Historical
superseded structural-product/sum texts, old VM documents and registry
migration records are retained in
[legacy history](../work/history/legacy-specs/README.md). They are not active
contracts. Relocation is not ratification of draft language proposals, nor
proof of full implementation compliance.

- [Type algebra law registry](lang/typing/type/README.md), [generic constraints](lang/typing/generic-constraints.md), [static evaluation](lang/typing/static-evaluation.md), [type tests](lang/typing/type-tests.md).
- [Universe](universe/README.md), [text](universe/text.md), [I/O](universe/io.md), [process and environment](universe/process.md), [mathematics](universe/math.md), [randomness](universe/random.md), [numerics](packages/numerics/README.md).
- [Numeric implementation inventory](lang/numeric/implemented-surface.md) and [VM architecture](arch/vm/README.md).
- [Collection literals](lang/collection/literals.md) and [structural typing](lang/typing/tuple-and-record-typing.md).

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
