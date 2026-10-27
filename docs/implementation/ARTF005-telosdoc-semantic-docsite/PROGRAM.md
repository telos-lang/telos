---
id: ARTF005
category: ARTF
kind: implementation
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
---

# ARTF005 — Telosdoc semantic docsite

Owns the redesign of the Telosdoc documentation website as an interactive **semantic
projection of a Telos program**: a lossless compiler-owned presentation graph, a
schema-2 `ApiDocBundle`, and a React renderer that displays Telos semantics instead of
reconstructing them. Declaration pages read like navigable Telos source; classes, storage,
metaclasses, data components, variants, associated types, and generic binders are
first-class, linkable entities; and a Type System explorer visualises the object
hierarchy, metaclass tower, proper-type lattice, and trait structure as distinct relations.

Specifications:

- implementation spec: [docs/implementation-spec/docsite/](../../implementation-spec/docsite/README.md)
  (current-state baseline, presentation model, signature presentation, bundle and reference
  index, declaration pages, hierarchy and explorer, frontend architecture, acceptance tests,
  plan, open questions)
- upstream: [Telosdoc implementation spec](../../implementation-spec/telosdoc/README.md),
  [presentation artifact](../../implementation-spec/telosdoc/presentation-artifact.md)
- normative documentation language: [docs/specs/telosdoc/](../../specs/telosdoc/README.md)
- object-model grounding: [ADR-0035](../../decisions/accepted/0035-hierarchy-stability-policy.md)
  (metaclass tower parallel rule), [ADR-0080](../../decisions/accepted/0080-data-is-a-nominal-transparent-immutable-value-product.md)
  (product `data` components), [ADR-0015](../../decisions/accepted/0015-class-side-stored-static-fields.md)
  (class-side storage)

## Why this program exists

The ARTF004 implementation put the right architecture in place. A compiler-owned symbol,
signature, and relationship graph exists, `telos-doc-site` projects it to a bundle, and
`apps/telos-docs` renders it. A review of the rendered `MappedIterator` page found the
failures are **projection fidelity** failures: semantic distinctions are flattened into
strings before they reach the frontend, so the page shows `let _done` for a `mut` field,
`@class new` for a class-side callable, a separate `Extends: object.object.Object` line
instead of `is Object`, one red span for an entire type, and `<I as Iterator>::0` for an
associated projection. Each defect, with its cause and evidence, is in
[01-current-state-baseline.md](../../implementation-spec/docsite/01-current-state-baseline.md).

## Scope

In scope:

- the API-surface half of the `PRESENTATION` section: typed targets, a reference table,
  declaration shapes, member kinds, mutability, type provenance, typed relationship edges,
  metaclass entities, and the recursive signature element stream;
- the shared compiler `SemanticTypePresenter`;
- `ApiDocBundle` schema 2 in `telos-doc-site`: doc ids, reference index with
  local/collection/external resolution, derived relationship indexes, graph section,
  search documents;
- the `apps/telos-docs` renderer: declaration shell, semantic references and hover cards,
  page information architecture, route consolidation, module tree, search, local
  hierarchy, and the lazily loaded Type System explorer.

Out of scope:

- the documentation **record** half of `PRESENTATION` (owners, directives, examples);
- semantic, query, or fingerprint behaviour (`TLD-I1`, `TLD-I3`);
- the Archon `doc build/serve/clean` workflow (ARTF004.C2);
- redesigning the static HTML site's templates (kept building; OQ-9);
- hosted publication;
- the variadic type-form lowering failure and Universe-artifact `PRESENTATION`
  projection, which ARTF004.C1.P3 owns (this program consumes them; see the checkpoint).

## Relationship to ARTF004

ARTF004 declared the `PRESENTATION` wire schema out of its scope and routed schema changes
through a Telosdoc consultation. This program is that change for the API-surface half. It
absorbs three gaps recorded in ARTF004.C1.P3's ledger (the `ApiTypeExpr` tree, endpoint
validation and the version question, bundle schema 2 with a semantic renderer) and leaves P3
its remaining slices and blockers. Overlap detail:
[01 §5](../../implementation-spec/docsite/01-current-state-baseline.md). When this program
merges, a one-line pointer from the ARTF004 checkpoint to ARTF005 is added in the same pass
so the two ledgers do not both claim the work.

## Program invariants

`DS-I1`…`DS-I12` in the [specification README](../../implementation-spec/docsite/README.md#3-locked-invariants),
together with `TLD-I1`, `TLD-I3`, `TLD-I8`. In short: the frontend never parses Telos;
identity is separate from spelling; relationships are the single graph authority; semantic
facts are fields, not strings; `@class` never appears in an API signature; internal ordinals
never leak; unresolvable references survive; the object hierarchy, type lattice, and trait
structure stay distinct; output is deterministic; heavy visualisation loads lazily.

## Checkpoints

| Checkpoint | Title | Status |
|---|---|---|
| [ARTF005.C1](C1-semantic-docsite/CHECKPOINT.md) | Semantic presentation, declaration renderer, hierarchy, and Type System explorer | PROPOSED |

### ARTF005.C1 plans

| Plan | Title | Depends on | Status |
|---|---|---|---|
| [ARTF005.C1.P1](C1-semantic-docsite/ARTF005.C1.P1-semantic-docsite-implementation.md) | Slices A–E: semantic fidelity, declaration renderer, information architecture, hierarchy and metaclasses, Type System explorer | ARTF004.C1.P1 (complete); Universe `PRESENTATION` from ARTF004.C1.P3 for the real-source stage | PROPOSED |

One checkpoint and one plan. Corrective work discovered during execution becomes
`ARTF005.C1.P2` under the same checkpoint, per the implementation-record rules, rather than
being folded silently into P1.

## Ownership boundaries

- Changes only the API-surface half of `PRESENTATION`; documentation `records` keep their
  layout, owners, and digest behaviour.
- Does not change semantic analysis, dispatch, or query results. The presenter reads
  semantic authority; nothing reads presentation as authority.
- Does not add a compatibility decoder or adapter for the old wire or bundle layout.
- Adds three frontend runtime dependencies (`@radix-ui/react-hover-card`, `@xyflow/react`,
  `elkjs`) subject to the repository's release-age policy, which is never bypassed.

## Verification gates

Per plan, focused only. Heavy builds are not run concurrently.

```sh
cargo test -p phalcom-semantic --test semantic documentation
cargo test -p phalcom-compiler-artifact presentation
cargo test -p telos-doc-site
cargo fmt -p telos-doc-site --check
cargo clippy -p telos-doc-site -p telos-doc --all-targets
RUSTDOCFLAGS="-D warnings" cargo doc -p telos-doc-site --no-deps
( cd apps/telos-docs && pnpm test && pnpm typecheck && pnpm build )
```

The acceptance gate catalogue is
[08-acceptance-tests.md](../../implementation-spec/docsite/08-acceptance-tests.md). A gate
that cannot run is recorded as unrun with its blocker, never as passed. Rustdoc is
mandatory on every public item added or changed
([guidelines](../../workflow/rust-documentation-guidelines.md)).

State lives in [STATUS.md](STATUS.md).
