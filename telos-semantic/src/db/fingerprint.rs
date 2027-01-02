//! Deterministic semantic input and product fingerprint hashing (Spec 04.5 / Wave 5).
//!
//! Input fingerprints answer "must this query refresh its stored product?" and
//! therefore include source/provenance data that is observable on the product
//! itself. Product fingerprints answer "did semantic meaning change for
//! dependents?" and deliberately omit incidental source movement for contract
//! products such as interfaces, declaration surfaces, and callable signatures.

use crate::checker::analysis::{AnalysisStatus, BodyExitFacts, CallableAnalysis, CallableAnalysisStatus, FlowStateSummary, NormalReturnFact};
use crate::checker::causal::CausalInvalidity;
use crate::checker::flow::graph::{FlowEdgeKind, FlowGraph, FlowNodeKind};
use crate::checker::incident::{BindingContractSummary, InternalSemanticIncident, InternalSemanticIncidentDetails, InternalSemanticIncidentKind};
use crate::conformance_identity::{PortableIdentity, keyed, sequence, unordered};
use crate::db::key::{InputFingerprint, ProductFingerprint};
use crate::declaration_type::{DeclaredTypeFact, DeclaredTypeState};
use crate::declarations::{DeclarationTypeInfo, GenericSupertypeTemplate, TypeDeclarationShell};
use crate::diagnostic::{DiagnosticFix, SemanticDiagnostic, SemanticSourceSpan};
use crate::identity::{CallableId, DeclarationId, DispatchSide, ModuleId};
use crate::signature::{CallableDeclarationContract, CallableParameterSemantic, CallableSemanticSignature, FieldSemanticSignature, ReturnContractValidation};
use crate::source::ParsedModuleUnit;
use crate::surface::DeclarationSurface;
use crate::type_alias::TypeAliasInfo;
use crate::types::denotation::SemanticDenotation;
use crate::types::evidence::TypeKnowledge;
use crate::types::id::{KindId, StaticDomainId, TypeId};
use crate::types::outcome::{BlockReason, BudgetReport};
use crate::types::parameter::{GenericBinderHeader, GenericSignature};
use crate::types::store::TypeStore;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use telos_ast::ast::{ClassMember, IndexAccessor, ParameterDef, RestMode, Statement};
use telos_common::range::SourceRange;
use telos_modules::graph::{ReferenceKind, RuntimeDependencyReason, SemanticEdgeKind};
use telos_modules::interface::{LinkedModuleInterface, UnlinkedModuleInterface};
use telos_modules::linker::{LinkedProgram, LinkedReadSpec};
use telos_modules::manifest::{DependencySpec, ValidatedProjectManifest};
use telos_modules::project::{ProjectUniverse, ResolvedProject};
use telos_modules::source::ModuleKind;
use telos_type_meta::stable_hash::StableHasher;

pub(crate) fn finish_input(hasher: StableHasher) -> InputFingerprint {
    InputFingerprint::from_fingerprint(crate::db::key::QueryFingerprint::new(hasher.finish128()))
}

pub(crate) fn finish_product(hasher: StableHasher) -> ProductFingerprint {
    ProductFingerprint::from_fingerprint(crate::db::key::QueryFingerprint::new(hasher.finish128()))
}

/// Portable declaration identity precomputed by the immutable Universe
/// baseline and carried into a session that still owns the same baseline
/// signature table and frozen TypeStore prefix.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct BaselineCallableContractFingerprintProof {
    callable: CallableId,
    input: InputFingerprint,
    product: ProductFingerprint,
    signature_input: InputFingerprint,
}

impl BaselineCallableContractFingerprintProof {
    pub(crate) fn callable(&self) -> &CallableId {
        &self.callable
    }

    pub(crate) fn input(&self) -> InputFingerprint {
        self.input
    }

    pub(crate) fn product(&self) -> ProductFingerprint {
        self.product
    }

    pub(crate) fn signature_input(&self) -> InputFingerprint {
        self.signature_input
    }
}

/// Derives effective-signature query input from its callable identity and the
/// exact current declaration-contract input and product fingerprints.
pub(crate) fn callable_signature_input_fingerprint_from_contract(
    callable: &CallableId,
    contract_input_fingerprint: InputFingerprint,
    contract_fingerprint: ProductFingerprint,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    "CallableSignatureFromContract/v2".hash(&mut hasher);
    callable.hash(&mut hasher);
    // The semantic product fingerprint deliberately excludes source ranges,
    // while the declaration-contract input carries current source provenance.
    contract_input_fingerprint.hash(&mut hasher);
    contract_fingerprint.hash(&mut hasher);
    InputFingerprint::from_fingerprint(crate::db::key::QueryFingerprint::new(hasher.finish128()))
}

fn hash_option_u64_sequence(is_some: bool, len: usize, values: impl IntoIterator<Item = u64>, hasher: &mut impl Hasher) {
    if !is_some {
        std::mem::discriminant(&None::<Vec<u64>>).hash(hasher);
        return;
    }
    std::mem::discriminant(&Some(Vec::<u64>::new())).hash(hasher);
    len.hash(hasher);
    for value in values {
        hasher.write(&value.to_ne_bytes());
    }
}

pub(crate) fn hash_range(range: SourceRange, hasher: &mut impl Hasher) {
    range.start.hash(hasher);
    range.end.hash(hasher);
}

/// Callable-local range keys remain distinct, but their absolute file
/// position is not semantic authority. Checked static bodies deliberately
/// retain absolute ranges for evaluator continuation lookup.
#[derive(Clone, Copy)]
enum BodyCoordinateFingerprint {
    Absolute,
    CallableRelative(SourceRange),
}

impl BodyCoordinateFingerprint {
    fn hash(self, range: SourceRange, hasher: &mut impl Hasher) {
        match self {
            Self::Absolute => hash_range(range, hasher),
            Self::CallableRelative(anchor) => {
                if range.start >= anchor.start && range.end <= anchor.end && range.start <= range.end {
                    0u8.hash(hasher);
                    hash_range(
                        SourceRange {
                            start: range.start - anchor.start,
                            end: range.end - anchor.start,
                        },
                        hasher,
                    );
                } else {
                    // Out-of-owner or synthetic sites must not alias a valid
                    // relative coordinate; retain their exact representation.
                    1u8.hash(hasher);
                    hash_range(range, hasher);
                }
            }
        }
    }

    fn redundant_range(self, range: SourceRange, hasher: &mut impl Hasher) {
        if matches!(self, Self::Absolute) {
            hash_range(range, hasher);
        }
    }
}

/// Hashes the parser-owned structural syntax encoding without source positions.
fn hash_ast_structure<T: telos_ast::StructuralHash + ?Sized>(value: &T, hasher: &mut impl Hasher) {
    value.hash_structure(hasher);
}

fn hash_module_kind(kind: ModuleKind, hasher: &mut impl Hasher) {
    match kind {
        ModuleKind::Module => 0u8.hash(hasher),
        ModuleKind::Package => 1u8.hash(hasher),
    }
}

fn hash_rest_mode(rest: RestMode, hasher: &mut impl Hasher) {
    match rest {
        RestMode::None => 0u8.hash(hasher),
        RestMode::Positional => 1u8.hash(hasher),
        RestMode::Labeled => 2u8.hash(hasher),
        RestMode::Complete => 3u8.hash(hasher),
    }
}

fn hash_source_region(source: &str, range: SourceRange, hasher: &mut impl Hasher) {
    hash_range(range, hasher);
    match source.get(range.start..range.end) {
        Some(region) => {
            0u8.hash(hasher);
            region.as_bytes().hash(hasher);
        }
        None => {
            1u8.hash(hasher);
            0xBAD0u32.hash(hasher);
        }
    }
}

fn hash_optional_source_region(source: &str, range: Option<SourceRange>, hasher: &mut impl Hasher) {
    match range {
        Some(range) => {
            1u8.hash(hasher);
            hash_source_region(source, range, hasher);
        }
        None => 0u8.hash(hasher),
    }
}

fn hash_dispatch_side(side: crate::identity::DispatchSide, hasher: &mut impl Hasher) {
    match side {
        crate::identity::DispatchSide::Instance => 0u8.hash(hasher),
        crate::identity::DispatchSide::Class => 1u8.hash(hasher),
    }
}

fn hash_parameter_source(source: &str, parameter: &ParameterDef, hasher: &mut impl Hasher) {
    parameter.name.hash(hasher);
    parameter.label.hash(hasher);
    hash_rest_mode(parameter.rest_mode, hasher);
    hash_optional_source_region(source, parameter.annotation.as_ref().map(|annotation| annotation.range()), hasher);
}

fn hash_generic_contract_source(
    source: &str,
    parameters: &[telos_ast::ast::GenericParameterSyntax],
    where_clause: Option<&telos_ast::ast::WhereClauseSyntax>,
    hasher: &mut impl Hasher,
) {
    parameters.len().hash(hasher);
    for parameter in parameters {
        hash_source_region(source, parameter.range, hasher);
    }
    match where_clause {
        Some(where_clause) => {
            1u8.hash(hasher);
            hash_source_region(source, where_clause.range, hasher);
        }
        None => 0u8.hash(hasher),
    }
}

/// Computes the cheap, source-contract input identity for a declaration surface.
///
/// This deliberately excludes member bodies, defaults, whole declaration ranges,
/// and unrelated attributes so it can run before semantic resolution.
pub fn declaration_surface_source_input_fingerprint(
    unit: &telos_modules::source::ParsedModuleUnit,
    declaration: &DeclarationId,
    class_def: &telos_ast::ast::ClassDef,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    declaration.hash(&mut hasher);
    class_def.derivations.len().hash(&mut hasher);
    for derivation in &class_def.derivations {
        derivation.target.root.hash(&mut hasher);
        hash_source_region(&unit.text, derivation.range, &mut hasher);
    }
    class_def.members.len().hash(&mut hasher);

    for member in &class_def.members {
        let side = crate::checker::declaration::member_side(member);
        match member {
            ClassMember::Field(field) => {
                0u8.hash(&mut hasher);
                hash_dispatch_side(side, &mut hasher);
                field.name.hash(&mut hasher);
                hash_optional_source_region(&unit.text, field.annotation.as_ref().map(|annotation| annotation.range), &mut hasher);
            }
            ClassMember::Method(method) => {
                1u8.hash(&mut hasher);
                hash_dispatch_side(side, &mut hasher);
                method.name.hash(&mut hasher);
                method.params.len().hash(&mut hasher);
                for parameter in &method.params {
                    hash_parameter_source(&unit.text, parameter, &mut hasher);
                }
                hash_optional_source_region(&unit.text, method.return_annotation.as_ref().map(|annotation| annotation.range), &mut hasher);
                hash_generic_contract_source(&unit.text, &method.generic_parameters, method.where_clause.as_ref(), &mut hasher);
            }
            ClassMember::Initializer(initializer) => {
                5u8.hash(&mut hasher);
                hash_dispatch_side(DispatchSide::Class, &mut hasher);
                match &initializer.factory {
                    telos_ast::ast::InitializerFactorySyntax::Primary { .. } => 0u8.hash(&mut hasher),
                    telos_ast::ast::InitializerFactorySyntax::Named { name, .. } => {
                        1u8.hash(&mut hasher);
                        name.hash(&mut hasher);
                    }
                }
                initializer.params.len().hash(&mut hasher);
                for parameter in &initializer.params {
                    hash_parameter_source(&unit.text, parameter, &mut hasher);
                }
                hash_generic_contract_source(&unit.text, &initializer.generic_parameters, initializer.where_clause.as_ref(), &mut hasher);
            }
            ClassMember::StoredProperty(property) => {
                6u8.hash(&mut hasher);
                hash_dispatch_side(side, &mut hasher);
                property.name.hash(&mut hasher);
                property.writable.hash(&mut hasher);
                hash_optional_source_region(&unit.text, property.annotation.as_ref().map(|annotation| annotation.range), &mut hasher);
                match &property.backing {
                    telos_ast::ast::PropertyBackingSyntax::Implicit => 0u8.hash(&mut hasher),
                    telos_ast::ast::PropertyBackingSyntax::Existing { field, require_mutable, .. } => {
                        1u8.hash(&mut hasher);
                        field.hash(&mut hasher);
                        require_mutable.hash(&mut hasher);
                    }
                    telos_ast::ast::PropertyBackingSyntax::Fused { field, mutable, .. } => {
                        2u8.hash(&mut hasher);
                        field.hash(&mut hasher);
                        mutable.hash(&mut hasher);
                    }
                }
            }
            ClassMember::Getter(getter) => {
                2u8.hash(&mut hasher);
                hash_dispatch_side(side, &mut hasher);
                getter.name.hash(&mut hasher);
                hash_optional_source_region(&unit.text, getter.return_annotation.as_ref().map(|annotation| annotation.range), &mut hasher);
                hash_generic_contract_source(&unit.text, &getter.generic_parameters, getter.where_clause.as_ref(), &mut hasher);
            }
            ClassMember::Setter(setter) => {
                3u8.hash(&mut hasher);
                hash_dispatch_side(side, &mut hasher);
                setter.name.hash(&mut hasher);
                hash_parameter_source(&unit.text, &setter.param, &mut hasher);
                hash_generic_contract_source(&unit.text, &setter.generic_parameters, setter.where_clause.as_ref(), &mut hasher);
            }
            ClassMember::Index(index) => {
                4u8.hash(&mut hasher);
                hash_dispatch_side(side, &mut hasher);
                hash_generic_contract_source(&unit.text, &index.generic_parameters, index.where_clause.as_ref(), &mut hasher);
                match &index.accessor {
                    IndexAccessor::Get => 0u8.hash(&mut hasher),
                    IndexAccessor::Set { value } => {
                        1u8.hash(&mut hasher);
                        hash_parameter_source(&unit.text, value, &mut hasher);
                    }
                }
                index.params.len().hash(&mut hasher);
                for parameter in &index.params {
                    hash_parameter_source(&unit.text, parameter, &mut hasher);
                }
                if matches!(index.accessor, IndexAccessor::Get) {
                    hash_optional_source_region(&unit.text, index.return_annotation.as_ref().map(|annotation| annotation.range), &mut hasher);
                }
            }
            ClassMember::Delegation(delegation) => {
                6u8.hash(&mut hasher);
                delegation.name.hash(&mut hasher);
                delegation.target_field.hash(&mut hasher);
                delegation.kind.hash(&mut hasher);
            }
            ClassMember::TypeMember(type_member) => {
                7u8.hash(&mut hasher);
                match &type_member.selector {
                    telos_ast::ast::TypeMemberSelectorSyntax::Named { name, .. } => {
                        0u8.hash(&mut hasher);
                        name.hash(&mut hasher);
                    }
                    telos_ast::ast::TypeMemberSelectorSyntax::Subscript { .. } => {
                        1u8.hash(&mut hasher);
                    }
                }
                type_member.implementation.hash(&mut hasher);
                type_member.parameters.len().hash(&mut hasher);
                for param in &type_member.parameters {
                    param.name.hash(&mut hasher);
                }
                hash_optional_source_region(&unit.text, Some(type_member.range), &mut hasher);
            }
        }
    }
    finish_input(hasher)
}

/// Computes source identity for an enum declaration-surface readiness product.
pub fn declaration_surface_enum_input_fingerprint(
    unit: &telos_modules::source::ParsedModuleUnit,
    declaration: &DeclarationId,
    enum_def: &telos_ast::ast::EnumDef,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    declaration.hash(&mut hasher);
    hash_optional_source_region(&unit.text, Some(enum_def.range), &mut hasher);
    InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
}

fn hash_unlinked_interface(interface: &UnlinkedModuleInterface, include_ranges: bool, hasher: &mut impl Hasher) {
    telos_modules::fingerprint::hash_unlinked_interface(interface, include_ranges, hasher);
}

fn hash_linked_interface(interface: &LinkedModuleInterface, include_ranges: bool, hasher: &mut impl Hasher) {
    telos_modules::fingerprint::hash_linked_interface(interface, include_ranges, hasher);
}

/// How arena ids are written into a fingerprint.
///
/// `PortableIdentity` writes the meaning of an id and is the only
/// implementation durable products may use. Test-only raw slot hashing remains
/// available to discriminate the portability regression itself.
pub trait IdentityDigest {
    /// Writes a canonical type.
    fn hash_ty(&self, ty: TypeId, hasher: &mut impl Hasher);
    /// Writes a kind.
    fn hash_kind(&self, kind: KindId, hasher: &mut impl Hasher);
    /// Writes a static domain.
    fn hash_static_domain(&self, domain: StaticDomainId, hasher: &mut impl Hasher);
    /// Writes a generic signature.
    fn hash_generic_signature(&self, signature: &GenericSignature, hasher: &mut impl Hasher);
    /// Writes a generic binder header.
    fn hash_generic_binder_header(&self, header: &GenericBinderHeader, hasher: &mut impl Hasher);
}

/// [`IdentityDigest`] that writes arena slots. Allocation-order sensitive.
///
/// Exists only so portability tests can show that raw-slot hashing diverges
/// under permuted allocation. Never use it for a durable fingerprint.
#[doc(hidden)]
pub struct RawSlots;

impl IdentityDigest for RawSlots {
    fn hash_ty(&self, ty: TypeId, hasher: &mut impl Hasher) {
        ty.hash(hasher);
    }

    fn hash_kind(&self, kind: KindId, hasher: &mut impl Hasher) {
        kind.hash(hasher);
    }

    fn hash_static_domain(&self, domain: StaticDomainId, hasher: &mut impl Hasher) {
        domain.hash(hasher);
    }

    fn hash_generic_signature(&self, signature: &GenericSignature, hasher: &mut impl Hasher) {
        hash_generic_signature(signature, hasher);
    }

    fn hash_generic_binder_header(&self, header: &GenericBinderHeader, hasher: &mut impl Hasher) {
        header.owner.hash(hasher);
        header.parameter_kinds.hash(hasher);
        header.parameter_variances.hash(hasher);
        header.parameter_modes.hash(hasher);
    }
}

impl IdentityDigest for PortableIdentity<'_> {
    fn hash_ty(&self, ty: TypeId, hasher: &mut impl Hasher) {
        self.ty(ty).hash(hasher);
    }

    fn hash_kind(&self, kind: KindId, hasher: &mut impl Hasher) {
        self.kind(kind).hash(hasher);
    }

    fn hash_static_domain(&self, domain: StaticDomainId, hasher: &mut impl Hasher) {
        self.static_domain(domain).hash(hasher);
    }

    fn hash_generic_signature(&self, signature: &GenericSignature, hasher: &mut impl Hasher) {
        hash_generic_signature_portable(signature, self, hasher);
    }

    fn hash_generic_binder_header(&self, header: &GenericBinderHeader, hasher: &mut impl Hasher) {
        header.owner.hash(hasher);
        for kind in header.parameter_kinds.iter() {
            self.kind(*kind).hash(hasher);
        }
        header.parameter_variances.hash(hasher);
        header.parameter_modes.hash(hasher);
    }
}

/// Hashes the knowledge variant, canonical type digest, strength and origin
/// or the exact unavailable/dynamic reason. Provenance is opt-in by policy.
///
/// Architecture: `docs/spec/arch/semantic/foundations/type-knowledge-and-evidence.md`.
pub(crate) fn hash_type_knowledge(knowledge: &TypeKnowledge, include_provenance: bool, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
    match knowledge {
        TypeKnowledge::Known(evidence) => {
            0u8.hash(hasher);
            digest.hash_ty(evidence.ty(), hasher);
            evidence.status().hash(hasher);
            evidence.origin().hash(hasher);
            if include_provenance {
                evidence.provenance().ranges.len().hash(hasher);
                for range in &evidence.provenance().ranges {
                    hash_range(*range, hasher);
                }
                evidence.provenance().descriptions.hash(hasher);
            }
        }
        TypeKnowledge::Unknown(reason) => {
            1u8.hash(hasher);
            reason.hash(hasher);
        }
        TypeKnowledge::Dynamic(reason) => {
            2u8.hash(hasher);
            reason.hash(hasher);
        }
    }
}

pub(crate) fn hash_generic_signature(signature: &GenericSignature, hasher: &mut impl Hasher) {
    signature.owner.hash(hasher);
    if signature.parameter_kind_shapes.len() == signature.parameters.len()
        && signature.parameter_variances.len() == signature.parameters.len()
        && signature.parameter_modes.len() == signature.parameters.len()
    {
        signature.parameter_kind_shapes.hash(hasher);
        signature.parameter_variances.hash(hasher);
        signature.parameter_modes.hash(hasher);
    } else {
        "legacy-generic-parameter-metadata-absent".hash(hasher);
    }
    hash_sorted_slice_without_allocation(&signature.constraints, hasher);
}

fn hash_sorted_slice_without_allocation<T: Ord + Hash>(values: &[T], hasher: &mut impl Hasher) {
    if values.windows(2).all(|pair| pair[0] <= pair[1]) {
        for value in values {
            value.hash(hasher);
        }
        return;
    }

    // Preserve the sorted-vector hash without allocating a temporary sorted
    // buffer. Constraint lists are short; selecting the next distinct value
    // is bounded and duplicate values are emitted with their original count.
    let mut previous: Option<&T> = None;
    let mut emitted_previous = 0;
    for _ in 0..values.len() {
        let next = match previous {
            Some(value) => {
                let copies = values.iter().filter(|candidate| *candidate == value).count();
                if emitted_previous < copies {
                    emitted_previous += 1;
                    Some(value)
                } else {
                    let next = values.iter().filter(|candidate| *candidate > value).min();
                    previous = next;
                    emitted_previous = usize::from(next.is_some());
                    next
                }
            }
            None => {
                let first = values.iter().min();
                previous = first;
                emitted_previous = usize::from(first.is_some());
                first
            }
        };
        if let Some(value) = next {
            value.hash(hasher);
        }
    }
}

/// Computes the portable identity of an inherent body context: source target
/// head, generic signature, and covering substitutions.
pub fn inherent_body_context_fingerprint(context: &crate::impls::InherentBodyContext, store: &TypeStore) -> u64 {
    let identity = PortableIdentity::new(store);
    let mut hasher = StableHasher::new();
    identity.hash_ty(context.source_target_head, &mut hasher);
    match &context.generic_signature {
        Some(signature) => {
            1u8.hash(&mut hasher);
            identity.hash_generic_signature(signature, &mut hasher);
        }
        None => 0u8.hash(&mut hasher),
    }
    match &context.covering {
        Some(covering) => {
            1u8.hash(&mut hasher);
            covering.impl_to_decl.len().hash(&mut hasher);
            for (implementation, declaration) in covering.impl_to_decl.iter() {
                identity.type_parameter(*implementation).hash(&mut hasher);
                identity.type_parameter(*declaration).hash(&mut hasher);
            }
            covering.decl_to_impl.len().hash(&mut hasher);
            for (declaration, implementation) in covering.decl_to_impl.iter() {
                identity.type_parameter(*declaration).hash(&mut hasher);
                identity.type_parameter(*implementation).hash(&mut hasher);
            }
        }
        None => 0u8.hash(&mut hasher),
    }
    hasher.finish()
}

/// Fingerprints body-generation authority without relying on source syntax.
pub(crate) fn callable_definition_body_provenance_fingerprint(provenance: &crate::impls::CallableDefinitionBodyProvenance) -> u64 {
    let mut hasher = StableHasher::new();
    match provenance {
        crate::impls::CallableDefinitionBodyProvenance::SourceBody => 0u8.hash(&mut hasher),
        crate::impls::CallableDefinitionBodyProvenance::GeneratedDelegation { target_field } => {
            1u8.hash(&mut hasher);
            target_field.hash(&mut hasher);
        }
        crate::impls::CallableDefinitionBodyProvenance::GeneratedDataComponentProjection { component } => {
            2u8.hash(&mut hasher);
            component.hash(&mut hasher);
        }
    }
    hasher.finish()
}

fn hash_generic_binder_header(header: &GenericBinderHeader, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
    digest.hash_generic_binder_header(header, hasher);
}

fn hash_generic_supertype_template(template: &GenericSupertypeTemplate, hasher: &mut impl Hasher) {
    template.declaration.hash(hasher);
    match &template.structural_form {
        Some(structural_form) => structural_form.hash(hasher),
        None => "legacy-supertype-structural-metadata-absent".hash(hasher),
    }
}

fn hash_declaration_type_info(info: &DeclarationTypeInfo, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
    info.declaration.hash(hasher);
    digest.hash_kind(info.kind, hasher);
    match info.class_object_type {
        Some(class_object_type) => {
            1u8.hash(hasher);
            digest.hash_ty(class_object_type, hasher);
        }
        None => 0u8.hash(hasher),
    }
    info.binding.hash(hasher);
    match &info.generic_binder_header {
        Some(header) => {
            1u8.hash(hasher);
            hash_generic_binder_header(header, digest, hasher);
        }
        None => 0u8.hash(hasher),
    }
    match &info.generic_signature {
        Some(signature) => {
            1u8.hash(hasher);
            digest.hash_generic_signature(signature, hasher);
        }
        None => 0u8.hash(hasher),
    }
    match &info.supertype_template {
        Some(template) => {
            1u8.hash(hasher);
            hash_generic_supertype_template(template, hasher);
        }
        None => 0u8.hash(hasher),
    }
}

fn hash_type_alias_info(info: &TypeAliasInfo, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
    info.declaration.hash(hasher);
    digest.hash_kind(info.kind, hasher);
    info.kind_shape.hash(hasher);
    match &info.generic_signature {
        Some(signature) => {
            1u8.hash(hasher);
            digest.hash_generic_signature(signature, hasher);
        }
        None => 0u8.hash(hasher),
    }
    // `structural_form` is display text; a lambda prints without its body, so the
    // canonical form itself must participate or body edits would go unnoticed.
    digest.hash_ty(info.form, hasher);
    info.structural_form.hash(hasher);
    info.dependencies.len().hash(hasher);
    hash_sorted_slice_without_allocation(&info.dependencies, hasher);
}

fn hash_type_declaration_shell(shell: &TypeDeclarationShell, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
    match shell {
        TypeDeclarationShell::Nominal(info) => {
            0u8.hash(hasher);
            hash_declaration_type_info(info, digest, hasher);
        }
        TypeDeclarationShell::Alias(info) => {
            1u8.hash(hasher);
            hash_type_alias_info(info, digest, hasher);
        }
    }
}

pub trait DeclarationShellFingerprintInput {
    fn hash_declaration_shell(&self, digest: &impl IdentityDigest, hasher: &mut impl Hasher);
}

impl DeclarationShellFingerprintInput for DeclarationTypeInfo {
    fn hash_declaration_shell(&self, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
        hash_declaration_type_info(self, digest, hasher);
    }
}

impl DeclarationShellFingerprintInput for TypeDeclarationShell {
    fn hash_declaration_shell(&self, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
        hash_type_declaration_shell(self, digest, hasher);
    }
}

fn hash_dispatch_callable_signature(
    signature: &crate::dispatch::CallableSignature,
    include_provenance: bool,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    signature.selector.hash(hasher);
    match signature.kind {
        crate::dispatch::CallableSemanticKind::Ordinary => 0u8.hash(hasher),
        crate::dispatch::CallableSemanticKind::Constructor => 1u8.hash(hasher),
        crate::dispatch::CallableSemanticKind::Native => 2u8.hash(hasher),
    }
    signature.parameters.len().hash(hasher);
    for parameter in &signature.parameters {
        parameter.external_label.hash(hasher);
        parameter.local_name.hash(hasher);
        parameter.rest.hash(hasher);
        hash_type_knowledge(&parameter.ty, include_provenance, identity, hasher);
        if let crate::dispatch::CallableParameterContract::Rest { mode, contract } = &parameter.contract {
            use crate::dispatch::RestValueContractKnowledge as R;
            hash_rest_mode(*mode, hasher);
            match contract {
                R::Unconstrained => 0u8.hash(hasher),
                R::Element(knowledge) => {
                    1u8.hash(hasher);
                    hash_type_knowledge(knowledge, include_provenance, identity, hasher);
                }
                R::Lane(ty) => {
                    2u8.hash(hasher);
                    identity.ty(*ty).hash(hasher);
                }
                R::Invalid(reason) => {
                    3u8.hash(hasher);
                    reason.hash(hasher);
                }
            }
        }
    }
    hash_type_knowledge(&signature.return_type, include_provenance, identity, hasher);
    match &signature.generics {
        Some(generics) => {
            1u8.hash(hasher);
            hash_generic_signature_portable(generics, identity, hasher);
        }
        None => 0u8.hash(hasher),
    }
}

fn hash_member_surface(surface: &crate::surface::MemberSurface, include_provenance: bool, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    surface.fields.len().hash(hasher);
    for_each_surface_entry(&surface.fields, |name, knowledge| {
        name.hash(hasher);
        hash_type_knowledge(knowledge, include_provenance, identity, hasher);
        surface.field_visibility.get(name).copied().unwrap_or_default().hash(hasher);
    });

    surface.callable_signatures.len().hash(hasher);
    for_each_surface_entry(&surface.callable_signatures, |selector, signature| {
        selector.hash(hasher);
        hash_dispatch_callable_signature(signature, include_provenance, identity, hasher);
        surface.callable_visibility.get(selector).copied().unwrap_or_default().hash(hasher);
    });

    // Stored-property relationships (backing field, accessor ids, backing origin)
    // are semantic: editing the backing storage must invalidate the surface even
    // when the projected accessor signatures stay identical.
    surface.stored_properties.len().hash(hasher);
    for_each_surface_entry(&surface.stored_properties, |name, product| {
        name.hash(hasher);
        product.hash(hasher);
    });
}

/// Frozen surface maps are already ordered by key. Source-backed maps retain a
/// hash representation, so allocate and sort only on that non-import path to
/// preserve the same deterministic fingerprint order.
fn for_each_surface_entry<K, V>(map: &crate::surface::SurfaceMap<K, V>, mut visit: impl FnMut(&K, &V))
where
    K: Eq + std::hash::Hash + Ord,
{
    if map.is_frozen() {
        for (key, value) in map.iter() {
            visit(key, value);
        }
    } else {
        let mut entries = map.iter().collect::<Vec<_>>();
        entries.sort_unstable_by(|left, right| left.0.cmp(right.0));
        for (key, value) in entries {
            visit(key, value);
        }
    }
}

fn hash_declaration_surface(surface: &DeclarationSurface, include_provenance: bool, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    surface.id.hash(hasher);
    0u8.hash(hasher);
    hash_member_surface(&surface.instance, include_provenance, identity, hasher);
    1u8.hash(hasher);
    hash_member_surface(&surface.class, include_provenance, identity, hasher);
}

fn hash_source_span(span: &SemanticSourceSpan, hasher: &mut impl Hasher) {
    span.module.hash(hasher);
    hash_range(span.range, hasher);
}

fn hash_callable_source_span(span: &SemanticSourceSpan, hasher: &mut impl Hasher) {
    span.module.hash(hasher);
    hash_range(span.range, hasher);
}

fn hash_return_contract_validation(validation: ReturnContractValidation, hasher: &mut impl Hasher) {
    match validation {
        ReturnContractValidation::NotApplicable => 0u8.hash(hasher),
        ReturnContractValidation::Unchecked => 1u8.hash(hasher),
        ReturnContractValidation::Satisfied(status) => {
            2u8.hash(hasher);
            status.hash(hasher);
        }
        ReturnContractValidation::Refuted => 3u8.hash(hasher),
        ReturnContractValidation::Blocked => 4u8.hash(hasher),
        ReturnContractValidation::DynamicBoundary => 5u8.hash(hasher),
    }
}

/// Digests a declared type fact by type *meaning*: a canonical type goes
/// through [`PortableIdentity::type_term`], never through its `TypeId` arena
/// slot, so the digest survives store reconstruction and allocation shifts.
fn hash_declared_type_fact_portable(fact: &DeclaredTypeFact, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    match &fact.state {
        DeclaredTypeState::Known(term) => {
            0u8.hash(hasher);
            identity.type_term(term).hash(hasher);
        }
        DeclaredTypeState::Dynamic(reason) => {
            1u8.hash(hasher);
            reason.hash(hasher);
        }
        DeclaredTypeState::Unknown(reason) => {
            2u8.hash(hasher);
            reason.hash(hasher);
        }
    }
    fact.basis.hash(hasher);
}

/// Hashes the parameter contract with every type digested structurally.
fn hash_parameter_contract_portable(contract: &crate::signature::ParameterContract, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    match contract {
        crate::signature::ParameterContract::Fixed(fact) => {
            0u8.hash(hasher);
            hash_declared_type_fact_portable(fact, identity, hasher);
        }
        crate::signature::ParameterContract::Rest { mode, contract } => {
            1u8.hash(hasher);
            hash_rest_mode(*mode, hasher);
            match contract {
                crate::signature::RestValueContract::Unconstrained => 0u8.hash(hasher),
                crate::signature::RestValueContract::Element(fact) => {
                    1u8.hash(hasher);
                    hash_declared_type_fact_portable(fact, identity, hasher);
                }
                crate::signature::RestValueContract::Lane(lane) => {
                    2u8.hash(hasher);
                    identity.ty(*lane).hash(hasher);
                }
                crate::signature::RestValueContract::Invalid(reason) => {
                    3u8.hash(hasher);
                    reason.hash(hasher);
                }
            }
        }
    }
}

/// Hashes optional type knowledge without provenance, digesting the known
/// type structurally.
fn hash_type_knowledge_option_portable(value: &Option<TypeKnowledge>, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    match value {
        None => 0u8.hash(hasher),
        Some(TypeKnowledge::Known(evidence)) => {
            1u8.hash(hasher);
            0u8.hash(hasher);
            identity.ty(evidence.ty()).hash(hasher);
            evidence.status().hash(hasher);
            evidence.origin().hash(hasher);
        }
        Some(TypeKnowledge::Unknown(reason)) => {
            1u8.hash(hasher);
            1u8.hash(hasher);
            reason.hash(hasher);
        }
        Some(TypeKnowledge::Dynamic(reason)) => {
            1u8.hash(hasher);
            2u8.hash(hasher);
            reason.hash(hasher);
        }
    }
}

/// [`hash_generic_signature`] with constraints digested structurally and
/// combined order-independently (raw constraint order sorts by `TypeId`).
fn hash_generic_signature_portable(signature: &GenericSignature, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    signature.owner.hash(hasher);
    if signature.parameter_kind_shapes.len() == signature.parameters.len()
        && signature.parameter_variances.len() == signature.parameters.len()
        && signature.parameter_modes.len() == signature.parameters.len()
    {
        signature.parameter_kind_shapes.hash(hasher);
        signature.parameter_variances.hash(hasher);
        signature.parameter_modes.hash(hasher);
    } else {
        "legacy-generic-parameter-metadata-absent".hash(hasher);
    }
    unordered(signature.constraints.iter().map(|constraint| identity.generic_constraint(constraint))).hash(hasher);
}

/// Borrowed declaration fields shared by owned contracts and effective signatures.
/// Keeping one view here makes their portable declaration fingerprints use the
/// same field order and source-sensitive policy without forming a contract.
#[derive(Clone, Copy)]
struct CallableDeclarationContractView<'a> {
    callable: &'a crate::identity::CallableId,
    owner: &'a crate::identity::DeclarationId,
    side: &'a DispatchSide,
    selector: &'a telos_common::selector::Selector,
    generics: &'a Option<GenericSignature>,
    parameters: &'a [CallableParameterSemantic],
    declared_return: &'a DeclaredTypeFact,
    source: &'a Option<SemanticSourceSpan>,
    implementation: &'a telos_common::modifier::ImplementationKind,
    native_id: &'a Option<telos_native_surface::NativeSurfaceId>,
    effects: &'a telos_native_meta::EffectSpec,
    raises: &'a telos_native_meta::RaisesSpec,
    flow: &'a telos_native_meta::ReturnFlowSpec,
    lifecycle: &'a telos_native_meta::NativeLifecycleSpec,
    static_call_contract: &'a crate::signature::StaticCallContract,
    is_final: &'a bool,
    is_intrinsic: &'a bool,
}

impl<'a> From<&'a CallableDeclarationContract> for CallableDeclarationContractView<'a> {
    fn from(contract: &'a CallableDeclarationContract) -> Self {
        Self {
            callable: &contract.callable,
            owner: &contract.owner,
            side: &contract.side,
            selector: &contract.selector,
            generics: &contract.generics,
            parameters: &contract.parameters,
            declared_return: &contract.declared_return,
            source: &contract.source,
            implementation: &contract.implementation,
            native_id: &contract.native_id,
            effects: &contract.effects,
            raises: &contract.raises,
            flow: &contract.flow,
            lifecycle: &contract.lifecycle,
            static_call_contract: &contract.static_call_contract,
            is_final: &contract.is_final,
            is_intrinsic: &contract.is_intrinsic,
        }
    }
}

