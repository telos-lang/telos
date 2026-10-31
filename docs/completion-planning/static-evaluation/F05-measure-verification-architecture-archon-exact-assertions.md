# F05 — `measure` Verification Architecture: Archon, Exact Assertions, and Static-Proof Integration

**Status:** READY_FOR_IMPLEMENTATION  
**Program:** Static callable execution completion  
**Repository:** `telos-lang/telos`  
**Baseline revision:** `79b001c692a30daf10a5e39175ca5491be382306`  
**Primary package:** `packages/measure`  
**Primary toolchain owner:** `archon`  
**Primary compiler verification owners:** `telos-semantic`, `telos-core`  
**Depends on:** existing Archon target model, `testkit`, canonical semantic/static products  
**Does not depend on:** completion of S03–S08, A01–A02, or M01–M05 in order to land the harness itself  
**Downstream clients:** M01–M05, V01, static-callable execution certification

---

# 1. Objective

Replace the current ad-hoc `measure` verification path with a two-layer verification architecture:

```text
Layer A — user/package verification
    Archon + testkit + real package targets

Layer B — compiler-semantic proof
    Rust integration tests that inspect exact semantic/static authority
```

F05 is complete when the repository can distinguish and directly prove all of the following claims instead of inferring them from process exit status or stdout:

```text
the package checks/builds/runs through the supported package toolchain
a named runtime test case passed
a negative fixture failed for the intended diagnostic
a static expression actually reduced statically
the exact callable selected by the checker is the expected callable
the exact generic specialization/evidence is preserved
the exact resulting semantic type is correct
the exact static value is correct
no Dynamic boundary was silently introduced
provider source was not required where source independence is claimed
runtime materialization agrees with the statically produced value
```

The plan deliberately separates package ergonomics from compiler proof. Archon is the canonical user-facing interface; compiler-internal assertions are the canonical way to prove facts that the CLI cannot observe.

---

# 2. Why F05 is required

## 2.1 Current `verify.sh` bypasses the package model

At the baseline, `packages/measure/scripts/verify.sh` does:

```sh
TELOS_BIN="${TELOS_BIN:-telos}"

"$TELOS_BIN" "$ROOT"
"$TELOS_BIN" "$ROOT/tests/runtime"
"$TELOS_BIN" "$ROOT/tests/projects/custom-units"
"$TELOS_BIN" "$ROOT/tests/projects/custom-units-consumer"
```

and executes compile-pass/fail files directly.

That is not the canonical package workflow. `packages/measure/Archon.toml` already declares the package, library, binary, test overlay, and runtime test target.

The package completion specification explicitly requires Archon ownership.

## 2.2 Compile-fail currently accepts the wrong failure

Current negative verification is:

```sh
if "$TELOS_BIN" "$file" >/dev/null 2>&1; then
    echo "expected compile failure but program succeeded"
    exit 1
fi
```

Any non-zero exit satisfies the test.

Therefore all of these would falsely pass:

```text
parser error
missing import
artifact corruption
internal compiler panic converted to failure
wrong type error
wrong conformance error
toolchain invocation error
```

The negative suite must assert exact semantic failure authority.

## 2.3 Current runtime tests are side-effect modules

`packages/measure/tests/runtime/src/main.telos` currently imports:

```telos
import measure_tests.rational_test
import measure_tests.prefix_test
import measure_tests.dimension_test
import measure_tests.unit_test
import measure_tests.structural_test
import measure_tests.quantity_test
import measure_tests.temperature_test
import measure_tests.standard_test
import measure_tests.measure_test

System.print("measure runtime tests complete")
```

Each imported module runs top-level assertions through:

```telos
class Test {
  @class
  expect(_ condition: Bool, _ message: String) {
    if not condition { Error.new("FAILED: " + message).raise() }
  }

  @class
  pass(_ name: String) {
    System.print("PASS " + name)
  }
}
```

This gives module-level pass text, but not canonical Archon case identity or filtering.

## 2.4 `testkit` already provides the correct reporting contract

