---
id: LANG011.C1
category: LANG
program: LANG011
checkpoint: LANG011.C1
kind: checkpoint-record
status: IN_PROGRESS
completion: PARTIAL
verification: BASELINE_BLOCKED
branch: next
starting_revision: c578b21e24ac1d19e81bfd741ac7f99decf219b0
created: 2026-11-07
last_updated: 2026-11-07
---

# LANG011.C1 — B0 language foundations

## Objective and ownership

Complete the B0 contract in
[`telos-buildwork-b0-implementation-plan.md`](../../../../buildwork/impl/telos-buildwork-b0-implementation-plan.md): make the six language features and the mechanical B0 renames work through parsing, canonical semantics, compiler integration, Universe source, tooling metadata, and artifact bootstrap.

This checkpoint does not own the B1 Error migration, B2 class/value tower,
structural surfaces, route sets, typed dispatch, or B3 reflection descriptors.

## Plan ledger

| Plan | Scope | Status | Completion | Verification | Outcome |
|---|---|---|---|---|---|
| `LANG011.C1.P1` | Execute the user-provided B0 implementation plan | IN_PROGRESS | PARTIAL | BASELINE_BLOCKED | Broad B0 source, specification, Universe, and regression-test changes are in progress; acceptance gates remain pending |

The detailed plan remains the user-provided file under `docs/work/history/buildwork/impl/`;
this checkpoint and its completion records are the lifecycle authority.

## Starting state

- Branch `next`, local `main`, `origin/next`, and `origin/main` all pointed to
  `c578b21e24ac1d19e81bfd741ac7f99decf219b0`. `main` and `next` had no
  divergence at the start.
- The working tree had no tracked changes. The two untracked files in
  `docs/work/history/buildwork/impl/` are the supplied B0 and B1 plans and remain preserved.
- The tracked `artifacts/universe.telosc` was 33,108,147 bytes with SHA-256
  `39ee28764ee0b5033b45ae1504344f64ad65c8dcbfec2090538062e3a81f68e4`.
  The CLI built from the starting revision reported Universe mode `live`.
- Artifact schema versions: type metadata `17`, semantic model `1`, native
  surface `2`.
- The AST represents implementation origin with one `ImplementationKind`;
  `TraitDef` has no supertrait list; `ImplKind::Conformance` stores one trait
  reference; `TypeAnnotationExpr` has no existential form; and
  `StaticDefinitionBody` has no intrinsic/bodyless case.
- Universe proper type forms currently use `intrinsic data` shells. Separate
  kind-domain facades such as `TypePack` and `RecordFields` use the
  `intrinsic type data` parser form and map to compiler-owned kinds.
- Canonical trait contracts and requirements are owned by
  `telos-semantic/src/traits.rs`; conformance evidence is owned by
  `telos-semantic/src/generic_evidence.rs` and `impls.rs`.

## Specification owners and adopted Buildwork decisions

| B0 rule | Current owner to amend or confirm | Relevant Buildwork authority |
|---|---|---|
| Bodyless top-level `intrinsic type` | `docs/spec/lang/objects/source-declarations.md`, `docs/spec/lang/typing/type-level-domains.md`, `docs/spec/lang/typing/type-values.md` | `type-forms.md`: `FORM-INTRINSIC-TYPE`, `FORM-DATA-STAYS` |
| `final`; intrinsic and native composition | `docs/spec/lang/objects/source-declarations.md`, class and callable member specifications | `final-members.md`: `FIN-TARGETS`, `FIN-HAS-BODY`, `FIN-NO-REDEFINE`, `FIN-ORDER` |
| Trait supertraits | `docs/spec/lang/objects/traits.md` | `core-traits.md` trait relationships and examples |
| Dispatchable `any Tr` | `docs/spec/lang/objects/traits.md`, `docs/spec/lang/typing/type-values.md` | `type-forms.md`: `NARROW-EXISTENTIAL`, `NARROW-NOT-AUTHORITY`; `core-traits.md` existential examples |
| Combined `impl A + B for C` | `docs/spec/lang/objects/impl.md`, `docs/spec/lang/objects/traits.md` | `core-traits.md` combined-conformance examples; `core-errors.md` migration forms |
| Core/type vocabulary | `docs/spec/universe/README.md` and the owning trait/type specifications | `core-traits.md`: `NAME-*`, `ITER-*`; `type-forms.md`: `TESTOF-SELECTOR` and `NARROW-*` |

Buildwork remains proposal authority until each applicable rule is adopted in
its current specification owner. The implementation must not introduce the
out-of-scope class-tower, route-set, proxy, or descriptor rules.

## Consultations and amendments