impl<'a> From<&'a CallableSemanticSignature> for CallableDeclarationContractView<'a> {
    fn from(signature: &'a CallableSemanticSignature) -> Self {
        Self {
            callable: &signature.callable,
            owner: &signature.owner,
            side: &signature.side,
            selector: &signature.selector,
            generics: &signature.generics,
            parameters: &signature.parameters,
            declared_return: &signature.declared_return,
            source: &signature.source,
            implementation: &signature.implementation,
            native_id: &signature.native_id,
            effects: &signature.effects,
            raises: &signature.raises,
            flow: &signature.flow,
            lifecycle: &signature.lifecycle,
            static_call_contract: &signature.static_call_contract,
            is_final: &signature.is_final,
            is_intrinsic: &signature.is_intrinsic,
        }
    }
}

/// Portable digest of a callable declaration contract, excluding body-derived
/// return validation and inferred return.
fn hash_callable_declaration_contract_portable(
    contract: CallableDeclarationContractView<'_>,
    include_source: bool,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    contract.callable.hash(hasher);
    contract.owner.hash(hasher);
    contract.side.hash(hasher);
    contract.selector.hash(hasher);
    match contract.generics {
        Some(generics) => {
            1u8.hash(hasher);
            hash_generic_signature_portable(generics, identity, hasher);
        }
        None => 0u8.hash(hasher),
    }
    contract.parameters.len().hash(hasher);
    for parameter in contract.parameters {
        parameter.id.hash(hasher);
        parameter.local_name.hash(hasher);
        parameter.external_label.hash(hasher);
        hash_rest_mode(parameter.rest, hasher);
        hash_declared_type_fact_portable(&parameter.declared_type, identity, hasher);
        hash_parameter_contract_portable(&parameter.contract, identity, hasher);
        if include_source {
            match parameter.source.as_ref() {
                Some(source) => {
                    1u8.hash(hasher);
                    hash_source_span(source, hasher);
                }
                None => 0u8.hash(hasher),
            }
        }
    }
    hash_declared_type_fact_portable(contract.declared_return, identity, hasher);
    if include_source {
        match contract.source.as_ref() {
            Some(source) => {
                1u8.hash(hasher);
                hash_callable_source_span(source, hasher);
            }
            None => 0u8.hash(hasher),
        }
    }
    contract.implementation.hash(hasher);
    contract.native_id.hash(hasher);
    contract.effects.hash(hasher);
    contract.raises.hash(hasher);
    contract.flow.hash(hasher);
    contract.lifecycle.hash(hasher);
    contract.static_call_contract.hash(hasher);
    contract.is_final.hash(hasher);
    contract.is_intrinsic.hash(hasher);
}

/// Portable digest of a callable signature: every type is hashed by meaning
/// through `identity`, so equal signatures in differently allocated stores
/// fingerprint equally (fingerprint-raw-id-ledger L1).
fn hash_callable_semantic_signature_portable(
    signature: &CallableSemanticSignature,
    include_source: bool,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    signature.callable.hash(hasher);
    signature.owner.hash(hasher);
    signature.side.hash(hasher);
    signature.selector.hash(hasher);
    match &signature.generics {
        Some(generics) => {
            1u8.hash(hasher);
            hash_generic_signature_portable(generics, identity, hasher);
        }
        None => 0u8.hash(hasher),
    }
    signature.parameters.len().hash(hasher);
    for parameter in &signature.parameters {
        parameter.id.hash(hasher);
        parameter.local_name.hash(hasher);
        parameter.external_label.hash(hasher);
        hash_rest_mode(parameter.rest, hasher);
        hash_declared_type_fact_portable(&parameter.declared_type, identity, hasher);
        hash_parameter_contract_portable(&parameter.contract, identity, hasher);
        if include_source {
            match &parameter.source {
                Some(source) => {
                    1u8.hash(hasher);
                    hash_source_span(source, hasher);
                }
                None => 0u8.hash(hasher),
            }
        }
    }
    hash_declared_type_fact_portable(&signature.declared_return, identity, hasher);
    hash_return_contract_validation(signature.return_validation, hasher);
    hash_type_knowledge_option_portable(&signature.inferred_return, identity, hasher);
    if include_source {
        match &signature.source {
            Some(source) => {
                1u8.hash(hasher);
                hash_callable_source_span(source, hasher);
            }
            None => 0u8.hash(hasher),
        }
    }
    signature.implementation.hash(hasher);
    signature.native_id.hash(hasher);
    signature.effects.hash(hasher);
    signature.raises.hash(hasher);
    signature.flow.hash(hasher);
    signature.lifecycle.hash(hasher);
    signature.static_call_contract.hash(hasher);
}

/// Portable digest of a field signature (fingerprint-raw-id-ledger L1).
fn hash_field_semantic_signature_portable(signature: &FieldSemanticSignature, include_source: bool, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    signature.field.hash(hasher);
    signature.owner.hash(hasher);
    signature.side.hash(hasher);
    signature.name.hash(hasher);
    signature.mutable.hash(hasher);
    hash_declared_type_fact_portable(&signature.declared_type, identity, hasher);
    if include_source {
        match &signature.source {
            Some(source) => {
                1u8.hash(hasher);
                hash_source_span(source, hasher);
            }
            None => 0u8.hash(hasher),
        }
    }
}

pub(crate) fn hash_budget_report(report: &BudgetReport, hasher: &mut impl Hasher) {
    report.kind.hash(hasher);
    report.limit.hash(hasher);
    report.used.hash(hasher);
}

pub(crate) fn hash_block_reason(reason: &BlockReason, hasher: &mut impl Hasher) {
    match reason {
        BlockReason::UnknownType(reason) => {
            0u8.hash(hasher);
            reason.hash(hasher);
        }
        BlockReason::UnresolvedDependency(key) => {
            1u8.hash(hasher);
            key.hash(hasher);
        }
        BlockReason::InvalidAnnotation(code) => {
            2u8.hash(hasher);
            code.hash(hasher);
        }
        BlockReason::RecursiveFixpoint => 3u8.hash(hasher),
        BlockReason::InferenceDidNotConverge => 8u8.hash(hasher),
        BlockReason::OpaqueNative(name) => {
            4u8.hash(hasher);
            name.hash(hasher);
        }
        BlockReason::ReflectionBoundary => 5u8.hash(hasher),
        BlockReason::UnavailableSemanticOwner(owner) => {
            9u8.hash(hasher);
            owner.hash(hasher);
        }
        BlockReason::BudgetExceeded(report) => {
            6u8.hash(hasher);
            hash_budget_report(report, hasher);
        }
        BlockReason::SuppressedDependency => 7u8.hash(hasher),
    }
}

fn hash_incident_kind(kind: &InternalSemanticIncidentKind, hasher: &mut impl Hasher) {
    match kind {
        InternalSemanticIncidentKind::FlowInvariantViolation => 0u8.hash(hasher),
        InternalSemanticIncidentKind::RelationInvariantViolation => 1u8.hash(hasher),
        InternalSemanticIncidentKind::InferenceInvariantViolation => 2u8.hash(hasher),
        InternalSemanticIncidentKind::IdentityInvariantViolation => 3u8.hash(hasher),
        InternalSemanticIncidentKind::DatabaseInvariantViolation => 4u8.hash(hasher),
    }
}

fn hash_contract_summary(summary: &BindingContractSummary, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
    match summary.ty {
        Some(ty) => {
            1u8.hash(hasher);
            digest.hash_ty(ty, hasher);
        }
        None => 0u8.hash(hasher),
    }
    match summary.origin {
        None => 0u8.hash(hasher),
        Some(crate::checker::binding::BindingContractOrigin::SourceAnnotation) => 1u8.hash(hasher),
        Some(crate::checker::binding::BindingContractOrigin::InferredInitializer) => 2u8.hash(hasher),
        Some(crate::checker::binding::BindingContractOrigin::CallableParameter) => 3u8.hash(hasher),
        Some(crate::checker::binding::BindingContractOrigin::ContextualBlockParameter) => 4u8.hash(hasher),
        Some(crate::checker::binding::BindingContractOrigin::PatternBinding) => 5u8.hash(hasher),
        Some(crate::checker::binding::BindingContractOrigin::StaticParameter) => 6u8.hash(hasher),
    }
}

fn hash_internal_incident_shape(incident: &InternalSemanticIncident, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
    hash_incident_kind(&incident.kind, hasher);
    match &incident.details {
        InternalSemanticIncidentDetails::DivergentBindingContract { binding, left, right } => {
            0u8.hash(hasher);
            binding.hash(hasher);
            hash_contract_summary(left, digest, hasher);
            hash_contract_summary(right, digest, hasher);
        }
        InternalSemanticIncidentDetails::DivergentMutability { binding, left, right } => {
            1u8.hash(hasher);
            binding.hash(hasher);
            left.hash(hasher);
            right.hash(hasher);
        }
        InternalSemanticIncidentDetails::DivergentFieldContract { field, left, right } => {
            2u8.hash(hasher);
            field.hash(hasher);
            hash_type_knowledge(left, false, digest, hasher);
            hash_type_knowledge(right, false, digest, hasher);
        }
        InternalSemanticIncidentDetails::Message { message } => {
            3u8.hash(hasher);
            message.hash(hasher);
        }
    }
}

fn hash_analysis_status(status: &AnalysisStatus, incidents: &[InternalSemanticIncident], digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
    match status {
        AnalysisStatus::Ready => 0u8.hash(hasher),
        AnalysisStatus::Invalid(cause) => {
            1u8.hash(hasher);
            let _ = cause;
        }
        AnalysisStatus::Suppressed(cause) => match cause {
            crate::checker::causal::SuppressionCause::One(_) => 2u8.hash(hasher),
            crate::checker::causal::SuppressionCause::Multiple => 3u8.hash(hasher),
        },
        AnalysisStatus::Blocked(reason) => {
            4u8.hash(hasher);
            hash_block_reason(reason, hasher);
        }
        AnalysisStatus::DynamicBoundary(reason) => {
            5u8.hash(hasher);
            reason.hash(hasher);
        }
        AnalysisStatus::Cancelled => 6u8.hash(hasher),
        AnalysisStatus::BudgetExceeded(report) => {
            7u8.hash(hasher);
            hash_budget_report(report, hasher);
        }
        AnalysisStatus::InternalFailure(incident) => {
            8u8.hash(hasher);
            if let Some(record) = incidents.iter().find(|record| record.id == *incident) {
                hash_internal_incident_shape(record, digest, hasher);
            } else {
                0xBAD1u16.hash(hasher);
            }
        }
    }
}

pub(crate) fn hash_causal_invalidity(causal: crate::checker::causal::CausalInvalidity, hasher: &mut impl Hasher) {
    match causal {
        crate::checker::causal::CausalInvalidity::Clean => 0u8.hash(hasher),
        crate::checker::causal::CausalInvalidity::One(_) => 1u8.hash(hasher),
        crate::checker::causal::CausalInvalidity::Multiple => 2u8.hash(hasher),
    }
}

pub(crate) fn hash_denotation(denotation: &Option<SemanticDenotation>, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
    match denotation {
        None => 0u8.hash(hasher),
        Some(SemanticDenotation::TypeForm(ty)) => {
            1u8.hash(hasher);
            digest.hash_ty(*ty, hasher);
        }
        Some(SemanticDenotation::Kind(kind)) => {
            2u8.hash(hasher);
            digest.hash_kind(*kind, hasher);
        }
        Some(SemanticDenotation::AssociatedValue(assoc)) => {
            3u8.hash(hasher);
            match &**assoc {
                crate::types::denotation::AssociatedValueDenotation::Exact {
                    owner_form,
                    lookup_owner,
                    member,
                    target,
                } => {
                    0u8.hash(hasher);
                    digest.hash_ty(*owner_form, hasher);
                    lookup_owner.hash(hasher);
                    member.hash(hasher);
                    target.hash(hasher);
                }
                crate::types::denotation::AssociatedValueDenotation::Family {
                    owner_form,
                    lookup_owner,
                    family,
                    members,
                } => {
                    1u8.hash(hasher);
                    digest.hash_ty(*owner_form, hasher);
                    lookup_owner.hash(hasher);
                    family.hash(hasher);
                    for m in members.iter() {
                        m.hash(hasher);
                    }
                }
            }
        }
        Some(SemanticDenotation::BehavioralFamily(family)) => {
            4u8.hash(hasher);
            digest.hash_ty(family.receiver_type, hasher);
            match family.receiver_application {
                Some(application) => {
                    1u8.hash(hasher);
                    digest.hash_ty(application, hasher);
                }
                None => 0u8.hash(hasher),
            }
            family.spec.hash(hasher);
            for member in family.members.iter() {
                member.hash(hasher);
            }
        }
        Some(SemanticDenotation::StaticDomain(domain)) => {
            5u8.hash(hasher);
            digest.hash_static_domain(*domain, hasher);
        }
        Some(SemanticDenotation::StaticTerm(term)) => {
            6u8.hash(hasher);
            digest.hash_ty(*term, hasher);
        }
        Some(SemanticDenotation::StaticApplication(application)) => {
            7u8.hash(hasher);
            application.hash(hasher);
        }
        Some(SemanticDenotation::ModuleDescriptor(module)) => {
            8u8.hash(hasher);
            module.hash(hasher);
        }
    }
}

pub(crate) fn hash_binding_contract(contract: &Option<crate::checker::binding::BindingContract>, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
    let Some(contract) = contract else {
        0u8.hash(hasher);
        return;
    };
    1u8.hash(hasher);
    digest.hash_ty(contract.ty, hasher);
    match contract.origin {
        crate::checker::binding::BindingContractOrigin::SourceAnnotation => 0u8.hash(hasher),
        crate::checker::binding::BindingContractOrigin::InferredInitializer => 1u8.hash(hasher),
        crate::checker::binding::BindingContractOrigin::CallableParameter => 2u8.hash(hasher),
        crate::checker::binding::BindingContractOrigin::ContextualBlockParameter => 3u8.hash(hasher),
        crate::checker::binding::BindingContractOrigin::PatternBinding => 4u8.hash(hasher),
        crate::checker::binding::BindingContractOrigin::StaticParameter => 5u8.hash(hasher),
    }
}

pub(crate) fn hash_binding_consistency(consistency: &crate::checker::binding::BindingConsistency, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
    match consistency {
        crate::checker::binding::BindingConsistency::Unconstrained => 0u8.hash(hasher),
        crate::checker::binding::BindingConsistency::Validated => 1u8.hash(hasher),
        crate::checker::binding::BindingConsistency::Assumed { basis } => {
            2u8.hash(hasher);
            match basis {
                crate::checker::binding::AssumptionBasis::MissingValueEvidence(reason) => {
                    0u8.hash(hasher);
                    reason.hash(hasher);
                }
                crate::checker::binding::AssumptionBasis::CallableParameterContract => 1u8.hash(hasher),
                crate::checker::binding::AssumptionBasis::ContextualParameterContract => 2u8.hash(hasher),
                crate::checker::binding::AssumptionBasis::DerivedEvidence(origin) => {
                    3u8.hash(hasher);
                    origin.hash(hasher);
                }
            }
        }
        crate::checker::binding::BindingConsistency::Refuted { actual, expected, reason } => {
            3u8.hash(hasher);
            digest.hash_ty(*actual, hasher);
            digest.hash_ty(*expected, hasher);
            match reason {
                crate::types::relation::RefutationReason::IncompatibleNominal => 0u8.hash(hasher),
                crate::types::relation::RefutationReason::TypeMismatch => 1u8.hash(hasher),
                crate::types::relation::RefutationReason::UnionMemberMismatch => 2u8.hash(hasher),
            }
        }
        crate::checker::binding::BindingConsistency::DynamicBoundary { obligation } => {
            4u8.hash(hasher);
            obligation.reason.hash(hasher);
        }
        crate::checker::binding::BindingConsistency::Blocked(reason) => {
            5u8.hash(hasher);
            hash_block_reason(reason, hasher);
        }
        crate::checker::binding::BindingConsistency::Cancelled => 6u8.hash(hasher),
        crate::checker::binding::BindingConsistency::BudgetExceeded(report) => {
            7u8.hash(hasher);
            report.used.hash(hasher);
            report.limit.hash(hasher);
        }
        crate::checker::binding::BindingConsistency::InternalFailure(message) => {
            8u8.hash(hasher);
            message.hash(hasher);
        }
    }
}

fn hash_flow_node_kind(kind: &FlowNodeKind, hasher: &mut impl Hasher) {
    match kind {
        FlowNodeKind::Entry => 0u8.hash(hasher),
        FlowNodeKind::Exit => 1u8.hash(hasher),
        FlowNodeKind::Statement(index) => {
            2u8.hash(hasher);
            index.hash(hasher);
        }
        FlowNodeKind::BranchCondition => 3u8.hash(hasher),
        FlowNodeKind::LoopHeader => 4u8.hash(hasher),
        FlowNodeKind::Join => 5u8.hash(hasher),
        FlowNodeKind::Throw => 6u8.hash(hasher),
        FlowNodeKind::Unreachable => 7u8.hash(hasher),
    }
}

fn hash_flow_edge_kind(kind: FlowEdgeKind, hasher: &mut impl Hasher) {
    match kind {
        FlowEdgeKind::Normal => 0u8.hash(hasher),
        FlowEdgeKind::TrueBranch => 1u8.hash(hasher),
        FlowEdgeKind::FalseBranch => 2u8.hash(hasher),
        FlowEdgeKind::BackEdge => 3u8.hash(hasher),
        FlowEdgeKind::Break => 4u8.hash(hasher),
        FlowEdgeKind::Continue => 5u8.hash(hasher),
        FlowEdgeKind::Return => 6u8.hash(hasher),
        FlowEdgeKind::Throw => 7u8.hash(hasher),
        FlowEdgeKind::Unreachable => 8u8.hash(hasher),
    }
}

fn hash_flow_graph_semantics(graph: &FlowGraph, hasher: &mut impl Hasher) {
    graph.node_count().hash(hasher);
    for (id, node) in graph.node_entries() {
        id.hash(hasher);
        node.id.hash(hasher);
        hash_flow_node_kind(&node.kind, hasher);
        node.predecessors.hash(hasher);
        node.successors.hash(hasher);
    }
    graph.edge_count().hash(hasher);
    for (id, edge) in graph.edge_entries() {
        id.hash(hasher);
        edge.id.hash(hasher);
        edge.source.hash(hasher);
        edge.target.hash(hasher);
        hash_flow_edge_kind(edge.kind, hasher);
        edge.predicate.hash(hasher);
    }
    graph.entry().hash(hasher);
    graph.exits().hash(hasher);
}

fn hash_field_validity(validity: &crate::checker::flow::FieldContractValidity, hasher: &mut impl Hasher) {
    match validity {
        crate::checker::flow::FieldContractValidity::Unchecked => 0u8.hash(hasher),
        crate::checker::flow::FieldContractValidity::Validated => 1u8.hash(hasher),
        crate::checker::flow::FieldContractValidity::Assumed => 2u8.hash(hasher),
        crate::checker::flow::FieldContractValidity::Refuted => 3u8.hash(hasher),
        crate::checker::flow::FieldContractValidity::Blocked(reason) => {
            4u8.hash(hasher);
            hash_block_reason(reason, hasher);
        }
        crate::checker::flow::FieldContractValidity::DynamicBoundary(obligation) => {
            5u8.hash(hasher);
            obligation.reason.hash(hasher);
        }
    }
}

fn hash_flow_summary(summary: &FlowStateSummary, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
    summary.bindings.len().hash(hasher);
    for (binding, state) in &summary.bindings {
        binding.hash(hasher);
        hash_type_knowledge(&state.knowledge, false, digest, hasher);
        hash_binding_contract(&state.contract, digest, hasher);
        hash_binding_consistency(&state.consistency, digest, hasher);
        state.mutable.hash(hasher);
        state.initialization.hash(hasher);
    }
    summary.fields.len().hash(hasher);
    for (field, state) in &summary.fields {
        field.hash(hasher);
        hash_type_knowledge(&state.contract, false, digest, hasher);
        hash_type_knowledge(&state.current, false, digest, hasher);
        state.initialization.hash(hasher);
        hash_field_validity(&state.validity, hasher);
        hash_causal_invalidity_shape(&state.causal_invalidity, hasher);
    }
    summary.fact_count.hash(hasher);
}

/// Hashes generic conformance evidence by the structure its type ids denote.
///
/// Nested proofs and impl bindings are map-shaped, so their entries are
/// combined as a multiset to stay independent of arena numbering.
pub(crate) fn hash_generic_conformance_evidence(
    evidence: &crate::generic_evidence::GenericConformanceEvidence,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    match evidence {
        crate::generic_evidence::GenericConformanceEvidence::Exact(exact) => {
            0u8.hash(hasher);
            exact.fingerprint.hash(hasher);
            exact.source_head.hash(hasher);
            identity.ty(exact.exact_target).hash(hasher);
            identity.trait_ref(&exact.exact_trait_ref).hash(hasher);
            match &exact.trait_header_conformance_proofs {
                None => 0u8.hash(hasher),
                Some(proofs) => {
                    1u8.hash(hasher);
                    unordered(proofs.iter().map(|(key, proof)| {
                        let mut entry = StableHasher::new();
                        identity.generic_conformance_key(key).hash(&mut entry);
                        hash_generic_conformance_evidence(proof, identity, &mut entry);
                        entry.finish()
                    }))
                    .hash(hasher);
                }
            }
        }
        crate::generic_evidence::GenericConformanceEvidence::Assumed(assumed) => {
            1u8.hash(hasher);
            identity.generic_conformance_key(&assumed.key).hash(hasher);
            match &assumed.origin {
                crate::generic_evidence::AssumedConformanceOrigin::Packed => "packed-self".hash(hasher),
                crate::generic_evidence::AssumedConformanceOrigin::GenericParameter { owner } => owner.hash(hasher),
                crate::generic_evidence::AssumedConformanceOrigin::ProofCondition { expression } => {
                    "proof-condition".hash(hasher);
                    expression.hash(hasher);
                }
                crate::generic_evidence::AssumedConformanceOrigin::Header { coordinate, source } => {
                    "header-implication".hash(hasher);
                    identity.generic_conformance_key(&coordinate.source).hash(hasher);
                    coordinate.constraint_index.hash(hasher);
                    identity.generic_conformance_key(&coordinate.instantiated).hash(hasher);
                    source.hash(hasher);
                }
            }
        }
        crate::generic_evidence::GenericConformanceEvidence::Derived(derived) => {
            2u8.hash(hasher);
            match &derived.origin {
                crate::generic_evidence::DerivedConformanceOrigin::ConditionalSource { exact_source } => {
                    0u8.hash(hasher);
                    exact_source.source_head.hash(hasher);
                    exact_source.fingerprint.hash(hasher);
                }
                crate::generic_evidence::DerivedConformanceOrigin::GuardedRule {
                    rule,
                    exact_subject,
                    exact_trait_ref,
                } => {
                    1u8.hash(hasher);
                    rule.head_id.hash(hasher);
                    rule.fingerprint.hash(hasher);
                    identity.ty(*exact_subject).hash(hasher);
                    identity.trait_ref(exact_trait_ref).hash(hasher);
                }
            }
            identity.type_substitution(derived.impl_bindings.bindings()).hash(hasher);
            unordered(derived.impl_bindings.value_bindings().iter().map(|(parameter, value)| {
                keyed(
                    &identity.type_parameter(*parameter),
                    identity.static_argument(&crate::types::store::StaticArgument::Value(*value)),
                )
            }))
            .hash(hasher);
            for nested in derived.nested.iter() {
                match nested {
                    crate::generic_evidence::NestedGenericEvidence::Conformance(nested) => {
                        0u8.hash(hasher);
                        hash_generic_conformance_evidence(nested, identity, hasher);
                    }
                    crate::generic_evidence::NestedGenericEvidence::Equivalent => 1u8.hash(hasher),
                    crate::generic_evidence::NestedGenericEvidence::Subtype => 2u8.hash(hasher),
                }
            }
        }
        crate::generic_evidence::GenericConformanceEvidence::CompilerDerived(derived) => {
            3u8.hash(hasher);
            identity.generic_conformance_key(&derived.key).hash(hasher);
            derived.kind.hash(hasher);
            match &derived.classification {
                crate::structural::StructuralClassification::Unsupported => 0u8.hash(hasher),
                crate::structural::StructuralClassification::OrderedProduct(form) => {
                    1u8.hash(hasher);
                    match form {
                        crate::structural::OrderedProductForm::Unit => 0u8.hash(hasher),
                        crate::structural::OrderedProductForm::Tuple => 1u8.hash(hasher),
                        crate::structural::OrderedProductForm::TupleFromPacks => 2u8.hash(hasher),
                        crate::structural::OrderedProductForm::Pack => 3u8.hash(hasher),
                        crate::structural::OrderedProductForm::PackFromPacks => 4u8.hash(hasher),
                        crate::structural::OrderedProductForm::Data { owner } => {
                            5u8.hash(hasher);
                            owner.hash(hasher);
                        }
                    }
                }
                crate::structural::StructuralClassification::UnorderedProduct(form) => {
                    2u8.hash(hasher);
                    match form {
                        crate::structural::UnorderedProductForm::Record => 0u8.hash(hasher),
                        crate::structural::UnorderedProductForm::Data { owner } => {
                            1u8.hash(hasher);
                            owner.hash(hasher);
                        }
                    }
                }
                crate::structural::StructuralClassification::Sum { owner } => {
                    3u8.hash(hasher);
                    owner.hash(hasher);
                }
            }
        }
    }
}

pub(crate) fn generic_conformance_evidence_fingerprint(
    evidence: &crate::generic_evidence::GenericConformanceEvidence,
    store: &TypeStore,
) -> ProductFingerprint {
    let identity = PortableIdentity::new(store);
    generic_conformance_evidence_fingerprint_with_identity(evidence, &identity)
}

pub(crate) fn generic_conformance_evidence_fingerprint_uncached(
    evidence: &crate::generic_evidence::GenericConformanceEvidence,
    store: &TypeStore,
) -> ProductFingerprint {
    let identity = PortableIdentity::new_uncached(store);
    generic_conformance_evidence_fingerprint_with_identity(evidence, &identity)
}

fn generic_conformance_evidence_fingerprint_with_identity(
    evidence: &crate::generic_evidence::GenericConformanceEvidence,
    identity: &PortableIdentity<'_>,
) -> ProductFingerprint {
    let mut hasher = telos_type_meta::stable_hash::StableHasher::new();
    hash_generic_conformance_evidence(evidence, identity, &mut hasher);
    ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
}

fn hash_conditional_selected_call_capability(
    capability: Option<&crate::dispatch::ConditionalSelectedCallCapability>,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    let Some(capability) = capability else {
        0u8.hash(hasher);
        return;
    };
    1u8.hash(hasher);
    capability.selection.impl_id.hash(hasher);
    capability.selection.callable.hash(hasher);
    capability.selection.declaring_owner.hash(hasher);
    capability.selection.side.hash(hasher);
    let applicability = &capability.applicability;
    applicability.impl_id.hash(hasher);
    identity.ty(applicability.receiver).hash(hasher);
    identity.ty(applicability.owner_view).hash(hasher);
    identity.type_substitution(&applicability.bindings).hash(hasher);
    identity.type_environment(&applicability.environment).hash(hasher);
    match &applicability.conformance_provenance {
        None => 0u8.hash(hasher),
        Some(provenance) => {
            1u8.hash(hasher);
            provenance.len().hash(hasher);
            for binding in provenance.iter() {
                identity.generic_conformance_key(&binding.callee_conformance).hash(hasher);
                match &binding.source {
                    crate::checker::analysis::GenericCallConformanceSource::Exact { evidence } => {
                        0u8.hash(hasher);
                        hash_generic_conformance_evidence(&crate::generic_evidence::GenericConformanceEvidence::Exact(evidence.clone()), identity, hasher);
                    }
                    crate::checker::analysis::GenericCallConformanceSource::Forwarded { caller_conformance } => {
                        1u8.hash(hasher);
                        identity.generic_conformance_key(caller_conformance).hash(hasher);
                    }
                    crate::checker::analysis::GenericCallConformanceSource::Derived { evidence } => {
                        2u8.hash(hasher);
                        hash_generic_conformance_evidence(
                            &crate::generic_evidence::GenericConformanceEvidence::Derived(evidence.clone()),
                            identity,
                            hasher,
                        );
                    }
                    crate::checker::analysis::GenericCallConformanceSource::CompilerDerived { evidence } => {
                        3u8.hash(hasher);
                        hash_generic_conformance_evidence(
                            &crate::generic_evidence::GenericConformanceEvidence::CompilerDerived(evidence.clone()),
                            identity,
                            hasher,
                        );
                    }
                }
            }
        }
    }
}

fn hash_iteration_requirement(
    requirement: &crate::checker::analysis::ForIterationRequirementResolution,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    match requirement {
        crate::checker::analysis::ForIterationRequirementResolution::Evidence {
            conformance,
            evidence,
            requirement,
            signature,
        } => {
            0u8.hash(hasher);
            identity.generic_conformance_key(conformance).hash(hasher);
            hash_generic_conformance_evidence(evidence, identity, hasher);
            requirement.hash(hasher);
            hash_callable_semantic_signature_portable(signature, false, identity, hasher);
        }
        crate::checker::analysis::ForIterationRequirementResolution::HeaderAssumed { coordinate, signature } => {
            2u8.hash(hasher);
            identity.generic_conformance_key(&coordinate.header.source).hash(hasher);
            coordinate.header.constraint_index.hash(hasher);
            identity.generic_conformance_key(&coordinate.header.instantiated).hash(hasher);
            coordinate.requirement.hash(hasher);
            hash_callable_semantic_signature_portable(signature, false, identity, hasher);
        }
        crate::checker::analysis::ForIterationRequirementResolution::AbstractRequirement { requirement, signature } => {
            1u8.hash(hasher);
            requirement.hash(hasher);
            hash_callable_semantic_signature_portable(signature, false, identity, hasher);
        }
    }
}

fn hash_iteration_lanes(lanes: &crate::checker::analysis::ForIterationLaneResolutionIndex, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    lanes.len().hash(hasher);
    for (expression, lane) in lanes {
        expression.hash(hasher);
        lane.source_expression.hash(hasher);
        identity.ty(lane.source_type).hash(hasher);
        identity.ty(lane.item_type).hash(hasher);
        identity.ty(lane.iterator_type).hash(hasher);
        hash_iteration_requirement(&lane.iterator, identity, hasher);
        hash_iteration_requirement(&lane.next, identity, hasher);
    }
}

fn hash_positional_expansions(
    expansions: &crate::checker::analysis::PositionalExpansionIterationResolutionIndex,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    expansions.len().hash(hasher);
    for (expression, expansion) in expansions {
        expression.hash(hasher);
        expansion.source_expression.hash(hasher);
        identity.ty(expansion.source_type).hash(hasher);
        identity.ty(expansion.item_type).hash(hasher);
        identity.ty(expansion.iterator_type).hash(hasher);
        hash_iteration_requirement(&expansion.iterator, identity, hasher);
        hash_iteration_requirement(&expansion.next, identity, hasher);
    }
}

fn hash_known_invalid_positional_expansions(
    expansions: &crate::checker::analysis::KnownInvalidPositionalExpansionIndex,
    identity: &PortableIdentity<'_>,
    coordinates: BodyCoordinateFingerprint,
    hasher: &mut impl Hasher,
) {
    expansions.len().hash(hasher);
    for (expression, expansion) in expansions {
        expression.hash(hasher);
        expansion.source_expression.hash(hasher);
        coordinates.redundant_range(expansion.source_range, hasher);
        identity.ty(expansion.source_type).hash(hasher);
    }
}

fn hash_type_test_classification(
    classification: &crate::checker::type_test::TypeTestClassification,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    use crate::checker::type_test::{TypeTestClassification, TypeTestRuntimeEvidence};
    match classification {
        TypeTestClassification::ProvenTrue => 0u8.hash(hasher),
        TypeTestClassification::ProvenFalse => 1u8.hash(hasher),
        TypeTestClassification::Runtime(TypeTestRuntimeEvidence::NominalAncestry { classes }) => {
            2u8.hash(hasher);
            classes.hash(hasher);
        }
        TypeTestClassification::Runtime(TypeTestRuntimeEvidence::Reified { target, viewer }) => {
            4u8.hash(hasher);
            identity.ty(*target).hash(hasher);
            viewer.hash(hasher);
        }
        TypeTestClassification::Runtime(TypeTestRuntimeEvidence::Surface { classes, surfaces, viewer }) => {
            3u8.hash(hasher);
            classes.hash(hasher);
            surfaces.len().hash(hasher);
            for surface in surfaces.iter() {
                identity.ty(*surface).hash(hasher);
            }
            viewer.hash(hasher);
        }
        TypeTestClassification::Runtime(TypeTestRuntimeEvidence::RuntimeCarrier {
            binding,
            carrier_type,
            bound,
            viewer,
        }) => {
            5u8.hash(hasher);
            binding.hash(hasher);
            identity.ty(*carrier_type).hash(hasher);
            identity.ty(*bound).hash(hasher);
            viewer.hash(hasher);
        }
    }
}

fn hash_type_tests(
    tests: &crate::checker::type_test::TypeTestAnalysisIndex,
    identity: &PortableIdentity<'_>,
    coordinates: BodyCoordinateFingerprint,
    hasher: &mut impl Hasher,
) {
    tests.len().hash(hasher);
    for (expression, test) in tests {
        expression.hash(hasher);
        test.expression.hash(hasher);
        coordinates.redundant_range(test.source_range, hasher);
        test.subject_type.map(|ty| identity.ty(ty)).hash(hasher);
        match test.target {
            crate::checker::type_test::CheckedMembershipTarget::StaticType(target_type) => {
                0u8.hash(hasher);
                identity.ty(target_type).hash(hasher);
            }
            crate::checker::type_test::CheckedMembershipTarget::RuntimeBinding {
                binding,
                carrier_type,
                upper_bound,
            } => {
                1u8.hash(hasher);
                binding.hash(hasher);
                identity.ty(carrier_type).hash(hasher);
                identity.ty(upper_bound).hash(hasher);
            }
        }
        test.negated.hash(hasher);
        hash_type_test_classification(&test.classification, identity, hasher);
    }
}

fn hash_existential_coercions(
    coercions: &crate::checker::existential_coercion::ExistentialCoercionIndex,
    identity: &PortableIdentity<'_>,
    coordinates: BodyCoordinateFingerprint,
    hasher: &mut impl Hasher,
) {
    coercions.len().hash(hasher);
    for (range, coercion) in coercions {
        coordinates.hash(*range, hasher);
        coordinates.hash(coercion.source_range, hasher);
        identity.ty(coercion.subject_type).hash(hasher);
        identity.ty(coercion.target_type).hash(hasher);
        coercion.kind.hash(hasher);
    }
}

fn hash_sequence_literals(
    literals: &crate::checker::analysis::SequenceLiteralResolutionIndex,
    identity: &PortableIdentity<'_>,
    coordinates: BodyCoordinateFingerprint,
    hasher: &mut impl Hasher,
) {
    literals.len().hash(hasher);
    for (expression, literal) in literals {
        expression.hash(hasher);
        literal.source_expression.hash(hasher);
        literal.family.hash(hasher);
        identity.ty(literal.result_type).hash(hasher);
        identity.ty(literal.element_type).hash(hasher);
        literal.extent.map(|extent| identity.ty(extent)).hash(hasher);
        match &literal.construction {
            crate::checker::analysis::SequenceConstructionPlan::Fixed { element_count } => {
                0u8.hash(hasher);
                element_count.hash(hasher);
            }
            crate::checker::analysis::SequenceConstructionPlan::Expanded => 1u8.hash(hasher),
            crate::checker::analysis::SequenceConstructionPlan::VectorIdentitySpread { source_range, extent } => {
                2u8.hash(hasher);
                coordinates.hash(*source_range, hasher);
                identity.ty(*extent).hash(hasher);
            }
        }
        literal.exact_expansions.len().hash(hasher);
        for (range, expansion) in &literal.exact_expansions {
            coordinates.hash(*range, hasher);
            match expansion {
                crate::checker::analysis::SequenceExpansionResolution::TuplePositionals { extent } => {
                    0u8.hash(hasher);
                    identity.ty(*extent).hash(hasher);
                }
                crate::checker::analysis::SequenceExpansionResolution::VectorStorage { extent } => {
                    1u8.hash(hasher);
                    identity.ty(*extent).hash(hasher);
                }
            }
        }
    }
}

