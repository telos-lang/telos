//! Semantic identity coordinates and their authority domains.
//!
//! Project, module and declaration coordinates originate in `telos-modules`.
//! Member identities extend that namespace; type IDs are store-local; body
//! analysis and source-site IDs have narrower owner and snapshot lifetimes.
//! Equality of coordinates does not establish existence, semantic equivalence,
//! query currentness or executable authority.
//!
//! Source-callable contributions, selector-level dispatch entries and canonical
//! route arms are deliberately distinct. Portable references require owner
//! reconstruction and, for arena coordinates, relocation.
//!
//! Architecture: `docs/spec/arch/semantic/foundations/semantic-identity.md`.

pub use crate::types::id::{InferVarId, ProperTypeId, TypeId, TypeStoreId};
use telos_common::selector::Selector;
pub use telos_modules::{
    DeclarationId, ModuleComponent, ModuleId, ModulePath, ProjectIdentity, ProjectRevisionFingerprint, ProjectSourceIdentity, ResolvedProjectId,
    StableModuleKey, StableProjectKey, SyntheticProjectId,
};
use telos_type_meta::allocation::{AllocationBudget, AllocationError};

/// Reserved, non-source-spellable declaration name for module behavior.
pub const MODULE_BEHAVIOR_DECLARATION_NAME: &str = "<module-behavior>";

/// Returns the canonical declaration owner for behavior held by one module.
///
/// The reserved declaration component is not source-spellable. Keeping its
/// construction here ensures module functions use a stable declaration-owned
/// callable identity without adding a second callable-owner variant.
pub fn module_behavior_declaration(module: ModuleId) -> DeclarationId {
    DeclarationId::new(module, MODULE_BEHAVIOR_DECLARATION_NAME.into())
}

/// Recognizes the reserved module-behavior declaration coordinate.
pub trait ModuleBehaviorIdentityExt {
    fn is_module_behavior(&self) -> bool;
}

impl ModuleBehaviorIdentityExt for DeclarationId {
    fn is_module_behavior(&self) -> bool {
        self.name.as_ref() == MODULE_BEHAVIOR_DECLARATION_NAME
    }
}

/// Stable source identity for an associated static type-data declaration.
///
/// The owner and associated name identify the declaration independently of
/// its enclosing `impl` fragment and any generic owner specialization.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AssociatedStaticDomainDeclarationId {
    pub owner: DeclarationId,
    pub name: Box<str>,
}

impl AssociatedStaticDomainDeclarationId {
    pub fn new(owner: DeclarationId, name: impl Into<Box<str>>) -> Self {
        Self { owner, name: name.into() }
    }
}

/// Stable declaration identity for a nominal or associated static domain.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StaticDomainDeclarationId {
    Nominal(DeclarationId),
    Associated(AssociatedStaticDomainDeclarationId),
}

/// Stable identity for one static constructor/case declaration.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticCaseId {
    pub domain: StaticDomainDeclarationId,
    pub selector: Selector,
}

impl StaticCaseId {
    /// Constructs a singleton getter case identity.
    pub fn new(domain: StaticDomainDeclarationId, name: impl Into<Box<str>>) -> Self {
        let name = name.into();
        let selector = Selector::getter(name.as_ref()).unwrap_or_else(|_| Selector {
            base: telos_common::selector::SelectorBase::Named(name.into_string()),
            kind: telos_common::selector::SelectorKind::Getter,
            slots: Box::new([]),
        });
        Self { domain, selector }
    }

    /// Constructs an identity preserving the case's structural selector.
    pub fn with_selector(domain: StaticDomainDeclarationId, selector: Selector) -> Self {
        Self { domain, selector }
    }

    pub fn name(&self) -> &str {
        match &self.selector.base {
            telos_common::selector::SelectorBase::Named(name) => name,
            telos_common::selector::SelectorBase::Subscript => "",
        }
    }
}

/// Workspace coordinate supplied by the workspace construction authority.
///
/// Raw construction does not allocate global uniqueness. The default semantic
/// session uses a fixed workspace coordinate; callers may supply their own.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct WorkspaceId(pub u64);