- `INC-1` — B0.5 per-head conformance identity. The partial `ConformanceHeadId`
  migration changes canonical identity and artifact/incremental interfaces, so
  implementation paused for architectural consultation. The adviser confirmed
  the plan architecture: use `ConformanceHeadId { source_impl, index }` for each
  conformance product, evidence, dispatch fact, and dependency; retain `ImplId`
  for shared source ownership, generic binders, and callable bodies. Persist a
  stable head reference in artifact facts and bump the owning schema; legacy
  single-head records map to index zero. Removing a source `ImplId` removes all
  of its heads. No material plan amendment is required. Focused follow-up must
  cover multiple heads in artifact round trips and incremental-versus-cold
  behavior.
- `INC-2` — B0.5 shared callable context. The per-head loop can overwrite a
  single source-owned callable signature with different trait contexts, while
  body checking selects only the first head. Consultation confirmed one
  `CallableId` and one signature/body query per source member, with independent
  per-head witness checks. Signature formation and body checking must consume
  all listed exact trait contexts; associated-name ambiguity follows
  `docs/spec/lang/typing/type-members.md`. Body dependencies must include the relevant
  trait surfaces and source context without creating a witness-plan cycle.
  Source binding plans are staged before the shared signature is normalized;
  the existing source-projection regression and head-order tests pass.
  The user chose per-head generic determination: each head must determine each
  implementation parameter from its own target or trait reference. This amends
  the B0.5 implementation steps and requires
  shared-member, associated-name, generic-binder, and incremental/cold
  regressions. Source validation now checks parameter occurrence, but exact
  matching must still be audited for complete substitutions: `query_exact`
  does not check every impl parameter is bound, and the matcher short-circuits
  equal composite types. Occurrence alone is not proof of recoverability.
  Correction landed: in directional mode an identical composite now binds every
  impl-owned parameter inside it to itself (consistent with prior bindings);
  `ConformanceIndex::unbound_impl_parameters` reports any head match that left a
  parameter unbound, `query_exact`/`query_target` `debug_assert` completeness,
  and `resolve_conformance_evidence_with_surfaces` returns
  `ConformanceResolution::InternalFailure` for an incomplete match. New tests:
  `template_query_binds_every_impl_parameter` and
  `partially_generic_exact_target_binds_all_parameters_or_rejects`. Open: cv05
  (`impl<I, T> ... where I |= Iterator<Item = T>`) is rejected by the per-head
  rule. Decision (user): option (a), keep the strict rule (Rust E0207 semantics).
  cv05 is rewritten as `impl<I> ... where I |= Iterator, <I as Iterator>::Item |= Printable`
  and passes with the whole `capabilities::conditional_conformance` suite (42 of 42).
  Added tests: `published_evidence_binds_every_impl_parameter`,
  `incremental_and_cold_generic_heads_agree_on_exact_substitution`,
  `combined_generic_impl_binds_parameters_in_each_head` (`impls::queries`, 66 of
  66 pass). Still open: generic code inside an impl body that needs `List<T>`
  evidence.
- `INC-3` — B0.3 inherited requirement identity and artifact authority.
  `TraitSurface.members` and witness selections are keyed by
  `TraitRequirementId`, which does not identify an exact supertrait
  application. Two applications of the same generic parent therefore cannot
  retain independent requirement views. Different parent defaults sharing a
  selector are also discarded by first-match inheritance. Focused tests show
  that an incompatible witness is accepted and that the first default is
  selected. In addition, `TraitSurfaceRecordV1` does not persist direct or
  transitive supertraits, and the trait-surface fingerprint omits those edges.
  A cross-layer design is required for instantiated requirement identity,
  default selection, fingerprints, and source-free artifact reconstruction.
  Do not replace this with first-wins selection or reject otherwise valid
  compatible requirements.

  **Resolution (2026-11-07, adviser decision recorded by the implementer).**
  `TraitRequirementId` stays the trait-owned identity for selections,
  evidence, runtime slots, and artifact rows. Selector dispatch admits one
  witness per selector per conformance, so a selection is shared across
  supertrait applications; only contracts are per application.
  - Elaboration unions inherited requirements and associated types by
    trait-owned identity, never by selector, and reads only each parent's
    declared members. `TraitSurfaceMember.origin` records `Declared` or
    `Inherited { application, additional }`; the primary contract stays in
    `signature`, and further distinct applications keep their specialized
    contracts (boxed, so declared members stay compact).
  - The witness plan checks each selected witness against every additional
    application contract (`check_additional_application_contracts`); a refuted
    contract makes the conformance incomplete. Defaults need no check: derived
    parent evidence instantiates them per application.
  - Competing defaults from distinct parents remain distinct candidates.
    Unqualified sends of a requirement reached through several applications are
    ambiguous on exact receivers, through generic bounds, and on abstract
    `Self`; the checker now reports ambiguity for bound and abstract sends,
    which previously degraded silently to a dynamic send. A child bound and an
    exact parent bound naming the same parent application expose one
    obligation. Associated-type names supplied by two traits are ambiguous in
    bindings and contextual lookup (`type-members.md` §4).
  - Trait-surface fingerprints hash direct and transitive supertraits and
    member provenance.
  - Semantic-world V14 (not yet published, so the fields are folded into it)
    persists the elaborated surface: `direct_supertraits`,
    `transitive_supertraits`, and `TraitSurfaceMemberV1.origin` with
    application contracts. Import remains a bounded decode with no
    re-elaboration or type interning; schemas before V14 decode with no edges
    and declared origins. Artifact validators accept requirement owners in the
    persisted closure and look associated types up by `(owner, index)`.
    Dispatch-site validators consult the local closure; a trait owned by a
    linked artifact is accepted structurally there.
  - The adopted rules are recorded in `docs/spec/lang/objects/traits.md`
    (Supertraits).
