//! Declaration attribute transactions and frozen installation plans.
//!
//! Privileged attribute hooks never mutate a live class. Every compiler-issued
//! context operation (`reserve`, `represent`, `transform`, `provide`,
//! `intercept`, `publish`) appends one normalized [`AttributeEffect`] to the
//! owning declaration's [`DeclarationTransaction`]. After every hook of every
//! application on the declaration has run, [`DeclarationTransaction::commit`]
//! validates the complete effect set and either returns one immutable
//! [`FrozenAttributePlan`] or the full list of conflicts — never a partial
//! plan (ATTR-ATOMIC-PUBLICATION).
//!
//! Invariants enforced here:
//!
//! - ATTR-NO-ARBITRARY-MEMBERS / ATTR-EXISTING-TARGET: every effect names a
//!   target already present in the declaration's [`DeclaredSurface`]; an
//!   unknown target is `attribute.surface-mutation`.
//! - ATTR-CONTRACT-PRESERVED: effects carry no selector, Pack or result
//!   contract; the chain wraps the existing callable identity only.
//! - ATTR-LAYOUT-HIDDEN: hidden slots live in their own index space after the
//!   source fields and carry no selector or source field identity.
//! - ATTR-DATA-STATE-CLOSED: a `data` host admits no hidden mutable slots.
//! - ATTR-FROZEN-INSTALLATION: the committed plan has no mutation API.
//! - Tier order (verification.md "Executable tier ordering"): dynamic
//!   mediation → implementation transforms → provided/source body; source order
//!   is outer-to-inner only within one tier.
//! - Conflict diagnostics follow verification.md §17.3.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use telos_common::range::SourceRange;
use telos_semantic::attribute_analysis::{AttributeApplicationId, AttributeStorageId};
pub use telos_semantic::attribute_context::{StagedCallEvidence, WrapperFrame};
use telos_semantic::identity::{CallableId, DeclarationId};
use telos_semantic::static_value::StaticValueRef;
use telos_semantic::types::id::TypeId;

/// One attribute application participating in a declaration transaction.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ApplicationRef {
    /// Position on the host declaration, used only for composition order.
    pub ordinal: u32,
    /// Canonical application identity, independent of its current source span.
    pub id: AttributeApplicationId,
    /// Source span of the application.
    pub range: SourceRange,
}

/// Whether the host declaration is a class or a value-semantic data product.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HostKind {
    /// A class: hidden receiver-local mutable state is permitted.
    Class,
    /// A data product: component-complete, allocation-identity-free.
    Data,
}

/// The already-formed declaration surface an attribute may affect.
#[derive(Clone, Debug)]
pub struct DeclaredSurface {
    /// The nominal host declaration.
    pub owner: DeclarationId,
    /// Class or data host.
    pub kind: HostKind,
    /// Existing stored properties that may receive a physical representation.
    pub storage: BTreeSet<AttributeStorageId>,
    /// Existing callables with an executable (source/native/derived) body.
    pub executable: BTreeSet<CallableId>,
    /// Exact effective identities eligible for class-wide mediation.
    pub class_wide_targets: BTreeSet<CallableId>,
    /// Existing declaration-only callables whose missing-body check was
    /// deferred by provider preflight.
    pub pending: BTreeSet<CallableId>,
    /// Source declaration spans of pending callables, when known.
    pub pending_ranges: BTreeMap<CallableId, SourceRange>,
}

impl DeclaredSurface {
    /// Forms the declared surface of `owner` from canonical semantic products.
    ///
    /// `pending` is the provider-preflight result: declaration-only callables
    /// whose missing-body check was deferred to a directly attached
    /// implementation provider. Every other owned callable is executable.
    pub fn from_snapshot(snapshot: &telos_semantic::SemanticSnapshot, owner: &DeclarationId, pending: BTreeSet<CallableId>) -> Self {
        let callable_owner = telos_semantic::identity::CallableOwnerId::from(owner.clone());
        let abstract_members = snapshot.class_instantiation.get(owner).map(|class| &class.unresolved);
        let executable = snapshot
            .callable_signatures()
            .iter_owner(&callable_owner)
            .map(|(callable, _)| callable.clone())
            .filter(|callable| {
                !pending.contains(callable)
                    && !abstract_members.is_some_and(|requirements| requirements.iter().any(|requirement| &requirement.callable == callable))
            })
            .collect();
        let pending_ranges = pending
            .iter()
            .filter_map(|callable| {
                snapshot
                    .callable_signatures()
                    .get(callable)
                    .and_then(|signature| signature.source.as_ref())
                    .map(|source| (callable.clone(), source.range))
            })
            .collect();
        let data = snapshot.data_semantics.get(owner);
        let fields = snapshot
            .field_signatures
            .iter_owner(owner)
            .map(|(field, _)| AttributeStorageId::Field(field.clone()));
        let components = data
            .into_iter()
            .flat_map(|data| data.components.iter())
            .map(|component| AttributeStorageId::DataComponent(component.id.clone()));
        let storage: BTreeSet<_> = fields.chain(components).collect();
        Self {
            owner: owner.clone(),
            kind: if data.is_some() { HostKind::Data } else { HostKind::Class },
            storage,
            executable,
            class_wide_targets: snapshot.class_wide_attribute_targets.get(owner).cloned().unwrap_or_default(),
            pending,
            pending_ranges,
        }
    }
}

