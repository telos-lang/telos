# Status

**IMPLEMENTATION_IN_PROGRESS / SOURCE_IMPLEMENTED / PROXY_RUNTIME_VERIFIED / PACKAGE_UNVERIFIED**

Updated: 2026-12-05 on `feat/const-data`.

The active replacement candidate remains isolated in:

```text
packages/weave-composable-api/
```

The original `packages/weave/` remains untouched. Do not cut over, rename, or delete it yet.

## Current implementation state

The candidate is substantially beyond the original direct-transform planning
snapshot. Source implementation now includes:

- direct result-transform façades `catching<S>`, `quieting<S>`,
  `measuring<S>`, and `deferring<S>`, with target `T` inferred;
- public `ResultSurface<S, F>` composition vocabulary;
- targetless semantic layer factories and reusable policy/attachment separation;
- zero-layer `weave(target) -> T` identity;
- immutable observation surfaces and detached collection observations;
- tracing, memoization, retry, circuit, rate-limit, quota, contract, reflection,
  registry, and multimethod hardening described in the package handoff;
- a narrowed semantic root API rather than promotion of implementation machinery.

The compatibility `Weave.of(...).with(...).build` path remains intentionally
available as a behavior/order oracle.

## Ordinary Proxy gate

The ordinary Proxy source/spec mismatch has now been implemented in source.
The relevant implementation series includes:

```text
5bf20622a2  proxy: make ordinary source surface explicit
3045e259b9  weave: verify explicit proxy source surface
88451d58a3  weave: consume explicit proxy source surfaces
8ff9bada60  weave: align proxy verification handoff
```

Ordinary Proxy now has the intended conceptual contract:

```telos
Proxy<S, T, I>(of target: T, via interceptor: I) -> S
  where S |= Protocol,
        T <: S,
        I |= Intercept<S>
```

The semantic checker implements **PROXY-S-SELECT-ONCE** with this precedence:

```text
1. explicit S
2. contextual expected protocol S
3. creator-view T::Surface
```

After selection, `T <: S` and `I |= Intercept<S>` validate the frozen source
surface. Lowering projects creation evidence from `S`; ordinary `S` remains
available in the runtime generic environment, and `rawSynthesize` reifies
generic slot 0 as `S`.

Focused regressions cover explicit narrowing, contextual selection, generic
wrapper forwarding, invalid targets, and Dynamic-target rejection. The
compatibility builder and `Grant.revocable<T>` now consume explicit source
surfaces so ordinary package verification exercises symbolic source forwarding.

The ordinary explicit-S Proxy foundation is now execution-proven by the
focused typed-interception gate. On 2026-12-05, after aligning the native
`Proxy.rawSynthesize<S, T, I>(T, I) -> S` signature and preserving terminal
generic-constraint failures, the following completed successfully:

```text
RUSTFLAGS='' cargo check -p telos-core
PASS

RUSTFLAGS='' cargo test -p telos-core --test core language::typed_interception -- --nocapture
44 passed, 0 failed, 1 ignored; 1,360 filtered out
```

The targeted `proxy_of_explicit_source_rejects_ineligible_target` regression
also passed. The native surface generator reported all 562 declarations current,
and the canonical Universe artifact was refreshed for the native signature
change.

This verifies the primitive explicit-S Proxy path exercised by that fixture
group. It does **not** by itself verify the `weave-composable-api` package,
its direct-transform scripts, or future layered composition.

## Static correctness follow-up

A concurrent static audit closed five immediate source-surface gaps: runtime
preservation of structural source identity, generic contextual-`S` selection,
runtime recovery of a generic structural selector scope, fail-closed ordinary
native S transport, and transforming-proxy runtime transport of source S rather
than target T. Creation no longer adds a second structural membership proof
under the Universe native viewer.

Subsequent remote repairs resolve handler evidence through the canonical
Universe wrapper layout, synthesize exact grounded structural selectors and
whole source arm contracts, publish source-owned reflected arms, and remove
target method handles from grounded structural cache keys. Regression fixtures
cover wider same-selector target domains and different implementations sharing
one structural source. These changes have been inspected statically, not
compiled or executed. The 44-pass result above predates them.

Remaining gates: verify direct/forwarded evidence across source-free artifacts;
full creator-authority-aware membership; structural rest lane contracts and
generic binders; overloaded method-table reflection; and target-independent
identity for remaining nominal/attenuation paths. Unsupported structural
contracts must fail closed rather than inherit target authority. Do not treat
the previous fixture result as verification of these changes or enable
additional Weave composition on that basis.

### REP-02 executable evidence checkpoint

The V33 executable artifact records now transport a stable Proxy wrapper
identity and the canonical callee evidence slot. Exact and forwarded
creation share this coordinate; the VM no longer reconstructs the wrapper
layout by scanning semantic snapshots. Artifact admission authenticates the
coordinate against the checked wrapper, requirement and call environment.
Source-free admission composes the already admitted semantic prefix for
signature and trait layouts, retaining the package-local checked body census.

Verified locally:

- `cargo test -p telos-core --lib proxy_handler_coordinates_reject_forged_wrapper_slot_and_legacy_rows -- --nocapture`:
  1 passed, 0 failed.
- `cargo test -p telos-core --test core invocation_membership_survives_source_free_package_loading -- --nocapture`:
  1 passed, 0 failed. The fixture executes both exact and forwarded proxy
  creation without package source and rejects an in-bounds substitution of
  the other handler subject's conformance slot.
- `RUSTFLAGS='' TELOS_TEST_FULL_TELOSC_PATH=/tmp/telos-rep02-full-universe.telosc cargo test -p telos-core --test core language::typed_interception -- --nocapture`: **47 passed, 0 failed, 1 ignored** (48.46 seconds). This supersedes the earlier 44-pass and incomplete verification reports for the primitive fixtures. The run includes the separately corrected structural-domain fixture in the local worktree.
- `git diff --check`: passed.

This checkpoint does not establish arbitrary hostile bytecode operand
provenance or re-certify every nested implementation type binding. The site
validator uses the checked lexical caller and its published expression facts,
with source ranges locating the expression. Full REP-02 adversarial coverage
must still address relocation between otherwise legitimate sites and forged
type-binding recipes. The full interception gate is green; the separate
Weave package verification remains outstanding.

### REP-03/04/06 live route and continuation checkpoint

Structural source-arm capture now requires the selected live target's
published instantiated result to refine the retained source arm. Fresh
Proceed and explicit forwarding activations repeat that check before target
execution. The post-return value boundary remains independently enforced.
Ordinary fixed and rest-lane argument membership, and instantiated generic
route selection, now consume the exact retained module viewer; inconsistent
module origins fail closed. Structural selection rejects equally least arms
and preserves whole-tuple three-valued admission (a definite rejection
dominates unknown evidence in the same arm). Attenuation forwarding retains
the resolved conformance environment rather than substituting EMPTY.

Verified locally:

- `RUSTFLAGS='' TELOS_TEST_FULL_TELOSC_PATH=/tmp/telos-rep02-full-universe.telosc cargo test -p telos-core --test core language::typed_interception -- --nocapture`:
  **47 passed, 0 failed, 1 ignored** (56.97 seconds).
- `RUSTFLAGS='' cargo test -p telos-core --lib vm::interception::tests -- --nocapture`:
  **9 passed, 0 failed** (26.38 seconds), including three new regressions:
  `structural_arm_admission_preserves_tuple_and_unique_least`,
  `live_interception_result_requires_published_refining_contract` and
  `retained_interception_viewer_controls_target_argument_admission`.
- `git diff --check`: passed.

This is a focused correctness checkpoint, not completion of REP-03/04/06.
Generated-class SurfaceOf membership shortcuts, class/project-only viewer
authority, reflective Family/DynamicMethod lanes, structural rest/generic
contracts and complete source-owned nominal/attenuation route products
still require separate work. The new result-refinement helper shares the
existing runtime subtype/nominal fallback policy; structural result proofs
under lexical visibility remain a separate coverage concern.

### REP-04/06 exposed membership and reflective entry checkpoint

Proxy source identity is now instance-owned; generated class identity alone
is not evidence of proxy construction. SurfaceOf membership no longer
accepts an ordinary proxy merely because its source nominal type matches:
the actual installed behavioral contracts are checked under the requested
viewer. Stub activation authenticates the generated receiver class and its
retained source identity. DynamicMethod argument admission and activation
use the same explicit origin; checked entry argument admission also uses
the explicit caller origin. Metadata-free structural stubs reject
specialized call recipes, including the ordinary builtin fallback, until
source-owned generic binder certification is available.

Verified locally:

- `cargo test -p telos-core --lib vm::proxy::tests -- --nocapture`:
  **2 passed, 0 failed** (25.77 seconds), covering omitted module-only
  source entries, unauthenticated instances and forged builtin recipes.
- `RUSTFLAGS='' TELOS_TEST_FULL_TELOSC_PATH=/tmp/telos-rep02-full-universe.telosc cargo test -p telos-core --test core language::typed_interception -- --nocapture`:
  **47 passed, 0 failed, 1 ignored** (32.05 seconds).
- `git diff --check`: passed.

Broader gates are red. K04 specialization/conformance: **1 passed,
5 failed**, all five failing at inherited Any method signature reification
in effectiveMethods (receiver-to-Any specialization reports
TargetNotReachable for doesNotUnderstand). Family runtime: **52 passed,
4 failed**: two generic restriction wrappers report missing certified
restriction evidence; repeated/empty restriction membership asserts false
instead of true; inherited Printable default family reports missing
subclass conformance. These runs include concurrent local runtime
conformance work. No isolated baseline comparison has been performed;
the failures cannot yet be attributed to this tranche or certified as
pre-existing. Do not mark reflection/Family acceptance green.

Remaining: positive source-owned structural generic specialization and
overloaded exact-arm reflection, broader Family authority coverage,
class/project-only membership origins, structural rest contracts, nominal
and attenuation route products, and the distinct K04/Family blockers above.

### Canonical top-owner specialization checkpoint

The shared receiver projector now reaches the canonical Universe Any top
type when an otherwise valid owner path terminates without an explicit
root edge. Original receiver identity remains the Self binding; arbitrary
unrelated declarations and malformed superclass templates do not receive
this fallback.

Verified locally:

- `cargo test -p telos-semantic --lib canonical_any_specialization_preserves_receiver_without_explicit_root_edge -- --nocapture`:
  1 passed, 0 failed.
- `RUSTFLAGS='' TELOS_TEST_FULL_TELOSC_PATH=/tmp/telos-rep02-full-universe.telosc cargo test -p telos-core --test core language::k04_specialization_conformance -- --nocapture`:
  **6 passed, 0 failed** (115.74 seconds including artifact refresh).
  This supersedes the preceding K04 red gate.
- `git diff --check`: passed.

Family verification remains a separate gate. Targeted tracing reproduces
the symbolic restriction failure: inference solves its fixed method
argument, but specialization publication subsequently records
Blocked(RecursiveFixpoint) in subtype-obligation discharge and drops the
checked call specialization. This is not a runtime selector lookup miss.

### Generic Family restriction publication checkpoint