- `INC-4` — B0.4 Step 6 existential runtime representation. The original proposal
  represented existentials as `<underlying_value: Value, conformance_env: RuntimeConformanceEnvironmentId>`.
  Consultation and architectural ruling approved the fundamental representation
  (`underlying Value + conformance evidence`) but amended the architecture:
  - **Distinct runtime concept**: Do not reuse call-frame positional `RuntimeConformanceEnvironmentId`.
    Introduce a dedicated `RuntimeExistentialEvidenceId` and `RuntimeExistentialEvidence`
    keyed semantically by exact trait application and requirement `(TraitRef, TraitRequirementId)`
    (compiled into precomputed integer view and slot indices).
  - **Complete evidence bundle**: Precompute all admissible supertrait views when
    packing. `any Child -> any Parent` upcast is a representation no-op (zero
    bytecode / no wrapper allocation / no runtime conformance search).
  - **Pack recipes**: `Pack` cannot assume one statically selected witness (e.g.
    for unions `A | B -> any Tr`). Lowering projects an `ExistentialPackRecipe`:
    `Exact`, `Assumed/Forwarded` (from active generic environment slots), `Derived`,
    or `Union` alternatives (with runtime discriminator). No trait solver or
    conformance resolution in the VM.
  - **Dedicated bytecode instruction**: Use `InvokeExistentialRequirement { spec, arity }`
    rather than overloading `InvokeTraitRequirement`.
  - **VM-private carrier**: The existential wrapper is representation, not an
    observable object identity. Use a VM-private carrier (e.g. `ValueTag::Existential`
    payload) that does not acquire ordinary class, allocation identity, or method lookup.
  - **Hard runtime transparency**: `runtimeClass(p) = runtimeClass(v)`,
    `ordinarySend(p, sel, args) = ordinarySend(v, sel, semanticArgs(args))`,
    `p === q` compares underlying values (unwrapped via `semantic_value` /
    `unwrap_existential`). `===` (`Same`) must never compare carrier handles.
  - **Boundaries**: Associated type bindings in `any` remain rejected; runtime
    type tests `is any Tr` stay statically decided / blocked at runtime without B3.
- `INC-5` — Constructor input fingerprint wire integrity. Architectural
  consultation confirmed that the persisted constructor dependency fingerprint
  must retain all 128 bits. Add a V15 constructor-record encoding using the
  existing fixed-width `Fingerprint128` representation; keep the V14 `u64`
  record readable through an explicit versioned decode path, and ensure V14
  readers reject V15. Never use the lossy `ProductFingerprint::raw()` for this
  persisted field or weaken source/artifact parity to 64 bits.

## Verification ledger

