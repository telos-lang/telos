# Source-free artifact and incremental qualification

**Status:** Draft normative qualification specification.
**Depends on:** 08-structural-accessor-semantic-identity.md, 24-runtime-tuple-type-representation-and-recipes.md, 26-portable-tuple-semantic-type-graphs.md, 27-portable-checked-tuple-evidence.md, 28-portable-static-tuple-values-and-residuals.md, 29-portable-tuple-runtime-recipes-and-constants.md, 30-tuple-executable-instructions-and-validation.md, 31-artifact-versioning-compatibility-and-publication.md, 34-proper-pack-identity-retirement.md, 38-rematerialization-and-product-optimizer-integration.md, 40-functional-conformance-and-observational-expectations.md.
**Owns:** Evidence protocol for independent acquisition, relocation, source-denied execution, mutation/rollback, incremental reuse and compatibility. 26–31 own the actual portability and publication rules.

## Purpose

Demonstrate that checked Tuple semantics survive independent source-free acquisition, not only a round trip within the producer process. Distinguish artifact inspection, decoder success, semantic relocation, consumer check, executable validation and fresh VM execution. Verify both correctness and dependency precision. Successful execution of a warm cached program alone is not evidence of source-free compilation or reuse.

## Existing production foundation

telos-core/tests/core/modules/static_callable_artifact.rs contains stable_tuple_ordered_membership_executes_from_source_denied_package_chain. The actual test creates a tempfile package closure, builds provider bytes using build_full_package_telosc, removes only its temporary src, compiles consumer with explicit provider bytes, removes temporary consumer src, asserts both source directories absent, loads bytes with load_package_telosc_from_bytes and installs into a fresh VM with buffered output. It uses the existing package-chain support and optional TELOS_TEST_FULL_TELOSC_PATH Universe fixture. This is a real focused source-denied path, not a future-only harness.

G1f logs report this test passed with ordered membership, widening, missing/reordered labels, wrong tail, and Unit. The output trace has seven booleans. Its original top-level exported function route failed with Link MissingRoute admit; class-side Kernel methods isolate the selected contract. Do not claim top-level function artifact routing was repaired. The ATTRIBUTES V2 reflected component test is a real auxiliary-pool relocation test but not a whole attributed source package test.

G2a2 initially failed at collection.range_map associated lookup lowering. G2a3 records the reproduced cause (known scalar extent conflated with unavailable payload knowledge), prefix_count repair, normal Universe refresh and four focused core passes before its later imported-demand change. The G2a3 source-denied computed Record signature probe initially failed portable StaticConstant owner closure. G2a4 subsequently passed stable_tuple_static_key_demand_reuses_source_denied_constant_owner and the wire-profile test; G2a5 qualification recovery reports 20 focused semantic unit tests including previously blocked G2a4 regressions. Retain the exact dependency-only owner/value/fingerprint and hostile-input obligations, not the obsolete ignored-test status. V57 local imported operational execution is a separate scoped result: cross-package target resolution, source-denied early callable/definition acquisition, runtime lowering and full portability remain open. Do not promote StaticConstant to a reusable source query or omit its edge. Prior G1 evidence remains scoped, and freshness checks must not be bypassed.

Relevant seams: telos-core/tests/core/modules/package_chain_support.rs, telos-core/src/artifact/validate.rs, telos-compiler-artifact/tests/round_trip_test.rs, hostile_matrix_test.rs, executable_image_codec_test.rs, attribute_section_test.rs, query_portable_fingerprint_test.rs, telos-semantic/tests/export_invalidation.rs and module_static_binding_fingerprint.rs. Extend existing harnesses; the plan's artifact-roundtrip/provider and consumer sources remain target inputs, not the already completed full harness.

## Isolation and provenance

Use a new isolated temporary copy of the exact provider/consumer dependency closure and explicit Universe bytes. Record compiler/VM binary and source digest, dependency manifests and source digests, compatibility dimensions, validation limits, build flags, artifact byte digests and admitted semantic fingerprints. Avoid deleting or changing developer worktree sources, caches or Universe artifacts. Source-denial applies only to test-owned copies or an enforced read-denial mechanism.

Provider source is denied before consumer compilation. Deny all alternate paths to provider source reanalysis, including original worktree imports, embedded source attachments, cached source bodies and fallback source fetch. Authenticated source spans, owner identities and provenance metadata needed for relocation/diagnostics are legitimate and may remain; they do not authorize rechecking denied source. Existing admitted checked products may be used only under the declared authority/profile. Retain only the declared authenticated products needed for the test. For fresh VM execution deny consumer source too. Verify actual acquisition path with read trace, enforced access denial or equivalent test-owned hermetic dependency resolution; a missing one-directory path alone is not proof that no alternate source exists.

