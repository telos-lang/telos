//! Canonical exporter: projects compiler-owned semantic types, signatures, and declarations
//! into a stable, deduplicated, versioned `SemanticMetadataBundle`.

use std::collections::HashSet;

use super::stable_identity::*;
use crate::artifact::projection::ArtifactProjectionScope;
use crate::data_semantics::DataSemanticTable;
use crate::declaration_type::{DeclaredTypeBasis, DeclaredTypeFact, DeclaredTypeState};
use crate::declarations::DeclarationTypeTable;
use crate::enum_semantics::EnumSemanticTable;
use crate::field_key::{FieldKey, FieldKeyKind};
use crate::identity::{AssociatedStaticDomainDeclarationId, CallableOwnerId, DispatchSide};
use crate::ordered_map::OrderedMap;
use crate::signature::{CallableSignatureTable, FieldSignatureTable};
use crate::type_alias::TypeAliasTable;
use crate::types::id::{AlgebraicStaticConstructorId, KindId, RecordRowId, ScopedTypeId, StaticDomainId, TypeId, TypeParameterId};
use crate::types::kind::{BinderMode, KindData, PackLane};
use crate::types::parameter::{
    GenericConstraint, GenericParameterMode, GenericSignature, GenericSignaturePublicationError, SelfRole, TypeParameterOwner, TypeTerm,
};
use crate::types::rigid::LocalType;
use crate::types::store::{AnonymousTupleRemainder, StaticArgument, StaticDomainData, StructuralMemberPresence, TypeData, TypeStore};
use crate::types::type_lambda::ScopedTypeData;
use crate::types::variance::Variance;
use std::collections::{BTreeMap, HashMap};
use telos_type_meta::bundle::{RuntimeTypeFormKey, RuntimeTypeFormRoot, SemanticMetadataBundle};
use telos_type_meta::declaration::{
    AlgebraicDeclarationRecord, AlgebraicPhaseRef, AlgebraicShapeRef, CallableParameterRecord, CallableParameterRoleRef, CallableSemanticRecord,
    DeclarationTypeFlags, DeclarationTypeRecord, DynamicReasonRef, FieldMutabilityRef, FieldSemanticRecord, MetadataUnavailableReason, PublishedTypeAuthority,
    PublishedTypeSlot, RestContractRef, RestModeRef, UnknownReasonRef,
};
use telos_type_meta::fingerprint::{Fingerprint128, FingerprintBuilder};
use telos_type_meta::generic::{
    GenericConstraintRef, GenericParameterModeRef, GenericSignatureRecord, GenericSignatureRecordId, StableAssociatedTypeRequirementRef,
    StableTraitApplicationRef, StableTypeParameterOwnerRef, StableTypeParameterRef, TypeParameterRecord, VarianceRef,
};
use telos_type_meta::header::{
    ArtifactIdentityScheme, MetadataFeatures, MetadataProfile, NATIVE_SURFACE_SCHEMA_VERSION, ProducerIdentity, SEMANTIC_MODEL_VERSION, SemanticMetadataHeader,
    TYPE_METADATA_SCHEMA_VERSION,
};
use telos_type_meta::identity::SourceSpanRef;
use telos_type_meta::identity::{StableDeclarationRef, StableModuleRef, StableProjectRef, StableStaticDomainDeclarationRef};
use telos_type_meta::kind::{KindNode, KindNodeEntry, KindNodeId, StaticDomainRef};
use telos_type_meta::scoped_type::{
    ScopedAnonymousRecordRemainderRef, ScopedAnonymousTupleRemainderRef, ScopedCallableParamRef, ScopedCallableTypeRef, ScopedOpenRecordTypeRef,
    ScopedPackTypeRef, ScopedRecordFieldRef, ScopedRecordRowTailRef, ScopedRecordRowTypeRef, ScopedRecordTailRef, ScopedTupleElementRef, ScopedTypeNode,
    ScopedTypeNodeEntry, ScopedTypeNodeId, TypeLambdaRef,
};
use telos_type_meta::type_node::{
    AnonymousRecordRemainderRef, AnonymousRecordTypeRef, AnonymousTupleRemainderRef, CallableParamRef, CallableTypeRef, FieldKeyRef, GeneralRecordFieldRef,
    GeneralRecordTailRef, GeneralRecordTypeRef, OpenRecordTypeRef, OpenTupleTypeRef, PackTypeRef, RecordFieldRef, RecordRowRef, SelfRoleRef, SelfTypeRef,
    StaticArgumentRef, StaticConstructorRef, StaticDataRef, StructuralMemberPresenceRef, TupleElementRef, TypeNode, TypeNodeEntry, TypeNodeId,
};