`packages/testkit/src/harness.telos` reports:

```text
##archon-test    pass|fail|skip    suite    case    message
```

and Archon already parses that protocol.

F05 should reuse this rather than invent a `measure`-specific runner.

## 2.5 CLI success cannot prove static execution

Even if:

```text
archon run -> prints the correct value
```

that does not prove:

```text
the value was statically reduced
the compiler selected the expected exact callable
generic evidence was preserved
no runtime binding was read during static execution
the dependency body came from artifact authority
```

Those claims require compiler-level inspection.

---

# 3. Architectural laws

F05 freezes the following verification laws.

## F05-A — Archon is the package authority

All user-facing `measure` verification uses:

```text
archon check
archon build
archon run
archon test
archon bench
```

against `packages/measure/Archon.toml` and declared targets.

A shell script may orchestrate those commands, but it may not bypass Archon by invoking `telos` on arbitrary package directories as an alternate package model.

## F05-B — Named tests are first-class

Every runtime test must have:

```text
suite identity
case identity
pass/fail/skip state
```

through `testkit`.

Module import success is not a test result.

## F05-C — Negative tests assert the intended diagnostic

A compile-fail case passes only when the expected semantic failure is observed.

At minimum:

```text
DiagnosticCode
primary source range
```

must match.

Where the semantic distinction matters, the test also asserts exact candidate/capability/requirement identity.

## F05-D — Static claims require semantic proof

A runtime result or CLI stdout cannot certify that static evaluation occurred.

Static proof tests inspect compiler semantic/static products directly.

## F05-E — Do not weaken `measure` to make the harness green

The harness exposes compiler deficiencies.

It does not solve them by:

```text
introducing Dynamic
removing const
replacing associated types with manual mappings
special-casing Rational/Dimension in the compiler
changing nominal semantic algebra into dimensional inference
```

## F05-F — One assertion vocabulary, multiple levels

The test architecture should provide reusable helpers for:

```text
diagnostic assertions
checked-call assertions
static-outcome assertions
type assertions
value assertions
source-denial assertions
runtime materialization agreement
```

without forcing every test to manually traverse internal compiler structures.

---

# 4. Scope

F05 owns:

1. `packages/measure/Archon.toml` test/dev-target integration;
2. migration of runtime tests to `testkit`;
3. replacement of ad-hoc `verify.sh` semantics;
4. exact compile-pass/fail verification;
5. compiler-internal static proof harnesses for `measure`;
6. CI entry points for fast and focused verification;
7. a durable naming/catalog convention for `measure` conformance probes;
8. initial proof fixtures that can be red until their owning static feature lands locally, but must not be merged as passing claims until the feature exists.

F05 does **not** own:

```text
general static evaluator implementation
const-native kernels
artifact STATIC_BODIES
transitive execution hashes
measure semantic redesign
runtime optimization
numeric suffix implementation
generic evidence fixes discovered by the probes
```

Discovered defects are routed to their owning work package.

---

# 5. Current repository state to preserve

## 5.1 `measure` package manifest

Current:

```toml
[package]
name = "measure"
namespace = "measure"
version = "0.1.0"

[lib]

[[bin]]
name = "measure"
entry = "measure.main"

[tests]
namespace = "measure_tests"
path = "tests/runtime/src"

[[test]]
name = "runtime"
entry = "measure_tests.main"
```

The runtime overlay is already modeled correctly.

## 5.2 `testkit`

`testkit` already provides:

```telos
Suite
Harness
```

with explicit case registration and Archon reporting.

No new runner protocol is needed.

## 5.3 Archon vertical test precedent

`archon/tests/vertical.rs` already creates fixtures using:

```telos
from testkit.suite import Suite
from testkit.harness import Harness
```

and invokes Archon through its command API.

Use this as the contract reference for `measure` target behavior.

## 5.4 Existing `measure` runtime coverage

Current runtime modules cover at least:

```text
Rational
Prefix
Dimension
Unit
Structural quantities
Quantity
Temperature / affine points
Standard catalog
Measure / PointMeasure
```

