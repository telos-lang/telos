# F04-R — Cross-Package Import and Evidence Regression Matrix

**Status:** READY_FOR_IMPLEMENTATION  
**Program:** Static callable execution completion  
**Repository:** `telos-lang/telos`  
**Baseline revision:** `79b001c692a30daf10a5e39175ca5491be382306`  
**Primary test owner:** `telos-core/tests/core/modules`  
**Supporting owner:** `telos-semantic` artifact/import verification  
**Depends on:** existing `.telosc` package artifact infrastructure, stable semantic identity, source-free package loading  
**Coordinates with:** F02, F03, F05, later A01/A02  
**Purpose:** regression/certification infrastructure, not a generic production-fix work package

---

# 1. Objective

Build a reusable, explicit regression matrix that proves canonical semantic authority survives package boundaries.

F04-R is specifically concerned with:

```text
static values
value generic arguments
canonical declarations/callables
generic specialization
conformance evidence
trait dispatch
associated outputs
conditional selected-call authority
import aliases/re-exports
artifact relocation
source denial
dependency topology
cold/warm parity
```

The matrix must assert semantic identity and evidence, not only runtime output.

The work is complete when a package-chain regression can answer:

```text
what provider semantic entity did the consumer actually bind?
what exact callable did it select?
what exact generic arguments/evidence crossed the boundary?
what associated type/result did the consumer reconstruct?
was provider source unavailable?
did artifact loading preserve canonical authority?
did dependency order or diamond topology change the answer?
```

without relying on string matching or process-local IDs.

---

# 2. Why F04-R is required

## 2.1 Existing package-chain tests prove useful behavior but not enough semantic authority

`telos-core/tests/core/modules/package_chain.rs` already contains strong infrastructure and regressions, including:

```text
imported_static_data_survives_source_free_package_chain
value_type_argument_survives_source_free_package_chain
diamond_of_package_artifacts_runs_from_artifacts_in_any_dependency_order
```

These tests build package artifacts, remove source, load artifacts, and execute.

That is valuable, but many assertions terminate at:

```text
runtime output equals expected bytes
```

A correct output can still hide incorrect semantic reconstruction.

## 2.2 The existing imported-static-binding incident remains open in repository documentation

The recorded failure is:

```text
CanonicalImage(
  IncompletePublication(
    "validation error: referential integrity error:
     module static binding references an absent callable analysis"
  )
)
```

The incident describes a provider-owned `source_body` being retained in a consumer binding index while consumer publication looks for that body in consumer-local `callable_analyses`.

F04-R must not solve this by weakening referential integrity.

The matrix should make the ownership invariant observable and keep this row red until the proper module/artifact owner lands the fix.

## 2.3 Canonical identity and lexical identity are deliberately different

An imported name can have:

```text
consumer-local binding/alias identity
provider canonical declaration/callable identity
```

Both are valid and both matter.

A test that only proves the consumer sees the spelling `foo` cannot prove it retained the provider semantic owner.

## 2.4 Process-local IDs are not portable proof

Fresh artifact loads can relocate:

```text
TypeId
CallableId
DeclarationId
ImplId
value arena IDs
```

depending on subsystem guarantees.

Cross-build comparisons therefore require stable/portable identity.

## 2.5 Static callable work will depend on the same package graph

A01/A02 will later add:

```text
STATIC_BODIES
ReachableHelper
execution identities
static-use records
```

They should extend one package/evidence fixture architecture, not build a second one.

---

# 3. Architectural laws

## F04-A — Stable semantic identity is the oracle

Cross-package comparisons use stable semantic references or canonical portable digests.

Preferred identities include:

```text
StableProjectRef
StableModuleRef
StableDeclarationRef
StableCallableRef
stable implementation/conformance references
portable type/value identity
```

Do not compare raw in-memory IDs across independent compilation/import sessions unless the API explicitly defines them as stable in that context.

## F04-B — Lexical alias and canonical owner are both retained

For:

```telos
from provider.module import original as local
```

the test must be able to assert:

```text
source binding = consumer-local alias
canonical semantic target = provider-owned entity
```

Neither identity may overwrite the other.

## F04-C — Source denial is real

A source-free test must make provider source unavailable.

It is not sufficient to leave source in place and merely exercise an API that usually does not read it.

## F04-D — Runtime output is supplementary

Output proves end-to-end behavior.

It does not prove:

```text
stable owner
selected callable
conformance evidence
associated output
artifact relocation
```

Those require direct semantic assertions.

## F04-E — Dependency topology must not determine semantic meaning

Equivalent dependency graphs must produce the same canonical authority regardless of:

```text
artifact load order
diamond branch order
source discovery order
hash iteration order
```

## F04-F — Tests do not weaken validators

When a fixture reveals a referential-integrity failure, route the defect to the production subsystem that owns the missing authority.

Never "fix" an F04 regression by:

```text
dropping the row
defaulting the owner
rebuilding from provider source
converting exact identity to name lookup
loosening artifact validation
```

---

# 4. Scope

F04-R owns:

1. reusable package fixture construction for chain/diamond semantic-authority tests;
2. stable identity projection/assertion helpers;
3. source-full vs artifact-loaded semantic comparison helpers;
4. import alias/canonical-owner assertions;
5. generic specialization/evidence assertions;
6. associated-output assertions;
7. conditional selected-call transport assertions after F03;
8. source-denial and dependency-order matrices;
9. cold/warm parity for the covered semantic products;
10. negative hostile/missing-authority fixtures.

F04-R does not own the implementation defect discovered by a failing row.

Production defect routing examples:

```text
module static binding publication
    -> module/semantic artifact owner

generic evidence lost during artifact relocation
    -> semantic artifact/evidence owner

conditional terminal collapsed
    -> F03

unresolved lexical authority
    -> F02

static callable body unavailable
    -> A01

execution hash invalidation
    -> A02
```

---

# 5. Existing infrastructure to reuse

## 5.1 `package_chain.rs`

Current helper structure can:

```text
create temporary packages
write `Archon.toml`/source trees
build full package `.telosc`
pass dependency artifacts into consumer builds
delete package source
load artifact bytes
install into a VM
assert runtime output
```

Do not create a second package artifact harness in another crate unless a clear layering problem requires it.

## 5.2 Canonical artifact source-denial workflow

`.github/workflows/artifact-source-denial-focused.yml` already runs:

```text
fresh-process source denied artifact compilation
package acceptance
package chain
hostile controls
```

F04-R should extend this lane when useful.

## 5.3 Semantic world stable identity

Artifact products already use stable references for:

```text
projects
modules
declarations
callables
impl/conformance owners
```

F04-R should build test projections on these existing identities.

## 5.4 Current package-chain coverage

Existing tests already cover:

```text
single-package source-free static data
cross-package static data
single-package value generic argument
cross-package value generic argument
diamond package execution
```

F04-R should strengthen, not duplicate, these tests.

---

# 6. Required test support API

Introduce a small test-only support layer for package semantic authority.

Preferred location:

```text
telos-core/tests/core/modules/package_chain_support.rs
```

or equivalent split from `package_chain.rs` if that file already owns the helpers.

The API should remain testing infrastructure, not production abstraction.

Conceptually:

```rust
struct PackageFixture { ... }
struct BuiltPackageArtifact { ... }
struct LoadedPackageAuthority { ... }
struct StableSemanticObservation { ... }
```

Useful operations:

```rust
build_source_package(...)
build_against_artifacts(...)
load_source_free(...)
delete_source(...)
stable_binding_target(...)
stable_callable(...)
stable_type(...)
stable_value(...)
stable_evidence(...)
stable_associated_result(...)
assert_source_denied(...)
```

Use actual repository API names and return types at implementation time.

---

# 7. Stable observation model

To compare semantic authority across source/full and artifact/source-free sessions, create a normalized observation DTO in tests.

Conceptually:

```rust
#[derive(Debug, Eq, PartialEq)]
struct StableCallObservation {
    callable: StableCallableRef,
    specialization: StableCallSpecializationObservation,
    conditional_impl: Option<StableImplRef>,
    trait_evidence: Vec<StableEvidenceObservation>,
    result_type: PortableTypeObservation,
}
```

and:

```rust
struct StableImportObservation {
    local_binding_name: Box<str>,
    local_binding_owner: StableModuleRef,
    canonical_target: StableDeclarationOrCallableRef,
}
```

Do not serialize this as a new production artifact format.

It exists only to make test assertions robust.

## 7.1 Type observation

Prefer an existing stable canonical type representation/digest.

If no direct stable type DTO is exposed in tests, build one from artifact type graph semantics.

Do not use rendered type strings as the primary equality oracle.

## 7.2 Static value observation