| Gate | Scope | Evidence | Result |
|---|---|---|---|
| Parser baseline | `telos-ast` integration tests | `RUSTFLAGS='' cargo test -p telos-ast --test integration` | 364 passed, 1 failed, 1 ignored. Existing `lexer::invalid_imaginary_suffix_is_one_lexical_error` fails on `2iq`; unrelated to B0. |
| Trait semantic baseline | Canonical trait behavior | `RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::traits::` | 47 passed; 2,415 filtered out. |
| Source Universe baseline | Canonical source build, fresh state and artifact under `/tmp/telos-buildwork-b0-baseline.kfJAo0/` | `target/debug/telos universe build --state .../state --output .../universe.telosc --fresh --explain` | PASS; rebuilt 181 source modules. The repository artifact was not modified. |
| Artifact-only baseline | `fresh_process_source_denied_artifact_compilation` with the freshly generated artifact | `TELOS_UNIVERSE_TELOSC_FOR_TEST=... RUSTFLAGS='' cargo test -p telos-core --test core modules_canonical_artifact::fresh_process_source_denied_artifact_compilation -- --nocapture` | FAIL before B0 edits: the fresh-process target runner attempted `UniverseSourceProvider::source_text` under source denial. This is a pre-existing blocker for the source-free gate. |
| Baseline build | CLI and dependency build | `RUSTFLAGS='' cargo build -p telos-cli --bin telos` | PASS; existing warnings were emitted in semantic/core code. |
| Intrinsic declarations | Parser, workspace publication, source index, and removal | `cargo test -p telos-ast --test integration bodyless_intrinsic_type_is_distinct_from_static_definitions`; `RUSTFLAGS='' cargo test -p telos-semantic --test semantic bodyless_intrinsic_type`; `RUSTFLAGS='' cargo test -p telos-semantic --test semantic declaration_shell_fingerprint_tracks_class_object_presence` | PASS: one parser test, three semantic tests, and the shell-fingerprint regression. |
| Finality | Behavior modifiers and class-side overrides | `RUSTFLAGS='' cargo test -p telos-ast --test integration final_is_preserved_on_all_behavior_members_and_dispatch_sides`; `RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::final_declarations::` | PASS: one parser test and eight semantic tests. |
| Combined conformances | Per-head semantic products and source callable context | `RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::combined_conformances::`; `... incremental::combined_conformance::`; `... capabilities::combined_source_context::`; `... each_combined_head_must_determine_every_impl_parameter` | Focused tests passed at their respective run points. Source-free behavior remains unverified. |
| Guarded conformance | Multiple rules from one block; layered rule index | `RUSTFLAGS='' cargo test -p telos-semantic --test semantic combined_guarded_rules_keep_independent_heads`; `RUSTFLAGS='' cargo test -p telos-semantic --lib derived_conformance::parent_tests::` | PASS: one combined-rule proof regression and four index/fingerprint unit tests. |
| Artifact head identities | Codec, version boundary, and preflight relocation | `RUSTFLAGS='' cargo test -p telos-compiler-artifact --test round_trip_test semantic_world_round_trips_multiple_conformance_heads_for_one_impl`; `... v4_query_image_rejects_v5_conformance_head_owner`; `RUSTFLAGS='' cargo test -p telos-semantic --lib p7_witness_preflight_binds_portable_plan_to_live_conformance_and_trait_authority` | PASS: two-head wire round trip, query schema rejection, and two-head preflight import. This does not establish source-free Universe execution. |
| Supertrait conflicts | Exact parent applications and competing defaults | `RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::supertrait_contract_conflicts::` | PASS after `INC-3` resolution: the three original regressions plus five new ones (compatible shared witness, multi-application ambiguity on exact and generic sends, shared concrete witness across parents, child plus parent bound, associated-name ambiguity). |
| Supertrait incremental identity | Marker parent edge | `RUSTFLAGS='' cargo test -p telos-semantic --test semantic trait_surface_fingerprint_tracks_supertrait_edges` | PASS after `INC-3` resolution. |
| Supertrait focused sweep | Supertrait, trait, combined-conformance, and incremental combined suites | `RUSTFLAGS='' cargo test -p telos-semantic --test semantic -- capabilities::supertrait capabilities::traits:: capabilities::combined trait_surface_fingerprint incremental::combined` | PASS: 78 tests. |
| Supertrait artifact surface | Source module exported as scoped V4 world, validated, encoded, decoded | `RUSTFLAGS='' cargo test -p telos-semantic --lib elaborated_supertrait_surfaces_round_trip_through_the_semantic_world` | PASS after registering supertrait edge and contract types as export roots. Semantic re-import into a live snapshot and source-denied Universe execution remain unverified. |
| Semantic target, full run | All `telos-semantic --test semantic` tests after `INC-3` | `RUSTFLAGS='' RUST_TEST_THREADS=3 cargo test -j 2 -p telos-semantic --test semantic` | FAIL: 2387 passed, 93 failed, 23 ignored. No failure is in a supertrait, trait-capability, or combined-conformance suite, and inspected fixtures do not use supertraits. Clusters: incremental type members and static cases (7), integration metadata (8) and imported resolution (7), constructors and overrides, `Dynamic` naming in fixtures, `Pack` intrinsic native-surface mismatch, cv05 per-head determination (`INC-2`), and two indexer/constructor tests that overflow the default 2 MB test stack. No clean baseline exists for the inherited uncommitted work, so these are unclassified rather than proven pre-existing. |
| Supertrait immutable overlay | Parent surface retention | `RUSTFLAGS='' cargo test -p telos-semantic --lib elaboration_preserves_immutable_parent_surfaces` | PASS after restricting elaboration to local surfaces. |
| Semantic fingerprint determinism | Persisted contract fingerprints across native type allocation orders | `RUSTFLAGS='' cargo test -p telos-semantic --test module-static-binding-fingerprint persisted_contract_fingerprints_ignore_native_type_allocation` | PASS: one test; equivalent persisted contracts retain the same fingerprints. |
| Compiler integration | Semantic-to-core identity migration | `RUSTFLAGS='' cargo check -p telos-core --message-format=short` | PASS after migrating per-head lookups and runtime environment keys; this is a compile check, not runtime certification. |
| Runtime combined conformance | Generic combined impl through a temporary Universe artifact | `RUSTFLAGS='' cargo test -p telos-core --test core combined_generic_conformance_dispatches_each_head` | PASS: dispatches both trait heads through generic runner. Previous failure was due to legacy `Box.new(1)` in fixture; updated to canonical `Box(1)`. |
| Runtime combined conformance | Generic call over two trait heads for `Int` | `TELOS_UNIVERSE_ARTIFACT=/tmp/telos-b0-runtime.6meaND/universe.telosc RUSTFLAGS='' cargo test -p telos-core --test core combined_conformance_dispatches_both_heads_through_generic_call -- --nocapture` | PASS: one runtime test. This does not exercise a generic impl target or the pinned artifact. |
| Existential runtime execution (`any Tr`) | Full B0.4 Step 6 suite (representation, lowering, execution, upcasts, transparency, GC, round-trip, malformed validation) | `RUSTFLAGS='' cargo test -p telos-core --test core execution_existential_runtime` | PASS: 13 tests covering all 15 acceptance matrix cases (concrete pack, forwarded generic evidence, derived conditional conformance, union pack with runtime discriminator, upcast no-op, inherited requirement invocation, generic supertrait instantiation, transparent class, sameness operand unwrapping, ordinary send unwrap delegation, GC trace and carrier survival, trait default nested environment dispatch, source-built vs artifact-loaded container execution, fail-closed metadata validation). |
| B0.7 language tooling | `final` and contextual `any` hover/token classification; retired iteration getter spelling | `RUSTFLAGS='' cargo test -p telos-lsp --lib contextual`; `RUSTFLAGS='' cargo test -p telos-lsp --test integration keyword_hovers_describe_canonical_binding_forms`; TextMate grammar JSON and contextual-pattern check | PASS: three focused LSP unit tests and one JSON-RPC hover test. Active Universe getter source uses `iter`; no `iterator ->` declaration, `.iterator` source send, or `Selector::getter("iterator")` lookup remains. |
| Supertrait source index | Canonical targets for authored supertrait references | `RUSTFLAGS='' cargo test -p telos-semantic --test semantic integration::source_index::supertrait_references_are_indexed_to_canonical_trait_targets` | PASS after adding supertrait annotations and associated specializations to the existing type-reference collector; the resulting occurrence targets the canonical trait declaration. |
| Source-index adjacent sweep | Existing source-index behavior around the supertrait collector | `RUSTFLAGS='' cargo test -p telos-semantic --test semantic integration::source_index::` | PARTIAL: 38 passed, 3 failed. The failures are in tests whose fixtures use data declarations or module-body closures without traits, so they do not exercise the changed collector branch; they are tracked as unrelated to this source-index correction. |
| Executable artifact version boundary | Existential portable recipes/opcodes; compatibility with pre-existential images | `RUSTFLAGS='' cargo test -p telos-compiler-artifact --test executable_image_codec_test` | PASS: 14 tests. Existential forms use schema 3 / portable bytecode ABI 3; schemas 1–2 retain their original semantic-pool layout. Non-existential images continue to use schema 2. |
| Canonical Universe artifact build | Fresh V15 source rebuild with no reused modules | `target/debug/telos universe build --state /tmp/telos-b0-next-20261108/v15/state --output /tmp/telos-b0-next-20261108/v15/universe.telosc --fresh --explain` | PASS: rebuilt 181 modules, reused 0. Artifact SHA-256 `b9e15f4f87491ee49fb76cb44846c330810747a33ee5beca1a597348244244eb`; installed `artifacts/universe.telosc` has matching content. |
| Canonical artifact verification | Fresh canonical V15 Universe artifact envelope | `target/debug/telos verify artifacts/universe.telosc` | PASS: valid container with 6 sections; external authorization resolution was not checked because resolver evidence was not supplied. |
| Source-denied artifact compilation | Fresh V15 artifact; source-denied target runner compiling SlotMap and the runtime test project | `TELOS_UNIVERSE_TELOSC_FOR_TEST=/tmp/telos-b0-next-20261108/v15/universe.telosc RUSTFLAGS='' cargo test -p telos-core --test core modules_canonical_artifact::fresh_process_source_denied_artifact_compilation -- --nocapture` | PASS: source-denied artifact loading, SlotMap package-image capture, and runtime test-project compilation. |
| V14 artifact compatibility | Previously generated V14 Universe artifact decoded and used by the current source-denied runner | `TELOS_UNIVERSE_TELOSC_FOR_TEST=/tmp/telos-b0-next-20261108/post-validator/universe.telosc RUSTFLAGS='' cargo test -p telos-core --test core modules_canonical_artifact::fresh_process_source_denied_artifact_compilation -- --nocapture` | PASS: legacy constructor fingerprints are widened with zero high bits and the V14 artifact continues through SlotMap package-image capture and runtime test-project compilation. |
| Source/artifact constructor parity | Constructor initialization records through source compilation and fresh V15 artifact loading | `TELOS_UNIVERSE_ARTIFACT='' TELOS_TEST_FULL_TELOSC_PATH=/tmp/telos-b0-next-20261108/v15/universe.telosc RUSTFLAGS='' cargo test -p telos-core --test core modules_canonical_artifact::source_backed_and_artifact_backed_compiler_program_parity -- --nocapture` | PASS: source and artifact images match; all 205 canonical constructor records preserve their full-width fingerprints. |
| Artifact crate wider sweep | `telos-compiler-artifact` package tests | `RUSTFLAGS='' cargo test -p telos-compiler-artifact` | PARTIAL: unit, codec, container, hostile-matrix, and 14 of 15 metadata tests passed. `metadata_wire_decode_rejects_invalid_envelope_before_materialization` failed in unchanged metadata code, outside the executable-format patch; later package test targets did not run. |