The restriction call previously solved its fixed generic argument and then
lost specialization when subtype-obligation discharge blocked. Exact
receiver dispatch now retains saturated owner type arguments before generic
inference and obligation publication. Exact unconditional lexical subtype
assumptions discharge their instantiated propositions before projection
normalization can destroy the correspondence. The native restriction
gateway grounds the published caller-owned recipes against the frame and
exact site that supplied them, not the native callee's binder environment.

The second positive generic restriction fixture now declares the owner
constraint P |= Protocol in addition to Q |= Protocol and coverage. The
negative variant verifies that a missing owner Protocol obligation is
rejected during checking rather than silently losing restriction metadata.
This follows the current declared-constraint semantics; no implicit-bound
inference from an applied type annotation is introduced.

Verified locally: full `execution_family_runtime` integration gate:
**54 passed, 2 failed** (152.09 seconds including Universe refresh).
Both previously failing generic restriction wrapper fixtures pass. Remaining
failures are `repeated_and_empty_family_restriction_preserve_monotonicity_and_runtime_membership`
(matchesNarrow is false) and
`trait_derived_default_family_observes_subclass_override`
(receiver does not conform to Printable). No weakening of the runtime
admission or membership boundary was made to hide either failure.
The interception integration rerun was not terminal when this checkpoint
was prepared. K04 was green before the Family changes.

### Family reflection and selected default activation checkpoint

Both remaining Family failures are resolved. Focused tracing established that
the narrowed and broader runtime applied-type membership assertions were already
correct. The actual repeated-restriction failure was the subsequent
empty-scope selector assertion. Universe now accurately declares
`Family.selector -> Selector | None` and
`Family.pattern -> SelectorPattern | None`; their existing native value
representation is unchanged. Runtime type tests of canonical Universe None
use reified type metadata, because the public binding denotes a singleton
value rather than a class object. Ordinary nominal class tests retain their
ancestry plan.

A selected monomorphic trait-default activation now authenticates the
compiler-selected callable and requirement coordinates, retains the live
selected requirement witnesses, fills the lexical receiver evidence layout,
and binds Self to the actual receiver type. This applies to checked selected
trait calls and selected acquired Family dispatch. It does not declare a
subclass conformance, infer evidence from selectors, or authorize unprojected
dynamic dispatch. Generic defaults, associated-type-bearing defaults, and
supertrait-bearing defaults retain the ordinary strict completion path; their
broader selected receiver evidence transport is still a separate task.

Verified locally on the combined worktree:

- Full `execution_family_runtime`: **56 passed, 0 failed** (22.88 s).
- Full `language::k04_specialization_conformance`: **6 passed, 0 failed**
  (9.83 s).
- Extended inherited-default regression includes direct selected invocation
  through a Base parameter with a Sub receiver and passes (23.85 s).
- Semantic reified canonical None and mixed-union classification: **1 passed,
  0 failed** (1.91 s).
- Recovered terminal result of the previous interception rerun: **47 passed,
  0 failed, 1 ignored** (285.29 s), including the previously outstanding
  source-free invocation membership fixture. This is not a rerun after these
  new changes.
- `git diff --check`: passed.

Commits: `4d92574a9`, `748d9db7a`, `ae6944d20`. The concurrent zero-slot
conformance changes and other worktree modifications were not included in
these commits. Additional source-free package verification using the freshly
built full Universe artifact passed:

- Reified None and mixed-union membership, source/artifact parity: 1 passed,
  0 failed (12.57 s).
- Selected default and acquired Family observing subclass override without
  package source: 1 passed, 0 failed (6.97 s).
- Native surface generator check: all 562 primitive declarations current.

Next priority remains REP-07: source-owned structural rest contracts.
The semantic, portable, and runtime surface rows already retain distinct
rest pattern entries and callable arms. Proxy synthesis currently rejects
those patterns at `structural_proxy_stub_shape` rather than widening them
to target-owned signatures. Preserve that rejection until source selector
domain and per-lane callable pack constraints can both be validated by the
same source-owned route product. REP-08/09/10/14 remain open.

## REP-07 prerequisite: exact callable rest-mode transport

Implemented in `90a31489f`. Canonical metadata schema 23 and executable
schema 34 retain positional, labeled, and complete rest modes across metadata
export/import, runtime overlay conversion, recipe capture and relocation.
Executable bytecode ABI remains 18. Fixed parameters retain the existing
representation. Legacy Boolean-only rest parameters may be decoded but do
not certify an exact lane; exact runtime reconstruction fails closed. The
metadata fingerprints and runtime type identities distinguish the modes.

Verification on the local worktree: `cargo check -p telos-core` passed;
metadata schema compatibility suite 28/28, executable image codec suite
48/48, semantic rest-mode round-trip/fingerprint regression 1/1, and runtime
rest-mode identity regression 1/1. `git diff --check` passed. The prior
Family/K04 integration gates have not been rerun against these schema changes;
refresh Universe before treating integration results as current.

## REP-07.3 checkpoint: scoped callable rest-mode transport

Implemented in `750aab259`. Scoped semantic callable parameters carry
`RestMode` rather than Boolean rest flags. Beta reduction, inference,
substitution, conformance identity, and API signature rendering retain that
mode. Type metadata schema 24, type-graph schema 9, and semantic-world schema
53 transport exact scoped modes. Executable schema 34 and bytecode ABI 18
are unchanged. Fixed scoped callable rows retain their old wire payload.
The legacy Boolean-only rest form is rejected by semantic import and cannot
ground a runtime scoped callable; it is not reinterpreted as positional.

Verification:
- `RUSTFLAGS='' cargo check -p telos-core`: passed.
- `cargo test -p telos-semantic --lib exact_scoped_callable_modes_survive_type_graph_and_beta_reduction`: 1/1.
- `cargo test -p telos-semantic --lib scoped_callable_rest_modes_have_distinct_metadata_fingerprints`: 1/1.
- `cargo test -p telos-core --lib scoped_callable_runtime_instantiation_preserves_exact_rest_modes`: 1/1.
- `cargo test -p telos-type-meta --test schema_compat`: 28/28.
- `git diff --check`: passed.

A broad direct semantic test-binary invocation (755 selected) aborted on
`bootstrap_catalog_owned_bool_constructors_survive_source_settlement` with
a stack overflow. Unlike Cargo, that invocation did not inherit the project's
`RUST_MIN_STACK=33554432` setting from `.cargo/config.toml`. Retrying that
exact test with the configured stack passed (1/1, 86.31 s). No completed
full semantic-suite result is claimed. Logs: `/tmp/telos-rep07-scoped-*.log`.
The Universe artifact has not been refreshed and Family/K04/interception/
Weave integration acceptance remains pending on the new schemas.

### REP-07.4a checkpoint: exact projection of declared rest value contracts

Implemented in `247186a2e`. Exact Family acquisitions now consume
`CallableParameterContract` directly rather than treating the declaration's
rest signature as a fallback structural callable. Fixed slots and the
captured positional/labeled/complete lanes are associated before projecting
types. Repeated Pack-valued elements remain elements; finite whole-pack lanes
are decomposed pointwise only for the exact requested selector. Required
empty/nonempty lane shapes, ordered labels, typed/unconstrained open Pack
remainders, invalid contracts, duplicate lane ownership and unresolved
generic lane operands are handled without inventing authority. Resolved
rest-backed acquisitions whose exact contract cannot be certified emit
`AssociatedFamilyTypeInvalid` and do not publish an empty inventory that
could lower to an unrestricted rediscovery of the declaration. The exact
overloaded fragment path likewise has no broader-signature fallback.

Runtime `typing/arm_contract.rs::project_argument_slots` now projects
closed captured lanes by ordered slot/element correspondence instead of
searching labels as an unordered set. Whole-lane admission remains a separate
check; a failed descriptive projection does not certify a lane.

Verification:
- `RUSTFLAGS='' cargo check -p telos-semantic`: passed.
- `cargo test -p telos-semantic --lib exact_rest_projection_distinguishes_element_and_lane_contracts`: 1/1.
- `cargo test -p telos-semantic --test semantic exact_whole_lane_family_acquisition -- --nocapture --test-threads=1`: 2/2 (canonical Universe source bootstrap and both client cases).
- `cargo test -p telos-core --lib closed_rest_lane_projection_preserves_ordered_capture_shape`: 1/1.
- `git diff --check`: passed. Logs: `/tmp/telos-rep07-exact-*.log`.

This tranche does not add a new schema or change the symbolic structural
callable representation. It repairs exact projection as an independently
safe prerequisite and intentionally does not publish unsupported abstract
rest contracts. Pattern acquisition, canonical structural rest-value roles,
source-owned selector-domain coverage, and structural rest proxy stubs
remain open. Full runtime Family/Weave and source-free integration have not
been rerun.

### REP-07.4b checkpoint: canonical structural rest value contracts

Implemented in `a5a3d7008`. Canonical and scoped callable parameters now
carry the explicit `RestValueKindRef` role independently of the exact rest
mode. Repeated Pack-valued elements and whole-Pack lanes retain distinct
identities even with identical type operands. Declaration projection consumes
the authoritative rest contract; reconstructed calls preserve its role and
refuse unavailable contracts. Same-mode callable subtyping compares captured
Pack domains contravariantly, not merely the constraint operands. Generic
inference still conservatively requires matching roles. Nominal symbolic
rest projection, mixed-layout coverage, and rest proxy synthesis remain open.

The role is transported through inference, rigid/local proofs, substitution,
beta reduction, metadata, type graphs, runtime overlays, executable callable
recipes, and nested surface type tests. Schema versions: type metadata 25,
type graph 10, semantic world 54, executable image 35; bytecode ABI 18 is
unchanged. Fixed and legacy role-less encodings remain representable; legacy
absence does not authorize structural rest calls.

Verification completed during this tranche:
- Core compilation and diff check passed.
- Three focused semantic role tests and two previous exact-mode tests passed.
- Executable codec suite: 50/50; metadata schema compatibility: 28/28.
- Local proof wire gate: 1/1; runtime role identity: 1/1.
- Logs: `/tmp/telos-rep07b-*.log`.
- Full source-free package, Family/K04, typed interception and Weave acceptance
  have not been rerun. Refresh the canonical Universe artifact first.

### REP-07.5a foundation: declared selector shape algebra and role hardening

This tranche establishes the shape-algebra kernel, not the full symbolic
surface-row representation. `SelectorDomain` now supports checked method
construction, exact domain-domain intersection and overlap, and conservative
pattern restriction. Positional counts and ordered label prefixes are treated
independently. Intersections that require more than 255 selector slots are
empty; saturated selector envelopes contain only their minimum shape.
Acquisition distinguishes an unchanged domain, an exact singleton, an empty
intersection, and an unrepresentable partial symbolic intersection. It never
substitutes the acquisition pattern for declaration-owned authority.

Structural whole-lane operand screening now rejects concrete non-Pack proper
types in declaration projection, structural call reconstruction and
same-mode callable-domain comparison. Abstract Pack operands still require
their retained bounds and eventual admission proof. Route-slot identity now
includes the exact rest-value role and authoritative operand. Fixed-slot
route ordering and inherited shadowing refuse unequal or unavailable rest
contracts rather than ignoring them. This is conservative same-layout
certification, not general rest-overload ordering.

Verification on the existing feat/const-data worktree:
- Baseline `cargo test -p telos-semantic --lib structural_rest_roles -- --nocapture`: 3/3.
- Post-change `cargo test -p telos-common`: 60/60 (43 library, 7 Family pattern,
  8 selector integration, 2 doctests).
