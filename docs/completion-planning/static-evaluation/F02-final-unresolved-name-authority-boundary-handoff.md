# F02 implementation handoff

State: partial; implementation is merged, but focused verification is incomplete

Merged branch: `codex/f02-final-unresolved-name-authority-boundary`

Implementation commit: `e1324f8f442c494a57f2b7492480c67d0bf46013`

Merge commit on `main`: `fa197966a54dfc83aabc162ae46a7e65e48dbe84`

The implementation branch started at `79b001c692a30daf10a5e39175ca5491be382306`; `main` had advanced to `5a328cdc2386fbe251f97e64b56e2d3de8150551` before the merge. Continue from the current `main` tree, which includes both histories.

## What is in place

- Added `DiagnosticCode::NameUnresolved` with stable code `name.unresolved`.
- Recorded value-name misses at their lookup sites and deferred their source diagnostic until complete callable or checked-static-body finalization.
- Added a shared check for complete callable authority. Artifact export and source-free import fail closed on a ready unresolved row.
- Kept annotation failures under `AnnotationUnresolved`. Blocked or incomplete query terminals remain under their existing diagnostic policy.
- Recorded the diagnostic-ownership decision in F02 §12 and the focused-only verification scope in §18.

The latest code change adds match-branch explanation parents so a derived match result inherits the invalid cause of a directly unresolved branch. A focused regression for that path is present but has not been run successfully yet.

## Last verification evidence

- The initial three-test baseline reproduced the gap: both reachable-name tests retained `Ready + Unknown(UnresolvedName)` without a source diagnostic; the unreachable-name case passed.
- The multi-module incremental add/remove regression passed after its fixture was changed to provide explicit linked records.
- The export rejection unit test passed.
- Nine F02 semantic tests passed before the latest match-result change and before the checker's blanket unresolved-row fallback was removed. That result does not certify the current tree.
- The source-free import regression reached canonical `String.codePointAt` and rejected an existing ready unknown named `Some` on the enclosing match range. The branch explanation propagation change is intended to close that leak. The new match regression and the source-free import regression have not been rerun since that change.
- No package-wide, workspace-wide, formatting, or clippy gates were run.

## Next work

1. Inspect the merged F02 changes in the current `main` tree and finish any implementation gaps required by the plan.
2. Run the focused `final_name_authority::` tests. Fix the new match regression if its Telos fixture needs syntax or semantic adjustments.
3. Check the named source-free import regression. If the canonical `Some` row remains ready, inspect the explanation ancestry from the branch expression to the match result and preserve exact lexical provenance. Do not add an outer diagnostic for blocked or incomplete terminals.
4. Run the focused export rejection test, then review `git diff --check` and the scoped diff.
5. Update the plan and its completion records from the evidence actually obtained. Close F02 with `FOCUSED_TESTED` evidence only if the focused checks pass; the user explicitly deferred broad package and workspace gates.

The original diagnostic-ownership consultation is recorded in F02 §12: lexical provenance must come from the lookup producer; `UnknownReason::UnresolvedName` alone does not establish a source name error.
