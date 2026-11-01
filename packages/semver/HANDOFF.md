# SemVer implementation handoff

Completion: IMPLEMENTED | Verification: FOCUSED_TESTED

## Current result

The package passes semantic checking, runtime tests, and direct execution. Both
cross-package static fixtures also check and run. The source-denied regression
passes after compiling the consumer from the provider artifact, deleting both
source trees, and loading and executing the resulting package chain. The older
artifact-staging error did not recur with the refreshed tools.

The existing `tests/projects/static-consumer` fixture remains unchanged. Its
standalone main prints two result lines:

```text
true
true
```

The new `tests/projects/static-semantics` fixture compares eleven static
results with eleven runtime recomputations. It prints 22 lines containing
`true`.

## Source ownership

- `src/version/version.telos` owns Version construction, suffix validation,
  strict parsing, precedence, exact equality, transformations, and formatting.
- `src/requirement/requirement.telos` owns interval algebra, prerelease policy,
  semantic emptiness, and requirement parsing and lowering.
- `src/errors.telos` defines parse errors as ordinary Telos data.
- `tests/src` contains the Archon runtime integration suites.
- `tests/projects/static-consumer` is the focused source-denied artifact
  consumer. `tests/projects/static-semantics` exercises the broader static and
  runtime behavior matrix.

Every public semantic operation declares `const`. Private helper eligibility is
inferred within the package. The implementation uses ordinary Telos data; it
does not add a SemVer compiler intrinsic or runtime parser object.

## String prerequisite

`packages/universe/src/scalar/string.telos` exposes const `byteCount`,
`byte(at:)`, and `byteSlice(_,_)` operations. Their static registrations use
the existing deterministic byte primitives for optional byte lookup and
scalar-aligned UTF-8 slicing. Runtime primitive behavior is unchanged. The
public String contract is recorded in `docs/specs/text.md`.

## Semantics to preserve

- Core version components are non-negative. Suffix identifiers use ASCII
  letters, digits, and hyphens; numeric prerelease identifiers reject leading
  zeros.
- Exact equality retains build metadata. Precedence and requirement matching
  ignore it.
- Union combines prerelease permissions only over geometric overlaps. Applying
  different policies to a whole interval hull would admit extra prereleases.
- Public set intersection also intersects prerelease permissions. A textual
  comparator conjunction first combines its explicit prerelease cores; that is
  a parser-lowering rule, not set intersection.
- An interval may contain no valid version even when its bounds are ordered.
  `isEmpty` checks stable candidates, prerelease candidates, and retained core
  permissions.
- Normalization orders and coalesces intervals with equal policies. It does not
  promise one representation for every extensionally equivalent requirement.
- `Requirement.toString` is diagnostic output with explicit policy details; it
  is not a parseable serialization.

## Verification evidence

The following gates passed with the refreshed tools and current Universe:

| Gate | Result | Log |
| --- | --- | --- |
| `archon check` for `packages/semver/Archon.toml` | PASS: no errors | `/tmp/telos-semver-check.log` |
| `archon run` for `packages/semver/Archon.toml` | PASS: output below | `/tmp/telos-semver-run.log` |
| `archon test --test runtime` | PASS: 7 passed, 0 failed | `/tmp/telos-semver-test-runtime.log` |
| `archon check` and `archon run` for `tests/projects/static-consumer` | PASS: no errors; two `true` lines | `/tmp/telos-semver-static-consumer-check.log`, `/tmp/telos-semver-static-consumer-run.log` |
| `archon check` and `archon run` for `tests/projects/static-semantics` | PASS: no errors; 22 `true` lines | `/tmp/telos-semver-static-semantics-check.log`, `/tmp/telos-semver-static-semantics-run.log` |
| `semver_static_consumer_reduces_from_source_denied_provider_artifact` in `telos-core/tests/core/modules/static_callable_artifact.rs` | PASS: provider and consumer sources removed before load and execution | Parent's combined core-test run |

The SemVer executable printed:

```text
1.8.3
>=1.5.0 <2.0.0 [stable]
true
1.8.4-alpha.2+f39ca1
```

The source-denied provider/consumer chain printed the same four provider lines,
followed by:

```text
true
true
```

The SemVer test passed within a combined four-case core selection; that
selection reported 3 passed and 1 blocked by the measure runtime case. No
workspace or release certification was run. The earlier
`static variant has no loaded contract` error did not recur after the refreshed
tools and Universe ensure.

## Next action

Keep package verification at `IMPLEMENTED / FOCUSED_TESTED`. The source-denied
SemVer gate is closed. Any broader certification remains a separate checkpoint
decision; do not treat the blocked measure case as a SemVer package failure.
