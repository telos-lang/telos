//! Complete structurally decoded executable image. Decoding does not authorize
//! execution; the core validator owns that later boundary.

use std::collections::BTreeSet;

use super::compatibility::{ExecutableCompatibilityV1, PortableNativeAnchorV1, PrimordialRoleV1, native_executable_abi_digest};
use super::constant::ConstantRecipeV1;
use super::instruction::{PortableInstructionV1, PortableRuntimeTypeOperationV1};
use super::module::{PortableBootstrapPlanV1, PortableClassRecipeV1, PortableClassRecipeV2, PortableDetachedMethodV1, PortableModuleV1, PortableSourceMapV1};
use super::prototype::{ExecutablePrototypeLimitsV1, PortablePrototypeV1, PrototypeOwnerV1};
use super::semantic::*;
use super::{
    EMITTER_ABI_V1, EXECUTABLE_SCHEMA_V1, EXECUTABLE_SCHEMA_V2, EXECUTABLE_SCHEMA_V3, EXECUTABLE_SCHEMA_V4, EXECUTABLE_SCHEMA_V5, EXECUTABLE_SCHEMA_V6,
    EXECUTABLE_SCHEMA_V7, EXECUTABLE_SCHEMA_V8, EXECUTABLE_SCHEMA_V9, EXECUTABLE_SCHEMA_V10, EXECUTABLE_SCHEMA_V11, EXECUTABLE_SCHEMA_V12,
    EXECUTABLE_SCHEMA_V13, EXECUTABLE_SCHEMA_V14, NATIVE_RUNTIME_ABI_V1, PORTABLE_BYTECODE_ABI_V2, PORTABLE_BYTECODE_ABI_V3, PORTABLE_BYTECODE_ABI_V4,
    PORTABLE_BYTECODE_ABI_V5, PORTABLE_BYTECODE_ABI_V6, PORTABLE_BYTECODE_ABI_V7, VM_OPERAND_FRAME_ABI_V1,
};
use crate::module_world::{Decode, Wire};
use crate::{ArtifactError, BinaryReader, BinaryWriter, CodecError, ValidationLimits};
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableImplRef, StableProjectRef};

fn is_canonical_message_constructor(constructor: &StableDeclarationRef) -> bool {
    let StableProjectRef::Builtin { namespace, version } = &constructor.module.project else {
        return false;
    };
    telos_common::identity::BUILTIN_UNIVERSE.matches_identity(namespace, version)
        && constructor.module.path.iter().map(AsRef::as_ref).eq(["message"])
        && constructor.path.iter().map(AsRef::as_ref).eq(["Message"])
}

