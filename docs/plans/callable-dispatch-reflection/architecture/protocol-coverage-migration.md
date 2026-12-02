# Ratified protocol coverage migration

Status: partially implemented (projection, exact attenuation, internal Family confinement, and monomorphic bound Family typing checkpoints); ratified 2026-11-30 in
docs/spec/lang/dispatch/{surfaces,capabilities,typed-callables}.md.

## Implementation sequence

1. Add compiler-owned Open and Requirements row projections, Universe
   declarations and transparent aliases; canonical concrete and symbolic
   normalization, captured tails, regular recursive rows, route proof
   dependencies, descriptor reification and artifact round trips.
2. Migrate Capability.attenuate to the explicit protocol parameter S and
   the creator-relative T::Surface <: S::Requirements::Open obligation.
   Preserve ordinary subtype proof and certified generated-shape evidence
   separately. Remove the temporary canonical-attenuate-specific subtype
   relaxation in checker/call.rs and reconcile shared helpers in
   types/relation.rs only after the general proof path passes. Preserve
   other callers until their independently ratified semantics are checked.
3. Implement Family.restrict on bound live Family, with a closed certified
   exact/rest scope intersected with the original acquisition; no receiver
   lookup or wider reflective/erased scope. Keep live world dependencies.
   Ensure static and runtime materialization agree. No new restrict API
   on associated, unbound, frozen or Dynamic families in this amendment.
4. Reconcile source telosdoc, generated census and API excerpts, then
   verify focused semantic, compiler, VM and artifact tests.

## Required acceptance evidence

- Seven normalization laws, concrete/symbolic/captured/recursive rows;
  unchanged root base and route contracts; no optional promotion.
- Required exact/rest coverage succeeds with extra source selectors and
  absent optional target entries; missing or incompatible required routes
  fail; ordinary closed subtype still rejects surplus selectors.
- Overlapping optional exact/required rest shapes: certify the actual closed
  result against the declared return type, or reject formation.
- Creator vs Universe lexical viewer; unauthorized proof cannot escape;
  runtime creation without certified evidence fails closed.
- Attenuation and restriction omit extra target authority, preserve reserved
  root rules, reject omitted typed and erased sends, cannot unwrap receiver,
  and preserve live world compatibility.
- Restriction from an already restricted or covariantly viewed Family cannot
  regain omitted scope; reflection and artifacts preserve effective scope.

## Implementation receipt (2026-11-30)

- Open and Requirements are compiler-owned protocol projections with stable
  artifact operation tags 31 and 32. Concrete exact/rest rows and captured
  tails normalize; symbolic projection chains obey all seven tested laws.
  Changed recursive rows remain symbolic pending capture-avoiding unfolding.
- Universe exports OpenSurface, RequirementsSurface, OpenOf and RequirementsOf.
  Protocol remains a marker trait: ordinary associated-type declarations would
  introduce witness obligations and fail canonical Universe publication.
- Capability.attenuate now declares S |= Protocol and
  T::Surface <: S::Requirements::Open, returning S::Closed. Generic obligation
  discharge uses ordinary subtype checking, not an attenuation-specific exception.
- VM exact-selector synthesis fails closed if any certified selector cannot be
  materialized. The generated Universe artifact was refreshed successfully.
- Verification: semantic source regressions 2/2, symbolic/captured row unit
  regressions 2/2, attenuation integration regressions 7/7; cargo check for
  telos-semantic and telos-core test targets and git diff --check passed.

Remaining: recursive normalization, dedicated artifact round-trip and descriptor
checks, full route-level certified result evidence (including optional exact /
required rest overlap), required-rest stub synthesis, and Family.restrict.
Family restriction needs a closed effective-scope representation carried across
runtime activation, reflection, erased calls, static values and serialization;
retaining the original broad pattern alone is not sufficient. The existing
family-specific attenuation helper has not yet been reconciled with the new
projection machinery. No restriction API has been published prematurely.

## Implementation receipt: internal Family confinement

### Landed

- `telos-common/src/selector.rs`: exact/rest declaration-domain containment,
  conservative full-domain inclusion in an acquisition pattern, and a sorted,
  closed `SelectorScope` union. Coverage is lane-sensitive and does not
  manufacture an exact route from overlapping declarations.
- `telos-core/src/heap/object.rs`, `vm/send.rs`: bound values can retain a
  separate effective scope. The internal restriction constructor authenticates
  requested domains against the prior restricted scope, the original pattern,
  and the original acquired inventory (or exact grant). It never looks up the
  hidden receiver or re-acquires authority. Retained witnesses and conditional
  entries preserve their original indices and keys.
- `vm/dispatch_world.rs`: a restricted pattern lease shares the immutable
  acquired member inventory but retains publication dependencies only for
  admitted selectors. The source value keeps its original lease.
- `primitive/family.rs`, `typing/membership.rs`: single-exact restrictions
  reflect the effective selector, not the acquisition pattern. The current
  legacy FamilySpec cannot describe a general closed union: such reflection
  and legacy callable membership fail closed instead of claiming the broader
  capability. This is an internal staging restriction, not the finished API.
- `types/row.rs`, `types/projection.rs`, `types/relation.rs`: shared shallow
  Requirements/tail transformations; the Family proof checks ordinary
  Requirements::Open coverage and the generated required-only closed result.
  Optional exact/rest overlaps that need route specialization are conservatively
  refused at formation; transparent Requirements itself remains valid.