The parser CLI probes also confirmed: bodyless `intrinsic type Never`,
`intrinsic native`, `trait A |= B`, `any Error`, and `impl A + B for C` are
rejected by the current parser. `intrinsic type data` remains the current
workaround.

## Deferred and baseline issues

- **Constructor parity:** Resolved under INC-5. V15 stores all 128 bits; the current decoder retains V14's u64 layout and widens it on import. The focused semantic import, source/artifact parity, source-denied V15, and source-denied V14 checks pass.
- **Baseline failure:** the unrelated imaginary-literal lexer test above.
- **Unrelated source-index failures:** the adjacent 41-test sweep failed `type_data_and_associated_type_data_publish_static_domain_and_case_targets`, `published_module_body_analysis_attaches_bindings_through_source_index`, and `universe_numbers_runtime_binding_attaches_to_its_module_source_site`. Their fixtures do not declare traits; the focused supertrait occurrence regression and the other 38 source-index tests pass. These failures are outside the changed collector branch and remain unclassified against a clean predecessor.
- **Artifact schema decisions:** B0 requires semantic world schema V13 for
  member finality and independent intrinsic ownership, then V14 for existential
  type/dispatch forms, per-head conformance identity, supertrait edges, and
  inherited requirement provenance, then V15 for full-width constructor input
  fingerprints while retaining the V14 decode path. Existential type form tag 33 and dispatch
  sites are rejected in pre-V14 worlds. Query-image schema V5 carries stable
  conformance-head owners. Executable schema V3 and portable bytecode ABI V3
  carry existential semantic-pool recipes and instructions (opcodes 132 and
  133); schemas 1 and 2 retain their prior pool layout. Non-existential images
  continue to use schema 2. No type-metadata bump is needed because existential
  type nodes are stored in the semantic world and gated by V14.