The migration must preserve those assertions.

## 5.5 Static infrastructure already exists

The tree already contains:

```text
CheckedStaticBody
CanonicalStaticProgram
StaticEvaluator
StaticApplication memoization
StaticValueStore
static definition artifact round-trip tests
source-free canonical static program import
```

F05 should build assertion helpers on top of existing products rather than inventing a test-only evaluator.

---

# 6. Target test architecture

The target layout should be conceptually:

```text
packages/measure/
├── Archon.toml
├── scripts/
│   └── verify.sh                 # optional orchestration wrapper; Archon-only
├── tests/
│   ├── runtime/
│   │   └── src/
│   │       ├── main.telos
│   │       ├── support.telos     # assertion helpers only, not runner
│   │       ├── rational_test.telos
│   │       ├── ...
│   │       └── measure_test.telos
│   ├── compile/
│   │   ├── pass/
│   │   ├── fail/
│   │   └── expectations/         # if file-based expectation metadata is chosen
│   └── projects/
│       ├── custom-units/
│       └── custom-units-consumer/
│
telos-semantic/tests/...           # exact evaluator/semantic proof
telos-core/tests/core/...          # package/artifact/runtime integration proof
archon/tests/...                   # only Archon behavior that cannot be proven in package tests
```

Do not move package-semantic tests into Archon itself merely because Archon invokes them.

---

# 7. Runtime migration to `testkit`

## 7.1 Add the development dependency

Update `packages/measure/Archon.toml`:

```toml
[dev-dependencies]
testkit = { path = "../testkit" }
```

Retain the existing test overlay and `runtime` target.

## 7.2 Replace the runner, not every assertion expression

The current `Test` class conflates:

```text
assertion
test grouping
pass reporting
```

Split these concerns.

Recommended `support.telos`:

```telos
fn expect(_ condition: Bool, _ message: String) -> Unit {
    if not condition {
        Error.new(message).raise()
    }
}
```

or an equivalent helper.

Do not retain:

```telos
Test.pass(...)
```

because `Harness` owns reporting.

## 7.3 Convert each module into a suite factory or exported suite

Preferred source pattern:

```telos
from testkit.suite import Suite
from .support import expect

let suite = Suite.new("rational")

suite.case("reduction", || {
    expect(
        Rational.of(2, over: 4) == Rational.of(1, over: 2),
        "2/4 should reduce to 1/2"
    )
})

suite.case("sign normalization", || {
    ...
})

export suite
```

An exported function returning a `Suite` is also acceptable if module initialization rules make an exported value awkward.

The key requirement is explicit suite/case identity.

## 7.4 `main.telos`

The runtime entry should register all suites:

```telos
from testkit.harness import Harness
import measure_tests.rational_test
...

let harness = Harness.new()
harness.register(rational_test.suite)
...
harness.run
```

No extra `"measure runtime tests complete"` line is required for success.

Archon test summary is authoritative.

## 7.5 Stable case naming

Case names are part of the developer-facing verification interface.

Use semantic names, not numbered tests:

```text
rational::reduction
rational::decimal exactness
quantity::mass times acceleration yields force
temperature::zero Celsius equals 32 Fahrenheit
standard::KiB exact binary scale
```

Avoid names tied to implementation internals.

---

# 8. Archon command contract

F05 should document and test these canonical commands.

## 8.1 Check

```bash
archon check \
  --toolchain . \
  --manifest-path packages/measure/Archon.toml
```

## 8.2 Build

```bash
archon build \
  --toolchain . \
  --manifest-path packages/measure/Archon.toml
```

## 8.3 Runtime tests

```bash
archon test \
  --toolchain . \
  --manifest-path packages/measure/Archon.toml \
  --test runtime
```

## 8.4 Run

```bash
archon run \
  --toolchain . \
  --manifest-path packages/measure/Archon.toml
```

if the package intentionally retains the binary target.

## 8.5 Future examples/benchmarks

Examples and benches should be registered through their own overlays and targets before they are claimed as verification gates.

