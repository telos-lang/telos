//! Canonical declaration type forms and metadata table.

use crate::identity::DeclarationId;
use crate::type_alias::TypeAliasInfo;
use crate::types::annotation::{KindResolution, resolve_kind_syntax};
use crate::types::id::{KindId, TypeId};
use crate::types::parameter::{GenericBinderHeader, GenericParameterMode, GenericSignature, TypeParameterData, TypeParameterOwner};
use crate::types::store::TypeStore;
pub use crate::types::type_member::IntrinsicTypeOwner;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use telos_ast::ast::{ExpansionMode, GenericConstraintSyntax, GenericParameterSyntax, Statement, WhereClauseSyntax};
use telos_modules::{ModuleComponent, ModuleId, ModulePath, UniverseSourceProvider};
use telos_native_meta::types::KindSpec;
use telos_native_meta::universe::{UNIVERSE_BINDINGS, UniverseBindingKind, UniverseKey};
use telos_type_meta::allocation::{AllocationBudget, AllocationError, BudgetedSortedMap, SortedMapEntriesError};

/// Generic supertype template: records static generic supertype (e.g. `Names<T> is Sequence<Option<T>>`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GenericSupertypeTemplate {
    pub declaration: DeclarationId,
    pub supertype: TypeId,
    pub structural_form: Option<Box<str>>,
}

impl GenericSupertypeTemplate {
    pub fn from_type(store: &TypeStore, declaration: DeclarationId, supertype: TypeId) -> Self {
        Self {
            declaration,
            structural_form: Some(store.format_type(supertype).into_boxed_str()),
            supertype,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeclarationTypeInfo {
    pub declaration: DeclarationId,
    /// Bare/source declaration identity used by existing nominal consumers.
    pub form: TypeId,
    /// Class-object projection for runtime class declarations. Compiler-owned
    /// intrinsic type forms have no runtime class object.
    pub class_object_type: Option<TypeId>,
    pub kind: KindId,
    /// Semantic application behavior and runtime/native ownership are sibling
    /// projections. Intrinsic application never has to infer its behavior from
    /// the runtime owner selected by native import.
    pub binding: DeclarationTypeBinding,
    pub generic_binder_header: Option<GenericBinderHeader>,
    pub generic_signature: Option<GenericSignature>,
    pub supertype_template: Option<GenericSupertypeTemplate>,
}

impl DeclarationTypeInfo {
    pub(crate) fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        let generic_binder_header = self
            .generic_binder_header
            .as_ref()
            .map(|header| clone_generic_binder_header_with_allocation_budget(header, allocations))
            .transpose()?;
        let generic_signature = self
            .generic_signature
            .as_ref()
            .map(|signature| signature.clone_with_allocation_budget(allocations))
            .transpose()?;
        let supertype_template = self
            .supertype_template
            .as_ref()
            .map(|template| {
                Ok(GenericSupertypeTemplate {
                    declaration: template.declaration.clone_with_allocation_budget(allocations)?,
                    supertype: template.supertype,
                    structural_form: template.structural_form.as_ref().map(|form| allocations.boxed_str(form)).transpose()?,
                })
            })
            .transpose()?;
        Ok(Self {
            declaration: self.declaration.clone_with_allocation_budget(allocations)?,
            form: self.form,
            class_object_type: self.class_object_type,
            kind: self.kind,
            binding: self.binding,
            generic_binder_header,
            generic_signature,
            supertype_template,
        })
    }
}

fn clone_generic_binder_header_with_allocation_budget(
    header: &GenericBinderHeader,
    allocations: &mut AllocationBudget,
) -> Result<GenericBinderHeader, AllocationError> {
    fn copy_slice<T: Copy>(values: &[T], allocations: &mut AllocationBudget) -> Result<Box<[T]>, AllocationError> {
        let mut copied = allocations.vector(values.len())?;
        copied.extend_from_slice(values);
        allocations.boxed_slice(copied)
    }

    Ok(GenericBinderHeader {
        owner: header.owner.clone_with_allocation_budget(allocations)?,
        parameters: copy_slice(&header.parameters, allocations)?,
        parameter_kinds: copy_slice(&header.parameter_kinds, allocations)?,
        parameter_variances: copy_slice(&header.parameter_variances, allocations)?,
        parameter_modes: copy_slice(&header.parameter_modes, allocations)?,
    })
}

/// Semantic type-application behavior for a canonical declaration.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum DeclarationSemanticForm {
    /// Use the declaration's ordinary TypeId form and existing application rules.
    #[default]
    Ordinary,
    /// Use the closed intrinsic structural application owned by this declaration.
    Intrinsic(IntrinsicTypeApplication),
}

/// Compiler-owned application behavior exposed through an intrinsic declaration.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum IntrinsicTypeApplication {
    /// A complete type pack applied through the existing TupleFromPacks family.
    Tuple,
    /// A RecordRow identity applied through the existing Record representation.
    Record,
    /// A complete type pack applied to produce a proper Pack type.
    Pack,
}

/// Existing runtime authority projected by an intrinsic structural data declaration.
/// The declaration ID is only the authored source anchor; VM classes and structural
/// TypeStore values remain owned by their existing subsystems.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum IntrinsicRuntimeOwner {
    Tuple,
    Record,
    Pack,
}

/// The two projections retained by one declaration type record.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct DeclarationTypeBinding {
    /// Semantic application behavior. The base TypeId remains in `DeclarationTypeInfo::form`.
    pub semantic_form: DeclarationSemanticForm,
    /// Existing VM/native owner, when this declaration has one.
    pub runtime_owner: Option<IntrinsicRuntimeOwner>,
}

