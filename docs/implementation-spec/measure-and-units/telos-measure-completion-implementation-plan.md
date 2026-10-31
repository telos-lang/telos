# `measure` Completion and Full Telos Support

**Document type:** Implementer guidance + implementation plan + architecture analysis + verification specification  
**Repository:** `telos-lang/telos`  
**Primary package:** `packages/measure`  
**Baseline assumption:** P1–P5 under `docs/implementation-spec/type-system-and-callables` are fully implemented and verified  
**Primary purpose:** Complete `measure` as a production-quality Telos package and use it as a permanent conformance workload for static evaluation, generic semantics, artifacts, runtime materialization, and cross-package behavior.

---

## 1. Executive summary

`packages/measure` should be completed as both:

1. a real, extensible, strongly typed units/quantities package; and
2. a high-value acceptance workload for Telos itself.

The second role is strategically important. `measure` exercises a combination of language mechanisms that synthetic compiler fixtures rarely cover together:

- immutable `data`;
- recursive `data` and sum values;
- arbitrary-precision `Int`;
- exact `Rational` arithmetic;
- loops and recursion;
- structural matching;
- class-side and instance-side `const` calls;
- static calls on generic `data`;
- generic trait evidence;
- associated types;
- semantic laws expressed through conformances;
- cross-package static-body publication;
- static errors;
- string construction;
- static value serialization;
- runtime materialization;
- runtime method dispatch on materialized static values;
- source-free package consumption;
- incremental invalidation;
- GC reachability;
- static/runtime semantic agreement.

The package already contains a substantial source model:

- exact `Rational`;
- persistent `Dimension`;
- structural `UnitExpr`;
- `LinearUnit<K>`;
- `Prefix`;
- `ApproximateUnit<K>`;
- `AffineUnit<P>`;
- normalized `Quantity<K, N>`;
- structural `DimQuantity<N>`;
- affine `Point<P, N>`;
- unit-retaining `Measure<K>` and `PointMeasure<P>`;
- nominal semantic kinds;
- `ProductKind` / `QuotientKind` relations;
- SI and related catalogs;
- runtime tests;
- compile-pass and compile-fail probes;
- cross-package custom-unit fixtures;
- examples;
- benchmarks.

The main post-P1–P5 work is therefore **integration, static-contract migration, verification, tooling, and a small amount of language surface work**, not invention of a separate units subsystem.

The intended end state is:

```telos
from measure.standard.si.base import kg
from measure.standard.si.mechanics import mps2, N

const gravity = 10mps2
const mass = 1500kg
const weight = mass * gravity

let displayed = weight.in(N)
System.print(displayed)
```

with the compiler having **no special knowledge** of kilograms, dimensions, quantities, SI prefixes, affine temperatures, or conversions.

The compiler should know only ordinary Telos concepts:

```text
data
traits
associated types
ordinary calls
const execution
static values
artifacts
runtime materialization
ordinary lexical resolution
binding-backed numeric suffix application
```

That is the acceptance standard.

---

# 2. Scope and assumptions

## 2.1 P1–P5 are treated as completed infrastructure

This plan assumes the completed type-system/callables work provides at least:

- canonical classifiers, kinds, generic value arguments, and packs;
- static `data` values represented in the static-value store;
- runtime materialization of static product `data`;
- static method/function execution under the `const` contract;
- exact static call resolution;
- static call bodies published in artifacts where required;
- receiverless module functions;
- type values;
- membership and pattern semantics;
- residualization and specialization;
- deterministic static-evaluation budgets;
- static raise;
- cross-package const-call validation;
- canonical generic type and conformance metadata.

This plan must **not** reintroduce the old `StaticData` type-store model and must **not** add a second compile-time object system.

## 2.2 Static product-`data` materialization already exists

General static product-`data` materialization is not a post-P1–P5 work item.

The current architecture already uses the general path:

```text
StaticValueData::Data
    ↓
runtime-aware static constant projection
    ↓
StaticConstantRuntimeDescriptor::Data
    ↓
DataConstructionLoweringSpec
    ↓
VM::construct_data_from_spec(...)
```

The relevant post-P1–P5 concern is therefore:

> Can `measure` produce the desired nested static values through ordinary Telos `const` execution, publish them across package boundaries, and consume their materialized runtime forms correctly?

Do not create measure-specific materializers.

---

# 3. Definition of complete

`measure` is complete only when all of the following invariants are satisfied.

| ID | Invariant | Required result |
|---|---|---|
| M-I1 | Ordinary Telos | No compiler-owned unit, quantity, dimension, conversion, or prefix semantics |
| M-I2 | Static catalog | Intended standard dimensions, prefixes, units, and derived units are real `const` values |
| M-I3 | Exact core | Exact unit algebra never routes through `Float` |
| M-I4 | Nominal semantics | Equal dimensions do not collapse distinct semantic kinds |
| M-I5 | Structural algebra | Dimensions and anonymous unit expressions compose automatically |
| M-I6 | Explicit semantic algebra | Quantity products/quotients exist only through declared semantic relations |
| M-I7 | Affine separation | Affine points/units cannot enter multiplicative linear-unit algebra accidentally |
| M-I8 | Const agreement | Statically reduced and runtime-executed calls are semantically equivalent |
| M-I9 | Third-party extensibility | External packages can define kinds, units, and semantic laws without a registry |
| M-I10 | Source independence | Built dependencies are usable from artifacts without provider source |
| M-I11 | Suffix transparency | `10ms` is semantically equivalent to `ms(10)` |
| M-I12 | Exact typing | No accidental `Dynamic` appears in exact generic measure paths |
| M-I13 | Canonical toolchain support | `archon check/build/test/run/bench` owns package verification |
| M-I14 | Diagnostic precision | Invalid operations fail for the intended reason with stable diagnostics |
| M-I15 | Reproducible performance | Compile-time and runtime baselines exist and can be rerun |
| M-I16 | Static-value durability | Nested materialized unit/quantity graphs survive GC and retain exact runtime types |
| M-I17 | Artifact determinism | Cold/warm/source-free semantic results agree |
| M-I18 | Incremental correctness | Changes to consumed const bodies invalidate exactly where required |

Completion is not “the source parses.” Completion is the combination of all of the above.

---

# 4. Existing package architecture to preserve

The current package design has strong boundaries and should be preserved.