/// `universe.message::Message` stores `selector`, `typeArguments`, and
/// `arguments`, in that order. A send-site caller contract must construct it
/// through the identity argument-to-component and component-to-logical mapping.
fn has_canonical_message_construction_shape(construction: &PortableDataConstructionV1) -> bool {
    const MESSAGE_COMPONENTS: [u32; 3] = [0, 1, 2];
    construction.argument_to_component.as_slice() == MESSAGE_COMPONENTS.as_slice()
        && construction.component_to_logical.as_slice() == MESSAGE_COMPONENTS.as_slice()
        && construction.layout.components.len() == MESSAGE_COMPONENTS.len()
        && construction
            .layout
            .components
            .iter()
            .zip(MESSAGE_COMPONENTS)
            .all(|(component, logical_index)| component.logical_index == logical_index)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExecutableImageLimitsV1 {
    pub max_modules: usize,
    pub max_prototypes: usize,
    pub max_total_instructions: usize,
    pub max_constants: usize,
    pub max_semantic_pools: usize,
    pub max_total_semantic_rows: usize,
    pub max_total_case_trait_sites: usize,
    pub max_total_case_provenance_anchors: usize,
    pub max_classes: usize,
    pub max_native_anchors: usize,
    pub max_primordial_roles: usize,
    pub max_source_maps: usize,
    pub max_detached_methods: usize,
    pub max_total_items: usize,
    pub prototypes: ExecutablePrototypeLimitsV1,
}

impl Default for ExecutableImageLimitsV1 {
    fn default() -> Self {
        Self {
            max_modules: 10_000,
            max_prototypes: 1_000_000,
            max_total_instructions: 16_000_000,
            max_constants: 8_000_000,
            max_semantic_pools: 1_000_000,
            max_total_semantic_rows: 16_000_000,
            max_total_case_trait_sites: 16_000_000,
            max_total_case_provenance_anchors: 16_000_000,
            max_classes: 1_000_000,
            max_native_anchors: 100_000,
            max_primordial_roles: 10_000,
            max_source_maps: 1_000_000,
            max_detached_methods: 1_000_000,
            max_total_items: 32_000_000,
            prototypes: ExecutablePrototypeLimitsV1::default(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableImageV1 {
    pub compatibility: ExecutableCompatibilityV1,
    pub modules: Vec<PortableModuleV1>,
    pub prototypes: Vec<PortablePrototypeV1>,
    pub constants: Vec<ConstantRecipeV1>,
    pub semantic_pools: Vec<PortableSemanticPoolV1>,
    pub classes: Vec<PortableClassRecipeV2>,
    pub native_anchors: Vec<PortableNativeAnchorV1>,
    pub primordial_roles: Vec<PrimordialRoleV1>,
    pub source_maps: Vec<PortableSourceMapV1>,
    pub detached_methods: Vec<PortableDetachedMethodV1>,
    pub bootstrap: PortableBootstrapPlanV1,
}

impl ExecutableImageV1 {
    pub fn requires_executable_schema_v21(&self) -> bool {
        self.semantic_pools.iter().any(|pool| !pool.family_restriction_specs.is_empty())
            || self.prototypes.iter().any(|prototype| !prototype.family_restriction_sites.is_empty())
    }

    pub fn requires_executable_schema_v20(&self) -> bool {
        self.prototypes
            .iter()
            .flat_map(|prototype| &prototype.code)
            .any(|op| matches!(op, PortableInstructionV1::MakeUnboundFamily { .. }))
    }

    /// Reports whether caller surfaces, specialized super sends, or inherited
    /// route aliases require schema 14.
    pub fn requires_executable_schema_v14(&self) -> bool {
        self.prototypes.iter().any(|prototype| {
            prototype.send_sites.iter().any(|site| site.caller_surface.is_some())
                || prototype
                    .resolved_call_environments
                    .iter()
                    .any(|site| matches!(prototype.code.get(site.instruction as usize), Some(PortableInstructionV1::SuperSend { .. })))
        }) || self.constants.iter().any(|constant| {
            matches!(
                constant,
                ConstantRecipeV1::Method { recipe }
                    if matches!(recipe.body, super::constant::MethodBodyV1::InheritedAlias { .. })
            )
        })
    }

    pub fn requires_executable_schema_v19(&self) -> bool {
        self.semantic_pools
            .iter()
            .any(|pool| !pool.assumed_family_members.is_empty() || !pool.existential_family_members.is_empty())
            || self
                .prototypes
                .iter()
                .flat_map(|p| &p.code)
                .any(|op| matches!(op, PortableInstructionV1::MakeExistentialFamily { .. }))
    }

    pub fn requires_executable_schema_v18(&self) -> bool {
        self.prototypes
            .iter()
            .flat_map(|p| &p.code)
            .any(|op| matches!(op, PortableInstructionV1::MakeAssumedFamily { .. }))
    }

    pub fn requires_executable_schema_v17(&self) -> bool {
        self.semantic_pools.iter().any(|pool| !pool.trait_family_members.is_empty())
    }

    pub fn requires_executable_schema_v16(&self) -> bool {
        self.semantic_pools.iter().any(|pool| !pool.acquired_families.is_empty())
            || self
                .prototypes
                .iter()
                .flat_map(|p| &p.code)
                .any(|op| matches!(op, PortableInstructionV1::MakeAcquiredFamily { .. }))
    }

    pub fn requires_executable_schema_v15(&self) -> bool {
        self.prototypes.iter().any(|prototype| {
            prototype
                .send_sites
                .iter()
                .any(|site| site.proven_arguments.is_some() || site.proven_result.is_some())
        })
    }

    /// Reports whether variant-construction specialization rows or generic
    /// trait-requirement call environments require schema 13.
    pub fn requires_executable_schema_v13(&self) -> bool {
        self.semantic_pools
            .iter()
            .any(|pool| !pool.variant_constructions.is_empty() || pool.trait_requirement_invocations.iter().any(|row| row.call_environment.is_some()))
            || self.prototypes.iter().any(|prototype| !prototype.variant_constructions.is_empty())
    }

    /// Reports whether structural-surface type tests or resolved
    /// associated-call environment rows require schema 12.
    pub fn requires_executable_schema_v12(&self) -> bool {
        self.semantic_pools.iter().any(|pool| !pool.type_test_surfaces.is_empty())
            || self.prototypes.iter().any(|prototype| !prototype.resolved_call_environments.is_empty())
    }

    /// Reports whether any proxy-creation evidence requires schema 11.
    pub fn requires_executable_schema_v11(&self) -> bool {
        self.semantic_pools.iter().any(|pool| !pool.proxy_creation_specs.is_empty())
            || self.prototypes.iter().any(|prototype| !prototype.proxy_creation_sites.is_empty())
    }

    /// Reports whether any proven send-site row requires schema 10.
    pub fn requires_executable_schema_v10(&self) -> bool {
        self.prototypes.iter().any(PortablePrototypeV1::has_proven_send_sites)
    }

    /// Reports whether serialized console-intrinsic specifications or opcodes require schema 49.
    pub fn requires_executable_schema_v49(&self) -> bool {
        self.semantic_pools.iter().any(|pool| !pool.console_intrinsics.is_empty())
            || self.prototypes.iter().flat_map(|p| &p.code).any(|op| {
                matches!(
                    op,
                    PortableInstructionV1::InvokeIntrinsic { .. } | PortableInstructionV1::InvokeIntrinsicPack { .. }
                )
            })
    }

    /// Visit deferred requirements wherever a generic recipe can be nested.
    /// Schema selection and package admission must see the same set of slots.
    pub fn try_for_each_packed_requirement<E>(
        &self,
        mut visit: impl FnMut(usize, usize, &PortableExistentialRequirementInvocationV1) -> Result<(), E>,
    ) -> Result<(), E> {
        fn walk<E>(slot: &PortableConformanceSlotV1, visit: &mut impl FnMut(&PortableExistentialRequirementInvocationV1) -> Result<(), E>) -> Result<(), E> {
            match slot {
                PortableConformanceSlotV1::Packed { invocation } => visit(invocation),
                PortableConformanceSlotV1::Forwarded { .. } => Ok(()),
                PortableConformanceSlotV1::Selection { nested, .. } | PortableConformanceSlotV1::DerivedConditional { nested, .. } => {
                    nested.iter().try_for_each(|entry| walk(&entry.recipe, visit))
                }
            }
        }
        for (index, pool) in self.semantic_pools.iter().enumerate() {
            for (row, environment) in pool.call_environments.iter().enumerate() {
                for slot in &environment.conformance_slots {
                    walk(slot, &mut |invocation| visit(index, row, invocation))?;
                }
            }
            for (row, pack) in pool.existential_packs.iter().enumerate() {
                for slot in pack.alternatives.iter().flat_map(|alt| &alt.evidence.views).flat_map(|view| &view.slots) {
                    walk(&slot.recipe, &mut |invocation| visit(index, row, invocation))?;
                }
            }
        }
        Ok(())
    }

    /// Schema 53 adds call-site selectors and checked send-site contracts on trait invocations.
    pub fn requires_executable_schema_v53(&self) -> bool {
        self.semantic_pools.iter().any(|pool| !pool.trait_call_selectors.is_empty())
            || self.prototypes.iter().any(|prototype| {
                prototype.send_sites.iter().any(|site| {
                    matches!(
                        prototype.code.get(site.instruction as usize),
                        Some(
                            PortableInstructionV1::InvokeTraitSelected { .. }
                                | PortableInstructionV1::InvokeTraitRequirement { .. }
                                | PortableInstructionV1::InvokeExistentialRequirement { .. }
                        )
                    )
                })
            })
    }

    /// Schema 52 adds packed requirements and exposed final proxy routes.
    pub fn requires_executable_schema_v52(&self) -> bool {
        self.semantic_pools.iter().any(|pool| {
            pool.proxy_creation_specs
                .iter()
                .any(|spec| matches!(spec.delivery, PortableProxyDeliveryV1::FinalRoute { .. }))
        }) || self.try_for_each_packed_requirement(|_, _, _| Err(())).is_err()
    }

    /// Reports whether runtime-checked existential packs require schema 51.
    pub fn requires_executable_schema_v51(&self) -> bool {
        self.semantic_pools.iter().any(|pool| !pool.checked_existential_packs.is_empty())
            || self
                .prototypes
                .iter()
                .flat_map(|prototype| &prototype.code)
                .any(|instruction| matches!(instruction, PortableInstructionV1::PackExistentialChecked { .. }))
    }

    /// Reports whether pattern matching completion opcodes (`171..=184`) or wildcard selector patterns require schema 50.
    pub fn requires_executable_schema_v50(&self) -> bool {
        use super::constant::{ConstantRecipeV1, SelectorBaseV1, SelectorKindPatternV1};
        use super::semantic::PortableSurfaceRestDomainV1;

        let has_v50_opcode = self.prototypes.iter().flat_map(|p| &p.code).any(|op| {
            matches!(
                op,
                PortableInstructionV1::MatchIntRange { .. }
                    | PortableInstructionV1::MatchCharRange { .. }
                    | PortableInstructionV1::MatchSelectorPattern { .. }
                    | PortableInstructionV1::MatchTupleShape { .. }
                    | PortableInstructionV1::CheckTupleLabelAt { .. }
                    | PortableInstructionV1::SliceTupleRest { .. }
                    | PortableInstructionV1::MatchRecordShape { .. }
                    | PortableInstructionV1::TryGetRecordField { .. }
                    | PortableInstructionV1::SliceRecordRest { .. }
                    | PortableInstructionV1::MatchSequenceShape { .. }
                    | PortableInstructionV1::GetSequenceElement { .. }
                    | PortableInstructionV1::SliceSequenceRest { .. }
                    | PortableInstructionV1::MatchMapShape { .. }
                    | PortableInstructionV1::TryGetMapStaticKey { .. }
            )
        });
        let has_wildcard_selector_const = self.constants.iter().any(|c| {
            matches!(
                c,
                ConstantRecipeV1::SelectorPattern { pattern }
                    if matches!(pattern.base, SelectorBaseV1::Any)
                        || matches!(pattern.kind, SelectorKindPatternV1::Any)
            )
        });
        let has_wildcard_rest_domain = self
            .semantic_pools
            .iter()
            .flat_map(|pool| &pool.type_test_surfaces)
            .flat_map(|spec| &spec.surfaces)
            .any(|row| {
                row.rest_entries.iter().any(|entry| {
                    matches!(
                        &entry.domain,
                        PortableSurfaceRestDomainV1::LegacyPattern(pattern)
                            if matches!(pattern.base, SelectorBaseV1::Any)
                                || matches!(pattern.kind, SelectorKindPatternV1::Any)
                    )
                })
            });
        has_v50_opcode || has_wildcard_selector_const || has_wildcard_rest_domain
    }

    /// Reports whether exact value-type retention targets or instructions require schema 9.
    pub fn requires_executable_schema_v9(&self) -> bool {
        self.semantic_pools.iter().any(|pool| !pool.exact_value_types.is_empty())
            || self
                .prototypes
                .iter()
                .flat_map(|prototype| &prototype.code)
                .any(|instruction| matches!(instruction, PortableInstructionV1::RetainRuntimeType { .. }))
    }

    /// Reports whether authenticated case-local trait dispatch requires schema 30.
    pub fn requires_executable_schema_v30(&self) -> bool {
        self.prototypes
            .iter()
            .flat_map(|prototype| &prototype.code)
            .any(|instruction| matches!(instruction, PortableInstructionV1::InvokeCaseTraitRequirement { .. }))
            || self.semantic_pools.iter().any(|pool| {
                pool.type_recipes.iter().any(|recipe| match recipe {
                    PortableTypeRecipeV1::TypePack { .. } | PortableTypeRecipeV1::LabeledTypePack { .. } | PortableTypeRecipeV1::CompleteTypePack { .. } => {
                        true
                    }
                    PortableTypeRecipeV1::AppliedStatic { arguments, .. } => arguments.iter().any(|argument| {
                        matches!(
                            argument,
                            PortableStaticTypeArgumentV1::ValueParameter { .. } | PortableStaticTypeArgumentV1::Value { .. }
                        )
                    }),
                    _ => false,
                })
            })
    }

    /// Reports whether any case-trait opcode or its proof metadata requires
    /// executable schema 31.
    pub fn requires_executable_schema_v31(&self) -> bool {
        self.prototypes.iter().any(|prototype| {
            !prototype.case_trait_sites.is_empty()
                || !prototype.case_provenance_anchors.is_empty()
                || prototype
                    .code
                    .iter()
                    .any(|instruction| matches!(instruction, PortableInstructionV1::InvokeCaseTraitRequirement { .. }))
        })
    }

    /// Foreign ownership is an admission-profile extension, not a new opcode.
    /// Invalid coordinates remain the structural validator's responsibility.
    pub fn requires_executable_schema_v48(&self) -> bool {
        self.prototypes.iter().any(|prototype| {
            let Some(source) = self.source_maps.get(prototype.source.0 as usize) else {
                return false;
            };
            let Some(pool) = self.semantic_pools.get(prototype.semantics.0 as usize) else {
                return false;
            };
            prototype.resolved_call_environments.iter().any(|site| {
                matches!(prototype.code.get(site.instruction as usize), Some(PortableInstructionV1::InvokePack { .. }))
                    && pool.call_environments.get(site.environment as usize).is_some_and(|environment| {
                        matches!(&environment.callable.owner, StableCallableOwnerRef::Declaration(owner)
                            if owner.is_module_behavior() && owner.module != source.module)
                    })
            })
        })
    }

    pub fn requires_executable_schema_v47(&self) -> bool {
        self.prototypes.iter().any(|prototype| prototype.has_checked_pack_call_environments())
    }

    pub fn requires_executable_schema_v46(&self) -> bool {
        self.prototypes
            .iter()
            .any(|prototype| prototype.send_sites.iter().any(|site| site.actual_scalar_arguments.is_some()))
    }

    pub fn requires_executable_schema_v44(&self) -> bool {
        use super::prototype::PortableTupleOperationV1;
        self.prototypes.iter().any(|prototype| {
            prototype.send_sites.iter().any(|site| {
                site.tuple_at
                    .as_ref()
                    .is_some_and(|tuple| tuple.operation == PortableTupleOperationV1::RangeSlice || tuple.key_range.is_some())
            })
        })
    }

    pub fn requires_executable_schema_v43(&self) -> bool {
        use super::prototype::PortableTupleOperationV1;
        self.prototypes.iter().any(|prototype| {
            prototype.send_sites.iter().any(|site| {
                site.tuple_at
                    .as_ref()
                    .is_some_and(|tuple| tuple.operation != PortableTupleOperationV1::SafeIntegerLookup || tuple.key_symbol.is_some())
            })
        })
    }

    pub fn requires_executable_schema_v42(&self) -> bool {
        self.prototypes.iter().any(|p| {
            let nested = !matches!(p.owner, PrototypeOwnerV1::Callable { .. });
            p.send_sites
                .iter()
                .any(|s| s.tuple_at.as_ref().is_some_and(|at| nested || at.receiver_slot == u32::MAX))
                || nested && p.code.iter().any(|op| matches!(op, PortableInstructionV1::GetTupleSlot { .. }))
        })
    }

    pub fn requires_executable_schema_v41(&self) -> bool {
        self.prototypes.iter().any(|prototype| {
            prototype
                .code
                .iter()
                .any(|op| matches!(op, super::instruction::PortableInstructionV1::GetTupleSlot { .. }))
        })
    }

    pub fn requires_executable_schema_v40(&self) -> bool {
        self.prototypes
            .iter()
            .any(|prototype| prototype.send_sites.iter().any(|site| site.tuple_at.is_some()))
    }

    /// Open Tuple recipe rows require schema 39 (portable bytecode ABI remains 19).
    pub fn requires_executable_schema_v39(&self) -> bool {
        self.semantic_pools
            .iter()
            .any(|pool| pool.type_recipes.iter().any(|recipe| matches!(recipe, PortableTypeRecipeV1::OpenTuple { .. })))
    }

    /// Runtime-intrinsic wrapper certificates and `CertifiedWrapper` authority
    /// require schema 38 (portable bytecode ABI remains 19).
    pub fn requires_executable_schema_v38(&self) -> bool {
        self.semantic_pools.iter().any(|pool| {
            !pool.runtime_intrinsic_wrapper_certificates.is_empty()
                || pool.runtime_intrinsics.iter().any(|site| {
                    matches!(
                        site.authority,
                        crate::executable::semantic::PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper { .. }
                    )
                })
        })
    }

    /// Runtime-intrinsic semantic pool rows and instructions require schema 37
    /// and portable bytecode ABI 19.
    pub fn requires_executable_schema_v37(&self) -> bool {
        self.semantic_pools.iter().any(|pool| !pool.runtime_intrinsics.is_empty()) || self.requires_portable_bytecode_abi_v19()
    }

    /// Reports whether any prototype emits runtime-intrinsic bytecodes requiring
    /// portable bytecode ABI 19.
    pub fn requires_portable_bytecode_abi_v19(&self) -> bool {
        self.prototypes.iter().any(|prototype| {
            prototype.code.iter().any(|instruction| {
                matches!(
                    instruction,
                    PortableInstructionV1::TryRuntimeIntrinsic { .. } | PortableInstructionV1::RuntimeIntrinsic { .. }
                )
            })
        })
    }

    /// Exact callable recipe roles need schema 34; the instruction ABI is unchanged.
    pub fn requires_executable_schema_v36(&self) -> bool {
        self.semantic_pools
            .iter()
            .any(|pool| pool.type_test_surfaces.iter().any(PortableSurfaceTestSpecV1::uses_declared_rest_domains))
    }
    pub fn requires_executable_schema_v35(&self) -> bool {
        self.semantic_pools.iter().any(|pool| {
            pool.type_recipes
                .iter()
                .any(|recipe| matches!(recipe, PortableTypeRecipeV1::CallableContract { .. }))
                || pool.type_test_surfaces.iter().any(PortableSurfaceTestSpecV1::uses_structural_rest_values)
        })
    }
    pub fn requires_executable_schema_v34(&self) -> bool {
        self.semantic_pools.iter().any(|pool| {
            pool.type_recipes
                .iter()
                .any(|recipe| matches!(recipe, PortableTypeRecipeV1::CallableExact { .. }))
        })
    }

    /// Reports whether a proxy creation transports a certified handler coordinate.
    pub fn requires_executable_schema_v33(&self) -> bool {
        self.semantic_pools.iter().any(|pool| {
            pool.proxy_creation_specs.iter().any(|spec| {
                matches!(
                    &spec.handler,
                    Some(PortableProxyCreationHandlerV1::ExactAt { .. } | PortableProxyCreationHandlerV1::ForwardedAt { .. })
                )
            })
        })
    }

    /// Reports whether any binding-initialization provenance anchor requires
    /// executable schema 32.
    pub fn requires_executable_schema_v32(&self) -> bool {
        self.prototypes.iter().any(|prototype| prototype.has_binding_initialization_anchors())
    }

    /// Reports whether direct variant construction carries a conformance environment.
    pub fn requires_executable_schema_v29(&self) -> bool {
        self.prototypes.iter().any(|prototype| {
            prototype.resolved_call_environments.iter().any(|site| {
                matches!(
                    prototype.code.get(site.instruction as usize),
                    Some(PortableInstructionV1::ConstructVariant { .. })
                )
            })
        })
    }

    pub fn requires_executable_schema_v28(&self) -> bool {
        self.semantic_pools
            .iter()
            .flat_map(|pool| &pool.family_descriptors)
            .flat_map(|descriptor| &descriptor.entries)
            .any(|entry| {
                matches!(
                    &entry.target,
                    PortableFamilyTargetV1::SpecializedSingleton { .. } | PortableFamilyTargetV1::SpecializedVariantConstructor { .. }
                )
            })
    }

    /// Reports whether proper-type intersection construction requires
    /// executable schema 27 and portable bytecode ABI 17.
    pub fn requires_executable_schema_v27(&self) -> bool {
        self.prototypes
            .iter()
            .flat_map(|prototype| &prototype.code)
            .any(|instruction| matches!(instruction, PortableInstructionV1::RuntimeTypeIntersection {}))
    }

    /// Reports whether first-class TypeForm equality or hashing requires
    /// executable schema 26 and portable bytecode ABI 16.
    pub fn requires_executable_schema_v26(&self) -> bool {
        self.prototypes.iter().flat_map(|prototype| &prototype.code).any(|instruction| {
            matches!(
                instruction,
                PortableInstructionV1::RuntimeTypeOp {
                    operation: PortableRuntimeTypeOperationV1::Equal | PortableRuntimeTypeOperationV1::Hash
                }
            )
        })
    }

    /// Reports whether runtime type operations require executable schema 25
    /// and portable bytecode ABI 15.
    pub fn requires_executable_schema_v25(&self) -> bool {
        self.prototypes
            .iter()
            .flat_map(|prototype| &prototype.code)
            .any(|instruction| matches!(instruction, PortableInstructionV1::RuntimeTypeOp { .. }))
    }

    pub fn requires_executable_schema_v24(&self) -> bool {
        self.prototypes
            .iter()
            .flat_map(|prototype| &prototype.code)
            .any(|instruction| matches!(instruction, PortableInstructionV1::RuntimeTypeUnion {}))
    }

    pub fn requires_executable_schema_v23(&self) -> bool {
        self.prototypes
            .iter()
            .flat_map(|prototype| &prototype.code)
            .any(|instruction| matches!(instruction, PortableInstructionV1::ReifyTypeForm { .. }))
    }

    pub fn requires_executable_schema_v22(&self) -> bool {
        self.semantic_pools.iter().any(|pool| !pool.runtime_test_carriers.is_empty())
            || self.prototypes.iter().flat_map(|prototype| &prototype.code).any(|instruction| {
                matches!(
                    instruction,
                    PortableInstructionV1::TypeTestRuntime { .. }
                        | PortableInstructionV1::RuntimeTestAsTest { .. }
                        | PortableInstructionV1::RuntimeTestAdmits { .. }
                        | PortableInstructionV1::RuntimeTestNarrow { .. }
                )
            })
    }

    /// Reports whether membership targets or instructions require schema 8.
    pub fn requires_executable_schema_v8(&self) -> bool {
        self.semantic_pools.iter().any(|pool| !pool.type_tests.is_empty())
            || self
                .prototypes
                .iter()
                .flat_map(|prototype| &prototype.code)
                .any(|instruction| matches!(instruction, PortableInstructionV1::TypeTestReified { .. }))
    }

    /// Returns whether this image contains existential portable forms that
    /// require executable schema 3 and portable bytecode ABI 3.
    pub fn requires_executable_schema_v3(&self) -> bool {
        self.semantic_pools
            .iter()
            .any(|pool| !pool.existential_requirement_invocations.is_empty() || !pool.existential_packs.is_empty())
            || self.prototypes.iter().flat_map(|prototype| &prototype.code).any(|instruction| {
                matches!(
                    instruction,
                    PortableInstructionV1::PackExistential { .. } | PortableInstructionV1::InvokeExistentialRequirement { .. }
                )
            })
    }

    /// Reports whether any instruction belongs to portable bytecode ABI 4.
    pub fn requires_executable_schema_v4(&self) -> bool {
        self.prototypes.iter().any(|prototype| prototype.needs_intrinsic_context)
            || self.prototypes.iter().flat_map(|prototype| &prototype.code).any(|instruction| {
                matches!(
                    instruction,
                    PortableInstructionV1::BottomIntrinsic { .. }
                        | PortableInstructionV1::ArmBilateralCandidate { .. }
                        | PortableInstructionV1::DisarmBilateralCandidate { .. }
                        | PortableInstructionV1::RouteArm { .. }
                        | PortableInstructionV1::RouteArmSlot { .. }
                )
            })
    }

    /// Reports whether any instruction belongs to portable bytecode ABI 5, which
    /// requires schema 6 for the typed interception call-key selector.
    pub fn requires_executable_schema_v6(&self) -> bool {
        self.prototypes
            .iter()
            .flat_map(|prototype| &prototype.code)
            .any(|instruction| matches!(instruction, PortableInstructionV1::LoadCallKeySelector { .. }))
    }

    /// Reports whether a class recipe closes a class to subclassing, which
    /// requires the schema 5 class-policy field.
    pub fn requires_executable_schema_v5(&self) -> bool {
        self.classes.iter().any(|class| !class.is_base)
    }

    /// Reports whether the retired `JumpIfUnsupported` instruction is present.
    pub fn contains_retired_unsupported_jump(&self) -> bool {
        self.prototypes
            .iter()
            .flat_map(|prototype| &prototype.code)
            .any(|instruction| matches!(instruction, PortableInstructionV1::JumpIfUnsupported { .. }))
    }

    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        self.validate_structure(&ExecutableImageLimitsV1::default())?;
        self.validate_native_abi_digest()?;
        self.encode_unchecked()
    }

    /// Encodes the executable image into its portable wire format without
    /// pre-validating structure or digests. Used by test harnesses constructing
    /// intentionally malformed payloads to test validator boundaries.
    pub fn encode_unchecked(&self) -> Result<Vec<u8>, ArtifactError> {
        let Self {
            compatibility,
            modules,
            prototypes,
            constants,
            semantic_pools,
            classes,
            native_anchors,
            primordial_roles,
            source_maps,
            detached_methods,
            bootstrap,
        } = self;
        let mut out = BinaryWriter::new();
        out.write_u32(self.compatibility.executable_schema);
        compatibility.write(&mut out)?;
        modules.write(&mut out)?;
        put_count(prototypes.len(), &mut out, "prototype count")?;
        for prototype in prototypes {
            let row = prototype.encode_for_schema(compatibility.executable_schema)?;
            put_count(row.len(), &mut out, "prototype byte length")?;
            out.write_bytes(&row);
        }
        constants.write(&mut out)?;
        if compatibility.executable_schema < EXECUTABLE_SCHEMA_V3 {
            write_legacy_semantic_pools(semantic_pools, &mut out)?;
        } else if compatibility.executable_schema < EXECUTABLE_SCHEMA_V8 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreReifiedV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else if compatibility.executable_schema < EXECUTABLE_SCHEMA_V9 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreExactValueTypesV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else if compatibility.executable_schema < EXECUTABLE_SCHEMA_V11 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreProxyCreationV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else if compatibility.executable_schema < EXECUTABLE_SCHEMA_V12 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreSurfaceTestsV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else if compatibility.executable_schema < EXECUTABLE_SCHEMA_V13 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreVariantConstructionsV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else if compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V16 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreAcquisitionV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else if compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V17 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreTraitFamiliesV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else if compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V19 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreGeneralizedFamiliesV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else if compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V21 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreFamilyRestrictionV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else if compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V22 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreRuntimeTestCarrierV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else if compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V37 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreRuntimeIntrinsicsV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else if compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V38 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreWrapperCertificatesV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else if compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V49 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreConsoleIntrinsicsV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else if compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V51 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreCheckedExistentialPacksV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else if compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V53 {
            let legacy = semantic_pools
                .iter()
                .map(PortableSemanticPoolPreTraitCallSelectorsV1::try_from)
                .collect::<Result<Vec<_>, _>>()?;
            legacy.write(&mut out)?;
        } else {
            semantic_pools.write(&mut out)?;
        }
        if compatibility.executable_schema >= EXECUTABLE_SCHEMA_V5 {
            classes.write(&mut out)?;
        } else {
            let legacy = classes.iter().map(PortableClassRecipeV1::from).collect::<Vec<_>>();
            legacy.write(&mut out)?;
        }
        native_anchors.write(&mut out)?;
        primordial_roles.write(&mut out)?;
        source_maps.write(&mut out)?;
        detached_methods.write(&mut out)?;
        bootstrap.write(&mut out)?;
        Ok(out.into_vec())
    }

    /// Decodes against a private allocation ledger and publishes the charge
    /// only after all rows and references are structurally valid.
    pub fn decode(bytes: &[u8], common: &ValidationLimits, caps: &ExecutableImageLimitsV1, budget: &mut AllocationBudget) -> Result<Self, ArtifactError> {
        let byte_limit = common.max_artifact_bytes.min(common.max_decoded_section_bytes);
        if bytes.len() as u64 > byte_limit {
            return Err(CodecError::LimitExceeded {
                item: "executable image bytes",
                count: bytes.len(),
                limit: usize::try_from(byte_limit).unwrap_or(usize::MAX),
            }
            .into());
        }
        let mut transaction = budget.clone();
        let result = decode_inner(bytes, common, caps, &mut transaction)?;
        *budget = transaction;
        Ok(result)
    }

    pub fn validate_structure(&self, caps: &ExecutableImageLimitsV1) -> Result<(), ArtifactError> {
        self.validate_structure_inner(caps, None)
    }

    /// Checks the compatibility digest separately from structural decoding.
    /// Later executable validation owns the decision to authorize this ABI.
    pub fn validate_native_abi_digest(&self) -> Result<(), ArtifactError> {
        let expected = native_executable_abi_digest(self.compatibility.native_runtime_abi, &self.native_anchors, &self.primordial_roles)?;
        if expected != self.compatibility.native_executable_abi_digest {
            return Err(invalid("native executable ABI digest mismatch"));
        }
        Ok(())
    }

    fn validate_structure_inner(&self, caps: &ExecutableImageLimitsV1, mut allocations: Option<&mut AllocationBudget>) -> Result<(), ArtifactError> {
        let compatible_abi = match self.compatibility.executable_schema {
            EXECUTABLE_SCHEMA_V1 | EXECUTABLE_SCHEMA_V2 => self.compatibility.portable_bytecode_abi == PORTABLE_BYTECODE_ABI_V2,
            EXECUTABLE_SCHEMA_V3 => self.compatibility.portable_bytecode_abi == PORTABLE_BYTECODE_ABI_V3,
            EXECUTABLE_SCHEMA_V4 | EXECUTABLE_SCHEMA_V5 => self.compatibility.portable_bytecode_abi == PORTABLE_BYTECODE_ABI_V4,
            EXECUTABLE_SCHEMA_V6 | EXECUTABLE_SCHEMA_V7 => self.compatibility.portable_bytecode_abi == PORTABLE_BYTECODE_ABI_V5,
            EXECUTABLE_SCHEMA_V8 => self.compatibility.portable_bytecode_abi == PORTABLE_BYTECODE_ABI_V6,
            EXECUTABLE_SCHEMA_V9
            | EXECUTABLE_SCHEMA_V10
            | EXECUTABLE_SCHEMA_V11
            | EXECUTABLE_SCHEMA_V12
            | EXECUTABLE_SCHEMA_V13
            | EXECUTABLE_SCHEMA_V14
            | super::EXECUTABLE_SCHEMA_V15 => self.compatibility.portable_bytecode_abi == PORTABLE_BYTECODE_ABI_V7,
            super::EXECUTABLE_SCHEMA_V16 | super::EXECUTABLE_SCHEMA_V17 => self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V8,
            super::EXECUTABLE_SCHEMA_V18 => self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V9,
            super::EXECUTABLE_SCHEMA_V19 => self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V10,
            super::EXECUTABLE_SCHEMA_V20 | super::EXECUTABLE_SCHEMA_V21 => self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V11,
            super::EXECUTABLE_SCHEMA_V23 => self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V13,
            super::EXECUTABLE_SCHEMA_V24 => self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V14,
            super::EXECUTABLE_SCHEMA_V25 => self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V15,
            super::EXECUTABLE_SCHEMA_V26 => self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V16,
            super::EXECUTABLE_SCHEMA_V27 | super::EXECUTABLE_SCHEMA_V28 | super::EXECUTABLE_SCHEMA_V29 => {
                self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V17
            }
            super::EXECUTABLE_SCHEMA_V30
            | super::EXECUTABLE_SCHEMA_V31
            | super::EXECUTABLE_SCHEMA_V32
            | super::EXECUTABLE_SCHEMA_V33
            | super::EXECUTABLE_SCHEMA_V34
            | super::EXECUTABLE_SCHEMA_V35
            | super::EXECUTABLE_SCHEMA_V36 => self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V18,
            super::EXECUTABLE_SCHEMA_V37 | super::EXECUTABLE_SCHEMA_V38 | super::EXECUTABLE_SCHEMA_V39 | super::EXECUTABLE_SCHEMA_V40 => {
                self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V19
            }
            super::EXECUTABLE_SCHEMA_V41 | super::EXECUTABLE_SCHEMA_V42 | super::EXECUTABLE_SCHEMA_V43 | super::EXECUTABLE_SCHEMA_V44 => {
                self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V20
            }
            super::EXECUTABLE_SCHEMA_V45
            | super::EXECUTABLE_SCHEMA_V46
            | super::EXECUTABLE_SCHEMA_V47
            | super::EXECUTABLE_SCHEMA_V48
            | super::EXECUTABLE_SCHEMA_V49 => self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V21,
            super::EXECUTABLE_SCHEMA_V50 => self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V22,
            super::EXECUTABLE_SCHEMA_V51 | super::EXECUTABLE_SCHEMA_V52 | super::EXECUTABLE_SCHEMA_V53 => {
                self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V23
            }
            super::EXECUTABLE_SCHEMA_V22 => self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V12,
            _ => false,
        };
        if !compatible_abi
            || self.compatibility.emitter_abi != EMITTER_ABI_V1
            || self.compatibility.native_runtime_abi != NATIVE_RUNTIME_ABI_V1
            || self.compatibility.vm_operand_frame_abi != VM_OPERAND_FRAME_ABI_V1
        {
            return Err(invalid("unsupported executable compatibility"));
        }
        if self.compatibility.executable_schema == EXECUTABLE_SCHEMA_V1
            && self
                .constants
                .iter()
                .any(|constant| matches!(constant, ConstantRecipeV1::DetachedMethodRef { .. }))
        {
            return Err(invalid("schema 1 executable image contains a detached-method reference"));
        }
        if self.compatibility.executable_schema < EXECUTABLE_SCHEMA_V3 && self.requires_executable_schema_v3() {
            return Err(invalid("existential executable forms require schema 3 and portable bytecode ABI 3"));
        }
        if self.compatibility.executable_schema < EXECUTABLE_SCHEMA_V4 && self.requires_executable_schema_v4() {
            return Err(invalid(
                "bottom-intrinsic and bilateral-probe instructions require schema 4 and portable bytecode ABI 4",
            ));
        }
        if self.compatibility.executable_schema < EXECUTABLE_SCHEMA_V5 && self.requires_executable_schema_v5() {
            return Err(invalid("class recipes with a non-base policy require schema 5 class-policy metadata"));
        }
        if self.compatibility.executable_schema < EXECUTABLE_SCHEMA_V6 && self.requires_executable_schema_v6() {
            return Err(invalid("call-key selector instructions require schema 6 and portable bytecode ABI 5"));
        }
        if self.compatibility.executable_schema < EXECUTABLE_SCHEMA_V7 && self.prototypes.iter().any(|prototype| !prototype.send_sites.is_empty()) {
            return Err(invalid("send-site caller contracts require executable schema 7"));
        }
        if self.compatibility.executable_schema < EXECUTABLE_SCHEMA_V10 && self.requires_executable_schema_v10() {
            return Err(invalid("proven send-site rows require executable schema 10"));
        }
        if self.compatibility.executable_schema < EXECUTABLE_SCHEMA_V11 && self.requires_executable_schema_v11() {
            return Err(invalid("proxy-creation evidence requires executable schema 11"));
        }
        if self.compatibility.executable_schema < EXECUTABLE_SCHEMA_V12 && self.requires_executable_schema_v12() {
            return Err(invalid(
                "structural-surface type tests and resolved call environments require executable schema 12",
            ));
        }
        if self.compatibility.executable_schema < EXECUTABLE_SCHEMA_V13 && self.requires_executable_schema_v13() {
            return Err(invalid(
                "variant-construction specializations and generic trait-requirement call environments require executable schema 13",
            ));
        }
        if self.compatibility.executable_schema < EXECUTABLE_SCHEMA_V14 && self.requires_executable_schema_v14() {
            return Err(invalid("caller surfaces and specialized super sends require executable schema 14"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V53 && self.requires_executable_schema_v53() {
            return Err(invalid("trait call selectors require executable schema 53"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V52 && self.requires_executable_schema_v52() {
            return Err(invalid("packed conformance slots or final proxy routes require executable schema 52"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V51 && self.requires_executable_schema_v51() {
            return Err(invalid("checked existential packs require executable schema 51 and portable bytecode ABI 23"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V50 && self.requires_executable_schema_v50() {
            return Err(invalid(
                "pattern opcodes and wildcard selector patterns require executable schema 50 and portable bytecode ABI 22",
            ));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V49 && self.requires_executable_schema_v49() {
            return Err(invalid("console-intrinsic pools and opcodes require executable schema 49"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V48 && self.requires_executable_schema_v48() {
            return Err(invalid("foreign-provider checked pack call environments require executable schema 48"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V47 && self.requires_executable_schema_v47() {
            return Err(invalid("checked pack call environments require executable schema 47"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V46 && self.requires_executable_schema_v46() {
            return Err(invalid("actual scalar argument candidates require executable schema 46"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V44 && self.requires_executable_schema_v44() {
            return Err(invalid("executable image requires schema 44"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V43 && self.requires_executable_schema_v43() {
            return Err(invalid("executable image requires schema 43"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V42 && self.requires_executable_schema_v42() {
            return Err(CodecError::CorruptedData("checked Tuple flow requires executable schema 42".into()).into());
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V41 && self.requires_executable_schema_v41() {
            return Err(invalid("Tuple slot reads require executable schema 41"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V40 && self.requires_executable_schema_v40() {
            return Err(invalid("checked Tuple at sites require executable schema 40"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V39 && self.requires_executable_schema_v39() {
            return Err(invalid("open Tuple recipes require executable schema 39"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V38 && self.requires_executable_schema_v38() {
            return Err(invalid(
                "runtime-intrinsic wrapper certificates and CertifiedWrapper authority require executable schema 38",
            ));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V37 && self.requires_executable_schema_v37() {
            return Err(invalid(
                "runtime-intrinsic sites and instructions require executable schema 37 and portable bytecode ABI 19",
            ));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V36 && self.requires_executable_schema_v36() {
            return Err(invalid("declared structural rest domains require executable schema 36"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V35 && self.requires_executable_schema_v35() {
            return Err(invalid("structural callable rest value roles require executable schema 35"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V34 && self.requires_executable_schema_v34() {
            return Err(invalid("exact callable rest modes require executable schema 34"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V33 && self.requires_executable_schema_v33() {
            return Err(invalid("proxy handler evidence coordinates require executable schema 33"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V32 && self.requires_executable_schema_v32() {
            return Err(invalid(
                "binding-initialization provenance anchors require executable schema 32 and portable bytecode ABI 18",
            ));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V31 && self.requires_executable_schema_v31() {
            return Err(invalid(
                "case-trait instructions and proof metadata require executable schema 31 and portable bytecode ABI 18",
            ));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V30 && self.requires_executable_schema_v30() {
            return Err(invalid("case-local trait dispatch requires executable schema 30 and portable bytecode ABI 18"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V29 && self.requires_executable_schema_v29() {
            return Err(invalid("variant constructor evidence requires executable schema 29"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V28 && self.requires_executable_schema_v28() {
            return Err(invalid("specialized associated family targets require executable schema 28"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V27 && self.requires_executable_schema_v27() {
            return Err(invalid("RuntimeTypeIntersection requires executable schema 27 and portable bytecode ABI 17"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V26 && self.requires_executable_schema_v26() {
            return Err(invalid(
                "TypeForm equality/hash RuntimeTypeOp requires executable schema 26 and portable bytecode ABI 16",
            ));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V25 && self.requires_executable_schema_v25() {
            return Err(invalid("RuntimeTypeOp requires executable schema 25 and portable bytecode ABI 15"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V24 && self.requires_executable_schema_v24() {
            return Err(invalid("RuntimeTypeUnion requires executable schema 24 and portable bytecode ABI 14"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V23 && self.requires_executable_schema_v23() {
            return Err(invalid("ReifyTypeForm requires executable schema 23 and portable bytecode ABI 13"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V22 && self.requires_executable_schema_v22() {
            return Err(invalid(
                "runtime test carrier operations require executable schema 22 and portable bytecode ABI 12",
            ));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V21 && self.requires_executable_schema_v21() {
            return Err(invalid("Family restriction evidence requires executable schema 21"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V20 && self.requires_executable_schema_v20() {
            return Err(invalid("unbound Family acquisition requires executable schema 20 and portable bytecode ABI 11"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V19 && self.requires_executable_schema_v19() {
            return Err(invalid(
                "assumed/existential pattern or existential exact Family acquisition requires executable schema 19",
            ));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V18 && self.requires_executable_schema_v18() {
            return Err(invalid("assumed Family acquisition requires executable schema 18"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V17 && self.requires_executable_schema_v17() {
            return Err(invalid("trait-backed pattern Family inventories require executable schema 17"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V16 && self.requires_executable_schema_v16() {
            return Err(invalid("acquired Family inventories require executable schema 16"));
        }
        if self.compatibility.executable_schema < super::EXECUTABLE_SCHEMA_V15
            && self
                .prototypes
                .iter()
                .flat_map(|prototype| &prototype.send_sites)
                .any(|site| site.proven_arguments.is_some() || site.proven_result.is_some())
        {
            return Err(invalid("proven site contracts require executable schema 15"));
        }
        if self.compatibility.executable_schema < EXECUTABLE_SCHEMA_V8 && self.requires_executable_schema_v8() {
            return Err(invalid("reified type-test forms require schema 8 and portable bytecode ABI 6"));
        }
        if self.compatibility.executable_schema < EXECUTABLE_SCHEMA_V9 && self.requires_executable_schema_v9() {
            return Err(invalid("exact value type retention forms require schema 9 and portable bytecode ABI 7"));
        }
        if self.compatibility.executable_schema >= EXECUTABLE_SCHEMA_V5 && self.classes.iter().any(|class| class.sealed && !class.is_base) {
            return Err(invalid("sealed class recipes must also be eligible base classes"));
        }
        if self.compatibility.executable_schema >= EXECUTABLE_SCHEMA_V4 && self.contains_retired_unsupported_jump() {
            return Err(invalid("JumpIfUnsupported is not valid in portable bytecode ABI 4"));
        }
        check_count(self.modules.len(), caps.max_modules, "executable modules")?;
        check_count(self.prototypes.len(), caps.max_prototypes, "executable prototypes")?;
        check_count(self.constants.len(), caps.max_constants, "executable constants")?;
        check_count(self.semantic_pools.len(), caps.max_semantic_pools, "executable semantic pools")?;
        check_count(self.classes.len(), caps.max_classes, "executable classes")?;
        check_count(self.native_anchors.len(), caps.max_native_anchors, "native anchors")?;
        check_count(self.primordial_roles.len(), caps.max_primordial_roles, "primordial roles")?;
        check_count(self.source_maps.len(), caps.max_source_maps, "source maps")?;
        check_count(self.detached_methods.len(), caps.max_detached_methods, "detached methods")?;

        let instructions = self
            .prototypes
            .iter()
            .try_fold(0usize, |total, row| total.checked_add(row.code.len()))
            .ok_or_else(|| invalid("total executable instruction count overflow"))?;
        check_count(instructions, caps.max_total_instructions, "total executable instructions")?;
        let semantic_rows = self
            .semantic_pools
            .iter()
            .try_fold(0usize, |total, pool| total.checked_add(pool.row_count()?))
            .ok_or_else(|| invalid("total executable semantic row count overflow"))?;
        check_count(semantic_rows, caps.max_total_semantic_rows, "total executable semantic rows")?;
        let case_trait_sites = self
            .prototypes
            .iter()
            .try_fold(0usize, |total, row| total.checked_add(row.case_trait_sites.len()))
            .ok_or_else(|| invalid("total executable case-trait site count overflow"))?;
        check_count(case_trait_sites, caps.max_total_case_trait_sites, "total executable case-trait sites")?;
        let case_provenance_anchors = self
            .prototypes
            .iter()
            .try_fold(0usize, |total, row| total.checked_add(row.case_provenance_anchors.len()))
            .ok_or_else(|| invalid("total executable case-provenance anchor count overflow"))?;
        check_count(
            case_provenance_anchors,
            caps.max_total_case_provenance_anchors,
            "total executable case-provenance anchors",
        )?;

        require_strict_order(self.modules.iter().map(|row| &row.identity), "module rows")?;
        require_strict_order(self.source_maps.iter().map(|row| (&row.module, &row.logical_uri)), "source-map rows")?;
        require_strict_order(self.classes.iter().map(|row| (&row.class.declaration, row.class.side)), "class rows")?;
        require_strict_order(self.native_anchors.iter().map(|row| &row.binding_key), "native anchor rows")?;
        require_strict_order(self.primordial_roles.iter().map(|row| &row.role), "primordial role rows")?;
        require_strict_order(self.bootstrap.deferred_modules.iter(), "deferred bootstrap modules")?;
        require_strict_order(self.bootstrap.required_declarations.iter(), "bootstrap declaration requirements")?;

        if self.compatibility.executable_schema >= EXECUTABLE_SCHEMA_V5 {
            use telos_type_meta::identity::StableDispatchSide;

            for row in &self.classes {
                let counterpart_side = match row.class.side {
                    StableDispatchSide::Instance => StableDispatchSide::Class,
                    StableDispatchSide::Class => StableDispatchSide::Instance,
                };
                let counterpart_index = self
                    .classes
                    .binary_search_by(|candidate| (&candidate.class.declaration, candidate.class.side).cmp(&(&row.class.declaration, counterpart_side)))
                    .map_err(|_| invalid(format!("class row {:?} has no parallel recipe", row.class)))?;
                let counterpart = &self.classes[counterpart_index];
                if row.class.side == StableDispatchSide::Instance {
                    let class_side = counterpart;
                    if class_side.is_base != row.is_base || class_side.sealed != row.sealed || class_side.is_abstract {
                        return Err(invalid(format!("class row {:?} and its metaclass disagree on inheritance policy", row.class)));
                    }
                }
                // B2-META-01: `Any.class.superclass == Class` is the one edge that
                // crosses dispatch sides. It is legal only on the metaclass of a root
                // (an instance row with no superclass), i.e. `Any`.
                let root_metaclass_edge = row.class.side == StableDispatchSide::Class && counterpart.superclass.is_none();
                if row.superclass.as_ref().is_some_and(|superclass| superclass.side != row.class.side) && !root_metaclass_edge {
                    return Err(invalid(format!("class row {:?} has a superclass on the wrong dispatch side", row.class)));
                }
            }
        }

        for (index, module) in self.modules.iter().enumerate() {
            let prototype = self.prototype(module.initializer.0, "module initializer")?;
            if !matches!(&prototype.owner, PrototypeOwnerV1::ModuleInitializer { module: owner } if owner == &module.identity) {
                return Err(invalid(format!("module row {index} initializer owner mismatch")));
            }
            let source = self.source_map(module.source.0, "module source map")?;
            if source.module != module.identity {
                return Err(invalid(format!("module row {index} source map owner mismatch")));
            }
            for linked in &module.linked_reads {
                let target = match linked {
                    super::module::PortableLinkedReadV1::Module { module }
                    | super::module::PortableLinkedReadV1::Binding { module, .. }
                    | super::module::PortableLinkedReadV1::StaticConstant { module, .. } => module,
                };
                if !self.has_module_or_upstream(target) {
                    return Err(invalid(format!("module row {index} has a linked read to an absent module")));
                }
            }
        }
        for (index, source) in self.source_maps.iter().enumerate() {
            if self.module(&source.module).is_none() {
                return Err(invalid(format!("source map row {index} references an absent module")));
            }
            if let Some(span) = &source.source_span
                && span.start > span.end
            {
                return Err(invalid(format!("source map row {index} has a reversed source span")));
            }
            if source.line_starts.first().is_some_and(|first| *first != 0) || source.line_starts.windows(2).any(|pair| pair[0] >= pair[1]) {
                return Err(invalid(format!("source map row {index} has noncanonical line starts")));
            }
        }
        for (index, class) in self.classes.iter().enumerate() {
            if let super::module::PortableClassAllocationV1::Primordial { role } = &class.allocation {
                let matches_role = self
                    .primordial_roles
                    .binary_search_by(|candidate| candidate.role.cmp(role))
                    .ok()
                    .is_some_and(|role_index| self.primordial_roles[role_index].class == class.class);
                if !matches_role {
                    return Err(invalid(format!("class row {index} has an unresolved primordial role")));
                }
            }
            for target in class.superclass.iter().chain(class.metaclass.iter()) {
                if !self.has_class(target) {
                    return Err(invalid(format!("class row {index} references an absent class")));
                }
            }
        }
        for (index, role) in self.primordial_roles.iter().enumerate() {
            if !self.has_class(&role.class) {
                return Err(invalid(format!("primordial role row {index} references an absent class")));
            }
        }
        // A trait has no class allocation. Its native body must instead be
        // the method recipe for the exact detached instance requirement.
        let mut trait_anchors = BTreeSet::new();
        for method in &self.detached_methods {
            let Some(ConstantRecipeV1::Method { recipe }) = self.constants.get(method.method_constant.0 as usize) else {
                continue;
            };
            let super::constant::MethodBodyV1::Native { anchor } = &recipe.body else {
                continue;
            };
            let index = anchor.0 as usize;
            let Some(row) = self.native_anchors.get(index) else { continue };
            if row.binding_key.starts_with("universe:trait:")
                && matches!(&method.callable.owner, StableCallableOwnerRef::Declaration(owner) if owner == &row.owner.declaration)
                && method.callable.side == row.owner.side
                && row.owner.side == telos_type_meta::identity::StableDispatchSide::Instance
                && method.callable.selector.as_ref() == row.signature.selector.as_str()
                && recipe.signature == row.signature
                && recipe.holder.is_none()
                && recipe.access_owner.is_none()
                && recipe.origin.module.as_ref() == Some(&row.owner.declaration.module)
            {
                trait_anchors.insert(index);
            }
        }
        for (index, anchor) in self.native_anchors.iter().enumerate() {
            let is_module_behavior = matches!(anchor.owner.declaration.path.as_ref(), [segment] if segment.as_ref() == "<module-behavior>")
                && anchor.owner.side == telos_type_meta::identity::StableDispatchSide::Instance;
            let owner_exists = if anchor.binding_key.starts_with("universe:trait:") {
                self.module(&anchor.owner.declaration.module).is_some() && trait_anchors.contains(&index)
            } else if is_module_behavior {
                self.module(&anchor.owner.declaration.module).is_some()
            } else {
                self.has_class(&anchor.owner)
            };
            if !owner_exists {
                return Err(invalid(format!("native anchor row {index} references an absent owner class")));
            }
        }
        for (index, prototype) in self.prototypes.iter().enumerate() {
            prototype.validate_structure(&caps.prototypes, self.compatibility.executable_schema)?;
            self.source_map(prototype.source.0, "prototype source map")?;
            let semantic_pool = self.semantic_pool(prototype.semantics.0, "prototype semantic pool")?;
            for (instruction_index, instruction) in prototype.code.iter().enumerate() {
                if let PortableInstructionV1::MakeAcquiredFamily { spec, kind, inventory } = instruction {
                    let pattern_constant = prototype.constants.get(*spec as usize).and_then(|id| self.constants.get(id.0 as usize));
                    if !matches!(kind, super::instruction::PortableFamilyKindV1::Pattern)
                        || !matches!(pattern_constant, Some(ConstantRecipeV1::SelectorPattern { .. }))
                        || semantic_pool.acquired_families.get(*inventory as usize).is_none()
                    {
                        return Err(invalid(format!(
                            "prototype row {index} instruction {instruction_index} has an invalid acquired Family operand"
                        )));
                    }
                }
                if let PortableInstructionV1::MakeUnboundFamily {
                    spec,
                    kind,
                    inventory,
                    callable,
                } = instruction
                {
                    let spec_constant = prototype.constants.get(*spec as usize).and_then(|id| self.constants.get(id.0 as usize));
                    let valid_spec = match kind {
                        super::instruction::PortableFamilyKindV1::Exact => matches!(spec_constant, Some(ConstantRecipeV1::Symbol { .. })),
                        super::instruction::PortableFamilyKindV1::Pattern => matches!(spec_constant, Some(ConstantRecipeV1::SelectorPattern { .. })),
                    };
                    if !valid_spec
                        || (*callable && !matches!(kind, super::instruction::PortableFamilyKindV1::Exact))
                        || semantic_pool.acquired_families.get(*inventory as usize).is_none()
                    {
                        return Err(invalid(format!(
                            "prototype row {index} instruction {instruction_index} has an invalid unbound Family operand"
                        )));
                    }
                }
            }
            for site in &prototype.send_sites {
                let Some(actual) = &site.actual_scalar_arguments else { continue };
                let selector = match prototype.code.get(site.instruction as usize) {
                    Some(PortableInstructionV1::Invoke { operand1, .. } | PortableInstructionV1::InvokeSpecialized { operand1, .. }) => *operand1,
                    _ => return Err(invalid("actual scalar argument candidate is not attached to an ordinary send")),
                };
                let selector = prototype
                    .constants
                    .get(selector as usize)
                    .and_then(|id| self.constants.get(id.0 as usize))
                    .and_then(|constant| match constant {
                        ConstantRecipeV1::Symbol { text } => telos_common::selector::Selector::try_decode_exact(text).ok(),
                        _ => None,
                    })
                    .ok_or_else(|| invalid("actual scalar argument selector is absent or invalid"))?;
                use telos_common::selector::{SelectorKind, SelectorSlot};
                if selector.kind != SelectorKind::Method
                    || selector.slots.len() != actual.contributions.len()
                    || !selector.slots.iter().zip(&actual.contributions).all(|(physical, slot)| match physical {
                        SelectorSlot::Positional => slot.label.is_none(),
                        SelectorSlot::Label(label) => slot.label.as_deref() == Some(label.as_str()),
                    })
                {
                    return Err(invalid("actual scalar argument labels disagree with selector"));
                }
                for recipe in actual.contributions.iter().filter_map(|slot| slot.recipe) {
                    if semantic_pool.exact_value_types.get(recipe as usize).is_none() {
                        return Err(invalid(format!("prototype row {index} scalar argument references absent recipe {recipe}")));
                    }
                }
            }
            for site in prototype.send_sites.iter().filter_map(|site| site.tuple_at.as_ref()) {
                for root in [site.receiver, site.key, site.payload, site.result] {
                    if semantic_pool.exact_value_types.get(root as usize).is_none() {
                        return Err(invalid(format!("prototype row {index} Tuple at site references absent recipe {root}")));
                    }
                }
                if let Some(range) = site.key_range {
                    for bound in [range.lower, range.upper].into_iter().flatten() {
                        if semantic_pool.exact_value_types.get(bound as usize).is_none() {
                            return Err(invalid(format!(
                                "prototype row {index} Tuple range slice references absent bound recipe {bound}"
                            )));
                        }
                    }
                }
            }
            for surface in prototype.send_sites.iter().filter_map(|site| site.caller_surface) {
                if semantic_pool.exact_value_types.get(surface as usize).is_none() {
                    return Err(invalid(format!("prototype row {index} references absent caller surface {surface}")));
                }
            }
            for construction_index in prototype.send_sites.iter().filter_map(|site| site.kind.checked_construction()) {
                let construction = semantic_pool.data_constructions.get(construction_index as usize).ok_or_else(|| {
                    invalid(format!(
                        "prototype row {index} send-site contract references absent data construction {construction_index}"
                    ))
                })?;
                if !is_canonical_message_constructor(&construction.constructor) {
                    return Err(invalid(format!(
                        "prototype row {index} send-site contract must reference canonical universe.message::Message"
                    )));
                }
                if !has_canonical_message_construction_shape(construction) {
                    return Err(invalid(format!(
                        "prototype row {index} send-site Message construction must preserve the canonical three-component mapping"
                    )));
                }
            }
            for site in &prototype.proxy_creation_sites {
                let Some(spec) = semantic_pool.proxy_creation_specs.get(site.spec as usize) else {
                    return Err(invalid(format!(
                        "prototype row {index} proxy-creation site references absent spec {}",
                        site.spec
                    )));
                };
                if let Some(handler) = &spec.handler {
                    let (wrapper, evidence_slot) = match handler {
                        PortableProxyCreationHandlerV1::ExactAt { wrapper, evidence_slot, .. }
                        | PortableProxyCreationHandlerV1::ForwardedAt { wrapper, evidence_slot, .. } => (wrapper, *evidence_slot),
                        _ => continue, // legacy records are rejected by semantic admission
                    };
                    let Some(PortableInstructionV1::InvokeSpecialized { operand2, .. }) = prototype.code.get(site.instruction as usize) else {
                        return Err(invalid(format!(
                            "prototype row {index} proxy handler coordinate is not attached to a specialized invocation"
                        )));
                    };
                    let Some(environment) = semantic_pool.call_environments.get(*operand2 as usize) else {
                        return Err(invalid(format!("prototype row {index} proxy handler call environment is absent")));
                    };
                    if &environment.callable != wrapper || environment.conformance_slots.get(usize::from(evidence_slot)).is_none() {
                        return Err(invalid(format!(
                            "prototype row {index} proxy handler coordinate does not belong to its call environment"
                        )));
                    }
                    if let PortableProxyCreationHandlerV1::ExactAt { handler_invocation, .. } = handler {
                        let invocation = semantic_pool
                            .trait_invocations
                            .get(*handler_invocation as usize)
                            .ok_or_else(|| invalid("proxy handler invocation is absent"))?;
                        let slot = &environment.conformance_slots[usize::from(evidence_slot)];
                        if !matches!((slot, &invocation.selection),
                            (PortableConformanceSlotV1::Selection { callable, .. } | PortableConformanceSlotV1::DerivedConditional { callable, .. }, PortableTraitSelectionTargetV1::Callable { callable: selected }) if callable == selected)
                        {
                            return Err(invalid(format!(
                                "prototype row {index} proxy handler coordinate selects a different callable: recipe {slot:?}, invocation {:?}",
                                invocation.selection
                            )));
                        }
                    }
                }
            }
            for site in &prototype.family_restriction_sites {
                if (site.spec as usize) >= semantic_pool.family_restriction_specs.len() {
                    return Err(invalid(format!(
                        "prototype row {index} Family restriction site references absent spec {}",
                        site.spec
                    )));
                }
            }
            for site in &prototype.resolved_call_environments {
                let Some(environment) = semantic_pool.call_environments.get(site.environment as usize) else {
                    return Err(invalid(format!(
                        "prototype row {index} resolved call-environment row references absent environment {}",
                        site.environment
                    )));
                };
                if let Some(PortableInstructionV1::InvokePack { base_name, kind, access }) = prototype.code.get(site.instruction as usize) {
                    use super::instruction::{PortableAccessV1, PortableSendKindV1};
                    use telos_type_meta::identity::StableDispatchSide;
                    let source = self
                        .source_maps
                        .get(prototype.source.0 as usize)
                        .ok_or_else(|| invalid("checked pack source map is absent"))?;
                    let base = prototype.constants.get(*base_name as usize).and_then(|id| self.constants.get(id.0 as usize));
                    let [binding] = environment.bindings.as_slice() else {
                        return Err(invalid("checked pack environment must bind one complete lane"));
                    };
                    // V47 retains its local-only contract. V48's structural
                    // authority requires the canonical provider read in the
                    // lexical module. P7 independently proves that the actual
                    // receiver operand originates from this exact read.
                    let valid_owner = matches!(&environment.callable.owner, StableCallableOwnerRef::Declaration(owner)
                        if owner.is_module_behavior() && (owner.module == source.module
                            || (self.compatibility.executable_schema >= super::EXECUTABLE_SCHEMA_V48
                                && self.has_module_or_upstream(&owner.module)
                                && self.module(&source.module).is_some_and(|module| module.linked_reads.iter().any(|read|
                                    matches!(read, super::module::PortableLinkedReadV1::Module { module } if *module == owner.module))))));
                    let selector = telos_common::selector::Selector::try_decode_exact(environment.callable.selector.as_ref())
                        .map_err(|_| invalid("checked pack declaration selector is invalid"))?;
                    if *kind != PortableSendKindV1::Method
                        || *access != PortableAccessV1::Ordinary
                        || !valid_owner
                        || environment.callable.side != StableDispatchSide::Instance
                        || selector.kind != telos_common::selector::SelectorKind::Method
                        || !selector.slots.is_empty()
                        || !matches!((&selector.base, base), (telos_common::selector::SelectorBase::Named(name), Some(ConstantRecipeV1::Symbol { text })) if name == text)
                        || !environment.conformance_slots.is_empty()
                        || !matches!(&binding.parameter.owner, PortableTypeParameterOwnerV1::Callable { owner } if *owner == environment.callable)
                    {
                        return Err(invalid("checked pack environment is outside the admitted complete-rest profile"));
                    }
                }
                if let Some(PortableInstructionV1::ConstructVariant { variant, .. }) = prototype.code.get(site.instruction as usize) {
                    let target = semantic_pool
                        .variant_targets
                        .get(*variant as usize)
                        .ok_or_else(|| invalid("variant constructor evidence target is absent"))?;
                    if !matches!(&environment.callable.owner, telos_type_meta::identity::StableCallableOwnerRef::Variant(owner) if owner == target)
                        || environment.callable.side != telos_type_meta::identity::StableDispatchSide::Class
                        || environment.callable.selector != target.selector
                        || (environment.conformance_slots.is_empty() && environment.bindings.is_empty())
                    {
                        return Err(invalid("variant constructor evidence has the wrong owner or no slots"));
                    }
                }
            }
            for site in &prototype.variant_constructions {
                if (site.construction as usize) >= semantic_pool.variant_constructions.len() {
                    return Err(invalid(format!(
                        "prototype row {index} variant-construction row references absent construction {}",
                        site.construction
                    )));
                }
            }
            for anchor in &prototype.case_provenance_anchors {
                if let crate::executable::prototype::PortableCaseAnchorKindV1::CheckedCall { case_local, variant, .. } = anchor.kind {
                    if u32::from(case_local) >= prototype.max_slots {
                        return Err(invalid(format!(
                            "prototype row {index} checked-call anchor case_local {case_local} exceeds max_slots {}",
                            prototype.max_slots
                        )));
                    }
                    if usize::from(variant) >= semantic_pool.variant_targets.len() {
                        return Err(invalid(format!(
                            "prototype row {index} checked-call anchor references absent variant target {variant}"
                        )));
                    }
                }
            }
            // Schema 12 persists the surface table; older images predate it and
            // fail at execution instead of at load.
            for (instruction_index, instruction) in prototype
                .code
                .iter()
                .enumerate()
                .filter(|_| self.compatibility.executable_schema >= EXECUTABLE_SCHEMA_V12)
            {
                if let PortableInstructionV1::TypeTestSurface { index: surface, .. } = instruction {
                    if (*surface as usize) >= semantic_pool.type_test_surfaces.len() {
                        return Err(invalid(format!(
                            "prototype row {index} instruction {instruction_index} references absent structural-surface type test {surface}"
                        )));
                    }
                }
            }
            for constant in &prototype.constants {
                self.constant(constant.0, "prototype constant")?;
            }
            if let PrototypeOwnerV1::Nested { parent, .. } = prototype.owner {
                if parent.0 as usize >= index {
                    return Err(invalid("nested prototype parent must precede its child"));
                }
                self.prototype(parent.0, "nested prototype parent")?;
            }
        }
        for (index, constant) in self.constants.iter().enumerate() {
            self.validate_constant(index as u32, constant)?;
        }
        reject_constant_cycles(&self.constants, allocations.as_deref_mut())?;
        validate_data_construction_shapes(&self.semantic_pools, allocations.as_deref_mut())?;
        for pool in &self.semantic_pools {
            validate_tuple_type_recipes(&pool.type_recipes, allocations.as_deref_mut())?;
            pool.validate_references(self.constants.len())?;
        }
        let local_projects = self
            .modules
            .iter()
            .map(|module| module.identity.project.clone())
            .collect::<std::collections::BTreeSet<_>>();
        let mut detached_callables = std::collections::BTreeSet::new();
        for (index, method) in self.detached_methods.iter().enumerate() {
            let owner_module = stable_callable_module(&method.callable);
            if !local_projects.contains(&owner_module.project) {
                return Err(invalid(format!("detached method row {index} is owned by an upstream project")));
            }
            if !detached_callables.insert(method.callable.clone()) {
                return Err(invalid(format!("duplicate detached method callable at row {index}")));
            }
            let recipe = self.constant(method.method_constant.0, "detached method constant")?;
            if !matches!(recipe, ConstantRecipeV1::Method { .. }) {
                return Err(invalid("detached method does not reference a method recipe"));
            }
        }
        for entry in &self.bootstrap.eager_modules {
            let module = self
                .module(&entry.module)
                .ok_or_else(|| invalid("bootstrap references an absent eager module"))?;
            if module.initializer != entry.initializer || !module.eager {
                return Err(invalid("bootstrap eager module disagrees with module row"));
            }
        }
        for module in &self.bootstrap.deferred_modules {
            let row = self.module(module).ok_or_else(|| invalid("bootstrap references an absent deferred module"))?;
            if row.eager {
                return Err(invalid("deferred bootstrap module is marked eager"));
            }
        }

        for (index, eager) in self.bootstrap.eager_modules.iter().enumerate() {
            if self.bootstrap.eager_modules[..index].iter().any(|prior| prior.module == eager.module) {
                return Err(invalid("duplicate eager bootstrap module"));
            }
        }
        for module in &self.modules {
            let in_eager = self.bootstrap.eager_modules.iter().any(|entry| entry.module == module.identity);
            let in_deferred = self.bootstrap.deferred_modules.binary_search(&module.identity).is_ok();
            if in_eager == in_deferred {
                return Err(invalid("each executable module must appear exactly once in the bootstrap plan"));
            }
        }
        for (index, declaration) in self.bootstrap.required_declarations.iter().enumerate() {
            if self.module(&declaration.module).is_none() {
                return Err(invalid(format!("bootstrap declaration requirement {index} references an absent module")));
            }
        }
        for role in &self.bootstrap.native_runtime_roles {
            if self.primordial_roles.binary_search_by(|candidate| candidate.role.cmp(role)).is_err() {
                return Err(invalid("bootstrap references an absent primordial role"));
            }
        }
        Ok(())
    }

    fn validate_constant(&self, index: u32, constant: &ConstantRecipeV1) -> Result<(), ArtifactError> {
        let check = |id: &super::prototype::ConstantId| self.constant(id.0, "constant dependency").map(|_| ());
        match constant {
            ConstantRecipeV1::Character { scalar } if char::from_u32(*scalar).is_none() => {
                return Err(invalid(format!("constant {index} has an invalid Unicode scalar")));
            }
            ConstantRecipeV1::ClosureTemplate {
                prototype,
                module,
                lexical_class,
                super_anchor,
            } => {
                self.prototype(prototype.0, "closure template prototype")?;
                if !self.has_module_or_upstream(module) {
                    return Err(invalid(format!("constant {index} closure template references an absent module")));
                }
                if lexical_class.as_ref().is_some_and(|class| !self.has_class(class)) || super_anchor.as_ref().is_some_and(|class| !self.has_class(class)) {
                    return Err(invalid(format!("constant {index} closure template references an absent class")));
                }
            }
            ConstantRecipeV1::Class { reference } if !self.has_class(reference) => {
                return Err(invalid(format!("constant {index} references an absent class")));
            }
            ConstantRecipeV1::Module { module } if !self.has_module_or_upstream(module) => {
                return Err(invalid(format!("constant {index} references an absent module")));
            }
            ConstantRecipeV1::Method { recipe } => {
                if recipe.holder.as_ref().is_some_and(|class| !self.has_class(class))
                    || recipe.access_owner.as_ref().is_some_and(|class| !self.has_class(class))
                {
                    return Err(invalid(format!("constant {index} method recipe references an absent class")));
                }
                if let super::constant::MethodBodyV1::Closure { template } = &recipe.body {
                    check(template)?;
                }
                for contract in recipe.contracts.iter().flatten() {
                    check(&contract.value)?;
                }
                for attribute in &recipe.attributes {
                    check(attribute)?;
                }
                if let super::constant::MethodBodyV1::Native { anchor } = &recipe.body {
                    self.native_anchor(anchor.0, "method native anchor")?;
                }
            }
            ConstantRecipeV1::DetachedMethodRef { callable } => {
                if !local_projects_are_foreign(self, callable) {
                    return Err(invalid(format!("constant {index} detached-method reference targets this executable's project")));
                }
                telos_common::selector::Selector::try_decode_exact(&callable.selector)
                    .map_err(|error| invalid(format!("constant {index} has an invalid detached-method selector: {error}")))?;
            }
            ConstantRecipeV1::Vector { elements } | ConstantRecipeV1::FrozenArray { elements } => {
                for element in elements {
                    check(element)?;
                }
            }
            ConstantRecipeV1::Tuple {
                positionals,
                labels,
                labeled_values,
            }
            | ConstantRecipeV1::Pack {
                positionals,
                labels,
                labeled_values,
            } => {
                if labels.len() != labeled_values.len() {
                    return Err(invalid("labeled constant shape mismatch"));
                }
                for element in positionals.iter().chain(labeled_values) {
                    check(element)?;
                }
            }
            ConstantRecipeV1::Record { labels, values } => {
                if labels.len() != values.len() {
                    return Err(invalid("record constant shape mismatch"));
                }
                for value in values {
                    check(value)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn prototype(&self, index: u32, kind: &str) -> Result<&PortablePrototypeV1, ArtifactError> {
        self.prototypes
            .get(index as usize)
            .ok_or_else(|| invalid(format!("{kind} reference {index} is out of bounds")))
    }
    fn constant(&self, index: u32, kind: &str) -> Result<&ConstantRecipeV1, ArtifactError> {
        self.constants
            .get(index as usize)
            .ok_or_else(|| invalid(format!("{kind} reference {index} is out of bounds")))
    }
    fn semantic_pool(&self, index: u32, kind: &str) -> Result<&PortableSemanticPoolV1, ArtifactError> {
        self.semantic_pools
            .get(index as usize)
            .ok_or_else(|| invalid(format!("{kind} reference {index} is out of bounds")))
    }
    fn source_map(&self, index: u32, kind: &str) -> Result<&PortableSourceMapV1, ArtifactError> {
        self.source_maps
            .get(index as usize)
            .ok_or_else(|| invalid(format!("{kind} reference {index} is out of bounds")))
    }
    fn native_anchor(&self, index: u32, kind: &str) -> Result<&PortableNativeAnchorV1, ArtifactError> {
        self.native_anchors
            .get(index as usize)
            .ok_or_else(|| invalid(format!("{kind} reference {index} is out of bounds")))
    }

    fn module(&self, identity: &telos_type_meta::identity::StableModuleRef) -> Option<&PortableModuleV1> {
        self.modules
            .binary_search_by(|candidate| candidate.identity.cmp(identity))
            .ok()
            .map(|index| &self.modules[index])
    }

    fn has_class(&self, identity: &super::constant::StableClassRefV1) -> bool {
        self.classes
            .binary_search_by(|candidate| (&candidate.class.declaration, candidate.class.side).cmp(&(&identity.declaration, identity.side)))
            .is_ok()
            || self.primordial_roles.iter().any(|role| &role.class == identity)
            || self.is_upstream(&identity.declaration.module)
    }

    /// Reports whether `module` belongs to a project with no module row in
    /// this image: a package image references its prefix (Universe and earlier
    /// packages) without carrying it, and the installer resolves those
    /// references against the already-installed VM.
    fn is_upstream(&self, module: &telos_type_meta::identity::StableModuleRef) -> bool {
        !self.modules.iter().any(|row| row.identity.project == module.project)
    }

    fn has_module_or_upstream(&self, identity: &telos_type_meta::identity::StableModuleRef) -> bool {
        self.module(identity).is_some() || self.is_upstream(identity)
    }

    fn has_local_class(&self, identity: &super::constant::StableClassRefV1) -> bool {
        self.classes
            .binary_search_by(|candidate| (&candidate.class.declaration, candidate.class.side).cmp(&(&identity.declaration, identity.side)))
            .is_ok()
            || self.primordial_roles.iter().any(|role| &role.class == identity)
    }

    /// Resolves every upstream reference of this package image against the
    /// `prefixes` it is composed over (Universe, then dependency packages).
    ///
    /// Structural validation admits module and class references owned by
    /// projects this image does not carry. Composition closes that gap: each
    /// such module must be a module row of some prefix image, and each such
    /// class must be a class row or primordial role of some prefix image.
    ///
    /// # Errors
    ///
    /// Returns [`ArtifactError`] naming the first upstream reference that no
    /// prefix image provides.
    pub fn validate_upstream_over(&self, prefixes: &[&Self]) -> Result<(), ArtifactError> {
        use super::constant::StableClassRefV1;
        use telos_type_meta::identity::StableModuleRef;
        let module = |identity: &StableModuleRef| -> Result<(), ArtifactError> {
            if self.is_upstream(identity) && !prefixes.iter().any(|prefix| prefix.module(identity).is_some()) {
                return Err(invalid(format!("upstream module {identity:?} is absent from the prefix image")));
            }
            Ok(())
        };
        let class = |identity: &StableClassRefV1| -> Result<(), ArtifactError> {
            if self.is_upstream(&identity.declaration.module) && !prefixes.iter().any(|prefix| prefix.has_local_class(identity)) {
                return Err(invalid(format!("upstream class {identity:?} is absent from the prefix image")));
            }
            Ok(())
        };
        for row in &self.modules {
            for linked in &row.linked_reads {
                match linked {
                    super::module::PortableLinkedReadV1::Module { module: target }
                    | super::module::PortableLinkedReadV1::Binding { module: target, .. }
                    | super::module::PortableLinkedReadV1::StaticConstant { module: target, .. } => module(target)?,
                }
            }
        }
        for row in &self.classes {
            for target in row.superclass.iter().chain(row.metaclass.iter()) {
                class(target)?;
            }
        }
        for anchor in &self.native_anchors {
            if anchor.binding_key.starts_with("universe:trait:") {
                module(&anchor.owner.declaration.module)?;
            } else {
                class(&anchor.owner)?;
            }
        }
        for constant in &self.constants {
            match constant {
                ConstantRecipeV1::ClosureTemplate {
                    module: owner,
                    lexical_class,
                    super_anchor,
                    ..
                } => {
                    module(owner)?;
                    for target in lexical_class.iter().chain(super_anchor.iter()) {
                        class(target)?;
                    }
                }
                ConstantRecipeV1::Class { reference } => class(reference)?,
                ConstantRecipeV1::Module { module: owner } => module(owner)?,
                ConstantRecipeV1::Method { recipe } => {
                    for target in recipe.holder.iter().chain(recipe.access_owner.iter()) {
                        class(target)?;
                    }
                }
                ConstantRecipeV1::DetachedMethodRef { callable } => {
                    let target = stable_callable_module(callable);
                    module(target)?;
                    if !prefixes
                        .iter()
                        .any(|prefix| prefix.detached_methods.iter().any(|row| &row.callable == callable))
                    {
                        return Err(invalid(format!("upstream detached method {callable:?} is absent from the prefix images")));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Resolves every conformance-owner reference in this image's semantic
    /// pools against `admitted`, the conformance implementations published by
    /// the composed world: each admitted generation contributes its conformance
    /// heads, witness plans and derived rules.
    ///
    /// Witness selections, derived-conditional selections, trait invocation
    /// sources and conformance-owned callables name their owner by stable
    /// identity alone. A reference that no admitted generation publishes as a
    /// conformance is rejected here, before installation has to resolve it.
    ///
    /// # Errors
    ///
    /// Returns [`ArtifactError`] naming the first conformance owner that
    /// `admitted` does not contain.
    pub fn validate_conformance_owners_over(&self, admitted: &BTreeSet<StableImplRef>) -> Result<(), ArtifactError> {
        for pool in &self.semantic_pools {
            for environment in &pool.call_environments {
                check_callable_owner(&environment.callable, admitted)?;
                for slot in &environment.conformance_slots {
                    check_conformance_slot_owner(slot, admitted)?;
                }
            }
            for target in &pool.associated_targets {
                check_invocation_target_owner(target, admitted)?;
            }
            for descriptor in &pool.family_descriptors {
                for entry in &descriptor.entries {
                    check_family_target_owner(&entry.target, admitted)?;
                }
            }
            for candidates in &pool.family_candidate_sets {
                for candidate in &candidates.candidates {
                    if let Some(target) = &candidate.target {
                        check_invocation_target_owner(target, admitted)?;
                    }
                }
            }
            for invocation in &pool.trait_invocations {
                check_conformance_owner(&invocation.source_impl, admitted)?;
                check_trait_selection_owner(&invocation.selection, admitted)?;
                for target in &invocation.requirement_targets {
                    check_trait_selection_owner(&target.target, admitted)?;
                }
                for antecedent in &invocation.antecedent_slots {
                    check_trait_selection_owner(&antecedent.target, admitted)?;
                }
            }
            for pack in &pool.existential_packs {
                for alt in &pack.alternatives {
                    for view in &alt.evidence.views {
                        for slot in &view.slots {
                            check_conformance_slot_owner(&slot.recipe, admitted)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

fn decode_inner(
    bytes: &[u8],
    common: &ValidationLimits,
    caps: &ExecutableImageLimitsV1,
    budget: &mut AllocationBudget,
) -> Result<ExecutableImageV1, ArtifactError> {
    let mut limits = *common;
    limits.max_modules = limits.max_modules.min(caps.max_modules);
    limits.max_semantic_entries_per_family = limits.max_semantic_entries_per_family.min(caps.max_total_semantic_rows);
    let mut input = Decode {
        reader: BinaryReader::new(bytes),
        limits,
        allocations: budget,
        items_left: caps.max_total_items,
        depth: 0,
        semantic_world_schema: None,
    };
    let schema = input.reader.read_u32()?;
    if !matches!(
        schema,
        EXECUTABLE_SCHEMA_V1
            | EXECUTABLE_SCHEMA_V2
            | EXECUTABLE_SCHEMA_V3
            | EXECUTABLE_SCHEMA_V4
            | EXECUTABLE_SCHEMA_V5
            | EXECUTABLE_SCHEMA_V6
            | EXECUTABLE_SCHEMA_V7
            | EXECUTABLE_SCHEMA_V8
            | EXECUTABLE_SCHEMA_V9
            | EXECUTABLE_SCHEMA_V10
            | EXECUTABLE_SCHEMA_V11
            | EXECUTABLE_SCHEMA_V12
            | EXECUTABLE_SCHEMA_V13
            | EXECUTABLE_SCHEMA_V14
            | super::EXECUTABLE_SCHEMA_V15
            | super::EXECUTABLE_SCHEMA_V16
            | super::EXECUTABLE_SCHEMA_V17
            | super::EXECUTABLE_SCHEMA_V18
            | super::EXECUTABLE_SCHEMA_V19
            | super::EXECUTABLE_SCHEMA_V20
            | super::EXECUTABLE_SCHEMA_V21
            | super::EXECUTABLE_SCHEMA_V22
            | super::EXECUTABLE_SCHEMA_V23
            | super::EXECUTABLE_SCHEMA_V24
            | super::EXECUTABLE_SCHEMA_V25
            | super::EXECUTABLE_SCHEMA_V26
            | super::EXECUTABLE_SCHEMA_V27
            | super::EXECUTABLE_SCHEMA_V28
            | super::EXECUTABLE_SCHEMA_V29
            | super::EXECUTABLE_SCHEMA_V30
            | super::EXECUTABLE_SCHEMA_V31
            | super::EXECUTABLE_SCHEMA_V32
            | super::EXECUTABLE_SCHEMA_V33
            | super::EXECUTABLE_SCHEMA_V34
            | super::EXECUTABLE_SCHEMA_V35
            | super::EXECUTABLE_SCHEMA_V36
            | super::EXECUTABLE_SCHEMA_V37
            | super::EXECUTABLE_SCHEMA_V38
            | super::EXECUTABLE_SCHEMA_V39
            | super::EXECUTABLE_SCHEMA_V40
            | super::EXECUTABLE_SCHEMA_V41
            | super::EXECUTABLE_SCHEMA_V42
            | super::EXECUTABLE_SCHEMA_V43
            | super::EXECUTABLE_SCHEMA_V44
            | super::EXECUTABLE_SCHEMA_V45
            | super::EXECUTABLE_SCHEMA_V46
            | super::EXECUTABLE_SCHEMA_V47
            | super::EXECUTABLE_SCHEMA_V48
            | super::EXECUTABLE_SCHEMA_V49
            | super::EXECUTABLE_SCHEMA_V50
            | super::EXECUTABLE_SCHEMA_V51
            | super::EXECUTABLE_SCHEMA_V52
            | super::EXECUTABLE_SCHEMA_V53
    ) {
        return Err(CodecError::CorruptedData(format!("unsupported executable image schema {schema}")).into());
    }
    let compatibility = ExecutableCompatibilityV1::read(&mut input)?;
    if compatibility.executable_schema != schema {
        return Err(CodecError::CorruptedData(format!(
            "executable image schema {schema} disagrees with compatibility schema {}",
            compatibility.executable_schema
        ))
        .into());
    }
    let modules = read_vec_with_cap::<PortableModuleV1>(&mut input, caps.max_modules, "executable modules")?;

    let prototype_count = read_count(&mut input.reader, caps.max_prototypes, "executable prototypes")?;
    debit_items(&mut input, prototype_count, "executable prototypes")?;
    let mut prototypes = input.allocations.vector(prototype_count)?;
    let mut instruction_count = 0usize;
    let mut case_trait_site_count = 0usize;
    let mut case_provenance_anchor_count = 0usize;
    for _ in 0..prototype_count {
        let row_len = read_count(
            &mut input.reader,
            common.max_decoded_section_bytes.min(usize::MAX as u64) as usize,
            "prototype bytes",
        )?;
        let row_bytes = input.reader.read_slice(row_len)?;
        let mut row_caps = caps.prototypes;
        row_caps.max_code = row_caps.max_code.min(caps.max_total_instructions.saturating_sub(instruction_count));
        row_caps.max_case_trait_sites = row_caps
            .max_case_trait_sites
            .min(caps.max_total_case_trait_sites.saturating_sub(case_trait_site_count));
        row_caps.max_case_provenance_anchors = row_caps
            .max_case_provenance_anchors
            .min(caps.max_total_case_provenance_anchors.saturating_sub(case_provenance_anchor_count));
        let row = PortablePrototypeV1::decode_for_schema(row_bytes, common, &row_caps, input.allocations, schema)?;
        instruction_count = instruction_count
            .checked_add(row.code.len())
            .ok_or_else(|| invalid("total executable instruction count overflow"))?;
        check_count(instruction_count, caps.max_total_instructions, "total executable instructions")?;
        case_trait_site_count = case_trait_site_count
            .checked_add(row.case_trait_sites.len())
            .ok_or_else(|| invalid("total executable case-trait site count overflow"))?;
        check_count(case_trait_site_count, caps.max_total_case_trait_sites, "total executable case-trait sites")?;
        case_provenance_anchor_count = case_provenance_anchor_count
            .checked_add(row.case_provenance_anchors.len())
            .ok_or_else(|| invalid("total executable case-provenance anchor count overflow"))?;
        check_count(
            case_provenance_anchor_count,
            caps.max_total_case_provenance_anchors,
            "total executable case-provenance anchors",
        )?;
        prototypes.push(row);
    }

    let constants = read_vec_with_cap::<ConstantRecipeV1>(&mut input, caps.max_constants, "executable constants")?;

    // Semantic pools have both a per-family limit and a cumulative row limit.
    // Temporarily debit their complete nested graph from that tighter counter,
    // then return the consumed items to the image-wide ledger.
    let image_items_left = input.items_left;
    let semantic_items_left = image_items_left.min(caps.max_total_semantic_rows);
    input.items_left = semantic_items_left;
    let semantic_pools = if schema < EXECUTABLE_SCHEMA_V3 {
        read_legacy_semantic_pools(&mut input, caps.max_semantic_pools)?
    } else if schema < EXECUTABLE_SCHEMA_V8 {
        read_vec_with_cap::<PortableSemanticPoolPreReifiedV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else if schema < EXECUTABLE_SCHEMA_V9 {
        read_vec_with_cap::<PortableSemanticPoolPreExactValueTypesV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else if schema < EXECUTABLE_SCHEMA_V11 {
        read_vec_with_cap::<PortableSemanticPoolPreProxyCreationV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else if schema < EXECUTABLE_SCHEMA_V12 {
        read_vec_with_cap::<PortableSemanticPoolPreSurfaceTestsV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else if schema < EXECUTABLE_SCHEMA_V13 {
        read_vec_with_cap::<PortableSemanticPoolPreVariantConstructionsV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else if schema < super::EXECUTABLE_SCHEMA_V16 {
        read_vec_with_cap::<PortableSemanticPoolPreAcquisitionV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else if schema < super::EXECUTABLE_SCHEMA_V17 {
        read_vec_with_cap::<PortableSemanticPoolPreTraitFamiliesV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else if schema < super::EXECUTABLE_SCHEMA_V19 {
        read_vec_with_cap::<PortableSemanticPoolPreGeneralizedFamiliesV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else if schema < super::EXECUTABLE_SCHEMA_V21 {
        read_vec_with_cap::<PortableSemanticPoolPreFamilyRestrictionV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else if schema < super::EXECUTABLE_SCHEMA_V22 {
        read_vec_with_cap::<PortableSemanticPoolPreRuntimeTestCarrierV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else if schema < super::EXECUTABLE_SCHEMA_V37 {
        read_vec_with_cap::<PortableSemanticPoolPreRuntimeIntrinsicsV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else if schema < super::EXECUTABLE_SCHEMA_V38 {
        read_vec_with_cap::<PortableSemanticPoolPreWrapperCertificatesV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else if schema < super::EXECUTABLE_SCHEMA_V49 {
        read_vec_with_cap::<PortableSemanticPoolPreConsoleIntrinsicsV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else if schema < super::EXECUTABLE_SCHEMA_V51 {
        read_vec_with_cap::<PortableSemanticPoolPreCheckedExistentialPacksV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else if schema < super::EXECUTABLE_SCHEMA_V53 {
        read_vec_with_cap::<PortableSemanticPoolPreTraitCallSelectorsV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
            .into_iter()
            .map(Into::into)
            .collect()
    } else {
        read_vec_with_cap::<PortableSemanticPoolV1>(&mut input, caps.max_semantic_pools, "executable semantic pools")?
    };
    let semantic_items_used = semantic_items_left - input.items_left;
    input.items_left = image_items_left
        .checked_sub(semantic_items_used)
        .ok_or_else(|| invalid("executable semantic item budget underflow"))?;

    let classes = read_class_recipes(&mut input, schema, caps.max_classes)?;
    let native_anchors = read_vec_with_cap::<PortableNativeAnchorV1>(&mut input, caps.max_native_anchors, "native anchors")?;
    let primordial_roles = read_vec_with_cap::<PrimordialRoleV1>(&mut input, caps.max_primordial_roles, "primordial roles")?;
    let source_maps = read_vec_with_cap::<PortableSourceMapV1>(&mut input, caps.max_source_maps, "source maps")?;
    let detached_methods = read_vec_with_cap::<PortableDetachedMethodV1>(&mut input, caps.max_detached_methods, "detached methods")?;
    let bootstrap = read_bootstrap(&mut input, caps)?;
    if input.reader.has_remaining() {
        return Err(CodecError::CorruptedData("trailing executable image bytes".into()).into());
    }
    let image = ExecutableImageV1 {
        compatibility,
        modules,
        prototypes,
        constants,
        semantic_pools,
        classes,
        native_anchors,
        primordial_roles,
        source_maps,
        detached_methods,
        bootstrap,
    };
    image.validate_structure_inner(caps, Some(input.allocations))?;
    Ok(image)
}

/// Shared Tuple recipe validation for executable and ATTRIBUTES pools.
/// Decode scratch is charged to the caller's allocation transaction.
pub fn validate_tuple_type_recipes(recipes: &[PortableTypeRecipeV1], mut allocations: Option<&mut AllocationBudget>) -> Result<(), ArtifactError> {
    use crate::executable::semantic::PortableTupleRemainderV1 as R;
    for recipe in recipes {
        let elements = match recipe {
            PortableTypeRecipeV1::TupleLabeled { elements } => elements,
            PortableTypeRecipeV1::OpenTuple {
                elements,
                positional_remainder,
                labeled_remainder,
            } => {
                if matches!(positional_remainder, R::Closed) && matches!(labeled_remainder, R::Closed) {
                    return Err(invalid("noncanonical closed OpenTuple recipe"));
                }
                for tail in [positional_remainder, labeled_remainder] {
                    if let R::Typed { ty } = tail {
                        check_type_ref(ty, recipes.len())?;
                        if matches!(&recipes[ty.0 as usize], PortableTypeRecipeV1::Special { name } if name == "Never") {
                            return Err(invalid("noncanonical literal Never Tuple recipe tail"));
                        }
                    }
                }
                elements
            }
            _ => continue,
        };
        u32::try_from(elements.len()).map_err(|_| invalid("Tuple recipe exceeds coordinate capacity"))?;
        let count = elements.iter().filter(|e| e.label.is_some()).count();
        let mut labels = if let Some(budget) = allocations.as_deref_mut() {
            budget.vector::<&str>(count)?
        } else {
            let mut labels = Vec::new();
            labels
                .try_reserve_exact(count)
                .map_err(|_| invalid("Tuple recipe label validation allocation failed"))?;
            labels
        };
        for element in elements {
            check_type_ref(&element.ty, recipes.len())?;
            match element.label.as_deref() {
                Some(label) => labels.push(label),
                None if labels.is_empty() => {}
                None => return Err(invalid("positional Tuple recipe element after labeled element")),
            }
        }
        labels.sort_unstable();
        if labels.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(invalid("duplicate Tuple recipe label"));
        }
    }
    Ok(())
}

fn read_vec_with_cap<T: Wire>(input: &mut Decode<'_>, limit: usize, item: &'static str) -> Result<Vec<T>, ArtifactError> {
    input.nested(|input| {
        let count = read_count(&mut input.reader, limit, item)?;
        debit_items(input, count, item)?;
        let mut rows = input.allocations.vector::<T>(count)?;
        for _ in 0..count {
            rows.push(T::read(input)?);
        }
        Ok(rows)
    })
}

fn read_class_recipes(input: &mut Decode<'_>, schema: u32, limit: usize) -> Result<Vec<PortableClassRecipeV2>, ArtifactError> {
    if schema >= EXECUTABLE_SCHEMA_V5 {
        return read_vec_with_cap::<PortableClassRecipeV2>(input, limit, "executable classes");
    }

    input.nested(|input| {
        let count = read_count(&mut input.reader, limit, "executable classes")?;
        debit_items(input, count, "executable classes")?;
        let mut rows = input.allocations.vector::<PortableClassRecipeV2>(count)?;
        for _ in 0..count {
            rows.push(PortableClassRecipeV1::read(input)?.into());
        }
        Ok(rows)
    })
}

fn write_legacy_semantic_pools(pools: &[PortableSemanticPoolV1], out: &mut BinaryWriter) -> Result<(), ArtifactError> {
    let legacy = pools
        .iter()
        .map(PortableSemanticPoolPreExistentialV1::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    legacy.write(out)
}

fn read_legacy_semantic_pools(input: &mut Decode<'_>, limit: usize) -> Result<Vec<PortableSemanticPoolV1>, ArtifactError> {
    read_vec_with_cap::<PortableSemanticPoolPreExistentialV1>(input, limit, "executable semantic pools")
        .map(|pools| pools.into_iter().map(Into::into).collect())
}

fn read_bootstrap(input: &mut Decode<'_>, caps: &ExecutableImageLimitsV1) -> Result<PortableBootstrapPlanV1, ArtifactError> {
    input.nested(|input| {
        Ok(PortableBootstrapPlanV1 {
            native_runtime_roles: read_vec_with_cap(input, caps.max_primordial_roles, "bootstrap native roles")?,
            eager_modules: read_vec_with_cap(input, caps.max_modules, "eager bootstrap modules")?,
            deferred_modules: read_vec_with_cap(input, caps.max_modules, "deferred bootstrap modules")?,
            required_declarations: read_vec_with_cap(input, caps.max_total_semantic_rows, "bootstrap declarations")?,
        })
    })
}

fn debit_items(input: &mut Decode<'_>, count: usize, item: &'static str) -> Result<(), ArtifactError> {
    if count > input.items_left {
        return Err(CodecError::LimitExceeded {
            item,
            count,
            limit: input.items_left,
        }
        .into());
    }
    input.items_left -= count;
    Ok(())
}

fn put_count(count: usize, out: &mut BinaryWriter, item: &'static str) -> Result<(), ArtifactError> {
    out.write_u32(u32::try_from(count).map_err(|_| invalid(format!("{item} exceeds wire u32")))?);
    Ok(())
}

fn read_count(reader: &mut BinaryReader<'_>, limit: usize, item: &'static str) -> Result<usize, ArtifactError> {
    let count = reader.read_u32()? as usize;
    check_count(count, limit, item)?;
    Ok(count)
}

fn check_count(count: usize, limit: usize, item: &'static str) -> Result<(), ArtifactError> {
    if count > limit {
        return Err(CodecError::LimitExceeded { item, count, limit }.into());
    }
    Ok(())
}

fn require_strict_order<T: Ord>(values: impl Iterator<Item = T>, item: &'static str) -> Result<(), ArtifactError> {
    let mut previous: Option<T> = None;
    for value in values {
        if previous.as_ref().is_some_and(|candidate| candidate >= &value) {
            return Err(invalid(format!("{item} must be strictly ordered")));
        }
        previous = Some(value);
    }
    Ok(())
}

fn validate_data_construction_shapes(pools: &[PortableSemanticPoolV1], allocations: Option<&mut AllocationBudget>) -> Result<(), ArtifactError> {
    let max_components = pools
        .iter()
        .flat_map(|pool| pool.data_constructions.iter())
        .map(|construction| construction.layout.components.len())
        .max()
        .unwrap_or(0);
    let mut seen = match allocations {
        Some(budget) => budget.vector::<u8>(max_components)?,
        None => try_scratch_vec::<u8>(max_components)?,
    };
    seen.resize(max_components, 0);

    for construction in pools.iter().flat_map(|pool| pool.data_constructions.iter()) {
        let component_count = construction.layout.components.len();
        if construction
            .layout
            .components
            .iter()
            .enumerate()
            .any(|(index, component)| component.logical_index != index as u32)
        {
            return Err(invalid("data construction layout logical indexes must be canonical dense 0..N"));
        }
        // Constructor arity and materialized component count diverge when a
        // declared expansion unfolds into several physical product slots. Each
        // source argument still names one unique product component, but expanded
        // slots are intentionally not represented by additional source
        // arguments here.
        seen[..component_count].fill(0);
        for &slot in &construction.argument_to_component {
            let slot = slot as usize;
            if slot >= component_count || seen[slot] != 0 {
                return Err(invalid("data construction argument map must contain unique in-range product components"));
            }
            seen[slot] = 1;
        }

        seen[..component_count].fill(0);
        for &slot in &construction.component_to_logical {
            let slot = slot as usize;
            if slot >= component_count || seen[slot] != 0 {
                return Err(invalid("data construction fixed-component map must contain unique in-range logical slots"));
            }
            seen[slot] = 1;
        }
    }
    Ok(())
}

fn reject_constant_cycles(constants: &[ConstantRecipeV1], mut allocations: Option<&mut AllocationBudget>) -> Result<(), ArtifactError> {
    #[derive(Clone, Copy)]
    struct Frame {
        constant: usize,
        next_edge: usize,
    }

    let mut state = match allocations.as_deref_mut() {
        Some(budget) => budget.vector::<u8>(constants.len())?,
        None => try_scratch_vec::<u8>(constants.len())?,
    };
    state.resize(constants.len(), 0);
    let mut stack = match allocations {
        Some(budget) => budget.vector::<Frame>(constants.len())?,
        None => try_scratch_vec::<Frame>(constants.len())?,
    };

    for root in 0..constants.len() {
        if state[root] != 0 {
            continue;
        }
        state[root] = 1;
        stack.push(Frame { constant: root, next_edge: 0 });
        while let Some(frame) = stack.last_mut() {
            let edge_count = constant_dependency_count(&constants[frame.constant])?;
            if frame.next_edge == edge_count {
                state[frame.constant] = 2;
                stack.pop();
                continue;
            }
            let edge = constant_dependency_at(&constants[frame.constant], frame.next_edge)
                .ok_or_else(|| invalid("executable constant dependency census is inconsistent"))?;
            frame.next_edge += 1;
            let child = edge.0 as usize;
            match state.get(child).copied() {
                Some(1) => return Err(invalid("executable constant graph contains a cycle")),
                Some(2) => {}
                Some(0) => {
                    state[child] = 1;
                    stack.push(Frame { constant: child, next_edge: 0 });
                }
                Some(_) => return Err(invalid("executable constant graph traversal state is invalid")),
                None => return Err(invalid("executable constant reference is out of bounds")),
            }
        }
    }
    Ok(())
}

fn try_scratch_vec<T>(count: usize) -> Result<Vec<T>, ArtifactError> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(count)
        .map_err(|_| telos_type_meta::allocation::AllocationError::Failed)?;
    Ok(values)
}

fn constant_dependency_count(constant: &ConstantRecipeV1) -> Result<usize, ArtifactError> {
    let count = match constant {
        ConstantRecipeV1::Method { recipe } => {
            let closure = usize::from(matches!(&recipe.body, super::constant::MethodBodyV1::Closure { .. }));
            let contracts = recipe.contracts.as_ref().map_or(0, Vec::len);
            closure
                .checked_add(contracts)
                .and_then(|count| count.checked_add(recipe.attributes.len()))
                .ok_or_else(|| invalid("constant dependency count overflow"))?
        }
        ConstantRecipeV1::Vector { elements } | ConstantRecipeV1::FrozenArray { elements } => elements.len(),
        ConstantRecipeV1::Tuple {
            positionals, labeled_values, ..
        }
        | ConstantRecipeV1::Pack {
            positionals, labeled_values, ..
        } => positionals
            .len()
            .checked_add(labeled_values.len())
            .ok_or_else(|| invalid("constant dependency count overflow"))?,
        ConstantRecipeV1::Record { values, .. } => values.len(),
        _ => 0,
    };
    Ok(count)
}

fn constant_dependency_at(constant: &ConstantRecipeV1, index: usize) -> Option<&super::prototype::ConstantId> {
    match constant {
        ConstantRecipeV1::Method { recipe } => {
            if let super::constant::MethodBodyV1::Closure { template } = &recipe.body {
                if index == 0 {
                    return Some(template);
                }
                let index = index - 1;
                if let Some(contracts) = &recipe.contracts {
                    if let Some(contract) = contracts.get(index) {
                        return Some(&contract.value);
                    }
                    let index = index - contracts.len();
                    return recipe.attributes.get(index);
                }
                return recipe.attributes.get(index);
            }
            if let Some(contracts) = &recipe.contracts {
                if let Some(contract) = contracts.get(index) {
                    return Some(&contract.value);
                }
                return recipe.attributes.get(index - contracts.len());
            }
            recipe.attributes.get(index)
        }
        ConstantRecipeV1::Vector { elements } | ConstantRecipeV1::FrozenArray { elements } => elements.get(index),
        ConstantRecipeV1::Tuple {
            positionals, labeled_values, ..
        }
        | ConstantRecipeV1::Pack {
            positionals, labeled_values, ..
        } => {
            if index < positionals.len() {
                positionals.get(index)
            } else {
                labeled_values.get(index - positionals.len())
            }
        }
        ConstantRecipeV1::Record { values, .. } => values.get(index),
        _ => None,
    }
}

fn invalid(message: impl Into<String>) -> ArtifactError {
    ArtifactError::LimitExceeded(message.into())
}

fn stable_callable_module(callable: &telos_type_meta::identity::StableCallableRef) -> &telos_type_meta::identity::StableModuleRef {
    use telos_type_meta::identity::StableCallableOwnerRef;
    match &callable.owner {
        StableCallableOwnerRef::Declaration(declaration) => &declaration.module,
        StableCallableOwnerRef::Variant(variant) => &variant.owner.module,
        StableCallableOwnerRef::Conformance(implementation) => &implementation.module,
    }
}

fn local_projects_are_foreign(image: &ExecutableImageV1, callable: &telos_type_meta::identity::StableCallableRef) -> bool {
    let owner_project = &stable_callable_module(callable).project;
    !image.modules.iter().any(|module| &module.identity.project == owner_project)
}

impl PortableSemanticPoolV1 {
    fn row_count(&self) -> Option<usize> {
        let mut rows = [
            self.type_recipes.len(),
            self.kind_recipes.len(),
            self.enum_specs.len(),
            self.variant_targets.len(),
            self.data_specs.len(),
            self.data_targets.len(),
            self.data_constructions.len(),
            self.anonymous_products.len(),
            self.call_environments.len(),
            self.associated_targets.len(),
            self.family_descriptors.len(),
            self.conditional_families.len(),
            self.acquired_families.len(),
            self.family_operations.len(),
            self.family_candidate_sets.len(),
            self.trait_invocations.len(),
            self.trait_requirement_invocations.len(),
            self.existential_requirement_invocations.len(),
            self.existential_packs.len(),
            self.checked_existential_packs.len(),
            self.trait_call_selectors.len(),
            self.type_parameter_class_receivers.len(),
            self.type_tests.len(),
            self.runtime_test_carriers.len(),
            self.exact_value_types.len(),
            self.proxy_creation_specs.len(),
            self.family_restriction_specs.len(),
            self.type_test_surfaces.len(),
            self.runtime_intrinsics.len(),
            self.runtime_intrinsic_wrapper_certificates.len(),
        ]
        .into_iter()
        .try_fold(0usize, usize::checked_add)?;
        let mut add = |count: usize| -> Option<()> {
            rows = rows.checked_add(count)?;
            Some(())
        };
        for recipe in &self.type_recipes {
            match recipe {
                PortableTypeRecipeV1::Applied { arguments, .. } => add(arguments.len())?,
                PortableTypeRecipeV1::Tuple { elements } | PortableTypeRecipeV1::Union { members: elements } => add(elements.len())?,
                PortableTypeRecipeV1::Record { labels, values } => {
                    add(labels.len())?;
                    add(values.len())?;
                }
                PortableTypeRecipeV1::Pack { positionals, labels, labeled } => {
                    add(positionals.len())?;
                    add(labels.len())?;
                    add(labeled.len())?;
                }
                PortableTypeRecipeV1::TupleLabeled { elements } => add(elements.len())?,
                PortableTypeRecipeV1::OpenTuple { elements, .. } => {
                    add(elements.len())?;
                    add(2)?;
                }
                PortableTypeRecipeV1::RecordKeys { fields } => add(fields.len())?,
                PortableTypeRecipeV1::Callable { parameters, .. } => add(parameters.len())?,
                PortableTypeRecipeV1::CallableExact { parameters, .. } => add(parameters.len())?,
                PortableTypeRecipeV1::CallableContract { parameters, .. } => add(parameters.len())?,
                PortableTypeRecipeV1::TypeLambda { parameters, .. } => add(parameters.len())?,
                PortableTypeRecipeV1::TypePack { elements } => add(elements.len())?,
                PortableTypeRecipeV1::LabeledTypePack { labels, elements } => {
                    add(labels.len())?;
                    add(elements.len())?;
                }
                PortableTypeRecipeV1::CompleteTypePack { .. } => {}
                PortableTypeRecipeV1::AppliedStatic { arguments, .. } => {
                    add(arguments.len())?;
                    for argument in arguments {
                        if let PortableStaticTypeArgumentV1::RecordRow { fields, .. } = argument {
                            add(fields.len())?;
                        }
                    }
                }
                _ => {}
            }
        }
        for kind in &self.kind_recipes {
            if let PortableKindRecipeV1::Arrow { parameters, .. } = kind {
                add(parameters.len())?;
            }
        }
        for spec in &self.enum_specs {
            add(spec.variants.len())?;
            for variant in &spec.variants {
                add(variant.fields.len())?;
                if let Some(layout) = &variant.layout {
                    add(layout.components.len())?;
                }
            }
        }
        for spec in &self.data_specs {
            add(spec.components.len())?;
            if let Some(layout) = &spec.layout {
                add(layout.components.len())?;
            }
        }
        for construction in &self.data_constructions {
            add(construction.argument_to_component.len())?;
            add(construction.component_to_logical.len())?;
            add(construction.layout.components.len())?;
        }
        for product in &self.anonymous_products {
            add(product.layout.components.len())?;
            match &product.kind {
                PortableAnonymousProductKindV1::Tuple { labels, .. } | PortableAnonymousProductKindV1::Pack { labels, .. } => add(labels.len())?,
                PortableAnonymousProductKindV1::Record {
                    logical_keys,
                    source_to_logical,
                } => {
                    add(logical_keys.len())?;
                    add(source_to_logical.len())?;
                }
            }
        }
        for environment in &self.call_environments {
            add(environment.bindings.len())?;
            add(environment.conformance_slots.len())?;
            for slot in &environment.conformance_slots {
                add(conformance_slot_rows(slot)?)?;
            }
        }
        for descriptor in &self.family_descriptors {
            add(descriptor.entries.len())?;
        }
        for family in &self.conditional_families {
            add(family.entries.len())?;
        }
        for family in &self.acquired_families {
            add(family.members.len())?;
        }
        add(self.trait_family_members.len())?;
        add(self.assumed_family_members.len())?;
        add(self.existential_family_members.len())?;
        for operation in &self.family_operations {
            add(operation.slots.len())?;
        }
        for set in &self.family_candidate_sets {
            add(set.candidates.len())?;
        }
        for invocation in &self.trait_invocations {
            add(invocation.requirement_slots.len())?;
            add(invocation.requirement_targets.len())?;
            add(invocation.antecedent_slots.len())?;
            add(invocation.type_bindings.len())?;
        }
        for restriction in &self.family_restriction_specs {
            add(restriction.domains.len())?;
        }
        for pack in &self.existential_packs {
            add(pack.alternatives.len())?;
            for alt in &pack.alternatives {
                add(alt.evidence.views.len())?;
                for view in &alt.evidence.views {
                    add(view.slots.len())?;
                    for slot in &view.slots {
                        add(conformance_slot_rows(&slot.recipe)?)?;
                    }
                }
            }
        }
        Some(rows)
    }

    fn validate_references(&self, constant_len: usize) -> Result<(), ArtifactError> {
        let type_len = self.type_recipes.len();
        let kind_len = self.kind_recipes.len();
        let env_len = self.call_environments.len();
        let construction_len = self.data_constructions.len();
        for (index, cert) in self.runtime_intrinsic_wrapper_certificates.iter().enumerate() {
            if self.runtime_intrinsic_wrapper_certificates[..index].iter().any(|prior| prior == cert) {
                return Err(invalid("duplicate runtime-intrinsic wrapper certificate row"));
            }
        }
        for site in &self.runtime_intrinsics {
            if let crate::executable::semantic::PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper { certificate } = site.authority
                && (certificate.0 as usize) >= self.runtime_intrinsic_wrapper_certificates.len()
            {
                return Err(invalid(format!(
                    "runtime-intrinsic wrapper certificate {} out of bounds (len {})",
                    certificate.0,
                    self.runtime_intrinsic_wrapper_certificates.len()
                )));
            }
        }
        for recipe in &self.type_recipes {
            match recipe {
                PortableTypeRecipeV1::Applied { origin, arguments } => {
                    check_type_ref(origin, type_len)?;
                    for argument in arguments {
                        check_type_ref(argument, type_len)?;
                    }
                }
                PortableTypeRecipeV1::Tuple { elements } | PortableTypeRecipeV1::Union { members: elements } => {
                    for element in elements {
                        check_type_ref(element, type_len)?;
                    }
                }
                PortableTypeRecipeV1::Record { labels, values } => {
                    if labels.len() != values.len() {
                        return Err(invalid("semantic record recipe shape mismatch"));
                    }
                    for value in values {
                        check_type_ref(value, type_len)?;
                    }
                }
                PortableTypeRecipeV1::Pack { positionals, labels, labeled } => {
                    if labels.len() != labeled.len() {
                        return Err(invalid("semantic pack recipe shape mismatch"));
                    }
                    for value in positionals.iter().chain(labeled) {
                        check_type_ref(value, type_len)?;
                    }
                }
                // Checked by validate_tuple_type_recipes before this walk.
                PortableTypeRecipeV1::TupleLabeled { .. } | PortableTypeRecipeV1::OpenTuple { .. } => {}
                PortableTypeRecipeV1::RecordKeys { fields } => {
                    for field in fields {
                        check_type_ref(&field.ty, type_len)?;
                    }
                }
                PortableTypeRecipeV1::Callable { parameters, return_type } => {
                    check_type_ref(return_type, type_len)?;
                    for parameter in parameters {
                        check_type_ref(&parameter.ty, type_len)?;
                    }
                }
                PortableTypeRecipeV1::CallableExact { parameters, return_type } => {
                    check_type_ref(return_type, type_len)?;
                    for parameter in parameters {
                        check_type_ref(&parameter.ty, type_len)?;
                    }
                }
                PortableTypeRecipeV1::CallableContract { parameters, return_type } => {
                    check_type_ref(return_type, type_len)?;
                    for parameter in parameters {
                        check_type_ref(&parameter.ty, type_len)?;
                        if matches!(parameter.rest_mode, PortableRestModeV1::None) && parameter.rest_value.is_some() {
                            return Err(invalid("fixed callable recipe parameter cannot have a rest value role"));
                        }
                    }
                    if !parameters.iter().any(|parameter| parameter.rest_value.is_some()) {
                        return Err(invalid("contract callable recipe has no rest value role"));
                    }
                }
                PortableTypeRecipeV1::TypeLambda { parameters, body } => {
                    check_type_ref(body, type_len)?;
                    for parameter in parameters {
                        check_kind_ref(&parameter.kind, kind_len)?;
                    }
                }
                PortableTypeRecipeV1::AppliedStatic { origin, arguments } => {
                    check_type_ref(origin, type_len)?;
                    for argument in arguments {
                        match argument {
                            PortableStaticTypeArgumentV1::Term { ty } => check_type_ref(ty, type_len)?,
                            PortableStaticTypeArgumentV1::RecordRow { fields, .. } => {
                                for field in fields {
                                    check_type_ref(&field.ty, type_len)?;
                                }
                            }
                            PortableStaticTypeArgumentV1::DynamicType
                            | PortableStaticTypeArgumentV1::ValueParameter { .. }
                            | PortableStaticTypeArgumentV1::Value { .. } => {}
                        }
                    }
                }
                _ => {}
            }
        }
        for recipe in &self.kind_recipes {
            if let PortableKindRecipeV1::Arrow { parameters, result } = recipe {
                check_kind_ref(result, kind_len)?;
                for parameter in parameters {
                    check_kind_ref(parameter, kind_len)?;
                }
            }
        }
        for construction in &self.data_constructions {
            check_runtime_type_recipe(&construction.type_recipe, type_len)?;
        }
        for product in &self.anonymous_products {
            check_runtime_type_recipe(&product.type_recipe, type_len)?;
        }
        for pack in &self.checked_existential_packs {
            check_runtime_type_recipe(&pack.target, type_len)?;
        }
        for test in &self.type_tests {
            check_runtime_type_recipe(&test.target, type_len)?;
        }
        for carrier in &self.runtime_test_carriers {
            check_runtime_type_recipe(&carrier.bound, type_len)?;
            if let Some(result_carrier) = &carrier.result_carrier {
                check_runtime_type_recipe(result_carrier, type_len)?;
            }
        }
        for recipe in &self.exact_value_types {
            check_runtime_type_recipe(recipe, type_len)?;
        }
        for spec in &self.type_test_surfaces {
            spec.for_each_runtime_type_recipe(&mut |recipe| check_runtime_type_recipe(recipe, type_len))?;
        }
        for construction in &self.variant_constructions {
            check_runtime_type_recipe(&construction.type_recipe, type_len)?;
        }
        for target in &self.associated_targets {
            check_invocation_target(target, construction_len)?;
        }
        for descriptor in &self.family_descriptors {
            for entry in &descriptor.entries {
                check_family_target(&entry.target, construction_len, &self.variant_constructions)?;
            }
        }
        for candidates in &self.family_candidate_sets {
            for candidate in &candidates.candidates {
                if let Some(target) = &candidate.target {
                    check_invocation_target(target, construction_len)?;
                }
            }
        }
        for family in &self.conditional_families {
            for entry in &family.entries {
                if let Some(environment) = entry.call_environment {
                    check_env_ref(environment, env_len)?;
                }
                check_constant_ref(entry.fallback_method, constant_len)?;
            }
        }
        for family in &self.acquired_families {
            if family.conditional.is_some_and(|index| index as usize >= self.conditional_families.len()) {
                return Err(invalid("acquired Family conditional index is out of bounds"));
            }
            let mut domains = std::collections::BTreeSet::new();
            for member in &family.members {
                let selector = telos_common::selector::Selector::try_decode_exact(&member.selector).map_err(|_| invalid("invalid acquired Family selector"))?;
                if selector.encode() != member.selector
                    || member.selector.as_str() != member.callable.selector.as_ref()
                    || ((member.positional_rest || member.labeled_rest) && selector.kind != telos_common::selector::SelectorKind::Method)
                    || !domains.insert((selector, member.positional_rest, member.labeled_rest))
                {
                    return Err(invalid("invalid or duplicate acquired Family declaration domain"));
                }
            }
        }
        let mut trait_members = std::collections::BTreeSet::new();
        for entry in &self.trait_family_members {
            let member = self
                .acquired_families
                .get(entry.inventory as usize)
                .and_then(|family| family.members.get(entry.member as usize))
                .ok_or_else(|| invalid("trait Family member index out of bounds"))?;
            let invocation = self
                .trait_invocations
                .get(entry.invocation as usize)
                .ok_or_else(|| invalid("trait Family invocation index out of bounds"))?;
            if !trait_members.insert((entry.inventory, entry.member))
                || member.selector != invocation.requirement.selector
                || member.callable.side != invocation.requirement.side
            {
                return Err(invalid("invalid or duplicate trait Family member evidence"));
            }
        }
        for entry in &self.assumed_family_members {
            let member = self
                .acquired_families
                .get(entry.inventory as usize)
                .and_then(|family| family.members.get(entry.member as usize))
                .ok_or_else(|| invalid("assumed Family member index out of bounds"))?;
            let invocation = self
                .trait_requirement_invocations
                .get(entry.invocation as usize)
                .ok_or_else(|| invalid("assumed Family requirement invocation index out of bounds"))?;
            if !trait_members.insert((entry.inventory, entry.member))
                || member.selector != invocation.requirement.selector
                || member.callable.side != invocation.requirement.side
            {
                return Err(invalid("invalid or duplicate assumed Family member evidence"));
            }
        }
        for entry in &self.existential_family_members {
            let member = self
                .acquired_families
                .get(entry.inventory as usize)
                .and_then(|family| family.members.get(entry.member as usize))
                .ok_or_else(|| invalid("existential Family member index out of bounds"))?;
            let invocation = self
                .existential_requirement_invocations
                .get(entry.invocation as usize)
                .ok_or_else(|| invalid("existential Family requirement invocation index out of bounds"))?;
            if !trait_members.insert((entry.inventory, entry.member))
                || member.selector != invocation.requirement.selector
                || member.callable.side != invocation.requirement.side
            {
                return Err(invalid("invalid or duplicate existential Family member evidence"));
            }
        }
        for environment in &self.call_environments {
            for binding in &environment.bindings {
                check_runtime_type_recipe(&binding.recipe, type_len)?;
            }
            for slot in &environment.conformance_slots {
                check_conformance_slot(slot, type_len)?;
            }
        }
        for invocation in &self.trait_invocations {
            if let Some(environment) = invocation.call_environment {
                check_env_ref(environment, env_len)?;
            }
            check_trait_selection_target(&invocation.selection, type_len)?;
            for binding in &invocation.type_bindings {
                check_runtime_type_recipe(&binding.recipe, type_len)?;
            }
            for target in &invocation.requirement_targets {
                check_trait_selection_target(&target.target, type_len)?;
            }
            for slot in &invocation.antecedent_slots {
                check_trait_selection_target(&slot.target, type_len)?;
            }
        }
        let mut seen_call_selector_targets = BTreeSet::new();
        for entry in &self.trait_call_selectors {
            let (tag, index, len) = match &entry.target {
                PortableTraitCallTargetV1::TraitInvocation { index } => (0u8, *index, self.trait_invocations.len()),
                PortableTraitCallTargetV1::TraitRequirementInvocation { index } => (1u8, *index, self.trait_requirement_invocations.len()),
                PortableTraitCallTargetV1::ExistentialRequirementInvocation { index } => (2u8, *index, self.existential_requirement_invocations.len()),
            };
            if (index as usize) >= len {
                return Err(invalid("trait call selector target index out of bounds"));
            }
            if !seen_call_selector_targets.insert((tag, index)) {
                return Err(invalid("duplicate trait call selector target"));
            }
            let decoded = telos_common::selector::Selector::try_decode_exact(&entry.call_selector)
                .map_err(|_| invalid("invalid trait call selector"))?;
            if decoded.encode() != entry.call_selector {
                return Err(invalid("noncanonical trait call selector"));
            }
        }
        for pack in &self.existential_packs {
            for alt in &pack.alternatives {
                for view in &alt.evidence.views {
                    for slot in &view.slots {
                        check_conformance_slot(&slot.recipe, type_len)?;
                    }
                }
            }
        }
        for spec in &self.family_restriction_specs {
            let mut decoded = Vec::with_capacity(spec.domains.len());
            for domain in &spec.domains {
                let selector =
                    telos_common::selector::Selector::try_decode_exact(&domain.fixed).map_err(|_| invalid("invalid Family restriction selector domain"))?;
                if selector.encode() != domain.fixed
                    || ((domain.positional_rest || domain.labeled_rest) && selector.kind != telos_common::selector::SelectorKind::Method)
                {
                    return Err(invalid("noncanonical Family restriction selector domain"));
                }
                decoded.push(if domain.positional_rest || domain.labeled_rest {
                    telos_common::selector::SelectorDomain::with_rest(selector, domain.positional_rest, domain.labeled_rest)
                } else {
                    telos_common::selector::SelectorDomain::exact(selector)
                });
            }
            let scope = telos_common::selector::SelectorScope::new(decoded.clone());
            if scope.domains() != decoded.as_slice() {
                return Err(invalid("Family restriction selector domains must be canonical, sorted, and unique"));
            }
            if spec.scope_type.is_some() && !spec.domains.is_empty() {
                return Err(invalid(
                    "Family restriction scope must use either concrete domains or a symbolic scope recipe, never both",
                ));
            }
            if let Some(scope_type) = &spec.scope_type {
                check_runtime_type_recipe(scope_type, type_len)?;
            }
            check_runtime_type_recipe(&spec.result_type, type_len)?;
        }
        let trait_len = self.trait_invocations.len();
        for spec in &self.proxy_creation_specs {
            if let Some(PortableProxyCreationHandlerV1::Exact { handler_invocation, .. } | PortableProxyCreationHandlerV1::ExactAt { handler_invocation, .. }) =
                &spec.handler
            {
                if (*handler_invocation as usize) >= trait_len {
                    return Err(invalid(format!(
                        "proxy-creation handler trait invocation reference {} is out of bounds",
                        handler_invocation
                    )));
                }
            }
            if let Some(transform) = &spec.transform {
                check_runtime_type_recipe(transform, type_len)?;
            }
        }
        Ok(())
    }
}

fn check_type_ref(id: &PortableTypeRecipeId, limit: usize) -> Result<(), ArtifactError> {
    if (id.0 as usize) < limit {
        Ok(())
    } else {
        Err(invalid(format!("type recipe reference {} is out of bounds", id.0)))
    }
}

fn check_kind_ref(id: &PortableKindRecipeId, limit: usize) -> Result<(), ArtifactError> {
    if (id.0 as usize) < limit {
        Ok(())
    } else {
        Err(invalid(format!("kind recipe reference {} is out of bounds", id.0)))
    }
}

fn check_env_ref(id: PortableCallEnvironmentId, limit: usize) -> Result<(), ArtifactError> {
    if (id.0 as usize) < limit {
        Ok(())
    } else {
        Err(invalid(format!("call environment reference {} is out of bounds", id.0)))
    }
}

fn check_constant_ref(id: crate::executable::prototype::ConstantId, limit: usize) -> Result<(), ArtifactError> {
    if (id.0 as usize) < limit {
        Ok(())
    } else {
        Err(invalid(format!("constant reference {} is out of bounds", id.0)))
    }
}

fn check_runtime_type_recipe(recipe: &PortableRuntimeTypeRecipeV1, type_len: usize) -> Result<(), ArtifactError> {
    match recipe {
        PortableRuntimeTypeRecipeV1::Closed { ty } | PortableRuntimeTypeRecipeV1::Template { ty } => check_type_ref(ty, type_len),
    }
}

fn check_conformance_slot(slot: &PortableConformanceSlotV1, type_len: usize) -> Result<(), ArtifactError> {
    match slot {
        PortableConformanceSlotV1::Selection { nested, .. } => {
            for entry in nested {
                check_conformance_slot(&entry.recipe, type_len)?;
            }
        }
        PortableConformanceSlotV1::Forwarded { .. } | PortableConformanceSlotV1::Packed { .. } => {}
        PortableConformanceSlotV1::DerivedConditional { bindings, nested, .. } => {
            for binding in bindings {
                check_runtime_type_recipe(&binding.recipe, type_len)?;
            }
            for entry in nested {
                check_conformance_slot(&entry.recipe, type_len)?;
            }
        }
    }
    Ok(())
}

fn check_trait_selection_target(target: &PortableTraitSelectionTargetV1, type_len: usize) -> Result<(), ArtifactError> {
    if let PortableTraitSelectionTargetV1::DataComponent { specialized_type, .. } = target {
        check_type_ref(specialized_type, type_len)?;
    }
    Ok(())
}

fn check_invocation_target(target: &PortableInvocationTargetV1, construction_len: usize) -> Result<(), ArtifactError> {
    if let PortableInvocationTargetV1::DataConstructor { construction, .. } = target
        && (*construction as usize) >= construction_len
    {
        return Err(invalid(format!("data construction reference {construction} is out of bounds")));
    }
    Ok(())
}

fn check_family_target(target: &PortableFamilyTargetV1, construction_len: usize, variants: &[PortableVariantConstructionV1]) -> Result<(), ArtifactError> {
    match target {
        PortableFamilyTargetV1::Behavioral { target } => check_invocation_target(target, construction_len),
        PortableFamilyTargetV1::SpecializedSingleton { variant, construction }
        | PortableFamilyTargetV1::SpecializedVariantConstructor { variant, construction } => {
            let row = variants
                .get(*construction as usize)
                .ok_or_else(|| invalid("family variant construction reference is out of bounds"))?;
            if &row.variant != variant || (matches!(target, PortableFamilyTargetV1::SpecializedSingleton { .. }) && row.arity != 0) {
                return Err(invalid("family variant construction identity or singleton arity mismatch"));
            }
            Ok(())
        }
        PortableFamilyTargetV1::DataConstructor { construction, .. } if (*construction as usize) >= construction_len => {
            Err(invalid(format!("data construction reference {construction} is out of bounds")))
        }
        _ => Ok(()),
    }
}

fn check_conformance_owner(owner: &StableImplRef, admitted: &BTreeSet<StableImplRef>) -> Result<(), ArtifactError> {
    if admitted.contains(owner) {
        Ok(())
    } else {
        Err(invalid(format!("conformance owner {owner:?} is not a conformance of the admitted world")))
    }
}

fn check_callable_owner(callable: &StableCallableRef, admitted: &BTreeSet<StableImplRef>) -> Result<(), ArtifactError> {
    match &callable.owner {
        StableCallableOwnerRef::Conformance(owner) => check_conformance_owner(owner, admitted),
        StableCallableOwnerRef::Declaration(_) | StableCallableOwnerRef::Variant(_) => Ok(()),
    }
}

fn check_conformance_slot_owner(slot: &PortableConformanceSlotV1, admitted: &BTreeSet<StableImplRef>) -> Result<(), ArtifactError> {
    match slot {
        PortableConformanceSlotV1::Selection { callable, nested, .. } | PortableConformanceSlotV1::DerivedConditional { callable, nested, .. } => {
            check_callable_owner(callable, admitted)?;
            for entry in nested {
                check_conformance_slot_owner(&entry.recipe, admitted)?;
            }
        }
        PortableConformanceSlotV1::Forwarded { .. } | PortableConformanceSlotV1::Packed { .. } => {}
    }
    Ok(())
}

fn check_invocation_target_owner(target: &PortableInvocationTargetV1, admitted: &BTreeSet<StableImplRef>) -> Result<(), ArtifactError> {
    match target {
        PortableInvocationTargetV1::Behavioral { callable, .. } | PortableInvocationTargetV1::Intrinsic { callable, .. } => {
            check_callable_owner(callable, admitted)
        }
        PortableInvocationTargetV1::VariantConstructor { .. }
        | PortableInvocationTargetV1::DataConstructor { .. }
        | PortableInvocationTargetV1::DataComponent { .. } => Ok(()),
    }
}

fn check_family_target_owner(target: &PortableFamilyTargetV1, admitted: &BTreeSet<StableImplRef>) -> Result<(), ArtifactError> {
    match target {
        PortableFamilyTargetV1::Behavioral { target } => check_invocation_target_owner(target, admitted),
        PortableFamilyTargetV1::Singleton { .. }
        | PortableFamilyTargetV1::VariantConstructor { .. }
        | PortableFamilyTargetV1::SpecializedSingleton { .. }
        | PortableFamilyTargetV1::SpecializedVariantConstructor { .. }
        | PortableFamilyTargetV1::DataConstructor { .. }
        | PortableFamilyTargetV1::DataComponent { .. } => Ok(()),
    }
}

fn check_trait_selection_owner(target: &PortableTraitSelectionTargetV1, admitted: &BTreeSet<StableImplRef>) -> Result<(), ArtifactError> {
    match target {
        PortableTraitSelectionTargetV1::Callable { callable } => check_callable_owner(callable, admitted),
        PortableTraitSelectionTargetV1::DataComponent { .. } => Ok(()),
    }
}

fn conformance_slot_rows(slot: &PortableConformanceSlotV1) -> Option<usize> {
    match slot {
        PortableConformanceSlotV1::Selection { nested, .. } => nested
            .iter()
            .try_fold(nested.len(), |sum, entry| sum.checked_add(conformance_slot_rows(&entry.recipe)?)),
        PortableConformanceSlotV1::Forwarded { .. } | PortableConformanceSlotV1::Packed { .. } => Some(0),
        PortableConformanceSlotV1::DerivedConditional { bindings, nested, .. } => {
            nested.iter().try_fold(bindings.len().checked_add(nested.len())?, |sum, entry| {
                sum.checked_add(conformance_slot_rows(&entry.recipe)?)
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ExecutableImageLimitsV1, ExecutableImageV1, has_canonical_message_construction_shape, is_canonical_message_constructor};
    use crate::executable::compatibility::{CompilationProfileV1, ExecutableCompatibilityV1};
    use crate::executable::module::PortableBootstrapPlanV1;
    use crate::executable::{PORTABLE_BYTECODE_ABI_V1, PORTABLE_BYTECODE_ABI_V2};

    fn message_constructor(project: telos_type_meta::identity::StableProjectRef, module: &str, name: &str) -> telos_type_meta::identity::StableDeclarationRef {
        telos_type_meta::identity::StableDeclarationRef {
            module: telos_type_meta::identity::StableModuleRef {
                project,
                path: Box::new([module.into()]),
            },
            path: Box::new([name.into()]),
        }
    }

    #[test]
    fn send_contract_message_constructor_requires_exact_builtin_identity() {
        let universe = telos_type_meta::identity::StableProjectRef::Builtin {
            namespace: telos_common::identity::BUILTIN_UNIVERSE.namespace.into(),
            version: telos_common::identity::BUILTIN_UNIVERSE.version.into(),
        };
        assert!(is_canonical_message_constructor(&message_constructor(universe.clone(), "message", "Message",)));
        assert!(!is_canonical_message_constructor(&message_constructor(universe.clone(), "message", "Other",)));
        assert!(!is_canonical_message_constructor(&message_constructor(universe, "other", "Message",)));
        assert!(!is_canonical_message_constructor(&message_constructor(
            telos_type_meta::identity::StableProjectRef::Builtin {
                namespace: telos_common::identity::BUILTIN_UNIVERSE.namespace.into(),
                version: "future".into(),
            },
            "message",
            "Message",
        )));
    }

    #[test]
    fn send_contract_message_construction_requires_identity_component_mapping() {
        use crate::executable::semantic::{
            PortableDataConstructionV1, PortableProductComponentV1, PortableProductLayoutV1, PortableProductSlotReprV1, PortableRuntimeTypeRecipeV1,
            PortableTypeRecipeId,
        };
        use telos_type_meta::identity::{StableDeclarationRef, StableModuleRef, StableProjectRef};

        let constructor = StableDeclarationRef {
            module: StableModuleRef {
                project: StableProjectRef::Builtin {
                    namespace: telos_common::identity::BUILTIN_UNIVERSE.namespace.into(),
                    version: telos_common::identity::BUILTIN_UNIVERSE.version.into(),
                },
                path: Box::new(["message".into()]),
            },
            path: Box::new(["Message".into()]),
        };
        let component = |logical_index| PortableProductComponentV1 {
            logical_index,
            repr: PortableProductSlotReprV1::Value,
        };
        let mut construction = PortableDataConstructionV1 {
            constructor,
            exact_type_digest: [0; 32],
            type_recipe: PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) },
            layout: PortableProductLayoutV1 {
                components: vec![component(0), component(1), component(2)],
            },
            argument_to_component: vec![0, 1, 2],
            component_to_logical: vec![0, 1, 2],
        };
        assert!(has_canonical_message_construction_shape(&construction));

        construction.argument_to_component.swap(0, 1);
        assert!(!has_canonical_message_construction_shape(&construction));
        construction.argument_to_component.swap(0, 1);
        construction.component_to_logical.swap(1, 2);
        assert!(!has_canonical_message_construction_shape(&construction));
        construction.component_to_logical.swap(1, 2);
        construction.layout.components[2].logical_index = 3;
        assert!(!has_canonical_message_construction_shape(&construction));
        construction.layout.components[2].logical_index = 2;
        construction.layout.components.pop();
        construction.argument_to_component.pop();
        construction.component_to_logical.pop();
        assert!(
            !has_canonical_message_construction_shape(&construction),
            "the retired two-component form is rejected"
        );
    }

    #[test]
    fn current_reader_rejects_previous_portable_bytecode_abi() {
        let mut compatibility = ExecutableCompatibilityV1::current(CompilationProfileV1::Debug, &[], &[]).unwrap();
        assert_eq!(compatibility.portable_bytecode_abi, PORTABLE_BYTECODE_ABI_V2);
        compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V1;
        let image = ExecutableImageV1 {
            compatibility,
            modules: Vec::new(),
            prototypes: Vec::new(),
            constants: Vec::new(),
            semantic_pools: Vec::new(),
            classes: Vec::new(),
            native_anchors: Vec::new(),
            primordial_roles: Vec::new(),
            source_maps: Vec::new(),
            detached_methods: Vec::new(),
            bootstrap: PortableBootstrapPlanV1 {
                native_runtime_roles: Vec::new(),
                eager_modules: Vec::new(),
                deferred_modules: Vec::new(),
                required_declarations: Vec::new(),
            },
        };

        let error = image.validate_structure(&ExecutableImageLimitsV1::default()).unwrap_err();
        assert!(error.to_string().contains("unsupported executable compatibility"), "{error}");
    }
}