Distinguish artifact-only consumer check from artifact-only installation/execution; qualify both. Use independent stores/VMs and perturbed local insertion order when practical to expose accidental local-ID reuse. Do not embed arbitrary absolute producer paths as authority.

## Positive comparison protocol

1. Compile and execute a cold source provider/consumer pair with the exact target contract. Record canonical observations, checked evidence, dependencies and results.
2. Build and publish provider artifact through ordinary production export. Independently validate actual byte representation under receiving schema/ABI/normalization authority.
3. Create a new receiving context, deny provider source, and compile the consumer against explicit authenticated provider products.
4. Compare canonical checked products: receiver shape, ordered exact Symbols, both tails, scoped identity, selected route/site, key/dependency authority, payload/presence/slot, construction contributions, slice transform, residual mapping and native result recipe where applicable. Distinguish canonical identity from byte digest and process-local indices.
5. Build consumer executable; deny consumer source and independently load/install into fresh VM. Compare actual runtime value/type, required effects/errors and descriptor observations; validate runtime membership through Any where relevant.
6. Capture evidence that the selected imported/reused products were actually consumed. A fallback that rechecked provider source or skipped required products invalidates the intended source-denied test.

Do not require bit-identical bytes when encodings/layouts legitimately differ. Compare semantic identities in a canonical receiving context or via authenticated relocation, with exact dependency closure. For physical optimization comparisons use 42 separately.

## Coverage matrix

| Contract | Required source-denied and relocation coverage |
| --- | --- |
| G1 | Ordered open shapes, Unit, distinct typed/unconstrained tails, scoped generic substitution, auxiliary attributes |
| G2 | Exact selector Symbols, const keys and contribution plans, open/dependent lane terms |
| G3/G4 | Static/dependent At, union lookup, exact/envelope slices, specialized native Some/None |
| G5 | Ordinal and named projection, behavioral-miss authority, executable coordinate evidence |
| G6 | Static backing/views/residuals, rest and generic reification, Message/Invocation, descriptors, attributes and package exports |
| G7 | Optimized scalar/view/window/metadata execution and independently validated fallback |
| G8 | All applicable above, supported version matrix, negative publication and actual incremental reuse |

The provider/consumer fixture protocol includes exported open shapes, constants, generic At, named projection and suffix. Add or extend package cases for remaining domains. Qualify top-level exported callable routing as well as class-side routes; do not hide a blocker by restricting the final matrix to the earlier isolation workaround.

## Incremental change protocol

Create an unchanged baseline, one isolated edit at a time, then a clean recomputation control for the same edited source. Distinguish interface, body, static dependency, representation and executable identities. Record actual provider execution/reuse, dependency currentness and canonical products, not merely elapsed time or successful compilation.

| Edit | Expected authority behavior |
| --- | --- |
| No change | Valid unchanged products reusable; actual acquisition/reuse path observed |
| Provider body-only change, unchanged relevant interface | Retain independent interface facts; invalidate changed body/executable and any actual body consumers |
| Exported fixed label/order or tail change | Invalidate affected shape-dependent products |
| Const Symbol/Int/Range value edit with same declared type | Invalidate affected key demand, construction/lookup/slice |
| Introduce applicable behavioral getter | Invalidate named fallback; ordinary ordinal facts remain independent where unchanged |
| Binder kind/substitution or route contract change | Invalidate dependent scoped/call products |
| Representation-sensitive attribute target change | Invalidate affected optimizer authority even if signatures match |
| Equivalent backing/layout encoding change | Retain independent canonical facts; revalidate physical products/ABI |
| Native result or calculus revision | Invalidate affected specialized checked/executable authority |
| Unrelated declaration edit | No unnecessary invalidation of proven independent products |

Measure actual dependency observations and provider avoidance using existing semantic acquisition instrumentation, not a second cache system. telos-observability/src/metric.rs defines CallableBodyDirectReuse, CallableBodyAcquiredPriorValue, CallableBodyRecomputed and related counters; use only documented actual emission semantics. Distinguish retained-session from fresh-process state-warm reuse and cold state. A self-reported reuse counter alone cannot prove the reused value was valid; compare edited incremental result with cold control. Record separately (1) semantic cold-control parity, (2) stale authority exclusion, (3) actual reuse of the named eligible independent products and (4) actual provider avoidance at the specified boundary. A conservative rebuild may pass correctness but fails a mandatory reuse witness if it recomputes the required independently reusable product. Specify positive unchanged/body-only/unrelated-edit reuse witnesses and invalidating shape/key/negative-getter controls before running; record the expected product, dependency edge, provider invocation and outcome. Reuse is not required for a genuinely ineligible product; demonstrate why, rather than declare the entire scenario ineligible.