F05 should not fake them by passing arbitrary files to `telos`.

---

# 9. `verify.sh` target state

`packages/measure/scripts/verify.sh` may remain for developer convenience.

Its final role is orchestration only.

A valid shape is:

```sh
#!/usr/bin/env sh
set -eu

ARCHON_BIN="${ARCHON_BIN:-archon}"
ROOT="..."

"$ARCHON_BIN" check --toolchain . --manifest-path "$ROOT/Archon.toml"
"$ARCHON_BIN" build --toolchain . --manifest-path "$ROOT/Archon.toml"
"$ARCHON_BIN" test --toolchain . --manifest-path "$ROOT/Archon.toml" --test runtime
```

Compiler-internal exact tests may be invoked separately or via a root verification script.

It must not:

```text
call `telos` directly on tests/runtime
treat custom-units as anonymous root directories
implement diagnostic matching by stderr substring when a compiler API is available
treat nonzero process exit as a sufficient negative-test oracle
```

---

# 10. Compile-pass/fail architecture

The current pass/fail source files should be retained as language-level fixtures, but the verification authority should move to Rust tests using compiler/semantic APIs.

## 10.1 Why Rust is the correct exact oracle

Rust integration tests can inspect:

```text
DiagnosticCode
DiagnosticSeverity
primary span
related semantic identity
analysis result
compiler internal failure vs language failure
```

without parsing presentation text.

Archon remains the package-facing check; Rust owns exact diagnostic proof.

## 10.2 Expectation model

Each compile-fail fixture must define at minimum:

```rust
struct ExpectedDiagnostic {
    code: DiagnosticCode,
    primary: ExpectedSpan,
}
```

Optional exact assertions:

```text
required capability / trait
selected or rejected callable identity
semantic owner
related diagnostic count
absence of parser diagnostics
```

The expectation metadata may be encoded:

1. in the Rust test catalog; or
2. in adjacent machine-readable expectation files.

Prefer Rust catalog entries initially unless the fixture count becomes large enough to justify a stable data format.

Do not invent a bespoke text parser prematurely.

## 10.3 Negative-test law

A compile-fail case passes only when:

```text
the compiler reaches the expected semantic phase
the expected DiagnosticCode exists
the primary source range matches
no earlier unrelated fatal diagnostic explains the failure
```

For selected cases, assert there is no parser diagnostic at all.

## 10.4 Compile-pass

Compile-pass cases must:

```text
produce no error diagnostics
produce a complete semantic result
optionally assert exact result type/call authority where the fixture exists for that purpose
```

"Process exited zero" is not the only assertion when the test is intended to prove an exact semantic mechanism.

---

# 11. Compiler-internal static proof harness

F05 must add reusable test support for proving static semantics.

The helper layer should be test-only unless an equivalent public semantic API already exists.

Conceptually:

```rust
struct StaticProbe<'a> {
    // compiled package/module/callable/expression selection
}
```

with assertion helpers equivalent to:

```rust
assert_reduced()
assert_value(...)
assert_type(...)
assert_callable(...)
assert_specialization(...)
assert_conditional_capability(...)
assert_trait_dispatch(...)
assert_no_dynamic_boundary()
assert_no_runtime_binding_dependency()
assert_static_dependency(...)
```

Exact API names should follow existing test conventions.

## 11.1 Do not compare raw process-local IDs across builds

Where a probe compares source-built and artifact-loaded results, canonicalize to stable identities:

```text
StableProjectRef
StableModuleRef
StableDeclarationRef
StableCallableRef
stable trait/impl identity
portable type/value identity or canonical digest
```

Do not assert raw source-store IDs equal imported-store IDs unless the API explicitly guarantees that identity space.

## 11.2 Static outcome

Tests should distinguish at least:

```text
Reduced
Residual/Symbolic
Blocked
Dynamic
Cancelled
BudgetExceeded
Invalid/Raised
InternalFailure
```

according to the actual evaluator result types at implementation time.