impl WorkspaceId {
    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> u64 {
        self.0
    }
}

/// Workspace-relative semantic revision counter.
///
/// Advancing this coordinate does not itself publish a revision or validate
/// a semantic transaction.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SemanticRevision(pub u64);

impl SemanticRevision {
    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> u64 {
        self.0
    }

    pub const fn next(self) -> Self {
        Self(self.0 + 1)
    }
}

/// Snapshot coordinate combining workspace, semantic revision and type store.
///
/// Uniqueness depends on those establishing authorities. A store identity may
/// remain unchanged across successive snapshots.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SnapshotId {
    pub workspace: WorkspaceId,
    pub revision: SemanticRevision,
    pub store: TypeStoreId,
}

impl SnapshotId {
    pub const fn new(workspace: WorkspaceId, revision: SemanticRevision, store: TypeStoreId) -> Self {
        Self { workspace, revision, store }
    }

    pub const fn workspace(self) -> WorkspaceId {
        self.workspace
    }

    pub const fn revision(self) -> SemanticRevision {
        self.revision
    }

    pub const fn store(self) -> TypeStoreId {
        self.store
    }
}

/// Store-qualified handle to an interned type-level form.
///
/// Unlike [`SourceSiteRef`], this carries neither workspace nor revision. The
/// caller must establish store compatibility and that the coordinate exists in
/// the particular store state. Construction does not validate the type.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SnapshotTypeRef {
    pub store: TypeStoreId,
    pub id: TypeId,
}

impl SnapshotTypeRef {
    pub const fn new(store: TypeStoreId, id: TypeId) -> Self {
        Self { store, id }
    }

    pub const fn store(self) -> TypeStoreId {
        self.store
    }

    pub const fn id(self) -> TypeId {
        self.id
    }
}

/// Instance or class side of a member declaration or lookup.
///
/// The side participates in field, callable and dispatch-entry identity.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DispatchSide {
    Instance,
    Class,
}

impl DispatchSide {
    pub fn is_instance(self) -> bool {
        matches!(self, Self::Instance)
    }

    pub fn is_class(self) -> bool {
        matches!(self, Self::Class)
    }
}

/// Exact variant identity: declaration owner and structural case selector.
///
/// This excludes payload contents and source ranges, and depends on the owner
/// namespace. It is not the family identity or an independent portable key.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct VariantId {
    pub owner: DeclarationId,
    pub selector: Selector,
}

impl VariantId {
    pub fn new(owner: DeclarationId, selector: Selector) -> Self {
        Self { owner, selector }
    }

    pub fn family(&self) -> Option<VariantFamilyId> {
        let base = self.selector.base.clone();
        match base {
            telos_common::selector::SelectorBase::Named(name) => Some(VariantFamilyId {
                owner: self.owner.clone(),
                base_name: name.into_boxed_str(),
            }),
            telos_common::selector::SelectorBase::Subscript => None,
        }
    }
    pub fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        let owner = self.owner.clone_with_allocation_budget(allocations)?;
        let base = match &self.selector.base {
            telos_common::selector::SelectorBase::Named(name) => telos_common::selector::SelectorBase::Named(allocations.string(name)?),
            telos_common::selector::SelectorBase::Subscript => telos_common::selector::SelectorBase::Subscript,
        };
        let mut slots_vec = allocations.vector(self.selector.slots.len())?;
        for slot in self.selector.slots.iter() {
            slots_vec.push(match slot {
                telos_common::selector::SelectorSlot::Positional => telos_common::selector::SelectorSlot::Positional,
                telos_common::selector::SelectorSlot::Label(label) => telos_common::selector::SelectorSlot::Label(allocations.string(label)?),
            });
        }
        let slots = allocations.boxed_slice(slots_vec)?;
        Ok(Self {
            owner,
            selector: telos_common::selector::Selector {
                base,
                kind: self.selector.kind,
                slots,
            },
        })
    }
}

