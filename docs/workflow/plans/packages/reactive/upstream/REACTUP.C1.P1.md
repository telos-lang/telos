---
id: REACTUP.C1.P1
category: packages
program: REACTUP
checkpoint: REACTUP.C1
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
depends_on: []
follows: null
supersedes: null
---

# REACTUP.C1.P1 — Compile and execute the full reactive surface

## 0. Executor contract

This is a proposal for the upstream owners. The user authorized implementation inside [reactive](../README.md) and requested this plan for the dependencies. No upstream patch, test change, artifact publication or promotion is authorized by this record. Execute only under a separate upstream assignment. Read the [checkpoint](CHECKPOINT.md) before changing a producer. Keep the [consumer tests](../pkg/tests/README.md) as external witnesses.

## 1. Goal

Make the same Telos source work with a rebuilt Archon, the corresponding Universe artifact and fresh imports of compiled providers. A successful check of the current public modules cannot establish this. The [provider selector](../pkg/tests/surfaces.py) exposes the staged implementations in temporary copies so compiler work can start without moving the library into the workspace.

## 2. Checkpoint acceptance

Require all of G1–G8. The endpoint is an actual package import with ordinary exports, all positive consumers executed or checked, all invalid programs diagnosed at their own expressions, cold and warm agreement, a source-denied run and direct heap evidence for REACT-I17. Track the additional M5 workspace and timing results separately. A failing existing compiler test, an unresolved language decision or a consumer masked by a provider error keeps its gate open.

## 3. Starting evidence and exact replay

Observed 2026-12-29 in `candidate/foundational-consolidation-20261216` at `201284b75064508405a0c8715d63218a615f0d39` with pre-existing working tree changes including `telos-ast/src/parser.rs`, `telos-semantic/src/checker/call.rs` and `telos-core/src/vm/proxy.rs`. Commit identity alone does not reconstruct these binaries. Archon 0.1.0 reported build `2026-12-29T11:11:09Z` and Universe `live`. SHA-256 digests for this observation follow.

| Input | Digest |
|---|---|
| `target/debug/archon` | `3be9635123c350b3ded37f6f3b539dd465587db19fba686231be7360cf97fc32` |
| `artifacts/universe.telosc` | `1c7bd6be60f31ad0c0c97a3a30762059b016b2ad1b78c4843e5421237aad071b` |

Run from the repository root. Each `probe` below is a complete fixture selector. Use one name to stop at one failure. The authoritative snippets are the files of the same name under [contracts](../pkg/tests/contracts) and [negative](../pkg/tests/negative), including the imports and generic bounds. No working tree rewrites are needed.

```sh
export ARCHON_TOOLCHAIN="$PWD"
export ARCHON="$PWD/target/debug/archon"
export PYTHONDONTWRITEBYTECODE=1
P="$PWD/docs/workflow/plans/packages/reactive/pkg"
probe() { (cd "$P" && python3 tests/verify_contracts.py "$@"); }
reactive_package() { (cd "$P" && "$ARCHON" "$@"); }
git rev-parse HEAD
git status --short
"$ARCHON" --version
shasum -a 256 "$ARCHON" "$ARCHON_TOOLCHAIN/artifacts/universe.telosc"
reactive_package check --locked --offline
probe --list
probe --surface current --provider-only
probe --surface readonly --provider-only
probe --surface observable --provider-only
probe --surface types --provider-only
probe --surface signalize --provider-only
probe --surface pipeline --provider-only
probe --surface full --provider-only
```

The runner uses `archon check --offline --color never` for static fixtures and `archon test --offline --color never` for `*_test.telos`. Each gets a standalone consumer project. A selected provider copies `src`, rebases local dependencies and adds only the relevant `expose` and `export` declarations. Each invocation starts a new temporary namespace. The current surface uses the staged package directly. The full build can fail at the first linked module. Always rerun the individual surfaces to locate independent failures. Outside a gate, a nonzero exit on a known red probe is expected.

### Reproducer ledger