fn hash_tuple_constructions(
    constructions: &crate::checker::analysis::TupleConstructionResolutionIndex,
    identity: &PortableIdentity<'_>,
    coordinates: BodyCoordinateFingerprint,
    hasher: &mut impl Hasher,
) {
    use crate::checker::analysis::{TupleConstructionContribution as C, TupleConstructionLabelEvidence as L, TupleExpansionAdmission as A};
    constructions.len().hash(hasher);
    for (expression, construction) in constructions {
        expression.hash(hasher);
        construction.source_expression.hash(hasher);
        coordinates.hash(construction.source_range, hasher);
        construction.result_type.map(|ty| identity.ty(ty)).hash(hasher);
        construction.contributions.len().hash(hasher);
        for contribution in construction.contributions.iter() {
            match contribution {
                C::Positional {
                    source_range,
                    value_expression,
                    value_type,
                } => {
                    0u8.hash(hasher);
                    coordinates.hash(*source_range, hasher);
                    value_expression.hash(hasher);
                    value_type.map(|ty| identity.ty(ty)).hash(hasher);
                }
                C::Labeled {
                    source_range,
                    label,
                    value_expression,
                    value_type,
                } => {
                    1u8.hash(hasher);
                    coordinates.hash(*source_range, hasher);
                    match label {
                        L::Exact { symbol, key_expression } => {
                            0u8.hash(hasher);
                            symbol.hash(hasher);
                            key_expression.hash(hasher);
                        }
                        L::Runtime { key_expression } => {
                            1u8.hash(hasher);
                            key_expression.hash(hasher);
                        }
                    }
                    value_expression.hash(hasher);
                    value_type.map(|ty| identity.ty(ty)).hash(hasher);
                }
                C::Expand {
                    source_range,
                    mode,
                    value_expression,
                    source_type,
                    admission,
                } => {
                    2u8.hash(hasher);
                    coordinates.hash(*source_range, hasher);
                    match mode {
                        telos_ast::ast::ExpansionMode::Positional => 0u8.hash(hasher),
                        telos_ast::ast::ExpansionMode::Labeled => 1u8.hash(hasher),
                        telos_ast::ast::ExpansionMode::Complete => 2u8.hash(hasher),
                    }
                    value_expression.hash(hasher);
                    identity.ty(*source_type).hash(hasher);
                    match admission {
                        A::Tuple => 0u8.hash(hasher),
                        A::LegacyPack => 1u8.hash(hasher),
                        A::Record => 2u8.hash(hasher),
                        A::Map => 3u8.hash(hasher),
                        A::Iteration { item_type } => {
                            4u8.hash(hasher);
                            identity.ty(*item_type).hash(hasher);
                        }
                    }
                }
            }
        }
    }
}

fn hash_causal_invalidity_shape(causal: &CausalInvalidity, hasher: &mut impl Hasher) {
    match causal {
        CausalInvalidity::Clean => 0u8.hash(hasher),
        CausalInvalidity::One(_) => 1u8.hash(hasher),
        CausalInvalidity::Multiple => 2u8.hash(hasher),
    }
}

fn hash_normal_return_fact(fact: &NormalReturnFact, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
    hash_type_knowledge(&fact.knowledge, false, digest, hasher);
    hash_flow_summary(&fact.flow, digest, hasher);
    hash_analysis_status(&fact.status, &[], digest, hasher);
    hash_causal_invalidity_shape(&fact.causal_invalidity, hasher);
    fact.direct_result_dependency.hash(hasher);
}

fn hash_exit_facts(exits: &BodyExitFacts, digest: &impl IdentityDigest, hasher: &mut impl Hasher) {
    exits.normal_returns.len().hash(hasher);
    for fact in &exits.normal_returns {
        hash_normal_return_fact(fact, digest, hasher);
    }
    exits.throws.len().hash(hasher);
    for summary in &exits.throws {
        hash_flow_summary(summary, digest, hasher);
    }
    exits.unreachable.hash(hasher);
}

fn hash_diagnostic_fix(fix: &DiagnosticFix, hasher: &mut impl Hasher) {
    fix.message.hash(hasher);
    match &fix.replacement {
        Some((range, text)) => {
            1u8.hash(hasher);
            hash_range(*range, hasher);
            text.hash(hasher);
        }
        None => 0u8.hash(hasher),
    }
}

fn hash_semantic_diagnostic(diagnostic: &SemanticDiagnostic, hasher: &mut impl Hasher) {
    diagnostic.code.hash(hasher);
    diagnostic.severity.hash(hasher);
    diagnostic.message.hash(hasher);
    hash_source_span(&diagnostic.primary, hasher);
    hash_range(diagnostic.primary_range, hasher);
    diagnostic.labels.len().hash(hasher);
    for label in &diagnostic.labels {
        hash_source_span(&label.span, hasher);
        hash_range(label.range, hasher);
        label.message.hash(hasher);
    }
    diagnostic.notes.hash(hasher);
    diagnostic.helps.hash(hasher);
    diagnostic.explanations.hash(hasher);
    diagnostic.fixes.len().hash(hasher);
    for fix in &diagnostic.fixes {
        hash_diagnostic_fix(fix, hasher);
    }
    // Cause numbers are snapshot-local allocator identities, not semantic
    // diagnostic content. Preserve ownership shape without hashing the ID.
    diagnostic.root_cause.is_some().hash(hasher);
}

/// Adds diagnostic content to a query's source-sensitive input identity while
/// keeping it out of the semantic product fingerprint and its dependents.
///
/// An empty diagnostic list returns `input` unchanged. A query reachable both
/// through a diagnostic-free publication path (bootstrap signatures) and a
/// diagnostic-bearing one (source formation) must record one identity for the
/// same content; otherwise a resumed build always sees the other path's format
/// and recomputes every such row.
pub fn input_fingerprint_with_diagnostics(input: InputFingerprint, diagnostics: &[SemanticDiagnostic]) -> InputFingerprint {
    if diagnostics.is_empty() {
        return input;
    }
    let mut hasher = StableHasher::new();
    input.raw().hash(&mut hasher);
    diagnostics.len().hash(&mut hasher);
    for diagnostic in diagnostics {
        hash_semantic_diagnostic(diagnostic, &mut hasher);
    }
    finish_input(hasher)
}

fn hash_callable_analysis_status(
    status: CallableAnalysisStatus,
    incidents: &[InternalSemanticIncident],
    digest: &impl IdentityDigest,
    hasher: &mut impl Hasher,
) {
    match status {
        CallableAnalysisStatus::Complete => 0u8.hash(hasher),
        CallableAnalysisStatus::Partial => 1u8.hash(hasher),
        CallableAnalysisStatus::Blocked => 2u8.hash(hasher),
        CallableAnalysisStatus::Cancelled => 3u8.hash(hasher),
        CallableAnalysisStatus::BudgetExceeded => 4u8.hash(hasher),
        CallableAnalysisStatus::InternalFailure(incident) => {
            5u8.hash(hasher);
            if let Some(record) = incidents.iter().find(|record| record.id == incident) {
                hash_internal_incident_shape(record, digest, hasher);
            } else {
                0xBAD1u16.hash(hasher);
            }
        }
    }
}

/// The universe's projects in ascending id order.
///
/// Registration order is load history, not identity: hashing in that order
/// would make two universes holding the same package-numbered projects
/// fingerprint differently.
fn projects_by_id(universe: &ProjectUniverse) -> Vec<&ResolvedProject> {
    let mut projects = universe.projects().iter().collect::<Vec<_>>();
    projects.sort_by_key(|project| project.id);
    projects
}

fn hash_project_universe_semantics(universe: &ProjectUniverse, hasher: &mut impl Hasher) {
    universe.projects().len().hash(hasher);
    for project in projects_by_id(universe) {
        project.id.hash(hasher);
        project.name.hash(hasher);
        project.namespace.hash(hasher);
        project.entry.hash(hasher);
        project.dependencies.len().hash(hasher);
        for (alias, target) in &project.dependencies {
            alias.hash(hasher);
            target.hash(hasher);
        }
        project.import_roots.len().hash(hasher);
        for (root, (target, is_self)) in &project.import_roots {
            root.hash(hasher);
            target.hash(hasher);
            is_self.hash(hasher);
        }
        project.persistent_project.hash(hasher);
    }
}

fn hash_dependency_spec(spec: &DependencySpec, hasher: &mut impl Hasher) {
    match spec {
        DependencySpec::Path { path } => {
            0u8.hash(hasher);
            path.hash(hasher);
        }
        DependencySpec::Registry { package, requirement } => {
            1u8.hash(hasher);
            package.hash(hasher);
            requirement.to_string().hash(hasher);
        }
    }
}

fn hash_validated_manifest(manifest: &ValidatedProjectManifest, hasher: &mut impl Hasher) {
    manifest.name.hash(hasher);
    manifest.raw_name.hash(hasher);
    manifest.namespace.hash(hasher);
    manifest.world.hash(hasher);
    manifest.version.hash(hasher);
    manifest.authors.hash(hasher);
    manifest.description.hash(hasher);
    manifest.license.hash(hasher);
    manifest.homepage.hash(hasher);
    manifest.repository.hash(hasher);
    manifest.source.hash(hasher);
    manifest.entry.hash(hasher);
    manifest.default_entry.hash(hasher);
    manifest.dependencies.len().hash(hasher);
    for (alias, (raw_alias, spec)) in &manifest.dependencies {
        alias.hash(hasher);
        raw_alias.hash(hasher);
        hash_dependency_spec(spec, hasher);
    }
}

fn hash_project_universe_input(universe: &ProjectUniverse, hasher: &mut impl Hasher) {
    hash_project_universe_semantics(universe, hasher);
    for project in projects_by_id(universe) {
        project.root_dir.hash(hasher);
        project.source_root.hash(hasher);
        project.source_identity.hash(hasher);
        match &project.manifest {
            Some(manifest) => {
                1u8.hash(hasher);
                hash_validated_manifest(manifest, hasher);
            }
            None => 0u8.hash(hasher),
        }
    }
}

fn hash_reference_kind(kind: ReferenceKind, hasher: &mut impl Hasher) {
    match kind {
        ReferenceKind::WholeModuleImport => 0u8.hash(hasher),
        ReferenceKind::SelectiveImport => 1u8.hash(hasher),
        ReferenceKind::ReExport => 2u8.hash(hasher),
        ReferenceKind::InterfaceOnly => 3u8.hash(hasher),
    }
}

fn hash_semantic_edge_kind(kind: SemanticEdgeKind, hasher: &mut impl Hasher) {
    match kind {
        SemanticEdgeKind::ModuleInterface => 0u8.hash(hasher),
        SemanticEdgeKind::TypeReference => 1u8.hash(hasher),
        SemanticEdgeKind::Superclass => 2u8.hash(hasher),
        SemanticEdgeKind::ProtocolReference => 3u8.hash(hasher),
        SemanticEdgeKind::ConstraintReference => 4u8.hash(hasher),
        SemanticEdgeKind::CallbackSignature => 5u8.hash(hasher),
        SemanticEdgeKind::AdtReference => 6u8.hash(hasher),
    }
}

fn hash_runtime_dependency_reason(reason: RuntimeDependencyReason, hasher: &mut impl Hasher) {
    match reason {
        RuntimeDependencyReason::WholeModuleImport => 0u8.hash(hasher),
        RuntimeDependencyReason::SelectiveValueImport => 1u8.hash(hasher),
        RuntimeDependencyReason::ReExport => 2u8.hash(hasher),
        RuntimeDependencyReason::RuntimeDeclarationReference => 3u8.hash(hasher),
    }
}

fn hash_linked_program(program: &LinkedProgram, hasher: &mut impl Hasher) {
    hash_project_universe_semantics(&program.universe, hasher);
    program.entry.hash(hasher);
    program.modules.len().hash(hasher);
    for (module_id, module) in &program.modules {
        module_id.hash(hasher);
        hash_linked_interface(&module.interface, false, hasher);

        module.bindings.local_globals.len().hash(hasher);
        for (name, binding) in &module.bindings.local_globals {
            name.hash(hasher);
            binding.0.hash(hasher);
        }
        module.bindings.imports.len().hash(hasher);
        for (name, binding) in &module.bindings.imports {
            name.hash(hasher);
            binding.0.hash(hasher);
        }

        module.linked_reads.len().hash(hasher);
        for read in &module.linked_reads {
            match read {
                LinkedReadSpec::Module(module) => {
                    0u8.hash(hasher);
                    module.hash(hasher);
                }
                LinkedReadSpec::Binding(symbol) => {
                    1u8.hash(hasher);
                    symbol.hash(hasher);
                }
            }
        }
        module.runtime_dependencies.hash(hasher);
    }

    let reference_nodes = program.graphs.references.nodes();
    reference_nodes.len().hash(hasher);
    for node in reference_nodes {
        node.hash(hasher);
        let edges = program.graphs.references.edges_from(&node);
        edges.len().hash(hasher);
        for edge in edges {
            edge.from.hash(hasher);
            edge.to.hash(hasher);
            hash_reference_kind(edge.kind, hasher);
        }
    }

    let semantic_nodes = program.graphs.semantics.nodes();
    semantic_nodes.len().hash(hasher);
    for node in semantic_nodes {
        node.hash(hasher);
        let edges = program.graphs.semantics.edges_from(&node);
        edges.len().hash(hasher);
        for edge in edges {
            edge.from.hash(hasher);
            edge.to.hash(hasher);
            hash_semantic_edge_kind(edge.kind, hasher);
        }
    }

    let runtime_nodes = program.graphs.runtime.nodes();
    runtime_nodes.len().hash(hasher);
    for node in runtime_nodes {
        node.hash(hasher);
        let edges = program.graphs.runtime.edges_from(&node);
        edges.len().hash(hasher);
        for edge in edges {
            edge.importer.hash(hasher);
            edge.dependency.hash(hasher);
            hash_runtime_dependency_reason(edge.reason, hasher);
        }
    }
    program.initialization_order.hash(hasher);
}

/// Computes input fingerprint for a parsed module query.
pub fn parsed_module_input_fingerprint(module: &ModuleId, kind: ModuleKind, source: &str) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    module.hash(&mut hasher);
    hash_module_kind(kind, &mut hasher);
    source.as_bytes().hash(&mut hasher);
    finish_input(hasher)
}

/// Computes the source/provenance-sensitive input identity of an unlinked module interface.
pub fn unlinked_interface_input_fingerprint(interface: &UnlinkedModuleInterface) -> InputFingerprint {
    InputFingerprint::new(telos_modules::fingerprint::unlinked_interface_input_fingerprint(interface).raw())
}

/// Computes semantic product fingerprint for an unlinked module interface.
pub fn unlinked_interface_product_fingerprint(interface: &UnlinkedModuleInterface) -> ProductFingerprint {
    ProductFingerprint::new(telos_modules::fingerprint::interface_fingerprint(interface).raw())
}

/// Computes the source/provenance-sensitive input identity of a linked module interface.
pub fn linked_interface_input_fingerprint(interface: &LinkedModuleInterface) -> InputFingerprint {
    InputFingerprint::new(telos_modules::fingerprint::linked_interface_input_fingerprint(interface).raw())
}

/// Computes semantic product fingerprint for a linked module interface.
pub fn linked_interface_product_fingerprint(interface: &LinkedModuleInterface) -> ProductFingerprint {
    ProductFingerprint::new(telos_modules::fingerprint::linked_interface_fingerprint(interface).raw())
}

/// Computes the direct semantic input identity of declaration type metadata.
pub fn declaration_shell_input_fingerprint<T: DeclarationShellFingerprintInput>(info: &T, store: &TypeStore) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    info.hash_declaration_shell(&PortableIdentity::new(store), &mut hasher);
    finish_input(hasher)
}

/// Computes the semantic product identity of declaration type metadata.
pub fn declaration_shell_product_fingerprint<T: DeclarationShellFingerprintInput>(info: &T, store: &TypeStore) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    info.hash_declaration_shell(&PortableIdentity::new(store), &mut hasher);
    finish_product(hasher)
}

/// Computes a declaration-shell fingerprint under an explicit identity digest.
///
/// Test seam for comparing [`PortableIdentity`] against [`RawSlots`]; durable
/// callers use [`declaration_shell_input_fingerprint`] instead.
#[doc(hidden)]
pub fn declaration_shell_fingerprint_with_digest<T: DeclarationShellFingerprintInput>(info: &T, digest: &impl IdentityDigest) -> u64 {
    let mut hasher = StableHasher::new();
    info.hash_declaration_shell(digest, &mut hasher);
    hasher.finish()
}

/// Computes the provenance-sensitive input identity of a declaration surface.
pub fn declaration_surface_input_fingerprint(surface: &DeclarationSurface, store: &TypeStore) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    hash_declaration_surface(surface, true, &PortableIdentity::new(store), &mut hasher);
    finish_input(hasher)
}

/// Computes the complete source-sensitive input identity for a declaration-surface query.
///
/// Diagnostics participate in query input identity because unresolved annotations may keep
/// the same semantic `Unknown` surface while their source ranges or explanatory details move.
/// They deliberately do not participate in the declaration-surface product fingerprint, so
/// diagnostic-only refreshes do not invalidate semantic consumers.
pub fn declaration_surface_query_input_fingerprint(surface: &DeclarationSurface, diagnostics: &[SemanticDiagnostic], store: &TypeStore) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    hash_declaration_surface(surface, true, &PortableIdentity::new(store), &mut hasher);
    diagnostics.len().hash(&mut hasher);
    for diagnostic in diagnostics {
        hash_semantic_diagnostic(diagnostic, &mut hasher);
    }
    finish_input(hasher)
}

/// Computes semantic product fingerprint for a declaration surface.
pub fn declaration_surface_product_fingerprint(surface: &DeclarationSurface, store: &TypeStore) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    hash_declaration_surface(surface, false, &PortableIdentity::new(store), &mut hasher);
    finish_product(hasher)
}

/// Computes the product fingerprint of a declaration surface together with the
/// full canonical signatures of its stored-property accessors.
///
/// The surface alone hashes only the dispatch *projection* of each accessor, so
/// two different full signatures can share a projection. The generated accessor
/// identities are exactly the getter and setter ids recorded by
/// `surface.stored_properties`; `signature_of` resolves each of them. A missing
/// signature digests as an absent marker, so an incomplete aggregate can never
/// agree with a complete live product.
pub fn declaration_surface_with_generated_product_fingerprint<'a>(
    surface: &DeclarationSurface,
    signature_of: impl Fn(&crate::identity::CallableId) -> Option<&'a CallableSemanticSignature>,
    store: &TypeStore,
) -> ProductFingerprint {
    let identity = PortableIdentity::new(store);
    let mut hasher = StableHasher::new();
    hash_declaration_surface(surface, false, &identity, &mut hasher);
    for (tag, member) in [(0u8, &surface.instance), (1u8, &surface.class)] {
        tag.hash(&mut hasher);
        for_each_surface_entry(&member.stored_properties, |_, product| {
            for accessor in std::iter::once(&product.getter).chain(product.setter.iter()) {
                accessor.hash(&mut hasher);
                match signature_of(accessor) {
                    Some(signature) => {
                        1u8.hash(&mut hasher);
                        callable_signature_product_fingerprint(signature, store).hash(&mut hasher);
                    }
                    None => 0u8.hash(&mut hasher),
                }
            }
        });
    }
    finish_product(hasher)
}

/// Computes the complete declaration-surface product identity, including
/// generated accessor contracts and receiver-relative effective routes.
///
/// All publication, aggregate, and artifact-import paths must use this helper
/// rather than hashing the surface and route contribution independently.
pub(crate) fn declaration_surface_product_fingerprint_with_routes<'a>(
    surface: &DeclarationSurface,
    signature_of: impl Fn(&crate::identity::CallableId) -> Option<&'a CallableSemanticSignature>,
    effective_routes: &[Arc<crate::routes::EffectiveRouteSet>],
    store: &TypeStore,
) -> ProductFingerprint {
    let base = declaration_surface_with_generated_product_fingerprint(surface, signature_of, store);
    with_effective_route_fingerprint(base, effective_routes, store)
}

/// Extends a declaration surface fingerprint with its receiver-relative routes.
pub(crate) fn with_effective_route_fingerprint(
    surface: ProductFingerprint,
    routes: &[Arc<crate::routes::EffectiveRouteSet>],
    store: &TypeStore,
) -> ProductFingerprint {
    use crate::routes::EffectiveRouteArmBinding;

    if routes.is_empty() {
        return surface;
    }
    let mut hasher = StableHasher::new();
    let identity = PortableIdentity::new(store);
    surface.hash(&mut hasher);
    for route in routes {
        route.key.hash(&mut hasher);
        route.discriminating_slots.hash(&mut hasher);
        route.expected_slots.len().hash(&mut hasher);
        for slot in &route.expected_slots {
            slot.slot.hash(&mut hasher);
            slot.arm_atoms.hash(&mut hasher);
            slot.arm_always.hash(&mut hasher);
            slot.atoms.len().hash(&mut hasher);
            for atom in &slot.atoms {
                identity.type_term(&crate::types::parameter::TypeTerm::Canonical(atom.ty)).hash(&mut hasher);
                atom.subtype_of.hash(&mut hasher);
            }
        }
        route.arms.len().hash(&mut hasher);
        for arm in &route.arms {
            arm.rank.hash(&mut hasher);
            arm.arm.source_callable.hash(&mut hasher);
            arm.arm.is_final.hash(&mut hasher);
            arm.arm.is_intrinsic.hash(&mut hasher);
            arm.arm.predicates.hash(&mut hasher);
            hash_dispatch_callable_signature(&arm.arm.signature, false, &identity, &mut hasher);
            match &arm.binding {
                EffectiveRouteArmBinding::Local { callable } => {
                    0u8.hash(&mut hasher);
                    callable.hash(&mut hasher);
                }
                EffectiveRouteArmBinding::Inherited { parent, parent_rank } => {
                    1u8.hash(&mut hasher);
                    parent.hash(&mut hasher);
                    parent_rank.hash(&mut hasher);
                }
            }
        }
    }
    finish_product(hasher)
}

/// Computes the source-sensitive input identity of a callable semantic signature.
///
/// Types are digested by meaning through `store`, so the identity is
/// independent of `TypeId` allocation order.
pub fn callable_signature_input_fingerprint(signature: &CallableSemanticSignature, store: &TypeStore) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    hash_callable_semantic_signature_portable(signature, true, &PortableIdentity::new(store), &mut hasher);
    finish_input(hasher)
}

/// Computes semantic product fingerprint for a callable semantic signature.
///
/// Types are digested by meaning through `store`, so equal signatures in
/// differently allocated stores fingerprint equally.
pub fn callable_signature_product_fingerprint(signature: &CallableSemanticSignature, store: &TypeStore) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    hash_callable_semantic_signature_portable(signature, false, &PortableIdentity::new(store), &mut hasher);
    finish_product(hasher)
}

/// Computes the source-sensitive input identity of a callable declaration contract.
pub fn callable_declaration_contract_input_fingerprint(contract: &crate::signature::CallableDeclarationContract, store: &TypeStore) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    hash_callable_declaration_contract_portable(
        CallableDeclarationContractView::from(contract),
        true,
        &PortableIdentity::new(store),
        &mut hasher,
    );
    finish_input(hasher)
}

/// Computes the same source-sensitive declaration identity directly from an
/// effective signature without materializing its owned declaration contract.
pub(crate) fn callable_declaration_contract_input_fingerprint_from_signature(signature: &CallableSemanticSignature, store: &TypeStore) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    hash_callable_declaration_contract_portable(
        CallableDeclarationContractView::from(signature),
        true,
        &PortableIdentity::new(store),
        &mut hasher,
    );
    finish_input(hasher)
}

/// Computes the semantic product fingerprint for a callable declaration contract.
pub fn callable_declaration_contract_product_fingerprint(contract: &crate::signature::CallableDeclarationContract, store: &TypeStore) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    hash_callable_declaration_contract_portable(
        CallableDeclarationContractView::from(contract),
        false,
        &PortableIdentity::new(store),
        &mut hasher,
    );
    finish_product(hasher)
}

/// Computes the same semantic declaration identity directly from an effective
/// signature without materializing its owned declaration contract.
pub(crate) fn callable_declaration_contract_product_fingerprint_from_signature(signature: &CallableSemanticSignature, store: &TypeStore) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    hash_callable_declaration_contract_portable(
        CallableDeclarationContractView::from(signature),
        false,
        &PortableIdentity::new(store),
        &mut hasher,
    );
    finish_product(hasher)
}

/// Precomputes both declaration identities for an immutable baseline-owned
/// signature. One portable identity source shares its type-node memo across
/// the source-sensitive input digest and range-free product digest.
pub(crate) fn baseline_callable_contract_fingerprint_proof(
    signature: &CallableSemanticSignature,
    store: &TypeStore,
) -> BaselineCallableContractFingerprintProof {
    let view = CallableDeclarationContractView::from(signature);
    let identity = PortableIdentity::new(store);
    let mut input_hasher = StableHasher::new();
    hash_callable_declaration_contract_portable(view, true, &identity, &mut input_hasher);
    let mut product_hasher = StableHasher::new();
    hash_callable_declaration_contract_portable(view, false, &identity, &mut product_hasher);
    let input = finish_input(input_hasher);
    let product = finish_product(product_hasher);
    BaselineCallableContractFingerprintProof {
        callable: signature.callable.clone(),
        input,
        product,
        signature_input: callable_signature_input_fingerprint_from_contract(&signature.callable, input, product),
    }
}

fn callable_definition_fingerprint_value(definition: &crate::impls::EffectiveCallableDefinition, store: &TypeStore) -> u64 {
    let contract_fingerprint = callable_declaration_contract_product_fingerprint(&definition.contract, store);
    let origin_tag = match &definition.origin {
        crate::impls::CallableDefinitionOrigin::PrimaryDeclaration => 0_u64,
        crate::impls::CallableDefinitionOrigin::InherentImpl(impl_id) => {
            let mut hasher = StableHasher::new();
            impl_id.hash(&mut hasher);
            hasher.finish()
        }
        crate::impls::CallableDefinitionOrigin::ConformanceWitness(impl_id) => {
            let mut hasher = StableHasher::new();
            impl_id.hash(&mut hasher);
            hasher.finish().rotate_left(7)
        }
    };
    let body_context_tag = definition
        .inherent_body_context
        .as_ref()
        .map_or(0, |ctx| inherent_body_context_fingerprint(ctx, store));
    let body_provenance_tag = callable_definition_body_provenance_fingerprint(&definition.body_provenance);
    contract_fingerprint.raw()
        ^ origin_tag.rotate_left(17)
        ^ (definition.source_member_index as u64).rotate_left(33)
        ^ body_context_tag.rotate_left(11)
        ^ body_provenance_tag.rotate_left(23)
}

/// Computes source-sensitive input identity of an accepted callable definition.
/// Provenance refreshes the typed product without changing the semantic
/// fingerprint consumed by downstream declaration contracts and bodies.
pub fn callable_definition_input_fingerprint(definition: &crate::impls::EffectiveCallableDefinition, store: &TypeStore) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    "CallableDefinitionInput/v2".hash(&mut hasher);
    callable_definition_fingerprint_value(definition, store).hash(&mut hasher);
    callable_declaration_contract_input_fingerprint(&definition.contract, store).hash(&mut hasher);
    finish_input(hasher)
}

/// Computes the product identity of one complete callable definition; the
/// embedded signature is digested portably through `store`.
pub fn callable_definition_product_fingerprint(definition: &crate::impls::EffectiveCallableDefinition, store: &TypeStore) -> ProductFingerprint {
    ProductFingerprint::new(callable_definition_fingerprint_value(definition, store))
}

/// Computes the source-sensitive input identity of a canonical field signature.
pub fn field_signature_input_fingerprint(signature: &FieldSemanticSignature, store: &TypeStore) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    hash_field_semantic_signature_portable(signature, true, &PortableIdentity::new(store), &mut hasher);
    finish_input(hasher)
}

/// Computes the range-free semantic product identity of a canonical field signature.
pub fn field_signature_product_fingerprint(signature: &FieldSemanticSignature, store: &TypeStore) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    hash_field_semantic_signature_portable(signature, false, &PortableIdentity::new(store), &mut hasher);
    finish_product(hasher)
}

/// Computes the input identity of one owner's published constructor paths.
pub fn constructor_initialization_owner_input_fingerprint(product: &crate::db::product::ConstructorInitializationOwnerProduct) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    product.owner.hash(&mut hasher);
    product.paths.hash(&mut hasher);
    finish_input(hasher)
}

/// Computes the semantic identity of one owner's published constructor paths.
pub fn constructor_initialization_owner_product_fingerprint(product: &crate::db::product::ConstructorInitializationOwnerProduct) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    product.owner.hash(&mut hasher);
    product.paths.hash(&mut hasher);
    finish_product(hasher)
}

/// Computes direct input identity for a hierarchy-edge query.
///
/// The source spelling is hashed together with the currently resolved target.
/// The latter is intentionally transitional: until resolved-import/link products
/// expose every name-resolution binding consumed by formal queries, including
/// the resolver outcome here prevents an unchanged superclass spelling from
/// reusing a stale edge after external resolution changes.
pub fn hierarchy_edge_input_fingerprint(
    class_decl: &DeclarationId,
    superclass_syntax: Option<&str>,
    resolved_super_decl: &Option<DeclarationId>,
    policy: crate::types::relation::ClassInheritancePolicy,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    class_decl.hash(&mut hasher);
    superclass_syntax.map(str::as_bytes).hash(&mut hasher);
    resolved_super_decl.hash(&mut hasher);
    policy.hash(&mut hasher);
    finish_input(hasher)
}

/// Syntax-derived direct input of a `HierarchyEdge` query, computable before
/// superclass resolution runs (ARTF003 S6).
///
/// `form` distinguishes class (0), enum (1) and data (2) roots. The resolved
/// superclass is not an input: its resolution and declaration kind are
/// recorded dependency edges, and the module's name-resolution environment
/// is folded in through its `LinkedInterface` and `ResolvedImports` products.
pub fn hierarchy_edge_direct_input_fingerprint(
    class_decl: &DeclarationId,
    form: u8,
    superclass_syntax: Option<&str>,
    policy: crate::types::relation::ClassInheritancePolicy,
    linked_interface: Option<ProductFingerprint>,
    resolved_imports: Option<ProductFingerprint>,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    "HierarchyEdgeDirectInput/v1".hash(&mut hasher);
    class_decl.hash(&mut hasher);
    form.hash(&mut hasher);
    superclass_syntax.map(str::as_bytes).hash(&mut hasher);
    policy.hash(&mut hasher);
    linked_interface.hash(&mut hasher);
    resolved_imports.hash(&mut hasher);
    finish_input(hasher)
}

pub fn attribute_publication_input_fingerprint(
    owner: &DeclarationId,
    attribute_analyses: &BTreeMap<crate::attribute_analysis::AttributeArgumentId, Arc<crate::attribute_analysis::AttributeArgumentAnalysis>>,
    privileged_attributes: &BTreeMap<crate::attribute_analysis::AttributeArgumentId, Arc<crate::attribute_staging::PrivilegedAttributeApplication>>,
    attribute_argument_packs: &BTreeMap<CallableId, TypeId>,
    class_wide_attribute_targets: &BTreeMap<DeclarationId, std::collections::BTreeSet<CallableId>>,
    pending_attribute_providers: &crate::attribute_staging::PendingAttributeProviders,
    store: &TypeStore,
    static_values: &crate::static_value::StaticValueStore,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    "AttributePublicationInput/v2".hash(&mut hasher);
    let preview = crate::attribute_publication::build_single_attribute_publication(
        owner,
        attribute_analyses,
        privileged_attributes,
        attribute_argument_packs,
        class_wide_attribute_targets,
        pending_attribute_providers,
        store,
        static_values,
    );
    preview.product_digest.hash(&mut hasher);
    // Runtime-retained publications contain no absolute source ranges. Their
    // source ordering is already represented by the normalized product digest;
    // moving an unchanged declaration must not invalidate its publication.
    for (id, analysis) in attribute_analyses {
        if crate::attribute_publication::owner_matches_declaration(id, owner) {
            id.hash(&mut hasher);
            analysis.analysis.status.is_complete().hash(&mut hasher);
        }
    }
    // Privileged publications still embed the staged application, including
    // source provenance and diagnostics. Keep that attachment current until
    // it is separated from the reusable semantic product.
    for (id, application) in privileged_attributes {
        if crate::attribute_publication::owner_matches_declaration(id, owner) {
            id.hash(&mut hasher);
            hash_range(application.range, &mut hasher);
            application.diagnostics.len().hash(&mut hasher);
            for diagnostic in application.diagnostics.iter() {
                hash_semantic_diagnostic(diagnostic, &mut hasher);
            }
        }
    }
    finish_input(hasher)
}

pub fn attribute_publication_product_fingerprint(product: &crate::attribute_publication::AttributePublicationProduct) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    "AttributePublicationProduct/v1".hash(&mut hasher);
    product.owner.hash(&mut hasher);
    product.product_digest.hash(&mut hasher);
    product.applications.len().hash(&mut hasher);
    product.hidden_slots.len().hash(&mut hasher);
    product.class_wide_targets.len().hash(&mut hasher);
    product.pending_providers.len().hash(&mut hasher);
    product.argument_packs.len().hash(&mut hasher);
    finish_product(hasher)
}

/// Direct input of an enum or data root's `DeclarationSurface`.
///
/// Those roots publish an empty primary surface owned by the declaration,
/// so only the root form and identity matter; source ranges and member
/// bodies are deliberately absent (ARTF003 S6).
pub fn declaration_surface_root_input_fingerprint(declaration: &DeclarationId, form: u8) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    "DeclarationSurfaceRootInput/v1".hash(&mut hasher);
    form.hash(&mut hasher);
    declaration.hash(&mut hasher);
    finish_input(hasher)
}

/// Computes product fingerprint for a hierarchy edge.
///
/// The direct declaration identity alone is insufficient for generic
/// inheritance: `Parent<List<T>>` and `Parent<Set<T>>` resolve to the same
/// superclass declaration while publishing different owner environments to
/// inherited call sites. Keep the source template in the semantic product
/// fingerprint so those callers cannot reuse a stale specialization.
pub fn hierarchy_edge_product_fingerprint(
    class_decl: &DeclarationId,
    form: u8,
    super_decl: Option<&DeclarationId>,
    superclass_syntax: Option<&str>,
    policy: crate::types::relation::ClassInheritancePolicy,
) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    class_decl.hash(&mut hasher);
    form.hash(&mut hasher);
    super_decl.hash(&mut hasher);
    superclass_syntax.map(str::as_bytes).hash(&mut hasher);
    policy.hash(&mut hasher);
    finish_product(hasher)
}

/// Computes the source-contract input identity for a trait header. The
/// header product deliberately excludes member bodies; member contract shape
/// belongs to the separate TraitSurface product.
pub fn trait_header_input_fingerprint(header: &crate::traits::TraitHeader, store: &TypeStore) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    header.declaration.hash(&mut hasher);
    header.source.module.hash(&mut hasher);
    header.source.range.hash(&mut hasher);
    match &header.generic_signature {
        Some(signature) => {
            1u8.hash(&mut hasher);
            hash_generic_signature_portable(signature, &PortableIdentity::new(store), &mut hasher);
        }
        None => 0u8.hash(&mut hasher),
    }
    finish_input(hasher)
}

/// Computes semantic identity for a trait header without source coordinates.
pub fn trait_header_product_fingerprint(header: &crate::traits::TraitHeader, store: &TypeStore) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    header.declaration.hash(&mut hasher);
    match &header.generic_signature {
        Some(signature) => {
            1u8.hash(&mut hasher);
            hash_generic_signature_portable(signature, &PortableIdentity::new(store), &mut hasher);
        }
        None => 0u8.hash(&mut hasher),
    }
    finish_product(hasher)
}

/// Computes the source-sensitive input identity for a complete trait surface.
/// Source spans and diagnostics may refresh the product, but default statement
/// contents are absent by construction and therefore cannot enter this hash.
pub fn trait_surface_input_fingerprint(surface: &crate::traits::TraitSurface, store: &TypeStore) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    let identity = PortableIdentity::new(store);
    hash_trait_surface(surface, true, &identity, &mut hasher);
    surface.diagnostics.len().hash(&mut hasher);
    for diagnostic in surface.diagnostics.iter() {
        hash_portable_diagnostic(diagnostic, &identity, &mut hasher);
    }
    finish_input(hasher)
}

/// Input identity for an exact witness-route lookup. The stable key identifies
/// the admitted head/requirement while the canonical contribution supplies the
/// receiver, lookup owner, and ambient generic constraints for this revision.
/// Mutable dispatch state remains represented by observed dependencies.
pub fn effective_witness_route_input_fingerprint(
    key: &crate::db::key::EffectiveWitnessRouteKey,
    contribution: &crate::impls::ConformanceContribution,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    "EffectiveWitnessRouteInput/v2".hash(&mut hasher);
    key.hash(&mut hasher);
    // A head id is source identity, not the complete semantic lookup context.
    // Hash the canonical values from which the provider derives its hidden
    // execution arguments so an edited retained head cannot reuse an old route.
    contribution.target.hash(&mut hasher);
    contribution.target_head.hash(&mut hasher);
    contribution.trait_ref.hash(&mut hasher);
    contribution.authorized.hash(&mut hasher);
    contribution.eligible.hash(&mut hasher);
    match contribution.generic_signature.as_ref() {
        Some(signature) => {
            1u8.hash(&mut hasher);
            signature.constraints.hash(&mut hasher);
        }
        None => 0u8.hash(&mut hasher),
    }
    finish_input(hasher)
}

/// Product identity for exact witness routing, including proven absence.
pub fn effective_witness_route_product_fingerprint(
    key: &crate::db::key::EffectiveWitnessRouteKey,
    fact: &crate::impls::EffectiveWitnessRouteFact,
    store: &TypeStore,
) -> ProductFingerprint {
    crate::conformance_identity::witness_route_identity(key, fact, store)
}