/// Named variant family identity, grouping exact cases with a shared base name.
///
/// The projection from a variant discards its exact selector shape.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct VariantFamilyId {
    pub owner: DeclarationId,
    pub base_name: Box<str>,
}

impl VariantFamilyId {
    pub fn new(owner: DeclarationId, base_name: impl Into<Box<str>>) -> Self {
        Self {
            owner,
            base_name: base_name.into(),
        }
    }

    pub fn associated(&self) -> AssociatedFamilyId {
        AssociatedFamilyId {
            owner: self.owner.clone(),
            base: telos_common::selector::SelectorBase::Named(self.base_name.to_string()),
        }
    }
}

/// Associated family identity covering variants and class-side callables.
///
/// The selector base, rather than a complete selector, identifies the group.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AssociatedFamilyId {
    pub owner: DeclarationId,
    pub base: telos_common::selector::SelectorBase,
}

impl AssociatedFamilyId {
    pub fn new(owner: DeclarationId, base: telos_common::selector::SelectorBase) -> Self {
        Self { owner, base }
    }
}

/// Positional payload field identity within an exact variant.
///
/// Reordering payload fields can change which field occupies the coordinate.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct VariantFieldId {
    pub variant: VariantId,
    pub index: u32,
}

impl VariantFieldId {
    pub fn new(variant: VariantId, index: u32) -> Self {
        Self { variant, index }
    }

    pub fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        Ok(Self {
            variant: self.variant.clone_with_allocation_budget(allocations)?,
            index: self.index,
        })
    }
}

/// Invocation identity of an exact variant constructor.
///
/// Distinct from the callable coordinate used to own constructor binders.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct VariantConstructorId {
    pub variant: VariantId,
}

impl VariantConstructorId {
    pub fn new(variant: VariantId) -> Self {
        Self { variant }
    }
}

/// Positional identity of a component within its data declaration.
///
/// The index is not an edit-independent component identifier.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DataComponentId {
    pub owner: DeclarationId,
    pub index: u32,
}

impl DataComponentId {
    pub fn new(owner: DeclarationId, index: u32) -> Self {
        Self { owner, index }
    }

    pub fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        Ok(Self {
            owner: self.owner.clone_with_allocation_budget(allocations)?,
            index: self.index,
        })
    }
}

/// Canonical constructor invocation identity of a data declaration.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DataConstructorId {
    pub owner: DeclarationId,
}

impl DataConstructorId {
    pub fn new(owner: DeclarationId) -> Self {
        Self { owner }
    }

    pub fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        Ok(Self {
            owner: self.owner.clone_with_allocation_budget(allocations)?,
        })
    }
}

/// Monotonic source-order index of an `impl` statement within its module.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ImplLocalId(pub u32);

/// Source provenance identity of an implementation fragment.
///
/// The module-local coordinate is assigned in source order. Inserting or
/// reordering implementation fragments may change it; it is not an immutable
/// source UUID or proof of conformance applicability.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ImplId {
    pub module: ModuleId,
    pub local: ImplLocalId,
}

impl ImplId {
    pub fn new(module: ModuleId, local: ImplLocalId) -> Self {
        Self { module, local }
    }

    pub fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        Ok(Self {
            module: self.module.clone_with_allocation_budget(allocations)?,
            local: self.local,
        })
    }
}

/// Identity of one trait conformance contributed by an `impl` source block.
///
/// `ImplId` continues to identify the shared source declaration and owns its
/// generic binders. The head index separates each exact trait reference in a
/// combined `impl A + B for T` without cloning that declaration or changing
/// the identity of its source members.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ConformanceHeadId {
    pub source_impl: ImplId,
    pub index: u32,
}

impl ConformanceHeadId {
    pub fn new(source_impl: ImplId, index: u32) -> Self {
        Self { source_impl, index }
    }

    pub fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        Ok(Self {
            source_impl: self.source_impl.clone_with_allocation_budget(allocations)?,
            index: self.index,
        })
    }
}

