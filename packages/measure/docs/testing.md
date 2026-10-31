# Testing strategy

`measure` is both a library and a Telos conformance experiment. Verification is
split into two layers, so package claims and compiler claims are proven by the
tools that can observe them.

- **Layer A — package verification (Archon).** Runtime cases, the package
  build, and the cross-package projects run through Archon against the declared
  manifests and targets. Archon is the only package-facing entry point.
- **Layer B — compiler-semantic proof (Rust).** Compile-pass and compile-fail
  fixtures are checked through the analyzer. Exit status and rendered text are
  never the oracle; the expected `DiagnosticCode` and primary source range are.

## Commands

Build Archon from this checkout, then run the package gate and the exact probes:

```bash
cargo build -p archon --bin archon
ARCHON_BIN=target/debug/archon packages/measure/scripts/verify.sh
```

The package-facing commands, run from the repository root:

```bash
archon check --toolchain . --manifest-path packages/measure/Archon.toml
archon build --toolchain . --manifest-path packages/measure/Archon.toml
archon test  --toolchain . --manifest-path packages/measure/Archon.toml --test runtime
```

`verify.sh` runs those three commands, builds the `custom-units` and
`custom-units-consumer` projects through their own manifests, then runs the
compiler probes with `cargo test -p telos-core --test core modules_measure_probes`.

## Layer A — runtime cases

`tests/runtime/src` registers one `testkit` suite per module with `Harness`.
Each assertion is its own named case, so a failure names the behavior that
broke:

```text
##archon-test    pass|fail    suite    case    message
```

| Suite | Module |
|---|---|
| `rational` | `rational_test.telos` |
| `prefix` | `prefix_test.telos` |
| `dimension` | `dimension_test.telos` |
| `unit` | `unit_test.telos` |
| `structural` | `structural_test.telos` |
| `quantity` | `quantity_test.telos` |
| `temperature` | `temperature_test.telos` |
| `standard` | `standard_test.telos` |
| `measure` | `measure_test.telos` |

`support.telos` holds assertion helpers only. Reporting belongs to `testkit`, and
module import success is not a test result. The `archon test` summary decides.

To run one case, pass a substring of the `suite::case` name:

```bash
archon test --toolchain . --manifest-path packages/measure/Archon.toml --test runtime rational::reduction
```

## Layer B — compiler probes

`telos-core/tests/core/modules/measure_probes.rs` owns the exact claims.

- **Compile-fail** (`tests/compile/fail/*.telos`): passes only when the analyzer
  reports the expected `DiagnosticCode` over the expected primary range. A parse,
  link, interface, or missing-entry failure never satisfies a probe.
- **Compile-pass** (`tests/compile/pass/*.telos`): each fixture analyzes with no
  error diagnostics.

Each probe is a scratch project depending on `packages/measure` by path, so the
fixture is compiled exactly as a downstream package would compile it.

The fixture files stay as language-level sources. The expected diagnostics are
hard-coded in the Rust catalog, not parsed from prose.

## Other gates

- `telos-core/tests/core/modules/package_acceptance.rs` builds the runtime suites
  and the `measure` dependency as artifacts, deletes their source, and executes
  both consumers from artifacts. Every runtime case must report a named `pass`.
- `.github/workflows/measure-verification.yml` runs `verify.sh` on changes to the
  package, Archon, `testkit`, and the compiler paths the probes exercise.

## Not yet covered

Static-evaluation proofs (exact reduced values, exact selected callables and
evidence, runtime/static agreement, source-free provider bodies) are tracked
against the F05 plan. They land only once the owning static features exist; a
probe that cannot pass yet is recorded as blocked, not weakened.