A test expecting static reduction must fail if the evaluator returns:

```text
Dynamic
Residual
runtime fallback
```

even if final runtime output is numerically correct.

## 11.3 Exact call proof

For a call under test, assert:

```text
ExpressionAnalysis.callable == expected CallableId
CallSpecialization bindings == expected bindings
conditional capability == expected exact ImplId/specialization when relevant
trait dispatch/evidence == expected relation when relevant
```

Later S02 may provide a canonical checked-static-call projection. When it exists, prefer that single product over manually reading parallel fields.

## 11.4 Static value proof

Inspect `StaticValueStore` structurally.

Examples:

```text
Rational(1,2)
    -> exact Data node
    -> numerator Int(1)
    -> denominator Int(2)

Prefix("k", Rational.thousand)
    -> exact Data node
    -> symbol/string payload
    -> exact Rational payload
```

Do not prove static value identity by formatting it to a string.

## 11.5 Exact type proof

For important generic operations assert the result type semantically.

Example target:

```telos
kg(1500) * mps2(10)
```

must eventually prove:

```text
Quantity<Force, Rational>
```

through exact semantic type authority, not a rendered type string alone.

Portable/stable type representation should be used when comparing across artifact loads.

---

# 12. Initial static probe catalog

F05 should land a catalog that separates **currently supported proof** from **future feature gates**.

The harness itself may land before every probe is green.

## 12.1 Tier 0 — static-value transport already supported

Use cases based on static data already expected to work or to fail for a narrowly diagnosed existing defect.

Examples:

```telos
const one = Rational(1, 1)
const kiloPrefix = Prefix("k", Rational.thousand)
```

Prove:

```text
exact StaticValueData structure
exact semantic type
runtime materialization preserves value
```

## 12.2 Tier 1 — ordinary Telos-bodied call execution

Examples:

```telos
const half = Rational.of(1, over: 2)
const d = Dimension.base("L")
```

These are gates for S03/S06/S07.

Before those work packages land, the probe should be cataloged as blocked, not replaced by weaker assertions.

## 12.3 Tier 2 — generic/evidence call

Examples:

```telos
kilo(m)
some UnitExpr generic operation
```

Prove:

```text
exact generic argument
exact evidence
exact returned unit/quantity type
```

## 12.4 Tier 3 — associated output

Canonical high-value probe:

```telos
const gravity = mps2(10)
const mass = kg(1500)
const weight = mass * gravity
```

Eventually assert:

```text
selected ProductKind relation = Mass × Acceleration
associated Output = Force
result type = Quantity<Force, Rational>
magnitude = 15000
```

This is a static-call system acceptance probe, not an F05 implementation requirement by itself.

## 12.5 Tier 4 — source-free provider body

After A01:

```text
build dependency
delete provider source
compile consumer whose static constant executes provider const body
```

F05 reuses the same assertion vocabulary; V01 owns full certification.

---

# 13. Runtime/static agreement tests

For a representative const-call corpus, run both paths:

```text
static evaluator
ordinary runtime execution
```

Normalize each result to static-equivalent semantic form and assert agreement.

Do not compare:

```text
VM object pointer
heap allocation ID
formatted display string
```

Agreement targets include:

```text
primitive value
Rational data
Dimension data
Prefix data
UnitExpr
Quantity
Point
```

as those features become statically executable.

For `const native`, S05 owns kernel-level agreement; F05 consumes the resulting tests for package-level certification.

---

# 14. No-runtime-read proof

A key static claim is that evaluation did not secretly read a runtime binding.

F05 should provide a test assertion based on existing static analysis/evaluator authority, not heuristic source scanning.

Possible sources include:

```text
checked static binding-read classification
canonical program dependency table
evaluator trace/result instrumentation already available
```

The test helper should assert something equivalent to:

```text
all required binding reads are static-local, static constant, parameter,
or authorized static call dependencies
```

Do not instrument the VM and infer absence merely because no VM read happened to be observed in one run if the semantic static program already has stronger authority.

---

# 15. Package project tests