/// Owner identity of a callable member.
///
/// Conformance-local callables deliberately retain the source `ImplId` rather
/// than borrowing the target declaration's identity.  This keeps a witness
/// distinct from both target-owned inherent behavior and trait-owned defaults.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum CallableOwnerId {
    Declaration(DeclarationId),
    Variant(VariantId),
    Conformance(ImplId),
}

impl CallableOwnerId {
    pub fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        Ok(match self {
            Self::Declaration(declaration) => Self::Declaration(declaration.clone_with_allocation_budget(allocations)?),
            Self::Variant(variant) => Self::Variant(variant.clone_with_allocation_budget(allocations)?),
            Self::Conformance(implementation) => Self::Conformance(implementation.clone_with_allocation_budget(allocations)?),
        })
    }

    /// Projects to the declaration or enclosing variant declaration.
    ///
    /// This projection does not establish exact callable-owner equality.
    ///
    /// # Panics
    ///
    /// Panics for conformance owners. Use [`Self::try_declaration`] when
    /// conformance ownership is possible.
    pub fn declaration(&self) -> &DeclarationId {
        match self {
            Self::Declaration(decl) => decl,
            Self::Variant(var) => &var.owner,
            Self::Conformance(impl_id) => panic!("conformance callable has no declaration owner: {impl_id:?}"),
        }
    }

    /// Returns the lexical declaration owner when this callable is owned by a
    /// declaration or exact enum case. Conformance witnesses intentionally do
    /// not have one; their lexical/source owner is the `ImplId` module.
    pub fn try_declaration(&self) -> Option<&DeclarationId> {
        match self {
            Self::Declaration(decl) => Some(decl),
            Self::Variant(var) => Some(&var.owner),
            Self::Conformance(_) => None,
        }
    }

    pub fn conformance(&self) -> Option<&ImplId> {
        match self {
            Self::Conformance(impl_id) => Some(impl_id),
            Self::Declaration(_) | Self::Variant(_) => None,
        }
    }

    pub fn module(&self) -> &ModuleId {
        match self {
            Self::Declaration(decl) => &decl.module,
            Self::Variant(var) => &var.owner.module,
            Self::Conformance(impl_id) => &impl_id.module,
        }
    }
}

impl From<DeclarationId> for CallableOwnerId {
    fn from(decl: DeclarationId) -> Self {
        Self::Declaration(decl)
    }
}

impl From<VariantId> for CallableOwnerId {
    fn from(var: VariantId) -> Self {
        Self::Variant(var)
    }
}

/// Heterogeneous comparison against the enclosing declaration, not exact
/// owner equality: variant owners can compare equal to their declaration.
impl PartialEq<DeclarationId> for CallableOwnerId {
    fn eq(&self, other: &DeclarationId) -> bool {
        match self {
            CallableOwnerId::Declaration(decl) => decl == other,
            CallableOwnerId::Variant(var) => &var.owner == other,
            CallableOwnerId::Conformance(_) => false,
        }
    }
}

impl PartialEq<CallableOwnerId> for DeclarationId {
    fn eq(&self, other: &CallableOwnerId) -> bool {
        other == self
    }
}

/// Deterministic disambiguator of one source callable among the source
/// callables that contribute to one dispatch entry.
///
/// The first (or only) contribution uses [`CallableLocalId::PRIMARY`]; this is
/// the deterministic lift of every legacy one-callable entry. Further typed
/// route contributions to the same `(owner, side, selector)` entry receive the
/// next ordinal in source order. The ordinal never participates in route-domain
/// equality or canonical arm ordering: reordering declarations may change a
/// callable's local id but never its [`RouteArmId`](crate::routes::RouteArmId).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CallableLocalId(pub u32);

impl CallableLocalId {
    /// Local id of the first contribution to an entry.
    pub const PRIMARY: Self = Self(0);

    /// Whether this id names the first contribution to its entry.
    pub fn is_primary(self) -> bool {
        self == Self::PRIMARY
    }
}