type GenericSignatureKey = (TypeParameterOwner, Box<[TypeParameterId]>, Box<[GenericConstraint]>);

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MetadataExportError {
    #[error("cannot export inference variable in durable metadata")]
    InferenceVariable,
    #[error("cannot export scoped local type containing rigid variables")]
    ScopedLocalType,
    #[error("cannot export invalid generic signature: {0:?}")]
    InvalidGenericSignature(GenericSignaturePublicationError),
    #[error("non-exportable internal form: {0:?}")]
    NonExportableForm(TypeId),
    #[error("cannot export internal kind: {0:?}")]
    NonExportableKind(KindId),
    #[error("non-exportable open RecordRow projection: {0:?}")]
    NonExportableRecordRowProjection(RecordRowId),
    #[error("legacy metadata cannot represent a {0:?} Record field key")]
    NonExportableRecordKey(FieldKeyKind),
    #[error("legacy metadata cannot represent a Record remainder outside the Symbol key domain")]
    NonExportableRecordKeyDomain,
    #[error("cannot export scoped pack form before stable P2 metadata lowering")]
    ScopedPackForm,
    #[error("resolved-project metadata requires ProjectUniverse identity context")]
    MissingProjectIdentityContext,
    #[error("resolved project {0} is absent from ProjectUniverse")]
    MissingResolvedProject(telos_modules::ResolvedProjectId),
    #[error("cannot export unknown static domain {0:?}")]
    InvalidStaticDomain(StaticDomainId),
    #[error("cannot export unknown static constructor {0:?}")]
    InvalidStaticConstructor(AlgebraicStaticConstructorId),
    #[error("cannot export invalid static-domain catalog for {domain:?}: {reason}")]
    InvalidStaticDomainCatalog { domain: StaticDomainId, reason: &'static str },
    #[error("cannot export static domain without its canonical declaration product: {0:?}")]
    MissingStaticDomainDeclaration(StableStaticDomainDeclarationRef),
    #[error("cannot export scoped type application with invalid kinding: {0}")]
    InvalidKindApplication(&'static str),
    #[error("query-only type projection is not a versioned metadata bundle")]
    QueryOnlyTypeProjection,
    #[error("package metadata projection requires native static-constant products")]
    PackageProjectionRequiresNativeStaticConstants,
    #[error("static value export error: {0}")]
    StaticValue(String),
}

fn write_stable_project_fingerprint(builder: &mut FingerprintBuilder, project: &StableProjectRef) {
    match project {
        StableProjectRef::Builtin { namespace, version } => {
            builder.write_u8(1);
            builder.write_str(namespace);
            builder.write_str(version);
        }
        StableProjectRef::Package {
            package,
            version,
            artifact_fingerprint,
        } => {
            builder.write_u8(2);
            builder.write_str(package);
            builder.write_str(version);
            builder.write_fingerprint(*artifact_fingerprint);
        }
        StableProjectRef::SourceArtifact {
            logical_uri,
            source_fingerprint,
        } => {
            builder.write_u8(3);
            builder.write_str(logical_uri);
            builder.write_fingerprint(*source_fingerprint);
        }
        StableProjectRef::Session { session_fingerprint } => {
            builder.write_u8(4);
            builder.write_fingerprint(*session_fingerprint);
        }
    }
}

fn write_stable_module_fingerprint(builder: &mut FingerprintBuilder, module: &StableModuleRef) {
    write_stable_project_fingerprint(builder, &module.project);
    builder.write_u32(module.path.len() as u32);
    for component in module.path.iter() {
        builder.write_str(component);
    }
}

fn write_stable_declaration_fingerprint(builder: &mut FingerprintBuilder, declaration: &StableDeclarationRef) {
    write_stable_module_fingerprint(builder, &declaration.module);
    builder.write_u32(declaration.path.len() as u32);
    for component in declaration.path.iter() {
        builder.write_str(component);
    }
}

fn write_stable_impl_fingerprint(builder: &mut FingerprintBuilder, r#impl: &telos_type_meta::identity::StableImplRef) {
    write_stable_module_fingerprint(builder, &r#impl.module);
    builder.write_u32(r#impl.local_id);
}

fn write_stable_callable_fingerprint(builder: &mut FingerprintBuilder, callable: &telos_type_meta::identity::StableCallableRef) {
    use telos_type_meta::identity::StableCallableOwnerRef;
    match &callable.owner {
        StableCallableOwnerRef::Declaration(owner) => {
            builder.write_u8(1);
            write_stable_declaration_fingerprint(builder, owner);
        }
        StableCallableOwnerRef::Variant(owner) => {
            builder.write_u8(2);
            write_stable_declaration_fingerprint(builder, &owner.owner);
            builder.write_str(&owner.selector);
        }
        StableCallableOwnerRef::Conformance(owner) => {
            builder.write_u8(3);
            write_stable_impl_fingerprint(builder, owner);
        }
    }
    builder.write_u8(match callable.side {
        telos_type_meta::identity::StableDispatchSide::Instance => 1,
        telos_type_meta::identity::StableDispatchSide::Class => 2,
    });
    builder.write_str(&callable.selector);
}

// Query-only nodes occupy a disjoint token range. No TypeNode is fabricated
// for a structural Family: only its kind and canonical fingerprint participate
// in the existing recursive projection. These tokens cannot enter a bundle.
const QUERY_TYPE_NODE_BASE: u32 = 1 << 31;

#[derive(Clone, Copy)]
struct QueryTypeNode {
    kind: KindNodeId,
    fingerprint: Fingerprint128,
}

/// Exporter context driving hash-consing and topological node indexing.
pub struct MetadataExporter<'a> {
    store: &'a TypeStore,
    declarations: Option<&'a DeclarationTypeTable>,
    algebraic_data: Option<&'a DataSemanticTable>,
    algebraic_enums: Option<&'a EnumSemanticTable>,
    associated_static_domains:
        Option<&'a OrderedMap<AssociatedStaticDomainDeclarationId, std::sync::Arc<crate::db::product::AssociatedStaticDomainDeclarationProduct>>>,
    aliases: Option<&'a TypeAliasTable>,
    class_instantiation: Option<&'a crate::class_instantiation::ClassInstantiationTable>,
    callables: Option<&'a CallableSignatureTable>,
    fields: Option<&'a FieldSignatureTable>,
    profile: MetadataProfile,
    identity_context: Option<StableIdentityContext<'a>>,
    query_fingerprints: bool,
    general_record_rows: bool,
    package_projection: Option<(ArtifactProjectionScope, Fingerprint128)>,

    // Deduplication index maps
    kind_map: HashMap<KindData, KindNodeId>,
    kind_node_map: HashMap<KindNode, KindNodeId>,
    kinds: Vec<KindNodeEntry>,

    type_map: HashMap<TypeNode, TypeNodeId>,
    types: Vec<TypeNodeEntry>,
    query_family_map: HashMap<TypeId, TypeNodeId>,
    query_type_nodes: Vec<QueryTypeNode>,

    scoped_map: HashMap<(ScopedTypeNode, KindNodeId), ScopedTypeNodeId>,
    scoped_types: Vec<ScopedTypeNodeEntry>,

    parameters: Vec<TypeParameterRecord>,
    param_map: HashMap<TypeParameterId, StableTypeParameterRef>,

    generic_signatures: Vec<GenericSignatureRecord>,
    sig_map: HashMap<GenericSignatureKey, GenericSignatureRecordId>,

    static_values: std::rc::Rc<crate::metadata::static_value::StaticValueTable>,
    static_constants: Vec<telos_type_meta::static_value::StaticConstantRecord>,
    static_constant_table: Option<(&'a crate::static_constant::StaticConstantTable, &'a crate::static_value::StaticValueStore)>,
    static_definitions: Option<&'a crate::static_definition::StaticDefinitionTable>,
    referenced_static_definitions: HashSet<crate::identity::DeclarationId>,
}

fn export_selector_pattern_argument(pattern: &telos_common::selector::SelectorPattern) -> telos_type_meta::type_node::SelectorPatternRef {
    use telos_common::selector::{SelectorKind, SelectorKindPattern, SelectorSlot};
    use telos_type_meta::type_node::{
        SelectorKindPatternRef as Pattern, SelectorKindRef as Kind, SelectorPatternRef, SelectorSlotRef as Slot, TypeMemberSelectorRef,
    };
    let kind = |value| match value {
        SelectorKind::Getter => Kind::Getter,
        SelectorKind::Setter => Kind::Setter,
        SelectorKind::Method => Kind::Method,
        SelectorKind::SubscriptGet => Kind::SubscriptGet,
        SelectorKind::SubscriptSet => Kind::SubscriptSet,
    };
    let slots = |values: &[SelectorSlot]| {
        values
            .iter()
            .map(|value| match value {
                SelectorSlot::Positional => Slot::Positional,
                SelectorSlot::Label(label) => Slot::Label(label.clone().into_boxed_str()),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice()
    };
    SelectorPatternRef {
        base: match &pattern.base {
            telos_common::selector::SelectorBasePattern::Named(name) => TypeMemberSelectorRef::Named(name.clone().into_boxed_str()),
            telos_common::selector::SelectorBasePattern::Subscript => TypeMemberSelectorRef::Subscript,
            telos_common::selector::SelectorBasePattern::Any => TypeMemberSelectorRef::Any,
        },
        kind: match &pattern.kind {
            SelectorKindPattern::Any => Pattern::Any,
            SelectorKindPattern::AnyNamed => Pattern::AnyNamed,
            SelectorKindPattern::NamedAccessors => Pattern::NamedAccessors,
            SelectorKindPattern::AnySubscript => Pattern::AnySubscript,
            SelectorKindPattern::Exact(value) => Pattern::Exact(kind(*value)),
        },
        prefix: slots(&pattern.prefix),
        suffix: slots(&pattern.suffix),
        has_gap: pattern.has_gap,
    }
}

fn fingerprint_selector_pattern_argument(hash: &mut FingerprintBuilder, pattern: &telos_type_meta::type_node::SelectorPatternRef) {
    use telos_type_meta::type_node::{SelectorKindPatternRef as Pattern, SelectorKindRef as Kind, SelectorSlotRef as Slot, TypeMemberSelectorRef as Base};
    match &pattern.base {
        Base::Named(name) => {
            hash.write_u8(0);
            hash.write_str(name);
        }
        Base::Subscript => hash.write_u8(1),
        Base::Any => hash.write_u8(3),
    }
    match &pattern.kind {
        Pattern::AnyNamed => hash.write_u8(0),
        Pattern::NamedAccessors => hash.write_u8(1),
        Pattern::AnySubscript => hash.write_u8(2),
        Pattern::Exact(kind) => {
            hash.write_u8(3);
            hash.write_u8(match kind {
                Kind::Getter => 0,
                Kind::Setter => 1,
                Kind::Method => 2,
                Kind::SubscriptGet => 3,
                Kind::SubscriptSet => 4,
            });
        }
        Pattern::Any => hash.write_u8(4),
    }
    for slots in [&pattern.prefix, &pattern.suffix] {
        hash.write_u32(slots.len() as u32);
        for slot in slots.iter() {
            match slot {
                Slot::Positional => hash.write_u8(0),
                Slot::Label(label) => {
                    hash.write_u8(1);
                    hash.write_str(label);
                }
            }
        }
    }
    hash.write_u8(u8::from(pattern.has_gap));
}

impl<'a> MetadataExporter<'a> {
    fn export_anonymous_record_remainder(
        &mut self,
        remainder: crate::types::row::AnonymousRecordRemainder,
    ) -> Result<AnonymousRecordRemainderRef, MetadataExportError> {
        // The legacy implicit-key form decodes as the complete FieldKey
        // domain. Never use it to encode a narrower canonical key domain.
        match remainder {
            crate::types::row::AnonymousRecordRemainder::Unconstrained { key_type } => Ok(AnonymousRecordRemainderRef::KeyedUnconstrained {
                key_type: self.export_type_form(key_type)?,
            }),
            crate::types::row::AnonymousRecordRemainder::Typed { key_type, value_type } => Ok(AnonymousRecordRemainderRef::KeyedTyped {
                key_type: self.export_type_form(key_type)?,
                value_type: self.export_type_form(value_type)?,
            }),
        }
    }

    fn export_scoped_anonymous_record_remainder(
        &mut self,
        remainder: crate::types::type_lambda::ScopedAnonymousRecordRemainder,
        binder_kinds: &[Box<[KindId]>],
    ) -> Result<ScopedAnonymousRecordRemainderRef, MetadataExportError> {
        match remainder {
            crate::types::row::AnonymousRecordRemainder::Unconstrained { key_type } => Ok(ScopedAnonymousRecordRemainderRef::KeyedUnconstrained {
                key_type: self.export_scoped_type_with_binders(key_type, binder_kinds)?,
            }),
            crate::types::row::AnonymousRecordRemainder::Typed { key_type, value_type } => Ok(ScopedAnonymousRecordRemainderRef::KeyedTyped {
                key_type: self.export_scoped_type_with_binders(key_type, binder_kinds)?,
                value_type: self.export_scoped_type_with_binders(value_type, binder_kinds)?,
            }),
        }
    }

    fn stable_module(&self, module: &telos_modules::ModuleId) -> telos_type_meta::identity::StableModuleRef {
        self.identity_context
            .as_ref()
            .map_or_else(|| to_stable_module(module), |context| to_stable_module_with_context(module, context))
    }

    fn stable_declaration(&self, declaration: &crate::identity::DeclarationId) -> telos_type_meta::identity::StableDeclarationRef {
        self.identity_context.as_ref().map_or_else(
            || to_stable_declaration(declaration),
            |context| to_stable_declaration_with_context(declaration, context),
        )
    }

    fn stable_callable(&self, callable: &crate::identity::CallableId) -> telos_type_meta::identity::StableCallableRef {
        self.identity_context
            .as_ref()
            .map_or_else(|| to_stable_callable(callable), |context| to_stable_callable_with_context(callable, context))
    }

    fn stable_field(&self, field: &crate::identity::FieldId) -> telos_type_meta::identity::StableFieldRef {
        self.identity_context
            .as_ref()
            .map_or_else(|| to_stable_field(field), |context| to_stable_field_with_context(field, context))
    }

    fn stable_impl(&self, r#impl: &crate::identity::ImplId) -> telos_type_meta::identity::StableImplRef {
        self.identity_context
            .as_ref()
            .map_or_else(|| to_stable_impl(r#impl), |context| to_stable_impl_with_context(r#impl, context))
    }

    fn owns_module(&self, module: &telos_modules::ModuleId) -> bool {
        self.package_projection.as_ref().is_none_or(|(scope, _)| scope.owns_module(module))
    }

    fn write_stable_parameter_fingerprint(&self, builder: &mut FingerprintBuilder, parameter: &StableTypeParameterRef) {
        match &parameter.owner {
            StableTypeParameterOwnerRef::Declaration(declaration) => {
                builder.write_u8(1);
                write_stable_declaration_fingerprint(builder, declaration);
            }
            StableTypeParameterOwnerRef::Callable(callable) => {
                builder.write_u8(2);
                write_stable_callable_fingerprint(builder, callable);
            }
            StableTypeParameterOwnerRef::Impl(r#impl) => {
                builder.write_u8(3);
                write_stable_impl_fingerprint(builder, r#impl);
            }
        }
        builder.write_u32(parameter.index);
    }

    pub fn new(
        store: &'a TypeStore,
        declarations: Option<&'a DeclarationTypeTable>,
        callables: Option<&'a CallableSignatureTable>,
        fields: Option<&'a FieldSignatureTable>,
        profile: MetadataProfile,
    ) -> Self {
        Self {
            store,
            declarations,
            algebraic_data: None,
            algebraic_enums: None,
            associated_static_domains: None,
            aliases: None,
            class_instantiation: None,
            callables,
            fields,
            profile,
            identity_context: None,
            query_fingerprints: false,
            general_record_rows: false,
            package_projection: None,
            kind_map: HashMap::new(),
            kind_node_map: HashMap::new(),
            kinds: Vec::new(),
            type_map: HashMap::new(),
            types: Vec::new(),
            query_family_map: HashMap::new(),
            query_type_nodes: Vec::new(),
            scoped_map: HashMap::new(),
            scoped_types: Vec::new(),
            parameters: Vec::new(),
            param_map: HashMap::new(),
            generic_signatures: Vec::new(),
            sig_map: HashMap::new(),
            static_values: crate::metadata::static_value::StaticValueTable::new(),
            static_constants: Vec::new(),
            static_constant_table: None,
            static_definitions: None,
            referenced_static_definitions: HashSet::new(),
        }
    }

    pub fn with_static_definitions(mut self, definitions: &'a crate::static_definition::StaticDefinitionTable) -> Self {
        self.static_definitions = Some(definitions);
        self
    }

    pub fn with_static_constant_table(
        mut self,
        constants: &'a crate::static_constant::StaticConstantTable,
        values: &'a crate::static_value::StaticValueStore,
    ) -> Self {
        self.static_constant_table = Some((constants, values));
        self
    }

    pub fn with_static_values(self, values: Vec<telos_type_meta::static_value::StaticValueNodeEntry>) -> Self {
        self.static_values.seed(values);
        self
    }

    pub fn with_static_constants(mut self, constants: Vec<telos_type_meta::static_value::StaticConstantRecord>) -> Self {
        self.static_constants = constants;
        self
    }

    /// Supplies source/project authority for durable identity export.
    pub fn with_project_universe(mut self, projects: &'a telos_modules::ProjectUniverse) -> Self {
        self.identity_context = Some(if self.query_fingerprints {
            StableIdentityContext::for_query(projects)
        } else {
            StableIdentityContext::new(projects)
        });
        self
    }

    /// Supplies the exact stable identity authority used by artifact publication.
    pub fn with_identity_context(mut self, context: StableIdentityContext<'a>) -> Self {
        self.identity_context = Some(if self.query_fingerprints { context.for_query_fingerprints() } else { context });
        self
    }

    /// Restricts primary metadata rows to a package scope and supplies its
    /// path-free source fingerprint. Referenced dependency types remain
    /// available to forms exported by package-owned rows.
    pub fn with_package_projection(mut self, scope: ArtifactProjectionScope, source_fingerprint: Fingerprint128) -> Self {
        self.package_projection = Some((scope, source_fingerprint));
        self
    }

    /// Supplies revision-independent project coordinates to the in-process
    /// query fingerprint projection. Serialized bundles use `with_project_universe`.
    pub fn with_project_universe_query(mut self, projects: &'a telos_modules::ProjectUniverse) -> Self {
        self.identity_context = Some(StableIdentityContext::for_query(projects));
        self.query_fingerprints = true;
        self.general_record_rows = true;
        self
    }

    /// Toggles query-fingerprint identity mode without altering record-row
    /// representability.
    pub fn with_query_fingerprints(mut self, enabled: bool) -> Self {
        self.query_fingerprints = enabled;
        if enabled && let Some(context) = self.identity_context.as_ref() {
            self.identity_context = Some(context.for_query_fingerprints());
        }
        self
    }

    /// Explicitly enables or disables query-only generalized record-row export
    /// independently of `query_fingerprints`.
    pub fn with_general_record_rows(mut self, enabled: bool) -> Self {
        self.general_record_rows = enabled;
        self
    }

    /// Uses the canonical type projection and generalized record rows for
    /// in-process semantic product fingerprints, without changing the versioned
    /// artifact wire format.
    pub fn for_query_fingerprints(self) -> Self {
        self.with_query_fingerprints(true).with_general_record_rows(true)
    }

    fn supports_general_record_rows(&self) -> bool {
        self.general_record_rows
    }

    /// Attaches the canonical transparent-alias table for durable export.
    /// Attaches the canonical class-instantiation facts that populate the
    /// runtime `is_abstract` declaration flag. Without them the flag keeps its
    /// historical `false` default, which is not evidence of a concrete class.
    pub fn with_class_instantiation(mut self, class_instantiation: &'a crate::class_instantiation::ClassInstantiationTable) -> Self {
        self.class_instantiation = Some(class_instantiation);
        self
    }

    pub fn with_aliases(mut self, aliases: &'a TypeAliasTable) -> Self {
        self.aliases = Some(aliases);
        self
    }

    /// Attaches the canonical algebraic projections used to publish stable
    /// phase/shape facts alongside declaration metadata.
    pub fn with_algebraic_semantics(mut self, data: &'a DataSemanticTable, enums: &'a EnumSemanticTable) -> Self {
        self.algebraic_data = Some(data);
        self.algebraic_enums = Some(enums);
        self
    }

    /// Supplies the current declaration-owned associated static-domain
    /// products. Interned TypeStore entries are identity storage and may
    /// outlive a declaration revision, so they are never used as the catalog
    /// membership authority.
    pub fn with_associated_static_domains(
        mut self,
        domains: &'a OrderedMap<AssociatedStaticDomainDeclarationId, std::sync::Arc<crate::db::product::AssociatedStaticDomainDeclarationProduct>>,
    ) -> Self {
        self.associated_static_domains = Some(domains);
        self
    }

    /// Projects algebraic metadata from declaration-owned semantic products.
    /// Kind nodes remain representation/type-formation authority, but they do
    /// not independently decide whether an algebraic declaration is runtime or
    /// type-only. That phase is already classified by DataInfo/EnumInfo.
    fn algebraic_declaration(&self, declaration: &crate::identity::DeclarationId) -> Option<AlgebraicDeclarationRecord> {
        if let Some(info) = self.algebraic_data.and_then(|table| table.data_info(declaration)) {
            return Some(AlgebraicDeclarationRecord {
                phase: if info.static_data.is_some() {
                    AlgebraicPhaseRef::TypeOnly
                } else {
                    AlgebraicPhaseRef::Runtime
                },
                shape: AlgebraicShapeRef::Product,
            });
        }
        self.algebraic_enums
            .and_then(|table| table.enum_info(declaration))
            .map(|info| AlgebraicDeclarationRecord {
                phase: if info.static_data.is_some() {
                    AlgebraicPhaseRef::TypeOnly
                } else {
                    AlgebraicPhaseRef::Runtime
                },
                shape: AlgebraicShapeRef::Sum,
            })
    }

    fn export_static_domain(&mut self, domain: StaticDomainId) -> Result<StaticDomainRef, MetadataExportError> {
        match self.store.static_domain(domain) {
            Some(StaticDomainData::ConstInt) => Ok(StaticDomainRef::ConstInt),
            Some(StaticDomainData::Nominal { declaration }) => Ok(StaticDomainRef::Nominal {
                declaration: self.stable_declaration(declaration),
            }),
            Some(StaticDomainData::Associated { declaration, owner_arguments }) => {
                let declaration = telos_type_meta::identity::StableAssociatedStaticDomainDeclarationRef {
                    owner: self.stable_declaration(&declaration.owner),
                    name: declaration.name.clone(),
                };
                let owner_environment = owner_arguments
                    .iter()
                    .map(|argument| self.export_static_argument(*argument, TypeId::DUMMY))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(StaticDomainRef::Associated {
                    declaration,
                    owner_environment: owner_environment.into_boxed_slice(),
                })
            }
            None => Err(MetadataExportError::InvalidStaticDomain(domain)),
        }
    }

    fn export_static_domain_catalog(&mut self) -> Result<Box<[telos_type_meta::declaration::StaticDomainDeclarationRecord]>, MetadataExportError> {
        type CaseMap = BTreeMap<Box<str>, Box<[telos_type_meta::kind::KindNodeId]>>;
        type DomainMap = BTreeMap<StableStaticDomainDeclarationRef, (Vec<telos_type_meta::declaration::StaticDomainParameterRecord>, CaseMap)>;

        let mut sources = Vec::new();
        if let Some(data) = self.algebraic_data {
            for info in data.data_decls.values() {
                if !self.owns_module(&info.owner.module) {
                    continue;
                }
                if let Some(static_data) = &info.static_data {
                    sources.push((
                        static_data.domain,
                        info.owner.clone(),
                        StableStaticDomainDeclarationRef::Nominal(self.stable_declaration(&info.owner)),
                        None,
                        static_data.constructors.to_vec(),
                    ));
                }
            }
        }
        if let Some(enums) = self.algebraic_enums {
            for info in enums.enums.values() {
                if !self.owns_module(&info.owner.module) {
                    continue;
                }
                if let Some(static_data) = &info.static_data {
                    sources.push((
                        static_data.domain,
                        info.owner.clone(),
                        StableStaticDomainDeclarationRef::Nominal(self.stable_declaration(&info.owner)),
                        None,
                        static_data.constructors.to_vec(),
                    ));
                }
            }
        }
        if let Some(associated) = self.associated_static_domains {
            for product in associated.values() {
                if !self.owns_module(&product.id.owner.module) {
                    continue;
                }
                sources.push((
                    product.domain,
                    product.id.owner.clone(),
                    StableStaticDomainDeclarationRef::Associated(telos_type_meta::identity::StableAssociatedStaticDomainDeclarationRef {
                        owner: self.stable_declaration(&product.id.owner),
                        name: product.id.name.clone(),
                    }),
                    Some(product.id.clone()),
                    product.constructors.to_vec(),
                ));
            }
        }
        if self.package_projection.is_none() && self.algebraic_data.is_none() && self.algebraic_enums.is_none() && self.associated_static_domains.is_none() {
            // A detached TypeStore-only exporter has no workspace snapshot or
            // declaration products to consult. In that standalone mode the
            // store is the complete semantic universe. Snapshot-backed export
            // always attaches canonical products above and never enters this
            // history-enumeration path.
            for domain_id in self.store.static_domain_ids() {
                match self.store.static_domain(domain_id).cloned() {
                    Some(StaticDomainData::Nominal { declaration }) => sources.push((
                        domain_id,
                        declaration.clone(),
                        StableStaticDomainDeclarationRef::Nominal(self.stable_declaration(&declaration)),
                        None,
                        self.store.static_constructor_ids_for_domain(domain_id),
                    )),
                    Some(StaticDomainData::Associated { declaration, .. }) => sources.push((
                        domain_id,
                        declaration.owner.clone(),
                        StableStaticDomainDeclarationRef::Associated(telos_type_meta::identity::StableAssociatedStaticDomainDeclarationRef {
                            owner: self.stable_declaration(&declaration.owner),
                            name: declaration.name.clone(),
                        }),
                        Some(declaration),
                        self.store.static_constructor_ids_for_domain(domain_id),
                    )),
                    Some(StaticDomainData::ConstInt) | None => {}
                }
            }
        }
        sources.sort_by(|left, right| left.2.cmp(&right.2));

        let mut catalog = DomainMap::new();
        for (domain_id, owner, expected_declaration, expected_associated, constructors) in sources {
            let domain_data = self.store.static_domain(domain_id).ok_or(MetadataExportError::InvalidStaticDomain(domain_id))?;
            let (declaration, owner_arguments) = match (expected_associated.as_ref(), domain_data) {
                (None, StaticDomainData::Nominal { declaration }) if *declaration == owner => (expected_declaration, None),
                (Some(expected), StaticDomainData::Associated { declaration, owner_arguments }) if declaration == expected => {
                    (expected_declaration, Some(owner_arguments))
                }
                _ => {
                    return Err(MetadataExportError::InvalidStaticDomainCatalog {
                        domain: domain_id,
                        reason: "canonical declaration product does not match its TypeStore domain",
                    });
                }
            };

            // Preserve the stable specialization graph even when a domain has
            // no observed StaticData term in the exported roots.
            self.export_static_domain(domain_id)?;

            let owner_parameters = self
                .store
                .type_parameters_for_owner(&crate::types::parameter::TypeParameterOwner::Declaration(owner.clone()))
                .into_iter()
                .enumerate()
                .map(|(expected_index, parameter)| {
                    let data = self.store.type_parameter(parameter);
                    if data.index as usize != expected_index {
                        return Err(MetadataExportError::InvalidStaticDomainCatalog {
                            domain: domain_id,
                            reason: "owner generic parameter indices are not contiguous",
                        });
                    }
                    let kind = self.export_kind(data.kind)?;
                    let mode = match data.mode {
                        GenericParameterMode::Single => GenericParameterModeRef::Single,
                        GenericParameterMode::PositionalPack => GenericParameterModeRef::PositionalPack,
                        GenericParameterMode::LabeledPack => GenericParameterModeRef::LabeledPack,
                        GenericParameterMode::CompletePack => GenericParameterModeRef::CompletePack,
                    };
                    Ok(telos_type_meta::declaration::StaticDomainParameterRecord { kind, mode })
                })
                .collect::<Result<Vec<_>, MetadataExportError>>()?;
            if owner_arguments.is_some_and(|arguments| arguments.len() != owner_parameters.len()) {
                return Err(MetadataExportError::InvalidStaticDomainCatalog {
                    domain: domain_id,
                    reason: "associated owner environment arity does not match its declaration",
                });
            }
            if let Some(arguments) = owner_arguments {
                let parameters = self
                    .store
                    .type_parameters_for_owner(&crate::types::parameter::TypeParameterOwner::Declaration(owner.clone()));
                for (&argument, &parameter) in arguments.iter().zip(parameters.iter()) {
                    let expected = self.store.type_parameter(parameter).kind;
                    let actual = match argument {
                        StaticArgument::Term(term) => self.store.kind_of(term),
                        StaticArgument::RecordRow(_) => KindId::RECORD_ROW,
                        StaticArgument::DynamicType | StaticArgument::Value(_) => KindId::TYPE,
                    };
                    if actual != expected {
                        return Err(MetadataExportError::InvalidStaticDomainCatalog {
                            domain: domain_id,
                            reason: "associated owner environment kind does not match its declaration",
                        });
                    }
                }
            }

            let entry = catalog
                .entry(declaration.clone())
                .or_insert_with(|| (owner_parameters.clone(), BTreeMap::new()));
            if entry.0 != owner_parameters {
                return Err(MetadataExportError::InvalidStaticDomainCatalog {
                    domain: domain_id,
                    reason: "associated specializations disagree about owner parameter kinds",
                });
            }

            for constructor_id in constructors {
                let constructor = self
                    .store
                    .static_constructor(constructor_id)
                    .ok_or(MetadataExportError::InvalidStaticConstructor(constructor_id))?;
                if constructor.domain != domain_id || constructor.declaration != owner {
                    return Err(MetadataExportError::InvalidStaticDomainCatalog {
                        domain: domain_id,
                        reason: "canonical constructor does not match its static-domain declaration product",
                    });
                }
                let parameter_kinds = constructor
                    .parameter_kinds
                    .iter()
                    .map(|&kind| self.export_kind(kind))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice();
                match entry.1.get(&constructor.case_name) {
                    Some(existing) if existing.as_ref() != parameter_kinds.as_ref() => {
                        return Err(MetadataExportError::InvalidStaticDomainCatalog {
                            domain: domain_id,
                            reason: "specialized constructors disagree about payload kinds",
                        });
                    }
                    Some(_) => {}
                    None => {
                        entry.1.insert(constructor.case_name.clone(), parameter_kinds);
                    }
                }
            }
        }

        let catalog_declarations = catalog.keys().cloned().collect::<std::collections::BTreeSet<_>>();
        for kind in &self.kinds {
            let KindNode::StaticDomain(domain) = &kind.node else { continue };
            let declaration = match domain {
                StaticDomainRef::ConstInt => continue,
                StaticDomainRef::Nominal { declaration } => StableStaticDomainDeclarationRef::Nominal(declaration.clone()),
                StaticDomainRef::Associated { declaration, .. } => StableStaticDomainDeclarationRef::Associated(declaration.clone()),
            };
            if !catalog_declarations.contains(&declaration) {
                return Err(MetadataExportError::MissingStaticDomainDeclaration(declaration));
            }
        }

        Ok(catalog
            .into_iter()
            .map(
                |(declaration, (owner_parameters, cases))| telos_type_meta::declaration::StaticDomainDeclarationRecord {
                    declaration,
                    owner_parameters: owner_parameters.into_boxed_slice(),
                    cases: cases
                        .into_iter()
                        .map(|(name, parameter_kinds)| telos_type_meta::declaration::StaticDomainCaseRecord { name, parameter_kinds })
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                },
            )
            .collect::<Vec<_>>()
            .into_boxed_slice())
    }

    fn export_static_argument(&mut self, argument: StaticArgument, failure_context: TypeId) -> Result<StaticArgumentRef, MetadataExportError> {
        match argument {
            StaticArgument::Term(term) => Ok(StaticArgumentRef::Term(self.export_type_form(term)?)),
            StaticArgument::RecordRow(row_id) => {
                if self.supports_general_record_rows() {
                    return Ok(StaticArgumentRef::GeneralRecordRow(self.export_general_record(row_id)?));
                }
                let row = self.store.record_row(row_id);
                let mut fields = Vec::with_capacity(row.fields.len());
                for field in row.fields.iter() {
                    let presence = match field.presence {
                        crate::types::store::StructuralMemberPresence::Required => StructuralMemberPresenceRef::Required,
                        crate::types::store::StructuralMemberPresence::Optional => StructuralMemberPresenceRef::Optional,
                    };
                    fields.push(RecordFieldRef {
                        key: to_field_key_ref(&field.key),
                        ty: self.export_type_form(field.ty)?,
                        presence,
                    });
                }
                let (tail, remainder) = match row.tail {
                    crate::types::row::RecordRowTail::Closed => (None, None),
                    crate::types::row::RecordRowTail::Parameter(parameter) => (Some(self.export_type_parameter(parameter)?), None),
                    crate::types::row::RecordRowTail::Anonymous(rem) => (None, Some(self.export_anonymous_record_remainder(rem)?)),
                    crate::types::row::RecordRowTail::Projection(_) => return Err(MetadataExportError::NonExportableForm(failure_context)),
                };
                Ok(StaticArgumentRef::RecordRow(RecordRowRef {
                    fields: fields.into_boxed_slice(),
                    tail,
                    remainder,
                }))
            }
            StaticArgument::DynamicType => Ok(StaticArgumentRef::DynamicType),
            StaticArgument::Value(value) => {
                let context = self
                    .identity_context
                    .ok_or_else(|| MetadataExportError::StaticValue("value static argument export requires a project universe".into()))?;
                let types: &'a TypeStore = self.store;
                let values = types.values();
                let reference = crate::static_value::StaticValueRef::new(values.id(), value);
                let mut exporter = crate::metadata::static_value::StaticValueTableExporter::sharing(values, context, std::rc::Rc::clone(&self.static_values));
                let mut export_type = |ty: TypeId| {
                    let id = self.export_type_form(ty)?;
                    let fp = self.type_node_fingerprint(id.to_owned());
                    Ok((id, fp))
                };
                Ok(StaticArgumentRef::Value(exporter.export_value(reference, &mut export_type)?))
            }
        }
    }

    fn write_field_key_fingerprint(&self, builder: &mut FingerprintBuilder, key: &FieldKeyRef) {
        match key {
            FieldKeyRef::Symbol(text) => {
                builder.write_u8(0);
                builder.write_str(text);
            }
            FieldKeyRef::String(text) => {
                builder.write_u8(1);
                builder.write_str(text);
            }
            FieldKeyRef::Int(value) => {
                builder.write_u8(2);
                builder.write_bytes(&value.to_bigint().to_signed_bytes_be());
            }
            FieldKeyRef::Bool(value) => {
                builder.write_u8(3);
                builder.write_u8(u8::from(*value));
            }
        }
    }

    fn write_static_argument_fingerprint(&self, builder: &mut FingerprintBuilder, argument: &StaticArgumentRef) {
        match argument {
            StaticArgumentRef::Term(term) => {
                builder.write_u8(1);
                builder.write_fingerprint(self.type_node_fingerprint(term.to_owned()));
            }
            StaticArgumentRef::RecordRow(row) => {
                builder.write_u8(2);
                builder.write_u32(row.fields.len() as u32);
                for field in row.fields.iter() {
                    self.write_field_key_fingerprint(builder, &field.key);
                    builder.write_u8(match field.presence {
                        StructuralMemberPresenceRef::Required => 0,
                        StructuralMemberPresenceRef::Optional => 1,
                    });
                    builder.write_fingerprint(self.type_node_fingerprint(field.ty.to_owned()));
                }
                if let Some(tail) = &row.tail {
                    builder.write_u8(1);
                    self.write_stable_parameter_fingerprint(builder, tail);
                } else {
                    builder.write_u8(0);
                }
                if let Some(rem) = &row.remainder {
                    builder.write_u8(1);
                    match rem {
                        AnonymousRecordRemainderRef::Unconstrained => builder.write_u8(0),
                        AnonymousRecordRemainderRef::Typed(ty) => {
                            builder.write_u8(1);
                            builder.write_fingerprint(self.type_node_fingerprint(ty.to_owned()));
                        }
                        AnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => {
                            builder.write_u8(2);
                            builder.write_fingerprint(self.type_node_fingerprint(key_type.to_owned()));
                        }
                        AnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => {
                            builder.write_u8(3);
                            builder.write_fingerprint(self.type_node_fingerprint(key_type.to_owned()));
                            builder.write_fingerprint(self.type_node_fingerprint(value_type.to_owned()));
                        }
                    }
                } else {
                    builder.write_u8(0);
                }
            }
            StaticArgumentRef::GeneralRecordRow(record) => {
                builder.write_u8(4);
                self.write_general_record_fingerprint(builder, record);
            }
            StaticArgumentRef::DynamicType => {
                builder.write_u8(3);
            }
            StaticArgumentRef::Value(value) => {
                builder.write_u8(5);
                builder.write_fingerprint(self.static_values.fingerprint(*value));
            }
        }
    }

    fn write_general_record_fingerprint(&self, builder: &mut FingerprintBuilder, record: &GeneralRecordTypeRef) {
        builder.write_u32(record.fields.len() as u32);
        for field in record.fields.iter() {
            match &field.key {
                FieldKeyRef::Symbol(text) => {
                    builder.write_u8(0);
                    builder.write_str(text);
                }
                FieldKeyRef::String(text) => {
                    builder.write_u8(1);
                    builder.write_str(text);
                }
                FieldKeyRef::Int(value) => {
                    builder.write_u8(2);
                    builder.write_str(&value.to_string());
                }
                FieldKeyRef::Bool(value) => {
                    builder.write_u8(3);
                    builder.write_u8(u8::from(*value));
                }
            }
            builder.write_u8(match field.presence {
                StructuralMemberPresenceRef::Required => 0,
                StructuralMemberPresenceRef::Optional => 1,
            });
            builder.write_fingerprint(self.type_node_fingerprint(field.ty.to_owned()));
        }
        match &record.tail {
            GeneralRecordTailRef::Closed => builder.write_u8(0),
            GeneralRecordTailRef::Parameter(parameter) => {
                builder.write_u8(1);
                self.write_stable_parameter_fingerprint(builder, parameter);
            }
            GeneralRecordTailRef::AnonymousUnconstrained { key_type } => {
                builder.write_u8(2);
                builder.write_fingerprint(self.type_node_fingerprint(key_type.to_owned()));
            }
            GeneralRecordTailRef::AnonymousTyped { key_type, value_type } => {
                builder.write_u8(3);
                builder.write_fingerprint(self.type_node_fingerprint(key_type.to_owned()));
                builder.write_fingerprint(self.type_node_fingerprint(value_type.to_owned()));
            }
        }
    }

    fn export_general_record(&mut self, row_id: RecordRowId) -> Result<GeneralRecordTypeRef, MetadataExportError> {
        let row = self.store.record_row(row_id).clone();
        let mut fields = Vec::with_capacity(row.fields.len());
        for field in row.fields.iter() {
            fields.push(GeneralRecordFieldRef {
                key: match &field.key {
                    FieldKey::Symbol(value) => FieldKeyRef::Symbol(value.as_ref().into()),
                    FieldKey::String(value) => FieldKeyRef::String(value.as_ref().into()),
                    FieldKey::Int(value) => FieldKeyRef::Int(value.clone()),
                    FieldKey::Bool(value) => FieldKeyRef::Bool(*value),
                },
                ty: self.export_type_form(field.ty)?,
                presence: match field.presence {
                    StructuralMemberPresence::Required => StructuralMemberPresenceRef::Required,
                    StructuralMemberPresence::Optional => StructuralMemberPresenceRef::Optional,
                },
            });
        }
        let tail = match row.tail {
            crate::types::row::RecordRowTail::Closed => GeneralRecordTailRef::Closed,
            crate::types::row::RecordRowTail::Parameter(parameter) => GeneralRecordTailRef::Parameter(self.export_type_parameter(parameter)?),
            crate::types::row::RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Unconstrained { key_type }) => {
                GeneralRecordTailRef::AnonymousUnconstrained {
                    key_type: self.export_type_form(key_type)?,
                }
            }
            crate::types::row::RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Typed { key_type, value_type }) => {
                GeneralRecordTailRef::AnonymousTyped {
                    key_type: self.export_type_form(key_type)?,
                    value_type: self.export_type_form(value_type)?,
                }
            }
            crate::types::row::RecordRowTail::Projection(_) => return Err(MetadataExportError::NonExportableRecordRowProjection(row_id)),
        };
        Ok(GeneralRecordTypeRef {
            fields: fields.into_boxed_slice(),
            tail,
        })
    }

    fn write_static_domain_fingerprint(&self, builder: &mut FingerprintBuilder, domain: &StaticDomainRef) {
        match domain {
            StaticDomainRef::ConstInt => builder.write_u8(1),
            StaticDomainRef::Nominal { declaration } => {
                builder.write_u8(2);
                write_stable_declaration_fingerprint(builder, declaration);
            }
            StaticDomainRef::Associated {
                declaration,
                owner_environment,
            } => {
                builder.write_u8(3);
                write_stable_declaration_fingerprint(builder, &declaration.owner);
                builder.write_str(&declaration.name);
                builder.write_u32(owner_environment.len() as u32);
                for argument in owner_environment.iter() {
                    self.write_static_argument_fingerprint(builder, argument);
                }
            }
        }
    }

    // Metadata arrows encode collected pack lanes as open classifiers. A
    // TypeForm(PackRepr) is valid in the semantic graph but not in this schema.
    fn export_arrow_classifier(&mut self, ty: TypeId) -> Result<TypeNodeId, MetadataExportError> {
        let TypeData::TypeForm(kind) = self.store.get(ty) else {
            return self.export_type_form(ty);
        };
        let KindData::PackRepr { lane, element } = *self.store.get_kind(*kind) else {
            return self.export_type_form(ty);
        };
        let typed = AnonymousTupleRemainderRef::Typed(self.export_type_form(element)?);
        let none = AnonymousTupleRemainderRef::None;
        let (positional_remainder, labeled_remainder) = match lane {
            PackLane::Positional => (typed, none),
            PackLane::Labeled => (none, typed),
            PackLane::Complete => (typed, typed),
        };
        let form = TypeNode::Pack(PackTypeRef {
            elements: Box::new([]),
            positional_remainder,
            labeled_remainder,
        });
        let kind = self.export_kind(KindId::TYPE)?;
        self.intern_type_node(form, kind)
    }

    pub fn export_kind(&mut self, kind: KindId) -> Result<KindNodeId, MetadataExportError> {
        let data = self.store.get_kind(kind).clone();
        if let Some(&id) = self.kind_map.get(&data) {
            return Ok(id);
        }

        let node = match data {
            KindData::Type => KindNode::Type,
            KindData::Row { field } => {
                let field_node = self.export_type_form(field)?;
                KindNode::Row { field: field_node }
            }
            KindData::Arrow { ref parameters, result } => {
                let p_nodes = parameters
                    .iter()
                    .map(|p| {
                        let el_node = self.export_arrow_classifier(p.element)?;
                        let mode = match p.mode {
                            BinderMode::Single => telos_type_meta::kind::BinderModeRef::Single,
                            BinderMode::Positional => telos_type_meta::kind::BinderModeRef::Positional,
                            BinderMode::Labeled => telos_type_meta::kind::BinderModeRef::Labeled,
                            BinderMode::Complete => telos_type_meta::kind::BinderModeRef::Complete,
                            BinderMode::Fields => telos_type_meta::kind::BinderModeRef::Fields,
                        };
                        Ok(telos_type_meta::kind::ParameterNode { mode, element: el_node })
                    })
                    .collect::<Result<Vec<_>, MetadataExportError>>()?;
                let r_node = self.export_arrow_classifier(result)?;
                KindNode::Arrow {
                    parameters: p_nodes.into_boxed_slice(),
                    result: r_node,
                }
            }
            KindData::Bound { level } => KindNode::Bound { level },
            KindData::Parameter(_) => {
                return Err(MetadataExportError::NonExportableKind(kind));
            }
            KindData::PackRepr { lane, element } => {
                let lane = match lane {
                    PackLane::Positional => telos_type_meta::kind::PackLaneRef::Positional,
                    PackLane::Labeled => telos_type_meta::kind::PackLaneRef::Labeled,
                    PackLane::Complete => telos_type_meta::kind::PackLaneRef::Complete,
                };
                let el_node = self.export_type_form(element)?;
                KindNode::PackRepr { lane, element: el_node }
            }
            KindData::StaticDomain(domain) => KindNode::StaticDomain(self.export_static_domain(domain)?),
            KindData::SelectorRow => {
                return Err(MetadataExportError::NonExportableKind(kind));
            }
        };

        if let Some(&id) = self.kind_node_map.get(&node) {
            self.kind_map.insert(data, id);
            return Ok(id);
        }

        let mut fp_b = FingerprintBuilder::new();
        match &node {
            KindNode::Type => fp_b.write_u8(1),
            KindNode::Row { field } => {
                fp_b.write_u8(3);
                fp_b.write_fingerprint(self.type_node_fingerprint(field.to_owned()));
            }
            KindNode::PackRepr { lane, element } => {
                let tag = match lane {
                    telos_type_meta::kind::PackLaneRef::Positional => 4,
                    telos_type_meta::kind::PackLaneRef::Labeled => 5,
                    telos_type_meta::kind::PackLaneRef::Complete => 6,
                };
                fp_b.write_u8(tag);
                fp_b.write_fingerprint(self.type_node_fingerprint(element.to_owned()));
            }
            KindNode::StaticDomain(domain) => {
                fp_b.write_u8(7);
                self.write_static_domain_fingerprint(&mut fp_b, domain);
            }
            KindNode::Arrow { parameters, result } => {
                fp_b.write_u8(2);
                fp_b.write_u32(parameters.len() as u32);
                for p in parameters.iter() {
                    let mode_tag = match p.mode {
                        telos_type_meta::kind::BinderModeRef::Single => 0,
                        telos_type_meta::kind::BinderModeRef::Positional => 1,
                        telos_type_meta::kind::BinderModeRef::Labeled => 2,
                        telos_type_meta::kind::BinderModeRef::Complete => 3,
                        telos_type_meta::kind::BinderModeRef::Fields => 4,
                    };
                    fp_b.write_u8(mode_tag);
                    fp_b.write_fingerprint(self.type_node_fingerprint(p.element.to_owned()));
                }
                fp_b.write_fingerprint(self.type_node_fingerprint(result.to_owned()));
            }
            KindNode::Bound { level } => {
                fp_b.write_u8(8);
                fp_b.write_u32(*level);
            }
            KindNode::LegacyArrow { parameters, result } => {
                fp_b.write_u8(2);
                fp_b.write_u32(parameters.len() as u32);
                for &p in parameters.iter() {
                    fp_b.write_fingerprint(self.kinds[p.0 as usize].structural_fingerprint);
                }
                fp_b.write_fingerprint(self.kinds[result.0 as usize].structural_fingerprint);
            }
            KindNode::RecordRow => fp_b.write_u8(3),
            KindNode::TypePack => fp_b.write_u8(4),
            KindNode::LabeledTypePack => fp_b.write_u8(5),
            KindNode::CompleteTypePack => fp_b.write_u8(6),
        }
        let structural_fingerprint = fp_b.finish();

        let id = KindNodeId(self.kinds.len() as u32);
        self.kinds.push(KindNodeEntry { node, structural_fingerprint });
        self.kind_node_map.insert(self.kinds[id.0 as usize].node.clone(), id);
        self.kind_map.insert(data, id);
        Ok(id)
    }

    fn intern_exported_arrow_kind(&mut self, parameters: Vec<telos_type_meta::kind::ParameterNode>, result: TypeNodeId) -> KindNodeId {
        let node = KindNode::Arrow {
            parameters: parameters.into_boxed_slice(),
            result,
        };
        if let Some(&id) = self.kind_node_map.get(&node) {
            return id;
        }
        let mut fingerprint = FingerprintBuilder::new();
        fingerprint.write_u8(2);
        if let KindNode::Arrow { parameters, result } = &node {
            fingerprint.write_u32(parameters.len() as u32);
            for parameter in parameters.iter() {
                let mode_tag = match parameter.mode {
                    telos_type_meta::kind::BinderModeRef::Single => 0,
                    telos_type_meta::kind::BinderModeRef::Positional => 1,
                    telos_type_meta::kind::BinderModeRef::Labeled => 2,
                    telos_type_meta::kind::BinderModeRef::Complete => 3,
                    telos_type_meta::kind::BinderModeRef::Fields => 4,
                };
                fingerprint.write_u8(mode_tag);
                fingerprint.write_fingerprint(self.type_node_fingerprint(parameter.element.to_owned()));
            }
            fingerprint.write_fingerprint(self.type_node_fingerprint(result.to_owned()));
        }
        let id = KindNodeId(self.kinds.len() as u32);
        self.kinds.push(KindNodeEntry {
            node: node.clone(),
            structural_fingerprint: fingerprint.finish(),
        });
        self.kind_node_map.insert(node, id);
        id
    }

    /// Interns or retrieves a `TypeNode::TypeForm` entry for an exported kind.
    pub fn intern_type_form_for_kind(&mut self, kind_node: KindNodeId) -> Result<TypeNodeId, MetadataExportError> {
        let form = TypeNode::TypeForm(kind_node);
        if let Some(&id) = self.type_map.get(&form) {
            return Ok(id);
        }
        let mut fp_b = FingerprintBuilder::new();
        fp_b.write_u8(29);
        fp_b.write_fingerprint(self.kinds[kind_node.0 as usize].structural_fingerprint);
        let structural_fingerprint = fp_b.finish();
        let kind_id = self.export_kind(KindId::TYPE)?;
        let id = TypeNodeId(u32::try_from(self.types.len()).expect("type projection index overflow"));
        assert!(id.0 < QUERY_TYPE_NODE_BASE, "type projection exhausted concrete node IDs");
        self.types.push(TypeNodeEntry {
            kind: kind_id,
            form: form.clone(),
            structural_fingerprint,
        });
        self.type_map.insert(form, id);
        Ok(id)
    }

    fn export_classifier_for_kind(&mut self, kind: KindId) -> Result<TypeNodeId, MetadataExportError> {
        match self.store.get_kind(kind).clone() {
            KindData::PackRepr { element, .. } => self.export_type_form(element),
            _ => {
                let kind_node = self.export_kind(kind)?;
                self.intern_type_form_for_kind(kind_node)
            }
        }
    }

    fn apply_exported_kind(&mut self, callee: KindNodeId, arguments: &[KindNodeId]) -> Result<KindNodeId, MetadataExportError> {
        if arguments.is_empty() {
            return Ok(callee);
        }
        let node = self.kinds[callee.0 as usize].node.clone();
        let KindNode::Arrow { parameters, result } = node else {
            return Err(MetadataExportError::InvalidKindApplication("callee kind is not an arrow"));
        };
        if arguments.len() > parameters.len() {
            return Err(MetadataExportError::InvalidKindApplication("too many arguments"));
        }
        for (arg, param) in arguments.iter().zip(parameters.iter()) {
            let classifier = self.type_node_form(param.element);
            // Scoped application arguments have already been collected into
            // aggregates. An open Pack<Type> classifier has kind Type, but
            // its type-level inhabitants carry a lane-specific PackRepr kind.
            let canonical_pack_lane = match classifier {
                Some(TypeNode::Pack(pack)) if pack.elements.is_empty() => {
                    let type_element = |remainder| match remainder {
                        AnonymousTupleRemainderRef::Typed(element) => matches!(
                            self.type_node_form(element),
                            Some(TypeNode::TypeForm(kind)) if matches!(self.kinds[kind.0 as usize].node, KindNode::Type)
                        )
                        .then_some(element),
                        _ => None,
                    };
                    use telos_type_meta::kind::PackLaneRef;
                    match (pack.positional_remainder, pack.labeled_remainder) {
                        (p, AnonymousTupleRemainderRef::None) => type_element(p).map(|e| (PackLaneRef::Positional, e)),
                        (AnonymousTupleRemainderRef::None, l) => type_element(l).map(|e| (PackLaneRef::Labeled, e)),
                        (p, l) => type_element(p)
                            .zip(type_element(l))
                            .and_then(|(p, l)| (p == l).then_some((PackLaneRef::Complete, p))),
                    }
                }
                _ => None,
            };
            let fits = if let Some((expected_lane, expected_element)) = canonical_pack_lane {
                matches!(
                    self.kinds[arg.0 as usize].node,
                    KindNode::PackRepr { lane, element } if lane == expected_lane && element == expected_element
                )
            } else {
                let expected_kind = match classifier {
                    Some(TypeNode::TypeForm(k)) => *k,
                    _ => self.type_node_kind(param.element),
                };
                *arg == expected_kind
            };
            if !fits {
                return Err(MetadataExportError::InvalidKindApplication("argument kind mismatch"));
            }
        }
        if arguments.len() == parameters.len() {
            match self.type_node_form(result) {
                Some(TypeNode::TypeForm(k)) => Ok(*k),
                _ => Ok(KindNodeId(0)),
            }
        } else {
            Ok(self.intern_exported_arrow_kind(parameters[arguments.len()..].to_vec(), result))
        }
    }

    pub fn export_type_parameter(&mut self, param: TypeParameterId) -> Result<StableTypeParameterRef, MetadataExportError> {
        if let Some(r) = self.param_map.get(&param) {
            return Ok(r.clone());
        }
        let data = self.store.type_parameter(param);
        let owner_ref = match &data.owner {
            TypeParameterOwner::Declaration(d) => StableTypeParameterOwnerRef::Declaration(self.stable_declaration(d)),
            TypeParameterOwner::Callable(c) => StableTypeParameterOwnerRef::Callable(self.stable_callable(c)),
            TypeParameterOwner::Impl(i) => StableTypeParameterOwnerRef::Impl(self.stable_impl(i)),
        };
        let param_ref = StableTypeParameterRef {
            owner: owner_ref,
            index: data.index,
        };
        let kind_id = self.export_kind(data.kind)?;
        let variance_ref = match data.variance {
            Variance::Covariant => VarianceRef::Covariant,
            Variance::Contravariant => VarianceRef::Contravariant,
            Variance::Invariant => VarianceRef::Invariant,
        };
        let source_span = data
            .source
            .as_ref()
            .filter(|_| matches!(self.profile, MetadataProfile::ToolingDebug | MetadataProfile::Proof))
            .map(|s| SourceSpanRef {
                start: s.range.start as u32,
                end: s.range.end as u32,
            });
        let mode = match data.mode {
            GenericParameterMode::Single => GenericParameterModeRef::Single,
            GenericParameterMode::PositionalPack => GenericParameterModeRef::PositionalPack,
            GenericParameterMode::LabeledPack => GenericParameterModeRef::LabeledPack,
            GenericParameterMode::CompletePack => GenericParameterModeRef::CompletePack,
        };
        self.parameters.push(TypeParameterRecord {
            id: param_ref.clone(),
            name: data.name.clone(),
            kind: kind_id,
            variance: variance_ref,
            mode,
            source: source_span,
        });
        self.param_map.insert(param, param_ref.clone());
        Ok(param_ref)
    }

    pub fn export_scoped_type(&mut self, scoped_id: ScopedTypeId) -> Result<ScopedTypeNodeId, MetadataExportError> {
        self.export_scoped_type_with_binders(scoped_id, &[])
    }

    pub fn export_scoped_type_with_binders(
        &mut self,
        scoped_id: ScopedTypeId,
        binder_kinds: &[Box<[KindId]>],
    ) -> Result<ScopedTypeNodeId, MetadataExportError> {
        let scoped_data = self.store.arena().get_scoped(scoped_id).clone();
        let mut computed_kind = None;
        let scoped_node = match scoped_data {
            ScopedTypeData::Bound { depth, index } => ScopedTypeNode::Bound { depth, index },
            ScopedTypeData::Free(ty) => {
                let global_id = self.export_type_form(ty)?;
                ScopedTypeNode::Free(global_id)
            }
            ScopedTypeData::Applied { origin, ref arguments } => {
                let o = self.export_scoped_type_with_binders(origin, binder_kinds)?;
                let mut args = Vec::new();
                for &arg in arguments.iter() {
                    args.push(self.export_scoped_type_with_binders(arg, binder_kinds)?);
                }
                let callee_kind = self.scoped_types[o.0 as usize].kind;
                let argument_kinds = args.iter().map(|argument| self.scoped_types[argument.0 as usize].kind).collect::<Vec<_>>();
                computed_kind = Some(self.apply_exported_kind(callee_kind, &argument_kinds)?);
                ScopedTypeNode::Applied {
                    origin: o,
                    arguments: args.into_boxed_slice(),
                }
            }
            ScopedTypeData::StaticApplication { definition, ref arguments, .. } => {
                self.referenced_static_definitions.insert(definition.clone());
                let mut args = Vec::with_capacity(arguments.len());
                for &argument in arguments.iter() {
                    let crate::types::type_lambda::ScopedStaticArgument::Term(argument) = argument else {
                        return Err(MetadataExportError::StaticValue(
                            "scoped static application contains non-term argument unsupported by legacy metadata".into(),
                        ));
                    };
                    args.push(self.export_scoped_type_with_binders(argument, binder_kinds)?);
                }
                ScopedTypeNode::StaticApplication(telos_type_meta::scoped_type::ScopedStaticTypeApplicationRef {
                    definition: self.stable_declaration(&definition),
                    arguments: args.into_boxed_slice(),
                })
            }
            ScopedTypeData::Union(ref members) => {
                let mut m_nodes = Vec::new();
                for &m in members.iter() {
                    m_nodes.push(self.export_scoped_type_with_binders(m, binder_kinds)?);
                }
                ScopedTypeNode::Union(m_nodes.into_boxed_slice())
            }
            ScopedTypeData::Tuple(ref elements) => {
                let mut elems = Vec::new();
                for el in elements.iter() {
                    let ty = self.export_scoped_type_with_binders(el.ty, binder_kinds)?;
                    elems.push(ScopedTupleElementRef {
                        label: el.label.clone(),
                        ty,
                        presence: StructuralMemberPresenceRef::Required,
                    });
                }
                ScopedTypeNode::Tuple(elems.into_boxed_slice())
            }
            ScopedTypeData::Record(ref fields) => {
                let mut f_nodes = Vec::new();
                for f in fields.iter() {
                    let ty = self.export_scoped_type_with_binders(f.ty, binder_kinds)?;
                    let presence = match f.presence {
                        crate::types::store::StructuralMemberPresence::Required => StructuralMemberPresenceRef::Required,
                        crate::types::store::StructuralMemberPresence::Optional => StructuralMemberPresenceRef::Optional,
                    };
                    f_nodes.push(ScopedRecordFieldRef {
                        key: to_field_key_ref(&f.key),
                        ty,
                        presence,
                    });
                }
                ScopedTypeNode::Record(f_nodes.into_boxed_slice())
            }
            ScopedTypeData::OpenRecord(ref record) => {
                let fields = record
                    .fields
                    .iter()
                    .map(|field| {
                        let ty = self.export_scoped_type_with_binders(field.ty, binder_kinds)?;
                        let presence = match field.presence {
                            crate::types::store::StructuralMemberPresence::Required => StructuralMemberPresenceRef::Required,
                            crate::types::store::StructuralMemberPresence::Optional => StructuralMemberPresenceRef::Optional,
                        };
                        Ok(ScopedRecordFieldRef {
                            key: to_field_key_ref(&field.key),
                            ty,
                            presence,
                        })
                    })
                    .collect::<Result<Vec<_>, MetadataExportError>>()?;
                let tail = match record.tail {
                    crate::types::type_lambda::ScopedRecordTail::Bound { depth, index } => ScopedRecordTailRef::Bound { depth, index },
                    crate::types::type_lambda::ScopedRecordTail::FreeParameter(parameter) => {
                        ScopedRecordTailRef::FreeParameter(self.export_type_parameter(parameter)?)
                    }
                    crate::types::type_lambda::ScopedRecordTail::Anonymous(remainder) => {
                        ScopedRecordTailRef::Anonymous(self.export_scoped_anonymous_record_remainder(remainder, binder_kinds)?)
                    }
                };
                ScopedTypeNode::OpenRecord(ScopedOpenRecordTypeRef {
                    fields: fields.into_boxed_slice(),
                    tail,
                })
            }
            ScopedTypeData::RecordRow(ref row) => {
                let fields = row
                    .fields
                    .iter()
                    .map(|field| {
                        let ty = self.export_scoped_type_with_binders(field.ty, binder_kinds)?;
                        let presence = match field.presence {
                            crate::types::store::StructuralMemberPresence::Required => StructuralMemberPresenceRef::Required,
                            crate::types::store::StructuralMemberPresence::Optional => StructuralMemberPresenceRef::Optional,
                        };
                        Ok(ScopedRecordFieldRef {
                            key: to_field_key_ref(&field.key),
                            ty,
                            presence,
                        })
                    })
                    .collect::<Result<Vec<_>, MetadataExportError>>()?;
                let tail = match row.tail {
                    crate::types::type_lambda::ScopedRecordRowTail::Closed => ScopedRecordRowTailRef::Closed,
                    crate::types::type_lambda::ScopedRecordRowTail::Bound { depth, index } => ScopedRecordRowTailRef::Bound { depth, index },
                    crate::types::type_lambda::ScopedRecordRowTail::FreeParameter(parameter) => {
                        ScopedRecordRowTailRef::FreeParameter(self.export_type_parameter(parameter)?)
                    }
                    crate::types::type_lambda::ScopedRecordRowTail::Projection(projection) => {
                        ScopedRecordRowTailRef::Projection(self.export_type_form(projection)?)
                    }
                    crate::types::type_lambda::ScopedRecordRowTail::Anonymous(remainder) => {
                        ScopedRecordRowTailRef::Anonymous(self.export_scoped_anonymous_record_remainder(remainder, binder_kinds)?)
                    }
                };
                computed_kind = Some(self.export_kind(KindId::RECORD_ROW)?);
                ScopedTypeNode::RecordRow(ScopedRecordRowTypeRef {
                    fields: fields.into_boxed_slice(),
                    tail,
                })
            }
            ScopedTypeData::Callable(ref call) => {
                let mut params = Vec::new();
                for p in call.parameters.iter() {
                    let ty = self.export_scoped_type_with_binders(p.ty, binder_kinds)?;
                    params.push(ScopedCallableParamRef {
                        label: p.label.clone(),
                        ty,
                        rest: p.rest != telos_ast::ast::RestMode::None,
                        rest_mode: match p.rest {
                            telos_ast::ast::RestMode::None => None,
                            telos_ast::ast::RestMode::Positional => Some(RestModeRef::Positional),
                            telos_ast::ast::RestMode::Labeled => Some(RestModeRef::Labeled),
                            telos_ast::ast::RestMode::Complete => Some(RestModeRef::Complete),
                        },
                        rest_value: p.rest_value,
                    });
                }
                let return_type = self.export_scoped_type_with_binders(call.return_type, binder_kinds)?;
                ScopedTypeNode::Callable(ScopedCallableTypeRef {
                    parameters: params.into_boxed_slice(),
                    return_type,
                })
            }
            ScopedTypeData::OpenTuple(ref pack) => {
                let mut elements = Vec::with_capacity(pack.elements.len());
                for element in pack.elements.iter() {
                    elements.push(ScopedTupleElementRef {
                        label: element.label.clone(),
                        ty: self.export_scoped_type_with_binders(element.ty, binder_kinds)?,
                        presence: StructuralMemberPresenceRef::Required,
                    });
                }
                let export_remainder = |this: &mut Self, remainder| match remainder {
                    crate::types::type_lambda::ScopedPackRemainder::None => Ok(ScopedAnonymousTupleRemainderRef::None),
                    crate::types::type_lambda::ScopedPackRemainder::Unconstrained => Ok(ScopedAnonymousTupleRemainderRef::Unconstrained),
                    crate::types::type_lambda::ScopedPackRemainder::Typed(ty) => {
                        Ok(ScopedAnonymousTupleRemainderRef::Typed(this.export_scoped_type_with_binders(ty, binder_kinds)?))
                    }
                };
                ScopedTypeNode::OpenTuple(telos_type_meta::scoped_type::ScopedOpenTupleTypeRef {
                    elements: elements.into_boxed_slice(),
                    positional_remainder: export_remainder(self, pack.positional_remainder)?,
                    labeled_remainder: export_remainder(self, pack.labeled_remainder)?,
                })
            }
            ScopedTypeData::Pack(ref pack) => {
                let mut elements = Vec::with_capacity(pack.elements.len());
                for element in pack.elements.iter() {
                    elements.push(ScopedTupleElementRef {
                        label: element.label.clone(),
                        ty: self.export_scoped_type_with_binders(element.ty, binder_kinds)?,
                        presence: StructuralMemberPresenceRef::Required,
                    });
                }
                let export_remainder = |this: &mut Self, remainder| match remainder {
                    crate::types::type_lambda::ScopedPackRemainder::None => Ok(ScopedAnonymousTupleRemainderRef::None),
                    crate::types::type_lambda::ScopedPackRemainder::Unconstrained => Ok(ScopedAnonymousTupleRemainderRef::Unconstrained),
                    crate::types::type_lambda::ScopedPackRemainder::Typed(ty) => {
                        Ok(ScopedAnonymousTupleRemainderRef::Typed(this.export_scoped_type_with_binders(ty, binder_kinds)?))
                    }
                };
                ScopedTypeNode::Pack(ScopedPackTypeRef {
                    elements: elements.into_boxed_slice(),
                    positional_remainder: export_remainder(self, pack.positional_remainder)?,
                    labeled_remainder: export_remainder(self, pack.labeled_remainder)?,
                })
            }
            ScopedTypeData::TypePack(ref elements) => {
                let mut el_nodes = Vec::new();
                for &el in elements.iter() {
                    el_nodes.push(self.export_scoped_type_with_binders(el, binder_kinds)?);
                }
                ScopedTypeNode::TypePack(el_nodes.into_boxed_slice())
            }
            ScopedTypeData::OpenTypePack { ref fixed, remainder } => {
                let fixed = fixed
                    .iter()
                    .map(|&el| self.export_scoped_type_with_binders(el, binder_kinds))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice();
                let remainder = match remainder {
                    crate::types::type_lambda::ScopedPackRemainder::None => ScopedAnonymousTupleRemainderRef::None,
                    crate::types::type_lambda::ScopedPackRemainder::Unconstrained => ScopedAnonymousTupleRemainderRef::Unconstrained,
                    crate::types::type_lambda::ScopedPackRemainder::Typed(ty) => {
                        ScopedAnonymousTupleRemainderRef::Typed(self.export_scoped_type_with_binders(ty, binder_kinds)?)
                    }
                };
                ScopedTypeNode::OpenTypePack { fixed, remainder }
            }
            ScopedTypeData::LabeledTypePack(ref elements) => {
                let mut el_nodes = Vec::new();
                for el in elements.iter() {
                    let ty = self.export_scoped_type_with_binders(el.element, binder_kinds)?;
                    el_nodes.push(telos_type_meta::scoped_type::ScopedLabeledTypePackElementRef {
                        label: el.label.clone(),
                        element: ty,
                    });
                }
                ScopedTypeNode::LabeledTypePack(el_nodes.into_boxed_slice())
            }
            ScopedTypeData::OpenLabeledTypePack { ref fixed, remainder } => {
                let fixed = fixed
                    .iter()
                    .map(|el| {
                        Ok(telos_type_meta::scoped_type::ScopedLabeledTypePackElementRef {
                            label: el.label.clone(),
                            element: self.export_scoped_type_with_binders(el.element, binder_kinds)?,
                        })
                    })
                    .collect::<Result<Vec<_>, MetadataExportError>>()?
                    .into_boxed_slice();
                let remainder = match remainder {
                    crate::types::type_lambda::ScopedPackRemainder::None => ScopedAnonymousTupleRemainderRef::None,
                    crate::types::type_lambda::ScopedPackRemainder::Unconstrained => ScopedAnonymousTupleRemainderRef::Unconstrained,
                    crate::types::type_lambda::ScopedPackRemainder::Typed(ty) => {
                        ScopedAnonymousTupleRemainderRef::Typed(self.export_scoped_type_with_binders(ty, binder_kinds)?)
                    }
                };
                ScopedTypeNode::OpenLabeledTypePack { fixed, remainder }
            }
            ScopedTypeData::CompleteTypePack { positionals, labeled } => ScopedTypeNode::CompleteTypePack {
                positionals: self.export_scoped_type_with_binders(positionals, binder_kinds)?,
                labeled: self.export_scoped_type_with_binders(labeled, binder_kinds)?,
            },
            ScopedTypeData::TypePackConcat(ref segments) => {
                let mut s_nodes = Vec::new();
                for &s in segments.iter() {
                    s_nodes.push(self.export_scoped_type_with_binders(s, binder_kinds)?);
                }
                ScopedTypeNode::TypePackConcat(s_nodes.into_boxed_slice())
            }
            ScopedTypeData::LabeledTypePackConcat(ref segments) => {
                let mut s_nodes = Vec::new();
                for &s in segments.iter() {
                    s_nodes.push(self.export_scoped_type_with_binders(s, binder_kinds)?);
                }
                ScopedTypeNode::LabeledTypePackConcat(s_nodes.into_boxed_slice())
            }
            ScopedTypeData::TupleFromPacks { positionals, labeled } => ScopedTypeNode::TupleFromPacks {
                positionals: self.export_scoped_type_with_binders(positionals, binder_kinds)?,
                labeled: self.export_scoped_type_with_binders(labeled, binder_kinds)?,
            },
            ScopedTypeData::PackFromPacks { positionals, labeled } => ScopedTypeNode::PackFromPacks {
                positionals: self.export_scoped_type_with_binders(positionals, binder_kinds)?,
                labeled: self.export_scoped_type_with_binders(labeled, binder_kinds)?,
            },
            ScopedTypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => ScopedTypeNode::CallableFromPacks {
                positionals: self.export_scoped_type_with_binders(positionals, binder_kinds)?,
                labeled: self.export_scoped_type_with_binders(labeled, binder_kinds)?,
                return_type: self.export_scoped_type_with_binders(return_type, binder_kinds)?,
            },
            ScopedTypeData::PackProjection { subject, lane } => ScopedTypeNode::PackProjection {
                subject: self.export_scoped_type_with_binders(subject, binder_kinds)?,
                lane: match lane {
                    crate::types::type_lambda::ScopedPackProjectionLane::Positionals => telos_type_meta::scoped_type::ScopedPackProjectionLaneRef::Positionals,
                    crate::types::type_lambda::ScopedPackProjectionLane::Labeled => telos_type_meta::scoped_type::ScopedPackProjectionLaneRef::Labeled,
                    crate::types::type_lambda::ScopedPackProjectionLane::Complete => telos_type_meta::scoped_type::ScopedPackProjectionLaneRef::Complete,
                },
            },
            ScopedTypeData::TypeMemberProjection(ref projection) => {
                if self.query_fingerprints {
                    return Err(MetadataExportError::QueryOnlyTypeProjection);
                }
                if projection.viewer.is_some()
                    && projection.arguments.iter().any(|argument| {
                        matches!(
                            argument,
                            crate::types::type_lambda::ScopedTypeMemberArgument::Const(crate::types::type_member::ConstTerm::SelectorPattern(_))
                        )
                    })
                {
                    return Err(MetadataExportError::QueryOnlyTypeProjection);
                }
                let subject = match projection.subject {
                    crate::types::type_lambda::ScopedProjectionSubject::Type(subject) => self.export_scoped_type_with_binders(subject, binder_kinds)?,
                    crate::types::type_lambda::ScopedProjectionSubject::RecordRow(_) => return Err(MetadataExportError::QueryOnlyTypeProjection),
                };
                let selector = match &projection.selector {
                    crate::types::type_member::TypeMemberSelector::Named(name) => telos_type_meta::type_node::TypeMemberSelectorRef::Named(name.clone()),
                    crate::types::type_member::TypeMemberSelector::Subscript => telos_type_meta::type_node::TypeMemberSelectorRef::Subscript,
                };
                let mut arguments = Vec::with_capacity(projection.arguments.len());
                for argument in projection.arguments.iter() {
                    arguments.push(match argument {
                        crate::types::type_lambda::ScopedTypeMemberArgument::Type(ty) => {
                            telos_type_meta::scoped_type::ScopedTypeMemberArgumentRef::Type(self.export_scoped_type_with_binders(*ty, binder_kinds)?)
                        }
                        crate::types::type_lambda::ScopedTypeMemberArgument::Const(crate::types::type_member::ConstTerm::Int(i)) => {
                            telos_type_meta::scoped_type::ScopedTypeMemberArgumentRef::ConstInt(i.clone())
                        }
                        crate::types::type_lambda::ScopedTypeMemberArgument::Const(crate::types::type_member::ConstTerm::SelectorPattern(pattern)) => {
                            telos_type_meta::scoped_type::ScopedTypeMemberArgumentRef::SelectorPattern(export_selector_pattern_argument(pattern))
                        }
                        _ => return Err(MetadataExportError::QueryOnlyTypeProjection),
                    });
                }
                computed_kind = Some(self.export_kind(projection.result_kind)?);
                ScopedTypeNode::TypeMemberProjection(telos_type_meta::scoped_type::ScopedTypeMemberProjectionRef {
                    subject,
                    selector,
                    arguments: arguments.into_boxed_slice(),
                    source_declaration: projection.source_declaration.as_ref().map(|id| telos_type_meta::identity::StableTypeMemberRef {
                        owner: self.stable_declaration(&id.owner),
                        selector: id.selector.name().into(),
                    }),
                })
            }
            ScopedTypeData::Surface(_) | ScopedTypeData::SurfaceRow(_) | ScopedTypeData::RecursiveSurface(_) | ScopedTypeData::SurfaceSelf(_) => {
                return Err(MetadataExportError::QueryOnlyTypeProjection);
            }
            ScopedTypeData::ExactCase { variant, enum_type } => {
                let variant_id = self.store.variant_identity(variant).clone();
                let stable_variant = telos_type_meta::identity::StableVariantRef {
                    owner: self.stable_declaration(&variant_id.owner),
                    selector: variant_id.selector.encode().into(),
                };
                let enum_type = self.export_scoped_type_with_binders(enum_type, binder_kinds)?;
                computed_kind = Some(self.export_kind(KindId::TYPE)?);
                ScopedTypeNode::ExactCase {
                    variant: stable_variant,
                    enum_type,
                }
            }
            ScopedTypeData::Lambda(lam_id) => {
                let lam_data = self.store.arena().get_lambda(lam_id).clone();
                let p_kinds = lam_data.parameter_kinds.iter().map(|&pk| self.export_kind(pk)).collect::<Result<Vec<_>, _>>()?;
                let p_modes: Vec<GenericParameterModeRef> = lam_data
                    .parameter_modes
                    .iter()
                    .map(|&mode| match mode {
                        GenericParameterMode::Single => GenericParameterModeRef::Single,
                        GenericParameterMode::PositionalPack => GenericParameterModeRef::PositionalPack,
                        GenericParameterMode::LabeledPack => GenericParameterModeRef::LabeledPack,
                        GenericParameterMode::CompletePack => GenericParameterModeRef::CompletePack,
                    })
                    .collect();
                let mut nested_binders = binder_kinds.to_vec();
                nested_binders.push(lam_data.parameter_kinds.clone());
                let body = self.export_scoped_type_with_binders(lam_data.body, &nested_binders)?;
                let p_param_nodes = lam_data
                    .parameter_kinds
                    .iter()
                    .map(|&pk| {
                        let classifier_node = self.export_classifier_for_kind(pk)?;
                        Ok(telos_type_meta::kind::ParameterNode {
                            mode: telos_type_meta::kind::BinderModeRef::Single,
                            element: classifier_node,
                        })
                    })
                    .collect::<Result<Vec<_>, MetadataExportError>>()?;
                let res_classifier_node = self.export_classifier_for_kind(lam_data.result_kind)?;
                computed_kind = Some(self.intern_exported_arrow_kind(p_param_nodes, res_classifier_node));
                ScopedTypeNode::Lambda {
                    parameter_kinds: p_kinds.into_boxed_slice(),
                    parameter_modes: Some(p_modes.into_boxed_slice()),
                    body,
                }
            }
        };

        let kind_id = if let Some(kind) = computed_kind {
            Ok(kind)
        } else {
            match &scoped_node {
                ScopedTypeNode::Bound { depth, index } => {
                    let inferred = binder_kinds
                        .iter()
                        .rev()
                        .nth(*depth as usize)
                        .and_then(|layer| layer.get(*index as usize))
                        .copied()
                        .ok_or_else(|| MetadataExportError::StaticValue("out-of-scope metadata lambda binder".into()))?;
                    self.export_kind(inferred)
                }
                ScopedTypeNode::Free(t) => Ok(self.type_node_kind(*t)),
                ScopedTypeNode::TypePack(_) | ScopedTypeNode::OpenTypePack { .. } | ScopedTypeNode::TypePackConcat(_) => self.export_kind(KindId::TYPE_PACK),
                ScopedTypeNode::LabeledTypePack(_) | ScopedTypeNode::OpenLabeledTypePack { .. } | ScopedTypeNode::LabeledTypePackConcat(_) => {
                    self.export_kind(KindId::LABELED_TYPE_PACK)
                }
                ScopedTypeNode::CompleteTypePack { .. } => self.export_kind(KindId::COMPLETE_TYPE_PACK),
                ScopedTypeNode::RecordRow(_) => self.export_kind(KindId::RECORD_ROW),
                ScopedTypeNode::PackProjection { lane, .. } => self.export_kind(match lane {
                    telos_type_meta::scoped_type::ScopedPackProjectionLaneRef::Positionals => KindId::TYPE_PACK,
                    telos_type_meta::scoped_type::ScopedPackProjectionLaneRef::Labeled => KindId::LABELED_TYPE_PACK,
                    telos_type_meta::scoped_type::ScopedPackProjectionLaneRef::Complete => KindId::COMPLETE_TYPE_PACK,
                }),
                _ => self.export_kind(KindId::TYPE),
            }
        }?;
        if let Some(&id) = self.scoped_map.get(&(scoped_node.clone(), kind_id)) {
            return Ok(id);
        }

        let mut fp_b = FingerprintBuilder::new();
        match &scoped_node {
            ScopedTypeNode::Bound { depth, index } => {
                fp_b.write_u8(1);
                fp_b.write_u32(*depth);
                fp_b.write_u32(*index);
            }
            ScopedTypeNode::Free(t) => {
                fp_b.write_u8(2);
                fp_b.write_fingerprint(self.type_node_fingerprint(t.to_owned()));
            }
            ScopedTypeNode::ExactCase { variant, enum_type } => {
                fp_b.write_u8(36);
                fp_b.write_u32(variant.owner.module.path.len() as u32);
                for c in variant.owner.module.path.iter() {
                    fp_b.write_str(c);
                }
                fp_b.write_str(&variant.owner.path.join("::"));
                fp_b.write_str(&variant.selector);
                fp_b.write_fingerprint(self.scoped_types[enum_type.0 as usize].structural_fingerprint);
            }
            ScopedTypeNode::Applied { origin, arguments } => {
                fp_b.write_u8(3);
                fp_b.write_fingerprint(self.scoped_types[origin.0 as usize].structural_fingerprint);
                fp_b.write_u32(arguments.len() as u32);
                for arg in arguments.iter() {
                    fp_b.write_fingerprint(self.scoped_types[arg.0 as usize].structural_fingerprint);
                }
            }
            ScopedTypeNode::Union(members) => {
                fp_b.write_u8(4);
                fp_b.write_u32(members.len() as u32);
                for m in members.iter() {
                    fp_b.write_fingerprint(self.scoped_types[m.0 as usize].structural_fingerprint);
                }
            }
            ScopedTypeNode::Tuple(elements) => {
                fp_b.write_u8(5);
                fp_b.write_u32(elements.len() as u32);
                for el in elements.iter() {
                    if let Some(label) = &el.label {
                        fp_b.write_u8(1);
                        fp_b.write_str(label);
                    } else {
                        fp_b.write_u8(0);
                    }
                    fp_b.write_u8(match el.presence {
                        StructuralMemberPresenceRef::Required => 0,
                        StructuralMemberPresenceRef::Optional => 1,
                    });
                    fp_b.write_fingerprint(self.scoped_types[el.ty.0 as usize].structural_fingerprint);
                }
            }
            ScopedTypeNode::Record(fields) => {
                fp_b.write_u8(6);
                fp_b.write_u32(fields.len() as u32);
                for f in fields.iter() {
                    self.write_field_key_fingerprint(&mut fp_b, &f.key);
                    fp_b.write_u8(match f.presence {
                        StructuralMemberPresenceRef::Required => 0,
                        StructuralMemberPresenceRef::Optional => 1,
                    });
                    fp_b.write_fingerprint(self.scoped_types[f.ty.0 as usize].structural_fingerprint);
                }
            }
            ScopedTypeNode::Callable(call) => {
                fp_b.write_u8(7);
                fp_b.write_u32(call.parameters.len() as u32);
                let has_value_roles = call.parameters.iter().any(|p| p.rest_value.is_some());
                if has_value_roles {
                    fp_b.write_u8(0xff);
                }
                for p in call.parameters.iter() {
                    if has_value_roles {
                        if let Some(label) = &p.label {
                            fp_b.write_u8(1);
                            fp_b.write_str(label);
                        } else {
                            fp_b.write_u8(0);
                        }
                    }
                    fp_b.write_u8(match p.rest_mode {
                        Some(RestModeRef::Positional) => 2,
                        Some(RestModeRef::Labeled) => 3,
                        Some(RestModeRef::Complete) => 4,
                        _ => u8::from(p.rest),
                    });
                    if let Some(role) = p.rest_value {
                        fp_b.write_u8(match role {
                            telos_type_meta::declaration::RestValueKindRef::Unconstrained => 5,
                            telos_type_meta::declaration::RestValueKindRef::Element => 6,
                            telos_type_meta::declaration::RestValueKindRef::Lane => 7,
                        });
                    }
                    fp_b.write_fingerprint(self.scoped_types[p.ty.0 as usize].structural_fingerprint);
                }
                fp_b.write_fingerprint(self.scoped_types[call.return_type.0 as usize].structural_fingerprint);
            }
            ScopedTypeNode::Lambda {
                parameter_kinds,
                parameter_modes,
                body,
            } => {
                fp_b.write_u8(8);
                fp_b.write_u32(parameter_kinds.len() as u32);
                for pk in parameter_kinds.iter() {
                    fp_b.write_fingerprint(self.kinds[pk.0 as usize].structural_fingerprint);
                }
                if let Some(modes) = parameter_modes {
                    fp_b.write_u8(1);
                    fp_b.write_u32(modes.len() as u32);
                    for m in modes.iter() {
                        fp_b.write_u8(match m {
                            GenericParameterModeRef::Single => 0,
                            GenericParameterModeRef::PositionalPack => 1,
                            GenericParameterModeRef::LabeledPack => 2,
                            GenericParameterModeRef::CompletePack => 3,
                        });
                    }
                } else {
                    fp_b.write_u8(0);
                }
                fp_b.write_fingerprint(self.scoped_types[body.0 as usize].structural_fingerprint);
            }
            ScopedTypeNode::TypePack(elements) => {
                fp_b.write_u8(14);
                fp_b.write_u32(elements.len() as u32);
                for el in elements.iter() {
                    fp_b.write_fingerprint(self.scoped_types[el.0 as usize].structural_fingerprint);
                }
            }
            ScopedTypeNode::OpenTypePack { fixed, remainder } => {
                fp_b.write_u8(31);
                fp_b.write_u32(fixed.len() as u32);
                for el in fixed.iter() {
                    fp_b.write_fingerprint(self.scoped_types[el.0 as usize].structural_fingerprint);
                }
                match remainder {
                    ScopedAnonymousTupleRemainderRef::None => fp_b.write_u8(0),
                    ScopedAnonymousTupleRemainderRef::Unconstrained => fp_b.write_u8(1),
                    ScopedAnonymousTupleRemainderRef::Typed(ty) => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.scoped_types[ty.0 as usize].structural_fingerprint);
                    }
                }
            }
            ScopedTypeNode::LabeledTypePack(elements) => {
                fp_b.write_u8(15);
                fp_b.write_u32(elements.len() as u32);
                for el in elements.iter() {
                    fp_b.write_str(&el.label);
                    fp_b.write_fingerprint(self.scoped_types[el.element.0 as usize].structural_fingerprint);
                }
            }
            ScopedTypeNode::OpenLabeledTypePack { fixed, remainder } => {
                fp_b.write_u8(32);
                fp_b.write_u32(fixed.len() as u32);
                for el in fixed.iter() {
                    fp_b.write_str(&el.label);
                    fp_b.write_fingerprint(self.scoped_types[el.element.0 as usize].structural_fingerprint);
                }
                match remainder {
                    ScopedAnonymousTupleRemainderRef::None => fp_b.write_u8(0),
                    ScopedAnonymousTupleRemainderRef::Unconstrained => fp_b.write_u8(1),
                    ScopedAnonymousTupleRemainderRef::Typed(ty) => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.scoped_types[ty.0 as usize].structural_fingerprint);
                    }
                }
            }
            ScopedTypeNode::CompleteTypePack { positionals, labeled } => {
                fp_b.write_u8(18);
                fp_b.write_fingerprint(self.scoped_types[positionals.0 as usize].structural_fingerprint);
                fp_b.write_fingerprint(self.scoped_types[labeled.0 as usize].structural_fingerprint);
            }
            ScopedTypeNode::TypePackConcat(segments) => {
                fp_b.write_u8(19);
                fp_b.write_u32(segments.len() as u32);
                for segment in segments.iter() {
                    fp_b.write_fingerprint(self.scoped_types[segment.0 as usize].structural_fingerprint);
                }
            }
            ScopedTypeNode::LabeledTypePackConcat(segments) => {
                fp_b.write_u8(20);
                fp_b.write_u32(segments.len() as u32);
                for segment in segments.iter() {
                    fp_b.write_fingerprint(self.scoped_types[segment.0 as usize].structural_fingerprint);
                }
            }
            ScopedTypeNode::TupleFromPacks { positionals, labeled } => {
                fp_b.write_u8(16);
                fp_b.write_fingerprint(self.scoped_types[positionals.0 as usize].structural_fingerprint);
                fp_b.write_fingerprint(self.scoped_types[labeled.0 as usize].structural_fingerprint);
            }
            ScopedTypeNode::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                fp_b.write_u8(21);
                fp_b.write_fingerprint(self.scoped_types[positionals.0 as usize].structural_fingerprint);
                fp_b.write_fingerprint(self.scoped_types[labeled.0 as usize].structural_fingerprint);
                fp_b.write_fingerprint(self.scoped_types[return_type.0 as usize].structural_fingerprint);
            }
            ScopedTypeNode::PackProjection { subject, lane } => {
                fp_b.write_u8(17);
                fp_b.write_fingerprint(self.scoped_types[subject.0 as usize].structural_fingerprint);
                fp_b.write_u8(match lane {
                    telos_type_meta::scoped_type::ScopedPackProjectionLaneRef::Positionals => 0,
                    telos_type_meta::scoped_type::ScopedPackProjectionLaneRef::Labeled => 1,
                    telos_type_meta::scoped_type::ScopedPackProjectionLaneRef::Complete => 2,
                });
            }
            ScopedTypeNode::OpenRecord(open_rec) => {
                fp_b.write_u8(9);
                fp_b.write_u32(open_rec.fields.len() as u32);
                for f in open_rec.fields.iter() {
                    self.write_field_key_fingerprint(&mut fp_b, &f.key);
                    fp_b.write_u8(match f.presence {
                        StructuralMemberPresenceRef::Required => 0,
                        StructuralMemberPresenceRef::Optional => 1,
                    });
                    fp_b.write_fingerprint(self.scoped_types[f.ty.0 as usize].structural_fingerprint);
                }
                match &open_rec.tail {
                    ScopedRecordTailRef::Bound { depth, index } => {
                        fp_b.write_u8(1);
                        fp_b.write_u32(*depth);
                        fp_b.write_u32(*index);
                    }
                    ScopedRecordTailRef::FreeParameter(p) => {
                        fp_b.write_u8(2);
                        self.write_stable_parameter_fingerprint(&mut fp_b, p);
                    }
                    ScopedRecordTailRef::Anonymous(rem) => {
                        fp_b.write_u8(3);
                        match rem {
                            ScopedAnonymousRecordRemainderRef::Unconstrained => fp_b.write_u8(0),
                            ScopedAnonymousRecordRemainderRef::Typed(ty) => {
                                fp_b.write_u8(1);
                                fp_b.write_fingerprint(self.scoped_types[ty.0 as usize].structural_fingerprint);
                            }
                            ScopedAnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => {
                                fp_b.write_u8(2);
                                fp_b.write_fingerprint(self.scoped_types[key_type.0 as usize].structural_fingerprint);
                            }
                            ScopedAnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => {
                                fp_b.write_u8(3);
                                fp_b.write_fingerprint(self.scoped_types[key_type.0 as usize].structural_fingerprint);
                                fp_b.write_fingerprint(self.scoped_types[value_type.0 as usize].structural_fingerprint);
                            }
                        }
                    }
                }
            }
            ScopedTypeNode::RecordRow(row) => {
                fp_b.write_u8(22);
                fp_b.write_u32(row.fields.len() as u32);
                for field in row.fields.iter() {
                    self.write_field_key_fingerprint(&mut fp_b, &field.key);
                    fp_b.write_u8(match field.presence {
                        StructuralMemberPresenceRef::Required => 0,
                        StructuralMemberPresenceRef::Optional => 1,
                    });
                    fp_b.write_fingerprint(self.scoped_types[field.ty.0 as usize].structural_fingerprint);
                }
                match &row.tail {
                    ScopedRecordRowTailRef::Closed => fp_b.write_u8(0),
                    ScopedRecordRowTailRef::Bound { depth, index } => {
                        fp_b.write_u8(1);
                        fp_b.write_u32(*depth);
                        fp_b.write_u32(*index);
                    }
                    ScopedRecordRowTailRef::FreeParameter(parameter) => {
                        fp_b.write_u8(2);
                        self.write_stable_parameter_fingerprint(&mut fp_b, parameter);
                    }
                    ScopedRecordRowTailRef::Projection(projection) => {
                        fp_b.write_u8(3);
                        fp_b.write_fingerprint(self.type_node_fingerprint(projection.to_owned()));
                    }
                    ScopedRecordRowTailRef::Anonymous(rem) => {
                        fp_b.write_u8(4);
                        match rem {
                            ScopedAnonymousRecordRemainderRef::Unconstrained => fp_b.write_u8(0),
                            ScopedAnonymousRecordRemainderRef::Typed(ty) => {
                                fp_b.write_u8(1);
                                fp_b.write_fingerprint(self.scoped_types[ty.0 as usize].structural_fingerprint);
                            }
                            ScopedAnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => {
                                fp_b.write_u8(2);
                                fp_b.write_fingerprint(self.scoped_types[key_type.0 as usize].structural_fingerprint);
                            }
                            ScopedAnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => {
                                fp_b.write_u8(3);
                                fp_b.write_fingerprint(self.scoped_types[key_type.0 as usize].structural_fingerprint);
                                fp_b.write_fingerprint(self.scoped_types[value_type.0 as usize].structural_fingerprint);
                            }
                        }
                    }
                }
            }
            ScopedTypeNode::OpenTuple(open_tuple) => {
                fp_b.write_u8(24);
                fp_b.write_u32(open_tuple.elements.len() as u32);
                for el in open_tuple.elements.iter() {
                    if let Some(label) = &el.label {
                        fp_b.write_u8(1);
                        fp_b.write_str(label);
                    } else {
                        fp_b.write_u8(0);
                    }
                    fp_b.write_u8(match el.presence {
                        StructuralMemberPresenceRef::Required => 0,
                        StructuralMemberPresenceRef::Optional => 1,
                    });
                    fp_b.write_fingerprint(self.scoped_types[el.ty.0 as usize].structural_fingerprint);
                }
                match &open_tuple.positional_remainder {
                    ScopedAnonymousTupleRemainderRef::None => fp_b.write_u8(0),
                    ScopedAnonymousTupleRemainderRef::Unconstrained => fp_b.write_u8(1),
                    ScopedAnonymousTupleRemainderRef::Typed(ty) => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.scoped_types[ty.0 as usize].structural_fingerprint);
                    }
                }
                match &open_tuple.labeled_remainder {
                    ScopedAnonymousTupleRemainderRef::None => fp_b.write_u8(0),
                    ScopedAnonymousTupleRemainderRef::Unconstrained => fp_b.write_u8(1),
                    ScopedAnonymousTupleRemainderRef::Typed(ty) => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.scoped_types[ty.0 as usize].structural_fingerprint);
                    }
                }
            }
            ScopedTypeNode::AnonymousRecord(anon_rec) => {
                fp_b.write_u8(25);
                fp_b.write_u32(anon_rec.fields.len() as u32);
                for f in anon_rec.fields.iter() {
                    self.write_field_key_fingerprint(&mut fp_b, &f.key);
                    fp_b.write_u8(match f.presence {
                        StructuralMemberPresenceRef::Required => 0,
                        StructuralMemberPresenceRef::Optional => 1,
                    });
                    fp_b.write_fingerprint(self.scoped_types[f.ty.0 as usize].structural_fingerprint);
                }
                match &anon_rec.remainder {
                    ScopedAnonymousRecordRemainderRef::Unconstrained => fp_b.write_u8(0),
                    ScopedAnonymousRecordRemainderRef::Typed(ty) => {
                        fp_b.write_u8(1);
                        fp_b.write_fingerprint(self.scoped_types[ty.0 as usize].structural_fingerprint);
                    }
                    ScopedAnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.scoped_types[key_type.0 as usize].structural_fingerprint);
                    }
                    ScopedAnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => {
                        fp_b.write_u8(3);
                        fp_b.write_fingerprint(self.scoped_types[key_type.0 as usize].structural_fingerprint);
                        fp_b.write_fingerprint(self.scoped_types[value_type.0 as usize].structural_fingerprint);
                    }
                }
            }
            ScopedTypeNode::Pack(pack) => {
                fp_b.write_u8(26);
                fp_b.write_u32(pack.elements.len() as u32);
                for el in pack.elements.iter() {
                    if let Some(label) = &el.label {
                        fp_b.write_u8(1);
                        fp_b.write_str(label);
                    } else {
                        fp_b.write_u8(0);
                    }
                    fp_b.write_u8(match el.presence {
                        StructuralMemberPresenceRef::Required => 0,
                        StructuralMemberPresenceRef::Optional => 1,
                    });
                    fp_b.write_fingerprint(self.scoped_types[el.ty.0 as usize].structural_fingerprint);
                }
                match &pack.positional_remainder {
                    ScopedAnonymousTupleRemainderRef::None => fp_b.write_u8(0),
                    ScopedAnonymousTupleRemainderRef::Unconstrained => fp_b.write_u8(1),
                    ScopedAnonymousTupleRemainderRef::Typed(ty) => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.scoped_types[ty.0 as usize].structural_fingerprint);
                    }
                }
                match &pack.labeled_remainder {
                    ScopedAnonymousTupleRemainderRef::None => fp_b.write_u8(0),
                    ScopedAnonymousTupleRemainderRef::Unconstrained => fp_b.write_u8(1),
                    ScopedAnonymousTupleRemainderRef::Typed(ty) => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.scoped_types[ty.0 as usize].structural_fingerprint);
                    }
                }
            }
            ScopedTypeNode::PackFromPacks { positionals, labeled } => {
                fp_b.write_u8(27);
                fp_b.write_fingerprint(self.scoped_types[positionals.0 as usize].structural_fingerprint);
                fp_b.write_fingerprint(self.scoped_types[labeled.0 as usize].structural_fingerprint);
            }
            ScopedTypeNode::TypeMemberProjection(projection) => {
                fp_b.write_u8(30);
                fp_b.write_fingerprint(self.scoped_types[projection.subject.0 as usize].structural_fingerprint);
                match &projection.selector {
                    telos_type_meta::type_node::TypeMemberSelectorRef::Named(name) => {
                        fp_b.write_u8(0);
                        fp_b.write_str(name);
                    }
                    telos_type_meta::type_node::TypeMemberSelectorRef::Subscript => fp_b.write_u8(1),
                    telos_type_meta::type_node::TypeMemberSelectorRef::Any => fp_b.write_u8(3),
                }
                fp_b.write_u32(projection.arguments.len() as u32);
                for argument in projection.arguments.iter() {
                    match argument {
                        telos_type_meta::scoped_type::ScopedTypeMemberArgumentRef::Type(ty) => {
                            fp_b.write_u8(0);
                            fp_b.write_fingerprint(self.scoped_types[ty.0 as usize].structural_fingerprint);
                        }
                        telos_type_meta::scoped_type::ScopedTypeMemberArgumentRef::ConstInt(value) => {
                            fp_b.write_u8(1);
                            fp_b.write_str(&format!("{value:?}"));
                        }
                        telos_type_meta::scoped_type::ScopedTypeMemberArgumentRef::SelectorPattern(pattern) => {
                            fp_b.write_u8(2);
                            fingerprint_selector_pattern_argument(&mut fp_b, pattern);
                        }
                    }
                }
                if let Some(source) = &projection.source_declaration {
                    fp_b.write_u8(1);
                    write_stable_declaration_fingerprint(&mut fp_b, &source.owner);
                    fp_b.write_str(&source.selector);
                } else {
                    fp_b.write_u8(0);
                }
            }
            ScopedTypeNode::StaticApplication(application) => {
                fp_b.write_u8(28);
                write_stable_declaration_fingerprint(&mut fp_b, &application.definition);
                fp_b.write_u32(application.arguments.len() as u32);
                for argument in application.arguments.iter() {
                    fp_b.write_fingerprint(self.scoped_types[argument.0 as usize].structural_fingerprint);
                }
            }
        }
        let structural_fingerprint = fp_b.finish();
        let id = ScopedTypeNodeId(self.scoped_types.len() as u32);
        self.scoped_types.push(ScopedTypeNodeEntry {
            kind: kind_id,
            form: scoped_node.clone(),
            structural_fingerprint,
        });
        self.scoped_map.insert((scoped_node, kind_id), id);
        Ok(id)
    }

    pub fn export_type_form(&mut self, ty: TypeId) -> Result<TypeNodeId, MetadataExportError> {
        if ty.index() >= self.store.type_count() {
            return Err(MetadataExportError::NonExportableForm(ty));
        }
        if self.query_fingerprints && matches!(self.store.get(ty), TypeData::Family(_)) {
            return self.export_query_family(ty);
        }
        let kind_id = self.export_kind(self.store.kind_of(ty));
        let data = self.store.get(ty).clone();

        let form = match data {
            TypeData::Never => TypeNode::Never,
            TypeData::Unit => TypeNode::Unit,
            TypeData::Any => TypeNode::Any,
            TypeData::Nominal { declaration } => TypeNode::Nominal {
                declaration: self.stable_declaration(&declaration),
            },
            TypeData::Applied { origin, ref arguments } => {
                let origin_id = self.export_type_form(origin)?;
                let mut arg_ids = Vec::new();
                for arg in arguments.iter() {
                    arg_ids.push(self.export_static_argument(*arg, origin)?);
                }
                TypeNode::Applied {
                    origin: origin_id,
                    arguments: arg_ids.into_boxed_slice(),
                }
            }
            TypeData::StaticApplication { definition, ref arguments, .. } => {
                self.referenced_static_definitions.insert(definition.clone());
                let mut arg_ids = Vec::with_capacity(arguments.len());
                for &argument in arguments.iter() {
                    let Some(argument) = argument.as_type_id() else {
                        return Err(MetadataExportError::NonExportableForm(ty));
                    };
                    arg_ids.push(self.export_type_form(argument)?);
                }
                TypeNode::StaticApplication(telos_type_meta::type_node::StaticTypeApplicationRef {
                    definition: self.stable_declaration(&definition),
                    arguments: arg_ids.into_boxed_slice(),
                })
            }
            TypeData::ExactCase { variant, enum_type } => {
                let variant_id = self.store.variant_identity(variant).clone();
                let stable_variant = telos_type_meta::identity::StableVariantRef {
                    owner: self.stable_declaration(&variant_id.owner),
                    selector: variant_id.selector.encode().into(),
                };
                let enum_type = self.export_type_form(enum_type)?;
                TypeNode::ExactCase {
                    variant: stable_variant,
                    enum_type,
                }
            }
            TypeData::Union(ref members) => {
                let mut member_ids = Vec::new();
                for &m in members.iter() {
                    member_ids.push(self.export_type_form(m)?);
                }
                TypeNode::Union(member_ids.into_boxed_slice())
            }
            TypeData::Intersection(ref members) => {
                let mut member_ids = Vec::new();
                for &m in members.iter() {
                    member_ids.push(self.export_type_form(m)?);
                }
                TypeNode::Intersection(member_ids.into_boxed_slice())
            }
            TypeData::Tuple(ref tuple_ty) => {
                let mut elem_refs = Vec::new();
                for el in tuple_ty.elements.iter() {
                    let ty_id = self.export_type_form(el.ty)?;
                    elem_refs.push(TupleElementRef {
                        label: el.label.clone(),
                        ty: ty_id,
                        presence: StructuralMemberPresenceRef::Required,
                    });
                }
                let pos_rem = match tuple_ty.positional_remainder {
                    AnonymousTupleRemainder::None => AnonymousTupleRemainderRef::None,
                    AnonymousTupleRemainder::Unconstrained => AnonymousTupleRemainderRef::Unconstrained,
                    AnonymousTupleRemainder::Typed(t) => AnonymousTupleRemainderRef::Typed(self.export_type_form(t)?),
                };
                let lab_rem = match tuple_ty.labeled_remainder {
                    AnonymousTupleRemainder::None => AnonymousTupleRemainderRef::None,
                    AnonymousTupleRemainder::Unconstrained => AnonymousTupleRemainderRef::Unconstrained,
                    AnonymousTupleRemainder::Typed(t) => AnonymousTupleRemainderRef::Typed(self.export_type_form(t)?),
                };
                if pos_rem == AnonymousTupleRemainderRef::None && lab_rem == AnonymousTupleRemainderRef::None {
                    TypeNode::Tuple(elem_refs.into_boxed_slice())
                } else {
                    TypeNode::OpenTuple(OpenTupleTypeRef {
                        elements: elem_refs.into_boxed_slice(),
                        positional_remainder: pos_rem,
                        labeled_remainder: lab_rem,
                    })
                }
            }
            TypeData::Record(row_id) => {
                let row = self.store.record_row(row_id).clone();
                if self.supports_general_record_rows() {
                    TypeNode::GeneralRecord(self.export_general_record(row_id)?)
                } else {
                    let mut field_refs = Vec::new();
                    for f in row.fields.iter() {
                        let ty_id = self.export_type_form(f.ty)?;
                        let presence = match f.presence {
                            StructuralMemberPresence::Required => StructuralMemberPresenceRef::Required,
                            StructuralMemberPresence::Optional => StructuralMemberPresenceRef::Optional,
                        };
                        field_refs.push(RecordFieldRef {
                            key: to_field_key_ref(&f.key),
                            ty: ty_id,
                            presence,
                        });
                    }
                    match row.tail {
                        crate::types::row::RecordRowTail::Closed => TypeNode::Record(field_refs.into_boxed_slice()),
                        crate::types::row::RecordRowTail::Parameter(parameter) => TypeNode::OpenRecord(OpenRecordTypeRef {
                            fields: field_refs.into_boxed_slice(),
                            tail: self.export_type_parameter(parameter)?,
                        }),
                        crate::types::row::RecordRowTail::Anonymous(remainder) => {
                            let rem_ref = self.export_anonymous_record_remainder(remainder)?;
                            TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
                                fields: field_refs.into_boxed_slice(),
                                remainder: rem_ref,
                            })
                        }
                        crate::types::row::RecordRowTail::Projection(_) => return Err(MetadataExportError::NonExportableForm(ty)),
                    }
                }
            }
            TypeData::Callable(ref call) => {
                let mut params = Vec::new();
                for p in call.parameters.iter() {
                    let ty_id = self.export_type_form(p.ty)?;
                    params.push(CallableParamRef {
                        label: p.label.clone(),
                        ty: ty_id,
                        rest: p.rest != telos_ast::ast::RestMode::None,
                        rest_mode: match p.rest {
                            telos_ast::ast::RestMode::None => None,
                            telos_ast::ast::RestMode::Positional => Some(RestModeRef::Positional),
                            telos_ast::ast::RestMode::Labeled => Some(RestModeRef::Labeled),
                            telos_ast::ast::RestMode::Complete => Some(RestModeRef::Complete),
                        },
                        rest_value: p.rest_value,
                    });
                }
                let return_type = self.export_type_form(call.return_type)?;
                TypeNode::Callable(CallableTypeRef {
                    parameters: params.into_boxed_slice(),
                    return_type,
                })
            }
            TypeData::Parameter(param) => {
                let stable_param = self.export_type_parameter(param)?;
                TypeNode::Parameter(stable_param)
            }
            TypeData::SelfType(s) => TypeNode::SelfType(SelfTypeRef {
                owner: self.stable_declaration(&s.owner),
                side: to_stable_dispatch_side(s.side),
                role: match s.role {
                    SelfRole::InstanceType => SelfRoleRef::InstanceType,
                    SelfRole::ReceiverValue => SelfRoleRef::ReceiverValue,
                },
            }),
            TypeData::AssociatedProjection(proj) => {
                let subject = self.export_type_form(proj.subject)?;
                let arguments = proj
                    .trait_ref
                    .arguments
                    .iter()
                    .map(|&arg| self.export_type_form(arg))
                    .collect::<Result<Vec<_>, _>>()?;
                let trait_application = StableTraitApplicationRef {
                    declaration: self.stable_declaration(&proj.trait_ref.declaration),
                    arguments: arguments.into_boxed_slice(),
                };
                let requirement = StableAssociatedTypeRequirementRef {
                    owner: self.stable_declaration(&proj.requirement.owner),
                    index: proj.requirement.index,
                };
                TypeNode::AssociatedProjection {
                    subject,
                    trait_application,
                    requirement,
                }
            }
            TypeData::Lambda(lam_id) => {
                let lam_data = self.store.arena().get_lambda(lam_id).clone();
                let p_kinds = lam_data.parameter_kinds.iter().map(|&pk| self.export_kind(pk)).collect::<Result<Vec<_>, _>>()?;
                let p_modes: Vec<GenericParameterModeRef> = lam_data
                    .parameter_modes
                    .iter()
                    .map(|&mode| match mode {
                        GenericParameterMode::Single => GenericParameterModeRef::Single,
                        GenericParameterMode::PositionalPack => GenericParameterModeRef::PositionalPack,
                        GenericParameterMode::LabeledPack => GenericParameterModeRef::LabeledPack,
                        GenericParameterMode::CompletePack => GenericParameterModeRef::CompletePack,
                    })
                    .collect();
                let body = self.export_scoped_type_with_binders(lam_data.body, std::slice::from_ref(&lam_data.parameter_kinds))?;
                TypeNode::TypeLambda(TypeLambdaRef {
                    parameter_kinds: p_kinds.into_boxed_slice(),
                    parameter_modes: Some(p_modes.into_boxed_slice()),
                    body,
                })
            }
            TypeData::TypePack(elements) => {
                let exported = elements.iter().map(|&el| self.export_type_form(el)).collect::<Result<Vec<_>, _>>()?;
                TypeNode::TypePack(exported.into_boxed_slice())
            }
            TypeData::OpenTypePack { fixed, remainder } => {
                let fixed = fixed
                    .iter()
                    .map(|&el| self.export_type_form(el))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice();
                let remainder = match remainder {
                    crate::types::store::AnonymousTupleRemainder::None => telos_type_meta::type_node::AnonymousTupleRemainderRef::None,
                    crate::types::store::AnonymousTupleRemainder::Unconstrained => telos_type_meta::type_node::AnonymousTupleRemainderRef::Unconstrained,
                    crate::types::store::AnonymousTupleRemainder::Typed(ty) => {
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(self.export_type_form(ty)?)
                    }
                };
                TypeNode::OpenTypePack { fixed, remainder }
            }
            TypeData::LabeledTypePack(elements) => {
                let exported = elements
                    .iter()
                    .map(|el| {
                        Ok(telos_type_meta::type_node::LabeledTypePackElementRef {
                            label: el.label.clone(),
                            element: self.export_type_form(el.element)?,
                        })
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                TypeNode::LabeledTypePack(exported.into_boxed_slice())
            }
            TypeData::OpenLabeledTypePack { fixed, remainder } => {
                let fixed = fixed
                    .iter()
                    .map(|el| {
                        Ok(telos_type_meta::type_node::LabeledTypePackElementRef {
                            label: el.label.clone(),
                            element: self.export_type_form(el.element)?,
                        })
                    })
                    .collect::<Result<Vec<_>, MetadataExportError>>()?
                    .into_boxed_slice();
                let remainder = match remainder {
                    crate::types::store::AnonymousTupleRemainder::None => telos_type_meta::type_node::AnonymousTupleRemainderRef::None,
                    crate::types::store::AnonymousTupleRemainder::Unconstrained => telos_type_meta::type_node::AnonymousTupleRemainderRef::Unconstrained,
                    crate::types::store::AnonymousTupleRemainder::Typed(ty) => {
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(self.export_type_form(ty)?)
                    }
                };
                TypeNode::OpenLabeledTypePack { fixed, remainder }
            }
            TypeData::CompleteTypePack { positionals, labeled } => TypeNode::CompleteTypePack {
                positionals: self.export_type_form(positionals)?,
                labeled: self.export_type_form(labeled)?,
            },
            TypeData::TypePackConcat(segments) => {
                let exported = segments.iter().map(|&segment| self.export_type_form(segment)).collect::<Result<Vec<_>, _>>()?;
                TypeNode::TypePackConcat(exported.into_boxed_slice())
            }
            TypeData::LabeledTypePackConcat(segments) => {
                let exported = segments.iter().map(|&segment| self.export_type_form(segment)).collect::<Result<Vec<_>, _>>()?;
                TypeNode::LabeledTypePackConcat(exported.into_boxed_slice())
            }
            TypeData::TupleFromPacks { positionals, labeled } => {
                let pos = self.export_type_form(positionals)?;
                let lab = self.export_type_form(labeled)?;
                TypeNode::TupleFromPacks {
                    positionals: pos,
                    labeled: lab,
                }
            }
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                let pos = self.export_type_form(positionals)?;
                let lab = self.export_type_form(labeled)?;
                let ret = self.export_type_form(return_type)?;
                TypeNode::CallableFromPacks {
                    positionals: pos,
                    labeled: lab,
                    return_type: ret,
                }
            }
            TypeData::TypeMemberProjection(proj) => {
                if proj.viewer.is_some()
                    && proj.arguments.iter().any(|argument| {
                        matches!(
                            argument,
                            crate::types::type_member::TypeMemberArgument::Const(crate::types::type_member::ConstTerm::SelectorPattern(_))
                        )
                    })
                {
                    return Err(MetadataExportError::NonExportableForm(ty));
                }
                let subject = match &proj.subject {
                    crate::types::type_member::ProjectionSubject::Type(ty) => self.export_type_form(*ty)?,
                    crate::types::type_member::ProjectionSubject::RecordRow(_) => return Err(MetadataExportError::NonExportableForm(ty)),
                };
                let selector = match &proj.selector {
                    crate::types::type_member::TypeMemberSelector::Named(name) => telos_type_meta::type_node::TypeMemberSelectorRef::Named(name.clone()),
                    crate::types::type_member::TypeMemberSelector::Subscript => telos_type_meta::type_node::TypeMemberSelectorRef::Subscript,
                };
                let arguments = proj
                    .arguments
                    .iter()
                    .map(|arg| match arg {
                        crate::types::type_member::TypeMemberArgument::Type(arg_ty) => {
                            Ok(telos_type_meta::type_node::TypeMemberArgumentRef::Type(self.export_type_form(*arg_ty)?))
                        }
                        crate::types::type_member::TypeMemberArgument::Const(crate::types::type_member::ConstTerm::Int(i)) => {
                            Ok(telos_type_meta::type_node::TypeMemberArgumentRef::ConstInt(i.clone()))
                        }
                        crate::types::type_member::TypeMemberArgument::Const(crate::types::type_member::ConstTerm::SelectorPattern(pattern)) => Ok(
                            telos_type_meta::type_node::TypeMemberArgumentRef::SelectorPattern(export_selector_pattern_argument(pattern)),
                        ),
                        crate::types::type_member::TypeMemberArgument::RecordRow(_) => Err(MetadataExportError::NonExportableForm(ty)),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                TypeNode::TypeMemberProjection(telos_type_meta::type_node::TypeMemberProjectionRef {
                    subject,
                    selector,
                    arguments: arguments.into_boxed_slice(),
                    // Preserve the identity selected by semantic resolution;
                    // never synthesize one here. Source-authored intrinsic
                    // projections are required to arrive with this identity.
                    source_declaration: proj.source_declaration.as_ref().map(|id| telos_type_meta::identity::StableTypeMemberRef {
                        owner: self.stable_declaration(&id.owner),
                        selector: id.selector.name().into(),
                    }),
                })
            }
            TypeData::ConstInt(value) => TypeNode::ConstInt(value.clone()),
            TypeData::Surface(row_id) => {
                let row = self.export_surface_row(row_id)?;
                TypeNode::Surface(row)
            }
            TypeData::RecursiveSurface(row_id) => {
                let row = self.export_surface_row(row_id)?;
                TypeNode::RecursiveSurface(row)
            }
            TypeData::SurfaceSelf(depth) => TypeNode::SurfaceSelf(depth),
            // No portable metadata node exists for `any Tr` or bare `SurfaceRow` yet.
            TypeData::Existential { trait_ref, associated } => {
                let trait_application = StableTraitApplicationRef {
                    declaration: self.stable_declaration(&trait_ref.declaration),
                    arguments: trait_ref.arguments.iter().map(|&arg| self.export_type_form(arg)).collect::<Result<_, _>>()?,
                };
                let associated = associated
                    .iter()
                    .map(|(requirement, ty)| {
                        Ok(telos_type_meta::type_node::ExistentialBindingRef {
                            requirement: StableAssociatedTypeRequirementRef {
                                owner: self.stable_declaration(&requirement.owner),
                                index: requirement.index,
                            },
                            ty: self.export_type_form(*ty)?,
                        })
                    })
                    .collect::<Result<_, MetadataExportError>>()?;
                TypeNode::Existential { trait_application, associated }
            }
            TypeData::SurfaceRow(_) => {
                return Err(MetadataExportError::NonExportableForm(ty));
            }
            TypeData::Exact(value) => {
                let context = self
                    .identity_context
                    .ok_or_else(|| MetadataExportError::StaticValue("exact type export requires a project universe".into()))?;
                let types: &'a TypeStore = self.store;
                let values = types.values();
                let reference = crate::static_value::StaticValueRef::new(values.id(), value);
                let mut exporter = crate::metadata::static_value::StaticValueTableExporter::sharing(values, context, std::rc::Rc::clone(&self.static_values));
                let mut export_type = |ty: TypeId| {
                    let id = self.export_type_form(ty)?;
                    let fp = self.type_node_fingerprint(id.to_owned());
                    Ok((id, fp))
                };
                TypeNode::Exact(exporter.export_value(reference, &mut export_type)?)
            }
            TypeData::StaticData(term) => {
                let domain = self.export_static_domain(term.domain)?;
                let constructor = self
                    .store
                    .static_constructor(term.constructor)
                    .ok_or(MetadataExportError::InvalidStaticConstructor(term.constructor))?;
                let arguments = term
                    .arguments
                    .iter()
                    .map(|argument| self.export_static_argument(*argument, ty))
                    .collect::<Result<Vec<_>, MetadataExportError>>()?;
                TypeNode::StaticData(StaticDataRef {
                    domain,
                    constructor: StaticConstructorRef {
                        declaration: self.stable_declaration(&constructor.declaration),
                        case_name: constructor.case_name.clone(),
                    },
                    arguments: arguments.into_boxed_slice(),
                })
            }
            TypeData::Pack(pack) => {
                let mut elem_refs = Vec::new();
                for el in pack.elements.iter() {
                    let ty_id = self.export_type_form(el.ty)?;
                    elem_refs.push(TupleElementRef {
                        label: el.label.clone(),
                        ty: ty_id,
                        presence: StructuralMemberPresenceRef::Required,
                    });
                }
                let pos_rem = match pack.positional_remainder {
                    AnonymousTupleRemainder::None => AnonymousTupleRemainderRef::None,
                    AnonymousTupleRemainder::Unconstrained => AnonymousTupleRemainderRef::Unconstrained,
                    AnonymousTupleRemainder::Typed(t) => AnonymousTupleRemainderRef::Typed(self.export_type_form(t)?),
                };
                let lab_rem = match pack.labeled_remainder {
                    AnonymousTupleRemainder::None => AnonymousTupleRemainderRef::None,
                    AnonymousTupleRemainder::Unconstrained => AnonymousTupleRemainderRef::Unconstrained,
                    AnonymousTupleRemainder::Typed(t) => AnonymousTupleRemainderRef::Typed(self.export_type_form(t)?),
                };
                TypeNode::Pack(PackTypeRef {
                    elements: elem_refs.into_boxed_slice(),
                    positional_remainder: pos_rem,
                    labeled_remainder: lab_rem,
                })
            }
            TypeData::PackFromPacks { positionals, labeled } => {
                let pos = self.export_type_form(positionals)?;
                let lab = self.export_type_form(labeled)?;
                TypeNode::PackFromPacks {
                    positionals: pos,
                    labeled: lab,
                }
            }
            TypeData::TypeForm(kind) => {
                let kind_node = self.export_kind(kind)?;
                TypeNode::TypeForm(kind_node)
            }
            TypeData::BoundType(level) => TypeNode::BoundType(level),
            TypeData::ClassObject { .. } | TypeData::Family(_) | TypeData::StaticDomainForm { .. } => return Err(MetadataExportError::NonExportableForm(ty)),
        };

        self.intern_type_node(form, kind_id?)
    }

    fn intern_type_node(&mut self, form: TypeNode, kind: KindNodeId) -> Result<TypeNodeId, MetadataExportError> {
        if let Some(&id) = self.type_map.get(&form) {
            return Ok(id);
        }

        let mut fp_b = FingerprintBuilder::new();
        match &form {
            TypeNode::Never => fp_b.write_u8(1),
            TypeNode::Unit => fp_b.write_u8(2),
            TypeNode::Any => fp_b.write_u8(26),
            TypeNode::ConstInt(value) => {
                fp_b.write_u8(22);
                fp_b.write_str(&value.to_string());
            }
            TypeNode::StaticData(static_data) => {
                fp_b.write_u8(23);
                self.write_static_domain_fingerprint(&mut fp_b, &static_data.domain);
                write_stable_declaration_fingerprint(&mut fp_b, &static_data.constructor.declaration);
                fp_b.write_str(&static_data.constructor.case_name);
                fp_b.write_u32(static_data.arguments.len() as u32);
                for argument in static_data.arguments.iter() {
                    self.write_static_argument_fingerprint(&mut fp_b, argument);
                }
            }
            TypeNode::Nominal { declaration } => {
                fp_b.write_u8(3);
                // Nominal identity includes its owning project and module. A
                // declaration path alone aliases independently declared types
                // (including identically named types in different packages).
                write_stable_declaration_fingerprint(&mut fp_b, declaration);
            }
            TypeNode::Applied { origin, arguments } => {
                fp_b.write_u8(4);
                fp_b.write_fingerprint(self.type_node_fingerprint(origin.to_owned()));
                fp_b.write_u32(arguments.len() as u32);
                for arg in arguments.iter() {
                    self.write_static_argument_fingerprint(&mut fp_b, arg);
                }
            }
            TypeNode::Union(members) => {
                fp_b.write_u8(5);
                let mut member_fingerprints = members.iter().map(|member| self.type_node_fingerprint(member.to_owned())).collect::<Vec<_>>();
                member_fingerprints.sort_unstable();
                fp_b.write_u32(member_fingerprints.len() as u32);
                for fingerprint in member_fingerprints {
                    fp_b.write_fingerprint(fingerprint);
                }
            }
            TypeNode::Intersection(members) => {
                fp_b.write_u8(46);
                let mut member_fingerprints = members.iter().map(|member| self.type_node_fingerprint(member.to_owned())).collect::<Vec<_>>();
                member_fingerprints.sort_unstable();
                fp_b.write_u32(member_fingerprints.len() as u32);
                for fingerprint in member_fingerprints {
                    fp_b.write_fingerprint(fingerprint);
                }
            }
            TypeNode::Tuple(elements) => {
                fp_b.write_u8(6);
                fp_b.write_u32(elements.len() as u32);
                for el in elements.iter() {
                    if let Some(label) = &el.label {
                        fp_b.write_u8(1);
                        fp_b.write_str(label);
                    } else {
                        fp_b.write_u8(0);
                    }
                    fp_b.write_u8(match el.presence {
                        StructuralMemberPresenceRef::Required => 0,
                        StructuralMemberPresenceRef::Optional => 1,
                    });
                    fp_b.write_fingerprint(self.type_node_fingerprint(el.ty.to_owned()));
                }
            }
            TypeNode::Record(fields) => {
                fp_b.write_u8(7);
                fp_b.write_u32(fields.len() as u32);
                for f in fields.iter() {
                    self.write_field_key_fingerprint(&mut fp_b, &f.key);
                    fp_b.write_u8(match f.presence {
                        StructuralMemberPresenceRef::Required => 0,
                        StructuralMemberPresenceRef::Optional => 1,
                    });
                    fp_b.write_fingerprint(self.type_node_fingerprint(f.ty.to_owned()));
                }
            }
            TypeNode::GeneralRecord(record) => {
                fp_b.write_u8(28);
                self.write_general_record_fingerprint(&mut fp_b, record);
            }
            TypeNode::OpenRecord(open_rec) => {
                fp_b.write_u8(12);
                fp_b.write_u32(open_rec.fields.len() as u32);
                for f in open_rec.fields.iter() {
                    self.write_field_key_fingerprint(&mut fp_b, &f.key);
                    fp_b.write_u8(match f.presence {
                        StructuralMemberPresenceRef::Required => 0,
                        StructuralMemberPresenceRef::Optional => 1,
                    });
                    fp_b.write_fingerprint(self.type_node_fingerprint(f.ty.to_owned()));
                }
                self.write_stable_parameter_fingerprint(&mut fp_b, &open_rec.tail);
            }
            TypeNode::OpenTuple(open_tuple) => {
                fp_b.write_u8(24);
                fp_b.write_u32(open_tuple.elements.len() as u32);
                for el in open_tuple.elements.iter() {
                    if let Some(label) = &el.label {
                        fp_b.write_u8(1);
                        fp_b.write_str(label);
                    } else {
                        fp_b.write_u8(0);
                    }
                    fp_b.write_u8(match el.presence {
                        StructuralMemberPresenceRef::Required => 0,
                        StructuralMemberPresenceRef::Optional => 1,
                    });
                    fp_b.write_fingerprint(self.type_node_fingerprint(el.ty.to_owned()));
                }
                match &open_tuple.positional_remainder {
                    AnonymousTupleRemainderRef::None => fp_b.write_u8(0),
                    AnonymousTupleRemainderRef::Unconstrained => fp_b.write_u8(1),
                    AnonymousTupleRemainderRef::Typed(ty) => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.type_node_fingerprint(ty.to_owned()));
                    }
                }
                match &open_tuple.labeled_remainder {
                    AnonymousTupleRemainderRef::None => fp_b.write_u8(0),
                    AnonymousTupleRemainderRef::Unconstrained => fp_b.write_u8(1),
                    AnonymousTupleRemainderRef::Typed(ty) => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.type_node_fingerprint(ty.to_owned()));
                    }
                }
            }
            TypeNode::AnonymousRecord(anon_rec) => {
                fp_b.write_u8(25);
                fp_b.write_u32(anon_rec.fields.len() as u32);
                for f in anon_rec.fields.iter() {
                    self.write_field_key_fingerprint(&mut fp_b, &f.key);
                    fp_b.write_u8(match f.presence {
                        StructuralMemberPresenceRef::Required => 0,
                        StructuralMemberPresenceRef::Optional => 1,
                    });
                    fp_b.write_fingerprint(self.type_node_fingerprint(f.ty.to_owned()));
                }
                match &anon_rec.remainder {
                    AnonymousRecordRemainderRef::Unconstrained => fp_b.write_u8(0),
                    AnonymousRecordRemainderRef::Typed(ty) => {
                        fp_b.write_u8(1);
                        fp_b.write_fingerprint(self.type_node_fingerprint(ty.to_owned()));
                    }
                    AnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.type_node_fingerprint(key_type.to_owned()));
                    }
                    AnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => {
                        fp_b.write_u8(3);
                        fp_b.write_fingerprint(self.type_node_fingerprint(key_type.to_owned()));
                        fp_b.write_fingerprint(self.type_node_fingerprint(value_type.to_owned()));
                    }
                }
            }
            TypeNode::Callable(call) => {
                fp_b.write_u8(8);
                fp_b.write_u32(call.parameters.len() as u32);
                let has_value_roles = call.parameters.iter().any(|p| p.rest_value.is_some());
                if has_value_roles {
                    fp_b.write_u8(0xff);
                }
                for p in call.parameters.iter() {
                    if has_value_roles {
                        if let Some(label) = &p.label {
                            fp_b.write_u8(1);
                            fp_b.write_str(label);
                        } else {
                            fp_b.write_u8(0);
                        }
                    }
                    // Fixed and legacy fingerprints retain their prior tag;
                    // exact lanes must not collapse to the same identity.
                    fp_b.write_u8(match p.rest_mode {
                        Some(RestModeRef::Positional) => 2,
                        Some(RestModeRef::Labeled) => 3,
                        Some(RestModeRef::Complete) => 4,
                        _ => u8::from(p.rest),
                    });
                    if let Some(role) = p.rest_value {
                        fp_b.write_u8(match role {
                            telos_type_meta::declaration::RestValueKindRef::Unconstrained => 5,
                            telos_type_meta::declaration::RestValueKindRef::Element => 6,
                            telos_type_meta::declaration::RestValueKindRef::Lane => 7,
                        });
                    }
                    fp_b.write_fingerprint(self.type_node_fingerprint(p.ty.to_owned()));
                }
                fp_b.write_fingerprint(self.type_node_fingerprint(call.return_type.to_owned()));
            }
            TypeNode::Parameter(param) => {
                // The owner is part of the identity: two binders' parameters at
                // the same index are different types. An index-only digest let
                // source-free artifact recipes resolve a callable's `Arm` to a
                // same-index parameter of another declaration.
                fp_b.write_u8(9);
                self.write_stable_parameter_fingerprint(&mut fp_b, param);
            }
            TypeNode::SelfType(s) => {
                fp_b.write_u8(10);
                for c in s.owner.path.iter() {
                    fp_b.write_str(c);
                }
            }
            TypeNode::TypeLambda(lambda) => {
                fp_b.write_u8(11);
                fp_b.write_u32(lambda.parameter_kinds.len() as u32);
                for pk in lambda.parameter_kinds.iter() {
                    fp_b.write_fingerprint(self.kinds[pk.0 as usize].structural_fingerprint);
                }
                if let Some(modes) = &lambda.parameter_modes {
                    fp_b.write_u8(1);
                    fp_b.write_u32(modes.len() as u32);
                    for m in modes.iter() {
                        fp_b.write_u8(match m {
                            GenericParameterModeRef::Single => 0,
                            GenericParameterModeRef::PositionalPack => 1,
                            GenericParameterModeRef::LabeledPack => 2,
                            GenericParameterModeRef::CompletePack => 3,
                        });
                    }
                } else {
                    fp_b.write_u8(0);
                }
                fp_b.write_fingerprint(self.scoped_types[lambda.body.0 as usize].structural_fingerprint);
            }
            TypeNode::Existential { trait_application, associated } => {
                fp_b.write_u8(49);
                write_stable_declaration_fingerprint(&mut fp_b, &trait_application.declaration);
                fp_b.write_u32(trait_application.arguments.len() as u32);
                for &argument in &trait_application.arguments {
                    fp_b.write_fingerprint(self.type_node_fingerprint(argument));
                }
                fp_b.write_u32(associated.len() as u32);
                for binding in associated {
                    write_stable_declaration_fingerprint(&mut fp_b, &binding.requirement.owner);
                    fp_b.write_u32(binding.requirement.index);
                    fp_b.write_fingerprint(self.type_node_fingerprint(binding.ty));
                }
            }
            TypeNode::AssociatedProjection {
                subject,
                trait_application,
                requirement,
            } => {
                fp_b.write_u8(13);
                fp_b.write_fingerprint(self.type_node_fingerprint(subject.to_owned()));
                for c in trait_application.declaration.path.iter() {
                    fp_b.write_str(c);
                }
                fp_b.write_u32(trait_application.arguments.len() as u32);
                for arg in trait_application.arguments.iter() {
                    fp_b.write_fingerprint(self.type_node_fingerprint(arg.to_owned()));
                }
                for c in requirement.owner.path.iter() {
                    fp_b.write_str(c);
                }
                fp_b.write_u32(requirement.index);
            }
            TypeNode::TypePack(elements) => {
                fp_b.write_u8(14);
                fp_b.write_u32(elements.len() as u32);
                for el in elements.iter() {
                    fp_b.write_fingerprint(self.type_node_fingerprint(el.to_owned()));
                }
            }
            TypeNode::OpenTypePack { fixed, remainder } => {
                fp_b.write_u8(47);
                fp_b.write_u32(fixed.len() as u32);
                for el in fixed.iter() {
                    fp_b.write_fingerprint(self.type_node_fingerprint(el.to_owned()));
                }
                match remainder {
                    AnonymousTupleRemainderRef::None => fp_b.write_u8(0),
                    AnonymousTupleRemainderRef::Unconstrained => fp_b.write_u8(1),
                    AnonymousTupleRemainderRef::Typed(ty) => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.type_node_fingerprint(ty.to_owned()));
                    }
                }
            }
            TypeNode::LabeledTypePack(elements) => {
                fp_b.write_u8(15);
                fp_b.write_u32(elements.len() as u32);
                for el in elements.iter() {
                    fp_b.write_str(&el.label);
                    fp_b.write_fingerprint(self.type_node_fingerprint(el.element.to_owned()));
                }
            }
            TypeNode::OpenLabeledTypePack { fixed, remainder } => {
                fp_b.write_u8(48);
                fp_b.write_u32(fixed.len() as u32);
                for el in fixed.iter() {
                    fp_b.write_str(&el.label);
                    fp_b.write_fingerprint(self.type_node_fingerprint(el.element.to_owned()));
                }
                match remainder {
                    AnonymousTupleRemainderRef::None => fp_b.write_u8(0),
                    AnonymousTupleRemainderRef::Unconstrained => fp_b.write_u8(1),
                    AnonymousTupleRemainderRef::Typed(ty) => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.type_node_fingerprint(ty.to_owned()));
                    }
                }
            }
            TypeNode::CompleteTypePack { positionals, labeled } => {
                fp_b.write_u8(18);
                fp_b.write_fingerprint(self.type_node_fingerprint(positionals.to_owned()));
                fp_b.write_fingerprint(self.type_node_fingerprint(labeled.to_owned()));
            }
            TypeNode::TypePackConcat(segments) => {
                fp_b.write_u8(19);
                fp_b.write_u32(segments.len() as u32);
                for segment in segments.iter() {
                    fp_b.write_fingerprint(self.type_node_fingerprint(segment.to_owned()));
                }
            }
            TypeNode::LabeledTypePackConcat(segments) => {
                fp_b.write_u8(20);
                fp_b.write_u32(segments.len() as u32);
                for segment in segments.iter() {
                    fp_b.write_fingerprint(self.type_node_fingerprint(segment.to_owned()));
                }
            }
            TypeNode::TupleFromPacks { positionals, labeled } => {
                fp_b.write_u8(16);
                fp_b.write_fingerprint(self.type_node_fingerprint(positionals.to_owned()));
                fp_b.write_fingerprint(self.type_node_fingerprint(labeled.to_owned()));
            }
            TypeNode::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                fp_b.write_u8(21);
                fp_b.write_fingerprint(self.type_node_fingerprint(positionals.to_owned()));
                fp_b.write_fingerprint(self.type_node_fingerprint(labeled.to_owned()));
                fp_b.write_fingerprint(self.type_node_fingerprint(return_type.to_owned()));
            }
            TypeNode::TypeMemberProjection(proj) => {
                fp_b.write_u8(17);
                fp_b.write_fingerprint(self.type_node_fingerprint(proj.subject.to_owned()));
                if let Some(source) = &proj.source_declaration {
                    fp_b.write_u8(1);
                    write_stable_declaration_fingerprint(&mut fp_b, &source.owner);
                    fp_b.write_str(&source.selector);
                } else {
                    fp_b.write_u8(0);
                }
                match &proj.selector {
                    telos_type_meta::type_node::TypeMemberSelectorRef::Named(name) => {
                        fp_b.write_u8(0);
                        fp_b.write_str(name);
                    }
                    telos_type_meta::type_node::TypeMemberSelectorRef::Subscript => {
                        fp_b.write_u8(1);
                    }
                    telos_type_meta::type_node::TypeMemberSelectorRef::Any => {
                        fp_b.write_u8(3);
                    }
                }
                fp_b.write_u32(proj.arguments.len() as u32);
                for arg in proj.arguments.iter() {
                    match arg {
                        telos_type_meta::type_node::TypeMemberArgumentRef::Type(ty) => {
                            fp_b.write_u8(0);
                            fp_b.write_fingerprint(self.type_node_fingerprint(ty.to_owned()));
                        }
                        telos_type_meta::type_node::TypeMemberArgumentRef::ConstInt(i) => {
                            fp_b.write_u8(1);
                            fp_b.write_str(&i.to_string());
                        }
                        telos_type_meta::type_node::TypeMemberArgumentRef::SelectorPattern(pattern) => {
                            fp_b.write_u8(2);
                            fingerprint_selector_pattern_argument(&mut fp_b, pattern);
                        }
                    }
                }
            }
            TypeNode::Pack(pack) => {
                fp_b.write_u8(26);
                fp_b.write_u32(pack.elements.len() as u32);
                for el in pack.elements.iter() {
                    if let Some(label) = &el.label {
                        fp_b.write_u8(1);
                        fp_b.write_str(label);
                    } else {
                        fp_b.write_u8(0);
                    }
                    fp_b.write_u8(match el.presence {
                        StructuralMemberPresenceRef::Required => 0,
                        StructuralMemberPresenceRef::Optional => 1,
                    });
                    fp_b.write_fingerprint(self.type_node_fingerprint(el.ty.to_owned()));
                }
                match &pack.positional_remainder {
                    AnonymousTupleRemainderRef::None => fp_b.write_u8(0),
                    AnonymousTupleRemainderRef::Unconstrained => fp_b.write_u8(1),
                    AnonymousTupleRemainderRef::Typed(ty) => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.type_node_fingerprint(ty.to_owned()));
                    }
                }
                match &pack.labeled_remainder {
                    AnonymousTupleRemainderRef::None => fp_b.write_u8(0),
                    AnonymousTupleRemainderRef::Unconstrained => fp_b.write_u8(1),
                    AnonymousTupleRemainderRef::Typed(ty) => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.type_node_fingerprint(ty.to_owned()));
                    }
                }
            }
            TypeNode::PackFromPacks { positionals, labeled } => {
                fp_b.write_u8(27);
                fp_b.write_fingerprint(self.type_node_fingerprint(positionals.to_owned()));
                fp_b.write_fingerprint(self.type_node_fingerprint(labeled.to_owned()));
            }
            TypeNode::TypeForm(kind_node) => {
                fp_b.write_u8(29);
                fp_b.write_fingerprint(self.kinds[kind_node.0 as usize].structural_fingerprint);
            }
            TypeNode::BoundType(level) => {
                fp_b.write_u8(30);
                fp_b.write_u32(*level);
            }
            TypeNode::Exact(value) => {
                fp_b.write_u8(31);
                fp_b.write_fingerprint(self.static_values.fingerprint(*value));
            }
            TypeNode::StaticApplication(application) => {
                fp_b.write_u8(32);
                write_stable_declaration_fingerprint(&mut fp_b, &application.definition);
                fp_b.write_u32(application.arguments.len() as u32);
                for argument in application.arguments.iter() {
                    fp_b.write_fingerprint(self.type_node_fingerprint(argument.to_owned()));
                }
            }
            TypeNode::Surface(row) | TypeNode::RecursiveSurface(row) => {
                fp_b.write_u8(if matches!(form, TypeNode::RecursiveSurface(_)) { 34 } else { 33 });
                fp_b.write_u32(row.entries.len() as u32);
                for entry in row.entries.iter() {
                    fp_b.write_str(&entry.selector);
                    fp_b.write_u8(if entry.optional { 1 } else { 0 });
                    fp_b.write_u32(entry.arms.len() as u32);
                    for arm in entry.arms.iter() {
                        fp_b.write_fingerprint(self.type_node_fingerprint(arm.signature.to_owned()));
                        fp_b.write_u8(if arm.is_final { 1 } else { 0 });
                        fp_b.write_u8(if arm.routable { 1 } else { 0 });
                    }
                }
                fp_b.write_u32(row.rest_entries.len() as u32);
                for rest in row.rest_entries.iter() {
                    fp_b.write_str(&rest.pattern);
                    fp_b.write_u8(if rest.optional { 1 } else { 0 });
                    fp_b.write_u32(rest.arms.len() as u32);
                    for arm in rest.arms.iter() {
                        fp_b.write_fingerprint(self.type_node_fingerprint(arm.signature.to_owned()));
                        fp_b.write_u8(if arm.is_final { 1 } else { 0 });
                        fp_b.write_u8(if arm.routable { 1 } else { 0 });
                    }
                }
                match &row.tail {
                    telos_type_meta::type_node::SurfaceRowTailRef::Closed => fp_b.write_u8(0),
                    telos_type_meta::type_node::SurfaceRowTailRef::Open => fp_b.write_u8(1),
                    telos_type_meta::type_node::SurfaceRowTailRef::Parameter(param) => {
                        fp_b.write_u8(2);
                        self.write_stable_parameter_fingerprint(&mut fp_b, param);
                    }
                    telos_type_meta::type_node::SurfaceRowTailRef::Projection(proj) => {
                        fp_b.write_u8(3);
                        fp_b.write_fingerprint(self.type_node_fingerprint(proj.to_owned()));
                    }
                }
            }
            TypeNode::SurfaceSelf(depth) => {
                fp_b.write_u8(35);
                fp_b.write_u32(*depth);
            }
            TypeNode::ExactCase { variant, enum_type } => {
                fp_b.write_u8(36);
                fp_b.write_u32(variant.owner.module.path.len() as u32);
                for c in variant.owner.module.path.iter() {
                    fp_b.write_str(c);
                }
                fp_b.write_u32(variant.owner.path.len() as u32);
                for c in variant.owner.path.iter() {
                    fp_b.write_str(c);
                }
                fp_b.write_str(&variant.selector);
                fp_b.write_fingerprint(self.type_node_fingerprint(enum_type.to_owned()));
            }
        }
        let structural_fingerprint = fp_b.finish();

        let id = TypeNodeId(u32::try_from(self.types.len()).expect("type projection index overflow"));
        assert!(id.0 < QUERY_TYPE_NODE_BASE, "type projection exhausted concrete node IDs");
        self.types.push(TypeNodeEntry {
            kind,
            form: form.clone(),
            structural_fingerprint,
        });
        self.type_map.insert(form, id);
        Ok(id)
    }

    fn export_surface_row(&mut self, row_id: crate::types::id::SurfaceRowId) -> Result<telos_type_meta::type_node::SurfaceRowRef, MetadataExportError> {
        let row = self.store.surface_row(row_id).clone();
        let mut entries = Vec::with_capacity(row.entries.len());
        for entry in row.entries.iter() {
            let mut arms = Vec::with_capacity(entry.arms.len());
            for arm in entry.arms.iter() {
                arms.push(telos_type_meta::type_node::SurfaceRouteArmRef {
                    signature: self.export_type_form(arm.signature)?,
                    is_final: arm.is_final,
                    routable: arm.routable,
                });
            }
            entries.push(telos_type_meta::type_node::SurfaceRowEntryRef {
                selector: entry.selector.encode().into_boxed_str(),
                optional: entry.optional,
                arms: arms.into_boxed_slice(),
            });
        }
        let mut rest_entries = Vec::with_capacity(row.rest_entries.len());
        for rest in row.rest_entries.iter() {
            let mut arms = Vec::with_capacity(rest.arms.len());
            for arm in rest.arms.iter() {
                arms.push(telos_type_meta::type_node::SurfaceRouteArmRef {
                    signature: self.export_type_form(arm.signature)?,
                    is_final: arm.is_final,
                    routable: arm.routable,
                });
            }
            rest_entries.push(telos_type_meta::type_node::SurfaceRestEntryRef {
                pattern: rest.domain.encode().into_boxed_str(),
                optional: rest.optional,
                arms: arms.into_boxed_slice(),
            });
        }
        let tail = match row.tail {
            crate::types::row::SurfaceRowTail::Closed => telos_type_meta::type_node::SurfaceRowTailRef::Closed,
            crate::types::row::SurfaceRowTail::Open => telos_type_meta::type_node::SurfaceRowTailRef::Open,
            crate::types::row::SurfaceRowTail::Parameter(param) => telos_type_meta::type_node::SurfaceRowTailRef::Parameter(self.export_type_parameter(param)?),
            crate::types::row::SurfaceRowTail::Projection(proj) => telos_type_meta::type_node::SurfaceRowTailRef::Projection(self.export_type_form(proj)?),
        };
        Ok(telos_type_meta::type_node::SurfaceRowRef {
            entries: entries.into_boxed_slice(),
            rest_entries: rest_entries.into_boxed_slice(),
            tail,
        })
    }

    /// Registers a query-only Family leaf in the projection. Its children
    /// use the same recursive fingerprint path as any other type.
    fn export_query_family(&mut self, ty: TypeId) -> Result<TypeNodeId, MetadataExportError> {
        if let Some(&id) = self.query_family_map.get(&ty) {
            return Ok(id);
        }
        let TypeData::Family(id) = self.store.get(ty) else {
            return Err(MetadataExportError::NonExportableForm(ty));
        };
        use crate::types::family::FamilyMemberTypeKind;
        use telos_common::selector::{SelectorKind, SelectorSlot};
        let members = self.store.get_family(*id).members.clone();
        let mut hash = FingerprintBuilder::new();
        hash.write_str("telos.query.structural-family.v1");
        hash.write_u32(members.len() as u32);
        for member in members.iter() {
            hash.write_u8(match member.operation.kind {
                SelectorKind::Getter => 0,
                SelectorKind::Setter => 1,
                SelectorKind::Method => 2,
                SelectorKind::SubscriptGet => 3,
                SelectorKind::SubscriptSet => 4,
            });
            hash.write_u32(member.operation.slots.len() as u32);
            for slot in member.operation.slots.iter() {
                match slot {
                    SelectorSlot::Positional => hash.write_u8(0),
                    SelectorSlot::Label(label) => {
                        hash.write_u8(1);
                        hash.write_str(label);
                    }
                }
            }
            hash.write_u8(match member.member_kind {
                FamilyMemberTypeKind::Value => 0,
                FamilyMemberTypeKind::Callable => 1,
            });
            hash.write_fingerprint(self.type_fingerprint(member.ty)?);
        }
        let fingerprint = hash.finish();
        let kind = self.export_kind(self.store.kind_of(ty))?;
        let offset = u32::try_from(self.query_type_nodes.len())
            .ok()
            .and_then(|n| QUERY_TYPE_NODE_BASE.checked_add(n))
            .ok_or(MetadataExportError::NonExportableForm(ty))?;
        let node = TypeNodeId(offset);
        self.query_type_nodes.push(QueryTypeNode { kind, fingerprint });
        self.query_family_map.insert(ty, node);
        Ok(node)
    }

    /// Fingerprints a canonical type using the same projection that owns its
    /// metadata type graph. Query mode also admits structural Family leaves.
    pub fn type_fingerprint(&mut self, ty: TypeId) -> Result<Fingerprint128, MetadataExportError> {
        let id = self.export_type_form(ty)?;
        Ok(self.type_node_fingerprint(id))
    }

    pub(crate) fn type_node_fingerprint(&self, id: TypeNodeId) -> Fingerprint128 {
        if id.0 >= QUERY_TYPE_NODE_BASE {
            self.query_type_nodes[(id.0 - QUERY_TYPE_NODE_BASE) as usize].fingerprint
        } else {
            self.types[id.0 as usize].structural_fingerprint
        }
    }

    fn type_node_kind(&self, id: TypeNodeId) -> KindNodeId {
        if id.0 >= QUERY_TYPE_NODE_BASE {
            self.query_type_nodes[(id.0 - QUERY_TYPE_NODE_BASE) as usize].kind
        } else {
            self.types[id.0 as usize].kind
        }
    }

    fn type_node_form(&self, id: TypeNodeId) -> Option<&TypeNode> {
        self.types.get(id.0 as usize).map(|entry| &entry.form)
    }

    pub(crate) fn record_row_fingerprint(&mut self, row: RecordRowId) -> Result<Fingerprint128, MetadataExportError> {
        if !self.supports_general_record_rows() {
            return Err(MetadataExportError::QueryOnlyTypeProjection);
        }
        let record = self.export_general_record(row)?;
        let mut builder = FingerprintBuilder::new();
        builder.write_u8(29);
        self.write_general_record_fingerprint(&mut builder, &record);
        Ok(builder.finish())
    }

    pub(crate) fn declaration_fingerprint(&self, declaration: &crate::identity::DeclarationId) -> Fingerprint128 {
        let mut builder = FingerprintBuilder::new();
        write_stable_declaration_fingerprint(&mut builder, &self.stable_declaration(declaration));
        builder.finish()
    }

    pub(crate) fn parameter_fingerprint(&mut self, parameter: TypeParameterId) -> Result<Fingerprint128, MetadataExportError> {
        let stable = self.export_type_parameter(parameter)?;
        let mut builder = FingerprintBuilder::new();
        self.write_stable_parameter_fingerprint(&mut builder, &stable);
        Ok(builder.finish())
    }

    pub(crate) fn kind_fingerprint(&mut self, kind: KindId) -> Result<Fingerprint128, MetadataExportError> {
        let id = self.export_kind(kind)?;
        Ok(self.kinds[id.0 as usize].structural_fingerprint)
    }

    pub fn export_type_term(&mut self, term: &TypeTerm) -> Result<TypeNodeId, MetadataExportError> {
        match term {
            TypeTerm::Canonical(ty) => self.export_type_form(*ty),
            TypeTerm::SelfType(s) => {
                let self_node = TypeNode::SelfType(SelfTypeRef {
                    owner: self.stable_declaration(&s.owner),
                    side: to_stable_dispatch_side(s.side),
                    role: match s.role {
                        SelfRole::InstanceType => SelfRoleRef::InstanceType,
                        SelfRole::ReceiverValue => SelfRoleRef::ReceiverValue,
                    },
                });
                if let Some(&id) = self.type_map.get(&self_node) {
                    return Ok(id);
                }
                let kind_id = self.export_kind(self.store.kind_of(self.store.unit()))?;
                let mut fp_b = FingerprintBuilder::new();
                fp_b.write_u8(10);
                let stable_owner = self.stable_declaration(&s.owner);
                for c in stable_owner.module.path.iter() {
                    fp_b.write_str(c);
                }
                for c in stable_owner.path.iter() {
                    fp_b.write_str(c);
                }
                fp_b.write_u8(match s.side {
                    crate::identity::DispatchSide::Instance => 1,
                    crate::identity::DispatchSide::Class => 2,
                });
                fp_b.write_u8(match s.role {
                    SelfRole::InstanceType => 1,
                    SelfRole::ReceiverValue => 2,
                });
                let structural_fingerprint = fp_b.finish();
                let id = TypeNodeId(u32::try_from(self.types.len()).expect("type projection index overflow"));
                assert!(id.0 < QUERY_TYPE_NODE_BASE, "type projection exhausted concrete node IDs");
                self.types.push(TypeNodeEntry {
                    kind: kind_id,
                    form: self_node.clone(),
                    structural_fingerprint,
                });
                self.type_map.insert(self_node, id);
                Ok(id)
            }
            TypeTerm::Infer(_) => Err(MetadataExportError::InferenceVariable),
        }
    }

    /// Durable metadata accepts canonical forms only. Query-local rigid terms
    /// stay behind this explicit guard and must be widened before publication.
    pub fn validate_local_type_export(&self, local_type: &LocalType) -> Result<(), MetadataExportError> {
        if local_type.free_rigids().is_empty() {
            Ok(())
        } else {
            Err(MetadataExportError::ScopedLocalType)
        }
    }

    pub fn export_generic_signature(&mut self, sig: &GenericSignature) -> Result<GenericSignatureRecordId, MetadataExportError> {
        sig.validate_publishable(self.store).map_err(MetadataExportError::InvalidGenericSignature)?;
        let key = (sig.owner.clone(), sig.parameters.clone(), sig.constraints.clone());
        if let Some(&id) = self.sig_map.get(&key) {
            return Ok(id);
        }

        let owner_ref = match &sig.owner {
            TypeParameterOwner::Declaration(d) => StableTypeParameterOwnerRef::Declaration(self.stable_declaration(d)),
            TypeParameterOwner::Callable(c) => StableTypeParameterOwnerRef::Callable(self.stable_callable(c)),
            TypeParameterOwner::Impl(i) => StableTypeParameterOwnerRef::Impl(self.stable_impl(i)),
        };

        let mut param_refs = Vec::new();
        for &param in sig.parameters.iter() {
            param_refs.push(self.export_type_parameter(param)?);
        }

        let mut constraint_refs = Vec::new();
        for c in sig.constraints.iter() {
            match c {
                GenericConstraint::Subtype { lower, upper } => {
                    let l = self.export_type_term(lower)?;
                    let u = self.export_type_term(upper)?;
                    constraint_refs.push(GenericConstraintRef::Subtype { lower: l, upper: u });
                }
                GenericConstraint::Equivalent { left, right } => {
                    let l = self.export_type_term(left)?;
                    let r = self.export_type_term(right)?;
                    constraint_refs.push(GenericConstraintRef::Equivalent {
                        left: l.min(r),
                        right: l.max(r),
                    });
                }
                GenericConstraint::Conforms { subject, trait_ref } => {
                    let subject = self.export_type_term(subject)?;
                    let arguments = trait_ref
                        .arguments
                        .iter()
                        .map(|&argument| self.export_type_form(argument))
                        .collect::<Result<Vec<_>, _>>()?;
                    constraint_refs.push(GenericConstraintRef::Conforms {
                        subject,
                        trait_application: StableTraitApplicationRef {
                            declaration: self.stable_declaration(&trait_ref.declaration),
                            arguments: arguments.into_boxed_slice(),
                        },
                    });
                }
            }
        }
        constraint_refs.sort_unstable();

        let id = GenericSignatureRecordId(self.generic_signatures.len() as u32);
        self.generic_signatures.push(GenericSignatureRecord {
            owner: owner_ref,
            parameters: param_refs.into_boxed_slice(),
            constraints: constraint_refs.into_boxed_slice(),
        });
        self.sig_map.insert(key, id);
        Ok(id)
    }

    fn export_declared_type_fact(&mut self, fact: &DeclaredTypeFact) -> PublishedTypeSlot {
        match &fact.state {
            DeclaredTypeState::Known(term) => match self.export_type_term(term) {
                Ok(form) => {
                    let authority = match fact.basis {
                        DeclaredTypeBasis::SourceAnnotation => PublishedTypeAuthority::DeclaredAnnotation,
                        DeclaredTypeBasis::NativeSignature => PublishedTypeAuthority::TrustedNative,
                        DeclaredTypeBasis::DeclarationSemantics | DeclaredTypeBasis::ConstructorSemantics => PublishedTypeAuthority::GeneratedDeclaration,
                        DeclaredTypeBasis::InitializerInference
                        | DeclaredTypeBasis::BodyInference
                        | DeclaredTypeBasis::ContextualTyping
                        | DeclaredTypeBasis::PatternDecomposition
                        | DeclaredTypeBasis::Unspecified => PublishedTypeAuthority::CompilerInferred,
                    };
                    PublishedTypeSlot::Known { form, authority }
                }
                Err(_) => PublishedTypeSlot::Unavailable {
                    reason: MetadataUnavailableReason::IncompatibleModel,
                },
            },
            DeclaredTypeState::Dynamic(reason) => PublishedTypeSlot::Dynamic {
                reason: match reason {
                    crate::types::evidence::DynamicReason::ExplicitEscape => DynamicReasonRef::ExplicitEscape,
                    crate::types::evidence::DynamicReason::DynamicRestPack | crate::types::evidence::DynamicReason::RuntimeReflection => {
                        DynamicReasonRef::UncheckedBoundary
                    }
                },
            },
            DeclaredTypeState::Unknown(reason) => PublishedTypeSlot::Unknown {
                reason: match reason {
                    crate::types::evidence::UnknownReason::UnannotatedDeclaration
                    | crate::types::evidence::UnknownReason::NoTypeEvidence
                    | crate::types::evidence::UnknownReason::MissingInitializer => UnknownReasonRef::UnannotatedDeclaration,
                    crate::types::evidence::UnknownReason::OpaqueNative => UnknownReasonRef::OpaqueNative,
                    _ => UnknownReasonRef::InferenceFailed,
                },
            },
        }
    }

    pub fn build_bundle(mut self, runtime_roots: &[(&telos_modules::ModuleId, &str, TypeId)]) -> Result<SemanticMetadataBundle, MetadataExportError> {
        if self.query_fingerprints || self.supports_general_record_rows() || !self.query_type_nodes.is_empty() {
            return Err(MetadataExportError::QueryOnlyTypeProjection);
        }
        let mut out_declarations = Vec::new();
        let mut out_aliases = Vec::new();
        let mut out_callables = Vec::new();
        let mut out_fields = Vec::new();
        let mut out_roots = Vec::new();

        // Durable references to resolved projects must never fall back to
        // graph-node display IDs or a made-up fingerprint.
        let require_project = |project: &telos_modules::ProjectIdentity| -> Result<(), MetadataExportError> {
            let telos_modules::ProjectIdentity::Resolved(id) = project else {
                return Ok(());
            };
            let Some(context) = self.identity_context.as_ref() else {
                return Err(MetadataExportError::MissingProjectIdentityContext);
            };
            if context.projects.get_project(*id).is_none() {
                return Err(MetadataExportError::MissingResolvedProject(*id));
            }
            Ok(())
        };
        if let Some(declarations) = self.declarations {
            for declaration in declarations.iter().map(|(id, _)| id).filter(|id| self.owns_module(&id.module)) {
                require_project(&declaration.module.project)?;
            }
        }
        if let Some(aliases) = self.aliases {
            for declaration in aliases.iter().map(|(id, _)| id).filter(|id| self.owns_module(&id.module)) {
                require_project(&declaration.module.project)?;
            }
        }
        if let Some(callables) = self.callables {
            for callable in callables.iter().map(|(id, _)| id).filter(|id| self.owns_module(id.module())) {
                require_project(&callable.owner.module().project)?;
            }
        }
        if let Some(fields) = self.fields {
            for field in fields.iter().map(|(id, _)| id).filter(|id| self.owns_module(&id.owner.module)) {
                require_project(&field.owner.module.project)?;
            }
        }
        for (module, _, _) in runtime_roots {
            if !self.owns_module(module) {
                continue;
            }
            require_project(&module.project)?;
        }

        if let Some(decls) = self.declarations {
            let mut rows = decls.iter().filter(|(id, _)| self.owns_module(&id.module)).collect::<Vec<_>>();
            rows.sort_by_cached_key(|(id, _)| self.stable_declaration(id));
            for (decl_id, info) in rows {
                let form_id = self.export_type_form(info.form)?;
                let kind_id = self.export_kind(info.kind)?;
                let sig_id = if let Some(ref sig) = info.generic_signature {
                    Some(self.export_generic_signature(sig)?)
                } else {
                    None
                };
                let sup_template = if let Some(ref tmpl) = info.supertype_template {
                    Some(self.export_type_form(tmpl.supertype)?)
                } else {
                    None
                };
                let mut instance_callables = Vec::new();
                let mut class_callables = Vec::new();
                if let Some(callables) = self.callables {
                    for (callable, _) in callables.iter() {
                        if !matches!(&callable.owner, CallableOwnerId::Declaration(owner) if owner == decl_id) {
                            continue;
                        }
                        if !self.owns_module(callable.module()) {
                            continue;
                        }
                        match callable.side {
                            DispatchSide::Instance => instance_callables.push(self.stable_callable(callable)),
                            DispatchSide::Class => class_callables.push(self.stable_callable(callable)),
                        }
                    }
                }

                instance_callables.sort();
                class_callables.sort();
                out_declarations.push(DeclarationTypeRecord {
                    declaration: self.stable_declaration(decl_id),
                    form: form_id,
                    kind: kind_id,
                    generic_signature: sig_id,
                    superclass_template: sup_template,
                    instance_callables: instance_callables.into_boxed_slice(),
                    class_callables: class_callables.into_boxed_slice(),
                    instance_fields: Box::new([]),
                    class_fields: Box::new([]),
                    flags: DeclarationTypeFlags {
                        is_abstract: self
                            .class_instantiation
                            .and_then(|table| table.get(decl_id))
                            .is_some_and(|product| product.is_effectively_abstract()),
                        ..DeclarationTypeFlags::default()
                    },
                    algebraic: self.algebraic_declaration(decl_id),
                    source: None,
                });
            }
        }

        if let Some(aliases) = self.aliases {
            let mut rows = aliases.iter().filter(|(id, _)| self.owns_module(&id.module)).collect::<Vec<_>>();
            rows.sort_by_cached_key(|(id, _)| self.stable_declaration(id));
            for (decl_id, info) in rows {
                // An owned alias is semantic interface authority. Once it
                // is selected for publication, an invalid target must fail
                // closed rather than silently deleting the declaration from
                // the emitted interface.
                let target = self.export_type_form(info.form)?;
                let generic_signature = if let Some(ref sig) = info.generic_signature {
                    Some(self.export_generic_signature(sig)?)
                } else {
                    None
                };
                out_aliases.push(telos_type_meta::declaration::TypeAliasRecord {
                    declaration: self.stable_declaration(decl_id),
                    generic_signature,
                    target,
                    source: Some(SourceSpanRef {
                        start: info.source.range.start as u32,
                        end: info.source.range.end as u32,
                    }),
                });
            }
        }

        if let Some(call_table) = self.callables {
            let mut rows = call_table.iter().filter(|(id, _)| self.owns_module(id.module())).collect::<Vec<_>>();
            rows.sort_by_cached_key(|(id, _)| self.stable_callable(id));
            for (call_id, sig) in rows {
                let sig_id = if let Some(ref g) = sig.generics {
                    Some(self.export_generic_signature(g)?)
                } else {
                    None
                };
                let mut params = Vec::new();
                for p in sig.parameters.iter() {
                    let ty_slot = self.export_declared_type_fact(&p.declared_type);
                    let rest = match p.rest {
                        telos_ast::ast::RestMode::None => RestModeRef::None,
                        telos_ast::ast::RestMode::Positional => RestModeRef::Positional,
                        telos_ast::ast::RestMode::Labeled => RestModeRef::Labeled,
                        telos_ast::ast::RestMode::Complete => RestModeRef::Complete,
                    };
                    let assigned = matches!(
                        call_id.selector.kind,
                        telos_common::selector::SelectorKind::Setter | telos_common::selector::SelectorKind::SubscriptSet
                    ) && usize::try_from(p.index()).ok().is_some_and(|index| index + 1 == sig.parameters.len());
                    let role = match &p.contract {
                        crate::signature::ParameterContract::Fixed(_) if assigned => CallableParameterRoleRef::Assigned,
                        crate::signature::ParameterContract::Fixed(_) if p.external_label.is_some() => CallableParameterRoleRef::Labeled,
                        crate::signature::ParameterContract::Fixed(_) => CallableParameterRoleRef::Positional,
                        crate::signature::ParameterContract::Rest { mode, contract } => {
                            let mode = match mode {
                                telos_ast::ast::RestMode::None => RestModeRef::None,
                                telos_ast::ast::RestMode::Positional => RestModeRef::Positional,
                                telos_ast::ast::RestMode::Labeled => RestModeRef::Labeled,
                                telos_ast::ast::RestMode::Complete => RestModeRef::Complete,
                            };
                            let contract = match contract {
                                crate::signature::RestValueContract::Unconstrained => RestContractRef::Unconstrained,
                                crate::signature::RestValueContract::Element(fact) => RestContractRef::Element(self.export_declared_type_fact(fact)),
                                crate::signature::RestValueContract::Lane(ty) => RestContractRef::Lane(self.export_type_form(*ty)?),
                                crate::signature::RestValueContract::Invalid(_) => RestContractRef::Invalid,
                            };
                            CallableParameterRoleRef::Rest { mode, contract }
                        }
                    };
                    params.push(CallableParameterRecord {
                        index: p.index(),
                        local_name: p.local_name.clone(),
                        external_label: p.external_label.clone(),
                        rest,
                        role: Some(role),
                        ty: ty_slot,
                        source: None,
                    });
                }
                // Declaration authority wins whenever the declaration
                // publishes a non-unknown return contract. Body inference may
                // fill an absent declaration, but it may never relabel an
                // explicit/dynamic declaration as compiler-inferred metadata.
                let return_slot = if !sig.declared_return.is_unknown() {
                    self.export_declared_type_fact(&sig.declared_return)
                } else if let Some(inferred) = sig.inferred_return.as_ref().filter(|knowledge| knowledge.is_known()) {
                    match inferred.ty().and_then(|ty| self.export_type_term(&TypeTerm::Canonical(ty)).ok()) {
                        Some(form) => PublishedTypeSlot::Known {
                            form,
                            authority: PublishedTypeAuthority::CompilerInferred,
                        },
                        None => self.export_declared_type_fact(&sig.declared_return),
                    }
                } else {
                    self.export_declared_type_fact(&sig.declared_return)
                };
                out_callables.push(CallableSemanticRecord {
                    callable: self.stable_callable(call_id),
                    generic_signature: sig_id,
                    parameters: params.into_boxed_slice(),
                    return_type: return_slot,
                    declared_return_type: Some(self.export_declared_type_fact(&sig.declared_return)),
                    static_call_contract: Some(match sig.static_call_contract {
                        crate::signature::StaticCallContract::RuntimeOrdinary => telos_type_meta::declaration::StaticCallContractRef::RuntimeOrdinary,
                        crate::signature::StaticCallContract::DeclaredConst => telos_type_meta::declaration::StaticCallContractRef::DeclaredConst,
                    }),
                    is_final: Some(sig.is_final),
                    is_intrinsic: Some(sig.is_intrinsic),
                    source: None,
                });
            }
        }

        if let Some(field_table) = self.fields {
            let mut rows = field_table.iter().filter(|(id, _)| self.owns_module(&id.owner.module)).collect::<Vec<_>>();
            rows.sort_by_cached_key(|(id, _)| self.stable_field(id));
            for (field_id, sig) in rows {
                let ty_slot = self.export_declared_type_fact(&sig.declared_type);
                out_fields.push(FieldSemanticRecord {
                    field: self.stable_field(field_id),
                    mutability: match sig.mutable {
                        false => FieldMutabilityRef::Immutable,
                        true => FieldMutabilityRef::Mutable,
                    },
                    ty: ty_slot,
                    source: None,
                });
            }
        }

        for &(mod_id, key, ty) in runtime_roots {
            if !self.owns_module(mod_id) {
                continue;
            }
            let form_id = self.export_type_form(ty)?;
            out_roots.push(RuntimeTypeFormRoot {
                module: self.stable_module(mod_id),
                local_key: RuntimeTypeFormKey(key.into()),
                form: form_id,
            });
        }

        let static_domain_catalog = self.export_static_domain_catalog()?;

        self.parameters.sort_by(|left, right| left.id.cmp(&right.id));
        let mut algebraic_declarations = out_declarations.iter().filter(|record| record.algebraic.is_some()).collect::<Vec<_>>();
        algebraic_declarations.sort_by(|left, right| left.declaration.cmp(&right.declaration));

        let revision_fingerprint = if let Some((_, source_fingerprint)) = &self.package_projection {
            *source_fingerprint
        } else if let Some(context) = self.identity_context.as_ref() {
            let mut builder = FingerprintBuilder::new();
            let mut projects = context
                .projects
                .projects()
                .iter()
                .map(|project| to_stable_project_with_context(&telos_modules::ProjectIdentity::Resolved(project.id), context))
                .collect::<Vec<_>>();
            projects.sort();
            for project in projects {
                write_stable_project_fingerprint(&mut builder, &project);
            }
            builder.finish()
        } else {
            let mut builder = FingerprintBuilder::new();
            builder.write_u64(out_declarations.len() as u64);
            builder.write_u64(out_aliases.len() as u64);
            builder.write_u64(out_callables.len() as u64);
            builder.write_u64(out_fields.len() as u64);
            builder.finish()
        };
        let mut interface_builder = FingerprintBuilder::new();
        interface_builder.write_fingerprint(revision_fingerprint);
        interface_builder.write_u32(self.parameters.len() as u32);
        for parameter in &self.parameters {
            self.write_stable_parameter_fingerprint(&mut interface_builder, &parameter.id);
            interface_builder.write_str(&parameter.name);
            interface_builder.write_fingerprint(self.kinds[parameter.kind.0 as usize].structural_fingerprint);
            interface_builder.write_u8(match parameter.variance {
                VarianceRef::Covariant => 1,
                VarianceRef::Contravariant => 2,
                VarianceRef::Invariant => 3,
            });
            interface_builder.write_u8(match parameter.mode {
                GenericParameterModeRef::Single => 1,
                GenericParameterModeRef::PositionalPack => 2,
                GenericParameterModeRef::LabeledPack => 3,
                GenericParameterModeRef::CompletePack => 4,
            });
        }
        interface_builder.write_u32(algebraic_declarations.len() as u32);
        for declaration in algebraic_declarations {
            write_stable_declaration_fingerprint(&mut interface_builder, &declaration.declaration);
            let Some(algebraic) = declaration.algebraic else { continue };
            interface_builder.write_u8(match algebraic.phase {
                AlgebraicPhaseRef::Runtime => 1,
                AlgebraicPhaseRef::TypeOnly => 2,
            });
            interface_builder.write_u8(match algebraic.shape {
                AlgebraicShapeRef::Product => 1,
                AlgebraicShapeRef::Sum => 2,
            });
        }
        interface_builder.write_u32(static_domain_catalog.len() as u32);
        for domain in static_domain_catalog.iter() {
            match &domain.declaration {
                StableStaticDomainDeclarationRef::Nominal(declaration) => {
                    interface_builder.write_u8(1);
                    write_stable_declaration_fingerprint(&mut interface_builder, declaration);
                }
                StableStaticDomainDeclarationRef::Associated(declaration) => {
                    interface_builder.write_u8(2);
                    write_stable_declaration_fingerprint(&mut interface_builder, &declaration.owner);
                    interface_builder.write_str(&declaration.name);
                }
            }
            interface_builder.write_u32(domain.owner_parameters.len() as u32);
            for parameter in domain.owner_parameters.iter() {
                interface_builder.write_fingerprint(self.kinds[parameter.kind.0 as usize].structural_fingerprint);
                interface_builder.write_u8(match parameter.mode {
                    GenericParameterModeRef::Single => 1,
                    GenericParameterModeRef::PositionalPack => 2,
                    GenericParameterModeRef::LabeledPack => 3,
                    GenericParameterModeRef::CompletePack => 4,
                });
            }
            interface_builder.write_u32(domain.cases.len() as u32);
            for case in domain.cases.iter() {
                interface_builder.write_str(&case.name);
                interface_builder.write_u32(case.parameter_kinds.len() as u32);
                for kind in case.parameter_kinds.iter() {
                    interface_builder.write_fingerprint(self.kinds[kind.0 as usize].structural_fingerprint);
                }
            }
        }
        let interface_fingerprint = interface_builder.finish();

        if let Some((constants, value_store)) = self.static_constant_table {
            let context = self.identity_context.expect("metadata export requires identity context");
            let mut value_exporter =
                crate::metadata::static_value::StaticValueTableExporter::sharing(value_store, context, std::rc::Rc::clone(&self.static_values));
            let mut constant_records = Vec::new();
            let package_scope = self.package_projection.as_ref().map(|(scope, _)| scope.clone());
            let mut products = constants
                .iter()
                .map(|(_, product)| product)
                .filter(|product| product.is_successful() && !package_scope.as_ref().is_some_and(|scope| !scope.owns_module(&product.id.0.module)))
                .collect::<Vec<_>>();
            products.sort_by_cached_key(|product| to_stable_static_constant_with_context(&product.id, &context));
            for product in products {
                let val_ref = product.value.expect("successful constant has a static value");
                let val_node_id = {
                    let mut export_type = |ty: TypeId| {
                        let id = self.export_type_form(ty)?;
                        let fp = self.type_node_fingerprint(id.to_owned());
                        Ok((id, fp))
                    };
                    value_exporter.export_value(val_ref, &mut export_type)?
                };
                let val_fp = value_exporter.fingerprint(val_node_id);
                let stable_id = to_stable_static_constant_with_context(&product.id, &context);
                let domain = if let Some(checked) = &product.checked
                    && let Some(ty) = checked.result_type
                {
                    let type_node = self.export_type_form(ty)?;
                    telos_type_meta::static_value::StaticValueDomainRef::ValueType(type_node)
                } else {
                    telos_type_meta::static_value::StaticValueDomainRef::ValueType(TypeNodeId(0))
                };
                let dep_fp = product.checked.as_ref().map_or_else(
                    || product.imported.as_ref().map_or(Fingerprint128::ZERO, |i| i.dependency_fingerprint),
                    |c| Fingerprint128(c.input_fingerprint.0.0),
                );
                constant_records.push(telos_type_meta::static_value::StaticConstantRecord {
                    id: stable_id,
                    domain,
                    value: val_node_id,
                    value_fingerprint: val_fp,
                    dependency_fingerprint: dep_fp,
                });
            }
            constant_records.sort_by(|a, b| a.id.cmp(&b.id));
            self.static_constants = constant_records;
        } else if self.package_projection.is_some() && !self.static_constants.is_empty() {
            return Err(MetadataExportError::PackageProjectionRequiresNativeStaticConstants);
        }

        let mut out_definitions = Vec::new();
        if let Some(definitions) = self.static_definitions {
            for (decl_id, product) in definitions.iter() {
                if !self.owns_module(&decl_id.module) && !self.referenced_static_definitions.contains(decl_id) {
                    continue;
                }
                let stable_id = self.stable_declaration(decl_id);
                let sig = &product.definition.signature;
                let mut params = Vec::with_capacity(sig.parameters.len());
                for param in sig.parameters.iter() {
                    let domain = match param.domain {
                        crate::static_domain::StaticValueDomain::Kind(k) => {
                            let k_id = self.export_kind(k)?;
                            telos_type_meta::static_value::StaticValueDomainRef::Kind(k_id)
                        }
                        crate::static_domain::StaticValueDomain::ValueType(t) => {
                            let t_id = self.export_type_form(t)?;
                            telos_type_meta::static_value::StaticValueDomainRef::ValueType(t_id)
                        }
                    };
                    let mode = match param.mode {
                        crate::types::parameter::GenericParameterMode::Single => telos_type_meta::generic::GenericParameterModeRef::Single,
                        crate::types::parameter::GenericParameterMode::PositionalPack => telos_type_meta::generic::GenericParameterModeRef::PositionalPack,
                        crate::types::parameter::GenericParameterMode::LabeledPack => telos_type_meta::generic::GenericParameterModeRef::LabeledPack,
                        crate::types::parameter::GenericParameterMode::CompletePack => telos_type_meta::generic::GenericParameterModeRef::CompletePack,
                    };
                    params.push(telos_type_meta::static_definition::StaticParameterRecord {
                        index: param.index,
                        name: param.name.clone().into_boxed_str(),
                        domain,
                        mode,
                    });
                }
                let result_domain = match sig.result_domain {
                    crate::static_domain::StaticValueDomain::Kind(k) => {
                        let k_id = self.export_kind(k)?;
                        telos_type_meta::static_value::StaticValueDomainRef::Kind(k_id)
                    }
                    crate::static_domain::StaticValueDomain::ValueType(t) => {
                        let t_id = self.export_type_form(t)?;
                        telos_type_meta::static_value::StaticValueDomainRef::ValueType(t_id)
                    }
                };
                let mut fp_b = FingerprintBuilder::new();
                write_stable_declaration_fingerprint(&mut fp_b, &stable_id);
                fp_b.write_u32(params.len() as u32);
                for p in params.iter() {
                    fp_b.write_u32(p.index);
                    fp_b.write_str(&p.name);
                    match &p.domain {
                        telos_type_meta::static_value::StaticValueDomainRef::Kind(k) => {
                            fp_b.write_u8(1);
                            fp_b.write_fingerprint(self.kinds[k.0 as usize].structural_fingerprint);
                        }
                        telos_type_meta::static_value::StaticValueDomainRef::ValueType(t) => {
                            fp_b.write_u8(2);
                            fp_b.write_fingerprint(self.type_node_fingerprint(t.to_owned()));
                        }
                    }
                }
                match &result_domain {
                    telos_type_meta::static_value::StaticValueDomainRef::Kind(k) => {
                        fp_b.write_u8(1);
                        fp_b.write_fingerprint(self.kinds[k.0 as usize].structural_fingerprint);
                    }
                    telos_type_meta::static_value::StaticValueDomainRef::ValueType(t) => {
                        fp_b.write_u8(2);
                        fp_b.write_fingerprint(self.type_node_fingerprint(t.to_owned()));
                    }
                }
                let semantic_fingerprint = fp_b.finish();
                out_definitions.push(telos_type_meta::static_definition::StaticDefinitionRecord {
                    id: stable_id,
                    parameters: params.into_boxed_slice(),
                    result_domain,
                    semantic_fingerprint,
                });
            }
            out_definitions.sort_by(|a, b| a.id.cmp(&b.id));
        }

        let header = SemanticMetadataHeader {
            schema_version: TYPE_METADATA_SCHEMA_VERSION,
            semantic_model_version: SEMANTIC_MODEL_VERSION,
            producer: ProducerIdentity("telos-semantic".into()),
            producer_version: "0.1.0".into(),
            native_surface_schema_version: NATIVE_SURFACE_SCHEMA_VERSION,
            profile: self.profile,
            features: MetadataFeatures {
                type_lambdas: true,
                record_rows: true,
                static_domains: !static_domain_catalog.is_empty() || self.kinds.iter().any(|entry| matches!(entry.node, KindNode::StaticDomain(_))),
                runtime_type_constants: !out_roots.is_empty(),
                source_occurrences: false,
                static_values: !self.static_values.is_empty(),
                static_constants: !self.static_constants.is_empty(),
                static_definitions: !out_definitions.is_empty(),
                advanced_sections: Box::new([]),
            },
            identity_scheme: ArtifactIdentityScheme::V1Standard,
            source_fingerprint: revision_fingerprint,
            interface_fingerprint,
        };

        Ok(SemanticMetadataBundle {
            header,
            kinds: self.kinds.into_boxed_slice(),
            types: self.types.into_boxed_slice(),
            scoped_types: self.scoped_types.into_boxed_slice(),
            parameters: self.parameters.into_boxed_slice(),
            generic_signatures: self.generic_signatures.into_boxed_slice(),
            declarations: out_declarations.into_boxed_slice(),
            static_domains: static_domain_catalog,
            aliases: out_aliases.into_boxed_slice(),
            callables: out_callables.into_boxed_slice(),
            fields: out_fields.into_boxed_slice(),
            module_roots: Box::new([]),
            runtime_roots: out_roots.into_boxed_slice(),
            occurrences: Box::new([]),
            static_values: self.static_values.take_entries().into_boxed_slice(),
            static_constants: self.static_constants.into_boxed_slice(),
            static_definitions: out_definitions.into_boxed_slice(),
            extensions: Box::new([]),
        })
    }

    /// Reports whether `ty` can be exported by `export_type_form` into a
    /// portable `MetadataBundle` without hitting a query-only or internal form.
    pub fn is_type_form_exportable(store: &TypeStore, ty: TypeId) -> bool {
        struct ExportabilityCheck<'a> {
            store: &'a TypeStore,
            seen_types: HashSet<TypeId>,
            seen_kinds: HashSet<KindId>,
            seen_lambdas: HashSet<crate::types::id::TypeLambdaId>,
            seen_scoped: HashSet<ScopedTypeId>,
            seen_values: HashSet<crate::static_value::StaticValueId>,
        }

        impl<'a> ExportabilityCheck<'a> {
            fn check_type(&mut self, ty: TypeId) -> bool {
                if ty.index() >= self.store.type_count() {
                    return false;
                }
                if !self.seen_types.insert(ty) {
                    return true;
                }
                if !self.check_kind(self.store.kind_of(ty)) {
                    return false;
                }
                match self.store.get(ty) {
                    TypeData::Never
                    | TypeData::Unit
                    | TypeData::Any
                    | TypeData::BoundType(_)
                    | TypeData::Nominal { .. }
                    | TypeData::SelfType(_)
                    | TypeData::ConstInt(_)
                    | TypeData::SurfaceSelf(_) => true,
                    TypeData::Surface(row_id) | TypeData::RecursiveSurface(row_id) => self.check_surface_row(*row_id),
                    TypeData::ClassObject { .. }
                    | TypeData::Family(_)
                    | TypeData::StaticDomainForm { .. }
                    | TypeData::SurfaceRow(_) => false,
                    TypeData::Existential { trait_ref, associated } => {
                        let arguments = trait_ref.arguments.clone();
                        let associated = associated.clone();
                        arguments.iter().all(|&arg| self.check_type(arg)) && associated.iter().all(|(_, ty)| self.check_type(*ty))
                    }
                    TypeData::TypeForm(kind) => self.check_kind(*kind),
                    TypeData::Parameter(param) => self.check_kind(self.store.type_parameter(*param).kind),
                    TypeData::Applied { origin, arguments } => {
                        let origin = *origin;
                        let arguments = arguments.clone();
                        self.check_type(origin) && arguments.iter().all(|arg| self.check_static_arg(arg))
                    }
                    TypeData::StaticApplication { arguments, result_kind, .. } => {
                        let result_kind = *result_kind;
                        let arguments = arguments.clone();
                        self.check_kind(result_kind)
                            && arguments.iter().all(|arg| match arg {
                                StaticArgument::Term(ty) => self.check_type(*ty),
                                StaticArgument::RecordRow(_) | StaticArgument::DynamicType | StaticArgument::Value(_) => false,
                            })
                    }
                    TypeData::ExactCase { enum_type, .. } => self.check_type(*enum_type),
                    TypeData::Union(members)
                    | TypeData::Intersection(members)
                    | TypeData::TypePack(members)
                    | TypeData::TypePackConcat(members)
                    | TypeData::LabeledTypePackConcat(members) => {
                        let members = members.clone();
                        members.iter().all(|member| self.check_type(*member))
                    }
                    TypeData::OpenTypePack { fixed, remainder } => {
                        let fixed = fixed.clone();
                        fixed.iter().all(|member| self.check_type(*member)) && self.check_tuple_remainder(*remainder)
                    }
                    TypeData::LabeledTypePack(elements) => {
                        let elements = elements.clone();
                        elements.iter().all(|element| self.check_type(element.element))
                    }
                    TypeData::OpenLabeledTypePack { fixed, remainder } => {
                        let fixed = fixed.clone();
                        fixed.iter().all(|element| self.check_type(element.element)) && self.check_tuple_remainder(*remainder)
                    }
                    TypeData::CompleteTypePack { positionals, labeled }
                    | TypeData::TupleFromPacks { positionals, labeled }
                    | TypeData::PackFromPacks { positionals, labeled } => self.check_type(*positionals) && self.check_type(*labeled),
                    TypeData::CallableFromPacks {
                        positionals,
                        labeled,
                        return_type,
                    } => self.check_type(*positionals) && self.check_type(*labeled) && self.check_type(*return_type),
                    TypeData::Tuple(tuple) => {
                        let tuple = tuple.clone();
                        tuple.elements.iter().all(|el| self.check_type(el.ty))
                            && self.check_tuple_remainder(tuple.positional_remainder)
                            && self.check_tuple_remainder(tuple.labeled_remainder)
                    }
                    TypeData::Pack(pack) => {
                        let pack = pack.clone();
                        pack.elements.iter().all(|el| self.check_type(el.ty))
                            && self.check_tuple_remainder(pack.positional_remainder)
                            && self.check_tuple_remainder(pack.labeled_remainder)
                    }
                    TypeData::Callable(callable) => {
                        let callable = callable.clone();
                        callable.parameters.iter().all(|param| self.check_type(param.ty)) && self.check_type(callable.return_type)
                    }
                    TypeData::Record(row_id) => self.check_record_row(*row_id),
                    TypeData::Lambda(lambda_id) => self.check_lambda(*lambda_id),
                    TypeData::AssociatedProjection(proj) => {
                        let subject = proj.subject;
                        let args = proj.trait_ref.arguments.clone();
                        self.check_type(subject) && args.iter().all(|arg| self.check_type(*arg))
                    }
                    TypeData::TypeMemberProjection(proj) => {
                        let proj = proj.clone();
                        let subject_ok = match proj.subject {
                            crate::types::type_member::ProjectionSubject::Type(subject) => self.check_type(subject),
                            crate::types::type_member::ProjectionSubject::RecordRow(_) => false,
                        };
                        subject_ok
                            && proj.arguments.iter().all(|arg| match arg {
                                crate::types::type_member::TypeMemberArgument::Type(arg_ty) => self.check_type(*arg_ty),
                                crate::types::type_member::TypeMemberArgument::Const(_) => true,
                                crate::types::type_member::TypeMemberArgument::RecordRow(_) => false,
                            })
                    }
                    TypeData::StaticData(term) => {
                        let args = term.arguments.clone();
                        args.iter().all(|arg| self.check_static_arg(arg))
                    }
                    TypeData::Exact(value_id) => self.check_static_value(*value_id),
                }
            }

            fn check_tuple_remainder(&mut self, rem: AnonymousTupleRemainder) -> bool {
                match rem {
                    AnonymousTupleRemainder::None | AnonymousTupleRemainder::Unconstrained => true,
                    AnonymousTupleRemainder::Typed(ty) => self.check_type(ty),
                }
            }

            fn check_record_row(&mut self, row_id: RecordRowId) -> bool {
                let row = self.store.record_row(row_id).clone();
                let tail_ok = match row.tail {
                    crate::types::row::RecordRowTail::Closed => true,
                    crate::types::row::RecordRowTail::Parameter(param) => self.check_kind(self.store.type_parameter(param).kind),
                    crate::types::row::RecordRowTail::Anonymous(rem) => match rem {
                        crate::types::row::AnonymousRecordRemainder::Unconstrained { key_type } => self.check_type(key_type),
                        crate::types::row::AnonymousRecordRemainder::Typed { key_type, value_type } => self.check_type(key_type) && self.check_type(value_type),
                    },
                    crate::types::row::RecordRowTail::Projection(_) => false,
                };
                tail_ok && row.fields.iter().all(|field| self.check_type(field.ty))
            }

            fn check_surface_row(&mut self, row_id: crate::types::id::SurfaceRowId) -> bool {
                let row = self.store.surface_row(row_id).clone();
                let tail_ok = match row.tail {
                    crate::types::row::SurfaceRowTail::Closed | crate::types::row::SurfaceRowTail::Open => true,
                    crate::types::row::SurfaceRowTail::Parameter(param) => self.check_kind(self.store.type_parameter(param).kind),
                    crate::types::row::SurfaceRowTail::Projection(proj) => self.check_type(proj),
                };
                tail_ok
                    && row.entries.iter().all(|entry| entry.arms.iter().all(|arm| self.check_type(arm.signature)))
                    && row.rest_entries.iter().all(|rest| rest.arms.iter().all(|arm| self.check_type(arm.signature)))
            }

            fn check_static_arg(&mut self, arg: &StaticArgument) -> bool {
                match arg {
                    StaticArgument::Term(ty) => self.check_type(*ty),
                    StaticArgument::RecordRow(row_id) => self.check_record_row(*row_id),
                    StaticArgument::DynamicType => true,
                    StaticArgument::Value(val) => self.check_static_value(*val),
                }
            }

            fn check_static_value(&mut self, value_id: crate::static_value::StaticValueId) -> bool {
                if !self.seen_values.insert(value_id) {
                    return true;
                }
                let Ok(edges) = self.store.values().value_edges(value_id) else {
                    return false;
                };
                edges.into_iter().all(|edge| match edge {
                    crate::static_value::store::StaticValueEdgeRef::Value(child) => self.check_static_value(child),
                    crate::static_value::store::StaticValueEdgeRef::Type(ty) => self.check_type(ty),
                })
            }

            fn check_kind(&mut self, kind: KindId) -> bool {
                if !self.seen_kinds.insert(kind) {
                    return true;
                }
                match self.store.get_kind(kind).clone() {
                    KindData::Type | KindData::Bound { .. } | KindData::StaticDomain(_) => true,
                    KindData::Parameter(_) | KindData::SelectorRow => false,
                    KindData::Row { field } => self.check_type(field),
                    KindData::Arrow { parameters, result } => parameters.iter().all(|p| self.check_type(p.element)) && self.check_type(result),
                    KindData::PackRepr { element, .. } => self.check_type(element),
                }
            }

            fn check_lambda(&mut self, lambda_id: crate::types::id::TypeLambdaId) -> bool {
                if !self.seen_lambdas.insert(lambda_id) {
                    return true;
                }
                let (p_kinds, r_kind, body) = {
                    let lam = self.store.arena().get_lambda(lambda_id);
                    (lam.parameter_kinds.clone(), lam.result_kind, lam.body)
                };
                p_kinds.iter().all(|&pk| self.check_kind(pk)) && self.check_kind(r_kind) && self.check_scoped(body)
            }

            fn check_scoped(&mut self, scoped_id: ScopedTypeId) -> bool {
                if !self.seen_scoped.insert(scoped_id) {
                    return true;
                }
                match self.store.arena().get_scoped(scoped_id).clone() {
                    ScopedTypeData::Bound { .. } => true,
                    ScopedTypeData::Free(ty) => self.check_type(ty),
                    ScopedTypeData::Applied { origin, arguments } => self.check_scoped(origin) && arguments.iter().all(|&arg| self.check_scoped(arg)),
                    ScopedTypeData::StaticApplication { arguments, .. } => arguments.iter().all(|arg| match arg {
                        crate::types::type_lambda::ScopedStaticArgument::Term(ty) => self.check_scoped(*ty),
                        crate::types::type_lambda::ScopedStaticArgument::RecordRow(_)
                        | crate::types::type_lambda::ScopedStaticArgument::DynamicType
                        | crate::types::type_lambda::ScopedStaticArgument::Value(_) => false,
                    }),
                    ScopedTypeData::Union(members)
                    | ScopedTypeData::TypePack(members)
                    | ScopedTypeData::TypePackConcat(members)
                    | ScopedTypeData::LabeledTypePackConcat(members) => members.iter().all(|&m| self.check_scoped(m)),
                    ScopedTypeData::Tuple(elements) => elements.iter().all(|e| self.check_scoped(e.ty)),
                    ScopedTypeData::Record(fields) => fields.iter().all(|f| self.check_scoped(f.ty)),
                    ScopedTypeData::OpenRecord(record) => {
                        let tail_ok = match record.tail {
                            crate::types::type_lambda::ScopedRecordTail::Bound { .. } => true,
                            crate::types::type_lambda::ScopedRecordTail::FreeParameter(p) => self.check_kind(self.store.type_parameter(p).kind),
                            crate::types::type_lambda::ScopedRecordTail::Anonymous(rem) => self.check_scoped_anonymous_remainder(rem),
                        };
                        tail_ok && record.fields.iter().all(|f| self.check_scoped(f.ty))
                    }
                    ScopedTypeData::RecordRow(row) => {
                        let tail_ok = match row.tail {
                            crate::types::type_lambda::ScopedRecordRowTail::Closed | crate::types::type_lambda::ScopedRecordRowTail::Bound { .. } => true,
                            crate::types::type_lambda::ScopedRecordRowTail::FreeParameter(p) => self.check_kind(self.store.type_parameter(p).kind),
                            crate::types::type_lambda::ScopedRecordRowTail::Projection(p) => self.check_type(p),
                            crate::types::type_lambda::ScopedRecordRowTail::Anonymous(rem) => self.check_scoped_anonymous_remainder(rem),
                        };
                        tail_ok && row.fields.iter().all(|f| self.check_scoped(f.ty))
                    }
                    ScopedTypeData::Callable(call) => call.parameters.iter().all(|p| self.check_scoped(p.ty)) && self.check_scoped(call.return_type),
                    ScopedTypeData::Pack(pack) | ScopedTypeData::OpenTuple(pack) => {
                        let rem_ok = |check: &mut Self, rem: crate::types::type_lambda::ScopedPackRemainder| match rem {
                            crate::types::type_lambda::ScopedPackRemainder::None | crate::types::type_lambda::ScopedPackRemainder::Unconstrained => true,
                            crate::types::type_lambda::ScopedPackRemainder::Typed(s) => check.check_scoped(s),
                        };
                        pack.elements.iter().all(|e| self.check_scoped(e.ty)) && rem_ok(self, pack.positional_remainder) && rem_ok(self, pack.labeled_remainder)
                    }
                    ScopedTypeData::OpenTypePack { fixed, remainder } => {
                        fixed.iter().all(|&element| self.check_scoped(element))
                            && match remainder {
                                crate::types::type_lambda::ScopedPackRemainder::None | crate::types::type_lambda::ScopedPackRemainder::Unconstrained => true,
                                crate::types::type_lambda::ScopedPackRemainder::Typed(ty) => self.check_scoped(ty),
                            }
                    }
                    ScopedTypeData::LabeledTypePack(els) => els.iter().all(|e| self.check_scoped(e.element)),
                    ScopedTypeData::OpenLabeledTypePack { fixed, remainder } => {
                        fixed.iter().all(|e| self.check_scoped(e.element))
                            && match remainder {
                                crate::types::type_lambda::ScopedPackRemainder::None | crate::types::type_lambda::ScopedPackRemainder::Unconstrained => true,
                                crate::types::type_lambda::ScopedPackRemainder::Typed(ty) => self.check_scoped(ty),
                            }
                    }
                    ScopedTypeData::CompleteTypePack { positionals, labeled }
                    | ScopedTypeData::TupleFromPacks { positionals, labeled }
                    | ScopedTypeData::PackFromPacks { positionals, labeled } => self.check_scoped(positionals) && self.check_scoped(labeled),
                    ScopedTypeData::CallableFromPacks {
                        positionals,
                        labeled,
                        return_type,
                    } => self.check_scoped(positionals) && self.check_scoped(labeled) && self.check_scoped(return_type),
                    ScopedTypeData::PackProjection { subject, .. } => self.check_scoped(subject),
                    ScopedTypeData::ExactCase { enum_type, .. } => self.check_scoped(enum_type),
                    ScopedTypeData::Lambda(lam) => self.check_lambda(lam),
                    ScopedTypeData::TypeMemberProjection(_)
                    | ScopedTypeData::Surface(_)
                    | ScopedTypeData::SurfaceRow(_)
                    | ScopedTypeData::RecursiveSurface(_)
                    | ScopedTypeData::SurfaceSelf(_) => false,
                }
            }

            fn check_scoped_anonymous_remainder(&mut self, rem: crate::types::type_lambda::ScopedAnonymousRecordRemainder) -> bool {
                match rem {
                    crate::types::row::AnonymousRecordRemainder::Unconstrained { key_type } => self.check_scoped(key_type),
                    crate::types::row::AnonymousRecordRemainder::Typed { key_type, value_type } => self.check_scoped(key_type) && self.check_scoped(value_type),
                }
            }
        }

        ExportabilityCheck {
            store,
            seen_types: HashSet::new(),
            seen_kinds: HashSet::new(),
            seen_lambdas: HashSet::new(),
            seen_scoped: HashSet::new(),
            seen_values: HashSet::new(),
        }
        .check_type(ty)
    }
}

