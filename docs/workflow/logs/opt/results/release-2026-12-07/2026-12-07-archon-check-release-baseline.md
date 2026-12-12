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

## Results — Passing (`rc=0`, `no errors`)

| Package | Manifest | Exit | Cold median (`n=3`) | Warm median (`n=5`) | Warm / Cold |
|---|---|---:|---:|---:|---:|
| `universe` | `packages/universe/Archon.toml` | 0 | **28,581.34 ms** | **27,943.12 ms** | 0.98× |
| `weave-composable-api` | `packages/weave-composable-api/Archon.toml` | 0 | **25,754.97 ms** | **25,662.21 ms** | 1.00× |
| `weave` | `packages/weave/Archon.toml` | 0 | **17,109.91 ms** | **16,578.48 ms** | 0.97× |
| `state` | `packages/state/Archon.toml` | 0 | **15,484.46 ms** | **15,006.25 ms** | 0.97× |
| `telos-parser` | `packages/telos-parser/Archon.toml` | 0 | **14,902.24 ms** | **15,067.98 ms** | 1.01× |
| `ecom` | `examples/ecom/Archon.toml` | 0 | **13,932.23 ms** | **13,921.66 ms** | 1.00× |
| `hypothesis` | `packages/hypothesis/Archon.toml` | 0 | **13,185.26 ms** | **12,334.78 ms** | 0.94× |
| `http` | `packages/http/Archon.toml` | 0 | **11,322.14 ms** | **11,866.85 ms** | 1.05× |
| `measure` | `packages/measure/Archon.toml` | 0 | **8,184.55 ms** | **8,244.85 ms** | 1.01× |
| `cli` | `packages/cli/Archon.toml` | 0 | **5,535.24 ms** | **5,763.16 ms** | 1.04× |
| `testkit` | `packages/testkit/Archon.toml` | 0 | **5,107.88 ms** | **5,023.49 ms** | 0.98× |
| `semver` | `packages/semver/Archon.toml` | 0 | **4,161.81 ms** | **4,410.00 ms** | 1.06× |
| `parse-kernel` | `packages/parse-kernel/Archon.toml` | 0 | **3,502.18 ms** | **2,985.25 ms** | 0.85× |
| `snowflake` | `packages/snowflake/Archon.toml` | 0 | **3,084.20 ms** | **3,471.67 ms** | 1.13× |
| `uuid` | `packages/uuid/Archon.toml` | 0 | **2,914.58 ms** | **3,010.45 ms** | 1.03× |
| `slotmap` | `packages/slotmap/Archon.toml` | 0 | **2,875.71 ms** | **2,747.57 ms** | 0.96× |
| `attribute-lab` | `packages/attribute-lab/Archon.toml` | 0 | **2,741.42 ms** | **2,420.57 ms** | 0.88× |
| `infra` | `packages/infra/Archon.toml` | 0 | **2,295.72 ms** | **2,344.92 ms** | 1.02× |

## Results — Non-zero exit (`rc=65` / `rc=1`)

| Package | Manifest | Exit | Cold median (`n=3`) | Warm median (`n=5`) | Warm / Cold | Failing phase / note |
|---|---|---:|---:|---:|---:|---|
| `uri` | `packages/uri/Archon.toml` | 65 | **8,804.10 ms** | **8,706.64 ms** | 0.99× | `compiled testkit 0.1.0` then failed |
| `toml` | `packages/toml/Archon.toml` | 65 | **3,875.08 ms** | **3,544.32 ms** | 0.91× | `parse` dep semantic analysis |
| `parse` | `packages/parse/Archon.toml` | 65 | **3,680.39 ms** | **3,899.12 ms** | 1.06× | semantic analysis |
| `attributes` | `packages/attributes/Archon.toml` | 65 | **2,870.68 ms** | **3,022.19 ms** | 1.05× | `compiled testkit 0.1.0` then failed |
| `nanoid` | `packages/nanoid/Archon.toml` | 65 | **2,811.92 ms** | **2,929.71 ms** | 1.04× | semantic analysis |
| `experiments` | `packages/experiments/Archon.toml` | 65 | **2,467.58 ms** | **2,451.78 ms** | 0.99× | `compiled measure 0.1.0` then failed |
| `numerics` | `packages/numerics/Archon.toml` | 65 | **2,314.31 ms** | **2,518.43 ms** | 1.09× | parse (`covariance.telos`) |
| `similarity` | `packages/similarity/Archon.toml` | 1 | **2,283.45 ms** | **2,270.97 ms** | 0.99× | resolve |
| `telogue` | `packages/telogue/Archon.toml` | 65 | **2,200.10 ms** | **2,207.93 ms** | 1.00× | parse (`prolog` / `term-inspection.telos`) |

### Raw samples (ms)