/// Dispatch-entry identity: one behavior/surface row keyed by owner, dispatch
/// side, and exact selector.
///
/// This is the identity seen by ordinary selector lookup, surface-row
/// uniqueness, module behavior routing, selector-level reflection, and runtime
/// dictionary installation. It deliberately carries no parameter or result
/// type, and no source-callable disambiguator.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DispatchEntryId {
    /// Behavior owner of the entry.
    pub owner: CallableOwnerId,
    /// Exact selector of the entry.
    pub selector: Selector,
    /// Dispatch side of the entry.
    pub side: DispatchSide,
}

impl DispatchEntryId {
    /// Builds an entry identity.
    pub fn new(owner: impl Into<CallableOwnerId>, selector: Selector, side: DispatchSide) -> Self {
        Self {
            owner: owner.into(),
            selector,
            side,
        }
    }

    /// Source callable with `local` contributing to this entry.
    pub fn source_callable(&self, local: CallableLocalId) -> CallableId {
        CallableId {
            owner: self.owner.clone(),
            selector: self.selector.clone(),
            side: self.side,
            local,
        }
    }

    /// Constructs the primary source-callable coordinate for this entry.
    ///
    /// Primary means local zero, not an admitted or selected route arm.
    pub fn primary_callable(&self) -> CallableId {
        self.source_callable(CallableLocalId::PRIMARY)
    }

    /// Module owning the entry.
    pub fn module(&self) -> &ModuleId {
        self.owner.module()
    }
}

/// Canonical source-callable identity across module/class/variant boundaries.
///
/// A source callable is one authored or compiler-authored callable
/// declaration/body. Several source callables may contribute typed arms to one
/// [`DispatchEntryId`]; they share `owner`, `selector`, and `side` and differ by
/// `local`. Legacy one-callable entries always use the primary local id, so
/// `CallableId::new(owner, selector, side)` is the deterministic one-arm lift.
///
/// Signature types and body contents are not identity coordinates. Equality
/// does not establish currentness of a callable's semantic products. The
/// local ordinal is source-order-sensitive; route-arm identity instead uses
/// the canonical domain within the relevant type authority.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CallableId {
    pub owner: CallableOwnerId,
    pub selector: Selector,
    pub side: DispatchSide,
    /// Disambiguator among source callables contributing to one entry.
    pub local: CallableLocalId,
}

/// Alias naming the source-callable role of [`CallableId`] explicitly.
pub type SourceCallableId = CallableId;

/// Separator between an encoded selector and a non-primary source-callable
/// disambiguator in portable callable references.
///
/// The unit-separator control character never occurs in a canonical selector
/// encoding, so the primary (legacy one-arm) form is byte-identical to the
/// pre-route encoding and non-primary source callables remain distinct keys.
pub const SOURCE_CALLABLE_LOCAL_SEPARATOR: char = '\u{1f}';

/// Encodes a callable's portable selector text including its local id.
pub fn encode_source_callable_selector(selector: &Selector, local: CallableLocalId) -> String {
    let mut text = selector.encode();
    if !local.is_primary() {
        text.push(SOURCE_CALLABLE_LOCAL_SEPARATOR);
        text.push_str(&local.0.to_string());
    }
    text
}