## Active work and next action

The working tree contains ongoing B0 changes across the parser and AST,
canonical semantic model, artifact representation, compiler and LSP
integration, Universe source, specifications, and focused regression tests.
Focused verification is recorded above. Set iteration is resolved; `.iter` is
the sole iteration getter spelling, and `.iterator` has no alias, diagnostic,
or deprecation path. Constructor cleanup is complete, the fresh source build
and source-denied artifact gate pass, and B0.7 remains open on the constructor
fingerprint wire-format decision and the remaining parity/verification gates.

### B0.4 (`any Tr`) progress

Done and compiling: `TypeAnnotationExpr::Existential` and contextual `any`
parsing (`any` stays an identifier unless an identifier follows on the same
line); `TypeData::Existential { trait_ref, associated }` with `TypeStore::existential`
and `map_existential`, covered in formatting, substitution, instantiation,
environment, GADT, row inference, identity hashing, API surface, and
compile-time declaration collection; `TypeV1::Existential` (tag 33) export,
import (`artifact/type_import.rs` decode and kind check), and index validation; `ExistentialNotDispatchable` diagnostic;
`traits::existential_dispatchability` (class-side, `Self` in input,
unbound associated types). Tests: parser (`trait_syntax`), and
`capabilities::existential` (alias formation, hash-consed identity,
predicate rejections).