Use canonical static value graph identity/content.

For cross-session comparison, compare:

```text
value structure
stable declaration/variant identities
canonical scalar contents
portable type references
```

not arena offsets.

## 7.3 Evidence observation

Preserve exact semantic distinction among:

```text
Exact
Assumed
Derived
CompilerDerived
```

where relevant.

A test expecting exact provider conformance must fail if reconstruction silently replaces it with a lexical assumption or another witness.

---

# 8. Fixture topology matrix

The foundation matrix must include the following topologies.

## 8.1 Single package

```text
A
```

Purpose:

```text
codec/source-free control
separates local artifact failures from import-chain failures
```

## 8.2 Direct dependency

```text
A -> B
```

B consumes A.

Purpose:

```text
basic import identity
provider artifact authority
```

## 8.3 Depth 3

```text
A -> B -> C
```

C consumes authority originating in A, optionally through B re-export/alias.

Purpose:

```text
transitive owner retention
alias/re-export correctness
```

## 8.4 Depth 4

```text
A -> B -> C -> D
```

Use at least one case where the final consumer does not directly depend on the original declaration module except through the declared dependency graph.

Purpose:

```text
long-chain relocation
no accidental one-hop assumption
```

## 8.5 Diamond

```text
      B
     / \
A --     --> D
     \ /
      C
```

D reaches A-origin authority through B and C.

Purpose:

```text
canonical deduplication
load-order independence
coherence/evidence stability
```

Build/load dependencies in more than one valid order and compare stable observations.

---

# 9. Semantic coverage matrix

The complete F04-R foundation matrix should cover each of these semantic product classes.

## 9.1 Static value

Example:

```telos
data Point(_ x: Int, _ y: Int)
data Pair(_ first: Point, _ second: Point)
const bounds = Pair(Point(3, 5), Point(7, 11))
export bounds
```

Assert:

```text
consumer binding resolves to provider canonical declaration
static value graph survives artifact transport
data declaration identities remain provider-owned
runtime materialization agrees
```

Strengthen the existing `imported_static_data_survives_source_free_package_chain`.

## 9.2 Value generic argument

Existing high-value case:

```text
Vector<Int, 3>
```

Assert:

```text
value argument 3 survives paired type/value graph
consumer exact type retains value parameter
provider/consumer type observation is canonically equivalent
```

Strengthen the existing value-type-argument chain test.

## 9.3 Generic callable specialization

Provider:

```telos
fn/const generic<T>(...)
```

or a member whose consumer call resolves exact type/value bindings.

Assert:

```text
StableCallableRef
exact type/value bindings
result type
no Dynamic fallback
```

Use an ordinary small fixture, not `measure`, so failures are isolated.

## 9.4 Trait/conformance evidence

Construct a provider-owned trait and conformance, then have a downstream package select a trait-evidenced call.

Assert:

```text
trait identity
subject type identity
selected conformance/Impl identity
requirement identity
evidence classification
selected witness callable
```

The runtime result is supplementary.

## 9.5 Associated output

Create a relation equivalent in shape to:

```text
ProductKind<L,R>::Output
```

but keep the synthetic fixture small.

Downstream consumer must obtain the exact associated output through imported evidence.

Assert:

```text
selected conformance
associated requirement identity
normalized output type
call result type
```

## 9.6 Conditional inherent selection

After F03 lands, add a provider conditional inherent member where applicability is proven in the consumer.

Assert:

```text
selected StableCallableRef
selected StableImplRef
exact specialization
conditional capability survives source-full/artifact comparison
```

Also add a terminal negative case proving artifact import does not turn an unresolved conditional candidate into absence.

This row is blocked on F03 and is not a pre-F03 F04-R merge gate.

## 9.7 Alias/re-export

Use:

```text
provider original
intermediate re-export/alias
consumer local alias
```

Assert both:

```text
local source binding identity
provider canonical semantic owner
```

---

# 10. Current imported-static-binding incident

F04-R must formalize the current incident as a named blocking row.

Suggested row:

```text
F04-STATIC-BINDING-CHAIN-01
```

Current symptom documented in the repository:

```text
module static binding references an absent callable analysis
```

Required assertion after the owning fix lands:

```text
consumer-local visible binding row
    retains lexical/import identity

canonical source-body/callable authority
    resolves to provider artifact authority

consumer publication
    does not claim provider body as consumer-local callable analysis

artifact validation
    remains strict
```

