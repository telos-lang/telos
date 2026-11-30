# Consultation: P2 authority and Universe publication

Date: 2026-11-05. Status: decision requested. This packet accompanies the
original handoff and the P1–P2 adviser guidance; neither is superseded except
where current evidence is recorded below.

## Decisions requested

1. **Canonical evaluator memoization:** Is partitioning application memo keys
   by the selected child authority (checked source versus canonical program)
   sufficient to prevent reuse of a source-derived result by a canonical
   descendant? Does deriving the finishing entry's authority from the active
   child frame preserve that invariant through returns, residuals, and nested
   evaluator transfers? What exact mixed-authority regression should be the
   acceptance discriminator? Recursion identity currently remains independent
   of memo authority, and budget/cost replay is unchanged.
2. **Stored-property signature publication:** What is the minimal canonical
   query and dependency design for publishing the generated getter and optional
   setter signatures that stored-property dispatch already exposes? How should
   callable inventory, backing-field changes, invalid declarations, and
   incremental invalidation be represented without introducing a second
   signature authority or making artifact export reconstruct it?
3. **PR3 API and incremental cost:** Is the production batch repair acceptable
   with the externally callable single-attachment API still lacking constructor
   product context, and with a full visible-constructor-table scan for ambiguous
   initializer identities? Should a constructor-aware API and module-scoped
   index be prerequisite to considering PR3 focused-complete?

## Current worktree and scope

- Worktree: `/Users/altunhasanli/.codex/worktrees/proof-refinement-measure/telos`.
- Branch: `codex/proof-refinement-measure-integration`; starting HEAD and
  upstream at handoff: `04e600bb9b53ac38325e701e7276560ad1a21434`.
- Task changes are uncommitted. `docs/work/history/buildwork/considering/proposal-5.md` is
  unrelated and both staged and modified (`AM`); preserve both states. The
  main worktree also contains unrelated changes. Do not merge to `main`.
- Keep `artifacts/universe.telosc` untouched. Its SHA-256 remains
  `0b5600383dba69963f2756d2387d23e196657b33fe658cb6b6699ecfcc34150c`.
- P1 and P2 remain `BLOCKED / PARTIAL / BASELINE_BLOCKED`. The original
  handoff's commit-and-push instruction remains outstanding. Do not include
  the unrelated staged document in a commit.

## Evidence: PR3 source attachment

The previous P2.T9 failure reported `LineMap.init` local `sub` missing a
canonical source attachment. A minimal resolved-module initializer reproduced
the problem. Its exact source site and hidden initializer body analysis existed,
but the module shard's attachment inventory contained only `<main>`. The
production source-index rebuild now unions authored source callable IDs with
the existing analysis inventory (`telos-semantic/src/session.rs`,
`build_source_semantic_index`).

A second focused failure exposed a factory-owned `CallableParameterId` whose
lexical parameter site belonged to the hidden initializer. The new bridge in
`telos-semantic/src/source_index/mod.rs`,
`CallableSourceAttachment::from_analysis_with_source_owner`, checks the
canonical `ConstructorInitializationProduct`, source-initializer origin,
factory and initializer identities, source owner, parameter index, name, and
range; it allows the existing callable range rebase. It rejects ambiguous
initializer products. It does not infer binding authority in artifact export.

The following each selected one test and passed with `RUSTFLAGS='' cargo test
-p telos-semantic --test semantic <filter> -- --nocapture`:

- `resolved_module_source_callables_publish_exact_formal_attachments`
- `constructor_body_bindings_attach_to_their_hidden_source_identity`
- `constructor_parameter_attachment_rebases_after_source_shift`

The last compares site ID, owner, and range to cold analysis after a source
shift. After changing a source-binding lookup from a scan to `get(site)`, that
incremental test passed again. The scoped semantic artifact test
`RUSTFLAGS='' cargo test -p telos-semantic --lib
initializer_local_source_authority_survives_scoped_semantic_export_and_import
-j 2 -- --nocapture` passed after the bridge changes. It checks source owner,
site ID, and range on binding-row import, not a complete package artifact.

Review limitations: `SourceSemanticIndex::attach_formal_analysis_with_source_owner`
is public but cannot receive the constructor table and fails closed for the
factory/initializer parameter bridge; production session indexing uses the
batch path. The ambiguity check traverses the visible constructor table on
source-index builds. `ConstructorInitializationTable::module_factories` is
not populated by its frozen-entry constructor, so using it for a scoped index
requires care. See `CHECKPOINT.md` and PR3 walkthrough/handoff for status.

