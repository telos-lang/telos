# IDE inference optimization continuation audit

Date: 2026-12-14

Worktree: `/Users/altunhasanli/telos-lang/.worktrees/compiler-optimization`

Branch: `perf/compiler-optimization`

Starting and current `HEAD`: `74d2755d5ddd46ed0e235953b40434518faada06`; all
current work is uncommitted.

## Roadmap status

| Priority | Result | Evidence | Remaining work |
|---|---|---|---|
| Baseline signatures | Borrowed contract hashing, immutable baseline proofs and exact retained effective-product fingerprints are implemented. | Focused semantic regressions and the detailed census pass. The release pair returned every expected hint, but its median changes are small and uneven. | Do not narrow the full baseline walk from the debug census alone. Measure a candidate that can attribute any release change. |
| Body invalidation | The existing body request/checker trace finds one checker entry for the edited callable in the zero and 64-sibling cases. | Six warm edits; 64 sibling dependency replay spans cover 1,024 edges in 2.85–3.18 ms. | The current trace does not cover the package-level admission and reader cases needed before changing the worklist. |
| Universe publication | Provider-owned URI identity is preserved only when the Universe owner, package kind and configured provider source mapping agree. Ordinary filesystem ownership transitions remain active. | The module suite passes 32 tests. The semantic marker-order test publishes the exact importer without errors and retains one canonical Universe source. A fresh strict release build after the fix still fails the first Measure and Ecom semantic publication on the missing `Universe.any` runtime-linked prerequisite; raw records are in [the package pilots](provider-fix-package-pilots/README.md). | Runtime-cycle participants still lack runtime rows required by formal semantic analysis. A cross-layer authority decision is recorded in [the incident packet](08-runtime-cycle-semantic-authority.md). |
| Earlier hint delivery | The extension host returns the correct current type after a natural provider refresh. | Paired release traces cover 30 warm edits per fixture with one open document. Final diagnostics-to-refresh gaps have 0.030–0.034 ms medians and 0.069–0.111 ms P95s. A rebuilt candidate then passed one-, five- and twenty-document probes with 0.009–0.074 ms between the final diagnostic and refresh, including 95 diagnostics across nineteen consumers. | The synthetic fan-out probe finds at most 1.000 ms from the first consumer diagnostic to the last. Snapshot-commit-to-first-diagnostic time and visible paint remain unmeasured. The evidence does not support changing publication order. |
| VS Code measurement | The runner pins the absolute LSP path and digest, uses a fresh profile, and records a natural provider timeline. | Candidate and control each completed the hint scenario. Both full runs reported 12 passing tests and the same two baseline completion failures. | Repeat across more warm edits and open-document counts. Visible paint remains unmeasured. |

The release comparison details and all four workload tables are in
[README.md](README.md). Its candidate medians remain above the proposed targets
and do not show a repeatable latency improvement. The extension-host values
are single samples from separate runs; they are not a paired latency result.

## Verification completed

- `telos-modules` workspace-session suite: 32 passed, including provider
  override, marker-order, overlay-close, marker removal/re-addition, ordinary
  filesystem ownership transition and runtime-cycle characterization.
- `telos-semantic` marker-order publication regression: 1 passed. It asserts
  the exact user source, no semantic errors and one canonical provider source.
- VS Code `compile-tests`, extension webpack compilation and ESLint: passed.
- VS Code extension-host run: the candidate and control selected their
  expected binary hashes before activation and after language-server restart.
  Each run had 12 passing tests and two completion failures. The control
  reproduces the candidate's failures and labels.
- Release evidence, source inventory and VS Code source inventory checksums:
  passed.
- `git diff --check`: passed.

The complete workspace suite was not run. No files were staged, committed or
pushed.

## Completion state

The baseline-signature optimization and provider-identity correction are
implemented with focused verification. The overall roadmap remains open while
the runtime-cycle semantic authority is unresolved. Measure and Ecom have not
been qualified after the provider-identity correction. No patch changes the
runtime cycle policy, semantic authority for cycle participants, or hint
publication order.
