# Implementation map

This is the initial source ownership map. Update it as C0/C1 source archaeology discovers additional paths.

## Public surface / builtin authority

| Area | Source |
|---|---|
| TypeForm/TestOf/Narrow declarations | `packages/universe/src/type/type.telos` |
| reflected shapes | `packages/universe/src/type/shape.telos` |
| canonical const-native mapping | `telos-semantic/src/const_native.rs` |
| compiler builtin/core IDs | `telos-semantic/src/core_surface/`, `telos-core/src/universe/core_classes.rs` |

## Semantic representations

| Representation | Source |
|---|---|
| canonical `TypeData` | `telos-semantic/src/types/store.rs` |
| local/rigid `LocalType` | `telos-semantic/src/types/rigid.rs` |
| scoped semantic types | type arena/type-lambda modules |
| semantic relations | `telos-semantic/src/types/relation.rs` |
| TypeForm identity/hash/intersection | `telos-semantic/src/types/type_form_identity.rs` |
| substitution | `telos-semantic/src/types/substitution.rs` |
| environments | `telos-semantic/src/types/environment.rs` |
| projection | `telos-semantic/src/types/projection.rs` |
| variance | `telos-semantic/src/types/variance.rs` |
| inference | `telos-semantic/src/checker/inference.rs` |

## C0 proof/local consumers

Confirmed blockers:

- `telos-semantic/src/artifact/export/proof.rs`
- `telos-semantic/src/artifact/roots.rs`
- `telos-semantic/src/checker/context.rs`
- `telos-semantic/src/conformance_identity.rs`
- `telos-semantic/src/types/proof.rs`

Additional LocalType union sites to classify:

- `telos-semantic/src/checker/gadt_proof.rs`
- `telos-semantic/src/checker/pattern.rs`
- `telos-semantic/src/checker/coverage/domain.rs`
- `telos-semantic/src/artifact/import/proof.rs`
- `telos-semantic/src/types/rigid.rs`

## Static execution

| Concern | Source |
|---|---|
| operational node definitions | `telos-semantic/src/static_definition.rs` |
| checked-body lowering | `telos-semantic/src/artifact/operational.rs` |
| evaluator | `telos-semantic/src/static_eval/machine.rs` |
| const-native cost | `telos-semantic/src/static_eval/const_native_cost.rs` |
| portable operational schema | `telos-compiler-artifact/src/semantic/operational.rs` |
| static integration tests | `telos-semantic/tests/semantic/integration/static_definition_bodies.rs` |

## Semantic artifacts

| Concern | Source |
|---|---|
| TypeV1 | `telos-compiler-artifact/src/semantic/type_store.rs` |
| canonical type artifact codec | `telos-semantic/src/types/artifact.rs` |
| semantic type import | `telos-semantic/src/artifact/type_import.rs` |
| metadata export/import | `telos-semantic/src/metadata/export.rs`, `metadata/import.rs` |
| proof export/import | `telos-semantic/src/artifact/export/proof.rs`, `artifact/import/proof.rs` |
| roots | `telos-semantic/src/artifact/roots.rs` |

## Runtime typing

| Concern | Source |
|---|---|
| base metadata | `telos-type-meta/src/type_node.rs` and validation |
| overlay representation | `telos-core/src/typing/overlay.rs` |
| relation bridge | `telos-core/src/typing/relation.rs` |
| runtime membership and union/intersection construction | `telos-core/src/typing/membership.rs` |
| identity/relocation | `telos-core/src/typing/identity.rs` |
| environment specialization | `telos-core/src/typing/environment.rs` |
| inspection | `telos-core/src/typing/inspect.rs` |

## Reflection

- `telos-core/src/typing/descriptor_plan.rs`
- `telos-core/src/typing/descriptor_materialize.rs`
- `telos-core/src/typing/descriptor_project.rs`
- `telos-core/src/modules/reflection_cache.rs`
- `telos-core/src/primitive/typing.rs`

## Compiler/runtime executable path

- `telos-core/src/compiler/lib/expr.rs`
- `telos-core/src/modules/semantic_lowering.rs`
- `telos-core/src/bytecode.rs`
- `telos-core/src/artifact/instruction.rs`
- `telos-core/src/artifact/validate.rs`
- `telos-core/src/vm/dispatch.rs`
- `telos-compiler-artifact/src/executable/instruction.rs`
- `telos-compiler-artifact/src/executable/image.rs`
- `telos-compiler-artifact/src/executable/prototype.rs`
- `telos-compiler-artifact/src/executable/compatibility.rs`

## TestOf / membership

- `telos-semantic/src/checker/type_test.rs`
- `telos-semantic/src/static_value/testability.rs`
- `telos-semantic/src/static_value/membership.rs`
- `telos-semantic/src/static_eval/machine.rs`
- `telos-core/src/typing/membership.rs`
- compiler/runtime type-test lowering sites
- matching plan for type-pattern integration

## Verification anchors

- `telos-semantic/tests/semantic/integration/static_definition_bodies.rs`
- `telos-core/tests/core/modules/static_callable_artifact.rs`
- `telos-core/src/artifact/validate.rs` tests
- `telos-core/src/artifact/instruction.rs` tests
- `telos-core/src/typing/membership.rs` tests
- `telos-core/src/typing/identity.rs` tests
- semantic artifact round-trip/compatibility tests
