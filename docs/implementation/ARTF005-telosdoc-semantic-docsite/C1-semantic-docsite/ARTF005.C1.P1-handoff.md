# ARTF005.C1.P1 handoff: Telosdoc semantic docsite

Written 2026-10-27. Supersedes the earlier handoff. Claims are tagged: [V] verified this session by a
command, [M] from a ledger or memory, [O] observed but not investigated.

## Where to work

- Worktree: `/Users/altunhasanli/dev/phalcom/phalcom/.worktrees/semantic-docsite`, branch
  `feat/semantic-docsite`. Work only here. The main checkout has unrelated dirty files; never touch it.
- Plan: `C1-semantic-docsite/ARTF005.C1.P1-semantic-docsite-implementation.md` (use its task IDs).
  Specs: `docs/implementation-spec/docsite/01..10` (02 wire model, 04 bundle, 05 pages, 06 hierarchy,
  08 acceptance tests). Ledger: `C1-semantic-docsite/CHECKPOINT.md` (long, dated per task) and `STATUS.md`.
- Head: `66393c713`. Nothing is pushed. All work is local commits.

## Done this session (newest first, all [V] by tests unless noted)

| Commit | What |
|---|---|
| `66393c713` | `export Object/Class/Metaclass` in `packages/universe/src/object/*.ph`; Universe artifact rebuilt; AT-GRAPH-2 holds on it. Core and language lanes NOT run against the new exports. |
| `706a605ae` `6ba7cec99` | D2: `phalcom-semantic/src/api_surface/metaclass.rs` derives `X class` Metaclass symbols plus `Inherits` and `InstanceOf` edges. AT-GRAPH-1/3/7 (wire half) pass; AT-GRAPH-1 holds on the Universe (126 edges, 0 missing). |
| `8802c182d` | Browser pass: removed nested anchors in member rows; bundle `body` drops its leading summary. |
| `7a1275f3e` `7e3af785c` `cf0800670` `9f289acb9` `21744f7e2` | C5 search, C4 module tree, C3 shape-aware sections and TOC, C2 relationship strip, C1 `SymbolPage` extraction. |
| `ec3fbc7a6` | B1: schema 2 in TS and Rust (`BUNDLE_SCHEMA`, `SUPPORTED_SCHEMA`, `COLLECTION_SCHEMA` all 2), strict `ref` validation. |
| `b9a87bb52` `02d93098e` | A10: Universe PRESENTATION now carries documentation (`canonical_artifact.rs` builds the index itself). |
| `7a56d5046` | A9: package API surface reads the image's documentation index; goldens now `4/6`. |
| `2df51ea98` .. `9ade58725` | A8: doc ids, `derive_indexes`, `referenceIndex`, `searchDocuments`, member ids, `compactSignature`, `relationLine`, canonical edge/member/module order. |
| earlier | A3 (AT-ASSOC-1/3/4), A4 AT-CLASS-5, A5 field mutability and trait associated types, A6 AT-SIDE-1/5. |

Task state per plan IDs: A1..A10, B1, B2, B3, C1..C5, D1, D2 are implemented, several with named
gaps below. Not started: B4..B6, C6, D3, D4, D5, E1..E5. The ledger's "N of 32" counter was not
updated after the early A tasks; recount from the plan rather than trusting it.

## First actions

1. `cd` to the worktree. `git log --oneline -3` should show `66393c713` on top; `git status --short` clean.
2. Verify the last commit before building on it. The new Universe exports are unverified:
   `scripts/test.sh invariants`, `scripts/test.sh lang <one label>`, `scripts/source-bootstrap-tests.sh`.
   If anything regresses, the exports are the suspect; revert `packages/universe/src/object/*.ph` and
   rebuild the artifact (below) rather than patching around it.
3. claude-mem was signed out (since 2026-10-23), so memory is not saving. If the session-start hook still
   reports that, tell the user to run `/login` at the start of the first reply. Do not restart the worker.

## Next, in order

1. **D3** (plan row D3): `Subtypes` covering edges, `Any`/`Never` flags, `Dynamic` outside; AT-GRAPH-4.
   `PortableApiRelationshipKind::Subtypes` exists on the wire; nothing emits it.
2. **D4**: bundle metaclass pages built from the instance class's class-side members (spec 04 §5.1), node
   `counts`/`headline`, graph section; AT-GRAPH-7 bundle half. Today `telos-doc-site/src/bundle.rs` skips
   `Metaclass` symbols everywhere (symbols, search documents, link targets, `relationship_kind_name` drops
   `MetaclassOf`/`InstanceOf`/`Subtypes`). Un-skip deliberately.
3. **D5** UI: metaclass page, hierarchy section (this is where Subclasses / Implemented by and the strip's
   `View ->` link belong; they are plain interim sections now), plain-list fallback for the static site.
4. **B4..B6, C6**: hover-card primitive and `SemanticReference` (B4 was blocked on OQ-8, the frontend
   release-age policy; check before adding dependencies and do not bypass it), `hrefFor`. Read plan rows.
