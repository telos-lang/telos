# Measure and Ecom release pilots after provider identity fix

Date: 2026-12-14

Worktree: `/Users/altunhasanli/telos-lang/.worktrees/compiler-optimization`

Branch and source revision: `perf/compiler-optimization`, `74d2755d5ddd46ed0e235953b40434518faada06` plus the recorded uncommitted changes

## Candidate

The ordinary optimized `telos-lsp` binary was rebuilt from the current worktree
with `nightly-2026-07-10`, the committed Universe artifact and strict artifact
checking. The build completed successfully in 9m 02s.

| Input | SHA-256 |
| --- | --- |
| Candidate `telos-lsp` | `44cba19743d0101ad3bcdbfbc6ae6a6e894139c5b20b8a7253ff8554a4ca65e4` |
| `artifacts/universe.telosc` | `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e` |

The candidate executable remains at
`/Users/altunhasanli/telos-perf-targets/compiler-optimization-release/release/telos-lsp`;
its checksum is recorded in `candidate.sha256`. Cargo output and raw probe
records are retained in this directory. Both package probes used the one-round
command specified by the
[verification plan](../../../../plans/ide-inference-next/verification.md).
The probe treats the initial document open as an answer attempt; neither run
reached an edit or burst sample.

## Results

| Workspace | Fixture | Result |
| --- | --- | --- |
| Measure | `packages/measure/src/exact/rational.telos` | No hint refresh or answer within 30 seconds. |
| Ecom | `examples/ecom/src/manufacturing.telos` | No hint refresh or answer within 30 seconds. |

Both raw records contain the same semantic publication error:

```text
linked module prerequisite is missing for semantic source ModuleId { project: Universe, path: any }
```

The JSON-RPC server exited cleanly when the driver shut it down. The Python
driver recorded `Empty()` after its 30-second receive timeout, so these are
missing-answer outcomes, not wrong or stale labels. There were no edit samples
to time. The Measure and Ecom fixture hashes and temporary workspace inventory
hashes are in `measure.json` and `ecom.json`.

The provider identity correction does not resolve either package's first
semantic publication. The observed missing runtime-linked row for
`Universe.any` remains the immediate failure. No runtime-cycle policy or
semantic-link authority was changed.

## Reproduction

From this worktree:

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' RUST_MIN_STACK=33554432 \
  TELOS_UNIVERSE_ARTIFACT_STRICT=1 \
  TELOS_TEST_FULL_TELOSC_PATH="$PWD/artifacts/universe.telosc" \
  CARGO_TARGET_DIR="/Users/altunhasanli/telos-perf-targets/compiler-optimization-release" \
  cargo build --offline --release -p telos-lsp --bin telos-lsp

python3 docs/workflow/logs/opt/results/ide-inference-2026-12-13/hints.py \
  /Users/altunhasanli/telos-perf-targets/compiler-optimization-release/release/telos-lsp \
  measure docs/workflow/logs/opt/results/ide-inference-next-release-2026-12-14/provider-fix-package-pilots/measure.json --rounds 1

python3 docs/workflow/logs/opt/results/ide-inference-2026-12-13/hints.py \
  /Users/altunhasanli/telos-perf-targets/compiler-optimization-release/release/telos-lsp \
  ecom docs/workflow/logs/opt/results/ide-inference-next-release-2026-12-14/provider-fix-package-pilots/ecom.json --rounds 1
```