impl DeclarationTypeBinding {
    /// Ordinary declaration binding with no special application or runtime projection.
    pub const fn ordinary() -> Self {
        Self {
            semantic_form: DeclarationSemanticForm::Ordinary,
            runtime_owner: None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypeDeclarationShell {
    Nominal(DeclarationTypeInfo),
    Alias(TypeAliasInfo),
}

impl TypeDeclarationShell {
    pub fn declaration(&self) -> &DeclarationId {
        match self {
            Self::Nominal(info) => &info.declaration,
            Self::Alias(info) => &info.declaration,
        }
    }
}

/// Final declaration header assembled from one validated generic signature.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NominalDeclarationHeader {
    pub declaration: DeclarationId,
    pub form: TypeId,
    pub class_object_type: TypeId,
    pub kind: KindId,
    pub generic_binder_header: Option<GenericBinderHeader>,
    pub generic_signature: Option<GenericSignature>,
}

impl NominalDeclarationHeader {
    pub fn from_signature(store: &mut TypeStore, declaration: DeclarationId, generic_signature: Option<GenericSignature>) -> Self {
        Self::from_signature_with_result_kind(store, declaration, generic_signature, KindId::TYPE)
    }

    pub fn from_signature_with_result_kind(
        store: &mut TypeStore,
        declaration: DeclarationId,
        generic_signature: Option<GenericSignature>,
        result_kind: KindId,
    ) -> Self {
        let generic_binder_header = generic_signature
            .as_ref()
            .map(|signature| GenericBinderHeader::from_signature(store, signature));
        let kind = generic_signature
            .as_ref()
            .map_or(KindId::TYPE, |signature| store.arrow_kind_for_parameters(&signature.parameters, result_kind));
        let kind = if generic_signature.is_some() { kind } else { result_kind };
        let form = store.nominal_form(declaration.clone(), kind);
        let class_object_type = store.class_object_type(declaration.clone());
        Self {
            declaration,
            form,
            class_object_type,
            kind,
            generic_binder_header,
            generic_signature,
        }
    }

    /// Builds a nominal intrinsic type form without creating a class-object
    /// projection.
    pub fn classless_intrinsic_type(
        store: &mut TypeStore,
        declaration: DeclarationId,
        generic_signature: Option<GenericSignature>,
        result_kind: KindId,
    ) -> DeclarationTypeInfo {
        let kind = generic_signature
            .as_ref()
            .map_or(result_kind, |signature| store.arrow_kind_for_parameters(&signature.parameters, result_kind));
        let form = store.nominal_form(declaration.clone(), kind);
        let generic_binder_header = generic_signature
            .as_ref()
            .map(|signature| GenericBinderHeader::from_signature(store, signature));
        DeclarationTypeInfo {
            declaration,
            form,
            class_object_type: None,
            kind,
            binding: DeclarationTypeBinding::ordinary(),
            generic_binder_header,
            generic_signature,
            supertype_template: None,
        }
    }

    pub fn into_type_info(self, supertype_template: Option<GenericSupertypeTemplate>) -> DeclarationTypeInfo {
        self.into_type_info_with_binding(supertype_template, DeclarationTypeBinding::ordinary())
    }

    pub fn into_type_info_with_binding(self, supertype_template: Option<GenericSupertypeTemplate>, binding: DeclarationTypeBinding) -> DeclarationTypeInfo {
        DeclarationTypeInfo {
            declaration: self.declaration,
            form: self.form,
            class_object_type: Some(self.class_object_type),
            kind: self.kind,
            binding,
            generic_binder_header: self.generic_binder_header,
            generic_signature: self.generic_signature,
            supertype_template,
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DeclarationTypeTable {
    parent: Option<Arc<DeclarationTypeTable>>,
    frozen: Option<Arc<BudgetedSortedMap<DeclarationId, DeclarationTypeInfo>>>,
    frozen_intrinsic_static_domains: Option<Arc<BudgetedSortedMap<DeclarationId, KindId>>>,
    frozen_intrinsic_type_owners: Option<Arc<BudgetedSortedMap<DeclarationId, IntrinsicTypeOwner>>>,
    frozen_algebraic_static_capabilities: Option<Arc<BudgetedSortedMap<DeclarationId, crate::algebraic_semantics::AlgebraicStaticCapability>>>,
    frozen_intrinsic_authority_installed: bool,
    frozen_algebraic_static_capabilities_installed: bool,
    entries: HashMap<DeclarationId, DeclarationTypeInfo>,
    intrinsic_static_domains: HashMap<DeclarationId, KindId>,
    intrinsic_type_owners: HashMap<DeclarationId, IntrinsicTypeOwner>,
    algebraic_static_capabilities: HashMap<DeclarationId, crate::algebraic_semantics::AlgebraicStaticCapability>,
    module_declarations: HashMap<ModuleId, std::collections::BTreeSet<DeclarationId>>,
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum IntrinsicOwnerRegistrationError {
    #[error("declaration {declaration:?} already owns intrinsic family {existing:?}; cannot re-register as {requested:?}")]
    ConflictingDeclaration {
        declaration: DeclarationId,
        existing: IntrinsicTypeOwner,
        requested: IntrinsicTypeOwner,
    },
    #[error("intrinsic family {owner:?} is already owned by {existing:?}; cannot also register {requested:?}")]
    ConflictingOwner {
        owner: IntrinsicTypeOwner,
        existing: DeclarationId,
        requested: DeclarationId,
    },
    #[error("compiler-derived intrinsic family {owner:?} cannot be registered as an authored source owner")]
    DerivedOwnerCannotBeSourceRegistered { owner: IntrinsicTypeOwner },
    #[error("declaration {actual:?} cannot own intrinsic family {owner:?}; expected canonical declaration {expected:?}")]
    NonCanonicalOwner {
        owner: IntrinsicTypeOwner,
        expected: DeclarationId,
        actual: DeclarationId,
    },
}

#[derive(Debug)]
pub(crate) enum FrozenDeclarationTypeTableError {
    Allocation(AllocationError),
    DuplicateDeclaration,
    DuplicateIntrinsicStaticDomain,
    DuplicateIntrinsicTypeOwner,
    DuplicateAlgebraicStaticCapability,
    ConflictingIntrinsicTypeOwner(IntrinsicOwnerRegistrationError),
    FrozenAuthorityAlreadyInstalled,
    FrozenAlgebraicStaticCapabilitiesAlreadyInstalled,
}

impl DeclarationTypeTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an overlay table referencing an immutable parent authority.
    pub fn with_parent(parent: Arc<DeclarationTypeTable>) -> Self {
        Self {
            parent: Some(parent),
            frozen: None,
            frozen_intrinsic_static_domains: None,
            frozen_intrinsic_type_owners: None,
            frozen_algebraic_static_capabilities: None,
            frozen_intrinsic_authority_installed: false,
            frozen_algebraic_static_capabilities_installed: false,
            entries: HashMap::new(),
            intrinsic_static_domains: HashMap::new(),
            intrinsic_type_owners: HashMap::new(),
            algebraic_static_capabilities: HashMap::new(),
            module_declarations: HashMap::new(),
        }
    }

    /// Builds immutable artifact authority from a pre-budgeted entry buffer.
    /// Sorting retains the same identity ordering without allocating tree nodes.
    pub(crate) fn from_frozen_entries_with_allocation_budget(
        mut entries: Vec<(DeclarationId, DeclarationTypeInfo)>,
        allocations: &mut AllocationBudget,
    ) -> Result<Self, FrozenDeclarationTypeTableError> {
        entries.sort_unstable_by(|left, right| left.0.cmp(&right.0));
        let frozen = BudgetedSortedMap::from_sorted_entries(entries).map_err(|error| match error {
            SortedMapEntriesError::DuplicateKey => FrozenDeclarationTypeTableError::DuplicateDeclaration,
            SortedMapEntriesError::OutOfOrder => unreachable!("entries were sorted before frozen construction"),
        })?;
        let frozen = allocations.arc(frozen).map_err(FrozenDeclarationTypeTableError::Allocation)?;
        Ok(Self {
            frozen: Some(frozen),
            ..Self::default()
        })
    }

    /// Installs budgeted immutable intrinsic authority while keeping the
    /// existing source maps available as mutable overlays.
    pub(crate) fn install_frozen_intrinsic_authority_with_allocation_budget(
        &mut self,
        static_domains: Vec<(DeclarationId, KindId)>,
        type_owners: Vec<(DeclarationId, IntrinsicTypeOwner)>,
        allocations: &mut AllocationBudget,
    ) -> Result<(), FrozenDeclarationTypeTableError> {
        if self.frozen_intrinsic_authority_installed || self.frozen_intrinsic_static_domains.is_some() || self.frozen_intrinsic_type_owners.is_some() {
            return Err(FrozenDeclarationTypeTableError::FrozenAuthorityAlreadyInstalled);
        }

        let frozen_domains = build_frozen_intrinsic_static_domains(static_domains, allocations)?;
        let frozen_owners = build_frozen_intrinsic_type_owners(type_owners, allocations)?;
        validate_frozen_intrinsic_authority(self, frozen_domains.as_deref(), frozen_owners.as_deref())?;

        self.frozen_intrinsic_static_domains = frozen_domains;
        self.frozen_intrinsic_type_owners = frozen_owners;
        self.frozen_intrinsic_authority_installed = true;
        Ok(())
    }

    /// Installs explicit static capability for imported algebraic declarations.
    /// This is independent of nominal identity and intrinsic static-domain
    /// ownership: ordinary `data` can be runtime-only while retaining exactly
    /// the same type form.
    pub(crate) fn install_frozen_algebraic_static_capabilities_with_allocation_budget(
        &mut self,
        capabilities: Vec<(DeclarationId, crate::algebraic_semantics::AlgebraicStaticCapability)>,
        allocations: &mut AllocationBudget,
    ) -> Result<(), FrozenDeclarationTypeTableError> {
        if self.frozen_algebraic_static_capabilities_installed || self.frozen_algebraic_static_capabilities.is_some() {
            return Err(FrozenDeclarationTypeTableError::FrozenAlgebraicStaticCapabilitiesAlreadyInstalled);
        }
        self.frozen_algebraic_static_capabilities = build_frozen_algebraic_static_capabilities(capabilities, allocations)?;
        self.frozen_algebraic_static_capabilities_installed = true;
        Ok(())
    }

    /// Read-only handle to the parent table, if parented.
    pub fn parent(&self) -> Option<&Arc<DeclarationTypeTable>> {
        self.parent.as_ref()
    }

    /// Number of local overlay entries.
    pub fn local_len(&self) -> usize {
        self.entries.len() + self.frozen.as_ref().map_or(0, |entries| entries.len())
    }

    /// Total number of unique declarations accessible through this table and its parents.
    pub fn len(&self) -> usize {
        self.local_len() + self.parent.as_ref().map_or(0, |p| p.len())
    }

    pub fn is_empty(&self) -> bool {
        self.local_len() == 0 && self.parent.as_ref().is_none_or(|p| p.is_empty())
    }

    /// Replaces the complete declaration product and all independently
    /// registered projections for its identity.
    pub fn replace_authoritative(&mut self, info: DeclarationTypeInfo) {
        self.store_authoritative(info);
    }

    /// Compatibility alias for `replace_authoritative`.
    #[inline]
    pub fn insert(&mut self, info: DeclarationTypeInfo) {
        self.replace_authoritative(info);
    }

    /// Refreshes a declaration shell while preserving already registered
    /// intrinsic semantic/runtime projections when the new shell contains only
    /// their ordinary defaults.
    pub fn refresh_shell_preserving_registered_projections(&mut self, mut info: DeclarationTypeInfo) {
        let static_domain = self.intrinsic_static_domains.get(&info.declaration).copied();
        let type_owner = self.intrinsic_type_owners.get(&info.declaration).copied();
        if let Some(existing) = self.entries.get(&info.declaration) {
            if info.binding.semantic_form == DeclarationSemanticForm::Ordinary {
                info.binding.semantic_form = existing.binding.semantic_form;
            }
            if info.binding.runtime_owner.is_none() {
                info.binding.runtime_owner = existing.binding.runtime_owner;
            }
        }

        let preserve_type_owner = info.binding.runtime_owner.is_none().then_some(type_owner).flatten();
        let declaration = info.declaration.clone();
        self.store_authoritative(info);
        if let Some(kind) = static_domain {
            self.intrinsic_static_domains.insert(declaration.clone(), kind);
        }
        if let Some(owner) = preserve_type_owner {
            self.try_register_intrinsic_type_owner(declaration, owner)
                .expect("preserved intrinsic type owner must remain uniquely registered");
        }
    }

    fn store_authoritative(&mut self, info: DeclarationTypeInfo) {
        debug_assert!(
            self.parent.as_ref().is_none_or(|p| !p.contains(&info.declaration))
                && self.frozen.as_ref().is_none_or(|entries| !entries.contains_key(&info.declaration)),
            "local mutation cannot overwrite canonical parent declaration: {:?}",
            info.declaration
        );
        self.intrinsic_static_domains.remove(&info.declaration);
        self.intrinsic_type_owners.remove(&info.declaration);
        if let Some(owner) = info.binding.runtime_owner {
            let type_owner = match owner {
                IntrinsicRuntimeOwner::Tuple => Some(IntrinsicTypeOwner::Tuple),
                IntrinsicRuntimeOwner::Record => Some(IntrinsicTypeOwner::Record),
                IntrinsicRuntimeOwner::Pack => None,
            };
            if let Some(type_owner) = type_owner {
                self.try_register_intrinsic_type_owner(info.declaration.clone(), type_owner)
                    .expect("runtime owner declaration must have unique intrinsic type ownership");
            }
        }
        self.module_declarations
            .entry(info.declaration.module.clone())
            .or_default()
            .insert(info.declaration.clone());
        self.entries.insert(info.declaration.clone(), info);
    }

    /// Registers an authored intrinsic facade against an existing compiler-owned kind.
    /// This deliberately does not create a type form or nominal static domain.
    pub fn register_intrinsic_static_domain(&mut self, declaration: DeclarationId, kind: KindId) {
        if let Some(owner) = IntrinsicTypeOwner::from_static_domain(kind) {
            self.try_register_intrinsic_type_owner(declaration.clone(), owner)
                .expect("static domain declaration must have unique intrinsic type ownership");
        }
        if let Some(set) = self.module_declarations.get_mut(&declaration.module) {
            set.remove(&declaration);
        }
        self.entries.remove(&declaration);
        self.intrinsic_static_domains.insert(declaration, kind);
    }

    /// Checks and registers a canonical declaration as the unique source owner
    /// of a Universe-declared intrinsic type-member family.
    pub fn try_register_intrinsic_type_owner(&mut self, declaration: DeclarationId, owner: IntrinsicTypeOwner) -> Result<(), IntrinsicOwnerRegistrationError> {
        validate_canonical_intrinsic_owner(&declaration, owner)?;
        validate_intrinsic_owner_uniqueness(self, &declaration, owner)?;
        if self.intrinsic_type_owner(&declaration) == Some(owner) {
            return Ok(());
        }
        self.intrinsic_type_owners.insert(declaration, owner);
        Ok(())
    }

    pub fn register_intrinsic_type_owner(&mut self, declaration: DeclarationId, owner: IntrinsicTypeOwner) {
        self.try_register_intrinsic_type_owner(declaration, owner)
            .expect("intrinsic type owner registration must preserve canonical uniqueness");
    }

    /// Records the explicit source phase contract of an ordinary algebraic
    /// declaration. Re-registration by the same owner replaces the prior
    /// generation's local projection.
    pub fn register_algebraic_static_capability(&mut self, declaration: DeclarationId, capability: crate::algebraic_semantics::AlgebraicStaticCapability) {
        self.algebraic_static_capabilities.insert(declaration, capability);
    }

    /// Returns `None` for non-algebraic declarations. This tri-state is
    /// intentional: primitive/native value classifiers such as `Int` remain
    /// governed by their own static contracts.
    pub fn algebraic_static_capability(&self, declaration: &DeclarationId) -> Option<crate::algebraic_semantics::AlgebraicStaticCapability> {
        self.algebraic_static_capabilities
            .get(declaration)
            .copied()
            .or_else(|| {
                self.frozen_algebraic_static_capabilities
                    .as_ref()
                    .and_then(|capabilities| capabilities.get(declaration))
                    .copied()
            })
            .or_else(|| self.parent.as_ref().and_then(|parent| parent.algebraic_static_capability(declaration)))
    }

    pub fn algebraic_static_capability_declarations(&self) -> impl Iterator<Item = &DeclarationId> {
        let mut tables = Vec::new();
        let mut current = Some(self);
        while let Some(table) = current {
            tables.push(table);
            current = table.parent.as_deref();
        }
        tables.into_iter().rev().flat_map(|table| {
            table
                .algebraic_static_capabilities
                .keys()
                .chain(table.frozen_algebraic_static_capabilities.iter().flat_map(move |capabilities| {
                    capabilities
                        .as_entries()
                        .iter()
                        .filter(move |(declaration, _)| !table.algebraic_static_capabilities.contains_key(declaration))
                        .map(|(declaration, _)| declaration)
                }))
        })
    }

    /// Installs an independently transported intrinsic static-domain
    /// projection on an imported immutable table. Unlike source registration,
    /// this does not infer or modify the separate intrinsic type-owner family.
    pub(crate) fn register_imported_intrinsic_static_domain(&mut self, declaration: DeclarationId, kind: KindId) {
        self.intrinsic_static_domains.insert(declaration, kind);
    }

    /// Registers an authored runtime facade against its existing platform owner.
    /// This association does not allocate a nominal data type or runtime class.
    /// Records only the declaration's semantic type-application behavior.
    pub fn register_intrinsic_semantic_form(&mut self, declaration: &DeclarationId, semantic_form: DeclarationSemanticForm) -> bool {
        let Some(info) = self.entries.get_mut(declaration) else {
            return false;
        };
        info.binding.semantic_form = semantic_form;
        self.intrinsic_static_domains.remove(declaration);
        true
    }

    /// Adds the existing runtime/native owner without changing semantic form.
    pub fn register_intrinsic_runtime_owner(&mut self, declaration: &DeclarationId, owner: IntrinsicRuntimeOwner) -> bool {
        let Some(info) = self.entries.get_mut(declaration) else {
            return false;
        };
        info.binding.runtime_owner = Some(owner);
        let type_owner = match owner {
            IntrinsicRuntimeOwner::Tuple => Some(IntrinsicTypeOwner::Tuple),
            IntrinsicRuntimeOwner::Record => Some(IntrinsicTypeOwner::Record),
            IntrinsicRuntimeOwner::Pack => None,
        };
        if let Some(type_owner) = type_owner {
            self.try_register_intrinsic_type_owner(declaration.clone(), type_owner)
                .expect("runtime owner declaration must have unique intrinsic type ownership");
        }
        true
    }

    pub fn intrinsic_runtime_owner(&self, declaration: &DeclarationId) -> Option<IntrinsicRuntimeOwner> {
        self.entries
            .get(declaration)
            .and_then(|info| info.binding.runtime_owner)
            .or_else(|| {
                self.frozen
                    .as_ref()
                    .and_then(|entries| entries.get(declaration))
                    .and_then(|info| info.binding.runtime_owner)
            })
            .or_else(|| self.parent.as_ref().and_then(|p| p.intrinsic_runtime_owner(declaration)))
    }

    pub fn intrinsic_runtime_declarations(&self) -> impl Iterator<Item = (&DeclarationId, IntrinsicRuntimeOwner)> {
        self.iter()
            .filter_map(|(declaration, info)| info.binding.runtime_owner.map(|owner| (declaration, owner)))
    }

    pub fn semantic_form(&self, declaration: &DeclarationId) -> Option<DeclarationSemanticForm> {
        self.entries
            .get(declaration)
            .map(|info| info.binding.semantic_form)
            .or_else(|| {
                self.frozen
                    .as_ref()
                    .and_then(|entries| entries.get(declaration))
                    .map(|info| info.binding.semantic_form)
            })
            .or_else(|| self.parent.as_ref().and_then(|p| p.semantic_form(declaration)))
    }

    pub fn intrinsic_type_owner(&self, declaration: &DeclarationId) -> Option<IntrinsicTypeOwner> {
        self.intrinsic_type_owners
            .get(declaration)
            .copied()
            .or_else(|| self.frozen_intrinsic_type_owners.as_ref().and_then(|owners| owners.get(declaration)).copied())
            .or_else(|| self.parent.as_ref().and_then(|p| p.intrinsic_type_owner(declaration)))
    }

    pub fn intrinsic_type_owner_declaration(&self, owner: IntrinsicTypeOwner) -> Option<DeclarationId> {
        self.intrinsic_type_owners
            .iter()
            .find_map(|(declaration, candidate)| (*candidate == owner).then(|| declaration.clone()))
            .or_else(|| {
                self.frozen_intrinsic_type_owners.as_ref().and_then(|owners| {
                    owners
                        .as_entries()
                        .iter()
                        .filter(|(declaration, _)| !self.intrinsic_type_owners.contains_key(declaration))
                        .find_map(|(declaration, candidate)| (*candidate == owner).then(|| declaration.clone()))
                })
            })
            .or_else(|| self.parent.as_ref().and_then(|p| p.intrinsic_type_owner_declaration(owner)))
    }

    pub fn intrinsic_type_owner_declarations(&self) -> impl Iterator<Item = &DeclarationId> {
        let mut tables = Vec::new();
        let mut curr = Some(self);
        while let Some(table) = curr {
            tables.push(table);
            curr = table.parent.as_deref();
        }
        tables.into_iter().rev().flat_map(|table| {
            table
                .intrinsic_type_owners
                .keys()
                .chain(table.frozen_intrinsic_type_owners.iter().flat_map(move |owners| {
                    owners
                        .as_entries()
                        .iter()
                        .filter(move |(declaration, _)| !table.intrinsic_type_owners.contains_key(declaration))
                        .map(|(declaration, _)| declaration)
                }))
        })
    }

    pub fn intrinsic_static_domain_kind(&self, declaration: &DeclarationId) -> Option<KindId> {
        self.intrinsic_static_domains
            .get(declaration)
            .copied()
            .or_else(|| {
                self.frozen_intrinsic_static_domains
                    .as_ref()
                    .and_then(|domains| domains.get(declaration))
                    .copied()
            })
            .or_else(|| self.parent.as_ref().and_then(|p| p.intrinsic_static_domain_kind(declaration)))
    }

    pub fn intrinsic_static_domain_declarations(&self) -> impl Iterator<Item = &DeclarationId> {
        let mut tables = Vec::new();
        let mut curr = Some(self);
        while let Some(t) = curr {
            tables.push(t);
            curr = t.parent.as_deref();
        }
        tables.into_iter().rev().flat_map(|table| {
            table
                .intrinsic_static_domains
                .keys()
                .chain(table.frozen_intrinsic_static_domains.iter().flat_map(move |domains| {
                    domains
                        .as_entries()
                        .iter()
                        .filter(move |(declaration, _)| !table.intrinsic_static_domains.contains_key(declaration))
                        .map(|(declaration, _)| declaration)
                }))
        })
    }

    pub fn is_intrinsic_static_domain(&self, declaration: &DeclarationId) -> bool {
        self.intrinsic_static_domains.contains_key(declaration)
            || self
                .frozen_intrinsic_static_domains
                .as_ref()
                .is_some_and(|domains| domains.contains_key(declaration))
            || self.parent.as_ref().is_some_and(|p| p.is_intrinsic_static_domain(declaration))
    }

    pub fn remove(&mut self, declaration: &DeclarationId) -> Option<DeclarationTypeInfo> {
        self.intrinsic_static_domains.remove(declaration);
        self.intrinsic_type_owners.remove(declaration);
        self.algebraic_static_capabilities.remove(declaration);
        if let Some(set) = self.module_declarations.get_mut(&declaration.module) {
            set.remove(declaration);
        }
        self.entries.remove(declaration)
    }

    pub fn get(&self, declaration: &DeclarationId) -> Option<&DeclarationTypeInfo> {
        self.entries
            .get(declaration)
            .or_else(|| self.frozen.as_ref().and_then(|entries| entries.get(declaration)))
            .or_else(|| self.parent.as_ref().and_then(|p| p.get(declaration)))
    }

    pub fn contains(&self, declaration: &DeclarationId) -> bool {
        self.entries.contains_key(declaration)
            || self.frozen.as_ref().is_some_and(|entries| entries.contains_key(declaration))
            || self.parent.as_ref().is_some_and(|p| p.contains(declaration))
    }

    pub fn form(&self, declaration: &DeclarationId) -> Option<TypeId> {
        self.get(declaration).map(|info| info.form)
    }

    /// Returns the proper runtime class projection used by native surface import.
    /// Source type formation may use the same declaration's structural form.
    pub fn runtime_form(&self, store: &mut TypeStore, declaration: &DeclarationId) -> Option<TypeId> {
        self.get(declaration)?;
        self.intrinsic_runtime_owner(declaration)
            .map(|_| store.nominal_type(declaration.clone()))
            .or_else(|| self.form(declaration))
    }

    pub fn class_object_type(&self, declaration: &DeclarationId) -> Option<TypeId> {
        self.get(declaration).and_then(|info| info.class_object_type)
    }

    pub fn kind(&self, declaration: &DeclarationId) -> Option<KindId> {
        self.get(declaration).map(|info| info.kind)
    }

    pub fn generic_signature(&self, declaration: &DeclarationId) -> Option<&GenericSignature> {
        self.get(declaration).and_then(|info| info.generic_signature.as_ref())
    }

    pub fn generic_binder_header(&self, declaration: &DeclarationId) -> Option<&GenericBinderHeader> {
        self.get(declaration).and_then(|info| info.generic_binder_header.as_ref())
    }

    pub fn supertype_template(&self, declaration: &DeclarationId) -> Option<&GenericSupertypeTemplate> {
        self.get(declaration).and_then(|info| info.supertype_template.as_ref())
    }

    /// Iterates declarations belonging to the specified module without full-table scanning.
    pub fn iter_module<'a>(&'a self, module: &'a ModuleId) -> Box<dyn Iterator<Item = (&'a DeclarationId, &'a DeclarationTypeInfo)> + 'a> {
        let frozen_iter = self
            .frozen
            .iter()
            .flat_map(|entries| entries.iter())
            .filter(move |(id, _)| &id.module == module);
        let map_iter = self
            .module_declarations
            .get(module)
            .into_iter()
            .flat_map(move |ids| ids.iter().filter_map(move |id| self.entries.get(id).map(|info| (id, info))));
        let local_iter = frozen_iter.chain(map_iter);
        match &self.parent {
            Some(parent) => Box::new(parent.iter_module(module).chain(local_iter)),
            None => Box::new(local_iter),
        }
    }

    /// Iterates only the intrinsic runtime declarations belonging to the specified module.
    pub fn intrinsic_runtime_declarations_in_module<'a>(
        &'a self,
        module: &'a ModuleId,
    ) -> Box<dyn Iterator<Item = (&'a DeclarationId, IntrinsicRuntimeOwner)> + 'a> {
        Box::new(
            self.iter_module(module)
                .filter_map(|(id, info)| info.binding.runtime_owner.map(|owner| (id, owner))),
        )
    }

    /// Iterates only local overlay declarations (excluding parent entries).
    pub fn iter_local(&self) -> impl Iterator<Item = (&DeclarationId, &DeclarationTypeInfo)> {
        self.frozen.iter().flat_map(|entries| entries.iter()).chain(self.entries.iter())
    }

    /// Iterates over all declarations across parent authority and local overlay.
    pub fn iter(&self) -> impl Iterator<Item = (&DeclarationId, &DeclarationTypeInfo)> {
        let mut tables = Vec::new();
        let mut curr = Some(self);
        while let Some(t) = curr {
            tables.push(t);
            curr = t.parent.as_deref();
        }
        tables.into_iter().rev().flat_map(|table| table.iter_local())
    }
}

const INTRINSIC_TYPE_OWNER_VARIANT_COUNT: usize = 9;

const fn intrinsic_type_owner_slot(owner: IntrinsicTypeOwner) -> usize {
    match owner {
        IntrinsicTypeOwner::Tuple => 0,
        IntrinsicTypeOwner::Record => 1,
        IntrinsicTypeOwner::TypePack => 2,
        IntrinsicTypeOwner::LabeledTypePack => 3,
        IntrinsicTypeOwner::CompleteTypePack => 4,
        IntrinsicTypeOwner::RecordRow => 5,
        IntrinsicTypeOwner::UnorderedShape => 6,
        IntrinsicTypeOwner::Behavioral => 7,
        IntrinsicTypeOwner::Protocol => 8,
    }
}

fn validate_canonical_intrinsic_owner(declaration: &DeclarationId, owner: IntrinsicTypeOwner) -> Result<(), IntrinsicOwnerRegistrationError> {
    if !owner.is_universe_declared() {
        return Err(IntrinsicOwnerRegistrationError::DerivedOwnerCannotBeSourceRegistered { owner });
    }
    let Some(expected) = crate::types::type_member::canonical_structural_owner_declaration(owner) else {
        return Err(IntrinsicOwnerRegistrationError::DerivedOwnerCannotBeSourceRegistered { owner });
    };
    if declaration != &expected {
        return Err(IntrinsicOwnerRegistrationError::NonCanonicalOwner {
            owner,
            expected,
            actual: declaration.clone(),
        });
    }
    Ok(())
}

fn build_frozen_intrinsic_static_domains(
    mut static_domains: Vec<(DeclarationId, KindId)>,
    allocations: &mut AllocationBudget,
) -> Result<Option<Arc<BudgetedSortedMap<DeclarationId, KindId>>>, FrozenDeclarationTypeTableError> {
    if static_domains.is_empty() {
        return Ok(None);
    }
    static_domains.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    let static_domains = BudgetedSortedMap::from_sorted_entries(static_domains).map_err(|error| match error {
        SortedMapEntriesError::DuplicateKey => FrozenDeclarationTypeTableError::DuplicateIntrinsicStaticDomain,
        SortedMapEntriesError::OutOfOrder => unreachable!("entries were sorted before frozen construction"),
    })?;
    Ok(Some(allocations.arc(static_domains).map_err(FrozenDeclarationTypeTableError::Allocation)?))
}

fn build_frozen_algebraic_static_capabilities(
    mut capabilities: Vec<(DeclarationId, crate::algebraic_semantics::AlgebraicStaticCapability)>,
    allocations: &mut AllocationBudget,
) -> Result<Option<Arc<BudgetedSortedMap<DeclarationId, crate::algebraic_semantics::AlgebraicStaticCapability>>>, FrozenDeclarationTypeTableError> {
    if capabilities.is_empty() {
        return Ok(None);
    }
    capabilities.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    let capabilities = BudgetedSortedMap::from_sorted_entries(capabilities).map_err(|error| match error {
        SortedMapEntriesError::DuplicateKey => FrozenDeclarationTypeTableError::DuplicateAlgebraicStaticCapability,
        SortedMapEntriesError::OutOfOrder => unreachable!("entries were sorted before frozen construction"),
    })?;
    Ok(Some(allocations.arc(capabilities).map_err(FrozenDeclarationTypeTableError::Allocation)?))
}

fn build_frozen_intrinsic_type_owners(
    mut type_owners: Vec<(DeclarationId, IntrinsicTypeOwner)>,
    allocations: &mut AllocationBudget,
) -> Result<Option<Arc<BudgetedSortedMap<DeclarationId, IntrinsicTypeOwner>>>, FrozenDeclarationTypeTableError> {
    if type_owners.is_empty() {
        return Ok(None);
    }
    type_owners.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    let type_owners = BudgetedSortedMap::from_sorted_entries(type_owners).map_err(|error| match error {
        SortedMapEntriesError::DuplicateKey => FrozenDeclarationTypeTableError::DuplicateIntrinsicTypeOwner,
        SortedMapEntriesError::OutOfOrder => unreachable!("entries were sorted before frozen construction"),
    })?;
    Ok(Some(allocations.arc(type_owners).map_err(FrozenDeclarationTypeTableError::Allocation)?))
}

fn validate_intrinsic_owner_uniqueness(
    table: &DeclarationTypeTable,
    declaration: &DeclarationId,
    owner: IntrinsicTypeOwner,
) -> Result<(), IntrinsicOwnerRegistrationError> {
    if let Some(existing_owner) = table.intrinsic_type_owner(declaration)
        && existing_owner != owner
    {
        return Err(IntrinsicOwnerRegistrationError::ConflictingDeclaration {
            declaration: declaration.clone(),
            existing: existing_owner,
            requested: owner,
        });
    }
    if let Some(existing_decl) = table.intrinsic_type_owner_declaration(owner)
        && &existing_decl != declaration
    {
        return Err(IntrinsicOwnerRegistrationError::ConflictingOwner {
            owner,
            existing: existing_decl,
            requested: declaration.clone(),
        });
    }
    Ok(())
}

fn validate_frozen_owner_entry<'a>(
    table: &DeclarationTypeTable,
    seen_owners: &mut [Option<&'a DeclarationId>; INTRINSIC_TYPE_OWNER_VARIANT_COUNT],
    declaration: &'a DeclarationId,
    owner: IntrinsicTypeOwner,
) -> Result<(), FrozenDeclarationTypeTableError> {
    validate_canonical_intrinsic_owner(declaration, owner).map_err(FrozenDeclarationTypeTableError::ConflictingIntrinsicTypeOwner)?;
    let slot = &mut seen_owners[intrinsic_type_owner_slot(owner)];
    if let Some(existing_decl) = *slot {
        if existing_decl != declaration {
            return Err(FrozenDeclarationTypeTableError::ConflictingIntrinsicTypeOwner(
                IntrinsicOwnerRegistrationError::ConflictingOwner {
                    owner,
                    existing: existing_decl.clone(),
                    requested: declaration.clone(),
                },
            ));
        }
    } else {
        *slot = Some(declaration);
    }
    validate_intrinsic_owner_uniqueness(table, declaration, owner).map_err(FrozenDeclarationTypeTableError::ConflictingIntrinsicTypeOwner)
}

fn validate_frozen_intrinsic_authority(
    table: &DeclarationTypeTable,
    frozen_domains: Option<&BudgetedSortedMap<DeclarationId, KindId>>,
    frozen_owners: Option<&BudgetedSortedMap<DeclarationId, IntrinsicTypeOwner>>,
) -> Result<(), FrozenDeclarationTypeTableError> {
    let mut seen_owners: [Option<&DeclarationId>; INTRINSIC_TYPE_OWNER_VARIANT_COUNT] = [None; INTRINSIC_TYPE_OWNER_VARIANT_COUNT];
    if let Some(domains) = frozen_domains {
        for (declaration, kind) in domains.as_entries() {
            if let Some(owner) = IntrinsicTypeOwner::from_static_domain(*kind) {
                validate_frozen_owner_entry(table, &mut seen_owners, declaration, owner)?;
            }
        }
    }
    if let Some(owners) = frozen_owners {
        for (declaration, owner) in owners.as_entries() {
            validate_frozen_owner_entry(table, &mut seen_owners, declaration, *owner)?;
        }
    }
    Ok(())
}

/// Helper function to lower a `KindSpec` into a canonical `KindId` and optional value classifier.
pub fn lower_kind_spec_with_classifier(store: &mut TypeStore, spec: &KindSpec) -> (KindId, Option<TypeId>) {
    match spec {
        KindSpec::Type => (KindId::TYPE, None),
        KindSpec::StaticDomain { form } => match form {
            telos_native_meta::types::TypeExprSpec::Universe(telos_native_meta::universe::UniverseKey::Int) => {
                let int = crate::core_surface::universe_declaration(telos_native_meta::universe::UniverseKey::Int);
                (KindId::TYPE, Some(store.nominal(int)))
            }
            _ => panic!("unsupported native static-domain metadata: {form:?}"),
        },
        KindSpec::Arrow { parameters, result } => {
            let param_classifiers: Vec<crate::types::kind::ParameterClassifier> = parameters
                .iter()
                .map(|p| {
                    let (kind, value_classifier) = lower_kind_spec_with_classifier(store, p);
                    let classifier = value_classifier.unwrap_or_else(|| store.classifier_of_kind(kind));
                    crate::types::kind::ParameterClassifier::single(classifier)
                })
                .collect();
            let (res_kind, res_classifier) = lower_kind_spec_with_classifier(store, result);
            let result_classifier = res_classifier.unwrap_or_else(|| store.classifier_of_kind(res_kind));
            (store.arrow_kind(param_classifiers.into_boxed_slice(), result_classifier), None)
        }
    }
}

/// Helper function to lower a `KindSpec` into a canonical `KindId`.
pub fn lower_kind_spec(store: &mut TypeStore, spec: &KindSpec) -> KindId {
    lower_kind_spec_with_classifier(store, spec).0
}

fn source_module_id(path: &[&str]) -> ModuleId {
    let components = path
        .iter()
        .map(|component| ModuleComponent::from_identifier(component).expect("canonical Universe component"))
        .collect::<Vec<_>>();
    ModuleId::universe(ModulePath::from_components(components))
}

thread_local! {
    /// Nominal declarations visible to bootstrap generic-parameter classifiers.
    static BOOTSTRAP_VALUE_DOMAINS: std::cell::RefCell<std::collections::HashMap<String, DeclarationId>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// Pack kind of a rest generic parameter; the annotation classifies each member.
pub(crate) fn rest_parameter_pack_kind(mode: ExpansionMode) -> KindId {
    GenericParameterMode::from_expansion(Some(mode)).default_aggregate_kind()
}

fn source_parameter_kind(store: &mut TypeStore, parameter: &GenericParameterSyntax) -> (KindId, Option<TypeId>) {
    if let Some(syntax) = parameter.kind.as_ref() {
        // `*Ps: C`, `**Ls: C`, `***Cs: C`: `C` classifies each member, not the pack.
        let pack_kind = parameter.mode.map(rest_parameter_pack_kind);
        if let telos_ast::ast::ClassifierSyntax::Form(form) = syntax
            && let telos_ast::ast::TypeAnnotationExpr::Reference(reference) = &form.expr
            && reference.members.is_empty()
            && !matches!(
                reference.root.as_str(),
                "Type" | "RecordRow" | "RecordFields" | "SelectorRow" | "TypePack" | "LabeledTypePack" | "CompleteTypePack"
            )
        {
            // Value-typed generic parameters (`N: Int`, `Sel: Selector`, `K: Kind`).
            // Bootstrap has no declaration resolver, so names resolve against the
            // nominal declarations collected from canonical Universe source. Names
            // that are not nominal (aliases such as `FieldKey`) are classified by
            // `Any`; full resolution happens in ordinary contextual elaboration.
            let declaration = BOOTSTRAP_VALUE_DOMAINS.with(|names| names.borrow().get(reference.root.as_str()).cloned());
            let classifier = match declaration {
                Some(declaration) => store.nominal(declaration),
                None => store.any(),
            };
            return (pack_kind.unwrap_or(KindId::TYPE), Some(classifier));
        }
        match resolve_kind_syntax(store, syntax) {
            KindResolution::Ready(kind) if pack_kind.is_some() && kind == KindId::TYPE => return (pack_kind.unwrap(), None),
            KindResolution::Ready(kind) if pack_kind.is_some() => panic!(
                "canonical Universe rest parameter {} annotates members with a non-Type kind {kind:?}",
                parameter.name
            ),
            KindResolution::Ready(kind) => return (kind, None),
            other => panic!(
                "canonical Universe generic parameter {} has non-ready kind during bootstrap: {other:?}",
                parameter.name
            ),
        }
    }
    let kind = GenericParameterMode::from_expansion(parameter.mode).default_aggregate_kind();
    (kind, None)
}

/// Resolve bootstrap header kind facts independently of applicability constraints.
fn source_parameter_contracts(
    store: &mut TypeStore,
    parameters: &[GenericParameterSyntax],
    where_clause: Option<&WhereClauseSyntax>,
) -> Vec<(KindId, Option<TypeId>, GenericParameterMode)> {
    let mut facts = HashMap::new();
    if let Some(clause) = where_clause {
        for constraint in &clause.constraints {
            let GenericConstraintSyntax::KindFact { subject, kind, .. } = constraint else {
                continue;
            };
            let parameter = parameters
                .iter()
                .find(|p| p.name == *subject)
                .unwrap_or_else(|| panic!("canonical Universe kind fact names unknown parameter {subject}"));
            // A where classifier describes the whole parameter, not an element.
            let mut classifier = parameter.clone();
            classifier.mode = None;
            classifier.kind = Some(kind.clone());
            let resolved = source_parameter_kind(store, &classifier);
            if let Some(previous) = facts.insert(subject.as_str(), resolved) {
                assert_eq!(previous, resolved, "conflicting canonical Universe kind facts for {subject}");
            }
        }
    }

    parameters
        .iter()
        .map(|parameter| {
            let mode = GenericParameterMode::from_expansion(parameter.mode);
            let (mut kind, mut value_classifier) = source_parameter_kind(store, parameter);
            if let Some(&(explicit_kind, explicit_value)) = facts.get(parameter.name.as_str()) {
                if mode == GenericParameterMode::Single {
                    if parameter.kind.is_some() {
                        assert_eq!(
                            (kind, value_classifier),
                            (explicit_kind, explicit_value),
                            "conflicting canonical Universe binder and where classifier for {}",
                            parameter.name
                        );
                    }
                    kind = explicit_kind;
                    value_classifier = explicit_value;
                } else {
                    assert!(
                        explicit_value.is_none(),
                        "canonical Universe rest parameter {} requires an aggregate kind fact, not a value type",
                        parameter.name
                    );
                    kind = explicit_kind;
                }
            }
            assert!(
                crate::types::parameter::expansion_mode_accepts_kind(mode, kind),
                "canonical Universe binder {} has an incompatible aggregate kind {kind:?}",
                parameter.name
            );
            (kind, value_classifier, mode)
        })
        .collect()
}

fn insert_source_nominal(
    table: &mut DeclarationTypeTable,
    store: &mut TypeStore,
    declaration: DeclarationId,
    parameters: &[GenericParameterSyntax],
    where_clause: Option<&WhereClauseSyntax>,
) {
    let class_object_type = Some(store.class_object_type(declaration.clone()));
    insert_source_nominal_with_result_kind(table, store, declaration, parameters, where_clause, KindId::TYPE, class_object_type);
}

fn insert_source_classless_intrinsic_type(
    table: &mut DeclarationTypeTable,
    store: &mut TypeStore,
    declaration: DeclarationId,
    parameters: &[GenericParameterSyntax],
    where_clause: Option<&WhereClauseSyntax>,
    result_kind: KindId,
) {
    insert_source_nominal_with_result_kind(table, store, declaration, parameters, where_clause, result_kind, None);
}

fn insert_source_nominal_with_result_kind(
    table: &mut DeclarationTypeTable,
    store: &mut TypeStore,
    declaration: DeclarationId,
    parameters: &[GenericParameterSyntax],
    where_clause: Option<&WhereClauseSyntax>,
    result_kind: KindId,
    class_object_type: Option<TypeId>,
) {
    let mut parameter_ids = Vec::with_capacity(parameters.len());

    let mut parameter_modes = Vec::with_capacity(parameters.len());
    let contracts = source_parameter_contracts(store, parameters, where_clause);
    for (index, (parameter, (kind, value_classifier, mode))) in parameters.iter().zip(contracts).enumerate() {
        let parameter_id = store.intern_type_parameter(
            TypeParameterData::new(TypeParameterOwner::Declaration(declaration.clone()), index as u32, parameter.name.clone(), kind)
                .with_optional_value_classifier(value_classifier)
                .with_mode(mode),
        );
        parameter_ids.push(parameter_id);
        parameter_modes.push(mode);
    }

    let (form, kind, generic_signature) = if parameter_ids.is_empty() {
        (store.nominal_form(declaration.clone(), result_kind), result_kind, None)
    } else {
        let kind = store.arrow_kind_for_parameters(&parameter_ids, result_kind);
        let form = store.nominal_form(declaration.clone(), kind);
        let signature = GenericSignature::new(TypeParameterOwner::Declaration(declaration.clone()), parameter_ids.into_boxed_slice())
            .with_parameter_modes(parameter_modes.into_boxed_slice());
        (form, kind, Some(signature))
    };

    table.replace_authoritative(DeclarationTypeInfo {
        class_object_type,
        declaration,
        form,
        kind,
        binding: DeclarationTypeBinding::ordinary(),
        generic_binder_header: generic_signature
            .as_ref()
            .map(|signature| GenericBinderHeader::from_signature(store, signature)),
        generic_signature,
        supertype_template: None,
    });
}

fn source_declaration_identity(module: &ModuleId, name: &str, universe_resolver: &dyn Fn(UniverseKey) -> DeclarationId) -> DeclarationId {
    if let Some(key) = UniverseKey::from_name(name) {
        if source_module_id(key.source_path()) == *module {
            return universe_resolver(key);
        }
    }
    DeclarationId::new(module.clone(), name.into())
}

/// Bootstraps canonical declaration type forms from authoritative Universe source.
///
/// Source owns declaration existence and generic shape. `universe_resolver` remains
/// an identity-injection seam for isolated tests; production passes the canonical
/// source-aware resolver. Native metadata is attachment/conformance data only.
pub fn bootstrap_universe_declarations(store: &mut TypeStore, universe_resolver: &dyn Fn(UniverseKey) -> DeclarationId) -> DeclarationTypeTable {
    bootstrap_universe_declarations_with_provider(store, universe_resolver, &UniverseSourceProvider::new())
}

/// Bootstraps canonical declaration type forms from authoritative Universe source using the provided provider.
pub fn bootstrap_universe_declarations_with_provider(
    store: &mut TypeStore,
    universe_resolver: &dyn Fn(UniverseKey) -> DeclarationId,
    provider: &UniverseSourceProvider,
) -> DeclarationTypeTable {
    let mut table = DeclarationTypeTable::new();
    let mut source_nominals = HashSet::<(ModuleId, String)>::new();

    let mut value_domains = std::collections::HashMap::<String, DeclarationId>::new();
    for node in provider.nodes() {
        let module = source_module_id(node.path);
        let parsed = provider
            .load_parsed(&module)
            .unwrap_or_else(|error| panic!("failed to load canonical Universe source module {module}: {error}"));
        for statement in &parsed.program.statements {
            let name = match statement {
                Statement::Class(class_def) => &class_def.name,
                Statement::Data(data_def) => &data_def.name,
                _ => continue,
            };
            value_domains
                .entry(name.clone())
                .or_insert_with(|| source_declaration_identity(&module, name, universe_resolver));
        }
    }
    BOOTSTRAP_VALUE_DOMAINS.with(|names| *names.borrow_mut() = value_domains);

    for node in provider.nodes() {
        let module = source_module_id(node.path);
        let parsed = provider
            .load_parsed(&module)
            .unwrap_or_else(|error| panic!("failed to load canonical Universe source module {module}: {error}"));

        for statement in &parsed.program.statements {
            match statement {
                Statement::Class(class_def) => {
                    source_nominals.insert((module.clone(), class_def.name.clone()));
                    let declaration = source_declaration_identity(&module, &class_def.name, universe_resolver);
                    insert_source_nominal(
                        &mut table,
                        store,
                        declaration.clone(),
                        &class_def.generic_parameters,
                        class_def.where_clause.as_ref(),
                    );
                    if let Some(binding) = intrinsic_binding_for_source(&module, &class_def.name) {
                        table.register_intrinsic_semantic_form(&declaration, binding.semantic_form);
                        if let Some(owner) = binding.runtime_owner {
                            table.register_intrinsic_runtime_owner(&declaration, owner);
                        }
                    }
                    let domain_ids = crate::core_surface::StructuralDomainUniverseIds::canonical();
                    if module == domain_ids.tuple.module && class_def.name == domain_ids.tuple.name.as_ref() {
                        table.register_intrinsic_type_owner(declaration.clone(), IntrinsicTypeOwner::Tuple);
                    } else if module == domain_ids.record.module && class_def.name == domain_ids.record.name.as_ref() {
                        table.register_intrinsic_type_owner(declaration.clone(), IntrinsicTypeOwner::Record);
                    }
                }
                Statement::Data(data_def) => {
                    let declaration = source_declaration_identity(&module, &data_def.name, universe_resolver);
                    if !data_def.domain_facade {
                        table.register_algebraic_static_capability(
                            declaration.clone(),
                            if data_def.is_const {
                                crate::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst
                            } else {
                                crate::algebraic_semantics::AlgebraicStaticCapability::RuntimeOnly
                            },
                        );
                    }
                    if data_def.implementation == telos_common::modifier::ImplementationKind::Intrinsic {
                        if data_def.domain_facade {
                            if let Some(kind) = intrinsic_static_facade_kind(&module, &data_def.name) {
                                table.register_intrinsic_static_domain(declaration, kind);
                            }
                        } else if let Some(binding) = intrinsic_binding_for_source(&module, &data_def.name) {
                            source_nominals.insert((module.clone(), data_def.name.clone()));
                            insert_source_nominal(
                                &mut table,
                                store,
                                declaration.clone(),
                                &data_def.generic_parameters,
                                data_def.where_clause.as_ref(),
                            );
                            let semantic_registered = table.register_intrinsic_semantic_form(&declaration, binding.semantic_form);
                            let owner_registered = binding
                                .runtime_owner
                                .is_some_and(|owner| table.register_intrinsic_runtime_owner(&declaration, owner));
                            debug_assert!(semantic_registered && owner_registered, "intrinsic data shell projections were just registered");
                        } else {
                            source_nominals.insert((module.clone(), data_def.name.clone()));
                            insert_source_nominal(
                                &mut table,
                                store,
                                declaration.clone(),
                                &data_def.generic_parameters,
                                data_def.where_clause.as_ref(),
                            );
                            let structural_module = source_module_id(&["reflect", "structural"]);
                            if module.eq(&structural_module) && data_def.name == "UnorderedShape" {
                                table.register_intrinsic_type_owner(declaration.clone(), IntrinsicTypeOwner::UnorderedShape);
                            }
                        }
                        continue;
                    }
                    source_nominals.insert((module.clone(), data_def.name.clone()));
                    insert_source_nominal(&mut table, store, declaration, &data_def.generic_parameters, data_def.where_clause.as_ref());
                }
                Statement::TypeDefinition(type_def) if matches!(type_def.body, telos_ast::ast::StaticDefinitionBody::Intrinsic { .. }) => {
                    let declaration = source_declaration_identity(&module, &type_def.name, universe_resolver);
                    let result_kind = type_def
                        .result_domain
                        .as_ref()
                        .map_or(KindId::TYPE, |syntax| match resolve_kind_syntax(store, syntax) {
                            KindResolution::Ready(kind) => kind,
                            other => panic!(
                                "canonical Universe intrinsic type {} has non-ready result kind during bootstrap: {other:?}",
                                type_def.name
                            ),
                        });
                    insert_source_classless_intrinsic_type(
                        &mut table,
                        store,
                        declaration,
                        &type_def.generic_parameters(),
                        type_def.where_clause.as_ref(),
                        result_kind,
                    );
                }
                _ => {}
            }
        }
    }

    // Ordinary native rows must attach to real source declarations. Runtime-support
    // rows may be source-less; when a real declaration exists (for example Unit),
    // the source scan above still creates its semantic shell.
    for binding in UNIVERSE_BINDINGS {
        if binding.kind == UniverseBindingKind::Class {
            let source_owner = source_module_id(binding.key.source_path());
            assert!(
                source_nominals.contains(&(source_owner.clone(), binding.key.name().to_string()))
                    || table.intrinsic_runtime_owner(&universe_resolver(binding.key)).is_some(),
                "ordinary native Universe binding {:?} has no canonical source declaration at {}::{}",
                binding.key,
                source_owner,
                binding.key.name()
            );
        }
    }

    table
}

pub(crate) fn intrinsic_binding_for_source(module: &ModuleId, name: &str) -> Option<DeclarationTypeBinding> {
    let ids = crate::core_surface::StructuralDomainUniverseIds::canonical();
    match (module, name) {
        (module, "Tuple") if module == &ids.tuple.module => Some(DeclarationTypeBinding {
            semantic_form: DeclarationSemanticForm::Intrinsic(IntrinsicTypeApplication::Tuple),
            runtime_owner: Some(IntrinsicRuntimeOwner::Tuple),
        }),
        (module, "Record") if module == &ids.record.module => Some(DeclarationTypeBinding {
            semantic_form: DeclarationSemanticForm::Intrinsic(IntrinsicTypeApplication::Record),
            runtime_owner: Some(IntrinsicRuntimeOwner::Record),
        }),
        (module, "Pack") if module == &ids.pack.module => Some(DeclarationTypeBinding {
            semantic_form: DeclarationSemanticForm::Intrinsic(IntrinsicTypeApplication::Pack),
            runtime_owner: Some(IntrinsicRuntimeOwner::Pack),
        }),
        _ => None,
    }
}

fn intrinsic_static_facade_kind(module: &ModuleId, name: &str) -> Option<KindId> {
    let ids = crate::core_surface::StructuralDomainUniverseIds::canonical();
    if module == &ids.type_pack.module && name == ids.type_pack.name.as_ref() {
        Some(KindId::TYPE_PACK)
    } else if module == &ids.labeled_type_pack.module && name == ids.labeled_type_pack.name.as_ref() {
        Some(KindId::LABELED_TYPE_PACK)
    } else if module == &ids.complete_type_pack.module && name == ids.complete_type_pack.name.as_ref() {
        Some(KindId::COMPLETE_TYPE_PACK)
    } else if module == &ids.record_fields.module && name == ids.record_fields.name.as_ref() {
        Some(KindId::RECORD_ROW)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bootstrap_kind_fact_overrides_compatibility_default_before_interning() {
        use telos_ast::ast::{ClassifierSyntax, VarianceSyntax};
        use telos_common::range::SourceRange;

        let mut store = TypeStore::new();
        let mut table = DeclarationTypeTable::new();
        let declaration = DeclarationId::new(ModuleId::universe_root(), "RowBootstrapProbe".into());
        let range = SourceRange { start: 0, end: 1 };
        let parameters = [GenericParameterSyntax {
            mode: Some(ExpansionMode::Labeled),
            mode_range: Some(range),
            variance: VarianceSyntax::Invariant,
            name: "Ps".into(),
            name_range: range,
            kind: Some(ClassifierSyntax::named("Type", range)),
            bounds: Vec::new(),
            range,
        }];
        let where_clause = WhereClauseSyntax {
            constraints: vec![GenericConstraintSyntax::KindFact {
                subject: "Ps".into(),
                subject_range: range,
                kind: ClassifierSyntax::named("RecordFields", range),
                range,
            }],
            range,
        };

        assert_eq!(
            source_parameter_contracts(&mut store, &parameters, None),
            vec![(KindId::LABELED_TYPE_PACK, None, GenericParameterMode::LabeledPack)]
        );
        assert_eq!(
            source_parameter_contracts(&mut store, &parameters, Some(&where_clause)),
            vec![(KindId::RECORD_ROW, None, GenericParameterMode::LabeledPack)]
        );
        insert_source_nominal(&mut table, &mut store, declaration.clone(), &parameters, Some(&where_clause));
        let header = table.get(&declaration).unwrap().generic_binder_header.as_ref().unwrap();
        assert_eq!(header.parameter_kinds.as_ref(), &[KindId::RECORD_ROW]);
        assert_eq!(header.parameter_modes.as_ref(), &[GenericParameterMode::LabeledPack]);
        assert_eq!(store.type_parameter(header.parameters[0]).kind, KindId::RECORD_ROW);
    }

    #[test]
    fn frozen_intrinsic_owner_conflict_is_rejected() {
        let mut table = DeclarationTypeTable::new();
        let mut allocations = AllocationBudget::new(64 * 1024);
        let tuple_mod = source_module_id(&["tuple"]);
        let obsolete_mod = source_module_id(&["collection", "tuple"]);
        let canonical = DeclarationId::new(tuple_mod, "CompleteTypePack".into());
        let obsolete = DeclarationId::new(obsolete_mod, "CompleteTypePack".into());

        let result = table.install_frozen_intrinsic_authority_with_allocation_budget(
            vec![],
            vec![
                (canonical.clone(), IntrinsicTypeOwner::CompleteTypePack),
                (obsolete.clone(), IntrinsicTypeOwner::CompleteTypePack),
            ],
            &mut allocations,
        );
        assert!(matches!(
            result,
            Err(FrozenDeclarationTypeTableError::ConflictingIntrinsicTypeOwner(
                IntrinsicOwnerRegistrationError::NonCanonicalOwner {
                    owner: IntrinsicTypeOwner::CompleteTypePack,
                    expected,
                    actual,
                }
            )) if expected == canonical && actual == obsolete
        ));
        assert_eq!(table.intrinsic_type_owner(&canonical), None);
        assert_eq!(table.intrinsic_type_owner_declaration(IntrinsicTypeOwner::CompleteTypePack), None);
    }

    #[test]
    fn frozen_derived_intrinsic_owner_is_rejected() {
        let mut table = DeclarationTypeTable::new();
        let mut allocations = AllocationBudget::new(64 * 1024);
        let decl = DeclarationId::new(ModuleId::universe_root(), "Behavioral".into());

        let result = table.install_frozen_intrinsic_authority_with_allocation_budget(vec![], vec![(decl, IntrinsicTypeOwner::Behavioral)], &mut allocations);
        assert!(matches!(
            result,
            Err(FrozenDeclarationTypeTableError::ConflictingIntrinsicTypeOwner(
                IntrinsicOwnerRegistrationError::DerivedOwnerCannotBeSourceRegistered {
                    owner: IntrinsicTypeOwner::Behavioral,
                }
            ))
        ));
    }

    #[test]
    fn canonical_intrinsic_owner_registration_rejects_wrong_source_declaration() {
        let mut table = DeclarationTypeTable::new();
        let expected =
            crate::types::type_member::canonical_structural_owner_declaration(IntrinsicTypeOwner::Record).expect("Record has a canonical owner declaration");
        let wrong = DeclarationId::new(ModuleId::universe_root(), "ForgedRecord".into());

        let result = table.try_register_intrinsic_type_owner(wrong.clone(), IntrinsicTypeOwner::Record);
        assert_eq!(
            result,
            Err(IntrinsicOwnerRegistrationError::NonCanonicalOwner {
                owner: IntrinsicTypeOwner::Record,
                expected,
                actual: wrong.clone(),
            })
        );
        assert_eq!(table.intrinsic_type_owner(&wrong), None);
        assert_eq!(table.intrinsic_type_owner_declaration(IntrinsicTypeOwner::Record), None);
    }

    #[test]
    fn frozen_intrinsic_authority_install_is_transactional_and_one_shot() {
        let mut table = DeclarationTypeTable::new();
        let mut allocations = AllocationBudget::new(64 * 1024);
        let domain_decl = crate::core_surface::StructuralDomainUniverseIds::canonical().type_pack.clone();
        let wrong_record = DeclarationId::new(ModuleId::universe_root(), "ForgedRecord".into());
        let expected_record =
            crate::types::type_member::canonical_structural_owner_declaration(IntrinsicTypeOwner::Record).expect("Record has a canonical owner declaration");

        let failed = table.install_frozen_intrinsic_authority_with_allocation_budget(
            vec![(domain_decl.clone(), KindId::TYPE_PACK)],
            vec![(wrong_record.clone(), IntrinsicTypeOwner::Record)],
            &mut allocations,
        );
        assert!(matches!(
            failed,
            Err(FrozenDeclarationTypeTableError::ConflictingIntrinsicTypeOwner(
                IntrinsicOwnerRegistrationError::NonCanonicalOwner {
                    owner: IntrinsicTypeOwner::Record,
                    expected,
                    actual,
                }
            )) if expected == expected_record && actual == wrong_record
        ));
        assert_eq!(table.intrinsic_static_domain_kind(&domain_decl), None);
        assert_eq!(table.intrinsic_type_owner(&wrong_record), None);
        assert_eq!(table.intrinsic_type_owner_declaration(IntrinsicTypeOwner::Record), None);

        table
            .install_frozen_intrinsic_authority_with_allocation_budget(
                vec![(domain_decl.clone(), KindId::TYPE_PACK)],
                vec![(expected_record.clone(), IntrinsicTypeOwner::Record)],
                &mut allocations,
            )
            .expect("valid frozen install must succeed after failed transactional attempt");
        assert_eq!(table.intrinsic_static_domain_kind(&domain_decl), Some(KindId::TYPE_PACK));
        assert_eq!(table.intrinsic_type_owner(&expected_record), Some(IntrinsicTypeOwner::Record));

        let second = table.install_frozen_intrinsic_authority_with_allocation_budget(vec![], vec![], &mut allocations);
        assert!(matches!(second, Err(FrozenDeclarationTypeTableError::FrozenAuthorityAlreadyInstalled)));

        let mut empty_first = DeclarationTypeTable::new();
        empty_first
            .install_frozen_intrinsic_authority_with_allocation_budget(vec![], vec![], &mut allocations)
            .expect("empty frozen install succeeds once");
        let empty_second = empty_first.install_frozen_intrinsic_authority_with_allocation_budget(vec![], vec![], &mut allocations);
        assert!(matches!(empty_second, Err(FrozenDeclarationTypeTableError::FrozenAuthorityAlreadyInstalled)));
    }
}