F04-R must **not** prescribe the production representation.

Acceptable production models include only those consistent with canonical ownership, for example:

```text
omit/reconstruct imported binding row from dependency authority
or
carry an explicit cross-artifact provider reference
```

The production owner must choose according to the module/artifact architecture.

Invalid test-only fixes:

```text
delete referential check
copy provider callable analysis into consumer as locally owned
read provider source during consumer publication
change source_body identity to a consumer body merely to satisfy validation
```

---

# 11. Source-full vs source-free comparison

For every matrix row that can be artifact-backed:

```text
Run A — source-full/cold
Run B — artifact dependency with provider source removed
```

Produce a `StableSemanticObservation` from both.

Assert equality for the semantic dimensions relevant to the row.

Example:

```text
provider callable identity
generic bindings
trait witness
associated output
result type
static value structure
```

Do not require irrelevant presentation/source-map equality.

---

# 12. Cold vs warm/incremental comparison

Where the repository exposes incremental query/update APIs, add:

```text
cold source build
warm unchanged rebuild/query
incremental relevant edit
fresh cold build after same edit
```

Assert:

```text
warm unchanged == cold
incremental after edit == fresh cold after edit
```

for stable semantic observations.

F04-R does not need to test every incremental subsystem.

Use representative rows:

```text
value generic argument
generic specialization/evidence
associated output
```

A02 later extends this to static execution identities and precise static-use invalidation.

---

# 13. Dependency-order matrix

For diamond/multi-dependency artifacts, load/build valid dependency lists in multiple orders where the APIs permit order-independent input.

Assert identical stable semantic observations.

If the public API defines dependency order semantically, test only permutations that are documented as equivalent.

Do not assume order is irrelevant if package resolution intentionally gives it meaning.

The target invariant is:

> Accidental container/list order must not choose canonical semantic identity or evidence.

---

# 14. Source denial

A source-free case must:

1. build provider artifact(s);
2. retain only the bytes/validated artifact handles required by the consumer;
3. remove the provider source directory or otherwise deny canonical source acquisition;
4. compile/load the consumer;
5. assert the relevant semantic observation;
6. run the final runtime behavior when appropriate.

For a fresh-process proof, use the existing source-denial workflow patterns.

A test that leaves source available is not sufficient for the `source-free` label.

---

# 15. Negative/hostile fixture matrix

Add fail-closed cases for semantic authority corruption or absence.

At minimum:

## 15.1 Missing provider artifact

Consumer import exists but provider artifact is unavailable.

Expected:

```text
package/dependency resolution failure
```

not a local declaration with guessed identity.

## 15.2 Wrong provider project identity

Artifact contents are valid but bound to a different stable package/project identity.

Expected:

```text
artifact/project identity validation failure
```

## 15.3 Dangling callable reference

A serialized semantic call/reference points to a missing stable callable.

Expected:

```text
artifact referential-integrity failure
```

No source lookup fallback.

## 15.4 Wrong conformance owner

Evidence references an implementation/conformance outside the expected owner graph.

Expected:

```text
artifact validation failure
```

## 15.5 Associated output without its evidence owner

Expected:

```text
artifact semantic validation failure
```

not `Dynamic`.

## 15.6 Duplicate canonical authority

Two dependency paths attempt to introduce conflicting authority for the same stable semantic identity.

Expected behavior follows existing package/artifact identity rules:

```text
deduplicate exact same authority
or
reject conflicting authority
```

Never choose by load order.

## 15.7 Stale/incompatible schema

Reject according to artifact compatibility policy.

Do not reinterpret missing fields as new semantic authority.

---

# 16. Evidence-specific assertions

For trait/generic cases, assert more than "the call type-checks".

A complete observation should retain, where applicable:

```text
GenericConformanceKey
trait StableDeclarationRef
subject portable type
requirement identity
selected provider Impl
evidence kind
witness callable
associated bindings
```

If source and artifact sessions use relocated local `ImplId`s, convert to stable implementation identity before comparison.

A downstream test expecting a provider conformance should fail if:

```text
an unrelated local impl was selected
a trait default replaced the witness
an assumed lexical bound replaced exact evidence
associated type was recomputed to Dynamic
```

---

# 17. Callable-specific assertions

For a cross-package call, inspect `ExpressionAnalysis` or the later S02 projection.

Assert:

```text
exact stable callable target
dispatch side
selector
call specialization
conditional capability if present
trait dispatch if present
result type
```

Once S02 lands, F04-R should migrate to the canonical checked-static-call/call-authority projection where appropriate rather than permanently duplicating parallel-field interpretation.

F04-R does not wait for S02 to test ordinary imported call authority.

---

# 18. Associated-output fixture design

Use a deliberately small synthetic relation.

Example conceptual source:

```telos
trait Combine<R> {
    type Output
    combine(_ rhs: R) -> Output
}

data Left(...)
data Right(...)
data Combined(...)

impl Combine<Right> for Left {
    type Output = Combined
    combine(_ rhs: Right) -> Combined { ... }
}
```

The exact Telos syntax must match current specifications.

Provider/intermediate/consumer topology should force the consumer to rely on imported evidence.

Assertions:

```text
selected conformance = provider impl
associated Output = provider Combined
result type = Combined
witness callable = provider combine
```

This isolates the semantic mechanism that `measure` later uses for quantity product/quotient output.

---

# 19. Alias/re-export fixture design

Topology:

```text
origin
    exports value/type/callable

bridge
    imports origin
    re-exports under another name

consumer
    imports bridge alias under local name
```

Record:

```text
consumer lexical binding owner/name
bridge export target
origin canonical stable target
```

Assert that semantic ownership is still `origin`.

This is critical because later artifact/static body ownership must follow canonical provider identity, not the nearest re-exporting module.

---

# 20. Matrix catalog

Maintain a table in the test module or adjacent Markdown evidence file.

Suggested IDs:

| ID | Topology | Semantic product | Source-free | Stable assertion |
|---|---|---|---:|---|
| F04-VALUE-01 | A | nested static Data | yes | value graph + declaration owner |
| F04-VALUE-02 | A→B | imported nested static Data | yes | provider binding/value identity |
| F04-TYPEARG-01 | A | `Vector<Int,3>` | yes | paired type/value |
| F04-TYPEARG-02 | A→B | imported `Vector<Int,3>` | yes | exact value argument |
| F04-GENERIC-01 | A→B | generic call | yes | stable callable + specialization |
| F04-EVIDENCE-01 | A→B | trait conformance | yes | exact provider evidence |
| F04-EVIDENCE-02 | A→B→C | forwarded evidence | yes | original provider witness |
| F04-ASSOC-01 | A→B→C | associated output | yes | exact normalized output |
| F04-ALIAS-01 | A→B→C | re-export alias | yes | local alias + original owner |
| F04-DIAMOND-01 | diamond | shared canonical type/callable | yes | no duplicate authority |
| F04-COND-01 | A→B | conditional inherent | yes | exact capability; after F03 |
| F04-HOSTILE-* | varied | malformed authority | n/a | fail closed |

The exact final list may grow, but do not allow unlabeled one-off regressions to replace the matrix.

---

# 21. Implementation tasks

## F04-R.T0 — Baseline inventory

Record:

```text
HEAD
existing package_chain tests
current source-denial workflow
open imported-static-binding incident
artifact semantic identity utilities
```

Run the currently relevant package-chain tests and record actual pass/fail status.

Do not infer current failure solely from old documentation; distinguish recorded incident from current execution evidence.

## F04-R.T1 — Split/reuse package-chain support

If `package_chain.rs` is becoming unwieldy, extract only generic fixture helpers.

Preserve existing tests and semantics.

Avoid a framework rewrite.

## F04-R.T2 — Stable identity projection helpers

Add test helpers for:

```text
project
module
declaration
callable
impl/conformance
type
static value
```

using existing stable/portable conversions.

Add unit tests for the observation helpers themselves where relocation could otherwise mask a bug.

## F04-R.T3 — Strengthen existing static-data/value-argument tests

Upgrade existing tests to assert semantic authority before runtime output.

Do not delete the runtime assertion.

## F04-R.T4 — Direct generic specialization fixture

Add A→B generic call.

Assert exact stable callable and specialization.

## F04-R.T5 — Trait/evidence fixture

Add provider conformance + consumer call.

Assert exact stable evidence/witness.

## F04-R.T6 — Depth-3 forwarded evidence

Add intermediate package that forwards/re-exports a generic/evidenced API.

Final consumer must retain original provider semantic authority.

## F04-R.T7 — Associated output fixture

Add small relation and exact output assertion through a package chain.

## F04-R.T8 — Alias/re-export fixture