- Post-change `cargo test -p telos-semantic --lib structural_rest_roles -- --nocapture`: 3/3.
- `cargo test -p telos-semantic --lib route_order_never_skips_distinct_rest_value_roles -- --nocapture`: 1/1.
- Built semantic test binary, `RUST_MIN_STACK=33554432`, filter
  `route_kernel::typed_tests`: 21/21.
- `RUSTFLAGS='' cargo check -p telos-core`: passed with warnings.
- `git diff --check`: passed.
- Logs: `/tmp/telos-rep075-{baseline,common,selector,semantic,routes,route-kernel,core}.log`.

No schema or bytecode ABI changes were made. Existing concurrent homepage,
Weave, Universe artifact, runtime conformance and integration-test work is
not part of this tranche. No Universe refresh or full source-free execution
was performed.

### REP-07.5a — declared structural rest-domain transport

Implemented on top of `c9d7c82dd`. `SurfaceRestDomain` distinguishes legacy
patterns from checked declared selector domains. Canonical/scoped rows,
substitution, type identity, metadata, semantic graphs, runtime overlays and
executable surface-test products preserve this distinction. Legacy encoding
and legacy identity remain unchanged. Declared domains use a disjoint tagged
encoding and are validated against fixed-slot ordering, independent rest
lanes and explicit callable parameter roles. Schema floors are metadata 26,
semantic graph 11, semantic world 55 and executable image 36; bytecode ABI
remains 18. Independently versioned ATTRIBUTES schema 1 rejects declared
domains rather than silently admitting a newer product.

Declared-domain row selection retains the original source authority for an
unchanged acquisition; partial specialization remains unresolved. Runtime
reflection and interception continue to reject unsupported symbolic
execution. Authored protocol rest lowering, nominal projection, cross-layout
coverage, exact/rest precedence and source-owned stub synthesis are not yet
implemented by this tranche. Full hostile-artifact authority validation and
source-free execution also remain open.

Verification: the common declared-domain regression passed; the executable
codec suite passed 51 tests including the final ATTRIBUTES guard; the semantic
declared-rest filter passed 3 tests, row-pick filter 11 tests and structural
rest-role filter 3 tests (one overlapping declared-rest row-pick test).
`cargo check -p telos-core` passed before the final attribute guard and
formatting. The initial debug semantic test build ran out of disk space;
only its incomplete incremental directory was removed. The rerun with
`--config profile.test.package.telos-semantic.debug=0 --config
profile.test.package.telos-semantic.incremental=false` passed. The host
remains near capacity; no Universe refresh or full package/runtime gate was
performed. Concurrent edits are excluded from this tranche.

**Next executable task:** construct declared symbolic required rest entries
from authored protocol parameter layouts, then implement nominal behavioral
projection and a shared effective-route resolver that preserves exact/rest
precedence, optional/open-tail confinement and source-owned argument domain
coverage. Keep proxy execution fail-closed until those semantics and the
source-owned stub product are implemented. REP-07.5 remains partial;
REP-07.6–07.7 remain open.

### REP-07.5b — authored protocol rest and initial nominal projection

Implemented on top of `c45c4bf85`. Protocol methods publish the minimum
fixed selector and independent rest lanes as a declared `SurfaceRestEntry`,
not a minimum-only exact entry. Formation validates the physical formal
layout, rejects conflicting authored/inherited symbolic overlaps and rest
accessors, preserves optional presence, and merges identical inherited
domains under the existing override rule. Method-local generic rest binders
remain unsupported (REP-08); complete abstract whole-Pack operands require
retained Pack-bound evidence.

`SurfaceRowData::effective_route` distinguishes exact, declared, absent and
unresolved entries. Exact presence (including optional exact presence)
shadows symbolic routes. The checker reconstructs original declaration
formals for a unique required single-arm declared route and uses existing
argument binding and rest-value checking; it does not widen a rest signature
into a fixed per-slot approximation. Ambiguous or legacy symbolic matches
remain unavailable.

Semantic nominal projection uses `CallableParameter::structural_type`.
Runtime nominal projection traverses the independently indexed effective
rest base table, uses normalized `RestLayout`, verifies capture parameter
indices and exact semantic-record roles, and requires an authenticated
method-to-record coordinate. Both omit a rest domain if an inaccessible or
unavailable exact declaration shadows a shape in it. Runtime proxy-generated
rest stubs are still deliberately excluded. Inherited generic owner
specialization, static finality/route-head projection and runtime source
metadata attachment need further validation.

Same-envelope declared-row coverage now uses the existing contravariant
capture-domain/covariant-result relation and checks finality/routability.
Optional absence must be real absence; intersecting symbolic entries or
additional exact overrides inside a promised rest domain require further
proof and are rejected for now. Different envelopes and different physical
capture layouts are not yet normalized. Closed structural row width rules
remain unchanged.

Verification: `cargo check -p telos-semantic` and `cargo check -p telos-core`
passed before final formatting. The reduced-debug `declared_` semantic
filter passed 13/13, including both authored-rest formation regressions and
the same-envelope coverage regression. The authored-rest tests (2), coverage
test (1), row-pick tests (11), and structural-role tests (3) were rerun from
the built binary; all passed. The source integration fixture
`authored_protocol_rest_sends_use_declared_capture_contracts` compiled but
could not execute: debug stripping ran out of disk space and left a corrupt
test executable. Only this tranche's generated test binary and failed
integration build outputs were retired; shared build caches and unrelated
worktree edits were preserved. No full Universe or runtime package gate ran.

**Next executable task:** finish REP-07.5c–f with exact-route specialization
and cross-layout argument-domain coverage. In particular, proper open Pack
operands in authored protocol lane annotations still use the existing
closed-lane projection path, which rejects open remainders; preserve the
proper Pack contract (and project only the selected lane without discarding
its remainder) instead of flattening it. Prove abstract positional/labeled
Pack bounds, finite whole-lane effective shapes, inherited generic owner
specialization, exact override compatibility, and shared Family/Surface Pick
resolution before enabling source-owned rest stubs. Re-run the new source
fixture once the host has sufficient free space. REP-07.5 is not closed,
and REP-07.6–07.7 remain open.

### REP-07.5 continuation: proper Pack lanes and route authentication

The host storage blocker is resolved (68 GiB available at initialization;
70 GiB after the focused integration build). The concrete proper Pack
projection now retains the selected lane's fixed entries and remainder,
or the entire Pack for complete capture. Both authored protocol and nominal
signature formation use this operation; the closed type-level projection
APIs are unchanged. Abstract protocol operands require retained evidence of
the mode-specific Pack bound; symbolic products that cannot be proven
remain unresolved. Structural sends now authenticate equality of the declared
domain and its formal layout, reject empty arm sets and non-routable declared
arms, and reject rest formals in exact row entries.

Verification: initial `RUSTFLAGS='' cargo check -p telos-semantic` passed;
`RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0'
--config 'profile.test.incremental=false' test -p telos-semantic --test
semantic protocol_rest -- --nocapture` passed all three tests, including the
previously blocked authored protocol fixture and new positive/negative
proper Pack fixtures. An initial new fixture used unsupported mixed fixed
entries and anonymous remainder syntax; it was corrected to authored
`Pack<*: Int>` syntax. No schema changes or shared cache deletion occurred.
Exact specialization, cross-layout coverage, acquisition, projection parity,
and source-owned execution remain open. The full runtime and package gates
have not run.

### REP-07.5 continuation: exact specialization and concrete argument coverage

The shared exact specialization engine now resides in `types/row.rs`.
Nominal Family exact specialization converts authoritative declaration
formals to structural parameters and uses that same engine. The outcome
distinguishes outside-domain, invalid declaration, incompatible concrete
capture, and unresolved symbolic capture. Concrete closed-surface exact
Pick emits an exact-only fragment; optional exact overrides, unresolved
products, unknown tails and unavailable routes remain fail-closed.

Declared rest behavioral coverage now authenticates each arm's selector
domain and normalizes concrete fixed and capture parameters into the raw
ordered Pack value domain. Contravariant Pack containment and covariant
return checking reuse the bounded relation engine. Equivalent split and
complete layouts, compatible narrower effective selector envelopes, and
finite whole-Pack promises satisfied by exact-only implementations are
supported. Open or unproven capture products are not enumerated or widened.
Exact overrides are specialized against the promised rest arm; incompatible
arguments/results and optional shadows of required routes fail. A closed
super-row still requires matching symbolic identities where a symbolic
implementation has additional declared domains.

Verification before the final diagnostic-only correction: focused
`declared_rest` (7), `exact_rest_projection` (1), and `row::pick_tests`
(12) passed; all 24 existing rest-contract integration tests passed; all
four protocol-rest fixtures passed, including the new authored split /
complete and finite exact-only nominal coverage regression.
`cargo check -p telos-core` passed with warnings. The full semantic unit
suite was 768 passed / 1 failed: the independently reproducible
`static_value::membership::tests::intersection_with_open_factor_retains_decisive_refutation`
returns Unknown instead of NotMember; no static membership code was
changed and a clean baseline rerun has not established its origin.
The first full surface integration run was 21 passed / 3 failed because
the new effective-route path returned Blocked rather than the existing
mismatch diagnostic for missing exact evidence on unknown tails.
That diagnostic regression was corrected without granting route authority.
All three previously failing integration tests passed on isolated reruns
against the rebuilt final source. The four protocol-rest fixtures passed
again in the second broader run. The duplicate full surface run was
stopped after these targeted confirmations; the 24-test suite has not
been observed green in a single final run.

Remaining: generic inherited owner projection, incomplete-presence
representation instead of falsely closed nominal rows, finality and
runtime metadata parity, abstract/correlated cross-layout products,
multi-arm certification, symbolic Family restriction and partial symbolic
Pick, runtime reflection, source-owned stubs, and source-free / Universe /
Weave acceptance. REP-07.5, REP-07.6 and REP-07.7 remain open. No persisted
schema or bytecode ABI changes were needed.

### REP-07.5-F: owner-relative nominal behavioral projection

Semantic and runtime nominal projection now materialize each declaring owner
through the canonical generic superclass template chain, preserving the
original receiver for `Self`. Certified exact route arms retain their separate
argument/result contracts rather than the widened head signature. Runtime
projection consumes frozen arm inventories, follows inherited aliases, and
requires arm-specific metadata for typed routes. Declaration finality is
retained where available but is not a structural subtype obligation
(SURF-FINAL-NOT-STRUCTURAL).

A public exact declaration that cannot be projected retains an empty-arm
presence marker; a public unprojectable rest declaration leaves the extension
tail open. Pick, confined requirements, exact attenuation and runtime witness
formation reject incomplete required contracts rather than treating presence
as authority. Ground authored rest domains can form runtime type-test evidence
only when their arm layout authenticates the declaration domain and their
argument/result terms are ground. Legacy acquisition patterns remain excluded.