#[cfg(test)]
mod callable_owner_fingerprint_tests {
    use super::*;
    use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDispatchSide, StableImplRef, StableVariantRef};

    #[test]
    fn metadata_arrow_classifiers_preserve_each_collected_pack_lane() {
        let mut store = TypeStore::new();
        let mut lanes = std::collections::HashSet::new();
        for domain in [KindId::TYPE_PACK, KindId::LABELED_TYPE_PACK, KindId::COMPLETE_TYPE_PACK] {
            let arrow = store.arrow_kind_from_kinds(&[domain], domain);
            let classifier = store.classifier_of_kind(domain);
            let mut exporter = MetadataExporter::new(&store, None, None, None, MetadataProfile::RuntimePublic);
            let id = exporter.export_kind(arrow).unwrap();
            let expected = exporter.export_type_form(classifier).unwrap();
            let KindNode::Arrow { parameters, result } = &exporter.kinds[id.0 as usize].node else {
                panic!("expected arrow")
            };
            assert_eq!(parameters[0].element, expected);
            assert_eq!(*result, expected);
            assert!(lanes.insert(exporter.type_node_fingerprint(expected)));
        }
    }

    #[test]
    fn canonical_runtime_metadata_parameter_sources_follow_profile() {
        let mut store = TypeStore::new();
        let parameter = store.intern_type_parameter(
            crate::types::parameter::TypeParameterData::new(
                TypeParameterOwner::Declaration(crate::identity::DeclarationId::new(
                    crate::identity::ModuleId::universe_root(),
                    "ProfileOwner".into(),
                )),
                0,
                "T",
                KindId::TYPE,
            )
            .with_source(crate::diagnostic::SemanticSourceSpan::new(
                crate::identity::ModuleId::universe_root(),
                telos_common::range::SourceRange::new(7, 8),
            )),
        );
        for profile in [
            MetadataProfile::RuntimeMinimal,
            MetadataProfile::RuntimePublic,
            MetadataProfile::ToolingDebug,
            MetadataProfile::Proof,
        ] {
            let mut exporter = MetadataExporter::new(&store, None, None, None, profile);
            exporter.export_type_parameter(parameter).unwrap();
            assert_eq!(
                exporter.parameters[0].source.is_some(),
                matches!(profile, MetadataProfile::ToolingDebug | MetadataProfile::Proof)
            );
        }
    }

    #[test]
    fn canonical_runtime_metadata_constraints_ignore_native_order() {
        let fixture = |reverse: bool| {
            let mut store = TypeStore::new();
            let owner = crate::identity::DeclarationId::new(crate::identity::ModuleId::universe_root(), "ConstraintOwner".into());
            let other = crate::identity::DeclarationId::new(crate::identity::ModuleId::universe_root(), "ConstraintOther".into());
            let (a, b) = if reverse {
                let b = store.nominal_type(other.clone());
                (store.nominal_type(owner.clone()), b)
            } else {
                let a = store.nominal_type(owner.clone());
                (a, store.nominal_type(other.clone()))
            };
            let mut constraints = vec![
                GenericConstraint::Equivalent {
                    left: TypeTerm::Canonical(if reverse { b } else { a }),
                    right: TypeTerm::Canonical(if reverse { a } else { b }),
                },
                GenericConstraint::Subtype {
                    lower: TypeTerm::Canonical(a),
                    upper: TypeTerm::Canonical(b),
                },
            ];
            if reverse {
                constraints.reverse();
            }
            let signature = GenericSignature::with_constraints(TypeParameterOwner::Declaration(owner), Box::new([]), constraints.into_boxed_slice());
            let mut exporter = MetadataExporter::new(&store, None, None, None, MetadataProfile::RuntimePublic);
            exporter.export_type_form(a).unwrap();
            exporter.export_type_form(b).unwrap();
            let id = exporter.export_generic_signature(&signature).unwrap();
            exporter.generic_signatures[id.0 as usize].clone()
        };
        assert_eq!(fixture(false), fixture(true));
    }

    #[test]
    fn callable_parameter_owner_fingerprints_do_not_collapse_owner_kinds() {
        let module = StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "universe".into(),
                version: "0.1.0".into(),
            },
            path: Box::new([]),
        };
        let declaration = StableDeclarationRef {
            module: module.clone(),
            path: Box::new(["X".into()]),
        };
        let owners = [
            StableCallableOwnerRef::Declaration(declaration.clone()),
            StableCallableOwnerRef::Variant(StableVariantRef {
                owner: declaration.clone(),
                selector: "A()".into(),
            }),
            StableCallableOwnerRef::Variant(StableVariantRef {
                owner: declaration,
                selector: "B()".into(),
            }),
            StableCallableOwnerRef::Conformance(StableImplRef {
                module: module.clone(),
                local_id: 1,
            }),
            StableCallableOwnerRef::Conformance(StableImplRef { module, local_id: 2 }),
        ];
        let store = TypeStore::new();
        let exporter = MetadataExporter::new(&store, None, None, None, MetadataProfile::RuntimePublic);
        let fingerprints: Vec<_> = owners
            .into_iter()
            .map(|owner| {
                let parameter = StableTypeParameterRef {
                    owner: StableTypeParameterOwnerRef::Callable(StableCallableRef {
                        owner,
                        side: StableDispatchSide::Instance,
                        selector: "foo()".into(),
                    }),
                    index: 0,
                };
                let mut builder = FingerprintBuilder::new();
                exporter.write_stable_parameter_fingerprint(&mut builder, &parameter);
                builder.finish()
            })
            .collect();
        assert_eq!(fingerprints.iter().collect::<std::collections::HashSet<_>>().len(), fingerprints.len());
    }
}