Current `verify.sh` invokes:

```text
tests/projects/custom-units
tests/projects/custom-units-consumer
```

These should become real package/dependency verification, not anonymous CLI directory invocations.

F05 must inspect their manifests at implementation time.

Required outcomes:

```text
provider package builds through Archon
consumer resolves provider through declared dependency
exact generic/semantic type identity is asserted in compiler integration tests
runtime consumer behavior is exercised through Archon where appropriate
```

Do not turn these projects into copies of `measure`; they exist to prove third-party extensibility and cross-package semantics.

---

# 16. CI design

Use two tiers.

## 16.1 Fast/default gate

On relevant compiler or `measure` changes:

```text
archon check measure
archon test measure --test runtime
compile-pass exact harness
compile-fail exact harness
focused static semantic probes that are implemented
```

## 16.2 Focused artifact/static gate

Extend the existing artifact source-denial workflow or add a narrowly owned companion job for:

```text
source-free provider/consumer
cold vs artifact comparison
static execution from artifact bodies after A01
GC durability
determinism
```

Do not put future A01/A02 gates into F05's initial merge requirement before those features exist.

The workflow should be path-filtered to:

```text
packages/measure/**
static evaluator/semantic files
artifact static-body files
Archon/testkit files
relevant type/evidence machinery
```

---

# 17. Implementation tasks

## F05.T0 — Capture baseline and catalog

Record:

```text
HEAD = 79b001c692a30daf10a5e39175ca5491be382306
current Archon.toml
current verify.sh
current runtime assertions
compile/pass fixture list
compile/fail fixture list
custom-units project topology
```

Run current canonical commands and classify failures without changing source semantics.

Use the existing classification vocabulary:

```text
PACKAGE_BUG
OUTDATED_PACKAGE_SYNTAX
LANGUAGE_IMPLEMENTATION_BUG
UNSPECIFIED_LANGUAGE_SEMANTIC
INTENTIONAL_UNSUPPORTED_FEATURE
```

## F05.T1 — Add `testkit` dev dependency

Update `Archon.toml`.

Prove Archon resolves testkit in the test development world.

Do not add testkit as a normal runtime dependency.

## F05.T2 — Migrate runtime runner

Replace the `Test` class/reporting pattern with:

```text
Suite
Harness
named cases
```

Preserve every existing assertion.

Delete `Test.pass`.

Keep only assertion helpers in `support.telos`.

## F05.T3 — Add runtime test filtering gate

Add an Archon integration assertion that can select at least one named `measure` test case/suite according to the existing Archon filtering contract.

Do not implement a `measure`-specific filter language.

## F05.T4 — Replace `verify.sh`

Make the script Archon-first.

Remove direct `telos "$ROOT/tests/runtime"` and arbitrary directory execution.

If compile pass/fail remains delegated to Rust tests, invoke the exact cargo test target rather than recreating its logic in shell.

## F05.T5 — Exact compile-fail harness

Create a Rust test catalog for every current negative fixture.

For each fixture assert:

```text
expected DiagnosticCode
expected primary span
expected semantic phase/category where important
absence of unrelated earlier fatal failure
```

The first implementation can hard-code the expectations in Rust.

## F05.T6 — Compile-pass harness

Compile every positive fixture through the package/compiler APIs.

Assert:

```text
no errors
semantic snapshot complete for required roots
```

Add exact semantic assertions for fixtures whose purpose is more specific than "compiles".

## F05.T7 — Static probe support API

Add test-only helpers for:

```text
expression lookup
exact selected callable
specialization/evidence
static evaluator outcome
static value graph inspection
exact semantic type
dynamic/blocked terminal rejection
```

Keep helpers small and compositional.

## F05.T8 — Tier-0 static-value proofs

Add initial `measure` static-value tests that current infrastructure can support.

If a known compiler defect blocks a Tier-0 case, record the exact owner and retain the fixture as a regression target; do not weaken the fixture.

## F05.T9 — Runtime/static agreement helper

Add a reusable normalization/assertion helper.