Verification: all three new source-level nominal projection fixtures passed;
the complete 27-test semantic surface group passed on the rebuilt integration
binary with `RUST_MIN_STACK=33554432`; 13 row-pick tests and all three
`declared_rest_coverage` tests passed, including the added finality assertion.
Semantic and core compilation succeeded during implementation. The final
semantic unit binary also passed all 31 relation and 2 specialization tests.
The new core runtime fixture initially exposed the missing structural witness
gate and then a false negative in runtime rest projection: the encoded method
arity is the fixed-parameter count, not the total number of formals including
rest captures. Both were repaired. On the rebuilt core integration binary,
`runtime_protocol_nominal_projection` passed (1 test, covering inherited
generic rest and Self, incompatible and unavailable optional routes, known
exact behavior, and protocol-narrowed dispatch). The test harness refreshed
the canonical Universe artifact, which is excluded from this source commit.

The typed-rest route-head installation path still lacks publication in the
rest-base dictionary; its executable authority remains deliberately withheld.
The open-tail representation of unavailable rest behavior is conservative and
can block otherwise unrelated absence proofs. Full metadata parity for missing
declaration flags, abstract correlated products, symbolic Family/Pick
confinement, descriptor reflection, source-owned rest stubs and source-free /
Universe / Weave acceptance remain outstanding. No persisted schema or bytecode
ABI changes were introduced.

### REP-07.5-F/H continuation: typed-rest route publication

Typed rest heads now occupy the declaration and secondary rest-base indexes
under one publication. Installation authenticates the shared physical layout
before updating either dictionary. Selection consumes the frozen arm table
and maps declaration-local fixed predicates to the raw invocation window;
capture slots are excluded from discrimination. Rest capture is materialized
only after the arm is selected. Captured Family activation uses the same
shape-aware selection path.

Compiler route lowering and callable metadata binding now distinguish the
fixed semantic callable selector from the executable declaration spelling
with rest markers. Artifact admission normalizes the selector for route
identity, then authenticates the physical spelling and capture coordinates
against the certified source arm. Inherited route alias recipes retain the
source signature's physical layout. The runtime behavioral projection shares
one frozen-arm lowering operation for exact and declared-rest bindings;
missing arms, incomplete predicates, and unauthenticated metadata still
withhold authority. The source-side blanket prohibition on typed rest
behavioral projection was removed.

Initial focused verification: direct and Dynamic positional-rest typed
dispatch passed, including empty captures; the frozen-world unit regression
passed (split capture, fixed label after excess positionals, replacement
of one arm without changing the old world). The complete source compiled
with `cargo check -p telos-core`. The expanded runtime fixture also passed after the final projection and
artifact-admission changes (1/1): it verifies structural membership and
protocol-narrowed dispatch in addition to direct and Dynamic calls.

### REP-07.5-F/H continuation: inherited route and source-free acceptance

The ordinary override validator now recognizes a certified receiver-relative
local route contribution rather than comparing it with the widened parent
entry. Finality and const validation remain in place; the ordinary override
comparison remains for uncertified contributions. The effective route
certifier retains inherited domains, checks shadow covariance and rejects
non-monotone results. Both new semantic regressions passed, including
rejection of ordinary parameter narrowing and non-covariant route results.

Source-free package installation now reconstructs effective route-arm
lowering and inherited alias products from the admitted snapshot, matching
the Universe path. It retains the canonical callable signature table, and
metadata binding uses the effective publication rank for local arms.
Inherited aliases retain their frozen source leaf metadata. Executable
admission authenticates a route alias's immediate-parent rank against the
certified effective arm, not merely the existence of a parent method.
Route-miss diagnostics retain the formal predicate coordinate for expected
type composition and use the raw invocation coordinate and exact caller
selector for the structured TypeError.

The complete source-free typed-dispatch artifact group passed (2/2) against
a freshly built full Universe artifact. The new regression deletes the
package source before admission, installs into a fresh VM, reaches all
three inherited child ranks and both parent ranks, checks structural
membership and protocol-narrowed dispatch, exercises positional, labeled,
split and complete authored captures, and checks a fixed-label TypeError
after an excess positional argument. Two otherwise wire-valid hostile
mutations (a wrong split capture coordinate and a wrong existing inherited
parent rank) were rejected at certified route admission. The ordinary
exact-route artifact regression also passed. No schema or ABI bump.

Implementation changes are included in the concurrent checkpoint
`127552cbf`. The complete semantic surface integration group passed
(29/29), including both new inheritance regressions. The remaining symbolic Family restriction,
partial symbolic Pick, abstract correlated domain coverage, descriptor
parity, generic/cross-package rest route acceptance and source-owned
interception stubs remain open. These tests do not prove the whole REP-07
or Weave package gate.

### REP-07.5-G continuation: symbolic Family restriction

A retained restriction proof carries a `SelectorDomain` rather than only its
minimum selector. Ground lowering derives required selector domains from the
canonical row via `confined_selector_scope`; generic runtime specialization
mirrors its optional-overlap, declared-layout and presence checks. Existing
portable restriction records already encode positional/labeled lane flags.
No new wire schema or bytecode instruction is required. The runtime retains
its acquisition-inventory and previously restricted-scope containment checks;
it does not reacquire behavior from the hidden receiver.

Fully contained monomorphic broad rest acquisitions now publish a nominal
`Family<P>` with declared rest entries. Nominal activation preserves explicit
exact operation precedence and specializes an unambiguous required declared
arm to the exact invocation shape using the shared rest specializer.
Partially intersecting bound acquisitions retain the legacy path. Whole-Pack
lane restriction is deliberately withheld because a finite or constrained
whole-lane product may admit fewer shapes than its declaration envelope.
Legacy patterns, optional/rest overlap, recursive and unknown captured tails
remain unsupported as confined selector authority.

Verification: the Family variance/certification unit group passed (7/7),
including the new complete-to-positional restriction, non-expansion,
optional-shadow and whole-lane rejection assertions. Initial core compilation
passed. Both corrected source-backed and source-free symbolic restriction
fixtures passed (2/2), covering ground and generic complete-to-positional
restriction, empty/nonempty captures, repeated exact restriction and dynamic
out-of-scope rejection, while preserving the original broad Family. The
source-free test opens a portable positional scope's labeled lane and
confirms canonical site recertification rejects it. The initial source
fixture had an invalid temporary-receiver reference spelling, corrected to
a local receiver binding. The existing exact-scope tamper regression
originally mutated a noncanonical selector spelling; using canonical
`transfer(_,limit)` now reaches semantic recertification and passes on an
isolated rerun. The broader Family restriction group subsequently finished
with ten passes and that one stale fixture failure; the corrected fixture
passed on its isolated rerun. No aggregate all-green rerun is claimed.

Remaining: partial symbolic Pick / acquisition, whole-Pack effective-shape
confinement, abstract and correlated argument products, full generic recipe
readmission authentication, descriptor parity and source-owned executable
rest stubs. REP-07 remains open.

### REP-07.5-G continuation: partial symbolic acquisition and Pick

Prefix-only selector-pattern intersections now produce a confined
declaration envelope when representable. A required positional prefix
promotes captured positional values into fixed arguments. A required label
prefix also closes the positional lane at its exact required length.
General suffix intersections on open lanes remain unresolved.

`specialize_declared_rest_domain_arm` authenticates the original declaration
layout, specializes each arm and reconstructs its fixed parameters and
residual capture roles. Concrete whole-Pack residualization consumes only
the promoted mandatory elements and anonymous remainder values, retaining
the unconsumed mandatory elements and remaining open lanes. Closing a lane
with unconsumed mandatory elements is rejected. Abstract Pack products
remain unresolved. The same operation backs symbolic Surface Pick and
nominal Family fragment formation. Explicit exact shadows and optional or
unknown route authority retain their existing conservative treatment.
The runtime acquisition inventory retains the original declaration key;
the authenticated acquisition pattern and subsequent restriction scopes
constrain the allowed activation shapes, not the physical method layout.

Verification: core compilation passed; all 44 common unit tests, all 14
Surface Pick unit tests, all 7 Family variance/certification unit tests,
and all 31 type-relation unit tests passed. The new Pick regression proves
direct exact specialization agrees with symbolic-then-exact specialization
for element and concrete whole-Pack captures. The source-backed partial
Family regression passed twice, including dynamic rejection below the
acquired prefix and rejection of a shorter or labeled activation after
further restriction. The source-free version initially exposed an independent semantic-world
denotation validation defect: a captured declaration's minimum operation
need not itself match the acquisition pattern. The new validation path
authenticates the actual local callable signature, operation identity,
rest-role layout and nonempty domain/pattern intersection; it does not infer
rest authority from an upstream identity alone. Core compilation and the
source-backed regression passed after that repair. The rebuilt source-free
fixture widens the portable acquisition pattern without changing the
declaration inventory and confirms checked-site admission rejects the
mutation. Both final runtime fixtures passed (2/2) after the repair,
including source-free installation and execution in a fresh VM. The
broader 29-test semantic surface suite passed (29/29) against the rebuilt
semantic integration binary.

Remaining: cross-package partial rest capture authentication, whole-Pack
effective-shape confinement for Family restriction
(distinct from the implemented concrete Pack residualization), general
suffix/intersection products, abstract correlated value products, generic
artifact recipe authentication, runtime descriptor parity and source-owned
executable interception stubs.

### REP-07.5-G continuation: whole-Pack effective-shape confinement

Ground restriction certification and generic runtime specialization now
derive each required rest arm's effective selector domain from its concrete
capture product, using shared `RestCaptureShape` /
`SelectorDomain::effective_capture_domain` shape algebra. Mandatory Pack
elements extend the fixed positional count and ordered label prefix;
anonymous remainder presence, not syntactic capture mode, determines
which lanes remain open. Finite Packs produce exact domains. The
declaration layout is authenticated first and the resulting domain must
remain within the declaration envelope. Invalid opposite-lane shapes,
duplicate added labels, over-limit selectors, unsupported legacy roles,
and unresolved products fail closed. Runtime projection supports admitted
base Pack metadata and instantiated closed/open Pack overlay nodes.

The semantic retained-route proof records effective domains and their
original promised arms. Scope transport still uses the existing portable
selector-domain flags; no wire schema or bytecode instruction changes.
The original callable contracts remain in the result fragment and
coverage must still be proven contravariantly/covariantly. Runtime scope
containment remains shape confinement, not a replacement for value-type
admission at the selected operation.

The extended Family variance/certification test passed (7/7), proving
finite whole-Pack singleton scope, non-expansion, and mixed mandatory
prefix with an open positional remainder. All 14 Surface Pick and all 31
type-relation unit tests passed on the rebuilt library. Source-backed
and source-free integration fixtures cover ground and generic finite and
open Pack restrictions, repeated exact narrowing, excluded shape
rejection, original authority retention, and a hostile finite-scope
widening. Both final integration tests passed (2/2), including source-free
installation and execution, and the hostile portable finite-domain widening
was rejected. Core test compilation succeeded after explicitly rejecting
legacy anonymous/named rest modes. All 52 focused semantic unit tests
passed; the previous checkpoint's 29 surface tests also passed.

Remaining work: cross-package partial capture authentication, general
suffix intersections, abstract correlated argument products, generic
artifact recipe authentication, runtime descriptor parity, and REP-07.6
source-owned executable rest stubs. Whole-Pack shape confinement does not
by itself establish dynamic value-contract admission against a narrowed
source protocol.

### REP-07.5-H continuation: declared rest descriptor reflection