/// Splits portable selector text into the selector encoding and local id.
/// Returns `None` when the suffix does not parse as a nonzero `u32`.
/// Selector canonicality and canonical decimal spelling are separate concerns.
pub fn split_source_callable_selector(text: &str) -> Option<(&str, CallableLocalId)> {
    match text.split_once(SOURCE_CALLABLE_LOCAL_SEPARATOR) {
        None => Some((text, CallableLocalId::PRIMARY)),
        Some((selector, local)) => {
            let local = local.parse::<u32>().ok()?;
            (local != 0).then_some((selector, CallableLocalId(local)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CallableId, CallableOwnerId, DeclarationId, DispatchSide, ImplId, ImplLocalId, ModuleId};
    use telos_common::selector::Selector;
    use telos_modules::identity::{ModulePath, ResolvedProjectId};

    #[test]
    fn conformance_callable_is_source_owned_without_declaration_owner() {
        let module = ModuleId::resolved(ResolvedProjectId::from_raw(7), ModulePath::root());
        let impl_id = ImplId::new(module.clone(), ImplLocalId(3));
        let owner = CallableOwnerId::Conformance(impl_id.clone());
        let callable = CallableId::new(owner.clone(), Selector::getter("tag").unwrap(), DispatchSide::Instance);

        assert_eq!(owner.module(), &module);
        assert_eq!(owner.conformance(), Some(&impl_id));
        assert!(owner.try_declaration().is_none());
        assert!(callable.try_declaration_owner().is_none());
        assert_eq!(callable.conformance_owner(), Some(&impl_id));
        assert_ne!(owner, CallableOwnerId::Declaration(DeclarationId::new(module, "User".into())));
    }
}

impl CallableId {
    /// Constructs the primary source-callable coordinate, without checking
    /// that a callable or entry exists.
    pub fn new(owner: impl Into<CallableOwnerId>, selector: Selector, side: DispatchSide) -> Self {
        Self {
            owner: owner.into(),
            selector,
            side,
            local: CallableLocalId::PRIMARY,
        }
    }

    /// Returns this entry's source callable with a different local id.
    pub fn with_local(&self, local: CallableLocalId) -> Self {
        Self { local, ..self.clone() }
    }

    /// Dispatch entry this source callable contributes to.
    pub fn entry(&self) -> DispatchEntryId {
        DispatchEntryId {
            owner: self.owner.clone(),
            selector: self.selector.clone(),
            side: self.side,
        }
    }

    /// Projects to the primary contribution coordinate of this entry.
    /// This is not a dispatch selection or existence check.
    pub fn primary(&self) -> Self {
        self.with_local(CallableLocalId::PRIMARY)
    }

    /// Whether this callable and `other` contribute to the same entry.
    pub fn same_entry(&self, other: &Self) -> bool {
        self.owner == other.owner && self.side == other.side && self.selector == other.selector
    }

    pub fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        let owner = self.owner.clone_with_allocation_budget(allocations)?;
        let base = match &self.selector.base {
            telos_common::selector::SelectorBase::Named(name) => telos_common::selector::SelectorBase::Named(allocations.string(name)?),
            telos_common::selector::SelectorBase::Subscript => telos_common::selector::SelectorBase::Subscript,
        };
        let mut slots = allocations.vector(self.selector.slots.len())?;
        for slot in self.selector.slots.iter() {
            slots.push(match slot {
                telos_common::selector::SelectorSlot::Positional => telos_common::selector::SelectorSlot::Positional,
                telos_common::selector::SelectorSlot::Label(label) => telos_common::selector::SelectorSlot::Label(allocations.string(label)?),
            });
        }
        Ok(Self {
            owner,
            selector: Selector {
                base,
                kind: self.selector.kind,
                slots: allocations.boxed_slice(slots)?,
            },
            side: self.side,
            local: self.local,
        })
    }

    pub fn method(owner: DeclarationId, selector: Selector, side: DispatchSide) -> Self {
        Self {
            owner: CallableOwnerId::Declaration(owner),
            selector,
            side,
            local: CallableLocalId::PRIMARY,
        }
    }

    pub fn case_method(owner: VariantId, selector: Selector) -> Self {
        Self {
            owner: CallableOwnerId::Variant(owner),
            selector,
            side: DispatchSide::Instance,
            local: CallableLocalId::PRIMARY,
        }
    }

    /// Returns the canonical class-side callable identity that owns generic
    /// parameters declared directly on a variant constructor.
    pub fn variant_constructor(variant: VariantId) -> Self {
        Self {
            selector: variant.selector.clone(),
            owner: CallableOwnerId::Variant(variant),
            side: DispatchSide::Class,
            local: CallableLocalId::PRIMARY,
        }
    }

    /// Projects to the enclosing declaration.
    ///
    /// # Panics
    ///
    /// Panics for conformance-owned callables; use `try_declaration_owner`.
    pub fn declaration_owner(&self) -> &DeclarationId {
        self.owner.declaration()
    }

    /// Returns the lexical declaration owner, if this callable has one.
    pub fn try_declaration_owner(&self) -> Option<&DeclarationId> {
        self.owner.try_declaration()
    }

    pub fn conformance_owner(&self) -> Option<&ImplId> {
        self.owner.conformance()
    }

    pub fn module(&self) -> &ModuleId {
        self.owner.module()
    }

    /// Recognizes instance-side behavior under the reserved module owner.
    pub fn is_module_function(&self) -> bool {
        self.side == DispatchSide::Instance && self.try_declaration_owner().is_some_and(ModuleBehaviorIdentityExt::is_module_behavior)
    }
}

/// Canonical target of an invocation (behavioral callable, variant constructor,
/// data constructor, or data component).
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum InvocationTargetId {
    Behavioral(CallableId),
    VariantConstructor(VariantConstructorId),
    DataConstructor(DataConstructorId),
    DataComponent(DataComponentId),
}

impl InvocationTargetId {
    pub fn behavioral(callable: CallableId) -> Self {
        Self::Behavioral(callable)
    }

    pub fn variant_constructor(variant: VariantId) -> Self {
        Self::VariantConstructor(VariantConstructorId::new(variant))
    }

    pub fn data_constructor(owner: DeclarationId) -> Self {
        Self::DataConstructor(DataConstructorId::new(owner))
    }

    pub fn data_component(component: DataComponentId) -> Self {
        Self::DataComponent(component)
    }

    /// Returns the behavioral callable only, not a constructor/component
    /// or the binder-owner coordinate of a variant constructor.
    pub fn callable_id(&self) -> Option<&CallableId> {
        match self {
            Self::Behavioral(c) => Some(c),
            Self::VariantConstructor(_) | Self::DataConstructor(_) | Self::DataComponent(_) => None,
        }
    }
}

impl From<CallableId> for InvocationTargetId {
    fn from(callable: CallableId) -> Self {
        Self::Behavioral(callable)
    }
}

impl From<VariantConstructorId> for InvocationTargetId {
    fn from(ctor: VariantConstructorId) -> Self {
        Self::VariantConstructor(ctor)
    }
}

impl From<DataConstructorId> for InvocationTargetId {
    fn from(ctor: DataConstructorId) -> Self {
        Self::DataConstructor(ctor)
    }
}

impl From<DataComponentId> for InvocationTargetId {
    fn from(component: DataComponentId) -> Self {
        Self::DataComponent(component)
    }
}

/// Canonical identity of a declared callable parameter.
///
/// Names and source ranges are presentation metadata; declaration-order index
/// within a canonical callable is the stable semantic identity. This is not
/// the body-local [`BindingId`] or the parameter's source attachment.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CallableParameterId {
    pub callable: CallableId,
    pub index: u32,
}

impl CallableParameterId {
    pub fn new(callable: CallableId, index: u32) -> Self {
        Self { callable, index }
    }

    pub fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        Ok(Self {
            callable: self.callable.clone_with_allocation_budget(allocations)?,
            index: self.index,
        })
    }
}