/// Executable tier of a wrapper.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum MediationTier {
    /// Declaration runtime mediation (`DynamicContext.intercept`).
    Dynamic,
    /// Implementation transform (`ImplementationContext.transform*`).
    Implementation,
}

/// Mediation target: one callable, or every interceptable callable of the class.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum InterceptTarget {
    /// One existing callable.
    Callable(CallableId),
    /// `DynamicClassContext.interceptAll`.
    ClassWide,
}

/// One normalized compiler-issued context effect.
#[derive(Clone, Debug)]
pub enum AttributeEffect {
    /// `LayoutContext.reserve<T>(key)`.
    Reserve {
        /// Issuing application.
        application: ApplicationRef,
        /// Application-local slot key.
        key: Box<str>,
        /// Logical slot type.
        logical: TypeId,
    },
    /// `LayoutContext.represent(storage, using:)`.
    Represent {
        /// Issuing application.
        application: ApplicationRef,
        /// Existing logical storage.
        storage: AttributeStorageId,
        /// Static representation value.
        representation: StaticValueRef,
        /// Checked StorageRepresentation authority of the staged call.
        evidence: StagedCallEvidence,
    },
    /// `ImplementationContext.layout<T>(key)` / `DynamicContext.layout<T>(key)`.
    LayoutLookup {
        /// Issuing application.
        application: ApplicationRef,
        /// Requested key; must be reserved by the same application.
        key: Box<str>,
        /// Requested logical type; must equal the reserved slot's type.
        logical: TypeId,
    },
    /// `ImplementationContext.transform*`.
    Transform {
        /// Issuing application.
        application: ApplicationRef,
        /// Existing executable callable.
        target: CallableId,
        /// Wrapper frame shape.
        frame: WrapperFrame,
        /// Static transformer value.
        transformer: StaticValueRef,
        /// Checked transform-protocol authority.
        evidence: StagedCallEvidence,
    },
    /// `ImplementationContext.provide*`.
    Provide {
        /// Issuing application.
        application: ApplicationRef,
        /// Pending declaration-only callable.
        target: CallableId,
        /// Provided-body frame shape.
        frame: WrapperFrame,
        /// Static body provider value.
        body: StaticValueRef,
        /// Checked body-provider protocol authority.
        evidence: StagedCallEvidence,
    },
    /// `DynamicContext.intercept` / `DynamicClassContext.interceptAll`.
    Intercept {
        /// Issuing application.
        application: ApplicationRef,
        /// Mediated declaration(s).
        target: InterceptTarget,
        /// Static interceptor value.
        interceptor: StaticValueRef,
        /// Checked declaration-interceptor authority.
        evidence: StagedCallEvidence,
    },
    /// `RegistrationContext.publish`.
    Publish {
        /// Issuing application.
        application: ApplicationRef,
        /// Registered existing callable.
        target: CallableId,
        /// Static registration key.
        key: StaticValueRef,
        /// Static registration metadata.
        metadata: StaticValueRef,
        /// Closed typed publish specialization.
        evidence: StagedCallEvidence,
    },
}

impl AttributeEffect {
    /// The application that issued this effect.
    pub fn application(&self) -> &ApplicationRef {
        match self {
            Self::Reserve { application, .. }
            | Self::Represent { application, .. }
            | Self::LayoutLookup { application, .. }
            | Self::Transform { application, .. }
            | Self::Provide { application, .. }
            | Self::Intercept { application, .. }
            | Self::Publish { application, .. } => application,
        }
    }
}

/// Validation failure of a declaration transaction.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum PlanConflict {
    /// An effect names a target outside the declared surface.
    #[error("attribute `@{}` targets `{target}`, which is not an existing declaration of `{owner}`", .application.id.name)]
    SurfaceMutation {
        /// Offending application.
        application: ApplicationRef,
        /// Rendered target.
        target: String,
        /// Host declaration name.
        owner: String,
    },
    /// Hidden mutable state on a data host, a doubly-represented storage target,
    /// or a duplicate slot key.
    #[error("attribute `@{}` {reason}", .application.id.name)]
    StorageIllegal {
        /// Later conflicting application (primary span).
        application: ApplicationRef,
        /// Earlier conflicting application, if any (secondary note).
        first: Option<ApplicationRef>,
        /// Explanation.
        reason: String,
    },
    /// Two providers claim one pending body.
    #[error("attribute `@{}` provides `{target}`, which `@{}` already provides", .application.id.name, .first.id.name)]
    PendingProviderAmbiguous {
        /// Later provider (primary span).
        application: ApplicationRef,
        /// Earlier provider (secondary note).
        first: ApplicationRef,
        /// Rendered pending callable.
        target: String,
    },
    /// A pending declaration-only body is still unprovided after derivation.
    #[error("declaration-only `{target}` has no body: no attribute provided one")]
    PendingProviderUnsatisfied {
        /// Rendered pending callable.
        target: String,
        /// Declaration span of the pending callable, when known.
        range: Option<SourceRange>,
    },
    /// Implementation-tier misuse: provide on a non-pending target, transform
    /// on a pending target, or a slot lookup of a key not reserved by the
    /// same application.
    #[error("attribute `@{}` {reason}", .application.id.name)]
    ImplementationConflict {
        /// Offending application.
        application: ApplicationRef,
        /// Explanation.
        reason: String,
    },
}