- `core_surface/identity.rs`, `checker/call.rs`,
  `modules/semantic_lowering.rs`, `vm/proxy.rs`: exact attenuation checks
  confineability at both checking and lowering. The VM now looks up exactly the
  certified selectors in one captured world, rejecting malformed, missing,
  inaccessible and rest-backed stub evidence rather than copying a wider
  signature. Ordinary Proxy synthesis is unchanged.

### Canonical Family type migration: next implementation dependencies

1. Current ordinary `&value.selector` acquisition is typed with
   `TypeData::Family(FamilyTypeId)`. Its `FamilyOperationShape` erases the
   selector base. The existing `behavioral_family_protocol_fragment` helper
   in `checker/associated.rs` is used for unbound acquisition, but currently
   treats all members as exact and must be corrected for exact rest
   specialization and symbolic rest pattern intersections before serving as
   the canonical bound representation.
2. Introduce selector-keyed `Family<P>` knowledge for ordinary bound values,
   including across annotations, joins, generics and module boundaries.
   Keep the operation-shape view only as a lowering adapter (and for the
   distinct associated namespace). Migrate `synthesize_family_value_call`,
   getter/setter/subscript paths, contextual callable conversion and
   `family_callable_application_target` to consume the fragment without
   re-searching receiver behavior. Keep denotation as provenance, not the
   sole repository of selector identity.
3. Give restricted scopes a dedicated semantic creation-evidence product,
   including requested ground protocol, certified domains and retained
   routes. Lower through a dedicated authenticated call-site side table
   with artifact validation/materialization; do not borrow the proxy
   evidence slot or pass a user-chosen runtime list to the native.
4. Publish the ratified Universe `restrict<Q>()` API only with the above
   proof/transport and full activation support. The internal
   `VM::restrict_acquired_family` already enforces domain non-expansion;
   route compatibility must still be proven by its semantic caller.
5. Replace the legacy pattern-only FamilySpec reflection projection with a
   closed-scope representation capable of empty, exact-union and symbolic
   rest domains. It must never present the old broad pattern as authority.
6. Extend static Family values/operational evaluation and artifact roots
   to persist the same effective scope and validate its subset relation
   at import. Update runtime descriptor membership and type reification.
   The current static materializer only supports one ordinary public exact
   instance operation and is not yet sufficient for arbitrary restriction.

The internal constructor is deliberately not callable from Telos source until
these dependencies are in place. No new public restriction signature has been
published; no unsupported recursive or rest-backed capability is accepted.

### Verification receipt — internal confinement checkpoint

- Selector-domain containment: 2 passed.
- Semantic coverage and variance: 8 passed.
- Symbolic projection artifact encode/decode/relocation: 1 passed.
- Internal VM restriction, non-expansion, scoped publication lease, and live replacement: 1 passed.
- Capability attenuation integration: 7 passed after Universe regeneration.
- Existing Family runtime regressions (private exact/rest acquisition, empty inventory, live replacement, static exact materialization): 6 passed.
- Total: 25 targeted tests passed; no failures. Full workspace suite not run.

The existing static exact-family regression does not establish persistence of restricted scopes. The source API, dedicated creation evidence, complete reflection, and restricted static materialization remain migration requirements.


### Implementation receipt — canonical bound Family typing (fixed-shape slice)

- Ordinary monomorphic bound acquisitions now publish the canonical Universe
  Family<P> application, where P preserves selector bases, kinds, slots and
  callable contracts. Method-local generic, rest-bearing, parameter-dependent
  and multi-arm routes remain on the legacy representation until their full
  contracts can be represented; no union projection is used as a substitute
  for a multi-arm route.
- Typed method/getter/setter/subscript activation selects a unique required
  exact operation in P and checks arguments against that contract. Acquisition
  denotation is not needed for activation across a typed parameter or module
  boundary. Exact provenance is retained for static evaluation only when the
  recovered selector and signature agree with the visible contract.
- Canonical declaration flags are retained in the protocol fragment, and
  static bound Family shape validation accepts nominal Family<P> with a
  matching closed exact selector inventory.
- ExactFamilyRestriction is a semantic proof product with distinct source,
  promised closed and effective confined fragments plus a certified selector
  scope. Its proof is based solely on the visible Family<P>, not the hidden
  receiver. Runtime inventory authentication remains independently required.
- Regression fixtures now enforce explicit qualified getter-then-call syntax,
  selector-scoped module dependencies, and an explicit Dynamic boundary for
  runtime pattern-mismatch testing.

Verification:
- Semantic/core test-target cargo check: passed.
- Nominal bound Family integration: 3 passed (parameter-boundary typing,
  negative calls, multi-arm guard).
- Exact restriction proof: 1 passed.
- Family semantic invocation corpus: 20 passed after fixture migration.
- Initial Family runtime corpus: 49 passed, 1 fixture required explicit Dynamic
  after the new compile-time shape check. See the subsequent verification log
  /tmp/telos-nominal-family-runtime-fixture.log for its isolated rerun.

Remaining: publish dedicated call-site restriction evidence and its artifact
validation/lowering; implement public restrict<Q>() only with authenticated
evidence; migrate generic, rest and multi-arm acquisition and activation;
complete closed-scope reflection, dynamic runtime Family<P> membership and
static restricted persistence. Current exact proof and internal VM constructor
are not connected by a source-visible API. No full workspace suite run.