- **`universe`**: cold `[28581.34, 29450.07, 27733.43]`, warm `[28306.88, 27943.12, 27587.30, 28257.49, 27816.61]`
- **`weave-composable-api`**: cold `[26770.01, 25754.97, 25670.52]`, warm `[25950.68, 25814.29, 23682.04, 25662.21, 25420.06]`
- **`weave`**: cold `[19369.99, 15710.32, 17109.91]`, warm `[16578.48, 16476.64, 17474.60, 16705.37, 16411.37]`
- **`state`**: cold `[15435.84, 15780.64, 15484.46]`, warm `[15430.08, 15006.25, 16334.93, 14214.63, 14637.45]`
- **`telos-parser`**: cold `[15375.07, 14589.05, 14902.24]`, warm `[14977.71, 15398.52, 15380.32, 14775.49, 15067.98]`
- **`ecom`**: cold `[33800.69, 13878.30, 13932.23]` *(run 1 outlier)*, warm `[14059.69, 14053.27, 13801.23, 13921.66, 13756.52]`
- **`hypothesis`**: cold `[12348.23, 13680.44, 13185.26]`, warm `[12659.51, 11969.10, 12006.00, 12334.78, 12602.67]`
- **`http`**: cold `[11481.81, 11197.58, 11322.14]`, warm `[11866.85, 12004.39, 12679.93, 10559.97, 11760.14]`
- **`uri`**: cold `[8804.10, 8902.32, 8714.81]`, warm `[8759.14, 8706.64, 8367.05, 8616.75, 8877.43]`
- **`measure`**: cold `[7903.03, 8184.55, 8423.84]`, warm `[7975.22, 8230.50, 8783.12, 8331.35, 8244.85]`
- **`cli`**: cold `[5535.24, 5494.70, 5607.68]`, warm `[5763.16, 5465.46, 5541.94, 6077.84, 5801.00]`
- **`testkit`**: cold `[5209.17, 5107.88, 5058.23]`, warm `[5023.49, 4953.06, 4972.81, 5124.42, 5153.41]`
- **`semver`**: cold `[4121.33, 4402.19, 4161.81]`, warm `[4160.53, 4197.94, 4410.00, 4685.24, 4563.52]`
- **`toml`**: cold `[3455.83, 3875.08, 3913.18]`, warm `[3451.07, 3890.99, 3375.58, 3749.17, 3544.32]`
- **`parse`**: cold `[3486.07, 3680.39, 4261.04]`, warm `[4003.24, 3837.66, 4087.35, 3595.51, 3899.12]`
- **`parse-kernel`**: cold `[3502.18, 3071.97, 3569.11]`, warm `[3194.79, 3643.50, 2985.25, 2828.15, 2811.96]`
- **`snowflake`**: cold `[2960.42, 3084.20, 3174.25]`, warm `[3471.67, 3527.31, 3767.44, 3128.84, 3134.98]`
- **`uuid`**: cold `[3018.56, 2914.58, 2855.09]`, warm `[3068.86, 3010.45, 2978.31, 2862.19, 3299.20]`
- **`slotmap`**: cold `[2875.71, 2709.63, 2908.52]`, warm `[2652.37, 2789.25, 2747.65, 2668.04, 2747.57]`
- **`attributes`**: cold `[7088.55, 2869.65, 2870.68]` *(run 1 outlier)*, warm `[3072.61, 3385.85, 3022.19, 2841.44, 2747.39]`
- **`nanoid`**: cold `[2751.59, 2811.92, 3061.88]`, warm `[2753.66, 2859.57, 3360.42, 3088.10, 2929.71]`
- **`attribute-lab`**: cold `[2966.31, 2741.42, 2425.79]`, warm `[2891.02, 2744.64, 2420.57, 2370.06, 2399.21]`
- **`experiments`**: cold `[9676.93, 2467.58, 2430.74]` *(run 1 outlier)*, warm `[2435.33, 2451.78, 2428.72, 2834.81, 3034.80]`
- **`numerics`**: cold `[2314.31, 2212.31, 2321.80]`, warm `[2185.98, 2615.84, 2518.43, 2532.23, 2395.25]`
- **`infra`**: cold `[2290.01, 2398.80, 2295.72]`, warm `[2415.80, 2268.03, 2194.52, 2385.81, 2344.92]`
- **`similarity`**: cold `[2283.45, 2259.43, 2314.59]`, warm `[2438.19, 2255.34, 2270.97, 2297.65, 2221.23]`
- **`telogue`**: cold `[2278.14, 2156.02, 2200.10]`, warm `[2311.44, 2174.44, 2207.93, 2189.84, 2319.84]`

## Observations

1. **No prior release `archon check` baseline exists in logs:** [SCN-001](../../../tasks/open/semantic-compilation-next-wave/SCN-001-qualification-baseline.md) and [opt.compile.qualification-baseline.md](../../../../tasks/open/opt.compile.qualification-baseline.md) only had runtime (`RTO-001`) release numbers and a 2026-12-02 debug Universe build (`semantic=90,520.42 ms`). This file is the first release `archon check` baseline.
2. **Warm ≈ Cold across all six packages (0.97×–1.04×):** Cross-process `archon check` currently pays full checking cost on warm no-op invocations, establishing a clear baseline before `SCN-002` / `SCN-006` / `opt.compile.pre-provider-reuse` and Wave B semantic optimizations land.