Test static demand cycles, blocked/exhausted/cancelled results, no accidental dependency on incidental constant readiness, and revalidation after changed authority. A failed computation may not be cached as successful broad Tuple or a false negative result. Check source-denied failure where necessary dependency cannot be recovered; no silent widening.

## Adversarial mutation and rollback

Use existing artifact mutation infrastructure (telos-test-support/src/mutation.rs where applicable). Mutate independently valid products with specific expected rejecting stage; re-encode checksums/digests for tests intended to reach deeper validation rather than only corruption detection. Keep separate tests for broken byte integrity. Never execute forged unchecked code to prove that it was dangerous.

| Mutation target | Required receiving check |
| --- | --- |
| Shape | Duplicate labels, invalid lane topology, missing child, wrong proper kind, invalid tail, empty noncanonical form; reordered labels under unchanged authenticated shape authority |
| Scope | Binder depth/index/context, application fit, owner identity, same node in incompatible contexts |
| Checked site | Receiver, route, key, payload, presence, coordinate, range transform, label, contribution order, site/owner or missing/duplicate supplemental row |
| Static graph | Backing/count/range/overflow, hidden child, typed identity, invalid residual/continuation |
| Runtime recipe | Wrong root/env/variant/result/child layout, auxiliary attribute/surface pool mismatch |
| Executable | Wrong receiver provenance, slot width/lane, malformed builder state, invalid frame/window, wrong native contract |
| Compatibility | Future/nested tag under old version, directory/payload disagreement, stale ABI/digest, historical Pack conversion without authority |
| Dependencies | Stale negative miss, const digest, interface/owner revision, forged reusable fingerprint |

Classify each case before mutation: malformed structure (reject at receiving validation), structurally valid but stale/forged relationship to an authenticated owner/site/dependency (reject affected authority or authorized recompute under 31), or independently valid changed product (accept as a distinct canonical product with new correct identity and dependency closure). Reordering (a: Int, b: String) to (b: String, a: Int) is not inherently malformed: test both the stale-substitution rejection and the valid newly exported shape. Similarly a different valid payload, slot or recipe is not invalid in isolation. Preserve the original authority for forged relationship tests; recompute ordinary byte-integrity fields when targeting deeper validation, not the authenticated semantic expectation being tested.

Required outcome for invalid or stale authority is rejection or explicitly authorized recomputation/fallback under 31. A malformed semantic product cannot be used as an ordinary checked fallback. Test actual visibility of published roots, registries, attributes, cache entries and executable installation after failure. No invalid trusted entry or partially installed executable survives. Independent valid dependency-closed products may remain as allowed by 31; test that distinction rather than insist on global rollback of harmless interner allocations. Subsequent valid acquisition should succeed without using rejected authority.

Apply validation limits and cancellation paths, including bounded allocation, recursion, graph traversal and nested contextual validation. Non-success is not a passing semantic result. Check error category and stage, not only process exit or panic. Host crashes are failures, not acceptable hostile-input rejection.

## Compatibility and release evidence

Record each tested writer/reader pair by independent schema and ABI dimensions, including semantic world/type graph, static graph, metadata, ATTRIBUTES, executable schema, bytecode, native/VM frame and normalization identity. Classify supported, explicitly migrated, inspection-only or rejected. No old proper Pack executable may acquire new canonical meaning by tag rename. Test canonical new output for absence of prohibited proper Pack identity (34), including auxiliary pools.

Use 43's common evidence manifest with separate obligations for cold parity, invalidation, reuse/avoidance, source denial and mutation class. For each result retain raw artifacts or reproducible mutation recipes, byte/digest provenance, commands, actual acquisition/validation trace, source-denial evidence, canonical comparison report, status and blocker. Repeated runs of the same case are not new unique coverage. A successful codec round trip is not release evidence for an entire package chain.

## Qualification exit

G8 requires coherent production source and independently acquired products, all required domain/compatibility/mutation cases, actual source-denial and fresh VM execution, edited incremental/cold parity, observed valid reuse and negative publication evidence. Scoped G1f evidence can count toward its exact covered cases only. The focused G2a4 source-denied result and local V57 evaluator round trip do not close the full source-denied application or construction matrix. This specification does not claim the full fixture artifact harness exists.