The canonical descriptor planner, runtime plan and inverse projector now
retain exact RestKind and RestContractDescriptor roles for monomorphic
callable types. Pack-valued elements remain distinct from whole-lane Pack
contracts. The projector validates declaration layout, fixed labels and
lane shape before constructing a declared SelectorDomain; legacy wildcard
patterns cannot be upgraded to declaration authority. The runtime surface
reifier emits one RestSurfaceEntry per arm (the existing Universe record
has a singular declaration field). Projection regroups the entries by
declared domain while retaining the individual arm flags and presence.
The Universe descriptor schema is unchanged.

Nominal method tables and class surface reflection enumerate frozen typed
rest arms without reflecting the widened head or duplicating arms from
the exact dictionary. Inherited alias metadata resolves through its
frozen leaf. SurfaceDescriptor.resolve retains exact-entry precedence,
specializes each compatible declared arm using the shared semantic rest
specializer, and preserves its declaration origin. An incompatible
concrete Pack shape is not resolved; distinct overlapping declaration
domains are not guessed. Projectable rest-bearing descriptor subtyping
uses the shared semantic relation instead of comparing legacy patterns.
Generic callable descriptors, unresolved lane products and unsupported
legacy forms still fail closed rather than manufacturing authority.

Verification: the focused declared-rest descriptor round trip passed;
the complete reflection conformance integration suite passed (13/13),
including the new split/complete relation, multi-arm resolution and finite
Pack specialization regression. Both the existing getter/rest artifact
test and the new declared-rest reflection source-free package test passed.
The broader descriptor projection group initially passed 6/7; its metadata
census reported a non-equivalent Base node 2460 / overlay node 563.
An isolated census rerun after the Universe fingerprint refresh passed.
The initial parallel-run failure was not reproduced or independently
diagnosed; improved source/projected-node assertion diagnostics remain.
No aggregate all-green projection suite is claimed.

Remaining reflection boundaries include generic and receiver-specialized
nominal descriptors, abstract/bodyless rest inventory, recursive surfaces,
exact-entry flag granularity and comprehensive descriptor identity
acceptance. No persisted schema or ABI bump. REP-07.6 source-owned
executable interception stubs remain gated on authenticated source
argument/result contracts and distinct source/target rest materialization.

### REP-07.6-A continuation: reusable runtime rest-arm specialization

The runtime typing layer now owns `specialize_runtime_rest_arm` in
`telos-core/src/typing/rest_specialization.rs`. It imports the runtime
signature using `RuntimeTypes`, invokes the shared semantic
`specialize_declared_rest_arm` kernel, and reifies the exact fixed-only
signature in an append-only overlay type transaction. It preserves the
original arm's routability and finality and commits only successful
specializations. The typed outcomes distinguish outside-domain,
incompatible capture, invalid declaration, and unavailable evidence.
`SurfaceDescriptor.resolve` is the first consumer; incompatible captures
remain definite exclusions, while unavailable/invalid products fail closed.

A latent semantic lane validation gap was also repaired in
`telos-semantic/src/types/row.rs`: a single-lane whole-Pack operand with
opposite-lane fixed elements or an open opposite remainder is malformed,
even if an empty exact invocation would not exercise that lane. This
prevents successful specialization from authenticating an impossible
physical capture contract.

Verification at this checkpoint:

- Initial `env RUSTFLAGS='' cargo check -p telos-core` passed.
- After the semantic lane repair, the fresh core library test build and
  `typing::rest_specialization::tests` passed (3/3). Coverage includes
  positional, labeled, split and complete capture, empty captures, raw
  fixed-label order, finite Pack arity mismatch, Pack-valued elements,
  stable arm flags/handles, malformed domains and opposite lanes, an
  unresolved Self lane operand, and an unavailable runtime handle.
- `git diff --check` passed on the isolated implementation paths.
- Fresh serial descriptor projection suite passed (7/7), including
  the previously inconsistent metadata census, after the producer
  fingerprint triggered a Universe artifact refresh. The historical
  parallel census failure remains undiagnosed.
- Fresh serial reflection conformance integration suite passed (13/13),
  including declared-rest multi-arm specialization and exact capture layout.
- Fresh source-free `declared_rest_surface_reflection_from_artifact`
  passed (1/1), with the current core test binary. No regenerated
  Universe artifact is included in this commit.
- Logs: `/tmp/telos-rep076a-unit2.log`,
  `/tmp/telos-rep076a-descriptor.log`,
  `/tmp/telos-rep076a-reflection.log`,
  `/tmp/telos-rep076a-artifact.log`.

Next: REP-07.6-B/C/D/E remains an executable publication and admission
boundary, not a rest-syntax change. The existing
`activate_rest_method_as_with_environment_at_site` and
`activate_rest_world_binding_as_with_environment_at_site` already bypass
ordinary rest materialization for `MethodKind::ProxyStub`. Reuse that
raw-window activation path with source-owned domain identity and
authenticated source declaration layout rather than deriving layout from
T. The existing class rest index admits one declaration per base; fail
closed on multiple incompatible source domains under one base until a
richer publication product exists. Generated source rest arms must be
published in the runtime behavioral hierarchy and reflection (the
nominal rest projection currently skips generated proxy methods).
Checked/site contract consumers in `route_reflection.rs` and
`argument_templates` in `typing/arm_contract.rs` must use exact
specializations of source-owned arms, not unspecialized rest formals.
Creation must authenticate target coverage under the creator's viewer;
source authority and target executable selection remain independent.
Do not remove the current structural rest synthesis/admission gates
until these products exist end to end.

REP-07 is open. No symbolic Proxy, Family value-admission, transformation,
stacking, linked-package, or package acceptance is claimed by this
checkpoint. No persisted schema/ABI changes.

### REP-07.6-B continuation: symbolic Proxy source certification

`telos-core/src/typing/proxy_surface.rs` now certifies required
declaration-owned symbolic source entries. A certificate retains the
original runtime callable arm and the independently computed effective
selector domain for that arm. It grounds the published signature in an
empty environment, imports both original and grounded forms through
`RuntimeTypes`, requires semantic identity and proper parameter/result
types, and derives the effective domain using
`effective_declared_rest_arm_domain`. Grounding does not authorize a
different normalized promise. Element and whole-lane Pack roles remain
distinct; finite shape authority does not become an open envelope.

The first publication model rejects recursive source roots, legacy
patterns, non-routable or unavailable required arms, overlapping
declaration envelopes (including optional rest entries), reserved root
operation intersections, and multiple required domains under one
base. The latter restriction reflects the current single rest binding
per base in the dispatch world. A required exact shadow is admitted
only if all its arms are routable, grounded and match the exact fixed
parameter layout; optional or unavailable shadows reject certification
rather than falling through to broader rest authority. Optional-only
rest entries produce no stub authority.

`VM::certify_structural_proxy_rest` uses
`reflected_value_membership_with_viewer` for the complete source
surface against the actual target under the retained creator module
viewer. Both definite mismatch and unavailable proof reject creation.
This is the existing semantic structural coverage relation, not a
target-base lookup, and the certificate has no target method handles.
The synthesis path now invokes this check before generated class
allocation. Nonempty certificates remain explicitly gated until
executable publication and source argument admission are connected.

Verification:
- `env RUSTFLAGS='' cargo check -p telos-core` passed on the initial
  certification integration; the subsequent fresh library test build
  compiled the final exact-shadow and test additions.
- `typing::proxy_surface::tests` passed 3/3. The initial run had a test
  fixture error: it treated method `toString()` as the reserved getter
  `toString`. The corrected test uses a rest domain containing the
  reserved method `doesNotUnderstand(_)`.
- `symbolic_proxy_certifies_complete_target_contract_not_just_base_name`
  passed 1/1. An open positional Int source is covered by a complete
  Any target; a narrower String target and a broader rest target with
  an incompatible exact String shadow both fail certification.
- Fresh serial typed interception integration group: 40 passed,
  7 failed, 1 ignored (48 selected). The exact/nominal/structural
  explicit-source Proxy, ordinary stacking, and existing rest-backed
  checked-send fixtures passed. The generic Weave for-loop fixture
  (`generic_weaver_for_loop_preserves_surface_across_zero_and_multiple_layers`)
  failed at the two-layer deposit with "value does not satisfy the
  selected interception contract"; isolated rerun reproduced it.
  Six transforming-proxy fixtures failed before execution with
  `type-test.unresolved-subject-type`:
  `transforming_proxy_forwards_handler_evidence_through_generic_wrapper`,
  `transforming_proxy_grounds_aliased_transform_through_generic_wrapper`,
  `transforming_proxy_grounds_symbolic_higher_kinded_transform_through_generic_wrapper`,
  `transforming_proxy_reduces_structural_alias_transform_through_generic_class`,
  `transforming_proxy_rejects_site_only_mixed_result`, and
  `transforming_proxy_returns_the_selected_exposed_arm_result`.
  None reported the new symbolic certification/publication errors.
  No prior-checkpoint baseline was rebuilt; these failures remain open
  and are not attributed to a specific earlier change. The complete
  interception gate is not green.
- `git diff --check` passed. No persisted schema/ABI changes.
- Logs: `/tmp/telos-rep076b-unit2.log`,
  `/tmp/telos-rep076b-target.log`,
  `/tmp/telos-rep076b-interception.log`,
  `/tmp/telos-rep076b-weaverloop.log`.

Next: REP-07.6-C/D/E. Retain a declared source-domain identity in the
generated stub specification; use the canonical encoded domain in the
class cache key, distinct from the runtime declaration spelling.
Authenticate a shared source physical layout before using the existing
rest index. A generated ProxyStub receives the raw exact invocation
window; it must not execute that layout's Pack reshape. For the first
executable slice restrict publication to monomorphic ordinary positional
rest with fully open effective shape and shared physical coordinates.
Leave whole-Pack restricted envelopes, incompatible multi-arm physical
layouts, generic/recursive products, transformations and stacking
blocked until their corresponding products are authenticated.

Consume the certificate in synthesis rather than copying the target
signature; publish its source-owned arms in runtime behavioral projection
and nominal reflection. Specialize each viable declared arm for the
incoming selector with the REP-07.6-A helper, retaining the distinction
between definite exclusion and unavailable evidence. Update the
checked/site/argument-template consumers as necessary. Only after the
raw-window path, complete source-arm admission and independent target
activation have positive and hostile regression coverage should the
publication gate be removed.

REP-07.6-B certifies source/target coverage but does not enable symbolic
execution; REP-07 remains open. No claim of Family value admission,
generic/linked-package acceptance or Weave package readiness.

### REP-07.6-C continuation: source-owned symbolic stub publication

Generated structural Proxy class publication now distinguishes the canonical
encoded declared rest-domain identity in `ProxyTypeKey.shape` from the
physical declaration spelling in the installed `MethodObject`. A new
`ProxyStubRuntimeSpec.exposed_rest_domain` retains the source declaration
envelope alongside every original source arm, without target method or
callable identity. The existing exact dictionary and rest-family index are
populated using the source-derived `Signature` and `RestLayout`.

The first internal publication slice is ground, ordinary, open positional
element/unconstrained rest with identical physical capture coordinates across
all arms. Fixed positional prefixes and trailing fixed labels are supported.
Restricted effective domains, whole-Pack lane operands, labeled/complete
source rest, and transforming publication remain gated. Preflight requires
all symbolic identities and their required exact shadows in the cache key;
an omitted exact shadow must not be reopened by a broader fallback.
Unknown symbolic key entries and target-owned handles are rejected.

