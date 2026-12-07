# Release `archon check` cold & warm baseline

Date: 2026-12-07

## Conditions & environment

- **Branch / base commit:** `feat/const-data` at `d5333c5f20b543ad7bb846dca456bbeb380fa9e8` with uncommitted Wave A semantic execution optimization changes (`telos-semantic`, `telos-observability`) and runtime-intrinsics (`telos-core`) worktree changes.
- **Binaries:**
  - `target/release/archon` — SHA-256 `4231d58e7702a2b3ded9875cbf65acceaa18287d2e8523b74d41fdae8a3233c1`
  - `target/release/telos` — SHA-256 `c2af7e050d4416ea968aadccaf33018c8801f6199f3dcc52888758cec0b46a12` (`telos 0.1.0`, built `2026-12-07T11:44:26Z`, `Universe: live`)
- **Toolchain / host:** `rustc 1.99.0-nightly (af3d95584 2026-07-09)`, `Apple M1 Pro` (`arm64`, 8 cores).
- **Invocation:**
  ```sh
  ./target/release/archon check \
    --toolchain . \
    --manifest-path <manifest> \
    --target-dir /tmp/archon-bench-<pkg> \
    --offline \
    --plain
  ```
- **Protocol:**
  - **Cold (`n=3`):** `shutil.rmtree(target_dir)` before each run.
  - **Warm (`n=5`):** consecutive no-op runs reusing the populated `--target-dir` from the last cold run.
  - Wall-clock time measured in Python via `time.perf_counter()` around `subprocess.run(...)`.

## Results

| Package | Manifest | Exit | Cold median (`n=3`) | Warm median (`n=5`) | Warm / Cold |
|---|---|---:|---:|---:|---:|
| `universe` | `packages/universe/Archon.toml` | 0 (`no errors`) | **28,581.34 ms** | **27,943.12 ms** | 0.98× |
| `weave-composable-api` | `packages/weave-composable-api/Archon.toml` | 0 (`no errors`) | **25,754.97 ms** | **25,662.21 ms** | 1.00× |
| `weave` | `packages/weave/Archon.toml` | 0 (`no errors`) | **17,109.91 ms** | **16,578.48 ms** | 0.97× |
| `ecom` | `examples/ecom/Archon.toml` | 0 (`no errors`) | **13,932.23 ms** | **13,921.66 ms** | 1.00× |
| `measure` | `packages/measure/Archon.toml` | 0 (`no errors`) | **8,184.55 ms** | **8,244.85 ms** | 1.01× |
| `cli` | `packages/cli/Archon.toml` | 0 (`no errors`) | **5,535.24 ms** | **5,763.16 ms** | 1.04× |

### Raw samples (ms)

- **`universe`**
  - Cold: `[28581.34, 29450.07, 27733.43]`
  - Warm: `[28306.88, 27943.12, 27587.30, 28257.49, 27816.61]`
- **`weave-composable-api`**
  - Cold: `[26770.01, 25754.97, 25670.52]`
  - Warm: `[25950.68, 25814.29, 23682.04, 25662.21, 25420.06]`
- **`weave`**
  - Cold: `[19369.99, 15710.32, 17109.91]`
  - Warm: `[16578.48, 16476.64, 17474.60, 16705.37, 16411.37]`
- **`ecom`**
  - Cold: `[33800.69, 13878.30, 13932.23]` *(first cold run had a ~20s outlier; median reflects steady cold runs)*
  - Warm: `[14059.69, 14053.27, 13801.23, 13921.66, 13756.52]`
- **`measure`**
  - Cold: `[7903.03, 8184.55, 8423.84]`
  - Warm: `[7975.22, 8230.50, 8783.12, 8331.35, 8244.85]`
- **`cli`**
  - Cold: `[5535.24, 5494.70, 5607.68]`
  - Warm: `[5763.16, 5465.46, 5541.94, 6077.84, 5801.00]`

## Observations

1. **No prior release `archon check` baseline exists in logs:** [SCN-001](../../tasks/open/semantic-compilation-next-wave/SCN-001-qualification-baseline.md) and [opt.compile.qualification-baseline.md](../../tasks/open/opt.compile.qualification-baseline.md) only had runtime (`RTO-001`) release numbers and a 2026-12-02 debug Universe build (`semantic=90,520.42 ms`). This file is the first release `archon check` baseline.
2. **Warm ≈ Cold across all six packages (0.97×–1.04×):** Cross-process `archon check` currently pays full checking cost on warm no-op invocations, establishing a clear baseline before `SCN-002` / `SCN-006` / `opt.compile.pre-provider-reuse` and Wave B semantic optimizations land.