Assert local binding identity and canonical provider identity simultaneously.

## F04-R.T9 — Diamond canonicalization

Strengthen existing diamond testing with stable semantic observation.

Run equivalent dependency orders.

Assert no duplicate/conflicting canonical authority.

## F04-R.T10 — Current imported-static-binding blocker

Turn the incident into a precise matrix row.

If still failing:

```text
record the exact failure
route production fix to module/artifact owner
keep referential integrity strict
```

F04-R completion remains blocked until the row is green.

Do not implement an ownership workaround inside the test harness.

## F04-R.T11 — F03 conditional extension

After F03, add exact selected conditional capability source-full/source-free parity.

This task is prerequisite-gated and may be documented but not implemented before F03.

## F04-R.T12 — Hostile authority cases

Add missing/wrong/dangling/conflicting identity/evidence tests.

Prefer the lowest artifact layer that can mutate/build the malformed row deterministically.

## F04-R.T13 — Cold/incremental parity

Add representative stable-observation comparisons.

Do not run the entire package matrix incrementally if a smaller representative set proves the invariant.

## F04-R.T14 — CI integration

Extend source-denial focused workflow to include the matrix filters.

Keep test threads/order deterministic where current package artifact tests require it.

## F04-R.T15 — Evidence ledger

Create/update a compact evidence record:

```text
matrix ID
prerequisite
command
source-free?
cold/warm?
result
blocking owner if red
```

Do not encode historical failure as current truth without rerunning it.

---

# 22. Coordination with F02

F02 guarantees:

```text
complete executable authority has no required unresolved lexical name
```

F04-R should add a cross-package case where:

```text
import authority is provisional
then provider artifact resolves it
final consumer authority is complete
```

and, after F02, a negative case where missing provider authority cannot be exported as a complete consumer callable.

F04-R must not implement F02 finalization logic.

---

# 23. Coordination with F03

After F03, F04-R verifies transport/parity of:

```text
ConditionalSelectedCallCapability
```

It must not re-run applicability in artifact tests.

The source-full and source-free observations should match in:

```text
selected callable
selected implementation
specialization/evidence
```

A terminal applicability result must remain terminal/partial, not turn into a missing candidate because provider source is absent.

---

# 24. Coordination with F05

F05 and F04-R must share test support where practical but preserve ownership.

```text
F04-R:
    small synthetic package/evidence fixtures
    compiler-wide artifact/import regressions

F05:
    real `measure` package acceptance workload
```

F05 may reuse:

```text
stable identity observation
source-denial helpers
associated/evidence assertion helpers
```

from F04-R.

Do not put `measure` semantics into generic F04 fixture utilities.

---

# 25. Coordination with A01/A02

F04-R foundation completion does not require A01/A02.

After A01, extend the matrix with:

```text
public const entry body
reachable private helper
foreign static call from provider artifact
source denied
```

After A02, extend with:

```text
execution identity
static-use records
helper edit invalidation
unreachable helper non-invalidation
SCC hash stability
```

Do not prematurely model these in F04-R production code.

The fixture topology should be reusable when those rows are added.

---

# 26. Artifact/security requirements

Every hostile fixture must fail before unsafe publication/use.

The tests should verify:

```text
no fallback source load
no synthetic local owner
no name-only relocation
no partial semantic authority promoted to complete
no wrong project accepted because module/name match
```

For stable project identity, compare the complete canonical project/package identity required by current artifact architecture.

Do not authorize an artifact by path string alone.

---

# 27. Performance and test cost

The matrix can become expensive because it builds real artifacts.

Use the following structure:

```text
unit-level stable observation tests
    cheap

single-process package-chain matrix
    medium

fresh-process/source-denial
    expensive, focused CI
```

Reuse one canonical Universe artifact per test process where current helpers already do so.

Do not share mutable package artifacts between tests in a way that creates order dependence.

---

# 28. Prohibited fixes

1. Weaken semantic-world referential-integrity validation.
2. Copy foreign semantic authority into the consumer and relabel it local.
3. Reconstruct provider authority from source in a source-free test.
4. Compare only output bytes for identity/evidence regressions.
5. Compare raw arena IDs across independent loads.
6. Use display strings as canonical type/evidence equality.
7. Resolve imported callables by selector/name alone.
8. Treat import alias identity as canonical declaration identity.
9. Let dependency list order choose evidence.
10. Replace exact evidence with `Dynamic` or an assumed bound.
11. Add `measure`-specific logic to the generic package-chain harness.
12. Make F04-R the owner of every production defect it discovers.
13. Add A01/A02 wire fields early just to make future tests easier.
14. Mark old incident documentation as proof that current `main` still fails without rerunning the focused test.