## 4.1 Four distinct semantic layers

`measure` should continue to distinguish:

1. **semantic kind** — nominal meaning such as `Length`, `Energy`, or `Torque`;
2. **structural dimension** — algebraic physical dimension;
3. **unit / coordinate mapping** — named representation and scale/offset;
4. **numeric representation** — exact `Rational` or approximate `Float`.

This distinction is fundamental.

For example:

```text
Energy.dimension == Torque.dimension
```

does **not** imply:

```text
Energy == Torque
```

Likewise:

```text
Frequency.dimension == Radioactivity.dimension
```

must not erase their semantic distinction.

## 4.2 Unit elimination remains the default

A call such as:

```telos
km(5)
```

should normalize into a quantity roughly equivalent to:

```text
Quantity<Length, Rational>
referenceMagnitude = 5000
```

The result should not retain `km` as its semantic storage representation.

Use `Measure<K>` when the selected unit must remain part of the value representation.

## 4.3 Structural and semantic algebra remain separate

Structural:

```telos
kg * m / (s ** 2)
```

produces a `UnitExpr`.

Semantic:

```telos
mass * acceleration
```

is legal only when a semantic relation such as:

```telos
impl ProductKind<Acceleration> for Mass {
    type Output = Force
    ...
}
```

exists.

There must never be a global inverse mapping:

```text
Dimension -> unique semantic kind
```

because the mapping is not unique.

## 4.4 Affine units remain outside multiplicative unit algebra

Absolute Celsius and Fahrenheit are affine coordinate systems, not multiplicative units.

They should remain represented by `AffineUnit<P>` and produce `Point<P, N>`.

The package must continue to reject:

```telos
degC * m
```

as a linear-unit algebra operation.

## 4.5 Nonlinear/contextual domains stay outside the linear core

Do not extend `LinearUnit` into a universal “anything called a unit” abstraction.

Examples that should use distinct domain abstractions:

- logarithmic units;
- contextual exchange rates;
- non-linear sensor calibration;
- domain-specific indexed scales.

The reusable language pattern is callable typed values, not one universal conversion graph.

---

# 5. Workstream M0 — Establish a real baseline

Before changing package semantics, run the current source against the completed compiler.

Use the canonical package toolchain:

```bash
archon check \
  --toolchain . \
  --manifest-path packages/measure/Archon.toml
```

Classify every failure as one of:

```text
PACKAGE_BUG
OUTDATED_PACKAGE_SYNTAX
LANGUAGE_IMPLEMENTATION_BUG
UNSPECIFIED_LANGUAGE_SEMANTIC
INTENTIONAL_UNSUPPORTED_FEATURE
```

Do not weaken the library to `Dynamic` to make a failing probe pass.

The existing package documentation already identifies high-risk compiler surfaces:

- associated-output construction in `Quantity.*` and `Quantity./`;
- `where N == Rational` / `where N == Float`;
- generic `ExactUnitFor<K>` / `FloatUnitFor<K>` evidence;
- `PointKind::Difference`;
- runtime generic reification across the custom-unit dependency boundary;
- static `data` materialization followed by ordinary runtime `call` dispatch.

Treat these as compiler conformance probes.

### M0 exit criteria

- `archon check` has been run using the actual package manifest.
- Every diagnostic is classified.
- Package bugs are separated from compiler incidents.
- No semantic design compromise has been made merely to accommodate an implementation defect.
- The verification record includes the exact compiler revision and commands.

---

# 6. Workstream M1 — Fix package correctness before static migration

The package should first become a correct ordinary runtime package.

A likely issue visible in the current source is `ApproximateUnit<K>`:

```telos
trait FloatUnitFor<K> {
    fromReferenceFloat(_ magnitude: Float) -> Float
}
```

while the `ApproximateUnit<K>` conformance is currently empty.

Unless requirement synthesis provides that method automatically, the package needs an implementation equivalent to:

```telos
impl<K> FloatUnitFor<K> for ApproximateUnit<K>
  where K |= QuantityKind
{
    fromReferenceFloat(_ magnitude: Float) -> Float {
        magnitude / self.scale
    }
}
```

Do not assume this is the only issue; let the completed compiler produce the definitive list.

### M1 requirements

- fix invalid or stale syntax;
- complete missing conformance requirements;
- preserve exact generic types;
- do not replace associated outputs with `Dynamic`;
- do not remove nominal semantic distinctions;
- do not weaken compile-fail boundaries;
- retain current architectural laws.

### M1 exit criteria

```text
archon check packages/measure = green
```

before any large `const` migration.

---

# 7. Workstream M2 — Replace the ad-hoc verification harness

The existing `scripts/verify.sh` is not sufficient for final certification.

It currently invokes the `telos` executable directly on directories/files. The package already has a proper `Archon.toml`, and the repository package model states that tests/examples/benchmarks are target overlays owned by Archon.

Use Archon as the canonical entry point.

## 7.1 Runtime tests

The package already declares:

```toml
[tests]
namespace = "measure_tests"
path = "tests/runtime/src"

[[test]]
name = "runtime"
entry = "measure_tests.main"
```

The canonical invocation should be:

```bash
archon test \
  --toolchain . \
  --manifest-path packages/measure/Archon.toml \
  --test runtime
```

Do not run `tests/runtime` as if it were an independent package.

## 7.2 Migrate to `testkit`

Replace the local:

```telos
class Test {
    @class
    expect(...)
}
```

harness with the repository-standard `testkit` model.

Add the appropriate dev dependency and define real named suites/cases.

Required outcomes:

- structured pass/fail output;
- test filtering;
- individual case identity;
- no reliance on stdout strings as the primary assertion mechanism;
- proper integration with `archon test`.

## 7.3 Compile-pass/fail harness

The existing pass/fail files are valuable, but the fail harness must stop treating “any non-zero exit” as success.

For each compile-fail case, record:

- expected diagnostic code;
- expected primary source range;
- optionally expected semantic entity or requirement;
- expected non-presence of unrelated diagnostics where practical.

Example:

```text
wrong-unit-observation.telos
expected:
    failure class: conformance/applicability
    required capability: ExactUnitFor<Length>
    supplied unit kind: Energy
```

An unrelated parser error must not satisfy the test.

## 7.4 Examples

Register examples in `Archon.toml`.

Convert the existing example files into a proper `[examples]` overlay and `[[example]]` targets so they can be run through:

```bash
archon run --example mechanics
archon run --example hvac
...
```

If the package does not intentionally need a production CLI, consider making it library-first and moving demonstration behavior out of `src/main.telos`.

## 7.5 Benchmarks

Register benchmarks through `[benches]` / `[[bench]]` targets so they are owned by:

```bash
archon bench
```

rather than being loose source files.

### M2 exit criteria

- package tests run through `archon test`;
- tests use `testkit`;
- compile-fail probes assert intended diagnostics;
- examples are registered targets;
- benchmarks are registered targets;
- the verification script becomes a thin wrapper around canonical Archon commands or is removed.

---

# 8. Workstream M3 — Static exact numeric spine

The first static migration should be the exact numeric and dimension foundations.

Do not begin with suffix syntax.

## 8.1 `Rational`

The exact rational layer should become a deliberate public static API.

Likely public `const` candidates:

```text
Rational.of
Rational.whole
Rational.decimal
Rational.powerOfTen
Rational.+
Rational.-
Rational.*
Rational./
Rational.**
Rational.reciprocal
Rational.compare
```

Internal helper methods may remain inferred within the package.

## 8.2 Resolve the `math.gcd` boundary

The current `measure` `Rational.of` calls `math.gcd`, while `universe.math` exposes `gcd` through a runtime module binding.

Static evaluation must not read runtime module bindings.

Fix this by exposing a proper static callable:

```text
@class const IntegerMath.gcd(...)
```

or a public `const fn gcd(...)` that delegates to it.

The important rule is:

> exact integer algorithms used by `measure` must be callable through canonical published static call identities, not runtime callable aliases.

## 8.3 Static algorithm coverage

`Rational` is an important evaluator workload because it exercises:

- arbitrary-precision integer arithmetic;
- `while`;
- mutable locals;
- assignment;
- branch selection;
- `%`;
- floor division;
- exact multiplication;
- recursion/power;
- static construction.

Add compiler-level static tests in addition to package-level runtime tests.

## 8.4 Static error paths

Normalize static-capable validation to `throw` rather than relying on `.raise()` instance calls.

For example:

```telos
if denominator == 0 {
    throw ArgumentError.new(
        "Rational denominator cannot be zero"
    )
}
```

This should produce the evaluator’s static-raise outcome without requiring ordinary runtime exception-object execution.

### M3 exit criteria

- static `Rational.of(...)` reduces;
- large exact integer cases reduce;
- invalid denominator produces the correct static failure;
- cold/warm evaluator results agree;
- static/runtime Rational results agree;
- cross-package use of public Rational static APIs succeeds where required.

---

# 9. Workstream M4 — Static dimensions

`Dimension` is a high-value evaluator workload.

The current representation uses recursive immutable `data`:

```telos
data DimensionTerms {
    Empty

    Cons(
        _ term: DimensionTerm,
        _ rest: DimensionTerms
    )
}
```

and recursive algorithms such as:

```text
apply
adjust
scaleExponents
findExponent
count
everyTermMatches
render
```

This should work directly through ordinary static evaluation.

Likely public `const` API:

```text
Dimension.one
Dimension.base
Dimension.*
Dimension./
Dimension.**
Dimension.equivalent
Dimension.exponent
```

Private helpers can remain inferred.

## 9.1 Make standard dimension roots static

Convert:

```telos
let lengthD = ...
let massD = ...
let timeD = ...
```

into:

```telos
const lengthD = ...
const massD = ...
const timeD = ...
```

and similarly for all standard base dimensions.

## 9.2 Canonical representation consideration

The current implementation treats term order as non-semantic. That is correct, but it permits equivalent dimensions to have different structural static representations.

Before 1.0, evaluate canonical ordering of dimension terms.

A canonical representation would improve:

- static-value interning;
- evaluator memoization;
- artifact size;
- equality implementation;
- incremental fingerprint stability.

This is a hardening improvement, not a prerequisite for semantic correctness.

## 9.3 Dimension-axis identity consideration

String axes such as:

```telos
Dimension.base("measure.si.length")
```

are collision-prone across independent packages.

For mature third-party extensibility, consider nominal axis identity backed by canonical static values or type identities.

Possible direction:

```telos
data LengthAxis()
data TimeAxis()

const lengthD = Dimension.base(LengthAxis)
const timeD = Dimension.base(TimeAxis)
```

The precise representation should be designed separately, but the requirement is:

> independently authored packages must not accidentally define the same base dimension merely by choosing the same string.

### M4 exit criteria

- recursive static `Dimension` algorithms reduce;
- `match` and recursion work in real package code;
- standard dimension roots are static;
- equivalence/cancellation tests pass;
- cold/warm/static-runtime agreement passes;
- representation hardening decisions are recorded.

---

# 10. Workstream M5 — Static unit-expression algebra

`UnitExpr` should become the bridge from numeric/dimension foundations to static units.

Likely public static API:

```text
UnitExpr.define
UnitExpr.*
UnitExpr./
UnitExpr.**
UnitExpr.scaled
UnitExpr.equivalent
```

This layer exercises:

- generic trait-bound calls through `UnitLike`;
- nested static data construction;
- `Dimension` operations;
- `Rational` operations;
- static string construction.

## 10.1 Static strings are part of the requirement

`measure` constructs symbols such as:

```text
km
kg·m
m/s
m^2
Δ°C/min
```

Do not treat this as cosmetic.

A full static catalog requires deterministic static interpolation/concatenation.

Test Unicode preservation for:

```text
µ
Ω
Δ
°
²
³
·
```

through:

```text
static evaluation
→ artifact serialization
→ source-free import
→ runtime materialization
```

Static interpolation must use language-defined deterministic rendering, not arbitrary user `toString`.

### M5 exit criteria

- `UnitExpr` algebra executes statically;
- generic `UnitLike` evidence resolves exactly;
- unit symbols are constructed statically and deterministically;
- Unicode symbol values survive artifact boundaries exactly.

---

# 11. Workstream M6 — Static `Prefix`, `LinearUnit`, `AffineUnit`, `ApproximateUnit`

This is the package’s public static-construction spine.

## 11.1 `Prefix`

Public static API should include:

```text
Prefix.define
Prefix.call
```

This enables:

```telos
const km = kilo(m)
```

through a static instance method on a static `data` receiver.