## Evidence: P2.T11 and unfinished memoization

The architecture decision is that a canonical evaluator and its descendants
require canonical programs. A checked-source evaluator prefers a checked body;
it can enter a canonical-only import, after which descendants remain canonical.
Executing an operational form derived from a checked root does not itself
change source authority. Missing definition and missing canonical program have
distinct `StaticEvalError` variants and fingerprints.

Before the later memo edit, the focused
`canonical_static_application_requires_imported_program_authority` regression
passed (1/1), including nested missing authority, direct residual Apply
specialization, checked-source fallback, and canonical-only imports. The
existing `checked_and_canonical_static_resolver_agree_on_proof_branch_and_missing_law`
regression passed (1/1). These tests used `RUSTFLAGS='' cargo test -p
telos-semantic --test semantic <filter> -- --nocapture`.

Independent review found that the evaluator-wide application memo was keyed
only by `StaticApplicationKey`; a checked-source result could be replayed by a
canonical descendant for the same application. The implementing agent hit a
usage limit during its follow-up. The current uncommitted `machine.rs` has a
partially completed authority-key change: `StaticApplicationMemoKey` records
checked-source versus canonical authority; lookup and insertion sites were
updated, and the finishing frame computes the key before frame restoration.
`RUSTFLAGS='' cargo check -p telos-semantic` passed after these edits, with
seven existing warnings. **No regression has been run after this memo change.**
The mixed-authority test requested by the review has not been added. Review the
complete diff and all application-memo paths before relying on the change.

## P2.T9: new failure stage

After the PR3 focused gates, the exact source-denied acceptance command was
run once:

```sh
RUSTFLAGS='' cargo test -p telos-core --test core open_proof_resolver_specializes_from_source_denied_provider_artifact -j 2 -- --test-threads=1 --nocapture
```

It selected one test and failed in canonical Universe publication, before
provider construction:

```text
declaration dispatch callable has no canonical semantic signature:
universe:collections.bytes::OpenMode.name (instance getter)
```

The run did not report the earlier `LineMap.init` error. Do not infer that all
Universe publication now passes: another error may occur first. Provider
export, deletion of provider source, consumer specialization, consumer source
deletion, source-free loading, and execution remain unverified.

Read-only investigation identified a pre-existing stored-property publication
gap. `stored_property_products` in
`telos-semantic/src/checker/declaration_signature.rs` creates accessor
signatures; `build_declared_class_surface` projects them into dispatch and a
temporary signatures map. `query_declaration_surface` discards that map;
`callable_id_for_member` returns `None` for `StoredProperty`, so the session's
canonical callable-signature inventory omits the getter. Export at
`telos-semantic/src/artifact/export.rs` rejects the missing signature rather
than reconstructing it. The investigator did not run a minimal regression.
`PR4-stored-property-signature-publication.md` is a proposed separate
prerequisite; no PR4 production change has been made.

## Remaining gates and guardrails

- Resolve the three questions above; record the decision and amend PR3/PR4 or
  P2 as required. Add the mixed-authority regression, then rerun T11 and the
  narrow parity test on the final memo diff.
- For PR4, first reproduce both accessor signature and dispatch presence in a
  minimal fixture, then implement only the approved canonical query design.
  Cover writable setter, invalid backing, and incremental/cold parity. Do not
  weaken artifact validation. Retry P2.T9 only when the independent blocker is
  repaired and a retry is authorized by the resulting plan.
- P1's strict source gate last reported four errors: three `Iterable` selector
  conflicts and one incomplete `TypeTest` conformance. Separate PR1/PR2 briefs
  require decisions; do not change witness precedence, invent witnesses, or
  run artifact currentness before strict G1 has zero errors.
- Keep `CONDITION_EVIDENCE_ESCAPE_CHECKED = true`; its focused evidence does
  not replace P2.T9. Relational static execution remains separate P0 work;
  do not restore syntax-authorized comparison lowering.
- Review the task diff, update lifecycle records, and commit/push the authorized
  unit without staging or overwriting the unrelated Buildwork document. Do not
  merge `main` or refresh the Universe artifact.

Both implementation subagents reached their usage limit during follow-up work;
no running agent or test is being relied upon in this packet. The branch is
not release-certified and the goal remains active.