---

# 29. File-level implementation map

## Primary test owner

### `telos-core/tests/core/modules/package_chain.rs`

- preserve existing package-chain tests;
- strengthen semantic assertions;
- possibly delegate generic helpers to a support module.

### optional `telos-core/tests/core/modules/package_chain_support.rs`

- package fixture builder;
- stable semantic observation projection;
- source-denial helpers.

Do not create this file unless extraction materially improves clarity.

## Semantic/artifact assertion support

Use existing conversion/import modules rather than duplicating stable-ref logic:

```text
telos-semantic/src/artifact/*
telos-semantic/src/metadata/stable_identity*
telos-compiler-artifact semantic identity DTOs
```

Production files should only change when a matrix row exposes a real defect owned there.

## Artifact hostile tests

Where wire mutation is required, add focused tests under:

```text
telos-compiler-artifact/tests/
telos-semantic/src/artifact/compatibility_tests.rs
```

depending on whether the invariant is:

```text
wire-structural
semantic reconstruction
```

## CI

### `.github/workflows/artifact-source-denial-focused.yml`

Add/update filters and focused matrix execution.

---

# 30. Focused verification commands

Current package-chain lane:

```bash
TELOS_TEST_FULL_TELOSC_PATH=/tmp/telos-f04/universe.telosc \
RUST_TEST_THREADS=1 \
RUSTFLAGS='' \
cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test -p telos-core --test core -- \
  modules_package_chain \
  --nocapture --test-threads=1
```

Use actual final test module filters at landing time.

Artifact compatibility/hostile cases:

```bash
cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test -p telos-compiler-artifact

cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test -p telos-semantic artifact
```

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

Record current baseline failures rather than labeling them pre-existing by assumption.

---

# 31. Exit criteria

Foundation F04-R is complete when:

- [ ] one reusable package-chain semantic observation layer exists;
- [ ] existing static-data source-free tests assert provider canonical identity/value authority, not only output;
- [ ] existing value-generic-argument tests assert exact paired type/value semantics;
- [ ] direct cross-package generic specialization is tested;
- [ ] exact trait/conformance evidence is tested;
- [ ] depth-3 evidence forwarding is tested;
- [ ] exact associated output across package boundaries is tested;
- [ ] alias/re-export preserves both local lexical and original canonical identities;
- [ ] diamond topology proves canonical deduplication/order independence;
- [ ] provider source is genuinely denied in source-free rows;
- [ ] hostile missing/wrong/dangling authority fails closed;
- [ ] cold and representative incremental observations agree;
- [ ] the imported-static-binding chain regression is green without weakening validation;
- [ ] matrix IDs/results are recorded in an evidence ledger;
- [ ] CI executes the focused matrix.

Prerequisite-gated extension:

- [ ] after F03, conditional selected-call capability is included.

Future extensions not required for foundation closure:

```text
A01 static callable body closure
A02 execution identity/static-use invalidation
```

---

# 32. Downstream handoff

After F04-R, A01/A02/F05 may assume there is one reusable way to prove:

```text
provider semantic identity
consumer lexical alias
cross-package exact call/evidence
source-full/source-free parity
dependency topology stability
```

A01 should extend the observation model with:

```text
static body lane
StableCallableRef body owner
call-edge dependency
```

A02 should extend it with:

```text
direct body hash
execution identity
static-use dependency
```

Neither should create a new package-chain fixture framework.

---

# 33. Completion statement

The target regression architecture is:

```text
source package graph
      │
      ├── cold/source semantic authority
      │
      └── .telosc dependency graph
                 │
            provider source denied
                 │
                 ▼
          consumer semantic authority
                 │
                 ▼
         stable observation projection
                 │
       ┌─────────┼──────────┐
       │         │          │
   identity   evidence   associated/type/value
       │         │          │
       └─────────┼──────────┘
                 ▼
          exact parity assertion
                 │
                 ▼
         runtime output as final
         integration confirmation
```

F04-R turns package-chain behavior from "the program happened to run" into a precise proof that the same canonical semantic authority survived import, artifact relocation, topology, and source denial.
