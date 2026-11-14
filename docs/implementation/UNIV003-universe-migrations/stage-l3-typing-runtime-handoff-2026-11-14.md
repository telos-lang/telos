# Stage L3 typing and runtime handoff

Continue from this handoff and the attached audits. The user requested a graceful shutdown of all subagents and a detailed handoff on 14 November 2026. Implementation has stopped. All three subagents returned final reports and are completed.

## Mission and authority

The acceptance objective is a `weave` check with zero errors. The user also authorized architectural corrections and requested implementation of the attached runtime and artifact audit findings. The user granted architectural authority to resolve conflicting or misplaced specification claims.

Work in `/Users/altunhasanli/telos-lang/.worktrees/next`. The initial desktop workspace `/Users/altunhasanli/telos-lang/telos` is a separate `main` checkout.

Preserve the semantic layer's ownership of type formation, dispatch, conformance, and membership evidence. Preserve complete generic evidence and exact type identity through lowering and execution. Run Cargo commands serially. Read the applicable repository instructions and focused test READMEs before continuing.

The latest supplied audits are `/Users/altunhasanli/.codex/attachments/9d17237f-426a-412d-95af-aa87c19680de/Pasted text.txt` and `/Users/altunhasanli/.codex/attachments/0f5a20dd-b288-4250-87ee-7b10a80ab6d2/Pasted text.txt`. The latter audited an earlier snapshot while implementation continued. Several findings have corresponding code changes whose execution remains unverified.

## Exact current state

- Branch `next`.
- HEAD `0f2815933dc3f619a505efe8052cdb757d59f2f8`, titled `feat: add runtime type relations and typed interception`.
- Local `origin/next` resolves to the same revision.
- Earlier implementation commit `2f113c0c5`, titled `feat: preserve runtime attribute and reflection metadata`.
- Starting revision `0e2106ca0`, titled `fix: align universal behavior and generic evidence`.
- The implementation worktree was clean after all agents stopped. This handoff is a new documentation change.
- Shared edits were committed while agents were working. This agent and its subagents issued no commit or push commands.
- Overall completion is PARTIAL. Runtime verification is UNVERIFIED. A production build and one intermediate semantic regression passed, as detailed below.

The zero-error acceptance objective remains unverified. The final check stopped before semantic analysis because the committed Universe artifact has a stale native-catalog fingerprint.

## Immediate blocker and latest error census

The initial check at `0e2106ca0` reproduced all 16 diagnostics from the original handoff.

| Count | Diagnostic family | Sites |
| --- | --- | --- |
| 4 | `match.analysis.blocked`, `ReflectionBoundary` | `dispatch/delegation.telos` and `dispatch/reflective.telos` |
| 3 | `type-test.proof-blocked` | `intercept/rewrite.telos` |
| 5 | `type-test.missing-type-witness` | `intercept/contracts.telos`, `intercept/memoize.telos`, `mirror/conformance.telos`, `testing/doubles.telos` |
| 2 | `type.return.mismatch` after failed narrowing | `intercept/memoize.telos` and `testing/doubles.telos` |
| 1 | `type.generic.constraint_unsatisfied` | `intercept/gate.telos`, `Proxy.of(target, via: Gate(revoker))` |
| 1 | `Attribute` declaration is not a trait | `dispatch/registry.telos` |

Initial evidence is `/tmp/telos-next-blockers-baseline.log`.

The final command was

```sh
./target/debug/archon check --manifest-path packages/weave/Archon.toml --toolchain . --target-dir /tmp/telos-next-blockers-weave
```

It exited 1 with

```text
error[toolchain.selection.failed]
universe artifact ./artifacts/universe.telosc
native catalog fingerprint mismatch
found [187, 60, 78, 5, 95, 249, 239, 176, 36, 55, 90, 32, 139, 194, 120, 37]
expected [11, 215, 97, 153, 196, 114, 151, 232, 220, 137, 86, 95, 14, 110, 48, 82]
```

Evidence is `/tmp/telos-l3-weave-final-check.log`. A fresh canonical Universe artifact must be produced before obtaining a new weave diagnostic census. The original 16 errors have code changes addressing their mechanisms, but their disappearance has not been demonstrated by a completed final check.

## Implemented semantic corrections

### Universal receiver specialization

`/Users/altunhasanli/telos-lang/.worktrees/next/telos-semantic/src/types/specialization.rs` recognizes canonical `TypeData::Any` as the Universe `Any` owner with no owner arguments. Superclass traversal uses the same receiver decomposition. The original receiver remains the `Self` binding.

Both ordinary and ambiguous dispatch consume this shared specialization path. The patch preserves access checks, dependencies, and method-local generics.