/// Computes semantic product identity for a complete trait surface. Full
/// default bodies are intentionally not present in this product.
pub fn trait_surface_product_fingerprint(surface: &crate::traits::TraitSurface, store: &TypeStore) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    hash_trait_surface(surface, false, &PortableIdentity::new(store), &mut hasher);
    finish_product(hasher)
}

fn hash_trait_refs_portable(trait_refs: &[crate::traits::TraitRef], identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    trait_refs.len().hash(hasher);
    for trait_ref in trait_refs {
        identity.trait_ref(trait_ref).hash(hasher);
    }
}

fn hash_trait_surface(surface: &crate::traits::TraitSurface, include_source: bool, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    surface.declaration.hash(hasher);
    match &surface.generic_signature {
        Some(signature) => {
            1u8.hash(hasher);
            hash_generic_signature_portable(signature, identity, hasher);
        }
        None => 0u8.hash(hasher),
    }
    // Supertrait edges are part of the contract even when they contribute no
    // members: they decide which parent bounds child evidence proves.
    hash_trait_refs_portable(&surface.direct_supertraits, identity, hasher);
    hash_trait_refs_portable(&surface.transitive_supertraits, identity, hasher);
    surface.members.len().hash(hasher);
    for (requirement, member) in &surface.members {
        requirement.hash(hasher);
        member.callable.hash(hasher);
        hash_callable_semantic_signature_portable(&member.signature, false, identity, hasher);
        match member.origin.inherited() {
            None => 0u8.hash(hasher),
            Some(origin) => {
                1u8.hash(hasher);
                hash_trait_refs_portable(std::slice::from_ref(&origin.application), identity, hasher);
                origin.additional.len().hash(hasher);
                for contract in origin.additional.iter() {
                    hash_trait_refs_portable(std::slice::from_ref(&contract.application), identity, hasher);
                    hash_callable_semantic_signature_portable(&contract.signature, false, identity, hasher);
                }
            }
        }
        member.visibility.hash(hasher);
        member.default_present.hash(hasher);
        member.default_source.is_some().hash(hasher);
        if include_source {
            member.source.hash(hasher);
            member.default_source.hash(hasher);
        }
    }
    surface.associated_types.len().hash(hasher);
    for (requirement, associated_type) in &surface.associated_types {
        requirement.hash(hasher);
        associated_type.name.hash(hasher);
        match associated_type.domain {
            crate::types::type_member::TypeMemberDomain::Kind(kind) => {
                0u8.hash(hasher);
                identity.kind(kind).hash(hasher);
            }
            crate::types::type_member::TypeMemberDomain::ValueType(ty) => {
                1u8.hash(hasher);
                identity.ty(ty).hash(hasher);
            }
        }
        if include_source {
            associated_type.source.hash(hasher);
        }
    }
}

/// Computes input fingerprint for a callable body query.
pub fn callable_body_input_fingerprint(callable: &CallableId, body: &[Statement], _body_range: SourceRange, store: &TypeStore) -> InputFingerprint {
    callable_body_input_fingerprint_with_owner_generics(callable, body, _body_range, store, None)
}

/// Computes callable-body input identity while including an explicit owner
/// generic signature when the callable owner is not represented by nominal
/// declaration metadata.
pub fn callable_body_input_fingerprint_with_owner_generics(
    callable: &CallableId,
    body: &[Statement],
    _body_range: SourceRange,
    store: &TypeStore,
    owner_generic_signature: Option<&GenericSignature>,
) -> InputFingerprint {
    // No store identity: the process-local `TypeStoreId` would make the
    // input differ across processes, and within one database the store only
    // changes together with a rollback of that database.
    let mut hasher = StableHasher::new();
    callable.hash(&mut hasher);
    match owner_generic_signature {
        Some(signature) => {
            1u8.hash(&mut hasher);
            hash_generic_signature_portable(signature, &PortableIdentity::new(store), &mut hasher);
        }
        None => 0u8.hash(&mut hasher),
    }
    // Body input identity is syntax-sensitive but source-location agnostic.
    // The parser-owned encoding excludes source positions and Debug formatting.
    hash_ast_structure(&body, &mut hasher);
    finish_input(hasher)
}

pub fn callable_body_input_fingerprint_with_fields(
    callable: &CallableId,
    body: &[Statement],
    body_range: SourceRange,
    store: &TypeStore,
    lifecycle: &crate::checker::field_lifecycle::FieldLifecycleTable,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    callable_body_input_fingerprint(callable, body, body_range, store).0.hash(&mut hasher);
    let identity = PortableIdentity::new(store);
    for (field, fact) in lifecycle
        .fields
        .iter()
        .filter(|(field, _)| callable.try_declaration_owner().is_some_and(|owner| &field.owner == owner))
    {
        field.hash(&mut hasher);
        hash_type_knowledge(&fact.contract, true, &identity, &mut hasher);
        hash_type_knowledge(&fact.read_knowledge, true, &identity, &mut hasher);
        fact.initialization.hash(&mut hasher);
    }
    finish_input(hasher)
}

/// Computes callable-body input identity from direct body-relative inputs.
///
/// Exact semantic dependencies are recorded separately and are validated by
/// the query layer before reuse. Broad workspace and linked-program products
/// are intentionally not hashed here because they are not direct inputs to a
/// callable body.
pub struct CallableBodyFormalInputFingerprint<'a> {
    pub sources: &'a BTreeMap<ModuleId, Arc<ParsedModuleUnit>>,
    pub source_resolution_input: InputFingerprint,
    pub linked_component_product: ProductFingerprint,
    pub lifecycle: Option<&'a crate::checker::field_lifecycle::FieldLifecycleTable>,
    pub owner_generic_signature: Option<&'a GenericSignature>,
    pub declared_contract: Option<&'a crate::signature::CallableDeclarationContract>,
    pub instance_self_override: Option<TypeId>,
    pub trait_surface: Option<&'a crate::traits::TraitSurface>,
    pub conformance_semantics: Option<&'a crate::trait_dispatch::ConformanceSemanticView<'a>>,
}

pub fn callable_body_input_fingerprint_with_formal_inputs(
    callable: &CallableId,
    body: &[Statement],
    body_range: SourceRange,
    store: &TypeStore,
    inputs: CallableBodyFormalInputFingerprint<'_>,
) -> InputFingerprint {
    callable_body_input_fingerprint_at_source_anchor(callable, body, body_range, body_range, store, inputs)
}

/// Computes the same formal input using a previous absolute source anchor.
/// Only the ordinary body provider may use this to validate a relocation
/// after proving exact source-slice correspondence. Attribute inputs retain
/// their ordinary current-source identity.
pub(crate) fn callable_body_input_fingerprint_at_source_anchor(
    callable: &CallableId,
    body: &[Statement],
    body_range: SourceRange,
    source_anchor: SourceRange,
    store: &TypeStore,
    inputs: CallableBodyFormalInputFingerprint<'_>,
) -> InputFingerprint {
    callable_body_input_fingerprint_with_source(callable, body, body_range, source_anchor, store, inputs, None)
}

/// Reconstruct the retained source-provenance component while using the
/// current AST structure and current formal semantic context. Only the
/// source-backed relocation path supplies retained bytes.
pub(crate) fn callable_body_input_fingerprint_with_source(
    callable: &CallableId,
    body: &[Statement],
    body_range: SourceRange,
    source_anchor: SourceRange,
    store: &TypeStore,
    inputs: CallableBodyFormalInputFingerprint<'_>,
    retained_source: Option<&str>,
) -> InputFingerprint {
    let CallableBodyFormalInputFingerprint {
        sources,
        source_resolution_input: _source_resolution_input,
        linked_component_product: _linked_component_product,
        lifecycle,
        owner_generic_signature,
        declared_contract,
        instance_self_override,
        trait_surface,
        conformance_semantics,
    } = inputs;
    let mut hasher = StableHasher::new();
    let base = callable_body_input_fingerprint_with_owner_generics(callable, body, body_range, store, owner_generic_signature);
    base.0.hash(&mut hasher);
    // Semantic syntax is location independent, but a source-backed analysis
    // also publishes absolute source ranges. Refresh only this callable's
    // provenance when its span or spelling moves, leaving the product
    // fingerprint range-free for semantic consumers.
    let source_provenance = retained_source.or_else(|| sources.get(callable.module()).and_then(|unit| unit.text.get(body_range.start..body_range.end)));
    if let Some(source_text) = source_provenance {
        "callable-body-source-provenance-v1".hash(&mut hasher);
        hash_range(source_anchor, &mut hasher);
        source_text.hash(&mut hasher);
    }
    let conformance_source = match (&callable.owner, conformance_semantics) {
        (crate::identity::CallableOwnerId::Conformance(impl_id), Some(view)) => Some((impl_id, view)),
        _ => None,
    };
    let has_body_relative_contract = declared_contract.is_some() || instance_self_override.is_some() || trait_surface.is_some() || conformance_source.is_some();
    let has_lifecycle_inputs = lifecycle.is_some_and(|lifecycle| {
        lifecycle
            .fields
            .keys()
            .any(|field| callable.try_declaration_owner().is_some_and(|owner| &field.owner == owner))
    });
    if !has_body_relative_contract && !has_lifecycle_inputs && source_provenance.is_none() {
        return base;
    }
    if has_body_relative_contract {
        1u8.hash(&mut hasher);
    }
    if let Some(contract) = declared_contract {
        1u8.hash(&mut hasher);
        callable_declaration_contract_product_fingerprint(contract, store).hash(&mut hasher);
    } else {
        0u8.hash(&mut hasher);
    }
    if let Some(ty) = instance_self_override {
        1u8.hash(&mut hasher);
        PortableIdentity::new(store).ty(ty).hash(&mut hasher);
    } else {
        0u8.hash(&mut hasher);
    }
    if let Some(surface) = trait_surface {
        1u8.hash(&mut hasher);
        trait_surface_product_fingerprint(surface, store).raw().hash(&mut hasher);
    } else {
        0u8.hash(&mut hasher);
    }
    if let Some((impl_id, view)) = conformance_source {
        let identity = PortableIdentity::new(store);
        for (head_id, contribution) in view.conformance_index.iter().filter(|(head_id, _)| &head_id.source_impl == impl_id) {
            head_id.hash(&mut hasher);
            identity.trait_ref(&contribution.trait_ref).hash(&mut hasher);
            identity.ty(contribution.target_head).hash(&mut hasher);
            view.witness_plans
                .get(head_id)
                .map(|plan| plan.associated_type_plan.fingerprint)
                .hash(&mut hasher);
        }
        for rule in view.derived_conformance_rules.iter().filter(|rule| &rule.impl_id == impl_id) {
            rule.head_id.hash(&mut hasher);
            identity.trait_ref(&rule.trait_ref).hash(&mut hasher);
            identity.ty(rule.target_template).hash(&mut hasher);
            rule.associated_type_plan.fingerprint.hash(&mut hasher);
        }
    }
    if let Some(lifecycle) = lifecycle {
        let identity = PortableIdentity::new(store);
        let lifecycle_owner = callable.try_declaration_owner().cloned();
        for (field, fact) in lifecycle
            .fields
            .iter()
            .filter(|(field, _)| lifecycle_owner.as_ref().is_some_and(|owner| &field.owner == owner))
        {
            field.hash(&mut hasher);
            hash_type_knowledge(&fact.contract, true, &identity, &mut hasher);
            hash_type_knowledge(&fact.read_knowledge, true, &identity, &mut hasher);
            fact.initialization.hash(&mut hasher);
        }
    }
    finish_input(hasher)
}

/// Computes canonical declaration namespace identity consumed by body
/// resolution. Callable bodies are intentionally excluded so body-only edits
/// can still reuse callers when their semantic products remain unchanged.
pub fn source_resolution_input_fingerprint(interfaces: &BTreeMap<ModuleId, Arc<UnlinkedModuleInterface>>) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    interfaces.len().hash(&mut hasher);
    for (module, interface) in interfaces {
        module.hash(&mut hasher);
        unlinked_interface_product_fingerprint(interface).raw().hash(&mut hasher);
    }
    finish_input(hasher)
}

/// Computes product fingerprint for a callable body analysis result.
pub fn callable_body_product_fingerprint(analysis: &CallableAnalysis, store: &TypeStore) -> ProductFingerprint {
    let identity = PortableIdentity::new(store);
    callable_body_product_fingerprint_with_identity(analysis, &identity)
}

/// Recomputes an imported callable fingerprint without allocating a type-digest
/// memo table outside the artifact import allocation budget.
pub(crate) fn callable_body_product_fingerprint_uncached(analysis: &CallableAnalysis, store: &TypeStore) -> ProductFingerprint {
    let identity = PortableIdentity::new_uncached(store);
    callable_body_product_fingerprint_with_identity(analysis, &identity)
}

fn callable_body_product_fingerprint_with_identity(analysis: &CallableAnalysis, identity: &PortableIdentity<'_>) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    let coordinates = BodyCoordinateFingerprint::CallableRelative(analysis.body_range);
    analysis.callable.hash(&mut hasher);
    analysis.body_source_owner.hash(&mut hasher);

    analysis.expressions.len().hash(&mut hasher);
    for (expression_id, expression) in &analysis.expressions {
        hash_expression_analysis(expression_id, expression, &analysis.internal_incidents, identity, coordinates, &mut hasher);
    }

    hash_associated_resolutions(&analysis.associated_resolutions, identity, &mut hasher);

    analysis.bindings.len().hash(&mut hasher);
    for (binding_id, binding) in &analysis.bindings {
        hash_binding_state(binding_id, binding, identity, &mut hasher);
    }

    analysis.binding_origins.len().hash(&mut hasher);
    for (binding, origin) in &analysis.binding_origins {
        binding.hash(&mut hasher);
        match origin {
            crate::checker::analysis::CallableBindingOrigin::BodyLocal => 0u8.hash(&mut hasher),
            crate::checker::analysis::CallableBindingOrigin::ModuleValue { symbol, import } => {
                1u8.hash(&mut hasher);
                symbol.hash(&mut hasher);
                import.map(|id| id.0).hash(&mut hasher);
            }
        }
    }

    hash_checked_case_result_bindings(&analysis.checked_case_result_bindings, identity, &mut hasher);

    hash_match_resolutions(&analysis.match_resolutions, identity, coordinates, &mut hasher);
    hash_pattern_site_resolutions(&analysis.pattern_site_resolutions, identity, coordinates, &mut hasher);
    hash_callable_proof_graph(&analysis.local_proof_graph, identity, &mut hasher);
    hash_iteration_lanes(&analysis.for_iteration_lanes, identity, &mut hasher);
    hash_positional_expansions(&analysis.positional_expansions, identity, &mut hasher);
    hash_known_invalid_positional_expansions(&analysis.known_invalid_positional_expansions, identity, coordinates, &mut hasher);
    hash_type_tests(&analysis.type_tests, identity, coordinates, &mut hasher);
    hash_existential_coercions(&analysis.existential_coercions, identity, coordinates, &mut hasher);
    hash_callable_proof_predicates(&analysis.proof_predicates, identity, coordinates, &mut hasher);
    hash_callable_static_applications(analysis, identity, coordinates, &mut hasher);
    hash_sequence_literals(&analysis.sequence_literals, identity, coordinates, &mut hasher);
    hash_tuple_constructions(&analysis.tuple_constructions, identity, coordinates, &mut hasher);
    hash_callable_reference_resolutions(&analysis.callable_reference_resolutions, identity, &mut hasher);
    hash_family_application_resolutions(&analysis.family_applications, identity, &mut hasher);
    hash_flow_graph_semantics(&analysis.flow_graph, &mut hasher);
    hash_flow_summary(&analysis.entry_flow, identity, &mut hasher);
    hash_exit_facts(&analysis.exits, identity, &mut hasher);

    analysis.internal_incidents.len().hash(&mut hasher);
    for incident in analysis.internal_incidents.iter() {
        hash_internal_incident_shape(incident, identity, &mut hasher);
    }

    // `dependencies` and `semantic_dependencies` are evidence, not product:
    // they become this body's own dependency edges and are validated through
    // those edges. Hashing them would make a recomputed body whose callee
    // contract gained or lost prerequisites (e.g. a widened parameter type
    // adding hierarchy evidence) publish a new product and recompute every
    // consumer even though its observable analysis is identical.
    if let Some(resolution) = &analysis.constructor_super_initializer {
        std::mem::discriminant(&analysis.constructor_super_initializer).hash(&mut hasher);
        coordinates.hash(resolution.call_range, &mut hasher);
        resolution.initializer.hash(&mut hasher);
    } else {
        analysis.constructor_super_initializer.hash(&mut hasher);
    }
    hash_callable_analysis_status(analysis.status, &analysis.internal_incidents, identity, &mut hasher);
    hash_return_contract_validation(analysis.return_validation, &mut hasher);
    // `dependency_fingerprint` is assigned from this fingerprint after
    // computation. Hashing it would make the product definition recursive.
    finish_product(hasher)
}

/// Diagnostic-only independent component hashes to localize checked-value
/// roundtrip mismatches. Never used as query authority or a cache key.
#[cfg(feature = "perf-observability")]
pub(crate) fn callable_body_fingerprint_components(analysis: &CallableAnalysis, store: &TypeStore) -> std::collections::BTreeMap<&'static str, u64> {
    let identity = &PortableIdentity::new(store);
    let coordinates = BodyCoordinateFingerprint::CallableRelative(analysis.body_range);
    let mut output = std::collections::BTreeMap::new();
    macro_rules! part {
        ($name:literal, $h:ident, $body:block) => {{
            let mut $h = StableHasher::new();
            $body
            output.insert($name, $h.finish());
        }};
    }
    part!("owner", h, {
        analysis.callable.hash(&mut h);
        analysis.body_source_owner.hash(&mut h);
    });
    part!("expressions", h, {
        analysis.expressions.len().hash(&mut h);
        for (id, expression) in &analysis.expressions {
            hash_expression_analysis(id, expression, &analysis.internal_incidents, identity, coordinates, &mut h);
        }
    });
    part!("associated", h, {
        hash_associated_resolutions(&analysis.associated_resolutions, identity, &mut h);
    });
    part!("bindings", h, {
        analysis.bindings.len().hash(&mut h);
        for (id, binding) in &analysis.bindings {
            hash_binding_state(id, binding, identity, &mut h);
        }
    });
    part!("binding_origins", h, {
        analysis.binding_origins.len().hash(&mut h);
        for (binding, origin) in &analysis.binding_origins {
            binding.hash(&mut h);
            match origin {
                crate::checker::analysis::CallableBindingOrigin::BodyLocal => 0u8.hash(&mut h),
                crate::checker::analysis::CallableBindingOrigin::ModuleValue { symbol, import } => {
                    1u8.hash(&mut h);
                    symbol.hash(&mut h);
                    import.map(|id| id.0).hash(&mut h);
                }
            }
        }
    });
    part!("case_result_bindings", h, {
        hash_checked_case_result_bindings(&analysis.checked_case_result_bindings, identity, &mut h);
    });
    part!("matches", h, {
        hash_match_resolutions(&analysis.match_resolutions, identity, coordinates, &mut h);
    });
    part!("patterns", h, {
        hash_pattern_site_resolutions(&analysis.pattern_site_resolutions, identity, coordinates, &mut h);
    });
    part!("proof_graph", h, {
        hash_callable_proof_graph(&analysis.local_proof_graph, identity, &mut h);
    });
    part!("iteration", h, {
        hash_iteration_lanes(&analysis.for_iteration_lanes, identity, &mut h);
    });
    part!("positional_expansions", h, {
        hash_positional_expansions(&analysis.positional_expansions, identity, &mut h);
    });
    part!("invalid_expansions", h, {
        hash_known_invalid_positional_expansions(&analysis.known_invalid_positional_expansions, identity, coordinates, &mut h);
    });
    part!("type_tests", h, {
        hash_type_tests(&analysis.type_tests, identity, coordinates, &mut h);
    });
    part!("coercions", h, {
        hash_existential_coercions(&analysis.existential_coercions, identity, coordinates, &mut h);
    });
    part!("proof_predicates", h, {
        hash_callable_proof_predicates(&analysis.proof_predicates, identity, coordinates, &mut h);
    });
    part!("static_applications", h, {
        hash_callable_static_applications(analysis, identity, coordinates, &mut h);
    });
    part!("sequences", h, {
        hash_sequence_literals(&analysis.sequence_literals, identity, coordinates, &mut h);
    });
    part!("tuple_constructions", h, {
        hash_tuple_constructions(&analysis.tuple_constructions, identity, coordinates, &mut h);
    });
    part!("callable_refs", h, {
        hash_callable_reference_resolutions(&analysis.callable_reference_resolutions, identity, &mut h);
    });
    part!("family_applications", h, {
        hash_family_application_resolutions(&analysis.family_applications, identity, &mut h);
    });
    part!("flow_graph", h, {
        hash_flow_graph_semantics(&analysis.flow_graph, &mut h);
    });
    part!("entry_flow", h, {
        hash_flow_summary(&analysis.entry_flow, identity, &mut h);
    });
    part!("exits", h, {
        hash_exit_facts(&analysis.exits, identity, &mut h);
    });
    part!("terminal", h, {
        analysis.internal_incidents.len().hash(&mut h);
        for incident in analysis.internal_incidents.iter() {
            hash_internal_incident_shape(incident, identity, &mut h);
        }
        if let Some(resolution) = &analysis.constructor_super_initializer {
            std::mem::discriminant(&analysis.constructor_super_initializer).hash(&mut h);
            coordinates.hash(resolution.call_range, &mut h);
            resolution.initializer.hash(&mut h);
        } else {
            analysis.constructor_super_initializer.hash(&mut h);
        }
        hash_callable_analysis_status(analysis.status, &analysis.internal_incidents, identity, &mut h);
        hash_return_contract_validation(analysis.return_validation, &mut h);
    });
    output
}

fn hash_callable_static_applications(
    analysis: &CallableAnalysis,
    identity: &PortableIdentity<'_>,
    coordinates: BodyCoordinateFingerprint,
    hasher: &mut impl Hasher,
) {
    // Preserve existing empty-table body fingerprints. Nonempty evidence is
    // source-only until a corresponding portable owner table is introduced.
    if analysis.static_applications.is_empty() {
        return;
    }
    "callable-static-applications-v1".hash(hasher);
    analysis.static_applications.len().hash(hasher);
    for (expression, application) in analysis.static_applications.iter() {
        expression.hash(hasher);
        application.target.hash(hasher);
        hash_static_definition_signature(&application.signature, identity, hasher);
        application.arguments.len().hash(hasher);
        for argument in application.arguments.iter() {
            use crate::static_definition::CheckedStaticApplicationArgument as A;
            match argument {
                A::Kinded { parameter_index, term } => {
                    0u8.hash(hasher);
                    parameter_index.hash(hasher);
                    identity.hash_ty(*term, hasher);
                }
                A::KindedExpression { parameter_index, expression } => {
                    1u8.hash(hasher);
                    parameter_index.hash(hasher);
                    expression.hash(hasher);
                }
                A::Value { parameter_index, expression } => {
                    2u8.hash(hasher);
                    parameter_index.hash(hasher);
                    expression.hash(hasher);
                }
            }
        }
        coordinates.hash(application.source_range, hasher);
    }
}

fn hash_callable_proof_predicates(
    predicates: &crate::checker::proof_predicate::ProofPredicateResolutionIndex,
    identity: &PortableIdentity<'_>,
    coordinates: BodyCoordinateFingerprint,
    hasher: &mut impl Hasher,
) {
    predicates.len().hash(hasher);
    for (expression, predicate) in predicates {
        expression.hash(hasher);
        predicate.expression.hash(hasher);
        coordinates.redundant_range(predicate.range, hasher);
        match &predicate.goal {
            crate::checker::proof_predicate::ProofPredicateGoal::Equivalent { left, right } => {
                0u8.hash(hasher);
                identity.ty(*left).hash(hasher);
                identity.ty(*right).hash(hasher);
            }
            crate::checker::proof_predicate::ProofPredicateGoal::Subtype { lower, upper } => {
                1u8.hash(hasher);
                identity.ty(*lower).hash(hasher);
                identity.ty(*upper).hash(hasher);
            }
            crate::checker::proof_predicate::ProofPredicateGoal::Conforms { key } => {
                2u8.hash(hasher);
                identity.generic_conformance_key(key).hash(hasher);
            }
        }
        identity.ty(predicate.result_type).hash(hasher);
    }
}

/// Hashes the semantic content of one expression analysis.
///
/// Destructured exhaustively: a new `ExpressionAnalysis` field fails the build
/// until it is hashed or deliberately excluded below.
fn hash_expression_analysis(
    expression_id: &crate::identity::ExpressionId,
    expression: &crate::checker::analysis::ExpressionAnalysis,
    incidents: &[InternalSemanticIncident],
    identity: &PortableIdentity<'_>,
    coordinates: BodyCoordinateFingerprint,
    hasher: &mut impl Hasher,
) {
    let crate::checker::analysis::ExpressionAnalysis {
        // The key already carries the id; source ranges are incidental.
        id: _,
        range: _,
        // Parser-local interpolation IDs are attachment metadata and are
        // reconstructed from the current AST; they do not change semantic
        // products or cross artifact boundaries.
        interpolation_site: _,
        bottom_intrinsic,
        bilateral_dispatch,
        knowledge,
        callable,
        call_specialization,
        checked_case_call_transfer,
        conditional_dispatch,
        conditional_capability,
        alternate_conditional_capability,
        trait_dispatch,
        case_trait_dispatch,
        checked_case_operator,
        trait_dispatch_candidates,
        contextual_realization,
        denotation,
        status,
        causal_invalidity,
        // Explanation and call-resolution ids are snapshot-local arena
        // ordinals: presentation, not meaning.
        explanation: _,
        call: _,
        binding_read_safety,
        binding_read,
        binding_write,
        call_boundary,
        caller_surface,
        actual_scalar_arguments,
        checked_pack_arguments,
        tuple_at_source_observation,
    } = expression;
    expression_id.hash(hasher);
    hash_call_boundary(call_boundary.as_ref(), identity, hasher);
    caller_surface.map(|surface| identity.ty(surface)).hash(hasher);
    if let Some(shape) = actual_scalar_arguments {
        "actual-scalar-arguments-v1".hash(hasher);
        shape.target.hash(hasher);
        shape.contributions.len().hash(hasher);
        for slot in shape.contributions.iter() {
            slot.producer.local.hash(hasher);
            slot.label.hash(hasher);
            slot.ty.map(|ty| identity.ty(ty)).hash(hasher);
        }
    }
    if let Some(shape) = checked_pack_arguments {
        "checked-pack-arguments-v1".hash(hasher);
        shape.target.hash(hasher);
        shape.contributions.len().hash(hasher);
        for slot in &shape.contributions {
            slot.producer.local.hash(hasher);
            slot.kind.hash(hasher);
            use crate::caller_contract::CheckedPackProducerProof as P;
            // Keep the original V73 identity for bare lexical contributions.
            if let Some(proof) = &slot.proof {
                "checked-pack-producer-v1".hash(hasher);
                match proof {
                    P::Literal(literal) => {
                        0u8.hash(hasher);
                        literal.hash(hasher);
                    }
                    P::LocalAlias { initializer } => {
                        2u8.hash(hasher);
                        initializer.local.hash(hasher);
                    }
                    P::Projection { root, steps } => {
                        1u8.hash(hasher);
                        root.local.hash(hasher);
                        steps.len().hash(hasher);
                        for step in steps {
                            step.expression.local.hash(hasher);
                            step.kind.hash(hasher);
                        }
                    }
                }
            }
        }
    }
    bottom_intrinsic.hash(hasher);
    hash_bilateral_dispatch(bilateral_dispatch.as_deref(), identity, hasher);
    hash_type_knowledge(knowledge, false, identity, hasher);
    callable.hash(hasher);
    hash_call_specialization(call_specialization.as_ref(), identity, hasher);
    if let Some(observation) = tuple_at_source_observation {
        use crate::core_surface::tuple_calls::{TupleAtKeyOrigin as O, TupleAtSourceKey as K};
        use crate::types::tuple_calculus::{Observation, Presence};
        // Absence preserves the pre-V61 fingerprint stream. Only a real
        // semantic observation adds this domain-separated contribution.
        "checked-tuple-at-v1".hash(hasher);
        if observation.requires_executable_result() {
            "mandatory-tuple-at-result-v1".hash(hasher);
        }
        observation.call().local.hash(hasher);
        observation.receiver_expression().local.hash(hasher);
        observation.key_expression().local.hash(hasher);
        observation.contract().callable().hash(hasher);
        (observation.contract().operation() as u8).hash(hasher);
        observation.contract().declaration_revision().hash(hasher);
        if let Some(origin) = observation.contract().option_origin() {
            identity.ty(origin).hash(hasher);
        }
        identity.ty(observation.receiver()).hash(hasher);
        observation.key_term().map(|term| identity.ty(term)).hash(hasher);
        match observation.key() {
            K::Exact { value, origin } => {
                0u8.hash(hasher);
                value.hash(hasher);
                match origin {
                    O::Literal => 0u8.hash(hasher),
                    O::SignedLiteral(callable) => {
                        1u8.hash(hasher);
                        callable.hash(hasher);
                    }
                    O::StaticTerm(term) => {
                        2u8.hash(hasher);
                        identity.ty(*term).hash(hasher);
                    }
                    O::ModuleConstant(id) => {
                        3u8.hash(hasher);
                        id.hash(hasher);
                    }
                }
            }
            K::Dependent(term) => {
                1u8.hash(hasher);
                identity.ty(*term).hash(hasher);
            }
            K::Runtime => 2u8.hash(hasher),
            K::UnavailableStatic => 3u8.hash(hasher),
            K::ExactSymbol { value, origin } => {
                4u8.hash(hasher);
                value.hash(hasher);
                match origin {
                    O::Literal => 0u8.hash(hasher),
                    O::ModuleConstant(id) => {
                        1u8.hash(hasher);
                        id.hash(hasher);
                    }
                    O::SignedLiteral(callable) => {
                        2u8.hash(hasher);
                        callable.hash(hasher);
                    }
                    O::StaticTerm(term) => {
                        3u8.hash(hasher);
                        identity.ty(*term).hash(hasher);
                    }
                }
            }
            K::RangeConstant {
                id,
                value,
                lower_term,
                upper_term,
            } => {
                6u8.hash(hasher);
                id.hash(hasher);
                value.hash(hasher);
                lower_term.map(|term| identity.ty(term)).hash(hasher);
                upper_term.map(|term| identity.ty(term)).hash(hasher);
            }
            K::ExactRange { lower, upper, inclusive } => {
                5u8.hash(hasher);
                inclusive.hash(hasher);
                for endpoint in [lower.as_ref(), upper.as_ref()] {
                    match endpoint {
                        None => 0u8.hash(hasher),
                        Some(ep) => {
                            1u8.hash(hasher);
                            ep.value.hash(hasher);
                            identity.ty(ep.term).hash(hasher);
                            match &ep.origin {
                                O::Literal => 0u8.hash(hasher),
                                O::SignedLiteral(callable) => {
                                    1u8.hash(hasher);
                                    callable.hash(hasher);
                                }
                                O::StaticTerm(term) => {
                                    2u8.hash(hasher);
                                    identity.ty(*term).hash(hasher);
                                }
                                O::ModuleConstant(id) => {
                                    3u8.hash(hasher);
                                    id.hash(hasher);
                                }
                            }
                        }
                    }
                }
            }
        }
        match observation.observed_result() {
            None => 0u8.hash(hasher),
            Some(Observation::Uninhabited) => 1u8.hash(hasher),
            Some(Observation::Symbolic) => 2u8.hash(hasher),
            Some(Observation::Resolved(crate::core_surface::tuple_calls::TupleObservedResult::Lookup(result))) => {
                3u8.hash(hasher);
                identity.ty(result.payload()).hash(hasher);
                identity.ty(result.result()).hash(hasher);
                match result.presence() {
                    Presence::Guaranteed => 0u8,
                    Presence::Conditional => 1,
                    Presence::Impossible => 2,
                }
                .hash(hasher);
                result
                    .slot()
                    .map(|slot| (matches!(slot.lane, crate::types::store::TupleLane::Labeled), slot.index))
                    .hash(hasher);
            }
            Some(Observation::Resolved(crate::core_surface::tuple_calls::TupleObservedResult::Slice(slice))) => {
                4u8.hash(hasher);
                identity.ty(slice.result()).hash(hasher);
            }
        }
        observation
            .symbolic_result()
            .map(|symbolic| {
                (
                    identity.ty(symbolic.key_term()),
                    identity.ty(symbolic.payload()),
                    identity.ty(symbolic.result()),
                )
            })
            .hash(hasher);
    }
    hash_checked_case_call_transfer(checked_case_call_transfer.as_ref(), identity, hasher);
    conditional_dispatch.hash(hasher);
    hash_conditional_selected_call_capability(conditional_capability.as_ref(), identity, hasher);
    hash_conditional_selected_call_capability(alternate_conditional_capability.as_ref(), identity, hasher);
    hash_trait_dispatch_site(trait_dispatch.as_ref(), identity, hasher);
    hash_case_trait_dispatch(case_trait_dispatch.as_deref(), identity, hasher);
    checked_case_operator.hash(hasher);
    hash_contextual_realization(contextual_realization.as_deref(), identity, coordinates, hasher);
    match trait_dispatch_candidates.as_deref() {
        None => hash_option_u64_sequence(false, 0, std::iter::empty::<u64>(), hasher),
        Some(candidates) => hash_option_u64_sequence(
            true,
            candidates.len(),
            candidates.iter().map(|candidate| {
                let mut candidate_hasher = StableHasher::new();
                identity.trait_ref(&candidate.exact_trait_ref).hash(&mut candidate_hasher);
                candidate.requirement.hash(&mut candidate_hasher);
                candidate.source_head.hash(&mut candidate_hasher);
                candidate.evidence_fingerprint.raw().hash(&mut candidate_hasher);
                hash_requirement_selection(&candidate.selection, identity, &mut candidate_hasher);
                candidate_hasher.finish()
            }),
            hasher,
        ),
    }
    hash_denotation(denotation, identity, hasher);
    hash_analysis_status(status, incidents, identity, hasher);
    hash_causal_invalidity(*causal_invalidity, hasher);
    binding_read_safety.hash(hasher);
    binding_read.hash(hasher);
    binding_write.hash(hasher);
}

/// Hashes the semantic content of one binding state (destructured exhaustively).
fn hash_binding_state(
    binding_id: &crate::identity::BindingId,
    binding: &crate::checker::analysis::BindingState,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    let crate::checker::analysis::BindingState {
        // The key already carries the id; name, parameter and range are
        // source-facing, and the explanation id is presentation.
        binding: _,
        name: _,
        parameter: _,
        range: _,
        contract,
        current,
        denotation,
        consistency,
        causal_invalidity,
        mutable,
        initialization,
        version,
        explanation: _,
    } = binding;
    binding_id.hash(hasher);
    hash_binding_contract(contract, identity, hasher);
    hash_type_knowledge(current, false, identity, hasher);
    hash_denotation(denotation, identity, hasher);
    hash_binding_consistency(consistency, identity, hasher);
    hash_causal_invalidity(*causal_invalidity, hasher);
    mutable.hash(hasher);
    initialization.hash(hasher);
    version.hash(hasher);
}

/// Hashes the callable-local proof graph; rigid kinds are digested by structure.
fn hash_callable_proof_graph(graph: &crate::types::proof::CallableProofGraph, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    graph.scopes.hash(hasher);
    graph.rigids.len().hash(hasher);
    for rigid in &graph.rigids {
        rigid.scope.hash(hasher);
        identity.kind(rigid.kind).hash(hasher);
        match &rigid.origin {
            crate::types::rigid::RigidOrigin::VariantParameter { variant, parameter } => {
                0u8.hash(hasher);
                variant.hash(hasher);
                identity.type_parameter(*parameter).hash(hasher);
            }
            crate::types::rigid::RigidOrigin::Synthetic => 1u8.hash(hasher),
        }
    }
}

fn hash_trait_dispatch_site(site: Option<&crate::trait_dispatch::TraitDispatchSite>, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    match site {
        None => 0u8.hash(hasher),
        Some(crate::trait_dispatch::TraitDispatchSite::AbstractRequirement { requirement }) => {
            1u8.hash(hasher);
            requirement.hash(hasher);
        }
        Some(crate::trait_dispatch::TraitDispatchSite::Evidenced(selection)) => {
            2u8.hash(hasher);
            hash_trait_dispatch_selection(selection, identity, hasher);
        }
        Some(crate::trait_dispatch::TraitDispatchSite::Assumed(selection)) => {
            3u8.hash(hasher);
            identity.generic_conformance_key(&selection.conformance).hash(hasher);
            selection.requirement.hash(hasher);
        }
        Some(crate::trait_dispatch::TraitDispatchSite::HeaderAssumed { coordinate, .. }) => {
            5u8.hash(hasher);
            identity.generic_conformance_key(&coordinate.header.source).hash(hasher);
            coordinate.header.constraint_index.hash(hasher);
            identity.generic_conformance_key(&coordinate.header.instantiated).hash(hasher);
            coordinate.requirement.hash(hasher);
        }
        Some(crate::trait_dispatch::TraitDispatchSite::Existential(selection)) => {
            4u8.hash(hasher);
            identity.trait_ref(&selection.trait_ref).hash(hasher);
            selection.requirement.hash(hasher);
        }
    }
}