#[cfg(test)]
mod package_projection_tests {
    use super::*;
    use crate::artifact::projection::ArtifactProjectionScope;
    use crate::identity::{CallableId, DeclarationId, DispatchSide};
    use crate::metadata::stable_identity::StableIdentityContext;
    use crate::signature::CallableSemanticSignature;
    use crate::types::evidence::UnknownReason;
    use telos_common::modifier::ImplementationKind;
    use telos_common::selector::Selector;
    use telos_modules::{ModuleId, ModulePath, ProjectUniverse};
    use telos_native_meta::{EffectSpec, NativeLifecycleSpec, RaisesSpec, ReturnFlowSpec};

    fn write_package(root: &std::path::Path) {
        std::fs::create_dir_all(root).expect("create package projection fixture");
        std::fs::write(root.join(".telos"), "").expect("write package root source");
    }

    fn callable_signature(module: &ModuleId, name: &str) -> CallableSemanticSignature {
        let declaration = DeclarationId::new(module.clone(), format!("{name}Owner").into_boxed_str());
        let selector = Selector::getter(name).expect("fixture selector");
        let callable = CallableId::new(declaration.clone(), selector.clone(), DispatchSide::Instance);
        CallableSemanticSignature {
            static_call_contract: crate::signature::StaticCallContract::RuntimeOrdinary,
            callable,
            owner: declaration,
            side: DispatchSide::Instance,
            selector,
            generics: None,
            parameters: Box::default(),
            declared_return: DeclaredTypeFact::unknown(UnknownReason::NoTypeEvidence),
            return_validation: crate::signature::ReturnContractValidation::NotApplicable,
            inferred_return: None,
            source: None,
            implementation: ImplementationKind::Telos,
            native_id: None,
            effects: EffectSpec::Pure,
            raises: RaisesSpec::Unknown,
            flow: ReturnFlowSpec::Value,
            lifecycle: NativeLifecycleSpec::UNKNOWN,
            is_final: false,
            is_intrinsic: false,
        }
    }