Runtime behavioral projection imports the generated source arms and
authenticates their domain against the published physical layout. Nominal
surface reflection emits one declaration descriptor per source arm, with
source finality/routability and no target origin; exact resolution uses the
existing descriptor specialization path. Neither path reconstructs the
promise from T.

Verification:
- Initial cargo check passed; the final fresh library test build compiled.
- Final serial `symbolic_proxy` filter: 2 passed, 0 failed. Covers multiple
  source arms, source positional layout versus target complete capture,
  target-independent class cache identity, structural membership,
  descriptor resolution, missing-domain and missing-exact-shadow rejection,
  fixed prefix/label coordinates, restricted and lane-contract rejection,
  transforming publication rejection, and fail-closed activation.
- Earlier serial `vm::proxy::tests`: 3 passed, 1 failed. Existing
  `generated_proxy_membership_observes_installed_routes_not_source_identity`
  failed its external-view membership assertion (NotMember vs Member).
  No baseline rebuild was performed, so the failure is not attributed to
  an earlier change or to this tranche. The previous seven typed
  interception failures remain unresolved; that group was not rerun here.
- `git diff --check` passed. No persisted schema/ABI change.
- Logs: `/tmp/telos-rep076c-check.log`,
  `/tmp/telos-rep076c-publication.log`, `/tmp/telos-rep076c-proxy.log`,
  `/tmp/telos-rep076c-symbolic.log`.

Public synthesis still rejects nonempty symbolic certificates, and
`activate_proxy_stub` explicitly rejects a symbolic stub before delivery.
The class publication product is exercised through internal VM fixtures only.
REP-07.6-D/E must consume the certificate in source-arm admission, specialize
against exact raw selectors, update the argument/site/checked route consumers,
then connect public synthesis and raw-window activation. Verify exact-shadow
precedence, full tuple admission, unavailable evidence, independent target
selection, and proceed/result boundaries before removing either gate.
REP-07 remains open.

### REP-07.6-D continuation: exact source-arm admission

The interception source route now resolves exact shadows first and otherwise
specializes all routable arms of a unique required declared rest domain
against the exact incoming selector. Legacy patterns, incomplete exact
shadows, optional or overlapping symbolic entries and invalid/unavailable
specializations fail closed. A definite incompatible capture shape alone
excludes an arm. Existing whole-tuple membership and unique-least selection
consume the specialized physical argument types; the descriptive Site join
never authorizes an otherwise excluded tuple.

The shared `VM::structural_proxy_stub_arms` boundary authenticates
generated source rest metadata against its retained row and refuses a rest
handle at an exact-shadow selector. Checked arm selection, site-contract
projection and argument templates consume its specialized arm set. Empty
symbolic shape admission is distinct from a missing non-structural method.
Single-arm templates retain fixed observations separately from specialized
rest elements; multi-arm templates still require whole-arm admission and
do not approximate correlated contracts by independent unions.

The VM fixture captures a real Invocation over a broader complete-rest
target using the positional source. Its original raw selector and arguments,
source Int argument/result contracts and independent complete-rest target
method are verified. A mixed Int/Bool tuple is denied even though T accepts
Any. Tests additionally cover empty captures, finite-lane shape exclusion,
unresolved and unroutable arms, optional/incomplete exact shadows, source
specificity, excluded labels, source site contracts, rest handle shadow
rejection, and fixed versus captured template observations.

Verification on final fresh test binary:
- `cargo check -p telos-core` passed on initial integration; final library
  test build compiled.
- `vm::interception::tests`: 10/10 passed.
- `symbolic_proxy`: 2/2 passed, including actual Invocation capture.
- `typing::proxy_surface::tests`: 3/3 passed.
- `typing::rest_specialization::tests`: 3/3 passed.
- `git diff --check` passed; no persisted schema/ABI change.
- Initial fixture compilation needed an explicit RuntimeAccessOrigin import;
  the kernel-only VM lacked canonical nominal metadata for specialization.
  Corrected fixture loads Universe through ProgramCompiler/VM::new.
- Logs: /tmp/telos-rep076d-check.log,
  /tmp/telos-rep076d-capture.log, /tmp/telos-rep076d-interception.log.
- Previous seven integration failures and nominal generated membership
  failure are not resolved; broader suites were not rerun in this tranche.

Public symbolic synthesis and generated stub activation remain gated.
Next REP-07.6-E: wire certified domain keys into synthesis, preserve exact
required shadow publication and creator-view coverage, reject unsupported
transforms/stacking, authenticate the actual generated stub against the raw
selector before delivering. Exercise guest-language creation, direct and
Dynamic sends, empty and nonempty rest, fixed trailing labels, independent
target packing, checked/proven site keys, then Proceed replacement and
result checks (REP-07.6-F). Do not relax generic binder authorization or
the public gate for unsupported source shapes. REP-07 remains open.

### REP-07.6-E continuation: public symbolic positional Proxy activation

Public ordinary Proxy synthesis now consumes the certified source-domain
keys alongside exact source keys. Required exact shadows use the existing
authorized exact lookup; symbolic entries are preflighted for supported
source layout and full creator-view target coverage on every creation,
including generated class cache hits. The generated key is canonicalized
and never retains the wider target's method handles for structural S.

Activation authenticates the installed symbolic stub against the actual
exact selector, source arm set and raw argument window before delivery.
It passes the original caller operands and send-site evidence to the
existing capture kernel, which admits the complete source tuple before
independent target route resolution. The supported monomorphic symbolic
rest stub supplies fixed empty G, not target-inferred generic authority.
Ordinary complete-rest target reshaping is still performed by the target
activation path, never by the generated positional source stub.

Two guest-language fixtures now execute through public Proxy<S> creation
and real Intercept handler delivery with proceed():
- `symbolic_positional_proxy_preserves_source_and_raw_arguments`: empty,
  multi-element and checked Dynamic sends, fixed positional prefix and
  trailing required label, wider complete-rest target Pack sizes, rejection
  of wrong element/fixed types and unauthorized/missing labels before
  handler or target execution. Six admitted calls produce exactly six
  handler and six target activations.
- `symbolic_positional_proxy_exact_shadow_owns_selector`: Bool exact
  source shadow owns collect(_); Int rest handles other shapes. Target
  independently selects its broader exact versus complete-rest body.
  Checked exact calls work and the Int one-argument call is denied;
  three admitted calls produce exactly three handler/target activations.

Final focused verification (fresh integration and unit builds):
- Guest symbolic fixtures: 2/2 passed.
- Internal symbolic Proxy publication/capture: 2/2 passed.
- VM interception unit tests: 10/10 passed.
- Existing exact structural Proxy regressions: 2/2 passed.
- git diff --check passed; no artifact/schema/ABI changes.
- Direct-binary broad regression run was interrupted after its first
  Universe-backed fixture ran unusually long; standard Cargo invocations
  completed successfully. The previous seven integration failures and
  nominal generated membership failure remain unresolved; neither full
  suite was rerun.
- Logs: /tmp/telos-rep076e-guest.log, /tmp/telos-rep076e-expanded.log,
  /tmp/telos-rep076e-shadow.log, /tmp/telos-rep076e-unit.log,
  /tmp/telos-rep076e-interception.log, /tmp/telos-rep076e-exact.log.

This enables only the previously certified ground, open positional
element/unconstrained source publication slice. Unsupported source
layouts, restricted whole-Pack captures, symbolic transformations and
symbolic-on-generated-target stacking remain explicitly gated. Generic
source binders and generic target route inference are not enabled by
this symbolic slice. The public guest tests cover ordinary proceed() but
not hostile replacement packs, escaped continuations, live result
refinement or checked caller-result failure specific to symbolic routes.

Next REP-07.6-F: verify pinned source argument/result contracts through
proceed(with:), forward(to:with:), repeated and escaped continuations,
independent exact/rest target reselection and target result refinement,
checked result boundary diagnostics with the actual caller selector,
and negative forged or widened replacement cases. REP-07 remains open.

### REP-07.6-F continuation: pinned resumption and result boundaries

Fixed WORLD-PROOF-STABLE for rest-backed continuations. The lease retains
an exact selector, but rest publication uses the declaration selector.
Previously the direct selector equality test missed an admitting rest
replacement. Publication now checks affected target ancestry, same method
family and RestLayout admission of the retained exact selector before
requiring the candidate result to refine the lease result under fixed G.
The guard is deliberately conservative: it does not prove that an exact
shadow, a more-derived override or an incompatible value contract would
prevent selection of an otherwise shape-admitting rest candidate.
Non-admitting layouts and unrelated families are excluded. No persisted
schema or ABI changes.

The expanded internal symbolic fixture verifies real continuation lease
acquisition, rejection of an incompatible complete-rest publication,
unchanged world generation and binding on rejection, compatible result
publication and unrelated/non-admitting declaration exclusion. A synthetic
host publication with a widened result override (before lease acquisition)
exercises live target reselection and pre-activation result refinement;
restoring the original binding permits the same Invocation to proceed.
An escaped Int-arm continuation rejects a String tuple that a separately
captured Invocation admits via another source arm, and remains usable
with its original Int tuple after rejection.

New guest regressions:
- `symbolic_positional_proxy_replacement_and_escaped_proceed`: typed
  proceed(with: inv.arguments), escaped replay, replacement Pack and
  forward(to:with:) to an independently shaped positional target.
  Wrong element/fixed values, arity, label, incompatible forward target
  and wrong forward replacement are denied. Three successful hidden
  target activations and one alternate target activation; no extra hits.
- `symbolic_positional_proxy_checked_result_preserves_exact_selector`:
  source Int | String, target String, checked caller expects Int.
  Arm::Result retains source authority and caller gets structured
  TypeError(Result(collect(_,_))) with exact selector, expected Int and
  actual String.

Final verification:
- Internal symbolic Proxy unit tests: 2/2 passed.
- VM interception unit tests: 10/10 passed.
- Guest symbolic positional Proxy tests: 4/4 passed.
- git diff --check passed. Fresh compilation and Universe refresh succeeded.
- Initial replacement fixture used an arithmetic expression involving
  positional rest items.size that the semantic checker rejected with
  type.return.mismatch. Simplified the alternate body to head * 100;
  the final fixture verifies different target layout and forwarded values
  without depending on this unrelated expression typing issue.
- Logs: /tmp/telos-rep076f-pinned.log, /tmp/telos-rep076f-interception.log,
  /tmp/telos-rep076f-final-guest.log.
- The previously reported seven integration failures and nominal generated
  membership failure remain unresolved; full suites not rerun.

Next REP-07.6-G: extend source-owned symbolic publication/activation to
transforming and stacked proxies without target-derived arm metadata or
double result mapping. Revisit physical source layout coverage beyond
open positional element capture; preserve exact shadows, source-owned
generic authority, independent target selection, and per-layer pinned
result contracts. H and REP-07.7 remain open.

### REP-07.6-G continuation: ordinary and result-mapped symbolic composition

Ordinary symbolic stacking now consumes the generated target's exposed
behavioral contract through the same complete source coverage proof used
for a non-generated target. The target's own stub performs its independent
source admission and handler delivery; neither layer copies the other
layer's hidden method handles. A narrower outer Int source wraps an inner
Int | String source over an Any complete-rest target. The guest trace
12534 proves outer-enter, inner-enter, target, inner-exit, outer-exit.
A Dynamic String send to the outer proxy is denied without changing the
trace; the inner proxy independently accepts the String.