/// Hashes durable case-local trait-operation authority using portable semantic
/// identities and callable-local expression coordinates. Expression ranges
/// are deliberately absent: they are source attachments, not authority.
fn hash_case_trait_dispatch(dispatch: Option<&crate::checker::analysis::CaseTraitDispatch>, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    let Some(dispatch) = dispatch else {
        0u8.hash(hasher);
        return;
    };

    1u8.hash(hasher);
    match dispatch.operator {
        crate::checker::analysis::CaseTraitOperator::LessThan => 0u8.hash(hasher),
        crate::checker::analysis::CaseTraitOperator::LessThanOrEqual => 1u8.hash(hasher),
        crate::checker::analysis::CaseTraitOperator::GreaterThan => 2u8.hash(hasher),
        crate::checker::analysis::CaseTraitOperator::GreaterThanOrEqual => 3u8.hash(hasher),
        crate::checker::analysis::CaseTraitOperator::Compare => 4u8.hash(hasher),
        crate::checker::analysis::CaseTraitOperator::Equal => 5u8.hash(hasher),
    }
    dispatch.match_expression.local.0.hash(hasher);
    dispatch.arm_index.hash(hasher);
    dispatch.variant.hash(hasher);
    identity.type_parameter(dispatch.constructor_parameter).hash(hasher);
    dispatch.trait_declaration.hash(hasher);
    dispatch.requirement.hash(hasher);
    dispatch.slot.hash(hasher);
    dispatch.left_expression.local.0.hash(hasher);
    dispatch.right_expression.local.0.hash(hasher);
}

/// Hashes the callable-local relation that transfers a checked case-call
/// result into an immutable binding. These coordinates affect which values a
/// case-trait operation is authorized to consume even when their types match.
fn hash_checked_case_result_bindings(
    bindings: &crate::checker::analysis::CheckedCaseResultBindingIndex,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    bindings.len().hash(hasher);
    for (binding, result) in bindings.iter() {
        binding.hash(hasher);
        result.binding.hash(hasher);
        result.producer.owner.hash(hasher);
        result.producer.local.0.hash(hasher);
        result.match_expression.owner.hash(hasher);
        result.match_expression.local.0.hash(hasher);
        result.arm_index.hash(hasher);
        result.variant.hash(hasher);
        identity.type_parameter(result.constructor_parameter).hash(hasher);
    }
}

/// Hashes checked generic-call transfer evidence. The call itself is
/// already qualified by `expression_id`; referenced expressions retain their
/// body owner so equal local ordinals from another callable cannot collide.
fn hash_checked_case_call_transfer(
    transfer: Option<&crate::checker::analysis::CheckedCaseCallTransfer>,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    let Some(transfer) = transfer else {
        0u8.hash(hasher);
        return;
    };

    1u8.hash(hasher);
    transfer.target.hash(hasher);
    identity.type_parameter(transfer.binder).hash(hasher);
    transfer.match_expression.owner.hash(hasher);
    transfer.match_expression.local.0.hash(hasher);
    transfer.arm_index.hash(hasher);
    transfer.variant.hash(hasher);
    identity.type_parameter(transfer.constructor_parameter).hash(hasher);
    transfer.argument_bindings.len().hash(hasher);
    for binding in transfer.argument_bindings.iter() {
        binding.argument_expression.owner.hash(hasher);
        binding.argument_expression.local.0.hash(hasher);
        binding.argument_index.hash(hasher);
        binding.formal_index.hash(hasher);
    }
    transfer.carrier.argument_expression.owner.hash(hasher);
    transfer.carrier.argument_expression.local.0.hash(hasher);
    transfer.carrier.argument_index.hash(hasher);
    transfer.carrier.formal_index.hash(hasher);
}

fn hash_trait_dispatch_selection(selection: &crate::trait_dispatch::TraitDispatchSelection, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    selection.source_head.hash(hasher);
    identity.ty(selection.exact_target).hash(hasher);
    identity.trait_ref(&selection.exact_trait_ref).hash(hasher);
    selection.requirement.hash(hasher);
    selection.evidence_fingerprint.raw().hash(hasher);
    hash_requirement_selection(&selection.selection, identity, hasher);
    selection.requirement_targets.len().hash(hasher);
    for (requirement, target) in &selection.requirement_targets {
        requirement.hash(hasher);
        hash_requirement_selection(target, identity, hasher);
    }
}

/// Hashes the generic arguments and conformance sources selected for a call
/// site. Lowering projects this product and never re-solves it.
fn hash_call_specialization(specialization: Option<&crate::checker::analysis::CallSpecialization>, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    let Some(specialization) = specialization else {
        0u8.hash(hasher);
        return;
    };
    1u8.hash(hasher);
    specialization.callable.hash(hasher);
    sequence(
        specialization
            .bindings
            .iter()
            .map(|(parameter, argument)| keyed(&identity.type_parameter(*parameter), identity.static_argument(argument))),
    )
    .hash(hasher);
    specialization.conformances.len().hash(hasher);
    for binding in specialization.conformances.iter() {
        identity.generic_conformance_key(&binding.callee_conformance).hash(hasher);
        match &binding.source {
            crate::checker::analysis::GenericCallConformanceSource::Exact { evidence } => {
                0u8.hash(hasher);
                evidence.source_head.hash(hasher);
                evidence.fingerprint.raw().hash(hasher);
            }
            crate::checker::analysis::GenericCallConformanceSource::Forwarded { caller_conformance } => {
                1u8.hash(hasher);
                identity.generic_conformance_key(caller_conformance).hash(hasher);
            }
            crate::checker::analysis::GenericCallConformanceSource::Derived { evidence } => {
                2u8.hash(hasher);
                if let Some(exact_source) = evidence.exact_source() {
                    exact_source.source_head.hash(hasher);
                    exact_source.fingerprint.raw().hash(hasher);
                } else {
                    0u8.hash(hasher);
                }
            }
            crate::checker::analysis::GenericCallConformanceSource::CompilerDerived { evidence } => {
                3u8.hash(hasher);
                evidence.kind.hash(hasher);
            }
        }
    }
}

fn hash_associated_resolutions(resolutions: &crate::checker::associated::AssociatedResolutionIndex, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    resolutions.len().hash(hasher);
    for (expression, resolution) in resolutions.iter() {
        expression.hash(hasher);
        hash_associated_resolution(resolution, identity, hasher);
    }
}

fn hash_associated_resolution(resolution: &crate::checker::associated::AssociatedResolution, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    use crate::checker::associated::AssociatedResolutionKind;

    identity.ty(resolution.owner_form).hash(hasher);
    resolution.lookup_owner.hash(hasher);
    resolution.family.hash(hasher);
    match &resolution.kind {
        AssociatedResolutionKind::ExactValue { member, value_type } => {
            0u8.hash(hasher);
            member.hash(hasher);
            identity.ty(*value_type).hash(hasher);
        }
        AssociatedResolutionKind::VariantSlotRead { field, value_type } => {
            9u8.hash(hasher);
            field.hash(hasher);
            identity.ty(*value_type).hash(hasher);
        }
        AssociatedResolutionKind::TupleProjection { slot, value_type, .. } => {
            10u8.hash(hasher);
            matches!(slot.lane, crate::types::store::TupleLane::Labeled).hash(hasher);
            slot.index.hash(hasher);
            identity.ty(*value_type).hash(hasher);
        }
        AssociatedResolutionKind::DataExpansionField { logical_index, value_type } => {
            1u8.hash(hasher);
            logical_index.hash(hasher);
            identity.ty(*value_type).hash(hasher);
        }
        AssociatedResolutionKind::ExactCallable { member, target, callable_type } => {
            2u8.hash(hasher);
            member.hash(hasher);
            target.hash(hasher);
            identity.ty(*callable_type).hash(hasher);
        }
        AssociatedResolutionKind::Family { family_type, members } => {
            3u8.hash(hasher);
            identity.ty(*family_type).hash(hasher);
            members.len().hash(hasher);
            for member in members.iter() {
                hash_specialized_associated_member(member, identity, hasher);
            }
        }
        AssociatedResolutionKind::StaticInvoke {
            member,
            target,
            result_type,
            argument_mapping,
        } => {
            4u8.hash(hasher);
            member.hash(hasher);
            target.hash(hasher);
            identity.ty(*result_type).hash(hasher);
            argument_mapping.hash(hasher);
        }
        AssociatedResolutionKind::StaticDomain { member, domain } => {
            5u8.hash(hasher);
            member.hash(hasher);
            identity.static_domain(*domain).hash(hasher);
        }
        AssociatedResolutionKind::StaticTerm { domain, case, term } => {
            6u8.hash(hasher);
            identity.static_domain(*domain).hash(hasher);
            case.hash(hasher);
            identity.ty(*term).hash(hasher);
        }
        AssociatedResolutionKind::DynamicInvoke { candidates, result_type } => {
            7u8.hash(hasher);
            candidates.len().hash(hasher);
            for candidate in candidates.iter() {
                hash_specialized_associated_member(candidate, identity, hasher);
            }
            result_type.map(|result| identity.ty(result)).hash(hasher);
        }
        AssociatedResolutionKind::CallKeySelector { parameter, value_type } => {
            8u8.hash(hasher);
            identity.type_parameter(*parameter).hash(hasher);
            identity.ty(*value_type).hash(hasher);
        }
    }
}

fn hash_specialized_associated_member(
    member: &crate::checker::associated::SpecializedAssociatedMember,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    member.member.hash(hasher);
    member.operation.hash(hasher);
    identity.ty(member.value_type).hash(hasher);
    member.target.hash(hasher);
}

fn hash_family_application_resolutions(
    resolutions: &crate::checker::associated::FamilyApplicationResolutionIndex,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    resolutions.len().hash(hasher);
    for (expression, resolution) in resolutions.iter() {
        expression.hash(hasher);
        hash_family_application_resolution(resolution, identity, hasher);
    }
}

fn hash_family_application_resolution(
    resolution: &crate::checker::associated::FamilyApplicationResolution,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    use crate::checker::associated::{FamilyApplicationKind, FamilyApplicationSelection};

    identity.ty(resolution.family_type).hash(hasher);
    resolution.selector.hash(hasher);
    match resolution.kind {
        FamilyApplicationKind::Associated => 0u8.hash(hasher),
        FamilyApplicationKind::Behavioral => 1u8.hash(hasher),
    }
    match &resolution.selection {
        FamilyApplicationSelection::Static {
            operation,
            target,
            callable_type,
            result_type,
        } => {
            0u8.hash(hasher);
            operation.hash(hasher);
            target.hash(hasher);
            identity.ty(*callable_type).hash(hasher);
            identity.ty(*result_type).hash(hasher);
        }
        FamilyApplicationSelection::Dynamic { candidates, result_type } => {
            1u8.hash(hasher);
            candidates.len().hash(hasher);
            for candidate in candidates.iter() {
                candidate.operation.hash(hasher);
                candidate.target.hash(hasher);
                identity.ty(candidate.callable_type).hash(hasher);
            }
            result_type.map(|result| identity.ty(result)).hash(hasher);
        }
    }
}

fn hash_callable_reference_resolutions(
    resolutions: &crate::checker::associated::CallableReferenceResolutionIndex,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    use crate::checker::associated::CallableReferenceResolutionKind;

    resolutions.len().hash(hasher);
    for (expression, resolution) in resolutions.iter() {
        expression.hash(hasher);
        match &resolution.kind {
            CallableReferenceResolutionKind::BoundFamily { family_type, spec, members } => {
                0u8.hash(hasher);
                identity.ty(*family_type).hash(hasher);
                spec.hash(hasher);
                members.len().hash(hasher);
                for member in members.iter() {
                    member.operation.hash(hasher);
                    member.member_kind.hash(hasher);
                    member.target.hash(hasher);
                    identity.ty(member.callable_type).hash(hasher);
                    member.conditional.hash(hasher);
                    hash_conditional_selected_call_capability(member.conditional_capability.as_ref(), identity, hasher);
                    hash_trait_dispatch_site(member.trait_dispatch.as_ref(), identity, hasher);
                }
            }
            CallableReferenceResolutionKind::Associated(associated) => {
                1u8.hash(hasher);
                hash_associated_resolution(associated, identity, hasher);
            }
            CallableReferenceResolutionKind::UnboundFamily {
                receiver_type,
                protocol_type,
                callable_type,
                spec,
                members,
            } => {
                2u8.hash(hasher);
                identity.ty(*receiver_type).hash(hasher);
                identity.ty(*protocol_type).hash(hasher);
                callable_type.map(|ty| identity.ty(ty)).hash(hasher);
                spec.hash(hasher);
                members.len().hash(hasher);
                for member in members.iter() {
                    member.operation.hash(hasher);
                    member.member_kind.hash(hasher);
                    member.target.hash(hasher);
                    identity.ty(member.callable_type).hash(hasher);
                    member.conditional.hash(hasher);
                    hash_conditional_selected_call_capability(member.conditional_capability.as_ref(), identity, hasher);
                    hash_trait_dispatch_site(member.trait_dispatch.as_ref(), identity, hasher);
                }
            }
        }
    }
}

fn hash_contextual_realization(
    realization: Option<&crate::checker::ContextualRealization>,
    identity: &PortableIdentity<'_>,
    coordinates: BodyCoordinateFingerprint,
    hasher: &mut impl Hasher,
) {
    let Some(realization) = realization else {
        0u8.hash(hasher);
        return;
    };
    1u8.hash(hasher);
    realization.source_expression.hash(hasher);
    coordinates.redundant_range(realization.source_range, hasher);
    identity.ty(realization.source_type).hash(hasher);
    identity.ty(realization.target_type).hash(hasher);
    match &realization.operation {
        crate::checker::ContextualRealizationOperation::Basis {
            basis_type,
            axis,
            coefficient,
            evaluation,
        } => {
            0u8.hash(hasher);
            identity.ty(*basis_type).hash(hasher);
            axis.hash(hasher);
            match evaluation {
                crate::checker::RealizationEvaluationPlan::LiteralCoefficientThenAxis => 0u8.hash(hasher),
                crate::checker::RealizationEvaluationPlan::MultiplicativeIdentityThenSourceBasis => 1u8.hash(hasher),
                crate::checker::RealizationEvaluationPlan::SourceOperands {
                    first,
                    second,
                    coefficient,
                    basis,
                } => {
                    2u8.hash(hasher);
                    first.hash(hasher);
                    second.hash(hasher);
                    coefficient.hash(hasher);
                    basis.hash(hasher);
                }
            }
            match coefficient {
                crate::checker::RealizationCoefficientSource::One { scalar_type, one } => {
                    0u8.hash(hasher);
                    identity.ty(*scalar_type).hash(hasher);
                    hash_realization_capability_selection(one, identity, hasher);
                }
                crate::checker::RealizationCoefficientSource::IntegerLiteral { digits, radix } => {
                    1u8.hash(hasher);
                    digits.hash(hasher);
                    radix.hash(hasher);
                }
                crate::checker::RealizationCoefficientSource::FloatLiteral { bits } => {
                    2u8.hash(hasher);
                    bits.hash(hasher);
                }
                crate::checker::RealizationCoefficientSource::Expression { expression, scalar_type } => {
                    3u8.hash(hasher);
                    expression.hash(hasher);
                    identity.ty(*scalar_type).hash(hasher);
                }
            }
        }
        crate::checker::ContextualRealizationOperation::RealEmbedding { value, scalar_type } => {
            1u8.hash(hasher);
            value.hash(hasher);
            identity.ty(*scalar_type).hash(hasher);
        }
    }
    hash_realization_capability_selection(&realization.realization, identity, hasher);
}

fn hash_realization_capability_selection(
    selection: &crate::checker::RealizationCapabilitySelection,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    match selection {
        crate::checker::RealizationCapabilitySelection::Evidenced(selection) => {
            0u8.hash(hasher);
            hash_trait_dispatch_site(Some(&crate::trait_dispatch::TraitDispatchSite::Evidenced(selection.clone())), identity, hasher);
        }
        crate::checker::RealizationCapabilitySelection::Assumed(selection) => {
            1u8.hash(hasher);
            identity.generic_conformance_key(&selection.conformance).hash(hasher);
            selection.requirement.hash(hasher);
            hash_callable_semantic_signature_portable(&selection.signature, false, identity, hasher);
        }
    }
}

fn hash_requirement_selection(selection: &crate::impls::RequirementSelectionTemplate, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    match selection {
        crate::impls::RequirementSelectionTemplate::ConformanceCallable { callable } => {
            0u8.hash(hasher);
            callable.hash(hasher);
        }
        crate::impls::RequirementSelectionTemplate::InherentCallable {
            callable,
            conditional_impl,
            applicability,
        } => {
            1u8.hash(hasher);
            callable.hash(hasher);
            conditional_impl.hash(hasher);
            applicability
                .as_ref()
                .map(|specialization| identity.inherent_specialization(specialization))
                .hash(hasher);
        }
        crate::impls::RequirementSelectionTemplate::ConditionalInherent { candidate, pending, fallback } => {
            2u8.hash(hasher);
            candidate.callable.hash(hasher);
            candidate.owner.hash(hasher);
            candidate.conditional_impl.hash(hasher);
            candidate
                .applicability
                .as_ref()
                .map(|specialization| identity.inherent_specialization(specialization))
                .hash(hasher);
            // The retained terminal state is an intermediate proof carrier;
            // the selected conditional specialization/fallback identities
            // below are the published semantic meaning.
            std::mem::discriminant(pending).hash(hasher);
            fallback
                .as_deref()
                .map(|selection| {
                    let mut nested = StableHasher::new();
                    hash_requirement_selection(selection, identity, &mut nested);
                    nested.finish()
                })
                .hash(hasher);
        }
        crate::impls::RequirementSelectionTemplate::DataComponent { component, specialized_type } => {
            3u8.hash(hasher);
            component.hash(hasher);
            identity.ty(*specialized_type).hash(hasher);
        }
        crate::impls::RequirementSelectionTemplate::TraitDefault { callable } => {
            4u8.hash(hasher);
            callable.hash(hasher);
        }
    }
}

fn hash_match_resolutions<R: Hash, S: Hash, K: Hash>(
    resolutions: &crate::match_semantics::MatchResolutionIndex<R, S, K>,
    identity: &PortableIdentity<'_>,
    coordinates: BodyCoordinateFingerprint,
    hasher: &mut impl Hasher,
) {
    resolutions.len().hash(hasher);
    for (expr_id, resolution) in resolutions.iter() {
        expr_id.hash(hasher);
        hash_match_resolution(resolution, identity, coordinates, hasher);
    }
}

fn hash_match_resolution<R: Hash, S: Hash, K: Hash>(
    res: &crate::match_semantics::MatchResolution<R, S, K>,
    identity: &PortableIdentity<'_>,
    coordinates: BodyCoordinateFingerprint,
    hasher: &mut impl Hasher,
) {
    res.expression.hash(hasher);
    res.scrutinee_expression.hash(hasher);
    hash_type_knowledge(&res.scrutinee, false, identity, hasher);
    hash_pattern_space_summary(&res.initial_space, identity, hasher);
    res.arms.len().hash(hasher);
    for arm in res.arms.iter() {
        hash_match_arm_resolution(arm, identity, coordinates, hasher);
    }
    hash_type_knowledge(&res.result, false, identity, hasher);
    hash_exhaustiveness_result(&res.exhaustiveness, identity, hasher);
}

fn hash_match_arm_resolution<R: Hash, S: Hash, K: Hash>(
    arm: &crate::match_semantics::MatchArmResolution<R, S, K>,
    identity: &PortableIdentity<'_>,
    coordinates: BodyCoordinateFingerprint,
    hasher: &mut impl Hasher,
) {
    arm.arm_index.hash(hasher);
    hash_pattern_resolution(&arm.pattern, identity, hasher);
    hash_pattern_space_summary(&arm.reachable_space, identity, hasher);
    hash_pattern_space_summary(&arm.residual_after, identity, hasher);
    arm.bindings.len().hash(hasher);
    for b in arm.bindings.iter() {
        b.binding.hash(hasher);
        b.name.hash(hasher);
        hash_type_knowledge(&b.knowledge, false, identity, hasher);
        // Frozen local types name rigids by proof ordinal, so this stays
        // alpha-invariant while distinguishing independent from shared rigids.
        b.local_type.as_ref().map(|local| identity.local_type(local)).hash(hasher);
        coordinates.redundant_range(b.source, hasher);
    }
    hash_branch_proof_environment(&arm.proof, identity, hasher);
    match arm.usefulness {
        crate::match_semantics::PatternUsefulness::Useful => 0u8.hash(hasher),
        crate::match_semantics::PatternUsefulness::Redundant => 1u8.hash(hasher),
        crate::match_semantics::PatternUsefulness::Impossible => 2u8.hash(hasher),
    }
    hash_type_knowledge(&arm.branch_result, false, identity, hasher);
}

fn hash_pattern_site_resolutions<R: Hash, S: Hash, K: Hash>(
    resolutions: &crate::match_semantics::PatternSiteResolutionIndex<R, S, K>,
    identity: &PortableIdentity<'_>,
    coordinates: BodyCoordinateFingerprint,
    hasher: &mut impl Hasher,
) {
    resolutions.len().hash(hasher);
    for (key, resolution) in resolutions.iter() {
        match key.kind {
            crate::match_semantics::PatternSiteKind::IfLet => 0u8.hash(hasher),
            crate::match_semantics::PatternSiteKind::WhileLet => 1u8.hash(hasher),
            crate::match_semantics::PatternSiteKind::ForLane => 2u8.hash(hasher),
            crate::match_semantics::PatternSiteKind::Declaration => 3u8.hash(hasher),
        }
        coordinates.hash(key.range, hasher);
        hash_pattern_site_resolution(resolution, identity, coordinates, hasher);
    }
}

fn hash_pattern_site_resolution<R: Hash, S: Hash, K: Hash>(
    res: &crate::match_semantics::PatternSiteResolution<R, S, K>,
    identity: &PortableIdentity<'_>,
    coordinates: BodyCoordinateFingerprint,
    hasher: &mut impl Hasher,
) {
    match res.kind {
        crate::match_semantics::PatternSiteKind::IfLet => 0u8.hash(hasher),
        crate::match_semantics::PatternSiteKind::WhileLet => 1u8.hash(hasher),
        crate::match_semantics::PatternSiteKind::ForLane => 2u8.hash(hasher),
        crate::match_semantics::PatternSiteKind::Declaration => 3u8.hash(hasher),
    }
    coordinates.hash(res.range, hasher);
    hash_type_knowledge(&res.subject, false, identity, hasher);
    hash_pattern_resolution(&res.pattern, identity, hasher);
    res.bindings.len().hash(hasher);
    for b in res.bindings.iter() {
        b.binding.hash(hasher);
        b.name.hash(hasher);
        hash_type_knowledge(&b.knowledge, false, identity, hasher);
        // Frozen local types name rigids by proof ordinal, so this stays
        // alpha-invariant while distinguishing independent from shared rigids.
        b.local_type.as_ref().map(|local| identity.local_type(local)).hash(hasher);
        coordinates.redundant_range(b.source, hasher);
    }
    match res.usefulness {
        crate::match_semantics::PatternUsefulness::Useful => 0u8.hash(hasher),
        crate::match_semantics::PatternUsefulness::Redundant => 1u8.hash(hasher),
        crate::match_semantics::PatternUsefulness::Impossible => 2u8.hash(hasher),
    }
}

fn hash_pattern_resolution<R: Hash, S: Hash, K: Hash>(
    pat: &crate::match_semantics::PatternResolution<R, S, K>,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    match pat {
        crate::match_semantics::PatternResolution::Wildcard => 0u8.hash(hasher),
        crate::match_semantics::PatternResolution::Binding { binding, name, knowledge } => {
            1u8.hash(hasher);
            binding.hash(hasher);
            name.hash(hasher);
            hash_type_knowledge(knowledge, false, identity, hasher);
        }
        crate::match_semantics::PatternResolution::TypeTest(pattern) => {
            10u8.hash(hasher);
            match pattern.target {
                crate::checker::type_test::CheckedMembershipTarget::StaticType(ty) => {
                    0u8.hash(hasher);
                    identity.ty(ty).hash(hasher);
                }
                crate::checker::type_test::CheckedMembershipTarget::RuntimeBinding {
                    binding,
                    carrier_type,
                    upper_bound,
                } => {
                    1u8.hash(hasher);
                    binding.hash(hasher);
                    identity.ty(carrier_type).hash(hasher);
                    identity.ty(upper_bound).hash(hasher);
                }
            }
            pattern.subject_type.map(|ty| identity.ty(ty)).hash(hasher);
            hash_type_knowledge(&pattern.narrowed_subject, false, identity, hasher);
            match &pattern.classification {
                Ok(classification) => {
                    0u8.hash(hasher);
                    hash_type_test_classification(classification, identity, hasher);
                }
                Err(reason) => {
                    1u8.hash(hasher);
                    hash_block_reason(reason, hasher);
                }
            }
            hash_pattern_resolution(&pattern.inner, identity, hasher);
        }
        crate::match_semantics::PatternResolution::Variant(v) => {
            2u8.hash(hasher);
            v.owner.hash(hasher);
            v.family.hash(hasher);
            v.owner_candidates.len().hash(hasher);
            for owner in v.owner_candidates.iter() {
                owner.hash(hasher);
            }
            match &v.selector {
                crate::match_semantics::VariantSelectorConstraint::Exact(sel) => {
                    0u8.hash(hasher);
                    sel.hash(hasher);
                }
                crate::match_semantics::VariantSelectorConstraint::Pattern(pat) => {
                    1u8.hash(hasher);
                    pat.hash(hasher);
                }
                crate::match_semantics::VariantSelectorConstraint::WholeFamily => 2u8.hash(hasher),
            }
            v.candidates.len().hash(hasher);
            for c in v.candidates.iter() {
                c.variant.hash(hasher);
                identity.ty(c.exact_case).hash(hasher);
                // Published occurrences use owner-relative frozen proof ordinals.
                match &c.case_instantiation {
                    None => 0u8.hash(hasher),
                    Some(case) => {
                        1u8.hash(hasher);
                        case.variant.hash(hasher);
                        case.scope.hash(hasher);
                        unordered(case.local_rigids.iter().map(|(parameter, rigid)| {
                            let mut item = StableHasher::new();
                            identity.type_parameter(*parameter).hash(&mut item);
                            rigid.hash(&mut item);
                            item.finish()
                        }))
                        .hash(hasher);
                        case.payload_types.len().hash(hasher);
                        for payload in &case.payload_types {
                            identity.local_type(payload).hash(hasher);
                        }
                        identity.local_type(&case.result_type).hash(hasher);
                        unordered(case.constraints.iter().map(|constraint| identity.local_constraint(constraint))).hash(hasher);
                    }
                }
                c.fields.len().hash(hasher);
                for f in c.fields.iter() {
                    f.field.hash(hasher);
                    hash_type_knowledge(&f.field_type, false, identity, hasher);
                    f.local_type.as_ref().map(|local| identity.local_type(local)).hash(hasher);
                    hash_pattern_resolution(&f.child, identity, hasher);
                }
                hash_branch_proof_environment(&c.proof, identity, hasher);
            }
        }
        crate::match_semantics::PatternResolution::Or(or_pat) => {
            3u8.hash(hasher);
            or_pat.alternatives.len().hash(hasher);
            for alt in or_pat.alternatives.iter() {
                alt.usefulness.hash(hasher);
                hash_pattern_resolution(&alt.pattern, identity, hasher);
            }
        }
        crate::match_semantics::PatternResolution::Product(product) => {
            9u8.hash(hasher);
            product.owner.hash(hasher);
            identity.ty(product.ty).hash(hasher);
            product.has_rest.hash(hasher);
            product.blocked.is_some().hash(hasher);
            if let Some(reason) = &product.blocked {
                hash_block_reason(reason, hasher);
            }
            product.fields.len().hash(hasher);
            for field in product.fields.iter() {
                field.component.hash(hasher);
                field.coordinate.hash(hasher);
                identity.ty(field.ty).hash(hasher);
                hash_pattern_resolution(&field.child, identity, hasher);
            }
        }
        crate::match_semantics::PatternResolution::Tuple(tuple) => {
            4u8.hash(hasher);
            tuple.positional.len().hash(hasher);
            for e in tuple.positional.iter() {
                e.index.hash(hasher);
                e.component_index.hash(hasher);
                hash_pattern_resolution(&e.child, identity, hasher);
            }
            match &tuple.positional_rest {
                None => 0u8.hash(hasher),
                Some(crate::match_semantics::TupleRestResolution::Discard) => 1u8.hash(hasher),
                Some(crate::match_semantics::TupleRestResolution::Capture { remainder_type, pattern }) => {
                    2u8.hash(hasher);
                    hash_type_knowledge(remainder_type, false, identity, hasher);
                    hash_pattern_resolution(pattern, identity, hasher);
                }
            }
            tuple.labeled.len().hash(hasher);
            for e in tuple.labeled.iter() {
                e.labeled_index.hash(hasher);
                e.label.hash(hasher);
                e.component_index.hash(hasher);
                hash_pattern_resolution(&e.child, identity, hasher);
            }
            match &tuple.labeled_rest {
                None => 0u8.hash(hasher),
                Some(crate::match_semantics::TupleRestResolution::Discard) => 1u8.hash(hasher),
                Some(crate::match_semantics::TupleRestResolution::Capture { remainder_type, pattern }) => {
                    2u8.hash(hasher);
                    hash_type_knowledge(remainder_type, false, identity, hasher);
                    hash_pattern_resolution(pattern, identity, hasher);
                }
            }
            match &tuple.complete_rest {
                None => 0u8.hash(hasher),
                Some(crate::match_semantics::TupleRestResolution::Discard) => 1u8.hash(hasher),
                Some(crate::match_semantics::TupleRestResolution::Capture { remainder_type, pattern }) => {
                    2u8.hash(hasher);
                    hash_type_knowledge(remainder_type, false, identity, hasher);
                    hash_pattern_resolution(pattern, identity, hasher);
                }
            }
        }
        crate::match_semantics::PatternResolution::Sequence(seq) => {
            5u8.hash(hasher);
            seq.admitted_owners.hash(hasher);
            seq.prefix.len().hash(hasher);
            for p in seq.prefix.iter() {
                hash_pattern_resolution(p, identity, hasher);
            }
            match &seq.rest {
                None => 0u8.hash(hasher),
                Some(crate::match_semantics::SequenceRestResolution::Discard) => 1u8.hash(hasher),
                Some(crate::match_semantics::SequenceRestResolution::Capture { remainder_type, pattern }) => {
                    2u8.hash(hasher);
                    hash_type_knowledge(remainder_type, false, identity, hasher);
                    hash_pattern_resolution(pattern, identity, hasher);
                }
            }
        }
        crate::match_semantics::PatternResolution::Record(rec) => {
            6u8.hash(hasher);
            rec.fields.len().hash(hasher);
            for f in rec.fields.iter() {
                f.key.hash(hasher);
                hash_type_knowledge(&f.field_type, false, identity, hasher);
                hash_pattern_resolution(&f.child, identity, hasher);
            }
            match &rec.rest {
                None => 0u8.hash(hasher),
                Some(crate::match_semantics::RecordRestResolution::Discard) => 1u8.hash(hasher),
                Some(crate::match_semantics::RecordRestResolution::Capture { remainder_type, pattern }) => {
                    2u8.hash(hasher);
                    hash_type_knowledge(remainder_type, false, identity, hasher);
                    hash_pattern_resolution(pattern, identity, hasher);
                }
            }
        }
        crate::match_semantics::PatternResolution::Map(map) => {
            7u8.hash(hasher);
            map.mode.hash(hasher);
            map.entries.len().hash(hasher);
            for e in map.entries.iter() {
                e.key.hash(hasher);
                hash_pattern_resolution(&e.child, identity, hasher);
            }
        }
        crate::match_semantics::PatternResolution::Literal(lit) => {
            8u8.hash(hasher);
            lit.hash(hasher);
        }
        crate::match_semantics::PatternResolution::Range(range) => {
            11u8.hash(hasher);
            range.hash(hasher);
        }
        crate::match_semantics::PatternResolution::Selector(sel) => {
            12u8.hash(hasher);
            sel.hash(hasher);
        }
        crate::match_semantics::PatternResolution::SelectorPattern(sp) => {
            13u8.hash(hasher);
            sp.hash(hasher);
        }
    }
}

fn hash_pattern_space_summary(space: &crate::match_semantics::PatternSpaceSummary, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    match space {
        crate::match_semantics::PatternSpaceSummary::Empty => 0u8.hash(hasher),
        crate::match_semantics::PatternSpaceSummary::Blocked(reason) => {
            6u8.hash(hasher);
            hash_block_reason(reason, hasher);
        }
        crate::match_semantics::PatternSpaceSummary::Opaque(ty) => {
            1u8.hash(hasher);
            identity.ty(*ty).hash(hasher);
        }
        crate::match_semantics::PatternSpaceSummary::Union(members) => {
            2u8.hash(hasher);
            members.len().hash(hasher);
            for m in members.iter() {
                hash_pattern_space_summary(m, identity, hasher);
            }
        }
        crate::match_semantics::PatternSpaceSummary::Variant { variant, exact_case, fields } => {
            3u8.hash(hasher);
            variant.hash(hasher);
            identity.ty(*exact_case).hash(hasher);
            fields.len().hash(hasher);
            for f in fields.iter() {
                hash_pattern_space_summary(f, identity, hasher);
            }
        }
        crate::match_semantics::PatternSpaceSummary::Tuple(elems) => {
            4u8.hash(hasher);
            elems.len().hash(hasher);
            for e in elems.iter() {
                hash_pattern_space_summary(e, identity, hasher);
            }
        }
        crate::match_semantics::PatternSpaceSummary::List => 5u8.hash(hasher),
        crate::match_semantics::PatternSpaceSummary::Char(value) => {
            7u8.hash(hasher);
            (*value as u32).hash(hasher);
        }
        crate::match_semantics::PatternSpaceSummary::Bool(v) => {
            8u8.hash(hasher);
            v.hash(hasher);
        }
        crate::match_semantics::PatternSpaceSummary::CharRange { lo, hi } => {
            9u8.hash(hasher);
            (*lo as u32).hash(hasher);
            (*hi as u32).hash(hasher);
        }
        crate::match_semantics::PatternSpaceSummary::Int(v) => {
            10u8.hash(hasher);
            v.hash(hasher);
        }
        crate::match_semantics::PatternSpaceSummary::IntRange { lo, hi } => {
            11u8.hash(hasher);
            lo.hash(hasher);
            hi.hash(hasher);
        }
        crate::match_semantics::PatternSpaceSummary::Selector(sel) => {
            12u8.hash(hasher);
            sel.hash(hasher);
        }
        crate::match_semantics::PatternSpaceSummary::SelectorPattern(sp) => {
            13u8.hash(hasher);
            sp.hash(hasher);
        }
        crate::match_semantics::PatternSpaceSummary::Product { owner, ty, fields } => {
            14u8.hash(hasher);
            owner.hash(hasher);
            identity.ty(*ty).hash(hasher);
            fields.len().hash(hasher);
            for (idx, f) in fields.iter() {
                idx.hash(hasher);
                hash_pattern_space_summary(f, identity, hasher);
            }
        }
        crate::match_semantics::PatternSpaceSummary::Record { fields, has_rest } => {
            15u8.hash(hasher);
            has_rest.hash(hasher);
            fields.len().hash(hasher);
            for (k, f) in fields.iter() {
                k.hash(hasher);
                hash_pattern_space_summary(f, identity, hasher);
            }
        }
        crate::match_semantics::PatternSpaceSummary::MapEmpty => 16u8.hash(hasher),
        crate::match_semantics::PatternSpaceSummary::MapNonEmpty => 17u8.hash(hasher),
    }
}

fn hash_branch_proof_environment<R: Hash, K: Hash>(
    proof: &crate::match_semantics::BranchProofEnvironment<R, K>,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    identity.type_substitution(&proof.bindings).hash(hasher);
    sequence(proof.equalities.iter().map(|constraint| identity.type_constraint(constraint))).hash(hasher);
    // Retained local (rigid-bearing) proof authority is part of the product.
    unordered(
        (&proof.local_bindings)
            .into_iter()
            .map(|(param, local)| keyed(&identity.type_parameter(*param), identity.local_type(local))),
    )
    .hash(hasher);
    sequence(proof.local_equalities.iter().map(|constraint| identity.local_constraint(constraint))).hash(hasher);
}

