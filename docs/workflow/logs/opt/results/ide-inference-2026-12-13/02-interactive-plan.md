# Getting a correct type hint to the editor sooner

13 December 2026 · Proposed tests and decision gates

The first user-visible milestone is the correct type at the edited binding
while the file is still unsaved. A later complete diagnosis remains necessary.
Use [the report evaluation](01-report-evaluation.md) for the distinction
between project checking and document analysis.

## Measure what the programmer waits for

1. Start the release language server over stdio with stable hints. Open a
   method containing an inferred local. Change an arithmetic expression to
   a comparison and back. The local switches between Int and Bool with no
   signature change. Use the same edit in private copies of Ecom and Measure.
2. Start timing at didChange. Record the batch-start notification and hint
   refresh. Request the visible range on refresh, verify the binding position
   and label, then confirm exact published source. Record failures separately.
   An explicit hint request during stale analysis may return no hints.
3. Measure the initial open and first edit separately. Reverse baseline and
   candidate order in a second session. Test a burst of superseding edits.
   Use the same toolchain and sources. Keep server timing distinct from the
   extension host's request scheduling and VS Code painting.
4. Treat 50 ms median and 100 ms p95 as proposed goals for a small warm
   local edit. Require at least 30 valid edits for a p95. Also report real
   package results and any stale, empty or incorrect final answers.

## Reduce unnecessary work without changing inference

Start with the fixed queue wait if it dominates the leaf case. Give one
open document a short coalescing interval. Preserve the existing policy
for disk refreshes, removals and workspace operations. Keep epoch cancellation
and publication guards. Move the already owned parsed program into the
queue to avoid copying the same syntax tree twice.

Compare CPU work and cancellations under rapid edits. If repeated large
solves preempt each other, coalesce those changes separately. A smaller
timeout alone does not make a slow semantic query cheaper.

## Narrow semantic work where the data supports it

For a signature-preserving edit, record the changed callable, each reader's
first stale edge, the old and new producer fingerprints and actual checker
entries. In the semantic session, separate traversal of linked modules
from invalidation of callable bodies. Keep structural changes and previously
shallow dependencies on the full path. Reuse validated producers when all
their observations still agree. A changed inferred return, static value,
overload set, witness or dispatch result must still reach its readers.

Compare the visible binding, inferred returns, hover types, diagnostics and
ranges against a fresh session after each revision. Include a moved binding,
a malformed intermediate edit, a changed imported signature and a revert.
Only consider publishing a separate current-revision hint product if
traces show unrelated work holding up a correct answer. That design needs
an explicit decision on provenance, invalidation and cancellation. The
semantic layer owns inference. Do not infer a substitute type in the LSP.

## Decisions to defer

Keep the production CLI and package freeze rules independent of the editor
experiment. A persistent CLI, byte-backed Universe, parallel checking and
executable capture improvements address other measurements. No change to
the artifact ABI, identity, formal proof or publication contract belongs
in the scheduling experiment.