impl PlanConflict {
    /// Stable diagnostic code (attributes `model.md` §13).
    pub const fn code(&self) -> &'static str {
        match self {
            Self::SurfaceMutation { .. } => "attribute.surface-mutation",
            Self::StorageIllegal { .. } => "attribute.storage-illegal",
            Self::PendingProviderAmbiguous { .. } => "attribute.pending-provider-ambiguous",
            Self::PendingProviderUnsatisfied { .. } => "attribute.pending-provider-unsatisfied",
            Self::ImplementationConflict { .. } => "attribute.implementation-conflict",
        }
    }

    /// Primary source span, when the conflict has one.
    pub fn range(&self) -> Option<SourceRange> {
        match self {
            Self::SurfaceMutation { application, .. }
            | Self::StorageIllegal { application, .. }
            | Self::PendingProviderAmbiguous { application, .. }
            | Self::ImplementationConflict { application, .. } => Some(application.range),
            Self::PendingProviderUnsatisfied { range, .. } => *range,
        }
    }
}

/// One attribute-owned hidden slot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HiddenSlot {
    /// Owning application.
    pub application: ApplicationRef,
    /// Application-local key.
    pub key: Box<str>,
    /// Logical slot type.
    pub logical: TypeId,
}

/// One wrapper in an executable chain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Mediator {
    /// Issuing application.
    pub application: ApplicationRef,
    /// Executable tier.
    pub tier: MediationTier,
    /// Frame shape the lowered wrapper constructs. Dynamic mediators always
    /// use the declaration-invocation frame and record [`WrapperFrame::Callable`].
    pub frame: WrapperFrame,
    /// Static mediator (interceptor or transformer) value.
    pub value: StaticValueRef,
    /// Checked protocol witness authority retained from the context call.
    pub evidence: StagedCallEvidence,
}

/// Innermost body of an executable chain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ChainBody {
    /// The declaration's own source/native/derived body.
    Declared,
    /// A body supplied by `provide` for a pending declaration.
    Provided {
        /// Providing application.
        application: ApplicationRef,
        /// Provided-body frame shape.
        frame: WrapperFrame,
        /// Static body provider value.
        body: StaticValueRef,
        /// Checked provider protocol witness authority.
        evidence: StagedCallEvidence,
    },
}

/// The frozen executable chain of one callable, outermost first.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableChain {
    /// Dynamic mediators then implementation transforms, outer-to-inner.
    pub mediators: Box<[Mediator]>,
    /// Innermost body.
    pub body: ChainBody,
}

impl ExecutableChain {
    /// Index of the first implementation-tier wrapper; dynamic mediators
    /// occupy `..boundary`.
    pub fn tier_boundary(&self) -> usize {
        self.mediators
            .iter()
            .position(|mediator| mediator.tier == MediationTier::Implementation)
            .unwrap_or(self.mediators.len())
    }
}

/// One published registration record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegistrationRecord {
    /// Publishing application.
    pub application: ApplicationRef,
    /// Registered existing callable.
    pub target: CallableId,
    /// Static key.
    pub key: StaticValueRef,
    /// Static metadata.
    pub metadata: StaticValueRef,
    /// Closed typed publish specialization.
    pub evidence: StagedCallEvidence,
}

/// The immutable, validated attribute installation of one declaration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FrozenAttributePlan {
    owner: DeclarationId,
    hidden_slots: Box<[HiddenSlot]>,
    representations: BTreeMap<AttributeStorageId, (ApplicationRef, StaticValueRef, StagedCallEvidence)>,
    /// Frozen class-wide dynamic mediators. These remain explicit even when the
    /// declaration owns no local executable callables, because inherited
    /// publication closure is projected after semantic route composition.
    class_wide: Box<[Mediator]>,
    chains: BTreeMap<CallableId, ExecutableChain>,
    registrations: Box<[RegistrationRecord]>,
}

impl FrozenAttributePlan {
    /// The host declaration.
    pub fn owner(&self) -> &DeclarationId {
        &self.owner
    }

    /// Hidden slots in declaration-local reservation order.
    pub fn hidden_slots(&self) -> &[HiddenSlot] {
        &self.hidden_slots
    }

    /// The slot reserved by `application` under `key`.
    pub fn slot(&self, application: &ApplicationRef, key: &str) -> Option<&HiddenSlot> {
        self.hidden_slots.iter().find(|slot| slot.application.id == application.id && &*slot.key == key)
    }

    /// Physical representation of one storage target.
    pub fn representation(&self, storage: &AttributeStorageId) -> Option<StaticValueRef> {
        self.representations.get(storage).map(|(_, value, _)| *value)
    }

    /// Checked protocol authority of one physical representation.
    pub fn representation_evidence(&self, storage: &AttributeStorageId) -> Option<&StagedCallEvidence> {
        self.representations.get(storage).map(|(_, _, evidence)| evidence)
    }