Two regressions in `/Users/altunhasanli/telos-lang/.worktrees/next/telos-semantic/tests/semantic/foundations/receiver_specialization.rs` selected and failed before the fix. Their post-fix execution remains pending.

### Complete generic evidence

`/Users/altunhasanli/telos-lang/.worktrees/next/telos-semantic/src/checker/declaration_signature.rs` propagates owner, method, and impl-site evidence-layout failures. Signature formation returns `None` after publishing a diagnostic. Slot overflow produces `AnalysisBudgetExceeded`. A missing trait parameter form produces `AnalysisInternalFailure`.

The capacity regression covers owner, method, and impl environments. Existing successful `Message.of` behavior was inherited from the starting revision. This session did not rerun its generic and concrete probes.

### Gate conformance

The narrow Gate probe reproduced `Unknown(UnderconstrainedTypeVariable)` while proving `Gate |= Interceptor<T::Surface>`. Exact requirement normalization had attempted concrete resolution of method-generic `Arm::Result` without its method-local bounds.

`/Users/altunhasanli/telos-lang/.worktrees/next/telos-semantic/src/impls.rs` now supplies method-local generic evidence during exact requirement specialization. `/Users/altunhasanli/telos-lang/.worktrees/next/telos-semantic/src/types/projection.rs` makes current exact associated bindings available to both exact and generic normalization.

The regression `exact_conformance_retains_generic_requirement_projection_bounds` in `/Users/altunhasanli/telos-lang/.worktrees/next/telos-semantic/tests/semantic/impls/queries.rs` combines `Self::Own` with method-generic `T::Item`. It awaits execution. The actual weave Gate site also awaits the new census.

### Type-test formation and terminal outcomes

`/Users/altunhasanli/telos-lang/.worktrees/next/telos-semantic/src/checker/type_test.rs` normalizes targets through the existing generic projection normalizer before classification. Static subtype queries use the checking context's relation control. Ordinary blocked relations can form runtime evidence. Cancellation, budget exhaustion, and internal failure retain their terminal analysis status.

`TypeTestRuntimeEvidence::Reified { target, viewer }` carries a semantic target template and lexical viewer. Its semantic export, import, validation, and fingerprint representations were added in the existing owners. Successful generic tests participate in ordinary branch narrowing.

Temporary `TELOS_DBG_LET`, `TELOS_DBG_SEND`, `TELOS_DBG_INFER`, and `TELOS_DBG_LANE` blocks were removed.

## Attribute migration

`Attribute` is now the source marker trait in `/Users/altunhasanli/telos-lang/.worktrees/next/packages/universe/src/attribute.telos`.

Literal module metadata moved to `/Users/altunhasanli/telos-lang/.worktrees/next/packages/universe/src/reflect/metadata_attribute.telos` as `MetadataAttribute`. `ModuleMetadata` uses that record. The native Attribute class key and bootstrap slot were retired. Heterogeneous raw retained attributes use `List<Any>`.

The semantic layer checks each runtime attribute's ordinary constructor application and canonical marker conformance. Checked constructor analyses are retained in `SemanticSnapshot::attribute_analyses` and exposed through `executable_analyses()`. Compiler expansion consumes the certified site ranges. The former superclass-name recognition was removed.

Primary owners are `attribute_analysis.rs`, `db/query.rs`, `snapshot.rs`, `phase_evidence.rs`, compiler `attributes.rs` and `class_decl.rs`, and module `reflection_cache.rs` under the same absolute checkout root. Runtime metadata collection in `modules/compile.rs` and projection in `modules/semantic_lowering.rs` include executable attribute analyses.

The native-surface generator succeeded with 464 records after its initial `List<Dynamic>` representation was corrected to supported `List<Any>`. Positive class/data attribute tests and the negative missing-marker test were added. Their runtime execution remains pending.

## Runtime and artifact work

### Strict frame recipes and interception projections

`/Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/typing/environment.rs` adds `instantiate_ground_type_recipe(recipe, env, context, registry) -> Option<RuntimeTypeRef>`.

Ground mode checks both Closed and Template recipes. It rejects missing or recursively nonground bindings, erased arguments, unresolved projections, unbound `Self`, and `Dynamic`. Ordinary `instantiate_type_recipe` retains its legacy erasure behavior. Ground mode also checks type references embedded in metadata static values.

`/Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/vm/interception.rs` constructs the selected arm's complete structural Pack from the selector labels and exact lane types. The call key uses `RuntimeCallKeyPack::Caller(pack)`, allowing `Call::Arguments` and `Call::Result` reduction through existing projection machinery. Legacy `Lanes` remains represented and cannot supply an Arguments projection.