Initially apply it only to supported static values.

Extend later as S03–S08 land.

## F05.T10 — Cross-package project integration

Make custom-units provider/consumer run through declared package tooling.

Add compiler-internal assertions for exact generic/type/evidence identity.

Coordinate with F04-R for reusable package-chain identity assertions instead of duplicating those utilities.

## F05.T11 — CI integration

Add fast gates.

Extend source-denial/static-focused CI only for features actually implemented at landing time.

## F05.T12 — Documentation closure

Update:

```text
packages/measure/docs/testing.md
packages/measure/VERIFICATION.md
packages/measure/IMPLEMENTATION-GATES.md
```

so no document instructs contributors to use the obsolete direct `telos` verification path.

---

# 18. Exact runtime suite migration matrix

| Current module | Target suite | Representative cases |
|---|---|---|
| `rational_test` | `rational` | reduction, sign normalization, zero canonicalization, add, multiply, divide, negative power, decimal exactness, large Int |
| `prefix_test` | `prefix` | const runtime behavior, Rational payload, callable prefix, milli scale |
| `dimension_test` | `dimension` | cancellation, exponents, power reduction, dimensionless, commutativity, negative power |
| `unit_test` | `unit` | cancellation, scale cancellation, km/h scale, product dimension, power scale |
| `structural_test` | `structural` | structural observation, refinement, dimension retention |
| `quantity_test` | `quantity` | mixed unit add, velocity×time, mass×acceleration, scalar scaling, work, torque |
| `temperature_test` | `temperature` | affine observation, 0C=32F, point translation, inverse translation |
| `standard_test` | `standard` | mile, KiB, resistance, structural equivalents, degree conversion, power, luminous flux, data-rate time |
| `measure_test` | `measure` | Measure normalization/display, PointMeasure normalization |

Do not merge multiple current assertions into one case merely to reduce case count. Fine-grained identity is useful.

---

# 19. Exact assertion matrix for compiler proof

| Claim | Required assertion |
|---|---|
| selected call | exact `CallableId` / stable callable identity |
| generic instantiation | exact type/value parameter bindings |
| conditional inherent selection | exact `ImplId` + `ConditionalSelectedCallCapability` |
| trait call | exact trait dispatch/witness evidence |
| associated result | exact normalized type/projection result |
| static reduction | evaluator result is Reduced, not residual/dynamic |
| static value | structural `StaticValueData` graph |
| exact type | semantic type identity / stable portable identity |
| runtime independence | no required runtime binding dependency |
| artifact source independence | provider source removed/denied |
| materialization | runtime value static-equivalent to semantic static value |
| diagnostic | `DiagnosticCode` + primary span |
| no accidental Dynamic | analysis/evaluator contains no unauthorized Dynamic boundary |

Rendered strings may be supplementary diagnostics, never the primary oracle for these claims.

---

# 20. Prohibited fixes

1. Keep direct `telos` package-directory execution as an equal verification path.
2. Treat a non-zero exit as sufficient compile-fail proof.
3. Parse human diagnostic prose when structured diagnostics are available.
4. Use stdout equality to claim static reduction.
5. Compare VM object identity to static semantic identity.
6. Compare process-local `TypeId`/`CallableId` across independent artifact loads without stable relocation.
7. Change `measure` APIs to `Dynamic` to satisfy the tests.
8. Add `measure`-specific static intrinsics.
9. Add `measure`-specific VM instructions.
10. Mark a future static probe "passed" because runtime execution succeeds.
11. Add another package test runner beside `testkit`.
12. Put all compiler-internal proof into Archon CLI tests.
13. Put all package-facing verification into low-level semantic unit tests.
14. Silence unsupported static terminals instead of asserting their exact outcome.

---

# 21. File-level implementation map

## Package

### `packages/measure/Archon.toml`

- `testkit` dev dependency;
- preserve runtime test target;
- register examples/benches only when they are real targets.

### `packages/measure/tests/runtime/src/main.telos`

- Harness registration.