## 11.2 `LinearUnit<K>`

Likely public static API:

```text
LinearUnit.base
LinearUnit.define
LinearUnit.scaled

LinearUnit.call
LinearUnit.exact

LinearUnit.*
LinearUnit./
LinearUnit.**
```

The standard catalog and third-party extensions both depend on these.

A representative static call graph:

```text
LinearUnit<Force>.define(...)
    ↓
Force.dimension
    ↓
Dimension algebra
    ↓
expression.dimension.equivalent(...)
    ↓
UnitExpr.define(...)
    ↓
LinearUnit(...)
```

This should remain ordinary Telos.

## 11.3 `AffineUnit<P>`

Likely public static API:

```text
AffineUnit.define
AffineUnit.call
AffineUnit.exact
```

This should allow static absolute temperature points and other affine coordinate systems.

## 11.4 `ApproximateUnit<K>`

Decide the static Float surface needed for approximate units.

Likely requirements include:

- Float comparison;
- `isFinite`;
- multiplication/division;
- exact compile-time/runtime IEEE agreement for admitted operations.

Do not make approximate units static unless all required primitive operations satisfy the const-agreement contract.

### M6 exit criteria

Representative declarations reduce statically:

```telos
const km = kilo(m)
const N = LinearUnit<Force>.define(...)
const degC = AffineUnit<Temperature>.define(...)
```

and the resulting values materialize with exact runtime types and behavior.

---

# 12. Workstream M7 — Convert the standard catalog to `const`

After the construction spine is verified, migrate the standard catalog systematically.

## 12.1 Base dimensions

Convert all standard dimension roots to `const`.

## 12.2 SI base/reference units

Examples:

```text
m
kg
s
A
deltaK
mol
cd
```

## 12.3 Prefixed units

Examples:

```text
mm
cm
km
um
nm
mg
ug
ms
us
ns
```

## 12.4 Time units

Examples:

```text
min
h
d
```

## 12.5 Geometry

Examples:

```text
m2
cm2
km2
m3
cm3
L
mL
```

## 12.6 Mechanics

Examples:

```text
mps
kmph
mps2
N
kN
Pa
kPa
MPa
J
kJ
MJ
Nm
W
kW
MW
Hz
kHz
MHz
```

## 12.7 Electromagnetism

Examples:

```text
C
V
ohm
S
F
Wb
tesla
H
mA
uA
mV
kV
kohm
Mohm
uF
```

## 12.8 Temperature

Examples:

```text
K
degC
degF
deltaC
deltaF
deltaKps
deltaCPerMin
```

## 12.9 Information

Examples:

```text
bit
B
kB
MB
GB
TB
kibi
mebi
gibi
tebi
KiB
MiB
GiB
TiB
bps
kbps
Mbps
Gbps
```

## 12.10 Other catalogs

Migrate appropriate exact/approximate values in:

- accepted non-SI units;
- photometry;
- nuclear/radiological units;
- chemistry;
- angle/solid angle.

### M7 exit criteria

- every intended catalog constant is genuinely static;
- static catalog values load from artifacts without source;
- runtime uses do not rerun catalog construction;
- exact runtime type identities are preserved;
- static values remain usable through ordinary runtime methods.

---

# 13. Workstream M8 — Static quantities and semantic algebra

The strongest evaluator workload is quantity arithmetic through semantic relations.

Target examples:

```telos
const mixed =
    km(5) + m(300)

const distance =
    mps(100) * h(4)

const force =
    kg(1500) * mps2(2)
```

The `force` case should exercise:

```text
Quantity<Mass,Rational>
Quantity<Acceleration,Rational>
    ↓
ProductKind<Acceleration> for Mass
    ↓
associated Output = Force
    ↓
productKind(...)
    ↓
dimension-law validation
    ↓
QuantityScalar.multiplyScalar(...)
    ↓
Quantity<Force,Rational>
```

This is a critical acceptance case for:

- generic specialization;
- associated-type projection;
- conformance selection;
- static trait method dispatch;
- exact output typing;
- static data construction.

Likely static quantity API includes pure operations:

```text
+
-
unary -
scaled
divided
ratio
compare
*
/
in
```

`inApprox` and Float paths should be included when the relevant Float static surface is verified.

### M8 exit criteria

- associated outputs reduce exactly;
- no `Dynamic` enters result types or runtime metadata;
- semantic law checks execute statically;
- static/runtime quantity results agree;
- compile-fail semantic distinctions remain intact.

---

# 14. Workstream M9 — Static affine points

Target examples:

```telos
const freezingC = degC(0)
const freezingF = degF(32)

const difference =
    degC(20) - degC(10)
```

The difference should resolve through:

```text
PointKind::Difference
```

to:

```text
Quantity<TemperatureDifference, Rational>
```

This provides a second independent associated-type workload.

Required coverage:

- point subtraction;
- translation with a difference quantity;
- inverse translation;
- exact affine observation;
- approximate affine observation when enabled.

### M9 exit criteria

- `PointKind::Difference` resolves statically;
- exact output type is retained;
- affine and linear semantics remain separated;
- static/runtime agreement passes.

---

# 15. Workstream M10 — Const trait requirements and public extension contracts

TDR-0100’s current model may allow concrete static calls to selected trait implementations, but a mature third-party ecosystem benefits from trait-level static contracts.

Consider supporting:

```telos
trait QuantityKind {
    const name -> String
    const dimension -> Dimension
}
```

and:

```telos
trait ProductKind<Rhs> {
    type Output
    const productKind(_ rhs: Rhs) -> Self::Output
}
```

where this matches the eventual language design.

The purpose is not syntax convenience. It is package contract clarity:

> a conformance implementing a const trait requirement is guaranteed to publish static-call capability suitable for dependent packages.

This is especially valuable for custom-unit packages.

## 15.1 Stronger associated-type constraints

If supported by completed associated-type syntax, move repeated invariants into the trait declarations themselves.

Conceptually:

```telos
trait ProductKind<Rhs>
where Rhs |= QuantityKind
{
    type Output: QuantityKind
    ...
}
```

and:

```telos
trait PointKind {
    type Difference: QuantityKind
    ...
}
```

This reduces invalid representable states and repeated constraints at call sites.

### M10 exit criteria

- the language decision on const trait requirements is explicit;
- `measure` public extension traits expose the intended static guarantees;
- associated-output constraints are declared as close to their definitions as possible.