Result-only transformations (identity FA) now support ground positional
rest declarations with one source arm per domain. Mapped stubs retain the
certified original source arms separately from their exposed mapped arms.
The shared exact specialization boundary authenticates against the original
declaration, then specializes the exposed contracts for reflection and
target admission. Publication uses the common structural result mapping
kernel for exact and rest arms, preserves all parameter/role/flag metadata,
and requires the mapped symbolic callable to remain ground. Class cache
identity includes the closed FR. Public creation still checks the canonical
handler and identity argument-map evidence. No persisted schema/ABI changes.

Structural site fallback preserves the individual source arm results
before joining them. FR<A | B> for one union-returning arm is not generally
FR<A> | FR<B>. A compiler-projected exposed Site remains already mapped;
an unprojected structural Site maps the retained arm results exactly once.
The nominal fallback still uses its existing union-member approximation.

The transforming guest fixture verifies direct Pair<Int>, ordinary
interception over the mapped source, two result-transforming layers
(Pair<Pair<Int>>), and a single union-returning source arm mapped to
Pair<Int | String>. A host-originated send without compiler-projected
Site evidence exercises the latter mapping fallback. It returns the
expected pair. The original target executes through its independently
selected complete-rest body in each case.

Verification:
- cargo check -p telos-core passed on the initial mapped integration;
  final fresh unit and integration builds succeeded.
- Guest symbolic positional Proxy suite: 6/6 passed.
- Internal symbolic Proxy suite: 2/2 passed.
- VM interception unit tests: 10/10 passed.
- git diff --check passed. Universe refresh succeeded.
- Initial transforming fixture used public field shorthand but initialized
  the wrong storage names; fixed with explicit private storage and getters.
  A test-only access to the private VM stack was removed in favor of the
  public send API. Final fixture passes.
- Logs: /tmp/telos-rep076g-stack.log, /tmp/telos-rep076g-transform2.log,
  /tmp/telos-rep076g-final-guest2.log, /tmp/telos-rep076g-unit.log,
  /tmp/telos-rep076g-interception.log.

Remaining restrictions: mapped multi-arm rest entries are explicitly
rejected until mapped-domain specificity is proved; non-identity FA
remains unsupported. Labeled/split/complete source publication and restricted
whole-Pack lanes are still gated. Generic and linked/Family coverage
remain open. Mixed transformed exact-shadow combinations, malicious
mapped handler returns, source-free transformation and deeper stacks are
not exhaustively tested here. Prior seven integration failures and nominal
generated membership failure were not rerun/resolved.

Next: extend the source-owned publication slice to the remaining physical
rest layouts and finite/open lane roles, then REP-07.6-H generic, linked
artifact and Family/reflection integration. Do not claim full REP-07.6-G
acceptance beyond the verified single-arm result-only transformation and
ordinary positional stacking slice; REP-07 remains open.

### Next: REP-07.5 source-owned symbolic selector domains

REP-07 is **not** closed. The next steps are:

1. REP-07.5: finish abstract/correlated cross-layout coverage and remaining
   unrepresentable symbolic Pick intersections. Preserve declaration-owned
   independent positional/labeled domains, exact/rest precedence, and
   optional/unknown exclusions. Extend the verified source-free typed-rest
   path to generic and cross-package inherited routes, and finish runtime
   reflection parity before granting
   executable authority to those domains.
2. REP-07.6: synthesize source-owned stubs and select complete source-arm
   argument contracts; validate the target supports the selected domain,
   but never copy the wider target signature as the source's authority.
   Preserve fail-closed behavior of `structural_proxy_stub_shape`,
   `structural_proxy_contracts`, and descriptor projection until these
   products exist end to end.
3. REP-07.7: test empty/nonempty positional, labeled, split and complete
   captures, Pack-valued elements versus whole-Pack lanes, exact/rest
   precedence, optional/unopened-lane rejection, widened targets, and
   source-free package loading. REP-08/09/10/14 remain open.

## Mandatory next gate

Because the Universe callable ABI changed, refresh the local toolchain and
canonical Universe artifact before interpreting package failures:

```sh
packages/weave-composable-api/scripts/probe.sh tools
packages/weave-composable-api/scripts/verify.sh
```

The first command rebuilds Archon/Telos and runs the canonical Universe
`ensure` path. The second now includes both:

```text
proxy_creation --run
direct_transforms --run
```

in addition to package check/tests/examples/bench compile validity and the
negative attribute probes.

The explicit-S Proxy fixture gate is green. Before starting another major API
slice, run the package-specific verification below and repair any failures in
`weave-composable-api`; do not treat the primitive fixture result as package
acceptance.

## Layered composition boundary

Do **not** add layered `weave(target, layer...)` overloads yet.

Once the explicit-S Proxy gates are green, implement direct behavior-preserving
composition conservatively, beginning with one and two layers (fixed arities are
acceptable). Preserve:

```text
weave(target)                  == target
weave(target, outer)           == outer(target)
weave(target, outer, inner)    == outer(inner(target))
```

Each layer must be an actual explicit-source ordinary Proxy; the composition
helper must not add a façade proxy. Keep the compatibility builder until direct
composition matches its call order, behavior, generated surface, error
propagation, fresh-attachment semantics, and explicit shared-resource behavior.

## Verification status

Primitive ordinary Proxy verification is current as recorded above. No current
`weave-composable-api` package verification result is recorded. In particular,
this status does **not** claim:

- `archon check` success for `weave-composable-api`;
- package runtime or transformations test success;
- direct-transform runtime success;
- layered `weave` readiness.

Record exact commands and results here and in
`packages/weave-composable-api/docs/HANDOFF.md` after the focused gates run.

---

## REP-07.6-G.1 / G.2 / G.3: Shared runtime structural layouts, labeled, split, and complete symbolic proxies

Added boxed rest-only stub metadata (`ProxyRestStubSpec`) and generalized symbolic proxy publication, exact-selector admission, raw-window capture, ordered fixed+labeled Pack packing, target-layout packing, and single-arm runtime rest-specialization batching across `Positional`, `Labeled`, `Split`, and `Complete` rest modes.

### Modified runtime and semantic glue
- `telos-core/src/method/object.rs`, `telos-core/src/method/mod.rs`: introduced `ProxyRestStubSpec { domain, effective_domains, source_arms }` on `ProxyStubRuntimeSpec::rest`.
- `telos-core/src/typing/relation.rs`, `telos-core/src/typing/rest_specialization.rs`, `telos-core/src/typing/proxy_surface.rs`: added `RuntimeTypes::new_lazy` (`preintern_all_parameters = false`), domain containment short-circuiting, and single-transaction batch `specialize_runtime_rest_arms`.
- `telos-core/src/typing/arm_contract.rs`: fixed fixed-label vs rest-capture boundary checks via ordered fixed prefix slot counts instead of unordered slot set lookup.
- `telos-core/src/vm/proxy.rs`: generalized `structural_proxy_rest_signature` across all four `RestMode` layouts; forwarded pre-specialized source arms at activation.
- `telos-core/src/vm/interception.rs`, `telos-core/src/vm/send.rs`: ordered labeled slot extraction in `selector_pack_arguments`, single-pass specialization reuse in `begin_interception_delivery` -> `capture_intercepted_call_inner`, and selector/type context on boundary `Unavailable` diagnostics.
- `telos-core/src/primitive/route_reflection.rs`: updated stub rest metadata accessors.