    fn signature_table(owned_module: &ModuleId, dependency_module: &ModuleId) -> CallableSignatureTable {
        let mut callables = CallableSignatureTable::new();
        callables.insert(callable_signature(owned_module, "owned"));
        callables.insert(callable_signature(dependency_module, "dependency"));
        callables
    }

    #[test]
    fn nominal_fingerprint_preserves_project_and_module_authority() {
        let first_directory = tempfile::tempdir().unwrap();
        let second_directory = tempfile::tempdir().unwrap();
        let package = |fingerprint| StableProjectRef::Package {
            package: "slotmap".into(),
            version: "0.1.1".into(),
            artifact_fingerprint: Fingerprint128([fingerprint; 16]),
        };
        let fingerprint = |root: &std::path::Path, published: &StableProjectRef, path: ModulePath| {
            write_package(root);
            let mut projects = ProjectUniverse::new();
            let project = projects.load_standalone_package(root, None).unwrap();
            let module = ModuleId::resolved(project, path);
            let mut store = TypeStore::new();
            let nominal = store.nominal(DeclarationId::new(module, "Rational".into()));
            MetadataExporter::new(&store, None, None, None, MetadataProfile::RuntimePublic)
                .with_identity_context(StableIdentityContext::publishing(&projects, project, published))
                .type_fingerprint(nominal)
                .unwrap()
        };
        let first = fingerprint(first_directory.path(), &package(9), ModulePath::root());
        let relocated = fingerprint(second_directory.path(), &package(9), ModulePath::root());
        assert_eq!(first, relocated, "published identity must survive relocation");
        assert_ne!(first, fingerprint(second_directory.path(), &package(8), ModulePath::root()));
        let other_module = ModulePath::from_components(vec![telos_modules::ModuleComponent::from_identifier("other").unwrap()]);
        assert_ne!(first, fingerprint(first_directory.path(), &package(9), other_module));
        let mut store = TypeStore::new();
        let universe = store.nominal(DeclarationId::new(ModuleId::universe_root(), "Rational".into()));
        let universe = MetadataExporter::new(&store, None, None, None, MetadataProfile::RuntimePublic)
            .type_fingerprint(universe)
            .unwrap();
        assert_ne!(first, universe);
    }