---

# 16. Workstream M11 — Cross-package static extensions

The existing custom-unit fixtures should become true static extension tests.

Provider:

```telos
const gridD =
    Dimension.base(...)

const tile =
    LinearUnit<GridLength>.base(
        GridLength(),
        "tile"
    )

const chunk =
    tile.scaled(
        by: Rational.whole(32),
        symbol: "chunk"
    )

const tileps =
    LinearUnit<GridVelocity>.define(
        GridVelocity(),
        "tile/s",
        tile / s
    )
```

Consumer:

```telos
const area:
    Quantity<GridArea, Rational> =
    chunk(3) * chunk(2)

const moved:
    Quantity<GridLength, Rational> =
    tileps(10) * s(2)
```

This is a three-package acceptance chain:

```text
measure
   ↓
custom-units
   ↓
custom-units-consumer
```

### M11 exit criteria

- generic type identity survives package boundaries;
- conformance identities survive;
- associated outputs survive;
- imported static values retain exact runtime types;
- consumer static evaluation can execute published provider `const` bodies.

---

# 17. Workstream M12 — Source-free artifact certification

This is mandatory for full completion.

## 17.1 Provider-source removal

Test procedure:

1. build `measure`;
2. build `custom-units`;
3. persist package artifacts;
4. deny/remove provider source;
5. build and run the consumer;
6. verify exact types and results.

This validates:

- static body publication;
- static value serialization;
- generic metadata;
- conformance metadata;
- runtime materialization;
- artifact-only package consumption.

## 17.2 Stronger consumer-compile test

The stronger scenario is:

```text
provider sources unavailable
consumer source still available
consumer contains a new const computation
```

For example:

```telos
from custom_units.grid import chunk

const width = chunk(10)
```

The compiler must execute dependency static code using artifact-published bodies and values, with no source fallback.

### M12 exit criteria

- source-free runtime works;
- source-free downstream compilation works;
- no hidden source dependency exists in static evaluation;
- exact semantic identities match source-backed builds.

---

# 18. Workstream M13 — Binding-backed numeric suffix literals

This is the main new general-purpose language surface required for the intended `measure` ergonomics.

The semantic rule should be minimal:

```text
<numeric-literal><identifier>

≡

<identifier>(<numeric-literal>)
```

Examples:

```telos
10ms
5km
64MiB
21degC
```

mean:

```telos
ms(10)
km(5)
MiB(64)
degC(21)
```

No unit-specific compiler logic is permitted.

## 18.1 Name resolution

Suffix identifiers use ordinary lexical/module resolution.

Therefore aliases work:

```telos
from measure.standard.si.base import ms as millis

10millis
```

Shadowing works:

```telos
let ms = someOtherCallable
10ms
```

Ambiguity behaves exactly like ambiguity for the same ordinary identifier.

No global suffix registry exists.

## 18.2 Ordinary call checking

After resolution, suffix application uses ordinary callable checking.

If `foo` is not callable with the numeric literal:

```telos
10foo
```

fails for the same semantic reason as:

```telos
foo(10)
```

The diagnostic should retain the suffix source span.

## 18.3 Runtime and static behavior

Suffix syntax is not inherently static.

```telos
let x = 10ms
```

is an ordinary runtime call.

```telos
const x = 10ms
```

demands static reduction through the normal const-call path.

There must be no suffix-specific evaluator.

## 18.4 Parsing and precedence

Recommended:

```telos
10ms      // suffix application
10 ms     // not suffix application
```

Suffix application should bind tightly to the numeric literal.

Specify and test:

```text
integer literals
underscored literals
radix literals
decimal literals
exponent literals
Unicode identifier suffixes
unary minus
whitespace
```

Recommended unary-minus interpretation:

```telos
-10ms
```

as:

```telos
-(ms(10))
```

unless a separate grammar decision explicitly chooses otherwise.

## 18.5 Preserve native algebraic suffix semantics

The existing `i/j/k` contextual algebraic literal mechanism is distinct.

Keep:

```text
2i
```

on the contextual algebraic path.

Do not reinterpret it as ordinary binding-backed `i(2)`.

### M13 exit criteria

- generic non-measure suffix tests pass;
- `10ms` and `ms(10)` select the same callable;
- aliases/shadowing work;
- diagnostics are source-accurate;
- runtime and static forms share the same semantic call representation;
- `i/j/k` behavior remains unchanged.

---

# 19. Numeric suffix input policy

The initial implementation must explicitly decide what happens for:

```telos
1.5ms
```

The current `LinearUnit` API intentionally has:

```telos
call(_ magnitude: Int)
exact(_ magnitude: Rational)
approx(_ magnitude: Float)
```

because Telos does not overload solely by parameter type.

Two acceptable stages exist.

## Stage 1 — exact integer suffixes

Allow suffix syntax generally, but rely on ordinary call applicability.

Then:

```text
10ms   valid
1.5ms  type error for LinearUnit.call(Int)
```

This is semantically clean and sufficient for an initial release.

## Stage 2 — generic magnitude capability

For complete numeric ergonomics, introduce a library-level magnitude capability rather than compiler special-casing.

Conceptually:

```telos
trait UnitMagnitude<K> {
    type Scalar

    applyTo(
        _ unit: LinearUnit<K>
    ) -> Quantity<K, Self::Scalar>
}
```

with conformances such as:

```text
Int   → Rational quantity
Float → Float quantity
```

Then `LinearUnit.call<M>` can delegate through that capability.

The invariant remains:

```text
1.5ms ≡ ms(1.5)
```

The suffix syntax itself performs no conversion.

---

# 20. Workstream M14 — Static evaluator conformance corpus

`measure` should become a permanent compiler acceptance corpus.

Map language features to package workloads.