Three environment regressions and one actual Invocation-frame membership test were added. The final strict-static-value helper and the integration fixture require compilation and execution.

### Shared relation adapter and fail-closed surface lookup

`/Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/typing/relation.rs` projects supported ground runtime metadata/overlay forms into a query-local semantic `TypeStore`, then invokes canonical `check_subtype_bounded`. It imports declared variance and nominal superclass links.

`/Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/typing/membership.rs` owns reflected and compiled reified value membership. Reflection re-exports the shared functions. Reified evaluation uses strict recipes. The metadata-missing surface-entry fallback now returns false.

This adapter is incomplete. Unsupported forms still yield `None`, and reified membership can still raise an unavailable-evidence runtime error. See the remaining-work section before claiming membership parity.

### Exact constructor specialization

`/Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/heap/mod.rs` has generational object-to-runtime-type attachments with GC tracing and sweep cleanup.

`/Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/typing/reify.rs` reads retained attachments and adds class-construction and native-result retention. `vm/send.rs` preserves generic environments across legacy native activation. The `NewInstance` path in `vm/dispatch.rs` retains a generic class application.

Constructor tests cover `List<Int>` versus `List<String>`, `Box<Int>` versus `Box<String>`, and identity after GC. A heap-generation/GC-root test was added. All await execution. Collection literals, closures, and general callable values still lack the proposed exact-type transport.

### Executable persistence

Executable schema 8 pairs with portable bytecode ABI 6. `TypeTestReified` uses portable opcode 141 and runtime ordinal 140. `Bytecode::VARIANTS` is 141.

`PortableReifiedTypeTestV1` carries the target recipe and stable lexical viewer. Schema selection in `/Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/artifact/capture.rs` now selects `current_v8` when required. Semantic-pool projection, canonical remapping, source-free materialization, reference bounds, viewer existence, lexical-viewer consistency, and stack effects were updated.

Schemas 1–2 retain their pre-existential wire shape. Schemas 3–7 retain their pre-reified semantic-pool shape through `PortableSemanticPoolPreReifiedV1`.

Closed runtime Pack representation preserves positional order and sorted labels, projects to metadata `TypeNode::Pack`, and round-trips separately from Tuple. The public TypeDescriptor materializer explicitly reports Pack as unsupported because the descriptor data has no Pack case.

The observed `Module<float>` capture failure is addressed by omitting a closure's reconstructible synthetic module behavior holder from portable lexical-class and super-anchor fields. Module installation restores that context. Ordinary nominal references remain serialized.

## Validation acquired

| Operation | Completed result | Evidence and scope |
| --- | --- | --- |
| Initial weave check | Failed with 16 semantic diagnostics | `/tmp/telos-next-blockers-baseline.log` |
| Any specialization RED | Two tests selected and failed at missing Behavior result knowledge | Subagent report, before the fix |
| Native surface generation | Passed, 464 records | Subagent completed command after correcting native return metadata |
| Generic type-test semantic regression | Passed, 1 test selected, 2614 filtered | `/tmp/telos-l3-generic-semantic.log` |
| Production CLI/compiler build | Passed | `/tmp/telos-l3-build3.log`, 33.03 seconds |
| Final weave check | Failed before semantic analysis | Stale native catalog in Universe artifact, `/tmp/telos-l3-weave-final-check.log` |
| Final implementation diff whitespace check | Passed | `git diff --check` after agent shutdown |

The successful semantic test and production build were acquired during implementation. Final agent edits and all newly added tests were not rebuilt together at final HEAD. Treat those successes as scoped intermediate evidence.

The production build command was

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' cargo build -j 2 -p archon -p telos-cli
```

The successful semantic command was

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-semantic --test semantic generic_type_tests_publish_frame_evidence_and_narrow_results -- --nocapture
```

Transient development failures were resolved in source. Native generation initially rejected `Dynamic` in its compact return schema. An Any test attempt then failed to compile stale generated references to the retired Attribute key. An intermediate production build encountered an incorrect `SelectorSlot::Labeled` spelling and the Pack enum before its concurrent implementation completed. The later production build passed.

Fresh Universe publication, repeated independent fresh builds, complete semantic/core suites, and source-free runtime parity were not run. No historical integration failure count was reclassified as a result of this work.

## Remaining implementation and review obligations

