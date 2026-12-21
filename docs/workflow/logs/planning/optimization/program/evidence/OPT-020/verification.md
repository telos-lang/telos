# opt.semantic.constructor-position-uniqueness verification

Date: 2026-12-05

Branch: `feat/const-data`

Base revision: `ee2353800356419d94cbba071c1b23b6056637da`

Toolchain: `rustc 1.99.0-nightly (af3d95584 2026-07-09)`

## Results from the focused test runs

Builds used the default feature set in debug mode.

| Command | Result |
|---|---|
| `RUSTFLAGS='' cargo test -p telos-semantic constructor_position_selection --lib` | 2 passed, 742 filtered |
| `RUSTFLAGS='' cargo test -p telos-semantic --test semantic constructor_alignment` | 4 passed, 2,826 filtered |
| `RUSTFLAGS='' cargo test -p telos-semantic --test semantic adt_constr_12_value_specialized_data_constructor_preserves_static_argument` | 1 passed, 2,829 filtered |
| `RUSTFLAGS='' cargo test -p telos-semantic --lib --features perf-observability constructor_position_observability_records_widths_and_outcomes` | 1 passed, 744 filtered |

The unit tests compare every actual type sequence over two canonical types and every unknown/first-type/second-type formal pattern for widths through 5 against a test-only exhaustive reference. The width-64 fixture covers all-unknown trailing selection, `k > n`, and mixed-known ambiguity. The integration tests cover binary and higher-order constructor kinds, non-suffix evidence, and fixed middle positions.

Raw output: unit tests (unavailable in this checkout, `constructor-position-unit.log`), constructor-alignment tests (unavailable in this checkout, `constructor-alignment-integration.log`), value-specialized constructor test (unavailable in this checkout, `value-specialized-constructor.log`), and the counter test (unavailable in this checkout, `constructor-position-observability.log`).

## Structural checks

`rustfmt --edition 2024 --check telos-semantic/src/checker/inference.rs telos-observability/src/metric.rs` and `git diff --check` passed. A production-source search found no `enumerate_constructor_positions` reference. The `perf-observability` test confirms detailed actual/formal width distributions and separate no-evidence, unique, ambiguous and no-match counts. Counter calls are compiled only with `perf-observability` enabled.

| Measure | Before | After |
|---|---|---|
| Candidate combinations | All `C(n,k)` subsets generated and filtered | No combination enumeration |
| Known-type lookup | Repeated while filtering candidates | Once per formal |
| Matcher work for fixed lookup cost | `Θ(C(n,k) * k)` generation/filter work | `O(n + k)` scans |
| Position storage | Candidate vectors proportional to `C(n,k)` | `O(k)` |

These are source and test-structure results. Package frequency, release timing and allocation change have not been measured.

## Fingerprints

| Artifact | SHA-256 |
|---|---|
| Baseline `inference.rs` at base revision | `48e8e44b93bf3f5bf1d100ba4d4093df56e6ada26031e02e1b893661a904461c` |
| Updated `inference.rs` | `69d1e0533930f8144168dd1ed147116eda6494f320081d8e638d74e22ee25208` |
| Updated `metric.rs` | `2834975844d308b24caca2f26446e2b1c882e411a7107a627fead12d4f7feaac` |
| Default-feature unit-test executable | `1fa2428d4bd8e856fa9e1557f39a3c6650bb0e23a037cb2df0b57943606f3940` |
| Feature-enabled unit-test executable | `1601617891607d2bc6975b16f978a4bb38d8a625f10cfc5e8c30aa340aef8c4f` |
| Integration-test executable | `90fc5a1686b3ee0a1057d02a751fb4bbfe6126a158c276a3fbd3b2f30e0c7352` |

The test builds emitted existing warnings from other `telos-semantic` modules. No warning was reported from the changed inference code.