| Static feature | `measure` workload |
|---|---|
| Primitive static `data` | `Rational` constants |
| Nested static `data` | `LinearUnit → UnitExpr → Dimension/Rational/String` |
| Recursive sum data | `DimensionTerms` |
| `match` | Dimension algorithms |
| `while` | Rational algorithms |
| Mutable locals | Rational normalization/power |
| Recursive const calls | Dimension helpers |
| Class-side const | `Rational.of`, `LinearUnit.define` |
| Instance const on data | `Prefix.call`, `UnitExpr.*` |
| Generic const method | `LinearUnit<K>`, `UnitExpr.*<U>` |
| Trait-bound dispatch | `UnitLike`, `QuantityScalar` |
| Associated output | `ProductKind::Output` |
| Point associated output | `PointKind::Difference` |
| Static raise | invalid scale/dimension/Rational |
| String construction | unit symbols |
| Big integers | Rational large numerator/denominator |
| Cross-module static calls | standard catalog |
| Cross-package static calls | custom-unit provider/consumer |
| Runtime materialization | static `LinearUnit`, `Quantity`, `Point` |
| Const agreement | static/runtime pair tests |
| Incremental invalidation | edits to public const bodies |
| Deterministic budget | large Rational/Dimension probes |

Do not rely solely on black-box package tests.

Add compiler-level tests that inspect:

- `StaticEvalOutcome`;
- exact `StaticValueData`;
- exact result `TypeId`;
- exact selected conformance;
- exact associated output;
- materialization metadata;
- static call-chain diagnostics.

---

# 21. Static/runtime agreement tests

For each important operation, compute the same operation in static and runtime contexts.

Representative cases:

```text
Rational normalization
Dimension multiplication/division
unit composition
prefix application
quantity addition
semantic product
semantic quotient
affine conversion
point subtraction
structural refinement
```

Example shape:

```telos
const staticValue =
    km(5) + m(300)

fn makeRuntimeValue() {
    km(5) + m(300)
}
```

Observe both in the same unit and assert identical results.

This directly validates `SE-CONST-AGREEMENT`.

---

# 22. Invalid static tests

Static evaluation should be tested for failure semantics, not only success.

## Invalid Rational

```telos
const invalid =
    Rational.of(
        1,
        over: 0
    )
```

Expected: static raise with the intended diagnostic.

## Invalid semantic unit declaration

```telos
const invalid =
    LinearUnit<Length>.define(
        Length(),
        "bad",
        s.expression
    )
```

Expected: compile-time unit-definition failure.

## Invalid approximate scale

When the required Float const operations exist:

```telos
const invalid =
    ApproximateUnit<Angle>.define(
        Angle(),
        "bad",
        scale: ...
    )
```

Expected: static validation failure.

---

# 23. Budget determinism tests

Use `measure` to test deterministic static-evaluation budgeting.

Good workloads:

- large `Rational.powerOfTen`;
- expensive exact Rational normalization;
- large recursive Dimension construction.

Run with a deliberately small test budget and assert:

```text
cold evaluation      -> BudgetExceeded
warm evaluation      -> BudgetExceeded
memoized evaluation  -> BudgetExceeded
```

with equivalent report semantics.

Do not make normal package compilation intentionally expensive; use targeted evaluator tests with controlled budgets.

---

# 24. Incremental invalidation tests

`measure` is ideal for validating TDR-0100 dependency fingerprints.

Example:

```telos
const x = kilo(m)
```

Change the body of `Prefix.call`.

Expected:

- dependent static results that consume it invalidate.

Now change a runtime-only method not used in the static call graph.

Expected:

- unrelated downstream static results should remain reusable where the incremental model supports that precision.

Also test:

- unit constant value change;
- Dimension helper change;
- Rational helper change;
- unrelated documentation/source presentation change.

Record exact expected invalidation scope.

---

# 25. Cold/warm/source-free parity

For `measure` and its cross-package fixtures, compare:

```text
cold source build
warm incremental build
artifact-backed build
source-free dependency build
```

Required parity:

- public API identity;
- static constants;
- static body identity/fingerprint;
- exact types;
- associated outputs;
- conformance identities;
- runtime type metadata;
- observable runtime behavior.

Byte-for-byte artifact parity may be required where the artifact specification already promises determinism; otherwise compare the canonical semantic sections that are normatively stable.

---

# 26. Runtime materialization and GC tests

Use real nested measure values, not only minimal synthetic data.

Representative graph:

```text
LinearUnit<Force>
  └─ UnitExpr
      ├─ Dimension
      │   └─ recursive DimensionTerms
      ├─ Rational
      └─ String
```

Test:

1. materialize the static unit;
2. run GC;
3. invoke ordinary runtime methods;
4. inspect nested properties;
5. verify exact runtime type identity.

Example operations:

```telos
N(10)
N.expression.dimension
```

Also test static `Quantity` and `Point` values through GC.

---

# 27. Negative semantic conformance suite

Retain and expand compile-fail boundaries.

These must remain compile errors even when structural dimensions agree:

```text
Energy + Torque
AbsorbedDose + EquivalentDose
Frequency + Radioactivity
Length observed through an Energy unit
Point + Point
AffineUnit * LinearUnit
unsupported semantic product
```

A compiler optimization/static evaluator must never treat structural dimensional equivalence as nominal type equivalence.

---

# 28. Prefix/power semantic regression

Preserve and test the important distinction:

```telos
centi(m) ** 2
```

has scale:

```text
10^-4 m²
```

while applying `centi` to an already-area unit would mean a single `10^-2` scale relative to that area unit.

Prefixing is local and context-free; it does not inspect a dimension and exponentiate itself automatically.

Add a dedicated executable regression.

---

# 29. Catalog audit

Before release, maintain a catalog audit containing at least:

```text
semantic kind
structural dimension
unit symbol
exact or approximate scale
affine offset when applicable
source module
exact/approximate classification
```

Add explicit invariants for known same-dimension/different-kind cases:

```text
J and Nm
Gy and Sv
Hz and Bq
```

They should be structurally equivalent where appropriate but remain statically distinct semantic types.

---

# 30. Universe `Rational` consolidation

The repository now also contains `universe.numbers.Rational`.

Long term, avoid maintaining two competing exact rational numeric types.

Preferred eventual architecture:

```text
Universe
  └─ Rational

measure
  ├─ Dimension
  ├─ UnitExpr
  ├─ LinearUnit
  └─ Quantity<K, Rational>
```

Do not perform this consolidation before the current package is green. First use the current package to expose compiler problems; then migrate with a clear compatibility plan.

Possible compatibility strategies:

- switch before the first stable `measure` release;
- re-export Universe `Rational`;
- temporarily retain a deprecated facade.

---

# 31. API ergonomics hardening

After correctness and static certification, improve developer ergonomics.

Consider:

- curated top-level exports;
- clearer separation of exact vs approximate API;
- stronger trait-associated constraints;
- explicit documentation of which extension traits form the public static contract;
- generic numeric suffix magnitude support;
- nominal dimension-axis identity;
- canonical dimension representation.

These are hardening tasks, not substitutes for correctness.

---

# 32. Canonical examples for final documentation

The final package should have executable examples such as:

## Mechanics

```telos
from measure.standard.si.base import h, km
from measure.standard.si.mechanics import kmph

let distance = 90kmph * 2h
System.print(distance.in(km))
```

## Exact compile-time constants

```telos
from measure.standard.si.base import ms

const pollingInterval = 250ms
```

## Information

```telos
from measure.standard.information import MiB

const payload = 64MiB
```

## Affine temperature

```telos
from measure.standard.si.temperature import degC

let room = 21degC
```

All documentation examples must compile and run as registered example targets.

---

# 33. Benchmark plan

A complete benchmark program must cover both runtime and compile time.

## 33.1 Runtime benchmarks

Retain:

- Rational arithmetic loop;
- Dimension loop;
- Quantity hot loop.

Add controls:

```text
raw Int loop
raw Rational loop
Quantity<Rational> loop
```

This allows attribution of abstraction overhead.

## 33.2 Static-evaluation benchmarks

Add:

### Cold standard catalog build

Measure first-time compilation of the static catalog.

### Warm catalog build

Measure reuse with no source changes.

### Local unit edit

Change one catalog constant and measure invalidation scope.

### Public const-body edit

Change a consumed method such as `Prefix.call`.

Measure downstream recomputation.

### Large Rational static workload

Characterize arbitrary-precision evaluator cost.

### Large Dimension static workload

Characterize recursive/persistent structural computation.

## 33.3 Record

At minimum:

```text
wall-clock build time
peak compiler memory
artifact size
static value count
static body section size
number of evaluated static calls
memoization hit/miss counts where available
runtime benchmark output verification
```

Do not establish performance gates before collecting a reproducible baseline.

---

# 34. CI / verification lanes

Recommended lanes:

## Lane A — package check

```text
archon check measure
```

## Lane B — runtime tests

```text
archon test measure
```

## Lane C — compile diagnostics

Compile-pass and compile-fail corpus with exact diagnostic expectations.

## Lane D — examples

Build/run all example targets.

## Lane E — cross-package extension

Build/run custom-units and consumer.

## Lane F — static evaluator integration

Compiler-level `measure` static cases.

## Lane G — source-free artifacts

Build providers, remove sources, rebuild/run consumer.

## Lane H — incremental

Targeted dependency invalidation scenarios.

## Lane I — GC/materialization

Native/runtime tests using real nested measure values.

## Lane J — benchmark smoke

Verify benchmark workloads still execute correctly; do not enforce machine-specific timing thresholds in ordinary CI.

---

# 35. Recommended implementation sequence

| Phase | Primary work | Exit condition |
|---|---|---|
| M0 | Baseline compiler run | Every current failure classified |
| M1 | Package correctness | `archon check` green |
| M2 | Canonical test/tooling harness | `archon test`, examples, benches, diagnostic probes canonicalized |
| M3 | Static `Rational` | Exact static arithmetic + static errors pass |
| M4 | Static `Dimension` | Recursive structural static evaluation passes |
| M5 | Static `UnitExpr` | Generic structural unit algebra passes |
| M6 | Static unit constructors | `Prefix`, `LinearUnit`, `AffineUnit`, approximate path as supported |
| M7 | Static standard catalog | Intended unit catalog migrated to `const` |
| M8 | Static `Quantity` algebra | Associated outputs + trait evidence reduce exactly |
| M9 | Static affine points | `PointKind::Difference` path verified |
| M10 | Public const extension contracts | Third-party static conformance contract settled |
| M11 | Cross-package static fixtures | Provider/consumer static computations pass |
| M12 | Source-free certification | Dependency source not required |
| M13 | Binding-backed suffix literals | `10ms ≡ ms(10)` |
| M14 | Static suffix integration | `const timeout = 10ms` and cross-package suffix cases pass |
| M15 | Incremental/artifact/GC hardening | parity + invalidation + reachability pass |
| M16 | API consolidation | axis identity, Rational consolidation, constraint cleanup decided |
| M17 | Benchmark baseline | reproducible compile/runtime measurements recorded |
| M18 | Release certification | all gates green; status docs converted from “skeleton” to verification record |

---

# 36. Acceptance test matrix

The package should not be declared complete until all rows are green.

| Area | Required gate |
|---|---|
| Package syntax/types | `archon check` clean |
| Package build | `archon build` clean |
| Runtime tests | all testkit suites pass |
| Compile-pass | every positive probe compiles |
| Compile-fail | every negative probe emits intended diagnostic |
| Examples | all examples compile and run |
| Benchmarks | all benchmark targets execute correctly |
| Rational | exact + large-Int cases pass |
| Dimension | cancellation, powers, equivalence, persistence pass |
| Unit algebra | scale/dimension/prefix/power rules pass |
| Quantity | exact nominal semantic algebra passes |
| DimQuantity | structural refinement and observation pass |
| Point | affine difference/translation pass |
| Approximate | Float unit behavior passes where supported |
| Catalog | intended constants are static |
| Static values | exact nested `StaticValueData` forms verified |
| Static calls | Telos user bodies execute |
| Generics | generic static methods execute |
| Trait evidence | exact selected conformance executes |
| Associated types | semantic output and point difference resolve exactly |
| Strings | static symbol construction and Unicode survive |
| Static errors | invalid declarations fail statically |
| Materialization | static values execute normally at runtime |
| Specialized runtime type | exact generic runtime type retained |
| GC | nested static graphs survive collection |
| Cross-package | third-party units work |
| Source-free | downstream builds/runs without provider source |
| Incremental | consumed body/value invalidation is correct |
| Cold/warm | semantic results agree |
| Artifact | stable sections are deterministic |
| Suffix | `10ms == ms(10)` semantically |
| Alias suffix | import alias works |
| Shadowing | lexical binding rules win |
| Algebraic suffixes | `i/j/k` semantics remain separate |
| Const agreement | representative static/runtime pairs agree |
| Dynamic leakage | none in exact paths |
| Performance | reproducible baseline exists |

---

# 37. Risk register

## R1 — Package bugs are mistaken for compiler bugs

**Mitigation:** M0 classification before redesign.