    #[test]
    fn construction_metadata_provenance_uses_effective_published_identity() {
        use crate::metadata::stable_identity::artifact_scope::ArtifactIdentityScope;
        use telos_compiler_artifact::digest::{ArtifactDigest, DOMAIN_METADATA};

        let first_directory = tempfile::tempdir().unwrap();
        let second_directory = tempfile::tempdir().unwrap();
        let bundle = |root: &std::path::Path, published: Option<&StableProjectRef>| {
            write_package(root);
            let mut projects = ProjectUniverse::new();
            let project = projects.load_standalone_package(root, None).unwrap();
            let module = ModuleId::resolved(project, ModulePath::root());
            let _scope = published.map(|identity| ArtifactIdentityScope::enter(&projects, Some((project, identity.clone()))));
            let store = TypeStore::new();
            MetadataExporter::new(&store, None, None, None, MetadataProfile::RuntimePublic)
                .with_project_universe(&projects)
                .build_bundle(&[(&module, "data", store.unit())])
                .unwrap()
        };
        let published = StableProjectRef::Package {
            package: "slotmap".into(),
            version: "0.1.1".into(),
            artifact_fingerprint: Fingerprint128([9; 16]),
        };
        let first = bundle(first_directory.path(), Some(&published));
        let second = bundle(second_directory.path(), Some(&published));
        assert_eq!(first.runtime_roots[0].module.project, published);
        assert_eq!(first.header.source_fingerprint, second.header.source_fingerprint);
        let bytes = |bundle: &SemanticMetadataBundle| serde_json::to_vec(bundle).unwrap();
        assert!(
            bytes(&first) == bytes(&second),
            "complete construction metadata must ignore the publishing checkout path"
        );

        let changed = StableProjectRef::Package {
            package: "slotmap".into(),
            version: "0.1.1".into(),
            artifact_fingerprint: Fingerprint128([8; 16]),
        };
        let changed = bundle(first_directory.path(), Some(&changed));
        assert_ne!(first.header.source_fingerprint, changed.header.source_fingerprint);
        assert_ne!(first.header.interface_fingerprint, changed.header.interface_fingerprint);
        assert_ne!(
            ArtifactDigest::digest_domain(DOMAIN_METADATA, &bytes(&first)),
            ArtifactDigest::digest_domain(DOMAIN_METADATA, &bytes(&changed))
        );

        let first_source = bundle(first_directory.path(), None);
        let second_source = bundle(second_directory.path(), None);
        assert_ne!(first_source.header.source_fingerprint, second_source.header.source_fingerprint);
        assert!(matches!(first_source.runtime_roots[0].module.project, StableProjectRef::SourceArtifact { .. }));
    }