    /// Every physical representation in canonical storage-identity order.
    ///
    /// The application is retained alongside the static representation value
    /// so lowering can preserve provenance without reopening the transaction.
    pub fn representations(&self) -> impl Iterator<Item = (&AttributeStorageId, &ApplicationRef, StaticValueRef, &StagedCallEvidence)> {
        self.representations
            .iter()
            .map(|(storage, (application, value, evidence))| (storage, application, *value, evidence))
    }

    /// Whether the plan replaces physical backing for any existing logical storage.
    pub fn has_representations(&self) -> bool {
        !self.representations.is_empty()
    }

    /// Dynamic mediators installed by DynamicClassContext.interceptAll.
    pub fn class_wide_mediators(&self) -> &[Mediator] {
        &self.class_wide
    }

    /// The executable chain of one callable, when any wrapper or provider applies.
    pub fn chain(&self, callable: &CallableId) -> Option<&ExecutableChain> {
        self.chains.get(callable)
    }

    /// Every executable chain.
    pub fn chains(&self) -> impl Iterator<Item = (&CallableId, &ExecutableChain)> {
        self.chains.iter()
    }

    /// Published registrations in canonical order.
    pub fn registrations(&self) -> &[RegistrationRecord] {
        &self.registrations
    }

    /// Whether the plan publishes one or more typed registration records.
    pub fn has_registrations(&self) -> bool {
        !self.registrations.is_empty()
    }

    /// Whether the plan installs nothing.
    pub fn is_empty(&self) -> bool {
        self.hidden_slots.is_empty() && self.representations.is_empty() && self.class_wide.is_empty() && self.chains.is_empty() && self.registrations.is_empty()
    }
}

/// Uncommitted effect log of one declaration.
#[derive(Debug)]
pub struct DeclarationTransaction {
    surface: Arc<DeclaredSurface>,
    effects: Vec<AttributeEffect>,
}

impl DeclarationTransaction {
    /// Opens a transaction over one declared surface.
    pub fn new(surface: Arc<DeclaredSurface>) -> Self {
        Self { surface, effects: Vec::new() }
    }

    /// Appends one normalized effect. Validation is deferred to commit.
    pub fn record(&mut self, effect: AttributeEffect) {
        self.effects.push(effect);
    }

    /// Number of recorded effects.
    pub fn len(&self) -> usize {
        self.effects.len()
    }

    /// Whether no effect was recorded.
    pub fn is_empty(&self) -> bool {
        self.effects.is_empty()
    }