Relations and dispatch (2026-11-08):

- `TypeHierarchy::trait_authority()` (default `None`) returns a `TraitAuthority`
  bundle (conformance index, witness plans, trait surfaces, derived rules,
  declarations). `TrackingTypeHierarchy` stores it and
  `attach_conformance_semantics` fills it, so checker relations see it.
  `.inner()` consumers (projection normalization) still see no authority.
- `types/relation.rs`: `any C <: any P` iff `P == C` or `P` is in the
  instantiated supertrait closure of `C` (exact reference); `T <: any Tr` iff
  `existential_dispatchability` is empty and `query_generic_conformance_proof`
  proves `T |= Tr`. Without an authority every non-identical existential
  relation is refuted. Lexical (assumed) evidence is not visible here, so an
  open parameter bounded by `Tr` is refuted and callers soften it.
- `generic_evidence.rs`: the concrete-subject proof had no supertrait step, so
  `Impl |= Child` did not prove `Impl |= Parent` through the proof query (only
  through `resolve_conformance_evidence`). It now proves each implying subtrait
  conformance in full, then derives the parent view once.
- `TraitDispatchSite::Existential(ExistentialDispatchSelection)`: the checker
  treats an existential receiver as an assumed `any Tr |= Tr` (elaborated
  surface already includes inherited requirements), so INC-3 ambiguity and
  `Self` erasure to `any Tr` come from the existing assumed path. Wired through
  fingerprint, artifact export/import/roots, wire tag 3 of
  `CallableTraitDispatchSiteV1` with a validator, a V14 decoder gate for
  existential forms, and static evaluation (`DynamicSend`).
- `telos-core` lowering rejects an existential site with
  `ProjectionError::ExistentialDispatchUnsupported` until the runtime
  representation is approved.
- Type tests: `v is any Tr` is decided statically through the relation;
  undecided tests report `TypeTestRuntimeTestUnavailable` (no sound runtime
  plan without B3 descriptors for generic conformers).
- Tests: `capabilities::existential` (20): alias formation, identity,
  dispatchability, upcast, no downcast, pack, no pack, own/inherited sends,
  no foreign members, `Self` erasure, multi-application ambiguity, type test.
  `existential_alias_and_dispatch_site_round_trip_through_the_semantic_world`
  (lib) covers `type AnyError = any Error` plus an existential send through
  encode and decode. The INC-2 impl-body evidence test
  (`generic_code_inside_impl_body_needing_nested_generic_evidence`) passes.

Formation-site diagnostics: `TypeFormationSite.trait_surfaces` carries the
visible surfaces; `resolve_existential_type` checks `existential_dispatchability`
and reports `ExistentialNotDispatchable` at the annotation range, never falling
back to `Dynamic`. Every consulted surface is recorded in the site's
`SurfaceReadSink`, which the owning `CheckingContext` turns into a
`TraitSurface` dependency in `semantic_dependencies_snapshot`. The sink, not
the formed type, is the source because a rejected `any Tr` forms no type but the
diagnostic still depends on the trait. Coverage:

- Aliases and body annotations: `CheckingContext::site_with_trait_surfaces`.
- Callable and field signature queries: `SignatureQueryInputs.trait_surfaces`,
  attached with `attach_trait_surface_table`. The query layer gets it from the
  session's local table or from `ConformanceSemanticView::trait_surfaces`;
  callers with neither skip the check and record no edge.
- Trait-member annotations: they form before their own surface exists, so
  `traits::check_member_existential_formation` runs once over the elaborated
  surfaces (after `elaborate_supertrait_closures`) and reports at the member's
  source range. It checks only members the surface's trait owns and only
  modules whose surfaces were rebuilt in the run. Like supertrait elaboration it
  reports into the module diagnostics, not into the published surface.

Tests: `formation_of_undispatchable_existential_is_diagnosed_in_callable_and_field_signatures`
(including rest element `*d: any ClassSide` and rest lane `*a: *any ClassSide`),
`..._in_trait_members`, and
`signature_formation_diagnostic_follows_edits_to_the_named_trait` (edit the
trait to dispatchable and back: the diagnostics clear and return without
duplicates).