fn hash_exhaustiveness_result(res: &crate::match_semantics::ExhaustivenessResult, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    match res {
        crate::match_semantics::ExhaustivenessResult::Proven => 0u8.hash(hasher),
        crate::match_semantics::ExhaustivenessResult::Missing(witnesses) => {
            1u8.hash(hasher);
            witnesses.len().hash(hasher);
            for w in witnesses.iter() {
                hash_coverage_witness(w, identity, hasher);
            }
        }
        crate::match_semantics::ExhaustivenessResult::Blocked(b) => {
            2u8.hash(hasher);
            hash_block_reason(b, hasher);
        }
    }
}

fn hash_coverage_witness(w: &crate::match_semantics::CoverageWitness, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    match w {
        crate::match_semantics::CoverageWitness::Variant { variant, exact_case, fields } => {
            0u8.hash(hasher);
            variant.hash(hasher);
            identity.ty(*exact_case).hash(hasher);
            fields.len().hash(hasher);
            for f in fields.iter() {
                hash_coverage_witness(f, identity, hasher);
            }
        }
        crate::match_semantics::CoverageWitness::Tuple {
            positional,
            pos_open,
            labeled,
            lab_open,
        } => {
            1u8.hash(hasher);
            pos_open.hash(hasher);
            positional.len().hash(hasher);
            for e in positional.iter() {
                hash_coverage_witness(e, identity, hasher);
            }
            lab_open.hash(hasher);
            labeled.len().hash(hasher);
            for (k, e) in labeled.iter() {
                k.hash(hasher);
                hash_coverage_witness(e, identity, hasher);
            }
        }
        crate::match_semantics::CoverageWitness::Sequence { elements, open_tail } => {
            2u8.hash(hasher);
            open_tail.hash(hasher);
            elements.len().hash(hasher);
            for e in elements.iter() {
                hash_coverage_witness(e, identity, hasher);
            }
        }
        crate::match_semantics::CoverageWitness::Opaque(ty) => {
            3u8.hash(hasher);
            identity.ty(*ty).hash(hasher);
        }
        crate::match_semantics::CoverageWitness::Wildcard => 4u8.hash(hasher),
        crate::match_semantics::CoverageWitness::Char(value) => {
            5u8.hash(hasher);
            (*value as u32).hash(hasher);
        }
        crate::match_semantics::CoverageWitness::Bool(v) => {
            6u8.hash(hasher);
            v.hash(hasher);
        }
        crate::match_semantics::CoverageWitness::CharRange { lo, hi } => {
            7u8.hash(hasher);
            (*lo as u32).hash(hasher);
            (*hi as u32).hash(hasher);
        }
        crate::match_semantics::CoverageWitness::Int(v) => {
            8u8.hash(hasher);
            v.hash(hasher);
        }
        crate::match_semantics::CoverageWitness::IntRange { lo, hi } => {
            9u8.hash(hasher);
            lo.hash(hasher);
            hi.hash(hasher);
        }
        crate::match_semantics::CoverageWitness::Selector(sel) => {
            10u8.hash(hasher);
            sel.hash(hasher);
        }
        crate::match_semantics::CoverageWitness::SelectorPattern(sp) => {
            11u8.hash(hasher);
            sp.hash(hasher);
        }
        crate::match_semantics::CoverageWitness::Product { owner, ty, fields } => {
            12u8.hash(hasher);
            owner.hash(hasher);
            identity.ty(*ty).hash(hasher);
            fields.len().hash(hasher);
            for (idx, f) in fields.iter() {
                idx.hash(hasher);
                hash_coverage_witness(f, identity, hasher);
            }
        }
        crate::match_semantics::CoverageWitness::Record { fields, has_rest } => {
            13u8.hash(hasher);
            has_rest.hash(hasher);
            fields.len().hash(hasher);
            for (k, f) in fields.iter() {
                k.hash(hasher);
                hash_coverage_witness(f, identity, hasher);
            }
        }
        crate::match_semantics::CoverageWitness::MapEmpty => 14u8.hash(hasher),
        crate::match_semantics::CoverageWitness::MapNonEmpty => 15u8.hash(hasher),
        crate::match_semantics::CoverageWitness::TypeTest { target, inner } => {
            16u8.hash(hasher);
            identity.ty(*target).hash(hasher);
            hash_coverage_witness(inner, identity, hasher);
        }
    }
}

/// Computes product fingerprint for resolved imports.
pub fn resolved_imports_product_fingerprint(product: &crate::module_product::ResolvedImportsProduct) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    product.module.hash(&mut hasher);
    product.imports.len().hash(&mut hasher);
    for (path, target) in &product.imports {
        path.hash(&mut hasher);
        target.hash(&mut hasher);
    }
    product.unresolved_diagnostics.len().hash(&mut hasher);
    for (error, range) in &product.unresolved_diagnostics {
        error.hash(&mut hasher);
        hash_range(*range, &mut hasher);
    }
    finish_product(hasher)
}

/// Computes product fingerprint for module diagnostics.
pub fn module_diagnostics_product_fingerprint(module: &ModuleId, diagnostics: &[SemanticDiagnostic]) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    module.hash(&mut hasher);
    diagnostics.len().hash(&mut hasher);
    for diagnostic in diagnostics {
        hash_semantic_diagnostic(diagnostic, &mut hasher);
    }
    finish_product(hasher)
}

/// Computes the full structural input identity used to link one semantic component.
pub fn semantic_component_input_fingerprint(
    entry: &ModuleId,
    universe: &ProjectUniverse,
    interfaces: &std::collections::BTreeMap<ModuleId, UnlinkedModuleInterface>,
    resolved: &std::collections::BTreeMap<(ModuleId, String), ModuleId>,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    entry.hash(&mut hasher);
    hash_project_universe_input(universe, &mut hasher);
    interfaces.len().hash(&mut hasher);
    for (module, interface) in interfaces {
        module.hash(&mut hasher);
        hash_unlinked_interface(interface, true, &mut hasher);
    }
    resolved.len().hash(&mut hasher);
    for ((importer, path), target) in resolved {
        importer.hash(&mut hasher);
        path.hash(&mut hasher);
        target.hash(&mut hasher);
    }
    finish_input(hasher)
}

/// Computes semantic product fingerprint for a linked component.
pub fn semantic_component_product_fingerprint(program: &LinkedProgram) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    hash_linked_program(program, &mut hasher);
    finish_product(hasher)
}

/// Fingerprints for compiler-owned source/advisory query products.
pub fn source_structure_input_fingerprint(product: &crate::source_index::ModuleSourceIndex) -> InputFingerprint {
    InputFingerprint::new(product.fingerprints().presentation.raw())
}

pub fn source_structure_product_fingerprint(product: &crate::source_index::ModuleSourceIndex) -> ProductFingerprint {
    product.fingerprints().semantic
}

pub fn source_formal_attachment_fingerprint(product: &crate::source_index::CallableSourceAttachment) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    product.callable.hash(&mut hasher);
    for (binding, site) in &product.formal_bindings {
        binding.hash(&mut hasher);
        site.hash(&mut hasher);
    }
    for (expression, site) in &product.formal_expressions {
        expression.hash(&mut hasher);
        site.hash(&mut hasher);
    }
    product.exact_targets.hash(&mut hasher);
    finish_product(hasher)
}

pub fn advisory_callable_input_fingerprint(product: &crate::advisory::AdvisoryCallableSummary) -> InputFingerprint {
    InputFingerprint::new(product.fingerprint.raw())
}

pub fn advisory_callable_product_fingerprint(product: &crate::advisory::AdvisoryCallableSummary) -> ProductFingerprint {
    product.fingerprint
}

pub fn advisory_module_input_fingerprint(product: &crate::advisory::AdvisoryModuleProduct) -> InputFingerprint {
    InputFingerprint::new(product.fingerprint.raw())
}

pub fn advisory_module_product_fingerprint(product: &crate::advisory::AdvisoryModuleProduct) -> ProductFingerprint {
    product.fingerprint
}

// Data declarations can be reconstructed in an independently allocated type
// store. Hash their meaning, not the arena slots in the originating store.
// Keep the existing input/product field distinction and source-range policy.
fn hash_data_declaration(
    product: &crate::db::product::DataDeclarationProduct,
    include_root_form: bool,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    product.info.owner.hash(hasher);
    if include_root_form {
        identity.ty(product.info.root_form).hash(hasher);
    }
    product.info.shape.hash(hasher);
    match &product.info.generic_signature {
        Some(signature) => {
            1u8.hash(hasher);
            hash_generic_signature_portable(signature, identity, hasher);
        }
        None => 0u8.hash(hasher),
    }
    match &product.info.static_data {
        Some(data) => {
            1u8.hash(hasher);
            identity.static_domain(data.domain).hash(hasher);
            data.constructors.len().hash(hasher);
            for constructor in &data.constructors {
                identity.static_constructor(*constructor).hash(hasher);
            }
        }
        None => 0u8.hash(hasher),
    }
    product.info.static_capability.hash(hasher);
    for component in &product.info.components {
        component.id.hash(hasher);
        component.external_label.hash(hasher);
        component.local_name.hash(hasher);
        hash_declared_type_fact_portable(&component.declared_type, identity, hasher);
    }
    product.info.constructor.constructor.hash(hasher);
    product.info.constructor.visibility.hash(hasher);
    identity.ty(product.info.constructor.result_type_template).hash(hasher);
}

pub fn data_declaration_input_fingerprint(product: &crate::db::product::DataDeclarationProduct, store: &TypeStore) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    hash_data_declaration(product, true, &PortableIdentity::new_uncached(store), &mut hasher);
    finish_input(hasher)
}

pub fn data_declaration_product_fingerprint(product: &crate::db::product::DataDeclarationProduct, store: &TypeStore) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    hash_data_declaration(product, false, &PortableIdentity::new_uncached(store), &mut hasher);
    finish_product(hasher)
}

#[cfg(test)]
fn legacy_data_declaration_input_fingerprint(product: &crate::db::product::DataDeclarationProduct) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    product.info.owner.hash(&mut hasher);
    product.info.root_form.hash(&mut hasher);
    product.info.shape.hash(&mut hasher);
    match &product.info.generic_signature {
        Some(signature) => {
            1u8.hash(&mut hasher);
            hash_generic_signature(signature, &mut hasher);
        }
        None => 0u8.hash(&mut hasher),
    }
    product.info.static_data.hash(&mut hasher);
    product.info.static_capability.hash(&mut hasher);
    for c in product.info.components.iter() {
        c.id.hash(&mut hasher);
        c.external_label.hash(&mut hasher);
        c.local_name.hash(&mut hasher);
        c.declared_type.hash(&mut hasher);
    }
    product.info.constructor.constructor.hash(&mut hasher);
    product.info.constructor.visibility.hash(&mut hasher);
    product.info.constructor.result_type_template.hash(&mut hasher);
    finish_input(hasher)
}

#[cfg(test)]
fn legacy_data_declaration_product_fingerprint(product: &crate::db::product::DataDeclarationProduct) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    product.info.owner.hash(&mut hasher);
    product.info.shape.hash(&mut hasher);
    match &product.info.generic_signature {
        Some(signature) => {
            1u8.hash(&mut hasher);
            hash_generic_signature(signature, &mut hasher);
        }
        None => 0u8.hash(&mut hasher),
    }
    product.info.static_data.hash(&mut hasher);
    product.info.static_capability.hash(&mut hasher);
    for c in product.info.components.iter() {
        c.id.hash(&mut hasher);
        c.external_label.hash(&mut hasher);
        c.local_name.hash(&mut hasher);
        c.declared_type.hash(&mut hasher);
    }
    product.info.constructor.constructor.hash(&mut hasher);
    product.info.constructor.visibility.hash(&mut hasher);
    product.info.constructor.result_type_template.hash(&mut hasher);
    finish_product(hasher)
}

fn hash_enum_declaration(
    product: &crate::db::product::EnumDeclarationProduct,
    include_root_form: bool,
    store: &TypeStore,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    product.info.owner.hash(hasher);
    if include_root_form {
        identity.ty(product.info.root_form).hash(hasher);
    }
    match &product.info.generic_signature {
        Some(signature) => {
            1u8.hash(hasher);
            hash_generic_signature_portable(signature, identity, hasher);
        }
        None => 0u8.hash(hasher),
    }
    match &product.info.static_data {
        Some(data) => {
            1u8.hash(hasher);
            identity.static_domain(data.domain).hash(hasher);
            data.constructors.len().hash(hasher);
            for constructor in &data.constructors {
                identity.static_constructor(*constructor).hash(hasher);
            }
        }
        None => 0u8.hash(hasher),
    }
    product.info.static_capability.hash(hasher);
    identity.ty(product.info.default_result_type).hash(hasher);
    product.info.variants.hash(hasher);
    product.info.variant_families.hash(hasher);
    product.variants.len().hash(hasher);
    for variant in product.variants.iter() {
        variant.id.hash(hasher);
        store.variant_identity(variant.type_handle).hash(hasher);
        variant.family.hash(hasher);
        variant.shape.hash(hasher);
        variant.payload_kind.hash(hasher);
        variant.fields.len().hash(hasher);
        for field in &variant.fields {
            field.id.hash(hasher);
            field.external_label.hash(hasher);
            field.local_name.hash(hasher);
            hash_declared_type_fact_portable(&field.declared_type, identity, hasher);
        }
        identity.ty(variant.result_type_template).hash(hasher);
        identity.ty(variant.exact_case_template).hash(hasher);
        variant.case_environment.bindings.len().hash(hasher);
        for (parameter, ty) in variant.case_environment.bindings.iter() {
            identity.type_parameter(*parameter).hash(hasher);
            identity.ty(*ty).hash(hasher);
        }
        unordered(
            variant
                .case_environment
                .equalities
                .iter()
                .map(|constraint| identity.generic_constraint(constraint)),
        )
        .hash(hasher);
        match &variant.constructor {
            Some(constructor) => {
                1u8.hash(hasher);
                constructor.constructor.hash(hasher);
                match &constructor.generic_signature {
                    Some(signature) => {
                        1u8.hash(hasher);
                        hash_generic_signature_portable(signature, identity, hasher);
                    }
                    None => 0u8.hash(hasher),
                }
                constructor.parameters.len().hash(hasher);
                for parameter in &constructor.parameters {
                    parameter.field.hash(hasher);
                    parameter.external_label.hash(hasher);
                    parameter.local_name.hash(hasher);
                    hash_declared_type_fact_portable(&parameter.declared_type, identity, hasher);
                }
                identity.ty(constructor.result_type_template).hash(hasher);
                identity.ty(constructor.exact_case_template).hash(hasher);
            }
            None => 0u8.hash(hasher),
        }
        variant.visibility.name.hash(hasher);
        variant.visibility.construct.hash(hasher);
        variant.visibility.payload.hash(hasher);
    }
}

pub fn enum_declaration_input_fingerprint(product: &crate::db::product::EnumDeclarationProduct, store: &TypeStore) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    hash_enum_declaration(product, true, store, &PortableIdentity::new_uncached(store), &mut hasher);
    finish_input(hasher)
}

pub fn enum_declaration_product_fingerprint(product: &crate::db::product::EnumDeclarationProduct, store: &TypeStore) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    hash_enum_declaration(product, false, store, &PortableIdentity::new_uncached(store), &mut hasher);
    finish_product(hasher)
}

#[cfg(test)]
fn legacy_enum_declaration_input_fingerprint(product: &crate::db::product::EnumDeclarationProduct) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    product.info.owner.hash(&mut hasher);
    product.info.root_form.hash(&mut hasher);
    product.info.static_data.hash(&mut hasher);
    product.info.static_capability.hash(&mut hasher);
    product.info.variants.hash(&mut hasher);
    for v in product.variants.iter() {
        v.id.hash(&mut hasher);
        v.type_handle.hash(&mut hasher);
        v.shape.hash(&mut hasher);
        v.result_type_template.hash(&mut hasher);
        v.exact_case_template.hash(&mut hasher);
        if let Some(constructor) = &v.constructor {
            constructor.constructor.hash(&mut hasher);
            match &constructor.generic_signature {
                Some(signature) => {
                    1u8.hash(&mut hasher);
                    hash_generic_signature(signature, &mut hasher);
                }
                None => 0u8.hash(&mut hasher),
            }
        } else {
            0u8.hash(&mut hasher);
        }
        for f in &v.fields {
            f.id.hash(&mut hasher);
            f.external_label.hash(&mut hasher);
            f.local_name.hash(&mut hasher);
            f.declared_type.hash(&mut hasher);
        }
    }
    finish_input(hasher)
}

#[cfg(test)]
fn legacy_enum_declaration_product_fingerprint(product: &crate::db::product::EnumDeclarationProduct) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    product.info.owner.hash(&mut hasher);
    product.info.static_data.hash(&mut hasher);
    product.info.static_capability.hash(&mut hasher);
    product.info.variants.hash(&mut hasher);
    for v in product.variants.iter() {
        v.id.hash(&mut hasher);
        v.type_handle.hash(&mut hasher);
        v.shape.hash(&mut hasher);
        v.result_type_template.hash(&mut hasher);
        v.exact_case_template.hash(&mut hasher);
        if let Some(constructor) = &v.constructor {
            constructor.constructor.hash(&mut hasher);
            match &constructor.generic_signature {
                Some(signature) => {
                    1u8.hash(&mut hasher);
                    hash_generic_signature(signature, &mut hasher);
                }
                None => 0u8.hash(&mut hasher),
            }
        } else {
            0u8.hash(&mut hasher);
        }
        for f in &v.fields {
            f.id.hash(&mut hasher);
            f.external_label.hash(&mut hasher);
            f.local_name.hash(&mut hasher);
            f.declared_type.hash(&mut hasher);
        }
    }
    finish_product(hasher)
}

pub fn enum_requirements_input_fingerprint(owner: &DeclarationId) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    owner.hash(&mut hasher);
    finish_input(hasher)
}

pub fn enum_requirements_product_fingerprint(product: &crate::db::product::EnumRequirementsProduct) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    for req in product.requirements.iter() {
        req.id.hash(&mut hasher);
    }
    for status in product.case_statuses.iter() {
        status.variant.hash(&mut hasher);
        status.requirement.hash(&mut hasher);
    }
    finish_product(hasher)
}

pub fn associated_surface_input_fingerprint(surface: &crate::associated::AssociatedSurface) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    surface.owner.hash(&mut hasher);
    for (base, family) in &surface.families {
        base.hash(&mut hasher);
        family.id.hash(&mut hasher);
        family.kind.hash(&mut hasher);
        family.members.hash(&mut hasher);
    }
    finish_input(hasher)
}

pub fn associated_surface_product_fingerprint(surface: &crate::associated::AssociatedSurface) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    surface.owner.hash(&mut hasher);
    for (base, family) in &surface.families {
        base.hash(&mut hasher);
        family.id.hash(&mut hasher);
        family.kind.hash(&mut hasher);
        family.members.hash(&mut hasher);
    }
    finish_product(hasher)
}

/// Fingerprints the exact source slice that declares one type-member signature.
pub fn type_member_declaration_input_fingerprint(
    unit: Option<&telos_modules::source::ParsedModuleUnit>,
    product: &crate::db::product::TypeMemberDeclarationProduct,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    product.id.hash(&mut hasher);
    if let Some(unit) = unit {
        hash_optional_source_region(&unit.text, Some(product.source_range), &mut hasher);
    } else {
        product.source_range.hash(&mut hasher);
    }
    product.signature.hash(&mut hasher);
    finish_input(hasher)
}

/// Fingerprints checked member semantics independently of source locations.
pub fn type_member_declaration_product_fingerprint(product: &crate::db::product::TypeMemberDeclarationProduct) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    product.id.hash(&mut hasher);
    product.signature.hash(&mut hasher);
    finish_product(hasher)
}

/// Structural case membership changes independently of payload annotations.
pub fn static_domain_case_catalog_input_fingerprint(product: &crate::static_case::StaticDomainCaseCatalogProduct) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    product.domain.hash(&mut hasher);
    for case in product.cases.iter() {
        case.id.hash(&mut hasher);
        case.shape.hash(&mut hasher);
        case.source_range.hash(&mut hasher);
    }
    finish_input(hasher)
}

pub fn static_domain_case_catalog_product_fingerprint(product: &crate::static_case::StaticDomainCaseCatalogProduct) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    product.domain.hash(&mut hasher);
    for case in product.cases.iter() {
        case.id.hash(&mut hasher);
        case.shape.hash(&mut hasher);
    }
    finish_product(hasher)
}

pub fn static_case_signature_input_fingerprint(
    unit: &telos_modules::source::ParsedModuleUnit,
    product: &crate::static_case::StaticCaseSignatureProduct,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    product.id.hash(&mut hasher);
    hash_optional_source_region(&unit.text, Some(product.source_range), &mut hasher);
    product.parameter_kinds.hash(&mut hasher);
    finish_input(hasher)
}

pub fn static_case_signature_product_fingerprint(product: &crate::static_case::StaticCaseSignatureProduct) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    product.id.hash(&mut hasher);
    product.parameter_kinds.hash(&mut hasher);
    finish_product(hasher)
}

/// Fingerprints the checked source contribution and canonical case facts for one associated static domain.
pub fn associated_static_domain_declaration_input_fingerprint(
    unit: &telos_modules::source::ParsedModuleUnit,
    product: &crate::db::product::AssociatedStaticDomainDeclarationProduct,
    store: &crate::types::store::TypeStore,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    product.id.hash(&mut hasher);
    hash_optional_source_region(&unit.text, Some(product.source_range), &mut hasher);
    hash_associated_static_domain_facts(product, store, &mut hasher);
    finish_input(hasher)
}

/// Fingerprints the canonical identity and checked cases of one associated static domain.
pub fn associated_static_domain_declaration_product_fingerprint(
    product: &crate::db::product::AssociatedStaticDomainDeclarationProduct,
    store: &crate::types::store::TypeStore,
) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    product.id.hash(&mut hasher);
    hash_associated_static_domain_facts(product, store, &mut hasher);
    finish_product(hasher)
}

fn hash_associated_static_domain_facts(
    product: &crate::db::product::AssociatedStaticDomainDeclarationProduct,
    store: &crate::types::store::TypeStore,
    hasher: &mut impl Hasher,
) {
    if let Some(domain) = store.static_domain(product.domain) {
        domain.hash(hasher);
    }
    for constructor in product.constructors.iter() {
        if let Some(constructor) = store.static_constructor(*constructor) {
            constructor.case_name.hash(hasher);
            constructor.parameter_kinds.hash(hasher);
        }
    }
}

pub fn resolved_import_input_fingerprint(product: &telos_modules::resolver::ImportResolutionProduct) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    product.site.importer.hash(&mut hasher);
    product.site.local.0.hash(&mut hasher);
    product.fingerprint.raw().hash(&mut hasher);
    finish_input(hasher)
}

pub fn resolved_import_product_fingerprint(product: &telos_modules::resolver::ImportResolutionProduct) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    match &product.target {
        Ok(target) => {
            0u8.hash(&mut hasher);
            target.hash(&mut hasher);
            product.prefixes.len().hash(&mut hasher);
            for prefix in product.prefixes.iter() {
                prefix.prefix.hash(&mut hasher);
                prefix.module.hash(&mut hasher);
            }
        }
        Err(error) => {
            1u8.hash(&mut hasher);
            hash_resolution_failure_category(error, &mut hasher);
        }
    }
    finish_product(hasher)
}

fn hash_resolution_failure_category(error: &telos_modules::error::ModuleResolutionError, hasher: &mut impl Hasher) {
    use telos_modules::error::ModuleResolutionError;

    let category = match error {
        ModuleResolutionError::ModuleNotFound(_) => 0u8,
        ModuleResolutionError::PackageNotFoundError(_) => 1,
        ModuleResolutionError::InvalidModuleLayout(_) => 2,
        ModuleResolutionError::AmbiguousModule { .. } => 3,
        ModuleResolutionError::InvalidModuleName(_, _) => 4,
        ModuleResolutionError::PhysicalNameCollision { .. } => 5,
        ModuleResolutionError::Parse { .. } => 6,
        ModuleResolutionError::Interface { .. } => 7,
        ModuleResolutionError::UnknownImportRoot(_) => 8,
        ModuleResolutionError::LegacyCoreImportRemoved => 9,
        ModuleResolutionError::LegacyStdImportRemoved => 10,
        ModuleResolutionError::RelativeImportBeyondRoot { .. } => 11,
        ModuleResolutionError::ImportOutsideSourceRoot(_, _) => 12,
        ModuleResolutionError::NestedProjectBoundary(_) => 13,
        ModuleResolutionError::DuplicateSourceIdentity(_) => 14,
        ModuleResolutionError::ModulePathNotExposed { .. } => 15,
        ModuleResolutionError::PackageSurface(_) => 16,
        ModuleResolutionError::Source(_) => 17,
    };
    category.hash(hasher);
}

pub fn linked_name_input_fingerprint(product: &crate::db::product::LinkedNameProduct) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    product.module.hash(&mut hasher);
    product.name.hash(&mut hasher);
    finish_input(hasher)
}

/// Computes linked-name query input including current public and private
/// linkage inputs. The stable query identity remains in `product`; these
/// canonical fingerprints make refresh sensitive to the namespace and local
/// import layout that produced the fact.
pub(crate) fn linked_name_input_fingerprint_with_module(
    product: &crate::db::product::LinkedNameProduct,
    linked_module: Option<&telos_modules::linker::LinkedModule>,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    product.module.hash(&mut hasher);
    product.name.hash(&mut hasher);
    if let Some(linked_module) = linked_module {
        linked_interface_input_fingerprint(&linked_module.interface).raw().hash(&mut hasher);
        telos_modules::fingerprint::linked_dependency_fingerprint(linked_module).raw().hash(&mut hasher);
    }
    finish_input(hasher)
}

pub fn linked_name_product_fingerprint(product: &crate::db::product::LinkedNameProduct) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    product.module.hash(&mut hasher);
    product.name.hash(&mut hasher);
    match &product.fact {
        crate::db::product::LinkedNameFact::Absent => 0u8.hash(&mut hasher),
        crate::db::product::LinkedNameFact::Local(decl) => {
            1u8.hash(&mut hasher);
            decl.module.hash(&mut hasher);
            decl.name.hash(&mut hasher);
        }
        crate::db::product::LinkedNameFact::ImportedModule(mod_id) => {
            2u8.hash(&mut hasher);
            mod_id.hash(&mut hasher);
        }
        crate::db::product::LinkedNameFact::ImportedBinding(decl) => {
            3u8.hash(&mut hasher);
            decl.module.hash(&mut hasher);
            decl.name.hash(&mut hasher);
        }
    }
    finish_product(hasher)
}

pub fn public_export_input_fingerprint(product: &crate::db::product::PublicExportProduct) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    product.module.hash(&mut hasher);
    product.selector.hash(&mut hasher);
    finish_input(hasher)
}

pub(crate) fn public_export_route_input_fingerprint(product: &crate::db::product::PublicExportProduct) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    public_export_product_fingerprint(product).hash(&mut hasher);
    finish_input(hasher)
}

fn hash_module_behavior_route(route: &crate::module_functions::ModuleBehaviorRoute, include_ranges: bool, hasher: &mut StableHasher) {
    route.selector.hash(&mut *hasher);
    route.target.hash(&mut *hasher);
    route.arm_count.hash(&mut *hasher);
    if include_ranges {
        hash_range(route.source_range, &mut *hasher);
        hash_range(route.name_range, hasher);
    }
}

pub(crate) fn module_behavior_route_fingerprints(product: &crate::db::product::ModuleBehaviorRouteProduct) -> (InputFingerprint, ProductFingerprint) {
    let mut input = StableHasher::new();
    let mut semantic = StableHasher::new();
    for hasher in [&mut input, &mut semantic] {
        product.module.hash(&mut *hasher);
        product.selector.hash(hasher);
    }
    match &product.fact {
        crate::db::product::ModuleBehaviorRouteFact::Absent => {
            0u8.hash(&mut input);
            0u8.hash(&mut semantic);
        }
        crate::db::product::ModuleBehaviorRouteFact::Present(route) => {
            1u8.hash(&mut input);
            1u8.hash(&mut semantic);
            hash_module_behavior_route(route, true, &mut input);
            hash_module_behavior_route(route, false, &mut semantic);
        }
    }
    (finish_input(input), finish_product(semantic))
}

pub(crate) fn module_behavior_catalog_fingerprints(surface: &crate::module_functions::ModuleBehaviorSurface) -> (InputFingerprint, ProductFingerprint) {
    let mut input = StableHasher::new();
    let mut semantic = StableHasher::new();
    surface.module().hash(&mut input);
    surface.module().hash(&mut semantic);
    for (_, route) in surface.iter() {
        hash_module_behavior_route(route, true, &mut input);
        hash_module_behavior_route(route, false, &mut semantic);
    }
    (finish_input(input), finish_product(semantic))
}

pub fn public_export_product_fingerprint(product: &crate::db::product::PublicExportProduct) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    product.module.hash(&mut hasher);
    product.selector.hash(&mut hasher);
    match &product.fact {
        crate::db::product::PublicExportFact::Absent => 0u8.hash(&mut hasher),
        crate::db::product::PublicExportFact::Present(target) => {
            1u8.hash(&mut hasher);
            target.hash(&mut hasher);
        }
    }
    finish_product(hasher)
}

pub fn static_definition_input_fingerprint(product: &crate::static_definition::StaticDefinitionProduct, store: &TypeStore) -> InputFingerprint {
    checked_static_body_source_input_fingerprint(&product.definition, None, store)
}

pub fn static_definition_product_fingerprint(
    product: &crate::static_definition::StaticDefinitionProduct,
    store: &TypeStore,
    values: &crate::static_value::StaticValueStore,
    projects: &ProjectUniverse,
) -> Result<ProductFingerprint, String> {
    let identity = PortableIdentity::new(store);
    let mut hasher = StableHasher::new();
    product.definition.id.hash(&mut hasher);
    hash_static_definition_signature(&product.definition.signature, &identity, &mut hasher);
    hash_static_body_root(&product.definition.body, store, values, projects, &mut hasher)?;
    match product.checked_body.as_ref() {
        Some(body) => {
            1u8.hash(&mut hasher);
            checked_static_body_product_fingerprint(body, store, values, projects)?.hash(&mut hasher);
        }
        None => 0u8.hash(&mut hasher),
    }
    Ok(finish_product(hasher))
}

fn hash_static_body_root(
    root: &crate::static_definition::StaticDefinitionBodyRepr,
    store: &TypeStore,
    values: &crate::static_value::StaticValueStore,
    projects: &ProjectUniverse,
    hasher: &mut impl Hasher,
) -> Result<(), String> {
    use crate::static_definition::StaticDefinitionBodyRepr as B;
    match root {
        B::TypeForm(ann) => {
            0u8.hash(hasher);
            hash_ast_structure(ann, hasher);
        }
        B::Expression(expr) => {
            1u8.hash(hasher);
            hash_ast_structure(expr, hasher);
        }
        B::Block(block) => {
            2u8.hash(hasher);
            hash_ast_structure(block, hasher);
        }
        B::Operational(program) => {
            3u8.hash(hasher);
            hash_canonical_static_program(program, store, values, projects, hasher)?;
        }
    }
    Ok(())
}

fn hash_canonical_static_program(
    program: &crate::static_definition::CanonicalStaticProgram,
    store: &TypeStore,
    values: &crate::static_value::StaticValueStore,
    projects: &ProjectUniverse,
    hasher: &mut impl Hasher,
) -> Result<(), String> {
    let identity = PortableIdentity::new(store);
    let mut semantic = crate::db::static_fingerprint::StaticSemanticFingerprinter::new(store, values, None, projects);
    program.owner.hash(hasher);
    program.parameter_count.hash(hasher);
    program.local_count.hash(hasher);
    hash_operational_node(&program.root, &mut semantic, hasher)?;
    identity.static_value_domain(&program.result).hash(hasher);
    program.kinded_parameters.hash(hasher);
    program.static_constant_reads.hash(hasher);
    program.module_binding_fingerprint.hash(hasher);
    hash_unordered_dependencies(&program.dependencies, &identity, hasher);
    program.applications.len().hash(hasher);
    for application in program.applications.iter() {
        application.id.ordinal.hash(hasher);
        application.target.hash(hasher);
        hash_static_definition_signature(&application.signature, &identity, hasher);
        application.arguments.len().hash(hasher);
        for argument in application.arguments.iter() {
            use crate::static_definition::CanonicalStaticApplicationArgument as A;
            match argument {
                A::KindedTerm { parameter_index, term } => {
                    0u8.hash(hasher);
                    parameter_index.hash(hasher);
                    semantic.ty(*term)?.hash(hasher);
                }
                A::KindedExpression {
                    parameter_index,
                    application_ordinal,
                } => {
                    1u8.hash(hasher);
                    parameter_index.hash(hasher);
                    application_ordinal.hash(hasher);
                }
                A::Value { parameter_index } => {
                    2u8.hash(hasher);
                    parameter_index.hash(hasher);
                }
            }
        }
    }
    hash_callable_proof_graph(&program.local_proof_graph, &identity, hasher);
    program.patterns.len().hash(hasher);
    for pattern in program.patterns.iter() {
        pattern.arm_index.hash(hasher);
        hash_pattern_resolution(&pattern.pattern, &identity, hasher);
        pattern.bindings.len().hash(hasher);
        for (binding, slot) in pattern.bindings.iter() {
            binding.0.hash(hasher);
            slot.hash(hasher);
        }
    }
    Ok(())
}

fn hash_call_boundary(boundary: Option<&crate::caller_contract::CallBoundaryAnalysis>, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    match boundary {
        None => 0u8.hash(hasher),
        Some(crate::caller_contract::CallBoundaryAnalysis::Proven(contract)) => {
            1u8.hash(hasher);
            contract.arguments.map(|ty| identity.ty(ty)).hash(hasher);
            contract.result.map(|ty| identity.ty(ty)).hash(hasher);
        }
        Some(crate::caller_contract::CallBoundaryAnalysis::Checked(contract)) => {
            2u8.hash(hasher);
            // `message_type` is `Message<Selector, arguments, result>`, so it carries both.
            identity.ty(contract.message_type).hash(hasher);
        }
    }
}

/// Hashes a bilateral plan through portable identity. The plan's own facts and
/// its validity dependencies both participate, so a changed proof input changes
/// the product fingerprint even when the rendered facts happen to coincide.
fn hash_bilateral_dispatch(plan: Option<&crate::bilateral::BilateralDispatchPlan>, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    use crate::bilateral::{CandidateBinding, OrientationPlan, RefutationEvidence};
    let Some(plan) = plan else {
        0u8.hash(hasher);
        return;
    };
    1u8.hash(hasher);
    plan.operator.hash(hasher);
    for ty in [plan.left_type, plan.right_type, plan.result_type] {
        ty.map(|ty| identity.ty(ty)).hash(hasher);
    }
    plan.preference.hash(hasher);
    plan.reflected_transform.hash(hasher);
    hash_call_boundary(plan.direct_boundary.as_ref(), identity, hasher);
    hash_call_boundary(plan.reflected_boundary.as_ref(), identity, hasher);
    for orientation in [&plan.direct, &plan.reflected] {
        match orientation {
            OrientationPlan::Refuted { proof } => {
                0u8.hash(hasher);
                match proof {
                    RefutationEvidence::NoOrientationInRegistry => 0u8.hash(hasher),
                    RefutationEvidence::ClosedReceiverMiss { receiver } => {
                        1u8.hash(hasher);
                        receiver.hash(hasher);
                    }
                }
            }
            OrientationPlan::Admitted {
                selector,
                binding,
                entry,
                result,
                decline,
            } => {
                1u8.hash(hasher);
                selector.hash(hasher);
                match binding {
                    CandidateBinding::Exact(callable) => {
                        0u8.hash(hasher);
                        callable.hash(hasher);
                    }
                    CandidateBinding::Virtual { declared } => {
                        1u8.hash(hasher);
                        declared.hash(hasher);
                    }
                }
                entry.hash(hasher);
                hash_result_evidence(result, identity, hasher);
                decline.hash(hasher);
            }
            OrientationPlan::Residual {
                selector,
                reason,
                result,
                decline,
            } => {
                2u8.hash(hasher);
                selector.hash(hasher);
                reason.hash(hasher);
                hash_result_evidence(result, identity, hasher);
                decline.hash(hasher);
            }
        }
    }
    hash_unordered_dependencies(&plan.validity.dependencies, identity, hasher);
}

fn hash_result_evidence(result: &crate::bilateral::ResultEvidence, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    match result {
        crate::bilateral::ResultEvidence::StaticallyProven(ty) => {
            0u8.hash(hasher);
            identity.ty(*ty).hash(hasher);
        }
        crate::bilateral::ResultEvidence::RuntimeChecked { expected } => {
            1u8.hash(hasher);
            expected.map(|ty| identity.ty(ty)).hash(hasher);
        }
    }
}

fn hash_unordered_dependencies(dependencies: &[crate::checker::analysis::SemanticDependency], identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    let mut hashes = dependencies
        .iter()
        .map(|dependency| {
            let mut item = StableHasher::new();
            hash_semantic_dependency(dependency, identity, &mut item);
            item.finish()
        })
        .collect::<Vec<_>>();
    hashes.sort_unstable();
    hashes.dedup();
    hashes.hash(hasher);
}