    /// Validates every effect together and freezes the plan, or returns every
    /// conflict. Nothing is published on failure.
    pub fn commit(mut self) -> Result<FrozenAttributePlan, Vec<PlanConflict>> {
        let surface = self.surface.clone();
        // Canonical composition order: application ordinal, then issue order.
        self.effects.sort_by_key(|effect| effect.application().ordinal);
        let mut conflicts = Vec::new();
        let owner = surface.owner.name.to_string();
        let mut slots: Vec<HiddenSlot> = Vec::new();
        let mut representations: BTreeMap<AttributeStorageId, (ApplicationRef, StaticValueRef, StagedCallEvidence)> = BTreeMap::new();
        let mut providers: BTreeMap<CallableId, (ApplicationRef, WrapperFrame, StaticValueRef, StagedCallEvidence)> = BTreeMap::new();
        let mut dynamic: BTreeMap<CallableId, Vec<Mediator>> = BTreeMap::new();
        let mut class_wide: Vec<Mediator> = Vec::new();
        let mut transforms: BTreeMap<CallableId, Vec<Mediator>> = BTreeMap::new();
        let mut registrations = Vec::new();
        let mut lookups = Vec::new();

        let surface_mutation = |application: &ApplicationRef, target: String| PlanConflict::SurfaceMutation {
            application: application.clone(),
            target,
            owner: owner.clone(),
        };
        let callable_exists = |callable: &CallableId| surface.executable.contains(callable) || surface.pending.contains(callable);

        for effect in self.effects {
            match effect {
                AttributeEffect::Reserve { application, key, logical } => {
                    if matches!(&application.id.owner, telos_semantic::attribute_analysis::AttributeOwnerId::Callable(callable) if callable.side.is_class()) {
                        conflicts.push(PlanConflict::StorageIllegal {
                            application,
                            first: None,
                            reason: format!("cannot reserve hidden instance state `{key}` on a class-side callable"),
                        });
                        continue;
                    }
                    if surface.kind == HostKind::Data {
                        conflicts.push(PlanConflict::StorageIllegal {
                            application,
                            first: None,
                            reason: format!("cannot reserve hidden mutable state `{key}` on data `{owner}`: data state is component-complete"),
                        });
                        continue;
                    }
                    if let Some(first) = slots.iter().find(|slot| slot.application.id == application.id && slot.key == key) {
                        conflicts.push(PlanConflict::ImplementationConflict {
                            application,
                            reason: format!("reserves slot key `{key}` twice (first reserved at {:?})", first.application.range),
                        });
                        continue;
                    }
                    slots.push(HiddenSlot { application, key, logical });
                }
                AttributeEffect::Represent {
                    application,
                    storage,
                    representation,
                    evidence,
                } => {
                    if !surface.storage.contains(&storage) {
                        conflicts.push(surface_mutation(&application, format!("storage `{}`", storage)));
                        continue;
                    }
                    if let Some((first, _, _)) = representations.get(&storage) {
                        conflicts.push(PlanConflict::StorageIllegal {
                            first: Some(first.clone()),
                            reason: format!("represents storage `{}`, which `@{}` already represents", storage, first.id.name),
                            application,
                        });
                        continue;
                    }
                    representations.insert(storage, (application, representation, evidence));
                }
                AttributeEffect::LayoutLookup { application, key, logical } => lookups.push((application, key, logical)),
                AttributeEffect::Transform {
                    application,
                    target,
                    frame,
                    transformer,
                    evidence,
                } => {
                    if surface.pending.contains(&target) && !surface.executable.contains(&target) {
                        // A pending body is transformable only once provided;
                        // checked after providers are collected.
                    } else if !surface.executable.contains(&target) {
                        conflicts.push(surface_mutation(&application, format!("`{}`", target.selector.encode())));
                        continue;
                    }
                    transforms.entry(target).or_default().push(Mediator {
                        application,
                        tier: MediationTier::Implementation,
                        frame,
                        value: transformer,
                        evidence,
                    });
                }
                AttributeEffect::Provide {
                    application,
                    target,
                    frame,
                    body,
                    evidence,
                } => {
                    if !surface.pending.contains(&target) {
                        if surface.executable.contains(&target) {
                            conflicts.push(PlanConflict::ImplementationConflict {
                                reason: format!("provides a body for `{}`, which already has one", target.selector.encode()),
                                application,
                            });
                        } else {
                            conflicts.push(surface_mutation(&application, format!("`{}`", target.selector.encode())));
                        }
                        continue;
                    }
                    if let Some((first, _, _, _)) = providers.get(&target) {
                        conflicts.push(PlanConflict::PendingProviderAmbiguous {
                            first: first.clone(),
                            target: target.selector.encode(),
                            application,
                        });
                        continue;
                    }
                    providers.insert(target, (application, frame, body, evidence));
                }
                AttributeEffect::Intercept {
                    application,
                    target,
                    interceptor,
                    evidence,
                } => {
                    let mediator = Mediator {
                        application: application.clone(),
                        tier: MediationTier::Dynamic,
                        frame: WrapperFrame::Callable,
                        value: interceptor,
                        evidence,
                    };
                    match target {
                        InterceptTarget::ClassWide => class_wide.push(mediator),
                        InterceptTarget::Callable(callable) if callable_exists(&callable) => dynamic.entry(callable).or_default().push(mediator),
                        InterceptTarget::Callable(callable) => conflicts.push(surface_mutation(&application, format!("`{}`", callable.selector.encode()))),
                    }
                }
                AttributeEffect::Publish {
                    application,
                    target,
                    key,
                    metadata,
                    evidence,
                } => {
                    if !callable_exists(&target) {
                        conflicts.push(surface_mutation(&application, format!("`{}`", target.selector.encode())));
                        continue;
                    }
                    registrations.push(RegistrationRecord {
                        application,
                        target,
                        key,
                        metadata,
                        evidence,
                    });
                }
            }
        }

        for (application, key, logical) in lookups {
            match slots.iter().find(|slot| slot.application.id == application.id && slot.key == key) {
                None => conflicts.push(PlanConflict::ImplementationConflict {
                    reason: format!("reads slot `{key}`, which this application did not reserve"),
                    application,
                }),
                Some(slot) if slot.logical != logical => conflicts.push(PlanConflict::ImplementationConflict {
                    reason: format!("reads slot `{key}` at a different type than it reserved"),
                    application,
                }),
                Some(_) => {}
            }
        }
        for pending in &surface.pending {
            if !providers.contains_key(pending) {
                conflicts.push(PlanConflict::PendingProviderUnsatisfied {
                    target: pending.selector.encode(),
                    range: surface.pending_ranges.get(pending).copied(),
                });
            }
        }
        if !conflicts.is_empty() {
            return Err(conflicts);
        }

        // Assemble chains: dynamic (class-wide and per-callable interleaved by
        // application order) → implementation transforms → body.
        let mut chains = BTreeMap::new();
        let all = surface.executable.iter().chain(surface.pending.iter()).collect::<BTreeSet<_>>();
        for callable in all {
            let mut mediators = if surface.class_wide_targets.contains(callable) {
                class_wide.clone()
            } else {
                Vec::new()
            };
            mediators.extend(dynamic.remove(callable).unwrap_or_default());
            mediators.sort_by_key(|mediator| mediator.application.ordinal);
            let mut implementation = transforms.remove(callable).unwrap_or_default();
            implementation.sort_by_key(|mediator| mediator.application.ordinal);
            mediators.extend(implementation);
            let body = match providers.remove(callable) {
                Some((application, frame, body, evidence)) => ChainBody::Provided {
                    application,
                    frame,
                    body,
                    evidence,
                },
                None => ChainBody::Declared,
            };
            if mediators.is_empty() && body == ChainBody::Declared {
                continue;
            }
            chains.insert(
                callable.clone(),
                ExecutableChain {
                    mediators: mediators.into(),
                    body,
                },
            );
        }
        Ok(FrozenAttributePlan {
            owner: surface.owner.clone(),
            hidden_slots: slots.into(),
            representations,
            class_wide: class_wide.into_boxed_slice(),
            chains,
            registrations: registrations.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_common::selector::Selector;
    use telos_semantic::identity::{DispatchSide, ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
    use telos_semantic::static_value::StaticValueStore;

    struct Fixture {
        values: StaticValueStore,
        owner: DeclarationId,
    }

    impl Fixture {
        fn new() -> Self {
            let module = ModuleId::resolved(
                ResolvedProjectId::from_raw(9),
                ModulePath::from_components(vec![ModuleComponent::from_identifier("plan").unwrap()]),
            );
            Self {
                values: StaticValueStore::new(),
                owner: DeclarationId::new(module, "Counter".into()),
            }
        }
        fn value(&mut self, n: i64) -> StaticValueRef {
            self.values.intern_int(n)
        }
        fn callable(&self, name: &str) -> CallableId {
            CallableId::new(self.owner.clone(), Selector::getter(name).unwrap(), DispatchSide::Instance)
        }
        fn field(&self, name: &str) -> AttributeStorageId {
            AttributeStorageId::Field(telos_semantic::identity::FieldId::new(self.owner.clone(), name, DispatchSide::Instance))
        }
        fn surface(&self, kind: HostKind, pending: &[&str]) -> Arc<DeclaredSurface> {
            Arc::new(DeclaredSurface {
                owner: self.owner.clone(),
                kind,
                storage: [self.field("_count")].into_iter().collect(),
                executable: ["count", "reset"].into_iter().map(|name| self.callable(name)).collect(),
                class_wide_targets: ["count", "reset"].into_iter().map(|name| self.callable(name)).collect(),
                pending: pending.iter().map(|name| self.callable(name)).collect(),
                pending_ranges: BTreeMap::new(),
            })
        }
    }

    fn app(ordinal: u32, name: &str) -> ApplicationRef {
        ApplicationRef {
            ordinal,
            id: AttributeApplicationId {
                owner: telos_semantic::attribute_analysis::AttributeOwnerId::Module(ModuleId::universe_root()),
                declaration: DeclarationId::new(ModuleId::universe_root(), name.into()),
                name: name.into(),
                occurrence: ordinal,
            },
            range: SourceRange::new(ordinal as usize * 10, ordinal as usize * 10 + 5),
        }
    }

    fn codes(conflicts: &[PlanConflict]) -> Vec<&'static str> {
        conflicts.iter().map(PlanConflict::code).collect()
    }

    #[test]
    fn tiers_order_dynamic_before_implementation_regardless_of_source_order() {
        let mut f = Fixture::new();
        let (t, i, t2) = (f.value(1), f.value(2), f.value(3));
        let mut tx = DeclarationTransaction::new(f.surface(HostKind::Class, &[]));
        // Source order: transform (0), intercept (1), transform (2).
        tx.record(AttributeEffect::Transform {
            application: app(0, "memo"),
            target: f.callable("count"),
            frame: WrapperFrame::Callable,
            transformer: t,
            evidence: StagedCallEvidence::default(),
        });
        tx.record(AttributeEffect::Intercept {
            application: app(1, "trace"),
            target: InterceptTarget::Callable(f.callable("count")),
            interceptor: i,
            evidence: StagedCallEvidence::default(),
        });
        tx.record(AttributeEffect::Transform {
            application: app(2, "log"),
            target: f.callable("count"),
            frame: WrapperFrame::Callable,
            transformer: t2,
            evidence: StagedCallEvidence::default(),
        });
        let plan = tx.commit().expect("legal plan");
        let chain = plan.chain(&f.callable("count")).expect("chain");
        let order = chain.mediators.iter().map(|m| (m.tier, &*m.application.id.name)).collect::<Vec<_>>();
        assert_eq!(
            order,
            vec![
                (MediationTier::Dynamic, "trace"),
                (MediationTier::Implementation, "memo"),
                (MediationTier::Implementation, "log")
            ]
        );
        assert_eq!(chain.tier_boundary(), 1);
        assert_eq!(chain.body, ChainBody::Declared);
        assert!(plan.chain(&f.callable("reset")).is_none(), "untouched callables keep no chain");
    }

    #[test]
    fn class_wide_mediation_reaches_every_declared_callable_in_application_order() {
        let mut f = Fixture::new();
        let (a, b) = (f.value(1), f.value(2));
        let mut tx = DeclarationTransaction::new(f.surface(HostKind::Class, &[]));
        tx.record(AttributeEffect::Intercept {
            application: app(1, "audit"),
            target: InterceptTarget::ClassWide,
            interceptor: a,
            evidence: StagedCallEvidence::default(),
        });
        tx.record(AttributeEffect::Intercept {
            application: app(0, "gate"),
            target: InterceptTarget::Callable(f.callable("reset")),
            interceptor: b,
            evidence: StagedCallEvidence::default(),
        });
        let plan = tx.commit().unwrap();
        assert_eq!(plan.chains().count(), 2);
        let reset = plan.chain(&f.callable("reset")).unwrap();
        assert_eq!(
            reset.mediators.iter().map(|m| &*m.application.id.name).collect::<Vec<_>>(),
            vec!["gate", "audit"]
        );
    }

    #[test]
    fn class_wide_mediation_survives_without_local_executable_members() {
        let mut f = Fixture::new();
        let interceptor = f.value(7);
        let mut surface = (*f.surface(HostKind::Class, &[])).clone();
        surface.executable.clear();
        surface.pending.clear();

        let mut tx = DeclarationTransaction::new(Arc::new(surface));
        tx.record(AttributeEffect::Intercept {
            application: app(0, "audit"),
            target: InterceptTarget::ClassWide,
            interceptor,
            evidence: StagedCallEvidence::default(),
        });
        let plan = tx.commit().expect("class-wide publication is independent of local member count");

        assert_eq!(plan.class_wide_mediators().len(), 1);
        assert_eq!(plan.class_wide_mediators()[0].value, interceptor);
        assert_eq!(plan.chains().count(), 0, "no synthetic source-callable chain is fabricated");
        assert!(!plan.is_empty(), "inherited publication work keeps the frozen plan live");
    }

    #[test]
    fn hidden_slots_follow_source_fields_and_are_application_owned() {
        let f = Fixture::new();
        let mut tx = DeclarationTransaction::new(f.surface(HostKind::Class, &[]));
        tx.record(AttributeEffect::Reserve {
            application: app(0, "signal"),
            key: "value".into(),
            logical: TypeId(1),
        });
        tx.record(AttributeEffect::Reserve {
            application: app(1, "lazy"),
            key: "value".into(),
            logical: TypeId(2),
        });
        tx.record(AttributeEffect::LayoutLookup {
            application: app(1, "lazy"),
            key: "value".into(),
            logical: TypeId(2),
        });
        let plan = tx.commit().unwrap();
        assert_eq!(plan.hidden_slots().iter().map(|slot| slot.application.ordinal).collect::<Vec<_>>(), vec![0, 1]);
        assert_eq!(
            plan.slot(&app(1, "lazy"), "value").unwrap().logical,
            TypeId(2),
            "same key in different applications is distinct"
        );
    }
    #[test]
    fn class_side_application_cannot_publish_hidden_layout_or_chain() {
        let mut f = Fixture::new();
        let value = f.value(1);
        let callable = CallableId::new(f.owner.clone(), Selector::getter("count").unwrap(), DispatchSide::Class);
        let mut surface = (*f.surface(HostKind::Class, &[])).clone();
        surface.executable.insert(callable.clone());
        let mut application = app(0, "classState");
        application.id.owner = telos_semantic::attribute_analysis::AttributeOwnerId::Callable(callable.clone());
        let mut tx = DeclarationTransaction::new(Arc::new(surface));
        tx.record(AttributeEffect::Reserve {
            application: application.clone(),
            key: "slot".into(),
            logical: TypeId(1),
        });
        tx.record(AttributeEffect::Intercept {
            application,
            target: InterceptTarget::Callable(callable),
            interceptor: value,
            evidence: StagedCallEvidence::default(),
        });
        assert_eq!(codes(&tx.commit().unwrap_err()), vec!["attribute.storage-illegal"]);
    }

    #[test]
    fn data_hosts_reject_hidden_mutable_state() {
        let f = Fixture::new();
        let mut tx = DeclarationTransaction::new(f.surface(HostKind::Data, &[]));
        tx.record(AttributeEffect::Reserve {
            application: app(0, "cache"),
            key: "memo".into(),
            logical: TypeId(1),
        });
        assert_eq!(codes(&tx.commit().unwrap_err()), vec!["attribute.storage-illegal"]);
    }

    #[test]
    fn slot_lookups_are_restricted_to_the_reserving_application() {
        let f = Fixture::new();
        let mut tx = DeclarationTransaction::new(f.surface(HostKind::Class, &[]));
        tx.record(AttributeEffect::Reserve {
            application: app(0, "signal"),
            key: "value".into(),
            logical: TypeId(1),
        });
        tx.record(AttributeEffect::LayoutLookup {
            application: app(1, "spy"),
            key: "value".into(),
            logical: TypeId(2),
        });
        tx.record(AttributeEffect::Reserve {
            application: app(0, "signal"),
            key: "value".into(),
            logical: TypeId(1),
        });
        assert_eq!(
            codes(&tx.commit().unwrap_err()),
            vec!["attribute.implementation-conflict", "attribute.implementation-conflict"]
        );
    }

    #[test]
    fn effects_cannot_create_members() {
        let mut f = Fixture::new();
        let v = f.value(1);
        let mut tx = DeclarationTransaction::new(f.surface(HostKind::Class, &[]));
        tx.record(AttributeEffect::Transform {
            application: app(0, "x"),
            target: f.callable("invented"),
            frame: WrapperFrame::Callable,
            transformer: v,
            evidence: StagedCallEvidence::default(),
        });
        tx.record(AttributeEffect::Intercept {
            application: app(0, "x"),
            target: InterceptTarget::Callable(f.callable("other")),
            interceptor: v,
            evidence: StagedCallEvidence::default(),
        });
        tx.record(AttributeEffect::Publish {
            application: app(0, "x"),
            target: f.callable("ghost"),
            key: v,
            metadata: v,
            evidence: StagedCallEvidence::default(),
        });
        tx.record(AttributeEffect::Represent {
            application: app(0, "x"),
            storage: f.field("_ghost"),
            representation: v,
            evidence: StagedCallEvidence::default(),
        });
        assert_eq!(codes(&tx.commit().unwrap_err()), vec!["attribute.surface-mutation"; 4]);
    }

    #[test]
    fn pending_bodies_need_exactly_one_provider() {
        let mut f = Fixture::new();
        let (a, b) = (f.value(1), f.value(2));
        let tx = DeclarationTransaction::new(f.surface(HostKind::Class, &["config"]));
        assert_eq!(codes(&tx.commit().unwrap_err()), vec!["attribute.pending-provider-unsatisfied"]);

        let mut tx = DeclarationTransaction::new(f.surface(HostKind::Class, &["config"]));
        tx.record(AttributeEffect::Provide {
            application: app(0, "env"),
            target: f.callable("config"),
            frame: WrapperFrame::Callable,
            body: a,
            evidence: StagedCallEvidence::default(),
        });
        tx.record(AttributeEffect::Provide {
            application: app(1, "rpc"),
            target: f.callable("config"),
            frame: WrapperFrame::Callable,
            body: b,
            evidence: StagedCallEvidence::default(),
        });
        let conflicts = tx.commit().unwrap_err();
        assert_eq!(codes(&conflicts), vec!["attribute.pending-provider-ambiguous"]);
        let PlanConflict::PendingProviderAmbiguous { application, first, .. } = &conflicts[0] else {
            unreachable!()
        };
        assert_eq!(
            (&*application.id.name, &*first.id.name),
            ("rpc", "env"),
            "primary span at the later application"
        );

        let mut tx = DeclarationTransaction::new(f.surface(HostKind::Class, &["config"]));
        tx.record(AttributeEffect::Provide {
            application: app(0, "env"),
            target: f.callable("config"),
            frame: WrapperFrame::Callable,
            body: a,
            evidence: StagedCallEvidence::default(),
        });
        tx.record(AttributeEffect::Transform {
            application: app(1, "memo"),
            target: f.callable("config"),
            frame: WrapperFrame::Callable,
            transformer: b,
            evidence: StagedCallEvidence::default(),
        });
        let plan = tx.commit().unwrap();
        let chain = plan.chain(&f.callable("config")).unwrap();
        assert!(matches!(chain.body, ChainBody::Provided { .. }));
        assert_eq!(chain.mediators.len(), 1, "a provided body is transformable");
    }

    #[test]
    fn providing_an_existing_body_is_rejected() {
        let mut f = Fixture::new();
        let v = f.value(1);
        let mut tx = DeclarationTransaction::new(f.surface(HostKind::Class, &[]));
        tx.record(AttributeEffect::Provide {
            application: app(0, "env"),
            target: f.callable("count"),
            frame: WrapperFrame::Callable,
            body: v,
            evidence: StagedCallEvidence::default(),
        });
        assert_eq!(codes(&tx.commit().unwrap_err()), vec!["attribute.implementation-conflict"]);
    }

    #[test]
    fn double_representation_is_rejected_and_commit_is_atomic() {
        let mut f = Fixture::new();
        let (a, b, c) = (f.value(1), f.value(2), f.value(3));
        let mut tx = DeclarationTransaction::new(f.surface(HostKind::Class, &[]));
        tx.record(AttributeEffect::Represent {
            application: app(0, "lazy"),
            storage: f.field("_count"),
            representation: a,
            evidence: StagedCallEvidence::default(),
        });
        tx.record(AttributeEffect::Transform {
            application: app(0, "lazy"),
            target: f.callable("count"),
            frame: WrapperFrame::Callable,
            transformer: c,
            evidence: StagedCallEvidence::default(),
        });
        tx.record(AttributeEffect::Represent {
            application: app(1, "weakish"),
            storage: f.field("_count"),
            representation: b,
            evidence: StagedCallEvidence::default(),
        });
        let conflicts = tx.commit().unwrap_err();
        assert_eq!(
            codes(&conflicts),
            vec!["attribute.storage-illegal"],
            "one conflict aborts the whole plan; no partial plan exists"
        );
    }

    #[test]
    fn registrations_are_recorded_in_canonical_order() {
        let mut f = Fixture::new();
        let (k1, k2, m) = (f.value(1), f.value(2), f.value(0));
        let mut tx = DeclarationTransaction::new(f.surface(HostKind::Class, &[]));
        tx.record(AttributeEffect::Publish {
            application: app(1, "route"),
            target: f.callable("reset"),
            key: k2,
            metadata: m,
            evidence: StagedCallEvidence::default(),
        });
        tx.record(AttributeEffect::Publish {
            application: app(0, "route"),
            target: f.callable("count"),
            key: k1,
            metadata: m,
            evidence: StagedCallEvidence::default(),
        });
        let plan = tx.commit().unwrap();
        assert_eq!(plan.registrations().iter().map(|r| r.key).collect::<Vec<_>>(), vec![k1, k2]);
        assert!(plan.chains().next().is_none(), "ATTR-API-REGISTRATION: registration does not alter dispatch");
    }
}