1. Refresh the canonical Universe artifact, then rerun the exact weave check. Determine the current source diagnostic count from that completed result.
2. Rebuild final HEAD with all added tests. None of the new runtime tests has a PASS in this session.
3. Prove source-free generic membership. The new package test checks schema 8, ABI 6, retained targets, deleted provider sources, and `true`/`false` execution. It remains unrun.
4. Prove actual interception Arguments/Result membership, including labeled packs. The new fixture uses a manually constructed caller contract and needs runtime confirmation.
5. Complete the accepted-target/runtime-grounding contract. The checker admits generic parameters, `Self`, and general projections. Strict execution still rejects unbound Self and unsupported non-call projections. Accepted expressions can therefore discover unavailable witnesses during execution.
6. Review the runtime relation adapter before expanding its authority. It imports nominal superclass links but lacks generic supertype templates. It omits several static-argument, exact-case, open-product, surface, existential, and projection forms. Tuple/Pack element conversion does not preserve optional-element presence. Add discriminating semantic/runtime parity tests and implement or explicitly restrict unsupported forms.
7. Use the stored lexical viewer for reified structural membership. The current reified evaluator carries the viewer but does not pass it into the reflected-value membership call. The existing surface-specific subtype implementation remains separate.
8. Validate exact type retention at genuine allocation boundaries. Native-result retention currently considers any untagged object with an applied declared return and matching origin. Review methods returning pre-existing values, widened declared return types, aliases, and missing MethodSemanticIndex records before treating this as exact construction authority. Attachments are consulted before ADT specialization in `runtime_type_of_value`, so preservation of established identity needs focused proof.
9. Complete literal/closure/callable specialization. `RetainExactType` was proposed but no instruction, semantic pool, codec, or attachment transport was implemented. Ordinary generic class retention currently binds proper type terms and needs review for static or row parameters.
10. Verify artifact lifetime of retained heap specialization attachments. The new attachment table has GC handling. Its persistence through executable capture/materialization was not demonstrated.
11. Add a missing-metadata surface regression. The success fallback was removed, but there is no new dedicated runtime regression proving that path rejects an unproven signature.
12. Decide and implement the exact Pack descriptor representation before claiming total TypeDescriptor reflection for packs.
13. Repeat two genuinely fresh Universe builds in separate processes and compare diagnostics and artifact digests. The previous publication anomaly remains unexplained.
14. After focused gates pass, run the required semantic suite and broader core/language gates. Preserve baseline classifications and record completed results.

The optional pool-relocation and Pack-identity unit-test additions attempted by the artifact agent failed atomically and are absent. Codec, instruction-mirror, and package source-free tests were added successfully.

## Narrow restart and queued commands

Start with this handoff, the latest audit, current `git status --short`, and the owning files for the first failed discriminator. Existing `UNIV003-universe-migrations/PROGRAM.md` and `STATUS.md` are empty stubs. This handoff records this session's state.

Run the following serially from the next worktree. Regenerate native surfaces only if current native inputs differ from the generated output.

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' cargo build -j 2 -p archon -p telos-cli
./target/debug/telos universe build --state packages/universe/.telos --output artifacts/universe.telosc --fresh
./target/debug/archon check --manifest-path packages/weave/Archon.toml --toolchain . --target-dir /tmp/telos-next-blockers-weave
```

Use these focused tests to establish the individual contracts. Each filter must select actual tests.

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-semantic --test semantic canonical_any -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-semantic --lib signature_evidence_capacity_failure_rejects_owner_method_and_impl_environments -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-semantic --test semantic exact_conformance_retains_generic_requirement_projection_bounds -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-semantic --test semantic generic_type_tests_publish_frame_evidence_and_narrow_results -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-compiler-artifact --test executable_image_codec_test reified -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-compiler-artifact --test executable_image_codec_test legacy_semantic_pool_wire_shapes -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-core --lib reified_type_test_instruction_round_trips -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-core --lib typing::environment::tests::ground_ -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-core --test core runtime_attributes -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-core --test core module_metadata_materializes_typed_attributes_and_literals -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-core --test core reified_membership_distinguishes_native_and_class_specializations -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-core --lib exact_type_attachments_follow_object_generations_and_trace_type_classes -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-core --test core invocation_frame_grounds_arm_arguments_and_result_for_membership -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-core --test core generic_reified_type_tests_survive_source_free_package_loading -- --nocapture
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -j 2 -p telos-core --test core canonical_universe_executable_capture_structurally_round_trips -- --nocapture
```

The capture test lives in `/Users/altunhasanli/telos-lang/.worktrees/next/telos-core/tests/core/modules/executable_serialization.rs`. The source-free package test lives in `tests/core/modules/package_chain.rs` under that core crate. The Invocation integration test lives in `tests/core/language/typed_interception.rs`.

Treat universal specialization, complete signature evidence, the Attribute marker/metadata split, and reconstructible module-holder omission as implemented decisions. Verify their regressions before changing them. Resume the unfinished runtime mechanisms from the focused obligations above.