### Focused verification (`REP-07.6-G.1` / `G.2` / `G.3`)
- `env RUSTFLAGS='' cargo check -p telos-core`: passed.
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --lib typing::rest_specialization::tests`: 3 passed, 0 failed.
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --lib typing::proxy_surface::tests`: 3 passed, 0 failed.
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --lib symbolic_proxy`: 2 passed, 0 failed.
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --lib vm::interception::tests`: 10 passed, 0 failed.
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --test core language::typed_interception::symbolic_ -- --nocapture --test-threads=1`: 8 passed, 0 failed (including `symbolic_labeled_proxy_preserves_source_and_raw_arguments` and `symbolic_split_and_complete_proxy_cross_layout_execution`).

*(Note: in `symbolic_split_and_complete_proxy_cross_layout_execution`, `LabeledTarget::collect` uses `PackHelper.sumLabScored(items.labeledView)` rather than `items.labeledSize` due to the pre-existing `Pack` size typing defect tracked separately under Section 11.4 / Phase 4.)*

---

## REP-07.6-G.4: Whole-Pack contracts (`R::Lane`) and effective-domain confinement

Lifted the `arm.effective_domain != *domain` and `RestValueKindRef::Lane` gates in `telos-core/src/vm/proxy.rs::structural_proxy_rest_signature` while enforcing that an arm's effective domain never opens a rest lane absent from its declaration envelope. Enforced `ProxyRestStubSpec::effective_domains` on `Method` / `Family` rest lookup (`telos-core/src/vm/send.rs`: `method_rest_admits_selector` across `lookup_exact_family_binding`, `activate_bound_method_family`, and `lookup_conditional_family_override`).

### Focused verification (`REP-07.6-G.4`)
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --lib symbolic_proxy -- --nocapture --test-threads=1`: 2 passed, 0 failed (updated `symbolic_proxy_publication_layout_is_derived_from_source` to verify `R::Lane` publication and reject widened effective lanes).
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --test core language::typed_interception::symbolic_ -- --nocapture --test-threads=1`: 9 passed, 0 failed (added `symbolic_whole_pack_proxy_enforces_effective_domains_and_lane_roles` covering empty, finite positional, finite labeled, open positional, open labeled, complete whole-Pack, and `R::Element` vs `R::Lane` contrast plus `methodFor`, `surface.resolve`, and dynamic send negative checks).

---

## Section 11 Broad Regression Remediation

Diagnosed and repaired the two runtime/semantic root causes behind the Section 11 broad-suite failures:

1. **Nominal `ProxyStub` behavioral surface projection (`telos-core/src/typing/relation.rs`)**:
   - In `RuntimeBehavioralHierarchy::behavioral_surface_for_class`, nominal `ProxyStub` methods (`exposed_arms: None`) were dropped because the enclosing generated `Proxy<Target>` class has no nominal `DeclarationId` and its superclass chain (`Proxy<Target> -> Object -> Any`) does not include the source declaration owner.
   - Passed `proxy_source = spec.source_surface` into `lower_binding` (unwrapping `RuntimeOverlayTypeNode::SurfaceOf` layers when present) so nominal exact and rest stubs specialize the callable's declaring owner from `source_surface` while preserving strict visibility/route checks and keeping `unprojectable_owner` enforcement for non-proxy methods.
   - Repaired `vm::proxy::tests::generated_proxy_membership_observes_installed_routes_not_source_identity` and `language::typed_interception::generic_weaver_for_loop_preserves_surface_across_zero_and_multiple_layers`.

2. **Multi-arm structural surface route resolution (`telos-semantic/src/checker/context.rs`)**:
   - After commit `0b9577f46` projected all arms of a nominal multi-arm route (e.g., `Builder::build(_)`) onto `Builder::Surface`, `resolve_surface_row_target` still returned `ResolvedDispatchResult::Ambiguous(candidates)` whenever a structural surface entry had `> 1` arm, lowering sends on `TransformedSurface<Builder::Surface, ...>` to `UnknownReason::DynamicMessageSend` without emitting an ambiguity diagnostic and causing `type-test.unresolved-subject-type` in downstream `let observed: Any = out; observed is ...`.
   - Updated `resolve_surface_row_target` to form and certify a canonical `DeclaredRouteSet` (`form_declared_route_set` + `route_entry_signature`) when `candidates.len() > 1`, falling back to `Ambiguous` only if route formation fails.
   - Repaired all 6 `transforming_proxy_*` failures.

### Verification summary
- `vm::proxy::tests`: **4 passed, 0 failed**.
- `language::typed_interception`: **56 passed, 0 failed, 1 ignored** (`emit_production_interception_traces`).

---

## REP-07.6-G.5: Multi-arm transforming symbolic proxies, result monotonicity, and `RouteHead` checked entry

Implemented multi-arm transforming symbolic/nominal proxy specialization, 1:1 exposed/source arm alignment (`SelectedMappedArm`), arm-wise site union preservation (`FR<A> | FR<B>` without collapsing `FR<A | B>`), synthesis-time result monotonicity checks, and `Checked` entry handling for nominal `RouteHead` / multi-arm structural `ProxyStub`s:

- `telos-core/src/typing/rest_specialization.rs`: extracted `specialize_one_arm_in_tx` and added `specialize_runtime_rest_arm_pairs` to specialize `(exposed, source)` rest arms together under `effective_domains` in one lazy `RuntimeTypes` adapter and one overlay transaction, preserving strict 1:1 alignment.
- `telos-core/src/vm/interception.rs`:
  - Added `PreSpecializedProxyArms` (`Source` vs `Mapped { exposed, source }`), `selected_exposed_result` on `StructuralProxyRoute`, `structural_proxy_stub_arm_pairs`, and correspondence-aware `select_mapped_structural_proxy_arms`.
  - Updated `structural_proxy_route_with_arms` (direct and rest mapped paths), verified `selected_exposed_result` agrees with `ground_transformed_result(transform, arm_key)`, and extended `surface_route_site` to return individual nominal arm results (`site_arm_results`) for `mapped_route_result`.
- `telos-core/src/vm/proxy.rs`:
  - Lifted `entry.arms.len() != 1` gates in `proxy_type` and `synthesize_proxy`.
  - Added `nominal_route_head_arms` and `verify_mapped_arms_monotone` across structural rest, structural exact, and nominal `RouteHead` transforming stubs so non-monotone result maps fail closed at proxy creation.
  - Passed `PreSpecializedProxyArms::Mapped` in `activate_proxy_stub`.
- `telos-core/src/vm/send.rs`:
  - Extracted `lookup_class_family_binding` and updated `check_checked_entry_arguments` for `MethodKind::ProxyStub` without `method_semantics` (multi-arm structural stubs and nominal `RouteHead` stubs), enabling `Checked` / `Dynamic` sends on multi-arm nominal and structural proxies without spurious missing-metadata errors while preserving structured `TypeError` checks.
- `telos-core/tests/core/language/typed_interception.rs`, `telos-core/src/vm/proxy.rs`, `telos-core/src/vm/interception.rs`: added unit and guest end-to-end coverage (`verify_mapped_arms_monotone_rejects_contravariant_and_accepts_covariant_maps`, `mapped_multi_arm_preserves_index_correspondence_and_arm_wise_site_union`, `symbolic_multi_arm_transforming_proxy_preserves_arm_contracts_layouts_and_stacks`).

### Focused verification (`REP-07.6-G.5`)
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --lib typing::rest_specialization::tests`: **3 passed, 0 failed**.
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --lib mapped_`: **3 passed, 0 failed**.
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --lib vm::proxy::tests`: **5 passed, 0 failed**.
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --test core language::typed_interception -- --test-threads=1`: **57 passed, 0 failed, 1 ignored** (`emit_production_interception_traces`).
- `reflection_conformance`: **13 passed, 0 failed**.
- `execution_family_runtime`: **62 passed, 0 failed**.
- `telos-semantic --test semantic capabilities::surfaces`: **29 passed, 0 failed**.
- **Classified unrelated baseline (`D`) failures**:
  - `telos-semantic --lib static_value::membership::tests::intersection_with_open_factor_retains_decisive_refutation` (`Unknown` vs `NotMember`; pre-existing in clean baseline as noted earlier in this document).
  - `telos-core --test core language::protocol_type_tests::runtime_is_protocol_checks_methods_variance_optionality_exactness_and_narrows_flow` (fixture uses `#open(_)` against `>>`, yielding `expected Selector, got Symbol`).

---

## REP-07.6-H: Generic source authority, receiver specialization, and portable linked artifacts

Implemented generic binder authentication, receiver-specialized source route selection, and portable multi-package artifact validation across structural, nominal `RouteHead`, and transforming proxies:

- `telos-core/src/method/object.rs`, `telos-core/src/vm/proxy.rs`, `telos-core/src/vm/dispatch.rs`:
  - Added `source_binders: Box<[StableCallableRef]>` to `ProxyStubRuntimeSpec`, populated from nominal `MethodKind::RouteHead` arm `method_semantics` (and propagated through stacked proxy layers).
  - Updated `validate_specialized_call` so `MethodKind::ProxyStub` without `method_semantics` authenticates specialization against `spec.source_binders` and fails closed when unowned.
- `telos-core/src/vm/interception.rs`, `telos-core/src/vm/send.rs`:
  - Replaced `ArmSelection::Surface(ClassId)` with `ArmSelection::Surface { class: ClassId, receiver_type: RuntimeTypeRef }`, added `surface_receiver_type`, and routed owner-generic receiver specialization (`fix_route_generics_with_receiver`, `select_instantiated_route_arm_with_receiver`, `route_arm_environment_with_receiver`) through `receiver_type` instead of `target`'s runtime type.
  - Updated `receiver_type_for_method_activation` and `check_checked_entry_arguments` for `MethodKind::ProxyStub` to specialize from `spec.source_surface`.
- `telos-core/src/typing/relation.rs`:
  - Preserved `SurfaceOf(inner)` receiver subject when computing `behavioral_surface_for_class` in `value_satisfies_runtime_surface`.
  - Aligned `RuntimeBehavioralHierarchy::behavioral_surface_for_class` (`is_base -> SurfaceRowTail::Open`) and implemented `TypeHierarchy::inheritance_policy` to match compile-time behavioral surface semantics.
- `telos-core/src/modules/semantic_lowering.rs`, `telos-core/src/artifact/validate.rs`:
  - Strengthened `validate_proxy_handler_sites` to verify `spec.selectors`, `spec.argument_map_identity`, and `spec.transform` presence against checked `CallSpecialization`s in the semantic snapshot (covering both handler-bearing and attenuating proxy creations).
- `telos-core/tests/core/language/typed_interception.rs`, `telos-core/tests/core/execution/artifact_side_tables.rs`:
  - Added `symbolic_generic_source_authority_and_receiver_specialization`, `symbolic_and_generic_proxy_survives_multi_package_source_free_loading`, and `tampered_symbolic_proxy_metadata_is_rejected_across_ten_mutations`.

### Focused verification (`REP-07.6-H`)
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --test core language::typed_interception::symbolic_generic_source_authority -- --nocapture --test-threads=1`: **1 passed, 0 failed**.
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --test core execution_artifact_side_tables::symbolic_and_generic_proxy_survives -- --test-threads=1`: **1 passed, 0 failed**.
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --test core execution_artifact_side_tables::tampered_symbolic_proxy_metadata -- --nocapture --test-threads=1`: **1 passed, 0 failed**.
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --test core language::typed_interception -- --test-threads=1`: **58 passed, 0 failed, 1 ignored** (`emit_production_interception_traces`).
- Broad `execution_artifact_side_tables` earlier run (before `validate.rs` & fixture fixes): 14 passed, 3 failed (the 2 new H.3 tests just fixed/verified above + unrelated baseline `D` failure `execution_artifact_side_tables::structural_surface_type_test_runs_from_artifact` asserting `EXECUTABLE_SCHEMA_V12` vs emitted schema `15`).

---

## REP-07.5 / REP-07.7: Reflection parity, Family audit, and cross-layout acceptance

Audited `Pick` (`telos-semantic/src/types/row.rs`), `Family` confinement (`telos-core/src/vm/send.rs`, `primitive/family.rs`), and reflection parity across receiver-specialized nominal stubs, mapped/transforming stubs, and structural stubs; fixed reflection & receiver-specialized route contract gaps and added comprehensive `REP-07.7` cross-layout and negative-law acceptance coverage:

- `telos-core/src/typing/descriptor_materialize.rs`: updated `reify_callable_signature_with_result_override` to instantiate `result_override` under `handle.specialization_receiver` (`specialize_callable_ref_environment` + `instantiate_type_preserving_unbound`) and convert via `runtime_plan_with_binder` -> `runtime_plan_to_descriptor`, preserving both owner-generic and method-local generic bindings on mapped stub signatures.
- `telos-core/src/primitive/route_reflection.rs` & `telos-core/src/vm/interception.rs`:
  - Exposed `VM::surface_receiver_type` (`pub(crate)`) and added `proxy_stub_receiver_type` (`exposed_arms.is_none()` -> `surface_receiver_type(spec.source_surface)`).
  - Wired `proxy_stub_receiver_type` and stub `result_override` into `Behavior.acquire`, `reify_method_signature`, `dynamic_method_signature`, `route_arm_environment_with_receiver`, `DynamicMethod#invoke`, `build_method_descriptor`, `instantiated_selection_signature`, `resolve_observed_methods`, `instantiate_route_arm_result_with_environment`, and `instantiate_route_arm_contract_with_receiver`.
  - Updated `capture_intercepted_call_inner` / `surface_route_site` to propagate receiver specialization (`ArmSelection::Surface { receiver_type, .. }` and `generated_proxy_source_surface`) so `DynamicMethod#invoke` and unprojected `Proven` sites on receiver-specialized nominal stubs resolve matching site/arm contracts.
- `telos-core/tests/core/language/typed_interception.rs`:
  - Added `symbolic_cross_layout_reflection_and_family_parity` (cross-layout `Pos -> Split` & `Lab -> Complete`, receiver-specialized nominal & mapped `BoxContainer<Int>::Surface` reflection via `TypeDescriptor.surface`, `MethodTable.resolve`, `Behavior.acquire` + `DynamicMethod#invoke`, and `Family<BroadCollect>` + `.restrict<NarrowCollect>()` enforcement).
  - Extended `symbolic_negative_law_matrix_preserves_source_authority_without_entry` (negative law matrix across erased `Opaque` invocations: exact shadow blocking rest fallback, widened positional/labeled domain rejection, argument-type rejection, `R::Lane` empty/finite arity rejection, unexposed selector rejection, and non-monotonicity rejection, asserting target and interceptor counters stay at zero).

### Focused verification (`REP-07.5` / `REP-07.7`)
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --test core language::typed_interception -- --test-threads=1`: **60 passed, 0 failed, 1 ignored** (`emit_production_interception_traces`).
- `env RUSTFLAGS='' RUST_MIN_STACK=33554432 cargo --config 'profile.test.debug=0' --config 'profile.test.incremental=false' test -p telos-core --test core reflection_conformance -- --test-threads=1`: **13 passed, 0 failed**.