/// Field identity by declaration owner, name and dispatch side.
/// Field type and source attachment are not identity coordinates.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FieldId {
    pub owner: DeclarationId,
    pub name: Box<str>,
    pub side: DispatchSide,
}

impl FieldId {
    pub fn new(owner: DeclarationId, name: impl Into<Box<str>>, side: DispatchSide) -> Self {
        Self {
            owner,
            name: name.into(),
            side,
        }
    }

    pub(crate) fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        Ok(Self {
            owner: self.owner.clone_with_allocation_budget(allocations)?,
            name: allocations.boxed_str(&self.name)?,
            side: self.side,
        })
    }
}

/// Owner namespace for snapshot-local source sites.
///
/// Site ordinals are allocated independently for modules and callable bodies.
/// This keeps source-site identity local to one immutable snapshot while
/// avoiding accidental renumbering across unrelated callable owners.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SourceOwner {
    /// A module-level source structure and its top-level sites.
    Module(ModuleId),
    /// A callable body and its local source sites.
    Callable(CallableId),
}

/// Dense source-site ordinal within one [`SourceOwner`] namespace.
///
/// This ID is snapshot-local. It must not be reused after a source snapshot is
/// replaced without carrying the owning [`SnapshotId`] through [`SourceSiteRef`].
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SourceSiteLocalId(pub u32);