5. **E1..E5** the `/type-system` explorer.
6. Keep `CHECKPOINT.md`, `STATUS.md` and the top-level `STATUS.md` in step, same pass, as tasks close.

## Known gaps and findings (carry forward)

- **Universe artifact is stale after any compiler change.** Rebuild cold, because `ensure` reuses the
  cache when sources are unchanged and hides compiler changes:
  `rm -rf /private/tmp/<scratch>/state && mkdir -p ... && target/debug/telos universe build --state <scratch>/state --output <scratch>/universe.telosc`,
  then copy over `artifacts/universe.telosc`. About 2 minutes, about 1.8 GB. [V]
- Browser findings not fixed [V]: closure parameter types render as `Any` (`filter(_: Any)`, a producer
  fallback); long signatures overflow sideways because `wrap.ts` is not wired into `ApiSignature`; sidebar
  and member links are plain anchors so each navigation is a full page load; a module page with no
  published symbols shows an empty `Symbols` heading; dev-only 403 on two font files because the worktree's
  `node_modules` is a symlink outside Vite's allowed paths; tree keyboard navigation never exercised.
- `intrinsic type data` declarations (`collections.record.RecordFields`, `collections.tuple.CompleteTypePack`)
  are documented as classes. Wrong, pre-existing; D2 now gives them no metaclass. [V]
- A fixture that declares its own `Object` gets a different `Object` than the Universe's, so AT-GRAPH-2
  can only be shown on the Universe artifact or the unit test in `metaclass.rs`. [V]
- Bundle keeps the producer's flat span shape `{kind,text,target?,ref?}`, not spec 04 §4's `tok/gs/ge/br`
  union. The `collection` reference state parses but is never produced. Fixtures `small`/`comprehensive`
  in `apps/telos-docs/fixtures` are hand-written and were migrated by script, not regenerated. [V]
- Several gates are source-text greps or logic tests, not rendered-DOM tests: AT-UI-5/6/7/8, AT-CLASS-2,
  AT-SIDE-6. Slice-C pages were seen in a browser once on the Universe bundle.
- Coverage still mixes definitions: numerator is the record count, denominator is eligible entities
  (4/6 in goldens). [V]
- Pre-existing failing test, not ours: `associated_denotation_rejects_member_without_primary_owner_authority`
  in `phalcom-compiler-artifact/tests/semantic_world_callable_analysis_test.rs`; fails at `c20d620ce` too. [V]
- A8 leftovers: symbol ids in the bundle JSON are still bare dotted ids (spec doc ids are used only for `ref`,
  members and search). `TypeMember`, `Function`, `Constant` symbols are not projected (no declaration source
  or stable target for module consts; `ModuleBinding` is the existing doc owner). Associated-type bounds are
  not rendered. A5 class-side fields not projected. AT-STOR-3/4/5 and the wire/bundle/DOM layers of AT-STOR-1
  not run. AT-ASSOC-2 holds on the Universe bundle (no `::<digits>`).

## Coordination (needs the user)

- Land order agreed 2026-10-27: ARTF005 lands on main first; ARTF004.C1.P3 rebases its uncommitted edits
  (`api_surface.rs`, `bundle.rs`, `package_artifact.rs`, `acceptance.rs` in the main checkout) onto the new
  wire. The ARTF004.C1.P3 owner has NOT been told. `artifacts/universe.telosc` also differs in the main
  checkout; whoever rebases takes this branch's copy or regenerates.
- Who owns the Universe PRESENTATION projection is still open with ARTF004.C1.P3.

## Working rules

- Rapid, incremental. Targeted tests only. Check `uptime` before heavy builds; another session sometimes
  runs `cargo test` in the main checkout. One heavy build at a time.
- Commit per green checkpoint with narrow `git add <paths>`. Never `git add -a`, never `checkout -b`, never
  commit a non-compiling tree. Trailer: `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Rustdoc on every public item. No `cargo fmt` (main is hand-formatted). macOS BSD sed; shell is fish
  (a glob with no match is an error, e.g. `rm dir/*` on an empty dir).
- No bare `git stash`. Do not put anything under `.claude/` in the main checkout; `preview_start` looks there,
  so start the dev server with Bash and open the page with `preview_start` and a `url`.
- Frontend: from `apps/telos-docs`: `pnpm typecheck`, `pnpm test` (node test runner, `.ts` only, 41 pass),
  `pnpm build` (prerenders). Real-bundle dev server:
  `TELOS_DOCS_BUNDLE=<abs>/api-docs.json pnpm dev` and `telos doc --format bundle --output DIR artifact artifacts/universe.telosc`.
- Rust gates used: `cargo test -p phalcom-semantic --test semantic documentation`,
  `cargo test -p telos-doc-site`, `cargo test -p phalcom-core --test core package_documentation` (2 min),
  `cargo test -p telos-cli --test doc_site --test doc_goldens` (2 min each), `cargo check --workspace --all-targets`.
- Reply style: terse for chatter; code, commits and docs in normal prose. Tag warrant on claims. Per turn keep a
  task list with `update_plan` and finish with `wrap_up`.