## R2 — Compiler failures cause the package to weaken to `Dynamic`

**Mitigation:** Treat current high-risk generic/associated-type probes as compiler incidents unless the language specification says otherwise.

## R3 — Public `const` is applied indiscriminately

**Mitigation:** define a deliberate public static API surface; remember public const bodies affect downstream artifact contracts and fingerprints.

## R4 — Static catalog depends on runtime module bindings

**Mitigation:** audit every transitive static call; replace callable aliases such as runtime-bound `math.gcd` with canonical published const callables.

## R5 — Static errors call runtime-only exception behavior

**Mitigation:** normalize static-capable validation to `throw`.

## R6 — Suffix syntax becomes a hidden unit registry

**Mitigation:** require ordinary lexical resolution and ordinary call checking; no measure-specific lookup.

## R7 — Suffix syntax is implemented with a second evaluator

**Mitigation:** lower checked suffix application to the same canonical call product used by explicit calls.

## R8 — `i/j/k` contextual literals regress

**Mitigation:** preserve the algebraic literal path and reserve those forms explicitly.

## R9 — Dimension-string collisions across third-party packages

**Mitigation:** plan nominal axis identity before a stable ecosystem release.

## R10 — Equivalent dimensions have unstable structural identity

**Mitigation:** consider canonical term ordering.

## R11 — Duplicate Rational types fragment the ecosystem

**Mitigation:** consolidate onto Universe Rational after compiler/package correctness is proven.

## R12 — Source-backed tests hide artifact defects

**Mitigation:** mandatory source-free provider and downstream-compile tests.

## R13 — Runtime-only tests hide static evaluator errors

**Mitigation:** inspect evaluator outcomes and exact static value/type products in compiler-level tests.

## R14 — Warm-build caches hide budget nondeterminism

**Mitigation:** explicit cold/warm/memoized low-budget evaluator tests.

## R15 — Benchmark results are not attributable

**Mitigation:** include raw numeric controls and separate compile-time from runtime measurements.

---

# 38. Files and documentation that should be updated

At completion, update or retire:

```text
packages/measure/SKELETON-STATUS.md
packages/measure/VERIFICATION.md
packages/measure/IMPLEMENTATION-GATES.md
packages/measure/docs/current-telos-boundaries.md
packages/measure/docs/testing.md
packages/measure/docs/extending-measure.md
packages/measure/README.md
packages/measure/Archon.toml
packages/measure/scripts/verify.sh
```

Recommended final roles:

## `README.md`

User-facing package overview and examples.

## `docs/architecture.md`

Stable architectural laws.

## `docs/extending-measure.md`

Third-party extension model, including static contracts.

## `docs/testing.md`

Canonical test/benchmark commands and test-layer explanation.

## `VERIFICATION.md`

Convert from “not verified” status into an evidence record containing:

- compiler revision;
- commands;
- passed gates;
- source-free results;
- static-evaluator coverage;
- benchmark baseline references;
- explicitly deferred non-goals.

## `SKELETON-STATUS.md`

Remove or archive once the package is no longer a skeleton.

---

# 39. Final implementer instructions

Implementers should follow these rules throughout the work:

1. **Do not add compiler-owned unit semantics.**
2. **Do not introduce a unit registry or suffix registry.**
3. **Do not add measure-specific static intrinsics.**
4. **Do not add measure-specific VM instructions.**
5. **Do not reintroduce old static-data/type-store machinery.**
6. **Do not weaken exact generic APIs to `Dynamic` to bypass compiler bugs.**
7. **Do not infer semantic meaning from dimensions.**
8. **Do not make affine units participate in multiplicative linear algebra.**
9. **Do not make suffix syntax perform hidden numeric conversion.**
10. **Do not execute dependency source at compile time when artifact-published static IR should suffice.**
11. **Do not count arbitrary compile failure as a passing negative test.**
12. **Do not claim static support until runtime materialization and source-free consumption are also verified.**
13. **Do not claim performance improvement without reproducible measurement.**
14. **Use `measure` to expose generic/static compiler defects rather than coding around them.**
15. **Preserve static/runtime semantic agreement as a hard invariant.**

---

# 40. Final architectural target

The desired final structure is:

```text
                         TELOS LANGUAGE
                              │
             ┌────────────────┼────────────────┐
             │                │                │
         static data       const calls      suffix syntax
             │                │           10ms → ms(10)
             │                │                │
             └────────────────┼────────────────┘
                              │
                              ▼
                           measure
                              │
             ┌────────────────┼──────────────────┐
             │                │                  │
          Rational         Dimension        semantic kinds
             │                │                  │
             └────────┐       │       ┌──────────┘
                      ▼       ▼       ▼
                         UnitExpr
                            │
                  ┌─────────┴──────────┐
                  ▼                    ▼
             LinearUnit            AffineUnit
                  │                    │
                  ▼                    ▼
              Quantity                Point
```

Compiler knowledge of domain concepts should remain:

```text
SI units                = none
dimensions              = none
quantities              = none
unit conversion          = none
prefix semantics         = none
temperature semantics    = none
information-unit rules   = none
```

The compiler should provide only general language machinery.

---

# 41. Final release criterion

`measure` should be considered fully complete only when a clean repository can demonstrate all of the following in one verified story:

```telos
from measure.standard.si.base import kg
from measure.standard.si.mechanics import mps2, N

const gravity = 10mps2
const mass = 1500kg
const weight = mass * gravity

let displayed = weight.in(N)
System.print(displayed)
```

and the implementation can prove that:

1. `kg`, `mps2`, and `N` are ordinary static `data` values;
2. their construction executed through ordinary published Telos `const` callables;
3. `10mps2` and `1500kg` are ordinary binding-backed suffix calls;
4. semantic quantity multiplication selected the correct `ProductKind`;
5. the associated output was exactly `Force`;
6. the static result was `Quantity<Force, Rational>`;
7. no `Dynamic` was introduced;
8. the value materialized with its exact runtime generic type;
9. runtime behavior agrees with static evaluation;
10. the same program builds with dependency sources unavailable;
11. cold and warm builds agree;
12. the static value survives GC;
13. the same public extension model works for a third-party unit package.

When those conditions hold, `measure` is no longer merely a units package.

It is evidence that Telos’s static evaluation, type system, package model, and artifact architecture work together as one coherent language system.