    #[test]
    fn metadata_owner_traversal_is_independent_of_hash_and_insertion_order() {
        use crate::declarations::{DeclarationTypeBinding, DeclarationTypeInfo};
        let module = ModuleId::universe_root();
        let mut store = TypeStore::new();
        let mut declarations = Vec::new();
        let mut callables = Vec::new();
        for index in 0..24 {
            let name = format!("item{index:02}");
            let signature = callable_signature(&module, &name);
            let declaration = signature.owner.clone();
            declarations.push(DeclarationTypeInfo {
                form: store.nominal_type(declaration.clone()),
                class_object_type: Some(store.class_object_type(declaration.clone())),
                declaration,
                kind: KindId::TYPE,
                binding: DeclarationTypeBinding::ordinary(),
                generic_binder_header: None,
                generic_signature: None,
                supertype_template: None,
            });
            callables.push(signature.clone());
            let mut second = signature;
            second.selector = Selector::getter("other").unwrap();
            second.callable = CallableId::new(second.owner.clone(), second.selector.clone(), second.side);
            callables.push(second);
        }
        let bundle = |reverse: bool| {
            let mut declarations = declarations.clone();
            let mut callables = callables.clone();
            if reverse {
                declarations.reverse();
                callables.reverse();
            }
            let mut declaration_table = DeclarationTypeTable::new();
            let mut callable_table = CallableSignatureTable::new();
            for declaration in declarations {
                declaration_table.insert(declaration);
            }
            for callable in callables {
                callable_table.insert(callable);
            }
            let exported = MetadataExporter::new(&store, Some(&declaration_table), Some(&callable_table), None, MetadataProfile::RuntimePublic)
                .build_bundle(&[])
                .unwrap();
            assert_eq!(exported.declarations.len(), 24);
            assert_eq!(exported.callables.len(), 48);
            serde_json::to_vec(&exported).unwrap()
        };
        assert_eq!(bundle(false), bundle(true));
    }