Existential coercion record: `checker/existential_coercion.rs` publishes one
`ExistentialCoercionAnalysis { source_range, subject_type, target_type, kind }`
per converted value, `kind` being `Pack` (concrete type into `any Tr`) or
`Upcast` (`any Child` into `any Parent`). The index is
`CallableAnalysis.existential_coercions`, keyed by the converted value's source
range, not by expression: the assignability funnel does not know the value's
expression id, and core lowering already attaches type tests by range. Recorded
where the relation is proven: `apply_assignability`,
`apply_knowledge_against_type(_owned)` (arguments, returns), and the let and
assignment paths, which decide the relation themselves. Lexical evidence for
open parameters bounded by `where T |= Tr` (and subtraits) is proven via
`check_lexical_existential_pack` during contextual assignability checks,
recording a `Pack` coercion and exact conformance dependency without polluting
global context-free relations. A `Pack` re-proves `subject |= Tr` through the
conformance view and records the `GenericConformance` dependency, which the
relation itself does not, so a pack refreshes when the conformance changes.
The record carries no evidence payload and picks no runtime representation;
runtime derives the evidence from the exact proposition `(subject_type, trait of
target_type)`. Wired through fingerprint, roots, export, import and a V14 wire
record `CallableExistentialCoercionV1` (validator: ranges ordered and not
inverted, types valid, subject differs from target).
Foreign-trait dispatch sites on import are validated against `trait_surfaces`
for `Assumed`, `Existential`, and `Evidenced` sites, failing closed on unknown
trait surfaces or requirements missing from the trait surface.

Tests:
`pack_and_upcast_sites_are_recorded_in_every_assignability_position`,
`identical_existential_flow_records_no_coercion`,
`pack_dependency_refreshes_when_the_conformance_changes`,
`generic_parameter_bounded_by_trait_packs_in_every_assignability_position`,
`unconstrained_generic_parameter_records_no_pack_coercion`,
`generic_pack_refreshes_when_generic_bound_changes`,
`union_pack_records_one_coercion_and_follows_each_member_conformance`,
`associated_type_binding_in_existential_is_diagnosed`,
`foreign_trait_dispatch_site_with_unrelated_requirement_is_rejected_on_import`,
and full semantic-world round-trip re-import verification in
`elaborated_supertrait_surfaces_round_trip_through_the_semantic_world` and
`existential_alias_and_dispatch_site_round_trip_through_the_semantic_world`.

### B0.4 status: any Tr runtime representation, lowering, execution, and verification complete

B0.4 is fully implemented and certified under the `INC-4` amendment:
- **VM-private existential carrier**: `ExistentialCarrierObject` held via `ValueTag::Existential` with transparent `.class`, unwrapped `===` (`Same`) operand comparisons, and receiver unwrapping on ordinary dynamic sends.
- **Dedicated opcodes**: `PackExistential` (opcode 132) and `InvokeExistentialRequirement` (opcode 133) with full portable executable encoding/decoding and container validation. Executable schema 3 and portable bytecode ABI 3 identify this wire format.
- **Zero-cost representation-free upcasts**: `any Child -> any Parent` is a zero-bytecode no-op, enabled by complete supertrait view bundles interned at pack time.
- **Generic supertrait & trait default support**: Instantiated supertrait type references for generic parents, and synthesized nested conformance environments for trait default method invocations.
- **Verification suite**: `telos-core/tests/core/execution/existential_runtime.rs` covering all 15 acceptance matrix cases (13/13 passing).

### B0 Iteration & Conformance Remediation: Set Lowering & Narrow<B>
- **Set iteration lane resolution:** Root cause diagnosed and resolved. Test fixtures in `telos-core/tests/core/language/iteration.rs` previously used legacy `.new()` constructors (`Set<Int>.new()`), causing receiver types to degrade to `Unknown(DynamicMessageSend)`. Because contract assumptions were refused, `Statement::For` skipped lane resolution and loop lowering failed closed with missing lowering spec. Updated fixtures to canonical call constructors (`Set<Int>()`, `Map()`, etc.) and `.iter`.
- **Universe Narrow<B> conformance:** Provided trait defaults (`narrow` and `admits`) for `Narrow<B>` in `packages/universe/src/typing/types.telos` per ratified `type-forms.md`, eliminating the cold semantic analysis blocker `ImplConformanceIncomplete`.
- **Iteration suite verification:** Semantic capabilities suites (`capabilities::iteration`, `capabilities::traits`, `capabilities::combined_conformances`) pass 100%.

```yaml
active_plan: LANG011.C1.P1
latest_completed_plan: null
next_action: >
    Finish the remaining B0.7 tooling and parser/runtime certification gates, record baseline failures accurately, and close B0 only when its exit criteria are met. Then begin B1; B2 follows B1.
```
