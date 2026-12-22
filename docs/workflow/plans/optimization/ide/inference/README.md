# Faster inferred types after an edit

**Implementation ownership** [LSPX002](../../../../../implementation/LSPX002-lsp-performance/PROGRAM.md) owns language-server performance. Related compiler and qualification work stays with [opt.semantic.retained-session-delta-floor](../../../../tasks/open/opt.semantic.retained-session-delta-floor.md), [opt.semantic.package-correctness-blockers](../../../../tasks/open/opt.semantic.package-correctness-blockers.md).


Implementation roadmap · 13 December 2026 · `perf/compiler-optimization`

A programmer changes `let hintValue = a + 1` to `let hintValue = a < 1` inside a method whose declared result stays the same. The editor should show `: Bool` at the binding while the buffer is unsaved. If the change moves the binding, the label must move with it. If the user types again before analysis finishes, the newest valid result wins.

The next implementation should start by measuring **which signatures the semantic session rebuilds during one warm edit**. Then isolate the bodies that actually need checking. In parallel with that investigation, the module owners can resolve two failures that prevent the first hint in Measure and Ecom. A change to when the compiler publishes results needs a separate decision.

## What the release measurements mean

The December release study (unavailable in this checkout, `../../../../logs/opt/results/ide-inference-2026-12-13/07-release-results.md`) timed a real server over stdio. The client sent the changed document, waited for refresh and requested the visible range. The timer stopped when the correct label arrived. The client verified the exact published text separately. Each comparison used 30 warm edits per arm across two sessions.

| Workload | Original median | Current median | Current p95 | Proposed median goal | Gap to goal |
|---|---:|---:|---:|---:|---:|
| One method | 310 ms | 142 ms | 148 ms | 50 ms | 92 ms |
| Same edit with 64 sibling methods | 341 ms | 168 ms | 196 ms | 60 ms | 108 ms |
| Isolated Rational.gcd | 344 ms | 173 ms | 234 ms | 75 ms | 98 ms |
| Semver package | 413 ms | 251 ms | 345 ms | 100 ms | 151 ms |

The goals are proposed engineering budgets. The small edit also has a proposed 100 ms p95 goal. The earlier study did not measure VS Code paint time. The Rational fixture contains the real file in isolation. Full Measure and Ecom failed during workspace publication, before a valid edit sample was possible.

The first patch shortened the wait for one open buffer, removed syntax copies and retained exactly equal effective signatures. The observed pre-batch interval fell from about 154 to 15 ms. In separate paired runs, retaining signatures saved another 18–25 ms. Those savings are already in the current column.

On the small edit, about 127 ms elapsed from batch start to refresh. The response after refresh took 0.19 ms. With about 15 ms spent before analysis, the 50 ms goal leaves roughly 35 ms for everything else. That estimate guides investigation. Phase medians do not add up exactly, and the middle phase includes publication and diagnostics as well as checking.

## What to work on, in order

| Work | First deliverable | Evidence that determines the next step |
|---|---|---|
| [Baseline signatures](baseline-signatures.md) | A revision trace separating formation, hashing, validation and replacement | If unchanged input formation dominates, eliminate that work for a proven subset. If traversal dominates, measure the candidate set before changing it. |
| [Changed bodies and readers](body-invalidation.md) | A reason for every checker entry on edit, repeat edit and revert | Eliminate an unnecessary admission or retry only when a fresh session agrees on types, diagnostics, source sites and dependency evidence. |
| [Universe publication](universe-publication.md) | Two module regressions and an ownership decision for image-backed overlays | Require a correct first publication and edit in each blocked package before timing it. This work can proceed independently of the first two investigations. |
| [Earlier hint delivery](hint-publication.md) | A timeline of when a correct binding becomes available and when refresh reaches the client | Try scheduling an existing committed result sooner first. Consider a new semantic product only if substantial work still separates a settled fact from publication. |
| [VS Code measurement](vscode-latency.md) | A pinned extension-host run with independent response and display timestamps | Capture a control before changing publication order. Repeat after each candidate and identify where users still wait. |

The [verification guide](verification.md) gives the fixture matrix, commands, failure classifications and evidence to retain. The first two investigations share one trace. Start with the smallest method and its 64-sibling counterpart. Add Semver before drawing conclusions about package scale.

## Boundaries that matter

- A query may validate a retained product without running its checker. Count requests, validations, executions and replacements separately.
- Inferred returns, static values, overload selection, witnesses and dispatch may change even if the public declaration text stays fixed.
- The document must match the published source. Other files and the canonical facts used to infer the type must also be current. A revert can restore identical text after an imported declaration changed.
- Formal and advisory results have distinct authority. The LSP owns protocol ranges and presentation policy. It must never infer a substitute type to make a deadline.
- Record missing, wrong, stale and timed-out answers explicitly. Never turn one into a fast empty response or silently drop it from the denominator.

## Relationship to the broader compiler campaign

The nine-package report review (unavailable in this checkout, `../../../../logs/opt/results/ide-inference-2026-12-13/01-report-evaluation.md`) concerns Archon process startup, dependency admission and project checking. The retained Archon measurements (unavailable in this checkout, `../../../../logs/opt/results/compiler-optimization-handoff.md`) include work such as confirming the filesystem and Universe inputs. Their later edit medians of 695 ms for Ecom and 624 ms for Measure describe a different operation.

The language server already keeps a semantic session alive. CLI startup, executable capture and dependency VM creation need their own budgets. A persistent CLI cannot by itself remove the server's warm validation cost. Consider parallel execution only after traces establish independent work, a deterministic merge order and a cancellation policy. Otherwise multiple workers may repeat the same avoidable work.

The measurements came from a locally modified checkout based on `2419e4ca65`. The release binary hash and source inventory in the verification guide identify the control more precisely than the branch tip. It does not change the campaign checkpoint (unavailable in this checkout, `../../../../logs/opt/results/CHECKPOINT.md`), the earlier implementation record (unavailable in this checkout, `../../../../logs/opt/results/ide-inference-2026-12-13/05-implementation-and-verification.md`) or the language rules. The source links are navigation aids. Verify the named symbols when line numbers move.