Update of 2026-12-30: `attr_test` and `signalize_test` pass without an upstream change. The package now backs `@reactive` with `StorageRepresentation` and maps results to the `ReadOnlySignal` class. T7, T8 and T11 no longer gate those two consumers. Their language probes stay open. Two fixtures were added, `inherited_storage_test` and `transformed_context_test`. The [status record](../STATUS.md#compiler-and-consumer-gates) describes both. The table below is the 2026-12-29 observation.

The 33 unique cases below gave 4 passes and 29 unsatisfied contracts across grouped runs. A provider failure can mask more than one case. Counts describe outcomes, not independent causes. T1 distinguishes a rejected language form from an implementation defect.

| Command after setup | Current observation | Owner task and required result |
|---|---|---|
| `probe cross_domain_key computed_on_mutable_field dynamic_proxy_target unmatched_proxy_surface` | Four intended rejections | T1, T2, T11 preserve key, attribute and target diagnostics |
| `probe write_on_read_signal readonly_setter_call` | Both check successfully | T2 reject the mutation at its call site |
| `probe omit_literal readonly_surface` | Intrinsic argument mismatch, unresolved `S` / `SelectorPattern` and non-type alias | T3 canonical subtraction and closure |
| `probe readonly` | `type.proxy.attenuation_surface_not_ground` | T4 carry the obligation to a proven instantiation |
| `probe readonly_api_test readonly_api_write readonly_subscript_write` | Provider fails before client | T2–T4 live tracking, confinement and two static rejections |
| `probe forward observable_test observable_selector_collision` | `syntax.message` at `forward S to _target` | T5 positive carrier and collision diagnostic |
| `probe selector_test` | VM crashes loading exact `#version` | T6 materialize all exact selectors |
| `probe read_value transformed_surfaces` | `type.annotation.unresolved` for `T` and `type.mismatch` for bare trait maps | T1, T7 separate scoped types from the spelling decision |
| `probe continuation signalize_test` | `ArmOf` proof failure and unresolved result map | T7–T8 lazy repeated typed sends |
| `probe mapped_arguments` | Identity-only argument map diagnostic | T9 mapped route admission and projection |
| `probe lowering pipeline_test ambiguous_pipeline_overload` | `module.link.failed` on `LowerArguments` | T7–T10 deferred lowering and mapped overlap rejection |
| `probe attr_local_test attr_test clamped_test` | Dynamic send in static hook, unavailable imported body, demo errors | T11–T12 project accessors and execute the imported hook stack |
| `probe ensure_test state_dispatch_test` | `expected (), got None as the result of ensure(_)` | T13 settle Unit semantics and run reentrant dispatch |
| `probe hash_witness_test` | Case value does not understand `hash` | T14 witnessed set insertion |
| `probe cleanup_slots_test` | Invalid live frame slot at instruction 35 | T15 well-formed cleanup exits |
| `probe all_modes_test` | Combined provider stops at the forwarding declaration | T19 prove a single batched update, consistent branches and scope expiry |
| `probe tuple_owner_test` | No exact module initializer activation | T16 retain callable authority for tuple matches |

Additional gates are `(cd "$P" && python3 tests/verify_rebuild.py)` for T17 and the `proxy_hot_read` workload plus an instrumented core test for T18. These measure different properties from the 33 cases.

## 4. Required reads

- Follow `AGENTS.md`, the [spec index](../../../../../spec/README.md), and `docs/agents/{implementation-record-lifecycle-convention,shared-consultation-escalation-protocol,luna-patch-grade-plan-schema}.md`. Read `telos-semantic/tests/semantic/README.md` and `telos-core/tests/README.md` before adding owner tests.
- For T2–T6 read `docs/spec/lang/dispatch/{authority,capabilities,forwarding,interception,proxies,selectors,surfaces,soundness}.md` and `docs/spec/lang/matching/selectors-and-interception.md`.
- For T7–T10 read `docs/spec/lang/typing/{generic-constraints,associated-types,type-members}.md` and `docs/spec/lang/dispatch/{route-sets,transformers,type-map-recipes,representation}.md`.
- For T11–T12 use `docs/spec/arch/attributes/README.md` and the status and authority rules in `docs/spec/next/attributes/README.md` before relying on `developer-api.md`, `staging-and-const.md`, `layout.md`, `composition-and-materialization.md` or `case-reactive.md`. For T13–T18 use the matching language chapters and `docs/spec/lang/traits/hashing.md`.
- Read the relevant [package contract](../spec/README.md), [conformance matrix](../spec/verification-and-conformance.md), [live package evidence](../STATUS.md), and the selected provider and consumer together.

## 5. Authority and decisions before changing behavior

Accepted language rules control static validity. The package is the downstream acceptance case. Resolve these questions in G1 with the responsible language owners before changing the corresponding tests.

1. **Generic attenuation.** `telos-core/tests/core/language/typed_interception.rs::capability_attenuate_rejects_generic_wrapper_surface` expects rejection. CAP-CREATION-EVIDENCE requires finite certified routes. Approve a deferred creation obligation for generic declarations with concrete discharge at specialization or retain the block. Preserve rejection for any executable creation lacking evidence. A change to the test needs the recorded ruling, a positive specialization and a distinct undischarged negative.
2. **Result map.** The package chapter spells `ReadSignal` directly. `docs/spec/lang/typing/generic-constraints.md` distinguishes a trait from a proper type. The implementation spells `ReadValue<T> = any ReadSignal<T>`. Ratify the value-type spelling, existential conformance, covariance and the applied meet with `Never` before accepting it. If the bare form is invalid, retain the original fixture as a specific kind rejection and add a corresponding positive alias fixture under the approved spelling. Record the amendment in the package chapter and the manifest of expected results together. Do not quietly convert a red fixture to green.
3. **Dispatch and control.** Confirm the exact absent-selector diagnostic boundary for generic constraints versus open message sends, the property component API, and the Unit judgment of the trailing `try` in T13. If a behavior is lawful, record the language clause, minimize the affected downstream source correction and preserve the original discriminator under its lawful expectation. A new language rule requires a decision outside this plan.

## 6. Takeover and interface map

Paths below use `A = telos-ast/src`, `S = telos-semantic/src`, `C = telos-core/src`, `U = packages/universe/src`, `ST = telos-semantic/tests/semantic` and `CT = telos-core/tests/core`. All other paths start at repository root unless scoped to `pkg`. Anchors identify the observed tree. Find the symbol again after rebasing.

| Producer | Output | Consumer |
|---|---|---|
| Type annotation, dispatch and conformance in S | Scoped type, viewer, route set, normalized projection, creation and witness evidence | Checker analysis, semantic export, compiler lowering |
| `C/modules/semantic_lowering.rs` | Typed creation operand and callable owner | `C/compiler/lib`, chunk and executable projection |
| `telos-compiler-artifact/src/executable/semantic.rs`, `C/artifact/{project,semantic,validate,materialize,semantic_materialize}.rs` | Portable binders, selectors, recipes and owners | Validated import and VM activations |
| `U/{proxy,selector,attribute,callable/dispatch,callable/function}.telos` | Public contracts, type parameters and intrinsic signatures | Native registration, proxy stubs, typed continuation and attribute evaluation |
| `C/primitive/{proxy,interception}.rs`, `C/vm/{proxy,interception}.rs` | Invocation and replay of previously justified sends | Reactive proxy, observable carrier and mapped results |

## 7. Architecture and dependencies

`T1 → T2, T3, T5, T6, T7, T8, T9, T11, T13–T18` establishes a baseline. T4 consumes T3 for the inferred surface, with T2 needed for the client negatives. T5 consumes the merge distinction in T3 and joins T6 for execution. T7 and T8 join for `signalize`. T9 can use `Option` independently, then consumes T7 for existential maps. T10 consumes T8 and T9, then joins T7 for the pipeline. T12 consumes T11. T17 repeats after any portable shape change. T19 integrates all branches. No optimization depends on a test accepting a weaker type.

## 8. Ownership boundary

| Situation | Required behavior | Prohibited behavior |
|---|---|---|
| Proven route under creator viewer | Publish certified selector and access evidence | Rediscover members on the target in the VM |
| Symbolic but provable later | Preserve scoped obligation and discharge before execution | Treat missing proof as success |
| Impossible, ambiguous or unauthorized | Diagnose at the use or invalidate corrupt input | Convert to an erased fallback |
| Dynamic or reflective access to a capability | Use only generated, retained domains plus local roots | Unwrap the target or bypass omitted final members |
| Native argument traversal or escaping continuation | Retain typed source slots and activation roots | Reconstruct generic facts from runtime values |
| Imported attribute target | Accept only components issued for that invocation | Forge a target by name or receiver type |

## 9. Invariants

- **INV-01** Static failures point to the attempted operation. Existing key-domain separation and proof failures stay enforced.
- **INV-02** The creation viewer, target proof, generated closed shape, local roots and live target sends survive aliasing, erasure and transport.
- **INV-03** Exact and symbolic selector domains preserve kind, labels, optionality, rest and setter RHS. Forwarding preserves target identity and explicit members.
- **INV-04** Each mapped arm retains one source and its scoped substitutions. Only admitted surfaces instantiate. Each evaluation reads each mapped slot and proceeds once in the original authority.
- **INV-05** Accessor identity includes the declaring property, receiver, hook invocation, component and layout ownership. Failed writes cannot publish.
- **INV-06** Cleanup preserves transfer, stack height, first error and valid callable owners. Collection callbacks use the selected witnesses.
- **INV-07** Warm, cold and source-denied execution agree. Validators reject malformed or missing evidence before execution.
- **INV-08** The untracked nonescaping getter has measured allocation behavior. Escaping invocations and reflective operations retain their semantics.

## 10–12. Scope, impact and flexibility

**Fixed** are the invariants, accepted language authorities, proof ownership, stable IDs and absence of reactive-specific branches in the compiler. **Flexible** are private function splits, file locations after moves, test names and equivalent typed APIs. **Verify first** the source revision, toolchain pair, diagnostic codes, available tests, schema compatibility and the decisions in section 5. Schema updates include producer, validator, reader, compatibility marker, source-denied tests and artifact regeneration in one change. Reject old incompatible inputs explicitly. Do not serialize inference-local variables or live arena indices.

The affected units are the AST, semantic checker, compiler artifact schema, compiler, VM, Universe, state and attributes demo files named in T1–T19. Test files below are existing owners unless marked new. No framework, UI, reactive graph redesign, workspace membership change, global build flag change or unrelated cleanup belongs here.

## 13–14. Stop rules and corrections

Stop the affected task and use the consultation protocol if a language rule, creator authority, generic proof, VM transfer, lifetime, compatibility or safety decision diverges from this plan. Save the exact command, first failing expression, expected judgment, producer trace, scoped diff, attempted fix and requested ruling. Keep independent tasks moving. For a mechanical failure allow up to three explained corrections. Before a semantic change record observation, hypothesis, evidence, predicted result and discriminator. Make one serious correction for that cause. If it fails, consult. Review a newly exposed failure at its first producer before writing a second fix.

## 15–17. Test placement, execution budget and baselines

The ledger supplies real external package boundaries. Add language judgments to ST, parser cases to `telos-ast/tests` and projection, corruption or VM checks to CT. Keep tests in existing module trees. Register new modules in the parent `mod.rs`. During BUILD run only the named probe and new owner test for the task. At STABILIZE run its joined gate. Reserve all-target and full performance work for G8. Serialize Cargo jobs, inspect `-- --list` for an empty filter and require actual selected tests. A timeout, a crash before discovery or zero tests leaves the gate open.

Classify regressions A for caused, B for probable, C for uncertain and D for unrelated. Fix A/B at origin. Compare C once with an independent predecessor or cold copy. Record D with the repro and continue unless the gate depends on it. The ledger contains observed failures and explicit hypotheses. A validator may reject an image far downstream of the faulty producer. A local consultation always pauses that task.

## 18. Ordered patches

For every task below, consume the listed predecessors, add the specified owner regression first and run its named `probe` and focused Rust filter from section 19. Defer the other probes to the join gate. Record the changed interface, exact case count, result and first residual in [CHECKPOINT.md](CHECKPOINT.md). A local stop applies in addition to section 13. Function names point to existing owners unless explicitly marked as additions.

### T1 — Freeze toolchain and independent controls

**Input** is the current tree and section 3. **Output** is a dated G1 baseline and the decisions in section 5. Keep the working tree diff and separate the checked source, binary build time and artifact digest. Reproduce the four controls and the first isolated failure in each assigned branch before touching its owner. Read `pkg/tests/verify_contracts.py::REJECTIONS` and check the rendered diagnostic locations, including invalid cases that currently stop in the provider. Keep each expected class narrow. If a provisional diagnostic name changes, bind it to the approved registry entry and require the offending source span. A generic constraint failure elsewhere in the same file cannot satisfy the oracle.

Use `probe --list`, G1 and `probe --surface full --provider-only`. Consult if a different toolchain cannot reproduce an assigned failure. Classify the change before patching. Keep the original suite, any amended fixtures and the raw diagnostics distinguishable.

### T2 — Reject unproven typed mutation

Needs T1. Produces INV-01. `probe write_on_read_signal readonly_setter_call` accepts `view.set(1)` in `T |= ReadSignal<Int>` and `read.items = 5` on a closed attenuated surface. Both consumers print `checked consumer 0.1.0: no errors`. A runtime trap on an erased value cannot enforce this compile-time requirement.

- Trace `S/checker/expression.rs::synthesize_method_call`, `synthesize_set_property` and `synthesize_set_index_expr` through `S/dispatch.rs` and `S/checker/call.rs::analyze_unresolved_application` (near 8155). That path groups `DispatchMissing`, `DispatchInaccessible` and `DispatchAmbiguous` into `Unknown(DynamicMessageSend)`. Confirm the terminal judgment for each fixture before editing. The shared loss of precision is a candidate cause until these traces agree.
- Preserve the receiver kind and lookup result. Diagnose a definite missing requirement on a statically constrained or closed receiver by the approved rule. Keep inaccessibility and ambiguity distinct. Preserve legitimate `Dynamic` sends, recovery for unresolved types, open receivers and existing does-not-understand semantics. Never match reactive names. Use `S/diagnostic.rs` and `S/diagnostic_presentation.rs` for a missing diagnostic and place it on the original operation.
- Extend `ST/capabilities/{dispatch,setters,index_generics,dynamic_boundaries}.rs` with the failing pair, subscript mutation, a successful read, two read/write bounds, an ordinary setter and the erased control. Test the same declarations through an imported provider.
- Accept when the pair fails for the required reason, the controls remain valid and the T4 client mutations fail after formation. Consult if a new static restriction would outlaw existing open sends without an approved rule.

### T3 — Normalize setter omission and discriminate merge failure

Needs T1. Produces canonical derived rows for T4 and T5. Run `probe omit_literal readonly_surface`. The minimal literal is `S::Omit<#_=(_)>::Omit<#[...]=(_)>::Closed`. The package also uses `SelectorPattern.setters` and `SelectorPattern.subscriptSetters`. The first form fails the intrinsic signature. The second also lacks those public Universe constants.

1. Inspect `U/selector.telos::SelectorPattern` (near 88), `S/types/type_member.rs::ProtocolOmit` and `S/types/annotation.rs::lower_scoped_derived_projection`. The constant selector-pattern path around 7362 handles `ProtocolPick`. Both `Pick<P: SelectorPattern>` and `Omit<P: SelectorPattern>` take the same pattern kind in `docs/spec/lang/dispatch/surfaces.md` near 266. Give `Omit` the same canonical, kind-checked input. Resolve both literal and authorized named constants to the same pattern. Publish those constants in Universe with the appropriate static signatures. Confirm the intrinsic surface grammar before extending it.
2. `S/types/projection.rs` around 2295 leaves `ProtocolOmit` symbolic. In `normalize_surface_operator` subtract only identified domains once the receiver and pattern are known. Preserve unresolved operands for substitution. Respect exact and symbolic rest domains, labels, optionality, overloads, generic binders and tail openness before `Closed`. Keep method and getter selectors with matching bases. Check normalization and canonical hashing after import.
3. In the `ProtocolMerge` branch around 2499, incompatible entries can return `Ok(None)`. Separate deferred normalization from a concrete conflict. Require compatible overlap or a conflict witness at the concrete `Observable<S> |= Protocol` obligation. Do not diagnose a generic declaration merely because `S` is still open.
4. Extend `ST/capabilities/{surfaces,type_lambdas}.rs`. Compare literal and named forms, mixed property and subscript writes, final setters, same-name methods, optional vs required rest, an empty row, nested aliases, compatible shared entries and `version: String` against `version: Int`.

Accept when both probes check and a closed row excludes both write families with all retained routes callable. T5 owns the collision consumer. Consult if subtraction needs a representation for residual symbolic domains outside the accepted surface model.

### T4 — Transport generic attenuation evidence

Needs T1 ruling and T3 for the derived case. Produces INV-02. First run `probe readonly`. The wrapper proves `S::Surface <: R::Requirements::Open` and calls `Capability.attenuate<R, S>(source)`. It fails with `type.proxy.attenuation_surface_not_ground`. Then run `probe --surface readonly --provider-only` and the three `readonly_api` / subscript consumers in section 3. The explicit protocol path isolates this defect from `Omit`.

- `U/proxy.telos::Capability.attenuate` forwards to a raw operation with the target type. `S/checker/call.rs` near 6164 invokes `S/core_surface/identity.rs::ground_capability_attenuation_surface` at the generic definition. An unresolved surface has no fixed selector set there. Inspect `S/checker/analysis.rs::CallSpecialization` and `S/generic_evidence.rs`. Preserve the chosen surface, target, proof context, explicit/contextual/default priority, creator viewer and required coverage as a typed obligation in the existing specialization evidence. Do not substitute the Universe module's viewer.
- On each concrete specialization, substitute by binder identity, check non-Dynamic target, required-open coverage and generated required-only shape against `R::Closed`, including optional/rest overlap. Discharge through nested wrappers, imported functions and reified calls. Require evidence before executable creation. Reject an unresolved, conflicting or unauthorized instance. Reuse direct ground creation when already proven.
- Follow `C/modules/semantic_lowering.rs::{ProxyCreationSpec,project_proxy_creation,project_proxy_creation_selectors,is_static_only_proxy_surface}` through `C/{chunk,compiler/lib/scope}.rs` and the portable owners in section 6. Carry stable route contracts plus provenance. Validate before materialization. Consume via `C/primitive/proxy.rs::capability_raw_attenuate` and `C/vm/proxy.rs::{proxy_creation_site,synthesize_proxy,activate_proxy_stub}`. Generate only the certified routes. No target enumeration, public cast or target peel.
- Add the accepted split of the existing generic rejection in `CT/language/typed_interception.rs`, two disjoint instantiations of one wrapper, nested wrappers, a missing requirement, viewer-private and final members, optional/rest overlap and corrupted evidence. Test direct, erased, message, method lookup and stacked proxy sends. Add semantic formation cases to `ST/capabilities/surfaces.rs`.

Accept G2. A successful read tracks the original proxy, a write changes neither value nor observer count through the confined receiver, omitted action methods disappear only for a narrower explicit protocol and no unspecialized creation can execute. Consult if this requires runtime rediscovery or no safe executable specialization boundary exists.

### T5 — Parse, prove and synthesize forwarding

Needs T1 and T3 merge classification. Joins T6 at G3. `probe forward` reports `syntax.message` with `getters require an explicit` result annotation. `forward S to _target` currently reaches member parsing as a getter. `A/parser.rs::{parse_class_body,parse_class_member,starts_delegation,parse_delegation}` handles `via` delegation of accessors. It does not establish a class forwarding declaration.

1. Add a dedicated `ClassMember` form in `A/ast.rs`, parse the type expression, `to` and member reference with individual spans before ordinary getter parsing in `A/parser.rs`. Include `A/structural_hash.rs` and every exhaustive visitor. Preserve existing identifiers, `via` and missing-token recovery.
2. In `S/{session,checker/declaration,signature,dispatch}.rs` build a forwarding declaration with the receiver's own member access, including receiver-private `_target`. Require a static subtype proof. Construct one stable forwarded entry per required routable domain in the ordinary surface registration path. For symbolic `S`, preserve substitution and coverage as a scoped obligation. Optional entries require proven required implementation. Reserve roots locally. Direct declarations win. Inherited or competing unoverridden sources conflict. Allow delegation to a final implementation. Reject erased or checked-conversion-only targets.
3. Project genuine proven sends in `C/modules/semantic_lowering.rs` and `C/compiler/lib/{class_decl,impl_decl}.rs`. Preserve binder order, labels, ordinary route choice, rest and return contracts. Include generated entries in export/import and invalidation. Compile `pkg/src/proxy/observable.telos` against `Proxy<Observable<S>, ObservableCarrier<S,T>, ...>` with no special witness.
4. Add parser cases to `telos-ast/tests/parser.rs`, semantic cases to `ST/capabilities/{surfaces,dispatch}.rs`, and execution cases to `CT/compiler/declaration_dispatch.rs` and `CT/language/typed_interception.rs`. Cover explicit overrides, conflicts, roots, final, two substituted surfaces and an imported generic carrier.

Accept `probe forward observable_test observable_selector_collision` after T6. Require version 2, two watcher callbacks seeing the final value, one rerun of the sink, and the collision reported at `observable<DocWithVersion, Doc>`. Consult on an unresolved forwarding/override rule or a missing symbolic proof representation.

### T6 — Round-trip exact selectors and refine control arms

Needs T1. Produces the exact selector path for T5. `probe selector_test` crashes before the test runs with `selector pattern kind Exact(Getter) is incompatible with base Named("version")`. This test has no carrier, merge, capability or dependency graph. The same failure arose when the control interceptor became reachable.

- `telos-common/src/selector.rs::SelectorPattern::exact` accepts a fully specified selector. `SelectorPattern::new` checks generalized patterns and requires a gap in relevant forms. `C/artifact/project.rs::project_selector_pattern` serializes the exact shape and `C/artifact/materialize.rs::portable_selector_pattern` (near 1531) reconstructs it through `new`. Compare the portable representation for `#version`, `#version()`, `#version=(_)`, `#watch(_, _)`, `#batch(_)`, subscripts and gap patterns.
- Reconstruct an unambiguously exact shape through validated `Selector::new` and `SelectorPattern::exact`. Keep generalized patterns on their validated path. If representation is ambiguous, preserve an explicit discriminant in `telos-compiler-artifact/src/executable/constant.rs` with its validator and compatibility update. Reject impossible kind, base, arity and label combinations. Never interpret any rejected pattern as automatically exact.
- Add round-trip and invalid-input tests beside the common constructors and projection/materialization pair. Add a CT typed interception test that destructures `invocation.arguments` in the matched arm. Check refinement of `Arm::Result` and the pack in `S/checker/expression.rs` and `S/types/projection.rs` if this next layer fails after load. Require evidence before changing refinement.

Accept `probe selector_test` with one executed test and distinct getter, method and setter outcomes. G3 must also exercise the three intercepted control arms and ordinary fallback. Consult if preserving exactness changes matching semantics.

### T7 — Preserve binders under existential type maps

Needs T1. Produces the proper value map for T8–T10. `probe read_value` reduces the failure to `export type ReadValue<T> = any ReadSignal<T>`, with unresolved `T`. `probe transformed_surfaces` instead uses `ReadSignal` directly and reports `static definition body has kind a non-type value, expected Type`. Keep the causes separate.

- Trace `S/types/annotation.rs::lower_scoped_type_form` near 2999–3031. The existential branch goes through `resolve_existential_type` around 4777 and `intern_scoped_free`. `resolve_trait_ref_for_conformance` near 7561 uses ordinary `resolve_type_form`. A free type cannot encode this bound variable. Lower the existential trait reference and every argument under the current binder stack. Extend `S/types/type_lambda.rs::ScopedTypeData` and its visitors if the form cannot currently represent bound arguments. Retain captured free variables separately.
- Implement capture-avoiding shifting, substitution and beta reduction. Verify kind, arity, normalization, equality, variance, free-variable collection, stable hashing and export/import. Audit `S/static_definition.rs`, `S/checker/static_body.rs` near 785, `S/types/projection.rs` and the type-map recipe projections in section 6. Preserve the classifier distinction between a bare trait and an inhabited value type. Verify that a `Computed<T>` can be packed into the specified result and both read handles can be passed to the pipeline with their real witnesses.
- Extend `ST/capabilities/{type_lambdas,existential,higher_kinded_generics,surfaces}.rs` with shadowed parameters, two applications at different types, an unbound argument, wrong arity, imported applications, and identity vs mapped result aliases. Check both spellings from section 5 under the recorded ruling. Add an execution case with an existential result and a typed `get()` in `CT/language/typed_interception.rs`.

Accept `probe read_value` and `probe --surface types --provider-only` plus the approved paired contract for `transformed_surfaces`. Consult if generalizing existential constructors would change coherence or the trait-value distinction. No `Dynamic` result, special map for a package trait or implicit witness invention.

### T8 — Recover the projected source-arm witness

Needs T1 for the minimal case and T7 for integration. Produces a typed repeatable continuation. `probe continuation` uses `Same` and `Computed`, obtains `let next = t.continuation` and calls `next.call(with: args)` in a closure. The checker returns `type.generic.constraint_unsatisfied` for `ArmOf`. The working [concrete mapper](../pkg/src/transform/results.telos) uses `t.proceed(with: args)` on the same typed pack.

1. Read `U/callable/dispatch.telos::{MappedArmOf,Intercepted,ArmOf,CallSite,Transformation}` and `U/callable/function.telos::Proceed`. The premise is `ExposedArm::Source |= Intercepted<S>`, which entails `ArmOf<S>` then `CallSite<S>`. Trace receiver specialization, substituting `Source`, closure capture and the obligation entering `S/checker/call.rs::discharge_generic_conformance_obligations` near 5441 and 5569. Compare normalized and original keys, including the enclosing `S`. The missing entailment is observed. Which step loses it remains unconfirmed.
2. Fix the first producer in `S/{generic_evidence,types/projection,core_surface/identity,trait_dispatch}.rs` that drops the associated bound, supertrait chain or its substitution. Preserve the existing evidence identity through capture and serialization. Distinguish unrelated surfaces with the same signature. Never authorize an arbitrary associated projection or suppress the `Proceed` constraint.
3. Extend `ST/capabilities/{generic_associated_constraints,supertraits}.rs` and `CT/language/typed_interception.rs`. Compare a direct call, escaped call, two successive live calls, captured labels, transformed target in a different module and a mismatched source. Keep a negative without `MappedArmOf`.

Accept `probe continuation` and, after T7, `probe --surface signalize --provider-only` and `probe signalize_test`. Verify zero subscriptions before the first read and repeated reads yielding 6 then 10. Consult if a different associated family is being selected. Preserve the original failing call.

### T9 — Admit nonidentity argument maps and retain both arm views

Needs T1. Uses T7 when binding the public aliases. Produces admission and executable mapped slots for T10. `probe mapped_arguments` isolates `Proxy.transforming<Service, Table, Option, Option, X>`. The checker says `Proxy.transforming currently requires an identity argument map`. No signal type or lowering operation is involved.

- `S/checker/call.rs` near 6125 and `S/core_surface/identity.rs::proxy_argument_map_parameter` impose an identity-only restriction. `S/types/projection.rs::{normalize_surface_operator,map_surface_arms}` owns ordinary mapping and route formation. Apply FA independently to each non-reserved parameter and FR to the result under the source binders. Preserve labels, rest partitions, exact selectors, fixed type arguments, site and source identity. Establish `XFORM-ADMISSION-TRIVIAL` for identity arguments with the permitted result map. Require a protocol premise for unresolved nontrivial mappings and check applied overlap and meet at concrete formation. Do not route mapped callers using source parameter types.
- `C/modules/semantic_lowering.rs::ProxyCreationSpec.argument_map_identity` is a flag. Carry both closed map recipes with binder substitutions and the certified exposed-to-source arm relation. Update all portable sites in section 6 including `C/artifact/validate.rs` near 8695. Check recipe scope, arity, classifier, owner, source uniqueness, argument/result relation and admission before accepting executable metadata. Identity can remain a fast path with equivalent evidence.
- `C/primitive/proxy.rs::proxy_raw_transform` near 74 repeats the rejection. `C/vm/proxy.rs::map_structural_proxy_result_arms` near 775 only maps results. `C/vm/interception.rs::select_mapped_structural_proxy_arms` near 1036 and its consumers near 1250 must retain both the selected mapped arm and original instantiated arm. Expose mapped caller arguments and proceed under the original source contract. The VM consumes the admitted relation. Removing the guards alone is unsound.
- Extend `ST/capabilities/{surfaces,typed_routes,route_oracle_differential}.rs` and `CT/language/typed_interception.rs`. Exercise `Option`, identity, concrete labels, zero arguments, positional and labeled rest, generic methods, distinct arities and invalid recipes. Use an independently established overlapping covariant map as a control in addition to the `ReadValue` meet from section 5. Reject a missing meet, duplicate source mapping, invalid result or foreign viewer before a target call.

Accept `probe mapped_arguments` and a fresh-import execution proving exact arguments, results and source routing. The final negative `probe ambiguous_pipeline_overload` must reach the mapped `format(_)` admission failure after T10 links. Consult if admission or executable evidence cannot be represented without changing the authority model.

### T10 — Provide typed argument lowering in Universe and the VM

Needs T8–T9 for execution and T7 for the public pipeline. `probe lowering` imports only the missing trait and implements it for the concrete `ReadOnlySignal` constructor. `module.link.failed` says `module universe:callable.dispatch does not export route 'LowerArguments'`. `U/callable/dispatch.telos::Transformation` exposes arguments and a source continuation but no slot traversal.

Implement the contract in `docs/spec/lang/dispatch/transformers.md` section 4, using the live binder spelling for the return type.

```telos
export trait LowerArguments<FA: Type -> Type> {
  lower<T>(_ value: FA<T>) -> T
}
// Member of Transformation<S, FA, FR, Site, ExposedArm>
native lowered<M>(using mapper: M) -> <ExposedArm::Source as CallSite<S>>::Arguments
  where M |= LowerArguments<FA>
```

- Check the public route and native declaration against ordinary Universe bootstrap. Register the matching `Transformation` primitive beside `C/primitive/interception.rs::invocation_arguments` with the existing `telos_native_macros::primitive` pattern. Implement in `C/vm/interception.rs` using T9's source arm, captured arguments and retained mapper witness. Thread resumable calls through `C/vm/control.rs` and the existing GC root visitors for their owning activation. Inspect the live continuation representation before adding a new frame variant.
- For each actual slot instantiate `lower<T>` at the original substituted slot type. Traverse once per evaluation in canonical pack order, preserving positional and labeled rest, zero slots, mixed indices and the independent assignment value. Root receiver, mapper, current slot, partial output and continuation across reentry and collection. Resume at the next slot after a successful call. Propagate the first error without replay or a target send. Rebuild a typed source pack. Do not eagerly lower on creation, cache a lowered pack between reads, impose lowering on unrelated transformers or call through `Dynamic`.
- Add semantic checks for wrong mapper constructors and projected return types in `ST/capabilities/{higher_kinded_generics,rest_contracts}.rs`. In `CT/language/typed_interception.rs` assert per-slot witness, label order, throwing mapper, reentry, collection during the second slot, repeated use, escaped calls and source-denied execution. Add one transformer that never proceeds.

Accept `probe lowering`, `probe --surface pipeline --provider-only` and `probe pipeline_test ambiguous_pipeline_overload`. The service has zero calls before the first read, yields 13, 15, 23 and receives exactly three calls. The invalid consumer must fail for admission at its factory. Consult if a mapper call can suspend without rooted state or the mapping changes the source pack.

### T11 — Issue typed mutable-property components and publish hooks

Needs T1. Produces INV-05 for T12. `probe attr_local_test` isolates `context.transformSetter(target.setter, using: Clamp())` and reports `attribute.hook-non-static` with `a Dynamic send is not static`. `probe attr_test` imports the real hook and instead reaches `the callable has no static body`. The two diagnostics mark different stages.

1. `U/attribute.telos` near 58 defines an empty `MutablePropertyTarget<R,T>`. Its `ImplementationContext` accepts `GetterTarget<R,T>` and `SetterTarget<R,T>`. Expose compiler-issued, statically evaluable projections for the available components. Verify component visibility and mutability in `S/session.rs` near 16364 and `S/attribute_staging.rs` near 475. Issue a pair belonging to the actual property, never an arbitrary accessor of the same type.
2. Update `S/attribute_context.rs::target_is_issued` and the `TransformGetter` / `TransformSetter` checks near 100 and 412 to validate the current invocation, property and component. Confirm a child projection inherits the correct receiver, stage and slot authority. Reject siblings, stale handles, wrong component or kind, forged fields and a setter on an immutable property. Retain the ban on ordinary Dynamic sends in `S/static_callable.rs`.
3. Inspect `S/artifact/export.rs::export_static_callable_body_records` near 5369. A hook without a static program cannot be exported as one. Verify program production after the local projection fix, then compare imported closure dependencies in `S/artifact/import.rs` near 7724 and the `NoBody` branches of `S/static_eval/machine.rs` near 8125 and 8568. If still missing, fix the first lost program or dependency and its stable owner. Preserve rejection of truly nonstatic hooks.
4. Follow `C/modules/semantic_lowering.rs` and `C/compiler/{attribute_elaboration,attribute_plan,lib/class_decl}.rs`. Both transforms use one receiver-local reserved slot per property. Guard writes before proceeding, publish only after success and preserve ordinary nominal access. Add local and two-package body tests to `ST/integration/static_callable_execution.rs` and `CT/compiler/attribute_staging.rs`, including invalid cross-property handles, two fields of one type, two receivers, inherited access, failure and replay.

Accept `probe attr_local_test attr_test computed_on_mutable_field`. Local assignment clamps to zero. Both imported tests must execute and verify nominal identity, independent memoization, batching, no subscription for untracked reads and no write inside a computed. Consult if static tokens would escape their issuing frame or if a layout or composition decision conflicts with ATTR001.

### T12 — Repair the external clamping provider

Needs T11 for an executing stack. `probe clamped_test` currently fails while building `packages/attributes`. Confirm directly with `(cd packages/attributes && "$ARCHON" check --offline --color never)`. The diagnostic identifies `_level` as a storage target and reports `type.application.argument_kind_mismatch` at argument 1 elsewhere in the same package.

- In `packages/attributes/src/clamped.telos::ClampFixture` use the actual mutable property target required by `clamped`. The `@get @set` storage fixture does not make the storage token a property token. Preserve the test of the public `level` setter. If synthesis from storage is a separate documented promise, add an independent fixture and route it to the attribute owner.
- Align `packages/attributes/src/{counted,trace}.telos` with `U/attribute.telos::CallableTarget<R,A,Out>`. Check every associated transform and invocation signature. A classified `A: (***: Type)` cannot substitute for an ordinary parameter by assertion. Preserve actual label and pack checks. Rebuild the provider independently, then run its own tests.
- Keep the order in `pkg/tests/contracts/clamped_test.telos`. Add a failure case with no notification after a rejected setter, and test each legal stack order according to the attribute composition rules. Preserve validation of reversed clamp bounds.

Accept a clean provider, real provider test discovery and `probe clamped_test` observing exactly 10, 100, 0. Consult if the live callable protocol still requires a different kind or the two providers disagree about issued accessors.

### T13 — Resolve trailing ensure and restore state dispatch

Needs T1 Unit ruling. `probe ensure_test state_dispatch_test` gives the same `expected (), got None as the result of ensure(_)`. The minimal body declares `-> Unit`, ends the protected block with a `while` and appends one item in cleanup. No reactive or state import is necessary for the first failure.

- The result disagrees across layers. `S/checker/expression.rs::synthesize_while_expr` ends with `ctx.store.unit()` near 7575. `C/compiler/inliner.rs::compile_while_expr` delegates to `compile_while_true`, which emits `Bytecode::Nil` at the common exit near 508. `C/vm/dispatch.rs` near 4747 pushes `self.none_value()`. The guarded fallback sends `whileTrue(_)`. `C/primitive/block.rs::block_while_true_shape` documents the same absence result. The checker and the executed loop thus produce different result contracts.
- `A/parser.rs` around 2503 desugars the trailing protected block to an expression. `U/callable/closure.telos` exposes dynamic `whileTrue` and `ensure` results. `C/primitive/block.rs::block_ensure_shape` and `C/vm/control.rs::EnsureCleanup` restore the saved body transfer, including its returned value, after successful cleanup. The checked Unit boundary sees the loop's `None`. This explains the symptom in both clients. Preserve cleanup transfer semantics.
- Compare an empty loop, a nonempty loop, an explicit trailing `()` inside and after the protected expression, a value-producing closure, a guarded fallback and a direct `.whileTrue` call. Consult `docs/decisions/accepted/{0016-sacred-selector-inliner-and-override-guard,0027-error-handling-surface-syntax}.md` under the current specification index. If the checked source loop produces Unit, emit the established constant `Value::unit()` at its result boundary on both source paths, preserving ordinary method sends. Audit `C/compiler/lib/expr.rs::compile_while_let` near 5203 for the same distinction between scratch initialization and final result. If absence is required, fix the semantic judgment and add explicit Unit to `packages/state/src/observation/{emitter,watch_cell}.telos::dispatch`. Record the ruling for the isolated fixture. Never coerce every `None` or replace an arbitrary protected result with the cleanup result.
- Add cases to `CT/vm_execution_control.rs` for normal value, Unit, return, throw, nested cleanup and cleanup failure. In state test a reentrant enqueue, cancellation, callback failure and the next dispatch after unwind. Use the existing queue semantics. Avoid changing the reactive watch contract as a workaround.

Accept G6 with `seen` equal to [0, 1, 2] for the loop and [1, 2] after subscription cancellation in state. A changed Unit judgment needs the amendment in section 5 and an explicit valid positive. Consult on disagreement between the result contract and control transfer policy.

### T14 — Honor trait-only hash and equality witnesses

Needs T1. `probe hash_witness_test` inserts a case value with only `impl Hash for Entry` and `impl Eq for Entry`. `MutSet<Entry>` raises `<case> does not understand 'hash'`. The declarations in `U/collection/{mutable_set,mutable_map}.telos` require `Hash`. Read `U/traits.telos::{Hash,Eq,KeyEq}` and require the hash witness's paired key relation. Public equality and key equivalence can differ. A lawful `Eq` may supply the relation. A companion `KeyEq` must remain available when it cannot.

- `C/primitive/ordered_hash.rs::{locate_key,hash_key,keys_equal}` calls `C/primitive/mod.rs::{send_hash,send_eq}`. The dynamic selector send does not carry the trait-only witness. Compare the normal proven generic call in `S/trait_dispatch.rs` and `C/compiler/lib/impl_decl.rs` with the callback activation. Determine where the collection's key witness is available and transport the admitted evidence through the native call environment. Use the ordinary witnessed invocation path for required contracts. Keep legitimate dynamic behavior on truly erased paths. Do not publish trait-only members globally or hash by rendered text.
- Preserve numeric SameValueZero, stable insertion order, collision resolution, callback mutation guards, rooted candidates across allocation, and release every heap borrow before a callback. Add `CT/collections/ordered_set.rs` and `CT/execution/impl_witness_environment.rs` cases for two variants, duplicate identity, unequal colliding keys, equal distinct keys, an imported implementation, a throwing callback, reentrant mutation and numeric keys. Include a map lookup and removal.

Accept `probe hash_witness_test` with true, false, true insert results, hash and paired key equivalence actually invoked and no new public selector on the enum. Consult if the current collection contract supplies no witness and an API or representation change is needed.

### T15 — Retire captured pattern locals while live

Needs T1. `probe cleanup_slots_test` fails artifact validation with `prototype 4 instruction 35 references local slot 3 outside the live frame range 0..3`. In `runCleanups()` a `while let Option::Some(cleanup) = _cleanups.popLast` captures `cleanup` in a protected block. On the exit path the emitted sequence is `ReleaseScratchLocal(4)`, `ReleaseScratchLocal(3)`, `CloseUpvalue(3)`. Slot 3 has already left the frame.

- `C/compiler/lib/expr.rs::compile_while_let` near 5145 closes captured bindings on the loop backedge, merges failed matches and breaks, releases scratch, then ends the scope. Inspect `setup_pattern_frame`, `commit_pattern_frame` and `C/compiler/lib/scope.rs` for capture ownership. Compute the live stack separately for a failed match, committed iteration, continue and break. Close each live captured binding before release, exactly once per lifetime. Do not close an uncommitted binding. Distinguish compile-time scope bookkeeping from emitted runtime cleanup. Keep RHS evaluation once per attempt.
- Preserve `C/artifact/validate.rs` live-frame checks near 5930. Compare staged and visible slots with the branch targets after the correction. Add `CT/execution/repair_regressions.rs` coverage for empty input, escaped per-iteration captures, a failed destructure after a success, nested break/continue, catch binding and thrown cleanup. Add malformed bytecode rejection beside the validator.

Accept `probe cleanup_slots_test` drains 3 then 1, rethrows the original `failure`, validates the image and leaves no retained iteration capture. Consult if fixing the loop requires changing how all protected blocks transfer control.

### T16 — Preserve tuple projection installation authority

Needs T1. `probe tuple_owner_test` uses `match (self, other)` in an inherent `==(_)` over two variants. The image fails `Tuple at native result authority: prototype 2 has no exact module initializer activation`. The diagnostic distinguishes the root kind. A failed callable branch would report `no exact callable installation`. This image instead traced the failing prototype to a module initializer.

1. `C/artifact/mod.rs::tuple_body_owner` walks `Nested` owners to a callable or module initializer. For this message, `C/artifact/validate.rs::validate_tuple_at_installations` near 1985–2063 requires a known module and `ProvenanceFact::Exact(None)` for both root and current `conformance_caller`. Dump the prototype index, triggering checked pack, scalar site or `GetTupleSlot`, lexical chain, two activation facts and installed method recipe. Compare a module function, inherent method, conformance method and nested closure. Identify the first divergence. The diagnostic alone cannot prove which predicate failed or whether prototype 2 belongs to the comparison body.
2. Trace `C/compiler/lib/impl_decl.rs::{install_accepted_inherent_impl_members,compile_behavior_member_with_receiver_mode}`, `C/compiler/lib/mod.rs::compile_block_with_receiver_mode` near 752, the `tuple_projection_owner` producer in `C/compiler/lib/expr.rs` near 2749 and `C/artifact/capture.rs::{capture_constant,capture_closure}` near 1050–1118. Capture currently consults tuple send owners, projected owners and eligible scalar sites. A `tuple_lexical_block` keeps a nested owner. Check that the site triggering validation had its callable identified before closure capture and that a method body was never classified as a nested lexical block. Follow `C/modules/semantic_lowering.rs`, `C/artifact/{project,materialize}.rs` and `telos-compiler-artifact/src/executable/prototype.rs` across the round trip. Preserve the canonical callable if it was lost. If installation evidence is correct, repair the activation producer at the first missing fact. Do not accept absent evidence, conflate a method with a module initializer or grant a receiver by type shape.
3. Add paired execution cases to `CT/language/inherent_impl.rs`, round-trip cases to `CT/execution/artifact_side_tables.rs`, and validator negatives for a forged owner, unattached body and conflicting installations.

Accept `probe tuple_owner_test` returns true for same input and false for a distinct variant. A fresh import must retain the same authenticated owner. Consult if the proposed change widens the authority accepted by another installation kind.

### T17 — Guard invalidation on selector removal

Needs T1. Repeat after schema and publication changes. Run `(cd "$P" && python3 tests/verify_rebuild.py)`. The script inserts `ComputedSlot.verifyWith(_ flag: Bool) -> Epoch = self.verify()`, checks the provider, removes only that declaration and checks again. A separate cold copy has byte-identical final source. All three checks passed in this run. The historical `artifact.canonical_image.invalid` message was `callable-declaration-contract query owner has no callable-signature semantic row`. Treat this as a watch case, not an established current defect.

- Add a focused deletion and re-add test in `ST/incremental/callable_dependencies.rs` and inspect `ST/incremental/declaration_authority.rs`. Compare canonical declaration-contract rows, callable signatures, dependent diagnostics and exported query owners warm vs cold, including an unchanged sibling. The script checks successful exits only.
- If a discrepancy reproduces, trace the deleted selector's owner and affected dependents to `S/artifact/export.rs::export_query_image_v4_scoped` near 8157. Fix invalidation or republishing at the first stale producer. Keep the exporter check. Do not clear all caches as a fix or invent a placeholder row.

Accept G7 with identical affected products and preserved unrelated products. No production change solely on this historical report.

### T18 — Measure and enforce nonescaping proxy reads

Needs T1. Joins T6 for exact selector behavior. Run `reactive_package test --test invariants --filter proxy_test --locked --offline` and `reactive_package bench --bench proxy_hot_read --locked --offline`. `trackedKeyCount == 0` only proves absence of member signals. The original full timing run stopped after 180 seconds. Neither result measures the VM heap.

- In `U/callable/dispatch.telos::Invocation.selector` inspect `self.message.selector`. `C/primitive/interception.rs::invocation_message` materializes a message and `invocation_arguments` builds a pack. Inspect `C/vm/{proxy,interception}.rs` for creation of invocation, captured arguments and continuation before entry. Use `C/heap/mod.rs` allocation paths and existing runtime counters or a test-scoped counting hook. Attribute allocations by object kind during a measured loop, including transient objects that die before collection. Record the empty-loop and direct getter controls. Do not infer allocations solely from source or elapsed time.
- Add `CT/language/typed_interception.rs` and `CT/memory/pack_gc.rs` tests with a warmed, scalar, untracked, nonescaping getter, tracked read, explicit message request, saved invocation and escaping continuation. Check the consumer result to prevent elimination. Separate setup, wrapper construction and teardown from the loop. Measure 100,000 reads in the benchmark shape, one thread, no unrelated VM activity. Include writes with no active watchers and cancellation of the last watcher.
- Where measured, project the selector directly from the captured authorized selector and register its Universe member through the native primitive mechanism. Materialize message, arguments and continuation only upon demand. Preserve interception semantics, identical escape behavior, GC roots and view lifetime. Any frame virtualization requires established nonescape proof and GC owner review. Verify the optimization for generic user interceptors. Never recognize the reactive package or assume every interceptor is nonescaping.

Accept G7 with zero heap allocations in the untracked getter region, no unused member key, no watcher enqueue or flush for zero watchers, one key for repeated tracked reads and successful escaping controls. Consult before changing rooting or lifetime rules. Timing is an independent G8 result.

### T19 — Activate and certify the ordinary consumer surface

Needs T2–T18 and decisions recorded at G1. Require every individual provider and `probe --surface full --provider-only` to pass first. Compile the same 33 cases against that single full provider with `probe --surface full`. Confirm the remaining failures are absent rather than masked by an earlier provider. Preserve the full implementation paths.

- Promote the `expose` and explicit exports in `pkg/tests/surfaces.py::EXPORTS` into `pkg/src/proxy/.telos` and `pkg/src/transform/.telos`, retaining each of the four overloads for `observable`, `signalize` and `liftPipeline`. Include the read-only alias and factories, existing controls, mapped aliases and transformer types. Confirm all four option forms resolve independently from a consumer of each factory. Preserve module-qualified imports. Keep the carrier and control interceptor private.
- Require `probe --surface current` and `reactive_package check --locked --offline` on the original package. Retire temporary export injection only after proving current/full parity. Keep isolated clients for cross-package behavior. Move ordinary runtime examples into the catalog when doing so preserves the interface under test. Update [STATUS.md](../STATUS.md), guides and examples with verified commands and exact test counts.
- Exercise all runtime/option overloads, disposal on failed registration, stale access, nested and stacked proxies, typed and erased confinement, a labeled pipeline and an attributed field in one diamond. Keep explicit shallow child composition. A failure revealed here is new evidence. Attach it to its producing task or open a bounded follow-up with the minimal fixture before declaring completion.

Accept G8. The [combined consumer](../pkg/tests/contracts/all_modes_test.telos) must observe 10 and 28 only, stop after scope disposal and reject both stale values. The package promotion decision remains separate. Do not edit the workspace manifest during the upstream fixes.

## 19. Verification gates

Reuse the setup in section 3. These commands are for the future upstream checkout. Keep each shell function's working directory at the repository root. An owner regression named below as new must be added before its filter can be used. Capture the test count and exit code of each command.

```sh
export RUSTFLAGS='' RUSTC_WRAPPER='' RUST_MIN_STACK=33554432
semantic_cases() { cargo test -p telos-semantic --test semantic "$1"; }
core_cases() { TELOS_UNIVERSE_ARTIFACT='' cargo test -p telos-core --test core "$1"; }
```

After a Universe or native contract change, run the repository producer sequence in the authorized upstream checkout, following `scripts/verify.sh` and `toolchain.toml`. Review generated changes, rebuild Archon and record fresh hashes before using it. Do not refresh the shared artifact for an unrelated focused Rust test. A source checkout with an older artifact cannot prove the new contract.

```sh
cargo run -p telos-native-surface-gen -- --root . --check
cargo run -p telos-cli --bin telos -- universe ensure --state packages/universe/.telos --output artifacts/universe.telosc
cargo build -p archon --bin archon
"$ARCHON" --version
shasum -a 256 "$ARCHON" artifacts/universe.telosc
```

If the native generator reports drift, inspect the owning declarations and regenerate using the same command without `--check` in the authorized checkout. Repeat the check. Do not hand-edit generated declarations. Use the current toolchain's documented generation route if these references move.

### G1 — Baseline and authority

Run the setup and each assigned ledger row once. Capture the four valid rejections, `probe --surface full --provider-only` and `(cd "$P" && python3 tests/verify_rebuild.py)`. Record the section 5 rulings and the precise diagnostic IDs. A red baseline is evidence of the work to do. Stop the affected task if its observation no longer holds or the authority decision is missing.

### G2 — Read capabilities

```sh
semantic_cases capabilities::dispatch
semantic_cases capabilities::setters
semantic_cases capabilities::index_generics
semantic_cases capabilities::dynamic_boundaries
semantic_cases capabilities::surfaces
core_cases language::typed_interception::capability_attenuate
probe omit_literal readonly_surface readonly
probe --surface readonly --provider-only
probe write_on_read_signal readonly_setter_call readonly_api_test readonly_api_write readonly_subscript_write
probe cross_domain_key dynamic_proxy_target unmatched_proxy_surface
```

Require T2–T4, preserved target rejection, both source and imported viewer checks and no retained mutation channel on the explicit reader. A missing module, inaccessible factory or invalid type alias cannot satisfy a negative.

### G3 — Forwarding and selector transport

```sh
cargo test -p telos-ast --test integration parser::
semantic_cases capabilities::surfaces
core_cases compiler_declaration_dispatch
core_cases language::typed_interception
probe selector_test forward
probe --surface observable --provider-only
probe observable_test observable_selector_collision
reactive_package test --test invariants --filter proxy_test --locked --offline
```

Require T5–T6, exact and generalized selector round trips, inherited/conflicting source rejections and correct routing across labels. The consumer must report a passing test, including after artifact load.

### G4 — Transformed surfaces and typed slots

```sh
semantic_cases capabilities::type_lambdas
semantic_cases capabilities::existential
semantic_cases capabilities::higher_kinded_generics
semantic_cases capabilities::generic_associated_constraints
semantic_cases capabilities::supertraits
semantic_cases capabilities::typed_routes
semantic_cases capabilities::route_oracle_differential
semantic_cases capabilities::rest_contracts
core_cases language::typed_interception::transforming_proxy
probe read_value transformed_surfaces continuation mapped_arguments lowering
probe --surface types --provider-only
probe --surface signalize --provider-only
probe --surface pipeline --provider-only
probe signalize_test pipeline_test ambiguous_pipeline_overload
reactive_package test --test invariants --filter transform_test --locked --offline
```

Require T7–T10 and the original identity map control. Include both the approved positive and the original spelling discriminator after any signed amendment. Force a collection during typed lowering, then exercise the continuation twice. Reject overlap during formation, before target evaluation.

### G5 — Property staging and composition

```sh
semantic_cases integration::static_callable_execution
core_cases compiler_attribute_staging
probe attr_local_test attr_test computed_on_mutable_field
(cd packages/attributes && "$ARCHON" check --offline && "$ARCHON" test --offline)
probe clamped_test
reactive_package test --test invariants --filter interop_test --locked --offline
```

The direct, imported and stacked cases must execute with correct access, layout isolation and normalized values. Require at least one discovered demo test. Recheck the imported provider without access to its source under G7.

### G6 — Independent runtime regressions

```sh
core_cases vm_execution_control
core_cases core_ordered_set
core_cases execution_impl_witness_environment
core_cases execution_repair_regressions
core_cases language::inherent_impl
core_cases execution_artifact_side_tables
probe ensure_test state_dispatch_test hash_witness_test cleanup_slots_test tuple_owner_test
```

All five discriminators must reach their intended result, including the control-flow ruling from G1. Preserve malformed-image rejection. Verify both the returned result and absence of leaked frames or stale callbacks.

### G7 — Cold, warm, source-denied and heap evidence

```sh
semantic_cases incremental::callable_dependencies
semantic_cases incremental::declaration_authority
core_cases language::typed_interception::invocation_membership_survives_source_free_package_loading
core_cases language::typed_interception::reactive_surface_source_denied
core_cases language::typed_interception::untracked_proxy_allocation_counts
core_cases memory_pack_gc
(cd "$P" && python3 tests/verify_rebuild.py)
probe --surface full --provider-only
probe all_modes_test
probe --surface full
```

The two new CT tests named `reactive_surface_source_denied` and `untracked_proxy_allocation_counts` belong in `CT/language/typed_interception.rs`. Extend coverage from the existing membership loading test. Its conditional exit when `proxied` is missing cannot certify handler invocation. In a second process, load only the validated Universe, provider and consumer artifacts with a source resolver that fails and counts every attempt. Require zero source reads, present proxy creation evidence, an actual handler call, a retained/omitted capability pair, forwarding and scoped transformed calls with the expected typed pack, plus the imported attribute result. Corrupt one route, owner, recipe and component in independent fixtures. Reject each before side effects. Record process identities, artifact hashes, selected tests and counts. A normal offline check alone cannot certify source denial.

T17 checks warm/cold affected products, T18 checks allocation and escape controls. Include source-free execution for each relevant portable change even if one of the other branches still blocks the combined surface.

### G8 — Package activation, benchmarks and release boundary

After G7 and T19, use the real exports. During the changeover preserve the existing standalone consumer matrix and runtime catalog.

```sh
reactive_package check --locked --offline
probe --surface current
reactive_package test --test invariants --catalog --locked --offline
reactive_package test --test invariants --seed 20261229 --timeout 0 --locked --offline
reactive_package run --bin reactive --locked --offline
(
for example in m1_verify counter_diamond proxy_cart readonly_confinement transform_pricing_pipeline attr_nominal_profile ecom_checkout_showcase
do
  reactive_package run --example "$example" --locked --offline || exit 1
done
for bench in diamond_1000 wide_fanout early_cutoff proxy_hot_read subscript_map attr_vs_proxy
do
  reactive_package bench --bench "$bench" --locked --offline || exit 1
done
)
```

Require all consumers, at least the 51 current VM entries, all seven examples and six complete benchmarks. Record each exit and the executed list. A failed command stops the loop and leaves the gate open. A later amendment may add cases. Dropping a case to reach a count is forbidden. The original M1 driver must still run 16 checks. The checkout receipts must be [1500, 4250] with no intermediate value.

Only in the separately authorized release lane, after the focused gates, follow the pinned toolchain and strict artifact guidance in `.github/workflows/ci.yml`. Record the workspace baseline and compare affected failures individually.

```sh
cargo fmt --all -- --check
RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --workspace --all-targets
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test --workspace --all-targets
RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy --workspace --all-targets -- -D warnings
```

## 20. Final focused acceptance

| Invariant | Tasks | Gates | Reactive contract |
|---|---|---|---|
| INV-01 | T1–T4, T11 | G1, G2, G5 | I01, I02, I13, I18, I22 |
| INV-02, INV-03 | T3–T6 | G2, G3, G7 | I13–I16, I18, I19 |
| INV-04 | T7–T10 | G4, G7 | I20, I21, I23 |
| INV-05 | T11–T12 | G5, G7 | I10, I22, I23 |
| INV-06 | T13–T16 | G6 | I07, I08, I11, I12, I15, I16, I26 |
| INV-07, INV-08 | T17–T19 | G7, G8 | I17, I24, package boundary |
| Unchanged graph, ownership and policy controls | T19 | G8 | I01–I12, I25–I28 |

## 21. Performance and resource evidence

Record build profile, OS, CPU, load, toolchain digests, time limit, input sizes, exact operation counters, warmup count, per-sample times and median. The [benchmark runner](../pkg/bench/README.md) excludes setup and postcondition checks. Keep its ten warmups and fifty measured samples. Count graph work separately from elapsed time. The 500-node cutoff must skip 499 downstream evaluations and one changed key must affect one of 1,000 observers in a 5,000-key map. Report tracked and untracked reads separately. Preserve the historical timeouts in [STATUS.md](../STATUS.md). A timeout is not a performance result. Do not infer an asymptotic bound or a regression from two isolated debug timings.

## 22–24. Records and takeover

At start, mark the active plan, record the revision, baseline and rulings in [CHECKPOINT.md](CHECKPOINT.md). During execution record only durable proofs, changes in interfaces, consultations, results and unresolved blockers there. At completion update the ledger and write `REACTUP.C1.P1-walkthrough.md` and `REACTUP.C1.P1-handoff.md` alongside this plan. The walkthrough records actual files, decisions, failed approaches, test counts, omissions and evidence. The handoff names safe interfaces, branch and revision, first remaining failure, exact command, next dependent task, risk and owner. No completion records belong to the proposed state.

## 25. Completion truth table

| Evidence | Completion | Verification |
|---|---|---|
| Proposal and baseline only | NOT_STARTED | UNVERIFIED for upstream changes |
| Any required proof, integration or ruling unresolved | IN_PROGRESS once execution begins | BASELINE_BLOCKED where reproduced, otherwise UNVERIFIED |
| Owner tests and G1–G7 pass, ordinary activation pending | IN_PROGRESS | FOCUSED_TESTED for those paths |
| All features and current exports pass focused G8, broad gates pending | IMPLEMENTED | FOCUSED_TESTED |
| Required release and measurement gates complete, no unexplained failures | IMPLEMENTED | RELEASE_COMPLETE |

## 26. Plan self-review

Every case listed by `probe --list` has an owner, a first failure or passing control and a required outcome. T17 is a historical watch case. T18 is a measurement obligation. T2, T8, T11, T13 and T16 explicitly distinguish observable failures from the producer questions still requiring a trace. The unresolved decisions in section 5 are prerequisites to changes in language behavior. Generic admission, artifact validation, static confinement and VM execution remain separate gates.