### `packages/measure/tests/runtime/src/support.telos`

- assertion helpers only.

### `packages/measure/tests/runtime/src/*_test.telos`

- named Suite/case migration.

### `packages/measure/scripts/verify.sh`

- Archon orchestration only.

### `packages/measure/tests/compile/**`

- retain source fixtures;
- optionally add adjacent expectation metadata later.

## Archon

### `archon/src/harness.rs`

No protocol change expected.

Modify only if a real missing generic test-filter/reporting capability is discovered. Do not special-case `measure`.

### `archon/tests/vertical.rs`

Add only generic Archon behavior regressions needed by the migration.

## Semantic/compiler tests

Preferred ownership:

```text
telos-semantic/tests/...
    exact static evaluator/semantic authority

telos-core/tests/core/...
    package compilation, materialization, GC, source-free integration
```

Do not force package orchestration into `telos-semantic` if it requires full compiler/runtime infrastructure.

---

# 22. Verification commands

Package-facing:

```bash
archon check \
  --toolchain . \
  --manifest-path packages/measure/Archon.toml

archon build \
  --toolchain . \
  --manifest-path packages/measure/Archon.toml

archon test \
  --toolchain . \
  --manifest-path packages/measure/Archon.toml \
  --test runtime
```

Compiler proof targets should receive dedicated names so they can be run directly, for example:

```bash
cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test -p telos-semantic --test semantic measure_static

cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test -p telos-core --test core measure_
```

Use the actual final module/test names at landing time.

Final workspace gate:

```bash
cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  build --workspace --all-targets

cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test --workspace --all-targets

cargo +nightly-2026-07-10 fmt --all -- --check

cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  clippy --workspace --all-targets --all-features -- -D warnings
```

Do not claim commands were run unless they actually were.

---

# 23. Exit criteria

F05 is complete when:

- [ ] `measure` runtime tests run through Archon.
- [ ] `testkit` provides suite/case identity for every existing runtime assertion.
- [ ] the local `Test.pass` reporting model is removed.
- [ ] `verify.sh` no longer treats direct `telos` directory execution as canonical verification.
- [ ] every compile-fail fixture has exact diagnostic expectations.
- [ ] arbitrary non-zero exit cannot satisfy a negative test.
- [ ] compile-pass fixtures are compiled through structured compiler/package APIs.
- [ ] reusable static semantic assertion helpers exist.
- [ ] at least the currently supported Tier-0 static-value probes use exact semantic value/type assertions.
- [ ] runtime/static agreement can be asserted for supported static values.
- [ ] cross-package custom-units verification uses package/dependency authority, not anonymous directory execution.
- [ ] CI has a fast `measure` gate.
- [ ] future A01/V01 source-denial/static-body proof can plug into the same harness without redesign.
- [ ] package testing documentation describes the new architecture.

---

# 24. Downstream handoff

After F05, every later static/measure plan must specify its acceptance tests in terms of this harness.

Examples:

```text
M01 Rational
    -> exact static Rational value + runtime agreement

M02 Dimension
    -> exact recursive static value + match/control proof

M03 UnitExpr/Prefix
    -> exact generic/evidence call proof

M04 catalog
    -> const entries are statically reduced, not merely runtime-correct

M05 Quantity/Point
    -> exact associated Output and witness proof

V01
    -> source-free/cold/warm/GC/incremental certification
```

A later plan must not introduce a second `measure` verification mechanism merely because it needs a stronger assertion.

---

# 25. Completion statement

The target verification architecture is:

```text
                        packages/measure
                              │
                  ┌───────────┴───────────┐
                  │                       │
              Archon/testkit         Compiler proof
                  │                       │
        package/user contract      semantic authority
                  │                       │
       named runtime cases      exact calls/evidence/types
       check/build/run/test      exact static values/outcomes
       target filtering          diagnostics/source denial
                  │                       │
                  └───────────┬───────────┘
                              │
                       completion gates
```

F05 does not make static evaluation work. It makes the repository able to prove, precisely and repeatably, when it does.
