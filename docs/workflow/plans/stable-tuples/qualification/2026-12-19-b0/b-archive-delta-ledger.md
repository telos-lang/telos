# B0 archive dispositions

The plan records 107 paths. A direct diff of `812c542c1` against
`archive/consolidation-20261217-const-data` over `telos-*`, `packages`,
`scripts` and `.github` yields 122, including the reported 42 semantic and
35 core source paths. At `66f908426` the same selection yields 141. The
19 additions comprise 14 package files, four test files and the codec.
All 122 original paths remain in this inventory. Fixture migration is
tracked separately under B7. Dispositions describe the incoming changes
at entry. A port selects individual features and keeps the candidate's
newer contracts.

| Path | Disposition | Reason |
| --- | --- | --- |
| `.github/workflows/ci.yml` | to-port B9 | Four CI lanes and release gate. Check live schema inventory. |
| `packages/telos-parser/verification/normalize-reference.rs` | to-port B3 | Explicit static generic arguments on unqualified calls. |
| `packages/telos-semantic/src/.telos` | rejected | Unrelated package work. Preserve the candidate WIP. |
| `packages/telos-semantic/src/conformance/.telos` | rejected | Unrelated package work. Preserve the candidate WIP. |
| `packages/telos-semantic/src/conformance/proof.telos` | rejected | Unrelated package work. Preserve the candidate WIP. |
| `packages/telos-semantic/src/constraint/.telos` | rejected | Unrelated package work. Preserve the candidate WIP. |
| `packages/telos-semantic/src/constraint/environment.telos` | rejected | Unrelated package work. Preserve the candidate WIP. |
| `packages/telos-semantic/src/session.telos` | rejected | Unrelated package work. Preserve the candidate WIP. |
| `packages/telos-semantic/src/types/.telos` | rejected | Unrelated package work. Preserve the candidate WIP. |
| `packages/telos-semantic/src/types/derive.telos` | rejected | Unrelated package work. Preserve the candidate WIP. |
| `packages/telos-semantic/src/types/proof.telos` | rejected | Unrelated package work. Preserve the candidate WIP. |
| `packages/telos-semantic/src/types/relation.telos` | rejected | Unrelated package work. Preserve the candidate WIP. |
| `packages/telos-semantic/tests/conformance_proof_test.telos` | rejected | Unrelated package work. Preserve the candidate WIP. |
| `packages/telos-semantic/tests/main.telos` | rejected | Unrelated package work. Preserve the candidate WIP. |
| `packages/telos-semantic/tests/relation_test.telos` | rejected | Unrelated package work. Preserve the candidate WIP. |
| `packages/telos-semantic/tests/session_test.telos` | rejected | Unrelated package work. Preserve the candidate WIP. |
| `packages/universe/src/callable/dispatch.telos` | rejected | Defer interception and argument transformation to C. |
| `scripts/migrate_stable_tuple_expectations.py` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `scripts/requirements-release-gate.txt` | to-port B9 | Four CI lanes and release gate. Check live schema inventory. |
| `scripts/test_validate_release_gate.py` | to-port B9 | Four CI lanes and release gate. Check live schema inventory. |
| `scripts/validate_release_gate.py` | to-port B9 | Four CI lanes and release gate. Check live schema inventory. |
| `telos-ast/src/ast.rs` | to-port B3 | Explicit static generic arguments on unqualified calls. |
| `telos-ast/src/lib.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-ast/src/parser.rs` | to-port B3 | Explicit static generic arguments on unqualified calls. |
| `telos-ast/src/structural_hash.rs` | to-port B3 | Explicit static generic arguments on unqualified calls. |
| `telos-ast/tests/parser.rs` | superseded | Preserve candidate prerequisite and regression coverage. |
| `telos-compiler-artifact/src/codec.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-compiler-artifact/src/container.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-compiler-artifact/src/executable/compatibility.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-compiler-artifact/src/executable/image.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-compiler-artifact/src/executable/mod.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-compiler-artifact/src/semantic/world.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-compiler-artifact/tests/executable_image_codec_test.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-compiler-artifact/tests/round_trip_test.rs` | to-port B6 | Hostile admission, round trips and invalidation tests. Preserve V75/V48. |
| `telos-compiler-artifact/tests/stable_tuple_hostile_matrix.rs` | to-port B6 | Hostile admission, round trips and invalidation tests. Preserve V75/V48. |
| `telos-core/Cargo.toml` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-core/src/artifact/capture.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-core/src/artifact/instruction.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-core/src/artifact/validate.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-core/src/artifact/validate/tuple_flow.rs` | integrated | Range, producer and provider checks already present in candidate. Preserve stricter census. |
| `telos-core/src/bytecode.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-core/src/compiler/lib/attribute_value.rs` | superseded | Preserve candidate prerequisite and regression coverage. |
| `telos-core/src/compiler/lib/expr.rs` | to-port B7 | Port observation hooks only. Keep candidate caller frame, provider and local proofs. |
| `telos-core/src/compiler/lib/mod.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-core/src/heap/interception.rs` | rejected | Defer interception and argument transformation to C. |
| `telos-core/src/heap/trace.rs` | rejected | Defer interception and argument transformation to C. |
| `telos-core/src/interpret.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-core/src/method/object.rs` | rejected | Defer interception and argument transformation to C. |
| `telos-core/src/modules/compile.rs` | to-port B7 | Port observation hooks only. Keep candidate caller frame, provider and local proofs. |
| `telos-core/src/modules/materialize.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-core/src/modules/package_executable.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-core/src/modules/semantic_lowering.rs` | to-port B4 | Erased reader contextual typing and checked projection. |
| `telos-core/src/modules/static_constant.rs` | integrated | Range, producer and provider checks already present in candidate. Preserve stricter census. |
| `telos-core/src/primitive/interception.rs` | rejected | Defer interception and argument transformation to C. |
| `telos-core/src/primitive/proxy.rs` | rejected | Defer interception and argument transformation to C. |
| `telos-core/src/primitive/tuple.rs` | to-port B8 | Run the existing view witness under source denial. |
| `telos-core/src/typing/environment.rs` | rejected | Defer interception and argument transformation to C. |
| `telos-core/src/typing/membership.rs` | integrated | Range, producer and provider checks already present in candidate. Preserve stricter census. |
| `telos-core/src/typing/registry.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-core/src/typing/relation.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-core/src/typing/runtime_conformance.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-core/src/universe/core_classes.rs` | rejected | Defer interception and argument transformation to C. |
| `telos-core/src/vm/argument_lowering.rs` | rejected | Defer interception and argument transformation to C. |
| `telos-core/src/vm/bootstrap.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-core/src/vm/control.rs` | rejected | Defer interception and argument transformation to C. |
| `telos-core/src/vm/dispatch.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-core/src/vm/expectation_observer.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-core/src/vm/gc.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-core/src/vm/interception.rs` | rejected | Defer interception and argument transformation to C. |
| `telos-core/src/vm/mod.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-core/src/vm/proxy.rs` | rejected | Defer interception and argument transformation to C. |
| `telos-core/src/vm/send.rs` | to-port B2 | Static Option and union lookup. Also retain B4 normalization and B3 argument plumbing. |
| `telos-core/tests/core/language/inherent_impl.rs` | superseded | Preserve candidate prerequisite and regression coverage. |
| `telos-core/tests/core/language/typed_interception.rs` | rejected | Defer interception and argument transformation to C. |
| `telos-core/tests/core/mod.rs` | superseded | Preserve candidate prerequisite and regression coverage. |
| `telos-core/tests/core/modules/canonical_artifact.rs` | superseded | Preserve candidate prerequisite and regression coverage. |
| `telos-core/tests/core/modules/package_chain.rs` | to-port B3 | Explicit static generic arguments on unqualified calls. |
| `telos-core/tests/core/modules/range_qualification.rs` | integrated | Range, producer and provider checks already present in candidate. Preserve stricter census. |
| `telos-core/tests/core/modules/stable_tuple_qualification.rs` | integrated | Range, producer and provider checks already present in candidate. Preserve stricter census. |
| `telos-core/tests/stable_tuples_corpus.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-doc/src/diagnostic.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-doc/src/directive.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-doc/src/lib.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-doc/src/parser.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-native-meta/src/universe.rs` | rejected | Defer interception and argument transformation to C. |
| `telos-native-surface/src/generated.rs` | rejected | Defer interception and argument transformation to C. |
| `telos-semantic/src/artifact/export.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/artifact/identity.rs` | to-port B6 | Callable ordinal round trips and frozen-prefix parity. |
| `telos-semantic/src/artifact/import.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/artifact/roots.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/attribute_analysis.rs` | to-port B3 | Explicit static generic arguments on unqualified calls. |
| `telos-semantic/src/attribute_publication.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/caller_contract.rs` | integrated | Range, producer and provider checks already present in candidate. Preserve stricter census. |
| `telos-semantic/src/checker/algebraic_realization.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/checker/associated.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/checker/body.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/checker/call.rs` | to-port B2 | Static Option and union lookup. Also retain B4 normalization and B3 argument plumbing. |
| `telos-semantic/src/checker/context.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/checker/enum_behavior.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/checker/expression.rs` | to-port B2 | Static Option and union lookup. Also retain B4 normalization and B3 argument plumbing. |
| `telos-semantic/src/checker/iteration.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/checker/sequence_publication.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/checker/statement.rs` | integrated | Range, producer and provider checks already present in candidate. Preserve stricter census. |
| `telos-semantic/src/checker/static_key_read.rs` | to-port B2 | Static Option and union lookup. Also retain B4 normalization and B3 argument plumbing. |
| `telos-semantic/src/conformance_identity.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/core_surface/identity.rs` | rejected | No B behavior to recover from documentation or unrelated test churn. |
| `telos-semantic/src/core_surface/tuple_calls.rs` | to-port B2 | Static Option and union lookup. Also retain B4 normalization and B3 argument plumbing. |
| `telos-semantic/src/db/fingerprint.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/db/query.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/documentation.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-semantic/src/expectations.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-semantic/src/generic_evidence.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/identity.rs` | to-port B6 | Callable ordinal round trips and frozen-prefix parity. |
| `telos-semantic/src/impls.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/lib.rs` | to-port B7 | TelosDoc syntax, structural expectations and dual-mode instrumentation. |
| `telos-semantic/src/materialization.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/metadata/stable_identity.rs` | to-port B6 | Callable ordinal round trips and frozen-prefix parity. |
| `telos-semantic/src/phase_evidence.rs` | to-port B3 | Explicit static generic arguments on unqualified calls. |
| `telos-semantic/src/routes.rs` | rejected | No B behavior to recover from documentation or unrelated test churn. |
| `telos-semantic/src/stable_identity.rs` | rejected | No B behavior to recover from documentation or unrelated test churn. |
| `telos-semantic/src/static_callable.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/static_eval/machine.rs` | to-port B2 | Static Option and union lookup. Also retain B4 normalization and B3 argument plumbing. |
| `telos-semantic/src/trait_dispatch.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/types/artifact.rs` | to-port B6 | Callable ordinal round trips and frozen-prefix parity. |
| `telos-semantic/src/types/projection.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/types/store.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/types/substitution.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/src/types/type_lambda.rs` | superseded | Retain V75 header evidence, V48 admission and candidate static authority. |
| `telos-semantic/tests/semantic/capabilities/derived_conformance.rs` | superseded | Preserve candidate prerequisite and regression coverage. |
| `telos-semantic/tests/semantic/capabilities/generic_associated_constraints.rs` | superseded | Preserve candidate prerequisite and regression coverage. |
| `telos-semantic/tests/semantic/capabilities/generic_conformance.rs` | superseded | Preserve candidate prerequisite and regression coverage. |
| `telos-semantic/tests/semantic/families/values.rs` | to-port B4 | Erased reader contextual typing and checked projection. |
| `telos-semantic/tests/semantic/foundations/static_constants.rs` | superseded | Preserve candidate prerequisite and regression coverage. |
| `telos-semantic/tests/semantic/foundations/static_values_structural.rs` | superseded | Preserve candidate prerequisite and regression coverage. |
| `telos-semantic/tests/semantic/foundations/tuple_projection.rs` | superseded | Preserve candidate prerequisite and regression coverage. |
| `telos-semantic/tests/semantic/impls/queries.rs` | superseded | Preserve candidate prerequisite and regression coverage. |
| `telos-semantic/tests/semantic/incremental/algebraic_realization.rs` | superseded | Preserve candidate prerequisite and regression coverage. |
| `telos-semantic/tests/semantic/incremental/derived_conformance.rs` | superseded | Preserve candidate prerequisite and regression coverage. |
| `telos-semantic/tests/semantic/incremental/mod.rs` | to-port B6 | Hostile admission, round trips and invalidation tests. Preserve V75/V48. |
| `telos-semantic/tests/semantic/incremental/stable_tuple_invalidation.rs` | to-port B6 | Hostile admission, round trips and invalidation tests. Preserve V75/V48. |
| `telos-semantic/tests/semantic/integration/advisory_analysis.rs` | to-port B3 | Assert exact selected unqualified generic callables. |
