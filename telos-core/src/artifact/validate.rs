//! Core-owned static validation that turns portable executable staging data
//! into runtime authority tied to the already-loaded P7 compiler image.

mod case_provenance;
mod pack_flow;
mod tuple_flow;
mod wrapper;

use case_provenance::validate_case_trait_sites;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use telos_compiler_artifact::ArtifactError;
use telos_compiler_artifact::executable::compatibility::{CompilationProfileV1, PortableNativeAnchorV1, PrimordialRoleV1};
use telos_compiler_artifact::executable::constant::{ConstantRecipeV1, MethodSignatureV1, RestLayoutV1, RestModeV1, StableClassRefV1};
use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
use telos_compiler_artifact::executable::instruction::{ControlFlowKindV1, OPCODE_MANIFEST_V1, OperandDomainV1, PortableInstructionV1, PortableOperandValueV1};
use telos_compiler_artifact::executable::module::{PortableClassAllocationV1, PortableLinkedReadV1};
use telos_compiler_artifact::executable::prototype::{PortablePrototypeV1, PrototypeOwnerV1, UpvalueCaptureV1};
use telos_compiler_artifact::executable::semantic::{
    PortableConformanceSlotEntryV1, PortableConformanceSlotV1, PortableFamilyTargetV1, PortableInvocationTargetV1, PortableKindRecipeV1,
    PortableProxyCreationHandlerV1, PortableRuntimeTypeRecipeV1, PortableSemanticPoolV1, PortableStaticTypeArgumentV1, PortableTraitRequirementV1,
    PortableTraitSelectionTargetV1, PortableTypeParameterOwnerV1, PortableTypeParameterRefV1, PortableTypeRecipeV1,
};
use telos_modules::linker::{LinkedModule, LinkedReadSpec};
use telos_semantic::canonical_image::CanonicalUniverseFormalImage;
use telos_semantic::metadata::stable_identity::{
    to_stable_callable, to_stable_data_component, to_stable_declaration, to_stable_impl, to_stable_module, to_stable_variant, to_stable_variant_field,
};
use telos_type_meta::SemanticMetadataBundle;
use telos_type_meta::fingerprint::Fingerprint128;
use telos_type_meta::generic::{StableTypeParameterOwnerRef, StableTypeParameterRef};
use telos_type_meta::identity::{
    StableCallableOwnerRef, StableCallableRef, StableDataComponentRef, StableDeclarationRef, StableDispatchSide, StableFieldRef, StableImplRef,
    StableModuleRef, StableStaticConstantRef, StableVariantFieldRef, StableVariantRef,
};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct InstructionSite {
    prototype: usize,
    instruction: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum FieldLayoutAuthority {
    Class(StableClassRefV1),
    Variant(StableVariantRef),
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ExecutableValidationError {
    #[error("executable structural validation failed: {0}")]
    Structural(#[from] ArtifactError),
    #[error("unsupported Universe executable profile {0:?}; expected Debug")]
    UnsupportedProfile(CompilationProfileV1),
    #[error("package executable authority violation: {0}")]
    PackageAuthority(String),
    #[error("executable image schema {0} is not supported for execution")]
    UnsupportedExecutableSchema(u32),
    #[error("prototype {prototype} instruction {instruction} has malformed bilateral probe control: {detail}")]
    MalformedProbeControl {
        prototype: usize,
        instruction: usize,
        detail: &'static str,
    },
    #[error("prototype {prototype} instruction {instruction} is malformed: {detail}")]
    MalformedInstruction { prototype: usize, instruction: usize, detail: String },
    #[error("loaded P7 authority contains duplicate stable module identity {0:?}")]
    DuplicateP7Module(StableModuleRef),
    #[error("executable is missing P7 module {0:?}")]
    MissingP7Module(StableModuleRef),
    #[error("executable contains module absent from P7 authority: {0:?}")]
    UnknownP7Module(StableModuleRef),
    #[error("executable linked reads for module {module:?} differ from P7 at index {index}")]
    LinkedReadMismatch { module: StableModuleRef, index: usize },
    #[error("executable bootstrap order places {module:?} before eager dependency {dependency:?}")]
    BootstrapDependencyOrder {
        module: Box<StableModuleRef>,
        dependency: Box<StableModuleRef>,
    },
    #[error("executable references P7 module absent from the loaded module world: {0:?}")]
    MissingLinkedDependency(StableModuleRef),
    #[error("executable native anchor count is {found}, but the host catalog requires {expected}")]
    NativeAnchorCount { found: usize, expected: usize },
    #[error("native anchor {binding_key:?} does not match the current host catalog field {field}")]
    NativeAnchorMismatch { binding_key: String, field: &'static str },
    #[error("host native descriptor {binding_key:?} is invalid: {reason}")]
    InvalidHostNativeDescriptor { binding_key: String, reason: String },
    #[error("executable primordial role count is {found}, but the host runtime requires {expected}")]
    PrimordialRoleCount { found: usize, expected: usize },
    #[error("executable primordial role {role:?} does not match the host runtime binding")]
    PrimordialRoleMismatch { role: String },
    #[error("primordial role {role:?} has no class recipe")]
    PrimordialClassMissing { role: String },
    #[error("class recipe references declaration absent from P7 metadata: {0:?}")]
    UnknownP7Declaration(StableDeclarationRef),
    #[error("class recipe references module absent from P7 authority: {0:?}")]
    UnknownClassModule(StableModuleRef),
    #[error("executable class reference has no class recipe: {0:?}")]
    MissingClassRecipe(StableClassRefV1),
    #[error("executable class inheritance contains a cycle at {0:?}")]
    SuperclassCycle(StableClassRefV1),
    #[error("executable prototype callable is absent from P7 metadata: {0:?}")]
    UnknownP7Callable(Box<telos_type_meta::identity::StableCallableRef>),
    #[error("executable prototype callable references a module absent from P7 authority: {0:?}")]
    UnknownCallableModule(StableModuleRef),
    #[error("bootstrap-required declaration is absent from P7 metadata: {0:?}")]
    UnknownRequiredDeclaration(StableDeclarationRef),
    #[error("semantic pool {pool} type recipe {recipe} names an unknown canonical type")]
    UnknownCanonicalType { pool: usize, recipe: usize },
    #[error("semantic pool {pool} kind recipe {recipe} names an unknown canonical kind")]
    UnknownCanonicalKind { pool: usize, recipe: usize },
    #[error("semantic pool {pool} type recipe {recipe} names an unknown canonical static value")]
    UnknownCanonicalValue { pool: usize, recipe: usize },
    #[error("semantic pool {pool} type recipe {recipe} references an absent class")]
    UnknownSemanticClass { pool: usize, recipe: usize },
    #[error("semantic pool {pool} type recipe {recipe} references an absent P7 declaration")]
    UnknownSemanticDeclaration { pool: usize, recipe: usize },
    #[error("semantic pool {pool} type recipe {recipe} references an absent P7 callable")]
    UnknownSemanticCallable { pool: usize, recipe: usize },
    #[error("semantic pool {pool} type recipe {recipe} references an absent P7 module")]
    UnknownSemanticModule { pool: usize, recipe: usize },
    #[error("semantic pool {pool} {family} row {row} references an identity absent from P7 authority")]
    UnknownSemanticIdentity { pool: usize, family: &'static str, row: usize },
    #[error("semantic pool {pool} {family} row {row} is inconsistent with P7 authority: {detail}")]
    InvalidSemanticProduct {
        pool: usize,
        family: &'static str,
        row: usize,
        detail: String,
    },
    #[error("prototype {prototype} instruction {instruction} has invalid {operand}: {detail}")]
    InvalidInstruction {
        prototype: usize,
        instruction: usize,
        operand: &'static str,
        detail: String,
    },
    #[error("prototype {prototype} instruction {instruction} targets invalid instruction index {target}")]
    InvalidBranchTarget { prototype: usize, instruction: usize, target: i64 },
    #[error("prototype {prototype} instruction {instruction} falls through to invalid instruction index {target}")]
    InvalidFallthrough { prototype: usize, instruction: usize, target: i64 },
    #[error("prototype {prototype} instruction {instruction} needs {required} stack values but only {available} are available")]
    StackUnderflow {
        prototype: usize,
        instruction: usize,
        required: usize,
        available: usize,
    },
    #[error("prototype {prototype} instruction {instruction} references local slot {slot} outside the live frame range 0..{limit}")]
    InvalidLocalSlot {
        prototype: usize,
        instruction: usize,
        slot: usize,
        limit: usize,
    },
    #[error("prototype {prototype} instruction {instruction} joins with incompatible stack heights {existing} and {incoming}")]
    IncompatibleControlFlowState {
        prototype: usize,
        instruction: usize,
        existing: usize,
        incoming: usize,
    },
    #[error("prototype {prototype} instruction {instruction} stack height overflowed")]
    StackDepthOverflow { prototype: usize, instruction: usize },
    #[error("prototype {prototype} instruction {instruction} uses non-local return without exclusive block activation (owner {owner:?})")]
    InvalidNonLocalReturn {
        prototype: usize,
        instruction: usize,
        owner: Box<PrototypeOwnerV1>,
    },
    #[error("prototype {prototype} has invalid executable frame or parameter layout: {detail}")]
    InvalidPrototypeLayout { prototype: usize, detail: String },
    #[error("nested prototype {child} has invalid capture from parent {parent}: {detail}")]
    InvalidClosureCapture { child: usize, parent: usize, detail: String },
    #[error("class recipe {class:?} has an invalid runtime field layout: {detail}")]
    InvalidClassLayout { class: StableClassRefV1, detail: String },
    #[error("method installation at prototype {installer_prototype} instruction {instruction} has unknown method provenance")]
    UnknownMethodInstallation { installer_prototype: usize, instruction: usize },
    #[error(
        "method installation at prototype {installer_prototype} instruction {instruction} has no exact P7 class receiver for body {body_prototype:?}: {detail}"
    )]
    UnknownMethodInstallationReceiver {
        installer_prototype: usize,
        instruction: usize,
        body_prototype: Option<usize>,
        detail: String,
    },
    #[error("method installations for body {body_prototype:?} conflict between {first_source:?} and {second_source:?}")]
    ConflictingMethodInstallation {
        body_prototype: Option<usize>,
        first_source: InstallationSource,
        second_source: InstallationSource,
    },
    #[error(
        "method installation at prototype {installer_prototype} instruction {instruction} has conflicting class receiver provenance for body {body_prototype:?}"
    )]
    ConflictingMethodInstallationReceiver {
        installer_prototype: usize,
        instruction: usize,
        body_prototype: Option<usize>,
    },
    #[error("prototype {prototype} instruction {instruction} has unknown receiver provenance for field slot {slot}: {detail}")]
    UnknownFieldReceiver {
        prototype: usize,
        instruction: usize,
        slot: u16,
        detail: String,
    },
    #[error("prototype {prototype} instruction {instruction} has conflicting field authority for slot {slot}")]
    ConflictingFieldAuthority { prototype: usize, instruction: usize, slot: u16 },
    #[error("prototype {prototype} instruction {instruction} uses field slot {slot} outside {authority:?} field count {field_count}")]
    FieldSlotOutOfRange {
        prototype: usize,
        instruction: usize,
        authority: Box<FieldLayoutAuthority>,
        slot: u16,
        field_count: usize,
    },
    #[error("executable {table} row {index} is invalid: {detail}")]
    InvalidExecutableReference { table: &'static str, index: usize, detail: String },
    #[error("prototype {prototype} instruction {instruction} uses opcode tag {tag} absent from the manifest")]
    UnknownOpcodeManifestTag { prototype: usize, instruction: usize, tag: u16 },
}

/// Public error-chain boundary for executable validation failures.
///
/// The detailed validator taxonomy is crate-private, while callers can still
/// distinguish validation failures and inspect the original cause through the
/// standard `Error::source` chain.
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct ExecutableValidationFailure(Box<ExecutableValidationError>);

impl From<ExecutableValidationError> for ExecutableValidationFailure {
    fn from(error: ExecutableValidationError) -> Self {
        Self(Box::new(error))
    }
}

/// An executable image that has passed every core-owned static authorization
/// check. Its private fields prevent callers from manufacturing this authority
/// from a decoded DTO.
#[derive(Clone)]
pub(crate) struct ValidatedExecutableImage {
    image: Arc<ExecutableImageV1>,
    /// Certified typed route arm of each method constant a `RouteArm`
    /// instruction marks, keyed by image constant index.
    route_arms: BTreeMap<u32, CertifiedRouteArmRef>,
    /// Static getter bindings recertified in the receiving semantic generation.
    static_getters: BTreeMap<telos_semantic::static_constant::StaticConstantId, telos_semantic::static_value::StaticValueRef>,
    /// Validated executable attribute payload (hidden layouts, chains, P5, P4.2, reflection).
    attributes: Option<Arc<telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1>>,
    wrapper_evidence: BTreeMap<StableCallableRef, wrapper::WrapperBodyEvidence>,
}

/// Validator-certified identity of one portable typed route arm.
///
/// Stable callable references carry no source ordinal, so arms of one entry
/// are told apart by their canonical rank in the snapshot route set.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CertifiedRouteArmRef {
    /// Route entry the arm belongs to.
    pub(crate) entry: StableCallableRef,
    /// Exact source callable realized by this certified arm. Unlike `entry`,
    /// this retains the arm-local callable identity.
    pub(crate) callable: StableCallableRef,
    /// Canonical rank of the arm within the entry's route set.
    pub(crate) rank: u16,
}

impl ValidatedExecutableImage {
    pub(crate) fn static_getters(&self) -> &BTreeMap<telos_semantic::static_constant::StaticConstantId, telos_semantic::static_value::StaticValueRef> {
        &self.static_getters
    }

    /// Authenticated Universe wrapper-evidence capability (`opt.runtime.source-wrapper-intrinsics`).
    ///
    /// Constructible only from a validated Universe [`ValidatedExecutableImage`].
    pub(crate) fn wrapper_authority(&self) -> AuthenticatedWrapperAuthority<'_> {
        AuthenticatedWrapperAuthority(&self.wrapper_evidence)
    }

    /// opt.runtime.source-wrapper-intrinsics evidence is derived during Universe validation, never from
    /// a package claim. Querying it does not authorize frame elision.
    #[allow(dead_code)] // consumer lands with complete wrapper site admission
    fn wrapper_body_evidence(&self, callable: &telos_semantic::identity::CallableId) -> Option<&wrapper::WrapperBodyEvidence> {
        self.wrapper_evidence.get(&to_stable_callable(callable))
    }

    #[allow(dead_code)]
    fn verify_wrapper_certificate(&self, claim: &telos_compiler_artifact::executable::wrapper::PortableRuntimeIntrinsicWrapperCertificateV1) -> bool {
        self.wrapper_evidence
            .get(&claim.callable)
            .is_some_and(|evidence| evidence.matches_certificate(claim))
    }

    pub(crate) fn image(&self) -> &ExecutableImageV1 {
        &self.image
    }

    /// Certified typed route arm whose method is image constant `constant`,
    /// or `None` when that constant is not a route arm.
    pub(crate) fn route_arm(&self, constant: u32) -> Option<&CertifiedRouteArmRef> {
        self.route_arms.get(&constant)
    }

    /// Every certified typed route arm of the image, keyed by the image
    /// constant index of its method.
    pub(crate) fn route_arms(&self) -> impl Iterator<Item = &CertifiedRouteArmRef> {
        self.route_arms.values()
    }

    pub(crate) fn attributes(&self) -> Option<&telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1> {
        self.attributes.as_deref()
    }

    pub(crate) fn with_attributes(
        mut self,
        attributes: Option<Arc<telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1>>,
        publications: Option<
            &std::collections::BTreeMap<telos_semantic::identity::DeclarationId, Arc<telos_semantic::attribute_publication::AttributePublicationProduct>>,
        >,
    ) -> Result<Self, ExecutableValidationError> {
        validate_executable_attribute_section(&self.image, attributes.as_deref(), publications)?;
        if let Some(section) = attributes.as_deref() {
            self.wrapper_evidence.retain(|_, evidence| !evidence.is_intercepted(section));
        }
        self.attributes = attributes;
        Ok(self)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct AuthenticatedWrapperAuthority<'a>(&'a BTreeMap<StableCallableRef, wrapper::WrapperBodyEvidence>);

impl<'a> AuthenticatedWrapperAuthority<'a> {
    pub(crate) fn verify(
        &self,
        claim: &telos_compiler_artifact::executable::wrapper::PortableRuntimeIntrinsicWrapperCertificateV1,
    ) -> Option<&'a wrapper::WrapperBodyEvidence> {
        self.0.get(&claim.callable).filter(|evidence| evidence.matches_certificate(claim))
    }

    pub(crate) fn certificates(
        &self,
    ) -> impl Iterator<
        Item = (
            telos_compiler_artifact::executable::wrapper::PortableRuntimeIntrinsicWrapperCertificateV1,
            telos_common::runtime_intrinsic::RuntimeIntrinsicFastShape,
        ),
    > + '_ {
        self.0.values().map(|evidence| (evidence.certificate(), evidence.shape))
    }
}

#[derive(Default)]
struct ExecutableValidationContext<'a> {
    snapshot: Option<&'a telos_semantic::SemanticSnapshot>,
    linked_modules: BTreeMap<StableModuleRef, &'a LinkedModule>,
    declarations: BTreeSet<StableDeclarationRef>,
    class_declarations: BTreeSet<StableDeclarationRef>,
    callables: BTreeSet<telos_type_meta::identity::StableCallableRef>,
    trait_requirements: BTreeSet<StableCallableRef>,
    fields: BTreeSet<StableFieldRef>,
    implementations: BTreeSet<StableImplRef>,
    type_parameters: BTreeSet<StableTypeParameterRef>,
    variants: BTreeSet<StableVariantRef>,
    variant_fields: BTreeSet<StableVariantFieldRef>,
    variant_field_counts: BTreeMap<StableVariantRef, usize>,
    variant_field_names: BTreeMap<StableVariantFieldRef, String>,
    enum_variants: BTreeMap<StableDeclarationRef, Vec<StableVariantRef>>,
    /// Base constructor name of each sum variant (the name its generated class carries).
    enum_variant_names: BTreeMap<StableVariantRef, Box<str>>,
    data_declarations: BTreeSet<StableDeclarationRef>,
    data_components: BTreeSet<StableDataComponentRef>,
    data_component_names: BTreeMap<StableDataComponentRef, String>,
    static_constants: BTreeSet<StableStaticConstantRef>,
    canonical_type_digests: BTreeSet<[u8; 32]>,
    /// Digest of each unapplied `any Tr` type, with the trait it erases to.
    existential_type_traits: BTreeMap<[u8; 32], StableDeclarationRef>,
    canonical_kind_digests: BTreeSet<[u8; 32]>,
    canonical_value_digests: BTreeSet<[u8; 32]>,
}

impl<'a> ExecutableValidationContext<'a> {
    fn new(
        linked_program: &'a telos_modules::LinkedProgram,
        formal_image: &'a CanonicalUniverseFormalImage,
        metadata: &SemanticMetadataBundle,
    ) -> Result<Self, ExecutableValidationError> {
        let mut linked_modules = BTreeMap::new();
        for (module, linked) in linked_program.modules.iter() {
            let stable = to_stable_module(module);
            if linked_modules.insert(stable.clone(), linked).is_some() {
                return Err(ExecutableValidationError::DuplicateP7Module(stable));
            }
        }

        let mut declarations = metadata
            .declarations
            .iter()
            .map(|record| record.declaration.clone())
            .chain(metadata.aliases.iter().map(|record| record.declaration.clone()))
            .collect::<BTreeSet<_>>();
        let class_declarations = metadata
            .declarations
            .iter()
            .filter(|record| !record.flags.is_trait)
            .map(|record| record.declaration.clone())
            .collect();
        let callables = metadata.callables.iter().map(|record| record.callable.clone()).collect();
        let fields = metadata.fields.iter().map(|record| record.field.clone()).collect();
        let mut implementations = BTreeSet::new();
        let snapshot = formal_image.snapshot();
        // Trait declarations are owned by the canonical trait-surface table;
        // generic parameter recipes can name them even when no ordinary
        // declaration metadata record is emitted.
        declarations.extend(snapshot.trait_surfaces.iter().map(|(declaration, _)| to_stable_declaration(declaration)));
        // Abstract requirements are canonical trait-surface identities, not
        // necessarily executable callables in RuntimePublic metadata.
        let trait_requirements = snapshot
            .trait_surfaces
            .iter()
            .flat_map(|(_, surface)| surface.iter().map(|(_, member)| to_stable_callable(&member.callable)))
            .collect();
        implementations.extend(
            snapshot
                .conformance_index
                .iter()
                .map(|(implementation, _)| to_stable_impl(&implementation.source_impl)),
        );
        implementations.extend(
            snapshot
                .conformance_witness_plans
                .iter()
                .map(|(implementation, _)| to_stable_impl(&implementation.source_impl)),
        );
        implementations.extend(snapshot.derived_conformance_rules.iter().map(|rule| to_stable_impl(&rule.impl_id)));
        let type_parameters = metadata.parameters.iter().map(|parameter| parameter.id.clone()).collect();
        let mut variants = BTreeSet::new();
        let mut variant_fields = BTreeSet::new();
        let mut variant_field_counts = BTreeMap::new();
        let mut variant_field_names = BTreeMap::new();
        let mut enum_variants = BTreeMap::new();
        let mut enum_variant_names = BTreeMap::new();
        let mut data_declarations = BTreeSet::new();
        let mut data_components = BTreeSet::new();
        let mut data_component_names = BTreeMap::new();
        for (module, _) in formal_image.linked().modules.iter() {
            for (_, data) in snapshot.data_semantics.iter_module(module) {
                let owner = to_stable_declaration(&data.owner);
                data_declarations.insert(owner);
                for component in &data.components {
                    let stable = to_stable_data_component(&component.id);
                    data_component_names.insert(stable.clone(), component.local_name.to_string());
                    data_components.insert(stable);
                }
            }
            for (_, enum_info) in snapshot.enum_semantics.iter_module(module) {
                let mut stable_variants = Vec::with_capacity(enum_info.variants.len());
                for variant_id in enum_info.variants.iter() {
                    let Some(variant) = snapshot.enum_semantics.variant_info(variant_id) else {
                        continue;
                    };
                    let stable_variant = to_stable_variant(&variant.id);
                    enum_variant_names.insert(stable_variant.clone(), variant.id.selector.name().unwrap_or_default().into());
                    variant_field_counts.insert(stable_variant.clone(), variant.fields.len());
                    variants.insert(stable_variant.clone());
                    stable_variants.push(stable_variant);
                    for field in variant.fields.iter() {
                        let stable_field = to_stable_variant_field(&field.id);
                        variant_field_names.insert(stable_field.clone(), field.local_name.to_string());
                        variant_fields.insert(stable_field);
                    }
                }
                enum_variants.insert(to_stable_declaration(&enum_info.owner), stable_variants);
            }
        }
        implementations.extend(metadata.parameters.iter().filter_map(|parameter| match &parameter.id.owner {
            StableTypeParameterOwnerRef::Impl(implementation) => Some(implementation.clone()),
            _ => None,
        }));
        let static_constants = metadata.static_constants.iter().map(|constant| constant.id.clone()).collect();
        let canonical_type_digests = metadata
            .types
            .iter()
            .map(|entry| stable_semantic_digest(entry.structural_fingerprint))
            .collect();
        let existential_type_traits = metadata
            .types
            .iter()
            .filter_map(|entry| match &entry.form {
                telos_type_meta::type_node::TypeNode::Existential { trait_application, associated }
                    if trait_application.arguments.is_empty() && associated.is_empty() =>
                {
                    Some((stable_semantic_digest(entry.structural_fingerprint), trait_application.declaration.clone()))
                }
                _ => None,
            })
            .collect();
        let canonical_kind_digests = metadata
            .kinds
            .iter()
            .map(|entry| stable_semantic_digest(entry.structural_fingerprint))
            .collect();
        let canonical_value_digests = metadata
            .static_values
            .iter()
            .map(|entry| stable_value_digest(entry.structural_fingerprint))
            .collect();

        Ok(Self {
            snapshot: Some(snapshot),
            linked_modules,
            declarations,
            class_declarations,
            callables,
            trait_requirements,
            fields,
            implementations,
            type_parameters,
            variants,
            variant_fields,
            variant_field_counts,
            variant_field_names,
            enum_variants,
            enum_variant_names,
            data_declarations,
            data_components,
            data_component_names,
            static_constants,
            canonical_type_digests,
            existential_type_traits,
            canonical_kind_digests,
            canonical_value_digests,
        })
    }

    fn has_semantic_module(&self, module: &StableModuleRef) -> bool {
        self.linked_modules.contains_key(module)
    }

    fn has_semantic_declaration(&self, declaration: &StableDeclarationRef) -> bool {
        if matches!(
            declaration.path.as_ref(),
            [name] if name.as_ref() == telos_semantic::identity::MODULE_BEHAVIOR_DECLARATION_NAME
        ) {
            return self.has_semantic_module(&declaration.module);
        }
        self.declarations.contains(declaration)
    }

    fn has_semantic_callable(&self, callable: &telos_type_meta::identity::StableCallableRef) -> bool {
        self.callables.contains(callable)
    }

    fn has_semantic_class(&self, class: &StableClassRefV1) -> bool {
        self.class_declarations.contains(&class.declaration)
            || self.enum_variants.contains_key(&class.declaration)
            || self.data_declarations.contains(&class.declaration)
    }

    fn has_semantic_variant(&self, variant: &StableVariantRef) -> bool {
        self.variants.contains(variant)
    }

    fn has_semantic_data_component(&self, component: &StableDataComponentRef) -> bool {
        self.data_components.contains(component)
    }

    fn has_semantic_variant_field(&self, field: &StableVariantFieldRef) -> bool {
        self.variant_fields.contains(field)
    }

    fn has_semantic_type_parameter(&self, parameter: &StableTypeParameterRef) -> bool {
        self.type_parameters.contains(parameter) || self.has_semantic_variant_constructor_parameter(parameter)
    }

    fn has_semantic_variant_constructor_parameter(&self, parameter: &StableTypeParameterRef) -> bool {
        // Variant constructors are structural identities, not necessarily
        // installed callable metadata. Authenticate their binders from the
        // exact constructor signature in the formal semantic snapshot.
        let StableTypeParameterOwnerRef::Callable(owner) = &parameter.owner else {
            return false;
        };
        let StableCallableOwnerRef::Variant(variant) = &owner.owner else {
            return false;
        };
        if !self.has_semantic_variant(variant) {
            return false;
        }
        let Ok(variant) = telos_semantic::metadata::stable_identity::from_stable_variant(variant) else {
            return false;
        };
        let constructor = telos_semantic::CallableId::variant_constructor(variant.clone());
        if to_stable_callable(&constructor) != *owner {
            return false;
        }
        let Some(snapshot) = self.snapshot else { return false };
        let Some(signature) = snapshot
            .enum_semantics
            .variant_info(&variant)
            .and_then(|info| info.constructor.as_ref())
            .and_then(|constructor| constructor.generic_signature.as_ref())
        else {
            return false;
        };
        signature.parameters.iter().any(|id| {
            let binder = snapshot.store.type_parameter(*id);
            binder.index == parameter.index
                && matches!(&binder.owner, telos_semantic::types::parameter::TypeParameterOwner::Callable(actual) if actual == &constructor)
        })
    }

    fn has_semantic_implementation(&self, implementation: &StableImplRef) -> bool {
        self.implementations.contains(implementation)
    }

    fn has_semantic_static_constant(&self, constant: &StableStaticConstantRef) -> bool {
        self.static_constants.contains(constant)
    }
}

/// Authorizes a decoded executable only after all core-owned compatibility,
/// control-flow, runtime-object, and P2 semantic-reference checks pass.
/// Validates a package generation's executable image.
///
/// Enforces the structural, ABI and profile contract and the package trust
/// boundary: the image owns exactly `scope`, claims no native anchors or
/// primordial roles (those belong to Universe), and every eager module is
/// package-owned. Every module and class reference owned by an upstream
/// project must resolve to a row of one of `prefixes`, the Universe and
/// dependency package images the package composes over. Every conformance
/// owner named by its semantic pools must be in `admitted_conformance`, the
/// conformance implementations of the composed world. Other semantic owner
/// resolution is checked at installation.
/// Executable images must use a supported schema (currently 5 through 31);
/// older schemas decode for inspection only.
fn require_executable_schema(image: &ExecutableImageV1) -> Result<(), ExecutableValidationError> {
    use telos_compiler_artifact::executable::{
        EXECUTABLE_SCHEMA_V5, EXECUTABLE_SCHEMA_V6, EXECUTABLE_SCHEMA_V7, EXECUTABLE_SCHEMA_V8, EXECUTABLE_SCHEMA_V9, EXECUTABLE_SCHEMA_V10,
        EXECUTABLE_SCHEMA_V11, EXECUTABLE_SCHEMA_V12, EXECUTABLE_SCHEMA_V13, EXECUTABLE_SCHEMA_V14, EXECUTABLE_SCHEMA_V15, EXECUTABLE_SCHEMA_V16,
        EXECUTABLE_SCHEMA_V17, EXECUTABLE_SCHEMA_V18, EXECUTABLE_SCHEMA_V19, EXECUTABLE_SCHEMA_V20, EXECUTABLE_SCHEMA_V21, EXECUTABLE_SCHEMA_V22,
        EXECUTABLE_SCHEMA_V23, EXECUTABLE_SCHEMA_V24, EXECUTABLE_SCHEMA_V25, EXECUTABLE_SCHEMA_V26, EXECUTABLE_SCHEMA_V27, EXECUTABLE_SCHEMA_V28,
        EXECUTABLE_SCHEMA_V29, EXECUTABLE_SCHEMA_V30, EXECUTABLE_SCHEMA_V31, EXECUTABLE_SCHEMA_V32, EXECUTABLE_SCHEMA_V33, EXECUTABLE_SCHEMA_V34,
        EXECUTABLE_SCHEMA_V35, EXECUTABLE_SCHEMA_V36, EXECUTABLE_SCHEMA_V37, EXECUTABLE_SCHEMA_V38, EXECUTABLE_SCHEMA_V39, EXECUTABLE_SCHEMA_V40,
        EXECUTABLE_SCHEMA_V41, EXECUTABLE_SCHEMA_V42, EXECUTABLE_SCHEMA_V43, EXECUTABLE_SCHEMA_V44, EXECUTABLE_SCHEMA_V45, EXECUTABLE_SCHEMA_V46,
        EXECUTABLE_SCHEMA_V47, EXECUTABLE_SCHEMA_V48, EXECUTABLE_SCHEMA_V49, EXECUTABLE_SCHEMA_V50, EXECUTABLE_SCHEMA_V51, EXECUTABLE_SCHEMA_V52,
        EXECUTABLE_SCHEMA_V53,
    };
    if !matches!(
        image.compatibility.executable_schema,
        EXECUTABLE_SCHEMA_V5
            | EXECUTABLE_SCHEMA_V6
            | EXECUTABLE_SCHEMA_V7
            | EXECUTABLE_SCHEMA_V8
            | EXECUTABLE_SCHEMA_V9
            | EXECUTABLE_SCHEMA_V10
            | EXECUTABLE_SCHEMA_V11
            | EXECUTABLE_SCHEMA_V12
            | EXECUTABLE_SCHEMA_V13
            | EXECUTABLE_SCHEMA_V14
            | EXECUTABLE_SCHEMA_V15
            | EXECUTABLE_SCHEMA_V16
            | EXECUTABLE_SCHEMA_V17
            | EXECUTABLE_SCHEMA_V18
            | EXECUTABLE_SCHEMA_V19
            | EXECUTABLE_SCHEMA_V20
            | EXECUTABLE_SCHEMA_V21
            | EXECUTABLE_SCHEMA_V22
            | EXECUTABLE_SCHEMA_V23
            | EXECUTABLE_SCHEMA_V24
            | EXECUTABLE_SCHEMA_V25
            | EXECUTABLE_SCHEMA_V26
            | EXECUTABLE_SCHEMA_V27
            | EXECUTABLE_SCHEMA_V28
            | EXECUTABLE_SCHEMA_V29
            | EXECUTABLE_SCHEMA_V30
            | EXECUTABLE_SCHEMA_V31
            | EXECUTABLE_SCHEMA_V32
            | EXECUTABLE_SCHEMA_V33
            | EXECUTABLE_SCHEMA_V34
            | EXECUTABLE_SCHEMA_V35
            | EXECUTABLE_SCHEMA_V36
            | EXECUTABLE_SCHEMA_V37
            | EXECUTABLE_SCHEMA_V38
            | EXECUTABLE_SCHEMA_V39
            | EXECUTABLE_SCHEMA_V40
            | EXECUTABLE_SCHEMA_V41
            | EXECUTABLE_SCHEMA_V42
            | EXECUTABLE_SCHEMA_V43
            | EXECUTABLE_SCHEMA_V44
            | EXECUTABLE_SCHEMA_V45
            | EXECUTABLE_SCHEMA_V46
            | EXECUTABLE_SCHEMA_V47
            | EXECUTABLE_SCHEMA_V48
            | EXECUTABLE_SCHEMA_V49
            | EXECUTABLE_SCHEMA_V50
            | EXECUTABLE_SCHEMA_V51
            | EXECUTABLE_SCHEMA_V52
            | EXECUTABLE_SCHEMA_V53
    ) {
        return Err(ExecutableValidationError::UnsupportedExecutableSchema(image.compatibility.executable_schema));
    }
    if (image.requires_executable_schema_v53() && image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V53)
        || (image.requires_executable_schema_v52() && image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V52)
        || (image.requires_executable_schema_v51()
            && (image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V51
                || image.compatibility.portable_bytecode_abi < telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V23))
        || (image.requires_executable_schema_v50()
            && (image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V50
                || image.compatibility.portable_bytecode_abi < telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V22))
        || (image.requires_executable_schema_v49() && image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V49)
        || (image.requires_executable_schema_v48() && image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V48)
        || (image.requires_executable_schema_v47() && image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V47)
        || (image.requires_executable_schema_v46() && image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V46)
        || (image.requires_executable_schema_v44()
            && (image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V44
                || !matches!(
                    image.compatibility.portable_bytecode_abi,
                    telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V20
                        | telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V21
                        | telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V22
                        | telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V23
                )))
        || (image.requires_executable_schema_v43()
            && (image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V43
                || !matches!(
                    image.compatibility.portable_bytecode_abi,
                    telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V20
                        | telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V21
                        | telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V22
                        | telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V23
                )))
        || (image.requires_executable_schema_v42()
            && (image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V42
                || !matches!(
                    image.compatibility.portable_bytecode_abi,
                    telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V20
                        | telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V21
                        | telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V22
                        | telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V23
                )))
        || (image.requires_executable_schema_v41()
            && (image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V41
                || !matches!(
                    image.compatibility.portable_bytecode_abi,
                    telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V20
                        | telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V21
                        | telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V22
                        | telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V23
                )))
        || (image.requires_executable_schema_v40() && image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V40)
        || (image.requires_executable_schema_v39() && image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V39)
        || (image.requires_executable_schema_v38() && image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V38)
        || (image.requires_executable_schema_v37() && image.compatibility.executable_schema < EXECUTABLE_SCHEMA_V37)
        || (image.requires_portable_bytecode_abi_v19()
            && image.compatibility.portable_bytecode_abi < telos_compiler_artifact::executable::PORTABLE_BYTECODE_ABI_V19)
    {
        return Err(ExecutableValidationError::UnsupportedExecutableSchema(image.compatibility.executable_schema));
    }
    Ok(())
}

/// Checks the structure of bilateral probe regions: every arm is followed by
/// exactly one fallthrough invocation and its disarm, no branch enters the
/// region after the arm, and no disarm appears without its arm.
fn validate_bilateral_probe_shape(prototype_index: usize, prototype: &PortablePrototypeV1) -> Result<(), ExecutableValidationError> {
    use PortableInstructionV1 as I;
    let code = &prototype.code;
    let malformed = |instruction: usize, detail: &'static str| ExecutableValidationError::MalformedProbeControl {
        prototype: prototype_index,
        instruction,
        detail,
    };
    let mut targets = BTreeSet::new();
    for (index, instruction) in code.iter().enumerate() {
        if let Some(offset) = relative_jump_offset(instruction)
            && let Some(target) = branch_target(index, offset)
        {
            targets.insert(target);
        }
    }
    let mut armed_disarms = BTreeSet::new();
    for (index, instruction) in code.iter().enumerate() {
        if matches!(instruction, I::ArmBilateralCandidate { .. }) {
            let invoke = index + 1;
            let disarm = index + 2;
            let Some(body) = code.get(invoke) else {
                return Err(malformed(index, "arm has no invocation"));
            };
            if body.control_flow_kind() != ControlFlowKindV1::Fallthrough || matches!(body, I::ArmBilateralCandidate { .. } | I::DisarmBilateralCandidate {}) {
                return Err(malformed(index, "arm must be followed by one fallthrough invocation"));
            }
            if !matches!(code.get(disarm), Some(I::DisarmBilateralCandidate {})) {
                return Err(malformed(index, "armed invocation has no matching disarm"));
            }
            if targets.contains(&invoke) || targets.contains(&disarm) {
                return Err(malformed(index, "branch enters an armed probe region"));
            }
            armed_disarms.insert(disarm);
        }
    }
    for (index, instruction) in code.iter().enumerate() {
        if matches!(instruction, I::DisarmBilateralCandidate {}) && !armed_disarms.contains(&index) {
            return Err(malformed(index, "disarm has no matching arm"));
        }
    }
    Ok(())
}

// The package snapshot owns local callable bodies; the composed admitted
// prefix owns the complete signature and trait layouts needed for proof.
pub(crate) fn validate_package_executable_image_with_proof_snapshot(
    image: Arc<ExecutableImageV1>,
    scope: &BTreeSet<StableModuleRef>,
    prefixes: &[&ExecutableImageV1],
    admitted_conformance: &BTreeSet<StableImplRef>,
    snapshot: &telos_semantic::SemanticSnapshot,
    proof_snapshot: &telos_semantic::SemanticSnapshot,
    limits: &ExecutableImageLimitsV1,
    wrapper_authority: Option<AuthenticatedWrapperAuthority<'_>>,
) -> Result<ValidatedExecutableImage, ExecutableValidationError> {
    image.validate_structure(limits)?;
    require_executable_schema(&image)?;
    validate_class_policy_authority(&image, prefixes, snapshot)?;
    image.validate_upstream_over(prefixes)?;
    image.validate_conformance_owners_over(admitted_conformance)?;
    image.validate_native_abi_digest()?;
    if image.compatibility.compilation_profile != CompilationProfileV1::Debug {
        return Err(ExecutableValidationError::UnsupportedProfile(image.compatibility.compilation_profile.clone()));
    }
    let owned = image
        .modules
        .iter()
        .map(|module| module.identity.clone())
        .collect::<std::collections::BTreeSet<_>>();
    if &owned != scope || owned.len() != image.modules.len() {
        return Err(ExecutableValidationError::PackageAuthority(
            "package executable module coverage differs from its compiler scope".into(),
        ));
    }
    if !image.native_anchors.is_empty() || !image.primordial_roles.is_empty() {
        return Err(ExecutableValidationError::PackageAuthority(
            "package executable claims Universe native or primordial authority".into(),
        ));
    }
    if image.bootstrap.eager_modules.iter().any(|entry| !scope.contains(&entry.module)) {
        return Err(ExecutableValidationError::PackageAuthority(
            "package executable schedules a foreign module".into(),
        ));
    }
    validate_prototype_owner_shape(&image)?;
    validate_package_prototype_owner_authority(&image, scope, snapshot)?;
    validate_prototype_core_structure(&image)?;
    // Typed route instructions are executable authority. Re-certify every
    // package-owned arm against the admitted package snapshot so materialization
    // can seed the compiler-certified diagnostic product before initializer
    // bytecode attaches runtime predicates.
    let route_arms = validate_typed_routes(&image, Some(snapshot))?;
    validate_package_trait_invocations(&image)?;
    validate_trait_call_selectors(&image, Some(proof_snapshot))?;
    image.try_for_each_packed_requirement(|pool, row, invocation| validate_packed_requirement(pool, row, Some(proof_snapshot), invocation))?;
    validate_proxy_handler_coordinates(&image, proof_snapshot)?;
    validate_case_trait_sites(&image, snapshot)?;
    validate_tuple_at_semantic_prefix(snapshot, proof_snapshot)?;
    validate_tuple_projection_sites(&image, snapshot, proof_snapshot)?;
    validate_tuple_at_literal_sites(&image, snapshot)?;
    validate_actual_scalar_argument_sites(&image, snapshot)?;
    validate_checked_pack_call_environments(&image, snapshot)?;
    validate_package_runtime_intrinsics(&image, prefixes, proof_snapshot, wrapper_authority)?;
    if image.requires_executable_schema_v16()
        || image.requires_executable_schema_v18()
        || image.requires_executable_schema_v33()
        || image.requires_executable_schema_v40()
        || image.requires_executable_schema_v41()
        || image.requires_executable_schema_v42()
        || image.requires_executable_schema_v43()
        || image.requires_executable_schema_v44()
        || image.requires_executable_schema_v46()
        || image.requires_executable_schema_v47()
    {
        let mut context = ExecutableValidationContext {
            snapshot: Some(snapshot),
            ..Default::default()
        };
        context.class_declarations.extend(
            snapshot
                .declarations
                .iter()
                .filter(|(_, info)| info.class_object_type.is_some())
                .map(|(id, _)| to_stable_declaration(id)),
        );
        for (id, info) in snapshot.enum_semantics.enums.iter() {
            context.class_declarations.insert(to_stable_declaration(id));
            for variant in info.variants.iter() {
                let stable = to_stable_variant(variant);
                context.variants.insert(stable.clone());
                if let Some(info) = snapshot.enum_semantics.variant_info(variant) {
                    context.variant_field_counts.insert(stable, info.fields.len());
                }
            }
        }
        let activations = collect_executable_provenance(&image, &context, false)?;
        validate_tuple_at_installations(&image, snapshot, &activations)?;
        validate_proxy_handler_sites(&image, snapshot, proof_snapshot, &activations)?;
        validate_header_dispatch_sites(&image, snapshot, proof_snapshot, &activations)?;
        validate_acquired_family_sites(&image, snapshot, &activations)?;
    }
    Ok(ValidatedExecutableImage {
        static_getters: certify_static_getters(snapshot, &image)?,
        image,
        route_arms,
        attributes: None,
        wrapper_evidence: BTreeMap::new(),
    })
}

#[cfg(test)]
pub(crate) fn validate_package_executable_image(
    image: Arc<ExecutableImageV1>,
    scope: &BTreeSet<StableModuleRef>,
    prefixes: &[&ExecutableImageV1],
    admitted_conformance: &BTreeSet<StableImplRef>,
    snapshot: &telos_semantic::SemanticSnapshot,
    limits: &ExecutableImageLimitsV1,
) -> Result<ValidatedExecutableImage, ExecutableValidationError> {
    validate_package_executable_image_with_proof_snapshot(image, scope, prefixes, admitted_conformance, snapshot, snapshot, limits, None)
}

fn validate_package_trait_invocations(image: &ExecutableImageV1) -> Result<(), ExecutableValidationError> {
    for (pool_index, pool) in image.semantic_pools.iter().enumerate() {
        for (row, invocation) in pool.trait_invocations.iter().enumerate() {
            if invocation.selection_is_trait_default != trait_selection_identity_proves_default(invocation) {
                return Err(ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family: "trait invocation",
                    row,
                    detail: "trait-default execution mode disagrees with stable selected-callable identity".to_owned(),
                });
            }
            let mut requirement_slots = BTreeSet::new();
            for slot in &invocation.requirement_slots {
                if !requirement_slots.insert(slot.slot) {
                    return Err(ExecutableValidationError::InvalidSemanticProduct {
                        pool: pool_index,
                        family: "trait invocation",
                        row,
                        detail: format!("requirement slot {} is duplicated", slot.slot),
                    });
                }
            }
            if !invocation
                .requirement_slots
                .iter()
                .any(|slot| slot.slot == invocation.requirement_slot && slot.requirement == invocation.requirement)
            {
                return Err(ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family: "trait invocation",
                    row,
                    detail: "selected requirement slot does not identify the invocation requirement".to_owned(),
                });
            }
        }
    }
    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        let Some(pool) = image.semantic_pools.get(prototype.semantics.0 as usize) else {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "semantic pools",
                index: prototype_index,
                detail: format!("semantic pool {} is absent", prototype.semantics.0),
            });
        };
        let trait_len = pool.trait_invocations.len();
        for (instruction_index, instruction) in prototype.code.iter().enumerate() {
            let index = match instruction {
                PortableInstructionV1::MakeTraitBoundMethod { operand0 } => Some(usize::from(*operand0)),
                PortableInstructionV1::InvokeTraitSelected { selection, .. } => Some(usize::from(*selection)),
                _ => None,
            };
            if let Some(index) = index
                && index >= trait_len
            {
                return Err(ExecutableValidationError::InvalidInstruction {
                    prototype: prototype_index,
                    instruction: instruction_index,
                    operand: "trait invocation reference",
                    detail: format!("semantic-pool index {index} exceeds table length {trait_len}"),
                });
            }
        }
    }
    Ok(())
}

fn physical_selector_arity(selector: &telos_common::selector::Selector) -> usize {
    match selector.kind {
        telos_common::selector::SelectorKind::Getter => 0,
        telos_common::selector::SelectorKind::Setter => 1,
        telos_common::selector::SelectorKind::Method | telos_common::selector::SelectorKind::SubscriptGet => selector.slots.len(),
        telos_common::selector::SelectorKind::SubscriptSet => selector.slots.len() + 1,
    }
}

fn validate_trait_call_selectors(
    image: &ExecutableImageV1,
    snapshot: Option<&telos_semantic::SemanticSnapshot>,
) -> Result<(), ExecutableValidationError> {
    use telos_common::selector::Selector;
    use telos_compiler_artifact::executable::semantic::PortableTraitCallTargetV1;

    let mut per_pool_selectors: Vec<BTreeMap<(u8, u32), Selector>> = Vec::with_capacity(image.semantic_pools.len());
    for (pool_index, pool) in image.semantic_pools.iter().enumerate() {
        let mut map = BTreeMap::new();
        for (row, entry) in pool.trait_call_selectors.iter().enumerate() {
            let invalid = |detail: String| ExecutableValidationError::InvalidSemanticProduct {
                pool: pool_index,
                family: "trait call selector",
                row,
                detail,
            };
            let call_selector = Selector::try_decode_exact(&entry.call_selector).map_err(|error| invalid(format!("invalid call selector: {error}")))?;
            if call_selector.encode() != entry.call_selector {
                return Err(invalid("call selector is not canonically encoded".to_owned()));
            }
            let (tag, index, req) = match &entry.target {
                PortableTraitCallTargetV1::TraitInvocation { index } => (
                    0u8,
                    *index,
                    &pool
                        .trait_invocations
                        .get(*index as usize)
                        .ok_or_else(|| invalid(format!("trait invocation {index} is absent")))?
                        .requirement,
                ),
                PortableTraitCallTargetV1::TraitRequirementInvocation { index } => (
                    1u8,
                    *index,
                    &pool
                        .trait_requirement_invocations
                        .get(*index as usize)
                        .ok_or_else(|| invalid(format!("trait requirement invocation {index} is absent")))?
                        .requirement,
                ),
                PortableTraitCallTargetV1::ExistentialRequirementInvocation { index } => (
                    2u8,
                    *index,
                    &pool
                        .existential_requirement_invocations
                        .get(*index as usize)
                        .ok_or_else(|| invalid(format!("existential requirement invocation {index} is absent")))?
                        .requirement,
                ),
            };
            let req_selector = Selector::try_decode_exact(&req.selector).map_err(|error| invalid(format!("invalid requirement selector: {error}")))?;
            if call_selector == req_selector {
                return Err(invalid("trait call selector redundantly equals requirement selector".to_owned()));
            }
            if call_selector.kind != req_selector.kind || call_selector.base != req_selector.base {
                return Err(invalid("trait call selector disagrees with requirement selector kind or base".to_owned()));
            }
            if let Some(snapshot) = snapshot {
                let owner = telos_semantic::metadata::stable_identity::from_stable_declaration(&req.owner)
                    .map_err(|error| invalid(format!("invalid requirement owner: {error}")))?;
                let side = telos_semantic::metadata::stable_identity::from_stable_dispatch_side(req.side);
                let req_id = telos_semantic::traits::TraitRequirementId::new(owner, req_selector, side);
                let Some(member) = snapshot.trait_surfaces.get(&req_id.owner).and_then(|surface| surface.get(&req_id)) else {
                    return Err(invalid("trait call selector references an unknown trait requirement".to_owned()));
                };
                if !member.signature.selector_domain().contains(&call_selector) {
                    return Err(invalid("trait call selector is outside the requirement's selector domain".to_owned()));
                }
            }
            if map.insert((tag, index), call_selector).is_some() {
                return Err(invalid("duplicate trait call selector entry".to_owned()));
            }
        }
        per_pool_selectors.push(map);
    }

    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        let pool_index = prototype.semantics.0 as usize;
        let Some(pool) = image.semantic_pools.get(pool_index) else {
            continue;
        };
        let selectors = &per_pool_selectors[pool_index];
        for (instruction_index, instruction) in prototype.code.iter().enumerate() {
            let invalid = |operand: &'static str, detail: String| ExecutableValidationError::InvalidInstruction {
                prototype: prototype_index,
                instruction: instruction_index,
                operand,
                detail,
            };
            match instruction {
                PortableInstructionV1::MakeTraitBoundMethod { operand0 } => {
                    if selectors.contains_key(&(0, u32::from(*operand0))) {
                        return Err(invalid(
                            "trait bound method",
                            "MakeTraitBoundMethod cannot target a trait invocation carrying a call_selector".to_owned(),
                        ));
                    }
                }
                PortableInstructionV1::MakeAssumedFamily { operand0 } => {
                    if selectors.contains_key(&(1, u32::from(*operand0))) {
                        return Err(invalid(
                            "assumed Family",
                            "MakeAssumedFamily cannot target a trait requirement carrying a call_selector".to_owned(),
                        ));
                    }
                }
                PortableInstructionV1::MakeExistentialFamily { operand0 } => {
                    if selectors.contains_key(&(2, u32::from(*operand0))) {
                        return Err(invalid(
                            "existential Family",
                            "MakeExistentialFamily cannot target an existential requirement carrying a call_selector".to_owned(),
                        ));
                    }
                }
                PortableInstructionV1::InvokeTraitSelected { selection, arity } => {
                    let Some(inv) = pool.trait_invocations.get(usize::from(*selection)) else {
                        continue;
                    };
                    let effective = match selectors.get(&(0, u32::from(*selection))) {
                        Some(sel) => sel.clone(),
                        None => Selector::try_decode_exact(&inv.requirement.selector)
                            .map_err(|error| invalid("trait invocation selector", format!("invalid requirement selector: {error}")))?,
                    };
                    let expected_arity = physical_selector_arity(&effective);
                    if expected_arity != usize::from(*arity) {
                        return Err(invalid(
                            "trait invocation arity",
                            format!("instruction arity {} disagrees with effective selector `{}` arity {expected_arity}", arity, effective.encode()),
                        ));
                    }
                }
                PortableInstructionV1::InvokeTraitRequirement { slot, arity } => {
                    let Some(inv) = pool.trait_requirement_invocations.get(usize::from(*slot)) else {
                        continue;
                    };
                    let effective = match selectors.get(&(1, u32::from(*slot))) {
                        Some(sel) => sel.clone(),
                        None => Selector::try_decode_exact(&inv.requirement.selector)
                            .map_err(|error| invalid("trait requirement selector", format!("invalid requirement selector: {error}")))?,
                    };
                    let expected_arity = physical_selector_arity(&effective);
                    if expected_arity != usize::from(*arity) {
                        return Err(invalid(
                            "trait requirement arity",
                            format!("instruction arity {} disagrees with effective selector `{}` arity {expected_arity}", arity, effective.encode()),
                        ));
                    }
                }
                PortableInstructionV1::InvokeExistentialRequirement { spec, arity } => {
                    let Some(inv) = pool.existential_requirement_invocations.get(usize::from(*spec)) else {
                        continue;
                    };
                    let effective = match selectors.get(&(2, u32::from(*spec))) {
                        Some(sel) => sel.clone(),
                        None => Selector::try_decode_exact(&inv.requirement.selector)
                            .map_err(|error| invalid("existential requirement selector", format!("invalid requirement selector: {error}")))?,
                    };
                    let expected_arity = physical_selector_arity(&effective);
                    if expected_arity != usize::from(*arity) {
                        return Err(invalid(
                            "existential requirement arity",
                            format!("instruction arity {} disagrees with effective selector `{}` arity {expected_arity}", arity, effective.encode()),
                        ));
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}

/// Conformance implementations published by admitted semantic snapshots: every
/// conformance head, witness plan and derived rule. These are the only owners a
/// conformance witness or trait invocation may name in a package image.
pub(crate) fn admitted_conformance_owners<'a>(snapshots: impl IntoIterator<Item = &'a telos_semantic::SemanticSnapshot>) -> BTreeSet<StableImplRef> {
    let mut owners = BTreeSet::new();
    for snapshot in snapshots {
        owners.extend(
            snapshot
                .conformance_index
                .iter()
                .map(|(implementation, _)| to_stable_impl(&implementation.source_impl)),
        );
        owners.extend(
            snapshot
                .conformance_witness_plans
                .iter()
                .map(|(implementation, _)| to_stable_impl(&implementation.source_impl)),
        );
        owners.extend(snapshot.derived_conformance_rules.iter().map(|rule| to_stable_impl(&rule.impl_id)));
    }
    owners
}

pub(crate) fn validate_executable_image(
    image: Arc<ExecutableImageV1>,
    linked_program: &telos_modules::LinkedProgram,
    formal_image: &CanonicalUniverseFormalImage,
    metadata: &SemanticMetadataBundle,
    limits: &ExecutableImageLimitsV1,
) -> Result<ValidatedExecutableImage, ExecutableValidationError> {
    // The artifact layer owns fixed wire compatibility and bounded structural
    // accounting; core adds host policy and loaded runtime/P7 authority checks.
    #[cfg(feature = "perf-observability")]
    let perf = telos_observability::PerfContext::current_thread();
    #[cfg(feature = "perf-observability")]
    let mut active = None::<(telos_observability::PerfContextInstallGuard, telos_observability::PerfSpanGuard)>;
    macro_rules! validation_stage {
        ($phase:ident) => {
            #[cfg(feature = "perf-observability")]
            if perf.collects_details() {
                if let Some((context, span)) = active.take() {
                    drop(context);
                    span.finish(telos_observability::PerfOutcome::Success);
                }
                let span = perf.span(telos_observability::PerfPhase::$phase);
                let context = span.child_context().install_current_thread();
                active = Some((context, span));
            }
        };
    }
    validation_stage!(ExecutableWireValidation);
    image.validate_structure(limits)?;
    require_executable_schema(&image)?;
    image.validate_native_abi_digest()?;
    if image.compatibility.compilation_profile != CompilationProfileV1::Debug {
        return Err(ExecutableValidationError::UnsupportedProfile(image.compatibility.compilation_profile.clone()));
    }

    validation_stage!(ExecutableContext);
    let context = ExecutableValidationContext::new(linked_program, formal_image, metadata)?;
    validation_stage!(ExecutableCoverage);
    validate_module_coverage(&image, &context)?;
    validate_bootstrap_dependencies(&image, &context)?;
    validate_native_anchors(&image)?;
    validate_primordial_roles(&image)?;
    validation_stage!(ExecutableClasses);
    validate_classes(&image, &context)?;
    if let Some(snapshot) = context.snapshot {
        validate_class_policy_authority(&image, &[], snapshot)?;
    }
    validation_stage!(ExecutablePrototypes);
    validate_prototype_owner_shape(&image)?;
    validate_formal_prototype_owner_authority(&image, &context)?;
    validate_prototype_core_structure(&image)?;
    validate_prototypes(&image, &context)?;
    validate_method_recipes(&image)?;
    validate_detached_methods(&image, &context)?;
    validation_stage!(ExecutableProvenance);
    let activations = collect_executable_provenance(&image, &context, true)?;
    validation_stage!(ExecutableSemanticRoots);
    validate_required_declarations(&image, &context)?;
    validate_canonical_semantic_roots(&image, &context)?;
    validate_semantic_pools(&image, &context)?;
    validate_trait_call_selectors(&image, context.snapshot)?;
    validation_stage!(ExecutableSites);
    validate_proxy_handler_coordinates(&image, formal_image.snapshot())?;
    validate_proxy_handler_sites(&image, formal_image.snapshot(), formal_image.snapshot(), &activations)?;
    validate_case_trait_sites(&image, formal_image.snapshot())?;
    telos_semantic::core_surface::tuple_calls::validate_canonical_tuple_endpoint_obligations(formal_image.snapshot())
        .map_err(ExecutableValidationError::PackageAuthority)?;
    validate_tuple_at_semantic_prefix(formal_image.snapshot(), formal_image.snapshot())?;
    validate_tuple_projection_sites(&image, formal_image.snapshot(), formal_image.snapshot())?;
    validate_tuple_at_literal_sites(&image, formal_image.snapshot())?;
    validate_actual_scalar_argument_sites(&image, formal_image.snapshot())?;
    validate_checked_pack_call_environments(&image, formal_image.snapshot())?;
    validate_tuple_at_installations(&image, formal_image.snapshot(), &activations)?;
    validate_header_dispatch_sites(&image, formal_image.snapshot(), formal_image.snapshot(), &activations)?;
    validate_acquired_family_sites(&image, formal_image.snapshot(), &activations)?;
    validation_stage!(ExecutableRoutes);
    let route_arms = validate_typed_routes(&image, context.snapshot)?;
    validation_stage!(ExecutableWrappers);
    let wrapper_evidence = wrapper::collect_wrapper_body_evidence(&image, formal_image.snapshot(), &activations);
    validation_stage!(ExecutableStaticGetters);
    let static_getters = certify_static_getters(formal_image.snapshot(), &image)?;
    #[cfg(feature = "perf-observability")]
    if let Some((context, span)) = active.take() {
        drop(context);
        span.finish(telos_observability::PerfOutcome::Success);
    }
    Ok(ValidatedExecutableImage {
        static_getters,
        image,
        route_arms,
        attributes: None,
        wrapper_evidence,
    })
}

/// First executable result profile: exact callable-owned entry parameter
/// load, literal producer and canonical send in the entry basic block.
/// Semantic prefix validation must precede this check.
/// Authenticate immutable entry parameters, stack aliases and nested
/// structural projections over a straight-line producer region.
fn validate_tuple_projection_sites(
    image: &ExecutableImageV1,
    snapshot: &telos_semantic::SemanticSnapshot,
    prefix: &telos_semantic::SemanticSnapshot,
) -> Result<(), ExecutableValidationError> {
    use PortableInstructionV1 as Op;
    use telos_semantic::checker::AssociatedResolutionKind;
    use telos_semantic::types::store::TupleLane;

    telos_semantic::core_surface::tuple_projection::validate_projection_prefix(
        snapshot,
        prefix,
        &mut telos_semantic::types::outcome::QueryBudget::artifact_validation_default(),
        &telos_semantic::types::outcome::CancellationToken::new(),
    )
    .map_err(ExecutableValidationError::PackageAuthority)?;

    let mut required = BTreeSet::new();
    for (owner, analysis) in snapshot.executable_analyses() {
        for (id, resolution) in analysis.associated_resolutions.iter() {
            if !matches!(resolution.kind, AssociatedResolutionKind::TupleProjection { .. }) {
                continue;
            }
            let read = analysis
                .expressions
                .get(id)
                .ok_or_else(|| ExecutableValidationError::PackageAuthority("missing Tuple projection expression".into()))?;
            if !required.insert((to_stable_callable(owner), read.range.start, read.range.end)) {
                return Err(ExecutableValidationError::PackageAuthority("duplicate Tuple projection authority".into()));
            }
        }
    }
    if !image.requires_executable_schema_v41() {
        if required.is_empty() {
            return Ok(());
        }
        return Err(ExecutableValidationError::PackageAuthority("Tuple projection instruction missing".into()));
    }
    let flows = tuple_flow::TupleFlows::collect(image, snapshot)?;
    let mut seen = BTreeSet::new();
    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        let Some(last) = prototype.code.iter().rposition(|op| matches!(op, Op::GetTupleSlot { .. })) else {
            continue;
        };
        let issue = |instruction, detail: &str| ExecutableValidationError::InvalidInstruction {
            prototype: prototype_index,
            instruction,
            operand: "Tuple projection authority",
            detail: detail.into(),
        };
        let body = tuple_flow::TupleBody::resolve(image, snapshot, prototype_index)?;
        let callable = &body.stable;
        let analysis = body.analysis;
        let Some(flow) = flows.flow(prototype_index) else {
            let all_pattern_guarded =
                prototype.code.iter().enumerate().all(|(ip, op)| {
                    !matches!(op, Op::GetTupleSlot { .. }) || prototype.code[..ip].iter().any(|prev| matches!(prev, Op::MatchTupleShape { .. }))
                });
            if all_pattern_guarded {
                continue;
            }
            return Err(issue(last, "missing authenticated lexical flow"));
        };
        for (ip, op) in prototype.code.iter().enumerate() {
            let Op::GetTupleSlot { labeled, index } = op else {
                continue;
            };
            let Some(id) = flow.expression(ip) else {
                // Pattern destructuring (match / let / const / for / matches) guards
                // its `GetTupleSlot` reads with `MatchTupleShape` rather than an
                // expression-level `TupleProjection` site.
                if prototype.code[..ip].iter().any(|prev| matches!(prev, Op::MatchTupleShape { .. })) {
                    continue;
                }
                return Err(issue(ip, "missing checked projection site"));
            };
            let expression = analysis.expressions.get(&id).ok_or_else(|| issue(ip, "missing projection expression"))?;
            let resolution = analysis
                .associated_resolutions
                .get(&id)
                .ok_or_else(|| issue(ip, "missing projection resolution"))?;
            let AssociatedResolutionKind::TupleProjection {
                receiver, slot, value_type, ..
            } = &resolution.kind
            else {
                return Err(issue(ip, "projection evidence missing"));
            };
            if !flow.proves(ip, 0, *receiver) {
                let producer = flow.producer(ip, 0);
                let actual = producer.and_then(|producer| flow.expression(producer));
                let start = ip.saturating_sub(8);
                let detail = format!(
                    "actual receiver producer does not match the checked projection receiver: producer={producer:?}, actual={actual:?}, expected={receiver:?}, code={:?}",
                    &prototype.code[start..=ip]
                );
                return Err(issue(ip, &detail));
            }
            if analysis.expressions.get(receiver).and_then(|expr| expr.knowledge.ty()) != Some(resolution.owner_form) {
                return Err(issue(ip, "checked projection receiver type disagrees with its resolution owner"));
            }
            if expression.knowledge.ty() != Some(*value_type) {
                return Err(issue(ip, "published projection payload type disagrees with the checked resolution"));
            }
            let obligation = (callable.clone(), expression.range.start, expression.range.end);
            if !required.contains(&obligation) {
                return Err(issue(ip, "projection has no unique semantic obligation for this lexical owner"));
            }
            seen.insert(obligation);
            if slot.index != *index || (slot.lane == TupleLane::Labeled) != *labeled {
                return Err(issue(ip, "projection lane or coordinate disagrees with checked slot evidence"));
            }
        }
    }
    if seen != required {
        return Err(ExecutableValidationError::PackageAuthority(
            "missing checked Tuple projection instruction".into(),
        ));
    }
    Ok(())
}

/// Shared source operand profile for in-memory and portable execution.
/// It is deliberately narrower than the general V70 semantic candidate.
pub(crate) fn scalar_source_operand_eligible(
    store: &telos_semantic::types::store::TypeStore,
    analysis: &telos_semantic::checker::analysis::CallableAnalysis,
    signature: Option<&telos_semantic::signature::CallableSemanticSignature>,
    expr: &telos_semantic::checker::analysis::ExpressionAnalysis,
    ty: telos_semantic::types::id::TypeId,
    recipe: Option<crate::typing::RuntimeTypeRecipe>,
) -> bool {
    !telos_semantic::checker::associated::contains_type_parameter_through_projections(store, ty)
        && matches!(
            recipe,
            Some(crate::typing::RuntimeTypeRecipe::Closed(crate::typing::RuntimeTypeRef::Base { .. }))
        )
        && (tuple_flow::scalar_literal_source_key(store, expr).is_some() || tuple_flow::scalar_parameter_source_matches(analysis, signature, expr))
}

/// Conservative production capture profile. Source eligibility only decides
/// which optional candidates to serialize; it cannot authorize their use.
pub(super) fn scalar_candidate_source_eligible(
    snapshot: &telos_semantic::SemanticSnapshot,
    owner: Option<&PrototypeOwnerV1>,
    candidate: &crate::chunk::ActualScalarSiteCandidate,
) -> bool {
    let Some(stable) = owner.and_then(super::lexical_root_callable) else {
        return false;
    };
    let Ok(callable) = telos_semantic::metadata::stable_identity::from_stable_callable(&stable) else {
        return false;
    };
    let Some(analysis) = snapshot.callable_analyses.get(&callable) else {
        return false;
    };
    let Ok(ordinals) = telos_semantic::artifact::export::callable_analysis_identity_ordinals(&callable, analysis) else {
        return false;
    };
    let Some(call) = ordinals
        .expressions()
        .find(|(_, ordinal)| *ordinal == candidate.expression)
        .and_then(|(id, _)| analysis.expressions.get(&id))
    else {
        return false;
    };
    let Some(shape) = call.actual_scalar_arguments.as_deref() else { return false };
    // First production slice: same-module target and direct prototype root.
    // Extend prefix signature and nested materialization authority separately.
    if shape.target.owner.module() != callable.owner.module()
        || snapshot.callable_signatures.get(&shape.target).is_none()
        || call.callable.as_ref() != Some(&shape.target)
        || !shape.matches_producers(call.id, call.range, &analysis.expressions)
        || shape.contributions.len() != candidate.contributions.len()
        || shape.contributions.is_empty()
        || !call.status.is_ready()
        || call.causal_invalidity != telos_semantic::checker::causal::CausalInvalidity::Clean
    {
        return false;
    }
    use telos_common::selector::{Selector, SelectorSlot};
    let slots = candidate
        .contributions
        .iter()
        .map(|slot| match &slot.label {
            Some(label) => SelectorSlot::Label(label.to_string()),
            None => SelectorSlot::Positional,
        })
        .collect();
    let Ok(selector) = Selector::new(shape.target.selector.base.clone(), shape.target.selector.kind, slots) else {
        return false;
    };
    if !tuple_flow::scalar_selector_matches(snapshot, call, &selector.encode()) {
        return false;
    }
    let signature = snapshot.callable_signatures.get(&callable);
    shape.contributions.iter().zip(candidate.contributions.iter()).all(|(checked, slot)| {
        let Some(ty) = checked.ty else { return false };
        let Some(expr) = analysis.expressions.get(&checked.producer) else {
            return false;
        };
        ordinals.expression(checked.producer) == Some(slot.producer)
            && checked.label == slot.label
            && scalar_source_operand_eligible(&snapshot.store, analysis, signature, expr, ty, slot.recipe)
    })
}

/// Authenticate the initial V46 scalar profile against relocated V70 facts.
/// Independently rechecked at both package and Universe admission.
fn validate_actual_scalar_argument_sites(image: &ExecutableImageV1, snapshot: &telos_semantic::SemanticSnapshot) -> Result<(), ExecutableValidationError> {
    if !image.requires_executable_schema_v46() {
        return Ok(());
    }
    let flows = tuple_flow::TupleFlows::collect(image, snapshot)?;
    let projects = telos_modules::ProjectUniverse::new();
    let mut exporter =
        telos_semantic::metadata::export::MetadataExporter::new(&snapshot.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic)
            .with_project_universe(&projects);
    let mut seen = BTreeSet::new();
    for (index, prototype) in image.prototypes.iter().enumerate() {
        if !prototype.send_sites.iter().any(|site| site.actual_scalar_arguments.is_some()) {
            continue;
        }
        let body = tuple_flow::TupleBody::resolve(image, snapshot, index)?;
        let ordinals = telos_semantic::artifact::export::callable_analysis_identity_ordinals(&body.callable, body.analysis)
            .map_err(|_| ExecutableValidationError::PackageAuthority("scalar arguments lack canonical expression ordinals".into()))?;
        let by_ordinal = ordinals.expressions().map(|(id, ordinal)| (ordinal, id)).collect::<BTreeMap<_, _>>();
        for site in &prototype.send_sites {
            let Some(row) = &site.actual_scalar_arguments else { continue };
            let ip = site.instruction as usize;
            let fail = |detail: &str| ExecutableValidationError::InvalidInstruction {
                prototype: index,
                instruction: ip,
                operand: "actual scalar argument authority",
                detail: detail.into(),
            };
            if !seen.insert((body.stable.clone(), row.expression)) {
                return Err(fail("duplicate scalar call observation"));
            }
            let call = by_ordinal
                .get(&row.expression)
                .and_then(|id| body.analysis.expressions.get(id))
                .ok_or_else(|| fail("call ordinal is absent"))?;
            let candidate = call
                .actual_scalar_arguments
                .as_deref()
                .filter(|shape| {
                    call.status.is_ready()
                        && call.causal_invalidity == telos_semantic::checker::causal::CausalInvalidity::Clean
                        && call.callable.as_ref() == Some(&shape.target)
                        && shape.matches_producers(call.id, call.range, &body.analysis.expressions)
                })
                .ok_or_else(|| fail("matching checked scalar contribution product is absent"))?;
            if matches!(prototype.owner, PrototypeOwnerV1::Nested { .. }) || candidate.target.owner.module() != body.callable.owner.module() {
                return Err(fail("scalar candidate is outside direct same-module admission profile"));
            }
            let (arity, selector) = match prototype.code.get(ip) {
                Some(PortableInstructionV1::Invoke { operand0, operand1 } | PortableInstructionV1::InvokeSpecialized { operand0, operand1, .. }) => {
                    (usize::from(*operand0), *operand1)
                }
                _ => return Err(fail("not an ordinary invocation")),
            };
            if site.kind != telos_compiler_artifact::executable::prototype::PortableSendSiteKindV1::Proven
                || site.tuple_at.is_some()
                || arity != candidate.contributions.len()
                || arity != row.contributions.len()
                || !local_symbol(prototype, image, selector).is_some_and(|selector| tuple_flow::scalar_selector_matches(snapshot, call, selector))
            {
                return Err(fail("invocation selector, rest domain, or contribution census disagrees"));
            }
            let flow = flows.flow(index).ok_or_else(|| fail("authenticated lexical flow is absent"))?;
            if flow.expression(ip) != Some(call.id) {
                return Err(fail("consuming instruction does not identify checked call"));
            }
            let pool = image
                .semantic_pools
                .get(prototype.semantics.0 as usize)
                .ok_or_else(|| fail("semantic pool is absent"))?;
            if candidate.target.is_module_function()
                && snapshot
                    .callable_signatures
                    .get(&candidate.target)
                    .is_some_and(|signature| signature.generics.is_some())
            {
                let Some(PortableInstructionV1::InvokeSpecialized { operand2, .. }) = prototype.code.get(ip) else {
                    return Err(fail("generic scalar invocation lost its environment"));
                };
                let environment = pool
                    .call_environments
                    .get(usize::from(*operand2))
                    .ok_or_else(|| fail("absent scalar environment"))?;
                let spec = call.call_specialization.as_ref().ok_or_else(|| fail("missing scalar specialization"))?;
                let [(parameter, argument)] = spec.bindings.as_ref() else {
                    return Err(fail("invalid scalar specialization"));
                };
                let [binding] = environment.bindings.as_slice() else {
                    return Err(fail("invalid scalar binding count"));
                };
                let lane = argument.as_type_id().ok_or_else(|| fail("scalar lane is not a type pack"))?;
                let stable = exporter.export_type_parameter(*parameter).map_err(|_| fail("missing scalar lane binder"))?;
                let digest = super::semantic::stable_type_digest(exporter.type_fingerprint(lane).map_err(|_| fail("missing scalar lane type"))?);
                let PortableRuntimeTypeRecipeV1::Closed { ty } = binding.recipe else {
                    return Err(fail("expected closed scalar lane"));
                };
                if environment.callable != to_stable_callable(&candidate.target)
                    || !flow.proves_module_receiver(image, prototype, &body, ip, &candidate.target, arity)
                    || !environment.conformance_slots.is_empty()
                    || binding.parameter != super::semantic::portable_type_parameter(&stable)
                    || !matches!(pool.type_recipes.get(ty.0 as usize), Some(PortableTypeRecipeV1::Canonical { digest: actual }) if *actual == digest)
                {
                    return Err(fail("scalar invocation disagrees with checked module lane"));
                }
            }
            for (physical, (slot, checked)) in row.contributions.iter().zip(candidate.contributions.iter()).enumerate() {
                if ordinals.expression(checked.producer) != Some(slot.producer)
                    || slot.label != checked.label.as_deref().map(str::to_owned)
                    || !flow.proves_scalar(image, prototype, snapshot, &body, ip, arity - 1 - physical, checked.producer)
                {
                    return Err(fail("physical scalar producer or label disagrees with checked operand"));
                }
                match (slot.recipe, checked.ty) {
                    (None, None) => {}
                    (Some(root), Some(ty)) => {
                        // Initial profile deliberately excludes dependent
                        // templates until caller environment authority is proved.
                        if telos_semantic::checker::associated::contains_type_parameter_through_projections(&snapshot.store, ty) {
                            return Err(fail("dependent scalar recipe is outside the initial admission profile"));
                        }
                        let expected = super::semantic::stable_type_digest(
                            exporter
                                .type_fingerprint(ty)
                                .map_err(|_| fail("canonical checked scalar type identity is unavailable"))?,
                        );
                        let Some(PortableRuntimeTypeRecipeV1::Closed { ty }) = pool.exact_value_types.get(root as usize) else {
                            return Err(fail("scalar recipe is absent or not closed"));
                        };
                        if !matches!(pool.type_recipes.get(ty.0 as usize), Some(PortableTypeRecipeV1::Canonical { digest }) if *digest == expected) {
                            return Err(fail("scalar recipe differs from independently checked type"));
                        }
                    }
                    _ => return Err(fail("scalar recipe availability disagrees with checked evidence")),
                }
            }
        }
    }
    Ok(())
}

/// Reconnect the V47 attachment to the checked source specialization in
/// its lexical owner. The VM independently checks the physical lane and
/// selected callable before consuming the instantiated environment.
fn validate_checked_pack_call_environments(image: &ExecutableImageV1, snapshot: &telos_semantic::SemanticSnapshot) -> Result<(), ExecutableValidationError> {
    use telos_compiler_artifact::executable::semantic::{PortableRuntimeTypeRecipeV1 as R, PortableTypeRecipeV1 as P};
    use telos_semantic::types::{id::KindId, store::TypeData};
    // Census originates in checked semantic bodies, not executable rows.
    // Run even for pre-V47 images and images with no surviving attachment.
    let owned_modules = image.modules.iter().map(|module| &module.identity).collect::<BTreeSet<_>>();
    let mut required = BTreeSet::new();
    for (owner, analysis) in snapshot.executable_analyses() {
        if !owned_modules.contains(&to_stable_module(owner.module())) {
            continue;
        }
        for expression in analysis.expressions.values() {
            let Some(shape) = &expression.checked_pack_arguments else {
                continue;
            };
            if !expression.status.is_ready()
                || expression.causal_invalidity != telos_semantic::checker::causal::CausalInvalidity::Clean
                || expression.callable.as_ref() != Some(&shape.target)
                || !shape.matches_producers(expression.id, expression.range, &analysis.expressions)
                || snapshot
                    .callable_signatures
                    .get(&shape.target)
                    .and_then(|signature| telos_semantic::caller_contract::checked_complete_rest_parameter(&snapshot.store, signature))
                    .is_none()
            {
                return Err(ExecutableValidationError::PackageAuthority("invalid checked pack obligation".into()));
            }
            required.insert((to_stable_callable(owner), expression.id));
        }
    }
    if !image.requires_executable_schema_v47() {
        if required.is_empty() {
            return Ok(());
        }
        return Err(ExecutableValidationError::PackageAuthority(
            "mandatory checked pack environment is absent".into(),
        ));
    }
    let flows = tuple_flow::TupleFlows::collect(image, snapshot)?;
    let roles = classify_prototype_activation_roles(image)?;
    let projects = telos_modules::ProjectUniverse::new();
    let mut exporter =
        telos_semantic::metadata::export::MetadataExporter::new(&snapshot.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic)
            .with_project_universe(&projects);
    let mut seen = BTreeSet::new();
    for (index, prototype) in image.prototypes.iter().enumerate() {
        if !prototype.has_checked_pack_call_environments() {
            continue;
        }
        let pack_flow = pack_flow::PackFlow::collect(image, index, roles[index])?;
        let body = tuple_flow::TupleBody::resolve(image, snapshot, index)?;
        let pool = &image.semantic_pools[prototype.semantics.0 as usize];
        for site in &prototype.resolved_call_environments {
            let ip = site.instruction as usize;
            if !matches!(prototype.code.get(ip), Some(PortableInstructionV1::InvokePack { .. })) {
                continue;
            }
            let fail = |detail: &str| ExecutableValidationError::InvalidInstruction {
                prototype: index,
                instruction: ip,
                operand: "checked pack call environment",
                detail: detail.into(),
            };
            let environment = pool.call_environments.get(site.environment as usize).ok_or_else(|| fail("missing recipe"))?;
            let span = prototype.spans.get(ip).ok_or_else(|| fail("missing source span"))?;
            let mut checked = body.analysis.expressions.values().filter(|expression| {
                expression.range.start as u64 == span.start
                    && expression.range.end as u64 == span.end
                    && expression.status.is_ready()
                    && expression.causal_invalidity == telos_semantic::checker::causal::CausalInvalidity::Clean
                    && expression.checked_pack_arguments.is_some()
                    && expression
                        .callable
                        .as_ref()
                        .is_some_and(|selected| to_stable_callable(selected) == environment.callable)
                    && expression
                        .call_specialization
                        .as_ref()
                        .is_some_and(|specialization| expression.callable.as_ref() == Some(&specialization.callable))
            });
            let call = checked.next().ok_or_else(|| fail("no matching checked lexical call"))?;
            if checked.next().is_some() || !seen.insert((body.stable.clone(), call.id)) {
                return Err(fail("ambiguous or duplicate checked pack call"));
            }
            let shape = call.checked_pack_arguments.as_ref().expect("checked above");
            let flow = flows.flow(index).ok_or_else(|| fail("missing authenticated operand flow"))?;
            pack_flow
                .validate_call(image, prototype, snapshot, &body, flow, ip, shape)
                .map_err(|detail| fail(&detail))?;
            let specialization = call.call_specialization.as_ref().expect("checked above");
            let target = &specialization.callable;
            if target.module() != body.callable.module() && image.compatibility.executable_schema < telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V48 {
                return Err(fail("foreign checked pack provider requires executable schema 48"));
            }
            if !target.is_module_function() || !flow.proves_module_receiver(image, prototype, &body, ip, target, 1) {
                return Err(fail("checked module receiver differs from the canonical callable provider"));
            }
            let signature = snapshot.callable_signatures.get(target).ok_or_else(|| fail("missing canonical declaration"))?;
            let parameter = telos_semantic::caller_contract::checked_complete_rest_parameter(&snapshot.store, signature)
                .ok_or_else(|| fail("rest declaration has a different generic contract"))?;
            let [(checked_parameter, argument)] = specialization.bindings.as_ref() else {
                return Err(fail("missing checked binding"));
            };
            let [binding] = environment.bindings.as_slice() else {
                return Err(fail("missing portable binding"));
            };
            let ty = argument.as_type_id().ok_or_else(|| fail("checked lane is not a type term"))?;
            let stable = exporter.export_type_parameter(parameter).map_err(|_| fail("unavailable binder identity"))?;
            if parameter != *checked_parameter
                || binding.parameter != super::semantic::portable_type_parameter(&stable)
                || snapshot.store.kind_of(ty) != KindId::COMPLETE_TYPE_PACK
                || !specialization.conformances.is_empty()
                || !environment.conformance_slots.is_empty()
            {
                return Err(fail("portable binder disagrees with checked specialization"));
            }
            let (root, template) = match binding.recipe {
                R::Closed { ty } => (ty, false),
                R::Template { ty } => (ty, true),
            };
            if template != telos_semantic::checker::associated::contains_type_parameter_through_projections(&snapshot.store, ty) {
                return Err(fail("portable substitution mode disagrees with checked lane"));
            }
            let actual = pool.type_recipes.get(root.0 as usize).ok_or_else(|| fail("missing lane root"))?;
            if let TypeData::Parameter(parameter) = snapshot.store.get(ty) {
                let stable = exporter
                    .export_type_parameter(*parameter)
                    .map_err(|_| fail("unavailable forwarded binder identity"))?;
                if !matches!(actual, P::Parameter { parameter } if *parameter == super::semantic::portable_type_parameter(&stable)) {
                    return Err(fail("forwarded lane is not the checked caller binder"));
                }
            } else {
                let digest = super::semantic::stable_type_digest(exporter.type_fingerprint(ty).map_err(|_| fail("unavailable checked lane fingerprint"))?);
                if !matches!(actual, P::Canonical { digest: actual } if *actual == digest) {
                    return Err(fail("portable lane differs from checked type pack"));
                }
            }
        }
    }
    if seen != required {
        return Err(ExecutableValidationError::PackageAuthority(format!(
            "checked pack environment census disagrees: required {}, admitted {}",
            required.len(),
            seen.len()
        )));
    }
    Ok(())
}

fn validate_tuple_at_literal_sites(image: &ExecutableImageV1, snapshot: &telos_semantic::SemanticSnapshot) -> Result<(), ExecutableValidationError> {
    use telos_compiler_artifact::executable::prototype::PortableTupleOperationV1;
    use telos_compiler_artifact::executable::semantic::{PortableRuntimeTypeRecipeV1, PortableTypeRecipeV1};
    use telos_semantic::core_surface::tuple_calls::{CanonicalTupleCallOperation, TupleExecutableKey, tuple_at_literal_body_profile};
    let mut required = BTreeSet::new();
    for (owner, analysis) in snapshot.executable_analyses() {
        if !analysis
            .expressions
            .values()
            .any(|e| e.tuple_at_source_observation.as_ref().is_some_and(|row| row.requires_executable_result()))
        {
            continue;
        }
        let ordinals = telos_semantic::artifact::export::callable_analysis_identity_ordinals(owner, analysis)
            .map_err(|_| ExecutableValidationError::PackageAuthority("mandatory Tuple at result lacks canonical expression ordinals".into()))?;
        for expression in analysis.expressions.values() {
            if expression
                .tuple_at_source_observation
                .as_ref()
                .is_some_and(|row| row.requires_executable_result())
            {
                let ordinal = ordinals
                    .expression(expression.id)
                    .ok_or_else(|| ExecutableValidationError::PackageAuthority("mandatory Tuple at result lacks canonical expression ordinal".into()))?;
                required.insert((to_stable_callable(owner), ordinal));
            }
        }
    }
    if !image.requires_executable_schema_v40() {
        if required.is_empty() {
            return Ok(());
        }
        return Err(ExecutableValidationError::PackageAuthority(
            "mandatory Tuple at result requires executable descriptor".into(),
        ));
    }
    let flows = tuple_flow::TupleFlows::collect(image, snapshot)?;
    // Exact static terms need an explicit identity context. Caller-owned
    // binders are resolved by the ambient admitted artifact catalog when
    // absent from this otherwise Universe-only context.
    let scalar_projects = telos_modules::ProjectUniverse::new();
    let mut exporter =
        telos_semantic::metadata::export::MetadataExporter::new(&snapshot.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic)
            .with_project_universe(&scalar_projects);
    let mut seen = BTreeSet::new();
    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        let index = std::cell::OnceCell::new();
        for site in &prototype.send_sites {
            let Some(at) = site.tuple_at.as_ref() else {
                continue;
            };
            let instruction = site.instruction as usize;
            let fail = |detail: &str| ExecutableValidationError::InvalidInstruction {
                prototype: prototype_index,
                instruction,
                operand: "Tuple at native result authority",
                detail: detail.into(),
            };
            let body = tuple_flow::TupleBody::resolve(image, snapshot, prototype_index)?;
            let callable = &body.stable;
            let caller = &body.callable;
            let analysis = body.analysis;
            let signature = body.signature;
            if !seen.insert((callable.clone(), at.expression)) {
                return Err(fail("duplicate executable result observation"));
            }
            if instruction >= prototype.code.len() {
                return Err(fail("missing invocation"));
            }
            let flow = flows.flow(prototype_index).ok_or_else(|| fail("authenticated lexical flow is absent"))?;
            let (_ordinals, by_ordinal) = index
                .get_or_init(|| {
                    let ordinals = telos_semantic::artifact::export::callable_analysis_identity_ordinals(caller, analysis).ok()?;
                    let by_ordinal = ordinals.expressions().map(|(id, ordinal)| (ordinal, id)).collect::<BTreeMap<_, _>>();
                    Some((ordinals, by_ordinal))
                })
                .as_ref()
                .ok_or_else(|| fail("canonical expression ordinals unavailable"))?;
            let expression = by_ordinal
                .get(&at.expression)
                .and_then(|id| analysis.expressions.get(id))
                .ok_or_else(|| fail("call expression ordinal is absent"))?;
            let observation = expression
                .tuple_at_source_observation
                .as_ref()
                .ok_or_else(|| fail("V61 lookup evidence is absent"))?;
            let receiver = analysis
                .expressions
                .get(&observation.receiver_expression())
                .ok_or_else(|| fail("receiver expression is absent"))?;
            let key = analysis
                .expressions
                .get(&observation.key_expression())
                .ok_or_else(|| fail("key expression is absent"))?;
            let binding = receiver.binding_read.and_then(|id| analysis.bindings.get(&id));
            let (receiver_slot, literal, payload, result) = tuple_at_literal_body_profile(
                &snapshot.store,
                observation,
                receiver,
                key,
                binding,
                caller,
                signature,
                &snapshot.declarations,
                snapshot.callable_definitions.get(caller),
            )
            .ok_or_else(|| fail("semantic lookup is outside literal body profile"))?;
            if observation.requires_executable_result() {
                if !required.remove(&(callable.clone(), at.expression)) {
                    return Err(fail("mandatory Tuple at descriptor has no unique obligation"));
                }
            } else if instruction != 2 || analysis.expressions.len() != 3 {
                return Err(fail("optional Tuple at descriptor outside entry profile"));
            }
            let (expected_operation, expected_selector) = match observation.contract().operation() {
                CanonicalTupleCallOperation::SafeIntegerLookup => (PortableTupleOperationV1::SafeIntegerLookup, "at(_)"),
                CanonicalTupleCallOperation::SafeSymbolLookup => (PortableTupleOperationV1::SafeSymbolLookup, "get(_)"),
                CanonicalTupleCallOperation::RaisingIntegerLookup => (PortableTupleOperationV1::RaisingIntegerLookup, "[_]"),
                CanonicalTupleCallOperation::RaisingSymbolLookup => (PortableTupleOperationV1::RaisingSymbolLookup, "[_]"),
                CanonicalTupleCallOperation::RangeSlice => (PortableTupleOperationV1::RangeSlice, "[_]"),
            };
            let legacy_literal_bits_ok = match &literal {
                TupleExecutableKey::Integer(value) => {
                    if image.compatibility.executable_schema >= telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V42 {
                        at.literal_bits == 0
                    } else {
                        at.literal_bits == value.as_ref().and_then(|n| i64::try_from(n).ok()).unwrap_or_default() as u64
                    }
                }
                TupleExecutableKey::Symbol(value) => {
                    image.compatibility.executable_schema >= telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V43
                        && at.literal_bits == 0
                        && at.key_symbol.as_deref() == Some(value.as_ref())
                        && at.key == at.payload
                        && at.key_range.is_none()
                }
                TupleExecutableKey::Range { lower, upper, inclusive } => {
                    image.compatibility.executable_schema >= telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V44
                        && at.literal_bits == 0
                        && at.key_symbol.is_none()
                        && at.payload == at.result
                        && at.key == at.result
                        && at.key_range.is_some_and(|range| {
                            range.lower.is_some() == lower.is_some()
                                && range.upper.is_some() == upper.is_some()
                                && range.upper_inclusive == *inclusive
                                && !(range.upper_inclusive && range.upper.is_none())
                        })
                }
            };
            let operation_shape_ok = at.operation == expected_operation
                && match (&literal, at.operation) {
                    (TupleExecutableKey::Integer(_), PortableTupleOperationV1::SafeIntegerLookup | PortableTupleOperationV1::RaisingIntegerLookup) => {
                        at.key_symbol.is_none() && at.key_range.is_none()
                    }
                    (TupleExecutableKey::Symbol(value), PortableTupleOperationV1::SafeSymbolLookup | PortableTupleOperationV1::RaisingSymbolLookup) => {
                        at.key_symbol.as_deref() == Some(value.as_ref()) && at.key_range.is_none()
                    }
                    (TupleExecutableKey::Range { .. }, PortableTupleOperationV1::RangeSlice) => at.key_symbol.is_none() && at.key_range.is_some(),
                    _ => false,
                };
            if expression.knowledge.ty() != Some(result) || at.receiver_slot != receiver_slot || !legacy_literal_bits_ok || !operation_shape_ok {
                return Err(fail("published result, parameter slot or key disagrees with checked operation"));
            }
            let constant = |index: u16| prototype.constants.get(index as usize).and_then(|id| image.constants.get(id.0 as usize));
            let matches_int_constant = |index: u16, expected: &num_bigint::BigInt| match constant(index) {
                Some(ConstantRecipeV1::Integer { bits }) => *expected == num_bigint::BigInt::from(*bits as i64),
                Some(ConstantRecipeV1::BigInteger { negative, magnitude }) => {
                    let (sign, bytes) = expected.to_bytes_le();
                    *negative == (sign == num_bigint::Sign::Minus) && bytes == *magnitude
                }
                _ => false,
            };
            use crate::chunk::tuple_key::{KeyProducer, RangeEndpointProducer};
            use PortableInstructionV1 as Op;
            let producer = KeyProducer::checked(&snapshot.store, observation).ok_or_else(|| fail("unsupported Tuple key producer"))?;
            let sequence_failure = || fail("mandatory Tuple at result sequence disagrees with checked producers");
            if flow.expression(instruction) != Some(expression.id) || !flow.proves(instruction, 1, receiver.id) {
                return Err(sequence_failure());
            }
            let key_ip = flow.producer(instruction, 0).ok_or_else(sequence_failure)?;
            if flow.expression(key_ip) != Some(key.id) {
                return Err(sequence_failure());
            }
            let exact_key = if let KeyProducer::Range { lower, upper, inclusive } = &producer {
                let Op::BuildRange {
                    has_lower,
                    has_upper,
                    upper_inclusive,
                } = prototype.code[key_ip]
                else {
                    return Err(fail("Tuple RangeSlice key is not produced by BuildRange"));
                };
                if has_lower != lower.is_some() || has_upper != upper.is_some() || upper_inclusive != *inclusive {
                    return Err(fail("Tuple RangeSlice BuildRange flags disagree with checked range"));
                }
                let verify_range_endpoint = |endpoint_ip: usize, expected: &RangeEndpointProducer| -> Result<(u64, u64), ExecutableValidationError> {
                    let span = prototype.spans.get(endpoint_ip).ok_or_else(|| fail("Tuple RangeSlice endpoint span absent"))?;
                    if span.start < key.range.start as u64 || span.end > key.range.end as u64 || span.start >= span.end {
                        return Err(fail("Tuple RangeSlice endpoint lies outside its Range expression"));
                    }
                    if flow.expression(endpoint_ip).is_none() {
                        return Err(sequence_failure());
                    }
                    let ok = match expected {
                        RangeEndpointProducer::Signed { sign, magnitude } => {
                            if !matches!(
                                prototype.code[endpoint_ip],
                                Op::Invoke { operand0: 0, operand1: idx }
                                    | Op::InvokeSpecialized { operand0: 0, operand1: idx, .. }
                                    if matches!(constant(idx), Some(ConstantRecipeV1::Symbol { text }) if text == sign)
                            ) {
                                return Err(fail("signed Tuple RangeSlice endpoint getter disagrees"));
                            }
                            let mag_ip = flow.producer(endpoint_ip, 0).ok_or_else(sequence_failure)?;
                            let mag_span = prototype
                                .spans
                                .get(mag_ip)
                                .ok_or_else(|| fail("signed Tuple RangeSlice magnitude span absent"))?;
                            if mag_span.start <= span.start || mag_span.end > span.end || mag_span.start >= mag_span.end {
                                return Err(fail("signed Tuple RangeSlice magnitude lies outside its unary operand"));
                            }
                            matches!(prototype.code[mag_ip], Op::Constant { operand0 } if matches_int_constant(operand0, magnitude))
                        }
                        RangeEndpointProducer::Literal(value) => {
                            matches!(prototype.code[endpoint_ip], Op::Constant { operand0 } if matches_int_constant(operand0, value))
                        }
                        RangeEndpointProducer::Module { name, value } => match prototype.code[endpoint_ip] {
                            Op::LoadStaticConstant { operand0 } => {
                                matches!(constant(operand0), Some(ConstantRecipeV1::Symbol { text }) if text == name)
                            }
                            Op::Constant { operand0 } => matches_int_constant(operand0, value),
                            _ => false,
                        },
                    };
                    if !ok {
                        return Err(fail("Tuple RangeSlice endpoint bytecode disagrees with checked producer"));
                    }
                    Ok((span.start, span.end))
                };
                match (lower, upper) {
                    (Some(lower_prod), Some(upper_prod)) => {
                        let lower_ip = flow.producer(key_ip, 1).ok_or_else(sequence_failure)?;
                        let upper_ip = flow.producer(key_ip, 0).ok_or_else(sequence_failure)?;
                        let (_, lower_end) = verify_range_endpoint(lower_ip, lower_prod)?;
                        let (upper_start, _) = verify_range_endpoint(upper_ip, upper_prod)?;
                        if lower_end >= upper_start {
                            return Err(fail("Tuple RangeSlice endpoints overlap or are out of source order"));
                        }
                    }
                    (Some(lower_prod), None) => {
                        let lower_ip = flow.producer(key_ip, 0).ok_or_else(sequence_failure)?;
                        verify_range_endpoint(lower_ip, lower_prod)?;
                    }
                    (None, Some(upper_prod)) => {
                        let upper_ip = flow.producer(key_ip, 0).ok_or_else(sequence_failure)?;
                        verify_range_endpoint(upper_ip, upper_prod)?;
                    }
                    (None, None) => {}
                }
                true
            } else {
                let value_ip = if let KeyProducer::Signed(sign) = &producer {
                    if !matches!(prototype.code[key_ip], Op::Invoke { operand0: 0, operand1: idx }
                        | Op::InvokeSpecialized { operand0: 0, operand1: idx, .. }
                        if matches!(constant(idx), Some(ConstantRecipeV1::Symbol { text }) if text == sign))
                    {
                        return Err(fail("signed Tuple key getter disagrees"));
                    }
                    // Bind the magnitude to the checked operand of this unary
                    // operation. The outer key span belongs to the getter send.
                    let magnitude_ip = flow.producer(key_ip, 0).ok_or_else(sequence_failure)?;
                    let magnitude = prototype
                        .spans
                        .get(magnitude_ip)
                        .ok_or_else(|| fail("signed Tuple key magnitude span absent"))?;
                    if magnitude.start <= key.range.start as u64 || magnitude.end > key.range.end as u64 || magnitude.start >= magnitude.end {
                        return Err(fail("signed Tuple magnitude lies outside its unary operand"));
                    }
                    magnitude_ip
                } else {
                    key_ip
                };
                let integer_key = match &literal {
                    TupleExecutableKey::Integer(value) => value.as_ref(),
                    TupleExecutableKey::Symbol(_) | TupleExecutableKey::Range { .. } => None,
                };
                match (&producer, &prototype.code[value_ip]) {
                    (KeyProducer::RangeModule { id }, Op::LoadStaticConstant { operand0 }) => {
                        id.module() == caller.module() && matches!(constant(*operand0), Some(ConstantRecipeV1::Symbol { text }) if text == id.name())
                    }
                    (KeyProducer::RangeModule { id }, Op::GetLinked { operand0 }) => {
                        let owner = prototype_module(image, prototype_index)?;
                        image
                            .modules
                            .iter()
                            .find(|module| &module.identity == owner)
                            .and_then(|module| module.linked_reads.get(*operand0 as usize))
                            .is_some_and(|read| {
                                matches!(read, PortableLinkedReadV1::StaticConstant { module, name }
                                if *module == to_stable_module(id.module()) && name == id.name())
                            })
                    }
                    (KeyProducer::Module(name), Op::LoadStaticConstant { operand0 }) => {
                        matches!(constant(*operand0), Some(ConstantRecipeV1::Symbol { text }) if text == name)
                    }
                    (KeyProducer::Parameter(index), Op::LoadTypeParameterClass { operand0 }) => {
                        image
                            .semantic_pools
                            .get(prototype.semantics.0 as usize)
                            .and_then(|pool| pool.type_parameter_class_receivers.get(*operand0 as usize))
                            == Some(&super::semantic::portable_type_parameter(&KeyProducer::parameter(callable, *index)))
                    }
                    (KeyProducer::Literal | KeyProducer::Signed(_) | KeyProducer::Module(_), Op::Constant { operand0 }) => {
                        producer.magnitude(integer_key).is_some_and(|value| matches_int_constant(*operand0, &value))
                    }
                    (KeyProducer::SymbolLiteral(expected), Op::Constant { operand0 }) => {
                        matches!(constant(*operand0), Some(ConstantRecipeV1::Symbol { text }) if text == expected)
                            && at.key_symbol.as_deref() == Some(expected.as_str())
                    }
                    (KeyProducer::SymbolModule { name, value }, Op::LoadStaticConstant { operand0 }) => {
                        matches!(constant(*operand0), Some(ConstantRecipeV1::Symbol { text }) if text == name)
                            && at.key_symbol.as_deref() == Some(value.as_str())
                    }
                    (KeyProducer::SymbolModule { value, .. }, Op::Constant { operand0 }) => {
                        matches!(constant(*operand0), Some(ConstantRecipeV1::Symbol { text }) if text == value)
                            && at.key_symbol.as_deref() == Some(value.as_str())
                    }
                    _ => false,
                }
            };
            let selector = match prototype.code[instruction] {
                Op::Invoke { operand0: 1, operand1 } | Op::InvokeSpecialized { operand0: 1, operand1, .. } => operand1,
                _ => return Err(fail("site is not an ordinary one-argument send")),
            };
            if !exact_key || !matches!(constant(selector), Some(ConstantRecipeV1::Symbol { text }) if text == expected_selector) {
                return Err(fail("actual bytecode receiver, key or selector disagrees"));
            }
            let pool = image
                .semantic_pools
                .get(prototype.semantics.0 as usize)
                .ok_or_else(|| fail("semantic pool is absent"))?;
            let mut check_recipe = |root: u32, ty| -> Result<(), ExecutableValidationError> {
                let fingerprint = exporter
                    .type_fingerprint(ty)
                    .map_err(|error| fail(&format!("canonical type identity unavailable: {error}")))?;
                let expected = super::semantic::stable_type_digest(fingerprint);
                // The checked type determines whether instantiation is required.
                // A matching digest cannot turn a template into a closed value.
                let dependent = telos_semantic::checker::associated::contains_type_parameter_through_projections(&snapshot.store, ty);
                let ty = match (dependent, pool.exact_value_types.get(root as usize)) {
                    (false, Some(PortableRuntimeTypeRecipeV1::Closed { ty })) | (true, Some(PortableRuntimeTypeRecipeV1::Template { ty })) => ty,
                    _ => return Err(fail("Tuple result recipe has the wrong substitution mode")),
                };
                if !matches!(pool.type_recipes.get(ty.0 as usize), Some(PortableTypeRecipeV1::Canonical { digest }) if *digest == expected) {
                    return Err(fail(&format!(
                        "result recipe differs from checked semantic type: root={root}, expected={expected:?}, actual={:?}",
                        pool.type_recipes.get(ty.0 as usize)
                    )));
                }
                Ok(())
            };
            check_recipe(at.receiver, observation.receiver())?;
            match &literal {
                TupleExecutableKey::Integer(_) => check_recipe(at.key, observation.key_term().ok_or_else(|| fail("static Int key term absent"))?)?,
                TupleExecutableKey::Symbol(_) if at.key == at.payload => {}
                TupleExecutableKey::Symbol(_) => return Err(fail("Tuple Symbol key placeholder is not canonical")),
                TupleExecutableKey::Range { lower, upper, .. } => {
                    let key_range = at.key_range.ok_or_else(|| fail("Tuple RangeSlice key_range absent"))?;
                    if at.key != at.result || at.payload != at.result {
                        return Err(fail("Tuple RangeSlice payload/key placeholder is not canonical"));
                    }
                    if let (Some(root), Some(term)) = (key_range.lower, lower) {
                        check_recipe(root, *term)?;
                    }
                    if let (Some(root), Some(term)) = (key_range.upper, upper) {
                        check_recipe(root, *term)?;
                    }
                }
            }
            check_recipe(at.payload, payload)?;
            check_recipe(at.result, result)?;
            check_recipe(site.caller_surface.ok_or_else(|| fail("caller surface absent"))?, observation.receiver())?;
            check_recipe(site.proven_result.ok_or_else(|| fail("proven result absent"))?, result)?;
        }
    }
    if !required.is_empty() {
        return Err(ExecutableValidationError::PackageAuthority(
            "mandatory Tuple at result has missing executable descriptor".into(),
        ));
    }
    Ok(())
}

/// Actual installation identity, reconstructed by the existing executable
/// provenance dataflow. A prototype owner label is not activation authority.
fn validate_tuple_at_installations(
    image: &ExecutableImageV1,
    snapshot: &telos_semantic::SemanticSnapshot,
    activations: &[Option<PrototypeActivationProvenance>],
) -> Result<(), ExecutableValidationError> {
    for (index, prototype) in image.prototypes.iter().enumerate() {
        let has_expression_tuple_slot = prototype.code.iter().enumerate().any(|(ip, op)| {
            matches!(op, PortableInstructionV1::GetTupleSlot { .. })
                && !prototype.code[..ip].iter().any(|prev| matches!(prev, PortableInstructionV1::MatchTupleShape { .. }))
        });
        if !prototype.has_checked_pack_call_environments()
            && !prototype
                .send_sites
                .iter()
                .any(|site| site.tuple_at.is_some() || site.actual_scalar_arguments.is_some())
            && !has_expression_tuple_slot
        {
            continue;
        }

        let Some((root, callable)) = crate::artifact::tuple_body_owner(image, index) else {
            return Err(ExecutableValidationError::PackageAuthority(format!(
                "Tuple at native result authority: prototype {index} has no lexical body"
            )));
        };
        let root_prototype = image.prototypes.get(root).ok_or_else(|| {
            ExecutableValidationError::PackageAuthority(format!("Tuple at native result authority: prototype {index} has an absent lexical root {root}"))
        })?;
        let current_activation = activations.get(index).and_then(|row| row.as_ref());
        let root_activation = activations.get(root).and_then(|row| row.as_ref());

        let exact = match &root_prototype.owner {
            PrototypeOwnerV1::Callable { callable: root_callable } if root_callable == &callable => {
                // A detached module function has no class field layout. Its
                // exact installation is proved by the detached method table;
                // nested blocks additionally require a reachable activation
                // produced from that authenticated root.
                let semantic_callable = telos_semantic::metadata::stable_identity::from_stable_callable(&callable);
                let module_function = semantic_callable.as_ref().is_ok_and(|id| id.is_module_function());
                let trait_or_conformance_method = semantic_callable.as_ref().is_ok_and(|id| {
                    matches!(id.owner, telos_semantic::identity::CallableOwnerId::Conformance(_))
                        || id.try_declaration_owner().is_some_and(|owner| snapshot.trait_surfaces.get(owner).is_some())
                });
                let installed = if module_function {
                    let mut methods = image.detached_methods.iter().filter(|entry| entry.callable == callable);
                    if let Some(entry) = methods.next()
                        && methods.next().is_none()
                        && let Some(ConstantRecipeV1::Method { recipe }) = image.constants.get(entry.method_constant.0 as usize)
                    {
                        method_body_prototype(image, entry.method_constant.0 as usize, &recipe.body)?.0 == Some(root)
                    } else {
                        false
                    }
                } else {
                    false
                };
                let root_exact = root_activation.is_some_and(|activation| {
                    matches!(&activation.conformance_caller, ProvenanceFact::Exact(Some(actual)) if actual == &callable)
                        && if module_function {
                            installed
                        } else if trait_or_conformance_method {
                            true
                        } else {
                            matches!(&activation.receiver, ProvenanceFact::Exact(_))
                        }
                });
                let current_exact = current_activation
                    .is_some_and(|activation| matches!(&activation.conformance_caller, ProvenanceFact::Exact(Some(actual)) if actual == &callable));
                root_exact && current_exact
            }
            PrototypeOwnerV1::ModuleInitializer { module } => {
                let module_owned = image.modules.iter().any(|row| &row.identity == module);
                let root_exact = root_activation.is_some_and(|activation| matches!(activation.conformance_caller, ProvenanceFact::Exact(None)));
                let current_exact = current_activation.is_some_and(|activation| matches!(activation.conformance_caller, ProvenanceFact::Exact(None)));
                module_owned && root_exact && current_exact
            }
            _ => false,
        };
        if !exact {
            let detail = if matches!(root_prototype.owner, PrototypeOwnerV1::Callable { .. }) {
                format!("Tuple at native result authority: prototype {index} has no exact callable installation")
            } else {
                format!("Tuple at native result authority: prototype {index} has no exact module initializer activation")
            };
            return Err(ExecutableValidationError::PackageAuthority(detail));
        }
    }
    Ok(())
}

fn validate_tuple_at_semantic_prefix(
    local: &telos_semantic::SemanticSnapshot,
    prefix: &telos_semantic::SemanticSnapshot,
) -> Result<(), ExecutableValidationError> {
    let mut budget = telos_semantic::types::outcome::QueryBudget::artifact_validation_default();
    let cancel = telos_semantic::types::outcome::CancellationToken::new();
    telos_semantic::core_surface::tuple_calls::validate_tuple_at_observation_prefix(local, prefix, &mut budget, &cancel)
        .map_err(ExecutableValidationError::PackageAuthority)
}

fn validate_module_coverage(image: &ExecutableImageV1, context: &ExecutableValidationContext<'_>) -> Result<(), ExecutableValidationError> {
    let actual_modules = image.modules.iter().map(|module| module.identity.clone()).collect::<BTreeSet<_>>();
    for module in context.linked_modules.keys() {
        if !actual_modules.contains(module) {
            return Err(ExecutableValidationError::MissingP7Module(module.clone()));
        }
    }
    for module in &actual_modules {
        if !context.has_semantic_module(module) {
            return Err(ExecutableValidationError::UnknownP7Module(module.clone()));
        }
    }

    for module in &image.modules {
        let Some(linked) = context.linked_modules.get(&module.identity) else {
            return Err(ExecutableValidationError::UnknownP7Module(module.identity.clone()));
        };
        if module.linked_reads.len() != linked.linked_reads.len() {
            return Err(ExecutableValidationError::LinkedReadMismatch {
                module: module.identity.clone(),
                index: module.linked_reads.len().min(linked.linked_reads.len()),
            });
        }
        for (index, (actual, expected)) in module.linked_reads.iter().zip(&linked.linked_reads).enumerate() {
            let matches = match (actual, expected) {
                (PortableLinkedReadV1::Module { module: actual }, LinkedReadSpec::Module(expected)) => actual == &to_stable_module(expected),
                (PortableLinkedReadV1::Binding { module, name }, LinkedReadSpec::Binding(expected)) => {
                    module == &to_stable_module(&expected.module) && name == expected.name.as_ref()
                }
                (PortableLinkedReadV1::StaticConstant { module, name }, LinkedReadSpec::Binding(expected)) => {
                    module == &to_stable_module(&expected.module)
                        && name == expected.name.as_ref()
                        && context.has_semantic_static_constant(&StableStaticConstantRef {
                            module: module.clone(),
                            name: name.clone().into_boxed_str(),
                        })
                }
                _ => false,
            };
            if !matches {
                return Err(ExecutableValidationError::LinkedReadMismatch {
                    module: module.identity.clone(),
                    index,
                });
            }
        }
        for dependency in &linked.runtime_dependencies {
            let stable = to_stable_module(dependency);
            if !context.has_semantic_module(&stable) {
                return Err(ExecutableValidationError::MissingLinkedDependency(stable));
            }
        }
    }
    Ok(())
}

fn validate_bootstrap_dependencies(image: &ExecutableImageV1, context: &ExecutableValidationContext<'_>) -> Result<(), ExecutableValidationError> {
    let eager_positions = image
        .bootstrap
        .eager_modules
        .iter()
        .enumerate()
        .map(|(index, row)| (row.module.clone(), index))
        .collect::<BTreeMap<_, _>>();

    for (index, row) in image.bootstrap.eager_modules.iter().enumerate() {
        let Some(linked) = context.linked_modules.get(&row.module) else {
            return Err(ExecutableValidationError::UnknownP7Module(row.module.clone()));
        };
        for dependency in &linked.runtime_dependencies {
            let dependency = to_stable_module(dependency);
            let Some(dependency_index) = eager_positions.get(&dependency) else {
                return Err(ExecutableValidationError::BootstrapDependencyOrder {
                    module: Box::new(row.module.clone()),
                    dependency: Box::new(dependency),
                });
            };
            if *dependency_index >= index {
                return Err(ExecutableValidationError::BootstrapDependencyOrder {
                    module: Box::new(row.module.clone()),
                    dependency: Box::new(dependency),
                });
            }
        }
    }
    Ok(())
}

fn validate_native_anchors(image: &ExecutableImageV1) -> Result<(), ExecutableValidationError> {
    let catalog_fingerprint = telos_native_surface::catalog_fingerprint().0;
    let mut expected = crate::native::PRIMITIVES
        .iter()
        .map(|descriptor| expected_native_anchor(descriptor, &catalog_fingerprint))
        .chain(
            crate::native::MODULE_FUNCTION_PRIMITIVES
                .iter()
                .map(|descriptor| expected_module_function_anchor(descriptor, &catalog_fingerprint)),
        )
        .chain(
            crate::native::TRAIT_DEFAULT_PRIMITIVES
                .iter()
                .map(|descriptor| expected_trait_default_anchor(descriptor, &catalog_fingerprint)),
        )
        .collect::<Result<Vec<_>, _>>()?;
    expected.sort_by(|left, right| left.binding_key.cmp(&right.binding_key));

    if image.native_anchors.len() != expected.len() {
        return Err(ExecutableValidationError::NativeAnchorCount {
            found: image.native_anchors.len(),
            expected: expected.len(),
        });
    }
    for (actual, expected) in image.native_anchors.iter().zip(expected) {
        if actual.binding_key != expected.binding_key {
            return Err(ExecutableValidationError::NativeAnchorMismatch {
                binding_key: actual.binding_key.clone(),
                field: "binding key",
            });
        }
        if actual.owner != expected.owner {
            return Err(ExecutableValidationError::NativeAnchorMismatch {
                binding_key: actual.binding_key.clone(),
                field: "owner",
            });
        }
        if actual.signature != expected.signature {
            return Err(ExecutableValidationError::NativeAnchorMismatch {
                binding_key: actual.binding_key.clone(),
                field: "selector or signature shape",
            });
        }
        if actual.contract_identity != expected.contract_identity {
            return Err(ExecutableValidationError::NativeAnchorMismatch {
                binding_key: actual.binding_key.clone(),
                field: "native ABI contract identity",
            });
        }
    }
    Ok(())
}

fn expected_native_signature(binding_key: &str, selector_text: &str, supports_rest: bool) -> Result<MethodSignatureV1, ExecutableValidationError> {
    use telos_common::selector::{Selector, SelectorKind, SelectorSlot};
    use telos_compiler_artifact::executable::constant::MethodSignatureKindV1;

    let selector = Selector::try_decode_exact(selector_text).map_err(|error| ExecutableValidationError::InvalidHostNativeDescriptor {
        binding_key: binding_key.to_owned(),
        reason: error.to_string(),
    })?;
    let has_rest = supports_rest && selector_text.contains("***");
    let fixed_slots = if has_rest {
        &selector.slots[..selector.slots.len().saturating_sub(1)]
    } else {
        &selector.slots
    };
    let fixed_positionals = u8::try_from(fixed_slots.iter().filter(|slot| matches!(slot, SelectorSlot::Positional)).count()).map_err(|_| {
        ExecutableValidationError::InvalidHostNativeDescriptor {
            binding_key: binding_key.to_owned(),
            reason: "fixed positional count exceeds the executable ABI".into(),
        }
    })?;
    let setter_value = matches!(selector.kind, SelectorKind::Setter | SelectorKind::SubscriptSet);
    let positional_arity = fixed_positionals
        .checked_add(u8::from(setter_value))
        .ok_or_else(|| ExecutableValidationError::InvalidHostNativeDescriptor {
            binding_key: binding_key.to_owned(),
            reason: "positional arity exceeds the executable ABI".into(),
        })?;
    let slot_count = if selector.kind == SelectorKind::Method && has_rest {
        selector.slots.len().saturating_sub(1)
    } else {
        selector.slots.len()
    };
    let slot_count = u8::try_from(slot_count).map_err(|_| ExecutableValidationError::InvalidHostNativeDescriptor {
        binding_key: binding_key.to_owned(),
        reason: "selector slot count exceeds the executable ABI".into(),
    })?;
    let kind = match selector.kind {
        SelectorKind::Getter => MethodSignatureKindV1::Getter,
        SelectorKind::Setter => MethodSignatureKindV1::Setter,
        SelectorKind::Method => MethodSignatureKindV1::Method { slots: slot_count },
        SelectorKind::SubscriptGet => MethodSignatureKindV1::SubscriptGet { slots: slot_count },
        SelectorKind::SubscriptSet => MethodSignatureKindV1::SubscriptSet { slots: slot_count },
    };
    let rest = has_rest.then(|| RestLayoutV1 {
        fixed_positionals,
        fixed_labels: fixed_slots
            .iter()
            .filter_map(|slot| match slot {
                SelectorSlot::Label(label) => Some(label.clone()),
                SelectorSlot::Positional => None,
            })
            .collect(),
        mode: RestModeV1::Complete { param_index: 0 },
    });
    Ok(MethodSignatureV1 {
        selector: selector_text.to_owned(),
        kind,
        positional_arity,
        rest,
    })
}

fn expected_native_anchor(
    descriptor: &crate::native::PrimitiveDescriptor,
    catalog_fingerprint: &[u8; 16],
) -> Result<PortableNativeAnchorV1, ExecutableValidationError> {
    let key = descriptor.surface.key;
    let binding_key = crate::native::primitive_binding_key(key);
    let signature = expected_native_signature(&binding_key, key.selector, true)?;
    let owner = StableClassRefV1 {
        declaration: to_stable_declaration(&telos_semantic::core_surface::universe_declaration(key.owner)),
        side: match key.side {
            telos_native_meta::NativeDispatch::Instance => StableDispatchSide::Instance,
            telos_native_meta::NativeDispatch::Class => StableDispatchSide::Class,
        },
    };
    let abi = match descriptor.abi {
        telos_native_meta::PrimitiveAbi::Value => "value",
        telos_native_meta::PrimitiveAbi::Shape => "shape",
    };
    let contract_identity = format!("native-surface-catalog-v1:{}:primitive-abi:{abi}", hex_digest(catalog_fingerprint));

    Ok(PortableNativeAnchorV1 {
        binding_key,
        owner,
        signature,
        contract_identity: Some(contract_identity),
    })
}

pub(super) fn expected_trait_default_anchor(
    descriptor: &crate::native::TraitDefaultPrimitiveDescriptor,
    catalog_fingerprint: &[u8; 16],
) -> Result<PortableNativeAnchorV1, ExecutableValidationError> {
    let key = descriptor.key;
    let binding_key = crate::native::trait_default_binding_key(key);
    let callable = crate::native::trait_default_callable(key).map_err(|reason| ExecutableValidationError::InvalidHostNativeDescriptor {
        binding_key: binding_key.clone(),
        reason,
    })?;
    let signature = expected_native_signature(&binding_key, key.selector, false)?;
    let owner = StableClassRefV1 {
        declaration: to_stable_declaration(callable.declaration_owner()),
        side: StableDispatchSide::Instance,
    };
    Ok(PortableNativeAnchorV1 {
        binding_key,
        owner,
        signature,
        contract_identity: Some(format!("native-trait-default-v1:{}:primitive-abi:value", hex_digest(catalog_fingerprint))),
    })
}

fn expected_module_function_anchor(
    descriptor: &crate::native::ModuleFunctionPrimitiveDescriptor,
    catalog_fingerprint: &[u8; 16],
) -> Result<PortableNativeAnchorV1, ExecutableValidationError> {
    let key = descriptor.key;
    let binding_key = crate::native::registry::module_function_binding_key(key);
    let module_id = crate::native::registry::module_function_module_id(key).map_err(|reason| ExecutableValidationError::InvalidHostNativeDescriptor {
        binding_key: binding_key.clone(),
        reason,
    })?;
    let signature = expected_native_signature(&binding_key, key.selector, false)?;
    let owner = StableClassRefV1 {
        declaration: to_stable_declaration(&telos_semantic::identity::module_behavior_declaration(module_id)),
        side: StableDispatchSide::Instance,
    };
    let abi = match descriptor.entry {
        crate::native::PrimitiveEntry::Value(_) => "value",
        crate::native::PrimitiveEntry::Shape(_) => "shape",
    };
    let contract_identity = format!("native-module-function-v1:{}:primitive-abi:{abi}", hex_digest(catalog_fingerprint));

    Ok(PortableNativeAnchorV1 {
        binding_key,
        owner,
        signature,
        contract_identity: Some(contract_identity),
    })
}

fn validate_primordial_roles(image: &ExecutableImageV1) -> Result<(), ExecutableValidationError> {
    let mut expected = telos_native_meta::UNIVERSE_BINDINGS
        .iter()
        .map(|binding| PrimordialRoleV1 {
            role: format!("universe:{}", binding.key.name()),
            class: StableClassRefV1 {
                declaration: to_stable_declaration(&telos_semantic::core_surface::universe_declaration(binding.key)),
                side: StableDispatchSide::Instance,
            },
        })
        .collect::<Vec<_>>();
    expected.sort_by(|left, right| left.role.cmp(&right.role));

    if image.primordial_roles.len() != expected.len() {
        return Err(ExecutableValidationError::PrimordialRoleCount {
            found: image.primordial_roles.len(),
            expected: expected.len(),
        });
    }
    for (actual, expected) in image.primordial_roles.iter().zip(&expected) {
        if actual != expected {
            return Err(ExecutableValidationError::PrimordialRoleMismatch { role: actual.role.clone() });
        }
    }

    let expected_runtime_roles = expected.iter().map(|role| role.role.clone()).collect::<Vec<_>>();
    if image.bootstrap.native_runtime_roles != expected_runtime_roles {
        return Err(ExecutableValidationError::PrimordialRoleMismatch {
            role: "bootstrap native runtime role list".into(),
        });
    }
    for class in &image.classes {
        if let PortableClassAllocationV1::Primordial { role } = &class.allocation {
            let Some(expected_role) = expected.iter().find(|expected| expected.role == *role) else {
                return Err(ExecutableValidationError::PrimordialRoleMismatch { role: role.clone() });
            };
            if expected_role.class != class.class {
                return Err(ExecutableValidationError::PrimordialRoleMismatch { role: role.clone() });
            }
        }
    }
    for role in &expected {
        let Some(class) = image.classes.iter().find(|row| row.class == role.class) else {
            return Err(ExecutableValidationError::PrimordialClassMissing { role: role.role.clone() });
        };
        if !matches!(&class.allocation, PortableClassAllocationV1::Primordial { role: class_role } if class_role == &role.role) {
            return Err(ExecutableValidationError::PrimordialRoleMismatch { role: role.role.clone() });
        }
    }
    Ok(())
}

fn validate_classes(image: &ExecutableImageV1, context: &ExecutableValidationContext<'_>) -> Result<(), ExecutableValidationError> {
    let mut class_index = BTreeMap::new();
    let carries_class_policy = image.compatibility.executable_schema >= telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V5;
    for (index, row) in image.classes.iter().enumerate() {
        if class_index.insert((row.class.declaration.clone(), row.class.side), index).is_some() {
            return Err(ExecutableValidationError::InvalidClassLayout {
                class: row.class.clone(),
                detail: "duplicate class recipe".to_owned(),
            });
        }
    }

    for row in &image.classes {
        if carries_class_policy && row.sealed && !row.is_base {
            return Err(ExecutableValidationError::InvalidClassLayout {
                class: row.class.clone(),
                detail: "sealed class must also be marked as a base class".to_owned(),
            });
        }
        if carries_class_policy && row.class.side == StableDispatchSide::Instance {
            if let Some(&class_side_index) = class_index.get(&(row.class.declaration.clone(), StableDispatchSide::Class)) {
                let class_side = &image.classes[class_side_index];
                if class_side.is_base != row.is_base || class_side.sealed != row.sealed || class_side.is_abstract {
                    return Err(ExecutableValidationError::InvalidClassLayout {
                        class: row.class.clone(),
                        detail: "generated metaclass policy must mirror its instance class, with abstractness kept off the class object".to_owned(),
                    });
                }
            }
        }
        if !context.has_semantic_module(&row.class.declaration.module) {
            return Err(ExecutableValidationError::UnknownClassModule(row.class.declaration.module.clone()));
        }
        if !context.has_semantic_declaration(&row.class.declaration) {
            return Err(ExecutableValidationError::UnknownP7Declaration(row.class.declaration.clone()));
        }
        if !context.has_semantic_class(&row.class) {
            return Err(ExecutableValidationError::UnknownP7Declaration(row.class.declaration.clone()));
        }
        let Some(metaclass) = &row.metaclass else {
            return Err(ExecutableValidationError::InvalidClassLayout {
                class: row.class.clone(),
                detail: "class recipe has no metaclass".to_owned(),
            });
        };
        let expected_metaclass_side = match row.class.side {
            StableDispatchSide::Instance => StableDispatchSide::Class,
            StableDispatchSide::Class => StableDispatchSide::Instance,
        };
        if metaclass.side != expected_metaclass_side {
            return Err(ExecutableValidationError::InvalidClassLayout {
                class: row.class.clone(),
                detail: format!("metaclass reference is not on the expected {expected_metaclass_side:?} dispatch side"),
            });
        }
        // B2-META-01: `Any.class.superclass == Class` crosses dispatch sides. It is
        // legal only on the metaclass of a root (an instance row with no superclass).
        let root_metaclass_edge = row.class.side == StableDispatchSide::Class
            && class_index
                .get(&(row.class.declaration.clone(), StableDispatchSide::Instance))
                .is_some_and(|&index| image.classes[index].superclass.is_none());
        if carries_class_policy && row.superclass.as_ref().is_some_and(|superclass| superclass.side != row.class.side) && !root_metaclass_edge {
            return Err(ExecutableValidationError::InvalidClassLayout {
                class: row.class.clone(),
                detail: "superclass edge must remain on the class recipe's dispatch side".to_owned(),
            });
        }
        for reference in row.superclass.iter().chain(row.metaclass.iter()) {
            let Some(&parent_index) = class_index.get(&(reference.declaration.clone(), reference.side)) else {
                return Err(ExecutableValidationError::MissingClassRecipe(reference.clone()));
            };
            let parent = &image.classes[parent_index];
            if carries_class_policy && row.class.side == reference.side {
                if reference.side == StableDispatchSide::Instance && is_sum_data(&reference.declaration) && !is_sum_root(context, &row.class.declaration) {
                    return Err(ExecutableValidationError::InvalidClassLayout {
                        class: row.class.clone(),
                        detail: "only data sum roots may extend SumData".to_owned(),
                    });
                }
                if !parent.is_base && !is_sum_variant_edge(context, reference, &row.class) {
                    return Err(ExecutableValidationError::InvalidClassLayout {
                        class: row.class.clone(),
                        detail: format!("superclass {:?} is not marked as a base class", reference.declaration),
                    });
                }
                if parent.sealed && !sealed_extension_allowed(&parent.class.declaration.module, &row.class.declaration.module) {
                    return Err(ExecutableValidationError::InvalidClassLayout {
                        class: row.class.clone(),
                        detail: format!("superclass {:?} is sealed to its declaring module", reference.declaration),
                    });
                }
            }
        }
        if row.field_count > u32::from(u16::MAX) + 1 {
            return Err(ExecutableValidationError::InvalidClassLayout {
                class: row.class.clone(),
                detail: "field count exceeds the portable field-slot address space".to_owned(),
            });
        }
        let mut field_slots = BTreeSet::new();
        let mut field_names = BTreeSet::new();
        for field in &row.fields {
            if field.slot >= row.field_count || !field_slots.insert(field.slot) || !field_names.insert(&field.name) {
                return Err(ExecutableValidationError::InvalidClassLayout {
                    class: row.class.clone(),
                    detail: format!("field {} has a duplicate name or duplicate/out-of-range slot {}", field.name, field.slot),
                });
            }
        }
        let mut immutable_slots = BTreeSet::new();
        for slot in &row.immutable_slots {
            if *slot >= row.field_count || !immutable_slots.insert(*slot) {
                return Err(ExecutableValidationError::InvalidClassLayout {
                    class: row.class.clone(),
                    detail: format!("immutable slot {slot} is duplicated or out of range"),
                });
            }
        }
        for field in context
            .fields
            .iter()
            .filter(|field| field.owner == row.class.declaration && field.side == row.class.side)
        {
            if !row.fields.iter().any(|layout| layout.name == field.name.as_ref()) {
                return Err(ExecutableValidationError::InvalidClassLayout {
                    class: row.class.clone(),
                    detail: format!("P7 field {} is absent from the runtime layout", field.name),
                });
            }
        }
    }

    let mut state = vec![0u8; image.classes.len()];
    for start in 0..image.classes.len() {
        if state[start] != 0 {
            continue;
        }
        let mut path = Vec::new();
        let mut current = Some(start);
        while let Some(index) = current {
            match state[index] {
                1 => return Err(ExecutableValidationError::SuperclassCycle(image.classes[index].class.clone())),
                2 => break,
                _ => {
                    state[index] = 1;
                    path.push(index);
                    current = image.classes[index]
                        .superclass
                        .as_ref()
                        .and_then(|superclass| class_index.get(&(superclass.declaration.clone(), superclass.side)).copied());
                }
            }
        }
        for index in path {
            state[index] = 2;
        }
    }
    Ok(())
}

/// Ensures executable class recipes project canonical semantic inheritance
/// policy rather than establishing a second source of truth.
///
/// Current (schema 5+) source-declared instance-side recipes must have a
/// canonical policy row: a missing row is an error, never "skip", "closed" or
/// "concrete". Primordial recipes are checked by the primordial publication
/// boundary, which installs the validated policy onto the provisional kernel
/// objects.
fn validate_class_policy_authority(
    image: &ExecutableImageV1,
    prefixes: &[&ExecutableImageV1],
    snapshot: &telos_semantic::SemanticSnapshot,
) -> Result<(), ExecutableValidationError> {
    if image.compatibility.executable_schema < telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V5 {
        return Ok(());
    }

    for row in &image.classes {
        if row.sealed && !row.is_base {
            return Err(ExecutableValidationError::InvalidClassLayout {
                class: row.class.clone(),
                detail: "executable class recipe is sealed but not a base class".to_owned(),
            });
        }
        let source_declared = matches!(
            row.allocation,
            telos_compiler_artifact::executable::module::PortableClassAllocationV1::SourceDeclared
        );
        if row.class.side == StableDispatchSide::Instance && source_declared {
            let declaration = telos_semantic::metadata::stable_identity::from_stable_declaration(&row.class.declaration).map_err(|error| {
                ExecutableValidationError::InvalidClassLayout {
                    class: row.class.clone(),
                    detail: format!("class identity cannot be resolved for hierarchy policy: {error}"),
                }
            })?;
            let policy = snapshot
                .hierarchy
                .inheritance_policy(&declaration)
                .ok_or_else(|| ExecutableValidationError::InvalidClassLayout {
                    class: row.class.clone(),
                    detail: "canonical inheritance policy is missing for a current source-declared class".to_owned(),
                })?;
            if row.is_base != policy.is_base || row.sealed != policy.is_sealed {
                return Err(ExecutableValidationError::InvalidClassLayout {
                    class: row.class.clone(),
                    detail: format!(
                        "executable inheritance policy (base={}, sealed={}) disagrees with semantic policy (base={}, sealed={})",
                        row.is_base, row.sealed, policy.is_base, policy.is_sealed
                    ),
                });
            }
            // `data` declarations (sum roots and products) are derived from their
            // enum/data semantics and carry no class-instantiation row; only `class`
            // declarations need canonical instantiation facts.
            match snapshot.class_instantiation.get(&declaration) {
                Some(instantiation) => {
                    if row.is_abstract != instantiation.is_effectively_abstract() {
                        return Err(ExecutableValidationError::InvalidClassLayout {
                            class: row.class.clone(),
                            detail: format!(
                                "executable abstractness ({}) disagrees with canonical class instantiation (declared={}, unresolved requirements={})",
                                row.is_abstract,
                                instantiation.declared_abstract,
                                instantiation.unresolved.len()
                            ),
                        });
                    }
                }
                None if snapshot.enum_semantics.enum_info(&declaration).is_some() || snapshot.data_semantics.data_info(&declaration).is_some() => {}
                None => {
                    return Err(ExecutableValidationError::InvalidClassLayout {
                        class: row.class.clone(),
                        detail: "canonical class instantiation facts are missing for a current source-declared class".to_owned(),
                    });
                }
            }
        }

        // Primordial instance rows are kernel objects seeded by bootstrap; the
        // seed is not an independent authority. Wherever the snapshot carries
        // canonical facts for the declaration they must agree. Runtime-only
        // case classes (`True`, `Some`, ...) have no declaration row and are
        // governed by their parent's policy instead.
        if row.class.side == StableDispatchSide::Instance
            && matches!(
                row.allocation,
                telos_compiler_artifact::executable::module::PortableClassAllocationV1::Primordial { .. }
            )
        {
            let declaration = telos_semantic::metadata::stable_identity::from_stable_declaration(&row.class.declaration).map_err(|error| {
                ExecutableValidationError::InvalidClassLayout {
                    class: row.class.clone(),
                    detail: format!("primordial class identity cannot be resolved for hierarchy policy: {error}"),
                }
            })?;
            if let Some(policy) = snapshot.hierarchy.inheritance_policy(&declaration)
                && (row.is_base != policy.is_base || row.sealed != policy.is_sealed)
            {
                return Err(ExecutableValidationError::InvalidClassLayout {
                    class: row.class.clone(),
                    detail: format!(
                        "primordial inheritance policy (base={}, sealed={}) disagrees with semantic policy (base={}, sealed={})",
                        row.is_base, row.sealed, policy.is_base, policy.is_sealed
                    ),
                });
            }
            if let Some(instantiation) = snapshot.class_instantiation.get(&declaration) {
                // Source data sums have no `abstract` modifier: their lack of
                // direct allocation is derived ADT policy, so the seed may be
                // abstract even when the modifier product is concrete. A
                // canonically abstract class must still be abstract.
                let derived_sum = snapshot.enum_semantics.enum_info(&declaration).is_some();
                let expected = instantiation.is_effectively_abstract();
                let agrees = if derived_sum {
                    row.is_abstract || !expected
                } else {
                    row.is_abstract == expected
                };
                if !agrees {
                    return Err(ExecutableValidationError::InvalidClassLayout {
                        class: row.class.clone(),
                        detail: format!(
                            "primordial abstractness ({}) disagrees with canonical class instantiation (effectively abstract={expected}, derived sum={derived_sum})",
                            row.is_abstract
                        ),
                    });
                }
            }
        }

        if let Some(superclass) = &row.superclass
            && row.class.side == StableDispatchSide::Instance
            && superclass.side == StableDispatchSide::Instance
        {
            let declaration = telos_semantic::metadata::stable_identity::from_stable_declaration(&superclass.declaration).map_err(|error| {
                ExecutableValidationError::InvalidClassLayout {
                    class: row.class.clone(),
                    detail: format!("superclass identity cannot be resolved for hierarchy policy: {error}"),
                }
            })?;
            let (is_base, is_sealed, variant_edge) = if let Some(policy) = snapshot.hierarchy.inheritance_policy(&declaration) {
                // Variant edges are structural (see `is_sum_variant_edge`): a non-base sum
                // root is extended only by its own generated variants.
                let variant_edge = snapshot.enum_semantics.enum_info(&declaration).is_some_and(|info| {
                    superclass.declaration.module == row.class.declaration.module
                        && info.variants.iter().any(|variant_id| {
                            snapshot.enum_semantics.variant_info(variant_id).is_some_and(|variant| {
                                variant
                                    .id
                                    .selector
                                    .name()
                                    .is_some_and(|name| row.class.declaration.path.last().is_some_and(|last| last.as_ref() == name))
                            })
                        })
                });
                (policy.is_base, policy.is_sealed, variant_edge)
            } else if !image
                .modules
                .iter()
                .any(|module| module.identity.project == superclass.declaration.module.project)
                && let Some(upstream) = prefixes
                    .iter()
                    .find_map(|prefix| prefix.classes.iter().find(|candidate| &candidate.class == superclass))
            {
                // Upstream superclasses (for example `universe.object::Object` inside
                // a package image) were already validated against their owning prefix
                // snapshot; their `ClassRecipeV1` carries their authoritative policy.
                (upstream.is_base, upstream.sealed, false)
            } else {
                return Err(ExecutableValidationError::InvalidClassLayout {
                    class: row.class.clone(),
                    detail: format!("canonical inheritance policy is missing for superclass {:?}", superclass.declaration),
                });
            };
            if !is_base && !variant_edge {
                return Err(ExecutableValidationError::InvalidClassLayout {
                    class: row.class.clone(),
                    detail: format!("semantic superclass {:?} is not marked as a base class", superclass.declaration),
                });
            }
            if is_sealed && !sealed_extension_allowed(&superclass.declaration.module, &row.class.declaration.module) {
                return Err(ExecutableValidationError::InvalidClassLayout {
                    class: row.class.clone(),
                    detail: format!("semantic superclass {:?} is sealed to its declaring module", superclass.declaration),
                });
            }
        }
    }
    Ok(())
}

/// Whether a class declared in `child` may directly extend a sealed class declared
/// in `parent`. Sealed means same-module, except that the VM lets privileged Universe
/// modules extend sealed Universe classes (`vm/api.rs`, `is_privileged_universe_module`);
/// the codec mirrors that, since the sealed callable family spans several Universe modules.
fn sealed_extension_allowed(parent: &telos_type_meta::identity::StableModuleRef, child: &telos_type_meta::identity::StableModuleRef) -> bool {
    fn is_universe(module: &telos_type_meta::identity::StableModuleRef) -> bool {
        matches!(&module.project, telos_type_meta::identity::StableProjectRef::Builtin { namespace, .. } if namespace.as_ref() == "universe")
    }
    parent == child || (is_universe(parent) && is_universe(child))
}

/// Whether `child` is a generated variant class of the `data` sum root `parent`.
/// Variant classes extend their sum root structurally; they are never user subclasses,
/// so the "superclass must be base" rule does not apply to them. The sum's variant list
/// in the semantic snapshot is the authority: the child must live in the same module
/// and be named by one of the root's variant selectors.
fn is_sum_variant_edge(context: &ExecutableValidationContext<'_>, parent: &StableClassRefV1, child: &StableClassRefV1) -> bool {
    context.enum_variants.get(&parent.declaration).is_some_and(|variants| {
        child.declaration.module == parent.declaration.module
            && variants.iter().any(|variant| {
                variant.owner == parent.declaration
                    && context
                        .enum_variant_names
                        .get(variant)
                        .is_some_and(|name| child.declaration.path.last().map(|last| last.as_ref()) == Some(name.as_ref()))
            })
    })
}

/// Whether `declaration` is a `data` sum root (an enum in the semantic snapshot).
fn is_sum_root(context: &ExecutableValidationContext<'_>, declaration: &telos_type_meta::identity::StableDeclarationRef) -> bool {
    context.enum_variants.contains_key(declaration)
}

/// Whether `declaration` is the canonical `SumData` class in the Universe project.
fn is_sum_data(declaration: &telos_type_meta::identity::StableDeclarationRef) -> bool {
    matches!(&declaration.module.project, telos_type_meta::identity::StableProjectRef::Builtin { namespace, .. } if namespace.as_ref() == "universe")
        && declaration.path.len() == 1
        && declaration.path[0].as_ref() == "SumData"
}

fn validate_prototype_owner_shape(image: &ExecutableImageV1) -> Result<(), ExecutableValidationError> {
    let mut initializer_owners = BTreeSet::new();
    let mut callable_owners = BTreeSet::new();
    let mut nested_owners = BTreeSet::new();
    for (index, prototype) in image.prototypes.iter().enumerate() {
        match &prototype.owner {
            PrototypeOwnerV1::ModuleInitializer { module } => {
                if !initializer_owners.insert(module.clone()) {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "module initializer prototypes",
                        index,
                        detail: format!("duplicate initializer for {module:?}"),
                    });
                }
            }
            PrototypeOwnerV1::Callable { callable } => {
                if !callable_owners.insert(callable.clone()) {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "callable prototypes",
                        index,
                        detail: format!("duplicate prototype for {callable:?}"),
                    });
                }
            }
            PrototypeOwnerV1::Nested { parent, ordinal } => {
                let parent_index = parent.0 as usize;
                if parent_index >= index {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "nested prototype owners",
                        index,
                        detail: format!("parent prototype {} is not earlier than its child", parent.0),
                    });
                }
                if !nested_owners.insert((parent.0, *ordinal)) {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "nested prototype owners",
                        index,
                        detail: format!("duplicate child ordinal {ordinal} for parent {}", parent.0),
                    });
                }
                let parent = &image.prototypes[parent_index];
                let expected_module = prototype_module(image, parent_index)?;
                let actual_module = prototype_module(image, index)?;
                if expected_module != actual_module {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "nested prototype owners",
                        index,
                        detail: "nested prototype changed its canonical module owner".to_owned(),
                    });
                }
                for (capture_index, capture) in prototype.upvalues.iter().enumerate() {
                    let valid = match capture {
                        UpvalueCaptureV1::Local(slot) => *slot < parent.max_slots,
                        UpvalueCaptureV1::Upvalue(slot) => (*slot as usize) < parent.upvalues.len(),
                    };
                    if !valid {
                        return Err(ExecutableValidationError::InvalidClosureCapture {
                            child: index,
                            parent: parent_index,
                            detail: format!("capture {capture_index} refers to an absent parent slot"),
                        });
                    }
                }
            }
        }
    }
    Ok(())
}

fn validate_formal_prototype_owner_authority(image: &ExecutableImageV1, context: &ExecutableValidationContext<'_>) -> Result<(), ExecutableValidationError> {
    for prototype in &image.prototypes {
        match &prototype.owner {
            PrototypeOwnerV1::ModuleInitializer { module } if !context.has_semantic_module(module) => {
                return Err(ExecutableValidationError::UnknownP7Module(module.clone()));
            }
            PrototypeOwnerV1::Callable { callable } => {
                let module = callable_module(callable);
                if !context.has_semantic_module(module) {
                    return Err(ExecutableValidationError::UnknownCallableModule(module.clone()));
                }
                if !context.has_semantic_callable(callable) {
                    return Err(ExecutableValidationError::UnknownP7Callable(Box::new(callable.clone())));
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn validate_package_prototype_owner_authority(
    image: &ExecutableImageV1,
    scope: &BTreeSet<StableModuleRef>,
    snapshot: &telos_semantic::SemanticSnapshot,
) -> Result<(), ExecutableValidationError> {
    let mut callable_counts = BTreeMap::new();
    for (id, _) in snapshot.callable_signatures.iter() {
        *callable_counts.entry(to_stable_callable(id)).or_insert(0usize) += 1;
    }
    for prototype in &image.prototypes {
        match &prototype.owner {
            PrototypeOwnerV1::ModuleInitializer { module } if !scope.contains(module) => {
                return Err(ExecutableValidationError::PackageAuthority(format!(
                    "initializer module {module:?} is outside package scope"
                )));
            }
            PrototypeOwnerV1::Callable { callable } if (!scope.contains(callable_module(callable)) || callable_counts.get(callable) != Some(&1)) => {
                return Err(ExecutableValidationError::PackageAuthority(format!(
                    "callable prototype {callable:?} lacks unique package snapshot authority"
                )));
            }
            _ => {}
        }
    }
    Ok(())
}

fn canonical_method_identity_selector(signature: &MethodSignatureV1) -> Result<telos_common::selector::Selector, String> {
    use telos_common::selector::Selector;

    let Some(rest) = signature.rest.as_ref() else {
        let selector = Selector::try_decode_exact(&signature.selector).map_err(|error| error.to_string())?;
        if selector.encode() != signature.selector {
            return Err("method selector is not canonical".into());
        }
        return Ok(selector);
    };

    let text = signature.selector.as_str();
    if text.starts_with('[') {
        return Err("rest method selector must be named".into());
    }
    let Some(open) = text.find('(') else {
        return Err("rest method selector is missing its parameter list".into());
    };
    if open == 0 || !text.ends_with(')') {
        return Err("rest method selector has invalid syntax".into());
    }
    let head = &text[..open];
    let inner = &text[open + 1..text.len() - 1];
    let mut fixed = Vec::new();
    let mut markers = Vec::new();
    if !inner.is_empty() {
        for token in inner.split(',') {
            if token != token.trim() || token.is_empty() {
                return Err("rest method selector is not canonical".into());
            }
            match token {
                "*" | "**" | "***" => markers.push(token),
                _ => fixed.push(token),
            }
        }
    }
    let expected: &[&str] = match &rest.mode {
        RestModeV1::Positional { .. } => &["*"],
        RestModeV1::Labeled { .. } => &["**"],
        RestModeV1::Complete { .. } => &["***"],
        RestModeV1::Split {
            positional_param_index,
            labeled_param_index,
        } if positional_param_index < labeled_param_index => &["*", "**"],
        RestModeV1::Split { .. } => &["**", "*"],
    };
    if markers.as_slice() != expected {
        return Err("rest method selector markers disagree with its rest mode".into());
    }

    let fixed_text = format!("{head}({})", fixed.join(","));
    let selector = Selector::try_decode_exact(&fixed_text).map_err(|error| error.to_string())?;
    if selector.encode() != fixed_text {
        return Err("fixed rest selector prefix is not canonical".into());
    }
    Ok(selector)
}

/// A same-shaped class primitive cannot substitute for a witnessed default,
/// and an unrelated detached method cannot borrow the default's anchor.
fn validate_trait_default_bindings(image: &ExecutableImageV1) -> Result<(), ExecutableValidationError> {
    use telos_compiler_artifact::executable::constant::{MethodBodyV1, VisibilityV1};
    for descriptor in crate::native::TRAIT_DEFAULT_PRIMITIVES {
        let binding_key = crate::native::trait_default_binding_key(descriptor.key);
        let callable = crate::native::trait_default_callable(descriptor.key).map_err(|reason| ExecutableValidationError::InvalidHostNativeDescriptor {
            binding_key: binding_key.clone(),
            reason,
        })?;
        let expected = to_stable_callable(&callable);
        let anchor_index = image.native_anchors.iter().position(|entry| entry.binding_key == binding_key);
        let invalid = |index| ExecutableValidationError::InvalidExecutableReference {
            table: "native trait defaults",
            index,
            detail: format!("expected exactly the detached callable for {binding_key}"),
        };
        let mut registered = None;
        for (index, constant) in image.constants.iter().enumerate() {
            let ConstantRecipeV1::Method { recipe } = constant else { continue };
            let MethodBodyV1::Native { anchor } = &recipe.body else { continue };
            if Some(anchor.0 as usize) != anchor_index {
                continue;
            }
            if registered.replace(index).is_some()
                || recipe.holder.is_some()
                || recipe.access_owner.is_some()
                || recipe.origin.module.as_ref() != Some(&image.native_anchors[anchor.0 as usize].owner.declaration.module)
                || !matches!(recipe.visibility, VisibilityV1::Public)
                || recipe.contracts.is_some()
                || !recipe.attributes.is_empty()
            {
                return Err(invalid(index));
            }
        }
        let mut bound = false;
        for method in &image.detached_methods {
            let index = method.method_constant.0 as usize;
            let selected = registered == Some(index);
            if selected != (method.callable == expected) || (selected && bound) {
                return Err(invalid(index));
            }
            bound |= selected;
        }
        if let Some(index) = registered
            && !bound
        {
            return Err(invalid(index));
        }
        let module = to_stable_module(callable.module());
        if image.modules.iter().any(|entry| entry.identity == module) && !bound {
            return Err(invalid(anchor_index.unwrap_or_default()));
        }
    }
    Ok(())
}

fn validate_method_recipes(image: &ExecutableImageV1) -> Result<(), ExecutableValidationError> {
    validate_trait_default_bindings(image)?;
    use telos_common::selector::{SelectorKind, SelectorSlot};
    use telos_compiler_artifact::executable::constant::{MethodBodyV1, MethodSignatureKindV1, RestModeV1};

    for (index, constant) in image.constants.iter().enumerate() {
        let ConstantRecipeV1::Method { recipe } = constant else {
            continue;
        };

        let invalid = |detail: String| ExecutableValidationError::InvalidExecutableReference {
            table: "method recipes",
            index,
            detail,
        };
        let selector = canonical_method_identity_selector(&recipe.signature).map_err(|error| invalid(format!("method recipe selector is invalid: {error}")))?;
        let fixed_slots = &selector.slots;
        let fixed_positionals = u8::try_from(fixed_slots.iter().filter(|slot| matches!(slot, SelectorSlot::Positional)).count())
            .map_err(|_| invalid("fixed positional count exceeds the executable ABI".to_owned()))?;
        let setter_value = matches!(selector.kind, SelectorKind::Setter | SelectorKind::SubscriptSet);
        let positional_arity = fixed_positionals
            .checked_add(u8::from(setter_value))
            .ok_or_else(|| invalid("positional arity exceeds the executable ABI".to_owned()))?;
        let slot_count = u8::try_from(selector.slots.len()).map_err(|_| invalid("selector slot count exceeds the executable ABI".to_owned()))?;
        let expected_kind = match selector.kind {
            SelectorKind::Getter => MethodSignatureKindV1::Getter,
            SelectorKind::Setter => MethodSignatureKindV1::Setter,
            SelectorKind::Method => MethodSignatureKindV1::Method { slots: slot_count },
            SelectorKind::SubscriptGet => MethodSignatureKindV1::SubscriptGet { slots: slot_count },
            SelectorKind::SubscriptSet => MethodSignatureKindV1::SubscriptSet { slots: slot_count },
        };
        if recipe.signature.kind != expected_kind || recipe.signature.positional_arity != positional_arity {
            return Err(invalid(
                "method signature kind or positional arity disagrees with its exact selector".to_owned(),
            ));
        }

        let fixed_labels = fixed_slots
            .iter()
            .filter_map(|slot| match slot {
                SelectorSlot::Label(label) => Some(label.as_str()),
                SelectorSlot::Positional => None,
            })
            .collect::<Vec<_>>();
        if let Some(rest) = &recipe.signature.rest {
            if rest.fixed_positionals != fixed_positionals || !rest.fixed_labels.iter().map(String::as_str).eq(fixed_labels.iter().copied()) {
                return Err(invalid("rest signature layout disagrees with the fixed selector prefix".to_owned()));
            }
        }
        if let Some(rest) = &recipe.signature.rest {
            let rest_parameters = if matches!(rest.mode, RestModeV1::Split { .. }) { 2 } else { 1 };
            let parameter_count = usize::from(rest.fixed_positionals)
                .checked_add(rest.fixed_labels.len())
                .and_then(|count| count.checked_add(rest_parameters))
                .ok_or_else(|| invalid("rest parameter count overflow".to_owned()))?;
            let valid_indices = match &rest.mode {
                RestModeV1::Positional { param_index } | RestModeV1::Labeled { param_index } | RestModeV1::Complete { param_index } => {
                    usize::from(*param_index) < parameter_count
                }
                RestModeV1::Split {
                    positional_param_index,
                    labeled_param_index,
                } => {
                    positional_param_index != labeled_param_index
                        && usize::from(*positional_param_index) < parameter_count
                        && usize::from(*labeled_param_index) < parameter_count
                }
            };
            if !matches!(recipe.signature.kind, MethodSignatureKindV1::Method { .. }) || !valid_indices {
                return Err(invalid("rest mode does not fit the method's parameter slots".to_owned()));
            }
        }

        match &recipe.body {
            MethodBodyV1::Native { anchor } => {
                let anchor_index = anchor.0 as usize;
                let Some(native_anchor) = image.native_anchors.get(anchor_index) else {
                    return Err(invalid(format!("native body references absent anchor {anchor_index}")));
                };
                let rest_shape_matches = match (&recipe.signature.rest, &native_anchor.signature.rest) {
                    (None, None) => true,
                    (Some(recipe_rest), Some(anchor_rest)) => {
                        recipe_rest.fixed_positionals == anchor_rest.fixed_positionals && recipe_rest.fixed_labels == anchor_rest.fixed_labels
                    }
                    _ => false,
                };
                if recipe.signature.selector != native_anchor.signature.selector
                    || recipe.signature.kind != native_anchor.signature.kind
                    || recipe.signature.positional_arity != native_anchor.signature.positional_arity
                    || !rest_shape_matches
                {
                    return Err(invalid(format!("native body signature shape disagrees with anchor {anchor_index}")));
                }
            }
            MethodBodyV1::Closure { template } => {
                let template_index = template.0 as usize;
                let Some(ConstantRecipeV1::ClosureTemplate { prototype: target, .. }) = image.constants.get(template_index) else {
                    return Err(invalid(format!("closure body references absent or non-template constant {template_index}")));
                };
                let prototype_index = target.0 as usize;
                let Some(prototype) = image.prototypes.get(prototype_index) else {
                    return Err(invalid(format!("closure body references absent prototype {prototype_index}")));
                };
                // Method dispatch validates selector labels and rest arguments
                // before entering the body. The compiler then flattens those
                // bound values into positional frame slots (including rest
                // bindings); a method-body prototype is not itself an
                // externally callable closure with the method's selector
                // shape.
                let expected_body_parameters = if let Some(rest) = &recipe.signature.rest {
                    let rest_parameters = if matches!(rest.mode, RestModeV1::Split { .. }) { 2 } else { 1 };
                    usize::from(rest.fixed_positionals)
                        .checked_add(rest.fixed_labels.len())
                        .and_then(|count| count.checked_add(rest_parameters))
                        .ok_or_else(|| invalid("method body parameter count overflow".to_owned()))?
                } else {
                    fixed_slots
                        .len()
                        .checked_add(usize::from(setter_value))
                        .ok_or_else(|| invalid("method body parameter count overflow".to_owned()))?
                };
                if prototype.parameters.fixed_positionals as usize != expected_body_parameters
                    || !prototype.parameters.fixed_labels.is_empty()
                    || prototype.parameters.rest.is_some()
                {
                    let found = &prototype.parameters;
                    return Err(invalid(format!(
                        "closure prototype {prototype_index} frame parameters disagree with its method binding layout: expected {expected_body_parameters} positional slots, found {} positional slots, {} labeled slots, rest {:?}",
                        found.fixed_positionals,
                        found.fixed_labels.len(),
                        found.rest,
                    )));
                }
            }
            MethodBodyV1::InheritedAlias { .. } | MethodBodyV1::AttributeProvided => {}
        }
    }
    Ok(())
}

fn validate_detached_methods(image: &ExecutableImageV1, context: &ExecutableValidationContext<'_>) -> Result<(), ExecutableValidationError> {
    for (index, detached) in image.detached_methods.iter().enumerate() {
        if !context.has_semantic_callable(&detached.callable) {
            return Err(ExecutableValidationError::UnknownP7Callable(Box::new(detached.callable.clone())));
        }
        let method_constant = detached.method_constant.0 as usize;
        let Some(ConstantRecipeV1::Method { recipe }) = image.constants.get(method_constant) else {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "detached methods",
                index,
                detail: format!("method constant {method_constant} is absent or is not a method recipe"),
            });
        };
        let canonical_selector =
            canonical_method_identity_selector(&recipe.signature).map_err(|detail| ExecutableValidationError::InvalidExecutableReference {
                table: "detached methods",
                index,
                detail: format!("method recipe selector is invalid: {detail}"),
            })?;
        if canonical_selector.encode() != detached.callable.selector.as_ref() {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "detached methods",
                index,
                detail: "method recipe selector does not match its P7 callable identity".to_owned(),
            });
        }
        match &recipe.body {
            telos_compiler_artifact::executable::constant::MethodBodyV1::Closure { template } => {
                let template_index = template.0 as usize;
                let Some(ConstantRecipeV1::ClosureTemplate { prototype, .. }) = image.constants.get(template_index) else {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "detached methods",
                        index,
                        detail: format!("closure body references absent or non-template constant {template_index}"),
                    });
                };
                let prototype_index = prototype.0 as usize;
                let Some(target) = image.prototypes.get(prototype_index) else {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "detached methods",
                        index,
                        detail: format!("closure body references absent prototype {prototype_index}"),
                    });
                };
                if !matches!(&target.owner, PrototypeOwnerV1::Callable { callable } if callable == &detached.callable) {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "detached methods",
                        index,
                        detail: format!("closure target prototype {prototype_index} is not owned by the detached P7 callable"),
                    });
                }
            }
            telos_compiler_artifact::executable::constant::MethodBodyV1::Native { anchor } => {
                let Some(native_anchor) = image.native_anchors.get(anchor.0 as usize) else {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "detached methods",
                        index,
                        detail: format!("native body references absent anchor {}", anchor.0),
                    });
                };
                if let telos_type_meta::identity::StableCallableOwnerRef::Declaration(decl) = &detached.callable.owner {
                    if matches!(decl.path.as_ref(), [segment] if segment.as_ref() == "<module-behavior>")
                        && (native_anchor.owner.declaration != *decl || native_anchor.owner.side != detached.callable.side)
                    {
                        return Err(ExecutableValidationError::InvalidExecutableReference {
                            table: "detached methods",
                            index,
                            detail: format!("native body anchor {} does not belong to module behavior callable", anchor.0),
                        });
                    }
                }
            }
            telos_compiler_artifact::executable::constant::MethodBodyV1::InheritedAlias { .. } => {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "detached methods",
                    index,
                    detail: "detached P7 method cannot be an inherited alias".into(),
                });
            }
            telos_compiler_artifact::executable::constant::MethodBodyV1::AttributeProvided => {}
        }
    }
    Ok(())
}

fn validate_prototypes(image: &ExecutableImageV1, context: &ExecutableValidationContext<'_>) -> Result<(), ExecutableValidationError> {
    validate_closure_template_constants(image, context)?;
    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        validate_prototype_operands(image, context, prototype_index, prototype)?;
    }
    Ok(())
}

fn validate_prototype_core_structure(image: &ExecutableImageV1) -> Result<(), ExecutableValidationError> {
    let activation_roles = classify_prototype_activation_roles(image)?;
    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        let source_map_index = prototype.source.0 as usize;
        let Some(source_map) = image.source_maps.get(source_map_index) else {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "prototype source maps",
                index: prototype_index,
                detail: format!("source map {source_map_index} is absent"),
            });
        };
        let owner_module = prototype_module(image, prototype_index)?;
        if &source_map.module != owner_module {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "prototype source maps",
                index: prototype_index,
                detail: "source map module does not match prototype owner".to_owned(),
            });
        }
        let mut labels = BTreeSet::new();
        if prototype.parameters.fixed_labels.iter().any(|label| label.is_empty() || !labels.insert(label)) {
            return Err(ExecutableValidationError::InvalidPrototypeLayout {
                prototype: prototype_index,
                detail: "parameter labels must be nonempty and unique".to_owned(),
            });
        }
        let entry_slots = prototype_entry_slots(prototype_index, prototype)?;
        if entry_slots > prototype.max_slots as usize {
            return Err(ExecutableValidationError::InvalidPrototypeLayout {
                prototype: prototype_index,
                detail: format!("frame has {} slots but requires {entry_slots} entry slots", prototype.max_slots),
            });
        }

        validate_structural_operands(prototype_index, prototype)?;
        validate_prototype_control_flow(prototype_index, prototype)?;
        validate_bilateral_probe_shape(prototype_index, prototype)?;
        validate_prototype_stack(image, prototype_index, prototype, activation_roles[prototype_index])?;
    }
    Ok(())
}

fn validate_structural_operands(prototype_index: usize, prototype: &PortablePrototypeV1) -> Result<(), ExecutableValidationError> {
    for (instruction_index, instruction) in prototype.code.iter().enumerate() {
        let mut failure = None;
        instruction.visit_operands(|domain, value| {
            if failure.is_some() {
                return;
            }
            let invalid = |detail: String| ExecutableValidationError::InvalidInstruction {
                prototype: prototype_index,
                instruction: instruction_index,
                operand: operand_domain_name(domain),
                detail,
            };
            failure = match domain {
                OperandDomainV1::Local => match unsigned_operand(value) {
                    Some(slot) if slot < prototype.max_slots => None,
                    Some(slot) => Some(invalid(format!("frame slot {slot} exceeds max_slots {}", prototype.max_slots))),
                    None => Some(invalid("operand is not an unsigned frame-slot index".to_owned())),
                },
                OperandDomainV1::Upvalue => match unsigned_operand(value) {
                    Some(slot) if (slot as usize) < prototype.upvalues.len() => None,
                    Some(slot) => Some(invalid(format!("upvalue slot {slot} exceeds {} captures", prototype.upvalues.len()))),
                    None => Some(invalid("operand is not an unsigned upvalue index".to_owned())),
                },
                OperandDomainV1::RelativeJump => match value {
                    PortableOperandValueV1::Signed(offset) => validate_branch_target(prototype_index, instruction_index, prototype.code.len(), offset).err(),
                    _ => Some(invalid("operand is not a signed relative branch offset".to_owned())),
                },
                _ => None,
            };
        });
        if let Some(error) = failure {
            return Err(error);
        }
    }
    Ok(())
}

fn validate_closure_template_constants(image: &ExecutableImageV1, context: &ExecutableValidationContext<'_>) -> Result<(), ExecutableValidationError> {
    for (constant_index, constant) in image.constants.iter().enumerate() {
        let ConstantRecipeV1::ClosureTemplate {
            prototype: target,
            module,
            lexical_class,
            super_anchor,
        } = constant
        else {
            continue;
        };
        let target_index = target.0 as usize;
        if target_index >= image.prototypes.len() {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "closure-template constants",
                index: constant_index,
                detail: format!("target prototype {} is absent", target.0),
            });
        }
        if !context.has_semantic_module(module) || prototype_module(image, target_index)? != module {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "closure-template constants",
                index: constant_index,
                detail: "closure template module does not match its P7-owned prototype".to_owned(),
            });
        }
        for class in lexical_class.iter().chain(super_anchor.iter()) {
            if !context.has_semantic_class(class)
                || !image
                    .classes
                    .iter()
                    .any(|row| row.class.declaration == class.declaration && row.class.side == class.side)
            {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "closure-template class anchors",
                    index: constant_index,
                    detail: format!("class anchor {class:?} is not present in P7 and the executable image"),
                });
            }
        }
    }
    Ok(())
}

fn is_typed_route_instruction(instruction: &PortableInstructionV1) -> bool {
    matches!(instruction, PortableInstructionV1::RouteArm { .. } | PortableInstructionV1::RouteArmSlot { .. })
}

/// Identity of one declared route entry as an executable image names it:
/// holder declaration, dispatch side and encoded selector.
type RouteEntryKey = (StableDeclarationRef, StableDispatchSide, String);

/// One `RouteArm` certified against its snapshot route set.
struct CertifiedRouteArm {
    entry: RouteEntryKey,
    rank: usize,
    set: Arc<telos_semantic::routes::DeclaredRouteSet>,
}

/// Declaration route sets of the semantic snapshot, keyed as executable
/// method recipes name their entry.
fn snapshot_route_sets(snapshot: &telos_semantic::SemanticSnapshot) -> BTreeMap<RouteEntryKey, Arc<telos_semantic::routes::DeclaredRouteSet>> {
    let mut sets = BTreeMap::new();
    for (decl, surface) in snapshot.surfaces.iter() {
        let stable_decl = to_stable_declaration(decl);
        for side in [telos_semantic::identity::DispatchSide::Instance, telos_semantic::identity::DispatchSide::Class] {
            let stable_side = match side {
                telos_semantic::identity::DispatchSide::Instance => StableDispatchSide::Instance,
                telos_semantic::identity::DispatchSide::Class => StableDispatchSide::Class,
            };
            for route in snapshot.dispatch.effective_routes_for(decl, side) {
                sets.insert((stable_decl.clone(), stable_side, route.key.selector.encode()), route.surface_route());
            }
            for signature in surface.surface(side).callable_signatures.values() {
                let Some(route) = signature.route.as_ref() else { continue };
                let key = (stable_decl.clone(), stable_side, signature.selector.encode());
                sets.entry(key).or_insert_with(|| Arc::clone(route));
            }
        }
    }
    sets
}

fn certify_static_getters(
    snapshot: &telos_semantic::SemanticSnapshot,
    image: &ExecutableImageV1,
) -> Result<BTreeMap<telos_semantic::static_constant::StaticConstantId, telos_semantic::static_value::StaticValueRef>, ExecutableValidationError> {
    use telos_semantic::metadata::stable_identity::to_stable_module;
    use telos_semantic::static_value::StaticValueData;
    let modules: BTreeSet<_> = snapshot
        .static_constants()
        .iter()
        .filter_map(|(id, product)| matches!(snapshot.static_values().get(product.value?), Ok(StaticValueData::BoundFamily(_))).then_some(id.module()))
        .collect();
    let mut getters = BTreeMap::new();
    for module in modules {
        let stable = to_stable_module(module);
        if image.modules.iter().any(|row| row.identity == stable) {
            getters.extend(
                telos_semantic::static_constant::getter::certified_static_getter_constants(module, snapshot)
                    .map_err(|reason| ExecutableValidationError::PackageAuthority(format!("static getter in {module}: {reason}")))?,
            );
        }
    }
    Ok(getters)
}

// Reconstruct the lexical coordinate from imported bounds. Neither a matching
// requirement selector nor an in-range slot alone proves header authority.
fn validate_header_dispatch_sites(
    image: &ExecutableImageV1,
    snapshot: &telos_semantic::SemanticSnapshot,
    proof_snapshot: &telos_semantic::SemanticSnapshot,
    activations: &[Option<PrototypeActivationProvenance>],
) -> Result<(), ExecutableValidationError> {
    use telos_semantic::trait_dispatch::TraitDispatchSite;
    let mut sites = BTreeMap::new();
    let mut store = None;
    for (caller, analysis) in snapshot.executable_analyses() {
        let mut layout = None;
        use telos_semantic::checker::ForIterationRequirementResolution as Iteration;
        let calls = analysis.expressions.values().filter_map(|expression| {
            let TraitDispatchSite::HeaderAssumed { coordinate, .. } = expression.trait_dispatch.as_ref()? else {
                return None;
            };
            Some((coordinate, Some(expression.range)))
        });
        let iterations = analysis
            .for_iteration_lanes
            .values()
            .map(|lane| (&lane.iterator, &lane.next))
            .chain(analysis.positional_expansions.values().map(|lane| (&lane.iterator, &lane.next)))
            .flat_map(|(iterator, next)| [iterator, next])
            .filter_map(|resolution| match resolution {
                Iteration::HeaderAssumed { coordinate, .. } => Some((coordinate, None)),
                _ => None,
            });
        for (coordinate, call_range) in calls.chain(iterations) {
            let invalid = |reason: &str| ExecutableValidationError::PackageAuthority(format!("header dispatch in {caller:?}: {reason}"));
            let layout = match &layout {
                Some(existing) => existing,
                None => {
                    let evidence =
                        crate::modules::compile::callable_generic_evidence(proof_snapshot, caller).map_err(|_| invalid("missing lexical evidence"))?;
                    layout.insert(
                        evidence
                            .plan_header_witness_layout(
                                store.get_or_insert_with(|| (*proof_snapshot.store).clone()),
                                &proof_snapshot.trait_surfaces,
                                &mut Default::default(),
                                &telos_semantic::types::outcome::CancellationToken::new(),
                            )
                            .map_err(|err| invalid(&format!("cannot reconstruct witness layout: {err:?}")))?,
                    )
                }
            };
            let slot = layout.slot_for(coordinate).ok_or_else(|| invalid("coordinate is absent from lexical layout"))?;
            // Implicit iter and next invocations share a loop span, so only
            // explicit calls have a unique expression range in the site map.
            let Some(range) = call_range else { continue };
            let key = (to_stable_callable(caller), range.start as u64, range.end as u64);
            let expected = (slot, &coordinate.requirement);
            if sites.insert(key, expected).is_some_and(|prior| prior != expected) {
                return Err(invalid("conflicting witness coordinates at one call"));
            }
        }
    }
    if sites.is_empty() {
        return Ok(());
    }
    for (index, prototype) in image.prototypes.iter().enumerate() {
        let Some(ProvenanceFact::Exact(Some(owner))) = activations.get(index).and_then(Option::as_ref).map(|a| &a.conformance_caller) else {
            continue;
        };
        let pool = &image.semantic_pools[prototype.semantics.0 as usize];
        for (instruction, op) in prototype.code.iter().enumerate() {
            let PortableInstructionV1::InvokeTraitRequirement { slot, .. } = op else {
                continue;
            };
            let span = &prototype.spans[instruction];
            let Some((expected, requirement)) = sites.get(&(owner.clone(), span.start, span.end)) else {
                continue;
            };
            if !pool
                .trait_requirement_invocations
                .get(*slot as usize)
                .is_some_and(|actual| actual.requirement_slot == *expected && trait_family_requirement_matches(&actual.requirement, requirement))
            {
                return Err(ExecutableValidationError::InvalidInstruction {
                    prototype: index,
                    instruction,
                    operand: "header witness",
                    detail: "invocation disagrees with lexical coordinate".into(),
                });
            }
        }
    }
    Ok(())
}

/// Authenticate a captured caller witness slot against the exact checked
/// acquisition expression and lexical owner. Existing requirement invocation
/// rows are not by themselves sufficient authority to acquire a capability.
fn validate_assumed_family_sites(
    image: &ExecutableImageV1,
    snapshot: &telos_semantic::SemanticSnapshot,
    activations: &[Option<PrototypeActivationProvenance>],
) -> Result<(), ExecutableValidationError> {
    use telos_semantic::checker::associated::{BehavioralFamilySpec, CallableReferenceResolutionKind};
    use telos_semantic::metadata::stable_identity::from_stable_module;
    use telos_semantic::trait_dispatch::TraitDispatchSite;
    if !image.requires_executable_schema_v18() {
        return Ok(());
    }
    let requirement_slots = crate::modules::semantic_lowering::trait_default_requirement_slots(snapshot)
        .map_err(|error| ExecutableValidationError::PackageAuthority(error.to_string()))?;
    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        if !prototype.code.iter().any(|op| matches!(op, PortableInstructionV1::MakeAssumedFamily { .. })) {
            continue;
        }
        let module = from_stable_module(prototype_module(image, prototype_index)?).map_err(ExecutableValidationError::PackageAuthority)?;
        let lexical = activations
            .get(prototype_index)
            .and_then(Option::as_ref)
            .map(|activation| &activation.conformance_caller);
        let pool = &image.semantic_pools[prototype.semantics.0 as usize];
        for (instruction, op) in prototype.code.iter().enumerate() {
            let PortableInstructionV1::MakeAssumedFamily { operand0 } = op else {
                continue;
            };
            let invalid = |detail: &str| ExecutableValidationError::InvalidInstruction {
                prototype: prototype_index,
                instruction,
                operand: "assumed Family evidence",
                detail: detail.to_owned(),
            };
            let invocation = pool
                .trait_requirement_invocations
                .get(*operand0 as usize)
                .ok_or_else(|| invalid("missing requirement invocation"))?;
            let span = &prototype.spans[instruction];
            let mut matches = Vec::new();
            for (caller, analysis) in snapshot.executable_analyses() {
                if caller.owner.module() != &module || !matches!(lexical, Some(ProvenanceFact::Exact(Some(owner))) if to_stable_callable(caller) == *owner) {
                    continue;
                }
                for (id, resolution) in analysis.callable_reference_resolutions.iter() {
                    let CallableReferenceResolutionKind::BoundFamily {
                        spec: BehavioralFamilySpec::Exact(selector),
                        members,
                        ..
                    } = &resolution.kind
                    else {
                        continue;
                    };
                    let Some(expression) = analysis.expressions.get(id) else {
                        continue;
                    };
                    if expression.range.start as u64 != span.start || expression.range.end as u64 != span.end {
                        continue;
                    }
                    let [member] = members.as_ref() else {
                        continue;
                    };
                    let Some(site) = member.trait_dispatch.as_ref().or(expression.trait_dispatch.as_ref()) else {
                        continue;
                    };
                    let req = match site {
                        TraitDispatchSite::Assumed(selection) => &selection.requirement,
                        TraitDispatchSite::HeaderAssumed { coordinate, .. } => &coordinate.requirement,
                        TraitDispatchSite::AbstractRequirement { requirement } => requirement,
                        _ => continue,
                    };
                    if selector == &req.selector {
                        matches.push((caller, site));
                    }
                }
            }
            let [(caller, site)] = matches.as_slice() else {
                return Err(invalid("no unique checked assumed Family acquisition in lexical caller"));
            };
            let evidence = crate::modules::compile::callable_generic_evidence(snapshot, caller).map_err(|_| invalid("caller evidence layout unavailable"))?;
            let expected =
                crate::modules::semantic_lowering::project_trait_requirement_invocation_for_site(site, &requirement_slots, &evidence, caller, snapshot)
                    .map_err(|_| invalid("checked witness slot unavailable"))?
                    .ok_or_else(|| invalid("checked witness slot unavailable"))?;
            if invocation.requirement_slot != expected.requirement_slot
                || !trait_family_requirement_matches(&invocation.requirement, &expected.requirement)
                || invocation.call_environment.is_some()
            {
                return Err(invalid("assumed Family evidence disagrees with checked acquisition"));
            }
        }
    }
    Ok(())
}

fn validate_existential_family_sites(
    image: &ExecutableImageV1,
    snapshot: &telos_semantic::SemanticSnapshot,
    activations: &[Option<PrototypeActivationProvenance>],
) -> Result<(), ExecutableValidationError> {
    use telos_semantic::checker::associated::{BehavioralFamilySpec, CallableReferenceResolutionKind};
    use telos_semantic::metadata::stable_identity::from_stable_module;
    use telos_semantic::trait_dispatch::TraitDispatchSite;
    if !image.requires_executable_schema_v19() {
        return Ok(());
    }
    let requirement_slots = crate::modules::semantic_lowering::trait_default_requirement_slots(snapshot)
        .map_err(|error| ExecutableValidationError::PackageAuthority(error.to_string()))?;
    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        if !prototype
            .code
            .iter()
            .any(|op| matches!(op, PortableInstructionV1::MakeExistentialFamily { .. }))
        {
            continue;
        }
        let module = from_stable_module(prototype_module(image, prototype_index)?).map_err(ExecutableValidationError::PackageAuthority)?;
        let lexical = activations
            .get(prototype_index)
            .and_then(Option::as_ref)
            .map(|activation| &activation.conformance_caller);
        let pool = &image.semantic_pools[prototype.semantics.0 as usize];
        for (instruction, op) in prototype.code.iter().enumerate() {
            let PortableInstructionV1::MakeExistentialFamily { operand0 } = op else {
                continue;
            };
            let invalid = |detail: &str| ExecutableValidationError::InvalidInstruction {
                prototype: prototype_index,
                instruction,
                operand: "existential Family evidence",
                detail: detail.to_owned(),
            };
            let invocation = pool
                .existential_requirement_invocations
                .get(*operand0 as usize)
                .ok_or_else(|| invalid("missing existential requirement invocation"))?;
            let span = &prototype.spans[instruction];
            let mut matches = Vec::new();
            for (caller, analysis) in snapshot.executable_analyses() {
                if caller.owner.module() != &module
                    || !matches!(lexical, Some(ProvenanceFact::Exact(Some(owner))) if to_stable_callable(caller) == *owner)
                        && !matches!(lexical, Some(ProvenanceFact::Exact(None)) if matches!(&analysis.body_source_owner, Some(telos_semantic::identity::SourceOwner::Module(source)) if *source == module) || caller.try_declaration_owner().is_some_and(|owner| owner.name.as_ref() == "<main>"))
                {
                    continue;
                }
                for (id, resolution) in analysis.callable_reference_resolutions.iter() {
                    let CallableReferenceResolutionKind::BoundFamily {
                        spec: BehavioralFamilySpec::Exact(selector),
                        members,
                        ..
                    } = &resolution.kind
                    else {
                        continue;
                    };
                    let Some(expression) = analysis.expressions.get(id) else {
                        continue;
                    };
                    if expression.range.start as u64 != span.start || expression.range.end as u64 != span.end {
                        continue;
                    }
                    let [member] = members.as_ref() else {
                        continue;
                    };
                    let Some(TraitDispatchSite::Existential(selection)) = member.trait_dispatch.as_ref().or(expression.trait_dispatch.as_ref()) else {
                        continue;
                    };
                    if selector == &selection.requirement.selector {
                        matches.push(selection);
                    }
                }
            }
            let [selection] = matches.as_slice() else {
                return Err(invalid("no unique checked existential Family acquisition in lexical caller"));
            };
            let expected = crate::modules::semantic_lowering::project_existential_requirement_invocation_spec(selection, &requirement_slots, snapshot)
                .map_err(|_| invalid("checked existential Family invocation unavailable"))?;
            if !existential_family_invocation_matches(invocation, &expected) {
                return Err(invalid("existential Family evidence disagrees with checked acquisition"));
            }
        }
    }
    Ok(())
}

fn existential_family_invocation_matches(
    portable: &telos_compiler_artifact::executable::semantic::PortableExistentialRequirementInvocationV1,
    expected: &crate::modules::semantic_lowering::ExistentialRequirementInvocationSpec,
) -> bool {
    portable.trait_ref == to_stable_declaration(&expected.trait_ref.declaration)
        && trait_family_requirement_matches(&portable.requirement, &expected.requirement)
        && portable.view_hint == expected.view_hint
        && portable.slot == expected.slot
        && portable.erases_self_result == expected.erases_self_result
}

/// Re-certify receiver-independent `#` family acquisition against the exact
/// checked source site. A portable inventory is not authority by itself: its
/// selector domain, callable identities, conditional fallbacks, and trait
/// evidence must all agree with the semantic `UnboundFamily<S, P>` product.
fn validate_unbound_family_sites(
    image: &ExecutableImageV1,
    snapshot: &telos_semantic::SemanticSnapshot,
    activations: &[Option<PrototypeActivationProvenance>],
) -> Result<(), ExecutableValidationError> {
    use telos_compiler_artifact::executable::instruction::PortableFamilyKindV1;
    use telos_compiler_artifact::executable::semantic::PortableAcquiredFamilyMemberV1;
    use telos_semantic::checker::associated::{BehavioralFamilySpec, CallableReferenceResolutionKind};
    use telos_semantic::identity::SourceOwner;
    use telos_semantic::metadata::stable_identity::from_stable_module;

    if !image.requires_executable_schema_v20() {
        return Ok(());
    }
    let requirement_slots = crate::modules::semantic_lowering::trait_default_requirement_slots(snapshot)
        .map_err(|error| ExecutableValidationError::PackageAuthority(error.to_string()))?;

    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        if !prototype.code.iter().any(|op| matches!(op, PortableInstructionV1::MakeUnboundFamily { .. })) {
            continue;
        }
        let module = from_stable_module(prototype_module(image, prototype_index)?).map_err(ExecutableValidationError::PackageAuthority)?;
        let lexical = activations
            .get(prototype_index)
            .and_then(Option::as_ref)
            .map(|activation| &activation.conformance_caller);
        let pool = &image.semantic_pools[prototype.semantics.0 as usize];
        let mut used_inventories = BTreeSet::new();

        for (instruction, op) in prototype.code.iter().enumerate() {
            let PortableInstructionV1::MakeUnboundFamily {
                spec,
                kind,
                inventory,
                callable,
            } = op
            else {
                continue;
            };
            let invalid = |detail: &str| ExecutableValidationError::InvalidInstruction {
                prototype: prototype_index,
                instruction,
                operand: "unbound family inventory",
                detail: detail.to_owned(),
            };
            if !used_inventories.insert(*inventory) {
                return Err(invalid("unbound acquisition inventory is reused by another instruction"));
            }
            let portable = pool
                .acquired_families
                .get(*inventory as usize)
                .ok_or_else(|| invalid("missing acquisition inventory"))?;
            let span = &prototype.spans[instruction];
            let mut matches = Vec::new();
            for (caller, analysis) in snapshot.executable_analyses() {
                if caller.owner.module() != &module {
                    continue;
                }
                let lexical_matches = match lexical {
                    Some(ProvenanceFact::Exact(Some(owner))) => to_stable_callable(caller) == *owner,
                    Some(ProvenanceFact::Exact(None)) => {
                        matches!(&analysis.body_source_owner, Some(SourceOwner::Module(source)) if *source == module)
                            || caller.try_declaration_owner().is_some_and(|owner| owner.name.as_ref() == "<main>")
                    }
                    _ => false,
                };
                if !lexical_matches {
                    continue;
                }
                for (id, resolution) in analysis.callable_reference_resolutions.iter() {
                    let CallableReferenceResolutionKind::UnboundFamily {
                        spec, members, callable_type, ..
                    } = &resolution.kind
                    else {
                        continue;
                    };
                    let Some(expression) = analysis.expressions.get(id) else {
                        continue;
                    };
                    if expression.range.start as u64 == span.start && expression.range.end as u64 == span.end {
                        matches.push((caller, spec, members.as_ref(), callable_type.is_some()));
                    }
                }
            }
            if matches.len() != 1 {
                return Err(invalid("no unique checked unbound Family acquisition in lexical caller"));
            }
            let (caller, checked_spec, members, checked_callable) = matches[0];
            if *callable != checked_callable {
                return Err(invalid("contextual callable conversion disagrees with checked unbound acquisition"));
            }

            let constant = prototype
                .constants
                .get(*spec as usize)
                .and_then(|constant| image.constants.get(constant.0 as usize))
                .ok_or_else(|| invalid("selector specification constant is absent"))?;
            match (*kind, checked_spec, constant) {
                (PortableFamilyKindV1::Exact, BehavioralFamilySpec::Exact(selector), ConstantRecipeV1::Symbol { text }) if text == &selector.encode() => {}
                (PortableFamilyKindV1::Pattern, BehavioralFamilySpec::Pattern(pattern), ConstantRecipeV1::SelectorPattern { pattern: portable }) => {
                    let portable = super::materialize::portable_selector_pattern(portable.clone()).map_err(|_| invalid("invalid selector pattern"))?;
                    if &portable != pattern {
                        return Err(invalid("selector pattern disagrees with checked unbound acquisition"));
                    }
                }
                _ => return Err(invalid("selector specification disagrees with checked unbound acquisition")),
            }

            let expected = crate::modules::semantic_lowering::project_acquired_family_members(checked_spec, members, snapshot)
                .map_err(|_| invalid("checked unbound acquisition inventory cannot be projected"))?;
            let expected = expected
                .iter()
                .map(|member| PortableAcquiredFamilyMemberV1 {
                    callable: to_stable_callable(&member.callable),
                    selector: member.domain.fixed().encode(),
                    positional_rest: member.domain.positional_rest(),
                    labeled_rest: member.domain.labeled_rest(),
                })
                .collect::<Vec<_>>();
            if portable.members != expected {
                return Err(invalid("unbound acquisition inventory disagrees with checked member identities or domains"));
            }

            let trait_members = pool
                .trait_family_members
                .iter()
                .filter(|entry| entry.inventory == *inventory)
                .collect::<Vec<_>>();
            let assumed_members = pool
                .assumed_family_members
                .iter()
                .filter(|entry| entry.inventory == *inventory)
                .collect::<Vec<_>>();
            let existential_members = pool
                .existential_family_members
                .iter()
                .filter(|entry| entry.inventory == *inventory)
                .collect::<Vec<_>>();
            let expected_evidenced_count = members
                .iter()
                .filter(|member| matches!(member.trait_dispatch, Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(_))))
                .count();
            let expected_assumed_count = members
                .iter()
                .filter(|member| {
                    matches!(
                        member.trait_dispatch,
                        Some(
                            telos_semantic::trait_dispatch::TraitDispatchSite::HeaderAssumed { .. }
                                | telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(_)
                                | telos_semantic::trait_dispatch::TraitDispatchSite::AbstractRequirement { .. }
                        )
                    )
                })
                .count();
            let expected_existential_count = members
                .iter()
                .filter(|member| matches!(member.trait_dispatch, Some(telos_semantic::trait_dispatch::TraitDispatchSite::Existential(_))))
                .count();
            if trait_members.len() != expected_evidenced_count
                || assumed_members.len() != expected_assumed_count
                || existential_members.len() != expected_existential_count
            {
                return Err(invalid("unbound trait evidence inventory disagrees with checked acquisition"));
            }
            let caller_evidence = if expected_assumed_count > 0 {
                Some(crate::modules::compile::callable_generic_evidence(snapshot, caller).map_err(|_| invalid("caller evidence layout unavailable"))?)
            } else {
                None
            };
            for (index, member) in members.iter().enumerate() {
                let Some(site) = &member.trait_dispatch else { continue };
                match site {
                    telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection) => {
                        let entry = trait_members
                            .iter()
                            .find(|entry| usize::from(entry.member) == index)
                            .ok_or_else(|| invalid("missing checked unbound trait member evidence"))?;
                        let invocation = pool
                            .trait_invocations
                            .get(entry.invocation as usize)
                            .ok_or_else(|| invalid("unbound trait invocation is absent"))?;
                        if invocation.source_impl != to_stable_impl(&selection.source_impl)
                            || !trait_family_requirement_matches(&invocation.requirement, &selection.requirement)
                            || !trait_family_target_matches(&invocation.selection, &selection.selection)
                            || invocation.selection_is_trait_default
                                != matches!(&selection.selection, telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { .. })
                            || invocation.requirement_targets.len() != selection.requirement_targets.len()
                            || selection.requirement_targets.iter().any(|(requirement, target)| {
                                !invocation.requirement_targets.iter().any(|row| {
                                    trait_family_requirement_matches(&row.requirement, requirement) && trait_family_target_matches(&row.target, target)
                                })
                            })
                        {
                            return Err(invalid("unbound trait member evidence disagrees with checked selection"));
                        }
                        let (selected_slot, slots) =
                            crate::modules::semantic_lowering::project_trait_invocation_requirement_layout(selection, &requirement_slots, None, snapshot)
                                .map_err(|_| invalid("unbound trait requirement layout cannot be projected"))?;
                        if invocation.requirement_slot != selected_slot
                            || invocation.requirement_slots.len() != slots.len()
                            || slots.iter().any(|(requirement, slot)| {
                                !invocation
                                    .requirement_slots
                                    .iter()
                                    .any(|row| row.slot == *slot && trait_family_requirement_matches(&row.requirement, requirement))
                            })
                            || !trait_family_antecedents_match(invocation, selection, caller, snapshot, pool)
                        {
                            return Err(invalid("unbound trait requirement layout disagrees with checked acquisition"));
                        }
                    }
                    telos_semantic::trait_dispatch::TraitDispatchSite::HeaderAssumed { .. }
                    | telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(_)
                    | telos_semantic::trait_dispatch::TraitDispatchSite::AbstractRequirement { .. } => {
                        let entry = assumed_members
                            .iter()
                            .find(|entry| usize::from(entry.member) == index)
                            .ok_or_else(|| invalid("missing checked unbound assumed member evidence"))?;
                        let invocation = pool
                            .trait_requirement_invocations
                            .get(entry.invocation as usize)
                            .ok_or_else(|| invalid("unbound assumed invocation is absent"))?;
                        let evidence = caller_evidence.as_ref().ok_or_else(|| invalid("caller evidence layout unavailable"))?;
                        let expected = crate::modules::semantic_lowering::project_trait_requirement_invocation_for_site(
                            site,
                            &requirement_slots,
                            evidence,
                            caller,
                            snapshot,
                        )
                        .map_err(|_| invalid("checked unbound witness slot unavailable"))?
                        .ok_or_else(|| invalid("checked unbound witness slot unavailable"))?;
                        if invocation.requirement_slot != expected.requirement_slot
                            || !trait_family_requirement_matches(&invocation.requirement, &expected.requirement)
                            || invocation.call_environment.is_some()
                        {
                            return Err(invalid("unbound assumed member evidence disagrees with checked acquisition"));
                        }
                    }
                    telos_semantic::trait_dispatch::TraitDispatchSite::Existential(selection) => {
                        let entry = existential_members
                            .iter()
                            .find(|entry| usize::from(entry.member) == index)
                            .ok_or_else(|| invalid("missing checked unbound existential member evidence"))?;
                        let invocation = pool
                            .existential_requirement_invocations
                            .get(entry.invocation as usize)
                            .ok_or_else(|| invalid("unbound existential invocation is absent"))?;
                        let expected =
                            crate::modules::semantic_lowering::project_existential_requirement_invocation_spec(selection, &requirement_slots, snapshot)
                                .map_err(|_| invalid("checked unbound existential invocation unavailable"))?;
                        if !existential_family_invocation_matches(invocation, &expected) {
                            return Err(invalid("unbound existential evidence disagrees with checked acquisition"));
                        }
                    }
                }
            }

            let conditional_members = members
                .iter()
                .filter_map(|member| member.conditional.as_ref().map(|selection| (member, selection)))
                .collect::<Vec<_>>();
            let conditional = portable.conditional.and_then(|index| pool.conditional_families.get(index as usize));
            if conditional_members.len() != conditional.map_or(0, |row| row.entries.len()) || conditional_members.is_empty() != conditional.is_none() {
                return Err(invalid("unbound conditional fallback inventory disagrees with checked acquisition"));
            }
            if let Some(conditional) = conditional {
                for ((member, selection), entry) in conditional_members.iter().zip(&conditional.entries) {
                    if entry.operation != super::semantic::portable_operation(&member.operation)
                        || entry.selector != selection.callable.selector.encode()
                        || entry.declaring_owner != to_stable_declaration(&selection.declaring_owner)
                        || entry.side != telos_semantic::metadata::stable_identity::to_stable_dispatch_side(selection.side)
                        || entry.call_environment.is_none()
                        || !image
                            .detached_methods
                            .iter()
                            .any(|method| method.callable == to_stable_callable(&selection.callable) && method.method_constant == entry.fallback_method)
                    {
                        return Err(invalid("unbound conditional fallback identity disagrees with checked acquisition"));
                    }
                }
            }
        }
    }
    Ok(())
}

/// Re-certifies portable Family restriction scope against the exact checked
/// generic application at the attached source send. A scope that is merely a
/// subset of the acquired Family is insufficient: it must be the scope proved
/// for this Q at this lexical call site.
fn validate_family_restriction_sites(
    image: &ExecutableImageV1,
    snapshot: &telos_semantic::SemanticSnapshot,
    activations: &[Option<PrototypeActivationProvenance>],
) -> Result<(), ExecutableValidationError> {
    use telos_compiler_artifact::executable::semantic::PortableSelectorDomainV1;
    use telos_semantic::identity::SourceOwner;
    use telos_semantic::metadata::stable_identity::{from_stable_module, to_stable_callable};

    if !image.requires_executable_schema_v21() {
        return Ok(());
    }

    let mut modules = BTreeSet::new();
    for (index, prototype) in image.prototypes.iter().enumerate() {
        if !prototype.family_restriction_sites.is_empty() {
            modules.insert(from_stable_module(prototype_module(image, index)?).map_err(ExecutableValidationError::PackageAuthority)?);
        }
    }

    let mut sites = BTreeMap::<_, Vec<_>>::new();
    for (callable, analysis) in snapshot.executable_analyses() {
        let module = callable.owner.module();
        if !modules.contains(module) {
            continue;
        }
        for (_, expression) in analysis.expressions.iter() {
            let Some(specialization) = expression.call_specialization.as_ref() else {
                continue;
            };
            if telos_semantic::core_surface::family_restriction_protocol_parameter(&specialization.callable).is_none() {
                continue;
            }
            let expected = crate::modules::semantic_lowering::project_family_restriction_scope(specialization, &snapshot.store);
            sites
                .entry((module.clone(), expression.range.start as u64, expression.range.end as u64))
                .or_default()
                .push((callable, analysis, expected));
        }
    }

    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        if prototype.family_restriction_sites.is_empty() {
            continue;
        }
        let module = from_stable_module(prototype_module(image, prototype_index)?).map_err(ExecutableValidationError::PackageAuthority)?;
        let lexical = activations
            .get(prototype_index)
            .and_then(Option::as_ref)
            .map(|activation| &activation.conformance_caller);
        let pool = &image.semantic_pools[prototype.semantics.0 as usize];

        for site in &prototype.family_restriction_sites {
            let instruction = site.instruction as usize;
            let invalid = |detail: &str| ExecutableValidationError::InvalidInstruction {
                prototype: prototype_index,
                instruction,
                operand: "Family restriction evidence",
                detail: detail.to_owned(),
            };
            let portable = pool
                .family_restriction_specs
                .get(site.spec as usize)
                .ok_or_else(|| invalid("missing Family restriction spec"))?;
            let span = prototype.spans.get(instruction).ok_or_else(|| invalid("missing source span"))?;
            let candidates = sites
                .get(&(module.clone(), span.start, span.end))
                .ok_or_else(|| invalid("no checked Family restriction at this source site"))?;
            let mut matching = candidates.iter().filter(|(callable, analysis, _)| match lexical {
                Some(ProvenanceFact::Exact(Some(owner))) => to_stable_callable(callable) == *owner,
                Some(ProvenanceFact::Exact(None)) => {
                    matches!(&analysis.body_source_owner, Some(SourceOwner::Module(source)) if *source == module)
                        || callable.try_declaration_owner().is_some_and(|owner| owner.name.as_ref() == "<main>")
                }
                _ => false,
            });
            let (_, _, expected) = matching
                .next()
                .ok_or_else(|| invalid("Family restriction does not belong to the prototype's lexical owner"))?;
            if matching.next().is_some() {
                return Err(invalid("ambiguous checked Family restriction site"));
            }

            if let Some(expected) = expected {
                let expected_domains = expected
                    .domains()
                    .iter()
                    .map(|domain| PortableSelectorDomainV1 {
                        fixed: domain.fixed().encode(),
                        positional_rest: domain.positional_rest(),
                        labeled_rest: domain.labeled_rest(),
                    })
                    .collect::<Vec<_>>();
                if portable.scope_type.is_some() || portable.domains != expected_domains {
                    return Err(invalid(
                        "portable Family restriction scope disagrees with checked ground Q::Requirements::Closed evidence",
                    ));
                }
            } else if portable.scope_type.is_none() || !portable.domains.is_empty() {
                return Err(invalid(
                    "generic Family restriction must carry one symbolic protocol scope recipe and no concrete selector domains",
                ));
            }
        }
    }
    Ok(())
}

/// Recertify acquisition inventory against the checked source expression, not
/// merely against a catalog of existing callable identities. The prototype's
/// lexical owner and source span must select the same pattern and every member
/// (including exact rest lanes) as canonical semantic lowering.
fn validate_acquired_family_sites(
    image: &ExecutableImageV1,
    snapshot: &telos_semantic::SemanticSnapshot,
    activations: &[Option<PrototypeActivationProvenance>],
) -> Result<(), ExecutableValidationError> {
    use telos_compiler_artifact::executable::instruction::PortableFamilyKindV1;
    use telos_compiler_artifact::executable::semantic::PortableAcquiredFamilyMemberV1;
    use telos_semantic::checker::associated::{BehavioralFamilySpec, CallableReferenceResolutionKind};
    use telos_semantic::identity::SourceOwner;
    use telos_semantic::metadata::stable_identity::from_stable_module;

    validate_family_restriction_sites(image, snapshot, activations)?;
    validate_unbound_family_sites(image, snapshot, activations)?;
    validate_assumed_family_sites(image, snapshot, activations)?;
    validate_existential_family_sites(image, snapshot, activations)?;
    if !image.requires_executable_schema_v16() {
        return Ok(());
    }

    // Index only actual acquisition-bearing modules, avoiding a full scan
    // of their semantic expression tables for each emitted instruction.
    let mut modules = BTreeSet::new();
    for (index, prototype) in image.prototypes.iter().enumerate() {
        if prototype.code.iter().any(|op| matches!(op, PortableInstructionV1::MakeAcquiredFamily { .. })) {
            let module = prototype_module(image, index)?;
            modules.insert(from_stable_module(module).map_err(ExecutableValidationError::PackageAuthority)?);
        }
    }
    let requirement_slots = crate::modules::semantic_lowering::trait_default_requirement_slots(snapshot)
        .map_err(|error| ExecutableValidationError::PackageAuthority(error.to_string()))?;
    let mut sites = BTreeMap::<_, Vec<_>>::new();
    for (callable, analysis) in snapshot.executable_analyses() {
        let module = callable.owner.module();
        if !modules.contains(module) {
            continue;
        }
        for (expression, resolution) in analysis.callable_reference_resolutions.iter() {
            let CallableReferenceResolutionKind::BoundFamily {
                spec: BehavioralFamilySpec::Pattern(_),
                ..
            } = &resolution.kind
            else {
                continue;
            };
            let Some(expression) = analysis.expressions.get(expression) else {
                continue;
            };
            sites
                .entry((module.clone(), expression.range.start as u64, expression.range.end as u64))
                .or_default()
                .push((callable, analysis, resolution));
        }
    }

    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        if !prototype.code.iter().any(|op| matches!(op, PortableInstructionV1::MakeAcquiredFamily { .. })) {
            continue;
        }
        let module = from_stable_module(prototype_module(image, prototype_index)?).map_err(ExecutableValidationError::PackageAuthority)?;
        // Method bodies are nested transport prototypes, not lexical
        // children of the initializer. The installation/closure CFG proves
        // the actual callable or module activation authority.
        let lexical = activations
            .get(prototype_index)
            .and_then(Option::as_ref)
            .map(|activation| &activation.conformance_caller);
        let pool = &image.semantic_pools[prototype.semantics.0 as usize];
        let mut used_inventories = BTreeSet::new();
        for (instruction, op) in prototype.code.iter().enumerate() {
            let PortableInstructionV1::MakeAcquiredFamily {
                spec,
                kind: PortableFamilyKindV1::Pattern,
                inventory,
            } = op
            else {
                continue;
            };
            let invalid = |detail: &str| ExecutableValidationError::InvalidInstruction {
                prototype: prototype_index,
                instruction,
                operand: "acquired family inventory",
                detail: detail.to_owned(),
            };
            if !used_inventories.insert(*inventory) {
                return Err(invalid("acquisition inventory is reused by another instruction"));
            }
            let portable = &pool.acquired_families[*inventory as usize];
            let constant = prototype.constants[*spec as usize];
            let ConstantRecipeV1::SelectorPattern { pattern } = &image.constants[constant.0 as usize] else {
                return Err(invalid("missing selector pattern"));
            };
            let pattern = super::materialize::portable_selector_pattern(pattern.clone()).map_err(|_| invalid("invalid selector pattern"))?;
            let span = &prototype.spans[instruction];
            let candidates = sites
                .get(&(module.clone(), span.start, span.end))
                .ok_or_else(|| invalid("no checked Family acquisition at this source site"))?;
            let mut matching = candidates.iter().filter(|(callable, analysis, _)| match lexical {
                Some(ProvenanceFact::Exact(Some(owner))) => to_stable_callable(callable) == *owner,
                Some(ProvenanceFact::Exact(None)) => {
                    matches!(&analysis.body_source_owner, Some(SourceOwner::Module(source)) if *source == module)
                        || callable.try_declaration_owner().is_some_and(|owner| owner.name.as_ref() == "<main>")
                }
                _ => false,
            });
            let (caller, _, resolution) = matching
                .next()
                .ok_or_else(|| invalid("Family acquisition does not belong to the prototype's lexical owner"))?;
            if matching.next().is_some() {
                return Err(invalid("ambiguous checked Family acquisition site"));
            }
            let CallableReferenceResolutionKind::BoundFamily { spec, members, .. } = &resolution.kind else {
                unreachable!()
            };
            if spec != &BehavioralFamilySpec::Pattern(pattern) {
                return Err(invalid("selector pattern disagrees with checked acquisition"));
            }
            let expected = crate::modules::semantic_lowering::project_acquired_family_members(spec, members, snapshot)
                .map_err(|_| invalid("checked acquisition inventory cannot be projected"))?;
            let expected = expected
                .iter()
                .map(|member| PortableAcquiredFamilyMemberV1 {
                    callable: to_stable_callable(&member.callable),
                    selector: member.domain.fixed().encode(),
                    positional_rest: member.domain.positional_rest(),
                    labeled_rest: member.domain.labeled_rest(),
                })
                .collect::<Vec<_>>();
            if portable.members != expected {
                return Err(invalid("acquisition inventory disagrees with checked member identities or domains"));
            }

            let trait_members = pool
                .trait_family_members
                .iter()
                .filter(|entry| entry.inventory == *inventory)
                .collect::<Vec<_>>();
            let assumed_members = pool
                .assumed_family_members
                .iter()
                .filter(|entry| entry.inventory == *inventory)
                .collect::<Vec<_>>();
            let existential_members = pool
                .existential_family_members
                .iter()
                .filter(|entry| entry.inventory == *inventory)
                .collect::<Vec<_>>();
            let expected_evidenced_count = members
                .iter()
                .filter(|member| matches!(member.trait_dispatch, Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(_))))
                .count();
            let expected_assumed_count = members
                .iter()
                .filter(|member| {
                    matches!(
                        member.trait_dispatch,
                        Some(
                            telos_semantic::trait_dispatch::TraitDispatchSite::HeaderAssumed { .. }
                                | telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(_)
                                | telos_semantic::trait_dispatch::TraitDispatchSite::AbstractRequirement { .. }
                        )
                    )
                })
                .count();
            let expected_existential_count = members
                .iter()
                .filter(|member| matches!(member.trait_dispatch, Some(telos_semantic::trait_dispatch::TraitDispatchSite::Existential(_))))
                .count();
            if trait_members.len() != expected_evidenced_count
                || assumed_members.len() != expected_assumed_count
                || existential_members.len() != expected_existential_count
            {
                return Err(invalid("trait Family evidence inventory disagrees with checked acquisition"));
            }
            let caller_evidence = if expected_assumed_count > 0 {
                Some(crate::modules::compile::callable_generic_evidence(snapshot, caller).map_err(|_| invalid("caller evidence layout unavailable"))?)
            } else {
                None
            };
            for (index, member) in members.iter().enumerate() {
                let Some(site) = &member.trait_dispatch else { continue };
                match site {
                    telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection) => {
                        let entry = trait_members
                            .iter()
                            .find(|entry| usize::from(entry.member) == index)
                            .ok_or_else(|| invalid("missing checked trait Family member evidence"))?;
                        let invocation = &pool.trait_invocations[entry.invocation as usize];
                        if invocation.source_impl != to_stable_impl(&selection.source_impl)
                            || !trait_family_requirement_matches(&invocation.requirement, &selection.requirement)
                            || !trait_family_target_matches(&invocation.selection, &selection.selection)
                            || invocation.selection_is_trait_default
                                != matches!(&selection.selection, telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { .. })
                            || invocation.requirement_targets.len() != selection.requirement_targets.len()
                            || selection.requirement_targets.iter().any(|(requirement, target)| {
                                !invocation.requirement_targets.iter().any(|row| {
                                    trait_family_requirement_matches(&row.requirement, requirement) && trait_family_target_matches(&row.target, target)
                                })
                            })
                        {
                            return Err(invalid("trait Family member evidence disagrees with checked selection"));
                        }
                        let (selected_slot, slots) =
                            crate::modules::semantic_lowering::project_trait_invocation_requirement_layout(selection, &requirement_slots, None, snapshot)
                                .map_err(|_| invalid("trait Family requirement layout cannot be projected"))?;
                        if invocation.requirement_slot != selected_slot
                            || invocation.requirement_slots.len() != slots.len()
                            || slots.iter().any(|(requirement, slot)| {
                                !invocation
                                    .requirement_slots
                                    .iter()
                                    .any(|row| row.slot == *slot && trait_family_requirement_matches(&row.requirement, requirement))
                            })
                        {
                            return Err(invalid("trait Family requirement layout disagrees with checked acquisition"));
                        }
                        if !trait_family_antecedents_match(invocation, selection, caller, snapshot, pool) {
                            return Err(invalid("trait Family antecedent evidence disagrees with checked acquisition"));
                        }
                    }
                    telos_semantic::trait_dispatch::TraitDispatchSite::HeaderAssumed { .. }
                    | telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(_)
                    | telos_semantic::trait_dispatch::TraitDispatchSite::AbstractRequirement { .. } => {
                        let entry = assumed_members
                            .iter()
                            .find(|entry| usize::from(entry.member) == index)
                            .ok_or_else(|| invalid("missing checked assumed Family member evidence"))?;
                        let invocation = &pool.trait_requirement_invocations[entry.invocation as usize];
                        let evidence = caller_evidence.as_ref().ok_or_else(|| invalid("caller evidence layout unavailable"))?;
                        let expected = crate::modules::semantic_lowering::project_trait_requirement_invocation_for_site(
                            site,
                            &requirement_slots,
                            evidence,
                            caller,
                            snapshot,
                        )
                        .map_err(|_| invalid("checked witness slot unavailable"))?
                        .ok_or_else(|| invalid("checked witness slot unavailable"))?;
                        if invocation.requirement_slot != expected.requirement_slot
                            || !trait_family_requirement_matches(&invocation.requirement, &expected.requirement)
                            || invocation.call_environment.is_some()
                        {
                            return Err(invalid("assumed Family member evidence disagrees with checked acquisition"));
                        }
                    }
                    telos_semantic::trait_dispatch::TraitDispatchSite::Existential(selection) => {
                        let entry = existential_members
                            .iter()
                            .find(|entry| usize::from(entry.member) == index)
                            .ok_or_else(|| invalid("missing checked existential Family member evidence"))?;
                        let invocation = &pool.existential_requirement_invocations[entry.invocation as usize];
                        let expected =
                            crate::modules::semantic_lowering::project_existential_requirement_invocation_spec(selection, &requirement_slots, snapshot)
                                .map_err(|_| invalid("checked existential Family member invocation unavailable"))?;
                        if !existential_family_invocation_matches(invocation, &expected) {
                            return Err(invalid("existential Family member evidence disagrees with checked acquisition"));
                        }
                    }
                }
            }

            let conditional_members = members
                .iter()
                .filter_map(|member| member.conditional.as_ref().map(|selection| (member, selection)))
                .collect::<Vec<_>>();
            let conditional = portable.conditional.map(|index| &pool.conditional_families[index as usize]);
            if conditional_members.len() != conditional.map_or(0, |row| row.entries.len()) || conditional_members.is_empty() != conditional.is_none() {
                return Err(invalid("conditional fallback inventory disagrees with checked acquisition"));
            }
            if let Some(conditional) = conditional {
                for ((member, selection), entry) in conditional_members.iter().zip(&conditional.entries) {
                    if entry.operation != super::semantic::portable_operation(&member.operation)
                        || entry.selector != selection.callable.selector.encode()
                        || entry.declaring_owner != to_stable_declaration(&selection.declaring_owner)
                        || entry.side != telos_semantic::metadata::stable_identity::to_stable_dispatch_side(selection.side)
                        || entry.call_environment.is_none()
                        || !image
                            .detached_methods
                            .iter()
                            .any(|method| method.callable == to_stable_callable(&selection.callable) && method.method_constant == entry.fallback_method)
                    {
                        return Err(invalid("conditional fallback identity disagrees with checked acquisition"));
                    }
                }
            }
        }
    }
    Ok(())
}

/// Re-certify the unspecialized acquisition's antecedents, including the exact
/// caller witness-slot number of each forwarded proof. A portable call-entry
/// recipe may not introduce additional method-local evidence at acquisition.
fn projected_antecedent_slot_matches_portable(
    expected: &crate::modules::semantic_lowering::ProjectedAntecedentSlot,
    actual: &PortableConformanceSlotV1,
    caller_evidence: Option<&telos_semantic::generic_evidence::GenericEvidenceEnvironment>,
    caller: &telos_semantic::identity::CallableId,
    snapshot: &telos_semantic::SemanticSnapshot,
) -> bool {
    use crate::modules::semantic_lowering::{ProjectedAntecedentSlot, caller_evidence_slot_for};
    use telos_semantic::generic_evidence::GenericEvidenceSlotKey;
    match (expected, actual) {
        (
            ProjectedAntecedentSlot::Selection {
                selection,
                selector,
                nested: expected_nested,
                ..
            },
            PortableConformanceSlotV1::Selection {
                callable,
                selector: actual_selector,
                nested: actual_nested,
            },
        ) => {
            let Some(selected) = telos_semantic::trait_dispatch::selected_callable(selection) else {
                return false;
            };
            if *callable != to_stable_callable(&selected)
                || *actual_selector != super::semantic::exact_selector_pattern(selector)
                || actual_nested.len() != expected_nested.len()
            {
                return false;
            }
            let mut actual_by_slot = BTreeMap::new();
            for entry in actual_nested {
                if actual_by_slot.insert(entry.slot, &entry.recipe).is_some() {
                    return false;
                }
            }
            expected_nested.iter().all(|child| {
                let child_slot = match child {
                    ProjectedAntecedentSlot::Selection { slot, .. } | ProjectedAntecedentSlot::Assumed { slot, .. } => *slot,
                };
                actual_by_slot
                    .get(&child_slot)
                    .is_some_and(|child_actual| projected_antecedent_slot_matches_portable(child, child_actual, caller_evidence, caller, snapshot))
            })
        }
        (ProjectedAntecedentSlot::Assumed { conformance, requirement, .. }, PortableConformanceSlotV1::Forwarded { slot }) => {
            let Some(caller_evidence) = caller_evidence else {
                return false;
            };
            let key = GenericEvidenceSlotKey::new(conformance.clone(), requirement.clone());
            Some(*slot) == caller_evidence_slot_for(caller_evidence, caller, &key, snapshot)
        }
        _ => false,
    }
}

fn trait_family_antecedents_match(
    portable: &telos_compiler_artifact::executable::semantic::PortableTraitInvocationV1,
    checked: &telos_semantic::trait_dispatch::TraitDispatchSelection,
    caller: &telos_semantic::identity::CallableId,
    snapshot: &telos_semantic::SemanticSnapshot,
    pool: &PortableSemanticPoolV1,
) -> bool {
    use crate::modules::semantic_lowering::{ProjectedAntecedentSlot, project_antecedent_slots};
    let Ok(projected) = project_antecedent_slots(&checked.evidence, snapshot) else {
        return false;
    };
    let needs_recipe = projected.iter().any(ProjectedAntecedentSlot::requires_call_environment_recipe);
    if !needs_recipe {
        return portable.call_environment.is_none()
            && portable.antecedent_slots.len() == projected.len()
            && projected.iter().all(|slot| match slot {
                ProjectedAntecedentSlot::Selection {
                    slot,
                    selection,
                    selector,
                    nested,
                } if nested.is_empty() => portable
                    .antecedent_slots
                    .iter()
                    .any(|row| row.slot == *slot && row.selector == selector.encode() && trait_family_target_matches(&row.target, selection)),
                _ => false,
            });
    }
    let Some(recipe) = portable.call_environment.and_then(|id| pool.call_environments.get(id.0 as usize)) else {
        return false;
    };
    let Some(selected) = telos_semantic::trait_dispatch::selected_callable(&checked.selection) else {
        return false;
    };
    if !portable.antecedent_slots.is_empty()
        || !recipe.bindings.is_empty()
        || recipe.callable != to_stable_callable(&selected)
        || recipe.conformance_slots.len() != projected.len()
    {
        return false;
    }
    let caller_evidence = crate::modules::compile::callable_generic_evidence(snapshot, caller).ok();
    projected.iter().all(|slot| {
        let slot_index = match slot {
            ProjectedAntecedentSlot::Selection { slot, .. } | ProjectedAntecedentSlot::Assumed { slot, .. } => *slot as usize,
        };
        recipe
            .conformance_slots
            .get(slot_index)
            .is_some_and(|actual| projected_antecedent_slot_matches_portable(slot, actual, caller_evidence.as_ref(), caller, snapshot))
    })
}

fn trait_family_requirement_matches(portable: &PortableTraitRequirementV1, checked: &telos_semantic::traits::TraitRequirementId) -> bool {
    portable.owner == to_stable_declaration(&checked.owner)
        && portable.selector == checked.selector.encode()
        && portable.side == telos_semantic::metadata::stable_identity::to_stable_dispatch_side(checked.side)
}

fn trait_family_target_matches(portable: &PortableTraitSelectionTargetV1, checked: &telos_semantic::impls::RequirementSelectionTemplate) -> bool {
    use telos_semantic::impls::RequirementSelectionTemplate as S;
    match (portable, checked) {
        (
            PortableTraitSelectionTargetV1::Callable { callable: actual },
            S::ConformanceCallable { callable } | S::InherentCallable { callable, .. } | S::TraitDefault { callable },
        ) => *actual == to_stable_callable(callable),
        (PortableTraitSelectionTargetV1::Callable { callable }, S::ConditionalInherent { candidate, .. }) => {
            *callable == to_stable_callable(&candidate.callable)
        }
        (PortableTraitSelectionTargetV1::DataComponent { component: actual, .. }, S::DataComponent { component, .. }) => {
            actual.owner == to_stable_declaration(&component.owner) && actual.index == component.index
        }
        _ => false,
    }
}

/// Certifies every portable typed route instruction against the route sets
/// the semantic snapshot formed, and returns the source callable realized by
/// each marked arm method.
///
/// A `RouteArm` must directly follow the `Constant` push of a method recipe
/// whose holder and selector name a snapshot route set; its rank, arm count
/// and runtime-tested fixed-slot count must equal that set's, and the arm's
/// implementation kind must match the recipe body. A `RouteArmSlot` must
/// follow the same method push and one class push per certified predicate
/// class, in canonical order. Every arm of every touched set, and every
/// runtime-tested fixed slot of every arm, must be supplied exactly once. Only
/// module initializers may carry route instructions.
fn validate_typed_routes(
    image: &ExecutableImageV1,
    snapshot: Option<&telos_semantic::SemanticSnapshot>,
) -> Result<BTreeMap<u32, CertifiedRouteArmRef>, ExecutableValidationError> {
    use telos_compiler_artifact::executable::constant::MethodBodyV1;
    use telos_semantic::routes::RouteSlotPredicate;

    if !image.prototypes.iter().any(|prototype| prototype.code.iter().any(is_typed_route_instruction)) {
        return Ok(BTreeMap::new());
    }
    let Some(snapshot) = snapshot else {
        return Err(ExecutableValidationError::InvalidExecutableReference {
            table: "typed routes",
            index: 0,
            detail: "portable typed routes lack certified diagnostic metadata".into(),
        });
    };
    let sets = snapshot_route_sets(snapshot);
    let signatures = snapshot.callable_signatures();
    let mut arms = BTreeMap::<u32, CertifiedRouteArm>::new();
    let mut ranks = BTreeMap::<RouteEntryKey, BTreeSet<usize>>::new();
    let mut supplied_slots = BTreeMap::<u32, BTreeSet<u16>>::new();

    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        if !prototype.code.iter().any(is_typed_route_instruction) {
            continue;
        }
        let invalid = |instruction: usize, detail: String| ExecutableValidationError::InvalidInstruction {
            prototype: prototype_index,
            instruction,
            operand: "typed route",
            detail,
        };
        let PrototypeOwnerV1::ModuleInitializer { module } = &prototype.owner else {
            return Err(invalid(0, "typed route instructions are only certified in module initializers".into()));
        };
        let image_module = image
            .modules
            .iter()
            .find(|entry| &entry.identity == module)
            .ok_or_else(|| invalid(0, "typed route initializer module is absent from the image".into()))?;
        let method_constant_at = |instruction: usize, at: Option<usize>| -> Result<u32, ExecutableValidationError> {
            let Some(PortableInstructionV1::Constant { operand0 }) = at.and_then(|at| prototype.code.get(at)) else {
                return Err(invalid(instruction, "typed route operand is not a pushed method constant".into()));
            };
            let constant = prototype
                .constants
                .get(usize::from(*operand0))
                .ok_or_else(|| invalid(instruction, "typed route method constant is out of range".into()))?;
            if !matches!(image.constants.get(constant.0 as usize), Some(ConstantRecipeV1::Method { .. })) {
                return Err(invalid(instruction, "typed route operand is not a method recipe".into()));
            }
            Ok(constant.0)
        };
        let symbol_at = |operand: u16| -> Option<&str> {
            prototype
                .constants
                .get(usize::from(operand))
                .and_then(|constant| image.constants.get(constant.0 as usize))
                .and_then(|constant| match constant {
                    ConstantRecipeV1::Symbol { text } => Some(text.as_str()),
                    _ => None,
                })
        };
        let class_push_at = |instruction: usize, at: usize| -> Result<StableDeclarationRef, ExecutableValidationError> {
            match prototype.code.get(at) {
                Some(PortableInstructionV1::GetGlobal { operand0 }) => {
                    let name = symbol_at(*operand0).ok_or_else(|| invalid(instruction, "typed route predicate global is not a symbol".into()))?;
                    let owner = telos_semantic::metadata::stable_identity::from_stable_module(module).map_err(|error| invalid(instruction, error))?;
                    Ok(to_stable_declaration(&telos_modules::DeclarationId::new(owner, name.into())))
                }
                Some(PortableInstructionV1::GetLinked { operand0 }) => {
                    let Some(PortableLinkedReadV1::Binding { module: owner_module, name }) = image_module.linked_reads.get(usize::from(*operand0)) else {
                        return Err(invalid(instruction, "typed route predicate linked read is not a binding".into()));
                    };
                    let owner = telos_semantic::metadata::stable_identity::from_stable_module(owner_module).map_err(|error| invalid(instruction, error))?;
                    Ok(to_stable_declaration(&telos_modules::DeclarationId::new(owner, name.clone().into_boxed_str())))
                }
                Some(PortableInstructionV1::Constant { operand0 }) => {
                    let constant = prototype
                        .constants
                        .get(usize::from(*operand0))
                        .and_then(|constant| image.constants.get(constant.0 as usize));
                    match constant {
                        Some(ConstantRecipeV1::Class { reference }) if reference.side == StableDispatchSide::Instance => Ok(reference.declaration.clone()),
                        _ => Err(invalid(instruction, "typed route predicate constant is not an instance class reference".into())),
                    }
                }
                _ => Err(invalid(instruction, "typed route predicate is not a class reference".into())),
            }
        };

        // Declaration of the class block currently open in the initializer:
        // a `Class` definition or a pushed class reference being reopened,
        // closed by `FinalizeClass`.
        let mut open_class: Option<StableDeclarationRef> = None;
        for (instruction_index, instruction) in prototype.code.iter().enumerate() {
            match *instruction {
                PortableInstructionV1::Class { operand0 } => {
                    let name = symbol_at(operand0).ok_or_else(|| invalid(instruction_index, "class definition name is not a symbol".into()))?;
                    let module = telos_semantic::metadata::stable_identity::from_stable_module(module).map_err(|error| invalid(instruction_index, error))?;
                    open_class = Some(to_stable_declaration(&telos_modules::DeclarationId::new(module, name.into())));
                }
                PortableInstructionV1::Constant { operand0 } => {
                    if let Some(ConstantRecipeV1::Class { reference }) = prototype
                        .constants
                        .get(usize::from(operand0))
                        .and_then(|constant| image.constants.get(constant.0 as usize))
                        && reference.side == StableDispatchSide::Instance
                    {
                        open_class = Some(reference.declaration.clone());
                    }
                }
                PortableInstructionV1::FinalizeClass {} => open_class = None,
                PortableInstructionV1::RouteArm { rank, arm_count, slots } => {
                    let constant = method_constant_at(instruction_index, instruction_index.checked_sub(1))?;
                    let Some(ConstantRecipeV1::Method { recipe }) = image.constants.get(constant as usize) else {
                        unreachable!()
                    };
                    // The next instruction installs the arm on the open class
                    // block; it fixes the entry's holder, side and selector.
                    let Some(PortableInstructionV1::Method {
                        operand0,
                        operand1: class_side,
                    }) = prototype.code.get(instruction_index + 1)
                    else {
                        return Err(invalid(instruction_index, "typed route arm is not installed by the next instruction".into()));
                    };
                    if symbol_at(*operand0) != Some(recipe.signature.selector.as_str()) {
                        return Err(invalid(
                            instruction_index,
                            "typed route arm installation selector differs from its method".into(),
                        ));
                    }
                    let declaration = open_class
                        .clone()
                        .ok_or_else(|| invalid(instruction_index, "typed route arm is installed outside a class definition".into()))?;
                    let is_inherited_alias = matches!(recipe.body, MethodBodyV1::InheritedAlias { .. });
                    let side = if *class_side {
                        StableDispatchSide::Class
                    } else {
                        StableDispatchSide::Instance
                    };
                    let semantic_selector = canonical_method_identity_selector(&recipe.signature).map_err(|detail| invalid(instruction_index, detail))?;
                    let entry = (declaration.clone(), side, semantic_selector.encode());
                    let set = sets
                        .get(&entry)
                        .ok_or_else(|| invalid(instruction_index, format!("no certified route set for `{}`", recipe.signature.selector)))?;
                    let rank = usize::from(rank);
                    if set.arms.len() != usize::from(arm_count) || rank >= set.arms.len() || set.expected_slots.len() != usize::from(slots) {
                        return Err(invalid(instruction_index, "typed route arm shape differs from its certified route set".into()));
                    }
                    let callable = &set.arms[rank].source_callable;
                    let arm_owner = callable.try_declaration_owner().map(to_stable_declaration);
                    if let Some(holder) = &recipe.holder {
                        let holder_matches = holder.declaration == declaration || (is_inherited_alias && arm_owner.as_ref() == Some(&holder.declaration));
                        if !holder_matches {
                            return Err(invalid(instruction_index, "typed route arm holder differs from its installing class".into()));
                        }
                    }
                    let source_signature = signatures
                        .get(callable)
                        .ok_or_else(|| invalid(instruction_index, "certified route arm has no callable signature".into()))?;
                    // A normalized fixed selector is not sufficient to
                    // authenticate a rest arm. The physical declaration
                    // spelling and capture coordinates must agree with the
                    // certified source formal layout, including aliases.
                    if recipe.signature.selector != crate::compiler::lib::runtime_callable_selector(source_signature) {
                        return Err(invalid(
                            instruction_index,
                            "typed route arm declaration spelling differs from its certified callable".into(),
                        ));
                    }
                    use telos_ast::ast::RestMode as M;
                    let at = |mode| {
                        source_signature
                            .parameters
                            .iter()
                            .position(|p| p.rest == mode)
                            .and_then(|i| u16::try_from(i).ok())
                    };
                    let actual = match recipe.signature.rest.as_ref().map(|rest| &rest.mode) {
                        None => (None, None, None),
                        Some(RestModeV1::Positional { param_index }) => (Some(*param_index), None, None),
                        Some(RestModeV1::Labeled { param_index }) => (None, Some(*param_index), None),
                        Some(RestModeV1::Complete { param_index }) => (None, None, Some(*param_index)),
                        Some(RestModeV1::Split {
                            positional_param_index,
                            labeled_param_index,
                        }) => (Some(*positional_param_index), Some(*labeled_param_index), None),
                    };
                    if actual != (at(M::Positional), at(M::Labeled), at(M::Complete)) {
                        return Err(invalid(
                            instruction_index,
                            "typed route arm capture coordinates differ from its certified callable".into(),
                        ));
                    }
                    let native = source_signature.implementation == telos_common::modifier::ImplementationKind::Native;
                    if is_inherited_alias {
                        use telos_compiler_artifact::executable::constant::InheritedAliasTargetV1;
                        use telos_semantic::routes::EffectiveRouteArmBinding;
                        let receiver = telos_semantic::metadata::stable_identity::from_stable_declaration(&declaration)
                            .map_err(|detail| invalid(instruction_index, detail))?;
                        let semantic_side = if *class_side {
                            telos_semantic::identity::DispatchSide::Class
                        } else {
                            telos_semantic::identity::DispatchSide::Instance
                        };
                        let effective_arm = snapshot
                            .dispatch
                            .effective_route(&receiver, semantic_side, &semantic_selector)
                            .and_then(|route| route.arms.get(rank));
                        let valid_alias = match (&recipe.body, effective_arm) {
                            (
                                MethodBodyV1::InheritedAlias {
                                    target: InheritedAliasTargetV1::RouteArm { parent_rank },
                                },
                                Some(effective),
                            ) => matches!(&effective.binding, EffectiveRouteArmBinding::Inherited { parent_rank: certified, .. }
                                if certified == parent_rank && &effective.arm.source_callable == callable),
                            _ => false,
                        };
                        if !valid_alias || arm_owner.as_ref() == Some(&declaration) {
                            return Err(invalid(
                                instruction_index,
                                "inherited typed route alias does not match its certified parent rank".into(),
                            ));
                        }
                    } else if arm_owner.as_ref() != Some(&declaration) || native != matches!(recipe.body, MethodBodyV1::Native { .. }) {
                        return Err(invalid(
                            instruction_index,
                            "typed route arm body kind differs from its certified callable".into(),
                        ));
                    }
                    if !ranks.entry(entry.clone()).or_default().insert(rank) {
                        return Err(invalid(instruction_index, "typed route arm rank is marked twice".into()));
                    }
                    if arms
                        .insert(
                            constant,
                            CertifiedRouteArm {
                                entry,
                                rank,
                                set: Arc::clone(set),
                            },
                        )
                        .is_some()
                    {
                        return Err(invalid(instruction_index, "typed route arm method is marked twice".into()));
                    }
                }
                PortableInstructionV1::RouteArmSlot { slot, count } => {
                    let count = usize::from(count);
                    let constant = method_constant_at(instruction_index, instruction_index.checked_sub(count + 1))?;
                    let arm = arms
                        .get(&constant)
                        .ok_or_else(|| invalid(instruction_index, "typed route predicate precedes its arm marker".into()))?;
                    if !arm.set.expected_slots.iter().any(|expected| expected.slot == slot) {
                        return Err(invalid(instruction_index, "typed route predicate slot is not runtime-tested".into()));
                    }
                    let expected = match arm.set.arms[arm.rank].predicates.get(usize::from(slot)) {
                        Some(RouteSlotPredicate::Always) => Vec::new(),
                        Some(RouteSlotPredicate::NominalAncestry { first, rest }) => {
                            std::iter::once(first).chain(rest.iter()).map(to_stable_declaration).collect()
                        }
                        None => return Err(invalid(instruction_index, "certified route arm has no predicate for its slot".into())),
                    };
                    let actual = (instruction_index - count..instruction_index)
                        .map(|at| class_push_at(instruction_index, at))
                        .collect::<Result<Vec<_>, _>>()?;
                    if actual != expected {
                        return Err(invalid(instruction_index, "typed route predicate classes differ from the certified arm".into()));
                    }
                    if !supplied_slots.entry(constant).or_default().insert(slot) {
                        return Err(invalid(instruction_index, "typed route predicate slot is supplied twice".into()));
                    }
                }
                _ => {}
            }
        }
    }

    for (entry, marked) in &ranks {
        if marked.len() != sets[entry].arms.len() {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "typed routes",
                index: 0,
                detail: format!("route set for `{}` is missing certified arms", entry.2),
            });
        }
    }
    arms.into_iter()
        .map(|(constant, arm)| {
            let supplied = supplied_slots.get(&constant).map(|slots| slots.len()).unwrap_or(0);
            if supplied != arm.set.expected_slots.len() {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "typed routes",
                    index: constant as usize,
                    detail: format!("route arm {} of `{}` is missing predicate slots", arm.rank, arm.entry.2),
                });
            }
            let (declaration, side, selector) = arm.entry;
            Ok((
                constant,
                CertifiedRouteArmRef {
                    entry: StableCallableRef {
                        owner: StableCallableOwnerRef::Declaration(declaration),
                        side,
                        selector: selector.into(),
                    },
                    callable: to_stable_callable(&arm.set.arms[arm.rank].source_callable),
                    rank: u16::try_from(arm.rank).expect("rank was checked against a u16 arm count"),
                },
            ))
        })
        .collect()
}

fn validate_prototype_operands(
    image: &ExecutableImageV1,
    context: &ExecutableValidationContext<'_>,
    prototype_index: usize,
    prototype: &PortablePrototypeV1,
) -> Result<(), ExecutableValidationError> {
    for (instruction_index, instruction) in prototype.code.iter().enumerate() {
        // With a semantic snapshot, `validate_typed_routes` certifies route
        // instructions against the snapshot's route sets; without one there
        // is no authority for them.
        if context.snapshot.is_none() && is_typed_route_instruction(instruction) {
            return Err(ExecutableValidationError::InvalidInstruction {
                prototype: prototype_index,
                instruction: instruction_index,
                operand: "typed route",
                detail: "portable typed routes lack certified diagnostic metadata".into(),
            });
        }
        let mut invalid = None;
        instruction.visit_operands(|domain, value| {
            if invalid.is_none() && !matches!(domain, OperandDomainV1::Local | OperandDomainV1::Upvalue | OperandDomainV1::RelativeJump) {
                invalid = validate_instruction_operand(image, context, prototype_index, prototype, instruction_index, domain, value).err();
            }
        });
        if let Some(error) = invalid {
            return Err(error);
        }
    }
    Ok(())
}

fn validate_instruction_operand(
    image: &ExecutableImageV1,
    context: &ExecutableValidationContext<'_>,
    prototype_index: usize,
    prototype: &PortablePrototypeV1,
    instruction_index: usize,
    domain: OperandDomainV1,
    value: PortableOperandValueV1,
) -> Result<(), ExecutableValidationError> {
    let invalid = |detail: String| ExecutableValidationError::InvalidInstruction {
        prototype: prototype_index,
        instruction: instruction_index,
        operand: operand_domain_name(domain),
        detail,
    };
    match domain {
        OperandDomainV1::Constant
        | OperandDomainV1::SymbolConstant
        | OperandDomainV1::ClosureTemplateConstant
        | OperandDomainV1::MethodConstant
        | OperandDomainV1::ModuleConstant
        | OperandDomainV1::SelectorSpecification => {
            let local_index = unsigned_operand(value).and_then(|value| usize::try_from(value).ok());
            let Some(local_index) = local_index else {
                return Err(invalid("operand is not an unsigned constant-pool index".to_owned()));
            };
            let Some(constant_id) = prototype.constants.get(local_index) else {
                return Err(invalid(format!("local constant index {local_index} is absent")));
            };
            let Some(constant) = image.constants.get(constant_id.0 as usize) else {
                return Err(invalid(format!("constant recipe {} is absent", constant_id.0)));
            };
            let domain_matches = match (domain, constant) {
                (OperandDomainV1::SymbolConstant, ConstantRecipeV1::Symbol { .. }) => true,
                (OperandDomainV1::ClosureTemplateConstant, ConstantRecipeV1::ClosureTemplate { .. }) => true,
                (OperandDomainV1::MethodConstant, ConstantRecipeV1::Method { .. }) => true,
                (OperandDomainV1::ModuleConstant, ConstantRecipeV1::Module { module }) => context.has_semantic_module(module),
                (OperandDomainV1::SelectorSpecification, ConstantRecipeV1::Symbol { .. } | ConstantRecipeV1::SelectorPattern { .. }) => true,
                (OperandDomainV1::Constant, _) => true,
                _ => false,
            };
            if !domain_matches {
                return Err(invalid(format!("constant recipe {constant:?} does not satisfy its declared domain")));
            }
            if domain == OperandDomainV1::ClosureTemplateConstant {
                let ConstantRecipeV1::ClosureTemplate { prototype: child, .. } = constant else {
                    return Err(invalid("closure-template operand does not resolve to a closure template".to_owned()));
                };
                let Some(child_prototype) = image.prototypes.get(child.0 as usize) else {
                    return Err(invalid(format!("closure target prototype {} is absent", child.0)));
                };
                if let PrototypeOwnerV1::Nested { parent, .. } = &child_prototype.owner
                    && parent.0 as usize != prototype_index
                {
                    return Err(invalid(format!(
                        "nested closure target {} belongs to parent {}, not this prototype",
                        child.0, parent.0
                    )));
                }
            }
        }
        OperandDomainV1::LinkedRead => {
            let Some(index) = unsigned_operand(value).and_then(|value| usize::try_from(value).ok()) else {
                return Err(invalid("operand is not an unsigned linked-read index".to_owned()));
            };
            let module = prototype_module(image, prototype_index)?;
            let Some(module) = image.modules.iter().find(|row| row.identity == *module) else {
                return Err(invalid(format!("prototype module {module:?} has no executable row")));
            };
            if index >= module.linked_reads.len() {
                return Err(invalid(format!("linked-read index {index} is absent from the owning module")));
            }
        }
        OperandDomainV1::Local => {
            let Some(slot) = unsigned_operand(value) else {
                return Err(invalid("operand is not an unsigned frame-slot index".to_owned()));
            };
            if slot >= prototype.max_slots {
                return Err(invalid(format!("frame slot {slot} exceeds max_slots {}", prototype.max_slots)));
            }
        }
        OperandDomainV1::Upvalue => {
            let Some(slot) = unsigned_operand(value) else {
                return Err(invalid("operand is not an unsigned upvalue index".to_owned()));
            };
            if slot as usize >= prototype.upvalues.len() {
                return Err(invalid(format!("upvalue slot {slot} exceeds {} captures", prototype.upvalues.len())));
            }
        }
        OperandDomainV1::Field => {
            let Some(_slot) = unsigned_operand(value).and_then(|slot| u16::try_from(slot).ok()) else {
                return Err(invalid("operand is not a portable field-slot index".to_owned()));
            };
            // Field-layout authority is flow-sensitive and checked after
            // method installation and closure activation provenance exists.
        }
        OperandDomainV1::RelativeJump => {
            let PortableOperandValueV1::Signed(offset) = value else {
                return Err(invalid("operand is not a signed relative branch offset".to_owned()));
            };
            validate_branch_target(prototype_index, instruction_index, prototype.code.len(), offset)?;
        }
        OperandDomainV1::AnonymousProduct
        | OperandDomainV1::AssociatedTarget
        | OperandDomainV1::CallEnvironment
        | OperandDomainV1::ConditionalFamily
        | OperandDomainV1::AcquiredFamily
        | OperandDomainV1::DataConstruction
        | OperandDomainV1::DataDeclaration
        | OperandDomainV1::DataTarget
        | OperandDomainV1::EnumDeclaration
        | OperandDomainV1::FamilyCandidates
        | OperandDomainV1::FamilyDescriptor
        | OperandDomainV1::FamilyOperation
        | OperandDomainV1::TraitInvocation
        | OperandDomainV1::TraitRequirementInvocation
        | OperandDomainV1::ExistentialPack
        | OperandDomainV1::CheckedExistentialPack
        | OperandDomainV1::ExistentialRequirementInvocation
        | OperandDomainV1::TypeParameterReceiver
        | OperandDomainV1::ReifiedTypeTest
        | OperandDomainV1::RuntimeTestCarrier
        | OperandDomainV1::RuntimeIntrinsicSite
        | OperandDomainV1::ExactValueType
        | OperandDomainV1::VariantTarget => {
            let Some(index) = unsigned_operand(value).and_then(|value| usize::try_from(value).ok()) else {
                return Err(invalid("operand is not an unsigned semantic-pool index".to_owned()));
            };
            let Some(pool) = image.semantic_pools.get(prototype.semantics.0 as usize) else {
                return Err(invalid(format!("semantic pool {} is absent", prototype.semantics.0)));
            };
            let table_len = semantic_operand_table_len(pool, domain);
            if index >= table_len {
                return Err(invalid(format!("semantic-pool index {index} exceeds table length {table_len}")));
            }
            if domain == OperandDomainV1::ReifiedTypeTest && &pool.type_tests[index].viewer != prototype_module(image, prototype_index)? {
                return Err(invalid("reified type-test viewer does not match the prototype's lexical module".to_owned()));
            }
            if domain == OperandDomainV1::RuntimeTestCarrier {
                let row = &pool.runtime_test_carriers[index];
                if &row.viewer != prototype_module(image, prototype_index)? {
                    return Err(invalid("runtime test carrier viewer does not match the prototype's lexical module".to_owned()));
                }
                let expects_result_carrier = matches!(prototype.code[instruction_index], PortableInstructionV1::RuntimeTestAsTest { .. });
                if row.result_carrier.is_some() != expects_result_carrier {
                    return Err(invalid(
                        if expects_result_carrier {
                            "RuntimeTestAsTest requires a result_carrier recipe"
                        } else {
                            "non-asTest carrier instruction must not carry a result_carrier recipe"
                        }
                        .to_owned(),
                    ));
                }
            }
            if domain == OperandDomainV1::RuntimeIntrinsicSite {
                let row = &pool.runtime_intrinsics[index];
                let operation = super::semantic_materialize::runtime_intrinsic_operation(&row.operation);
                let representation = super::semantic_materialize::runtime_representation_proof(&row.representation);
                let expected_operands = operation.descriptor().operands;
                match prototype.code[instruction_index] {
                    PortableInstructionV1::TryRuntimeIntrinsic { operands, .. } => {
                        if operands != expected_operands {
                            return Err(invalid(format!(
                                "TryRuntimeIntrinsic operand count {operands} mismatches {:?} descriptor (expected {expected_operands})",
                                operation
                            )));
                        }
                        if representation.is_guaranteed() {
                            return Err(invalid(
                                "TryRuntimeIntrinsic cannot reference a Guaranteed runtime-intrinsic site without a normal miss condition".to_owned(),
                            ));
                        }
                    }
                    PortableInstructionV1::RuntimeIntrinsic { operands, .. } => {
                        if operands != expected_operands {
                            return Err(invalid(format!(
                                "RuntimeIntrinsic operand count {operands} mismatches {:?} descriptor (expected {expected_operands})",
                                operation
                            )));
                        }
                        if representation.is_guarded() {
                            return Err(invalid(
                                "unconditional RuntimeIntrinsic cannot reference a Guarded runtime-intrinsic site".to_owned(),
                            ));
                        }
                    }
                    _ => {
                        return Err(invalid("RuntimeIntrinsicSite operand used by non-intrinsic instruction".to_owned()));
                    }
                }
            }
        }
        OperandDomainV1::Component => {
            // This operand is a runtime logical component ordinal, not a
            // semantic-pool entry. Its VM bounds depend on the selected value's
            // runtime shape, so it is intentionally not remapped as a pool ID.
            if unsigned_operand(value).is_none() {
                return Err(invalid("component ordinal is not unsigned".to_owned()));
            }
        }
        OperandDomainV1::Access
        | OperandDomainV1::BottomIntrinsic
        | OperandDomainV1::FamilyKind
        | OperandDomainV1::SendKind
        | OperandDomainV1::RuntimeTypeOperation => {
            if !matches!(value, PortableOperandValueV1::Tag(_)) {
                return Err(invalid("operand is not a validated portable tag".to_owned()));
            }
        }
        OperandDomainV1::Flag => {
            if !matches!(value, PortableOperandValueV1::Boolean(_)) {
                return Err(invalid("operand is not a canonical boolean".to_owned()));
            }
        }
        OperandDomainV1::Arity | OperandDomainV1::Count => {
            if unsigned_operand(value).is_none() {
                return Err(invalid("operand is not an unsigned arity/count".to_owned()));
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ReachableStackState {
    /// Total values above `CallFrame::stack_offset`, including receiver and parameters.
    height: usize,
    /// The receiver/parameter window established when this frame is entered.
    floor: usize,
}

impl ReachableStackState {
    fn adjust(self, prototype: usize, instruction: usize, pop: usize, push: usize) -> Result<Self, ExecutableValidationError> {
        let Some(available) = self.height.checked_sub(self.floor) else {
            return Err(ExecutableValidationError::StackUnderflow {
                prototype,
                instruction,
                required: pop,
                available: 0,
            });
        };
        if pop > available {
            return Err(ExecutableValidationError::StackUnderflow {
                prototype,
                instruction,
                required: pop,
                available,
            });
        }
        let height = self
            .height
            .checked_sub(pop)
            .and_then(|height| height.checked_add(push))
            .ok_or(ExecutableValidationError::StackDepthOverflow { prototype, instruction })?;
        Ok(Self { height, floor: self.floor })
    }
}

#[derive(Clone, Copy, Debug)]
struct StackDelta {
    pop: usize,
    push: usize,
}

#[derive(Clone, Copy, Debug)]
enum StackTransfer {
    Linear(StackDelta),
    Conditional { taken: StackDelta, fallthrough: StackDelta },
}

fn apply_stack_delta(
    state: ReachableStackState,
    delta: StackDelta,
    prototype: usize,
    instruction: usize,
) -> Result<ReachableStackState, ExecutableValidationError> {
    state.adjust(prototype, instruction, delta.pop, delta.push)
}

fn require_stack_values(state: ReachableStackState, prototype: usize, instruction: usize, required: usize) -> Result<(), ExecutableValidationError> {
    let Some(available) = state.height.checked_sub(state.floor) else {
        return Err(ExecutableValidationError::StackUnderflow {
            prototype,
            instruction,
            required,
            available: 0,
        });
    };
    if available < required {
        return Err(ExecutableValidationError::StackUnderflow {
            prototype,
            instruction,
            required,
            available,
        });
    }
    Ok(())
}

fn require_live_local_slot(
    state: ReachableStackState,
    prototype: usize,
    instruction: usize,
    slot: usize,
    insertion: bool,
) -> Result<(), ExecutableValidationError> {
    let limit = state
        .height
        .checked_add(usize::from(insertion))
        .ok_or(ExecutableValidationError::StackDepthOverflow { prototype, instruction })?;
    if slot >= limit {
        return Err(ExecutableValidationError::InvalidLocalSlot {
            prototype,
            instruction,
            slot,
            limit,
        });
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Default)]
struct PrototypeActivationRoles {
    block_template: bool,
    non_block: bool,
}

impl PrototypeActivationRoles {
    fn guarantees_home_frame_token(self) -> bool {
        self.block_template && !self.non_block
    }
}

fn activation_closure_target(image: &ExecutableImageV1, constant_id: u32, table: &'static str, index: usize) -> Result<usize, ExecutableValidationError> {
    let Some(ConstantRecipeV1::ClosureTemplate { prototype, .. }) = image.constants.get(constant_id as usize) else {
        return Err(ExecutableValidationError::InvalidExecutableReference {
            table,
            index,
            detail: format!("constant {constant_id} is absent or is not a closure template"),
        });
    };
    let target = prototype.0 as usize;
    if target >= image.prototypes.len() {
        return Err(ExecutableValidationError::InvalidExecutableReference {
            table,
            index,
            detail: format!("closure template targets absent prototype {}", prototype.0),
        });
    }
    Ok(target)
}

fn classify_prototype_activation_roles(image: &ExecutableImageV1) -> Result<Vec<PrototypeActivationRoles>, ExecutableValidationError> {
    let mut roles = vec![PrototypeActivationRoles::default(); image.prototypes.len()];
    for (index, prototype) in image.prototypes.iter().enumerate() {
        if matches!(prototype.owner, PrototypeOwnerV1::ModuleInitializer { .. } | PrototypeOwnerV1::Callable { .. }) {
            roles[index].non_block = true;
        }
        for (instruction_index, instruction) in prototype.code.iter().enumerate() {
            let PortableInstructionV1::Closure { operand0 } = instruction else {
                continue;
            };
            let Some(constant_id) = prototype.constants.get(usize::from(*operand0)) else {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "block activation graph",
                    index: instruction_index,
                    detail: format!("prototype {index} closure instruction references absent constant slot {operand0}"),
                });
            };
            let target = activation_closure_target(image, constant_id.0, "block activation graph", instruction_index)?;
            roles[target].block_template = true;
        }
    }

    for (constant_index, constant) in image.constants.iter().enumerate() {
        let ConstantRecipeV1::Method { recipe } = constant else {
            continue;
        };
        let telos_compiler_artifact::executable::constant::MethodBodyV1::Closure { template } = &recipe.body else {
            continue;
        };
        let target = activation_closure_target(image, template.0, "method-body activation graph", constant_index)?;
        roles[target].non_block = true;
    }

    for (index, prototype) in image.prototypes.iter().enumerate() {
        if roles[index].block_template && !prototype.needs_intrinsic_context {
            if prototype.code.iter().any(|op| {
                matches!(
                    op,
                    PortableInstructionV1::BottomIntrinsic {
                        kind: telos_compiler_artifact::executable::instruction::PortableBottomIntrinsicV1::Unsupported
                            | telos_compiler_artifact::executable::instruction::PortableBottomIntrinsicV1::Unimplemented,
                    }
                )
            }) {
                return Err(ExecutableValidationError::InvalidPrototypeLayout {
                    prototype: index,
                    detail: "block bottom intrinsic lacks lexical context metadata".to_owned(),
                });
            }
            for (instruction_index, instruction) in prototype.code.iter().enumerate() {
                let PortableInstructionV1::Closure { operand0 } = instruction else { continue };
                let constant = prototype.constants[usize::from(*operand0)];
                let child = activation_closure_target(image, constant.0, "block activation graph", instruction_index)?;
                if image.prototypes[child].needs_intrinsic_context {
                    return Err(ExecutableValidationError::InvalidPrototypeLayout {
                        prototype: index,
                        detail: "nested intrinsic context requirement must propagate through enclosing blocks".to_owned(),
                    });
                }
            }
        }
    }
    Ok(roles)
}

fn prototype_entry_slots(prototype_index: usize, prototype: &PortablePrototypeV1) -> Result<usize, ExecutableValidationError> {
    match prototype.owner {
        PrototypeOwnerV1::ModuleInitializer { .. } => Ok(0),
        PrototypeOwnerV1::Callable { .. } | PrototypeOwnerV1::Nested { .. } => {
            let rest_slots = usize::from(prototype.parameters.rest.is_some());
            (prototype.parameters.fixed_positionals as usize)
                .checked_add(prototype.parameters.fixed_labels.len())
                .and_then(|slots| slots.checked_add(rest_slots))
                .and_then(|slots| slots.checked_add(1))
                .ok_or_else(|| ExecutableValidationError::InvalidPrototypeLayout {
                    prototype: prototype_index,
                    detail: "receiver and parameter entry-slot count overflowed".to_owned(),
                })
        }
    }
}

#[derive(Clone, Copy)]
enum AnonymousProductShape {
    Tuple,
    Record,
    Pack,
}

fn anonymous_product_stack_values(
    image: &ExecutableImageV1,
    prototype_index: usize,
    prototype: &PortablePrototypeV1,
    instruction_index: usize,
    spec: u16,
    expected: AnonymousProductShape,
) -> Result<usize, ExecutableValidationError> {
    let invalid = |detail: String| ExecutableValidationError::InvalidInstruction {
        prototype: prototype_index,
        instruction: instruction_index,
        operand: "anonymous-product specification",
        detail,
    };
    let pool_index = prototype.semantics.0 as usize;
    let product = image
        .semantic_pools
        .get(pool_index)
        .and_then(|pool| pool.anonymous_products.get(usize::from(spec)))
        .ok_or_else(|| invalid(format!("semantic product {} is absent from pool {pool_index}", spec)))?;
    use telos_compiler_artifact::executable::semantic::PortableAnonymousProductKindV1 as K;
    let count = match (expected, &product.kind) {
        (AnonymousProductShape::Tuple, K::Tuple { positional_len, labels }) | (AnonymousProductShape::Pack, K::Pack { positional_len, labels }) => {
            usize::try_from(*positional_len)
                .ok()
                .and_then(|positionals| positionals.checked_add(labels.len()))
                .ok_or(ExecutableValidationError::StackDepthOverflow {
                    prototype: prototype_index,
                    instruction: instruction_index,
                })?
        }
        (AnonymousProductShape::Record, K::Record { logical_keys, .. }) => logical_keys.len(),
        (AnonymousProductShape::Tuple, _) => return Err(invalid("static Tuple instruction references a non-Tuple product".to_owned())),
        (AnonymousProductShape::Record, _) => return Err(invalid("static Record instruction references a non-Record product".to_owned())),
        (AnonymousProductShape::Pack, _) => return Err(invalid("static Pack instruction references a non-Pack product".to_owned())),
    };
    Ok(count)
}

#[allow(
    clippy::too_many_arguments,
    reason = "Stack transfer consumes the exact instruction, owner, activation, and path state"
)]
fn instruction_stack_transfer(
    image: &ExecutableImageV1,
    prototype: usize,
    prototype_data: &PortablePrototypeV1,
    instruction_index: usize,
    instruction: &PortableInstructionV1,
    owner: &PrototypeOwnerV1,
    activation_roles: PrototypeActivationRoles,
    state: ReachableStackState,
) -> Result<StackTransfer, ExecutableValidationError> {
    use PortableInstructionV1 as I;

    let linear = |pop, push| StackTransfer::Linear(StackDelta { pop, push });
    match *instruction {
        I::Constant { .. }
        | I::Nil {}
        | I::True {}
        | I::False {}
        | I::Closure { .. }
        | I::GetEllipsis {}
        | I::GetGlobal { .. }
        | I::GetGlobalChecked { .. }
        | I::UninitializedBinding {}
        | I::GetLinked { .. }
        | I::LoadStaticConstant { .. }
        | I::LoadTypeParameterClass { .. }
        | I::LoadCallKeySelector { .. }
        | I::ReifyTypeForm { .. } => Ok(linear(0, 1)),
        I::Pop {} => Ok(linear(1, 0)),
        I::GetLocal { operand0 } | I::GetLocalChecked { operand0, .. } => {
            require_live_local_slot(state, prototype, instruction_index, usize::from(operand0), false)?;
            Ok(linear(0, 1))
        }
        I::SetLocal { operand0 } => {
            require_live_local_slot(state, prototype, instruction_index, usize::from(operand0), false)?;
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(0, 0))
        }
        I::DefineGlobal { .. } => Ok(linear(1, 0)),
        I::SetGlobal { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(0, 0))
        }
        I::GetSelf {} => {
            require_live_local_slot(state, prototype, instruction_index, 0, false)?;
            Ok(linear(0, 1))
        }
        I::Class { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::Method { .. } => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(1, 0))
        }
        I::FinalizeClass {} => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(0, 0))
        }
        I::MakeFamily { .. } | I::MakeConditionalFamily { .. } | I::MakeAcquiredFamily { .. } | I::PackExistential { .. } | I::PackExistentialChecked { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::MakeResolvedBoundMethod { .. } | I::MakeAssociatedFamily { .. } | I::MakeUnboundFamily { .. } => Ok(linear(0, 1)),
        I::MakeTraitBoundMethod { .. } | I::MakeAssumedFamily { .. } | I::MakeExistentialFamily { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::GetField { .. } | I::GetFieldChecked { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::SetField { .. } => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 1))
        }
        I::Invoke { operand0: arity, .. } | I::SuperSend { operand0: arity, .. } => {
            let operands = usize::from(arity).checked_add(1).ok_or(ExecutableValidationError::StackDepthOverflow {
                prototype,
                instruction: instruction_index,
            })?;
            require_stack_values(state, prototype, instruction_index, operands)?;
            Ok(linear(operands, 1))
        }
        I::InvokeCompilerInternal { operand0: arity, .. } | I::InvokeSpecialized { operand0: arity, .. } => {
            let operands = usize::from(arity).checked_add(1).ok_or(ExecutableValidationError::StackDepthOverflow {
                prototype,
                instruction: instruction_index,
            })?;
            require_stack_values(state, prototype, instruction_index, operands)?;
            Ok(linear(operands, 1))
        }
        I::InvokeLocal {
            operand0: slot,
            operand1: arity,
            ..
        } => {
            require_live_local_slot(state, prototype, instruction_index, usize::from(slot), false)?;
            let arguments = usize::from(arity);
            require_stack_values(state, prototype, instruction_index, arguments)?;
            Ok(linear(arguments, 1))
        }
        I::InvokeConst { operand1: arity, .. } => {
            let arguments = usize::from(arity);
            require_stack_values(state, prototype, instruction_index, arguments)?;
            Ok(linear(arguments, 1))
        }
        I::InvokePack { .. } | I::SuperSendPack { .. } => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(1, 0))
        }
        I::InvokeSubscriptSetPack { .. } => {
            require_stack_values(state, prototype, instruction_index, 3)?;
            Ok(linear(2, 0))
        }
        I::InvokeResolvedAssociated { arity, .. } => {
            let arguments = usize::from(arity);
            require_stack_values(state, prototype, instruction_index, arguments)?;
            Ok(linear(arguments, 1))
        }
        I::InvokeAssociatedFamilyStatic { arity, .. }
        | I::InvokeConditional { arity, .. }
        | I::InvokeTraitSelected { arity, .. }
        | I::InvokeTraitRequirement { arity, .. }
        | I::InvokeExistentialRequirement { arity, .. } => {
            let operands = usize::from(arity).checked_add(1).ok_or(ExecutableValidationError::StackDepthOverflow {
                prototype,
                instruction: instruction_index,
            })?;
            require_stack_values(state, prototype, instruction_index, operands)?;
            Ok(linear(operands, 1))
        }
        I::InvokeCaseTraitRequirement { .. } => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 1))
        }
        I::InvokeAssociatedFamilyPack { .. } => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(1, 0))
        }
        I::GetUpvalue { .. } | I::GetUpvalueChecked { .. } => Ok(linear(0, 1)),
        I::SetUpvalue { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(0, 0))
        }
        I::CloseUpvalue { operand0 } => {
            require_live_local_slot(state, prototype, instruction_index, usize::from(operand0), false)?;
            Ok(linear(0, 0))
        }
        I::Jump { .. } | I::Loop { .. } => Ok(linear(0, 0)),
        I::Return {} => Ok(linear(1, 0)),
        I::ReturnNonLocal {} => {
            if !activation_roles.guarantees_home_frame_token() {
                return Err(ExecutableValidationError::InvalidNonLocalReturn {
                    prototype,
                    instruction: instruction_index,
                    owner: Box::new(owner.clone()),
                });
            }
            Ok(linear(1, 0))
        }
        I::JumpIfFalse { .. } | I::JumpIfNone { .. } => Ok(linear(1, 0)),
        I::GuardBool { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(0, 0))
        }
        I::GuardBlock { .. } => Ok(linear(0, 0)),
        I::NewInstance {} => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::Dup {} => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(0, 1))
        }
        I::WrapSome {} => Ok(linear(1, 1)),
        I::GuardSymbol {} => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(0, 0))
        }
        I::BilateralPreferReflected { .. } => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(0, 1))
        }
        I::ValidateOrdering { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::Same {} => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 1))
        }
        I::RaiseUnsupported { .. } => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 0))
        }
        // Never falls through: it declines to the owning probe, raises, or
        // terminates the VM. It consumes and produces no stack values.
        I::BottomIntrinsic { .. } => Ok(linear(0, 0)),
        I::RaiseNonIterableStarOperand {} => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 0))
        }
        I::ReserveScratchLocal { operand0 } => {
            require_live_local_slot(state, prototype, instruction_index, usize::from(operand0), true)?;
            Ok(linear(0, 1))
        }
        I::ReleaseScratchLocal { operand0 } => {
            require_live_local_slot(state, prototype, instruction_index, usize::from(operand0), false)?;
            Ok(linear(1, 0))
        }
        I::TryInvokeExact { arity, .. } => {
            let arguments = usize::from(arity).checked_add(1).ok_or(ExecutableValidationError::StackDepthOverflow {
                prototype,
                instruction: instruction_index,
            })?;
            require_stack_values(state, prototype, instruction_index, arguments)?;
            Ok(StackTransfer::Conditional {
                taken: StackDelta { pop: arguments, push: 0 },
                fallthrough: StackDelta { pop: arguments, push: 1 },
            })
        }
        I::TryRuntimeIntrinsic { operands, .. } => {
            let operands = usize::from(operands);
            require_stack_values(state, prototype, instruction_index, operands)?;
            Ok(StackTransfer::Conditional {
                taken: StackDelta { pop: 0, push: 0 },
                fallthrough: StackDelta { pop: operands, push: 1 },
            })
        }
        I::RuntimeIntrinsic { operands, .. } => {
            let operands = usize::from(operands);
            require_stack_values(state, prototype, instruction_index, operands)?;
            Ok(linear(operands, 1))
        }
        I::ArmBilateralCandidate { arity, .. } => {
            let operands = usize::from(arity).checked_add(1).ok_or(ExecutableValidationError::StackDepthOverflow {
                prototype,
                instruction: instruction_index,
            })?;
            require_stack_values(state, prototype, instruction_index, operands)?;
            // Fallthrough keeps the operands for the invocation; a decline
            // resumes at the target with them removed.
            Ok(StackTransfer::Conditional {
                taken: StackDelta { pop: operands, push: 0 },
                fallthrough: StackDelta { pop: 0, push: 0 },
            })
        }
        I::DisarmBilateralCandidate {} => Ok(linear(0, 0)),
        I::RouteArm { rank, arm_count, .. } => {
            if rank >= arm_count {
                return Err(ExecutableValidationError::StackDepthOverflow {
                    prototype,
                    instruction: instruction_index,
                });
            }
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(0, 0))
        }
        I::RouteArmSlot { count, .. } => {
            let operands = usize::from(count) + 1;
            require_stack_values(state, prototype, instruction_index, operands)?;
            Ok(linear(operands, 0))
        }
        I::JumpIfUnsupported { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(StackTransfer::Conditional {
                taken: StackDelta { pop: 1, push: 0 },
                fallthrough: StackDelta { pop: 0, push: 0 },
            })
        }
        I::BuildTuple { positional, labeled } => {
            let labeled_values = usize::from(labeled).checked_mul(2).ok_or(ExecutableValidationError::StackDepthOverflow {
                prototype,
                instruction: instruction_index,
            })?;
            let values = usize::from(positional)
                .checked_add(labeled_values)
                .ok_or(ExecutableValidationError::StackDepthOverflow {
                    prototype,
                    instruction: instruction_index,
                })?;
            Ok(linear(values, 1))
        }
        I::BuildRecord { fields } => {
            let values = usize::from(fields).checked_mul(2).ok_or(ExecutableValidationError::StackDepthOverflow {
                prototype,
                instruction: instruction_index,
            })?;
            Ok(linear(values, 1))
        }
        I::BuildPack { positional, labeled } => {
            let labeled_values = usize::from(labeled).checked_mul(2).ok_or(ExecutableValidationError::StackDepthOverflow {
                prototype,
                instruction: instruction_index,
            })?;
            let values = usize::from(positional)
                .checked_add(labeled_values)
                .ok_or(ExecutableValidationError::StackDepthOverflow {
                    prototype,
                    instruction: instruction_index,
                })?;
            Ok(linear(values, 1))
        }
        I::BuildStaticTuple { spec } => {
            let values = anonymous_product_stack_values(image, prototype, prototype_data, instruction_index, spec, AnonymousProductShape::Tuple)?;
            require_stack_values(state, prototype, instruction_index, values)?;
            Ok(linear(values, 1))
        }
        I::BuildStaticRecord { spec } => {
            let values = anonymous_product_stack_values(image, prototype, prototype_data, instruction_index, spec, AnonymousProductShape::Record)?;
            require_stack_values(state, prototype, instruction_index, values)?;
            Ok(linear(values, 1))
        }
        I::BuildStaticPack { spec } => {
            let values = anonymous_product_stack_values(image, prototype, prototype_data, instruction_index, spec, AnonymousProductShape::Pack)?;
            require_stack_values(state, prototype, instruction_index, values)?;
            Ok(linear(values, 1))
        }
        I::BuildRange {
            has_lower,
            has_upper,
            upper_inclusive,
        } => {
            if upper_inclusive && !has_upper {
                return Err(ExecutableValidationError::InvalidInstruction {
                    prototype,
                    instruction: instruction_index,
                    operand: "upper_inclusive",
                    detail: "BuildRange cannot set upper_inclusive without an upper bound".into(),
                });
            }
            Ok(linear(usize::from(has_lower) + usize::from(has_upper), 1))
        }
        I::BuildList { operand0: count } | I::BuildArray { operand0: count } | I::BuildFrozenArray { operand0: count } | I::BuildVector { operand0: count } => {
            Ok(linear(usize::from(count), 1))
        }
        I::BeginListLiteral {}
        | I::BeginSetLiteral {}
        | I::BeginMapLiteral {}
        | I::BeginArrayLiteral {}
        | I::BeginVectorLiteral {}
        | I::NewRecordLiteralBuilder {} => Ok(linear(0, 1)),
        I::ListLiteralAppend {} | I::ArrayLiteralAppend {} => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 1))
        }
        I::ListTryExpandTuplePositionals {} | I::ArrayTryExpandTuplePositionals {} => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 1))
        }
        I::FinishListLiteral {} => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(0, 0))
        }
        I::FinishSetLiteral {} | I::FinishMapLiteral {} => Ok(linear(0, 0)),
        I::SetLiteralAdd {} => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(1, 0))
        }
        I::MapLiteralInsertUnique {} => {
            require_stack_values(state, prototype, instruction_index, 3)?;
            Ok(linear(2, 0))
        }
        I::MapLiteralExpandLabels {} => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(1, 0))
        }
        I::RecordLiteralAppend {} => {
            require_stack_values(state, prototype, instruction_index, 3)?;
            Ok(linear(3, 0))
        }
        I::RecordLiteralExpandLabels {} => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 0))
        }
        I::FinishRecordLiteral {} | I::FinishArrayLiteral {} | I::FinishVectorLiteral { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::VectorExpandExactPositionals { .. } => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 1))
        }
        I::CopyVector {} => Ok(linear(1, 1)),
        I::TypeTestClasses { count, .. } => {
            let operands = usize::from(count) + 1;
            require_stack_values(state, prototype, instruction_index, operands)?;
            Ok(linear(operands, 1))
        }
        I::RuntimeTypeOp {
            operation: telos_compiler_artifact::executable::instruction::PortableRuntimeTypeOperationV1::Hash,
        } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::TypeTestAnyOf { .. }
        | I::TypeTestRuntime { .. }
        | I::RuntimeTestAdmits { .. }
        | I::RuntimeTestNarrow { .. }
        | I::RuntimeTypeUnion {}
        | I::RuntimeTypeIntersection {}
        | I::RuntimeTypeOp { .. } => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 1))
        }
        I::TypeTestSurface { .. } | I::TypeTestReified { .. } | I::RuntimeTestAsTest { .. } | I::RetainRuntimeType { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::Enum { .. } | I::Data { .. } | I::LoadVariantSingleton { .. } | I::LoadDataSingleton { .. } => Ok(linear(0, 1)),
        I::FinalizeEnum { .. } | I::FinalizeData { .. } => Ok(linear(0, 0)),
        I::VariantMethod { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 0))
        }
        I::ConstructVariant { arity, .. } | I::ConstructData { arity, .. } => {
            let arity = usize::from(arity);
            require_stack_values(state, prototype, instruction_index, arity)?;
            Ok(linear(arity, 1))
        }
        I::GetVariantPayload { .. } | I::GetDataComponent { .. } | I::GetDataProductSlot { .. } | I::GetTupleSlot { .. } | I::IsVariant { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::TryGetTupleLabel { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 2))
        }
        I::RestWindowCount { .. } | I::RestWindowPositionalCount { .. } | I::RestWindowLabeledCount { .. } => Ok(linear(0, 1)),
        I::RestWindowAt { .. } | I::RestWindowLookup { .. } | I::ReflectTupleCount {} => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::ReflectTupleLookup {} => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 1))
        }
        I::MatchIntRange { has_lower, has_upper, .. } => {
            let pops = 1 + usize::from(has_lower) + usize::from(has_upper);
            require_stack_values(state, prototype, instruction_index, pops)?;
            Ok(linear(pops, 1))
        }
        I::MatchCharRange { min_scalar, max_scalar } => {
            if min_scalar > max_scalar || max_scalar > 0x10_FFFF || char::from_u32(min_scalar).is_none() || char::from_u32(max_scalar).is_none() {
                return Err(ExecutableValidationError::MalformedInstruction {
                    prototype,
                    instruction: instruction_index,
                    detail: format!("MatchCharRange bounds ({min_scalar:#X}..={max_scalar:#X}) must be ordered valid Unicode scalar values"),
                });
            }
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::MatchSelectorPattern { .. }
        | I::MatchTupleShape { .. }
        | I::CheckTupleLabelAt { .. }
        | I::MatchRecordShape { .. }
        | I::GetSequenceElement { .. }
        | I::SliceSequenceRest { .. }
        | I::MatchMapShape { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::SliceTupleRest { mode, .. } => {
            if mode > 2 {
                return Err(ExecutableValidationError::MalformedInstruction {
                    prototype,
                    instruction: instruction_index,
                    detail: format!("SliceTupleRest mode {mode} must be 0, 1, or 2"),
                });
            }
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::TryGetRecordField {} | I::TryGetMapStaticKey {} => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 2))
        }
        I::SliceRecordRest { excluded_count } => {
            let pops = 1 + usize::from(excluded_count);
            require_stack_values(state, prototype, instruction_index, pops)?;
            Ok(linear(pops, 1))
        }
        I::MatchSequenceShape { owner_mask, .. } => {
            if !(1..=7).contains(&owner_mask) {
                return Err(ExecutableValidationError::MalformedInstruction {
                    prototype,
                    instruction: instruction_index,
                    detail: format!("MatchSequenceShape owner_mask {owner_mask} must be in 1..=7"),
                });
            }
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::MatchInvariantFailure {} => Ok(linear(0, 0)),
        I::NewArgumentPack {} | I::NewTuplePack {} => Ok(linear(0, 1)),
        I::InvokeIntrinsic { arity, .. } => {
            require_stack_values(state, prototype, instruction_index, usize::from(arity))?;
            Ok(linear(usize::from(arity), 1))
        }
        I::InvokeIntrinsicPack { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::PackPushPositional {} => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 0))
        }
        I::PackReserveStaticLabel { .. } => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 0))
        }
        I::PackReserveComputedLabel {} | I::PackFillReservedLabel {} => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 0))
        }
        I::PackExpandLabels {} | I::PackExpandComplete {} => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 0))
        }
        I::PackTryExpandTuplePositionals {} => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(2, 1))
        }
        I::FinishTuplePack {} | I::FinishPack {} => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(1, 1))
        }
        I::GuardFieldKey {} => {
            require_stack_values(state, prototype, instruction_index, 1)?;
            Ok(linear(0, 0))
        }
        I::RecordLiteralCheckKey {} => {
            require_stack_values(state, prototype, instruction_index, 2)?;
            Ok(linear(0, 0))
        }
    }
}

fn validate_prototype_stack(
    image: &ExecutableImageV1,
    prototype_index: usize,
    prototype: &PortablePrototypeV1,
    activation_roles: PrototypeActivationRoles,
) -> Result<(), ExecutableValidationError> {
    let entry_height = prototype_entry_slots(prototype_index, prototype)?;

    let code_len = prototype.code.len();
    if code_len == 0 {
        return Err(ExecutableValidationError::InvalidBranchTarget {
            prototype: prototype_index,
            instruction: 0,
            target: 0,
        });
    }
    let mut states = vec![None; code_len];
    let mut pending = vec![0usize];
    states[0] = Some(ReachableStackState {
        height: entry_height,
        floor: entry_height,
    });

    while let Some(instruction_index) = pending.pop() {
        let state = states[instruction_index].ok_or(ExecutableValidationError::InvalidInstruction {
            prototype: prototype_index,
            instruction: instruction_index,
            operand: "reachable control-flow state",
            detail: "reachable instruction has no incoming stack state".to_owned(),
        })?;
        let instruction = &prototype.code[instruction_index];
        let control_flow = instruction.control_flow_kind();
        let transfer = match instruction_stack_transfer(
            image,
            prototype_index,
            prototype,
            instruction_index,
            instruction,
            &prototype.owner,
            activation_roles,
            state,
        ) {
            Ok(transfer) => transfer,
            Err(error @ ExecutableValidationError::InvalidLocalSlot { .. }) => {
                let start = instruction_index.saturating_sub(6);
                let end = (instruction_index + 7).min(prototype.code.len());
                eprintln!(
                    "invalid-live-local prototype={prototype_index} owner={:?} name={:?} instruction={instruction_index} state={state:?} locals={:?} context={:#?}",
                    prototype.owner,
                    prototype.name,
                    prototype.local_names,
                    &prototype.code[start..end],
                );
                return Err(error);
            }
            Err(error) => return Err(error),
        };

        match control_flow {
            ControlFlowKindV1::Fallthrough => {
                let StackTransfer::Linear(delta) = transfer else {
                    return Err(invalid_stack_transfer_classification(prototype_index, instruction_index, control_flow));
                };
                let outgoing = apply_stack_delta(state, delta, prototype_index, instruction_index)?;
                let target = instruction_index
                    .checked_add(fallthrough_width(instruction))
                    .filter(|target| *target < code_len)
                    .ok_or(ExecutableValidationError::InvalidFallthrough {
                        prototype: prototype_index,
                        instruction: instruction_index,
                        target: instruction_index
                            .checked_add(fallthrough_width(instruction))
                            .and_then(|target| i64::try_from(target).ok())
                            .unwrap_or(i64::MAX),
                    })?;
                enqueue_stack_state(&mut pending, &mut states, prototype_index, instruction_index, target, outgoing, prototype)?;
            }
            ControlFlowKindV1::UnconditionalBranch => {
                let StackTransfer::Linear(delta) = transfer else {
                    return Err(invalid_stack_transfer_classification(prototype_index, instruction_index, control_flow));
                };
                let offset = relative_jump_offset(instruction).ok_or(ExecutableValidationError::InvalidBranchTarget {
                    prototype: prototype_index,
                    instruction: instruction_index,
                    target: i64::MAX,
                })?;
                let target = validate_branch_target(prototype_index, instruction_index, code_len, offset)?;
                let outgoing = apply_stack_delta(state, delta, prototype_index, instruction_index)?;
                enqueue_stack_state(&mut pending, &mut states, prototype_index, instruction_index, target, outgoing, prototype)?;
            }
            ControlFlowKindV1::ConditionalBranch => {
                let offset = relative_jump_offset(instruction).ok_or(ExecutableValidationError::InvalidBranchTarget {
                    prototype: prototype_index,
                    instruction: instruction_index,
                    target: i64::MAX,
                })?;
                let target = validate_branch_target(prototype_index, instruction_index, code_len, offset)?;
                let fallthrough =
                    instruction_index
                        .checked_add(1)
                        .filter(|target| *target < code_len)
                        .ok_or(ExecutableValidationError::InvalidFallthrough {
                            prototype: prototype_index,
                            instruction: instruction_index,
                            target: instruction_index
                                .checked_add(1)
                                .and_then(|target| i64::try_from(target).ok())
                                .unwrap_or(i64::MAX),
                        })?;
                let (taken_delta, fallthrough_delta) = match transfer {
                    StackTransfer::Linear(delta) => (delta, delta),
                    StackTransfer::Conditional { taken, fallthrough } => (taken, fallthrough),
                };
                let taken_state = apply_stack_delta(state, taken_delta, prototype_index, instruction_index)?;
                let fallthrough_state = apply_stack_delta(state, fallthrough_delta, prototype_index, instruction_index)?;
                enqueue_stack_state(&mut pending, &mut states, prototype_index, instruction_index, target, taken_state, prototype)?;
                enqueue_stack_state(
                    &mut pending,
                    &mut states,
                    prototype_index,
                    instruction_index,
                    fallthrough,
                    fallthrough_state,
                    prototype,
                )?;
            }
            ControlFlowKindV1::FunctionExit | ControlFlowKindV1::NonLocalExit | ControlFlowKindV1::ExceptionalTermination => {
                let StackTransfer::Linear(delta) = transfer else {
                    return Err(invalid_stack_transfer_classification(prototype_index, instruction_index, control_flow));
                };
                let _terminal_state = apply_stack_delta(state, delta, prototype_index, instruction_index)?;
            }
        }
    }

    Ok(())
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum AllocationIdentity {
    Instruction(InstructionSite),
    Constant(usize),
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum ReceiverOrigin {
    Method {
        method_constant: usize,
        allocation: AllocationIdentity,
    },
    VariantMethod {
        method_constant: usize,
        variant: StableVariantRef,
    },
    DetachedCallable {
        method_constant: usize,
        callable: telos_type_meta::identity::StableCallableRef,
    },
    Instance {
        allocation: AllocationIdentity,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ActivationAuthority {
    layout: FieldLayoutAuthority,
    origin: ReceiverOrigin,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum RuntimeValueProvenance {
    Method {
        constant: usize,
    },
    ClassObject {
        declaration: StableDeclarationRef,
        allocation: AllocationIdentity,
    },
    Receiver(ActivationAuthority),
    ClosureTemplate {
        constant: usize,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ProvenanceFact<T> {
    Unknown,
    Exact(T),
    Conflict,
}

impl<T> ProvenanceFact<T> {
    fn map<U>(self, f: impl FnOnce(T) -> U) -> ProvenanceFact<U> {
        match self {
            Self::Unknown => ProvenanceFact::Unknown,
            Self::Exact(value) => ProvenanceFact::Exact(f(value)),
            Self::Conflict => ProvenanceFact::Conflict,
        }
    }
}

fn join_provenance<T: Clone + Eq>(left: &ProvenanceFact<T>, right: &ProvenanceFact<T>) -> ProvenanceFact<T> {
    match (left, right) {
        (ProvenanceFact::Conflict, _) | (_, ProvenanceFact::Conflict) => ProvenanceFact::Conflict,
        (ProvenanceFact::Unknown, _) | (_, ProvenanceFact::Unknown) => ProvenanceFact::Unknown,
        (ProvenanceFact::Exact(left), ProvenanceFact::Exact(right)) if left == right => ProvenanceFact::Exact(left.clone()),
        (ProvenanceFact::Exact(_), ProvenanceFact::Exact(_)) => ProvenanceFact::Conflict,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ProvenanceState<F> {
    values: Vec<ProvenanceFact<F>>,
}

/// Receiver authority and the actual values of the closure's captured cells
/// are separate proofs. Lexical method ownership never authorizes an upvalue.
#[derive(Clone, Debug, Eq, PartialEq)]
struct PrototypeActivationProvenance {
    receiver: ProvenanceFact<ActivationAuthority>,
    conformance_caller: ProvenanceFact<Option<StableCallableRef>>,
    upvalues: Vec<ProvenanceFact<RuntimeValueProvenance>>,
}

fn activation_with_unknown_captures(prototype: &PortablePrototypeV1, receiver: ProvenanceFact<ActivationAuthority>) -> PrototypeActivationProvenance {
    PrototypeActivationProvenance {
        receiver,
        conformance_caller: ProvenanceFact::Unknown,
        upvalues: vec![ProvenanceFact::Unknown; prototype.upvalues.len()],
    }
}

/// Check writes reachable *after* closure creation by CFG, not textual
/// instruction position. A branch may jump backward to an earlier assignment
/// and exit without re-entering the closure creation instruction.
fn captured_local_has_reachable_write(image: &ExecutableImageV1, site: InstructionSite, slot: u32) -> bool {
    use PortableInstructionV1 as I;

    let Some(prototype) = image.prototypes.get(site.prototype) else {
        return true;
    };
    let mut pending = vec![site.instruction];
    let mut visited = BTreeSet::new();
    while let Some(index) = pending.pop() {
        if !visited.insert(index) {
            continue;
        }
        let Some(instruction) = prototype.code.get(index) else {
            return true;
        };
        match instruction {
            I::SetLocal { operand0 } if u32::from(*operand0) == slot => return true,
            // Releasing `slot` closes any open upvalue for `slot`, ending this
            // captured cell's lifetime before any later loop iteration can reuse it.
            I::ReleaseScratchLocal { operand0 } if u32::from(*operand0) == slot => continue,
            I::ReserveScratchLocal { operand0 } | I::ReleaseScratchLocal { operand0 } if u32::from(*operand0) < slot => return true,
            I::ReserveScratchLocal { operand0 } if u32::from(*operand0) == slot => return true,
            _ => {}
        }

        let fallthrough = || {
            index
                .checked_add(fallthrough_width(instruction))
                .filter(|target| *target < prototype.code.len())
        };
        let branch = || {
            relative_jump_offset(instruction)
                .and_then(|offset| branch_target(index, offset))
                .filter(|target| *target < prototype.code.len())
        };

        match instruction.control_flow_kind() {
            ControlFlowKindV1::Fallthrough => {
                let Some(next) = fallthrough() else { return true };
                pending.push(next);
            }
            ControlFlowKindV1::UnconditionalBranch => {
                let Some(next) = branch() else { return true };
                pending.push(next);
            }
            ControlFlowKindV1::ConditionalBranch => {
                let (Some(next), Some(target)) = (index.checked_add(1).filter(|target| *target < prototype.code.len()), branch()) else {
                    return true;
                };
                pending.push(next);
                pending.push(target);
            }
            ControlFlowKindV1::FunctionExit | ControlFlowKindV1::NonLocalExit | ControlFlowKindV1::ExceptionalTermination => {}
        }
    }
    false
}

/// Optional image-local adjacency. Scratch is bounded and fallible; on large
/// inputs or allocation failure use the exact original prototype scan. The
/// index contains all lexical children, including unexecuted siblings, so it
/// cannot omit a possible alias merely because its creation is unreachable.
struct NestedPrototypeIndex(Option<Vec<(usize, usize)>>);

impl NestedPrototypeIndex {
    fn new(image: &ExecutableImageV1) -> Self {
        let nested = image.prototypes.iter().filter(|p| matches!(p.owner, PrototypeOwnerV1::Nested { .. })).count();
        // Keep additional validation scratch below 2 MiB.
        if nested > 2 * 1024 * 1024 / std::mem::size_of::<(usize, usize)>() {
            return Self(None);
        }
        let mut children = Vec::new();
        if children.try_reserve_exact(nested).is_err() {
            return Self(None);
        }
        for (child, prototype) in image.prototypes.iter().enumerate() {
            if let PrototypeOwnerV1::Nested { parent, .. } = prototype.owner {
                children.push((parent.0 as usize, child));
            }
        }
        children.sort_unstable();
        Self(Some(children))
    }

    fn for_each_child(&self, image: &ExecutableImageV1, parent: usize, mut visit: impl FnMut(usize, &PortablePrototypeV1)) {
        if let Some(children) = &self.0 {
            let start = children.partition_point(|&(owner, _)| owner < parent);
            let end = children.partition_point(|&(owner, _)| owner <= parent);
            for &(_, child) in &children[start..end] {
                visit(child, &image.prototypes[child]);
            }
        } else {
            for (child, prototype) in image.prototypes.iter().enumerate() {
                if matches!(prototype.owner, PrototypeOwnerV1::Nested { parent: owner, .. } if owner.0 as usize == parent) {
                    visit(child, prototype);
                }
            }
        }
    }
}

/// A captured local is an aliased VM cell, not an immutable value snapshot.
/// Only propagate the value at a closure instruction if neither its creating
/// frame nor any nested closure capable of sharing the cell can overwrite it.
/// Conservative false positives become Unknown and fail closed at field uses.
fn captured_cell_may_change(
    image: &ExecutableImageV1,
    children: &NestedPrototypeIndex,
    parent: usize,
    creation_instruction: usize,
    capture: UpvalueCaptureV1,
) -> bool {
    use PortableInstructionV1 as I;

    if image.prototypes.get(parent).is_none() {
        return true;
    }
    let mut aliases = Vec::new();
    match capture {
        UpvalueCaptureV1::Local(slot) => {
            // Looping over a closure site is not itself evidence that a captured
            // cell changes. The provenance dataflow already joins every incoming
            // iteration at the creation site, while this CFG walk proves whether
            // the aliased local can actually be overwritten after any creation.
            // Reject the mutation, not the cycle.
            if captured_local_has_reachable_write(
                image,
                InstructionSite {
                    prototype: parent,
                    instruction: creation_instruction,
                },
                slot,
            ) {
                return true;
            }
            children.for_each_child(image, parent, |child_index, child| {
                for (slot_index, descriptor) in child.upvalues.iter().enumerate() {
                    if *descriptor == UpvalueCaptureV1::Local(slot) {
                        aliases.push((child_index, slot_index));
                    }
                }
            });
        }
        UpvalueCaptureV1::Upvalue(slot) => {
            aliases.push((parent, slot as usize));
        }
    }

    let mut visited = BTreeSet::new();
    while let Some((owner_index, slot)) = aliases.pop() {
        if !visited.insert((owner_index, slot)) {
            continue;
        }
        let Some(owner) = image.prototypes.get(owner_index) else {
            return true;
        };
        if owner
            .code
            .iter()
            .any(|opcode| matches!(opcode, I::SetUpvalue { operand0 } if usize::from(*operand0) == slot))
        {
            return true;
        }
        children.for_each_child(image, owner_index, |child_index, child| {
            for (child_slot, descriptor) in child.upvalues.iter().enumerate() {
                if *descriptor == UpvalueCaptureV1::Upvalue(slot as u32) {
                    aliases.push((child_index, child_slot));
                }
            }
        });
    }
    false
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum InstallationTarget {
    Class { allocation: AllocationIdentity, layout: StableClassRefV1 },
    Variant(StableVariantRef),
    DetachedCallable { callable: telos_type_meta::identity::StableCallableRef },
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct InstallationRoute {
    method_constant: usize,
    selector: String,
    target: InstallationTarget,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum InstallationSource {
    Bytecode(InstructionSite),
    DetachedMethod { row: usize },
}

#[derive(Clone, Debug)]
struct RecordedInstallation {
    route: InstallationRoute,
    first_source: InstallationSource,
    body_prototype: Option<usize>,
}

#[derive(Default)]
struct PrototypeProvenanceEffects {
    activations: Vec<(usize, PrototypeActivationProvenance)>,
    installations: Vec<(InstallationRoute, Option<usize>, InstructionSite, ProvenanceFact<ActivationAuthority>)>,
    class_allocations: Vec<(StableDeclarationRef, InstructionSite)>,
}

#[cfg(test)]
fn validate_executable_provenance(image: &ExecutableImageV1, context: &ExecutableValidationContext<'_>) -> Result<(), ExecutableValidationError> {
    collect_executable_provenance(image, context, true).map(|_| ())
}

fn collect_executable_provenance(
    image: &ExecutableImageV1,
    context: &ExecutableValidationContext<'_>,
    full_validation: bool,
) -> Result<Vec<Option<PrototypeActivationProvenance>>, ExecutableValidationError> {
    #[cfg(feature = "perf-observability")]
    let perf = telos_observability::PerfContext::current_thread();
    #[cfg(feature = "perf-observability")]
    let mut active = None::<(telos_observability::PerfContextInstallGuard, telos_observability::PerfSpanGuard)>;
    macro_rules! stage {
        ($phase:ident) => {
            #[cfg(feature = "perf-observability")]
            if perf.collects_details() {
                if let Some((context, span)) = active.take() {
                    drop(context);
                    span.finish(telos_observability::PerfOutcome::Success);
                }
                let span = perf.span(telos_observability::PerfPhase::$phase);
                let context = span.child_context().install_current_thread();
                active = Some((context, span));
            }
        };
    }
    stage!(ExecutableProvenanceSetup);
    let roles = classify_prototype_activation_roles(image)?;
    let children = NestedPrototypeIndex::new(image);
    let mut activations = vec![None::<PrototypeActivationProvenance>; image.prototypes.len()];
    let mut pending = std::collections::VecDeque::new();
    for (index, prototype) in image.prototypes.iter().enumerate() {
        if matches!(prototype.owner, PrototypeOwnerV1::ModuleInitializer { .. }) {
            let mut activation = activation_with_unknown_captures(prototype, ProvenanceFact::Unknown);
            activation.conformance_caller = ProvenanceFact::Exact(None);
            activations[index] = Some(activation);
            pending.push_back(index);
        }
    }

    let mut installs_by_method = BTreeMap::<usize, RecordedInstallation>::new();
    let mut installs_by_body = BTreeMap::<usize, RecordedInstallation>::new();
    let mut class_allocations = BTreeMap::<StableDeclarationRef, BTreeSet<InstructionSite>>::new();

    // Callable ownership is not field authority by itself. A detached row
    // supplies the exact callable <-> method constant <-> body relation; only
    // that validated relation seeds this separate activation route.
    for (row, detached) in image.detached_methods.iter().enumerate() {
        let method_constant = detached.method_constant.0 as usize;
        let Some(ConstantRecipeV1::Method { recipe }) = image.constants.get(method_constant) else {
            continue; // validate_detached_methods has already rejected this.
        };
        let (body, _) = method_body_prototype(image, method_constant, &recipe.body)?;
        let layout = match &detached.callable.owner {
            StableCallableOwnerRef::Declaration(declaration) => {
                let class = StableClassRefV1 {
                    declaration: declaration.clone(),
                    side: detached.callable.side,
                };
                (context.has_semantic_class(&class) && image.classes.iter().any(|entry| entry.class == class)).then_some(FieldLayoutAuthority::Class(class))
            }
            StableCallableOwnerRef::Variant(variant) => context.has_semantic_variant(variant).then_some(FieldLayoutAuthority::Variant(variant.clone())),
            StableCallableOwnerRef::Conformance(_) => None,
        };
        let authority = layout.map_or(ProvenanceFact::Unknown, |layout| {
            ProvenanceFact::Exact(ActivationAuthority {
                layout,
                origin: ReceiverOrigin::DetachedCallable {
                    method_constant,
                    callable: detached.callable.clone(),
                },
            })
        });
        let route = InstallationRoute {
            method_constant,
            selector: recipe.signature.selector.clone(),
            target: InstallationTarget::DetachedCallable {
                callable: detached.callable.clone(),
            },
        };
        let record = RecordedInstallation {
            route: route.clone(),
            first_source: InstallationSource::DetachedMethod { row },
            body_prototype: body,
        };
        if let Some(previous) = installs_by_method.get(&method_constant)
            && previous.route != route
        {
            return Err(ExecutableValidationError::ConflictingMethodInstallation {
                body_prototype: body.or(previous.body_prototype),
                first_source: previous.first_source,
                second_source: InstallationSource::DetachedMethod { row },
            });
        }
        installs_by_method.entry(method_constant).or_insert_with(|| record.clone());
        if let Some(body) = body {
            if let Some(previous) = installs_by_body.get(&body)
                && previous.route != route
            {
                return Err(ExecutableValidationError::ConflictingMethodInstallation {
                    body_prototype: Some(body),
                    first_source: previous.first_source,
                    second_source: InstallationSource::DetachedMethod { row },
                });
            }
            installs_by_body.entry(body).or_insert(record);
            let mut activation = activation_with_unknown_captures(&image.prototypes[body], authority);
            activation.conformance_caller = ProvenanceFact::Exact(Some(installation_callable(&route)));
            merge_activation(&mut activations, &mut pending, body, activation)?;
        }
    }

    stage!(ExecutableProvenanceDataflow);
    while let Some(prototype_index) = pending.pop_front() {
        let Some(prototype) = image.prototypes.get(prototype_index) else {
            continue;
        };
        let activation = activations[prototype_index]
            .clone()
            .unwrap_or_else(|| activation_with_unknown_captures(prototype, ProvenanceFact::Unknown));
        let effects = analyze_prototype_provenance(
            image,
            context,
            &children,
            prototype_index,
            prototype,
            &activation,
            roles[prototype_index],
            full_validation,
        )?;

        for (declaration, site) in effects.class_allocations {
            class_allocations.entry(declaration).or_default().insert(site);
        }
        for (route, body, site, authority) in effects.installations {
            let record = RecordedInstallation {
                route: route.clone(),
                first_source: InstallationSource::Bytecode(site),
                body_prototype: body,
            };
            if let Some(previous) = installs_by_method.get(&route.method_constant)
                && previous.route != route
            {
                return Err(ExecutableValidationError::ConflictingMethodInstallation {
                    body_prototype: body.or(previous.body_prototype),
                    first_source: previous.first_source,
                    second_source: InstallationSource::Bytecode(site),
                });
            }
            installs_by_method.entry(route.method_constant).or_insert_with(|| record.clone());

            if let Some(body_prototype) = body {
                if let Some(previous) = installs_by_body.get(&body_prototype)
                    && previous.route != route
                {
                    return Err(ExecutableValidationError::ConflictingMethodInstallation {
                        body_prototype: Some(body_prototype),
                        first_source: previous.first_source,
                        second_source: InstallationSource::Bytecode(site),
                    });
                }
                installs_by_body.entry(body_prototype).or_insert(record);
                let mut activation = activation_with_unknown_captures(&image.prototypes[body_prototype], authority);
                activation.conformance_caller = ProvenanceFact::Exact(Some(installation_callable(&route)));
                merge_activation(&mut activations, &mut pending, body_prototype, activation)?;
            }
        }
        for (child, incoming) in effects.activations {
            merge_activation(&mut activations, &mut pending, child, incoming)?;
        }
    }

    stage!(ExecutableProvenanceForwardedAuthority);
    if full_validation {
        validate_forwarded_conformance_authority(image, context, &activations, &installs_by_body)?;
    }

    stage!(ExecutableProvenanceInstallationCheck);
    // Only the installed builtin may carry the factory marker on readmission.
    // An ordinary lexical block can share its caller but is never that method.
    for (index, prototype) in image.prototypes.iter().enumerate() {
        let marked = matches!(&prototype.owner, PrototypeOwnerV1::Callable { callable } if crate::vm::retained_bilateral::is_order_factory(callable));
        let installed = installs_by_body.get(&index).is_some_and(|record| {
            record.route.selector == "capture()" && crate::vm::retained_bilateral::is_order_factory(&installation_callable(&record.route))
        });
        if marked != installed {
            return Err(ExecutableValidationError::InvalidPrototypeLayout {
                prototype: index,
                detail: "retained comparison factory disagrees with method installation".into(),
            });
        }
    }
    for installation in installs_by_method.values() {
        if let InstallationTarget::Class {
            allocation: AllocationIdentity::Instruction(site),
            layout,
        } = &installation.route.target
        {
            let sites = class_allocations.get(&layout.declaration);
            if sites.is_none_or(|sites| sites.len() != 1 || !sites.contains(site)) || instruction_site_is_cyclic(image, *site)? {
                return Err(ExecutableValidationError::UnknownMethodInstallationReceiver {
                    installer_prototype: match installation.first_source {
                        InstallationSource::Bytecode(site) => site.prototype,
                        InstallationSource::DetachedMethod { row } => row,
                    },
                    instruction: match installation.first_source {
                        InstallationSource::Bytecode(site) => site.instruction,
                        InstallationSource::DetachedMethod { .. } => 0,
                    },
                    body_prototype: installation.body_prototype,
                    detail: format!(
                        "class {:?} allocation {:?} is not unique/non-cyclic; observed allocations {:?}, cyclic={}",
                        layout.declaration,
                        site,
                        sites,
                        instruction_site_is_cyclic(image, *site)?,
                    ),
                });
            }
        }
    }

    #[cfg(feature = "perf-observability")]
    if let Some((context, span)) = active.take() {
        drop(context);
        span.finish(telos_observability::PerfOutcome::Success);
    }
    Ok(activations)
}

fn installation_callable(route: &InstallationRoute) -> StableCallableRef {
    let (owner, side) = match &route.target {
        InstallationTarget::DetachedCallable { callable } => return callable.clone(),
        InstallationTarget::Class { layout, .. } => (StableCallableOwnerRef::Declaration(layout.declaration.clone()), layout.side),
        InstallationTarget::Variant(variant) => (StableCallableOwnerRef::Variant(variant.clone()), StableDispatchSide::Instance),
    };
    StableCallableRef {
        owner,
        side,
        selector: route.selector.clone().into_boxed_str(),
    }
}

fn conformance_slot_has_forwarding(slot: &PortableConformanceSlotV1) -> bool {
    match slot {
        PortableConformanceSlotV1::Packed { .. } => false,
        PortableConformanceSlotV1::Forwarded { .. } => true,
        PortableConformanceSlotV1::Selection { nested, .. } | PortableConformanceSlotV1::DerivedConditional { nested, .. } => {
            nested.iter().any(|entry| conformance_slot_has_forwarding(&entry.recipe))
        }
    }
}

/// Exact match cardinality, not merely a set of stable IDs. The original
/// signature iterator includes parent and frozen entries; even two identical
/// native IDs from distinct entries must retain the old ambiguity rejection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CallerSignatureMatch<'a> {
    Missing,
    Unique(&'a telos_semantic::identity::CallableId),
    Ambiguous,
}

impl<'a> CallerSignatureMatch<'a> {
    fn observe(&mut self, id: &'a telos_semantic::identity::CallableId) {
        *self = match self {
            Self::Missing => Self::Unique(id),
            Self::Unique(_) | Self::Ambiguous => Self::Ambiguous,
        };
    }

    fn unique(self) -> Option<&'a telos_semantic::identity::CallableId> {
        match self {
            Self::Unique(id) => Some(id),
            _ => None,
        }
    }
}

/// Index only callers requested by exact activations, borrowing both stable
/// keys and native IDs. Build once on first forwarding lookup from the same
/// signature iterator and ambient identity scope as the reference scan.
/// No reverse conversion (which could lose source-local typed-arm ordinals).
struct ForwardingCallerIndex<'a> {
    entries: Option<Vec<(&'a StableCallableRef, CallerSignatureMatch<'a>)>>,
}

impl<'a> ForwardingCallerIndex<'a> {
    fn new(
        callers: impl Iterator<Item = &'a StableCallableRef>,
        ids: impl Iterator<Item = &'a telos_semantic::identity::CallableId>,
        max_callers: usize,
    ) -> Self {
        let mut entries = Vec::new();
        // Bound optional scratch independently of hostile image size; fall
        // back to the reference scan if the index cannot be allocated.
        if max_callers > 2 * 1024 * 1024 / std::mem::size_of::<(&StableCallableRef, CallerSignatureMatch<'_>)>()
            || entries.try_reserve_exact(max_callers).is_err()
        {
            return Self { entries: None };
        }
        for caller in callers {
            if entries.len() == max_callers {
                return Self { entries: None };
            }
            entries.push((caller, CallerSignatureMatch::Missing));
        }
        entries.sort_unstable_by_key(|(left, _)| *left);
        entries.dedup_by(|(left, _), (right, _)| *left == *right);
        for id in ids {
            let stable = to_stable_callable(id);
            if let Ok(index) = entries.binary_search_by(|(caller, _)| (*caller).cmp(&stable)) {
                entries[index].1.observe(id);
            }
        }
        Self { entries: Some(entries) }
    }

    fn resolve(
        &self,
        callable: &StableCallableRef,
        ids: impl Iterator<Item = &'a telos_semantic::identity::CallableId>,
    ) -> Option<&'a telos_semantic::identity::CallableId> {
        if let Some(entries) = &self.entries {
            return entries
                .binary_search_by(|(candidate, _)| (*candidate).cmp(callable))
                .ok()
                .and_then(|index| entries[index].1.unique());
        }
        let mut matches = ids.filter(|id| to_stable_callable(id) == *callable);
        let first = matches.next()?;
        matches.next().is_none().then_some(first)
    }
}

// A suffix slot may only be forwarded at the exact destination chosen by
// the checked specialization. Nested and direct recipes keep the direct limit.
fn validate_header_forwarding(
    image: &ExecutableImageV1,
    installation: Option<&RecordedInstallation>,
    snapshot: &telos_semantic::SemanticSnapshot,
    caller: &telos_semantic::identity::CallableId,
    prototype: &PortablePrototypeV1,
    pool: &PortableSemanticPoolV1,
    row: usize,
    environment: &telos_compiler_artifact::executable::semantic::PortableCallEnvironmentV1,
    direct: usize,
    store: &mut telos_semantic::types::store::TypeStore,
) -> Result<(), String> {
    use telos_semantic::generic_evidence::HeaderWitnessEntrySource;
    let caller_evidence = crate::modules::compile::callable_generic_evidence(snapshot, caller).map_err(|e| e.to_string())?;
    // The factory-to-initializer call is synthesized. Its authority is the
    // semantic constructor pair, with no user call expression to look up.
    let paired = snapshot.constructor_initializations.get(caller).filter(|pair| {
        installation.is_some_and(|record| installation_callable(&record.route) == to_stable_callable(caller))
            && to_stable_callable(&pair.initializer) == environment.callable
    });
    let mut checked = false;
    let resolved = prototype
        .resolved_call_environments
        .iter()
        .filter(|site| site.environment as usize == row)
        .map(|site| site.instruction as usize);
    let embedded = prototype.code.iter().enumerate().filter_map(|(ip, op)| {
        let environment = match op {
            PortableInstructionV1::InvokeSpecialized { operand2, .. } => usize::from(*operand2),
            PortableInstructionV1::InvokeConditional { call_environment_recipe, .. } => usize::from(*call_environment_recipe),
            // A selected trait call carries its environment on the invocation,
            // not in an instruction operand. Follow the actual instruction.
            PortableInstructionV1::InvokeTraitSelected { selection, .. } => pool.trait_invocations.get(usize::from(*selection))?.call_environment?.0 as usize,
            _ => return None,
        };
        (environment == row).then_some(ip)
    });
    for ip in resolved.chain(embedded) {
        if let Some(pair) = paired {
            if !matches!(prototype.code.get(ip), Some(PortableInstructionV1::InvokeSpecialized { operand1, operand2, .. })
                if usize::from(*operand2) == row && local_symbol(prototype, image, *operand1) == Some(environment.callable.selector.as_ref()))
            {
                return Err("initializer forwarding requires a specialized call to the paired selector".into());
            }
            let count = crate::modules::compile::constructor_forwarding_len(snapshot, store, caller, &pair.initializer).map_err(|e| e.to_string())?;
            if environment.conformance_slots.len() != count
                || environment
                    .conformance_slots
                    .iter()
                    .enumerate()
                    .any(|(index, recipe)| !matches!(recipe, PortableConformanceSlotV1::Forwarded { slot } if usize::from(*slot) == index))
            {
                return Err("initializer requires the complete factory witness layout in order".into());
            }
            checked = true;
            continue;
        }
        if let Some(PortableInstructionV1::InvokeTraitSelected { selection, .. }) = prototype.code.get(ip) {
            let invocation = pool
                .trait_invocations
                .get(usize::from(*selection))
                .ok_or("missing forwarded trait invocation")?;
            if !matches!(&invocation.selection, PortableTraitSelectionTargetV1::Callable { callable } if callable == &environment.callable) {
                return Err("forwarded trait environment disagrees with selected callable".into());
            }
        }
        let analysis = snapshot
            .callable_analyses
            .get(caller)
            .ok_or_else(|| format!("missing forwarding caller analysis for {caller:?} to {:?}", environment.callable))?;
        let span = prototype.spans.get(ip).ok_or("missing forwarding site span")?;
        let mut calls = analysis
            .expressions
            .values()
            .filter(|expr| expr.range.start as u64 == span.start && expr.range.end as u64 == span.end)
            .filter_map(|expr| Some((expr, expr.call_specialization.as_ref()?)))
            .filter(|(_, call)| to_stable_callable(&call.callable) == environment.callable);
        let (expression, call) = calls
            .next()
            .ok_or_else(|| format!("no checked header call from {caller:?} to {:?}", environment.callable))?;
        if calls.next().is_some() {
            return Err("ambiguous checked header call".into());
        }
        let callee = crate::modules::compile::callable_generic_evidence(snapshot, &call.callable).map_err(|e| e.to_string())?;
        let (_, plan) = crate::modules::compile::checked_call_header_plan(
            snapshot,
            store,
            caller,
            &caller_evidence,
            &call.callable,
            &callee,
            expression,
            Some(call),
            expression.conditional_capability.as_ref(),
            Default::default(),
        )
        .map_err(|e| format!("cannot authenticate forwarded header: {e}"))?;
        let prefix = plan.layout().direct_len();
        if environment.conformance_slots.len() != prefix + plan.entries().len() {
            return Err("incomplete header witness environment".into());
        }
        for (index, recipe) in environment.conformance_slots.iter().enumerate() {
            let entry = index.checked_sub(prefix).and_then(|i| plan.entries().get(i));
            match (entry.map(|entry| &entry.source), recipe) {
                (Some(HeaderWitnessEntrySource::Forwarded { caller_slot, .. }), PortableConformanceSlotV1::Forwarded { slot }) if caller_slot == slot => {}
                (Some(HeaderWitnessEntrySource::Forwarded { .. }), _) => return Err("wrong forwarded header slot".into()),
                (_, PortableConformanceSlotV1::Forwarded { slot }) if usize::from(*slot) >= direct || entry.is_some() => {
                    return Err("header slot lacks a matching coordinate".into());
                }
                _ => {}
            }
        }
        checked = true;
    }
    if !checked {
        return Err(format!("header forwarding has no consuming call to {:?}", environment.callable));
    }
    Ok(())
}

fn validate_forwarded_conformance_authority(
    image: &ExecutableImageV1,
    context: &ExecutableValidationContext<'_>,
    activations: &[Option<PrototypeActivationProvenance>],
    installs_by_body: &BTreeMap<usize, RecordedInstallation>,
) -> Result<(), ExecutableValidationError> {
    let mut checked = BTreeSet::new();
    let mut limits = BTreeMap::<StableCallableRef, usize>::new();
    let mut caller_index = None;
    let mut header_store = None;
    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        let pool_index = prototype.semantics.0 as usize;
        let Some(pool) = image.semantic_pools.get(pool_index) else { continue };
        for (row, environment) in pool.call_environments.iter().enumerate() {
            if !environment.conformance_slots.iter().any(conformance_slot_has_forwarding) {
                continue;
            }
            let invalid = |detail: String| ExecutableValidationError::InvalidSemanticProduct {
                pool: pool_index,
                family: "forwarded conformance slot",
                row,
                detail,
            };
            let caller = activations
                .get(prototype_index)
                .and_then(Option::as_ref)
                .map(|activation| &activation.conformance_caller);
            let limit = match caller {
                Some(ProvenanceFact::Exact(None)) => 0,
                Some(ProvenanceFact::Exact(Some(callable))) => {
                    require_semantic_callable(context, pool_index, "forwarding caller", row, callable)?;
                    if let Some(limit) = limits.get(callable) {
                        *limit
                    } else {
                        let snapshot = context.snapshot.ok_or_else(|| invalid("caller has no imported semantic authority".into()))?;
                        let index = caller_index.get_or_insert_with(|| {
                            ForwardingCallerIndex::new(
                                activations.iter().filter_map(|activation| match &activation.as_ref()?.conformance_caller {
                                    ProvenanceFact::Exact(Some(callable)) => Some(callable),
                                    _ => None,
                                }),
                                snapshot.callable_signatures.iter().map(|(id, _)| id),
                                activations.len(),
                            )
                        });
                        let Some(id) = index.resolve(callable, snapshot.callable_signatures.iter().map(|(id, _)| id)) else {
                            return Err(invalid(format!("caller {callable:?} has no unique canonical signature")));
                        };
                        let evidence = crate::modules::compile::callable_generic_evidence(snapshot, id)
                            .map_err(|error| invalid(format!("caller evidence layout failed: {error}")))?;
                        let limit = evidence.len();
                        limits.insert(callable.clone(), limit);
                        limit
                    }
                }
                _ => return Err(invalid(format!("prototype {prototype_index} has no exact caller conformance authority"))),
            };
            let uses_header = |recipe: &PortableConformanceSlotV1| {
                matches!(recipe,
                PortableConformanceSlotV1::Forwarded { slot } if usize::from(*slot) >= limit)
            };
            if environment.conformance_slots.iter().any(uses_header) {
                let Some(ProvenanceFact::Exact(Some(owner))) = caller else {
                    return Err(invalid("header forwarding requires a lexical caller".into()));
                };
                let snapshot = context.snapshot.ok_or_else(|| invalid("missing caller snapshot".into()))?;
                let id = caller_index
                    .as_ref()
                    .and_then(|index| index.resolve(owner, snapshot.callable_signatures.iter().map(|(id, _)| id)))
                    .ok_or_else(|| invalid("missing forwarding caller".into()))?;
                validate_header_forwarding(
                    image,
                    installs_by_body.get(&prototype_index),
                    snapshot,
                    id,
                    prototype,
                    pool,
                    row,
                    environment,
                    limit,
                    header_store.get_or_insert_with(|| (*snapshot.store).clone()),
                )
                .map_err(invalid)?;
            }
            for recipe in environment.conformance_slots.iter().filter(|recipe| !uses_header(recipe)) {
                validate_conformance_slot(pool_index, row, pool, context, recipe, Some(limit))?;
            }
            checked.insert((pool_index, row));
        }
    }
    for (pool_index, pool) in image.semantic_pools.iter().enumerate() {
        for (row, environment) in pool.call_environments.iter().enumerate() {
            if environment.conformance_slots.iter().any(conformance_slot_has_forwarding) && !checked.contains(&(pool_index, row)) {
                return Err(ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family: "forwarded conformance slot",
                    row,
                    detail: "forwarding recipe has no proven consuming activation".into(),
                });
            }
        }
    }
    Ok(())
}

fn merge_activation(
    activations: &mut [Option<PrototypeActivationProvenance>],
    pending: &mut std::collections::VecDeque<usize>,
    child: usize,
    incoming: PrototypeActivationProvenance,
) -> Result<(), ExecutableValidationError> {
    let Some(current) = activations.get_mut(child) else {
        return Err(ExecutableValidationError::InvalidExecutableReference {
            table: "closure activations",
            index: child,
            detail: "activation targets an absent prototype".to_owned(),
        });
    };
    match current {
        None => {
            *current = Some(incoming);
            pending.push_back(child);
        }
        Some(existing) => {
            if existing.upvalues.len() != incoming.upvalues.len() {
                return Err(ExecutableValidationError::InvalidClosureCapture {
                    child,
                    parent: child,
                    detail: "activation routes disagree on captured-cell count".to_owned(),
                });
            }
            let merged = PrototypeActivationProvenance {
                receiver: join_provenance(&existing.receiver, &incoming.receiver),
                conformance_caller: join_provenance(&existing.conformance_caller, &incoming.conformance_caller),
                upvalues: existing
                    .upvalues
                    .iter()
                    .zip(&incoming.upvalues)
                    .map(|(left, right)| join_provenance(left, right))
                    .collect(),
            };
            if &merged != existing {
                *existing = merged;
                pending.push_back(child);
            }
        }
    }
    Ok(())
}

fn analyze_prototype_provenance(
    image: &ExecutableImageV1,
    context: &ExecutableValidationContext<'_>,
    children: &NestedPrototypeIndex,
    prototype_index: usize,
    prototype: &PortablePrototypeV1,
    activation: &PrototypeActivationProvenance,
    activation_roles: PrototypeActivationRoles,
    full_validation: bool,
) -> Result<PrototypeProvenanceEffects, ExecutableValidationError> {
    use PortableInstructionV1 as I;

    let entry_height = prototype_entry_slots(prototype_index, prototype)?;
    if prototype.code.is_empty() {
        return Ok(PrototypeProvenanceEffects::default());
    }
    let mut entry_values = vec![ProvenanceFact::Unknown; entry_height];
    if let Some(local_self) = entry_values.first_mut() {
        *local_self = activation.receiver.clone().map(RuntimeValueProvenance::Receiver);
    }
    let mut effects = PrototypeProvenanceEffects::default();
    run_provenance(image, prototype_index, prototype, activation_roles, entry_values, |instruction_index, state| {
        let instruction = &prototype.code[instruction_index];
        let height = state.values.len();
        let site = InstructionSite {
            prototype: prototype_index,
            instruction: instruction_index,
        };
        let mut special_push = None::<ProvenanceFact<RuntimeValueProvenance>>;

        match *instruction {
            I::Constant { operand0 } => {
                let constant = local_constant_index(prototype, operand0);
                special_push = Some(constant.map_or(ProvenanceFact::Unknown, |constant| constant_value_provenance(image, context, constant)));
            }
            I::Closure { operand0 } => {
                if let Some(constant) = local_constant_index(prototype, operand0) {
                    special_push = Some(ProvenanceFact::Exact(RuntimeValueProvenance::ClosureTemplate { constant }));
                    if let Some(ConstantRecipeV1::ClosureTemplate {
                        prototype: child,
                        lexical_class,
                        super_anchor,
                        ..
                    }) = image.constants.get(constant)
                    {
                        let child = child.0 as usize;
                        let child_prototype = image
                            .prototypes
                            .get(child)
                            .ok_or_else(|| ExecutableValidationError::InvalidExecutableReference {
                                table: "closure creation",
                                index: constant,
                                detail: format!("closure template refers to missing prototype {child}"),
                            })?;
                        // The VM resolves Local and Upvalue against the *executing*
                        // parent frame. A forged template aimed at another parent's
                        // nested prototype must not inherit this frame's values.
                        if !matches!(child_prototype.owner, PrototypeOwnerV1::Nested { parent, .. } if parent.0 as usize == prototype_index) {
                            return Err(ExecutableValidationError::InvalidClosureCapture {
                                child,
                                parent: prototype_index,
                                detail: "closure template is not nested under its creating frame".to_owned(),
                            });
                        }
                        let child_authority =
                            explicit_template_authority(image, context, constant, lexical_class.as_ref(), super_anchor.as_ref(), &activation.receiver);
                        let captures = child_prototype
                            .upvalues
                            .iter()
                            .map(|descriptor| {
                                if captured_cell_may_change(image, children, prototype_index, instruction_index, *descriptor) {
                                    return ProvenanceFact::Unknown;
                                }
                                match descriptor {
                                    UpvalueCaptureV1::Local(slot) => state.values.get(*slot as usize).cloned().unwrap_or(ProvenanceFact::Unknown),
                                    UpvalueCaptureV1::Upvalue(slot) => activation.upvalues.get(*slot as usize).cloned().unwrap_or(ProvenanceFact::Unknown),
                                }
                            })
                            .collect();
                        effects.activations.push((
                            child,
                            PrototypeActivationProvenance {
                                receiver: child_authority,
                                // A lexical block retains the creator's active conformance environment.
                                conformance_caller: activation.conformance_caller.clone(),
                                upvalues: captures,
                            },
                        ));
                    }
                }
            }
            I::Class { operand0 } => {
                let declaration = local_symbol(prototype, image, operand0)
                    .and_then(|name| source_declared_class(image, prototype_module(image, prototype_index).ok()?, name));
                if let Some(declaration) = declaration {
                    effects.class_allocations.push((declaration.clone(), site));
                    special_push = Some(ProvenanceFact::Exact(RuntimeValueProvenance::ClassObject {
                        declaration,
                        allocation: AllocationIdentity::Instruction(site),
                    }));
                }
            }
            I::Enum { operand0 } => {
                // Enum creates a fresh root class object at runtime. Its exact
                // declaration comes from the bytecode-addressed semantic row,
                // while the instruction site preserves runtime allocation
                // identity for the same uniqueness and cycle checks as Class.
                let pool_index = prototype.semantics.0 as usize;
                let declaration = image
                    .semantic_pools
                    .get(pool_index)
                    .and_then(|pool| pool.enum_specs.get(usize::from(operand0)))
                    .map(|spec| spec.owner.clone());
                let declaration = declaration.ok_or_else(|| ExecutableValidationError::InvalidInstruction {
                    prototype: prototype_index,
                    instruction: instruction_index,
                    operand: "enum declaration provenance",
                    detail: format!("semantic pool {pool_index} has no enum specification at slot {operand0}"),
                })?;
                let class = StableClassRefV1 {
                    declaration: declaration.clone(),
                    side: StableDispatchSide::Instance,
                };
                if !context.has_semantic_class(&class) {
                    return Err(ExecutableValidationError::UnknownSemanticIdentity {
                        pool: pool_index,
                        family: "enum root class owner",
                        row: usize::from(operand0),
                    });
                }
                if !image.classes.iter().any(|row| row.class == class) {
                    return Err(ExecutableValidationError::MissingClassRecipe(class));
                }
                effects.class_allocations.push((declaration.clone(), site));
                special_push = Some(ProvenanceFact::Exact(RuntimeValueProvenance::ClassObject {
                    declaration,
                    allocation: AllocationIdentity::Instruction(site),
                }));
            }
            I::Data { operand0 } => {
                let pool_index = prototype.semantics.0 as usize;
                let declaration = image
                    .semantic_pools
                    .get(pool_index)
                    .and_then(|pool| pool.data_specs.get(usize::from(operand0)))
                    .map(|spec| spec.owner.clone())
                    .ok_or_else(|| ExecutableValidationError::InvalidInstruction {
                        prototype: prototype_index,
                        instruction: instruction_index,
                        operand: "data declaration provenance",
                        detail: format!("semantic pool {pool_index} has no data specification at slot {operand0}"),
                    })?;
                let class = StableClassRefV1 {
                    declaration: declaration.clone(),
                    side: StableDispatchSide::Instance,
                };
                if !context.has_semantic_class(&class) {
                    return Err(ExecutableValidationError::UnknownSemanticIdentity {
                        pool: pool_index,
                        family: "data root class owner",
                        row: usize::from(operand0),
                    });
                }
                if !image.classes.iter().any(|row| row.class == class) {
                    return Err(ExecutableValidationError::MissingClassRecipe(class));
                }
                effects.class_allocations.push((declaration.clone(), site));
                special_push = Some(ProvenanceFact::Exact(RuntimeValueProvenance::ClassObject {
                    declaration,
                    allocation: AllocationIdentity::Instruction(site),
                }));
            }
            I::NewInstance {} => {
                special_push = Some(class_receiver_from_value(state.values.last()));
            }
            I::GetSelf {} => {
                special_push = Some(activation.receiver.clone().map(RuntimeValueProvenance::Receiver));
            }
            I::GetUpvalue { operand0 } | I::GetUpvalueChecked { operand0, .. } => {
                special_push = Some(activation.upvalues.get(usize::from(operand0)).cloned().unwrap_or(ProvenanceFact::Unknown));
            }
            I::GetLocal { operand0 } | I::GetLocalChecked { operand0, .. } => {
                special_push = Some(state.values.get(usize::from(operand0)).cloned().unwrap_or(ProvenanceFact::Unknown));
            }
            I::SetLocal { operand0 } => {
                if let Some(value) = state.values.last().cloned()
                    && let Some(target) = state.values.get_mut(usize::from(operand0))
                {
                    *target = value;
                }
            }
            I::Dup {} => {
                special_push = Some(state.values.last().cloned().unwrap_or(ProvenanceFact::Unknown));
            }
            I::Method { operand0, operand1 } => {
                let selector = local_symbol(prototype, image, operand0).unwrap_or_default();
                let method_value = state.values.last();
                let class_value = state.values.get(height.saturating_sub(2));
                let (route, body, authority) = prove_method_installation(
                    image,
                    context,
                    prototype_index,
                    instruction_index,
                    method_value,
                    class_value,
                    selector,
                    operand1,
                )?;
                effects.installations.push((route, body, site, authority));
            }
            I::VariantMethod { variant, selector } => {
                let selector = local_symbol(prototype, image, selector).unwrap_or_default();
                let method_value = state.values.last();
                let (route, body, authority) =
                    prove_variant_method_installation(image, context, prototype_index, instruction_index, method_value, variant, selector)?;
                effects.installations.push((route, body, site, authority));
            }
            I::GetField { operand0 } | I::GetFieldChecked { operand0, .. } if full_validation => {
                validate_field_receiver(image, context, prototype_index, instruction_index, operand0, state.values.last())?;
            }
            I::SetField { operand0 } if full_validation => {
                validate_field_receiver(
                    image,
                    context,
                    prototype_index,
                    instruction_index,
                    operand0,
                    state.values.get(height.saturating_sub(2)),
                )?;
            }
            _ => {}
        }

        Ok(special_push)
    })?;
    Ok(effects)
}

/// Run the validated stack transfer and successor worklist for a single
/// activation. Domain-specific transfer may update locals and supply the
/// pushed fact. Consumers read final states only after all joins converge.
fn run_provenance<F: Clone + Eq>(
    image: &ExecutableImageV1,
    prototype_index: usize,
    prototype: &PortablePrototypeV1,
    activation_roles: PrototypeActivationRoles,
    entry_values: Vec<ProvenanceFact<F>>,
    mut visit: impl FnMut(usize, &mut ProvenanceState<F>) -> Result<Option<ProvenanceFact<F>>, ExecutableValidationError>,
) -> Result<Vec<Option<ProvenanceState<F>>>, ExecutableValidationError> {
    let entry_height = entry_values.len();
    if prototype.code.is_empty() {
        return Ok(Vec::new());
    }
    let mut states = vec![None::<ProvenanceState<F>>; prototype.code.len()];
    let mut pending = vec![0usize];
    states[0] = Some(ProvenanceState { values: entry_values });

    while let Some(instruction_index) = pending.pop() {
        let mut state = states[instruction_index].clone().ok_or(ExecutableValidationError::InvalidInstruction {
            prototype: prototype_index,
            instruction: instruction_index,
            operand: "reachable provenance state",
            detail: "reachable instruction has no incoming provenance state".to_owned(),
        })?;
        let instruction = &prototype.code[instruction_index];
        let height = state.values.len();
        let stack_state = ReachableStackState { height, floor: entry_height };
        let transfer = instruction_stack_transfer(
            image,
            prototype_index,
            prototype,
            instruction_index,
            instruction,
            &prototype.owner,
            activation_roles,
            stack_state,
        )?;

        let special_push = visit(instruction_index, &mut state)?;
        let control_flow = instruction.control_flow_kind();
        match control_flow {
            ControlFlowKindV1::Fallthrough => {
                let StackTransfer::Linear(delta) = transfer else {
                    return Err(invalid_stack_transfer_classification(prototype_index, instruction_index, control_flow));
                };
                let outgoing = apply_provenance_delta(state, delta, special_push, instruction);
                let target = instruction_index
                    .checked_add(fallthrough_width(instruction))
                    .filter(|target| *target < prototype.code.len())
                    .ok_or(ExecutableValidationError::InvalidFallthrough {
                        prototype: prototype_index,
                        instruction: instruction_index,
                        target: instruction_index
                            .checked_add(fallthrough_width(instruction))
                            .and_then(|target| i64::try_from(target).ok())
                            .unwrap_or(i64::MAX),
                    })?;
                enqueue_provenance_state(&mut pending, &mut states, prototype_index, instruction_index, target, outgoing, prototype)?;
            }
            ControlFlowKindV1::UnconditionalBranch => {
                let StackTransfer::Linear(delta) = transfer else {
                    return Err(invalid_stack_transfer_classification(prototype_index, instruction_index, control_flow));
                };
                let offset = relative_jump_offset(instruction).ok_or(ExecutableValidationError::InvalidBranchTarget {
                    prototype: prototype_index,
                    instruction: instruction_index,
                    target: i64::MAX,
                })?;
                let target = validate_branch_target(prototype_index, instruction_index, prototype.code.len(), offset)?;
                let outgoing = apply_provenance_delta(state, delta, special_push, instruction);
                enqueue_provenance_state(&mut pending, &mut states, prototype_index, instruction_index, target, outgoing, prototype)?;
            }
            ControlFlowKindV1::ConditionalBranch => {
                let offset = relative_jump_offset(instruction).ok_or(ExecutableValidationError::InvalidBranchTarget {
                    prototype: prototype_index,
                    instruction: instruction_index,
                    target: i64::MAX,
                })?;
                let target = validate_branch_target(prototype_index, instruction_index, prototype.code.len(), offset)?;
                let fallthrough =
                    instruction_index
                        .checked_add(1)
                        .filter(|target| *target < prototype.code.len())
                        .ok_or(ExecutableValidationError::InvalidFallthrough {
                            prototype: prototype_index,
                            instruction: instruction_index,
                            target: instruction_index
                                .checked_add(1)
                                .and_then(|target| i64::try_from(target).ok())
                                .unwrap_or(i64::MAX),
                        })?;
                let (taken, normal) = match transfer {
                    StackTransfer::Linear(delta) => (delta, delta),
                    StackTransfer::Conditional { taken, fallthrough } => (taken, fallthrough),
                };
                enqueue_provenance_state(
                    &mut pending,
                    &mut states,
                    prototype_index,
                    instruction_index,
                    target,
                    apply_provenance_delta(state.clone(), taken, special_push.clone(), instruction),
                    prototype,
                )?;
                enqueue_provenance_state(
                    &mut pending,
                    &mut states,
                    prototype_index,
                    instruction_index,
                    fallthrough,
                    apply_provenance_delta(state, normal, special_push, instruction),
                    prototype,
                )?;
            }
            ControlFlowKindV1::FunctionExit | ControlFlowKindV1::NonLocalExit | ControlFlowKindV1::ExceptionalTermination => {}
        }
    }
    Ok(states)
}

fn apply_provenance_delta<F: Clone>(
    state: ProvenanceState<F>,
    delta: StackDelta,
    special_push: Option<ProvenanceFact<F>>,
    instruction: &PortableInstructionV1,
) -> ProvenanceState<F> {
    match *instruction {
        PortableInstructionV1::ReserveScratchLocal { operand0 } => {
            let mut values = state.values;
            values.insert(usize::from(operand0), special_push.unwrap_or(ProvenanceFact::Unknown));
            return ProvenanceState { values };
        }
        PortableInstructionV1::ReleaseScratchLocal { operand0 } => {
            let mut values = state.values;
            values.remove(usize::from(operand0));
            return ProvenanceState { values };
        }
        _ => {}
    }
    let mut values = state.values;
    values.truncate(values.len().saturating_sub(delta.pop));
    if delta.push != 0 {
        values.push(special_push.unwrap_or(ProvenanceFact::Unknown));
        values.resize(values.len() + delta.push - 1, ProvenanceFact::Unknown);
    }
    ProvenanceState { values }
}

fn enqueue_provenance_state<F: Clone + Eq>(
    pending: &mut Vec<usize>,
    states: &mut [Option<ProvenanceState<F>>],
    prototype: usize,
    instruction: usize,
    target: usize,
    incoming: ProvenanceState<F>,
    prototype_data: &PortablePrototypeV1,
) -> Result<(), ExecutableValidationError> {
    let Some(existing) = states.get_mut(target) else {
        return Err(ExecutableValidationError::InvalidBranchTarget {
            prototype,
            instruction,
            target: i64::try_from(target).unwrap_or(i64::MAX),
        });
    };
    let Some(existing_state) = existing else {
        *existing = Some(incoming);
        pending.push(target);
        return Ok(());
    };
    if existing_state.values.len() != incoming.values.len() {
        eprintln!(
            "provenance-height mismatch prototype={prototype} owner={:?} name={:?} predecessor={instruction}:{:?} target={target}:{:?} existing={} incoming={}",
            prototype_data.owner,
            prototype_data.name,
            prototype_data.code.get(instruction),
            prototype_data.code.get(target),
            existing_state.values.len(),
            incoming.values.len(),
        );
        return Err(ExecutableValidationError::IncompatibleControlFlowState {
            prototype,
            instruction: target,
            existing: existing_state.values.len(),
            incoming: incoming.values.len(),
        });
    }
    if merge_provenance_values(&mut existing_state.values, incoming.values) {
        pending.push(target);
    }
    Ok(())
}

/// The incoming and retained vectors have already passed the exact height
/// check. Join in place; equal facts do not need to be cloned or reallocated.
fn merge_provenance_values<F: Clone + Eq>(existing: &mut [ProvenanceFact<F>], incoming: Vec<ProvenanceFact<F>>) -> bool {
    debug_assert_eq!(existing.len(), incoming.len());
    let mut changed = false;
    for (left, right) in existing.iter_mut().zip(incoming) {
        if *left == right {
            continue;
        }
        let merged = join_provenance(left, &right);
        if *left != merged {
            *left = merged;
            changed = true;
        }
    }
    changed
}

fn local_constant_index(prototype: &PortablePrototypeV1, local: u16) -> Option<usize> {
    prototype.constants.get(usize::from(local)).map(|constant| constant.0 as usize)
}

fn local_symbol<'a>(prototype: &PortablePrototypeV1, image: &'a ExecutableImageV1, local: u16) -> Option<&'a str> {
    let constant = local_constant_index(prototype, local)?;
    match image.constants.get(constant)? {
        ConstantRecipeV1::Symbol { text } => Some(text),
        _ => None,
    }
}

fn constant_value_provenance(image: &ExecutableImageV1, context: &ExecutableValidationContext<'_>, constant: usize) -> ProvenanceFact<RuntimeValueProvenance> {
    match image.constants.get(constant) {
        Some(ConstantRecipeV1::Method { .. }) => ProvenanceFact::Exact(RuntimeValueProvenance::Method { constant }),
        Some(ConstantRecipeV1::Class { reference })
            if reference.side == StableDispatchSide::Instance
                && context.has_semantic_class(reference)
                && image.classes.iter().any(|row| row.class == *reference) =>
        {
            ProvenanceFact::Exact(RuntimeValueProvenance::ClassObject {
                declaration: reference.declaration.clone(),
                allocation: AllocationIdentity::Constant(constant),
            })
        }
        _ => ProvenanceFact::Unknown,
    }
}

fn class_receiver_from_value(value: Option<&ProvenanceFact<RuntimeValueProvenance>>) -> ProvenanceFact<RuntimeValueProvenance> {
    match value {
        Some(ProvenanceFact::Exact(RuntimeValueProvenance::ClassObject { declaration, allocation })) => {
            ProvenanceFact::Exact(RuntimeValueProvenance::Receiver(ActivationAuthority {
                layout: FieldLayoutAuthority::Class(StableClassRefV1 {
                    declaration: declaration.clone(),
                    side: StableDispatchSide::Instance,
                }),
                origin: ReceiverOrigin::Instance {
                    allocation: allocation.clone(),
                },
            }))
        }
        Some(ProvenanceFact::Conflict) => ProvenanceFact::Conflict,
        _ => ProvenanceFact::Unknown,
    }
}

fn source_declared_class(image: &ExecutableImageV1, module: &StableModuleRef, name: &str) -> Option<StableDeclarationRef> {
    let mut matches = image.classes.iter().filter_map(|row| {
        if row.class.side != StableDispatchSide::Instance
            || row.class.declaration.module != *module
            || row.class.declaration.path.len() != 1
            || row.class.declaration.path[0].as_ref() != name
            || !matches!(&row.allocation, PortableClassAllocationV1::SourceDeclared)
        {
            return None;
        }
        Some(row.class.declaration.clone())
    });
    let declaration = matches.next()?;
    matches.next().is_none().then_some(declaration)
}

fn explicit_template_authority(
    image: &ExecutableImageV1,
    context: &ExecutableValidationContext<'_>,
    _constant: usize,
    lexical_class: Option<&StableClassRefV1>,
    super_anchor: Option<&StableClassRefV1>,
    inherited: &ProvenanceFact<ActivationAuthority>,
) -> ProvenanceFact<ActivationAuthority> {
    if let (Some(lexical), Some(anchor)) = (lexical_class, super_anchor) {
        if lexical.declaration != anchor.declaration || !context.has_semantic_class(anchor) || !image.classes.iter().any(|row| row.class == *anchor) {
            return ProvenanceFact::Conflict;
        }
        return match inherited {
            ProvenanceFact::Exact(authority) if authority.layout == FieldLayoutAuthority::Class(anchor.clone()) => inherited.clone(),
            ProvenanceFact::Unknown => ProvenanceFact::Unknown,
            ProvenanceFact::Conflict => ProvenanceFact::Conflict,
            ProvenanceFact::Exact(_) => ProvenanceFact::Conflict,
        };
    }
    inherited.clone()
}

#[allow(
    clippy::too_many_arguments,
    reason = "Method proof needs both value provenances plus the exact installer site and selector"
)]
fn prove_method_installation(
    image: &ExecutableImageV1,
    context: &ExecutableValidationContext<'_>,
    installer_prototype: usize,
    instruction: usize,
    method_value: Option<&ProvenanceFact<RuntimeValueProvenance>>,
    class_value: Option<&ProvenanceFact<RuntimeValueProvenance>>,
    selector: &str,
    is_static: bool,
) -> Result<(InstallationRoute, Option<usize>, ProvenanceFact<ActivationAuthority>), ExecutableValidationError> {
    let site = InstructionSite {
        prototype: installer_prototype,
        instruction,
    };
    let Some(ProvenanceFact::Exact(RuntimeValueProvenance::Method { constant })) = method_value else {
        return Err(ExecutableValidationError::UnknownMethodInstallation {
            installer_prototype,
            instruction,
        });
    };
    let Some(ConstantRecipeV1::Method { recipe }) = image.constants.get(*constant) else {
        return Err(ExecutableValidationError::InvalidInstruction {
            prototype: installer_prototype,
            instruction,
            operand: "method provenance",
            detail: format!("exact method value points to non-method constant {constant}"),
        });
    };
    if recipe.signature.selector != selector {
        return Err(ExecutableValidationError::InvalidInstruction {
            prototype: installer_prototype,
            instruction,
            operand: "method selector",
            detail: format!("installation selector {selector:?} differs from method recipe {:?}", recipe.signature.selector),
        });
    }
    let (body, template) = method_body_prototype(image, *constant, &recipe.body)?;
    let (declaration, allocation) = match class_value {
        Some(ProvenanceFact::Exact(RuntimeValueProvenance::ClassObject { declaration, allocation })) => (declaration.clone(), allocation.clone()),
        Some(ProvenanceFact::Conflict) => {
            return Err(ExecutableValidationError::ConflictingMethodInstallationReceiver {
                installer_prototype,
                instruction,
                body_prototype: body,
            });
        }
        _ => {
            let detail = image.prototypes.get(installer_prototype).map_or_else(
                || format!("class operand provenance is {class_value:?}; installer prototype is absent"),
                |prototype| {
                    let start = instruction.saturating_sub(6);
                    let end = (instruction + 1).min(prototype.code.len());
                    format!(
                        "class operand provenance is {class_value:?}; installer {:?} {:?}, code before installation {:?}",
                        prototype.owner,
                        prototype.name,
                        &prototype.code[start..end],
                    )
                },
            );
            return Err(ExecutableValidationError::UnknownMethodInstallationReceiver {
                installer_prototype,
                instruction,
                body_prototype: body,
                detail,
            });
        }
    };
    let layout = StableClassRefV1 {
        declaration: declaration.clone(),
        side: if is_static { StableDispatchSide::Class } else { StableDispatchSide::Instance },
    };
    if !context.has_semantic_class(&layout) || !image.classes.iter().any(|row| row.class == layout) {
        return Err(ExecutableValidationError::UnknownMethodInstallationReceiver {
            installer_prototype,
            instruction,
            body_prototype: body,
            detail: format!("class {declaration:?} has no exact P7-owned {layout:?} field layout"),
        });
    }
    let route = InstallationRoute {
        method_constant: *constant,
        selector: selector.to_owned(),
        target: InstallationTarget::Class {
            allocation: allocation.clone(),
            layout: layout.clone(),
        },
    };
    let authority = ProvenanceFact::Exact(ActivationAuthority {
        layout: FieldLayoutAuthority::Class(layout),
        origin: ReceiverOrigin::Method {
            method_constant: *constant,
            allocation,
        },
    });
    let _ = (site, template);
    Ok((route, body, authority))
}

fn prove_variant_method_installation(
    image: &ExecutableImageV1,
    context: &ExecutableValidationContext<'_>,
    installer_prototype: usize,
    instruction: usize,
    method_value: Option<&ProvenanceFact<RuntimeValueProvenance>>,
    variant_index: u16,
    selector: &str,
) -> Result<(InstallationRoute, Option<usize>, ProvenanceFact<ActivationAuthority>), ExecutableValidationError> {
    let Some(ProvenanceFact::Exact(RuntimeValueProvenance::Method { constant })) = method_value else {
        return Err(ExecutableValidationError::UnknownMethodInstallation {
            installer_prototype,
            instruction,
        });
    };
    let Some(ConstantRecipeV1::Method { recipe }) = image.constants.get(*constant) else {
        return Err(ExecutableValidationError::InvalidInstruction {
            prototype: installer_prototype,
            instruction,
            operand: "variant method provenance",
            detail: format!("exact method value points to non-method constant {constant}"),
        });
    };
    if recipe.signature.selector != selector {
        return Err(ExecutableValidationError::InvalidInstruction {
            prototype: installer_prototype,
            instruction,
            operand: "variant method selector",
            detail: format!("installation selector {selector:?} differs from method recipe {:?}", recipe.signature.selector),
        });
    }
    let pool_index = image.prototypes[installer_prototype].semantics.0 as usize;
    let variant = image
        .semantic_pools
        .get(pool_index)
        .and_then(|pool| pool.variant_targets.get(usize::from(variant_index)))
        .filter(|variant| context.has_semantic_variant(variant))
        .cloned()
        .ok_or(ExecutableValidationError::InvalidExecutableReference {
            table: "variant method installation targets",
            index: instruction,
            detail: format!("variant target {variant_index} is not an exact P7 variant"),
        })?;
    let (body, _) = method_body_prototype(image, *constant, &recipe.body)?;
    let authority = ProvenanceFact::Exact(ActivationAuthority {
        layout: FieldLayoutAuthority::Variant(variant.clone()),
        origin: ReceiverOrigin::VariantMethod {
            method_constant: *constant,
            variant: variant.clone(),
        },
    });
    Ok((
        InstallationRoute {
            method_constant: *constant,
            selector: selector.to_owned(),
            target: InstallationTarget::Variant(variant),
        },
        body,
        authority,
    ))
}

fn method_body_prototype(
    image: &ExecutableImageV1,
    method_constant: usize,
    body: &telos_compiler_artifact::executable::constant::MethodBodyV1,
) -> Result<(Option<usize>, Option<usize>), ExecutableValidationError> {
    use telos_compiler_artifact::executable::constant::MethodBodyV1;
    let MethodBodyV1::Closure { template } = body else {
        return Ok((None, None));
    };
    let template_index = template.0 as usize;
    let Some(ConstantRecipeV1::ClosureTemplate { prototype, .. }) = image.constants.get(template_index) else {
        return Err(ExecutableValidationError::InvalidExecutableReference {
            table: "method installations",
            index: method_constant,
            detail: format!("method body template {template_index} is absent or not a closure template"),
        });
    };
    let body = prototype.0 as usize;
    if body >= image.prototypes.len() {
        return Err(ExecutableValidationError::InvalidExecutableReference {
            table: "method installations",
            index: method_constant,
            detail: format!("method body prototype {body} is absent"),
        });
    }
    Ok((Some(body), Some(template_index)))
}

fn validate_field_receiver(
    image: &ExecutableImageV1,
    context: &ExecutableValidationContext<'_>,
    prototype: usize,
    instruction: usize,
    slot: u16,
    receiver: Option<&ProvenanceFact<RuntimeValueProvenance>>,
) -> Result<(), ExecutableValidationError> {
    let authority = match receiver {
        Some(ProvenanceFact::Exact(RuntimeValueProvenance::Receiver(activation))) => activation.layout.clone(),
        Some(ProvenanceFact::Exact(RuntimeValueProvenance::ClassObject { declaration, .. })) => FieldLayoutAuthority::Class(StableClassRefV1 {
            declaration: declaration.clone(),
            side: StableDispatchSide::Class,
        }),
        Some(ProvenanceFact::Conflict) => return Err(ExecutableValidationError::ConflictingFieldAuthority { prototype, instruction, slot }),
        _ => return Err(unknown_field_receiver(image, prototype, instruction, slot, receiver)),
    };
    let field_count = match &authority {
        FieldLayoutAuthority::Class(class) => {
            if !context.has_semantic_class(class) {
                return Err(unknown_field_receiver(image, prototype, instruction, slot, receiver));
            }
            image.classes.iter().find(|row| row.class == *class).map(|row| row.field_count as usize)
        }
        FieldLayoutAuthority::Variant(variant) => context.variant_field_counts.get(variant).copied(),
    }
    .ok_or_else(|| unknown_field_receiver(image, prototype, instruction, slot, receiver))?;
    if usize::from(slot) >= field_count {
        return Err(ExecutableValidationError::FieldSlotOutOfRange {
            prototype,
            instruction,
            authority: Box::new(authority),
            slot,
            field_count,
        });
    }
    Ok(())
}

fn unknown_field_receiver(
    image: &ExecutableImageV1,
    prototype: usize,
    instruction: usize,
    slot: u16,
    receiver: Option<&ProvenanceFact<RuntimeValueProvenance>>,
) -> ExecutableValidationError {
    let detail = image.prototypes.get(prototype).map_or_else(
        || format!("receiver provenance is {receiver:?}; prototype is absent"),
        |prototype_data| {
            let start = instruction.saturating_sub(6);
            let end = (instruction + 1).min(prototype_data.code.len());
            let nested = match prototype_data.owner {
                PrototypeOwnerV1::Nested { parent, .. } => image.prototypes.get(parent.0 as usize).map_or_else(
                    || format!("; captures {:?}; parent prototype {} is absent", prototype_data.upvalues, parent.0),
                    |parent_data| {
                        format!(
                            "; captures {:?}; parent {} owner {:?}, name {:?}, code {:?}",
                            prototype_data.upvalues, parent.0, parent_data.owner, parent_data.name, parent_data.code
                        )
                    },
                ),
                _ => String::new(),
            };
            format!(
                "receiver provenance is {receiver:?}; owner {:?}, name {:?}, code around access {:?}{nested}",
                prototype_data.owner,
                prototype_data.name,
                &prototype_data.code[start..end],
            )
        },
    );
    ExecutableValidationError::UnknownFieldReceiver {
        prototype,
        instruction,
        slot,
        detail,
    }
}

fn instruction_site_is_cyclic(image: &ExecutableImageV1, site: InstructionSite) -> Result<bool, ExecutableValidationError> {
    let Some(prototype) = image.prototypes.get(site.prototype) else {
        return Ok(true);
    };
    if site.instruction >= prototype.code.len() {
        return Ok(true);
    }
    let mut pending = vec![site.instruction];
    let mut visited = BTreeSet::new();
    while let Some(instruction_index) = pending.pop() {
        if !visited.insert(instruction_index) {
            continue;
        }
        let instruction = &prototype.code[instruction_index];
        let successors = match instruction.control_flow_kind() {
            ControlFlowKindV1::Fallthrough => instruction_index
                .checked_add(fallthrough_width(instruction))
                .filter(|target| *target < prototype.code.len())
                .into_iter()
                .collect::<Vec<_>>(),
            ControlFlowKindV1::UnconditionalBranch => {
                let offset = relative_jump_offset(instruction).ok_or(ExecutableValidationError::InvalidBranchTarget {
                    prototype: site.prototype,
                    instruction: instruction_index,
                    target: i64::MAX,
                })?;
                vec![validate_branch_target(site.prototype, instruction_index, prototype.code.len(), offset)?]
            }
            ControlFlowKindV1::ConditionalBranch => {
                let offset = relative_jump_offset(instruction).ok_or(ExecutableValidationError::InvalidBranchTarget {
                    prototype: site.prototype,
                    instruction: instruction_index,
                    target: i64::MAX,
                })?;
                let mut targets = vec![validate_branch_target(site.prototype, instruction_index, prototype.code.len(), offset)?];
                if let Some(next) = instruction_index.checked_add(1).filter(|target| *target < prototype.code.len()) {
                    targets.push(next);
                }
                targets
            }
            ControlFlowKindV1::FunctionExit | ControlFlowKindV1::NonLocalExit | ControlFlowKindV1::ExceptionalTermination => vec![],
        };
        for successor in successors {
            if successor == site.instruction {
                return Ok(true);
            }
            pending.push(successor);
        }
    }
    Ok(false)
}

fn relative_jump_offset(instruction: &PortableInstructionV1) -> Option<i32> {
    let mut offset = None;
    instruction.visit_operands(|domain, value| {
        if domain == OperandDomainV1::RelativeJump {
            if let PortableOperandValueV1::Signed(value) = value {
                offset = Some(value);
            }
        }
    });
    offset
}

fn enqueue_stack_state(
    pending: &mut Vec<usize>,
    states: &mut [Option<ReachableStackState>],
    prototype: usize,
    instruction: usize,
    target: usize,
    incoming: ReachableStackState,
    prototype_data: &PortablePrototypeV1,
) -> Result<(), ExecutableValidationError> {
    let debug_heights = (prototype == 56).then(|| {
        states
            .iter()
            .enumerate()
            .filter_map(|(index, state)| state.map(|state| (index, state.height, &prototype_data.code[index])))
            .collect::<Vec<_>>()
    });
    let Some(existing) = states.get_mut(target) else {
        return Err(ExecutableValidationError::InvalidBranchTarget {
            prototype,
            instruction,
            target: i64::try_from(target).unwrap_or(i64::MAX),
        });
    };
    match existing {
        Some(existing) if existing.height != incoming.height => {
            eprintln!(
                "stack-height mismatch prototype={prototype} owner={:?} name={:?} predecessor={instruction}:{:?} target={target}:{:?} existing={} incoming={}",
                prototype_data.owner,
                prototype_data.name,
                prototype_data.code.get(instruction),
                prototype_data.code.get(target),
                existing.height,
                incoming.height,
            );
            eprintln!("prototype {prototype} locals: {:#?}", prototype_data.local_names);
            eprintln!("prototype {prototype} reachable stack heights: {debug_heights:#?}");
            eprintln!("prototype {prototype} full code: {:#?}", prototype_data.code);
            Err(ExecutableValidationError::IncompatibleControlFlowState {
                prototype,
                instruction: target,
                existing: existing.height,
                incoming: incoming.height,
            })
        }
        Some(_) => Ok(()),
        None => {
            *existing = Some(incoming);
            pending.push(target);
            Ok(())
        }
    }
}

fn invalid_stack_transfer_classification(prototype: usize, instruction: usize, flow: ControlFlowKindV1) -> ExecutableValidationError {
    ExecutableValidationError::InvalidInstruction {
        prototype,
        instruction,
        operand: "stack-transfer metadata",
        detail: format!("conditional stack transfer is incompatible with {flow:?}"),
    }
}

fn validate_prototype_control_flow(prototype_index: usize, prototype: &PortablePrototypeV1) -> Result<(), ExecutableValidationError> {
    let code_len = prototype.code.len();
    let mut reachable = vec![false; code_len];
    let mut pending = vec![0usize];
    while let Some(instruction_index) = pending.pop() {
        if instruction_index >= code_len {
            return Err(ExecutableValidationError::InvalidBranchTarget {
                prototype: prototype_index,
                instruction: instruction_index.saturating_sub(1),
                target: i64::try_from(instruction_index).unwrap_or(i64::MAX),
            });
        }
        if reachable[instruction_index] {
            continue;
        }
        reachable[instruction_index] = true;
        let instruction = &prototype.code[instruction_index];
        let Some(opcode) = OPCODE_MANIFEST_V1.iter().find(|row| row.tag == instruction.opcode_tag()) else {
            return Err(ExecutableValidationError::UnknownOpcodeManifestTag {
                prototype: prototype_index,
                instruction: instruction_index,
                tag: instruction.opcode_tag(),
            });
        };
        let control_flow = instruction.control_flow_kind();
        if opcode.control_flow != control_flow {
            return Err(ExecutableValidationError::InvalidInstruction {
                prototype: prototype_index,
                instruction: instruction_index,
                operand: "control-flow metadata",
                detail: "instruction and opcode manifest classifications disagree".to_owned(),
            });
        }

        let mut relative_jump_count = 0;
        let mut relative_jump_offset = None;
        instruction.visit_operands(|domain, value| {
            if domain == OperandDomainV1::RelativeJump {
                relative_jump_count += 1;
                if let PortableOperandValueV1::Signed(offset) = value {
                    relative_jump_offset = Some(offset);
                }
            }
        });

        let expects_relative_jump = match control_flow {
            ControlFlowKindV1::UnconditionalBranch | ControlFlowKindV1::ConditionalBranch => true,
            ControlFlowKindV1::Fallthrough | ControlFlowKindV1::FunctionExit | ControlFlowKindV1::NonLocalExit | ControlFlowKindV1::ExceptionalTermination => {
                false
            }
        };
        if relative_jump_count != usize::from(expects_relative_jump) {
            return Err(ExecutableValidationError::InvalidInstruction {
                prototype: prototype_index,
                instruction: instruction_index,
                operand: "control-flow metadata",
                detail: format!(
                    "{control_flow:?} requires {} relative jump operand(s), found {relative_jump_count}",
                    usize::from(expects_relative_jump),
                ),
            });
        }

        match control_flow {
            ControlFlowKindV1::Fallthrough => {
                enqueue_fallthrough(&mut pending, prototype_index, instruction_index, code_len, fallthrough_width(instruction))?;
            }
            ControlFlowKindV1::UnconditionalBranch => {
                let offset = relative_jump_offset.ok_or(ExecutableValidationError::InvalidBranchTarget {
                    prototype: prototype_index,
                    instruction: instruction_index,
                    target: i64::MAX,
                })?;
                let target = validate_branch_target(prototype_index, instruction_index, code_len, offset)?;
                pending.push(target);
            }
            ControlFlowKindV1::ConditionalBranch => {
                let offset = relative_jump_offset.ok_or(ExecutableValidationError::InvalidBranchTarget {
                    prototype: prototype_index,
                    instruction: instruction_index,
                    target: i64::MAX,
                })?;
                let target = validate_branch_target(prototype_index, instruction_index, code_len, offset)?;
                pending.push(target);
                enqueue_fallthrough(&mut pending, prototype_index, instruction_index, code_len, 1)?;
            }
            ControlFlowKindV1::FunctionExit | ControlFlowKindV1::NonLocalExit | ControlFlowKindV1::ExceptionalTermination => {}
        }
    }
    Ok(())
}

fn enqueue_fallthrough(pending: &mut Vec<usize>, prototype: usize, instruction: usize, code_len: usize, width: usize) -> Result<(), ExecutableValidationError> {
    let target = instruction.checked_add(width);
    if let Some(target) = target.filter(|target| *target < code_len) {
        pending.push(target);
        return Ok(());
    }
    Err(ExecutableValidationError::InvalidFallthrough {
        prototype,
        instruction,
        target: target.and_then(|target| i64::try_from(target).ok()).unwrap_or(i64::MAX),
    })
}

fn fallthrough_width(instruction: &PortableInstructionV1) -> usize {
    match instruction {
        PortableInstructionV1::InvokeLocal { .. } | PortableInstructionV1::InvokeConst { .. } => 2,
        _ => 1,
    }
}

fn validate_branch_target(prototype: usize, instruction: usize, code_len: usize, offset: i32) -> Result<usize, ExecutableValidationError> {
    let Some(target) = branch_target(instruction, offset) else {
        return Err(ExecutableValidationError::InvalidBranchTarget {
            prototype,
            instruction,
            target: i64::try_from(instruction)
                .ok()
                .and_then(|instruction| instruction.checked_add(1))
                .and_then(|instruction| instruction.checked_add(i64::from(offset)))
                .unwrap_or(i64::MAX),
        });
    };
    if target >= code_len {
        return Err(ExecutableValidationError::InvalidBranchTarget {
            prototype,
            instruction,
            target: target as i64,
        });
    }
    Ok(target)
}

fn branch_target(instruction: usize, offset: i32) -> Option<usize> {
    let target = i64::try_from(instruction).ok()?.checked_add(1)?.checked_add(i64::from(offset))?;
    usize::try_from(target).ok()
}

fn semantic_operand_table_len(pool: &telos_compiler_artifact::executable::semantic::PortableSemanticPoolV1, domain: OperandDomainV1) -> usize {
    match domain {
        OperandDomainV1::AnonymousProduct => pool.anonymous_products.len(),
        OperandDomainV1::AssociatedTarget => pool.associated_targets.len(),
        OperandDomainV1::CallEnvironment => pool.call_environments.len(),
        OperandDomainV1::ConditionalFamily => pool.conditional_families.len(),
        OperandDomainV1::AcquiredFamily => pool.acquired_families.len(),
        OperandDomainV1::DataConstruction => pool.data_constructions.len(),
        OperandDomainV1::DataDeclaration => pool.data_specs.len(),
        OperandDomainV1::DataTarget => pool.data_targets.len(),
        OperandDomainV1::EnumDeclaration => pool.enum_specs.len(),
        OperandDomainV1::FamilyCandidates => pool.family_candidate_sets.len(),
        OperandDomainV1::FamilyDescriptor => pool.family_descriptors.len(),
        OperandDomainV1::FamilyOperation => pool.family_operations.len(),
        OperandDomainV1::TraitInvocation => pool.trait_invocations.len(),
        OperandDomainV1::TraitRequirementInvocation => pool.trait_requirement_invocations.len(),
        OperandDomainV1::ExistentialPack => pool.existential_packs.len(),
        OperandDomainV1::CheckedExistentialPack => pool.checked_existential_packs.len(),
        OperandDomainV1::ExistentialRequirementInvocation => pool.existential_requirement_invocations.len(),
        OperandDomainV1::TypeParameterReceiver => pool.type_parameter_class_receivers.len(),
        OperandDomainV1::ReifiedTypeTest => pool.type_tests.len(),
        OperandDomainV1::RuntimeTestCarrier => pool.runtime_test_carriers.len(),
        OperandDomainV1::RuntimeIntrinsicSite => pool.runtime_intrinsics.len(),
        OperandDomainV1::ExactValueType => pool.exact_value_types.len(),
        OperandDomainV1::VariantTarget => pool.variant_targets.len(),
        OperandDomainV1::Access
        | OperandDomainV1::Arity
        | OperandDomainV1::BottomIntrinsic
        | OperandDomainV1::RuntimeTypeOperation
        | OperandDomainV1::Component
        | OperandDomainV1::Constant
        | OperandDomainV1::Count
        | OperandDomainV1::FamilyKind
        | OperandDomainV1::Field
        | OperandDomainV1::Flag
        | OperandDomainV1::LinkedRead
        | OperandDomainV1::Local
        | OperandDomainV1::MethodConstant
        | OperandDomainV1::ModuleConstant
        | OperandDomainV1::RelativeJump
        | OperandDomainV1::SelectorSpecification
        | OperandDomainV1::SendKind
        | OperandDomainV1::SymbolConstant
        | OperandDomainV1::Upvalue
        | OperandDomainV1::ClosureTemplateConstant => 0,
    }
}

fn operand_domain_name(domain: OperandDomainV1) -> &'static str {
    match domain {
        OperandDomainV1::Access => "access operand",
        OperandDomainV1::AnonymousProduct => "anonymous-product reference",
        OperandDomainV1::Arity => "arity operand",
        OperandDomainV1::AssociatedTarget => "associated-target reference",
        OperandDomainV1::BottomIntrinsic => "bottom-intrinsic operand",
        OperandDomainV1::RuntimeTypeOperation => "runtime type operation operand",
        OperandDomainV1::RuntimeIntrinsicSite => "runtime intrinsic site reference",
        OperandDomainV1::CallEnvironment => "call-environment reference",
        OperandDomainV1::ClosureTemplateConstant => "closure-template constant",
        OperandDomainV1::Component => "component ordinal",
        OperandDomainV1::ConditionalFamily => "conditional-family reference",
        OperandDomainV1::AcquiredFamily => "acquired-family reference",
        OperandDomainV1::Constant => "constant-pool reference",
        OperandDomainV1::Count => "count operand",
        OperandDomainV1::DataConstruction => "data-construction reference",
        OperandDomainV1::DataDeclaration => "data-declaration reference",
        OperandDomainV1::DataTarget => "data-target reference",
        OperandDomainV1::EnumDeclaration => "enum-declaration reference",
        OperandDomainV1::FamilyCandidates => "family-candidate reference",
        OperandDomainV1::FamilyDescriptor => "family-descriptor reference",
        OperandDomainV1::FamilyKind => "family-kind operand",
        OperandDomainV1::FamilyOperation => "family-operation reference",
        OperandDomainV1::Field => "field-slot operand",
        OperandDomainV1::Flag => "flag operand",
        OperandDomainV1::LinkedRead => "linked-read reference",
        OperandDomainV1::Local => "frame-slot operand",
        OperandDomainV1::MethodConstant => "method constant",
        OperandDomainV1::ModuleConstant => "module constant",
        OperandDomainV1::RelativeJump => "relative branch operand",
        OperandDomainV1::SelectorSpecification => "selector specification",
        OperandDomainV1::SendKind => "send-kind operand",
        OperandDomainV1::SymbolConstant => "symbol constant",
        OperandDomainV1::TraitInvocation => "trait invocation reference",
        OperandDomainV1::TraitRequirementInvocation => "trait-requirement invocation reference",
        OperandDomainV1::ExistentialPack => "existential pack reference",
        OperandDomainV1::CheckedExistentialPack => "checked existential pack reference",
        OperandDomainV1::ExistentialRequirementInvocation => "existential-requirement invocation reference",
        OperandDomainV1::TypeParameterReceiver => "type-parameter receiver reference",
        OperandDomainV1::ReifiedTypeTest => "reified type-test reference",
        OperandDomainV1::RuntimeTestCarrier => "runtime test carrier reference",
        OperandDomainV1::ExactValueType => "exact value-type reference",
        OperandDomainV1::Upvalue => "upvalue operand",
        OperandDomainV1::VariantTarget => "variant target reference",
    }
}

fn unsigned_operand(value: PortableOperandValueV1) -> Option<u32> {
    match value {
        PortableOperandValueV1::Unsigned(value) => Some(value),
        PortableOperandValueV1::Signed(_) | PortableOperandValueV1::Boolean(_) | PortableOperandValueV1::Tag(_) => None,
    }
}

fn prototype_module(image: &ExecutableImageV1, index: usize) -> Result<&StableModuleRef, ExecutableValidationError> {
    let Some(prototype) = image.prototypes.get(index) else {
        return Err(ExecutableValidationError::InvalidExecutableReference {
            table: "prototypes",
            index,
            detail: "prototype index is absent".to_owned(),
        });
    };
    match &prototype.owner {
        PrototypeOwnerV1::ModuleInitializer { module } => Ok(module),
        PrototypeOwnerV1::Callable { callable } => Ok(callable_module(callable)),
        PrototypeOwnerV1::Nested { parent, .. } => prototype_module(image, parent.0 as usize),
    }
}

fn validate_required_declarations(image: &ExecutableImageV1, context: &ExecutableValidationContext<'_>) -> Result<(), ExecutableValidationError> {
    for declaration in &image.bootstrap.required_declarations {
        if !context.has_semantic_module(&declaration.module) || !context.has_semantic_declaration(declaration) {
            return Err(ExecutableValidationError::UnknownRequiredDeclaration(declaration.clone()));
        }
    }
    Ok(())
}

fn validate_canonical_semantic_roots(image: &ExecutableImageV1, context: &ExecutableValidationContext<'_>) -> Result<(), ExecutableValidationError> {
    let class_index = image
        .classes
        .iter()
        .map(|row| ((row.class.declaration.clone(), row.class.side), ()))
        .collect::<BTreeMap<_, _>>();

    for (pool_index, pool) in image.semantic_pools.iter().enumerate() {
        for (recipe_index, recipe) in pool.type_recipes.iter().enumerate() {
            match recipe {
                PortableTypeRecipeV1::Canonical { digest } if !context.canonical_type_digests.contains(digest) => {
                    return Err(ExecutableValidationError::UnknownCanonicalType {
                        pool: pool_index,
                        recipe: recipe_index,
                    });
                }
                PortableTypeRecipeV1::AppliedStatic { arguments, .. }
                    if arguments.iter().any(
                        |argument| matches!(argument, PortableStaticTypeArgumentV1::Value { digest } if !context.canonical_value_digests.contains(digest)),
                    ) =>
                {
                    return Err(ExecutableValidationError::UnknownCanonicalValue {
                        pool: pool_index,
                        recipe: recipe_index,
                    });
                }
                PortableTypeRecipeV1::Nominal { class } | PortableTypeRecipeV1::SelfType { class: Some(class) } => {
                    if !class_index.contains_key(&(class.declaration.clone(), class.side)) {
                        return Err(ExecutableValidationError::UnknownSemanticClass {
                            pool: pool_index,
                            recipe: recipe_index,
                        });
                    }
                    if !context.has_semantic_module(&class.declaration.module) || !context.has_semantic_declaration(&class.declaration) {
                        return Err(ExecutableValidationError::UnknownSemanticDeclaration {
                            pool: pool_index,
                            recipe: recipe_index,
                        });
                    }
                }
                PortableTypeRecipeV1::Parameter { parameter } => match &parameter.owner {
                    PortableTypeParameterOwnerV1::Declaration { owner } => {
                        if !context.has_semantic_module(&owner.module) {
                            return Err(ExecutableValidationError::UnknownSemanticModule {
                                pool: pool_index,
                                recipe: recipe_index,
                            });
                        }
                        if !context.has_semantic_declaration(owner) {
                            return Err(ExecutableValidationError::UnknownSemanticDeclaration {
                                pool: pool_index,
                                recipe: recipe_index,
                            });
                        }
                    }
                    PortableTypeParameterOwnerV1::Callable { owner } => {
                        if !context.has_semantic_module(callable_module(owner)) {
                            return Err(ExecutableValidationError::UnknownSemanticModule {
                                pool: pool_index,
                                recipe: recipe_index,
                            });
                        }
                        let stable = StableTypeParameterRef {
                            owner: StableTypeParameterOwnerRef::Callable(owner.clone()),
                            index: parameter.index,
                        };
                        if !context.has_semantic_callable(owner) && !context.has_semantic_variant_constructor_parameter(&stable) {
                            return Err(ExecutableValidationError::UnknownSemanticCallable {
                                pool: pool_index,
                                recipe: recipe_index,
                            });
                        }
                    }
                    PortableTypeParameterOwnerV1::Implementation { owner } => {
                        if !context.has_semantic_module(&owner.module) {
                            return Err(ExecutableValidationError::UnknownSemanticModule {
                                pool: pool_index,
                                recipe: recipe_index,
                            });
                        }
                    }
                },
                _ => {}
            }
        }
        for (recipe_index, recipe) in pool.kind_recipes.iter().enumerate() {
            if let PortableKindRecipeV1::Canonical { digest } = recipe
                && !context.canonical_kind_digests.contains(digest)
            {
                return Err(ExecutableValidationError::UnknownCanonicalKind {
                    pool: pool_index,
                    recipe: recipe_index,
                });
            }
        }
    }
    Ok(())
}

fn validate_semantic_pools(image: &ExecutableImageV1, context: &ExecutableValidationContext<'_>) -> Result<(), ExecutableValidationError> {
    // Constructor recipes name structural constructors, not installed
    // behavior. Index the exact use sites before validating recipe owners.
    let mut variant_constructor_recipes = BTreeSet::new();
    for prototype in &image.prototypes {
        let pool_index = prototype.semantics.0 as usize;
        let Some(pool) = image.semantic_pools.get(pool_index) else { continue };
        for site in &prototype.resolved_call_environments {
            if let Some(PortableInstructionV1::ConstructVariant { variant, .. }) = prototype.code.get(site.instruction as usize)
                && let Some(target) = pool.variant_targets.get(*variant as usize)
                && context.has_semantic_variant(target)
                && let Ok(variant) = telos_semantic::metadata::stable_identity::from_stable_variant(target)
                && context
                    .snapshot
                    .is_some_and(|snapshot| snapshot.enum_semantics.variant_info(&variant).is_some_and(|info| info.constructor.is_some()))
            {
                variant_constructor_recipes.insert((
                    pool_index,
                    site.environment as usize,
                    to_stable_callable(&telos_semantic::CallableId::variant_constructor(variant)),
                ));
            }
        }
    }
    for (pool_index, pool) in image.semantic_pools.iter().enumerate() {
        for (row, recipe) in pool.type_recipes.iter().enumerate() {
            if let PortableTypeRecipeV1::Parameter { parameter } = recipe {
                validate_type_parameter_identity(context, pool_index, "type recipe", row, parameter)?;
            }
        }

        for (row, spec) in pool.enum_specs.iter().enumerate() {
            let Some(expected_variants) = context.enum_variants.get(&spec.owner) else {
                return Err(ExecutableValidationError::UnknownSemanticIdentity {
                    pool: pool_index,
                    family: "enum specification owner",
                    row,
                });
            };
            if spec.variants.len() != expected_variants.len() {
                return Err(ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family: "enum specification",
                    row,
                    detail: format!("contains {} variants but P7 declares {}", spec.variants.len(), expected_variants.len()),
                });
            }
            for (variant_index, (variant, expected)) in spec.variants.iter().zip(expected_variants).enumerate() {
                if &variant.variant != expected {
                    return Err(ExecutableValidationError::InvalidSemanticProduct {
                        pool: pool_index,
                        family: "enum specification",
                        row,
                        detail: format!("variant {variant_index} differs from P7 declaration order"),
                    });
                }
                let expected_fields = context.variant_field_counts.get(expected).copied().unwrap_or_default();
                if variant.fields.len() != expected_fields {
                    return Err(ExecutableValidationError::InvalidSemanticProduct {
                        pool: pool_index,
                        family: "variant specification",
                        row,
                        detail: format!("variant {expected:?} has the wrong field count"),
                    });
                }
                let mut slots = BTreeSet::new();
                for (field_index, field) in variant.fields.iter().enumerate() {
                    let stable = StableVariantFieldRef {
                        variant: expected.clone(),
                        index: field.index,
                    };
                    if field.index as usize != field_index || !context.has_semantic_variant_field(&stable) {
                        return Err(ExecutableValidationError::UnknownSemanticIdentity {
                            pool: pool_index,
                            family: "variant field",
                            row,
                        });
                    }
                    if context.variant_field_names.get(&stable).is_none_or(|name| name != &field.local_name) {
                        return Err(ExecutableValidationError::InvalidSemanticProduct {
                            pool: pool_index,
                            family: "variant field",
                            row,
                            detail: format!("field {field_index} name does not match P7"),
                        });
                    }
                    if !slots.insert(field.slot) {
                        return Err(ExecutableValidationError::InvalidSemanticProduct {
                            pool: pool_index,
                            family: "variant field",
                            row,
                            detail: format!("variant {expected:?} assigns physical slot {} more than once", field.slot),
                        });
                    }
                }
            }
        }

        for (row, variant) in pool.variant_targets.iter().enumerate() {
            require_semantic_variant(context, pool_index, "variant target", row, variant)?;
        }

        for (row, spec) in pool.data_specs.iter().enumerate() {
            if !context.data_declarations.contains(&spec.owner) {
                return Err(ExecutableValidationError::UnknownSemanticIdentity {
                    pool: pool_index,
                    family: "data specification owner",
                    row,
                });
            }
            let expected_components = context
                .data_components
                .iter()
                .filter(|component| component.owner == spec.owner)
                .collect::<Vec<_>>();
            if spec.components.len() != expected_components.len() {
                return Err(ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family: "data specification",
                    row,
                    detail: format!("contains {} components but P7 declares {}", spec.components.len(), expected_components.len()),
                });
            }
            for component in &spec.components {
                let stable = StableDataComponentRef {
                    owner: spec.owner.clone(),
                    index: component.index,
                };
                if !context.has_semantic_data_component(&stable) {
                    return Err(ExecutableValidationError::UnknownSemanticIdentity {
                        pool: pool_index,
                        family: "data component",
                        row,
                    });
                }
                if context.data_component_names.get(&stable).is_none_or(|name| name != &component.local_name) {
                    return Err(ExecutableValidationError::InvalidSemanticProduct {
                        pool: pool_index,
                        family: "data component",
                        row,
                        detail: format!("component {} name does not match P7", component.index),
                    });
                }
            }
        }

        for (row, target) in pool.data_targets.iter().enumerate() {
            if !context.data_declarations.contains(target) {
                return Err(ExecutableValidationError::UnknownSemanticIdentity {
                    pool: pool_index,
                    family: "data target",
                    row,
                });
            }
        }
        for (row, construction) in pool.data_constructions.iter().enumerate() {
            if !context.data_declarations.contains(&construction.constructor) {
                return Err(ExecutableValidationError::UnknownSemanticIdentity {
                    pool: pool_index,
                    family: "data construction",
                    row,
                });
            }
            validate_runtime_type_recipe(pool_index, "data construction", row, pool, &construction.type_recipe)?;
        }
        for (row, construction) in pool.variant_constructions.iter().enumerate() {
            if !context.has_semantic_variant(&construction.variant) {
                return Err(ExecutableValidationError::UnknownSemanticIdentity {
                    pool: pool_index,
                    family: "variant construction",
                    row,
                });
            }
            validate_runtime_type_recipe(pool_index, "variant construction", row, pool, &construction.type_recipe)?;
        }
        for (row, product) in pool.anonymous_products.iter().enumerate() {
            validate_runtime_type_recipe(pool_index, "anonymous product", row, pool, &product.type_recipe)?;
        }
        for (row, pack) in pool.checked_existential_packs.iter().enumerate() {
            validate_runtime_type_recipe(pool_index, "checked existential pack", row, pool, &pack.target)?;
            validate_checked_existential_pack(context, pool_index, row, pool, pack)?;
        }
        for (row, test) in pool.type_tests.iter().enumerate() {
            validate_runtime_type_recipe(pool_index, "reified type test", row, pool, &test.target)?;
            if !context.has_semantic_module(&test.viewer) {
                return Err(ExecutableValidationError::UnknownSemanticIdentity {
                    pool: pool_index,
                    family: "reified type-test viewer",
                    row,
                });
            }
        }
        for (row, carrier) in pool.runtime_test_carriers.iter().enumerate() {
            validate_runtime_type_recipe(pool_index, "runtime test carrier bound", row, pool, &carrier.bound)?;
            if let Some(result_carrier) = &carrier.result_carrier {
                validate_runtime_type_recipe(pool_index, "runtime test carrier result", row, pool, result_carrier)?;
            }
            if !context.has_semantic_module(&carrier.viewer) {
                return Err(ExecutableValidationError::UnknownSemanticIdentity {
                    pool: pool_index,
                    family: "runtime test carrier viewer",
                    row,
                });
            }
        }
        for (row, recipe) in pool.exact_value_types.iter().enumerate() {
            validate_runtime_type_recipe(pool_index, "exact value type", row, pool, recipe)?;
        }
        validate_runtime_intrinsic_sites(image, context, pool_index, pool)?;
        let decoded_console_intrinsics = if pool.console_intrinsics.is_empty() {
            Vec::new()
        } else {
            crate::artifact::console_intrinsic::decode_console_intrinsics(&pool.console_intrinsics).map_err(|detail| {
                ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family: "console intrinsics",
                    row: 0,
                    detail,
                }
            })?
        };
        for (spec_index, spec) in decoded_console_intrinsics.iter().enumerate() {
            use crate::vm::console_intrinsic::ExecutableIntrinsicSpec as S;
            let bad = match spec {
                S::PrintFused { literals, holes, .. } | S::FormatInterpolated { literals, holes } | S::WriteFused { literals, holes }
                    if literals.len() != holes.len() + 1 =>
                {
                    Some(format!("literal count {} != hole count {} + 1", literals.len(), holes.len()))
                }
                S::Dbg {
                    has_label: true, arg_plans, ..
                } if arg_plans.len() != 1 => Some(format!("labeled dbg expects 1 value plan, found {}", arg_plans.len())),
                _ => None,
            };
            if let Some(detail) = bad {
                return Err(ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family: "console intrinsics",
                    row: spec_index,
                    detail,
                });
            }
        }
        for (proto_index, proto) in image.prototypes.iter().enumerate() {
            if proto.semantics.0 as usize != pool_index {
                continue;
            }
            for (ip, op) in proto.code.iter().enumerate() {
                match op {
                    PortableInstructionV1::InvokeIntrinsic { spec, arity } => {
                        let Some(entry) = decoded_console_intrinsics.get(*spec as usize) else {
                            return Err(ExecutableValidationError::InvalidInstruction {
                                prototype: proto_index,
                                instruction: ip,
                                operand: "spec",
                                detail: format!("console intrinsic spec {spec} exceeds pool length {}", decoded_console_intrinsics.len()),
                            });
                        };
                        use crate::vm::console_intrinsic::ExecutableIntrinsicSpec as S;
                        let arity_ok = match entry {
                            S::Print { arg_plans, .. } => *arity as usize == arg_plans.len(),
                            S::PrintFused { holes, .. } | S::FormatInterpolated { holes, .. } => *arity as usize == holes.len(),
                            S::WriteFused { holes, .. } => *arity as usize == 1 + holes.len(),
                            S::Dbg { has_label: true, .. } => *arity == 2,
                            S::Dbg {
                                has_label: false, arg_plans, ..
                            } => *arity >= 1 && *arity as usize == arg_plans.len(),
                            S::Pretty { .. } => *arity == 1,
                        };
                        if !arity_ok {
                            return Err(ExecutableValidationError::InvalidInstruction {
                                prototype: proto_index,
                                instruction: ip,
                                operand: "arity",
                                detail: format!("console intrinsic spec {spec} arity {arity} does not match encoded plan"),
                            });
                        }
                    }
                    PortableInstructionV1::InvokeIntrinsicPack { spec } if (*spec as usize) >= decoded_console_intrinsics.len() => {
                        return Err(ExecutableValidationError::InvalidInstruction {
                            prototype: proto_index,
                            instruction: ip,
                            operand: "spec",
                            detail: format!("console intrinsic pack spec {spec} exceeds pool length {}", decoded_console_intrinsics.len()),
                        });
                    }
                    _ => {}
                }
            }
        }

        for (row, environment) in pool.call_environments.iter().enumerate() {
            // Method-level environments of generic trait requirements name the
            // abstract requirement, which is a trait-surface identity rather
            // than a callable record.
            if !context.trait_requirements.contains(&environment.callable)
                && !variant_constructor_recipes.contains(&(pool_index, row, environment.callable.clone()))
            {
                require_semantic_callable(context, pool_index, "call environment", row, &environment.callable)?;
            }
            for binding in &environment.bindings {
                validate_type_parameter_identity(context, pool_index, "call-environment binding", row, &binding.parameter)?;
            }
            validate_conformance_slots(pool_index, row, pool, context, &environment.conformance_slots, None)?;
        }

        for (row, target) in pool.associated_targets.iter().enumerate() {
            validate_invocation_target(pool_index, "associated target", row, pool, context, target)?;
        }
        for (row, descriptor) in pool.family_descriptors.iter().enumerate() {
            for entry in &descriptor.entries {
                validate_family_target(pool_index, "family descriptor", row, pool, context, &entry.target)?;
            }
        }
        for (row, candidates) in pool.family_candidate_sets.iter().enumerate() {
            for candidate in &candidates.candidates {
                if let Some(target) = &candidate.target {
                    validate_invocation_target(pool_index, "family candidate", row, pool, context, target)?;
                }
            }
        }
        for (row, family) in pool.acquired_families.iter().enumerate() {
            for member in &family.members {
                require_semantic_callable(context, pool_index, "acquired family member", row, &member.callable)?;
            }
        }
        for (row, family) in pool.conditional_families.iter().enumerate() {
            for entry in &family.entries {
                require_semantic_declaration(context, pool_index, "conditional-family owner", row, &entry.declaring_owner)?;
                if !matches!(image.constants.get(entry.fallback_method.0 as usize), Some(ConstantRecipeV1::Method { .. })) {
                    return Err(ExecutableValidationError::InvalidSemanticProduct {
                        pool: pool_index,
                        family: "conditional family",
                        row,
                        detail: "fallback does not reference a method recipe".to_owned(),
                    });
                }
                validate_call_environment_index(pool_index, row, pool, entry.call_environment.map(|id| id.0), "conditional family")?;
            }
        }
        for (row, invocation) in pool.trait_invocations.iter().enumerate() {
            if !context.has_semantic_implementation(&invocation.source_impl) {
                return Err(ExecutableValidationError::UnknownSemanticIdentity {
                    pool: pool_index,
                    family: "trait invocation implementation",
                    row,
                });
            }
            validate_trait_selection(pool_index, "trait invocation selection", row, context, &invocation.selection)?;
            validate_trait_requirement(pool_index, "trait invocation requirement", row, context, &invocation.requirement)?;
            if invocation.selection_is_trait_default != trait_selection_identity_proves_default(invocation) {
                return Err(ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family: "trait invocation",
                    row,
                    detail: "trait-default execution mode disagrees with stable selected-callable identity".to_owned(),
                });
            }
            let mut requirement_slots = BTreeSet::new();
            for slot in &invocation.requirement_slots {
                validate_trait_requirement(pool_index, "trait requirement slot", row, context, &slot.requirement)?;
                if !requirement_slots.insert(slot.slot) {
                    return Err(ExecutableValidationError::InvalidSemanticProduct {
                        pool: pool_index,
                        family: "trait invocation",
                        row,
                        detail: format!("requirement slot {} is duplicated", slot.slot),
                    });
                }
            }
            if !invocation
                .requirement_slots
                .iter()
                .any(|slot| slot.slot == invocation.requirement_slot && slot.requirement == invocation.requirement)
            {
                return Err(ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family: "trait invocation",
                    row,
                    detail: "selected requirement slot does not identify the invocation requirement".to_owned(),
                });
            }
            for target in &invocation.requirement_targets {
                validate_trait_requirement(pool_index, "trait requirement target", row, context, &target.requirement)?;
                validate_trait_selection(pool_index, "trait requirement target", row, context, &target.target)?;
            }
            for antecedent in &invocation.antecedent_slots {
                validate_trait_selection(pool_index, "trait antecedent", row, context, &antecedent.target)?;
            }
            for binding in &invocation.type_bindings {
                validate_type_parameter_identity(context, pool_index, "trait invocation binding", row, &binding.parameter)?;
            }
            validate_call_environment_index(pool_index, row, pool, invocation.call_environment.map(|id| id.0), "trait invocation")?;
        }
        for (row, invocation) in pool.trait_requirement_invocations.iter().enumerate() {
            validate_trait_requirement(pool_index, "trait requirement invocation", row, context, &invocation.requirement)?;
            validate_call_environment_index(
                pool_index,
                row,
                pool,
                invocation.call_environment.map(|id| id.0),
                "trait requirement invocation",
            )?;
        }
        for (row, parameter) in pool.type_parameter_class_receivers.iter().enumerate() {
            validate_type_parameter_identity(context, pool_index, "type-parameter class receiver", row, parameter)?;
        }
        for (row, spec) in pool.proxy_creation_specs.iter().enumerate() {
            if let Some(PortableProxyCreationHandlerV1::ExactAt {
                site_parameter, arm_parameter, ..
            }) = &spec.handler
            {
                validate_type_parameter_identity(context, pool_index, "proxy-creation handler site parameter", row, site_parameter)?;
                validate_type_parameter_identity(context, pool_index, "proxy-creation handler arm parameter", row, arm_parameter)?;
            }
            if let Some(transform) = &spec.transform {
                validate_runtime_type_recipe(pool_index, "proxy creation transform", row, pool, transform)?;
            }
        }
    }
    Ok(())
}

/// Re-certify the consumed evidence against the checked call, rather than
/// accepting an arbitrary in-bounds caller slot with the same selector.
/// Source ranges locate the checked expression; lexical activation provenance
/// and its full discharged conformance key determine the authorized slot.
fn validate_proxy_handler_sites(
    image: &ExecutableImageV1,
    snapshot: &telos_semantic::SemanticSnapshot,
    proof_snapshot: &telos_semantic::SemanticSnapshot,
    activations: &[Option<PrototypeActivationProvenance>],
) -> Result<(), ExecutableValidationError> {
    use telos_semantic::checker::analysis::GenericCallConformanceSource as Source;
    use telos_semantic::generic_evidence::GenericEvidenceSlotKey;
    use telos_semantic::identity::SourceOwner;
    use telos_semantic::metadata::stable_identity::from_stable_module;

    if !image.requires_executable_schema_v33() {
        return Ok(());
    }
    let mut modules = BTreeSet::new();
    for (index, prototype) in image.prototypes.iter().enumerate() {
        if !prototype.proxy_creation_sites.is_empty() {
            modules.insert(from_stable_module(prototype_module(image, index)?).map_err(ExecutableValidationError::PackageAuthority)?);
        }
    }
    let mut sites = BTreeMap::<_, Vec<_>>::new();
    for (caller, analysis) in snapshot.executable_analyses() {
        let module = caller.owner.module();
        if !modules.contains(module) {
            continue;
        }
        for expression in analysis.expressions.values() {
            let Some(specialization) = expression.call_specialization.as_ref() else {
                continue;
            };
            if telos_semantic::core_surface::proxy_handler_surface_parameter(&specialization.callable).is_none()
                && crate::modules::semantic_lowering::proxy_creation_evidence_parameter(&specialization.callable).is_none()
            {
                continue;
            }
            sites
                .entry((module.clone(), expression.range.start as u64, expression.range.end as u64))
                .or_default()
                .push((caller, analysis, specialization));
        }
    }
    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        if prototype.proxy_creation_sites.is_empty() {
            continue;
        }
        let module = from_stable_module(prototype_module(image, prototype_index)?).map_err(ExecutableValidationError::PackageAuthority)?;
        let lexical = activations
            .get(prototype_index)
            .and_then(Option::as_ref)
            .map(|activation| &activation.conformance_caller);
        let pool = &image.semantic_pools[prototype.semantics.0 as usize];
        for site in &prototype.proxy_creation_sites {
            let instruction = site.instruction as usize;
            let invalid = |detail: &str| ExecutableValidationError::InvalidInstruction {
                prototype: prototype_index,
                instruction,
                operand: "proxy handler evidence",
                detail: detail.to_owned(),
            };
            let spec = pool
                .proxy_creation_specs
                .get(site.spec as usize)
                .ok_or_else(|| invalid("missing proxy creation spec"))?;
            let wrapper_filter = match &spec.handler {
                Some(PortableProxyCreationHandlerV1::ExactAt { wrapper, .. }) | Some(PortableProxyCreationHandlerV1::ForwardedAt { wrapper, .. }) => {
                    Some(wrapper)
                }
                Some(_) => return Err(invalid("legacy coordinate-free handler")),
                None => None,
            };
            let span = prototype.spans.get(instruction).ok_or_else(|| invalid("missing source span"))?;
            let candidates = sites
                .get(&(module.clone(), span.start, span.end))
                .ok_or_else(|| invalid("no checked proxy creation at this site"))?;
            let mut matching = candidates.iter().filter(|(caller, analysis, checked)| {
                wrapper_filter.is_none_or(|wrapper| to_stable_callable(&checked.callable) == *wrapper)
                    && match lexical {
                        Some(ProvenanceFact::Exact(Some(owner))) => to_stable_callable(caller) == *owner,
                        Some(ProvenanceFact::Exact(None)) => {
                            matches!(&analysis.body_source_owner, Some(SourceOwner::Module(source)) if *source == module)
                                || caller.try_declaration_owner().is_some_and(|owner| owner.name.as_ref() == "<main>")
                        }
                        _ => false,
                    }
            });
            let (caller, _, checked) = matching.next().ok_or_else(|| invalid("proxy creation has no checked lexical authority"))?;
            if matching.next().is_some() {
                return Err(invalid("ambiguous checked proxy creation"));
            }
            let expected_selectors = crate::modules::semantic_lowering::project_proxy_creation_selectors(checked, &snapshot.store);
            let actual_selectors = spec.selectors.as_ref().map(|items| items.iter().map(String::as_str).collect::<Vec<_>>());
            let expected_selector_strs = expected_selectors.as_ref().map(|items| items.iter().map(|s| &**s).collect::<Vec<_>>());
            if actual_selectors != expected_selector_strs {
                return Err(invalid("proxy creation selector scope disagrees with the checked source surface"));
            }
            let expected_identity = crate::modules::semantic_lowering::proxy_argument_map_argument(&snapshot.store, checked)
                .is_some_and(|ty| telos_semantic::types::projection::is_identity_type_map(&snapshot.store, ty));
            use telos_compiler_artifact::executable::semantic::PortableProxyDeliveryV1;
            let route = match &spec.delivery {
                PortableProxyDeliveryV1::FinalRoute { callable } => Some(callable),
                _ => None,
            };
            if proof_snapshot.proxy_final_route(checked).as_ref().map(to_stable_callable).as_ref() != route {
                return Err(invalid("proxy final route disagrees with the checked source capability"));
            }
            if matches!(spec.delivery, PortableProxyDeliveryV1::IdentityArgumentMap) != expected_identity {
                return Err(invalid("proxy creation argument-map identity flag disagrees with the checked call"));
            }
            let expected_transform = crate::modules::semantic_lowering::proxy_transform_argument(&snapshot.store, checked);
            match (&spec.transform, expected_transform) {
                (Some(transform), Some(expected_ty)) => {
                    let expected_is_template = telos_semantic::checker::associated::contains_any_type_parameter(&snapshot.store, expected_ty);
                    let (ty_id, actual_is_template) = match transform {
                        PortableRuntimeTypeRecipeV1::Closed { ty } => (ty, false),
                        PortableRuntimeTypeRecipeV1::Template { ty } => (ty, true),
                    };
                    if actual_is_template != expected_is_template {
                        return Err(invalid("proxy creation transform recipe kind disagrees with checked transform type argument"));
                    }
                    let mut exporter = telos_semantic::metadata::export::MetadataExporter::new(
                        &snapshot.store,
                        None,
                        None,
                        None,
                        telos_type_meta::header::MetadataProfile::RuntimePublic,
                    );
                    let expected_digest = super::semantic::stable_type_digest(
                        exporter
                            .type_fingerprint(expected_ty)
                            .map_err(|_| invalid("checked transform type argument has no portable fingerprint"))?,
                    );
                    if !matches!(
                        pool.type_recipes.get(ty_id.0 as usize),
                        Some(PortableTypeRecipeV1::Canonical { digest }) if *digest == expected_digest
                    ) {
                        return Err(invalid("proxy creation transform recipe disagrees with checked transform type argument"));
                    }
                }
                (Some(_), None) => return Err(invalid("proxy creation transform recipe has no checked transform type argument")),
                (None, _) => {}
            }
            let Some(handler) = &spec.handler else { continue };
            let (kind, _wrapper, evidence_slot, exact_invocation) = match handler {
                PortableProxyCreationHandlerV1::ExactAt {
                    kind,
                    wrapper,
                    evidence_slot,
                    handler_invocation,
                    ..
                } => (kind, wrapper, *evidence_slot, Some(*handler_invocation)),
                PortableProxyCreationHandlerV1::ForwardedAt { kind, wrapper, evidence_slot } => (kind, wrapper, *evidence_slot, None),
                _ => return Err(invalid("legacy coordinate-free handler")),
            };
            let kind = match kind {
                telos_compiler_artifact::executable::semantic::PortableInterceptionHandlerKindV1::Interceptor => {
                    crate::modules::semantic_lowering::InterceptionHandlerKind::Interceptor
                }
                telos_compiler_artifact::executable::semantic::PortableInterceptionHandlerKindV1::Transformer => {
                    crate::modules::semantic_lowering::InterceptionHandlerKind::Transformer
                }
            };
            let (_, requirement) = crate::modules::semantic_lowering::canonical_proxy_handler_coordinate(proof_snapshot, kind)
                .map_err(|_| invalid("canonical handler obligation unavailable"))?;
            let mut bindings = checked
                .conformances
                .iter()
                .filter(|binding| binding.callee_conformance.trait_ref.declaration == requirement.owner);
            let binding = bindings.next().ok_or_else(|| invalid("checked call lacks the handler obligation"))?;
            if bindings.next().is_some() {
                return Err(invalid("checked call carries ambiguous handler obligations"));
            }
            let Some(PortableInstructionV1::InvokeSpecialized { operand2, .. }) = prototype.code.get(instruction) else {
                return Err(invalid("handler has no specialized call environment"));
            };
            let environment = pool
                .call_environments
                .get(*operand2 as usize)
                .ok_or_else(|| invalid("missing call environment"))?;
            let slot = environment
                .conformance_slots
                .get(usize::from(evidence_slot))
                .ok_or_else(|| invalid("missing handler slot"))?;
            match &binding.source {
                Source::Forwarded { caller_conformance } => {
                    if exact_invocation.is_some() {
                        return Err(invalid("forwarded proof cannot certify an exact handler record"));
                    }
                    let evidence = crate::modules::compile::callable_generic_evidence(proof_snapshot, caller)
                        .map_err(|_| invalid("caller evidence layout unavailable"))?;
                    let key = GenericEvidenceSlotKey::new(caller_conformance.clone(), requirement.clone());
                    let expected = crate::modules::semantic_lowering::caller_evidence_slot_for(&evidence, caller, &key, proof_snapshot)
                        .ok_or_else(|| invalid("checked handler proposition has no caller evidence coordinate"))?;
                    if !matches!(slot, PortableConformanceSlotV1::Forwarded { slot } if *slot == expected) {
                        return Err(invalid("forwarded handler slot disagrees with checked subject and trait arguments"));
                    }
                }
                Source::Exact { evidence } => {
                    let selected = evidence
                        .requirements
                        .get(&requirement)
                        .and_then(telos_semantic::trait_dispatch::selected_callable)
                        .ok_or_else(|| invalid("checked handler conformance has no selected callable"))?;
                    let expected = to_stable_callable(&selected);
                    let invocation = exact_invocation
                        .and_then(|index| pool.trait_invocations.get(index as usize))
                        .ok_or_else(|| invalid("exact proof lacks its invocation record"))?;
                    if invocation.source_impl != to_stable_impl(&evidence.source_impl)
                        || !matches!(&invocation.selection, PortableTraitSelectionTargetV1::Callable { callable } if *callable == expected)
                        || !matches!(slot, PortableConformanceSlotV1::Selection { callable, .. } | PortableConformanceSlotV1::DerivedConditional { callable, .. } if *callable == expected)
                    {
                        return Err(invalid("exact handler selection disagrees with the checked conformance"));
                    }
                }
                Source::Derived { evidence } => {
                    let selected = evidence
                        .requirements()
                        .get(&requirement)
                        .and_then(telos_semantic::trait_dispatch::selected_callable)
                        .ok_or_else(|| invalid("checked derived handler conformance has no selected callable"))?;
                    let expected = to_stable_callable(&selected);
                    if exact_invocation.is_some() || !matches!(slot, PortableConformanceSlotV1::DerivedConditional { callable, .. } if *callable == expected) {
                        return Err(invalid("derived handler selection disagrees with the checked conformance"));
                    }
                }
                Source::CompilerDerived { .. } => return Err(invalid("compiler-derived obligation cannot supply an interception handler")),
            }
        }
    }
    Ok(())
}

/// Shared semantic admission for package and formal executable images.
/// Structural validation ties each creation row to its call-entry recipe;
/// this check ties the coordinate to the canonical wrapper obligation.
fn validate_proxy_handler_coordinates(image: &ExecutableImageV1, snapshot: &telos_semantic::SemanticSnapshot) -> Result<(), ExecutableValidationError> {
    for (pool_index, pool) in image.semantic_pools.iter().enumerate() {
        use telos_compiler_artifact::executable::semantic::PortableInterceptionHandlerKindV1;
        for (row, spec) in pool.proxy_creation_specs.iter().enumerate() {
            if let Some(handler) = &spec.handler {
                use crate::modules::semantic_lowering::InterceptionHandlerKind;
                let invalid = |detail: String| ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family: "proxy creation spec",
                    row,
                    detail,
                };
                let (kind, wrapper, evidence_slot) = match handler {
                    PortableProxyCreationHandlerV1::ExactAt {
                        kind, wrapper, evidence_slot, ..
                    }
                    | PortableProxyCreationHandlerV1::ForwardedAt { kind, wrapper, evidence_slot } => (kind, wrapper, evidence_slot),
                    _ => return Err(invalid("legacy handler has no canonical evidence coordinate; rebuild artifact".into())),
                };
                let kind = match kind {
                    PortableInterceptionHandlerKindV1::Interceptor => InterceptionHandlerKind::Interceptor,
                    PortableInterceptionHandlerKindV1::Transformer => InterceptionHandlerKind::Transformer,
                };
                let (expected, requirement) =
                    crate::modules::semantic_lowering::canonical_proxy_handler_coordinate(snapshot, kind).map_err(|error| invalid(error.to_string()))?;
                if expected.wrapper != *wrapper || expected.slot != *evidence_slot {
                    return Err(invalid("proxy handler coordinate does not match the canonical wrapper layout".into()));
                }
                if let PortableProxyCreationHandlerV1::ExactAt {
                    handler_invocation,
                    site_parameter,
                    arm_parameter,
                    ..
                } = handler
                {
                    let invocation = pool
                        .trait_invocations
                        .get(*handler_invocation as usize)
                        .ok_or_else(|| invalid(format!("handler invocation {handler_invocation} is out of bounds")))?;
                    if invocation.requirement.owner != to_stable_declaration(&requirement.owner)
                        || invocation.requirement.selector != requirement.selector.encode()
                        || invocation.requirement.side != StableDispatchSide::Instance
                    {
                        return Err(invalid("proxy handler invocation names a different requirement".into()));
                    }
                    let PortableTraitSelectionTargetV1::Callable { callable } = &invocation.selection else {
                        return Err(invalid("proxy handler does not select a callable".into()));
                    };
                    let owns = |parameter: &PortableTypeParameterRefV1, index| {
                        parameter.index == index && matches!(&parameter.owner, PortableTypeParameterOwnerV1::Callable { owner } if owner == callable)
                    };
                    if !owns(site_parameter, 0) || !owns(arm_parameter, 1) {
                        return Err(invalid("proxy handler Site/Arm roles do not belong to the selected callable".into()));
                    }
                }
            }
        }
    }
    Ok(())
}

fn validate_type_parameter_identity(
    context: &ExecutableValidationContext<'_>,
    pool: usize,
    family: &'static str,
    row: usize,
    parameter: &PortableTypeParameterRefV1,
) -> Result<(), ExecutableValidationError> {
    let owner = match &parameter.owner {
        PortableTypeParameterOwnerV1::Declaration { owner } => StableTypeParameterOwnerRef::Declaration(owner.clone()),
        PortableTypeParameterOwnerV1::Callable { owner } => StableTypeParameterOwnerRef::Callable(owner.clone()),
        PortableTypeParameterOwnerV1::Implementation { owner } => StableTypeParameterOwnerRef::Impl(owner.clone()),
    };
    let stable = StableTypeParameterRef { owner, index: parameter.index };
    if !context.has_semantic_type_parameter(&stable) {
        return Err(ExecutableValidationError::UnknownSemanticIdentity { pool, family, row });
    }
    Ok(())
}

fn require_semantic_declaration(
    context: &ExecutableValidationContext<'_>,
    pool: usize,
    family: &'static str,
    row: usize,
    declaration: &StableDeclarationRef,
) -> Result<(), ExecutableValidationError> {
    if !context.has_semantic_declaration(declaration) {
        return Err(ExecutableValidationError::UnknownSemanticIdentity { pool, family, row });
    }
    Ok(())
}

fn require_semantic_callable(
    context: &ExecutableValidationContext<'_>,
    pool: usize,
    family: &'static str,
    row: usize,
    callable: &StableCallableRef,
) -> Result<(), ExecutableValidationError> {
    if !context.has_semantic_module(callable_module(callable)) || !context.has_semantic_callable(callable) {
        return Err(ExecutableValidationError::UnknownSemanticIdentity { pool, family, row });
    }
    Ok(())
}

fn require_semantic_variant(
    context: &ExecutableValidationContext<'_>,
    pool: usize,
    family: &'static str,
    row: usize,
    variant: &StableVariantRef,
) -> Result<(), ExecutableValidationError> {
    if !context.has_semantic_variant(variant) {
        return Err(ExecutableValidationError::UnknownSemanticIdentity { pool, family, row });
    }
    Ok(())
}

fn validate_trait_requirement(
    pool: usize,
    family: &'static str,
    row: usize,
    context: &ExecutableValidationContext<'_>,
    requirement: &PortableTraitRequirementV1,
) -> Result<(), ExecutableValidationError> {
    let callable = StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(requirement.owner.clone()),
        side: requirement.side,
        selector: requirement.selector.clone().into_boxed_str(),
    };
    if !context.has_semantic_module(&requirement.owner.module) || !context.trait_requirements.contains(&callable) {
        return Err(ExecutableValidationError::UnknownSemanticIdentity { pool, family, row });
    }
    Ok(())
}

fn validate_trait_selection(
    pool: usize,
    family: &'static str,
    row: usize,
    context: &ExecutableValidationContext<'_>,
    selection: &PortableTraitSelectionTargetV1,
) -> Result<(), ExecutableValidationError> {
    match selection {
        PortableTraitSelectionTargetV1::Callable { callable } => require_semantic_callable(context, pool, family, row, callable),
        PortableTraitSelectionTargetV1::DataComponent { component, .. } => {
            let stable = StableDataComponentRef {
                owner: component.owner.clone(),
                index: component.index,
            };
            if context.has_semantic_data_component(&stable) {
                Ok(())
            } else {
                Err(ExecutableValidationError::UnknownSemanticIdentity { pool, family, row })
            }
        }
    }
}

fn validate_invocation_target(
    pool_index: usize,
    family: &'static str,
    row: usize,
    pool: &PortableSemanticPoolV1,
    context: &ExecutableValidationContext<'_>,
    target: &PortableInvocationTargetV1,
) -> Result<(), ExecutableValidationError> {
    match target {
        PortableInvocationTargetV1::Behavioral { lookup_owner, callable, .. } => {
            require_semantic_declaration(context, pool_index, family, row, lookup_owner)?;
            require_semantic_callable(context, pool_index, family, row, callable)
        }
        PortableInvocationTargetV1::VariantConstructor { variant } => require_semantic_variant(context, pool_index, family, row, variant),
        PortableInvocationTargetV1::DataConstructor { constructor, construction } => {
            validate_data_construction_reference(pool_index, family, row, pool, context, constructor, *construction)
        }
        PortableInvocationTargetV1::DataComponent { component } => validate_data_component_reference(pool_index, family, row, context, component),
        PortableInvocationTargetV1::Intrinsic { callable, intrinsic } => {
            if (*intrinsic as usize) >= telos_semantic::console_intrinsic::ConsoleIntrinsicId::ALL.len() {
                return Err(ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family,
                    row,
                    detail: format!("invalid console intrinsic tag {intrinsic}"),
                });
            }
            require_semantic_callable(context, pool_index, family, row, callable)
        }
    }
}

fn validate_family_target(
    pool_index: usize,
    family: &'static str,
    row: usize,
    pool: &PortableSemanticPoolV1,
    context: &ExecutableValidationContext<'_>,
    target: &PortableFamilyTargetV1,
) -> Result<(), ExecutableValidationError> {
    match target {
        PortableFamilyTargetV1::Singleton { variant } | PortableFamilyTargetV1::VariantConstructor { variant } => {
            require_semantic_variant(context, pool_index, family, row, variant)
        }
        PortableFamilyTargetV1::SpecializedSingleton { variant, construction }
        | PortableFamilyTargetV1::SpecializedVariantConstructor { variant, construction } => {
            require_semantic_variant(context, pool_index, family, row, variant)?;
            let spec = pool
                .variant_constructions
                .get(*construction as usize)
                .ok_or_else(|| ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family,
                    row,
                    detail: "missing family variant construction".into(),
                })?;
            if &spec.variant != variant || (matches!(target, PortableFamilyTargetV1::SpecializedSingleton { .. }) && spec.arity != 0) {
                return Err(ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family,
                    row,
                    detail: "family variant construction identity or singleton arity mismatch".into(),
                });
            }
            validate_runtime_type_recipe(pool_index, family, row, pool, &spec.type_recipe)
        }
        PortableFamilyTargetV1::Behavioral { target } => validate_invocation_target(pool_index, family, row, pool, context, target),
        PortableFamilyTargetV1::DataConstructor { constructor, construction } => {
            validate_data_construction_reference(pool_index, family, row, pool, context, constructor, *construction)
        }
        PortableFamilyTargetV1::DataComponent { component } => validate_data_component_reference(pool_index, family, row, context, component),
    }
}

fn validate_data_component_reference(
    pool_index: usize,
    family: &'static str,
    row: usize,
    context: &ExecutableValidationContext<'_>,
    component: &telos_compiler_artifact::executable::semantic::PortableDataComponentRefV1,
) -> Result<(), ExecutableValidationError> {
    if !context.data_declarations.contains(&component.owner) {
        return Err(ExecutableValidationError::UnknownSemanticIdentity { pool: pool_index, family, row });
    }
    Ok(())
}

fn validate_data_construction_reference(
    pool_index: usize,
    family: &'static str,
    row: usize,
    pool: &PortableSemanticPoolV1,
    context: &ExecutableValidationContext<'_>,
    constructor: &StableDeclarationRef,
    construction: u32,
) -> Result<(), ExecutableValidationError> {
    if !context.data_declarations.contains(constructor) {
        return Err(ExecutableValidationError::UnknownSemanticIdentity { pool: pool_index, family, row });
    }
    if pool
        .data_constructions
        .get(construction as usize)
        .is_none_or(|recipe| &recipe.constructor != constructor)
    {
        return Err(ExecutableValidationError::InvalidSemanticProduct {
            pool: pool_index,
            family,
            row,
            detail: format!("construction index {construction} does not describe {constructor:?}"),
        });
    }
    Ok(())
}

fn trait_selection_identity_proves_default(invocation: &telos_compiler_artifact::executable::semantic::PortableTraitInvocationV1) -> bool {
    match &invocation.selection {
        PortableTraitSelectionTargetV1::Callable { callable } => {
            matches!(
                &callable.owner,
                StableCallableOwnerRef::Declaration(owner)
                    if owner == &invocation.requirement.owner
                        && callable.selector.as_ref() == invocation.requirement.selector
                        && callable.side == invocation.requirement.side
            )
        }
        PortableTraitSelectionTargetV1::DataComponent { .. } => false,
    }
}

fn validate_runtime_intrinsic_sites(
    image: &ExecutableImageV1,
    context: &ExecutableValidationContext<'_>,
    pool_index: usize,
    pool: &PortableSemanticPoolV1,
) -> Result<(), ExecutableValidationError> {
    use super::semantic_materialize::{
        materialize_runtime_intrinsic_callable, runtime_intrinsic_authority, runtime_intrinsic_coverage, runtime_intrinsic_operation,
        runtime_representation_proof,
    };
    use telos_common::runtime_intrinsic::{
        RuntimeIntrinsicAuthoritySpec, RuntimeIntrinsicOperation, RuntimeRepresentationGuaranteeBasis, RuntimeRepresentationProof,
    };

    if pool.runtime_intrinsics.is_empty() {
        return Ok(());
    }
    let registry = telos_semantic::runtime_intrinsic::RuntimeIntrinsicRegistry::canonical();
    let fail = |row: usize, detail: String| ExecutableValidationError::InvalidSemanticProduct {
        pool: pool_index,
        family: "runtime intrinsic site",
        row,
        detail,
    };
    for (row, site) in pool.runtime_intrinsics.iter().enumerate() {
        let operation = runtime_intrinsic_operation(&site.operation);
        let representation = runtime_representation_proof(&site.representation);
        let authority = runtime_intrinsic_authority(&site.authority);
        let coverage = runtime_intrinsic_coverage(&site.coverage);

        // Rule 6: stable callable must exist in formal P7 authority.
        if !context.has_semantic_callable(&site.callable) {
            return Err(ExecutableValidationError::UnknownSemanticIdentity {
                pool: pool_index,
                family: "runtime intrinsic callable",
                row,
            });
        }
        let callable = materialize_runtime_intrinsic_callable(&site.callable).map_err(|detail| fail(row, detail))?;

        // Rule 7 & 9: callable must be an exact canonical callable in the runtime-intrinsic registry.
        let Some(binding) = registry.binding_for_callable(&callable) else {
            return Err(fail(
                row,
                format!("callable {:?} is not registered in the canonical runtime-intrinsic registry", callable),
            ));
        };

        // Rule 1 & 13: operation must match the canonical binding.
        if binding.operation != operation {
            return Err(fail(
                row,
                format!(
                    "site operation {:?} disagrees with canonical binding operation {:?}",
                    operation, binding.operation
                ),
            ));
        }

        // Rule 2: physical fast shape must be legal for the exact callable binding.
        let shape = representation.shape();
        if !binding.supports_shape(shape) {
            return Err(fail(
                row,
                format!("shape {:?} is not supported by canonical binding for {:?}", shape, operation),
            ));
        }

        // Rule 3 & 4: Guaranteed proof must carry a valid basis independently verified by the binding.
        if let RuntimeRepresentationProof::Guaranteed {
            shape: guaranteed_shape,
            basis,
        } = representation
        {
            match basis {
                RuntimeRepresentationGuaranteeBasis::CanonicalDomain => {
                    if !binding.proves_canonical_domain(guaranteed_shape) {
                        return Err(fail(
                            row,
                            format!(
                                "CanonicalDomain guarantee for {:?} rejected: canonical binding domain is {:?}",
                                guaranteed_shape, binding.domain_representation
                            ),
                        ));
                    }
                }
            }
        }

        // Rule 5, 17, 18: exact (binding, shape, coverage) must resolve to a trusted execution-lane contract.
        if registry.execution_lane_contract(binding, shape, coverage).is_none() {
            return Err(fail(
                row,
                format!("no trusted execution-lane contract exists for ({:?}, {:?}, {:?})", operation, shape, coverage),
            ));
        }

        // Rule 16: bilateral orientation is valid only for bilateral operations.
        if site.orientation.is_some() {
            let bilateral_op = matches!(
                operation,
                RuntimeIntrinsicOperation::NumberAdd
                    | RuntimeIntrinsicOperation::NumberSub
                    | RuntimeIntrinsicOperation::NumberMul
                    | RuntimeIntrinsicOperation::NumberFloorDiv
                    | RuntimeIntrinsicOperation::NumberMod
                    | RuntimeIntrinsicOperation::NumberLess
                    | RuntimeIntrinsicOperation::NumberLessEqual
                    | RuntimeIntrinsicOperation::NumberGreater
                    | RuntimeIntrinsicOperation::NumberGreaterEqual
                    | RuntimeIntrinsicOperation::NumberCompare
            );
            if !bilateral_op {
                return Err(fail(row, format!("bilateral orientation is not semantically meaningful for {:?}", operation)));
            }
        }

        // Rules 8–14: ExactCallable native anchor validation (exact PrimitiveKey including typed arm).
        match authority {
            RuntimeIntrinsicAuthoritySpec::ExactCallable => {
                let Some(anchor_id) = site.native_anchor else {
                    return Err(fail(row, "ExactCallable native runtime-intrinsic site is missing native_anchor".to_owned()));
                };
                let Some(anchor) = image.native_anchors.get(anchor_id.0 as usize) else {
                    return Err(fail(
                        row,
                        format!("native anchor {} is out of bounds (len {})", anchor_id.0, image.native_anchors.len()),
                    ));
                };
                let Some(catalog_record) = telos_native_surface::NATIVE_SURFACE_CATALOG
                    .iter()
                    .find(|record| crate::native::primitive_binding_key(record.surface.key) == anchor.binding_key)
                else {
                    return Err(fail(
                        row,
                        format!("native anchor '{}' does not match any canonical native primitive", anchor.binding_key),
                    ));
                };
                let anchor_key = catalog_record.surface.key;
                if binding.native_key != Some(anchor_key) {
                    return Err(fail(
                        row,
                        format!(
                            "native anchor key {:?} disagrees with canonical binding key {:?}",
                            anchor_key, binding.native_key
                        ),
                    ));
                }
                if catalog_record.runtime_intrinsic() != Some(operation) {
                    return Err(fail(
                        row,
                        format!(
                            "native anchor '{}' maps to {:?}, disagreeing with site operation {:?}",
                            anchor.binding_key,
                            catalog_record.runtime_intrinsic(),
                            operation
                        ),
                    ));
                }
                // Cross-check anchor owner/side/selector against the stable callable ref.
                let callable_matches_anchor = matches!(
                    &site.callable.owner,
                    StableCallableOwnerRef::Declaration(decl)
                        if decl == &anchor.owner.declaration
                            && site.callable.side == anchor.owner.side
                            && callable.selector.encode() == anchor.signature.selector
                );
                if !callable_matches_anchor {
                    return Err(fail(
                        row,
                        format!(
                            "stable callable {:?} disagrees with native anchor owner {:?} / selector '{}'",
                            site.callable, anchor.owner, anchor.signature.selector
                        ),
                    ));
                }
            }
            RuntimeIntrinsicAuthoritySpec::CertifiedWrapper => {
                return Err(fail(
                    row,
                    "Universe-owned CertifiedWrapper runtime-intrinsic sites are not yet supported".to_owned(),
                ));
            }
        }
    }
    Ok(())
}

/// Validates runtime-intrinsic semantic pool rows and instruction operands on a
/// package executable image (`opt.artifact.artifact-validation-and-parity`). Package executables do not own Universe
/// `native_anchors`; instead, every `ExactCallable` site must leave
/// `native_anchor` absent and agree with P7 callable authority in
/// `proof_snapshot`, `RuntimeIntrinsicRegistry::canonical()`,
/// `NATIVE_SURFACE_CATALOG`, and the Universe prefix `native_anchors`.
fn validate_package_runtime_intrinsics(
    image: &ExecutableImageV1,
    prefixes: &[&ExecutableImageV1],
    proof_snapshot: &telos_semantic::SemanticSnapshot,
    wrapper_authority: Option<AuthenticatedWrapperAuthority<'_>>,
) -> Result<(), ExecutableValidationError> {
    use super::semantic_materialize::{
        materialize_runtime_intrinsic_callable, runtime_intrinsic_authority, runtime_intrinsic_coverage, runtime_intrinsic_operation,
        runtime_representation_proof,
    };
    use telos_common::runtime_intrinsic::{
        RuntimeIntrinsicAuthoritySpec, RuntimeIntrinsicOperation, RuntimeRepresentationGuaranteeBasis, RuntimeRepresentationProof,
    };
    use telos_compiler_artifact::executable::semantic::PortableRuntimeIntrinsicAuthorityV1;
    use telos_type_meta::identity::StableCallableOwnerRef;

    let has_any_sites = image
        .semantic_pools
        .iter()
        .any(|pool| !pool.runtime_intrinsics.is_empty() || !pool.runtime_intrinsic_wrapper_certificates.is_empty());
    let has_any_instrs = image.prototypes.iter().any(|prototype| {
        prototype.code.iter().any(|instruction| {
            matches!(
                instruction,
                PortableInstructionV1::TryRuntimeIntrinsic { .. } | PortableInstructionV1::RuntimeIntrinsic { .. }
            )
        })
    });
    if !has_any_sites && !has_any_instrs {
        return Ok(());
    }

    let registry = telos_semantic::runtime_intrinsic::RuntimeIntrinsicRegistry::canonical();
    for (pool_index, pool) in image.semantic_pools.iter().enumerate() {
        let fail = |row: usize, detail: String| ExecutableValidationError::InvalidSemanticProduct {
            pool: pool_index,
            family: "runtime intrinsic site",
            row,
            detail,
        };
        for (cert_row, cert) in pool.runtime_intrinsic_wrapper_certificates.iter().enumerate() {
            let Some(auth) = wrapper_authority else {
                return Err(ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family: "runtime intrinsic wrapper certificate",
                    row: cert_row,
                    detail: "package wrapper certificate requires authenticated Universe wrapper authority".to_owned(),
                });
            };
            if auth.verify(cert).is_none() {
                return Err(ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family: "runtime intrinsic wrapper certificate",
                    row: cert_row,
                    detail: "wrapper certificate failed authenticated Universe verification".to_owned(),
                });
            }
        }
        for (row, site) in pool.runtime_intrinsics.iter().enumerate() {
            let operation = runtime_intrinsic_operation(&site.operation);
            let representation = runtime_representation_proof(&site.representation);
            let authority = runtime_intrinsic_authority(&site.authority);
            let coverage = runtime_intrinsic_coverage(&site.coverage);

            let callable = materialize_runtime_intrinsic_callable(&site.callable).map_err(|detail| fail(row, detail))?;
            let (binding, cert_evidence) = match (&site.authority, authority) {
                (PortableRuntimeIntrinsicAuthorityV1::ExactCallable, RuntimeIntrinsicAuthoritySpec::ExactCallable) => {
                    let in_p7_authority = proof_snapshot.callable_signatures.get(&callable).is_some() || registry.binding_for_callable(&callable).is_some();
                    if !in_p7_authority {
                        return Err(ExecutableValidationError::UnknownSemanticIdentity {
                            pool: pool_index,
                            family: "runtime intrinsic callable",
                            row,
                        });
                    }
                    let Some(binding) = registry.binding_for_callable(&callable) else {
                        return Err(fail(
                            row,
                            format!("callable {:?} is not registered in the canonical runtime-intrinsic registry", callable),
                        ));
                    };
                    (binding, None)
                }
                (PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper { certificate }, RuntimeIntrinsicAuthoritySpec::CertifiedWrapper) => {
                    let Some(cert) = pool.runtime_intrinsic_wrapper_certificates.get(certificate.0 as usize) else {
                        return Err(fail(row, format!("wrapper certificate {} is out of bounds", certificate.0)));
                    };
                    if cert.callable != site.callable {
                        return Err(fail(
                            row,
                            "CertifiedWrapper site callable disagrees with certificate wrapper callable".to_owned(),
                        ));
                    }
                    if runtime_intrinsic_operation(&cert.operation) != operation {
                        return Err(fail(row, "CertifiedWrapper site operation disagrees with certificate operation".to_owned()));
                    }
                    let Some(auth) = wrapper_authority else {
                        return Err(fail(row, "CertifiedWrapper site requires authenticated Universe wrapper authority".to_owned()));
                    };
                    let Some(evidence) = auth.verify(cert) else {
                        return Err(fail(row, "CertifiedWrapper certificate failed authenticated Universe verification".to_owned()));
                    };
                    if !representation.is_guarded() {
                        return Err(fail(row, "CertifiedWrapper site must use a Guarded representation proof".to_owned()));
                    }
                    if representation.shape() != evidence.shape {
                        return Err(fail(
                            row,
                            format!(
                                "CertifiedWrapper shape {:?} disagrees with verified wrapper shape {:?}",
                                representation.shape(),
                                evidence.shape
                            ),
                        ));
                    }
                    let delegated = materialize_runtime_intrinsic_callable(&cert.delegated_callable).map_err(|detail| fail(row, detail))?;
                    let Some(binding) = registry.binding_for_callable(&delegated) else {
                        return Err(fail(
                            row,
                            format!(
                                "CertifiedWrapper delegated callable {:?} is not registered in the canonical runtime-intrinsic registry",
                                delegated
                            ),
                        ));
                    };
                    (binding, Some((evidence, delegated)))
                }
                _ => unreachable!("authority enum conversion must stay consistent"),
            };
            if binding.operation != operation {
                return Err(fail(
                    row,
                    format!(
                        "site operation {:?} disagrees with canonical binding operation {:?}",
                        operation, binding.operation
                    ),
                ));
            }
            let shape = representation.shape();
            if !binding.supports_shape(shape) {
                return Err(fail(
                    row,
                    format!("shape {:?} is not supported by canonical binding for {:?}", shape, operation),
                ));
            }
            if let RuntimeRepresentationProof::Guaranteed {
                shape: guaranteed_shape,
                basis,
            } = representation
            {
                match basis {
                    RuntimeRepresentationGuaranteeBasis::CanonicalDomain => {
                        if !binding.proves_canonical_domain(guaranteed_shape) {
                            return Err(fail(
                                row,
                                format!(
                                    "CanonicalDomain guarantee for {:?} rejected: canonical binding domain is {:?}",
                                    guaranteed_shape, binding.domain_representation
                                ),
                            ));
                        }
                    }
                }
            }
            if registry.execution_lane_contract(binding, shape, coverage).is_none() {
                return Err(fail(
                    row,
                    format!("no trusted execution-lane contract exists for ({:?}, {:?}, {:?})", operation, shape, coverage),
                ));
            }
            if site.orientation.is_some() {
                let bilateral_op = matches!(
                    operation,
                    RuntimeIntrinsicOperation::NumberAdd
                        | RuntimeIntrinsicOperation::NumberSub
                        | RuntimeIntrinsicOperation::NumberMul
                        | RuntimeIntrinsicOperation::NumberFloorDiv
                        | RuntimeIntrinsicOperation::NumberMod
                        | RuntimeIntrinsicOperation::NumberLess
                        | RuntimeIntrinsicOperation::NumberLessEqual
                        | RuntimeIntrinsicOperation::NumberGreater
                        | RuntimeIntrinsicOperation::NumberGreaterEqual
                        | RuntimeIntrinsicOperation::NumberCompare
                );
                if !bilateral_op {
                    return Err(fail(row, format!("bilateral orientation is not semantically meaningful for {:?}", operation)));
                }
            }
            match authority {
                RuntimeIntrinsicAuthoritySpec::ExactCallable => {
                    if site.native_anchor.is_some() {
                        return Err(fail(
                            row,
                            "package runtime-intrinsic site must not carry an image-local native_anchor".to_owned(),
                        ));
                    }
                    let Some(expected_key) = binding.native_key else {
                        return Err(fail(row, format!("canonical binding for {:?} has no native PrimitiveKey", operation)));
                    };
                    let Some(catalog_record) = telos_native_surface::NATIVE_SURFACE_CATALOG
                        .iter()
                        .find(|record| record.surface.key == expected_key)
                    else {
                        return Err(fail(
                            row,
                            format!("canonical native key {:?} is absent from NATIVE_SURFACE_CATALOG", expected_key),
                        ));
                    };
                    if catalog_record.runtime_intrinsic() != Some(operation) {
                        return Err(fail(
                            row,
                            format!(
                                "native catalog record {:?} maps to {:?}, disagreeing with {:?}",
                                expected_key,
                                catalog_record.runtime_intrinsic(),
                                operation
                            ),
                        ));
                    }
                    if catalog_record.visibility() != telos_native_meta::NativeVisibility::Public {
                        return Err(fail(
                            row,
                            format!("package runtime intrinsic cannot bypass non-public native access: {:?}", expected_key),
                        ));
                    }
                    let expected_binding_key = crate::native::primitive_binding_key(expected_key);
                    // The first executable prefix is the authenticated Universe.
                    // Dependency/sibling package images cannot supply native authority.
                    let prefix_anchor = prefixes
                        .first()
                        .and_then(|universe| universe.native_anchors.iter().find(|anchor| anchor.binding_key == expected_binding_key));
                    if let Some(anchor) = prefix_anchor {
                        let callable_matches_anchor = matches!(
                            &site.callable.owner,
                            StableCallableOwnerRef::Declaration(decl)
                                if decl == &anchor.owner.declaration
                                    && site.callable.side == anchor.owner.side
                                    && callable.selector.encode() == anchor.signature.selector
                        );
                        if !callable_matches_anchor {
                            return Err(fail(
                                row,
                                format!(
                                    "stable callable {:?} disagrees with Universe native anchor owner {:?} / selector '{}'",
                                    site.callable, anchor.owner, anchor.signature.selector
                                ),
                            ));
                        }
                    } else {
                        return Err(fail(row, format!("Universe prefix is missing native anchor '{}'", expected_binding_key)));
                    }
                }
                RuntimeIntrinsicAuthoritySpec::CertifiedWrapper => {
                    if site.native_anchor.is_some() {
                        return Err(fail(
                            row,
                            "package runtime-intrinsic site must not carry an image-local native_anchor".to_owned(),
                        ));
                    }
                    let (evidence, delegated) = cert_evidence.expect("CertifiedWrapper evidence verified above");
                    let Some(expected_key) = binding.native_key else {
                        return Err(fail(row, format!("canonical binding for {:?} has no native PrimitiveKey", operation)));
                    };
                    let Some(catalog_record) = telos_native_surface::NATIVE_SURFACE_CATALOG
                        .iter()
                        .find(|record| record.surface.key == expected_key)
                    else {
                        return Err(fail(
                            row,
                            format!("canonical native key {:?} is absent from NATIVE_SURFACE_CATALOG", expected_key),
                        ));
                    };
                    if catalog_record.runtime_intrinsic() != Some(operation) {
                        return Err(fail(
                            row,
                            format!(
                                "native catalog record {:?} maps to {:?}, disagreeing with {:?}",
                                expected_key,
                                catalog_record.runtime_intrinsic(),
                                operation
                            ),
                        ));
                    }
                    let expected_binding_key = crate::native::primitive_binding_key(expected_key);
                    let prefix_anchor = prefixes
                        .first()
                        .and_then(|universe| universe.native_anchors.iter().find(|anchor| anchor.binding_key == expected_binding_key));
                    let Some(anchor) = prefix_anchor else {
                        return Err(fail(row, format!("Universe prefix is missing native anchor '{}'", expected_binding_key)));
                    };
                    let delegated_matches_anchor = matches!(
                        &evidence.delegated.owner,
                        StableCallableOwnerRef::Declaration(decl)
                            if decl == &anchor.owner.declaration
                                && evidence.delegated.side == anchor.owner.side
                                && delegated.selector.encode() == anchor.signature.selector
                    );
                    if !delegated_matches_anchor {
                        return Err(fail(
                            row,
                            format!(
                                "certified delegated callable {:?} disagrees with Universe native anchor owner {:?} / selector '{}'",
                                evidence.delegated, anchor.owner, anchor.signature.selector
                            ),
                        ));
                    }
                }
            }
        }
    }

    // Validate instruction-level RuntimeIntrinsicSite references on every package prototype.
    for (prototype_index, prototype) in image.prototypes.iter().enumerate() {
        let pool = image
            .semantic_pools
            .get(prototype.semantics.0 as usize)
            .ok_or_else(|| ExecutableValidationError::InvalidExecutableReference {
                table: "prototype semantic pools",
                index: prototype_index,
                detail: format!("semantic pool {} is absent", prototype.semantics.0),
            })?;
        for (instruction_index, instruction) in prototype.code.iter().enumerate() {
            let invalid = |detail: String| ExecutableValidationError::InvalidInstruction {
                prototype: prototype_index,
                instruction: instruction_index,
                operand: "runtime intrinsic site",
                detail,
            };
            match *instruction {
                PortableInstructionV1::TryRuntimeIntrinsic { site, operands, .. } => {
                    let Some(row) = pool.runtime_intrinsics.get(usize::from(site)) else {
                        return Err(invalid(format!("runtime intrinsic site {site} is out of bounds")));
                    };
                    let operation = runtime_intrinsic_operation(&row.operation);
                    let representation = runtime_representation_proof(&row.representation);
                    let expected_operands = operation.descriptor().operands;
                    if operands != expected_operands {
                        return Err(invalid(format!(
                            "TryRuntimeIntrinsic operand count {operands} mismatches {:?} descriptor (expected {expected_operands})",
                            operation
                        )));
                    }
                    if representation.is_guaranteed() {
                        return Err(invalid("TryRuntimeIntrinsic cannot reference a Guaranteed runtime-intrinsic site".to_owned()));
                    }
                }
                PortableInstructionV1::RuntimeIntrinsic { site, operands } => {
                    let Some(row) = pool.runtime_intrinsics.get(usize::from(site)) else {
                        return Err(invalid(format!("runtime intrinsic site {site} is out of bounds")));
                    };
                    let operation = runtime_intrinsic_operation(&row.operation);
                    let representation = runtime_representation_proof(&row.representation);
                    let expected_operands = operation.descriptor().operands;
                    if operands != expected_operands {
                        return Err(invalid(format!(
                            "RuntimeIntrinsic operand count {operands} mismatches {:?} descriptor (expected {expected_operands})",
                            operation
                        )));
                    }
                    if representation.is_guarded() {
                        return Err(invalid(
                            "unconditional RuntimeIntrinsic cannot reference a Guarded runtime-intrinsic site".to_owned(),
                        ));
                    }
                    if matches!(row.authority, PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper { .. }) {
                        return Err(invalid(
                            "unconditional RuntimeIntrinsic cannot reference a CertifiedWrapper runtime-intrinsic site".to_owned(),
                        ));
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn validate_runtime_type_recipe(
    pool_index: usize,
    family: &'static str,
    row: usize,
    pool: &PortableSemanticPoolV1,
    recipe: &PortableRuntimeTypeRecipeV1,
) -> Result<(), ExecutableValidationError> {
    let type_id = match recipe {
        PortableRuntimeTypeRecipeV1::Closed { ty } | PortableRuntimeTypeRecipeV1::Template { ty } => ty,
    };
    if type_id.0 as usize >= pool.type_recipes.len() {
        return Err(ExecutableValidationError::InvalidSemanticProduct {
            pool: pool_index,
            family,
            row,
            detail: format!("type recipe {} is absent", type_id.0),
        });
    }
    Ok(())
}

/// A checked pack has no evidence of its own, so its two names for the target
/// must agree: the VM proves `target_trait_ref` and reports `target`.
fn validate_checked_existential_pack(
    context: &ExecutableValidationContext<'_>,
    pool_index: usize,
    row: usize,
    pool: &PortableSemanticPoolV1,
    pack: &telos_compiler_artifact::executable::semantic::PortableCheckedExistentialPackV1,
) -> Result<(), ExecutableValidationError> {
    let ty = match &pack.target {
        PortableRuntimeTypeRecipeV1::Closed { ty } | PortableRuntimeTypeRecipeV1::Template { ty } => ty,
    };
    let erased = match pool.type_recipes.get(ty.0 as usize) {
        Some(PortableTypeRecipeV1::Canonical { digest }) => context.existential_type_traits.get(digest),
        _ => None,
    };
    if erased != Some(&pack.target_trait_ref) {
        return Err(ExecutableValidationError::InvalidSemanticProduct {
            pool: pool_index,
            family: "checked existential pack",
            row,
            detail: "target type is not the existential of the checked trait".to_owned(),
        });
    }
    Ok(())
}

fn validate_call_environment_index(
    pool_index: usize,
    row: usize,
    pool: &PortableSemanticPoolV1,
    call_environment: Option<u32>,
    family: &'static str,
) -> Result<(), ExecutableValidationError> {
    if call_environment.is_some_and(|index| index as usize >= pool.call_environments.len()) {
        return Err(ExecutableValidationError::InvalidSemanticProduct {
            pool: pool_index,
            family,
            row,
            detail: "call-environment reference is absent".to_owned(),
        });
    }
    Ok(())
}

fn validate_conformance_slots(
    pool_index: usize,
    row: usize,
    pool: &PortableSemanticPoolV1,
    context: &ExecutableValidationContext<'_>,
    slots: &[PortableConformanceSlotV1],
    forward_limit: Option<usize>,
) -> Result<(), ExecutableValidationError> {
    for slot in slots {
        validate_conformance_slot(pool_index, row, pool, context, slot, forward_limit)?;
    }
    Ok(())
}

fn validate_packed_requirement(
    pool_index: usize,
    row: usize,
    snapshot: Option<&telos_semantic::SemanticSnapshot>,
    invocation: &telos_compiler_artifact::executable::semantic::PortableExistentialRequirementInvocationV1,
) -> Result<(), ExecutableValidationError> {
    let family = "packed conformance slot";
    let invalid = || ExecutableValidationError::InvalidSemanticProduct {
        pool: pool_index,
        family,
        row,
        detail: "packed requirement disagrees with its checked trait view".into(),
    };
    let snapshot = snapshot.ok_or_else(invalid)?;
    let declaration = telos_semantic::metadata::stable_identity::from_stable_declaration(&invocation.trait_ref).map_err(|_| invalid())?;
    let surface = snapshot.trait_surfaces.get(&declaration).ok_or_else(invalid)?;
    let owner = telos_semantic::metadata::stable_identity::from_stable_declaration(&invocation.requirement.owner).map_err(|_| invalid())?;
    let (requirement, _) = snapshot
        .trait_surfaces
        .get(&owner)
        .ok_or_else(invalid)?
        .iter()
        .find(|(key, _)| trait_family_requirement_matches(&invocation.requirement, key))
        .ok_or_else(invalid)?;
    let view = telos_semantic::traits::TraitRef::new(declaration, Vec::new());
    let direct = crate::modules::semantic_lowering::packed_requirement(snapshot, &view, requirement)
        .is_ok_and(|expected| existential_family_invocation_matches(invocation, &expected));
    let header = || {
        surface.generic_signature.as_ref().is_some_and(|signature| {
            (0..signature.constraints.len()).any(|index| {
                crate::modules::semantic_lowering::packed_header_requirement(snapshot, &view, index, requirement)
                    .is_ok_and(|expected| existential_family_invocation_matches(invocation, &expected))
            })
        })
    };
    if !direct && !header() {
        return Err(invalid());
    }
    Ok(())
}

fn validate_conformance_slot(
    pool_index: usize,
    row: usize,
    pool: &PortableSemanticPoolV1,
    context: &ExecutableValidationContext<'_>,
    slot: &PortableConformanceSlotV1,
    forward_limit: Option<usize>,
) -> Result<(), ExecutableValidationError> {
    match slot {
        PortableConformanceSlotV1::Selection { callable, nested, .. } => {
            require_semantic_callable(context, pool_index, "conformance selection", row, callable)?;
            validate_conformance_slot_entries(pool_index, row, pool, context, nested, forward_limit)
        }
        PortableConformanceSlotV1::Packed { invocation } => {
            validate_trait_requirement(pool_index, "packed conformance slot", row, context, &invocation.requirement)?;
            validate_packed_requirement(pool_index, row, context.snapshot, invocation)
        }
        PortableConformanceSlotV1::Forwarded { slot } => {
            if forward_limit.is_some_and(|limit| *slot as usize >= limit) {
                return Err(ExecutableValidationError::InvalidSemanticProduct {
                    pool: pool_index,
                    family: "forwarded conformance slot",
                    row,
                    detail: format!("slot {slot} is outside the proven caller conformance environment"),
                });
            }
            Ok(())
        }
        PortableConformanceSlotV1::DerivedConditional {
            callable, bindings, nested, ..
        } => {
            require_semantic_callable(context, pool_index, "derived conformance selection", row, callable)?;
            for binding in bindings {
                validate_type_parameter_identity(context, pool_index, "conformance binding", row, &binding.parameter)?;
            }
            validate_conformance_slot_entries(pool_index, row, pool, context, nested, forward_limit)
        }
    }
}

fn validate_conformance_slot_entries(
    pool_index: usize,
    row: usize,
    pool: &PortableSemanticPoolV1,
    context: &ExecutableValidationContext<'_>,
    entries: &[PortableConformanceSlotEntryV1],
    forward_limit: Option<usize>,
) -> Result<(), ExecutableValidationError> {
    let mut indices = BTreeSet::new();
    for entry in entries {
        if !indices.insert(entry.slot) {
            return Err(ExecutableValidationError::InvalidSemanticProduct {
                pool: pool_index,
                family: "nested conformance slots",
                row,
                detail: format!("nested slot {} is duplicated", entry.slot),
            });
        }
        validate_conformance_slot(pool_index, row, pool, context, &entry.recipe, forward_limit)?;
    }
    Ok(())
}

fn callable_module(callable: &telos_type_meta::identity::StableCallableRef) -> &StableModuleRef {
    use telos_type_meta::identity::StableCallableOwnerRef;

    match &callable.owner {
        StableCallableOwnerRef::Declaration(declaration) => &declaration.module,
        StableCallableOwnerRef::Variant(variant) => &variant.owner.module,
        StableCallableOwnerRef::Conformance(implementation) => &implementation.module,
    }
}

fn stable_semantic_digest(fingerprint: Fingerprint128) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new_derive_key("telos.telosc.executable.semantic-type.v1");
    hasher.update(fingerprint.as_bytes());
    *hasher.finalize().as_bytes()
}

fn stable_value_digest(fingerprint: Fingerprint128) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new_derive_key("telos.telosc.executable.semantic-value.v1");
    hasher.update(fingerprint.as_bytes());
    *hasher.finalize().as_bytes()
}

fn hex_digest(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        encoded.push(char::from(HEX[usize::from(byte >> 4)]));
        encoded.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    encoded
}

fn validate_executable_attribute_section(
    image: &ExecutableImageV1,
    attributes: Option<&telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1>,
    publications: Option<
        &std::collections::BTreeMap<telos_semantic::identity::DeclarationId, Arc<telos_semantic::attribute_publication::AttributePublicationProduct>>,
    >,
) -> Result<(), ExecutableValidationError> {
    use telos_compiler_artifact::attribute::{
        PortableAttributeApplicationReflectionSpecV1, PortableAttributeChainBodySpecV1, PortableAttributeEffectKindV1, PortableAttributeMethodBodyKindV1,
        PortableAttributeOwnerV1, PortableAttributeStageKindV1, PortableAttributeStorageIdV1, PortableExecutableCallEvidenceV1, PortableProtocolWitnessSpecV1,
        PortableStaticDescriptorV1,
    };
    use telos_compiler_artifact::executable::constant::MethodBodyV1;
    use telos_compiler_artifact::executable::semantic::{
        PortableConformanceSlotEntryV1, PortableConformanceSlotV1, PortableKindRecipeV1, PortableRuntimeTypeRecipeV1, PortableStaticTypeArgumentV1,
        PortableTypeRecipeId, PortableTypeRecipeV1,
    };
    use telos_semantic::attribute_analysis::AttributeOwnerId;
    use telos_semantic::attribute_publication::{AttributeEffectKind, AttributePublicationApplication, AttributeStageKind};
    use telos_semantic::metadata::stable_identity::{to_stable_callable, to_stable_data_component, to_stable_declaration, to_stable_field, to_stable_module};

    let provided_constants: BTreeSet<u32> = image
        .constants
        .iter()
        .enumerate()
        .filter_map(|(idx, recipe)| match recipe {
            ConstantRecipeV1::Method { recipe } if matches!(recipe.body, MethodBodyV1::AttributeProvided) => u32::try_from(idx).ok(),
            _ => None,
        })
        .collect();

    let Some(attr) = attributes else {
        if let Some(const_idx) = provided_constants.into_iter().next() {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "constants",
                index: const_idx as usize,
                detail: "AttributeProvided method requires executable attribute section".into(),
            });
        }
        return Ok(());
    };

    let owned_modules: BTreeSet<StableModuleRef> = image.modules.iter().map(|m| m.identity.clone()).collect();
    let known_classes: BTreeMap<
        (StableDeclarationRef, telos_type_meta::identity::StableDispatchSide),
        &telos_compiler_artifact::executable::module::PortableClassRecipeV2,
    > = image.classes.iter().map(|c| ((c.class.declaration.clone(), c.class.side), c)).collect();

    let pub_by_decl: BTreeMap<StableDeclarationRef, &telos_semantic::attribute_publication::AttributePublicationProduct> = publications
        .map(|table| table.iter().map(|(decl, product)| (to_stable_declaration(decl), product.as_ref())).collect())
        .unwrap_or_default();

    let portable_owner_of = |owner: &AttributeOwnerId| -> PortableAttributeOwnerV1 {
        match owner {
            AttributeOwnerId::Module(m) => PortableAttributeOwnerV1::Module { module: to_stable_module(m) },
            AttributeOwnerId::Declaration(d) => PortableAttributeOwnerV1::Declaration {
                declaration: to_stable_declaration(d),
            },
            AttributeOwnerId::Callable(c) => PortableAttributeOwnerV1::Callable {
                callable: to_stable_callable(c),
            },
            AttributeOwnerId::Field(f) => PortableAttributeOwnerV1::Field { field: to_stable_field(f) },
            AttributeOwnerId::StoredProperty(c) => PortableAttributeOwnerV1::StoredProperty {
                callable: to_stable_callable(c),
            },
            AttributeOwnerId::DataComponent(dc) => PortableAttributeOwnerV1::DataComponent {
                component: to_stable_data_component(dc),
            },
            AttributeOwnerId::Parameter { callable, index } => PortableAttributeOwnerV1::Parameter {
                callable: to_stable_callable(callable),
                index: *index,
            },
        }
    };

    fn portable_owner_module(owner: &PortableAttributeOwnerV1) -> &StableModuleRef {
        match owner {
            PortableAttributeOwnerV1::Module { module } => module,
            PortableAttributeOwnerV1::Declaration { declaration } => &declaration.module,
            PortableAttributeOwnerV1::Callable { callable }
            | PortableAttributeOwnerV1::StoredProperty { callable }
            | PortableAttributeOwnerV1::Parameter { callable, .. } => callable_module(callable),
            PortableAttributeOwnerV1::Field { field } => &field.owner.module,
            PortableAttributeOwnerV1::DataComponent { component } => &component.owner.module,
        }
    }

    let app_matches_portable =
        |app: &AttributePublicationApplication, portable: &telos_compiler_artifact::attribute::PortableAttributeApplicationIdV1| -> bool {
            app.application_id.name.as_ref() == portable.name.as_str()
                && app.application_id.occurrence == portable.occurrence
                && to_stable_declaration(&app.application_id.declaration) == portable.declaration
                && portable_owner_of(&app.application_id.owner) == portable.owner
        };

    // 1. Validate semantic pool bounds and structural integrity.
    let pool = &attr.semantic_pool;
    telos_compiler_artifact::executable::image::validate_tuple_type_recipes(&pool.type_recipes, None).map_err(|error| {
        ExecutableValidationError::InvalidExecutableReference {
            table: "attribute semantic_pool.type_recipes",
            index: 0,
            detail: error.to_string(),
        }
    })?;
    let type_len = pool.type_recipes.len();
    let kind_len = pool.kind_recipes.len();
    let env_len = pool.call_environments.len();
    let check_type_id = |id: &PortableTypeRecipeId, table: &'static str, index: usize| -> Result<(), ExecutableValidationError> {
        if (id.0 as usize) >= type_len {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table,
                index,
                detail: format!("type recipe {} out of bounds of attribute semantic pool", id.0),
            });
        }
        Ok(())
    };
    let check_runtime_recipe = |recipe: &PortableRuntimeTypeRecipeV1, table: &'static str, index: usize| -> Result<(), ExecutableValidationError> {
        let ty = match recipe {
            PortableRuntimeTypeRecipeV1::Closed { ty } | PortableRuntimeTypeRecipeV1::Template { ty } => ty,
        };
        check_type_id(ty, table, index)
    };
    for (row, recipe) in pool.type_recipes.iter().enumerate() {
        match recipe {
            PortableTypeRecipeV1::Applied { origin, arguments } => {
                check_type_id(origin, "attribute semantic_pool.type_recipes", row)?;
                for arg in arguments {
                    check_type_id(arg, "attribute semantic_pool.type_recipes", row)?;
                }
            }
            PortableTypeRecipeV1::Tuple { elements } | PortableTypeRecipeV1::Union { members: elements } => {
                for elem in elements {
                    check_type_id(elem, "attribute semantic_pool.type_recipes", row)?;
                }
            }
            PortableTypeRecipeV1::Record { labels, values } => {
                if labels.len() != values.len() {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "attribute semantic_pool.type_recipes",
                        index: row,
                        detail: "record type recipe labels and values length mismatch".into(),
                    });
                }
                for val in values {
                    check_type_id(val, "attribute semantic_pool.type_recipes", row)?;
                }
            }
            PortableTypeRecipeV1::Pack { positionals, labels, labeled } => {
                if labels.len() != labeled.len() {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "attribute semantic_pool.type_recipes",
                        index: row,
                        detail: "pack type recipe labels and labeled length mismatch".into(),
                    });
                }
                for val in positionals.iter().chain(labeled) {
                    check_type_id(val, "attribute semantic_pool.type_recipes", row)?;
                }
            }
            PortableTypeRecipeV1::TupleLabeled { .. } | PortableTypeRecipeV1::OpenTuple { .. } => {}
            PortableTypeRecipeV1::RecordKeys { fields } => {
                for field in fields {
                    check_type_id(&field.ty, "attribute semantic_pool.type_recipes", row)?;
                }
            }
            PortableTypeRecipeV1::Callable { parameters, return_type } => {
                check_type_id(return_type, "attribute semantic_pool.type_recipes", row)?;
                for param in parameters {
                    check_type_id(&param.ty, "attribute semantic_pool.type_recipes", row)?;
                }
            }
            PortableTypeRecipeV1::CallableExact { parameters, return_type } => {
                check_type_id(return_type, "attribute semantic_pool.type_recipes", row)?;
                for param in parameters {
                    check_type_id(&param.ty, "attribute semantic_pool.type_recipes", row)?;
                }
            }
            PortableTypeRecipeV1::CallableContract { parameters, return_type } => {
                check_type_id(return_type, "attribute semantic_pool.type_recipes", row)?;
                for param in parameters {
                    check_type_id(&param.ty, "attribute semantic_pool.type_recipes", row)?;
                }
            }
            PortableTypeRecipeV1::TypeLambda { parameters, body } => {
                check_type_id(body, "attribute semantic_pool.type_recipes", row)?;
                for param in parameters {
                    if (param.kind.0 as usize) >= kind_len {
                        return Err(ExecutableValidationError::InvalidExecutableReference {
                            table: "attribute semantic_pool.type_recipes",
                            index: row,
                            detail: format!("kind recipe {} out of bounds", param.kind.0),
                        });
                    }
                }
            }
            PortableTypeRecipeV1::TypePack { elements } => {
                for element in elements {
                    check_type_id(element, "attribute semantic_pool.type_recipes", row)?;
                }
            }
            PortableTypeRecipeV1::LabeledTypePack { labels, elements } => {
                if labels.len() != elements.len() {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "attribute semantic_pool.type_recipes",
                        index: row,
                        detail: "labeled type-pack recipe labels/elements length mismatch".into(),
                    });
                }
                for element in elements {
                    check_type_id(element, "attribute semantic_pool.type_recipes", row)?;
                }
            }
            PortableTypeRecipeV1::CompleteTypePack { positionals, labeled } => {
                check_type_id(positionals, "attribute semantic_pool.type_recipes", row)?;
                check_type_id(labeled, "attribute semantic_pool.type_recipes", row)?;
            }
            PortableTypeRecipeV1::AppliedStatic { origin, arguments } => {
                check_type_id(origin, "attribute semantic_pool.type_recipes", row)?;
                for arg in arguments {
                    match arg {
                        PortableStaticTypeArgumentV1::Term { ty } => {
                            check_type_id(ty, "attribute semantic_pool.type_recipes", row)?;
                        }
                        PortableStaticTypeArgumentV1::RecordRow { fields, .. } => {
                            for field in fields {
                                check_type_id(&field.ty, "attribute semantic_pool.type_recipes", row)?;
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
    for (row, kind) in pool.kind_recipes.iter().enumerate() {
        if let PortableKindRecipeV1::Arrow { parameters, result } = kind {
            if (result.0 as usize) >= kind_len || parameters.iter().any(|p| (p.0 as usize) >= kind_len) {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "attribute semantic_pool.kind_recipes",
                    index: row,
                    detail: "arrow kind references out-of-bounds kind recipe".into(),
                });
            }
        }
    }
    fn check_attr_conformance_slot(
        slot: &PortableConformanceSlotV1,
        type_len: usize,
        table: &'static str,
        index: usize,
    ) -> Result<(), ExecutableValidationError> {
        let check_entries = |entries: &[PortableConformanceSlotEntryV1]| -> Result<(), ExecutableValidationError> {
            let mut seen_slots = BTreeSet::new();
            for entry in entries {
                if !seen_slots.insert(entry.slot) {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table,
                        index,
                        detail: format!("duplicate nested conformance slot {}", entry.slot),
                    });
                }
                check_attr_conformance_slot(&entry.recipe, type_len, table, index)?;
            }
            Ok(())
        };
        match slot {
            PortableConformanceSlotV1::Selection { callable, nested, .. } => {
                if callable.selector.is_empty() {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table,
                        index,
                        detail: "conformance selection callable has empty selector".into(),
                    });
                }
                check_entries(nested)
            }
            PortableConformanceSlotV1::Packed { .. } => Err(ExecutableValidationError::InvalidExecutableReference {
                table,
                index,
                detail: "a closed attribute witness cannot depend on a packed receiver".into(),
            }),
            PortableConformanceSlotV1::Forwarded { .. } => Ok(()),
            PortableConformanceSlotV1::DerivedConditional {
                callable, bindings, nested, ..
            } => {
                if callable.selector.is_empty() {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table,
                        index,
                        detail: "derived conformance selection callable has empty selector".into(),
                    });
                }
                for binding in bindings {
                    let ty = match &binding.recipe {
                        PortableRuntimeTypeRecipeV1::Closed { ty } | PortableRuntimeTypeRecipeV1::Template { ty } => ty.0 as usize,
                    };
                    if ty >= type_len {
                        return Err(ExecutableValidationError::InvalidExecutableReference {
                            table,
                            index,
                            detail: format!("conformance binding type recipe {ty} out of bounds"),
                        });
                    }
                }
                check_entries(nested)
            }
        }
    }
    for (row, construction) in pool.data_constructions.iter().enumerate() {
        check_runtime_recipe(&construction.type_recipe, "attribute semantic_pool.data_constructions", row)?;
    }
    for (row, product) in pool.anonymous_products.iter().enumerate() {
        check_runtime_recipe(&product.type_recipe, "attribute semantic_pool.anonymous_products", row)?;
    }
    for (row, recipe) in pool.exact_value_types.iter().enumerate() {
        check_runtime_recipe(recipe, "attribute semantic_pool.exact_value_types", row)?;
    }
    for (row, env) in pool.call_environments.iter().enumerate() {
        for binding in &env.bindings {
            check_runtime_recipe(&binding.recipe, "attribute semantic_pool.call_environments", row)?;
        }
        for slot in &env.conformance_slots {
            check_attr_conformance_slot(slot, type_len, "attribute semantic_pool.call_environments", row)?;
        }
    }

    fn check_static_descriptor(desc: &PortableStaticDescriptorV1, type_len: usize, table: &'static str, index: usize) -> Result<(), ExecutableValidationError> {
        match desc {
            PortableStaticDescriptorV1::Materialized { .. } => Ok(()),
            PortableStaticDescriptorV1::Sequence { elements, .. }
            | PortableStaticDescriptorV1::Tuple { elements }
            | PortableStaticDescriptorV1::Variant { payload: elements, .. } => {
                for elem in elements {
                    check_static_descriptor(elem, type_len, table, index)?;
                }
                Ok(())
            }
            PortableStaticDescriptorV1::Record { entries } => {
                for entry in entries {
                    check_static_descriptor(&entry.value, type_len, table, index)?;
                }
                Ok(())
            }
            PortableStaticDescriptorV1::Pack { positionals, labeled } => {
                for elem in positionals {
                    check_static_descriptor(elem, type_len, table, index)?;
                }
                for entry in labeled {
                    check_static_descriptor(&entry.value, type_len, table, index)?;
                }
                Ok(())
            }
            PortableStaticDescriptorV1::Data { construction, components } => {
                let ty = match &construction.type_recipe {
                    PortableRuntimeTypeRecipeV1::Closed { ty } | PortableRuntimeTypeRecipeV1::Template { ty } => ty.0 as usize,
                };
                if ty >= type_len {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table,
                        index,
                        detail: format!("static data construction type recipe {ty} out of bounds"),
                    });
                }
                for comp in components {
                    check_static_descriptor(comp, type_len, table, index)?;
                }
                Ok(())
            }
            PortableStaticDescriptorV1::LayoutSlot { key, dynamic_type, .. } => {
                if key.is_empty() {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table,
                        index,
                        detail: "LayoutSlot static descriptor has empty key".into(),
                    });
                }
                if let Some(recipe) = dynamic_type {
                    let ty = match recipe {
                        PortableRuntimeTypeRecipeV1::Closed { ty } | PortableRuntimeTypeRecipeV1::Template { ty } => ty.0 as usize,
                    };
                    if ty >= type_len {
                        return Err(ExecutableValidationError::InvalidExecutableReference {
                            table,
                            index,
                            detail: format!("LayoutSlot dynamic_type recipe {ty} out of bounds"),
                        });
                    }
                }
                Ok(())
            }
            PortableStaticDescriptorV1::TypeValue { recipe, .. } => {
                let ty = match recipe {
                    PortableRuntimeTypeRecipeV1::Closed { ty } | PortableRuntimeTypeRecipeV1::Template { ty } => ty.0 as usize,
                };
                if ty >= type_len {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table,
                        index,
                        detail: format!("TypeValue recipe {ty} out of bounds"),
                    });
                }
                Ok(())
            }
        }
    }

    let check_call_evidence = |evidence: &PortableExecutableCallEvidenceV1, table: &'static str, index: usize| -> Result<(), ExecutableValidationError> {
        let mut seen_params = Vec::with_capacity(evidence.type_bindings.len());
        for binding in &evidence.type_bindings {
            if seen_params.contains(&binding.parameter) {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table,
                    index,
                    detail: "duplicate type parameter in executable call evidence".into(),
                });
            }
            seen_params.push(binding.parameter.clone());
            check_runtime_recipe(&binding.recipe, table, index)?;
        }
        for slot in &evidence.conformance_slots {
            if slot.trait_owner.path.is_empty() {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table,
                    index,
                    detail: "conformance binding has empty trait owner path".into(),
                });
            }
            for arg in &slot.trait_args {
                check_runtime_recipe(arg, table, index)?;
            }
            check_attr_conformance_slot(&slot.slot_recipe, type_len, table, index)?;
        }
        Ok(())
    };

    let check_protocol_witness = |witness: &PortableProtocolWitnessSpecV1, table: &'static str, index: usize| -> Result<(), ExecutableValidationError> {
        if witness.requirement_owner.path.is_empty() || witness.requirement_selector.is_empty() || witness.requirement_side > 1 {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table,
                index,
                detail: "invalid protocol witness requirement identity".into(),
            });
        }
        check_attr_conformance_slot(&witness.recipe, type_len, table, index)
    };

    // 2. Validate hidden layouts.
    let mut seen_hidden_classes = BTreeSet::new();
    let hidden_by_class: BTreeMap<
        (StableDeclarationRef, telos_type_meta::identity::StableDispatchSide),
        &telos_compiler_artifact::attribute::PortableClassHiddenLayoutV1,
    > = attr.hidden_layouts.iter().map(|l| ((l.class.declaration.clone(), l.class.side), l)).collect();
    for (index, layout) in attr.hidden_layouts.iter().enumerate() {
        if !seen_hidden_classes.insert((layout.class.declaration.clone(), layout.class.side)) {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute hidden_layouts",
                index,
                detail: "duplicate hidden layout entry for class".into(),
            });
        }
        if !owned_modules.contains(&layout.class.declaration.module) {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute hidden_layouts",
                index,
                detail: "hidden layout class belongs to non-owned module".into(),
            });
        }
        let Some(class_recipe) = known_classes.get(&(layout.class.declaration.clone(), layout.class.side)) else {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute hidden_layouts",
                index,
                detail: format!("hidden layout references unknown class `{}`", layout.class.declaration.path.join("::")),
            });
        };
        if (layout.slots.len() as u32) > class_recipe.field_count {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute hidden_layouts",
                index,
                detail: format!(
                    "hidden layout slot count ({}) exceeds class field_count ({})",
                    layout.slots.len(),
                    class_recipe.field_count
                ),
            });
        }
        let mut ancestor = class_recipe.superclass.as_ref();
        let mut visited_ancestors = BTreeSet::new();
        while let Some(parent_ref) = ancestor {
            if !visited_ancestors.insert((parent_ref.declaration.clone(), parent_ref.side)) {
                break;
            }
            if let Some(parent_hidden) = hidden_by_class.get(&(parent_ref.declaration.clone(), parent_ref.side)) {
                for slot in &layout.slots {
                    if parent_hidden.slots.iter().any(|ps| ps.application == slot.application && ps.key == slot.key) {
                        return Err(ExecutableValidationError::InvalidExecutableReference {
                            table: "attribute hidden_layouts",
                            index,
                            detail: format!("hidden layout duplicates inherited slot `{}`", slot.key),
                        });
                    }
                }
            }
            ancestor = known_classes
                .get(&(parent_ref.declaration.clone(), parent_ref.side))
                .and_then(|r| r.superclass.as_ref());
        }
        let mut seen_keys = BTreeSet::new();
        let mut seen_ordinals = vec![false; layout.slots.len()];
        for slot in &layout.slots {
            if slot.key.is_empty() {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "attribute hidden_layouts",
                    index,
                    detail: "hidden slot key cannot be empty".into(),
                });
            }
            let ord = slot.reservation_ordinal as usize;
            if ord >= layout.slots.len() || seen_ordinals[ord] {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "attribute hidden_layouts",
                    index,
                    detail: format!("invalid or duplicate hidden slot reservation_ordinal {ord}"),
                });
            }
            seen_ordinals[ord] = true;
            let key = format!("{:?}:{}", slot.application, slot.key);
            if !seen_keys.insert(key) {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "attribute hidden_layouts",
                    index,
                    detail: format!("duplicate hidden slot key `{}`", slot.key),
                });
            }
        }
        if !pub_by_decl.is_empty() {
            let Some(product) = pub_by_decl.get(&layout.class.declaration) else {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "attribute hidden_layouts",
                    index,
                    detail: "hidden layout class missing from semantic attribute publications".into(),
                });
            };
            if product.hidden_slots.len() != layout.slots.len() {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "attribute hidden_layouts",
                    index,
                    detail: format!(
                        "hidden layout slot count ({}) disagrees with semantic publication ({})",
                        layout.slots.len(),
                        product.hidden_slots.len()
                    ),
                });
            }
            for slot in &layout.slots {
                let matched = product.hidden_slots.iter().any(|pub_slot| {
                    pub_slot.reservation_ordinal == slot.reservation_ordinal
                        && pub_slot.key.as_ref() == slot.key.as_str()
                        && pub_slot.application.name.as_ref() == slot.application.name.as_str()
                        && pub_slot.application.occurrence == slot.application.occurrence
                        && to_stable_declaration(&pub_slot.application.declaration) == slot.application.declaration
                        && portable_owner_of(&pub_slot.application.owner) == slot.application.owner
                });
                if !matched {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "attribute hidden_layouts",
                        index,
                        detail: format!("hidden slot `{}` does not match semantic publication", slot.key),
                    });
                }
            }
        }
    }

    // 3. Validate method chains.
    let mut seen_chain_constants = BTreeSet::new();
    for (index, entry) in attr.method_chains.iter().enumerate() {
        if !seen_chain_constants.insert(entry.constant_id) {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute method_chains",
                index,
                detail: format!("duplicate attribute chain for constant {}", entry.constant_id),
            });
        }
        if entry.callable != entry.chain.target {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute method_chains",
                index,
                detail: "attribute chain entry callable disagrees with chain.target".into(),
            });
        }
        let Some(ConstantRecipeV1::Method { recipe }) = image.constants.get(entry.constant_id as usize) else {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute method_chains",
                index,
                detail: format!("attribute chain constant {} is absent or not a Method", entry.constant_id),
            });
        };
        if recipe.signature.rest.is_none() && recipe.signature.selector.as_str() != entry.callable.selector.as_ref() {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute method_chains",
                index,
                detail: format!(
                    "attribute chain callable selector `{}` disagrees with method constant selector `{}`",
                    entry.callable.selector, recipe.signature.selector
                ),
            });
        }
        let is_provided = matches!(recipe.body, MethodBodyV1::AttributeProvided);
        let chain_is_provided = matches!(entry.body_kind, PortableAttributeMethodBodyKindV1::AttributeProvided);
        if is_provided != chain_is_provided {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute method_chains",
                index,
                detail: "attribute chain body_kind disagrees with method recipe body".into(),
            });
        }
        match (&entry.chain.body, chain_is_provided) {
            (
                PortableAttributeChainBodySpecV1::Provided {
                    application,
                    body,
                    evidence,
                    witness,
                    ..
                },
                true,
            ) => {
                check_static_descriptor(body, type_len, "attribute method_chains", index)?;
                check_call_evidence(evidence, "attribute method_chains", index)?;
                check_protocol_witness(witness, "attribute method_chains", index)?;
                if !pub_by_decl.is_empty() {
                    let has_provider_app = pub_by_decl.values().any(|product| {
                        product
                            .applications
                            .iter()
                            .any(|app| app_matches_portable(app, application) && app.effects.contains(&AttributeEffectKind::ImplementationProvider))
                    });
                    if !has_provider_app {
                        return Err(ExecutableValidationError::InvalidExecutableReference {
                            table: "attribute method_chains",
                            index,
                            detail: "Provided chain body application missing ImplementationProvider effect in semantic publication".into(),
                        });
                    }
                }
            }
            (PortableAttributeChainBodySpecV1::Declared, false) => {}
            (PortableAttributeChainBodySpecV1::Declared, true) => {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "attribute method_chains",
                    index,
                    detail: "AttributeProvided method chain must carry Provided body spec".into(),
                });
            }
            (PortableAttributeChainBodySpecV1::Provided { .. }, false) => {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "attribute method_chains",
                    index,
                    detail: "Existing method body cannot carry Provided attribute chain body spec".into(),
                });
            }
        }
        for med in &entry.chain.mediators {
            check_static_descriptor(&med.value, type_len, "attribute method_chains", index)?;
            check_call_evidence(&med.evidence, "attribute method_chains", index)?;
            check_protocol_witness(&med.witness, "attribute method_chains", index)?;
            if !pub_by_decl.is_empty() {
                let expected_effect = match med.tier {
                    telos_compiler_artifact::attribute::PortableMediationTierV1::Implementation => AttributeEffectKind::ImplementationTransform,
                    telos_compiler_artifact::attribute::PortableMediationTierV1::Dynamic => AttributeEffectKind::RuntimeMediation,
                };
                let has_med_app = pub_by_decl.values().any(|product| {
                    product
                        .applications
                        .iter()
                        .any(|app| app_matches_portable(app, &med.application) && app.effects.contains(&expected_effect))
                });
                if !has_med_app {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "attribute method_chains",
                        index,
                        detail: "mediator application missing expected effect in semantic publication".into(),
                    });
                }
            }
        }
        if let Some(rest_pack) = &entry.chain.rest_arm_pack {
            check_runtime_recipe(rest_pack, "attribute method_chains", index)?;
        }
        let mut seen_forward_targets = BTreeSet::new();
        for fwd in &entry.chain.forward_recipes {
            if fwd.target.selector.is_empty() || !seen_forward_targets.insert(fwd.target.clone()) {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "attribute method_chains",
                    index,
                    detail: "invalid or duplicate forward recipe target".into(),
                });
            }
            for r in &fwd.recipes {
                if (r.environment.0 as usize) >= env_len {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "attribute method_chains",
                        index,
                        detail: format!("forward recipe call environment {} out of bounds", r.environment.0),
                    });
                }
            }
        }
    }
    for const_idx in provided_constants {
        if !seen_chain_constants.contains(&const_idx) {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "constants",
                index: const_idx as usize,
                detail: "AttributeProvided method missing entry in executable attribute method_chains".into(),
            });
        }
    }

    // 4. Validate representations.
    let mut seen_rep_modules = BTreeSet::new();
    for (index, module_row) in attr.representations.iter().enumerate() {
        if !owned_modules.contains(&module_row.module) {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute representations",
                index,
                detail: "representation row references non-owned module".into(),
            });
        }
        if !seen_rep_modules.insert(module_row.module.clone()) {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute representations",
                index,
                detail: "duplicate representation module row".into(),
            });
        }
        for spec in &module_row.specs {
            let owner_decl = match &spec.storage {
                PortableAttributeStorageIdV1::Field { field } => &field.owner,
                PortableAttributeStorageIdV1::DataComponent { component } => &component.owner,
            };
            if owner_decl.module != module_row.module {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "attribute representations",
                    index,
                    detail: "representation storage owner module disagrees with module row".into(),
                });
            }
            check_static_descriptor(&spec.representation, type_len, "attribute representations", index)?;
            check_call_evidence(&spec.evidence, "attribute representations", index)?;
            check_runtime_recipe(&spec.physical_type, "attribute representations", index)?;
            check_protocol_witness(&spec.initialize_witness, "attribute representations", index)?;
            check_protocol_witness(&spec.read_witness, "attribute representations", index)?;
            check_protocol_witness(&spec.write_witness, "attribute representations", index)?;
            if spec.initialize_witness.requirement_owner != spec.read_witness.requirement_owner
                || spec.initialize_witness.requirement_owner != spec.write_witness.requirement_owner
                || spec.initialize_witness.requirement_selector == spec.read_witness.requirement_selector
                || spec.initialize_witness.requirement_selector == spec.write_witness.requirement_selector
                || spec.read_witness.requirement_selector == spec.write_witness.requirement_selector
            {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "attribute representations",
                    index,
                    detail: "representation witnesses must target distinct requirements of the same protocol trait".into(),
                });
            }
            if !pub_by_decl.is_empty() {
                let Some(product) = pub_by_decl.get(owner_decl) else {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "attribute representations",
                        index,
                        detail: "representation storage owner not found in module semantic publications".into(),
                    });
                };
                let has_rep_app = product
                    .applications
                    .iter()
                    .any(|app| app_matches_portable(app, &spec.application) && app.effects.contains(&AttributeEffectKind::StorageRepresentation));
                if !has_rep_app {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "attribute representations",
                        index,
                        detail: "representation application missing StorageRepresentation effect in semantic publication".into(),
                    });
                }
            }
        }
    }

    // 5. Validate registrations.
    let mut seen_reg_modules = BTreeSet::new();
    for (index, module_row) in attr.registrations.iter().enumerate() {
        if !owned_modules.contains(&module_row.module) {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute registrations",
                index,
                detail: "registration row references non-owned module".into(),
            });
        }
        if !seen_reg_modules.insert(module_row.module.clone()) {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute registrations",
                index,
                detail: "duplicate registration module row".into(),
            });
        }
        for spec in &module_row.specs {
            if portable_owner_module(&spec.application.owner) != &module_row.module
                || callable_module(&spec.target) != &module_row.module
                || spec.target.selector.is_empty()
            {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "attribute registrations",
                    index,
                    detail: "registration application owner or target callable module disagrees with module row".into(),
                });
            }
            check_static_descriptor(&spec.key, type_len, "attribute registrations", index)?;
            check_static_descriptor(&spec.metadata, type_len, "attribute registrations", index)?;
            check_call_evidence(&spec.evidence, "attribute registrations", index)?;
            if !pub_by_decl.is_empty() {
                let has_reg_app = pub_by_decl.values().any(|product| {
                    product
                        .applications
                        .iter()
                        .any(|app| app_matches_portable(app, &spec.application) && app.effects.contains(&AttributeEffectKind::Registration))
                });
                if !has_reg_app {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "attribute registrations",
                        index,
                        detail: "registration application missing Registration effect in semantic publication".into(),
                    });
                }
            }
        }
    }

    // 6. Validate reflections.
    let check_refl_app_against_pub = |refl_app: &PortableAttributeApplicationReflectionSpecV1,
                                      product: &telos_semantic::attribute_publication::AttributePublicationProduct,
                                      index: usize|
     -> Result<(), ExecutableValidationError> {
        let Some(pub_app) = product.applications.iter().find(|a| a.source_ordinal == refl_app.source_ordinal) else {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute reflections",
                index,
                detail: format!(
                    "reflection application source_ordinal {} missing from semantic publication",
                    refl_app.source_ordinal
                ),
            });
        };
        let expected_stage = match pub_app.stage {
            AttributeStageKind::Static => PortableAttributeStageKindV1::Static,
            AttributeStageKind::RuntimeRetained => PortableAttributeStageKindV1::RuntimeRetained,
        };
        if refl_app.stage != expected_stage || refl_app.effects.len() != pub_app.effects.len() {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute reflections",
                index,
                detail: "reflection application stage or effect count disagrees with semantic publication".into(),
            });
        }
        for (portable_eff, expected_eff) in refl_app.effects.iter().zip(pub_app.effects.iter()) {
            let matches_eff = matches!(
                (portable_eff, expected_eff),
                (PortableAttributeEffectKindV1::HiddenState, AttributeEffectKind::HiddenState)
                    | (PortableAttributeEffectKindV1::StorageRepresentation, AttributeEffectKind::StorageRepresentation)
                    | (
                        PortableAttributeEffectKindV1::ImplementationTransform,
                        AttributeEffectKind::ImplementationTransform
                    )
                    | (
                        PortableAttributeEffectKindV1::ImplementationProvider,
                        AttributeEffectKind::ImplementationProvider
                    )
                    | (PortableAttributeEffectKindV1::Registration, AttributeEffectKind::Registration)
                    | (PortableAttributeEffectKindV1::RuntimeMediation, AttributeEffectKind::RuntimeMediation)
            );
            if !matches_eff {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "attribute reflections",
                    index,
                    detail: "reflection application effect disagrees with semantic publication".into(),
                });
            }
        }
        Ok(())
    };

    let mut seen_refl_modules = BTreeSet::new();
    for (index, module_row) in attr.reflections.iter().enumerate() {
        if !owned_modules.contains(&module_row.module) {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute reflections",
                index,
                detail: "reflection row references non-owned module".into(),
            });
        }
        if !seen_refl_modules.insert(module_row.module.clone()) {
            return Err(ExecutableValidationError::InvalidExecutableReference {
                table: "attribute reflections",
                index,
                detail: "duplicate reflection module row".into(),
            });
        }
        let mut seen_decls = BTreeSet::new();
        for decl in &module_row.declarations {
            if decl.owner.module != module_row.module || !seen_decls.insert(decl.owner.clone()) {
                return Err(ExecutableValidationError::InvalidExecutableReference {
                    table: "attribute reflections",
                    index,
                    detail: "invalid or duplicate declaration reflection owner".into(),
                });
            }
            for member in &decl.storage_members {
                if member.visibility > 5 {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "attribute reflections",
                        index,
                        detail: format!("invalid storage member visibility tag {}", member.visibility),
                    });
                }
                if let Some(recipe) = &member.logical_type {
                    check_runtime_recipe(recipe, "attribute reflections", index)?;
                }
            }
            for comp in &decl.components {
                if let Some(recipe) = &comp.logical_type {
                    check_runtime_recipe(recipe, "attribute reflections", index)?;
                }
            }
            for variant in &decl.variants {
                for comp in &variant.components {
                    if let Some(recipe) = &comp.logical_type {
                        check_runtime_recipe(recipe, "attribute reflections", index)?;
                    }
                }
            }
            for callable_refl in &decl.callable_applications {
                if callable_module(&callable_refl.callable) != &module_row.module || callable_refl.callable.selector.is_empty() {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "attribute reflections",
                        index,
                        detail: "reflection callable owner module disagrees with module row".into(),
                    });
                }
            }
            if !pub_by_decl.is_empty() {
                if let Some(product) = pub_by_decl.get(&decl.owner) {
                    let expected_decl_apps = product
                        .applications
                        .iter()
                        .filter(|app| matches!(&app.application_id.owner, AttributeOwnerId::Declaration(d) if to_stable_declaration(d) == decl.owner))
                        .count();
                    if expected_decl_apps != decl.applications.len() {
                        return Err(ExecutableValidationError::InvalidExecutableReference {
                            table: "attribute reflections",
                            index,
                            detail: format!(
                                "declaration reflection application count ({}) disagrees with semantic publication ({})",
                                decl.applications.len(),
                                expected_decl_apps
                            ),
                        });
                    }
                    for app in &decl.applications {
                        check_refl_app_against_pub(app, product, index)?;
                    }
                    for member in &decl.storage_members {
                        for app in &member.applications {
                            check_refl_app_against_pub(app, product, index)?;
                        }
                    }
                    for comp in &decl.components {
                        for app in &comp.applications {
                            check_refl_app_against_pub(app, product, index)?;
                        }
                    }
                    for variant in &decl.variants {
                        for app in &variant.applications {
                            check_refl_app_against_pub(app, product, index)?;
                        }
                        for comp in &variant.components {
                            for app in &comp.applications {
                                check_refl_app_against_pub(app, product, index)?;
                            }
                        }
                    }
                    for callable_refl in &decl.callable_applications {
                        let expected_callable_apps = product
                            .applications
                            .iter()
                            .filter(|app| {
                                matches!(&app.application_id.owner, AttributeOwnerId::Callable(c) | AttributeOwnerId::StoredProperty(c) if to_stable_callable(c) == callable_refl.callable)
                            })
                            .count();
                        if expected_callable_apps != callable_refl.applications.len() {
                            return Err(ExecutableValidationError::InvalidExecutableReference {
                                table: "attribute reflections",
                                index,
                                detail: format!(
                                    "callable reflection application count ({}) disagrees with semantic publication ({})",
                                    callable_refl.applications.len(),
                                    expected_callable_apps
                                ),
                            });
                        }
                        for app in &callable_refl.applications {
                            check_refl_app_against_pub(app, product, index)?;
                        }
                    }
                } else if !decl.applications.is_empty()
                    || decl.storage_members.iter().any(|m| !m.applications.is_empty())
                    || decl.components.iter().any(|c| !c.applications.is_empty())
                    || decl
                        .variants
                        .iter()
                        .any(|v| !v.applications.is_empty() || v.components.iter().any(|c| !c.applications.is_empty()))
                    || !decl.callable_applications.is_empty()
                {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "attribute reflections",
                        index,
                        detail: "declaration reflection claims applications without a semantic publication product".into(),
                    });
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
pub(crate) fn exercise_carrier_case_hostile_matrix(
    image: &ExecutableImageV1,
    prototype_index: usize,
    snapshot: &telos_semantic::SemanticSnapshot,
    mut check_admission: impl FnMut(&str, ExecutableImageV1),
) {
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
    use telos_compiler_artifact::executable::prototype::PortableCaseAnchorKindV1 as A;

    let prototype = &image.prototypes[prototype_index];
    let mut calls = prototype
        .case_provenance_anchors
        .iter()
        .enumerate()
        .filter_map(|(index, anchor)| {
            if let A::CheckedCall {
                expression,
                case_local,
                variant,
            } = anchor.kind
            {
                Some((index, anchor.instruction as usize, expression, case_local, variant))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    calls.sort_by_key(|(_, instruction, _, _, _)| *instruction);
    let [
        (left_anchor, left_call, left_expression, left_case_local, left_variant),
        (_, right_call, right_expression, _, _),
    ] = calls.as_slice()
    else {
        panic!("carrier fixture must have exactly two checked call anchors");
    };
    let (left_anchor, left_call, left_expression, left_case_local, left_variant, right_call, right_expression) = (
        *left_anchor,
        *left_call,
        *left_expression,
        *left_case_local,
        *left_variant,
        *right_call,
        *right_expression,
    );
    let I::InvokeResolvedAssociated { target, arity: 2 } = prototype.code[left_call] else {
        panic!("carrier fixture must invoke the fixed two-argument target");
    };
    let pool_index = prototype.semantics.0 as usize;
    let env_index = prototype
        .resolved_call_environments
        .iter()
        .find(|site| site.instruction as usize == left_call)
        .expect("left call environment")
        .environment as usize;
    let pool = &image.semantic_pools[pool_index];
    let binding = &pool.call_environments[env_index].bindings[0];
    let PortableRuntimeTypeRecipeV1::Template { ty } = &binding.recipe else {
        panic!("case template")
    };
    let recipe_index = ty.0 as usize;
    let PortableTypeRecipeV1::Parameter { parameter: case_parameter } = &pool.type_recipes[recipe_index] else {
        panic!("case parameter recipe")
    };
    let binder = binding.parameter.clone();
    let case_parameter = case_parameter.clone();

    // The fixture has two arguments in invocation order: the exact case
    // payload, then the independently typed caller parameter. Discover the
    // read anchors by their positions rather than hard-coding source spans.
    let read_pair = |call: usize| {
        let reads = prototype
            .case_provenance_anchors
            .iter()
            .enumerate()
            .filter(|(_, anchor)| (anchor.instruction as usize) < call && matches!(anchor.kind, A::BindingRead { .. }))
            .map(|(i, anchor)| (i, anchor.instruction as usize))
            .collect::<Vec<_>>();
        let pair = &reads[reads.len() - 2..];
        assert_eq!(pair[0].1 + 1, pair[1].1, "carrier and context are adjacent local reads");
        assert_eq!(pair[1].1 + 1, call, "context read immediately precedes checked call");
        (pair[0], pair[1])
    };
    let ((carrier_anchor, carrier_read), (context_anchor, context_read)) = read_pair(left_call);
    let ((_, right_carrier_read), (_, _)) = read_pair(right_call);
    assert!(matches!(prototype.code[carrier_read], I::GetLocal { .. }));
    assert!(matches!(prototype.code[context_read], I::GetLocal { .. }));
    let test_anchor = prototype
        .case_provenance_anchors
        .iter()
        .position(|anchor| matches!(anchor.kind, A::VariantTest { .. }))
        .expect("case opening");
    let site_instruction = prototype.case_trait_sites[0].instruction as usize;

    // Require a positive proof before attributing any rejection to a hostile
    // mutation. Each hostile image must retain wire validity and shared
    // CFG/stack validity, then fail the specific callable-local proof before
    // the caller independently exercises its complete admission route.
    validate_prototype_core_structure(image).expect("positive carrier CFG and stack");
    validate_case_trait_sites(image, snapshot).expect("positive carrier proof");
    for (mutation, expected_operand) in [
        ("target selector", "case checked call"),
        ("callee binder", "case checked call"),
        ("constructor parameter template", "case checked call"),
        ("wrong constructor parameter index", "case checked call"),
        ("closed instead of case-relative return specialization", "case checked call"),
        ("unauthorized forwarded evidence", "case checked call"),
        ("missing binding", "case checked call"),
        ("missing call environment", "case checked call"),
        ("wrong carrier local", "case binding read"),
        ("wrong context local", "case binding read"),
        ("swapped actual arguments", "case checked call"),
        ("substituted checked expression", "case checked call"),
        ("wrong checked-call case local", "case checked call"),
        ("wrong checked-call variant", "case checked call"),
        ("wrong case arm", "case variant test"),
        ("unrelated operation expression", "case operation"),
    ] {
        let mut corrupt = image.clone();
        let p = &mut corrupt.prototypes[prototype_index];
        let pool = &mut corrupt.semantic_pools[pool_index];
        match mutation {
            "target selector" => {
                let PortableInvocationTargetV1::Behavioral { callable, .. } = &mut pool.associated_targets[target as usize] else {
                    panic!("behavioral target")
                };
                callable.selector = "wrongCarrier(_,on)".into();
            }
            "callee binder" => pool.call_environments[env_index].bindings[0].parameter = case_parameter.clone(),
            "constructor parameter template" => pool.type_recipes[recipe_index] = PortableTypeRecipeV1::Parameter { parameter: binder.clone() },
            "wrong constructor parameter index" => {
                let mut wrong = case_parameter.clone();
                wrong.index = wrong.index.wrapping_add(1);
                pool.type_recipes[recipe_index] = PortableTypeRecipeV1::Parameter { parameter: wrong };
            }
            "closed instead of case-relative return specialization" => {
                pool.call_environments[env_index].bindings[0].recipe = PortableRuntimeTypeRecipeV1::Closed {
                    ty: telos_compiler_artifact::executable::semantic::PortableTypeRecipeId(recipe_index as u32),
                };
            }
            "unauthorized forwarded evidence" => {
                pool.call_environments[env_index]
                    .conformance_slots
                    .push(PortableConformanceSlotV1::Forwarded { slot: 0 });
            }
            "missing binding" => pool.call_environments[env_index].bindings.clear(),
            "missing call environment" => p.resolved_call_environments.retain(|site| site.instruction as usize != left_call),
            "wrong carrier local" => p.code[carrier_read] = p.code[right_carrier_read],
            "wrong context local" => p.code[context_read] = p.code[carrier_read],
            "swapped actual arguments" => {
                p.code.swap(carrier_read, context_read);
                p.case_provenance_anchors.swap(carrier_anchor, context_anchor);
                p.case_provenance_anchors[carrier_anchor].instruction = carrier_read as u32;
                p.case_provenance_anchors[context_anchor].instruction = context_read as u32;
            }
            "substituted checked expression" => {
                p.case_provenance_anchors[left_anchor].kind = A::CheckedCall {
                    expression: right_expression,
                    case_local: left_case_local,
                    variant: left_variant,
                }
            }
            "wrong checked-call case local" => {
                let wrong_local = if left_case_local == 1 { 2 } else { 1 };
                p.case_provenance_anchors[left_anchor].kind = A::CheckedCall {
                    expression: left_expression,
                    case_local: wrong_local,
                    variant: left_variant,
                };
            }
            "wrong checked-call variant" => {
                let mut wrong_variant = pool.variant_targets[usize::from(left_variant)].clone();
                wrong_variant.selector = "WrongCase(_)".into();
                let wrong_index = u16::try_from(pool.variant_targets.len()).expect("variant target index");
                pool.variant_targets.push(wrong_variant);
                p.case_provenance_anchors[left_anchor].kind = A::CheckedCall {
                    expression: left_expression,
                    case_local: left_case_local,
                    variant: wrong_index,
                };
            }
            "wrong case arm" => {
                let A::VariantTest { match_expression, arm } = p.case_provenance_anchors[test_anchor].kind else {
                    unreachable!()
                };
                p.case_provenance_anchors[test_anchor].kind = A::VariantTest {
                    match_expression,
                    arm: arm.wrapping_add(1),
                };
            }
            "unrelated operation expression" => {
                p.case_trait_sites
                    .iter_mut()
                    .find(|site| site.instruction as usize == site_instruction)
                    .unwrap()
                    .operation = left_expression;
            }
            _ => unreachable!(),
        }
        corrupt
            .validate_structure(&ExecutableImageLimitsV1::default())
            .unwrap_or_else(|error| panic!("{mutation}: mutation must remain wire-valid: {error:?}"));
        validate_prototype_core_structure(&corrupt).unwrap_or_else(|error| panic!("{mutation}: mutation must remain CFG/stack-valid: {error:?}"));
        let error = validate_case_trait_sites(&corrupt, snapshot).expect_err("hostile carrier must fail callable-local proof");
        assert!(
            matches!(&error, ExecutableValidationError::InvalidInstruction { operand, .. } if *operand == expected_operand),
            "{mutation}: expected {expected_operand}, got {error:?}"
        );
        check_admission(mutation, corrupt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_rest_selectors_project_to_canonical_callable_identity() {
        use telos_compiler_artifact::executable::constant::{MethodSignatureKindV1, RestModeV1};

        let cases = [
            ("render(_,*)", RestModeV1::Positional { param_index: 1 }, "render(_)"),
            ("render(debug,**)", RestModeV1::Labeled { param_index: 1 }, "render(debug)"),
            ("render(_,***)", RestModeV1::Complete { param_index: 1 }, "render(_)"),
            (
                "render(_,*,debug,**)",
                RestModeV1::Split {
                    positional_param_index: 1,
                    labeled_param_index: 3,
                },
                "render(_,debug)",
            ),
        ];
        for (runtime, mode, semantic) in cases {
            let signature = MethodSignatureV1 {
                selector: runtime.into(),
                kind: MethodSignatureKindV1::Method { slots: 2 },
                positional_arity: 1,
                rest: Some(RestLayoutV1 {
                    fixed_positionals: 1,
                    fixed_labels: Vec::new(),
                    mode,
                }),
            };
            assert_eq!(
                canonical_method_identity_selector(&signature)
                    .expect("runtime rest selector should normalize")
                    .encode(),
                semantic
            );
        }
    }

    #[test]
    fn runtime_rest_selector_rejects_marker_mode_mismatch() {
        use telos_compiler_artifact::executable::constant::{MethodSignatureKindV1, RestModeV1};

        let signature = MethodSignatureV1 {
            selector: "render(_,**)".into(),
            kind: MethodSignatureKindV1::Method { slots: 1 },
            positional_arity: 1,
            rest: Some(RestLayoutV1 {
                fixed_positionals: 1,
                fixed_labels: Vec::new(),
                mode: RestModeV1::Positional { param_index: 1 },
            }),
        };
        assert!(canonical_method_identity_selector(&signature).is_err());
    }

    #[test]
    fn portable_typed_route_instructions_fail_closed_without_certified_metadata() {
        let (mut image, context) = field_method_fixture(&["Example"], false, 0, 1);
        for instruction in [
            PortableInstructionV1::RouteArm {
                rank: 0,
                arm_count: 2,
                slots: 1,
            },
            PortableInstructionV1::RouteArmSlot { slot: 0, count: 1 },
        ] {
            image.prototypes[0].code = vec![instruction];
            let error = validate_prototype_operands(&image, &context, 0, &image.prototypes[0]).unwrap_err();
            assert!(matches!(error, ExecutableValidationError::InvalidInstruction { operand: "typed route", .. }));
        }
    }

    #[test]
    fn intrinsic_context_chain_stops_at_a_method_boundary() {
        use telos_compiler_artifact::executable::instruction::{PortableBottomIntrinsicV1, PortableInstructionV1 as I};
        let (mut image, _) = field_method_fixture(&["Example"], false, 0, 1);
        image.prototypes[2].code = vec![I::BottomIntrinsic {
            kind: PortableBottomIntrinsicV1::Unsupported,
        }];
        image.prototypes[2].needs_intrinsic_context = true;
        assert!(!image.prototypes[1].needs_intrinsic_context);
        classify_prototype_activation_roles(&image).expect("a member invocation mints context for its nested block");
        image.prototypes[2].needs_intrinsic_context = false;
        assert!(
            classify_prototype_activation_roles(&image).is_err(),
            "the block itself must capture the context"
        );

        let mut inner = image.prototypes[2].clone();
        inner.owner = PrototypeOwnerV1::Nested {
            parent: telos_compiler_artifact::executable::prototype::PrototypeId(2),
            ordinal: 0,
        };
        inner.needs_intrinsic_context = true;
        image.prototypes.push(inner);
        let child_template = image
            .constants
            .iter()
            .find(|constant| {
                matches!(constant,
                    ConstantRecipeV1::ClosureTemplate { prototype, .. } if prototype.0 == 2
                )
            })
            .unwrap()
            .clone();
        let ConstantRecipeV1::ClosureTemplate { prototype, .. } = &child_template else {
            unreachable!()
        };
        assert_eq!(prototype.0, 2);
        let mut inner_template = child_template;
        let ConstantRecipeV1::ClosureTemplate { prototype, .. } = &mut inner_template else {
            unreachable!()
        };
        prototype.0 = 3;
        let constant = telos_compiler_artifact::executable::prototype::ConstantId(image.constants.len() as u32);
        image.constants.push(inner_template);
        image.prototypes[2].constants = vec![constant];
        image.prototypes[2].code = vec![I::Closure { operand0: 0 }];
        assert!(
            classify_prototype_activation_roles(&image).is_err(),
            "an enclosing block must propagate context to its child"
        );
        image.prototypes[2].needs_intrinsic_context = true;
        classify_prototype_activation_roles(&image).expect("a fully marked nested chain is valid");
    }

    fn field_method_fixture(
        class_names: &[&str],
        is_static: bool,
        field_slot: u16,
        field_count: u32,
    ) -> (ExecutableImageV1, ExecutableValidationContext<'static>) {
        use telos_compiler_artifact::executable::constant::{
            MethodBodyV1, MethodOriginV1, MethodRecipeV1, MethodSignatureKindV1, MethodSignatureV1, VisibilityV1,
        };
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::module::{PortableClassRecipeV2, PortableFieldLayoutV1};
        use telos_compiler_artifact::executable::prototype::{ConstantId, ParameterShapeV1, PrototypeId, PrototypeOwnerV1, SemanticPoolId, SourceMapId};

        let module = test_module();
        let method_constant = class_names.len();
        let template_constant = method_constant + 1;
        let child_template_constant = method_constant + 2;
        let selector_constant = method_constant + 3;
        let mut constants = class_names
            .iter()
            .map(|name| ConstantRecipeV1::Symbol { text: (*name).to_owned() })
            .collect::<Vec<_>>();
        constants.push(ConstantRecipeV1::Method {
            recipe: MethodRecipeV1 {
                body: MethodBodyV1::Closure {
                    template: ConstantId(template_constant as u32),
                },
                signature: MethodSignatureV1 {
                    selector: "field".to_owned(),
                    kind: MethodSignatureKindV1::Getter,
                    positional_arity: 0,
                    rest: None,
                },
                holder: None,
                access_owner: None,
                visibility: VisibilityV1::Public,
                origin: MethodOriginV1 {
                    module: Some(module.clone()),
                    package: None,
                    project: None,
                },
                contracts: None,
                attributes: vec![],
                attributes_frozen: false,
            },
        });
        constants.push(ConstantRecipeV1::ClosureTemplate {
            prototype: PrototypeId(1),
            module: module.clone(),
            lexical_class: None,
            super_anchor: None,
        });
        constants.push(ConstantRecipeV1::ClosureTemplate {
            prototype: PrototypeId(2),
            module: module.clone(),
            lexical_class: None,
            super_anchor: None,
        });
        constants.push(ConstantRecipeV1::Symbol { text: "field".to_owned() });

        let mut root_constants = (0..class_names.len()).map(|index| ConstantId(index as u32)).collect::<Vec<_>>();
        root_constants.push(ConstantId(method_constant as u32));
        root_constants.push(ConstantId(selector_constant as u32));
        let selector_local = class_names.len() + 1;
        let method_local = class_names.len();
        let mut root_code = Vec::new();
        for (index, _) in class_names.iter().enumerate() {
            root_code.push(I::Nil {});
            root_code.push(I::Class { operand0: index as u16 });
            root_code.push(I::Constant { operand0: method_local as u16 });
            root_code.push(I::Method {
                operand0: selector_local as u16,
                operand1: is_static,
            });
            if index + 1 != class_names.len() {
                root_code.push(I::Pop {});
            }
        }
        root_code.push(I::Return {});

        let body = PortablePrototypeV1 {
            needs_intrinsic_context: false,
            owner: PrototypeOwnerV1::Nested {
                parent: PrototypeId(0),
                ordinal: 17,
            },
            code: vec![
                I::Closure { operand0: 0 },
                I::Pop {},
                I::GetSelf {},
                I::GetField { operand0: field_slot },
                I::Return {},
            ],
            constants: vec![ConstantId(child_template_constant as u32)],
            max_slots: 1,
            arity: 0,
            upvalues: vec![],
            parameters: ParameterShapeV1 {
                fixed_positionals: 0,
                fixed_labels: vec![],
                rest: None,
            },
            name: "field".to_owned(),
            local_names: vec![],
            source: SourceMapId(0),
            semantics: SemanticPoolId(0),
            send_sites: Vec::new(),
            proxy_creation_sites: Vec::new(),
            family_restriction_sites: Vec::new(),
            resolved_call_environments: Vec::new(),
            variant_constructions: Vec::new(),
            case_trait_sites: Vec::new(),
            case_provenance_anchors: Vec::new(),
            spans: vec![],
        };
        let root = PortablePrototypeV1 {
            needs_intrinsic_context: false,
            owner: PrototypeOwnerV1::ModuleInitializer { module: module.clone() },
            code: root_code,
            constants: root_constants,
            max_slots: 0,
            arity: 0,
            upvalues: vec![],
            parameters: ParameterShapeV1 {
                fixed_positionals: 0,
                fixed_labels: vec![],
                rest: None,
            },
            name: "<module>".to_owned(),
            local_names: vec![],
            source: SourceMapId(0),
            semantics: SemanticPoolId(0),
            send_sites: Vec::new(),
            proxy_creation_sites: Vec::new(),
            family_restriction_sites: Vec::new(),
            resolved_call_environments: Vec::new(),
            variant_constructions: Vec::new(),
            case_trait_sites: Vec::new(),
            case_provenance_anchors: Vec::new(),
            spans: vec![],
        };
        let child = PortablePrototypeV1 {
            needs_intrinsic_context: false,
            owner: PrototypeOwnerV1::Nested {
                parent: PrototypeId(1),
                ordinal: 0,
            },
            code: vec![I::GetSelf {}, I::GetField { operand0: field_slot }, I::Return {}],
            constants: vec![],
            max_slots: 1,
            arity: 0,
            upvalues: vec![],
            parameters: ParameterShapeV1 {
                fixed_positionals: 0,
                fixed_labels: vec![],
                rest: None,
            },
            name: "field block".to_owned(),
            local_names: vec![],
            source: SourceMapId(0),
            semantics: SemanticPoolId(0),
            send_sites: Vec::new(),
            proxy_creation_sites: Vec::new(),
            family_restriction_sites: Vec::new(),
            resolved_call_environments: Vec::new(),
            variant_constructions: Vec::new(),
            case_trait_sites: Vec::new(),
            case_provenance_anchors: Vec::new(),
            spans: vec![],
        };
        let mut image = empty_image();
        image.prototypes = vec![root, body, child];
        image.constants = constants;
        let mut context = ExecutableValidationContext::default();
        for name in class_names {
            let declaration = StableDeclarationRef {
                module: module.clone(),
                path: vec![(*name).into()].into(),
            };
            context.class_declarations.insert(declaration.clone());
            for side in [StableDispatchSide::Instance, StableDispatchSide::Class] {
                let count = if (side == StableDispatchSide::Class) == is_static { field_count } else { 0 };
                image.classes.push(PortableClassRecipeV2 {
                    class: StableClassRefV1 {
                        declaration: declaration.clone(),
                        side,
                    },
                    allocation: PortableClassAllocationV1::SourceDeclared,
                    superclass: None,
                    metaclass: None,
                    fields: if count == 0 {
                        vec![]
                    } else {
                        vec![PortableFieldLayoutV1 {
                            name: "field".to_owned(),
                            slot: 0,
                        }]
                    },
                    field_count: count,
                    immutable_slots: vec![],
                    native_repr: false,
                    sealed: false,
                    is_abstract: false,
                    is_base: false,
                });
            }
        }
        (image, context)
    }

    #[test]
    fn method_recipe_validates_flattened_body_parameter_slots() {
        use telos_compiler_artifact::executable::constant::{ConstantRecipeV1, MethodSignatureKindV1};

        let (mut image, _) = field_method_fixture(&[], false, 0, 0);
        let ConstantRecipeV1::Method { recipe } = &mut image.constants[0] else {
            panic!("fixture method recipe");
        };
        recipe.signature.selector = "combine(left,right)".to_owned();
        recipe.signature.kind = MethodSignatureKindV1::Method { slots: 2 };
        recipe.signature.positional_arity = 0;
        image.prototypes[1].parameters.fixed_positionals = 2;

        assert!(validate_method_recipes(&image).is_ok());

        image.prototypes[1].parameters.fixed_positionals = 1;
        assert!(matches!(
            validate_method_recipes(&image),
            Err(ExecutableValidationError::InvalidExecutableReference {
                table: "method recipes",
                detail,
                ..
            }) if detail.contains("frame parameters disagree")
        ));
    }

    #[test]
    fn method_installation_authorizes_nested_field_receiver() {
        let (image, context) = field_method_fixture(&["Foo"], false, 0, 1);
        validate_executable_provenance(&image, &context).unwrap();
    }

    #[test]
    fn class_side_method_uses_static_portable_field_layout() {
        let (image, context) = field_method_fixture(&["Foo"], true, 0, 1);
        validate_executable_provenance(&image, &context).unwrap();
    }

    #[test]
    fn enum_instruction_proves_exact_class_receiver_for_method_install() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::prototype::SemanticPoolId;
        use telos_compiler_artifact::executable::semantic::{PortableAdtRepresentationV1, PortableEnumSpecV1, PortableSemanticPoolV1};

        let (mut image, mut context) = field_method_fixture(&["Foo"], true, 0, 1);
        let declaration = image.classes[0].class.declaration.clone();
        context.class_declarations.remove(&declaration);
        context.enum_variants.insert(declaration.clone(), vec![]);
        image.prototypes[0].code = vec![
            I::Enum { operand0: 0 },
            I::Constant { operand0: 1 },
            I::Method { operand0: 2, operand1: true },
            I::Return {},
        ];
        image.prototypes[0].semantics = SemanticPoolId(0);
        image.semantic_pools = vec![PortableSemanticPoolV1 {
            type_recipes: vec![],
            kind_recipes: vec![],
            enum_specs: vec![PortableEnumSpecV1 {
                owner: declaration,
                representation: PortableAdtRepresentationV1::TaggedHeap,
                variants: vec![],
            }],
            variant_targets: vec![],
            data_specs: vec![],
            data_targets: vec![],
            data_constructions: vec![],
            anonymous_products: vec![],
            call_environments: vec![],
            associated_targets: vec![],
            family_descriptors: vec![],
            conditional_families: vec![],
            acquired_families: Vec::new(),
            trait_family_members: Vec::new(),
            assumed_family_members: Vec::new(),
            existential_family_members: Vec::new(),
            family_operations: vec![],
            family_candidate_sets: vec![],
            trait_invocations: vec![],
            trait_requirement_invocations: vec![],
            type_parameter_class_receivers: vec![],
            type_tests: vec![],
            runtime_test_carriers: vec![],
            exact_value_types: vec![],
            existential_requirement_invocations: vec![],
            existential_packs: vec![],
            checked_existential_packs: vec![],
            trait_call_selectors: vec![],
            proxy_creation_specs: vec![],
            family_restriction_specs: vec![],
            type_test_surfaces: Vec::new(),
            variant_constructions: Vec::new(),
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            provenance: None,
        }];

        validate_executable_provenance(&image, &context).unwrap();
    }

    #[test]
    fn data_instruction_proves_exact_class_receiver_for_method_install() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::prototype::SemanticPoolId;
        use telos_compiler_artifact::executable::semantic::{PortableDataSpecV1, PortableSemanticPoolV1};

        let (mut image, mut context) = field_method_fixture(&["Foo"], true, 0, 1);
        let declaration = image.classes[0].class.declaration.clone();
        context.class_declarations.remove(&declaration);
        context.data_declarations.insert(declaration.clone());
        image.prototypes[0].code = vec![
            I::Data { operand0: 0 },
            I::Constant { operand0: 1 },
            I::Method { operand0: 2, operand1: true },
            I::Return {},
        ];
        image.prototypes[0].semantics = SemanticPoolId(0);
        image.semantic_pools = vec![PortableSemanticPoolV1 {
            type_recipes: vec![],
            kind_recipes: vec![],
            enum_specs: vec![],
            variant_targets: vec![],
            data_specs: vec![PortableDataSpecV1 {
                owner: declaration,
                layout: None,
                components: vec![],
            }],
            data_targets: vec![],
            data_constructions: vec![],
            anonymous_products: vec![],
            call_environments: vec![],
            associated_targets: vec![],
            family_descriptors: vec![],
            conditional_families: vec![],
            acquired_families: Vec::new(),
            trait_family_members: Vec::new(),
            assumed_family_members: Vec::new(),
            existential_family_members: Vec::new(),
            family_operations: vec![],
            family_candidate_sets: vec![],
            trait_invocations: vec![],
            trait_requirement_invocations: vec![],
            type_parameter_class_receivers: vec![],
            type_tests: vec![],
            runtime_test_carriers: vec![],
            exact_value_types: vec![],
            existential_requirement_invocations: vec![],
            existential_packs: vec![],
            checked_existential_packs: vec![],
            trait_call_selectors: vec![],
            proxy_creation_specs: vec![],
            family_restriction_specs: vec![],
            type_test_surfaces: Vec::new(),
            variant_constructions: Vec::new(),
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            provenance: None,
        }];

        validate_executable_provenance(&image, &context).unwrap();
    }

    #[test]
    fn provenance_in_place_join_matches_original_lattice() {
        let facts = [
            ProvenanceFact::Unknown,
            ProvenanceFact::Conflict,
            ProvenanceFact::Exact(RuntimeValueProvenance::Method { constant: 1 }),
            ProvenanceFact::Exact(RuntimeValueProvenance::Method { constant: 2 }),
        ];
        for left in &facts {
            for right in &facts {
                let expected = join_provenance(left, right);
                let mut existing = vec![left.clone()];
                let changed = merge_provenance_values(&mut existing, vec![right.clone()]);
                assert_eq!(existing, vec![expected.clone()]);
                assert_eq!(changed, *left != expected);
            }
        }
    }

    #[test]
    fn scratch_local_release_preserves_exact_class_receiver_provenance() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;

        let (mut image, context) = field_method_fixture(&["Foo"], false, 0, 1);
        image.prototypes[0].code = vec![
            I::Nil {},
            I::Class { operand0: 0 },
            I::ReserveScratchLocal { operand0: 0 },
            I::ReleaseScratchLocal { operand0: 0 },
            I::Constant { operand0: 1 },
            I::Method { operand0: 2, operand1: false },
            I::Return {},
        ];

        validate_executable_provenance(&image, &context).unwrap();
    }

    #[test]
    fn unknown_method_installation_receiver_rejects_field_authority() {
        let (mut image, context) = field_method_fixture(&["Missing"], false, 0, 1);
        image.constants[0] = ConstantRecipeV1::Symbol { text: "Absent".to_owned() };
        assert!(matches!(
            validate_executable_provenance(&image, &context),
            Err(ExecutableValidationError::UnknownMethodInstallationReceiver { body_prototype: Some(1), .. })
        ));
    }

    #[test]
    fn conflicting_method_installations_reject_shared_body() {
        let (image, context) = field_method_fixture(&["Foo", "Bar"], false, 0, 1);
        assert!(matches!(
            validate_executable_provenance(&image, &context),
            Err(ExecutableValidationError::ConflictingMethodInstallation { body_prototype: Some(1), .. })
        ));
    }

    #[test]
    fn field_slot_equal_to_field_count_is_rejected() {
        let (image, context) = field_method_fixture(&["Foo"], false, 1, 1);
        let result = validate_executable_provenance(&image, &context);
        assert!(
            matches!(result, Err(ExecutableValidationError::FieldSlotOutOfRange { slot: 1, field_count: 1, .. })),
            "unexpected result: {result:?}"
        );
    }

    #[test]
    fn forged_closure_creation_parent_cannot_borrow_another_frames_captures() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::prototype::PrototypeId;

        let (mut image, context) = field_method_fixture(&["Foo"], false, 0, 1);
        image.prototypes[2].owner = PrototypeOwnerV1::Nested {
            parent: PrototypeId(0),
            ordinal: 0,
        };
        image.prototypes[2].upvalues = vec![UpvalueCaptureV1::Local(0)];
        image.prototypes[2].code = vec![I::GetUpvalue { operand0: 0 }, I::GetField { operand0: 0 }, I::Return {}];

        assert!(matches!(
            validate_executable_provenance(&image, &context),
            Err(ExecutableValidationError::InvalidClosureCapture { child: 2, parent: 1, .. })
        ));
    }

    #[test]
    fn closure_capture_proves_exact_instance_receiver_upvalue() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;

        let (mut image, context) = field_method_fixture(&["Foo"], false, 0, 1);
        image.prototypes[2].upvalues = vec![UpvalueCaptureV1::Local(0)];
        image.prototypes[2].code = vec![I::GetUpvalue { operand0: 0 }, I::GetField { operand0: 0 }, I::Return {}];
        validate_executable_provenance(&image, &context).unwrap();
    }

    #[test]
    fn cyclic_closure_creation_preserves_immutable_exact_receiver_capture() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;

        let (mut image, context) = field_method_fixture(&["Foo"], false, 0, 1);
        image.prototypes[1].code = vec![
            I::Closure { operand0: 0 },
            I::Pop {},
            I::True {},
            I::JumpIfFalse { operand0: 1 },
            I::Jump { operand0: -5 },
            I::GetSelf {},
            I::GetField { operand0: 0 },
            I::Return {},
        ];
        image.prototypes[2].upvalues = vec![UpvalueCaptureV1::Local(0)];
        image.prototypes[2].code = vec![I::GetUpvalue { operand0: 0 }, I::GetField { operand0: 0 }, I::Return {}];

        validate_executable_provenance(&image, &context).unwrap();
    }

    #[test]
    fn closure_capture_proves_exact_class_side_receiver_upvalue() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;

        let (mut image, context) = field_method_fixture(&["Foo"], true, 0, 1);
        image.prototypes[2].upvalues = vec![UpvalueCaptureV1::Local(0)];
        // Checked reads name their binding through the child's local
        // constant table; keep the fixture valid at that structural boundary.
        let name = *image.prototypes[0].constants.last().unwrap();
        image.prototypes[2].constants = vec![name];
        image.prototypes[2].code = vec![I::GetUpvalueChecked { operand0: 0, operand1: 0 }, I::GetField { operand0: 0 }, I::Return {}];
        validate_executable_provenance(&image, &context).unwrap();
    }

    #[test]
    fn nested_forwarded_upvalue_preserves_exact_receiver() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::prototype::{ConstantId, PrototypeId};

        let (mut image, context) = field_method_fixture(&["Foo"], false, 0, 1);
        image.prototypes[2].upvalues = vec![UpvalueCaptureV1::Local(0)];
        let grandchild_constant = ConstantId(image.constants.len() as u32);
        image.constants.push(ConstantRecipeV1::ClosureTemplate {
            prototype: PrototypeId(3),
            module: test_module(),
            lexical_class: None,
            super_anchor: None,
        });
        image.prototypes[2].constants = vec![grandchild_constant];
        image.prototypes[2].code = vec![
            I::Closure { operand0: 0 },
            I::Pop {},
            I::GetUpvalue { operand0: 0 },
            I::GetField { operand0: 0 },
            I::Return {},
        ];
        let mut grandchild = image.prototypes[2].clone();
        grandchild.owner = PrototypeOwnerV1::Nested {
            parent: PrototypeId(2),
            ordinal: 0,
        };
        grandchild.upvalues = vec![UpvalueCaptureV1::Upvalue(0)];
        grandchild.constants.clear();
        grandchild.code = vec![I::GetUpvalue { operand0: 0 }, I::GetField { operand0: 0 }, I::Return {}];
        image.prototypes.push(grandchild);

        validate_executable_provenance(&image, &context).unwrap();
    }

    #[test]
    fn nested_capture_index_matches_scan_including_sibling_and_forwarded_writes() {
        use PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::prototype::PrototypeId;
        let (mut image, _) = field_method_fixture(&["Foo"], false, 0, 1);
        image.prototypes[2].upvalues = vec![UpvalueCaptureV1::Local(0)];
        let mut sibling = image.prototypes[2].clone();
        sibling.owner = PrototypeOwnerV1::Nested {
            parent: PrototypeId(1),
            ordinal: 1,
        };
        sibling.upvalues = vec![UpvalueCaptureV1::Local(0)];
        sibling.code = vec![I::Nil {}, I::SetUpvalue { operand0: 0 }, I::Return {}];
        image.prototypes.push(sibling);
        let mut descendant = image.prototypes[2].clone();
        descendant.owner = PrototypeOwnerV1::Nested {
            parent: PrototypeId(2),
            ordinal: 0,
        };
        descendant.upvalues = vec![UpvalueCaptureV1::Upvalue(0)];
        descendant.code = vec![I::Nil {}, I::SetUpvalue { operand0: 0 }, I::Return {}];
        image.prototypes.push(descendant);
        for mode in 0..3 {
            if mode == 1 {
                image.prototypes[3].code = vec![I::Nil {}, I::Return {}];
            } else if mode == 2 {
                image.prototypes[4].code = vec![I::Nil {}, I::Return {}];
            }
            let index = NestedPrototypeIndex::new(&image);
            assert!(index.0.is_some());
            let scan = NestedPrototypeIndex(None);
            for parent in 0..=image.prototypes.len() {
                for site in 0..=image.prototypes.get(parent).map_or(0, |p| p.code.len()) {
                    for slot in 0..3 {
                        for capture in [UpvalueCaptureV1::Local(slot), UpvalueCaptureV1::Upvalue(slot)] {
                            assert_eq!(
                                captured_cell_may_change(&image, &index, parent, site, capture),
                                captured_cell_may_change(&image, &scan, parent, site, capture)
                            );
                        }
                    }
                }
            }
            assert_eq!(captured_cell_may_change(&image, &index, 1, 0, UpvalueCaptureV1::Local(0)), mode != 2);
        }
    }

    #[test]
    fn closure_capture_rejects_unknown_local_receiver() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;

        let (mut image, context) = field_method_fixture(&["Foo"], false, 0, 1);
        image.prototypes[1].code = vec![
            I::Nil {},
            I::SetLocal { operand0: 0 },
            I::Closure { operand0: 0 },
            I::Pop {},
            I::GetSelf {},
            I::GetField { operand0: 0 },
            I::Return {},
        ];
        image.prototypes[2].upvalues = vec![UpvalueCaptureV1::Local(0)];
        image.prototypes[2].code = vec![I::GetUpvalue { operand0: 0 }, I::GetField { operand0: 0 }, I::Return {}];

        assert!(matches!(
            validate_executable_provenance(&image, &context),
            Err(ExecutableValidationError::UnknownFieldReceiver { prototype: 2, .. })
        ));
    }

    #[test]
    fn closure_capture_rejects_parent_write_after_creation() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;

        let (mut image, context) = field_method_fixture(&["Foo"], false, 0, 1);
        image.prototypes[1].code = vec![
            I::Closure { operand0: 0 },
            I::Pop {},
            I::Nil {},
            I::SetLocal { operand0: 0 },
            I::GetSelf {},
            I::GetField { operand0: 0 },
            I::Return {},
        ];
        image.prototypes[2].upvalues = vec![UpvalueCaptureV1::Local(0)];
        image.prototypes[2].code = vec![I::GetUpvalue { operand0: 0 }, I::GetField { operand0: 0 }, I::Return {}];

        assert!(matches!(
            validate_executable_provenance(&image, &context),
            Err(ExecutableValidationError::UnknownFieldReceiver { prototype: 2, .. })
        ));
    }

    #[test]
    fn backward_branch_cannot_hide_post_capture_local_write() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;

        let (mut image, context) = field_method_fixture(&["Foo"], false, 0, 1);
        // The write is textually before Closure, but control flow reaches it
        // afterwards without repeating the creation site.
        image.prototypes[1].code = vec![
            I::Jump { operand0: 3 },
            I::Nil {},
            I::SetLocal { operand0: 0 },
            I::Return {},
            I::Closure { operand0: 0 },
            I::Pop {},
            I::Jump { operand0: -6 },
        ];
        image.prototypes[2].upvalues = vec![UpvalueCaptureV1::Local(0)];
        image.prototypes[2].code = vec![I::GetUpvalue { operand0: 0 }, I::GetField { operand0: 0 }, I::Return {}];

        assert!(matches!(
            validate_executable_provenance(&image, &context),
            Err(ExecutableValidationError::UnknownFieldReceiver { prototype: 2, .. })
        ));
    }

    #[test]
    fn closure_capture_rejects_mutating_shared_upvalue_cell() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;

        let (mut image, context) = field_method_fixture(&["Foo"], false, 0, 1);
        image.prototypes[2].upvalues = vec![UpvalueCaptureV1::Local(0)];
        image.prototypes[2].code = vec![
            I::Nil {},
            I::SetUpvalue { operand0: 0 },
            I::GetUpvalue { operand0: 0 },
            I::GetField { operand0: 0 },
            I::Return {},
        ];

        assert!(matches!(
            validate_executable_provenance(&image, &context),
            Err(ExecutableValidationError::UnknownFieldReceiver { prototype: 2, .. })
        ));
    }

    #[test]
    fn conflicting_captured_values_do_not_select_first_activation() {
        use telos_compiler_artifact::executable::prototype::UpvalueCaptureV1;
        let (mut image, _) = field_method_fixture(&["Foo", "Bar"], false, 0, 1);
        image.prototypes[2].upvalues = vec![UpvalueCaptureV1::Local(0)];
        let mut activations = vec![None::<PrototypeActivationProvenance>; image.prototypes.len()];
        let mut pending = std::collections::VecDeque::new();
        for (index, declaration) in image.classes.iter().filter(|row| row.class.side == StableDispatchSide::Instance).enumerate() {
            let incoming = PrototypeActivationProvenance {
                receiver: ProvenanceFact::Unknown,
                conformance_caller: ProvenanceFact::Unknown,
                upvalues: vec![ProvenanceFact::Exact(RuntimeValueProvenance::ClassObject {
                    declaration: declaration.class.declaration.clone(),
                    allocation: AllocationIdentity::Constant(index),
                })],
            };
            merge_activation(&mut activations, &mut pending, 2, incoming).unwrap();
        }
        assert!(matches!(activations[2].as_ref().unwrap().upvalues[0], ProvenanceFact::Conflict));
    }

    #[test]
    fn closure_capture_field_slot_must_fit_proven_layout() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;

        let (mut image, context) = field_method_fixture(&["Foo"], false, 0, 1);
        image.prototypes[2].upvalues = vec![UpvalueCaptureV1::Local(0)];
        image.prototypes[2].code = vec![I::GetUpvalue { operand0: 0 }, I::GetField { operand0: 1 }, I::Return {}];

        assert!(matches!(
            validate_executable_provenance(&image, &context),
            Err(ExecutableValidationError::FieldSlotOutOfRange {
                prototype: 2,
                slot: 1,
                field_count: 1,
                ..
            })
        ));
    }

    /// One source-declared instance class `Shape` with the given recipe policy,
    /// against a snapshot carrying `hierarchy_policy` and `instantiation`.
    fn class_policy_fixture(
        recipe: (bool, bool, bool),
        hierarchy_policy: Option<telos_semantic::types::relation::ClassInheritancePolicy>,
        instantiation: Option<telos_semantic::ClassInstantiationProduct>,
    ) -> Result<(), ExecutableValidationError> {
        class_policy_fixture_with(
            telos_compiler_artifact::executable::module::PortableClassAllocationV1::SourceDeclared,
            recipe,
            hierarchy_policy,
            instantiation,
        )
    }

    fn class_policy_fixture_with(
        allocation: telos_compiler_artifact::executable::module::PortableClassAllocationV1,
        recipe: (bool, bool, bool),
        hierarchy_policy: Option<telos_semantic::types::relation::ClassInheritancePolicy>,
        instantiation: Option<telos_semantic::ClassInstantiationProduct>,
    ) -> Result<(), ExecutableValidationError> {
        use std::sync::Arc;
        use telos_compiler_artifact::executable::module::PortableClassRecipeV2;
        use telos_semantic::identity::{DeclarationId, ModuleId};

        let declaration = DeclarationId::new(ModuleId::universe_root(), "Shape".into());
        let class = StableClassRefV1 {
            declaration: telos_semantic::metadata::stable_identity::to_stable_declaration(&declaration),
            side: StableDispatchSide::Instance,
        };
        let (is_base, sealed, is_abstract) = recipe;
        let mut image = empty_image();
        image.compatibility =
            telos_compiler_artifact::executable::compatibility::ExecutableCompatibilityV1::current_v5(CompilationProfileV1::Debug, &[], &[]).unwrap();
        image.classes.push(PortableClassRecipeV2 {
            class,
            allocation,
            superclass: None,
            metaclass: None,
            fields: vec![],
            field_count: 0,
            immutable_slots: vec![],
            native_repr: false,
            sealed,
            is_abstract,
            is_base,
        });

        let mut hierarchy = telos_semantic::MapTypeHierarchy::new();
        if let Some(policy) = hierarchy_policy {
            hierarchy.insert_inheritance_policy(declaration.clone(), policy);
        }
        let mut table = telos_semantic::ClassInstantiationTable::new();
        if let Some(product) = instantiation {
            table.insert(declaration, product);
        }
        let snapshot = telos_semantic::SemanticSnapshot::new(
            telos_semantic::WorkspaceId::from_raw(1),
            telos_semantic::SemanticRevision::from_raw(1),
            1,
            Arc::new(telos_semantic::TypeStore::new()),
            Arc::new(Default::default()),
            Arc::new(Default::default()),
            Arc::new(telos_semantic::SurfaceDispatchResolver::new()),
            Arc::new(telos_semantic::CallableSignatureTable::new()),
            Arc::new(telos_semantic::DeclarationTypeTable::new()),
            Arc::new(hierarchy),
            Arc::new(Default::default()),
            Arc::new(telos_modules::graph::SemanticGraph::default()),
        )
        .with_class_instantiation(Arc::new(table));
        validate_class_policy_authority(&image, &[], &snapshot)
    }

    fn open_policy() -> Option<telos_semantic::types::relation::ClassInheritancePolicy> {
        Some(telos_semantic::types::relation::ClassInheritancePolicy {
            is_base: true,
            is_sealed: false,
        })
    }

    fn product(declared_abstract: bool) -> Option<telos_semantic::ClassInstantiationProduct> {
        Some(telos_semantic::ClassInstantiationProduct {
            declared_abstract,
            unresolved: Default::default(),
        })
    }

    #[test]
    fn class_policy_authority_accepts_a_recipe_matching_canonical_policy_and_abstractness() {
        class_policy_fixture((true, false, false), open_policy(), product(false)).expect("matching concrete recipe");
        class_policy_fixture((true, false, true), open_policy(), product(true)).expect("matching declared-abstract recipe");
    }

    #[test]
    fn class_policy_authority_rejects_missing_rows_instead_of_skipping() {
        assert!(
            class_policy_fixture((true, false, false), None, product(false)).is_err(),
            "missing inheritance policy"
        );
        assert!(
            class_policy_fixture((true, false, false), open_policy(), None).is_err(),
            "missing instantiation facts"
        );
    }

    #[test]
    fn class_policy_authority_rejects_each_independently_mutated_recipe_flag() {
        assert!(class_policy_fixture((false, false, false), open_policy(), product(false)).is_err(), "is_base");
        assert!(class_policy_fixture((true, true, false), open_policy(), product(false)).is_err(), "sealed");
        assert!(
            class_policy_fixture((true, false, true), open_policy(), product(false)).is_err(),
            "abstract flipped on"
        );
        assert!(
            class_policy_fixture((true, false, false), open_policy(), product(true)).is_err(),
            "abstract flipped off"
        );
    }

    #[test]
    fn class_policy_authority_rejects_sealed_without_base() {
        let policy = Some(telos_semantic::types::relation::ClassInheritancePolicy {
            is_base: false,
            is_sealed: true,
        });
        assert!(class_policy_fixture((false, true, false), policy, product(false)).is_err());
    }

    #[test]
    fn class_policy_authority_treats_unresolved_requirements_as_abstract() {
        use telos_semantic::identity::{CallableId, CallableOwnerId, DeclarationId, DispatchSide, ModuleId};
        let owner = DeclarationId::new(ModuleId::universe_root(), "Shape".into());
        let requirement = telos_semantic::ClassAbstractRequirement {
            callable: CallableId::new(
                CallableOwnerId::Declaration(owner),
                telos_common::selector::Selector::decode("area"),
                DispatchSide::Instance,
            ),
        };
        let inherited = Some(telos_semantic::ClassInstantiationProduct {
            declared_abstract: false,
            unresolved: [requirement].into_iter().collect(),
        });
        class_policy_fixture((true, false, true), open_policy(), inherited.clone()).expect("unresolved requirement makes the recipe abstract");
        assert!(class_policy_fixture((true, false, false), open_policy(), inherited).is_err());
    }

    #[test]
    fn class_policy_authority_checks_primordial_rows_against_canonical_policy() {
        use telos_compiler_artifact::executable::module::PortableClassAllocationV1;
        let primordial = || PortableClassAllocationV1::Primordial {
            role: "universe:function".to_owned(),
        };
        class_policy_fixture_with(primordial(), (true, false, true), open_policy(), product(true)).expect("abstract seed matches abstract source");
        assert!(
            class_policy_fixture_with(primordial(), (true, false, false), open_policy(), product(true)).is_err(),
            "seed concrete while source declares abstract"
        );
        assert!(
            class_policy_fixture_with(primordial(), (true, false, true), open_policy(), product(false)).is_err(),
            "seed abstract while source is concrete and not a data sum"
        );
        assert!(
            class_policy_fixture_with(primordial(), (false, false, false), open_policy(), product(false)).is_err(),
            "seed base flag disagrees"
        );
        class_policy_fixture_with(primordial(), (true, false, true), None, None).expect("runtime-only primordial rows have no declaration facts");
    }

    #[test]
    fn native_trait_default_rejects_holder_or_callable_substitution() {
        use telos_compiler_artifact::executable::constant::{MethodBodyV1, MethodOriginV1, MethodRecipeV1, NativeAnchorId, VisibilityV1};
        use telos_compiler_artifact::executable::module::PortableDetachedMethodV1;
        use telos_compiler_artifact::executable::prototype::ConstantId;
        let mut image = empty_image();
        let key = telos_native_surface::ERROR_RAISE_DEFAULT;
        let callable = crate::native::trait_default_callable(key).unwrap();
        let descriptor = crate::native::trait_default_primitive_for_callable(&callable).unwrap();
        let anchor = expected_trait_default_anchor(descriptor, &telos_native_surface::catalog_fingerprint().0).unwrap();
        image.constants.push(ConstantRecipeV1::Method {
            recipe: MethodRecipeV1 {
                body: MethodBodyV1::Native { anchor: NativeAnchorId(0) },
                signature: anchor.signature.clone(),
                holder: None,
                access_owner: None,
                visibility: VisibilityV1::Public,
                origin: MethodOriginV1 {
                    module: Some(anchor.owner.declaration.module.clone()),
                    package: None,
                    project: None,
                },
                contracts: None,
                attributes: vec![],
                attributes_frozen: false,
            },
        });
        image.native_anchors.push(anchor);
        image.detached_methods.push(PortableDetachedMethodV1 {
            callable: to_stable_callable(&callable),
            method_constant: ConstantId(0),
        });
        validate_method_recipes(&image).unwrap();

        let mut wrong = image.clone();
        wrong.detached_methods[0].callable.side = StableDispatchSide::Class;
        assert!(validate_method_recipes(&wrong).is_err());
        let mut wrong = image.clone();
        wrong.detached_methods.clear();
        assert!(validate_method_recipes(&wrong).is_err());
        let mut wrong = image.clone();
        wrong.native_anchors[0].binding_key = "class-primitive".into();
        assert!(validate_method_recipes(&wrong).is_err());
        let ConstantRecipeV1::Method { recipe } = &mut image.constants[0] else {
            unreachable!()
        };
        recipe.holder = Some(image.native_anchors[0].owner.clone());
        assert!(validate_method_recipes(&image).is_err());
    }

    #[test]
    fn corrupt_or_stale_class_key_registration_fails_before_callable_publication() {
        use telos_compiler_artifact::executable::compatibility::PrimordialRoleV1;
        use telos_compiler_artifact::executable::module::{PortableClassAllocationV1, PortableClassRecipeV2};

        let mut image = empty_image();
        let mut roles = telos_native_meta::UNIVERSE_BINDINGS
            .iter()
            .map(|binding| PrimordialRoleV1 {
                role: format!("universe:{}", binding.key.name()),
                class: StableClassRefV1 {
                    declaration: to_stable_declaration(&telos_semantic::core_surface::universe_declaration(binding.key)),
                    side: StableDispatchSide::Instance,
                },
            })
            .collect::<Vec<_>>();
        roles.sort_by(|left, right| left.role.cmp(&right.role));
        image.bootstrap.native_runtime_roles = roles.iter().map(|role| role.role.clone()).collect();
        image.classes = roles
            .iter()
            .map(|role| PortableClassRecipeV2 {
                class: role.class.clone(),
                allocation: PortableClassAllocationV1::Primordial { role: role.role.clone() },
                superclass: None,
                metaclass: None,
                fields: vec![],
                field_count: 0,
                immutable_slots: vec![],
                native_repr: false,
                sealed: false,
                is_abstract: false,
                is_base: false,
            })
            .collect();
        image.primordial_roles = roles;

        validate_primordial_roles(&image).expect("canonical primordial role table must validate");

        let error_index = image
            .primordial_roles
            .iter()
            .position(|role| role.role == "universe:Error")
            .expect("transitional Error primordial role");
        let trait_decl = to_stable_declaration(&telos_semantic::core_surface::registered_error_trait().declaration);

        // 1. Pointing the native Error class key at the canonical Error trait fails.
        let mut trait_as_class = image.clone();
        trait_as_class.primordial_roles[error_index].class.declaration = trait_decl.clone();
        trait_as_class.classes[error_index].class.declaration = trait_decl;
        assert!(matches!(
            validate_primordial_roles(&trait_as_class),
            Err(ExecutableValidationError::PrimordialRoleMismatch { role }) if role == "universe:Error"
        ));

        // 2. A stale or renamed class key fails before any callable is published.
        let mut stale_key = image.clone();
        stale_key.primordial_roles[error_index].role = "universe:StaleError".into();
        stale_key.bootstrap.native_runtime_roles[error_index] = "universe:StaleError".into();
        stale_key.classes[error_index].allocation = PortableClassAllocationV1::Primordial {
            role: "universe:StaleError".into(),
        };
        assert!(matches!(
            validate_primordial_roles(&stale_key),
            Err(ExecutableValidationError::PrimordialRoleMismatch { role }) if role == "universe:StaleError"
        ));

        // 3. Dropping the primordial class recipe fails with PrimordialClassMissing.
        let mut missing_class = image.clone();
        missing_class.classes.remove(error_index);
        assert!(matches!(
            validate_primordial_roles(&missing_class),
            Err(ExecutableValidationError::PrimordialClassMissing { role }) if role == "universe:Error"
        ));

        // 4. Reclassifying a primordial class key as source-allocated fails.
        let mut non_primordial = image.clone();
        non_primordial.classes[error_index].allocation = PortableClassAllocationV1::SourceDeclared;
        assert!(matches!(
            validate_primordial_roles(&non_primordial),
            Err(ExecutableValidationError::PrimordialRoleMismatch { role }) if role == "universe:Error"
        ));

        // 5. Corrupting the bootstrap native runtime role list fails.
        let mut bad_bootstrap_roles = image.clone();
        bad_bootstrap_roles.bootstrap.native_runtime_roles[error_index] = "universe:CorruptError".into();
        assert!(matches!(
            validate_primordial_roles(&bad_bootstrap_roles),
            Err(ExecutableValidationError::PrimordialRoleMismatch { role }) if role == "bootstrap native runtime role list"
        ));

        // 6. Extra/duplicate primordial role entry fails count validation.
        let mut extra_role = image;
        extra_role.primordial_roles.push(extra_role.primordial_roles[error_index].clone());
        assert!(matches!(
            validate_primordial_roles(&extra_role),
            Err(ExecutableValidationError::PrimordialRoleCount { .. })
        ));
    }

    fn empty_image() -> ExecutableImageV1 {
        use telos_compiler_artifact::executable::{compatibility::ExecutableCompatibilityV1, module::PortableBootstrapPlanV1};
        ExecutableImageV1 {
            compatibility: ExecutableCompatibilityV1::current(CompilationProfileV1::Debug, &[], &[]).unwrap(),
            modules: vec![],
            prototypes: vec![],
            constants: vec![],
            semantic_pools: vec![],
            classes: vec![],
            native_anchors: vec![],
            primordial_roles: vec![],
            source_maps: vec![],
            detached_methods: vec![],
            bootstrap: PortableBootstrapPlanV1 {
                native_runtime_roles: vec![],
                eager_modules: vec![],
                deferred_modules: vec![],
                required_declarations: vec![],
            },
        }
    }

    fn test_module() -> StableModuleRef {
        StableModuleRef {
            project: telos_type_meta::identity::StableProjectRef::Builtin {
                namespace: "universe".into(),
                version: "0.1.0".into(),
            },
            path: vec!["object".into()].into(),
        }
    }

    #[test]
    fn case_provenance_requires_semantic_authority_after_structural_preflight() {
        use telos_compiler_artifact::ValidationLimits;
        use telos_compiler_artifact::executable::compatibility::ExecutableCompatibilityV1;
        use telos_compiler_artifact::executable::module::{PortableModuleV1, PortableSourceMapV1};
        use telos_compiler_artifact::executable::prototype::PortableCaseTraitSiteV1;
        use telos_compiler_artifact::executable::prototype::{PrototypeId, SourceMapId};
        use telos_compiler_artifact::executable::semantic::{PortableTraitRequirementInvocationV1, PortableTraitRequirementV1};
        use telos_type_meta::allocation::AllocationBudget;
        use telos_type_meta::identity::{StableDeclarationRef, StableDispatchSide, StableVariantRef};

        let source: Arc<str> = Arc::from("class Probe { compare() -> Bool { true } }");
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let semantic_module = telos_modules::identity::ModuleId::universe(telos_modules::identity::ModulePath::from_components(vec![
            telos_modules::identity::ModuleComponent::from_identifier("object").unwrap(),
        ]));
        let snapshot = telos_semantic::analyze_single_module(semantic_module, source, Arc::new(parsed))
            .unwrap()
            .snapshot;
        let mut image = empty_image();
        image.prototypes.push(probe_prototype(vec![PortableInstructionV1::Return {}]));
        assert!(validate_case_trait_sites(&image, &snapshot).is_ok());

        image.prototypes[0].code = vec![PortableInstructionV1::InvokeCaseTraitRequirement {
            slot: 0,
            case_local: 0,
            variant: 0,
        }];
        assert!(matches!(
            validate_case_trait_sites(&image, &snapshot),
            Err(ExecutableValidationError::InvalidInstruction {
                operand: "case-trait owner",
                ..
            })
        ));

        image.prototypes[0].code = vec![PortableInstructionV1::Return {}];
        image.prototypes[0]
            .case_trait_sites
            .push(PortableCaseTraitSiteV1 { instruction: 0, operation: 0 });
        assert!(matches!(
            validate_case_trait_sites(&image, &snapshot),
            Err(ExecutableValidationError::InvalidInstruction {
                operand: "case-trait owner",
                ..
            })
        ));

        // Exercise the actual package admission path with a wire-valid case image.
        let module = test_module();
        let declaration = StableDeclarationRef {
            module: module.clone(),
            path: vec!["Probe".into()].into(),
        };
        let mut image = empty_image();
        image.compatibility = ExecutableCompatibilityV1::current_v31(CompilationProfileV1::Debug, &[], &[]).unwrap();
        image.modules.push(PortableModuleV1 {
            identity: module.clone(),
            initializer: PrototypeId(0),
            linked_reads: vec![],
            source: SourceMapId(0),
            eager: false,
        });
        image.bootstrap.deferred_modules.push(module.clone());
        image.source_maps.push(PortableSourceMapV1 {
            logical_uri: "universe://object.telos".into(),
            module: module.clone(),
            line_starts: vec![0],
            source_span: None,
        });
        image
            .prototypes
            .push(probe_prototype(vec![PortableInstructionV1::Nil {}, PortableInstructionV1::Return {}]));
        let mut callable = probe_prototype(vec![
            PortableInstructionV1::Jump { operand0: 1 },
            PortableInstructionV1::InvokeCaseTraitRequirement {
                slot: 0,
                case_local: 0,
                variant: 0,
            },
            PortableInstructionV1::Nil {},
            PortableInstructionV1::Return {},
        ]);
        callable.owner = PrototypeOwnerV1::Callable {
            callable: snapshot
                .callable_signatures
                .iter()
                .map(|(id, _)| to_stable_callable(id))
                .find(|id| callable_module(id) == &module && id.selector.starts_with("compare"))
                .expect("fixture has a package-owned callable signature"),
        };
        callable.case_trait_sites.push(PortableCaseTraitSiteV1 { instruction: 1, operation: 0 });
        image.prototypes.push(callable);
        let mut pool = empty_semantic_pool();
        pool.variant_targets.push(StableVariantRef {
            owner: declaration.clone(),
            selector: "Item".into(),
        });
        pool.trait_requirement_invocations.push(PortableTraitRequirementInvocationV1 {
            requirement: PortableTraitRequirementV1 {
                owner: declaration,
                selector: "compare".into(),
                side: StableDispatchSide::Instance,
            },
            requirement_slot: 0,
            call_environment: None,
        });
        image.semantic_pools.push(pool);
        let limits = ExecutableImageLimitsV1::default();
        let bytes = image.encode().expect("V31 case image encodes structurally");
        let image = ExecutableImageV1::decode(&bytes, &ValidationLimits::default(), &limits, &mut AllocationBudget::new(8 * 1024 * 1024))
            .expect("V31 case image decodes structurally");
        require_executable_schema(&image).expect("V31 reaches core admission");
        let scope = BTreeSet::from([module]);
        let result = validate_package_executable_image(Arc::new(image.clone()), &scope, &[], &BTreeSet::new(), &snapshot, &limits);
        match result {
            Err(ExecutableValidationError::InvalidInstruction {
                operand: "case operation",
                detail,
                ..
            }) => {
                assert_eq!(detail, "operation ordinal has no checked case-trait certificate");
            }
            Err(error) => panic!("unexpected admission error: {error:?}"),
            Ok(_) => panic!("uncertified case provenance admission unexpectedly succeeded"),
        }

        let mut ordinary = image.clone();
        ordinary.prototypes[1].code = vec![PortableInstructionV1::Nil {}, PortableInstructionV1::Return {}];
        ordinary.prototypes[1].spans = vec![telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 }; 2];
        ordinary.prototypes[1].case_trait_sites.clear();
        ordinary.semantic_pools[0] = empty_semantic_pool();
        if let Err(error) = validate_package_executable_image(Arc::new(ordinary), &scope, &[], &BTreeSet::new(), &snapshot, &limits) {
            panic!("ordinary package executable must pass preflight: {error:?}");
        }

        let mut unknown_callable = image.clone();
        let PrototypeOwnerV1::Callable { callable } = &mut unknown_callable.prototypes[1].owner else {
            unreachable!()
        };
        callable.selector = "not_in_snapshot".into();
        let error = match validate_package_executable_image(Arc::new(unknown_callable), &scope, &[], &BTreeSet::new(), &snapshot, &limits) {
            Err(error) => error,
            Ok(_) => panic!("package admitted an unknown callable owner"),
        };
        assert!(
            matches!(&error, ExecutableValidationError::PackageAuthority(detail) if detail.contains("lacks unique package snapshot authority")),
            "{error:?}"
        );

        // Exercise the shared preflight and the package admission route with
        // the same wire-valid corruptions before provenance can run.
        use PortableInstructionV1 as I;
        for (name, code) in [
            ("branch", vec![I::Jump { operand0: 99 }, I::Return {}]),
            ("underflow", vec![I::Pop {}, I::Return {}]),
            ("local", vec![I::GetLocal { operand0: 4 }, I::Return {}]),
            ("join", vec![I::Nil {}, I::JumpIfFalse { operand0: 1 }, I::Nil {}, I::Return {}]),
        ] {
            let mut corrupt = image.clone();
            corrupt.prototypes[0].spans = vec![telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 }; code.len()];
            corrupt.prototypes[0].code = code;
            let classify = |error: &ExecutableValidationError| match error {
                ExecutableValidationError::InvalidBranchTarget { .. } => "branch",
                ExecutableValidationError::StackUnderflow { .. } => "underflow",
                ExecutableValidationError::InvalidInstruction {
                    operand: "frame-slot operand", ..
                } => "local",
                ExecutableValidationError::IncompatibleControlFlowState { .. } => "join",
                _ => "other",
            };
            let shared = validate_prototype_core_structure(&corrupt).unwrap_err();
            assert_eq!(classify(&shared), name, "shared preflight: {shared:?}");
            let package = match validate_package_executable_image(Arc::new(corrupt), &scope, &[], &BTreeSet::new(), &snapshot, &limits) {
                Err(error) => error,
                Ok(_) => panic!("package admitted malformed {name}"),
            };
            assert_eq!(classify(&package), name, "package preflight: {package:?}");
        }

        let mut duplicate_callable = image.clone();
        duplicate_callable.prototypes.push(duplicate_callable.prototypes[1].clone());
        let error = match validate_package_executable_image(Arc::new(duplicate_callable), &scope, &[], &BTreeSet::new(), &snapshot, &limits) {
            Err(error) => error,
            Ok(_) => panic!("package admitted a duplicate callable owner"),
        };
        assert!(
            matches!(
                error,
                ExecutableValidationError::InvalidExecutableReference {
                    table: "callable prototypes",
                    ..
                }
            ),
            "{error:?}"
        );

        let mut duplicate_child = image.clone();
        let mut child = probe_prototype(vec![I::Nil {}, I::Return {}]);
        child.owner = PrototypeOwnerV1::Nested {
            parent: PrototypeId(0),
            ordinal: 7,
        };
        duplicate_child.prototypes.push(child.clone());
        duplicate_child.prototypes.push(child);
        let error = match validate_package_executable_image(Arc::new(duplicate_child), &scope, &[], &BTreeSet::new(), &snapshot, &limits) {
            Err(error) => error,
            Ok(_) => panic!("package admitted a duplicate nested owner"),
        };
        assert!(
            matches!(
                error,
                ExecutableValidationError::InvalidExecutableReference {
                    table: "nested prototype owners",
                    ..
                }
            ),
            "{error:?}"
        );

        let mut forward_child = image.clone();
        let mut child = probe_prototype(vec![I::Nil {}, I::Return {}]);
        child.owner = PrototypeOwnerV1::Nested {
            parent: PrototypeId(forward_child.prototypes.len() as u32),
            ordinal: 8,
        };
        forward_child.prototypes.push(child);
        let error = match validate_package_executable_image(Arc::new(forward_child), &scope, &[], &BTreeSet::new(), &snapshot, &limits) {
            Err(error) => error,
            Ok(_) => panic!("package admitted a forward nested owner"),
        };
        assert!(
            matches!(&error, ExecutableValidationError::Structural(inner) if inner.to_string().contains("nested prototype parent must precede its child")),
            "{error:?}"
        );

        let mut foreign_source = image.clone();
        let mut other = test_module();
        other.path = vec!["z".into()].into();
        let mut initializer = probe_prototype(vec![I::Nil {}, I::Return {}]);
        initializer.owner = PrototypeOwnerV1::ModuleInitializer { module: other.clone() };
        initializer.source = SourceMapId(1);
        foreign_source.prototypes.push(initializer);
        foreign_source.modules.push(PortableModuleV1 {
            identity: other.clone(),
            initializer: PrototypeId(2),
            linked_reads: vec![],
            source: SourceMapId(1),
            eager: false,
        });
        foreign_source.source_maps.push(PortableSourceMapV1 {
            logical_uri: "universe://z.telos".into(),
            module: other.clone(),
            line_starts: vec![0],
            source_span: None,
        });
        foreign_source.bootstrap.deferred_modules.push(other.clone());
        foreign_source.prototypes[1].source = SourceMapId(1);
        let foreign_scope = BTreeSet::from([test_module(), other]);
        let error = match validate_package_executable_image(Arc::new(foreign_source), &foreign_scope, &[], &BTreeSet::new(), &snapshot, &limits) {
            Err(error) => error,
            Ok(_) => panic!("package admitted a source map from another owner"),
        };
        assert!(
            matches!(
                error,
                ExecutableValidationError::InvalidExecutableReference {
                    table: "prototype source maps",
                    ..
                }
            ),
            "{error:?}"
        );
    }

    pub(super) fn direct_case_provenance_fixture() -> (ExecutableImageV1, BTreeSet<StableModuleRef>, Arc<telos_semantic::SemanticSnapshot>) {
        case_provenance_fixture(false, false)
    }

    pub(super) fn result_binding_case_provenance_fixture() -> (ExecutableImageV1, BTreeSet<StableModuleRef>, Arc<telos_semantic::SemanticSnapshot>) {
        use PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::compatibility::ExecutableCompatibilityV1;
        use telos_compiler_artifact::executable::module::{PortableModuleV1, PortableSourceMapV1};
        use telos_compiler_artifact::executable::prototype::{
            PortableCaseAnchorKindV1 as A, PortableCaseProvenanceAnchorV1, PortableCaseTraitSiteV1, PortableResolvedCallEnvironmentSiteV1, PrototypeId,
            SourceMapId,
        };
        use telos_compiler_artifact::executable::semantic::{
            PortableCallEnvironmentV1, PortableRestModeV1, PortableTraitRequirementInvocationV1, PortableTraitRequirementV1, PortableTypeBindingV1,
            PortableTypeRecipeId,
        };

        let source: Arc<str> = Arc::from(
            r#"
trait OrdLike { >(_ other: Self) -> Bool }
data Carrier<T>(_ value: T)
data Comparison {
    Greater<X>(_ left: Carrier<X>, _ right: Carrier<X>) -> Comparison where X |= OrdLike
}
fn evaluate<T>(_ value: Carrier<T>, on context: Comparison) -> T { value.value }
class Compare {
    greater(_ comparison: Comparison, on context: Comparison) -> Bool {
        match comparison {
            Comparison::Greater(left, right) => {
                let first = evaluate(left, on: context)
                let second = evaluate(right, on: context)
                first > second
            }
        }
    }
}
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let semantic_module = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
            telos_modules::ModuleComponent::from_identifier("object").unwrap(),
        ]));
        let snapshot = telos_semantic::analyze_single_module(semantic_module, source, Arc::new(parsed))
            .unwrap()
            .snapshot;
        assert!(!snapshot.has_errors(), "fixture diagnostics: {:#?}", snapshot.diagnostics);
        let (analysis, expression) = snapshot
            .callable_analyses
            .values()
            .find_map(|analysis| {
                analysis
                    .expressions
                    .values()
                    .find(|expression| expression.case_trait_dispatch.is_some())
                    .map(|expression| (analysis, expression))
            })
            .expect("fixture publishes case authority");
        let dispatch = expression.case_trait_dispatch.as_deref().unwrap();
        let ordinals = telos_semantic::artifact::export::callable_analysis_identity_ordinals(&analysis.callable, analysis).unwrap();
        let scrutinee = analysis
            .match_resolutions
            .get(&dispatch.match_expression)
            .unwrap()
            .scrutinee_expression
            .unwrap();
        let first_binding_id = analysis.expressions.get(&dispatch.left_expression).unwrap().binding_read.unwrap();
        let second_binding_id = analysis.expressions.get(&dispatch.right_expression).unwrap().binding_read.unwrap();
        let first_relation = analysis.checked_case_result_bindings.get(&first_binding_id).unwrap();
        let second_relation = analysis.checked_case_result_bindings.get(&second_binding_id).unwrap();
        let first_transfer = analysis
            .expressions
            .get(&first_relation.producer)
            .unwrap()
            .checked_case_call_transfer
            .as_ref()
            .unwrap();
        let second_transfer = analysis
            .expressions
            .get(&second_relation.producer)
            .unwrap()
            .checked_case_call_transfer
            .as_ref()
            .unwrap();
        let left_carrier = first_transfer.carrier.argument_expression;
        let right_carrier = second_transfer.carrier.argument_expression;
        let left_payload_binding = analysis.expressions.get(&left_carrier).unwrap().binding_read.unwrap();
        let right_payload_binding = analysis.expressions.get(&right_carrier).unwrap().binding_read.unwrap();
        let match_expression = ordinals.expression(dispatch.match_expression).unwrap();
        let arm = dispatch.arm_index;

        let code = vec![
            I::ReserveScratchLocal { operand0: 3 },
            I::ReserveScratchLocal { operand0: 4 },
            I::GetLocal { operand0: 1 },
            I::IsVariant { operand0: 0 },
            I::JumpIfFalse { operand0: 24 },
            I::GetLocal { operand0: 1 },
            I::GetVariantPayload { operand0: 0 },
            I::SetLocal { operand0: 3 },
            I::Pop {},
            I::GetLocal { operand0: 1 },
            I::GetVariantPayload { operand0: 1 },
            I::SetLocal { operand0: 4 },
            I::Pop {},
            I::GetLocal { operand0: 3 },
            I::GetLocal { operand0: 2 },
            I::InvokeResolvedAssociated { target: 0, arity: 2 },
            I::ReserveScratchLocal { operand0: 5 },
            I::SetLocal { operand0: 5 },
            I::Pop {},
            I::GetLocal { operand0: 4 },
            I::GetLocal { operand0: 2 },
            I::InvokeResolvedAssociated { target: 0, arity: 2 },
            I::ReserveScratchLocal { operand0: 6 },
            I::SetLocal { operand0: 6 },
            I::Pop {},
            I::GetLocal { operand0: 5 },
            I::GetLocal { operand0: 6 },
            I::InvokeCaseTraitRequirement {
                slot: 0,
                case_local: 1,
                variant: 0,
            },
            I::Return {},
            I::Nil {},
            I::Return {},
        ];
        let mut prototype = probe_prototype(code);
        prototype.owner = PrototypeOwnerV1::Callable {
            callable: to_stable_callable(&analysis.callable),
        };
        prototype.arity = 2;
        prototype.parameters.fixed_positionals = 2;
        prototype.max_slots = 7;
        prototype.case_trait_sites = vec![PortableCaseTraitSiteV1 {
            instruction: 27,
            operation: ordinals.expression(expression.id).unwrap(),
        }];
        prototype.resolved_call_environments = vec![
            PortableResolvedCallEnvironmentSiteV1 {
                instruction: 15,
                environment: 0,
            },
            PortableResolvedCallEnvironmentSiteV1 {
                instruction: 21,
                environment: 0,
            },
        ];
        prototype.case_provenance_anchors = vec![
            PortableCaseProvenanceAnchorV1 {
                instruction: 2,
                kind: A::BindingRead {
                    expression: ordinals.expression(scrutinee).unwrap(),
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 3,
                kind: A::VariantTest { match_expression, arm },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 6,
                kind: A::Payload {
                    match_expression,
                    arm,
                    binding: ordinals.binding(left_payload_binding).unwrap(),
                    field: 0,
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 10,
                kind: A::Payload {
                    match_expression,
                    arm,
                    binding: ordinals.binding(right_payload_binding).unwrap(),
                    field: 1,
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 13,
                kind: A::BindingRead {
                    expression: ordinals.expression(left_carrier).unwrap(),
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 14,
                kind: A::BindingRead {
                    expression: ordinals.expression(first_transfer.argument_bindings[1].argument_expression).unwrap(),
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 15,
                kind: A::CheckedCall {
                    expression: ordinals.expression(first_relation.producer).unwrap(),
                    case_local: 1,
                    variant: 0,
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 17,
                kind: A::BindingInitialization {
                    binding: ordinals.binding(first_binding_id).unwrap(),
                    producer_expression: ordinals.expression(first_relation.producer).unwrap(),
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 19,
                kind: A::BindingRead {
                    expression: ordinals.expression(right_carrier).unwrap(),
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 20,
                kind: A::BindingRead {
                    expression: ordinals.expression(second_transfer.argument_bindings[1].argument_expression).unwrap(),
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 21,
                kind: A::CheckedCall {
                    expression: ordinals.expression(second_relation.producer).unwrap(),
                    case_local: 1,
                    variant: 0,
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 23,
                kind: A::BindingInitialization {
                    binding: ordinals.binding(second_binding_id).unwrap(),
                    producer_expression: ordinals.expression(second_relation.producer).unwrap(),
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 25,
                kind: A::BindingRead {
                    expression: ordinals.expression(dispatch.left_expression).unwrap(),
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 26,
                kind: A::BindingRead {
                    expression: ordinals.expression(dispatch.right_expression).unwrap(),
                },
            },
        ];

        let module = test_module();
        let mut image = empty_image();
        image.compatibility = ExecutableCompatibilityV1::current_v32(CompilationProfileV1::Debug, &[], &[]).unwrap();
        image.modules.push(PortableModuleV1 {
            identity: module.clone(),
            initializer: PrototypeId(0),
            linked_reads: vec![],
            source: SourceMapId(0),
            eager: false,
        });
        image.source_maps.push(PortableSourceMapV1 {
            logical_uri: "universe://object.telos".into(),
            module: module.clone(),
            line_starts: vec![0],
            source_span: None,
        });
        image.bootstrap.deferred_modules.push(module.clone());
        image.prototypes.push(probe_prototype(vec![I::Nil {}, I::Return {}]));
        image.prototypes.push(prototype);
        let mut pool = empty_semantic_pool();
        pool.variant_targets.push(to_stable_variant(&dispatch.variant));
        pool.trait_requirement_invocations.push(PortableTraitRequirementInvocationV1 {
            requirement: PortableTraitRequirementV1 {
                owner: to_stable_declaration(&dispatch.requirement.owner),
                selector: dispatch.requirement.selector.encode(),
                side: telos_semantic::metadata::stable_identity::to_stable_dispatch_side(dispatch.requirement.side),
            },
            requirement_slot: dispatch.slot,
            call_environment: None,
        });
        let mut exporter =
            telos_semantic::metadata::MetadataExporter::new(&snapshot.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic);
        let binder = crate::artifact::semantic::portable_type_parameter(&exporter.export_type_parameter(first_transfer.binder).unwrap());
        let case_parameter = crate::artifact::semantic::portable_type_parameter(&exporter.export_type_parameter(first_transfer.constructor_parameter).unwrap());
        let callable = to_stable_callable(&first_transfer.target);
        pool.associated_targets.push(PortableInvocationTargetV1::Behavioral {
            lookup_owner: to_stable_declaration(first_transfer.target.declaration_owner()),
            callable: callable.clone(),
            operation: crate::artifact::semantic::portable_operation(&crate::modules::semantic_lowering::behavioral_operation(&first_transfer.target)),
            rest_mode: PortableRestModeV1::None,
        });
        pool.type_recipes.push(PortableTypeRecipeV1::Parameter { parameter: case_parameter });
        pool.call_environments.push(PortableCallEnvironmentV1 {
            callable,
            bindings: vec![PortableTypeBindingV1 {
                parameter: binder,
                recipe: PortableRuntimeTypeRecipeV1::Template { ty: PortableTypeRecipeId(0) },
            }],
            conformance_slots: vec![],
        });
        image.semantic_pools.push(pool);
        (image, BTreeSet::from([module]), snapshot)
    }

    fn case_provenance_fixture(checked_call: bool, carrier: bool) -> (ExecutableImageV1, BTreeSet<StableModuleRef>, Arc<telos_semantic::SemanticSnapshot>) {
        use PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::compatibility::ExecutableCompatibilityV1;
        use telos_compiler_artifact::executable::module::{PortableModuleV1, PortableSourceMapV1};
        use telos_compiler_artifact::executable::prototype::{
            PortableCaseAnchorKindV1 as A, PortableCaseProvenanceAnchorV1, PortableCaseTraitSiteV1, PrototypeId, SourceMapId,
        };
        use telos_compiler_artifact::executable::semantic::{PortableTraitRequirementInvocationV1, PortableTraitRequirementV1};

        let source: Arc<str> = Arc::from(
            r#"
trait OrdLike { >(_ other: Self) -> Bool }
data Comparison {
    Greater<X>(_ left: X, _ right: X) -> Comparison where X |= OrdLike
}
class Compare {
    greater(_ comparison: Comparison) -> Bool {
        match comparison { Comparison::Greater(left, right) => left > right }
    }
}
"#,
        );
        let source: Arc<str> = if carrier {
            assert!(checked_call);
            Arc::from(
                source
                    .replace("data Comparison {", "data Carrier<T>(_ value: T)\ndata Comparison {")
                    .replace("_ left: X, _ right: X", "_ left: Carrier<X>, _ right: Carrier<X>")
                    .replace(
                        "class Compare {",
                        "fn evaluate<T>(_ value: Carrier<T>, on context: Comparison) -> T { value.value }\nclass Compare {",
                    )
                    .replace("_ comparison: Comparison) -> Bool", "_ comparison: Comparison, on context: Comparison) -> Bool")
                    .replace("left > right", "evaluate(left, on: context) > evaluate(right, on: context)"),
            )
        } else if checked_call {
            Arc::from(
                source
                    .replace("class Compare {", "fn identity<T>(_ value: T) -> T { value }\nclass Compare {")
                    .replace("left > right", "identity(left) > identity(right)"),
            )
        } else {
            source
        };
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let semantic_module = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
            telos_modules::ModuleComponent::from_identifier("object").unwrap(),
        ]));
        let snapshot = telos_semantic::analyze_single_module(semantic_module, source, Arc::new(parsed))
            .unwrap()
            .snapshot;
        assert!(!snapshot.has_errors(), "fixture diagnostics: {:#?}", snapshot.diagnostics);
        let (analysis, expression) = snapshot
            .callable_analyses
            .values()
            .find_map(|analysis| {
                analysis
                    .expressions
                    .values()
                    .find(|expression| expression.case_trait_dispatch.is_some())
                    .map(|expression| (analysis, expression))
            })
            .expect("fixture publishes case authority");
        let dispatch = expression.case_trait_dispatch.as_deref().unwrap();
        let ordinals = telos_semantic::artifact::export::callable_analysis_identity_ordinals(&analysis.callable, analysis).unwrap();
        let scrutinee = analysis
            .match_resolutions
            .get(&dispatch.match_expression)
            .unwrap()
            .scrutinee_expression
            .unwrap();
        let carrier_expression = |id| {
            let operand = analysis.expressions.get(&id).unwrap();
            if checked_call {
                operand
                    .checked_case_call_transfer
                    .as_ref()
                    .expect("native checked-call authority")
                    .carrier
                    .argument_expression
            } else {
                id
            }
        };
        let left_carrier = carrier_expression(dispatch.left_expression);
        let right_carrier = carrier_expression(dispatch.right_expression);
        let left_binding = analysis.expressions.get(&left_carrier).unwrap().binding_read.unwrap();
        let right_binding = analysis.expressions.get(&right_carrier).unwrap().binding_read.unwrap();
        let match_expression = ordinals.expression(dispatch.match_expression).unwrap();
        let arm = dispatch.arm_index;
        let left_local = if carrier { 3 } else { 2 };
        let right_local = left_local + 1;
        let mut code = vec![
            I::ReserveScratchLocal { operand0: left_local },
            I::ReserveScratchLocal { operand0: right_local },
            I::GetLocal { operand0: 1 },
            I::IsVariant { operand0: 0 },
            I::JumpIfFalse {
                operand0: if carrier {
                    16
                } else if checked_call {
                    14
                } else {
                    12
                },
            },
            I::GetLocal { operand0: 1 },
            I::GetVariantPayload { operand0: 0 },
            I::SetLocal { operand0: left_local },
            I::Pop {},
            I::GetLocal { operand0: 1 },
            I::GetVariantPayload { operand0: 1 },
            I::SetLocal { operand0: right_local },
            I::Pop {},
            I::GetLocal { operand0: left_local },
        ];
        if carrier {
            code.push(I::GetLocal { operand0: 2 });
        }
        let left_call_instruction = code.len() as u32;
        if checked_call {
            code.push(I::InvokeResolvedAssociated {
                target: 0,
                arity: if carrier { 2 } else { 1 },
            });
        }
        let right_read_instruction = code.len() as u32;
        code.push(I::GetLocal { operand0: right_local });
        if carrier {
            code.push(I::GetLocal { operand0: 2 });
        }
        let right_call_instruction = code.len() as u32;
        if checked_call {
            code.push(I::InvokeResolvedAssociated {
                target: 0,
                arity: if carrier { 2 } else { 1 },
            });
        }
        let operation_instruction = code.len() as u32;
        code.extend([
            I::InvokeCaseTraitRequirement {
                slot: 0,
                case_local: 1,
                variant: 0,
            },
            I::Return {},
            I::Nil {},
            I::Return {},
        ]);
        let mut prototype = probe_prototype(code);
        prototype.owner = PrototypeOwnerV1::Callable {
            callable: to_stable_callable(&analysis.callable),
        };
        prototype.arity = if carrier { 2 } else { 1 };
        prototype.parameters.fixed_positionals = if carrier { 2 } else { 1 };
        prototype.max_slots = if carrier { 5 } else { 4 };
        prototype.case_trait_sites = vec![PortableCaseTraitSiteV1 {
            instruction: operation_instruction,
            operation: ordinals.expression(expression.id).unwrap(),
        }];
        prototype.case_provenance_anchors = vec![
            PortableCaseProvenanceAnchorV1 {
                instruction: 2,
                kind: A::BindingRead {
                    expression: ordinals.expression(scrutinee).unwrap(),
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 3,
                kind: A::VariantTest { match_expression, arm },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 6,
                kind: A::Payload {
                    match_expression,
                    arm,
                    binding: ordinals.binding(left_binding).unwrap(),
                    field: 0,
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 10,
                kind: A::Payload {
                    match_expression,
                    arm,
                    binding: ordinals.binding(right_binding).unwrap(),
                    field: 1,
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: 13,
                kind: A::BindingRead {
                    expression: ordinals.expression(left_carrier).unwrap(),
                },
            },
            PortableCaseProvenanceAnchorV1 {
                instruction: right_read_instruction,
                kind: A::BindingRead {
                    expression: ordinals.expression(right_carrier).unwrap(),
                },
            },
        ];
        if checked_call {
            use telos_compiler_artifact::executable::prototype::PortableResolvedCallEnvironmentSiteV1;
            for (instruction, expression) in [
                (left_call_instruction, dispatch.left_expression),
                (right_call_instruction, dispatch.right_expression),
            ] {
                if carrier {
                    let transfer = analysis.expressions.get(&expression).unwrap().checked_case_call_transfer.as_ref().unwrap();
                    assert_eq!(transfer.argument_bindings.len(), 2);
                    let context = &transfer.argument_bindings[1];
                    assert_eq!(context.formal_index, 1);
                    prototype.case_provenance_anchors.push(PortableCaseProvenanceAnchorV1 {
                        instruction: instruction - 1,
                        kind: A::BindingRead {
                            expression: ordinals.expression(context.argument_expression).unwrap(),
                        },
                    });
                }
                prototype.case_provenance_anchors.push(PortableCaseProvenanceAnchorV1 {
                    instruction,
                    kind: A::CheckedCall {
                        expression: ordinals.expression(expression).unwrap(),
                        case_local: 1,
                        variant: 0,
                    },
                });
                prototype
                    .resolved_call_environments
                    .push(PortableResolvedCallEnvironmentSiteV1 { instruction, environment: 0 });
            }
            prototype.case_provenance_anchors.sort_by_key(|anchor| anchor.instruction);
        }
        let module = test_module();
        let mut image = empty_image();
        image.compatibility = ExecutableCompatibilityV1::current_v31(CompilationProfileV1::Debug, &[], &[]).unwrap();
        image.modules.push(PortableModuleV1 {
            identity: module.clone(),
            initializer: PrototypeId(0),
            linked_reads: vec![],
            source: SourceMapId(0),
            eager: false,
        });
        image.source_maps.push(PortableSourceMapV1 {
            logical_uri: "universe://object.telos".into(),
            module: module.clone(),
            line_starts: vec![0],
            source_span: None,
        });
        image.bootstrap.deferred_modules.push(module.clone());
        image.prototypes.push(probe_prototype(vec![I::Nil {}, I::Return {}]));
        image.prototypes.push(prototype);
        let mut pool = empty_semantic_pool();
        pool.variant_targets.push(to_stable_variant(&dispatch.variant));
        pool.trait_requirement_invocations.push(PortableTraitRequirementInvocationV1 {
            requirement: PortableTraitRequirementV1 {
                owner: to_stable_declaration(&dispatch.requirement.owner),
                selector: dispatch.requirement.selector.encode(),
                side: telos_semantic::metadata::stable_identity::to_stable_dispatch_side(dispatch.requirement.side),
            },
            requirement_slot: dispatch.slot,
            call_environment: None,
        });
        if checked_call {
            use telos_compiler_artifact::executable::semantic::{PortableCallEnvironmentV1, PortableRestModeV1, PortableTypeBindingV1, PortableTypeRecipeId};
            let transfer = analysis
                .expressions
                .get(&dispatch.left_expression)
                .unwrap()
                .checked_case_call_transfer
                .as_ref()
                .unwrap();
            let mut exporter =
                telos_semantic::metadata::MetadataExporter::new(&snapshot.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic);
            let binder = crate::artifact::semantic::portable_type_parameter(&exporter.export_type_parameter(transfer.binder).unwrap());
            let case_parameter = crate::artifact::semantic::portable_type_parameter(&exporter.export_type_parameter(transfer.constructor_parameter).unwrap());
            let callable = to_stable_callable(&transfer.target);
            pool.associated_targets.push(PortableInvocationTargetV1::Behavioral {
                lookup_owner: to_stable_declaration(transfer.target.declaration_owner()),
                callable: callable.clone(),
                operation: crate::artifact::semantic::portable_operation(&crate::modules::semantic_lowering::behavioral_operation(&transfer.target)),
                rest_mode: PortableRestModeV1::None,
            });
            pool.type_recipes.push(PortableTypeRecipeV1::Parameter { parameter: case_parameter });
            pool.call_environments.push(PortableCallEnvironmentV1 {
                callable,
                bindings: vec![PortableTypeBindingV1 {
                    parameter: binder,
                    recipe: PortableRuntimeTypeRecipeV1::Template { ty: PortableTypeRecipeId(0) },
                }],
                conformance_slots: vec![],
            });
        }
        image.semantic_pools.push(pool);
        (image, BTreeSet::from([module]), snapshot)
    }

    #[test]
    fn variant_constructor_parameter_requires_exact_structural_authority() {
        let (_, _, snapshot) = direct_case_provenance_fixture();
        let dispatch = snapshot
            .callable_analyses
            .values()
            .flat_map(|analysis| analysis.expressions.values())
            .find_map(|expression| expression.case_trait_dispatch.as_deref())
            .expect("case dispatch");
        let mut exporter =
            telos_semantic::metadata::MetadataExporter::new(&snapshot.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic);
        let parameter = exporter.export_type_parameter(dispatch.constructor_parameter).unwrap();
        let mut context = ExecutableValidationContext {
            snapshot: Some(&snapshot),
            ..Default::default()
        };
        assert!(
            !context.has_semantic_type_parameter(&parameter),
            "unpublished variant cannot authorize a parameter"
        );
        context.variants.insert(to_stable_variant(&dispatch.variant));
        assert!(context.has_semantic_variant_constructor_parameter(&parameter));
        assert!(context.has_semantic_type_parameter(&parameter));
        let mut wrong_index = parameter.clone();
        wrong_index.index = u32::MAX;
        assert!(!context.has_semantic_type_parameter(&wrong_index));
        let mut wrong_selector = parameter;
        let StableTypeParameterOwnerRef::Callable(owner) = &mut wrong_selector.owner else {
            unreachable!()
        };
        owner.selector = "other(_)".into();
        assert!(!context.has_semantic_type_parameter(&wrong_selector));
    }

    #[test]
    fn checked_case_call_provenance_requires_exact_target_recipe_and_arguments() {
        let (image, _, snapshot) = case_provenance_fixture(true, false);
        validate_prototype_core_structure(&image).expect("fixed generic fixture structure");
        case_provenance::validate_case_trait_sites(&image, &snapshot).expect("checked calls preserve the same live case rigid");
        for mutation in 0..5 {
            let mut corrupt = image.clone();
            match mutation {
                0 => {
                    let PortableInvocationTargetV1::Behavioral { callable, .. } = &mut corrupt.semantic_pools[0].associated_targets[0] else {
                        unreachable!()
                    };
                    callable.selector = "Wrong".into();
                }
                1 => corrupt.semantic_pools[0].call_environments[0].bindings.clear(),
                2 => corrupt.prototypes[1].code[13] = PortableInstructionV1::GetLocal { operand0: 3 },
                3 => corrupt.prototypes[1].case_provenance_anchors.retain(|anchor| anchor.instruction != 14),
                4 => corrupt.prototypes[1].resolved_call_environments.retain(|site| site.instruction != 14),
                _ => unreachable!(),
            }
            assert!(
                case_provenance::validate_case_trait_sites(&corrupt, &snapshot).is_err(),
                "hostile checked call mutation {mutation} was admitted"
            );
        }
    }

    #[test]
    fn labeled_carrier_case_provenance_package_admission_matrix() {
        let (image, scope, snapshot) = case_provenance_fixture(true, true);
        let limits = ExecutableImageLimitsV1::default();
        let admit = |candidate| validate_package_executable_image(Arc::new(candidate), &scope, &[], &BTreeSet::new(), &snapshot, &limits);
        if let Err(error) = admit(image.clone()) {
            panic!("positive labeled invariant carrier package fixture must be admitted: {error:?}");
        }
        exercise_carrier_case_hostile_matrix(&image, 1, &snapshot, |label, corrupt| {
            assert!(admit(corrupt).is_err(), "package admission accepted hostile carrier mutation: {label}");
        });
    }

    #[test]
    fn direct_case_provenance_admits_exact_opening_and_ordered_payloads() {
        let (image, scope, snapshot) = direct_case_provenance_fixture();
        let limits = ExecutableImageLimitsV1::default();
        let result = validate_package_executable_image(Arc::new(image), &scope, &[], &BTreeSet::new(), &snapshot, &limits);
        if let Err(error) = result {
            panic!("direct case fixture must be admitted: {error:?}");
        }
    }

    #[test]
    fn formal_admission_rejects_malformed_prototype_structure() {
        use PortableInstructionV1 as I;
        use telos_compiler_artifact::ValidationLimits;
        use telos_type_meta::allocation::AllocationBudget;

        let canonical = crate::modules::canonical_universe::canonical_universe_program().expect("canonical Universe program");
        let view = canonical.compiler_image_view().expect("canonical compiler image");
        let (staged, _) = crate::artifact::capture::capture_canonical_universe_executable_with_attributes(canonical).expect("capture canonical executable");
        let limits = ExecutableImageLimitsV1::default();
        let image = ExecutableImageV1::decode(
            staged.payload(),
            &ValidationLimits::default(),
            &limits,
            &mut AllocationBudget::new(1024 * 1024 * 1024),
        )
        .expect("decode canonical executable");
        let root = image
            .prototypes
            .iter()
            .position(|prototype| matches!(prototype.owner, PrototypeOwnerV1::ModuleInitializer { .. }))
            .expect("Universe initializer");
        let invalid_local = u16::try_from(image.prototypes[root].max_slots).expect("initializer frame fits an instruction local operand");
        for (name, code) in [
            ("branch", vec![I::Jump { operand0: 99_999 }, I::Return {}]),
            ("underflow", vec![I::Pop {}, I::Return {}]),
            ("local", vec![I::GetLocal { operand0: invalid_local }, I::Return {}]),
            ("join", vec![I::Nil {}, I::JumpIfFalse { operand0: 1 }, I::Nil {}, I::Return {}]),
        ] {
            let mut corrupt = image.clone();
            let prototype = &mut corrupt.prototypes[root];
            prototype.spans = vec![telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 }; code.len()];
            prototype.code = code;
            prototype.send_sites.clear();
            prototype.proxy_creation_sites.clear();
            prototype.family_restriction_sites.clear();
            prototype.resolved_call_environments.clear();
            prototype.variant_constructions.clear();
            prototype.case_trait_sites.clear();
            prototype.case_provenance_anchors.clear();
            let error = match validate_executable_image(Arc::new(corrupt), view.linked.as_program(), view.formal, view.metadata, &limits) {
                Err(error) => error,
                Ok(_) => panic!("formal admission accepted malformed {name}"),
            };
            let observed = match &error {
                ExecutableValidationError::InvalidBranchTarget { .. } => "branch",
                ExecutableValidationError::StackUnderflow { .. } => "underflow",
                ExecutableValidationError::InvalidInstruction {
                    operand: "frame-slot operand", ..
                } => "local",
                ExecutableValidationError::IncompatibleControlFlowState { .. } => "join",
                _ => "other",
            };
            assert_eq!(observed, name, "formal preflight: {error:?}");
        }

        let formal_error = |corrupt| match validate_executable_image(Arc::new(corrupt), view.linked.as_program(), view.formal, view.metadata, &limits) {
            Err(error) => error,
            Ok(_) => panic!("formal admission accepted malformed owners"),
        };
        let callable = image
            .prototypes
            .iter()
            .find(|prototype| matches!(prototype.owner, PrototypeOwnerV1::Callable { .. }))
            .expect("canonical callable prototype");
        let mut duplicate_callable = image.clone();
        duplicate_callable.prototypes.push(callable.clone());
        let error = formal_error(duplicate_callable);
        assert!(
            matches!(
                error,
                ExecutableValidationError::InvalidExecutableReference {
                    table: "callable prototypes",
                    ..
                }
            ),
            "{error:?}"
        );

        let nested = image
            .prototypes
            .iter()
            .find(|prototype| matches!(prototype.owner, PrototypeOwnerV1::Nested { .. }))
            .expect("canonical nested prototype");
        let mut duplicate_child = image.clone();
        duplicate_child.prototypes.push(nested.clone());
        let error = formal_error(duplicate_child);
        assert!(
            matches!(
                error,
                ExecutableValidationError::InvalidExecutableReference {
                    table: "nested prototype owners",
                    ..
                }
            ),
            "{error:?}"
        );

        let mut forward_child = image.clone();
        let mut child = nested.clone();
        child.owner = PrototypeOwnerV1::Nested {
            parent: telos_compiler_artifact::executable::prototype::PrototypeId(forward_child.prototypes.len() as u32),
            ordinal: 99,
        };
        forward_child.prototypes.push(child);
        let error = formal_error(forward_child);
        assert!(
            matches!(&error, ExecutableValidationError::Structural(inner) if inner.to_string().contains("nested prototype parent must precede its child")),
            "{error:?}"
        );

        let mut foreign_source = image.clone();
        let root_module = prototype_module(&image, root).unwrap();
        let foreign = image
            .source_maps
            .iter()
            .position(|source| &source.module != root_module)
            .expect("another Universe module source map");
        foreign_source.prototypes[root].source = telos_compiler_artifact::executable::prototype::SourceMapId(foreign as u32);
        let error = formal_error(foreign_source);
        assert!(
            matches!(
                error,
                ExecutableValidationError::InvalidExecutableReference {
                    table: "prototype source maps",
                    ..
                }
            ),
            "{error:?}"
        );
    }

    #[test]
    fn fused_invokes_skip_dead_invoke_in_both_validator_traversals() {
        use PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::prototype::{ParameterShapeV1, PrototypeId, SemanticPoolId, SourceMapId};
        let image = empty_image();
        let context = ExecutableValidationContext::default();
        for fused in [
            I::InvokeConst {
                operand0: 0,
                operand1: 0,
                operand2: 0,
            },
            I::InvokeLocal {
                operand0: 0,
                operand1: 0,
                operand2: 0,
            },
        ] {
            let mut prototype = PortablePrototypeV1 {
                needs_intrinsic_context: false,
                owner: PrototypeOwnerV1::Nested {
                    parent: PrototypeId(0),
                    ordinal: 0,
                },
                code: vec![fused, I::Invoke { operand0: 255, operand1: 0 }, I::Return {}],
                constants: vec![],
                max_slots: 2,
                arity: 0,
                upvalues: vec![],
                parameters: ParameterShapeV1 {
                    fixed_positionals: 0,
                    fixed_labels: vec![],
                    rest: None,
                },
                name: "fused".into(),
                local_names: vec![],
                source: SourceMapId(0),
                semantics: SemanticPoolId(0),
                send_sites: Vec::new(),
                proxy_creation_sites: Vec::new(),
                family_restriction_sites: Vec::new(),
                resolved_call_environments: Vec::new(),
                variant_constructions: Vec::new(),
                case_trait_sites: Vec::new(),
                case_provenance_anchors: Vec::new(),
                spans: vec![],
            };
            validate_prototype_control_flow(0, &prototype).unwrap();
            validate_prototype_stack(&image, 0, &prototype, PrototypeActivationRoles::default()).unwrap();
            prototype.code[2] = I::Pop {};
            prototype.code.push(I::Pop {});
            prototype.code.push(I::Return {});
            assert!(matches!(
                validate_prototype_stack(&image, 0, &prototype, PrototypeActivationRoles::default()),
                Err(ExecutableValidationError::StackUnderflow { instruction: 3, .. })
            ));
            prototype.code.truncate(2);
            assert!(matches!(
                validate_prototype_control_flow(0, &prototype),
                Err(ExecutableValidationError::InvalidFallthrough { instruction: 0, target: 2, .. })
            ));
        }
    }

    #[test]
    fn checked_existential_pack_rejects_every_disagreement_about_its_target() {
        use PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::semantic::{PortableCheckedExistentialPackV1, PortableTypeRecipeId};

        let trait_ref = |name: &str| StableDeclarationRef {
            module: to_stable_declaration(&telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Any)).module,
            path: Box::new([name.into()]),
        };
        let mut context = ExecutableValidationContext::default();
        context.existential_type_traits.insert([1; 32], trait_ref("Error"));
        context.existential_type_traits.insert([2; 32], trait_ref("Display"));
        let mut pool = empty_semantic_pool();
        pool.type_recipes = vec![
            PortableTypeRecipeV1::Canonical { digest: [1; 32] },
            PortableTypeRecipeV1::Canonical { digest: [2; 32] },
            // A real type, but not an existential.
            PortableTypeRecipeV1::Canonical { digest: [3; 32] },
            PortableTypeRecipeV1::Dynamic,
        ];
        let row = |ty| PortableCheckedExistentialPackV1 {
            target_trait_ref: trait_ref("Error"),
            target: PortableRuntimeTypeRecipeV1::Template { ty: PortableTypeRecipeId(ty) },
        };
        validate_checked_existential_pack(&context, 0, 0, &pool, &row(0)).expect("agreeing target");
        for ty in 1..5 {
            let error = validate_checked_existential_pack(&context, 0, 0, &pool, &row(ty)).unwrap_err();
            assert!(matches!(error, ExecutableValidationError::InvalidSemanticProduct { .. }), "recipe {ty}: {error:?}");
        }

        let image = empty_image();
        let error = validate_prototype_operands(
            &image,
            &context,
            0,
            &probe_prototype(vec![I::Nil {}, I::PackExistentialChecked { spec: 0 }, I::Return {}]),
        )
        .unwrap_err();
        assert!(matches!(error, ExecutableValidationError::InvalidInstruction { .. }), "{error:?}");
        let error = validate_prototype_stack(
            &image,
            0,
            &probe_prototype(vec![I::PackExistentialChecked { spec: 0 }, I::Return {}]),
            PrototypeActivationRoles::default(),
        )
        .unwrap_err();
        assert!(matches!(error, ExecutableValidationError::StackUnderflow { .. }), "{error:?}");
    }

    #[test]
    fn existential_instruction_validation_rejects_out_of_bounds_and_stack_underflow() {
        use PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::prototype::{ParameterShapeV1, PrototypeId, SemanticPoolId, SourceMapId};

        let image = empty_image();
        let context = ExecutableValidationContext::default();

        let oob_pack_proto = PortablePrototypeV1 {
            needs_intrinsic_context: false,
            owner: PrototypeOwnerV1::Nested {
                parent: PrototypeId(0),
                ordinal: 0,
            },
            code: vec![I::Nil {}, I::PackExistential { spec: 0 }, I::Return {}],
            constants: vec![],
            max_slots: 2,
            arity: 0,
            upvalues: vec![],
            parameters: ParameterShapeV1 {
                fixed_positionals: 0,
                fixed_labels: vec![],
                rest: None,
            },
            name: "oob_pack".into(),
            local_names: vec![],
            source: SourceMapId(0),
            semantics: SemanticPoolId(0),
            send_sites: Vec::new(),
            proxy_creation_sites: Vec::new(),
            family_restriction_sites: Vec::new(),
            resolved_call_environments: Vec::new(),
            variant_constructions: Vec::new(),
            case_trait_sites: Vec::new(),
            case_provenance_anchors: Vec::new(),
            spans: vec![],
        };
        let err = validate_prototype_operands(&image, &context, 0, &oob_pack_proto).unwrap_err();
        assert!(matches!(err, ExecutableValidationError::InvalidInstruction { .. }), "{err:?}");

        let oob_invoke_proto = PortablePrototypeV1 {
            needs_intrinsic_context: false,
            owner: PrototypeOwnerV1::Nested {
                parent: PrototypeId(0),
                ordinal: 0,
            },
            code: vec![I::Nil {}, I::InvokeExistentialRequirement { spec: 0, arity: 0 }, I::Return {}],
            constants: vec![],
            max_slots: 2,
            arity: 0,
            upvalues: vec![],
            parameters: ParameterShapeV1 {
                fixed_positionals: 0,
                fixed_labels: vec![],
                rest: None,
            },
            name: "oob_invoke".into(),
            local_names: vec![],
            source: SourceMapId(0),
            semantics: SemanticPoolId(0),
            send_sites: Vec::new(),
            proxy_creation_sites: Vec::new(),
            family_restriction_sites: Vec::new(),
            resolved_call_environments: Vec::new(),
            variant_constructions: Vec::new(),
            case_trait_sites: Vec::new(),
            case_provenance_anchors: Vec::new(),
            spans: vec![],
        };
        let err = validate_prototype_operands(&image, &context, 0, &oob_invoke_proto).unwrap_err();
        assert!(matches!(err, ExecutableValidationError::InvalidInstruction { .. }), "{err:?}");

        let underflow_pack_proto = PortablePrototypeV1 {
            needs_intrinsic_context: false,
            owner: PrototypeOwnerV1::Nested {
                parent: PrototypeId(0),
                ordinal: 0,
            },
            code: vec![I::PackExistential { spec: 0 }, I::Return {}],
            constants: vec![],
            max_slots: 2,
            arity: 0,
            upvalues: vec![],
            parameters: ParameterShapeV1 {
                fixed_positionals: 0,
                fixed_labels: vec![],
                rest: None,
            },
            name: "underflow_pack".into(),
            local_names: vec![],
            source: SourceMapId(0),
            semantics: SemanticPoolId(0),
            send_sites: Vec::new(),
            proxy_creation_sites: Vec::new(),
            family_restriction_sites: Vec::new(),
            resolved_call_environments: Vec::new(),
            variant_constructions: Vec::new(),
            case_trait_sites: Vec::new(),
            case_provenance_anchors: Vec::new(),
            spans: vec![],
        };
        let err = validate_prototype_stack(&image, 0, &underflow_pack_proto, PrototypeActivationRoles::default()).unwrap_err();
        assert!(matches!(err, ExecutableValidationError::StackUnderflow { .. }), "{err:?}");

        let underflow_invoke_proto = PortablePrototypeV1 {
            needs_intrinsic_context: false,
            owner: PrototypeOwnerV1::Nested {
                parent: PrototypeId(0),
                ordinal: 0,
            },
            code: vec![I::Nil {}, I::InvokeExistentialRequirement { spec: 0, arity: 2 }, I::Return {}],
            constants: vec![],
            max_slots: 2,
            arity: 0,
            upvalues: vec![],
            parameters: ParameterShapeV1 {
                fixed_positionals: 0,
                fixed_labels: vec![],
                rest: None,
            },
            name: "underflow_invoke".into(),
            local_names: vec![],
            source: SourceMapId(0),
            semantics: SemanticPoolId(0),
            send_sites: Vec::new(),
            proxy_creation_sites: Vec::new(),
            family_restriction_sites: Vec::new(),
            resolved_call_environments: Vec::new(),
            variant_constructions: Vec::new(),
            case_trait_sites: Vec::new(),
            case_provenance_anchors: Vec::new(),
            spans: vec![],
        };
        let err = validate_prototype_stack(&image, 0, &underflow_invoke_proto, PrototypeActivationRoles::default()).unwrap_err();
        assert!(matches!(err, ExecutableValidationError::StackUnderflow { .. }), "{err:?}");
    }

    #[test]
    fn class_tower_accepts_metaclass_instances_and_object_class_superclass() {
        use telos_compiler_artifact::executable::module::PortableClassRecipeV2;
        use telos_modules::{interface::LinkedModuleInterface, linker::ModuleBindingLayout, source::ModuleKind};
        let module = test_module();
        let linked = LinkedModule {
            interface: LinkedModuleInterface {
                module: telos_semantic::metadata::stable_identity::from_stable_module(&module).unwrap(),
                kind: ModuleKind::Module,
                routes: Default::default(),
                metadata: Default::default(),
            },
            bindings: ModuleBindingLayout::default(),
            linked_reads: vec![],
            runtime_dependencies: vec![],
        };
        let mut context = ExecutableValidationContext::default();
        context.linked_modules.insert(module.clone(), &linked);
        let reference = |name: &str, side| StableClassRefV1 {
            declaration: StableDeclarationRef {
                module: module.clone(),
                path: vec![name.into()].into(),
            },
            side,
        };
        let object = reference("Object", StableDispatchSide::Instance);
        let object_class = reference("Object", StableDispatchSide::Class);
        let class = reference("Class", StableDispatchSide::Instance);
        let class_class = reference("Class", StableDispatchSide::Class);
        let meta = reference("Metaclass", StableDispatchSide::Instance);
        let meta_class = reference("Metaclass", StableDispatchSide::Class);
        let mut image = empty_image();
        for (class_ref, superclass, metaclass) in [
            (object.clone(), None, object_class.clone()),
            (object_class, Some(class.clone()), meta.clone()),
            (class.clone(), Some(object.clone()), class_class.clone()),
            (class_class, None, meta.clone()),
            (meta.clone(), Some(class), meta_class.clone()),
            (meta_class, None, meta),
        ] {
            context.declarations.insert(class_ref.declaration.clone());
            context.class_declarations.insert(class_ref.declaration.clone());
            image.classes.push(PortableClassRecipeV2 {
                class: class_ref,
                allocation: PortableClassAllocationV1::SourceDeclared,
                superclass,
                metaclass: Some(metaclass),
                fields: vec![],
                field_count: 0,
                immutable_slots: vec![],
                native_repr: false,
                sealed: false,
                is_abstract: false,
                is_base: true,
            });
        }
        validate_classes(&image, &context).unwrap();
        image.classes[1].metaclass.as_mut().unwrap().side = StableDispatchSide::Class;
        assert!(matches!(
            validate_classes(&image, &context),
            Err(ExecutableValidationError::InvalidClassLayout { .. })
        ));
        image.classes[1].metaclass.as_mut().unwrap().side = StableDispatchSide::Instance;
        image.classes[0].superclass = Some(object);
        assert!(matches!(validate_classes(&image, &context), Err(ExecutableValidationError::SuperclassCycle(_))));
    }

    #[test]
    fn validator_contract_uses_unpublished_p2_authority_and_returns_private_authority() {
        type ValidatorContract = fn(
            Arc<ExecutableImageV1>,
            &telos_modules::LinkedProgram,
            &telos_semantic::canonical_image::CanonicalUniverseFormalImage,
            &telos_type_meta::SemanticMetadataBundle,
            &ExecutableImageLimitsV1,
        ) -> Result<ValidatedExecutableImage, ExecutableValidationError>;
        let _validator: ValidatorContract = validate_executable_image;
    }
    fn empty_semantic_pool() -> PortableSemanticPoolV1 {
        PortableSemanticPoolV1 {
            type_recipes: vec![],
            kind_recipes: vec![],
            enum_specs: vec![],
            variant_targets: vec![],
            data_specs: vec![],
            data_targets: vec![],
            data_constructions: vec![],
            anonymous_products: vec![],
            call_environments: vec![],
            associated_targets: vec![],
            family_descriptors: vec![],
            conditional_families: vec![],
            acquired_families: Vec::new(),
            trait_family_members: Vec::new(),
            assumed_family_members: Vec::new(),
            existential_family_members: Vec::new(),
            family_operations: vec![],
            family_candidate_sets: vec![],
            trait_invocations: vec![],
            trait_requirement_invocations: vec![],
            type_parameter_class_receivers: vec![],
            type_tests: vec![],
            runtime_test_carriers: vec![],
            exact_value_types: vec![],
            existential_requirement_invocations: vec![],
            existential_packs: vec![],
            checked_existential_packs: vec![],
            trait_call_selectors: vec![],
            proxy_creation_specs: vec![],
            family_restriction_specs: vec![],
            type_test_surfaces: Vec::new(),
            variant_constructions: Vec::new(),
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            provenance: None,
        }
    }

    #[test]
    fn proxy_handler_coordinates_reject_forged_wrapper_slot_and_legacy_rows() {
        use crate::modules::semantic_lowering::{InterceptionHandlerKind, canonical_proxy_handler_coordinate};
        use telos_compiler_artifact::executable::semantic::{PortableInterceptionHandlerKindV1, PortableProxyCreationSpecV1};
        let image = telos_semantic::canonical_image::canonical_universe_formal_image().expect("canonical Universe");
        let snapshot = image.snapshot();
        for (kind, portable_kind) in [
            (InterceptionHandlerKind::Interceptor, PortableInterceptionHandlerKindV1::Interceptor),
            (InterceptionHandlerKind::Transformer, PortableInterceptionHandlerKindV1::Transformer),
        ] {
            let (coordinate, _) = canonical_proxy_handler_coordinate(snapshot, kind).expect("canonical proxy coordinate");
            let mut executable = empty_image();
            let mut pool = empty_semantic_pool();
            let handler = PortableProxyCreationHandlerV1::ForwardedAt {
                kind: portable_kind.clone(),
                wrapper: coordinate.wrapper.clone(),
                evidence_slot: coordinate.slot,
            };
            pool.proxy_creation_specs.push(PortableProxyCreationSpecV1 {
                selectors: None,
                handler: Some(handler.clone()),
                transform: None,
                delivery: telos_compiler_artifact::executable::semantic::PortableProxyDeliveryV1::Ordinary,
            });
            executable.semantic_pools.push(pool);
            assert!(validate_proxy_handler_coordinates(&executable, snapshot).is_ok());
            executable.semantic_pools[0].proxy_creation_specs[0].handler = Some(PortableProxyCreationHandlerV1::ForwardedAt {
                kind: portable_kind.clone(),
                wrapper: coordinate.wrapper.clone(),
                evidence_slot: coordinate.slot.checked_add(1).unwrap(),
            });
            assert!(validate_proxy_handler_coordinates(&executable, snapshot).is_err());
            let mut wrong_wrapper = coordinate.wrapper;
            wrong_wrapper.selector = "rawSynthesize(_,_)".into();
            executable.semantic_pools[0].proxy_creation_specs[0].handler = Some(PortableProxyCreationHandlerV1::ForwardedAt {
                kind: portable_kind.clone(),
                wrapper: wrong_wrapper,
                evidence_slot: coordinate.slot,
            });
            assert!(validate_proxy_handler_coordinates(&executable, snapshot).is_err());
            executable.semantic_pools[0].proxy_creation_specs[0].handler = Some(PortableProxyCreationHandlerV1::Forwarded { kind: portable_kind });
            assert!(validate_proxy_handler_coordinates(&executable, snapshot).is_err());
        }
    }

    #[test]
    fn forwarded_slots_use_caller_bounds_including_nested_recipes() {
        let pool = empty_semantic_pool();
        let context = ExecutableValidationContext::default();
        let slots = [PortableConformanceSlotV1::Forwarded { slot: 26 }];
        // One callee output slot can legally forward caller slot 26.
        assert!(validate_conformance_slots(1446, 0, &pool, &context, &slots, Some(27)).is_ok());
        assert!(validate_conformance_slots(1446, 0, &pool, &context, &slots, Some(26)).is_err());
        assert!(validate_conformance_slots(1446, 0, &pool, &context, &slots, Some(0)).is_err());
        let nested = [PortableConformanceSlotEntryV1 {
            slot: 0,
            recipe: PortableConformanceSlotV1::Forwarded { slot: 26 },
        }];
        assert!(validate_conformance_slot_entries(1446, 0, &pool, &context, &nested, Some(27)).is_ok());
        assert!(validate_conformance_slot_entries(1446, 0, &pool, &context, &nested, Some(26)).is_err());
    }

    #[test]
    fn forwarding_caller_index_preserves_exact_identity_and_cardinality() {
        use telos_semantic::identity::{CallableId, CallableLocalId, DispatchSide};
        let owner = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Number);
        let primary = CallableId::new(
            owner,
            telos_common::selector::Selector::try_decode_exact("*(_)").unwrap(),
            DispatchSide::Instance,
        );
        let secondary = primary.with_local(CallableLocalId(1));
        let missing = primary.with_local(CallableLocalId(2));
        let keys = [to_stable_callable(&primary), to_stable_callable(&secondary), to_stable_callable(&missing)];
        let ids = [&primary, &secondary, &secondary];
        let index = ForwardingCallerIndex::new(keys.iter(), ids.into_iter(), keys.len());
        let fallback = ForwardingCallerIndex { entries: None };
        assert!(index.entries.is_some());
        for key in &keys {
            assert_eq!(index.resolve(key, ids.into_iter()), fallback.resolve(key, ids.into_iter()));
        }
        assert_eq!(index.resolve(&keys[0], ids.into_iter()), Some(&primary));
        assert_eq!(index.resolve(&keys[1], ids.into_iter()), None);
        assert_eq!(index.resolve(&keys[2], ids.into_iter()), None);
        let unique = [&primary, &secondary];
        let index = ForwardingCallerIndex::new(keys.iter(), unique.into_iter(), keys.len());
        assert_eq!(index.resolve(&keys[1], unique.into_iter()), Some(&secondary));
        let bounded = ForwardingCallerIndex::new(keys.iter(), unique.into_iter(), usize::MAX);
        assert!(bounded.entries.is_none());
        assert_eq!(bounded.resolve(&keys[1], unique.into_iter()), Some(&secondary));
    }

    #[test]
    fn forwarding_requires_proven_consuming_activation() {
        use telos_compiler_artifact::executable::semantic::PortableCallEnvironmentV1;
        let (mut image, context) = field_method_fixture(&["Foo"], false, 0, 1);
        let pool = image.prototypes[0].semantics.0 as usize;
        image.semantic_pools.push(empty_semantic_pool());
        image.semantic_pools[pool].call_environments.push(PortableCallEnvironmentV1 {
            callable: StableCallableRef {
                owner: StableCallableOwnerRef::Declaration(image.classes[0].class.declaration.clone()),
                side: StableDispatchSide::Instance,
                selector: "callee".into(),
            },
            bindings: vec![],
            conformance_slots: vec![PortableConformanceSlotV1::Forwarded { slot: 0 }],
        });
        let mut activations = vec![None; image.prototypes.len()];
        assert!(validate_forwarded_conformance_authority(&image, &context, &activations, &BTreeMap::new()).is_err());
        let mut activation = activation_with_unknown_captures(&image.prototypes[0], ProvenanceFact::Unknown);
        activation.conformance_caller = ProvenanceFact::Exact(None);
        activations[0] = Some(activation);
        assert!(validate_forwarded_conformance_authority(&image, &context, &activations, &BTreeMap::new()).is_err());
        // No prototype may lend authority to an orphan semantic pool.
        image.prototypes.clear();
        assert!(validate_forwarded_conformance_authority(&image, &context, &[], &BTreeMap::new()).is_err());
    }

    #[test]
    fn conflicting_caller_activations_cannot_lend_forwarding_authority() {
        let (image, _) = field_method_fixture(&["Foo"], false, 0, 1);
        let mut activations = vec![None; image.prototypes.len()];
        let mut pending = std::collections::VecDeque::new();
        let mut method = activation_with_unknown_captures(&image.prototypes[1], ProvenanceFact::Unknown);
        method.conformance_caller = ProvenanceFact::Exact(Some(StableCallableRef {
            owner: StableCallableOwnerRef::Declaration(image.classes[0].class.declaration.clone()),
            side: StableDispatchSide::Instance,
            selector: "field".into(),
        }));
        let mut block = activation_with_unknown_captures(&image.prototypes[1], ProvenanceFact::Unknown);
        block.conformance_caller = ProvenanceFact::Exact(None);
        merge_activation(&mut activations, &mut pending, 1, method).unwrap();
        merge_activation(&mut activations, &mut pending, 1, block).unwrap();
        assert!(matches!(activations[1].as_ref().unwrap().conformance_caller, ProvenanceFact::Conflict));
    }

    #[test]
    fn trait_requirement_identity_uses_canonical_surface_authority() {
        let module = test_module();
        let owner = StableDeclarationRef {
            module: module.clone(),
            path: Box::new(["Iterate".into()]),
        };
        let requirement = PortableTraitRequirementV1 {
            owner: owner.clone(),
            selector: "iter".into(),
            side: StableDispatchSide::Instance,
        };
        let identity = StableCallableRef {
            owner: StableCallableOwnerRef::Declaration(owner),
            side: requirement.side,
            selector: requirement.selector.clone().into_boxed_str(),
        };
        let mut context = ExecutableValidationContext::default();
        let linked = LinkedModule {
            interface: telos_modules::interface::LinkedModuleInterface {
                module: telos_semantic::metadata::stable_identity::from_stable_module(&module).unwrap(),
                kind: telos_modules::source::ModuleKind::Module,
                routes: Default::default(),
                metadata: Default::default(),
            },
            bindings: Default::default(),
            linked_reads: vec![],
            runtime_dependencies: vec![],
        };
        context.linked_modules.insert(module, &linked);
        context.trait_requirements.insert(identity.clone());
        // A persisted abstract requirement needs no runtime declaration or body.
        assert!(validate_trait_requirement(72, "trait requirement invocation", 0, &context, &requirement).is_ok());
        assert!(require_semantic_callable(&context, 72, "call target", 0, &identity).is_err());

        let mut forged = requirement.clone();
        forged.selector = "next".into();
        assert!(validate_trait_requirement(72, "trait requirement invocation", 0, &context, &forged).is_err());
        forged = requirement.clone();
        forged.side = StableDispatchSide::Class;
        assert!(validate_trait_requirement(72, "trait requirement invocation", 0, &context, &forged).is_err());
        forged = requirement.clone();
        forged.owner.path = Box::new(["OtherTrait".into()]);
        assert!(validate_trait_requirement(72, "trait requirement invocation", 0, &context, &forged).is_err());

        context.linked_modules.clear();
        assert!(validate_trait_requirement(72, "trait requirement invocation", 0, &context, &requirement).is_err());
        context.linked_modules.insert(requirement.owner.module.clone(), &linked);

        // A callable record alone cannot authorize a trait requirement.
        context.trait_requirements.clear();
        context.callables.insert(identity);
        context.declarations.insert(requirement.owner.clone());
        assert!(validate_trait_requirement(72, "trait requirement invocation", 0, &context, &requirement).is_err());
    }

    #[test]
    fn trait_default_mode_is_derived_from_exact_stable_callable_identity() {
        use telos_compiler_artifact::executable::semantic::{
            PortableDataComponentRefV1, PortableTraitInvocationV1, PortableTraitRequirementV1, PortableTraitSelectionTargetV1,
        };
        use telos_type_meta::identity::{
            StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableImplRef, StableModuleRef, StableProjectRef,
        };

        let module = StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "universe".into(),
                version: "0.1.0".into(),
            },
            path: Box::new(["traits".into()]),
        };
        let owner = StableDeclarationRef {
            module: module.clone(),
            path: Box::new(["Iterate".into()]),
        };
        let requirement = PortableTraitRequirementV1 {
            owner: owner.clone(),
            selector: "iter".into(),
            side: StableDispatchSide::Instance,
        };
        let exact = StableCallableRef {
            owner: StableCallableOwnerRef::Declaration(owner.clone()),
            side: StableDispatchSide::Instance,
            selector: "iter".into(),
        };
        let invocation = |selection| PortableTraitInvocationV1 {
            source_impl: StableImplRef {
                module: module.clone(),
                local_id: 0,
            },
            selection,
            selection_is_trait_default: true,
            requirement: requirement.clone(),
            requirement_slot: 0,
            requirement_slots: vec![],
            requirement_targets: vec![],
            antecedent_slots: vec![],
            type_bindings: vec![],
            call_environment: None,
        };

        assert!(trait_selection_identity_proves_default(&invocation(PortableTraitSelectionTargetV1::Callable {
            callable: exact.clone()
        })));

        let mut wrong_selector = exact.clone();
        wrong_selector.selector = "next".into();
        assert!(!trait_selection_identity_proves_default(&invocation(
            PortableTraitSelectionTargetV1::Callable { callable: wrong_selector }
        )));

        let mut wrong_side = exact;
        wrong_side.side = StableDispatchSide::Class;
        assert!(!trait_selection_identity_proves_default(&invocation(
            PortableTraitSelectionTargetV1::Callable { callable: wrong_side }
        )));

        assert!(!trait_selection_identity_proves_default(&invocation(
            PortableTraitSelectionTargetV1::DataComponent {
                component: PortableDataComponentRefV1 { owner, index: 0 },
                specialized_type: telos_compiler_artifact::executable::semantic::PortableTypeRecipeId(0),
            }
        )));
    }

    fn probe_prototype(code: Vec<telos_compiler_artifact::executable::instruction::PortableInstructionV1>) -> PortablePrototypeV1 {
        use telos_compiler_artifact::executable::prototype::{ParameterShapeV1, SemanticPoolId, SourceMapId};
        PortablePrototypeV1 {
            needs_intrinsic_context: false,
            owner: PrototypeOwnerV1::ModuleInitializer { module: test_module() },
            spans: vec![telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 }; code.len()],
            code,
            constants: Vec::new(),
            max_slots: 4,
            arity: 0,
            upvalues: Vec::new(),
            parameters: ParameterShapeV1 {
                fixed_positionals: 0,
                fixed_labels: Vec::new(),
                rest: None,
            },
            name: "probe".into(),
            local_names: Vec::new(),
            source: SourceMapId(0),
            semantics: SemanticPoolId(0),
            send_sites: Vec::new(),
            proxy_creation_sites: Vec::new(),
            family_restriction_sites: Vec::new(),
            resolved_call_environments: Vec::new(),
            variant_constructions: Vec::new(),
            case_trait_sites: Vec::new(),
            case_provenance_anchors: Vec::new(),
        }
    }

    #[test]
    fn tuple_checked_pack_attachment_and_producer_census() {
        run_checked_pack_attachment_census(false, false, false);
    }

    /// Exercise P7 directly: V47's portable image codec deliberately still
    /// rejects cross-module call environments until a schema is coordinated.
    #[test]
    fn tuple_checked_pack_canonical_provider_flow() {
        run_checked_pack_attachment_census(true, false, false);
    }

    #[test]
    fn tuple_checked_pack_immutable_local_alias() {
        run_checked_pack_attachment_census(false, true, false);
    }

    #[test]
    fn tuple_checked_pack_hidden_module_receiver_flow() {
        run_checked_pack_attachment_census(false, false, true);
    }

    fn run_checked_pack_attachment_census(cross_module: bool, local_alias: bool, module_root: bool) {
        use telos_compiler_artifact::executable::compatibility::ExecutableCompatibilityV1;
        use telos_compiler_artifact::executable::instruction::{PortableAccessV1, PortableInstructionV1 as I, PortableSendKindV1};
        use telos_compiler_artifact::executable::module::{PortableLinkedReadV1, PortableModuleV1, PortableSourceMapV1};
        use telos_compiler_artifact::executable::prototype::{ConstantId, PortableResolvedCallEnvironmentSiteV1, PrototypeId, SourceMapId};
        use telos_compiler_artifact::executable::semantic::{PortableCallEnvironmentV1, PortableTypeBindingV1, PortableTypeRecipeId};
        use telos_compiler_artifact::module_world::SpanV1;
        let module = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
            telos_modules::ModuleComponent::from_identifier("object").unwrap(),
        ]));
        let provider = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
            telos_modules::ModuleComponent::from_identifier("pack_receiver_provider").unwrap(),
        ]));
        let source: Arc<str> = Arc::from(if cross_module {
            r#"
import .pack_receiver_provider as api
class Probe {
    Self.run(_ p: (Int, String), _ spare: (Int, String), _ l: (name: Symbol, ready: Bool)) -> (Int, String, name: Symbol, ready: Bool) {
        return api.complete(*p, **l)
    }
}
"#
        } else {
            r#"
fn complete<***Es>(***values: ***Es) -> Tuple<***Es> { values }
class Probe {
    Self.run(_ p: (Int, String), _ spare: (Int, String), _ l: (name: Symbol, ready: Bool)) -> (Int, String, name: Symbol, ready: Bool) {
        return complete(*p, **l)
    }
}
"#
        });
        let source: Arc<str> = if module_root {
            Arc::from(
                source
                    .replace(
                        "class Probe {
    Self.run",
                        "fn run",
                    )
                    .replace(
                        "    }
}
", "}
",
                    ),
            )
        } else {
            source
        };
        let source: Arc<str> = if local_alias {
            Arc::from(source.replace("return complete(*p, **l)", "let saved = p\n        return complete(*saved, **l)"))
        } else {
            source
        };
        let parsed = Arc::new(telos_ast::parse_source(&source, 0).unwrap());
        let snapshot = if cross_module {
            use telos_modules::{InterfaceBuilder, ModuleKind, ModuleLinker, ProjectUniverse};
            use telos_semantic::source::ParsedModuleUnit;
            use telos_semantic::workspace::SemanticWorkspaceInput;
            let provider_source: Arc<str> = Arc::from("export fn complete<***Es>(***values: ***Es) -> Tuple<***Es> { values }");
            let provider_parsed = Arc::new(telos_ast::parse_source(&provider_source, 0).unwrap());
            let interfaces = BTreeMap::from([
                (module.clone(), InterfaceBuilder::build(module.clone(), ModuleKind::Module, &parsed).unwrap()),
                (
                    provider.clone(),
                    InterfaceBuilder::build(provider.clone(), ModuleKind::Module, &provider_parsed).unwrap(),
                ),
            ]);
            let linker = ModuleLinker::new(Arc::new(ProjectUniverse::new()), interfaces.clone());
            let semantic = Arc::new(
                linker
                    .link_semantic(
                        module.clone(),
                        &BTreeMap::from([((module.clone(), ".pack_receiver_provider".to_owned()), provider.clone())]),
                    )
                    .unwrap(),
            );
            let sources = BTreeMap::from([
                (
                    module.clone(),
                    Arc::new(ParsedModuleUnit::new(module.clone(), ModuleKind::Module, None, source, parsed)),
                ),
                (
                    provider.clone(),
                    Arc::new(ParsedModuleUnit::new(
                        provider.clone(),
                        ModuleKind::Module,
                        None,
                        provider_source,
                        provider_parsed,
                    )),
                ),
            ]);
            let input = SemanticWorkspaceInput::new(semantic.to_unfinalized_program(), sources, 1)
                .with_interfaces(interfaces.into_iter().map(|(id, interface)| (id, Arc::new(interface))).collect())
                .with_semantic_linked(semantic);
            telos_semantic::workspace::try_analyze_workspace(input).unwrap().snapshot
        } else {
            telos_semantic::analyze_single_module(module.clone(), source, parsed).unwrap().snapshot
        };
        assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
        let (owner, analysis, call) = snapshot
            .executable_analyses()
            .find_map(|(id, analysis)| {
                analysis
                    .expressions
                    .values()
                    .find(|e| e.checked_pack_arguments.is_some())
                    .map(|call| (id, analysis, call))
            })
            .expect("checked pack obligation");
        let shape = call.checked_pack_arguments.as_ref().unwrap();
        assert_eq!(shape.contributions.len(), 2);
        assert_eq!(shape.target.module(), if cross_module { &provider } else { &module });
        let span = |expr: &telos_semantic::checker::analysis::ExpressionAnalysis| SpanV1 {
            start: expr.range.start as u64,
            end: expr.range.end as u64,
        };
        let mut image = empty_image();
        image.compatibility = ExecutableCompatibilityV1::current_v47(CompilationProfileV1::Debug, &[], &[]).unwrap();
        if cross_module {
            image.compatibility = ExecutableCompatibilityV1::current_v48(CompilationProfileV1::Debug, &[], &[]).unwrap();
        }
        let stable_module = test_module();
        let stable_provider = to_stable_module(&provider);
        image.modules.push(PortableModuleV1 {
            identity: stable_module.clone(),
            initializer: PrototypeId(0),
            linked_reads: if cross_module {
                vec![PortableLinkedReadV1::Module {
                    module: stable_provider.clone(),
                }]
            } else {
                vec![]
            },
            source: SourceMapId(0),
            eager: false,
        });
        image.source_maps.push(PortableSourceMapV1 {
            logical_uri: "universe://object.telos".into(),
            module: stable_module,
            line_starts: vec![0],
            source_span: None,
        });
        image.constants = vec![
            ConstantRecipeV1::Symbol { text: "__module__".into() },
            ConstantRecipeV1::Symbol { text: "complete".into() },
        ];
        let mut code = vec![
            I::ReserveScratchLocal { operand0: 4 }, // 0 receiver
            if cross_module {
                I::GetLinked { operand0: 0 }
            } else if module_root {
                I::GetLocal { operand0: 0 }
            } else {
                I::GetGlobal { operand0: 0 }
            },
            I::SetLocal { operand0: 4 },
            I::Pop {},
            I::ReserveScratchLocal { operand0: 5 }, // 4 builder
            I::NewArgumentPack {},
            I::SetLocal { operand0: 5 },
            I::Pop {},
            I::ReserveScratchLocal { operand0: 6 }, // 8 source
            I::GetLocal { operand0: 1 },            // 9 checked p
            I::SetLocal { operand0: 6 },
            I::Pop {},
            I::GetLocal { operand0: 6 },
            I::GetLocal { operand0: 5 },
            I::PackTryExpandTuplePositionals {}, // 14
            I::JumpIfFalse { operand0: 1 },
            I::Jump { operand0: 2 },
            I::GetLocal { operand0: 6 },
            I::RaiseNonIterableStarOperand {},
            I::ReleaseScratchLocal { operand0: 6 },
            I::GetLocal { operand0: 3 }, // 20 checked l
            I::GetLocal { operand0: 5 },
            I::PackExpandLabels {},
            I::GetLocal { operand0: 4 },
            I::GetLocal { operand0: 5 },
            I::InvokePack {
                base_name: 1,
                kind: PortableSendKindV1::Method,
                access: PortableAccessV1::Ordinary,
            }, // 25
            I::ReleaseScratchLocal { operand0: 5 },
            I::ReleaseScratchLocal { operand0: 4 },
            I::Return {},
        ];
        let offset = if local_alias { 4 } else { 0 };
        if local_alias {
            // The source compiler evaluates the initializer, reserves the
            // name slot, copies the value, and discards the expression copy.
            for op in &mut code {
                match op {
                    I::ReserveScratchLocal { operand0 } | I::ReleaseScratchLocal { operand0 } | I::SetLocal { operand0 } | I::GetLocal { operand0 }
                        if *operand0 >= 4 =>
                    {
                        *operand0 += 1
                    }
                    _ => {}
                }
            }
            code[9] = I::GetLocal { operand0: 4 };
            code.splice(
                0..0,
                [
                    I::GetLocal { operand0: 1 },
                    I::ReserveScratchLocal { operand0: 4 },
                    I::SetLocal { operand0: 4 },
                    I::Pop {},
                ],
            );
        }
        let mut prototype = probe_prototype(code);
        prototype.owner = PrototypeOwnerV1::Callable {
            callable: to_stable_callable(owner),
        };
        prototype.arity = 3;
        prototype.parameters.fixed_positionals = 3;
        prototype.max_slots = if local_alias { 11 } else { 10 };
        prototype.constants = vec![ConstantId(0), ConstantId(1)];
        if local_alias {
            use telos_semantic::caller_contract::CheckedPackProducerProof as P;
            let Some(P::LocalAlias { initializer }) = &shape.contributions[0].proof else {
                panic!("missing local alias producer evidence");
            };
            let read = &analysis.expressions[&shape.contributions[0].producer];
            let binding = &analysis.bindings[&read.binding_read.unwrap()];
            prototype.spans[0] = span(&analysis.expressions[initializer]);
            let declaration = SpanV1 {
                start: binding.range.start as u64,
                end: binding.range.end as u64,
            };
            prototype.spans[1] = declaration.clone();
            prototype.spans[2] = declaration;
        }
        prototype.spans[9 + offset] = span(&analysis.expressions[&shape.contributions[0].producer]);
        prototype.spans[20 + offset] = span(&analysis.expressions[&shape.contributions[1].producer]);
        prototype.spans[25 + offset] = span(call);
        prototype.resolved_call_environments.push(PortableResolvedCallEnvironmentSiteV1 {
            instruction: (25 + offset) as u32,
            environment: 0,
        });
        let projects = telos_modules::ProjectUniverse::new();
        let mut exporter =
            telos_semantic::metadata::export::MetadataExporter::new(&snapshot.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic)
                .with_project_universe(&projects);
        let spec = call.call_specialization.as_ref().unwrap();
        let [(parameter, argument)] = spec.bindings.as_ref() else {
            panic!("single binder");
        };
        let stable = exporter.export_type_parameter(*parameter).unwrap();
        let digest = crate::artifact::semantic::stable_type_digest(exporter.type_fingerprint(argument.as_type_id().unwrap()).unwrap());
        let mut pool = empty_semantic_pool();
        pool.type_recipes.push(PortableTypeRecipeV1::Canonical { digest });
        pool.call_environments.push(PortableCallEnvironmentV1 {
            callable: to_stable_callable(&shape.target),
            bindings: vec![PortableTypeBindingV1 {
                parameter: crate::artifact::semantic::portable_type_parameter(&stable),
                recipe: PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) },
            }],
            conformance_slots: vec![],
        });
        image.prototypes.push(prototype);
        image.semantic_pools.push(pool);
        validate_checked_pack_call_environments(&image, &snapshot).expect("valid checked pack attachment and producer flow");
        if cross_module {
            let mut legacy = image.clone();
            legacy.compatibility = ExecutableCompatibilityV1::current_v47(CompilationProfileV1::Debug, &[], &[]).unwrap();
            assert!(
                validate_checked_pack_call_environments(&legacy, &snapshot).is_err(),
                "V47 must reject foreign provider even in independent P7 validation"
            );
        }
        if module_root {
            let mut changed = image.clone();
            changed.prototypes[0].code[1] = I::GetLocal { operand0: 2 };
            assert!(
                validate_checked_pack_call_environments(&changed, &snapshot).is_err(),
                "nonreceiver frame slot admitted"
            );
            let mut changed = image.clone();
            // A hidden module read may not double as a checked formal read.
            changed.prototypes[0].code[9] = I::GetLocal { operand0: 0 };
            assert!(
                validate_checked_pack_call_environments(&changed, &snapshot).is_err(),
                "module receiver admitted as formal producer"
            );
            let mut changed = image.clone();
            let prototype = &mut changed.prototypes[0];
            let span = prototype.spans[0].clone();
            prototype
                .code
                .splice(0..0, [I::GetLocal { operand0: 2 }, I::SetLocal { operand0: 0 }, I::Pop {}]);
            prototype.spans.splice(0..0, [span.clone(), span.clone(), span]);
            prototype.resolved_call_environments[0].instruction += 3;
            assert!(
                validate_checked_pack_call_environments(&changed, &snapshot).is_err(),
                "overwritten module receiver admitted"
            );
        } else {
            let mut changed = image.clone();
            changed.prototypes[0].code[1] = I::GetLocal { operand0: 0 };
            assert!(
                validate_checked_pack_call_environments(&changed, &snapshot).is_err(),
                "nonprovider receiver slot admitted"
            );
        }
        if local_alias {
            for mutation in 0..4 {
                let mut changed = image.clone();
                let proto = &mut changed.prototypes[0];
                match mutation {
                    0 => proto.code[0] = I::GetLocal { operand0: 2 },          // forged initializer
                    1 => proto.code[9 + offset] = I::GetLocal { operand0: 1 }, // bypass exact alias
                    2 => proto.code[9 + offset] = I::GetLocal { operand0: 2 }, // same-typed spare
                    3 => proto.spans[0] = proto.spans[9 + offset].clone(),     // forged producer span
                    _ => unreachable!(),
                }
                assert!(
                    validate_checked_pack_call_environments(&changed, &snapshot).is_err(),
                    "alias mutation {mutation} admitted"
                );
            }
            return;
        }
        for mutation in 0..if cross_module { 14 } else { 11 } {
            let mut changed = image.clone();
            let proto = &mut changed.prototypes[0];
            match mutation {
                0 => proto.resolved_call_environments.clear(),
                1 => {
                    proto.resolved_call_environments.clear();
                    changed.compatibility = ExecutableCompatibilityV1::current_v46(CompilationProfileV1::Debug, &[], &[]).unwrap();
                }
                2 => proto.resolved_call_environments.push(proto.resolved_call_environments[0]),
                3 => proto.code[9] = I::GetLocal { operand0: 2 }, // same-typed spare
                4 => proto.code[22] = I::PackExpandComplete {},
                5 => proto.code[13] = I::GetLocal { operand0: 4 },    // wrong builder
                6 => proto.code[15] = I::JumpIfFalse { operand0: 0 }, // failure skips trap
                7 => proto.code[12] = I::GetLocal { operand0: 2 },    // bypass checked scratch
                8 => proto.code[22] = I::PackPushPositional {},
                9 => changed.semantic_pools[0].type_recipes[0] = PortableTypeRecipeV1::Canonical { digest: [7; 32] },
                10 => proto.code[1] = I::GetGlobal { operand0: 1 }, // wrong module receiver
                11 => proto.code[1] = I::GetGlobal { operand0: 0 }, // caller, not provider
                12 => changed.modules[0].linked_reads[0] = PortableLinkedReadV1::Module { module: test_module() },
                13 => {
                    changed.modules[0].linked_reads[0] = PortableLinkedReadV1::Binding {
                        module: stable_provider.clone(),
                        name: "__module__".into(),
                    }
                }
                _ => unreachable!(),
            }
            assert!(
                validate_checked_pack_call_environments(&changed, &snapshot).is_err(),
                "mutation {mutation} admitted"
            );
        }
    }

    #[test]
    fn tuple_checked_pack_exact_literal_and_lane_projection() {
        run_checked_pack_projection(false);
    }

    #[test]
    fn tuple_checked_pack_composed_range_projection() {
        run_checked_pack_projection(true);
    }

    fn run_checked_pack_projection(slice: bool) {
        run_checked_pack_projection_with_literal(slice, "7", "Int", ConstantRecipeV1::Integer { bits: 7 }, ConstantRecipeV1::Integer { bits: 8 });
    }

    #[test]
    fn tuple_checked_pack_exact_primitive_literal_payloads() {
        use ConstantRecipeV1 as C;
        let mut large = vec![0; 9];
        large[8] = 1; // 2^64, outside the ordinary integer recipe.
        let mut changed = large.clone();
        changed[0] = 1;
        for (syntax, ty, literal, replacement) in [
            ("true", "Bool", C::Boolean { value: true }, C::Boolean { value: false }),
            ("false", "Bool", C::Boolean { value: false }, C::Boolean { value: true }),
            ("1.25", "Float", C::Float { bits: 1.25f64.to_bits() }, C::Float { bits: 1.5f64.to_bits() }),
            ("'é'", "Char", C::Character { scalar: 'é' as u32 }, C::Character { scalar: 'e' as u32 }),
            (r#""alpha""#, "String", C::String { text: "alpha".into() }, C::String { text: "bravo".into() }),
            ("#alpha", "Symbol", C::Symbol { text: "alpha".into() }, C::Symbol { text: "bravo".into() }),
            (
                "18446744073709551616",
                "Int",
                C::BigInteger {
                    negative: false,
                    magnitude: large,
                },
                C::BigInteger {
                    negative: false,
                    magnitude: changed,
                },
            ),
        ] {
            run_checked_pack_projection_with_literal(false, syntax, ty, literal, replacement);
        }
    }

    fn run_checked_pack_projection_with_literal(
        slice: bool,
        source_literal: &str,
        scalar_type: &str,
        literal: ConstantRecipeV1,
        replacement: ConstantRecipeV1,
    ) {
        use telos_compiler_artifact::executable::compatibility::ExecutableCompatibilityV1;
        use telos_compiler_artifact::executable::instruction::{PortableAccessV1, PortableInstructionV1 as I, PortableSendKindV1};
        use telos_compiler_artifact::executable::module::{PortableModuleV1, PortableSourceMapV1};
        use telos_compiler_artifact::executable::prototype::{
            ConstantId, PortableRangeKeyV1, PortableResolvedCallEnvironmentSiteV1, PortableSendSiteKindV1, PortableSendSiteV2, PortableTupleAtSiteV1,
            PortableTupleOperationV1, PrototypeId, SourceMapId,
        };
        use telos_compiler_artifact::executable::semantic::{PortableCallEnvironmentV1, PortableTypeBindingV1, PortableTypeRecipeId};
        use telos_compiler_artifact::module_world::SpanV1;
        let source: Arc<str> = Arc::from(
            r#"
fn complete<***Es>(***values: ***Es) -> Tuple<***Es> { values }
class Probe {
    Self.run(_ p: (Int, String), _ spare: (Int, String), _ l: (name: Symbol, ready: Bool)) -> (Int, Int, String, name: Symbol, ready: Bool) {
        return complete(7, *p.positionals, **l)
    }
}
"#,
        );
        let source: Arc<str> = Arc::from(
            source
                .replace("complete(7,", &format!("complete({source_literal},"))
                .replace("-> (Int, Int, String,", &format!("-> ({scalar_type}, Int, String,")),
        );
        let source: Arc<str> = if slice {
            Arc::from(
                source
                    .replace("Int, Int, String, name:", "Int, Int, name:")
                    .replace("*p.positionals,", "*p.positionals[0..1],"),
            )
        } else {
            source
        };
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let module = telos_modules::identity::ModuleId::universe(telos_modules::identity::ModulePath::from_components(vec![
            telos_modules::identity::ModuleComponent::from_identifier("object").unwrap(),
        ]));
        let snapshot = telos_semantic::analyze_single_module(module, source, Arc::new(parsed)).unwrap().snapshot;
        assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
        let (owner, analysis, call) = snapshot
            .executable_analyses()
            .find_map(|(id, analysis)| {
                analysis
                    .expressions
                    .values()
                    .find(|e| e.checked_pack_arguments.is_some())
                    .map(|call| (id, analysis, call))
            })
            .expect("checked pack obligation");
        let shape = call.checked_pack_arguments.as_ref().unwrap();
        assert_eq!(shape.contributions.len(), 3);
        use telos_semantic::caller_contract::CheckedPackProducerProof as P;
        assert!(
            matches!(&shape.contributions[0].proof, Some(P::Literal(_))),
            "missing literal proof for {source_literal}"
        );
        let Some(P::Projection { root, steps }) = &shape.contributions[1].proof else {
            panic!("missing projection proof");
        };
        assert_eq!(steps.len(), if slice { 2 } else { 1 });
        let getter = steps[0].expression;
        let span = |expr: &telos_semantic::checker::analysis::ExpressionAnalysis| SpanV1 {
            start: expr.range.start as u64,
            end: expr.range.end as u64,
        };
        let mut image = empty_image();
        image.compatibility = ExecutableCompatibilityV1::current_v47(CompilationProfileV1::Debug, &[], &[]).unwrap();
        let stable_module = test_module();
        image.modules.push(PortableModuleV1 {
            identity: stable_module.clone(),
            initializer: PrototypeId(0),
            linked_reads: vec![],
            source: SourceMapId(0),
            eager: false,
        });
        image.source_maps.push(PortableSourceMapV1 {
            logical_uri: "universe://object.telos".into(),
            module: stable_module,
            line_starts: vec![0],
            source_span: None,
        });
        image.constants = vec![
            ConstantRecipeV1::Symbol { text: "__module__".into() },
            ConstantRecipeV1::Symbol { text: "complete".into() },
            literal.clone(),
            ConstantRecipeV1::Symbol { text: "positionals".into() },
            ConstantRecipeV1::Symbol { text: "labeled".into() },
        ];
        let mut code = vec![
            I::ReserveScratchLocal { operand0: 4 }, // 0 receiver
            I::GetGlobal { operand0: 0 },
            I::SetLocal { operand0: 4 },
            I::Pop {},
            I::ReserveScratchLocal { operand0: 5 }, // 4 builder
            I::NewArgumentPack {},
            I::SetLocal { operand0: 5 },
            I::Pop {},
            match literal {
                ConstantRecipeV1::Boolean { value: true } => I::True {},
                ConstantRecipeV1::Boolean { value: false } => I::False {},
                _ => I::Constant { operand0: 2 },
            }, // 8 exact literal
            I::GetLocal { operand0: 5 },
            I::PackPushPositional {},
            I::ReserveScratchLocal { operand0: 6 }, // 11 source
            I::GetLocal { operand0: 1 },            // 12 checked p
            I::Invoke { operand0: 0, operand1: 3 }, // 13 positionals
            I::SetLocal { operand0: 6 },
            I::Pop {},
            I::GetLocal { operand0: 6 },
            I::GetLocal { operand0: 5 },
            I::PackTryExpandTuplePositionals {}, // 14
            I::JumpIfFalse { operand0: 1 },
            I::Jump { operand0: 2 },
            I::GetLocal { operand0: 6 },
            I::RaiseNonIterableStarOperand {},
            I::ReleaseScratchLocal { operand0: 6 },
            I::GetLocal { operand0: 3 }, // 20 checked l
            I::GetLocal { operand0: 5 },
            I::PackExpandLabels {},
            I::GetLocal { operand0: 4 },
            I::GetLocal { operand0: 5 },
            I::InvokePack {
                base_name: 1,
                kind: PortableSendKindV1::Method,
                access: PortableAccessV1::Ordinary,
            }, // 25
            I::ReleaseScratchLocal { operand0: 5 },
            I::ReleaseScratchLocal { operand0: 4 },
            I::Return {},
        ];
        let offset = if slice { 4 } else { 0 };
        if slice {
            image.constants.extend([
                ConstantRecipeV1::Integer { bits: 0 },
                ConstantRecipeV1::Integer { bits: 1 },
                ConstantRecipeV1::Symbol { text: "[_]".into() },
            ]);
            code.splice(
                14..14,
                [
                    I::Constant { operand0: 5 },
                    I::Constant { operand0: 6 },
                    I::BuildRange {
                        has_lower: true,
                        has_upper: true,
                        upper_inclusive: false,
                    },
                    I::Invoke { operand0: 1, operand1: 7 },
                ],
            );
        }
        let mut prototype = probe_prototype(code);
        prototype.owner = PrototypeOwnerV1::Callable {
            callable: to_stable_callable(owner),
        };
        prototype.arity = 3;
        prototype.parameters.fixed_positionals = 3;
        prototype.max_slots = 10;
        prototype.constants = (0..image.constants.len() as u32).map(ConstantId).collect();
        prototype.spans[8] = span(&analysis.expressions[&shape.contributions[0].producer]);
        prototype.spans[12] = span(&analysis.expressions[root]);
        prototype.spans[13] = span(&analysis.expressions[&getter]);
        prototype.spans[24 + offset] = span(&analysis.expressions[&shape.contributions[2].producer]);
        prototype.spans[29 + offset] = span(call);
        prototype.resolved_call_environments.push(PortableResolvedCallEnvironmentSiteV1 {
            instruction: (29 + offset) as u32,
            environment: 0,
        });
        let projects = telos_modules::ProjectUniverse::new();
        let mut exporter =
            telos_semantic::metadata::export::MetadataExporter::new(&snapshot.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic)
                .with_project_universe(&projects);
        let spec = call.call_specialization.as_ref().unwrap();
        let [(parameter, argument)] = spec.bindings.as_ref() else {
            panic!("single binder");
        };
        let stable = exporter.export_type_parameter(*parameter).unwrap();
        let digest = crate::artifact::semantic::stable_type_digest(exporter.type_fingerprint(argument.as_type_id().unwrap()).unwrap());
        let mut pool = empty_semantic_pool();
        pool.type_recipes.push(PortableTypeRecipeV1::Canonical { digest });
        pool.call_environments.push(PortableCallEnvironmentV1 {
            callable: to_stable_callable(&shape.target),
            bindings: vec![PortableTypeBindingV1 {
                parameter: crate::artifact::semantic::portable_type_parameter(&stable),
                recipe: PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) },
            }],
            conformance_slots: vec![],
        });
        if slice {
            use telos_semantic::core_surface::tuple_calls::{CanonicalTupleCallOperation, TupleAtSourceKey};
            let expr = &analysis.expressions[&steps[1].expression];
            let observation = expr.tuple_at_source_observation.as_ref().expect("checked range observation");
            assert_eq!(observation.contract().operation(), CanonicalTupleCallOperation::RangeSlice);
            assert!(observation.requires_executable_result(), "range descriptor must be mandatory");
            let key = &analysis.expressions[&observation.key_expression()];
            let mut endpoints = analysis
                .expressions
                .values()
                .filter(|e| e.range != key.range && key.range.contains_range(&e.range))
                .collect::<Vec<_>>();
            endpoints.sort_by_key(|e| e.range.start);
            assert_eq!(endpoints.len(), 2);
            prototype.spans[14] = span(endpoints[0]);
            prototype.spans[15] = span(endpoints[1]);
            prototype.spans[16] = span(key);
            prototype.spans[17] = span(expr);
            let TupleAtSourceKey::ExactRange {
                lower: Some(lower),
                upper: Some(upper),
                inclusive: false,
            } = observation.key()
            else {
                panic!("expected exact exclusive Range");
            };
            let (payload, result) = observation.recipe_types().unwrap();
            assert_eq!(payload, result);
            let mut recipe = |ty| {
                let digest = crate::artifact::semantic::stable_type_digest(exporter.type_fingerprint(ty).unwrap());
                let id = PortableTypeRecipeId(pool.type_recipes.len() as u32);
                pool.type_recipes.push(PortableTypeRecipeV1::Canonical { digest });
                let root = pool.exact_value_types.len() as u32;
                pool.exact_value_types.push(PortableRuntimeTypeRecipeV1::Closed { ty: id });
                root
            };
            let receiver = recipe(observation.receiver());
            let result = recipe(result);
            let lower = recipe(lower.term);
            let upper = recipe(upper.term);
            let ordinals = telos_semantic::artifact::export::callable_analysis_identity_ordinals(owner, analysis).unwrap();
            prototype.send_sites.push(PortableSendSiteV2 {
                instruction: 17,
                kind: PortableSendSiteKindV1::Proven,
                caller_surface: Some(receiver),
                proven_arguments: None,
                proven_result: Some(result),
                actual_scalar_arguments: None,
                tuple_at: Some(PortableTupleAtSiteV1 {
                    expression: ordinals.expression(expr.id).unwrap(),
                    receiver_slot: u32::MAX,
                    literal_bits: 0,
                    receiver,
                    key: result,
                    payload: result,
                    result,
                    operation: PortableTupleOperationV1::RangeSlice,
                    key_symbol: None,
                    key_range: Some(PortableRangeKeyV1 {
                        lower: Some(lower),
                        upper: Some(upper),
                        upper_inclusive: false,
                    }),
                }),
            });
        }
        image.prototypes.push(prototype);
        image.semantic_pools.push(pool);
        // Match the production validation order: the pack chain may consume
        // the independently validated slice result, never merely its row.
        validate_tuple_at_literal_sites(&image, &snapshot).expect("valid slice evidence");
        validate_checked_pack_call_environments(&image, &snapshot)
            .unwrap_or_else(|_| panic!("valid checked pack attachment and producer flow: {source_literal}"));
        for mutation in 0..if slice { 9 } else { 3 } {
            let mut changed = image.clone();
            match mutation {
                0 => match &replacement {
                    ConstantRecipeV1::Boolean { value: true } => changed.prototypes[0].code[8] = I::True {},
                    ConstantRecipeV1::Boolean { value: false } => changed.prototypes[0].code[8] = I::False {},
                    _ => changed.constants[2] = replacement.clone(),
                },
                1 => changed.prototypes[0].code[12] = I::GetLocal { operand0: 2 },
                2 => changed.prototypes[0].code[13] = I::Invoke { operand0: 0, operand1: 4 },
                3 => changed.constants[6] = ConstantRecipeV1::Integer { bits: 2 },
                4 => {
                    changed.prototypes[0].code[16] = I::BuildRange {
                        has_lower: true,
                        has_upper: true,
                        upper_inclusive: true,
                    }
                }
                5 => changed.prototypes[0].send_sites.clear(),
                6 => changed.prototypes[0].send_sites[0].tuple_at.as_mut().unwrap().receiver_slot = 1,
                7 => changed.prototypes[0].send_sites[0].tuple_at.as_mut().unwrap().key_range.as_mut().unwrap().upper = Some(0),
                8 => changed.prototypes[0].code[17] = I::Invoke { operand0: 1, operand1: 4 },
                _ => unreachable!(),
            }
            assert!(
                validate_tuple_at_literal_sites(&changed, &snapshot)
                    .and_then(|()| validate_checked_pack_call_environments(&changed, &snapshot))
                    .is_err(),
                "mutation {mutation} admitted for {source_literal}"
            );
        }
    }

    #[test]
    fn tuple_scalar_operand_flow_authenticates_rest_selector_and_recipe() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::prototype::{
            ConstantId, PortableActualScalarArgumentV1, PortableActualScalarArgumentsV1, PortableSendSiteKindV1, PortableSendSiteV2,
        };
        use telos_compiler_artifact::executable::semantic::PortableTypeRecipeId;
        use telos_compiler_artifact::module_world::SpanV1;
        let source: Arc<str> = Arc::from(
            r#"
class Capture {
    capture(_ head: Int, ***tail: Any) -> (***: Any) = tail
    probe(_ flag: Bool, _ spare: Bool) -> (***: Any) = self.capture(0, ready: flag, trace: true)
}
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let module = telos_modules::identity::ModuleId::universe(telos_modules::identity::ModulePath::from_components(vec![
            telos_modules::identity::ModuleComponent::from_identifier("object").unwrap(),
        ]));
        let snapshot = telos_semantic::analyze_single_module(module, source, Arc::new(parsed)).unwrap().snapshot;
        assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
        let (owner, analysis, call) = snapshot
            .executable_analyses()
            .find_map(|(id, analysis)| {
                analysis
                    .expressions
                    .values()
                    .find(|expr| expr.actual_scalar_arguments.is_some())
                    .map(|call| (id, analysis, call))
            })
            .expect("checked scalar rest call");
        let shape = call.actual_scalar_arguments.as_ref().unwrap();
        assert_eq!(shape.contributions.len(), 3);
        let ordinals = telos_semantic::artifact::export::callable_analysis_identity_ordinals(owner, analysis).unwrap();
        let span = |expr: &telos_semantic::checker::analysis::ExpressionAnalysis| SpanV1 {
            start: expr.range.start as u64,
            end: expr.range.end as u64,
        };
        let mut image = empty_image();
        image.constants = vec![
            ConstantRecipeV1::Integer { bits: 0 },
            ConstantRecipeV1::Symbol {
                text: "capture(_,ready,trace)".into(),
            },
        ];
        let mut prototype = probe_prototype(vec![
            I::GetSelf {},
            I::Constant { operand0: 0 },
            I::GetLocal { operand0: 1 },
            I::True {},
            I::Invoke { operand0: 3, operand1: 1 },
            I::Return {},
        ]);
        prototype.owner = PrototypeOwnerV1::Callable {
            callable: to_stable_callable(owner),
        };
        prototype.arity = 2;
        prototype.parameters.fixed_positionals = 2;
        prototype.max_slots = 7;
        prototype.constants = vec![ConstantId(0), ConstantId(1)];
        for (i, slot) in shape.contributions.iter().enumerate() {
            prototype.spans[i + 1] = span(&analysis.expressions[&slot.producer]);
        }
        prototype.spans[4] = span(call);
        let projects = telos_modules::ProjectUniverse::new();
        let mut exporter =
            telos_semantic::metadata::export::MetadataExporter::new(&snapshot.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic)
                .with_project_universe(&projects);
        let mut pool = empty_semantic_pool();
        let contributions = shape
            .contributions
            .iter()
            .enumerate()
            .map(|(i, slot)| {
                let digest = crate::artifact::semantic::stable_type_digest(exporter.type_fingerprint(slot.ty.unwrap()).unwrap());
                pool.type_recipes.push(PortableTypeRecipeV1::Canonical { digest });
                pool.exact_value_types.push(PortableRuntimeTypeRecipeV1::Closed {
                    ty: PortableTypeRecipeId(i as u32),
                });
                PortableActualScalarArgumentV1 {
                    producer: ordinals.expression(slot.producer).unwrap(),
                    label: slot.label.as_deref().map(str::to_owned),
                    recipe: Some(i as u32),
                }
            })
            .collect();
        prototype.send_sites.push(PortableSendSiteV2 {
            instruction: 4,
            kind: PortableSendSiteKindV1::Proven,
            caller_surface: None,
            proven_arguments: None,
            proven_result: None,
            tuple_at: None,
            actual_scalar_arguments: Some(PortableActualScalarArgumentsV1 {
                expression: ordinals.expression(call.id).unwrap(),
                contributions,
            }),
        });
        image.prototypes.push(prototype);
        image.semantic_pools.push(pool);
        validate_actual_scalar_argument_sites(&image, &snapshot).expect("initial scalar producer profile");
        for mutation in 0..9 {
            let mut changed = image.clone();
            match mutation {
                // Same declared type, different binding.
                0 => changed.prototypes[0].code[2] = I::GetLocal { operand0: 2 },
                // Literal span unchanged, physical type changed.
                1 => changed.prototypes[0].code[3] = I::Constant { operand0: 0 },
                2 => changed.prototypes[0].code.swap(2, 3),
                3 => {
                    changed.constants[1] = ConstantRecipeV1::Symbol {
                        text: "capture(_,wrong,trace)".into(),
                    }
                }
                4 => changed.prototypes[0].send_sites[0].actual_scalar_arguments.as_mut().unwrap().contributions[1].recipe = Some(0),
                5 => changed.prototypes[0].send_sites[0].actual_scalar_arguments.as_mut().unwrap().contributions[1].recipe = None,
                6 => changed.prototypes[0].send_sites[0].actual_scalar_arguments.as_mut().unwrap().expression = u32::MAX,
                7 => changed.prototypes[0].send_sites[0]
                    .actual_scalar_arguments
                    .as_mut()
                    .unwrap()
                    .contributions
                    .swap(1, 2),
                8 => changed.semantic_pools[0].exact_value_types[1] = PortableRuntimeTypeRecipeV1::Template { ty: PortableTypeRecipeId(1) },
                _ => unreachable!(),
            }
            assert!(
                validate_actual_scalar_argument_sites(&changed, &snapshot).is_err(),
                "mutation {mutation} admitted"
            );
        }
    }

    #[test]
    fn bilateral_probe_shape_accepts_arm_invoke_disarm_and_rejects_malformed_regions() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        let invoke = || I::Pop {};
        let arm = |offset: i32| I::ArmBilateralCandidate {
            arity: 1,
            decline_offset: offset,
        };

        let well_formed = probe_prototype(vec![arm(3), invoke(), I::DisarmBilateralCandidate {}, I::Return {}]);
        validate_bilateral_probe_shape(0, &well_formed).expect("arm, invocation and disarm form a probe region");

        let no_disarm = probe_prototype(vec![arm(3), invoke(), I::Return {}, I::Return {}]);
        assert!(matches!(
            validate_bilateral_probe_shape(0, &no_disarm),
            Err(ExecutableValidationError::MalformedProbeControl { .. })
        ));

        let orphan_disarm = probe_prototype(vec![I::DisarmBilateralCandidate {}, I::Return {}]);
        assert!(matches!(
            validate_bilateral_probe_shape(0, &orphan_disarm),
            Err(ExecutableValidationError::MalformedProbeControl { .. })
        ));

        let nested_arm = probe_prototype(vec![arm(4), arm(3), I::DisarmBilateralCandidate {}, I::Return {}, I::Return {}]);
        assert!(matches!(
            validate_bilateral_probe_shape(0, &nested_arm),
            Err(ExecutableValidationError::MalformedProbeControl { .. })
        ));

        // A branch into the armed invocation enters the region without arming.
        let entry = probe_prototype(vec![I::Jump { operand0: 1 }, arm(3), invoke(), I::DisarmBilateralCandidate {}, I::Return {}]);
        assert!(matches!(
            validate_bilateral_probe_shape(0, &entry),
            Err(ExecutableValidationError::MalformedProbeControl { .. })
        ));
    }

    #[test]
    fn executable_images_below_schema_five_are_not_executable() {
        use telos_compiler_artifact::executable::compatibility::ExecutableCompatibilityV1;
        let (mut image, _) = field_method_fixture(&["Box"], false, 0, 1);
        image.compatibility = ExecutableCompatibilityV1::current_with_existentials(CompilationProfileV1::Debug, &[], &[]).unwrap();
        assert!(matches!(
            require_executable_schema(&image),
            Err(ExecutableValidationError::UnsupportedExecutableSchema(3))
        ));
        image.compatibility = ExecutableCompatibilityV1::current_v4(CompilationProfileV1::Debug, &[], &[]).unwrap();
        assert!(matches!(
            require_executable_schema(&image),
            Err(ExecutableValidationError::UnsupportedExecutableSchema(4))
        ));
        image.compatibility = ExecutableCompatibilityV1::current_v5(CompilationProfileV1::Debug, &[], &[]).unwrap();
        require_executable_schema(&image).expect("schema 5 is executable");
    }

    #[test]
    fn executable_attribute_section_validator_rejects_hostile_mutations() {
        use telos_compiler_artifact::attribute::*;
        use telos_compiler_artifact::executable::constant::{MethodBodyV1, StableClassRefV1};
        use telos_compiler_artifact::executable::semantic::{
            PortableConformanceSlotV1, PortableRuntimeTypeRecipeV1, PortableTypeRecipeId, PortableTypeRecipeV1,
        };
        use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableFieldRef};

        let (mut image, _) = field_method_fixture(&["Example"], false, 0, 1);
        let module = test_module();
        image.modules.push(telos_compiler_artifact::executable::module::PortableModuleV1 {
            identity: module.clone(),
            initializer: telos_compiler_artifact::executable::prototype::PrototypeId(0),
            linked_reads: vec![],
            source: telos_compiler_artifact::executable::prototype::SourceMapId(0),
            eager: true,
        });
        let decl = StableDeclarationRef {
            module: module.clone(),
            path: Box::new(["Example".into()]),
        };
        let callable = StableCallableRef {
            owner: StableCallableOwnerRef::Declaration(decl.clone()),
            side: StableDispatchSide::Instance,
            selector: "field".into(),
        };
        let app_id = PortableAttributeApplicationIdV1 {
            owner: PortableAttributeOwnerV1::Declaration { declaration: decl.clone() },
            declaration: decl.clone(),
            name: "Memo".into(),
            occurrence: 0,
        };

        let mut base_pool = empty_semantic_pool();
        base_pool.type_recipes.push(PortableTypeRecipeV1::Dynamic);

        let valid_section = PortableExecutableAttributeSectionV1 {
            semantic_pool: base_pool.clone(),
            hidden_layouts: vec![PortableClassHiddenLayoutV1 {
                class: StableClassRefV1 {
                    declaration: decl.clone(),
                    side: StableDispatchSide::Instance,
                },
                slots: vec![PortableHiddenSlotRecipeV1 {
                    application: app_id.clone(),
                    key: "cache".into(),
                    reservation_ordinal: 0,
                }],
            }],
            method_chains: vec![PortableMethodAttributeChainEntryV1 {
                constant_id: 1,
                callable: callable.clone(),
                body_kind: PortableAttributeMethodBodyKindV1::Existing,
                chain: PortableAttributeExecutableChainV1 {
                    target: callable.clone(),
                    rest_arm_pack: Some(PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) }),
                    mediators: vec![PortableAttributeMediatorSpecV1 {
                        application: app_id.clone(),
                        range: telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 1 },
                        tier: PortableMediationTierV1::Implementation,
                        frame: PortableWrapperFrameV1::Getter,
                        value: PortableStaticDescriptorV1::Materialized {
                            descriptor: PortableMaterializationDescriptorV1::Unit,
                        },
                        evidence: PortableExecutableCallEvidenceV1 {
                            type_bindings: vec![],
                            conformance_slots: vec![],
                        },
                        witness: PortableProtocolWitnessSpecV1 {
                            requirement_owner: decl.clone(),
                            requirement_selector: "invoke(_)".into(),
                            requirement_side: 0,
                            recipe: PortableConformanceSlotV1::Forwarded { slot: 0 },
                        },
                    }],
                    body: PortableAttributeChainBodySpecV1::Declared,
                    forward_recipes: vec![],
                },
            }],
            representations: vec![PortableModuleAttributeRepresentationsV1 {
                module: module.clone(),
                specs: vec![PortableAttributeRepresentationSpecV1 {
                    application: app_id.clone(),
                    range: telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 1 },
                    storage: PortableAttributeStorageIdV1::Field {
                        field: StableFieldRef {
                            owner: decl.clone(),
                            side: StableDispatchSide::Instance,
                            name: "field".into(),
                        },
                    },
                    representation: PortableStaticDescriptorV1::Materialized {
                        descriptor: PortableMaterializationDescriptorV1::Unit,
                    },
                    evidence: PortableExecutableCallEvidenceV1 {
                        type_bindings: vec![],
                        conformance_slots: vec![],
                    },
                    physical_type: PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) },
                    initialize_witness: PortableProtocolWitnessSpecV1 {
                        requirement_owner: decl.clone(),
                        requirement_selector: "initialize(_)".into(),
                        requirement_side: 0,
                        recipe: PortableConformanceSlotV1::Forwarded { slot: 0 },
                    },
                    read_witness: PortableProtocolWitnessSpecV1 {
                        requirement_owner: decl.clone(),
                        requirement_selector: "read(_)".into(),
                        requirement_side: 0,
                        recipe: PortableConformanceSlotV1::Forwarded { slot: 0 },
                    },
                    write_witness: PortableProtocolWitnessSpecV1 {
                        requirement_owner: decl.clone(),
                        requirement_selector: "write(_,to)".into(),
                        requirement_side: 0,
                        recipe: PortableConformanceSlotV1::Forwarded { slot: 0 },
                    },
                }],
            }],
            registrations: vec![PortableModuleAttributeRegistrationsV1 {
                module: module.clone(),
                specs: vec![PortableAttributeRegistrationSpecV1 {
                    application: app_id,
                    target: callable.clone(),
                    key: PortableStaticDescriptorV1::Materialized {
                        descriptor: PortableMaterializationDescriptorV1::Unit,
                    },
                    metadata: PortableStaticDescriptorV1::Materialized {
                        descriptor: PortableMaterializationDescriptorV1::Unit,
                    },
                    evidence: PortableExecutableCallEvidenceV1 {
                        type_bindings: vec![],
                        conformance_slots: vec![],
                    },
                }],
            }],
            reflections: vec![PortableModuleDeclarationReflectionsV1 {
                module: module.clone(),
                declarations: vec![PortableDeclarationReflectionSpecV1 {
                    owner: decl.clone(),
                    applications: vec![],
                    storage_members: vec![],
                    components: vec![],
                    variants: vec![],
                    callable_applications: vec![],
                }],
            }],
        };

        validate_executable_attribute_section(&image, Some(&valid_section), None).expect("baseline executable attribute section is valid");

        // Open Tuple rows in an admitted ATTRIBUTES V2 pool use the same
        // checked topology and reference contract as executable recipes.
        use telos_compiler_artifact::executable::semantic::PortableTupleRemainderV1 as TupleTail;
        let mut open = valid_section.clone();
        let any = PortableTypeRecipeId(open.semantic_pool.type_recipes.len() as u32);
        open.semantic_pool.type_recipes.push(PortableTypeRecipeV1::Special { name: "Any".into() });
        let root = open.semantic_pool.type_recipes.len();
        open.semantic_pool.type_recipes.push(PortableTypeRecipeV1::OpenTuple {
            elements: vec![],
            positional_remainder: TupleTail::Typed { ty: any },
            labeled_remainder: TupleTail::Unconstrained,
        });
        validate_executable_attribute_section(&image, Some(&open), None).expect("valid V2 open Tuple recipe");
        open.semantic_pool.type_recipes[root] = PortableTypeRecipeV1::OpenTuple {
            elements: vec![],
            positional_remainder: TupleTail::Closed,
            labeled_remainder: TupleTail::Typed {
                ty: PortableTypeRecipeId(u32::MAX),
            },
        };
        assert!(validate_executable_attribute_section(&image, Some(&open), None).is_err());

        // 1. Out-of-bounds type recipe in rest_arm_pack
        let mut bad_type = valid_section.clone();
        bad_type.method_chains[0].chain.rest_arm_pack = Some(PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(99) });
        assert!(validate_executable_attribute_section(&image, Some(&bad_type), None).is_err());

        // 2. Method chain constant is not a Method
        let mut bad_const = valid_section.clone();
        bad_const.method_chains[0].constant_id = 0; // Symbol
        assert!(validate_executable_attribute_section(&image, Some(&bad_const), None).is_err());

        // 3. Method chain entry callable != chain.target
        let mut bad_target = valid_section.clone();
        bad_target.method_chains[0].chain.target.selector = "other".into();
        assert!(validate_executable_attribute_section(&image, Some(&bad_target), None).is_err());

        // 4. AttributeProvided method without executable attribute section
        let mut provided_img = image.clone();
        if let ConstantRecipeV1::Method { recipe } = &mut provided_img.constants[1] {
            recipe.body = MethodBodyV1::AttributeProvided;
        }
        assert!(validate_executable_attribute_section(&provided_img, None, None).is_err());

        // 5. Provided body on Existing method
        let mut bad_provided = valid_section.clone();
        bad_provided.method_chains[0].body_kind = PortableAttributeMethodBodyKindV1::AttributeProvided;
        assert!(validate_executable_attribute_section(&image, Some(&bad_provided), None).is_err());

        // 6. Duplicate hidden key or bad reservation ordinal
        let mut bad_ordinal = valid_section.clone();
        bad_ordinal.hidden_layouts[0].slots[0].reservation_ordinal = 2;
        assert!(validate_executable_attribute_section(&image, Some(&bad_ordinal), None).is_err());

        // 7. Representation witnesses with duplicate requirement selectors
        let mut bad_rep = valid_section.clone();
        bad_rep.representations[0].specs[0].read_witness.requirement_selector = "initialize(_)".into();
        assert!(validate_executable_attribute_section(&image, Some(&bad_rep), None).is_err());

        // 8. Registration target callable in foreign module
        let mut bad_reg = valid_section.clone();
        let mut foreign_module = module;
        foreign_module.path = Box::new(["foreign".into()]);
        bad_reg.registrations[0].specs[0].target.owner = StableCallableOwnerRef::Declaration(StableDeclarationRef {
            module: foreign_module,
            path: Box::new(["Other".into()]),
        });
        assert!(validate_executable_attribute_section(&image, Some(&bad_reg), None).is_err());
    }

    #[test]
    fn runtime_type_operation_requires_v25_and_two_stack_operands() {
        use telos_compiler_artifact::executable::instruction::{PortableInstructionV1 as I, PortableRuntimeTypeOperationV1};
        use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V24, EXECUTABLE_SCHEMA_V25, PORTABLE_BYTECODE_ABI_V14, PORTABLE_BYTECODE_ABI_V15};
        for operation in [PortableRuntimeTypeOperationV1::Subtype, PortableRuntimeTypeOperationV1::Equivalent] {
            let (mut image, _) = field_method_fixture(&["Example"], false, 0, 1);
            image.compatibility.executable_schema = EXECUTABLE_SCHEMA_V25;
            image.compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V15;
            image.prototypes[1].max_slots = 4;
            image.prototypes[1].code = vec![I::Nil {}, I::Nil {}, I::RuntimeTypeOp { operation }, I::Return {}];
            assert!(image.requires_executable_schema_v25());
            require_executable_schema(&image).unwrap();
            validate_prototype_stack(&image, 1, &image.prototypes[1], PrototypeActivationRoles::default()).unwrap();
            let mut old = image.clone();
            old.compatibility.executable_schema = EXECUTABLE_SCHEMA_V24;
            old.compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V14;
            assert!(old.encode().is_err());
            image.prototypes[1].code = vec![I::RuntimeTypeOp { operation }, I::Return {}];
            assert!(validate_prototype_stack(&image, 1, &image.prototypes[1], PrototypeActivationRoles::default()).is_err());
        }
    }

    #[test]
    fn runtime_type_form_identity_requires_v26_with_operation_specific_arity() {
        use telos_compiler_artifact::executable::instruction::{PortableInstructionV1 as I, PortableRuntimeTypeOperationV1};
        use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V25, EXECUTABLE_SCHEMA_V26, PORTABLE_BYTECODE_ABI_V15, PORTABLE_BYTECODE_ABI_V16};

        for (operation, operands) in [(PortableRuntimeTypeOperationV1::Equal, 2usize), (PortableRuntimeTypeOperationV1::Hash, 1usize)] {
            let (mut image, _) = field_method_fixture(&["Example"], false, 0, 1);
            image.compatibility.executable_schema = EXECUTABLE_SCHEMA_V26;
            image.compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V16;
            image.prototypes[1].max_slots = 4;
            image.prototypes[1].code = std::iter::repeat_n(I::Nil {}, operands)
                .chain([I::RuntimeTypeOp { operation }, I::Return {}])
                .collect();
            assert!(image.requires_executable_schema_v26());
            require_executable_schema(&image).unwrap();
            validate_prototype_stack(&image, 1, &image.prototypes[1], PrototypeActivationRoles::default()).unwrap();

            let mut old = image.clone();
            old.compatibility.executable_schema = EXECUTABLE_SCHEMA_V25;
            old.compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V15;
            assert!(old.encode().is_err(), "V25 must reject the new TypeForm identity operation");

            image.prototypes[1].code = std::iter::repeat_n(I::Nil {}, operands.saturating_sub(1))
                .chain([I::RuntimeTypeOp { operation }, I::Return {}])
                .collect();
            assert!(
                validate_prototype_stack(&image, 1, &image.prototypes[1], PrototypeActivationRoles::default()).is_err(),
                "operation {operation:?} must enforce its exact stack arity"
            );
        }
    }

    #[test]
    fn runtime_type_intersection_requires_v27_and_two_stack_operands() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V26, EXECUTABLE_SCHEMA_V27, PORTABLE_BYTECODE_ABI_V16, PORTABLE_BYTECODE_ABI_V17};

        let (mut image, _) = field_method_fixture(&["Example"], false, 0, 1);
        image.compatibility.executable_schema = EXECUTABLE_SCHEMA_V27;
        image.compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V17;
        image.prototypes[1].max_slots = 4;
        image.prototypes[1].code = vec![I::Nil {}, I::Nil {}, I::RuntimeTypeIntersection {}, I::Return {}];
        assert!(image.requires_executable_schema_v27());
        require_executable_schema(&image).unwrap();
        validate_prototype_stack(&image, 1, &image.prototypes[1], PrototypeActivationRoles::default()).unwrap();

        let mut old = image.clone();
        old.compatibility.executable_schema = EXECUTABLE_SCHEMA_V26;
        old.compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V16;
        assert!(old.encode().is_err(), "V26 must reject RuntimeTypeIntersection");

        image.prototypes[1].code = vec![I::RuntimeTypeIntersection {}, I::Return {}];
        assert!(validate_prototype_stack(&image, 1, &image.prototypes[1], PrototypeActivationRoles::default()).is_err());
    }

    #[test]
    fn runtime_type_union_requires_v24_and_two_stack_operands() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V23, EXECUTABLE_SCHEMA_V24, PORTABLE_BYTECODE_ABI_V13, PORTABLE_BYTECODE_ABI_V14};
        let (mut image, _) = field_method_fixture(&["Example"], false, 0, 1);
        image.compatibility.executable_schema = EXECUTABLE_SCHEMA_V24;
        image.compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V14;
        image.prototypes[1].max_slots = 4;
        image.prototypes[1].code = vec![I::Nil {}, I::Nil {}, I::RuntimeTypeUnion {}, I::Return {}];
        assert!(image.requires_executable_schema_v24());
        require_executable_schema(&image).unwrap();
        validate_prototype_stack(&image, 1, &image.prototypes[1], PrototypeActivationRoles::default()).unwrap();
        let mut old = image.clone();
        old.compatibility.executable_schema = EXECUTABLE_SCHEMA_V23;
        old.compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V13;
        assert!(old.encode().is_err());
        image.prototypes[1].code = vec![I::RuntimeTypeUnion {}, I::Return {}];
        assert!(validate_prototype_stack(&image, 1, &image.prototypes[1], PrototypeActivationRoles::default()).is_err());
    }

    #[test]
    fn reify_type_form_requires_valid_type_recipe_operand() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::semantic::{PortableRuntimeTypeRecipeV1, PortableTypeRecipeId, PortableTypeRecipeV1};
        use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V23, PORTABLE_BYTECODE_ABI_V13};
        let (mut image, context) = field_method_fixture(&["Example"], false, 0, 1);
        if image.semantic_pools.is_empty() {
            image.semantic_pools.push(empty_semantic_pool());
        }
        let pool = &mut image.semantic_pools[0];
        pool.type_recipes.push(PortableTypeRecipeV1::Special { name: "Any".into() });
        pool.exact_value_types.push(PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) });
        image.compatibility.executable_schema = EXECUTABLE_SCHEMA_V23;
        image.compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V13;
        image.prototypes[1].code = vec![I::ReifyTypeForm { index: 0 }, I::Return {}];
        require_executable_schema(&image).unwrap();
        validate_prototype_operands(&image, &context, 1, &image.prototypes[1]).unwrap();
        image.prototypes[1].code[0] = I::ReifyTypeForm { index: 1 };
        assert!(validate_prototype_operands(&image, &context, 1, &image.prototypes[1]).is_err());
    }

    #[test]
    fn runtime_test_carrier_validation_enforces_schema_v22_result_carrier_and_viewer() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::semantic::{
            PortableRuntimeTestCarrierV1, PortableRuntimeTypeRecipeV1, PortableTypeRecipeId, PortableTypeRecipeV1,
        };
        use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V21, EXECUTABLE_SCHEMA_V22, PORTABLE_BYTECODE_ABI_V12};

        let (mut base_image, context) = field_method_fixture(&["Example"], false, 0, 1);
        let module = test_module();

        // Populate semantic pool 0 with one ground recipe and two carrier entries:
        // index 0: result_carrier = Some(...) (valid for RuntimeTestAsTest only)
        // index 1: result_carrier = None (valid for TypeTestRuntime / Admits / Narrow only)
        if base_image.semantic_pools.is_empty() {
            base_image.semantic_pools.push(empty_semantic_pool());
        }
        let pool = &mut base_image.semantic_pools[0];
        pool.type_recipes.push(PortableTypeRecipeV1::Special { name: "Any".into() });
        pool.runtime_test_carriers.push(PortableRuntimeTestCarrierV1 {
            bound: PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) },
            result_carrier: Some(PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) }),
            viewer: module.clone(),
        });
        pool.runtime_test_carriers.push(PortableRuntimeTestCarrierV1 {
            bound: PortableRuntimeTypeRecipeV1::Closed { ty: PortableTypeRecipeId(0) },
            result_carrier: None,
            viewer: module,
        });
        base_image.compatibility.executable_schema = EXECUTABLE_SCHEMA_V22;
        base_image.compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V12;
        base_image.prototypes[1].code = vec![
            I::Nil {},
            I::RuntimeTestAsTest { index: 0 },
            I::Nil {},
            I::TypeTestRuntime { index: 1, negated: false },
            I::Nil {},
            I::RuntimeTestAdmits { index: 1 },
            I::Nil {},
            I::RuntimeTestNarrow { index: 1 },
            I::Return {},
        ];
        base_image.prototypes[1].max_slots = 4;

        require_executable_schema(&base_image).expect("V22 schema is accepted");
        assert!(
            matches!(
                validate_semantic_pools(&base_image, &context),
                Err(ExecutableValidationError::UnknownSemanticIdentity {
                    family: "runtime test carrier viewer",
                    ..
                })
            ),
            "semantic pool validation must reject unregistered carrier viewer modules"
        );
        validate_prototype_operands(&base_image, &context, 1, &base_image.prototypes[1]).expect("valid V22 carrier opcodes pass operand validation");

        // 1. Pre-V22 compatibility must reject encoding RuntimeTestCarrier pool/opcodes.
        let mut old_schema = base_image.clone();
        old_schema.compatibility.executable_schema = EXECUTABLE_SCHEMA_V21;
        assert!(old_schema.encode().is_err(), "V21 must reject runtime test carrier pool/instructions");

        // 2. RuntimeTestAsTest requires result_carrier.is_some().
        let mut missing_result_carrier = base_image.clone();
        missing_result_carrier.prototypes[1].code[1] = I::RuntimeTestAsTest { index: 1 };
        assert!(
            validate_prototype_operands(&missing_result_carrier, &context, 1, &missing_result_carrier.prototypes[1]).is_err(),
            "RuntimeTestAsTest must reject carrier spec without result_carrier"
        );

        // 3. TypeTestRuntime / Admits / Narrow must reject result_carrier.is_some().
        for bad_instr in [
            I::TypeTestRuntime { index: 0, negated: false },
            I::RuntimeTestAdmits { index: 0 },
            I::RuntimeTestNarrow { index: 0 },
        ] {
            let mut bad = base_image.clone();
            bad.prototypes[1].code[3] = bad_instr;
            assert!(
                validate_prototype_operands(&bad, &context, 1, &bad.prototypes[1]).is_err(),
                "non-asTest carrier op must reject result_carrier"
            );
        }

        // 4. Viewer module must match prototype's owning module.
        let mut wrong_viewer = base_image.clone();
        wrong_viewer.semantic_pools[0].runtime_test_carriers[1].viewer.path = Box::new(["foreign".into()]);
        assert!(
            validate_prototype_operands(&wrong_viewer, &context, 1, &wrong_viewer.prototypes[1]).is_err(),
            "carrier viewer mismatch must be rejected"
        );

        // 5. Out-of-bounds carrier index must be rejected.
        let mut oob = base_image.clone();
        oob.prototypes[1].code[1] = I::RuntimeTestAsTest { index: 99 };
        assert!(
            validate_prototype_operands(&oob, &context, 1, &oob.prototypes[1]).is_err(),
            "out-of-bounds carrier index must be rejected"
        );
    }

    #[test]
    fn runtime_intrinsic_formal_admission_rejects_all_hostile_mutations_and_round_trips() {
        use telos_common::runtime_intrinsic::RuntimeIntrinsicOperation;
        use telos_compiler_artifact::ValidationLimits;
        use telos_compiler_artifact::executable::compatibility::PortableNativeAnchorV1;
        use telos_compiler_artifact::executable::constant::{MethodSignatureKindV1, MethodSignatureV1, NativeAnchorId, StableClassRefV1};
        use telos_compiler_artifact::executable::image::ExecutableImageLimitsV1;
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::semantic::{
            PortableBilateralOrientationV1, PortableRuntimeIntrinsicAuthorityV1, PortableRuntimeIntrinsicCoverageV1, PortableRuntimeIntrinsicFastShapeV1,
            PortableRuntimeIntrinsicOperationV1, PortableRuntimeIntrinsicSiteV1, PortableRuntimeRepresentationGuaranteeBasisV1,
            PortableRuntimeRepresentationProofV1,
        };
        use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V36, PORTABLE_BYTECODE_ABI_V18};
        use telos_semantic::metadata::stable_identity::to_stable_callable;
        use telos_semantic::runtime_intrinsic::RuntimeIntrinsicRegistry;
        use telos_type_meta::AllocationBudget;
        use telos_type_meta::identity::StableCallableOwnerRef;

        let registry = RuntimeIntrinsicRegistry::canonical();
        let (mul_callable_id, mul_binding) = registry
            .iter_callables()
            .find(|(_, entry)| entry.operation == RuntimeIntrinsicOperation::NumberMul && entry.native_key.is_some_and(|key| key.arm == "Int"))
            .expect("canonical NumberMul binding");
        let mul_callable = to_stable_callable(mul_callable_id);
        let mul_key = mul_binding.native_key.expect("NumberMul native key");
        let mul_binding_key = crate::native::primitive_binding_key(mul_key);

        let StableCallableOwnerRef::Declaration(number_decl) = &mul_callable.owner else {
            panic!("expected Number declaration owner");
        };

        // Pick a second distinct canonical primitive key from the catalog to test wrong-anchor & wrong-arm tampering.
        let other_record = telos_native_surface::NATIVE_SURFACE_CATALOG
            .iter()
            .find(|record| record.surface.key != mul_key && record.surface.key.owner == mul_key.owner && record.surface.key.selector == mul_key.selector)
            .expect("Number::*(_) must have another typed arm (e.g. Float)");
        let other_arm_key = other_record.surface.key;
        let unrelated_record = telos_native_surface::NATIVE_SURFACE_CATALOG
            .iter()
            .find(|record| record.surface.key.selector != mul_key.selector)
            .expect("unrelated native primitive");

        let (mut base_image, mut context) = field_method_fixture(&["Example"], false, 0, 1);
        context.callables.insert(mul_callable.clone());
        if base_image.semantic_pools.is_empty() {
            base_image.semantic_pools.push(empty_semantic_pool());
        }
        let other_arm_binding_key = crate::native::primitive_binding_key(other_arm_key);
        let unrelated_binding_key = crate::native::primitive_binding_key(unrelated_record.surface.key);
        base_image.native_anchors = vec![
            PortableNativeAnchorV1 {
                binding_key: mul_binding_key.clone(),
                owner: StableClassRefV1 {
                    declaration: number_decl.clone(),
                    side: mul_callable.side,
                },
                signature: MethodSignatureV1 {
                    selector: "*(_)".into(),
                    kind: MethodSignatureKindV1::Method { slots: 1 },
                    positional_arity: 1,
                    rest: None,
                },
                contract_identity: None,
            },
            PortableNativeAnchorV1 {
                binding_key: other_arm_binding_key.clone(),
                owner: StableClassRefV1 {
                    declaration: number_decl.clone(),
                    side: mul_callable.side,
                },
                signature: MethodSignatureV1 {
                    selector: "*(_)".into(),
                    kind: MethodSignatureKindV1::Method { slots: 1 },
                    positional_arity: 1,
                    rest: None,
                },
                contract_identity: None,
            },
            PortableNativeAnchorV1 {
                binding_key: unrelated_binding_key.clone(),
                owner: StableClassRefV1 {
                    declaration: number_decl.clone(),
                    side: mul_callable.side,
                },
                signature: MethodSignatureV1 {
                    selector: unrelated_record.surface.key.selector.to_owned(),
                    kind: MethodSignatureKindV1::Method { slots: 1 },
                    positional_arity: 1,
                    rest: None,
                },
                contract_identity: None,
            },
        ];
        base_image.native_anchors.sort_by(|a, b| a.binding_key.cmp(&b.binding_key));
        let mul_anchor_id = NativeAnchorId(base_image.native_anchors.iter().position(|a| a.binding_key == mul_binding_key).unwrap() as u32);
        let other_arm_anchor_id = NativeAnchorId(base_image.native_anchors.iter().position(|a| a.binding_key == other_arm_binding_key).unwrap() as u32);
        let unrelated_anchor_id = NativeAnchorId(base_image.native_anchors.iter().position(|a| a.binding_key == unrelated_binding_key).unwrap() as u32);
        base_image.semantic_pools[0].runtime_intrinsics.push(PortableRuntimeIntrinsicSiteV1 {
            operation: PortableRuntimeIntrinsicOperationV1::NumberMul,
            callable: mul_callable.clone(),
            representation: PortableRuntimeRepresentationProofV1::Guarded {
                shape: PortableRuntimeIntrinsicFastShapeV1::ImmediateIntImmediateInt,
            },
            authority: PortableRuntimeIntrinsicAuthorityV1::ExactCallable,
            coverage: PortableRuntimeIntrinsicCoverageV1::FastShapeOnly,
            native_anchor: Some(mul_anchor_id),
            orientation: Some(PortableBilateralOrientationV1::Direct),
        });
        for side in [StableDispatchSide::Instance, StableDispatchSide::Class] {
            base_image.classes.push(telos_compiler_artifact::executable::module::PortableClassRecipeV2 {
                class: StableClassRefV1 {
                    declaration: number_decl.clone(),
                    side,
                },
                allocation: telos_compiler_artifact::executable::module::PortableClassAllocationV1::SourceDeclared,
                superclass: None,
                metaclass: None,
                fields: vec![],
                field_count: 0,
                immutable_slots: vec![],
                native_repr: false,
                sealed: false,
                is_abstract: false,
                is_base: true,
            });
        }
        base_image
            .classes
            .sort_by(|a, b| (&a.class.declaration, a.class.side).cmp(&(&b.class.declaration, b.class.side)));
        base_image.compatibility = telos_compiler_artifact::executable::compatibility::ExecutableCompatibilityV1::current_v37(
            telos_compiler_artifact::executable::compatibility::CompilationProfileV1::Debug,
            &base_image.native_anchors,
            &base_image.primordial_roles,
        )
        .expect("V37 compatibility");
        if base_image.modules.is_empty() {
            let module = test_module();
            base_image.modules.push(telos_compiler_artifact::executable::module::PortableModuleV1 {
                identity: module.clone(),
                initializer: telos_compiler_artifact::executable::prototype::PrototypeId(0),
                linked_reads: vec![],
                source: telos_compiler_artifact::executable::prototype::SourceMapId(0),
                eager: false,
            });
            base_image.bootstrap.deferred_modules.push(module);
        }
        // 0: Nil (lhs), 1: Nil (rhs), 2: TryRuntimeIntrinsic(site 0, operands 2, miss +1),
        // 3: Return (hit: depth 1), 4: Pop (miss: depth 2 -> 1), 5: Return (depth 1)
        base_image.prototypes[1].max_slots = 4;
        base_image.prototypes[1].code = vec![
            I::Nil {},
            I::Nil {},
            I::TryRuntimeIntrinsic {
                site: 0,
                operands: 2,
                miss_offset: 1,
            },
            I::Return {},
            I::Pop {},
            I::Return {},
        ];
        for proto in &mut base_image.prototypes {
            proto.spans = vec![telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 }; proto.code.len()];
        }
        if base_image.source_maps.is_empty() {
            base_image.source_maps.push(telos_compiler_artifact::executable::module::PortableSourceMapV1 {
                logical_uri: "test://rif.telos".into(),
                module: test_module(),
                line_starts: vec![0],
                source_span: None,
            });
        }

        // Baseline valid V37/ABI V19 image must pass schema, semantic pool, operand, stack, and codec round-trip checks.
        assert!(base_image.requires_executable_schema_v37());
        assert!(base_image.requires_portable_bytecode_abi_v19());
        require_executable_schema(&base_image).expect("V37 schema accepted");
        validate_semantic_pools(&base_image, &context).expect("valid runtime intrinsic pool accepted");
        validate_prototype_operands(&base_image, &context, 1, &base_image.prototypes[1]).expect("valid operands accepted");
        validate_prototype_stack(&base_image, 1, &base_image.prototypes[1], PrototypeActivationRoles::default()).expect("valid stack depths accepted");
        let encoded = base_image.encode().expect("V37 encode");
        let decoded = ExecutableImageV1::decode(
            &encoded,
            &ValidationLimits::default(),
            &ExecutableImageLimitsV1::default(),
            &mut AllocationBudget::new(8 * 1024 * 1024),
        )
        .expect("V37 decode");
        assert_eq!(decoded.semantic_pools[0].runtime_intrinsics.len(), 1);

        // Source-free materialization of decoded semantic pool into a live Chunk must resolve to IntMulI64.
        let mut vm = crate::vm::VM::new();
        let materialized = super::super::semantic_materialize::materialize_semantic_pool(&mut vm, &decoded.semantic_pools[0], &[], &decoded.native_anchors)
            .expect("source-free semantic pool materialization");
        let mut chunk = crate::chunk::Chunk::new();
        chunk.executable_semantics = materialized.0;
        chunk.materialize_runtime_intrinsics().expect("materialize resolved intrinsic");
        assert_eq!(chunk.resolved_runtime_intrinsics.len(), 1);
        assert_eq!(
            chunk.resolved_runtime_intrinsics[0].executor,
            crate::vm::runtime_intrinsic::RuntimeIntrinsicExecutor::IntMulI64
        );

        // --- Hostile Artifact Matrix (ARTIFACT-CONTRACT.md §27) ---

        // 0. Pre-V37 / Pre-ABI-V19 schema downgrade must fail closed.
        let mut old_schema = base_image.clone();
        old_schema.compatibility.executable_schema = EXECUTABLE_SCHEMA_V36;
        old_schema.compatibility.portable_bytecode_abi = PORTABLE_BYTECODE_ABI_V18;
        assert!(require_executable_schema(&old_schema).is_err(), "V36 must reject RIF sites/opcodes");
        assert!(old_schema.encode().is_err(), "V36 encode must reject RIF sites/opcodes");

        // 1. Out-of-range site index.
        let mut bad = base_image.clone();
        bad.prototypes[1].code[2] = I::TryRuntimeIntrinsic {
            site: 7,
            operands: 2,
            miss_offset: 1,
        };
        assert!(validate_prototype_operands(&bad, &context, 1, &bad.prototypes[1]).is_err(), "1: OOB site");

        // 2. Operation / fast-shape mismatch (NumberMul with FloatFloat on Int arm).
        let mut bad = base_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].representation = PortableRuntimeRepresentationProofV1::Guarded {
            shape: PortableRuntimeIntrinsicFastShapeV1::FloatFloat,
        };
        assert!(validate_semantic_pools(&bad, &context).is_err(), "2: op/shape mismatch");

        // 3. Forged Guaranteed { CanonicalDomain } on Int (variable-representation domain!).
        let mut bad = base_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].representation = PortableRuntimeRepresentationProofV1::Guaranteed {
            shape: PortableRuntimeIntrinsicFastShapeV1::ImmediateIntImmediateInt,
            basis: PortableRuntimeRepresentationGuaranteeBasisV1::CanonicalDomain,
        };
        assert!(validate_semantic_pools(&bad, &context).is_err(), "3: forged CanonicalDomain on Int");

        // 4. Complete integer coverage is now supported, but a Float arm
        // cannot acquire that coverage. Establish a valid Float row first.
        let mut complete_int = base_image.clone();
        complete_int.semantic_pools[0].runtime_intrinsics[0].coverage = PortableRuntimeIntrinsicCoverageV1::CompleteSemanticDomain;
        assert!(validate_semantic_pools(&complete_int, &context).is_ok(), "complete Int coverage");
        let (float_callable_id, _) = registry
            .iter_callables()
            .find(|(_, entry)| entry.native_key == Some(other_arm_key))
            .expect("other typed arm");
        let float_callable = to_stable_callable(float_callable_id);
        context.callables.insert(float_callable.clone());
        let mut bad = base_image.clone();
        let float_site = &mut bad.semantic_pools[0].runtime_intrinsics[0];
        float_site.callable = float_callable.clone();
        float_site.native_anchor = Some(other_arm_anchor_id);
        float_site.representation = PortableRuntimeRepresentationProofV1::Guarded {
            shape: PortableRuntimeIntrinsicFastShapeV1::FloatFloat,
        };
        assert!(validate_semantic_pools(&bad, &context).is_ok(), "valid Float coverage");
        bad.semantic_pools[0].runtime_intrinsics[0].coverage = PortableRuntimeIntrinsicCoverageV1::CompleteSemanticDomain;
        assert!(validate_semantic_pools(&bad, &context).is_err(), "4: unsupported Float CompleteSemanticDomain");
        context.callables.remove(&float_callable);

        // 5. Nonexistent stable callable (absent from P7 authority).
        let mut bad = base_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].callable.selector = "notRegistered(_)".into();
        assert!(validate_semantic_pools(&bad, &context).is_err(), "5: nonexistent stable callable");

        // 6. Registered P7 callable that is not in canonical runtime-intrinsic registry.
        let mut bad = base_image.clone();
        let mut foreign_callable = mul_callable.clone();
        foreign_callable.selector = "notAnIntrinsic(_)".into();
        context.callables.insert(foreign_callable.clone());
        bad.semantic_pools[0].runtime_intrinsics[0].callable = foreign_callable.clone();
        assert!(validate_semantic_pools(&bad, &context).is_err(), "6: non-canonical callable");
        context.callables.remove(&foreign_callable);

        // 7. Callable mapped to a different operation (NumberAdd declared on NumberMul callable).
        let mut bad = base_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].operation = PortableRuntimeIntrinsicOperationV1::NumberAdd;
        assert!(validate_semantic_pools(&bad, &context).is_err(), "7: operation disagrees with callable");

        // 8. Missing native anchor on ExactCallable native intrinsic.
        let mut bad = base_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].native_anchor = None;
        assert!(validate_semantic_pools(&bad, &context).is_err(), "8: missing native anchor");

        // 9. Out-of-range native anchor index.
        let mut bad = base_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].native_anchor = Some(NativeAnchorId(99));
        assert!(validate_semantic_pools(&bad, &context).is_err(), "9: OOB native anchor");

        // 10. Wrong typed arm anchor (same owner+selector, Float arm instead of Int arm).
        let mut bad = base_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].native_anchor = Some(other_arm_anchor_id);
        assert!(validate_semantic_pools(&bad, &context).is_err(), "10: wrong typed arm anchor");

        // 11. Unrelated native anchor (different selector / no matching op).
        let mut bad = base_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].native_anchor = Some(unrelated_anchor_id);
        assert!(validate_semantic_pools(&bad, &context).is_err(), "11: unrelated native anchor");

        // 12. Native anchor owner/selector disagrees with callable.
        let mut bad = base_image.clone();
        bad.native_anchors[mul_anchor_id.0 as usize].signature.selector = "+(_)".into();
        assert!(validate_semantic_pools(&bad, &context).is_err(), "12: anchor selector mismatch");

        // 13. Operand count mismatch on TryRuntimeIntrinsic.
        let mut bad = base_image.clone();
        bad.prototypes[1].code[2] = I::TryRuntimeIntrinsic {
            site: 0,
            operands: 1,
            miss_offset: 1,
        };
        assert!(
            validate_prototype_operands(&bad, &context, 1, &bad.prototypes[1]).is_err(),
            "13: operand count mismatch"
        );

        // 14. Invalid miss jump target (out of bounds).
        let mut bad = base_image.clone();
        bad.prototypes[1].code[2] = I::TryRuntimeIntrinsic {
            site: 0,
            operands: 2,
            miss_offset: 99,
        };
        assert!(
            validate_prototype_stack(&bad, 1, &bad.prototypes[1], PrototypeActivationRoles::default()).is_err(),
            "14: invalid miss jump target"
        );

        // 15. Stack underflow at TryRuntimeIntrinsic (only 1 operand pushed for binary op).
        let mut bad = base_image.clone();
        bad.prototypes[1].code = vec![
            I::Nil {},
            I::TryRuntimeIntrinsic {
                site: 0,
                operands: 2,
                miss_offset: 1,
            },
            I::Return {},
            I::Return {},
        ];
        assert!(
            validate_prototype_stack(&bad, 1, &bad.prototypes[1], PrototypeActivationRoles::default()).is_err(),
            "15: stack underflow"
        );

        // 16. Stack depth mismatch on miss edge (miss edge keeps depth 2, returning without popping or merging wrong depth).
        let mut bad = base_image.clone();
        bad.prototypes[1].code = vec![
            I::Nil {},
            I::Nil {},
            I::TryRuntimeIntrinsic {
                site: 0,
                operands: 2,
                miss_offset: 0, // miss merges immediately with hit at ip=3 where depth is 1 vs 2!
            },
            I::Return {},
        ];
        assert!(
            validate_prototype_stack(&bad, 1, &bad.prototypes[1], PrototypeActivationRoles::default()).is_err(),
            "16: hit/miss stack depth conflict"
        );

        // 17. Unconditional RuntimeIntrinsic referencing a Guarded site.
        let mut bad = base_image.clone();
        bad.prototypes[1].code = vec![I::Nil {}, I::Nil {}, I::RuntimeIntrinsic { site: 0, operands: 2 }, I::Return {}];
        assert!(
            validate_prototype_operands(&bad, &context, 1, &bad.prototypes[1]).is_err(),
            "17: RuntimeIntrinsic on Guarded site"
        );

        // 18. TryRuntimeIntrinsic referencing a Guaranteed site (must be rejected at operand check too).
        let mut bad = base_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].representation = PortableRuntimeRepresentationProofV1::Guaranteed {
            shape: PortableRuntimeIntrinsicFastShapeV1::ImmediateIntImmediateInt,
            basis: PortableRuntimeRepresentationGuaranteeBasisV1::CanonicalDomain,
        };
        assert!(
            validate_prototype_operands(&bad, &context, 1, &bad.prototypes[1]).is_err(),
            "18: TryRuntimeIntrinsic on Guaranteed site"
        );
    }

    #[test]
    fn wrapper_body_evidence_binds_installed_bytes_getter_and_rejects_mutations() {
        use telos_common::runtime_intrinsic::RuntimeIntrinsicOperation;
        use telos_compiler_artifact::ValidationLimits;
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::prototype::{ConstantId, PortableSendSiteKindV1, PortableSendSiteV2};
        use telos_semantic::runtime_intrinsic::runtime_intrinsic_wrapper_target;
        let path = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../artifacts/universe.telosc")));
        let bytes = std::fs::read(path).unwrap();
        let loaded = crate::modules::canonical_artifact::load_universe_telosc_from_bytes(&bytes, &ValidationLimits::default()).unwrap();
        let validated = loaded.executable().unwrap();
        let image = validated.image();
        let context = ExecutableValidationContext::new(loaded.formal_image.linked(), &loaded.formal_image, &loaded.metadata).unwrap();
        let activations = collect_executable_provenance(image, &context, true).unwrap();
        let snapshot = loaded.formal_image.snapshot();
        let getter = |key| {
            telos_semantic::identity::CallableId::new(
                telos_semantic::core_surface::universe_declaration(key),
                telos_common::selector::Selector::getter("size").unwrap(),
                telos_semantic::identity::DispatchSide::Instance,
            )
        };
        let callable = getter(telos_native_meta::UniverseKey::Bytes);
        let target = runtime_intrinsic_wrapper_target(snapshot, &callable).expect("exact P7 semantic target");
        assert_eq!(target.binding.operation, RuntimeIntrinsicOperation::BytesSize);
        // Exercise the same semantic boundary reconstruction with explicit
        // source facts and hostile imported facts. Use a fresh source analysis
        // table so the immutable admitted snapshot is never mutated.
        use telos_semantic::caller_contract::{CallBoundaryAnalysis, CallerSendContract, ProvenSendContract};
        use telos_semantic::types::evidence::{EvidenceOrigin, TypeKnowledge};
        let analysis = snapshot.callable_analyses.get(&callable).unwrap();
        let call_id = analysis.expressions.values().find(|e| e.callable.is_some()).unwrap().id;
        let receiver_id = analysis.expressions.values().find(|e| e.callable.is_none()).unwrap().id;
        let receiver_type = analysis.expressions.get(&receiver_id).unwrap().knowledge.ty().unwrap();
        let result_type = analysis.expressions.get(&call_id).unwrap().knowledge.ty().unwrap();
        let fresh_analysis = || {
            let mut clone = analysis.as_ref().clone();
            clone.expressions = analysis.expressions.iter().map(|(id, row)| (*id, row.clone())).collect();
            clone
        };
        let check = |analysis: telos_semantic::checker::analysis::CallableAnalysis| {
            let mut changed = snapshot.as_ref().clone();
            let mut table = telos_semantic::checker::analysis::CallableAnalysisTable::new();
            table.insert_source(callable.clone(), Arc::new(analysis)).unwrap();
            changed.callable_analyses = Arc::new(table);
            runtime_intrinsic_wrapper_target(&changed, &callable)
        };
        let mut explicit = fresh_analysis();
        let call = explicit.expressions.get_source_mut(&call_id).unwrap().unwrap();
        call.caller_surface = Some(receiver_type);
        call.call_boundary = Some(CallBoundaryAnalysis::Proven(ProvenSendContract::default()));
        assert_eq!(check(explicit), Some(target.clone()));
        let mut bad = fresh_analysis();
        bad.expressions.get_source_mut(&call_id).unwrap().unwrap().call_boundary = Some(CallBoundaryAnalysis::Checked(CallerSendContract {
            message_type: result_type,
            arguments: result_type,
            result: result_type,
        }));
        assert!(check(bad).is_none());
        let mut bad = fresh_analysis();
        bad.expressions.get_source_mut(&call_id).unwrap().unwrap().call_boundary = Some(CallBoundaryAnalysis::Proven(ProvenSendContract {
            arguments: None,
            result: Some(result_type),
        }));
        assert!(check(bad).is_none());
        let mut bad = fresh_analysis();
        bad.expressions.get_source_mut(&call_id).unwrap().unwrap().caller_surface = Some(result_type);
        assert!(check(bad).is_none());
        let mut bad = fresh_analysis();
        bad.expressions.get_source_mut(&receiver_id).unwrap().unwrap().knowledge = TypeKnowledge::established(result_type, EvidenceOrigin::Flow);
        assert!(check(bad).is_none());
        let mut bad = fresh_analysis();
        bad.expressions.get_source_mut(&call_id).unwrap().unwrap().knowledge = TypeKnowledge::established(receiver_type, EvidenceOrigin::Flow);
        assert!(check(bad).is_none());
        let mut bad = fresh_analysis();
        bad.exits.normal_returns.push(bad.exits.normal_returns[0].clone());
        assert!(check(bad).is_none());
        let mut bad = fresh_analysis();
        bad.exits.throws.push(bad.exits.normal_returns[0].flow.clone());
        assert!(check(bad).is_none());

        let evidence = validated.wrapper_body_evidence(&callable).expect("canonical Bytes forwarding body").clone();
        assert_eq!(evidence.wrapper, to_stable_callable(&callable));
        assert_eq!(evidence.delegated, to_stable_callable(&target.delegated));
        assert_eq!(evidence.operation, RuntimeIntrinsicOperation::BytesSize);
        assert_eq!(
            evidence.semantic_normalization_version,
            telos_semantic::runtime_intrinsic::WRAPPER_SEMANTIC_NORMALIZATION_VERSION
        );
        assert_eq!(evidence.compiler_normalization_version, 2);
        assert_ne!(evidence.body_digest, telos_compiler_artifact::digest::ArtifactDigest::ZERO);
        let certificate = evidence.certificate();
        assert!(validated.verify_wrapper_certificate(&certificate));
        let mut bad = certificate.clone();
        bad.semantic_normalization_version += 1;
        assert!(!validated.verify_wrapper_certificate(&bad));
        let mut bad = certificate.clone();
        bad.compiler_normalization_version += 1;
        assert!(!validated.verify_wrapper_certificate(&bad));
        let mut bad = certificate.clone();
        bad.body_digest[0] ^= 1;
        assert!(!validated.verify_wrapper_certificate(&bad));
        let mut bad = certificate.clone();
        bad.delegated_callable = certificate.callable.clone();
        assert!(!validated.verify_wrapper_certificate(&bad));
        let mut bad = certificate.clone();
        bad.operation = telos_compiler_artifact::executable::semantic::PortableRuntimeIntrinsicOperationV1::ListLength;
        assert!(!validated.verify_wrapper_certificate(&bad));

        for key in [
            telos_native_meta::UniverseKey::List,
            telos_native_meta::UniverseKey::Array,
            telos_native_meta::UniverseKey::Vector,
            telos_native_meta::UniverseKey::Slice,
        ] {
            assert!(runtime_intrinsic_wrapper_target(snapshot, &getter(key)).is_some(), "generic owner {key:?}");
            assert!(
                validated.wrapper_body_evidence(&getter(key)).is_some(),
                "generic owner {key:?} must derive validated body evidence"
            );
        }
        assert!(
            runtime_intrinsic_wrapper_target(snapshot, &getter(telos_native_meta::UniverseKey::Tuple)).is_none(),
            "Tuple impl-owned size wrapper remains deferred"
        );
        assert_eq!(
            wrapper::collect_wrapper_body_evidence(image, snapshot, &activations),
            wrapper::collect_wrapper_body_evidence_linear(image, snapshot, &activations),
            "indexed and streaming collection must establish identical evidence"
        );
        let stable = to_stable_callable(&callable);
        let (body, method_constant) = activations
            .iter()
            .enumerate()
            .find_map(|(ip, activation)| {
                let activation = activation.as_ref()?;
                if activation.conformance_caller != ProvenanceFact::Exact(Some(stable.clone())) {
                    return None;
                }
                let ProvenanceFact::Exact(ActivationAuthority {
                    origin: ReceiverOrigin::Method { method_constant, .. },
                    ..
                }) = &activation.receiver
                else {
                    return None;
                };
                Some((ip, *method_constant))
            })
            .unwrap();
        let derive = |image: &ExecutableImageV1| wrapper::derive_wrapper_body_evidence(image, snapshot, &activations, validated.attributes(), &callable);
        let ConstantRecipeV1::Method { recipe } = &image.constants[method_constant] else {
            panic!("wrapper recipe")
        };
        let anchor = image
            .native_anchors
            .iter()
            .find(|a| a.binding_key == crate::native::primitive_binding_key(target.binding.native_key.unwrap()))
            .unwrap();
        let digest = |semantic_version, compiler_version, delegate: &StableCallableRef, operation| {
            telos_compiler_artifact::executable::wrapper::forwarding_getter_body_digest(
                semantic_version,
                compiler_version,
                &evidence.wrapper,
                delegate,
                operation,
                recipe,
                anchor,
            )
            .unwrap()
        };
        let sem_ver = telos_semantic::runtime_intrinsic::WRAPPER_SEMANTIC_NORMALIZATION_VERSION;
        assert_eq!(digest(sem_ver, 2, &evidence.delegated, "BytesSize"), evidence.body_digest);
        assert_ne!(digest(sem_ver - 1, 2, &evidence.delegated, "BytesSize"), evidence.body_digest);
        assert_ne!(digest(sem_ver, 1, &evidence.delegated, "BytesSize"), evidence.body_digest);
        assert_ne!(digest(sem_ver, 2, &evidence.wrapper, "BytesSize"), evidence.body_digest);
        assert_ne!(digest(sem_ver, 2, &evidence.delegated, "ListLength"), evidence.body_digest);

        // Diagnostic/source movement and constant-pool index relocation do
        // not change semantic body identity.
        let mut relocated = image.clone();
        let new_constant = ConstantId(relocated.constants.len() as u32);
        let original_symbol = relocated.prototypes[body].constants[0];
        relocated.constants.push(relocated.constants[original_symbol.0 as usize].clone());
        relocated.prototypes[body].constants.push(new_constant);
        relocated.prototypes[body].code[1] = I::Invoke { operand0: 0, operand1: 1 };
        relocated.prototypes[body].spans.clear();
        relocated.prototypes[body].name = "presentation-only".into();
        assert_eq!(derive(&relocated), Some(evidence.clone()));

        let reject_code = |code| {
            let mut changed = image.clone();
            changed.prototypes[body].code = code;
            assert!(derive(&changed).is_none());
        };
        reject_code(vec![I::Nil {}, I::Invoke { operand0: 0, operand1: 0 }, I::Return {}]);
        reject_code(vec![I::GetSelf {}, I::Invoke { operand0: 0, operand1: 0 }, I::Pop {}, I::True {}, I::Return {}]);
        reject_code(vec![
            I::GetSelf {},
            I::Invoke { operand0: 0, operand1: 0 },
            I::JumpIfFalse { operand0: 0 },
            I::Return {},
        ]);
        reject_code(vec![
            I::GetSelf {},
            I::Invoke { operand0: 0, operand1: 0 },
            I::Invoke { operand0: 0, operand1: 0 },
            I::Return {},
        ]);
        reject_code(vec![
            I::GetSelf {},
            I::InvokeSpecialized {
                operand0: 0,
                operand1: 0,
                operand2: 0,
            },
            I::Return {},
        ]);
        reject_code(vec![I::GetSelf {}, I::Invoke { operand0: 1, operand1: 0 }, I::Return {}]);
        let mut changed = image.clone();
        changed.constants[original_symbol.0 as usize] = ConstantRecipeV1::Symbol { text: "hash".into() };
        assert!(derive(&changed).is_none());
        let mut changed = image.clone();
        changed.prototypes[body].send_sites.push(PortableSendSiteV2 {
            instruction: 1,
            kind: PortableSendSiteKindV1::Checked { construction: 0 },
            caller_surface: None,
            proven_arguments: None,
            proven_result: None,
            actual_scalar_arguments: None,
            tuple_at: None,
        });
        assert!(derive(&changed).is_none());
        let mut changed = image.clone();
        let ConstantRecipeV1::Method { recipe } = &mut changed.constants[method_constant] else {
            panic!("method")
        };
        recipe.attributes.push(original_symbol);
        assert!(derive(&changed).is_none());
        let mut changed = image.clone();
        let ConstantRecipeV1::Method { recipe } = &mut changed.constants[method_constant] else {
            panic!("method")
        };
        recipe.contracts = Some(vec![telos_compiler_artifact::executable::constant::ContractRecipeV1 {
            predicate: "requires".into(),
            value: original_symbol,
        }]);
        assert!(derive(&changed).is_none());
        let mut changed = image.clone();
        let anchor = changed
            .native_anchors
            .iter_mut()
            .find(|a| a.binding_key == crate::native::primitive_binding_key(target.binding.native_key.unwrap()))
            .unwrap();
        anchor.signature.selector = "hash".into();
        assert!(derive(&changed).is_none());
        let mut changed = image.clone();
        changed
            .native_anchors
            .iter_mut()
            .find(|a| a.binding_key == crate::native::primitive_binding_key(target.binding.native_key.unwrap()))
            .unwrap()
            .contract_identity = Some("stale-catalog".into());
        assert!(derive(&changed).is_none());

        // An installed method identity cannot be replaced by a lexical name.
        let mut wrong = activations.clone();
        wrong[body].as_mut().unwrap().conformance_caller = ProvenanceFact::Exact(None);
        assert!(wrapper::derive_wrapper_body_evidence(image, snapshot, &wrong, validated.attributes(), &callable).is_none());
        assert_eq!(
            wrapper::collect_wrapper_body_evidence(image, snapshot, &wrong),
            wrapper::collect_wrapper_body_evidence_linear(image, snapshot, &wrong)
        );
    }

    #[test]
    fn package_runtime_intrinsic_formal_admission_rejects_hostile_mutations() {
        use telos_common::runtime_intrinsic::RuntimeIntrinsicOperation;
        use telos_compiler_artifact::executable::constant::{MethodSignatureKindV1, NativeAnchorId};
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::semantic::{
            PortableRuntimeIntrinsicAuthorityV1, PortableRuntimeIntrinsicCoverageV1, PortableRuntimeIntrinsicFastShapeV1, PortableRuntimeIntrinsicOperationV1,
            PortableRuntimeIntrinsicSiteV1, PortableRuntimeRepresentationProofV1,
        };
        use telos_semantic::metadata::stable_identity::to_stable_callable;
        use telos_semantic::runtime_intrinsic::RuntimeIntrinsicRegistry;

        let registry = RuntimeIntrinsicRegistry::canonical();
        let (callable, binding) = registry
            .iter_callables()
            .find(|(_, binding)| binding.operation == RuntimeIntrinsicOperation::NumberMul && binding.native_key.is_some_and(|key| key.arm == "Int"))
            .expect("canonical NumberMul binding");
        let stable_callable = to_stable_callable(callable);
        let StableCallableOwnerRef::Declaration(owner) = &stable_callable.owner else {
            panic!("expected canonical Number owner");
        };
        let mut universe_prefix = empty_image();
        universe_prefix.native_anchors.push(PortableNativeAnchorV1 {
            binding_key: crate::native::primitive_binding_key(binding.native_key.expect("canonical native key")),
            owner: StableClassRefV1 {
                declaration: owner.clone(),
                side: stable_callable.side,
            },
            signature: MethodSignatureV1 {
                selector: callable.selector.encode(),
                kind: MethodSignatureKindV1::Method { slots: 1 },
                positional_arity: 1,
                rest: None,
            },
            contract_identity: None,
        });
        let prefixes = [&universe_prefix];
        let source: Arc<str> = Arc::from("class Probe { check() -> Bool { true } }");
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let semantic_module = telos_modules::identity::ModuleId::universe(telos_modules::identity::ModulePath::from_components(vec![
            telos_modules::identity::ModuleComponent::from_identifier("object").unwrap(),
        ]));
        let snapshot = telos_semantic::analyze_single_module(semantic_module, source, Arc::new(parsed))
            .unwrap()
            .snapshot;

        let mut pkg_image = empty_image();
        pkg_image.semantic_pools.push(empty_semantic_pool());
        pkg_image.semantic_pools[0].runtime_intrinsics.push(PortableRuntimeIntrinsicSiteV1 {
            operation: PortableRuntimeIntrinsicOperationV1::NumberMul,
            callable: stable_callable.clone(),
            representation: PortableRuntimeRepresentationProofV1::Guarded {
                shape: PortableRuntimeIntrinsicFastShapeV1::ImmediateIntImmediateInt,
            },
            authority: PortableRuntimeIntrinsicAuthorityV1::ExactCallable,
            coverage: PortableRuntimeIntrinsicCoverageV1::FastShapeOnly,
            orientation: None,
            native_anchor: None,
        });
        let mut proto = probe_prototype(vec![
            I::Nil {},
            I::Nil {},
            I::TryRuntimeIntrinsic {
                site: 0,
                operands: 2,
                miss_offset: 1,
            },
            I::Return {},
            I::Pop {},
            I::Return {},
        ]);
        proto.max_slots = 4;
        pkg_image.prototypes.push(proto);

        assert!(
            validate_package_runtime_intrinsics(&pkg_image, &prefixes, &snapshot, None).is_ok(),
            "baseline valid package site must admit cleanly"
        );

        // The Universe anchor must be present; a package prefix cannot replace it.
        assert!(validate_package_runtime_intrinsics(&pkg_image, &[], &snapshot, None).is_err());
        let empty_universe = empty_image();
        assert!(validate_package_runtime_intrinsics(&pkg_image, &[&empty_universe], &snapshot, None).is_err());
        assert!(validate_package_runtime_intrinsics(&pkg_image, &[&empty_universe, &universe_prefix], &snapshot, None).is_err());
        let mut wrong_anchor = universe_prefix.clone();
        wrong_anchor.native_anchors[0].signature.selector = "+(_)".into();
        assert!(validate_package_runtime_intrinsics(&pkg_image, &[&wrong_anchor], &snapshot, None).is_err());

        // Canonical unary domain is a valid proof, but it cannot be
        // forged for a Number-owned typed arm or another physical shape.
        use telos_compiler_artifact::executable::semantic::PortableRuntimeRepresentationGuaranteeBasisV1 as Basis;
        let mut forged_int = pkg_image.clone();
        forged_int.semantic_pools[0].runtime_intrinsics[0].representation = PortableRuntimeRepresentationProofV1::Guaranteed {
            shape: PortableRuntimeIntrinsicFastShapeV1::ImmediateIntImmediateInt,
            basis: Basis::CanonicalDomain,
        };
        forged_int.prototypes[0].code = vec![I::Nil {}, I::Nil {}, I::RuntimeIntrinsic { site: 0, operands: 2 }, I::Return {}];
        assert!(validate_package_runtime_intrinsics(&forged_int, &prefixes, &snapshot, None).is_err());

        let (finite_callable, finite_binding) = registry
            .iter_callables()
            .find(|(_, b)| b.operation == RuntimeIntrinsicOperation::FloatIsFinite)
            .unwrap();
        let finite_stable = to_stable_callable(finite_callable);
        let StableCallableOwnerRef::Declaration(finite_owner) = &finite_stable.owner else {
            panic!("Float owner")
        };
        let mut finite_prefix = universe_prefix.clone();
        finite_prefix.native_anchors.push(PortableNativeAnchorV1 {
            binding_key: crate::native::primitive_binding_key(finite_binding.native_key.unwrap()),
            owner: StableClassRefV1 {
                declaration: finite_owner.clone(),
                side: finite_stable.side,
            },
            signature: MethodSignatureV1 {
                selector: finite_callable.selector.encode(),
                kind: MethodSignatureKindV1::Getter,
                positional_arity: 0,
                rest: None,
            },
            contract_identity: None,
        });
        let mut finite = pkg_image.clone();
        let site = &mut finite.semantic_pools[0].runtime_intrinsics[0];
        site.operation = PortableRuntimeIntrinsicOperationV1::FloatIsFinite;
        site.callable = finite_stable;
        site.representation = PortableRuntimeRepresentationProofV1::Guaranteed {
            shape: PortableRuntimeIntrinsicFastShapeV1::Float,
            basis: Basis::CanonicalDomain,
        };
        // A synthetic Nil producer illustrates the limit of this metadata
        // validator. The live unconditional handler MUST still reject it.
        finite.prototypes[0].code = vec![I::Nil {}, I::RuntimeIntrinsic { site: 0, operands: 1 }, I::Return {}];
        assert!(validate_package_runtime_intrinsics(&finite, &[&finite_prefix], &snapshot, None).is_ok());
        let mut bad = finite.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].representation = PortableRuntimeRepresentationProofV1::Guaranteed {
            shape: PortableRuntimeIntrinsicFastShapeV1::Bool,
            basis: Basis::CanonicalDomain,
        };
        assert!(validate_package_runtime_intrinsics(&bad, &[&finite_prefix], &snapshot, None).is_err());
        let mut bad = finite.clone();
        bad.prototypes[0].code = vec![
            I::Nil {},
            I::TryRuntimeIntrinsic {
                site: 0,
                operands: 1,
                miss_offset: 0,
            },
            I::Return {},
        ];
        assert!(validate_package_runtime_intrinsics(&bad, &[&finite_prefix], &snapshot, None).is_err());

        // 1. Package site must not carry an image-local native_anchor.
        let mut bad_anchor = pkg_image.clone();
        bad_anchor.semantic_pools[0].runtime_intrinsics[0].native_anchor = Some(NativeAnchorId(0));
        assert!(
            validate_package_runtime_intrinsics(&bad_anchor, &prefixes, &snapshot, None).is_err(),
            "package site with non-None native_anchor must be rejected"
        );

        // 2. Non-canonical callable must be rejected.
        let mut bad_callable = pkg_image.clone();
        bad_callable.semantic_pools[0].runtime_intrinsics[0].callable.selector = "notCanonical(_)".into();
        assert!(
            validate_package_runtime_intrinsics(&bad_callable, &prefixes, &snapshot, None).is_err(),
            "package site with non-canonical callable must be rejected"
        );

        // A genuine Universe native anchor is not a grant of internal access.
        let (internal_callable, internal_binding) = registry
            .iter_callables()
            .find(|(_, binding)| binding.operation == RuntimeIntrinsicOperation::ListLength)
            .expect("canonical internal ListLength binding");
        let internal_stable = to_stable_callable(internal_callable);
        let StableCallableOwnerRef::Declaration(internal_owner) = &internal_stable.owner else {
            panic!("expected canonical List owner");
        };
        let mut internal_prefix = universe_prefix.clone();
        internal_prefix.native_anchors.push(PortableNativeAnchorV1 {
            binding_key: crate::native::primitive_binding_key(internal_binding.native_key.unwrap()),
            owner: StableClassRefV1 {
                declaration: internal_owner.clone(),
                side: internal_stable.side,
            },
            signature: MethodSignatureV1 {
                selector: internal_callable.selector.encode(),
                kind: MethodSignatureKindV1::Getter,
                positional_arity: 0,
                rest: None,
            },
            contract_identity: None,
        });
        let mut internal_package = pkg_image.clone();
        let site = &mut internal_package.semantic_pools[0].runtime_intrinsics[0];
        site.callable = internal_stable;
        site.operation = PortableRuntimeIntrinsicOperationV1::ListLength;
        site.representation = PortableRuntimeRepresentationProofV1::Guarded {
            shape: PortableRuntimeIntrinsicFastShapeV1::ListObject,
        };
        let err = validate_package_runtime_intrinsics(&internal_package, &[&internal_prefix], &snapshot, None)
            .expect_err("a package cannot obtain internal authority from a canonical anchor");
        assert!(format!("{err:?}").contains("non-public native access"), "{err:?}");

        // 3. Mismatched operand count on package prototype must be rejected.
        let mut bad_operands = pkg_image;
        bad_operands.prototypes[0].code[2] = I::TryRuntimeIntrinsic {
            site: 0,
            operands: 1,
            miss_offset: 1,
        };
        assert!(
            validate_package_runtime_intrinsics(&bad_operands, &prefixes, &snapshot, None).is_err(),
            "package prototype with wrong operand count must be rejected"
        );
    }

    #[test]
    fn certified_wrapper_formal_admission_rejects_all_hostile_mutations() {
        use telos_compiler_artifact::ValidationLimits;
        use telos_compiler_artifact::executable::compatibility::{ExecutableCompatibilityV1, PortableNativeAnchorV1};
        use telos_compiler_artifact::executable::constant::NativeAnchorId;
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::semantic::{
            PortableRuntimeIntrinsicAuthorityV1, PortableRuntimeIntrinsicCoverageV1, PortableRuntimeIntrinsicFastShapeV1, PortableRuntimeIntrinsicOperationV1,
            PortableRuntimeIntrinsicSiteV1, PortableRuntimeRepresentationProofV1, RuntimeIntrinsicWrapperCertificateId,
        };

        let limits = ValidationLimits::default();
        let path = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../artifacts/universe.telosc")));
        let universe_bytes = std::fs::read(path).expect("read canonical Universe artifact");
        let universe = crate::modules::canonical_artifact::load_universe_telosc_from_bytes(&universe_bytes, &limits).expect("load canonical Universe artifact");
        let validated_universe = universe.executable().expect("Universe executable");
        let auth = validated_universe.wrapper_authority();
        let (cert, shape) = auth
            .certificates()
            .find(|(_, shape)| *shape == telos_common::runtime_intrinsic::RuntimeIntrinsicFastShape::BytesObject)
            .expect("canonical Universe must have Bytes.size wrapper certificate");

        let registry = telos_semantic::runtime_intrinsic::RuntimeIntrinsicRegistry::canonical();
        let delegated_callable =
            crate::artifact::semantic_materialize::materialize_runtime_intrinsic_callable(&cert.delegated_callable).expect("delegated callable");
        let delegated_binding = registry.binding_for_callable(&delegated_callable).expect("delegated binding");
        let expected_binding_key = crate::native::primitive_binding_key(delegated_binding.native_key.unwrap());

        let mut pkg_image = empty_image();
        pkg_image.compatibility = ExecutableCompatibilityV1::current_v38(CompilationProfileV1::Debug, &[], &[]).unwrap();
        pkg_image.semantic_pools.push(empty_semantic_pool());
        pkg_image.semantic_pools[0].runtime_intrinsic_wrapper_certificates.push(cert.clone());
        pkg_image.semantic_pools[0].runtime_intrinsics.push(PortableRuntimeIntrinsicSiteV1 {
            operation: PortableRuntimeIntrinsicOperationV1::BytesSize,
            callable: cert.callable.clone(),
            representation: PortableRuntimeRepresentationProofV1::Guarded {
                shape: PortableRuntimeIntrinsicFastShapeV1::BytesObject,
            },
            authority: PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper {
                certificate: RuntimeIntrinsicWrapperCertificateId(0),
            },
            coverage: PortableRuntimeIntrinsicCoverageV1::FastShapeOnly,
            orientation: None,
            native_anchor: None,
        });
        let mut proto = probe_prototype(vec![
            I::Nil {},
            I::TryRuntimeIntrinsic {
                site: 0,
                operands: 1,
                miss_offset: 1,
            },
            I::Return {},
            I::Return {},
        ]);
        proto.max_slots = 2;
        pkg_image.prototypes.push(proto);

        let snapshot = universe.formal_image.snapshot();
        let prefixes = [validated_universe.image()];

        // Baseline valid CertifiedWrapper admits cleanly.
        assert!(
            validate_package_runtime_intrinsics(&pkg_image, &prefixes, snapshot, Some(auth)).is_ok(),
            "baseline valid CertifiedWrapper site must admit cleanly"
        );

        // 1. Missing authenticated Universe authority must reject.
        assert!(validate_package_runtime_intrinsics(&pkg_image, &prefixes, snapshot, None).is_err());

        // 2. Body digest changed -> reject.
        let mut bad = pkg_image.clone();
        bad.semantic_pools[0].runtime_intrinsic_wrapper_certificates[0].body_digest[0] ^= 0xff;
        assert!(validate_package_runtime_intrinsics(&bad, &prefixes, snapshot, Some(auth)).is_err());

        // 3. Semantic normalization version changed -> reject.
        let mut bad = pkg_image.clone();
        bad.semantic_pools[0].runtime_intrinsic_wrapper_certificates[0].semantic_normalization_version += 1;
        assert!(validate_package_runtime_intrinsics(&bad, &prefixes, snapshot, Some(auth)).is_err());

        // 4. Compiler normalization version changed -> reject.
        let mut bad = pkg_image.clone();
        bad.semantic_pools[0].runtime_intrinsic_wrapper_certificates[0].compiler_normalization_version += 1;
        assert!(validate_package_runtime_intrinsics(&bad, &prefixes, snapshot, Some(auth)).is_err());

        // 5. Delegated callable replaced -> reject.
        let mut bad = pkg_image.clone();
        bad.semantic_pools[0].runtime_intrinsic_wrapper_certificates[0].delegated_callable.selector = "evil".into();
        assert!(validate_package_runtime_intrinsics(&bad, &prefixes, snapshot, Some(auth)).is_err());

        // 6. Wrapper callable replaced -> reject.
        let mut bad = pkg_image.clone();
        bad.semantic_pools[0].runtime_intrinsic_wrapper_certificates[0].callable.selector = "otherSize".into();
        assert!(validate_package_runtime_intrinsics(&bad, &prefixes, snapshot, Some(auth)).is_err());

        // 7. Site callable differs from certificate callable -> reject.
        let mut bad = pkg_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].callable.selector = "otherSize".into();
        assert!(validate_package_runtime_intrinsics(&bad, &prefixes, snapshot, Some(auth)).is_err());

        // 8. Operation changed -> reject.
        let mut bad = pkg_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].operation = PortableRuntimeIntrinsicOperationV1::ListLength;
        assert!(validate_package_runtime_intrinsics(&bad, &prefixes, snapshot, Some(auth)).is_err());

        // 9. Fast shape changed -> reject.
        let mut bad = pkg_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].representation = PortableRuntimeRepresentationProofV1::Guarded {
            shape: PortableRuntimeIntrinsicFastShapeV1::ListObject,
        };
        assert!(validate_package_runtime_intrinsics(&bad, &prefixes, snapshot, Some(auth)).is_err());

        // 10. Unsupported coverage -> reject.
        let mut bad = pkg_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].coverage = PortableRuntimeIntrinsicCoverageV1::CompleteSemanticDomain;
        assert!(validate_package_runtime_intrinsics(&bad, &prefixes, snapshot, Some(auth)).is_err());

        // 11. Out-of-bounds certificate index -> reject.
        let mut bad = pkg_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].authority = PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper {
            certificate: RuntimeIntrinsicWrapperCertificateId(1),
        };
        assert!(validate_package_runtime_intrinsics(&bad, &prefixes, snapshot, Some(auth)).is_err());

        // 12. Package-supplied native_anchor on CertifiedWrapper -> reject.
        let mut bad = pkg_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].native_anchor = Some(NativeAnchorId(0));
        assert!(validate_package_runtime_intrinsics(&bad, &prefixes, snapshot, Some(auth)).is_err());

        // 13. Guaranteed representation / unconditional RuntimeIntrinsic -> reject.
        let mut bad = pkg_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].representation = PortableRuntimeRepresentationProofV1::Guaranteed {
            shape: PortableRuntimeIntrinsicFastShapeV1::BytesObject,
            basis: telos_compiler_artifact::executable::semantic::PortableRuntimeRepresentationGuaranteeBasisV1::CanonicalDomain,
        };
        bad.prototypes[0].code[1] = I::RuntimeIntrinsic { site: 0, operands: 1 };
        assert!(validate_package_runtime_intrinsics(&bad, &prefixes, snapshot, Some(auth)).is_err());

        // 14. Operand count modified -> reject.
        let mut bad = pkg_image.clone();
        bad.prototypes[0].code[1] = I::TryRuntimeIntrinsic {
            site: 0,
            operands: 2,
            miss_offset: 1,
        };
        assert!(validate_package_runtime_intrinsics(&bad, &prefixes, snapshot, Some(auth)).is_err());

        // 15. Reusing certificate to authorize direct ExactCallable on internal Bytes.rawSize -> reject.
        let mut bad = pkg_image.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].callable = cert.delegated_callable.clone();
        bad.semantic_pools[0].runtime_intrinsics[0].authority = PortableRuntimeIntrinsicAuthorityV1::ExactCallable;
        assert!(validate_package_runtime_intrinsics(&bad, &prefixes, snapshot, Some(auth)).is_err());

        // 16. Missing or stale Universe native anchor for delegated callable -> reject.
        let mut stale_universe = validated_universe.image().clone();
        stale_universe
            .native_anchors
            .retain(|anchor: &PortableNativeAnchorV1| anchor.binding_key != expected_binding_key);
        assert!(validate_package_runtime_intrinsics(&pkg_image, &[&stale_universe], snapshot, Some(auth)).is_err());

        // 17. Wrapper or delegate removed from Universe authority (e.g. intercepted) -> reject.
        let mut revoked_universe = validated_universe.clone();
        revoked_universe.wrapper_evidence.remove(&cert.callable);
        assert!(
            validate_package_runtime_intrinsics(&pkg_image, &prefixes, snapshot, Some(revoked_universe.wrapper_authority())).is_err(),
            "revoked wrapper must lose CertifiedWrapper admission"
        );
    }

    #[test]
    fn recursive_projected_antecedent_portable_validation_accepts_exact_match_and_rejects_forged_descendants() {
        use crate::modules::semantic_lowering::ProjectedAntecedentSlot;
        use telos_common::selector::Selector;
        use telos_compiler_artifact::executable::semantic::PortableConformanceSlotEntryV1;
        use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide, ModuleId};
        use telos_semantic::impls::RequirementSelectionTemplate;

        let owner_b = DeclarationId::new(ModuleId::universe_root(), "ChainB".into());
        let owner_c = DeclarationId::new(ModuleId::universe_root(), "ChainC".into());
        let sel_b = Selector::getter("stepB").expect("selector");
        let sel_c = Selector::getter("stepC").expect("selector");
        let callable_b = CallableId::method(owner_b, sel_b.clone(), DispatchSide::Instance);
        let callable_c = CallableId::method(owner_c.clone(), sel_c.clone(), DispatchSide::Instance);
        let forged_callable = CallableId::method(owner_c, Selector::getter("forged").expect("selector"), DispatchSide::Instance);

        let expected = ProjectedAntecedentSlot::Selection {
            slot: 0,
            selection: RequirementSelectionTemplate::ConformanceCallable { callable: callable_b.clone() },
            selector: sel_b.clone(),
            nested: Box::new([ProjectedAntecedentSlot::Selection {
                slot: 0,
                selection: RequirementSelectionTemplate::ConformanceCallable { callable: callable_c.clone() },
                selector: sel_c.clone(),
                nested: Box::new([]),
            }]),
        };
        let snapshot = telos_semantic::SemanticSnapshot::new(
            telos_semantic::identity::WorkspaceId::from_raw(1),
            telos_semantic::identity::SemanticRevision::default(),
            0,
            std::sync::Arc::new(telos_semantic::types::store::TypeStore::new()),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let valid_portable = PortableConformanceSlotV1::Selection {
            callable: to_stable_callable(&callable_b),
            selector: crate::artifact::semantic::exact_selector_pattern(&sel_b),
            nested: vec![PortableConformanceSlotEntryV1 {
                slot: 0,
                recipe: PortableConformanceSlotV1::Selection {
                    callable: to_stable_callable(&callable_c),
                    selector: crate::artifact::semantic::exact_selector_pattern(&sel_c),
                    nested: Vec::new(),
                },
            }],
        };
        assert!(projected_antecedent_slot_matches_portable(
            &expected,
            &valid_portable,
            None,
            &callable_b,
            &snapshot
        ));

        // Forged descendant callable must be rejected.
        let forged_portable = PortableConformanceSlotV1::Selection {
            callable: to_stable_callable(&callable_b),
            selector: crate::artifact::semantic::exact_selector_pattern(&sel_b),
            nested: vec![PortableConformanceSlotEntryV1 {
                slot: 0,
                recipe: PortableConformanceSlotV1::Selection {
                    callable: to_stable_callable(&forged_callable),
                    selector: crate::artifact::semantic::exact_selector_pattern(&sel_c),
                    nested: Vec::new(),
                },
            }],
        };
        assert!(!projected_antecedent_slot_matches_portable(
            &expected,
            &forged_portable,
            None,
            &callable_b,
            &snapshot
        ));

        // Missing descendant must be rejected.
        let missing_portable = PortableConformanceSlotV1::Selection {
            callable: to_stable_callable(&callable_b),
            selector: crate::artifact::semantic::exact_selector_pattern(&sel_b),
            nested: Vec::new(),
        };
        assert!(!projected_antecedent_slot_matches_portable(
            &expected,
            &missing_portable,
            None,
            &callable_b,
            &snapshot
        ));

        // Wrong descendant slot must be rejected.
        let wrong_slot_portable = PortableConformanceSlotV1::Selection {
            callable: to_stable_callable(&callable_b),
            selector: crate::artifact::semantic::exact_selector_pattern(&sel_b),
            nested: vec![PortableConformanceSlotEntryV1 {
                slot: 1,
                recipe: PortableConformanceSlotV1::Selection {
                    callable: to_stable_callable(&callable_c),
                    selector: crate::artifact::semantic::exact_selector_pattern(&sel_c),
                    nested: Vec::new(),
                },
            }],
        };
        assert!(!projected_antecedent_slot_matches_portable(
            &expected,
            &wrong_slot_portable,
            None,
            &callable_b,
            &snapshot
        ));
    }

    #[test]
    fn v53_trait_call_selector_tampering_is_rejected() {
        use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
        use telos_compiler_artifact::executable::prototype::SemanticPoolId;
        use telos_compiler_artifact::executable::semantic::{
            PortableTraitCallSelectorV1, PortableTraitCallTargetV1, PortableTraitRequirementInvocationV1, PortableTraitRequirementV1,
        };
        use telos_type_meta::identity::StableDispatchSide;

        let (mut base, _context) = field_method_fixture(&["Sink"], false, 0, 1);
        let owner = base.classes[0].class.declaration.clone();
        base.prototypes[0].semantics = SemanticPoolId(0);
        base.prototypes[0].code = vec![I::Nil {}, I::Nil {}, I::Nil {}, I::InvokeTraitRequirement { slot: 0, arity: 2 }, I::Return {}];
        let mut pool = empty_semantic_pool();
        pool.trait_requirement_invocations.push(PortableTraitRequirementInvocationV1 {
            requirement: PortableTraitRequirementV1 {
                owner,
                selector: "put()".into(),
                side: StableDispatchSide::Instance,
            },
            requirement_slot: 0,
            call_environment: None,
        });
        pool.trait_call_selectors.push(PortableTraitCallSelectorV1 {
            target: PortableTraitCallTargetV1::TraitRequirementInvocation { index: 0 },
            call_selector: "put(_,_)".into(),
        });
        base.semantic_pools = vec![pool];

        assert!(validate_trait_call_selectors(&base, None).is_ok());

        // 1. Instruction arity mismatch against effective call_selector.
        let mut bad_arity = base.clone();
        bad_arity.prototypes[0].code[3] = I::InvokeTraitRequirement { slot: 0, arity: 1 };
        assert!(validate_trait_call_selectors(&bad_arity, None).is_err(), "mismatched arity must fail");

        // 2. Redundant call_selector equal to requirement selector.
        let mut redundant = base.clone();
        redundant.prototypes[0].code[3] = I::InvokeTraitRequirement { slot: 0, arity: 0 };
        redundant.semantic_pools[0].trait_call_selectors[0].call_selector = "put()".into();
        assert!(validate_trait_call_selectors(&redundant, None).is_err(), "redundant call_selector must fail");

        // 3. Different selector base.
        let mut wrong_base = base.clone();
        wrong_base.semantic_pools[0].trait_call_selectors[0].call_selector = "other(_,_)".into();
        assert!(validate_trait_call_selectors(&wrong_base, None).is_err(), "mismatched base must fail");

        // 4. MakeAssumedFamily targeting a requirement carrying a call_selector.
        let mut family_with_call_selector = base.clone();
        family_with_call_selector.prototypes[0].code[3] = I::MakeAssumedFamily { operand0: 0 };
        assert!(
            validate_trait_call_selectors(&family_with_call_selector, None).is_err(),
            "MakeAssumedFamily must reject call_selector"
        );
    }
}
