# Release comparison for baseline signature reuse

Date: 2026-12-14

Worktree: `/Users/altunhasanli/telos-lang/.worktrees/compiler-optimization`

Branch and source revision: `perf/compiler-optimization`, `74d2755d5ddd46ed0e235953b40434518faada06`

## Setup

The release control was copied from the preserved December server and matched
its recorded SHA-256 before the build. The candidate was built from this
worktree with the pinned `nightly-2026-07-10` toolchain, ordinary release
features, `RUSTFLAGS=''`, `RUSTC_WRAPPER=''`, strict Universe artifact checks,
and the existing release target directory. The build completed in 10m 17s.

| Input | SHA-256 |
| --- | --- |
| Control `telos-lsp` | `fda914555be2401ad3d55cb3b5a5d709dffda0c6a61fc0510a1bf67248f541d3` |
| Candidate `telos-lsp` | `ac576c51af5e2f9e5d46a708f16a9955ccd5c84452cf3c12b722c8b8e566876f` |
| `artifacts/universe.telosc` | `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e` |

The pairing script ran control, candidate, candidate, control for each fixture.
Each arm has two sessions and 30 warm edits. It checked the expected hint and
range for every edit and completed without nonempty diagnostics or LSP errors.
The raw records, per-fixture reviews, build output and pairing output are
retained next to this report. The build produced existing semantic warnings.

## Results

Times are milliseconds. P95 is nearest-rank over the 30 warm edits.

| Workload | Control median / p95 | Candidate median / p95 | Median change |
| --- | ---: | ---: | ---: |
| One method | 142.39 / 193.83 | 134.48 / 179.00 | -7.91 (-5.6%) |
| 64 sibling methods | 167.30 / 189.60 | 162.77 / 187.33 | -4.53 (-2.7%) |
| Isolated `Rational.gcd` | 172.29 / 188.01 | 171.08 / 238.36 | -1.21 (-0.7%) |
| Semver `Version.of` | 242.99 / 281.48 | 238.85 / 277.40 | -4.14 (-1.7%) |

These single-run differences are small and uneven. Rational's candidate p95 was
50 ms higher. Treat the result as a completed paired measurement, not as
evidence of a repeatable editor-latency speedup. All candidate medians remain
above the roadmap's proposed targets.

The candidate preserved the expected labels and positions through the warm
edits and ten-edit bursts. Ordinary cancellation produced no LSP errors. Some
candidate sessions started extra semantic batches during the burst, so burst
behavior still deserves separate investigation.

## Decision

The baseline-signature work-count reductions are real, but this release run
does not show a material latency change. The remaining baseline traversal
should not be narrowed based only on the debug census: first measure its
candidate set and establish a matched control that can attribute any release
gain. The small and 64-sibling body trace also gives no reason to alter the
body scheduler: only the edited callable entered the checker, while replay of
64 sibling dependency sets took roughly 3 ms in the instrumented run.

No LSP publication contract, semantic authority, or body scheduling behavior
changed in this comparison. This release candidate predates the provider
identity fix recorded in the current continuation. The remaining runtime-cycle
authority decision still blocks Measure and Ecom from a valid first snapshot.
The [extension-host sample](vscode-editor-host.md) returned the correct changed
hint on both control and candidate, but a single sample per arm does not
establish a latency difference. VS Code display latency remains unmeasured.

The provider-identity regression is fixed in the current worktree and passes a
semantic publication test. The remaining Universe runtime-cycle failure and
the decision needed to continue are recorded in the
[implementation incident](08-runtime-cycle-semantic-authority.md).

After that correction, a fresh strict release build and one-round probes of
Measure and Ecom still failed to publish the first semantic snapshot. Both
reported the missing runtime-linked prerequisite for `Universe.any`; the
binary hash, raw outcomes and fixture identities are in the
[provider-fix package pilots](provider-fix-package-pilots/README.md).

The paired LSP traces show a negligible gap between the final diagnostics
message and hint refresh for one open document. A current-candidate probe with
one, five and twenty open documents reached refresh within 0.074 ms of its last
diagnostic message. The [refresh timing record](hint-refresh-gap.md) includes
the event traces and limits of that measurement.

The requirement-by-requirement continuation status is in the
[roadmap audit](continuation-audit.md).

## Reproduction

From this worktree, with the same toolchain, strict Universe artifact and
preserved control binary:

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' RUST_MIN_STACK=33554432 \
  TELOS_UNIVERSE_ARTIFACT_STRICT=1 \
  TELOS_TEST_FULL_TELOSC_PATH="$PWD/artifacts/universe.telosc" \
  CARGO_TARGET_DIR="$HOME/telos-perf-targets/compiler-optimization-release" \
  cargo build --offline --release -p telos-lsp --bin telos-lsp
```

The recorded pairing command was:

```sh
sh docs/workflow/logs/opt/results/ide-inference-2026-12-13/paired.sh \
  /tmp/telos-ide-next.kru1iXU8/bin \
  /tmp/telos-ide-next.kru1iXU8/paired
```

The preserved control and candidate executables remain in that temporary run
directory. Their hashes are recorded above and in `baseline.sha256` and
`candidate.sha256`.