    #[test]
    fn package_projection_filters_primary_rows_and_ignores_source_paths() {
        let first_directory = tempfile::tempdir().expect("create first source directory");
        let second_directory = tempfile::tempdir().expect("create second source directory");
        let first_package_root = first_directory.path().join("slotmap");
        let first_dependency_root = first_directory.path().join("dependency");
        let second_package_root = second_directory.path().join("slotmap");
        let second_dependency_root = second_directory.path().join("dependency");
        write_package(&first_package_root);
        write_package(&first_dependency_root);
        write_package(&second_package_root);
        write_package(&second_dependency_root);

        let mut first_projects = ProjectUniverse::new();
        let first_owner = first_projects
            .load_standalone_package(&first_package_root, None)
            .expect("load first package projection fixture");
        let first_dependency = first_projects
            .load_standalone_package(&first_dependency_root, None)
            .expect("load first dependency projection fixture");
        let first_owned_module = ModuleId::resolved(first_owner, ModulePath::root());
        let first_dependency_module = ModuleId::resolved(first_dependency, ModulePath::root());

        let mut second_projects = ProjectUniverse::new();
        let second_owner = second_projects
            .load_standalone_package(&second_package_root, None)
            .expect("load second package projection fixture");
        let second_dependency = second_projects
            .load_standalone_package(&second_dependency_root, None)
            .expect("load second dependency projection fixture");
        let second_owned_module = ModuleId::resolved(second_owner, ModulePath::root());
        let second_dependency_module = ModuleId::resolved(second_dependency, ModulePath::root());

        let package_identity = StableProjectRef::Package {
            package: "slotmap".into(),
            version: "2.1.0".into(),
            artifact_fingerprint: Fingerprint128([9; 16]),
        };
        let source_fingerprint = Fingerprint128([7; 16]);
        let store = TypeStore::new();
        let root_type = store.unit();
        let first_callables = signature_table(&first_owned_module, &first_dependency_module);
        let first_bundle = MetadataExporter::new(&store, None, Some(&first_callables), None, MetadataProfile::RuntimePublic)
            .with_identity_context(StableIdentityContext::publishing(&first_projects, first_owner, &package_identity))
            .with_package_projection(ArtifactProjectionScope::new([first_owned_module.clone()]), source_fingerprint)
            .build_bundle(&[(&first_owned_module, "owned", root_type), (&first_dependency_module, "dependency", root_type)])
            .expect("first package metadata projection");

        let second_callables = signature_table(&second_owned_module, &second_dependency_module);
        let second_bundle = MetadataExporter::new(&store, None, Some(&second_callables), None, MetadataProfile::RuntimePublic)
            .with_identity_context(StableIdentityContext::publishing(&second_projects, second_owner, &package_identity))
            .with_package_projection(ArtifactProjectionScope::new([second_owned_module.clone()]), source_fingerprint)
            .build_bundle(&[(&second_owned_module, "owned", root_type), (&second_dependency_module, "dependency", root_type)])
            .expect("second package metadata projection");

        assert_eq!(first_bundle.header.source_fingerprint, source_fingerprint);
        assert_eq!(first_bundle.header.interface_fingerprint, second_bundle.header.interface_fingerprint);
        assert_eq!(first_bundle.header.source_fingerprint, second_bundle.header.source_fingerprint);
        assert_eq!(first_bundle.callables.len(), 1, "dependency-owned callable rows are excluded");
        assert_eq!(second_bundle.callables.len(), 1, "dependency-owned callable rows are excluded");
        assert_eq!(first_bundle.runtime_roots.len(), 1);
        assert_eq!(first_bundle.runtime_roots[0].module.project, package_identity);
        assert_eq!(second_bundle.runtime_roots[0].module.project, package_identity);
    }
}

#[cfg(test)]
mod union_fingerprint_tests {
    use super::*;
    use crate::metadata::import::SemanticMetadataImporter;
    use crate::types::store::TupleTypeElement;
    use crate::types::type_lambda::ScopedTypeData;
    use telos_type_meta::scoped_type::ScopedTypeNode;
    use telos_type_meta::type_node::TypeNode;

    #[test]
    fn declared_rest_domain_metadata_round_trip_and_schema_gate() {
        use crate::types::row::{SurfaceRestEntry, SurfaceRouteArm, SurfaceRowData, SurfaceRowTail};
        use crate::types::store::{CallableParameterType, CallableType};
        use telos_ast::ast::RestMode;
        use telos_common::selector::{Selector, SelectorDomain, SelectorPattern, SurfaceRestDomain};
        use telos_type_meta::declaration::RestValueKindRef as R;
        let mut source = TypeStore::new();
        let any = source.any();
        let signature = source.callable(CallableType {
            parameters: Box::new([CallableParameterType::new(any).with_rest_value(RestMode::Positional, R::Element)]),
            return_type: any,
        });
        let domain = SurfaceRestDomain::declared(SelectorDomain::with_rest(Selector::try_decode_exact("route()").unwrap(), true, false)).unwrap();
        let legacy = SurfaceRestDomain::from(SelectorPattern::try_decode_pattern("route(...)").unwrap());
        let types = [domain.clone(), legacy].map(|domain| {
            source.surface(
                SurfaceRowData::new(
                    vec![],
                    vec![SurfaceRestEntry {
                        domain,
                        optional: false,
                        arms: Box::new([SurfaceRouteArm {
                            signature,
                            is_final: false,
                            routable: true,
                        }]),
                    }],
                    SurfaceRowTail::Closed,
                )
                .unwrap(),
            )
        });
        let mut exporter = MetadataExporter::new(&source, None, None, None, MetadataProfile::RuntimePublic);
        let nodes = types.map(|ty| exporter.export_type_form(ty).unwrap());
        let bundle = exporter.build_bundle(&[]).unwrap();
        assert_ne!(
            bundle.types[nodes[0].0 as usize].structural_fingerprint,
            bundle.types[nodes[1].0 as usize].structural_fingerprint
        );
        let limits = telos_type_meta::validate::ValidationLimits::default();
        let bytes = telos_type_meta::encode::encode_metadata_json(&bundle).unwrap();
        let mut decoded = telos_type_meta::encode::decode_metadata_json(&bytes, &limits).unwrap();
        let mut budget = telos_type_meta::allocation::AllocationBudget::new(8 * 1024 * 1024);
        assert_eq!(
            decoded,
            telos_type_meta::encode::decode_metadata_json_with_allocation_budget(&bytes, &limits, None, &mut budget).unwrap()
        );
        let mut store = TypeStore::new();
        let projects = telos_modules::ProjectUniverse::new();
        let mut values = crate::static_value::StaticValueStore::new();
        let ty = SemanticMetadataImporter::new(&decoded, &mut values, &mut store, &projects)
            .resolve_type(nodes[0])
            .unwrap();
        let TypeData::Surface(row) = store.get(ty) else { panic!("expected surface") };
        assert_eq!(store.surface_row(*row).rest_entries[0].domain, domain);
        decoded.header.schema_version = 25;
        assert!(telos_type_meta::validate::validate_metadata_bundle(&decoded, &limits).is_err());
        decoded.header.schema_version = 26;
        let TypeNode::Surface(row) = &mut decoded.types[nodes[0].0 as usize].form else {
            panic!("expected surface")
        };
        row.rest_entries[0].pattern = "[rest-domain]:pl:route()".into();
        assert!(
            telos_type_meta::validate::validate_metadata_bundle(&decoded, &limits)
                .unwrap_err()
                .to_string()
                .contains("disagrees")
        );
    }

    #[test]
    fn structural_rest_roles_are_distinct_metadata_contracts() {
        use crate::types::store::{CallableParameterType, CallableType, PackTypeElement};
        use telos_ast::ast::RestMode;
        use telos_type_meta::declaration::RestValueKindRef as R;
        let mut source = TypeStore::new();
        let any = source.any();
        let pack = source.pack(Box::new([PackTypeElement::unlabeled(any)])).unwrap();
        let roles = [R::Element, R::Lane, R::Unconstrained];
        let types = roles.map(|role| {
            source.callable(CallableType {
                parameters: Box::new([CallableParameterType::new(if role == R::Unconstrained { any } else { pack }).with_rest_value(RestMode::Complete, role)]),
                return_type: any,
            })
        });
        let mut exporter = MetadataExporter::new(&source, None, None, None, MetadataProfile::RuntimePublic);
        let nodes = types.map(|ty| exporter.export_type_form(ty).unwrap());
        let bundle = exporter.build_bundle(&[]).unwrap();
        assert_ne!(
            bundle.types[nodes[0].0 as usize].structural_fingerprint,
            bundle.types[nodes[1].0 as usize].structural_fingerprint
        );
        let limits = telos_type_meta::validate::ValidationLimits::default();
        let bytes = telos_type_meta::encode::encode_metadata_json(&bundle).unwrap();
        let mut decoded = telos_type_meta::encode::decode_metadata_json(&bytes, &limits).unwrap();
        let mut budget = telos_type_meta::allocation::AllocationBudget::new(8 * 1024 * 1024);
        let budgeted = telos_type_meta::encode::decode_metadata_json_with_allocation_budget(&bytes, &limits, None, &mut budget).unwrap();
        assert_eq!(decoded, budgeted);
        let mut store = TypeStore::new();
        let projects = telos_modules::ProjectUniverse::new();
        let mut values = crate::static_value::StaticValueStore::new();
        for (node, role) in nodes.into_iter().zip(roles) {
            let ty = SemanticMetadataImporter::new(&decoded, &mut values, &mut store, &projects)
                .resolve_type(node)
                .unwrap();
            let TypeData::Callable(call) = store.get(ty) else {
                panic!("expected callable");
            };
            assert_eq!(call.parameters[0].rest_value, Some(role));
        }
        decoded.header.schema_version = 24;
        assert!(telos_type_meta::validate::validate_metadata_bundle(&decoded, &limits).is_err());
    }

    #[test]
    fn exact_callable_rest_modes_round_trip_without_fingerprint_aliases() {
        use crate::types::store::{CallableParameterType, CallableType};
        use telos_ast::ast::RestMode;
        let mut source = TypeStore::new();
        let any = source.any();
        let modes = [RestMode::Positional, RestMode::Labeled, RestMode::Complete];
        let types = modes.map(|rest| {
            source.callable(CallableType {
                parameters: Box::new([CallableParameterType::new(any).with_rest(rest)]),
                return_type: any,
            })
        });
        let mut exporter = MetadataExporter::new(&source, None, None, None, MetadataProfile::RuntimePublic);
        let nodes = types.map(|ty| exporter.export_type_form(ty).unwrap());
        let bundle = exporter.build_bundle(&[]).unwrap();
        for i in 0..nodes.len() {
            for j in i + 1..nodes.len() {
                assert_ne!(
                    bundle.types[nodes[i].0 as usize].structural_fingerprint,
                    bundle.types[nodes[j].0 as usize].structural_fingerprint
                );
            }
        }
        let encoded = telos_type_meta::encode::encode_metadata_json(&bundle).unwrap();
        let limits = telos_type_meta::validate::ValidationLimits::default();
        let decoded = telos_type_meta::encode::decode_metadata_json(&encoded, &limits).unwrap();
        let mut target = TypeStore::new();
        let mut values = crate::static_value::StaticValueStore::new();
        let projects = telos_modules::ProjectUniverse::new();
        for (node, mode) in nodes.into_iter().zip(modes) {
            let ty = SemanticMetadataImporter::new(&decoded, &mut values, &mut target, &projects)
                .resolve_type(node)
                .unwrap();
            let TypeData::Callable(callable) = target.get(ty) else {
                panic!("expected callable");
            };
            assert_eq!(callable.parameters[0].rest, mode);
        }
    }

    #[test]
    fn selector_pattern_projection_metadata_round_trip_and_schema_gate() {
        use crate::types::type_member::{ConstTerm, ProjectionSubject, TypeLevelProjection, TypeMemberArgument, TypeMemberSelector};
        use telos_common::selector::{Selector, SelectorPattern};
        let mut source = TypeStore::new();
        let result = source.any();
        let signature = source.callable(crate::types::store::CallableType {
            parameters: Box::new([]),
            return_type: result,
        });
        let selector = Selector::getter("render").unwrap();
        let subject = source.surface(
            crate::types::row::SurfaceRowData::closed(vec![crate::types::row::SurfaceRowEntry {
                selector: selector.clone(),
                optional: false,
                arms: Box::new([crate::types::row::SurfaceRouteArm {
                    signature,
                    is_final: false,
                    routable: true,
                }]),
            }])
            .unwrap(),
        );
        let pattern = SelectorPattern::exact(&selector);
        let projection = source.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(subject),
                selector: TypeMemberSelector::Named("Pick".into()),
                arguments: vec![TypeMemberArgument::Const(ConstTerm::SelectorPattern(pattern.clone()))].into_boxed_slice(),
                source_declaration: None,
                viewer: None,
            },
            KindId::TYPE,
        );
        let mut exporter = MetadataExporter::new(&source, None, None, None, MetadataProfile::RuntimePublic);
        let node = exporter.export_type_form(projection).unwrap();
        let bundle = exporter.build_bundle(&[]).unwrap();
        let encoded = telos_type_meta::encode::encode_metadata_json(&bundle).unwrap();
        let bundle = telos_type_meta::encode::decode_metadata_json(&encoded, &telos_type_meta::validate::ValidationLimits::default()).unwrap();
        let mut legacy = bundle.clone();
        legacy.header.schema_version = 20;
        assert!(telos_type_meta::validate::validate_metadata_bundle(&legacy, &telos_type_meta::validate::ValidationLimits::default()).is_err());
        let mut target = TypeStore::new();
        let mut values = crate::static_value::StaticValueStore::new();
        let projects = telos_modules::ProjectUniverse::new();
        let imported = SemanticMetadataImporter::new(&bundle, &mut values, &mut target, &projects)
            .resolve_type(node)
            .unwrap();
        let TypeData::TypeMemberProjection(imported) = target.get(imported) else {
            panic!("expected projection");
        };
        assert_eq!(imported.arguments.as_ref(), &[TypeMemberArgument::Const(ConstTerm::SelectorPattern(pattern))]);
        let ProjectionSubject::Type(imported_subject) = &imported.subject else {
            panic!("expected surface subject");
        };
        let TypeData::Surface(row) = target.get(*imported_subject) else {
            panic!("expected surface");
        };
        let entry = &target.surface_row(*row).entries[0];
        assert_eq!(entry.selector, selector);
        assert!(matches!(target.get(entry.arms[0].signature), TypeData::Callable(_)));
    }

    fn fingerprint(store: &TypeStore, ty: TypeId) -> Fingerprint128 {
        MetadataExporter::new(store, None, None, None, MetadataProfile::RuntimePublic)
            .type_fingerprint(ty)
            .expect("export type fingerprint")
    }

    #[test]
    fn nested_family_query_fingerprints_are_recursive_and_not_metadata() {
        use crate::types::family::{FamilyMemberType, FamilyOperationShape};
        fn fixture(store: &mut TypeStore, reverse: bool) -> (TypeId, TypeId) {
            let first = if reverse { store.any() } else { store.unit() };
            let second = if reverse { store.unit() } else { store.any() };
            let unit = if reverse { second } else { first };
            let any = if reverse { first } else { second };
            // Force different arena insertion order, not different structure.
            let make = |store: &mut TypeStore, ty| store.family_type([FamilyMemberType::value(FamilyOperationShape::getter(), ty)]).unwrap();
            let (family, other) = if reverse {
                let other = make(store, any);
                (make(store, unit), other)
            } else {
                (make(store, unit), make(store, any))
            };
            let callable = store.callable(crate::types::store::CallableType {
                parameters: Box::new([crate::types::store::CallableParameterType::new(family)]),
                return_type: family,
            });
            let nested = store.tuple(vec![TupleTypeElement::unlabeled(callable), TupleTypeElement::unlabeled(family)].into_boxed_slice());
            let changed = store.tuple(vec![TupleTypeElement::unlabeled(callable), TupleTypeElement::unlabeled(other)].into_boxed_slice());
            (nested, changed)
        }
        let mut left = TypeStore::new();
        let (nested, changed) = fixture(&mut left, false);
        let mut right = TypeStore::new();
        let (equivalent, _) = fixture(&mut right, true);
        let mut query = MetadataExporter::new(&left, None, None, None, MetadataProfile::RuntimePublic).for_query_fingerprints();
        let actual = query.type_fingerprint(nested).unwrap();
        assert_ne!(actual, query.type_fingerprint(changed).unwrap());
        let mut other = MetadataExporter::new(&right, None, None, None, MetadataProfile::RuntimePublic).for_query_fingerprints();
        assert_eq!(actual, other.type_fingerprint(equivalent).unwrap());
        assert_eq!(actual, query.type_fingerprint(nested).unwrap());
        assert!(query.with_query_fingerprints(false).with_general_record_rows(false).build_bundle(&[]).is_err());
        assert!(
            MetadataExporter::new(&left, None, None, None, MetadataProfile::RuntimePublic)
                .export_type_form(nested)
                .is_err()
        );
    }

    #[test]
    fn global_union_fingerprint_ignores_store_local_type_id_order() {
        let mut left = TypeStore::new();
        let unit = left.unit();
        let left_a = left.tuple(vec![TupleTypeElement::unlabeled(unit)].into_boxed_slice());
        let left_b = left.tuple(vec![TupleTypeElement::unlabeled(unit), TupleTypeElement::unlabeled(unit)].into_boxed_slice());
        let left_union = left.union(&[left_a, left_b]);
        let left_tuple = left.tuple(vec![TupleTypeElement::unlabeled(left_a), TupleTypeElement::unlabeled(left_b)].into_boxed_slice());
        let left_reversed_tuple = left.tuple(vec![TupleTypeElement::unlabeled(left_b), TupleTypeElement::unlabeled(left_a)].into_boxed_slice());

        let mut right = TypeStore::new();
        let unit = right.unit();
        let right_b = right.tuple(vec![TupleTypeElement::unlabeled(unit), TupleTypeElement::unlabeled(unit)].into_boxed_slice());
        let right_a = right.tuple(vec![TupleTypeElement::unlabeled(unit)].into_boxed_slice());
        let right_union = right.union(&[right_a, right_b]);

        assert!(left_a < left_b);
        assert!(right_a > right_b);
        assert_eq!(fingerprint(&left, left_union), fingerprint(&right, right_union));
        assert_ne!(fingerprint(&left, left_tuple), fingerprint(&left, left_reversed_tuple));
    }

    #[test]
    fn scoped_callable_rest_modes_have_distinct_metadata_fingerprints() {
        use crate::types::type_lambda::{ScopedCallableParameter, ScopedCallableType};
        use telos_ast::ast::RestMode;
        let mut store = TypeStore::new();
        let any = store.any();
        let free = store.arena_mut().intern_scoped(ScopedTypeData::Free(any));
        let modes = [RestMode::Positional, RestMode::Labeled, RestMode::Complete];
        let scoped = modes.map(|rest| {
            store.arena_mut().intern_scoped(ScopedTypeData::Callable(ScopedCallableType {
                parameters: Box::new([ScopedCallableParameter {
                    label: None,
                    ty: free,
                    rest,
                    rest_value: None,
                }]),
                return_type: free,
            }))
        });
        let mut exporter = MetadataExporter::new(&store, None, None, None, MetadataProfile::RuntimePublic);
        let ids = scoped.map(|id| exporter.export_scoped_type(id).unwrap());
        let bundle = exporter.build_bundle(&[]).unwrap();
        let json = telos_type_meta::encode::encode_metadata_json(&bundle).unwrap();
        let limits = telos_type_meta::validate::ValidationLimits::default();
        let decoded = telos_type_meta::encode::decode_metadata_json(&json, &limits).unwrap();
        for (i, mode) in [RestModeRef::Positional, RestModeRef::Labeled, RestModeRef::Complete].into_iter().enumerate() {
            let entry = &decoded.scoped_types[ids[i].0 as usize];
            let ScopedTypeNode::Callable(callable) = &entry.form else {
                panic!("expected callable");
            };
            assert_eq!(callable.parameters[0].exact_rest_mode(), Some(mode));
            for prev_id in &ids[..i] {
                assert_ne!(entry.structural_fingerprint, decoded.scoped_types[prev_id.0 as usize].structural_fingerprint);
            }
        }
        let mut older = decoded;
        older.header.schema_version = 23;
        assert!(telos_type_meta::validate::validate_metadata_bundle(&older, &limits).is_err());
    }

    #[test]
    fn scoped_union_fingerprint_keeps_order_and_repeated_contributions() {
        let mut store = TypeStore::new();
        let a = store.const_int(1);
        let b = store.const_int(2);
        let scoped_a = store.arena_mut().intern_scoped(ScopedTypeData::Free(a));
        let scoped_b = store.arena_mut().intern_scoped(ScopedTypeData::Free(b));
        let first = store
            .arena_mut()
            .intern_scoped(ScopedTypeData::Union(vec![scoped_a, scoped_b, scoped_a].into_boxed_slice()));
        let reordered = store
            .arena_mut()
            .intern_scoped(ScopedTypeData::Union(vec![scoped_b, scoped_a, scoped_a].into_boxed_slice()));

        let mut exporter = MetadataExporter::new(&store, None, None, None, MetadataProfile::RuntimePublic);
        let first_id = exporter.export_scoped_type(first).expect("export scoped union");
        let reordered_id = exporter.export_scoped_type(reordered).expect("export reordered scoped union");
        let ScopedTypeNode::Union(first_members) = &exporter.scoped_types[first_id.0 as usize].form else {
            panic!("expected scoped union node");
        };
        assert_eq!(first_members.len(), 3);
        assert_eq!(first_members[0], first_members[2]);
        assert_ne!(
            exporter.scoped_types[first_id.0 as usize].structural_fingerprint,
            exporter.scoped_types[reordered_id.0 as usize].structural_fingerprint
        );
    }

    #[test]
    fn existential_metadata_preserves_the_trait_and_rejects_forged_bindings() {
        use crate::traits::{AssociatedTypeRequirementId, TraitRef};
        use telos_type_meta::validate::{ValidationLimits, validate_metadata_bundle};

        let mut source = TypeStore::new();
        let owner = telos_modules::DeclarationId::new(telos_modules::ModuleId::universe_root(), "Probe".into());
        let requirement = AssociatedTypeRequirementId::new(owner.clone(), 2);
        let trait_ref = TraitRef::new(owner.clone(), vec![source.unit()]);
        let ty = source.existential(trait_ref.clone(), [(requirement.clone(), source.never())]);
        let other = source.existential(trait_ref, [(requirement.clone(), source.unit())]);
        let mut exporter = MetadataExporter::new(&source, None, None, None, MetadataProfile::RuntimePublic);
        let node = exporter.export_type_form(ty).unwrap();
        let different = exporter.export_type_form(other).unwrap();
        let bundle = exporter.build_bundle(&[]).unwrap();
        let index = node.0 as usize;
        assert_ne!(
            bundle.types[index].structural_fingerprint,
            bundle.types[different.0 as usize].structural_fingerprint
        );
        validate_metadata_bundle(&bundle, &ValidationLimits::default()).unwrap();
        let projects = telos_modules::ProjectUniverse::new();
        let mut values = crate::static_value::StaticValueStore::new();
        let mut imported = TypeStore::new();
        let actual = SemanticMetadataImporter::new(&bundle, &mut values, &mut imported, &projects)
            .resolve_type(node)
            .unwrap();
        let expected = imported.existential(TraitRef::new(owner, vec![imported.unit()]), [(requirement, imported.never())]);
        assert_eq!(actual, expected);

        let mut legacy = bundle.clone();
        legacy.header.schema_version = 30;
        assert!(validate_metadata_bundle(&legacy, &ValidationLimits::default()).is_err());
        for mutation in 0..4 {
            let mut malformed = bundle.clone();
            let TypeNode::Existential { trait_application, associated } = &mut malformed.types[index].form else {
                unreachable!()
            };
            match mutation {
                0 => trait_application.arguments[0] = node,
                1 => associated[0].ty = node,
                2 => associated[0].requirement.owner.path = vec!["Other".into()].into(),
                _ => *associated = vec![associated[0].clone(), associated[0].clone()].into(),
            }
            assert!(validate_metadata_bundle(&malformed, &ValidationLimits::default()).is_err());
        }
    }

    #[test]
    fn reordered_global_union_metadata_imports_to_the_same_type_store_union() {
        let mut source = TypeStore::new();
        let unit = source.unit();
        let a = source.tuple(vec![TupleTypeElement::unlabeled(unit)].into_boxed_slice());
        let b = source.tuple(vec![TupleTypeElement::unlabeled(unit), TupleTypeElement::unlabeled(unit)].into_boxed_slice());
        let union = source.union(&[a, b]);
        let mut exporter = MetadataExporter::new(&source, None, None, None, MetadataProfile::RuntimePublic);
        let union_node = exporter.export_type_form(union).expect("export global union");
        let original_bundle = exporter.build_bundle(&[]).expect("build metadata bundle");
        assert_eq!(original_bundle.header.schema_version, telos_type_meta::TYPE_METADATA_SCHEMA_VERSION);
        let TypeNode::Union(members) = &original_bundle.types[union_node.0 as usize].form else {
            panic!("expected global union node");
        };
        let mut reordered_members = members.to_vec();
        reordered_members.reverse();
        let mut types = original_bundle.types.to_vec();
        types[union_node.0 as usize].form = TypeNode::Union(reordered_members.into_boxed_slice());
        let mut reordered_bundle = original_bundle.clone();
        reordered_bundle.types = types.into_boxed_slice();

        telos_type_meta::validate::validate_metadata_bundle(&reordered_bundle, &telos_type_meta::validate::ValidationLimits::default())
            .expect("reordered global union remains a valid metadata graph");

        let projects = telos_modules::ProjectUniverse::new();
        let mut values = crate::static_value::StaticValueStore::new();
        let mut imported_types = TypeStore::new();
        let original = SemanticMetadataImporter::new(&original_bundle, &mut values, &mut imported_types, &projects)
            .resolve_type(union_node)
            .expect("import original global union");
        // The same store must intern the reordered artifact node to the
        // existing canonical global union.
        let imported_reordered = SemanticMetadataImporter::new(&reordered_bundle, &mut values, &mut imported_types, &projects)
            .resolve_type(union_node)
            .expect("import reordered global union");
        assert_eq!(original, imported_reordered);
    }
}