fn hash_operational_node(
    node: &crate::static_definition::OperationalNode,
    semantic: &mut crate::db::static_fingerprint::StaticSemanticFingerprinter<'_>,
    hasher: &mut impl Hasher,
) -> Result<(), String> {
    use crate::static_definition::OperationalNode as N;
    match node {
        N::Constant(value) => {
            0u8.hash(hasher);
            semantic.value(*value)?.hash(hasher);
        }
        N::ReadParameter(index) => {
            1u8.hash(hasher);
            index.hash(hasher);
        }
        N::ReadLocal(index) => {
            2u8.hash(hasher);
            index.hash(hasher);
        }
        N::ReadStaticConstant(symbol) => {
            3u8.hash(hasher);
            symbol.hash(hasher);
        }
        N::WriteLocal(index, value) => {
            4u8.hash(hasher);
            index.hash(hasher);
            hash_operational_node(value, semantic, hasher)?;
        }
        N::TypeForm(ty) => {
            5u8.hash(hasher);
            semantic.ty(*ty)?.hash(hasher);
        }
        N::TypeValue(ty) => {
            30u8.hash(hasher);
            semantic.ty(*ty)?.hash(hasher);
        }
        N::ReifyKindedResult(inner) => {
            31u8.hash(hasher);
            hash_operational_node(inner, semantic, hasher)?;
        }
        N::DenoteTypeValue { inner, expected_kind } => {
            32u8.hash(hasher);
            semantic.kind(*expected_kind)?.hash(hasher);
            hash_operational_node(inner, semantic, hasher)?;
        }
        N::Membership { subject, target, negated } => {
            29u8.hash(hasher);
            semantic.ty(*target)?.hash(hasher);
            negated.hash(hasher);
            hash_operational_node(subject, semantic, hasher)?;
        }
        N::ProofPredicate { goal, result_type } => {
            24u8.hash(hasher);
            semantic.ty(*result_type)?.hash(hasher);
            let mut goal_hash = telos_type_meta::fingerprint::FingerprintBuilder::new();
            match goal {
                crate::checker::proof_predicate::ProofPredicateGoal::Equivalent { left, right } => {
                    goal_hash.write_u8(0);
                    let left = semantic.ty(*left)?;
                    let right = semantic.ty(*right)?;
                    goal_hash.write_fingerprint(left.min(right));
                    goal_hash.write_fingerprint(left.max(right));
                }
                crate::checker::proof_predicate::ProofPredicateGoal::Subtype { lower, upper } => {
                    goal_hash.write_u8(1);
                    goal_hash.write_fingerprint(semantic.ty(*lower)?);
                    goal_hash.write_fingerprint(semantic.ty(*upper)?);
                }
                crate::checker::proof_predicate::ProofPredicateGoal::Conforms { key } => {
                    goal_hash.write_u8(2);
                    semantic.conformance(key, &mut goal_hash)?;
                }
            }
            goal_hash.finish().hash(hasher);
        }
        N::Binary { op, left, right } => {
            6u8.hash(hasher);
            op.hash(hasher);
            hash_operational_node(left, semantic, hasher)?;
            hash_operational_node(right, semantic, hasher)?;
        }
        N::Unary { op, operand } => {
            7u8.hash(hasher);
            op.hash(hasher);
            hash_operational_node(operand, semantic, hasher)?;
        }
        N::StaticApplication {
            application_ordinal,
            arguments,
        } => {
            8u8.hash(hasher);
            application_ordinal.hash(hasher);
            hash_operational_nodes(arguments, semantic, hasher)?;
        }
        N::StaticConstruction {
            target,
            result_type,
            arguments,
        } => {
            9u8.hash(hasher);
            target.hash(hasher);
            semantic.ty(*result_type)?.hash(hasher);
            hash_operational_nodes(arguments, semantic, hasher)?;
        }
        N::MemberProjection { target, member } => {
            10u8.hash(hasher);
            hash_operational_node(target, semantic, hasher)?;
            member.hash(hasher);
        }
        N::TypeMemberProjection { subject, selector, arguments } => {
            27u8.hash(hasher);
            hash_operational_node(subject, semantic, hasher)?;
            selector.hash(hasher);
            hash_operational_nodes(arguments, semantic, hasher)?;
        }
        N::If {
            condition,
            then_branch,
            else_branch,
        } => {
            11u8.hash(hasher);
            hash_operational_node(condition, semantic, hasher)?;
            hash_operational_node(then_branch, semantic, hasher)?;
            hash_operational_optional(else_branch.as_deref(), semantic, hasher)?;
        }
        N::Sequence { result_type, elements } => {
            12u8.hash(hasher);
            semantic.ty(*result_type)?.hash(hasher);
            hash_operational_nodes(elements, semantic, hasher)?;
        }
        N::Tuple { elements } => {
            13u8.hash(hasher);
            hash_operational_nodes(elements, semantic, hasher)?;
        }
        N::Block {
            local_count,
            statements,
            result,
        } => {
            14u8.hash(hasher);
            local_count.hash(hasher);
            hash_operational_nodes(statements, semantic, hasher)?;
            hash_operational_optional(result.as_deref(), semantic, hasher)?;
        }
        N::Return(value) => {
            15u8.hash(hasher);
            hash_operational_optional(value.as_deref(), semantic, hasher)?;
        }
        N::ReadReceiver => 16u8.hash(hasher),
        N::Call { site, receiver, arguments } => {
            17u8.hash(hasher);
            site.hash(hasher);
            hash_operational_optional(receiver.as_deref(), semantic, hasher)?;
            hash_operational_nodes(arguments, semantic, hasher)?;
        }
        N::BoundFamily {
            provenance,
            receiver,
            receiver_type,
            family_type,
            spec,
            viewer,
            members,
        } => {
            25u8.hash(hasher);
            provenance.hash(hasher);
            semantic.ty(*receiver_type)?.hash(hasher);
            semantic.ty(*family_type)?.hash(hasher);
            spec.hash(hasher);
            viewer.hash(hasher);
            members.hash(hasher);
            hash_operational_node(receiver, semantic, hasher)?;
        }
        N::FamilyCall {
            provenance,
            site,
            family,
            family_type,
            operation,
            arguments,
        } => {
            26u8.hash(hasher);
            provenance.hash(hasher);
            site.hash(hasher);
            semantic.ty(*family_type)?.hash(hasher);
            operation.hash(hasher);
            hash_operational_node(family, semantic, hasher)?;
            hash_operational_nodes(arguments, semantic, hasher)?;
        }
        N::VariantSlotRead(field) => {
            28u8.hash(hasher);
            field.hash(hasher);
        }
        N::ComponentProjection { target, index } => {
            18u8.hash(hasher);
            hash_operational_node(target, semantic, hasher)?;
            index.hash(hasher);
        }
        N::While { condition, body } => {
            19u8.hash(hasher);
            hash_operational_node(condition, semantic, hasher)?;
            hash_operational_node(body, semantic, hasher)?;
        }
        N::Break => 20u8.hash(hasher),
        N::Continue => 21u8.hash(hasher),
        N::Match { scrutinee, arms } => {
            22u8.hash(hasher);
            hash_operational_node(scrutinee, semantic, hasher)?;
            for arm in arms {
                arm.pattern.hash(hasher);
                hash_operational_node(&arm.body, semantic, hasher)?;
            }
        }
        N::Raise => 23u8.hash(hasher),
    }
    Ok(())
}
fn hash_operational_nodes(
    nodes: &[crate::static_definition::OperationalNode],
    semantic: &mut crate::db::static_fingerprint::StaticSemanticFingerprinter<'_>,
    hasher: &mut impl Hasher,
) -> Result<(), String> {
    nodes.len().hash(hasher);
    for node in nodes {
        hash_operational_node(node, semantic, hasher)?;
    }
    Ok(())
}
fn hash_operational_optional(
    node: Option<&crate::static_definition::OperationalNode>,
    semantic: &mut crate::db::static_fingerprint::StaticSemanticFingerprinter<'_>,
    hasher: &mut impl Hasher,
) -> Result<(), String> {
    node.is_some().hash(hasher);
    if let Some(node) = node {
        hash_operational_node(node, semantic, hasher)?;
    }
    Ok(())
}

fn hash_module_static_binding_index(index: &crate::module_bindings::ModuleStaticBindingIndex, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    index.module().hash(hasher);
    for (visible_name, fact) in index.visible_bindings() {
        visible_name.hash(hasher);
        fact.symbol.hash(hasher);
        fact.source_body.hash(hasher);
        fact.source_binding.hash(hasher);
        fact.phase.hash(hasher);
        let state = &fact.state;
        state.name.hash(hasher);
        hash_range(state.range, hasher);
        state.parameter.hash(hasher);
        hash_binding_contract(&state.contract, identity, hasher);
        if let Some(contract) = &state.contract {
            contract.source.is_some().hash(hasher);
            if let Some(source) = contract.source {
                hash_range(source, hasher);
            }
        }
        hash_type_knowledge(&state.current, true, identity, hasher);
        hash_denotation(&state.denotation, identity, hasher);
        hash_binding_consistency(&state.consistency, identity, hasher);
        hash_causal_invalidity(state.causal_invalidity, hasher);
        state.mutable.hash(hasher);
        state.initialization.hash(hasher);
        state.version.hash(hasher);
        state.explanation.hash(hasher);
    }
}

/// Fingerprints the source-facing name mapping and checked facts used to seed
/// ordinary module bindings in static-body analysis.
pub fn module_static_binding_input_fingerprint(index: &crate::module_bindings::ModuleStaticBindingIndex, store: &TypeStore) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    hash_module_static_binding_index(index, &PortableIdentity::new(store), &mut hasher);
    finish_input(hasher)
}

/// Fingerprints stable identities, phase categories, and checked binding
/// states published to semantic consumers.
pub fn module_static_binding_product_fingerprint(index: &crate::module_bindings::ModuleStaticBindingIndex, store: &TypeStore) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    hash_module_static_binding_index(index, &PortableIdentity::new(store), &mut hasher);
    finish_product(hasher)
}

/// Fingerprints a static definition's source/signature and the module binding
/// product consumed by its checked body.
pub fn checked_static_body_source_input_fingerprint(
    definition: &crate::static_definition::StaticDefinition,
    module_binding_fingerprint: Option<ProductFingerprint>,
    store: &TypeStore,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    definition.id.hash(&mut hasher);
    hash_static_definition_signature(&definition.signature, &PortableIdentity::new(store), &mut hasher);
    match &definition.body {
        crate::static_definition::StaticDefinitionBodyRepr::TypeForm(ann) => {
            0u8.hash(&mut hasher);
            hash_ast_structure(ann, &mut hasher);
        }
        crate::static_definition::StaticDefinitionBodyRepr::Expression(expr) => {
            1u8.hash(&mut hasher);
            hash_ast_structure(expr, &mut hasher);
        }
        crate::static_definition::StaticDefinitionBodyRepr::Block(block) => {
            2u8.hash(&mut hasher);
            hash_ast_structure(block, &mut hasher);
        }
        // Imported operational programs retain the checked source input identity.
        crate::static_definition::StaticDefinitionBodyRepr::Operational(program) => {
            3u8.hash(&mut hasher);
            program.input_fingerprint.hash(&mut hasher);
        }
    }
    module_binding_fingerprint.hash(&mut hasher);
    finish_input(hasher)
}

pub fn checked_static_body_input_fingerprint(body: &crate::static_definition::CheckedStaticBody) -> InputFingerprint {
    body.input_fingerprint
}

/// Fingerprints the complete checked-body product, including ordinary checker
/// resolutions, evaluator layout, dependencies, and diagnostics.
///
/// Arena ids (types, kinds, type parameters) are digested by meaning through
/// `store`, so equal bodies fingerprint equally across differently allocated
/// stores. The checker indexes shared with callable bodies use the same
/// walkers as [`callable_body_product_fingerprint`]; source ranges are kept
/// wherever the evaluator or diagnostics read them.
///
/// `CheckedStaticBody` is destructured exhaustively: a new field fails the
/// build until it is hashed or deliberately excluded here.
pub fn checked_static_body_product_fingerprint(
    body: &crate::static_definition::CheckedStaticBody,
    store: &TypeStore,
    values: &crate::static_value::StaticValueStore,
    projects: &ProjectUniverse,
) -> Result<ProductFingerprint, String> {
    use crate::static_definition::CheckedStaticBody;
    let identity = PortableIdentity::new(store);
    let hasher = &mut StableHasher::new();
    let CheckedStaticBody {
        owner,
        unreachable_statements,
        root,
        expressions,
        bindings,
        static_operations,
        static_applications,
        static_constructions,
        member_projections,
        type_member_projections,
        associated_resolutions,
        callable_reference_resolutions,
        family_applications,
        sequence_literals,
        tuple_constructions,
        type_tests,
        match_resolutions,
        pattern_site_resolutions,
        match_test_resolutions,
        static_iteration_lanes,
        static_iteration_products,
        proof_predicates,
        local_proof_graph,
        parameter_bindings,
        kinded_parameters,
        local_slots,
        static_constant_bindings,
        static_constant_reads,
        module_binding_fingerprint,
        input_fingerprint,
        dependencies,
        result,
        diagnostics,
    } = body;
    owner.hash(hasher);
    hash_callable_proof_graph(local_proof_graph, &identity, hasher);
    hash_static_body_root(root, store, values, projects, hasher)?;
    unreachable_statements.len().hash(hasher);
    for range in unreachable_statements.iter() {
        hash_range(*range, hasher);
    }

    expressions.len().hash(hasher);
    for (expression_id, expression) in expressions.iter() {
        // Ordinary callable fingerprints treat ranges as incidental; the
        // static evaluator and its diagnostics read them, so keep them here.
        hash_range(expression.range, hasher);
        hash_expression_analysis(expression_id, expression, &[], &identity, BodyCoordinateFingerprint::Absolute, hasher);
    }
    bindings.len().hash(hasher);
    for (binding_id, binding) in bindings.iter() {
        binding.name.hash(hasher);
        binding.parameter.hash(hasher);
        hash_range(binding.range, hasher);
        hash_binding_state(binding_id, binding, &identity, hasher);
    }

    hash_type_tests(type_tests, &identity, BodyCoordinateFingerprint::Absolute, hasher);
    static_operations.len().hash(hasher);
    for (expression, operation) in static_operations.iter() {
        expression.hash(hasher);
        operation.expression.hash(hasher);
        operation.callable.hash(hasher);
        operation.operation.hash(hasher);
    }
    static_applications.len().hash(hasher);
    for application in static_applications.iter() {
        hash_checked_static_application(application, &identity, hasher);
    }
    static_constructions.len().hash(hasher);
    for (expression, construction) in static_constructions.iter() {
        expression.hash(hasher);
        construction.expression.hash(hasher);
        construction.target.hash(hasher);
        identity.ty(construction.result_type).hash(hasher);
        construction.arguments.len().hash(hasher);
        for argument in construction.arguments.iter() {
            argument.expression.hash(hasher);
            match &argument.payload {
                crate::static_definition::CheckedStaticPayloadId::DataComponent(id) => {
                    0u8.hash(hasher);
                    id.hash(hasher);
                }
                crate::static_definition::CheckedStaticPayloadId::VariantField(id) => {
                    1u8.hash(hasher);
                    id.hash(hasher);
                }
                crate::static_definition::CheckedStaticPayloadId::PackPositional(index) => {
                    2u8.hash(hasher);
                    index.hash(hasher);
                }
                crate::static_definition::CheckedStaticPayloadId::PackLabeled(label) => {
                    3u8.hash(hasher);
                    label.hash(hasher);
                }
                crate::static_definition::CheckedStaticPayloadId::PackExpansion(mode) => {
                    4u8.hash(hasher);
                    match mode {
                        telos_ast::ast::ExpansionMode::Positional => 0u8.hash(hasher),
                        telos_ast::ast::ExpansionMode::Labeled => 1u8.hash(hasher),
                        telos_ast::ast::ExpansionMode::Complete => 2u8.hash(hasher),
                    }
                }
            }
        }
    }
    member_projections.len().hash(hasher);
    for (expression, projection) in member_projections.iter() {
        expression.hash(hasher);
        hash_member_projection(projection, &identity, hasher);
    }
    type_member_projections.len().hash(hasher);
    if !type_member_projections.is_empty() {
        let mut semantic = crate::db::static_fingerprint::StaticSemanticFingerprinter::new(store, values, None, projects);
        for (expression, projection) in type_member_projections.iter() {
            expression.hash(hasher);
            hash_operational_node(projection, &mut semantic, hasher)?;
        }
    }
    hash_associated_resolutions(associated_resolutions, &identity, hasher);
    hash_callable_reference_resolutions(callable_reference_resolutions, &identity, hasher);
    hash_family_application_resolutions(family_applications, &identity, hasher);
    hash_sequence_literals(sequence_literals, &identity, BodyCoordinateFingerprint::Absolute, hasher);
    hash_tuple_constructions(tuple_constructions, &identity, BodyCoordinateFingerprint::Absolute, hasher);
    hash_match_resolutions(match_resolutions, &identity, BodyCoordinateFingerprint::Absolute, hasher);
    hash_pattern_site_resolutions(pattern_site_resolutions, &identity, BodyCoordinateFingerprint::Absolute, hasher);
    match_test_resolutions.len().hash(hasher);
    for (expr_id, res) in match_test_resolutions.iter() {
        expr_id.hash(hasher);
        res.negated.hash(hasher);
        res.classification.hash(hasher);
        hash_pattern_resolution(&res.pattern, &identity, hasher);
    }
    static_iteration_lanes.len().hash(hasher);
    for (expression, lane) in static_iteration_lanes.iter() {
        expression.hash(hasher);
        lane.source_expression.hash(hasher);
        hash_range(lane.source_range, hasher);
        identity.ty(lane.source_type).hash(hasher);
        match &lane.mode {
            crate::checker::static_iteration::StaticIterationMode::PackValues => 0u8.hash(hasher),
            crate::checker::static_iteration::StaticIterationMode::TypePackTerms => 1u8.hash(hasher),
            crate::checker::static_iteration::StaticIterationMode::OrderedProductValues { origin } => {
                2u8.hash(hasher);
                origin.hash(hasher);
            }
            crate::checker::static_iteration::StaticIterationMode::OrderedProductTypes { origin } => {
                3u8.hash(hasher);
                origin.hash(hasher);
            }
            crate::checker::static_iteration::StaticIterationMode::UnorderedProductValues => 4u8.hash(hasher),
            crate::checker::static_iteration::StaticIterationMode::UnorderedProductFields => 5u8.hash(hasher),
            crate::checker::static_iteration::StaticIterationMode::ReflectedPack => 6u8.hash(hasher),
        }
        match &lane.item_domain {
            crate::checker::static_iteration::StaticIterationItemDomain::Uniform(item) => {
                0u8.hash(hasher);
                identity.type_knowledge(item).hash(hasher);
            }
            crate::checker::static_iteration::StaticIterationItemDomain::FiniteExact(items) => {
                1u8.hash(hasher);
                items.len().hash(hasher);
                for item in items.iter() {
                    identity.type_knowledge(item).hash(hasher);
                }
            }
            crate::checker::static_iteration::StaticIterationItemDomain::Unknown(item) => {
                2u8.hash(hasher);
                identity.type_knowledge(item).hash(hasher);
            }
        }
        match &lane.item_type_forms {
            Some(forms) => {
                1u8.hash(hasher);
                forms.len().hash(hasher);
                for form in forms.iter() {
                    identity.ty(*form).hash(hasher);
                }
            }
            None => 0u8.hash(hasher),
        }
    }
    proof_predicates.len().hash(hasher);
    for (expression, predicate) in proof_predicates.iter() {
        expression.hash(hasher);
        predicate.expression.hash(hasher);
        hash_range(predicate.range, hasher);
        match &predicate.goal {
            crate::checker::proof_predicate::ProofPredicateGoal::Equivalent { left, right } => {
                0u8.hash(hasher);
                identity.ty(*left).hash(hasher);
                identity.ty(*right).hash(hasher);
            }
            crate::checker::proof_predicate::ProofPredicateGoal::Subtype { lower, upper } => {
                1u8.hash(hasher);
                identity.ty(*lower).hash(hasher);
                identity.ty(*upper).hash(hasher);
            }
            crate::checker::proof_predicate::ProofPredicateGoal::Conforms { key } => {
                2u8.hash(hasher);
                identity.generic_conformance_key(key).hash(hasher);
            }
        }
        identity.ty(predicate.result_type).hash(hasher);
    }

    static_iteration_products.len().hash(hasher);
    for (path, products) in static_iteration_products.iter() {
        path.len().hash(hasher);
        for frame in path {
            frame.source_expression.hash(hasher);
            frame.item_index.hash(hasher);
        }
        products.expressions.len().hash(hasher);
        for (expression_id, expression) in &products.expressions {
            hash_range(expression.range, hasher);
            hash_expression_analysis(expression_id, expression, &[], &identity, BodyCoordinateFingerprint::Absolute, hasher);
        }
        products.unreachable_statements.len().hash(hasher);
        for range in &products.unreachable_statements {
            hash_range(*range, hasher);
        }
        hash_type_tests(&products.type_tests, &identity, BodyCoordinateFingerprint::Absolute, hasher);
        products.lanes.len().hash(hasher);
        for (expression, lane) in &products.lanes {
            expression.hash(hasher);
            lane.source_expression.hash(hasher);
            hash_range(lane.source_range, hasher);
            identity.ty(lane.source_type).hash(hasher);
            match &lane.mode {
                crate::checker::static_iteration::StaticIterationMode::PackValues => 0u8.hash(hasher),
                crate::checker::static_iteration::StaticIterationMode::TypePackTerms => 1u8.hash(hasher),
                crate::checker::static_iteration::StaticIterationMode::OrderedProductValues { origin } => {
                    2u8.hash(hasher);
                    origin.hash(hasher);
                }
                crate::checker::static_iteration::StaticIterationMode::OrderedProductTypes { origin } => {
                    3u8.hash(hasher);
                    origin.hash(hasher);
                }
                crate::checker::static_iteration::StaticIterationMode::UnorderedProductValues => 4u8.hash(hasher),
                crate::checker::static_iteration::StaticIterationMode::UnorderedProductFields => 5u8.hash(hasher),
                crate::checker::static_iteration::StaticIterationMode::ReflectedPack => 6u8.hash(hasher),
            }
            match &lane.item_domain {
                crate::checker::static_iteration::StaticIterationItemDomain::Uniform(item) => {
                    0u8.hash(hasher);
                    identity.type_knowledge(item).hash(hasher);
                }
                crate::checker::static_iteration::StaticIterationItemDomain::FiniteExact(items) => {
                    1u8.hash(hasher);
                    items.len().hash(hasher);
                    for item in items.iter() {
                        identity.type_knowledge(item).hash(hasher);
                    }
                }
                crate::checker::static_iteration::StaticIterationItemDomain::Unknown(item) => {
                    2u8.hash(hasher);
                    identity.type_knowledge(item).hash(hasher);
                }
            }
            match &lane.item_type_forms {
                Some(forms) => {
                    1u8.hash(hasher);
                    forms.len().hash(hasher);
                    for form in forms.iter() {
                        identity.ty(*form).hash(hasher);
                    }
                }
                None => 0u8.hash(hasher),
            }
        }
        products.proof_predicates.len().hash(hasher);
        for (expression, predicate) in &products.proof_predicates {
            expression.hash(hasher);
            predicate.expression.hash(hasher);
            hash_range(predicate.range, hasher);
            match &predicate.goal {
                crate::checker::proof_predicate::ProofPredicateGoal::Equivalent { left, right } => {
                    0u8.hash(hasher);
                    identity.ty(*left).hash(hasher);
                    identity.ty(*right).hash(hasher);
                }
                crate::checker::proof_predicate::ProofPredicateGoal::Subtype { lower, upper } => {
                    1u8.hash(hasher);
                    identity.ty(*lower).hash(hasher);
                    identity.ty(*upper).hash(hasher);
                }
                crate::checker::proof_predicate::ProofPredicateGoal::Conforms { key } => {
                    2u8.hash(hasher);
                    identity.generic_conformance_key(key).hash(hasher);
                }
            }
            identity.ty(predicate.result_type).hash(hasher);
        }
    }

    parameter_bindings.len().hash(hasher);
    for (index, binding) in parameter_bindings.iter() {
        index.hash(hasher);
        binding.hash(hasher);
    }
    kinded_parameters.len().hash(hasher);
    for (index, parameter) in kinded_parameters.iter() {
        index.hash(hasher);
        identity.type_parameter(*parameter).hash(hasher);
    }
    local_slots.len().hash(hasher);
    for (binding, slot) in local_slots.iter() {
        binding.hash(hasher);
        slot.hash(hasher);
    }
    static_constant_bindings.len().hash(hasher);
    for (binding, symbol) in static_constant_bindings.iter() {
        binding.hash(hasher);
        symbol.hash(hasher);
    }
    static_constant_reads.hash(hasher);
    module_binding_fingerprint.hash(hasher);
    input_fingerprint.hash(hasher);
    dependencies.len().hash(hasher);
    for dependency in dependencies.iter() {
        hash_semantic_dependency(dependency, &identity, hasher);
    }
    identity.static_value_domain(result).hash(hasher);
    diagnostics.len().hash(hasher);
    for diagnostic in diagnostics.iter() {
        hash_portable_diagnostic(diagnostic, &identity, hasher);
    }
    Ok(finish_product(std::mem::replace(hasher, StableHasher::new())))
}

/// Hashes one checked static application: target, signature and arguments.
fn hash_checked_static_application(
    application: &crate::static_definition::CheckedStaticApplication,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    use crate::static_definition::{CheckedStaticApplication, CheckedStaticApplicationArgument};
    let CheckedStaticApplication {
        id,
        expression,
        // Provenance, but the evaluator's AST continuation lookup keys on it.
        source_range,
        target,
        signature,
        arguments,
    } = application;
    id.hash(hasher);
    expression.hash(hasher);
    hash_range(*source_range, hasher);
    target.hash(hasher);
    hash_static_definition_signature(signature, identity, hasher);
    arguments.len().hash(hasher);
    for argument in arguments.iter() {
        match argument {
            CheckedStaticApplicationArgument::Kinded { parameter_index, term } => {
                0u8.hash(hasher);
                parameter_index.hash(hasher);
                identity.ty(*term).hash(hasher);
            }
            CheckedStaticApplicationArgument::KindedExpression { parameter_index, expression } => {
                1u8.hash(hasher);
                parameter_index.hash(hasher);
                expression.hash(hasher);
            }
            CheckedStaticApplicationArgument::Value { parameter_index, expression } => {
                2u8.hash(hasher);
                parameter_index.hash(hasher);
                expression.hash(hasher);
            }
        }
    }
}

/// Hashes a static definition's checked signature by meaning.
fn hash_static_definition_signature(
    signature: &crate::static_definition::StaticDefinitionSignature,
    identity: &PortableIdentity<'_>,
    hasher: &mut impl Hasher,
) {
    let crate::static_definition::StaticDefinitionSignature {
        parameters,
        result_domain,
        generic_signature,
        where_clause,
    } = signature;
    parameters.len().hash(hasher);
    for parameter in parameters.iter() {
        parameter.name.hash(hasher);
        identity.static_value_domain(&parameter.domain).hash(hasher);
        parameter.mode.hash(hasher);
        parameter.index.hash(hasher);
        parameter.type_parameter_id.map(|id| identity.type_parameter(id)).hash(hasher);
        hash_range(parameter.range, hasher);
    }
    identity.static_value_domain(result_domain).hash(hasher);
    match generic_signature {
        Some(generic) => {
            1u8.hash(hasher);
            hash_generic_signature_portable(generic, identity, hasher);
        }
        None => 0u8.hash(hasher),
    }
    // Syntax, not a checked product: same policy as the definition body.
    hash_ast_structure(where_clause, hasher);
}

/// Hashes one symbolic member projection by meaning.
fn hash_member_projection(projection: &crate::member_projection::MemberProjection, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    use crate::member_projection::{MemberDeclarationIdentity, MemberProjection, MemberProjectionArgument, MemberProjectionSubject};
    let MemberProjection {
        subject,
        member,
        arguments,
        evidence,
        result_domain,
    } = projection;
    match subject {
        MemberProjectionSubject::Type(ty) => {
            0u8.hash(hasher);
            identity.ty(*ty).hash(hasher);
        }
        MemberProjectionSubject::RecordRow(row) => {
            1u8.hash(hasher);
            identity.record_row(*row).hash(hasher);
        }
        // The checker never produces value subjects for checked bodies; a
        // raw ref is store-relative, so this can only over-invalidate.
        MemberProjectionSubject::Value(value) => {
            2u8.hash(hasher);
            value.hash(hasher);
        }
    }
    match member {
        MemberDeclarationIdentity::TypeMember(id) => {
            0u8.hash(hasher);
            id.hash(hasher);
        }
        MemberDeclarationIdentity::TraitAssociated { trait_ref, requirement } => {
            1u8.hash(hasher);
            identity.trait_ref(trait_ref).hash(hasher);
            requirement.hash(hasher);
        }
        MemberDeclarationIdentity::Intrinsic(operation) => {
            2u8.hash(hasher);
            operation.hash(hasher);
        }
    }
    arguments.len().hash(hasher);
    for argument in arguments.iter() {
        match argument {
            MemberProjectionArgument::Kinded(argument) => {
                0u8.hash(hasher);
                identity.type_member_argument(argument).hash(hasher);
            }
            // As above: unreachable from the checker, over-invalidates at worst.
            MemberProjectionArgument::Value(value) => {
                1u8.hash(hasher);
                value.hash(hasher);
            }
        }
    }
    evidence.as_ref().map(|key| identity.generic_conformance_key(key)).hash(hasher);
    identity.static_value_domain(result_domain).hash(hasher);
}

/// Hashes one semantic dependency; only conformance keys embed arena ids.
fn hash_semantic_dependency(dependency: &crate::checker::analysis::SemanticDependency, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    use crate::checker::analysis::SemanticDependency as D;
    match dependency {
        D::GenericConformance(key) => {
            u8::MAX.hash(hasher);
            identity.generic_conformance_key(key).hash(hasher);
        }
        D::DeclarationShell(_)
        | D::TraitHeader(_)
        | D::CallableSignature(_)
        | D::CallableDeclarationContract(_)
        | D::FieldSignature(_)
        | D::DeclarationSurface(_)
        | D::TraitSurface(_)
        | D::ConformanceDispatch(_)
        | D::TraitDispatchBucket(_)
        | D::HierarchyEdge(_)
        | D::LinkedInterface(_)
        | D::DataDeclaration(_)
        | D::EnumDeclaration(_)
        | D::AssociatedSurface(_)
        | D::TypeMemberDeclaration(_)
        | D::StaticDomainCaseCatalog(_)
        | D::StaticCaseSignature(_)
        | D::StaticDefinition(_)
        | D::StaticConstant(_)
        | D::ModuleStaticBindingCatalog(_)
        | D::ConstructorInitialization(_)
        | D::ResolvedImport(_)
        | D::LinkedName(..)
        | D::PublicExport(..)
        | D::ModuleStaticBindings(_)
        | D::ModuleBehaviorCatalog(_)
        | D::ModuleBehaviorRoute(..) => dependency.hash(hasher),
    }
}

/// Hashes diagnostic guidance, which names types and parameters by arena id.
/// Hashes a diagnostic with its guidance for a persisted fingerprint.
///
/// `Debug` text is not usable here: it prints the snapshot-local
/// `root_cause` allocator id and the raw `TypeId`s inside guidance.
fn hash_portable_diagnostic(diagnostic: &SemanticDiagnostic, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    hash_semantic_diagnostic(diagnostic, hasher);
    diagnostic.guidance.len().hash(hasher);
    for guidance in &diagnostic.guidance {
        hash_diagnostic_guidance(guidance, identity, hasher);
    }
}

fn hash_diagnostic_guidance(guidance: &crate::diagnostic::DiagnosticGuidance, identity: &PortableIdentity<'_>, hasher: &mut impl Hasher) {
    use crate::diagnostic::DiagnosticGuidance as G;
    match guidance {
        G::ChangeAnnotation { range, ty } => {
            0u8.hash(hasher);
            hash_range(*range, hasher);
            identity.ty(*ty).hash(hasher);
        }
        G::SupplyAssignableValue { expected } => {
            1u8.hash(hasher);
            identity.ty(*expected).hash(hasher);
        }
        G::UseCallableShape { callable } => {
            2u8.hash(hasher);
            callable.hash(hasher);
        }
        G::EstablishTypeEvidence { range, expected } => {
            3u8.hash(hasher);
            hash_range(*range, hasher);
            expected.map(|ty| identity.ty(ty)).hash(hasher);
        }
        G::ResolveGenericParameter { parameter } => {
            4u8.hash(hasher);
            identity.type_parameter(*parameter).hash(hasher);
        }
    }
}

/// Fingerprints a static constant's targeted initializer source and declared type.
pub fn static_constant_input_fingerprint(
    id: &crate::static_constant::StaticConstantId,
    initializer: &telos_ast::ast::Expr,
    annotation: Option<&telos_ast::ast::TypeAnnotation>,
    expected_type: Option<crate::types::id::TypeId>,
    store: &TypeStore,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    id.hash(&mut hasher);
    hash_ast_structure(initializer, &mut hasher);
    hash_ast_structure(&annotation, &mut hasher);
    expected_type.map(|ty| PortableIdentity::new(store).ty(ty)).hash(&mut hasher);
    finish_input(hasher)
}