/// Snapshot-local source-site identity.
///
/// `SourceRange` is deliberately not part of this identity: ranges are
/// attachment metadata and may change after edits.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SourceSiteId {
    pub owner: SourceOwner,
    pub local: SourceSiteLocalId,
}

/// Externally carryable source-site handle guarded by its owning snapshot.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SourceSiteRef {
    snapshot: SnapshotId,
    site: SourceSiteId,
}

impl SourceSiteRef {
    /// Qualifies a site with its owning snapshot, without checking existence.
    pub fn new(snapshot: SnapshotId, site: SourceSiteId) -> Self {
        Self { snapshot, site }
    }

    /// Returns snapshot that owns this source-site reference.
    pub const fn snapshot(&self) -> SnapshotId {
        self.snapshot
    }

    /// Returns site identity carried by this reference.
    pub fn site(&self) -> &SourceSiteId {
        &self.site
    }

    /// Resolves site only when queried against owning snapshot.
    pub fn resolve_for(&self, snapshot: SnapshotId) -> Option<&SourceSiteId> {
        (self.snapshot == snapshot).then_some(&self.site)
    }
}

pub use crate::diagnostic::SemanticSourceSpan;

/// Canonical semantic target attached to source sites and occurrences.
///
/// Local bindings target their declaration [`SourceSiteId`]; declarations,
/// callables, fields, modules, and variants use cross-revision compiler identities.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SemanticTargetId {
    Binding(SourceSiteId),
    Declaration(DeclarationId),
    ModuleBinding(telos_modules::linker::SymbolId),
    Callable(CallableId),
    Field(FieldId),
    Module(ModuleId),
    Variant(VariantId),
    VariantFamily(VariantFamilyId),
    VariantField(VariantFieldId),
    DataComponent(DataComponentId),
    StaticDomain(StaticDomainDeclarationId),
    StaticCase(StaticCaseId),
    AssociatedType(crate::traits::AssociatedTypeRequirementId),
    TypeMember(crate::types::type_member::TypeMemberDeclarationId),
}

/// Binding identity within its owning analysis.
///
/// Checking contexts can allocate identical numeric IDs independently.
/// Cross-callable consumers must retain the callable and snapshot authority.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BindingId(pub u32);

/// Body coordinate within the owning analysis namespace.
///
/// Independent checking contexts can start at zero; this is not a
/// workspace-global body identity.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BodyId(pub u32);

/// Expression ordinal within an owning body analysis.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LocalExpressionId(pub u32);

/// Expression identity within a callable-body analysis product.
///
/// The body coordinate is not necessarily unique across callables. Snapshot
/// lookups require the owning callable as well as this coordinate; portable
/// bodies use canonical callable-local ordinals.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ExpressionId {
    pub owner: BodyId,
    pub local: LocalExpressionId,
}

impl ExpressionId {
    pub const fn new(owner: BodyId, local: LocalExpressionId) -> Self {
        Self { owner, local }
    }
}

/// Node coordinate within the owning flow graph.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FlowNodeId(pub u32);

/// Edge coordinate within the owning flow graph.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FlowEdgeId(pub u32);

/// Predicate coordinate within the owning analysis representation.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PredicateId(pub u32);

/// Explanation coordinate within the owning explanation product.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ExplanationId(pub u32);

/// Cause coordinate within the owning causal analysis.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DiagnosticCauseId(pub u32);

/// Call-resolution coordinate within its owning analysis.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CallResolutionId(pub u32);

/// Incident coordinate within its owning semantic incident collection.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct InternalSemanticIncidentId(pub u32);

/// Compatibility alias for older checker/query callers.
pub type AnalysisIncidentId = InternalSemanticIncidentId;