/// Fingerprints the reduced static constant product, including evaluated content,
/// outcome, and diagnostics.
pub fn static_constant_product_fingerprint(
    product: &crate::static_constant::StaticConstantProduct,
    store: &crate::static_value::StaticValueStore,
    types: &crate::types::store::TypeStore,
    projects: &telos_modules::ProjectUniverse,
) -> Result<ProductFingerprint, String> {
    let mut hasher = StableHasher::new();
    let mut semantic = crate::db::static_fingerprint::StaticSemanticFingerprinter::new(types, store, product.residuals.as_deref(), projects);
    semantic.constant_owner(&product.id)?.hash(&mut hasher);
    let record_key_static_constant_reads = product
        .authority
        .as_ref()
        .map(|authority| authority.record_key_static_constant_reads.as_ref())
        .or_else(|| product.checked.as_ref().map(|checked| checked.record_key_static_constant_reads.as_ref()));
    match record_key_static_constant_reads {
        Some(reads) => {
            1u8.hash(&mut hasher);
            reads.len().hash(&mut hasher);
            for read in reads {
                semantic
                    .constant_owner(&crate::static_constant::StaticConstantId(read.clone()))?
                    .hash(&mut hasher);
            }
        }
        None => 0u8.hash(&mut hasher),
    }
    if let Some(imported) = &product.imported {
        imported.value_fingerprint.hash(&mut hasher);
        imported.dependency_fingerprint.hash(&mut hasher);
    }
    let result_type = product
        .authority
        .as_ref()
        .and_then(|authority| authority.result_type)
        .or_else(|| product.checked.as_ref().and_then(|checked| checked.result_type));
    match result_type {
        Some(result_type) => {
            1u8.hash(&mut hasher);
            semantic.ty(result_type)?.hash(&mut hasher);
        }
        None => 0u8.hash(&mut hasher),
    }
    match &product.outcome {
        crate::static_eval::StaticEvalOutcome::Reduced(val_ref) => {
            0u8.hash(&mut hasher);
            semantic.value(*val_ref)?.hash(&mut hasher);
        }
        crate::static_eval::StaticEvalOutcome::ReducedKinded(type_id) => {
            1u8.hash(&mut hasher);
            semantic.ty(*type_id)?.hash(&mut hasher);
        }
        crate::static_eval::StaticEvalOutcome::Symbolic(residual_ref) => {
            2u8.hash(&mut hasher);
            semantic.residual(*residual_ref)?.hash(&mut hasher);
        }
        crate::static_eval::StaticEvalOutcome::Invalid(err) => {
            3u8.hash(&mut hasher);
            hash_static_eval_error(err, &mut hasher);
        }
        crate::static_eval::StaticEvalOutcome::Recursive(cycle) => {
            4u8.hash(&mut hasher);
            cycle.cycle_start.hash(&mut hasher);
            cycle.applications.len().hash(&mut hasher);
            for frame in cycle.applications.iter() {
                frame.definition.hash(&mut hasher);
            }
        }
        crate::static_eval::StaticEvalOutcome::BudgetExceeded(_) => {
            5u8.hash(&mut hasher);
        }
        crate::static_eval::StaticEvalOutcome::Cancelled => {
            6u8.hash(&mut hasher);
        }
        crate::static_eval::StaticEvalOutcome::Unknown(reason) => {
            7u8.hash(&mut hasher);
            reason.hash(&mut hasher);
        }
        crate::static_eval::StaticEvalOutcome::Blocked(reason) => {
            8u8.hash(&mut hasher);
            hash_block_reason(reason, &mut hasher);
        }
        crate::static_eval::StaticEvalOutcome::Dynamic(obligation) => {
            9u8.hash(&mut hasher);
            obligation.reason.hash(&mut hasher);
        }
    }
    let identity = PortableIdentity::new(types);
    for diag in product.diagnostics.iter() {
        hash_portable_diagnostic(diag, &identity, &mut hasher);
    }
    Ok(finish_product(hasher))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::evidence::EvidenceStatus;

    // Deliberately allocate unrelated nominal types and static domains
    // before the tested declaration in one store. The old algorithm must
    // discriminate the allocation order; the new one must discriminate
    // only semantic edits.
    #[test]
    fn data_declaration_fingerprints_survive_independent_store_allocation() {
        use crate::algebraic_semantics::{AlgebraicStaticCapability, StaticAlgebraicDeclarationInfo};
        use crate::data_semantics::*;
        use crate::declaration_type::DeclaredTypeBasis;
        use crate::identity::{DataComponentId, DataConstructorId, DeclarationId};
        use crate::types::parameter::{GenericConstraint, GenericSignature, TypeParameterData, TypeParameterOwner, TypeTerm};
        use std::sync::Arc;
        use telos_modules::{ModuleComponent, ModuleId, ModulePath};
        let module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("data_fp_probe").unwrap()]));
        let owner = DeclarationId::new(module.clone(), "Payload".into());
        let unrelated = DeclarationId::new(module.clone(), "Unrelated".into());
        let value = DeclarationId::new(module.clone(), "Value".into());
        let other = DeclarationId::new(module, "Other".into());
        let make = |shift: bool, edit: bool| {
            let mut store = TypeStore::new();
            if shift {
                store.nominal(unrelated.clone());
                let domain = store.nominal_static_domain(unrelated.clone());
                store.intern_static_constructor(domain, unrelated.clone(), "Unrelated", Box::new([]));
            }
            let root = store.nominal(owner.clone());
            let component_type = store.nominal(if edit { other.clone() } else { value.clone() });
            let binder = TypeParameterOwner::Declaration(owner.clone());
            let parameter = store.intern_type_parameter(TypeParameterData::new(binder.clone(), 0, "T", KindId::TYPE));
            let term = store.parameter_form(parameter);
            let signature = GenericSignature {
                owner: binder,
                parameters: Box::new([parameter]),
                parameter_kinds: Box::new([KindId::TYPE]),
                parameter_kind_shapes: Box::new(["Type".into()]),
                parameter_variances: Box::new([crate::types::Variance::Invariant]),
                parameter_modes: Box::new([crate::types::parameter::GenericParameterMode::Single]),
                constraint_shapes: Box::new([]),
                constraints: Box::new([GenericConstraint::Subtype {
                    lower: TypeTerm::Canonical(term),
                    upper: TypeTerm::Canonical(component_type),
                }]),
            };
            let declared = DeclaredTypeFact::known(TypeTerm::Canonical(component_type), DeclaredTypeBasis::SourceAnnotation);
            let component = DataComponentSemantic {
                id: DataComponentId::new(owner.clone(), 0),
                local_name: "value".into(),
                external_label: None,
                declared_type: declared.clone(),
                source: None,
            };
            let constructor = DataConstructorSignature {
                constructor: DataConstructorId::new(owner.clone()),
                visibility: telos_common::modifier::Visibility::Public,
                parameters: Box::new([DataConstructorParameter {
                    component: component.id.clone(),
                    external_label: None,
                    local_name: "value".into(),
                    declared_type: declared,
                }]),
                result_type_template: root,
                source: None,
            };
            let domain = store.nominal_static_domain(owner.clone());
            let static_constructor = store.intern_static_constructor(domain, owner.clone(), "Payload", Box::new([KindId::TYPE]));
            let info = DataInfo {
                owner: owner.clone(),
                root_form: root,
                generic_signature: Some(signature),
                static_capability: AlgebraicStaticCapability::DeclaredConst,
                static_data: Some(StaticAlgebraicDeclarationInfo {
                    domain,
                    constructors: Box::new([static_constructor]),
                }),
                shape: DataShape::Record,
                components: Box::new([component.clone()]),
                constructor,
                shape_template: DataProductShapeTemplate {
                    shape: DataShape::Record,
                    contributions: Box::new([DataProductContribution::Component(component)]),
                },
                constructor_template: None,
                source: None,
            };
            (
                store,
                crate::db::product::DataDeclarationProduct {
                    info: Arc::new(info),
                    diagnostics: Arc::from([]),
                },
            )
        };
        let (a_store, a) = make(false, false);
        let (b_store, b) = make(true, false);
        let (c_store, c) = make(true, true);
        assert_ne!(a_store.id(), b_store.id());
        assert_ne!(a.info.root_form, b.info.root_form);
        assert_ne!(a.info.components[0].declared_type, b.info.components[0].declared_type);
        assert_ne!(a.info.static_data, b.info.static_data);
        assert_ne!(legacy_data_declaration_input_fingerprint(&a), legacy_data_declaration_input_fingerprint(&b));
        assert_ne!(legacy_data_declaration_product_fingerprint(&a), legacy_data_declaration_product_fingerprint(&b));
        assert_eq!(
            data_declaration_input_fingerprint(&a, &a_store),
            data_declaration_input_fingerprint(&b, &b_store)
        );
        assert_eq!(
            data_declaration_product_fingerprint(&a, &a_store),
            data_declaration_product_fingerprint(&b, &b_store)
        );
        assert_ne!(
            data_declaration_input_fingerprint(&b, &b_store),
            data_declaration_input_fingerprint(&c, &c_store)
        );
        assert_ne!(
            data_declaration_product_fingerprint(&b, &b_store),
            data_declaration_product_fingerprint(&c, &c_store)
        );
        // The edited store uses the same slots, but they denote different
        // semantics. This also catches old false-green fingerprints.
        assert_eq!(legacy_data_declaration_product_fingerprint(&b), legacy_data_declaration_product_fingerprint(&c));
        eprintln!("legacy input/product diverge across allocation order and legacy product aliases real edit; portable fingerprints stable and edit-sensitive");
    }

    #[test]
    fn enum_declaration_fingerprints_survive_independent_store_allocation_and_cover_semantics() {
        use crate::algebraic_semantics::{AlgebraicStaticCapability, StaticAlgebraicDeclarationInfo};
        use crate::declaration_type::DeclaredTypeBasis;
        use crate::enum_semantics::{
            AlgebraicCasePayloadKind, EnumInfo, VariantConstructorParameter, VariantConstructorSignature, VariantFieldSemantic, VariantInfo, VariantShape,
            VariantVisibility,
        };
        use crate::identity::{DeclarationId, VariantConstructorId, VariantFamilyId, VariantFieldId, VariantId};
        use crate::surface::MemberVisibility;
        use crate::types::TypeTerm;
        use crate::types::case_environment::CaseTypeEnvironment;
        use std::sync::Arc;
        use telos_common::selector::Selector;
        use telos_modules::{ModuleComponent, ModuleId, ModulePath};

        let module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("enum_fp_probe").unwrap()]));
        let owner = DeclarationId::new(module.clone(), "Choice".into());
        let unrelated = DeclarationId::new(module.clone(), "Unrelated".into());
        let value = DeclarationId::new(module.clone(), "Value".into());
        let other = DeclarationId::new(module, "Other".into());

        let make = |shift: bool, edit: bool| {
            let mut store = TypeStore::new();
            if shift {
                store.nominal(unrelated.clone());
                let unrelated_variant = VariantId::new(unrelated.clone(), Selector::decode("Noise"));
                store.intern_variant_identity(unrelated_variant);
                let domain = store.nominal_static_domain(unrelated.clone());
                store.intern_static_constructor(domain, unrelated.clone(), "Unrelated", Box::new([]));
            }

            let root = store.nominal(owner.clone());
            let payload_type = store.nominal(if edit { other.clone() } else { value.clone() });
            let variant_id = VariantId::new(owner.clone(), Selector::decode("Item(_)"));
            let type_handle = store.intern_variant_identity(variant_id.clone());
            let exact_case_template = store.exact_case_type(&variant_id, root).unwrap();
            let field_id = VariantFieldId::new(variant_id.clone(), 0);
            let declared = DeclaredTypeFact::known(TypeTerm::Canonical(payload_type), DeclaredTypeBasis::SourceAnnotation);
            let field = VariantFieldSemantic {
                id: field_id.clone(),
                local_name: "value".into(),
                external_label: None,
                declared_type: declared.clone(),
                source: None,
            };
            let constructor = VariantConstructorSignature {
                constructor: VariantConstructorId::new(variant_id.clone()),
                generic_signature: None,
                parameters: Box::new([VariantConstructorParameter {
                    field: field_id,
                    external_label: None,
                    local_name: "value".into(),
                    declared_type: declared,
                }]),
                result_type_template: root,
                exact_case_template,
                source: None,
            };
            let variant = Arc::new(VariantInfo {
                id: variant_id.clone(),
                type_handle,
                family: variant_id.family(),
                shape: VariantShape::Constructor,
                payload_kind: AlgebraicCasePayloadKind::Tuple,
                fields: Box::new([field]),
                result_type_template: root,
                exact_case_template,
                case_environment: CaseTypeEnvironment::default(),
                constructor: Some(constructor),
                visibility: VariantVisibility {
                    name: MemberVisibility::Public,
                    construct: MemberVisibility::Public,
                    payload: MemberVisibility::Public,
                },
                source: None,
            });
            let domain = store.nominal_static_domain(owner.clone());
            let static_constructor = store.intern_static_constructor(domain, owner.clone(), "Choice", Box::new([]));
            let info = Arc::new(EnumInfo {
                owner: owner.clone(),
                root_form: root,
                generic_signature: None,
                static_data: Some(StaticAlgebraicDeclarationInfo {
                    domain,
                    constructors: Box::new([static_constructor]),
                }),
                static_capability: AlgebraicStaticCapability::DeclaredConst,
                default_result_type: root,
                variants: Box::new([variant_id.clone()]),
                variant_families: Box::new([VariantFamilyId::new(owner.clone(), "Item")]),
                source: None,
            });
            (
                store,
                crate::db::product::EnumDeclarationProduct {
                    info,
                    variants: Arc::from([variant]),
                    diagnostics: Arc::from([]),
                },
            )
        };

        let (a_store, a) = make(false, false);
        let (b_store, b) = make(true, false);
        let (c_store, c) = make(true, true);

        assert_ne!(a.info.root_form, b.info.root_form);
        assert_ne!(a.variants[0].type_handle, b.variants[0].type_handle);
        assert_ne!(legacy_enum_declaration_input_fingerprint(&a), legacy_enum_declaration_input_fingerprint(&b));
        assert_ne!(legacy_enum_declaration_product_fingerprint(&a), legacy_enum_declaration_product_fingerprint(&b));

        assert_eq!(
            enum_declaration_input_fingerprint(&a, &a_store),
            enum_declaration_input_fingerprint(&b, &b_store)
        );
        assert_eq!(
            enum_declaration_product_fingerprint(&a, &a_store),
            enum_declaration_product_fingerprint(&b, &b_store)
        );
        assert_ne!(
            enum_declaration_input_fingerprint(&b, &b_store),
            enum_declaration_input_fingerprint(&c, &c_store)
        );
        assert_ne!(
            enum_declaration_product_fingerprint(&b, &b_store),
            enum_declaration_product_fingerprint(&c, &c_store)
        );

        let mut visibility_edit = b.clone();
        Arc::make_mut(&mut visibility_edit.variants)[0] = {
            let mut variant = (*visibility_edit.variants[0]).clone();
            variant.visibility.payload = MemberVisibility::Private;
            Arc::new(variant)
        };
        assert_ne!(
            enum_declaration_product_fingerprint(&b, &b_store),
            enum_declaration_product_fingerprint(&visibility_edit, &b_store),
            "variant visibility is semantic product authority"
        );

        eprintln!("legacy enum fingerprints are allocation-sensitive; portable fingerprints are allocation-stable, edit-sensitive, and cover visibility");
    }

    #[test]
    fn streamed_option_sequence_hash_matches_vec_hash() {
        for values in [None, Some(Vec::new()), Some(vec![3_u64, 19, 28])] {
            let mut expected = StableHasher::new();
            values.hash(&mut expected);

            let mut actual = StableHasher::new();
            match values.as_deref() {
                None => hash_option_u64_sequence(false, 0, std::iter::empty::<u64>(), &mut actual),
                Some(values) => hash_option_u64_sequence(true, values.len(), values.iter().copied(), &mut actual),
            }
            assert_eq!(actual.finish(), expected.finish(), "values={values:?}");
        }
    }

    #[test]
    fn streamed_sorted_slice_hash_matches_sorted_vector_hash() {
        for values in [&[][..], &[1_u8, 2, 3], &[3_u8, 1, 2, 1, 3]] {
            let mut expected = values.to_vec();
            expected.sort();
            let mut expected_hasher = StableHasher::new();
            for value in &expected {
                value.hash(&mut expected_hasher);
            }

            let mut actual_hasher = StableHasher::new();
            hash_sorted_slice_without_allocation(values, &mut actual_hasher);
            assert_eq!(actual_hasher.finish(), expected_hasher.finish(), "values={values:?}");
        }
    }

    #[test]
    fn analysis_map_hash_matches_sorted_vector_hash() {
        for source in [
            std::collections::BTreeMap::new(),
            std::collections::BTreeMap::from([(3_u32, 19_u64), (1, 28), (2, 7)]),
        ] {
            let entries = crate::checker::analysis_map::AnalysisMap::from_source(source);
            let expected_entries = entries.iter().collect::<Vec<_>>();
            let mut expected = StableHasher::new();
            expected_entries.hash(&mut expected);

            let mut actual = StableHasher::new();
            entries.hash(&mut actual);
            assert_eq!(actual.finish(), expected.finish());
        }
    }

    #[test]
    fn checked_case_result_binding_fingerprint_tracks_its_exact_producer() {
        use crate::checker::analysis::{CheckedCaseResultBinding, CheckedCaseResultBindingIndex};
        use crate::identity::{BindingId, BodyId, DeclarationId, ExpressionId, LocalExpressionId, ModuleId, VariantId};
        use crate::types::id::TypeParameterId;

        let callable_body = BodyId(9);
        let owner = DeclarationId::new(ModuleId::universe_root(), "FingerprintCase".into());
        let variant = VariantId::new(owner, telos_common::selector::Selector::getter("Case").expect("selector"));
        let relation = |producer| {
            CheckedCaseResultBindingIndex::from_source(std::collections::BTreeMap::from([(
                BindingId(7),
                CheckedCaseResultBinding {
                    binding: BindingId(7),
                    producer: ExpressionId::new(callable_body, LocalExpressionId(producer)),
                    match_expression: ExpressionId::new(callable_body, LocalExpressionId(2)),
                    arm_index: 0,
                    variant: variant.clone(),
                    constructor_parameter: TypeParameterId(3),
                },
            )]))
        };
        let store = TypeStore::new();
        let identity = PortableIdentity::new(&store);
        let hash = |bindings: &CheckedCaseResultBindingIndex| {
            let mut hasher = StableHasher::new();
            hash_checked_case_result_bindings(bindings, &identity, &mut hasher);
            hasher.finish()
        };

        assert_ne!(hash(&relation(4)), hash(&relation(5)));
    }

    #[test]
    fn return_contract_validation_fingerprint_distinguishes_variants() {
        let variants = [
            ReturnContractValidation::NotApplicable,
            ReturnContractValidation::Unchecked,
            ReturnContractValidation::Satisfied(EvidenceStatus::Assumed),
            ReturnContractValidation::Satisfied(EvidenceStatus::Established),
            ReturnContractValidation::Refuted,
            ReturnContractValidation::Blocked,
            ReturnContractValidation::DynamicBoundary,
        ];
        let mut hashes = std::collections::BTreeSet::new();
        for variant in variants {
            let mut hasher = StableHasher::new();
            hash_return_contract_validation(variant, &mut hasher);
            let h = hasher.finish();
            assert!(hashes.insert(h), "hash collision for {variant:?}");
        }
    }

    #[test]
    fn field_validity_fingerprint_distinguishes_variants() {
        use crate::checker::flow::FieldContractValidity;
        use crate::types::outcome::{BlockReason, DynamicBoundaryObligation};

        let variants = [
            FieldContractValidity::Unchecked,
            FieldContractValidity::Validated,
            FieldContractValidity::Assumed,
            FieldContractValidity::Refuted,
            FieldContractValidity::Blocked(BlockReason::SuppressedDependency),
            FieldContractValidity::DynamicBoundary(DynamicBoundaryObligation { reason: "dyn".into() }),
        ];
        let mut hashes = std::collections::BTreeSet::new();
        for variant in &variants {
            let mut hasher = StableHasher::new();
            hash_field_validity(variant, &mut hasher);
            let h = hasher.finish();
            assert!(hashes.insert(h), "hash collision for {variant:?}");
        }
    }

    #[test]
    fn flow_summary_fingerprint_changes_on_field_validity_change() {
        use crate::checker::analysis::{FlowFieldSummary, FlowStateSummary};
        use crate::checker::flow::{FieldContractValidity, FieldInitialization};
        use crate::identity::{DeclarationId, DispatchSide, FieldId, ModuleId};

        let field = FieldId::new(DeclarationId::new(ModuleId::universe_root(), "Cell".into()), "_value", DispatchSide::Instance);
        let contract = TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::MissingInitializer);
        let current = TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::MissingInitializer);

        let make_summary = |validity: FieldContractValidity, causal: CausalInvalidity| {
            let mut summary = FlowStateSummary::default();
            summary
                .fields
                .insert_source(
                    field.clone(),
                    FlowFieldSummary {
                        contract: contract.clone(),
                        current: current.clone(),
                        initialization: FieldInitialization::DefinitelyInitialized,
                        validity,
                        causal_invalidity: causal,
                    },
                )
                .unwrap();
            let mut hasher = StableHasher::new();
            hash_flow_summary(&summary, &RawSlots, &mut hasher);
            hasher.finish()
        };

        let h_validated = make_summary(FieldContractValidity::Validated, CausalInvalidity::Clean);
        let h_assumed = make_summary(FieldContractValidity::Assumed, CausalInvalidity::Clean);
        assert_ne!(h_validated, h_assumed);

        // Same shape causal invalidity (One(cause0) vs One(cause1)) produces same fingerprint
        let h_cause0 = make_summary(FieldContractValidity::Refuted, CausalInvalidity::One(crate::identity::DiagnosticCauseId(0)));
        let h_cause1 = make_summary(FieldContractValidity::Refuted, CausalInvalidity::One(crate::identity::DiagnosticCauseId(1)));
        assert_eq!(h_cause0, h_cause1);
    }

    #[test]
    fn static_constant_fingerprint_tracks_result_type_by_portable_identity() {
        use crate::identity::{DeclarationId, ModuleId};
        use crate::static_constant::{StaticConstantAuthority, StaticConstantId, StaticConstantProduct};
        use crate::static_eval::StaticEvalOutcome;
        use crate::static_value::StaticValueStore;
        use crate::types::store::TypeStore;
        use telos_common::range::SourceRange;
        use telos_modules::ProjectUniverse;

        let core = crate::core_surface::identity::CoreDeclarationIds::default();
        let mut first_types = TypeStore::new();
        let int_type = first_types.nominal_type(core.int.clone());
        let number_type = first_types.nominal_type(core.number.clone());
        let mut relocated_types = TypeStore::new();
        relocated_types.nominal_type(DeclarationId::new(ModuleId::universe_root(), "AllocationDecoy".into()));
        let relocated_int_type = relocated_types.nominal_type(core.int);
        assert_ne!(int_type, relocated_int_type, "the fixture must use different local TypeIds");

        let mut values = StaticValueStore::new();
        let value = values.intern_int(1);
        let id = StaticConstantId::new(ModuleId::universe_root(), "ANSWER");
        let product = |result_type| StaticConstantProduct {
            id: id.clone(),
            declaration_range: SourceRange::default(),
            initializer_range: SourceRange::default(),
            checked: None,
            authority: Some(StaticConstantAuthority {
                input_fingerprint: crate::db::key::InputFingerprint::ZERO,
                dependencies: Arc::from([]),
                static_constant_reads: Arc::from([]),
                record_key_static_constant_reads: Arc::from([]),
                result_type,
            }),
            outcome: StaticEvalOutcome::Reduced(value),
            residuals: None,
            value: Some(value),
            lkg_value: None,
            diagnostics: Arc::from([]),
            imported: None,
        };
        let int_product = product(Some(int_type));
        let number_product = product(Some(number_type));
        let relocated_int_product = product(Some(relocated_int_type));
        let projects = ProjectUniverse::new();

        let fingerprint =
            |product, types: &TypeStore| static_constant_product_fingerprint(product, &values, types, &projects).expect("portable product fingerprint");
        let int_fingerprint = fingerprint(&int_product, &first_types);
        assert_ne!(
            int_fingerprint,
            fingerprint(&number_product, &first_types),
            "the same reduced value with a changed result type must invalidate its dependents"
        );
        assert_eq!(
            int_fingerprint,
            fingerprint(&relocated_int_product, &relocated_types),
            "equivalent result types in stores with different local TypeIds have the same fingerprint"
        );
    }

    #[test]
    fn static_constant_fingerprint_matches_source_and_artifact_package_owner() {
        use crate::static_constant::{CheckedStaticConstantInitializer, CheckedStaticExpression, StaticConstantId, StaticConstantProduct};
        use crate::static_eval::StaticEvalOutcome;
        use crate::static_value::StaticValueStore;
        use crate::types::store::TypeStore;
        use telos_common::range::SourceRange;
        use telos_modules::{ModuleComponent, ModuleId, ModulePath, ProjectUniverse, ValidatedPackageAuthorityReceipt};
        use telos_type_meta::fingerprint::Fingerprint128;
        use telos_type_meta::identity::StableProjectRef;

        fn package_owner(artifact_byte: u8) -> (ProjectUniverse, ModuleId) {
            let mut projects = ProjectUniverse::new();
            let namespace = ModuleComponent::from_identifier("stable_static_owner").expect("valid package namespace");
            let project = projects
                .register_artifact_package("stable-static-owner-test", "1.0.0", namespace, &format!("static-owner-{artifact_byte}.telosc"))
                .expect("register package artifact project");
            let stable = StableProjectRef::Package {
                package: "stable-static-owner-test".into(),
                version: "1.0.0".into(),
                artifact_fingerprint: Fingerprint128([artifact_byte; 16]),
            };
            let digest = telos_compiler_artifact::digest::ArtifactDigest([artifact_byte; 32]);
            let receipt = ValidatedPackageAuthorityReceipt::from_trusted_resolver(stable.clone(), digest, project).expect("package stable identity");
            projects
                .register_package_authority_receipt(&stable, receipt, Some(digest))
                .expect("bind trusted package identity");
            (projects, ModuleId::resolved(project, ModulePath::root()))
        }

        let (source_projects, module) = package_owner(1);
        let (relocated_projects, relocated_module) = package_owner(2);
        assert_eq!(module, relocated_module, "package project IDs are stable across artifact relocation");

        let id = StaticConstantId::new(module, "KEY");
        let read = StaticConstantId::new(id.module().clone(), "DEPENDENCY").symbol().clone();
        let mut types = TypeStore::new();
        let int_type = types.nominal_type(crate::core_surface::identity::CoreDeclarationIds::default().int);
        let mut values = StaticValueStore::new();
        let value = values.intern_int(7);
        let checked = Arc::new(CheckedStaticConstantInitializer {
            id: id.clone(),
            declaration_range: SourceRange::default(),
            initializer_range: SourceRange::default(),
            expression: CheckedStaticExpression {
                root: telos_ast::ast::Expr::Boolean {
                    value: true,
                    range: SourceRange::default(),
                },
                expressions: Default::default(),
                bindings: Default::default(),
                static_operations: Default::default(),
                static_applications: Arc::from([]),
                static_constructions: Default::default(),
                associated_resolutions: Default::default(),
                callable_reference_resolutions: Default::default(),
                family_applications: Default::default(),
                sequence_literals: Default::default(),
                tuple_constructions: Default::default(),
                type_tests: Default::default(),
                match_resolutions: Default::default(),
                pattern_site_resolutions: Default::default(),
                match_test_resolutions: Default::default(),
                local_proof_graph: Default::default(),
                proof_predicates: Default::default(),
                local_slots: Default::default(),
                static_constant_bindings: Default::default(),
                static_constant_reads: Arc::from([read.clone()]),
                dependencies: Arc::from([]),
                result_type: Some(int_type),
                diagnostics: Arc::from([]),
            },
            record_key_static_constant_reads: Arc::from([read]),
            input_fingerprint: InputFingerprint::ZERO,
        });
        let source_product = StaticConstantProduct::for_source(
            id.clone(),
            SourceRange::default(),
            SourceRange::default(),
            checked,
            StaticEvalOutcome::Reduced(value),
            None,
            Some(value),
            None,
            Arc::from([]),
        );
        let artifact_product = StaticConstantProduct {
            id,
            declaration_range: SourceRange::default(),
            initializer_range: SourceRange::default(),
            checked: None,
            authority: source_product.authority.clone(),
            outcome: source_product.outcome.clone(),
            residuals: None,
            value: Some(value),
            lkg_value: None,
            diagnostics: Arc::from([]),
            imported: None,
        };
        let fingerprint = |product, projects: &ProjectUniverse| {
            static_constant_product_fingerprint(product, &values, &types, projects).expect("portable package constant fingerprint")
        };

        let source_fingerprint = fingerprint(&source_product, &source_projects);
        assert_eq!(
            source_fingerprint,
            fingerprint(&artifact_product, &source_projects),
            "artifact-reconstructed authority must preserve source product identity and record-key reads"
        );
        assert_ne!(
            source_fingerprint,
            fingerprint(&artifact_product, &relocated_projects),
            "the same local package project ID under a different authenticated artifact owner has a distinct stable fingerprint"
        );
    }
}

#[cfg(test)]
#[path = "fingerprint_case_tests.rs"]
mod case_portability_tests;

/// Includes owner-relative computed-key facts in reusable signature inputs.
pub fn signature_projection_input_fingerprint(
    fingerprint: InputFingerprint,
    projections: Option<&crate::static_key::ProjectedRecordKeySet<'_>>,
    store: &TypeStore,
) -> InputFingerprint {
    let Some(projections) = projections else {
        return fingerprint;
    };
    let mut hasher = StableHasher::new();
    let identity = PortableIdentity::new(store);
    fingerprint.hash(&mut hasher);
    projections.owner().hash(&mut hasher);
    for fact in projections.facts() {
        fact.use_id.hash(&mut hasher);
        hash_ast_structure(&fact.checked.root, &mut hasher);
        hash_callable_proof_graph(&fact.checked.local_proof_graph, &identity, &mut hasher);
        hash_static_key_projection(&fact.projection, store, &mut hasher);
        fact.checked.static_constant_reads.hash(&mut hasher);
        hash_unordered_dependencies(&fact.checked.dependencies, &identity, &mut hasher);
    }
    finish_input(hasher)
}

fn hash_static_key_projection(projection: &crate::static_key::StaticKeyProjection, store: &TypeStore, hasher: &mut impl Hasher) {
    use crate::static_key::{StaticKeyProjection as P, StaticKeyProjectionError as E};
    match projection {
        P::Concrete(key) => {
            0u8.hash(hasher);
            key.hash(hasher);
        }
        P::DeferredToP7 => 1u8.hash(hasher),
        P::Invalid(error) => {
            2u8.hash(hasher);
            match error {
                E::CheckerDiagnostics => 0u8.hash(hasher),
                E::ConstantNotReduced(id) => {
                    1u8.hash(hasher);
                    id.hash(hasher);
                }
                E::KindedResult => 2u8.hash(hasher),
                E::Evaluation(error) => {
                    3u8.hash(hasher);
                    hash_static_eval_error(error, hasher);
                }
                E::Recursive => 4u8.hash(hasher),
                E::Unknown(reason) => {
                    5u8.hash(hasher);
                    reason.hash(hasher);
                }
                E::Blocked(reason) => {
                    6u8.hash(hasher);
                    hash_block_reason(reason, hasher);
                }
                E::Dynamic(obligation) => {
                    7u8.hash(hasher);
                    obligation.reason.hash(hasher);
                }
                E::InvalidFieldKey(error) => {
                    8u8.hash(hasher);
                    hash_static_value_store_error(error, store, hasher);
                }
            }
        }
    }
}

fn hash_static_eval_error(error: &crate::static_eval::StaticEvalError, hasher: &mut impl Hasher) {
    use crate::static_eval::StaticEvalError as E;
    match error {
        E::AmbiguousExpressionSite { start, end } => {
            0u8.hash(hasher);
            start.hash(hasher);
            end.hash(hasher);
        }
        E::UnboundBinding(id) => {
            1u8.hash(hasher);
            id.hash(hasher);
        }
        E::UninitializedBinding(id) => {
            2u8.hash(hasher);
            id.hash(hasher);
        }
        E::InvalidLocalSlot { slot } => {
            3u8.hash(hasher);
            slot.hash(hasher);
        }
        E::UninitializedLocalSlot { slot } => {
            4u8.hash(hasher);
            slot.hash(hasher);
        }
        E::InvalidIntegerLiteral => 5u8.hash(hasher),
        E::InvalidArgumentKind { index } => {
            6u8.hash(hasher);
            index.hash(hasher);
        }
        E::InvalidResultDomain => 7u8.hash(hasher),
        E::InvalidArgumentCount { expected, actual } => {
            8u8.hash(hasher);
            expected.hash(hasher);
            actual.hash(hasher);
        }
        E::MissingStaticDefinition(id) => {
            21u8.hash(hasher);
            id.hash(hasher);
        }
        E::MissingCanonicalStaticProgram(id) => {
            22u8.hash(hasher);
            id.hash(hasher);
        }
        E::UnsupportedOperation(id) => {
            9u8.hash(hasher);
            id.hash(hasher);
        }
        E::InvalidOperationOperands => 10u8.hash(hasher),
        E::MembershipInternalFailure(message) => {
            24u8.hash(hasher);
            message.hash(hasher);
        }
        E::ProofInternalFailure(message) => {
            25u8.hash(hasher);
            message.hash(hasher);
        }
        E::UnsupportedExpression => 11u8.hash(hasher),
        E::RuntimeOnlyData(owner) => {
            23u8.hash(hasher);
            owner.hash(hasher);
        }
        E::ExpectedBool => 12u8.hash(hasher),
        E::ValueStore(message) => {
            13u8.hash(hasher);
            message.hash(hasher);
        }
        E::MissingMatchResolution(id) => {
            14u8.hash(hasher);
            id.hash(hasher);
        }
        E::MissingStaticIterationResolution(id) => {
            15u8.hash(hasher);
            id.hash(hasher);
        }
        E::MemberProjection(message) => {
            16u8.hash(hasher);
            message.hash(hasher);
        }
        E::StaticIterationNotFinite => 17u8.hash(hasher),
        E::UnmatchedExhaustiveStaticMatch => 18u8.hash(hasher),
        E::SpecializationEnvironment(error) => {
            19u8.hash(hasher);
            use crate::static_eval::application::StaticSpecializationEnvironmentError as S;
            match error {
                S::ConflictingArgumentBinding => 0u8.hash(hasher),
                S::ConflictingTypeBinding => 1u8.hash(hasher),
                S::ArgumentDomainMismatch => 2u8.hash(hasher),
                S::ForeignStaticValueStore => 3u8.hash(hasher),
                S::MalformedEnvironment => 4u8.hash(hasher),
                S::Cancelled => 5u8.hash(hasher),
                S::BudgetExceeded(report) => {
                    6u8.hash(hasher);
                    hash_budget_report(report, hasher);
                }
                S::NonConvergentSubstitution => 7u8.hash(hasher),
                S::UnsupportedCanonicalSubstitution => 8u8.hash(hasher),
            }
        }
        E::StaticRaise { .. }
        | E::CallableBlocked(_)
        | E::MissingConformanceEvidence(_)
        | E::InfiniteRecursion(_)
        | E::AttributeRejected(_)
        | E::AttributeContextMisuse { .. } => {
            20u8.hash(hasher);
            error.to_string().hash(hasher);
        }
    }
}

fn hash_static_value_store_error(error: &crate::static_value::StaticValueStoreError, store: &TypeStore, hasher: &mut impl Hasher) {
    use crate::static_value::StaticValueStoreError as E;
    let identity = PortableIdentity::new(store);
    match error {
        // Invalid arena references and lineage IDs are provenance, never meaning.
        E::StoreMismatch { .. } => 0u8.hash(hasher),
        E::UnknownValue(_) => 1u8.hash(hasher),
        E::UnknownType(_) => 2u8.hash(hasher),
        E::NonProperType { ty, kind } => {
            3u8.hash(hasher);
            identity.ty(*ty).hash(hasher);
            identity.kind(*kind).hash(hasher);
        }
        E::NotATypeArgument => 250u8.hash(hasher),
        E::PackRepresentationAsType(ty) => {
            4u8.hash(hasher);
            identity.ty(*ty).hash(hasher);
        }
        E::StructuralValueNeedsSemanticProducts => 5u8.hash(hasher),
        E::InvalidRecordType => 6u8.hash(hasher),
        E::ConflictingAllocation => 20u8.hash(hasher),
        E::InvalidBoundFamily => 21u8.hash(hasher),
        E::ForeignChild => 7u8.hash(hasher),
        E::DuplicateRecordKey(key) => {
            8u8.hash(hasher);
            key.hash(hasher);
        }
        E::NotAFieldKey => 9u8.hash(hasher),
        E::DuplicateTupleLabel(label) => {
            22u8.hash(hasher);
            label.hash(hasher);
        }
        E::LabeledTupleRequiresLaneAccess => 23u8.hash(hasher),
        E::DuplicatePackLabel(label) => {
            10u8.hash(hasher);
            label.hash(hasher);
        }
        E::InvalidPackSliceRange => 11u8.hash(hasher),
        E::InvalidDataComponents => 12u8.hash(hasher),
        E::InvalidDataIdentity => 13u8.hash(hasher),
        E::RuntimeOnlyData => 19u8.hash(hasher),
        E::InvalidVariantPayload => 14u8.hash(hasher),
        E::InvalidSequenceType(ty) => {
            15u8.hash(hasher);
            identity.ty(*ty).hash(hasher);
        }
        E::InvalidSequenceExtent(ty) => {
            16u8.hash(hasher);
            identity.ty(*ty).hash(hasher);
        }
        E::NegativeSequenceExtent(extent) => {
            17u8.hash(hasher);
            extent.hash(hasher);
        }
        E::SequenceExtentMismatch { extent, actual } => {
            18u8.hash(hasher);
            extent.hash(hasher);
            actual.hash(hasher);
        }
    }
}

/// Syntax-derived direct input of a `CallableSignature` or `FieldSignature`
/// query, computable before the signature provider runs (ARTF003 S6).
///
/// Hashes the member's declaration syntax without its body
/// ([`telos_ast::hash_member_signature_structure`]), whether an effective
/// definition supplies the signature, and the module's name-resolution
/// environment: the current `LinkedInterface` and `ResolvedImports` product
/// fingerprints, absent ones included. Resolved type and declaration
/// influences are carried by recorded dependency edges. S7 replaces the
/// member syntax with `CallableSyntaxSummary` / `FieldSyntaxSummary`.
pub fn signature_direct_input_fingerprint(
    family: &str,
    member: Option<&telos_ast::ast::ClassMember>,
    uses_effective_definition: bool,
    linked_interface: Option<ProductFingerprint>,
    resolved_imports: Option<ProductFingerprint>,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    "SignatureDirectInput/v1".hash(&mut hasher);
    family.hash(&mut hasher);
    match member {
        Some(member) => {
            1u8.hash(&mut hasher);
            telos_ast::hash_member_signature_structure(member, &mut hasher);
        }
        None => 0u8.hash(&mut hasher),
    }
    uses_effective_definition.hash(&mut hasher);
    linked_interface.hash(&mut hasher);
    resolved_imports.hash(&mut hasher);
    finish_input(hasher)
}

pub fn function_signature_direct_input_fingerprint(
    family: &str,
    function: Option<&telos_ast::ast::FunctionDef>,
    uses_effective_definition: bool,
    linked_interface: Option<ProductFingerprint>,
    resolved_imports: Option<ProductFingerprint>,
) -> InputFingerprint {
    let mut hasher = StableHasher::new();
    "SignatureDirectInput/v1".hash(&mut hasher);
    family.hash(&mut hasher);
    match function {
        Some(function) => {
            1u8.hash(&mut hasher);
            telos_ast::hash_behavior_signature_structure(function.behavior(), &mut hasher);
            // Signature products retain source provenance, so a declaration
            // that moves in the file must refresh even when its semantic
            // signature is unchanged. Use the `fn` keyword span as the
            // source anchor rather than the whole behavior range: body-only
            // edits may change the declaration's end offset and must not turn
            // into signature recomputation.
            function.fn_range.hash(&mut hasher);
        }
        None => 0u8.hash(&mut hasher),
    }
    uses_effective_definition.hash(&mut hasher);
    linked_interface.hash(&mut hasher);
    resolved_imports.hash(&mut hasher);
    finish_input(hasher)
}
