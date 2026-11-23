//! Privileged attribute staging (attributes spec: `staging-and-const.md`,
//! `verification.md` §8 and §17.1).
//!
//! An attribute application is *privileged* when its checked constructed type
//! conforms to at least one privileged declaration protocol
//! ([`PrivilegedProtocol`]). Privilege is orthogonal to `Attribute`
//! attachment evidence (ATTR-API-ATTRIBUTE-ORTHOGONAL): the ordinary
//! attribute query still proves `Attribute` conformance, and this module only
//! adds the privileged facts.
//!
//! For every privileged application this module:
//!
//! 1. discovers the privileged protocol heads from the canonical conformance
//!    index, independent of target arguments and source order;
//! 2. forms the canonical declaration target views of the attributed
//!    declaration ([`TargetView`]) and selects, per protocol, the unique
//!    most-specific view whose exact `TraitRef` the canonical conformance
//!    resolver proves (ATTR-TARGET-MOST-SPECIFIC);
//! 3. reduces the complete construction as an ordinary static expression
//!    (ATTR-STATIC-CONFIG, ATTR-PRIVILEGED-STATIC); only `Reduced` is accepted
//!    and there is no passive fallback.
//!
//! The resulting [`PrivilegedAttributeApplication`] products are published in
//! the semantic snapshot and consumed by compiler declaration elaboration.

use crate::attribute_analysis::{AttributeArgumentId, AttributeOwnerId};
use crate::declarations::DeclarationTypeTable;
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::identity::{CallableId, DeclarationId, DispatchSide};
use crate::impls::{ConformanceEvidence, ConformanceIndex};
use crate::types::id::TypeId;
use crate::types::store::TypeStore;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use telos_common::range::SourceRange;
use telos_common::selector::SelectorKind;

/// Compiler-recognized privileged declaration protocol heads declared in
/// `universe.attribute`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PrivilegedProtocol {
    /// `LayoutDerive<R, Target>`: hidden/physical representation only.
    Layout,
    /// `ImplementationDerive<R, Target>`: existing-body transform and pending-body provision.
    Implementation,
    /// `RegistrationDerive<Target>`: typed framework registration.
    Registration,
    /// `DynamicBehavior<R, Target>`: declaration runtime mediation.
    Dynamic,
    /// `DynamicClassBehavior<R>`: class-wide declaration runtime mediation.
    DynamicClass,
}

impl Ord for PrivilegedProtocol {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.phase_rank().cmp(&other.phase_rank())
    }
}

impl PartialOrd for PrivilegedProtocol {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl PrivilegedProtocol {
    /// Canonical lifecycle phase order (`lifecycle.md` §2):
    /// `Layout -> Implementation -> Registration -> Dynamic -> DynamicClass`.
    pub const PHASE_ORDER: [Self; 5] = [Self::Layout, Self::Implementation, Self::Registration, Self::Dynamic, Self::DynamicClass];

    /// Every privileged protocol in canonical phase order.
    pub const ALL: [Self; 5] = Self::PHASE_ORDER;

    /// Canonical lifecycle rank of this protocol phase.
    pub const fn phase_rank(self) -> u8 {
        match self {
            Self::Layout => 0,
            Self::Implementation => 1,
            Self::Registration => 2,
            Self::Dynamic => 3,
            Self::DynamicClass => 4,
        }
    }

    /// Source name of the protocol trait in `universe.attribute`.
    pub const fn trait_name(self) -> &'static str {
        match self {
            Self::Layout => "LayoutDerive",
            Self::Implementation => "ImplementationDerive",
            Self::Dynamic => "DynamicBehavior",
            Self::DynamicClass => "DynamicClassBehavior",
            Self::Registration => "RegistrationDerive",
        }
    }

    /// Canonical trait declaration. Only this exact Universe declaration is
    /// privileged; a same-named user trait acquires no authority.
    pub fn declaration(self) -> DeclarationId {
        DeclarationId::new(crate::core_surface::universe_module(&["attribute"]), self.trait_name().into())
    }

    /// Recognizes a canonical privileged protocol declaration.
    pub fn from_declaration(declaration: &DeclarationId) -> Option<Self> {
        Self::ALL.into_iter().find(|protocol| &protocol.declaration() == declaration)
    }

    /// Builds this protocol's exact trait arguments for host `R` and one target view.
    fn trait_arguments(self, host: TypeId, view: &TargetView) -> Option<Box<[TypeId]>> {
        if view.kind.is_pending() && self != Self::Implementation {
            return None;
        }
        match self {
            Self::Layout | Self::Implementation | Self::Dynamic => Some([host, view.ty].into()),
            Self::Registration => Some([view.ty].into()),
            Self::DynamicClass => (view.kind == TargetViewKind::Class).then(|| [host].into()),
        }
    }
}

/// Canonical declaration target view kinds (`developer-api.md` §3).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TargetViewKind {
    /// `ClassTarget<R>`.
    Class,
    /// `DataTarget<D>`.
    Data,
    /// `CallableTarget<R, A, Out>`: the general view of every executable callable.
    Callable,
    /// `GetterTarget<R, T>`.
    Getter,
    /// `NullaryMethodTarget<R, Out>`.
    NullaryMethod,
    /// `UnaryMethodTarget<R, A, Out>`.
    UnaryMethod,
    /// `SetterTarget<R, T>`.
    Setter,
    /// `PendingCallableTarget<R, A, Out>`: declaration awaiting a provider.
    PendingCallable,
    /// `PendingGetterTarget<R, T>`: getter awaiting a provider.
    PendingGetter,
    /// `StorageTarget<R, T>`: physical backing of one logical stored property.
    Storage,
    MutableProperty,
    DataComponent,
    Parameter,
}

impl TargetViewKind {
    /// Source name of the target data type in `universe.attribute`.
    pub const fn type_name(self) -> &'static str {
        match self {
            Self::Class => "ClassTarget",
            Self::Data => "DataTarget",
            Self::Callable => "CallableTarget",
            Self::Getter => "GetterTarget",
            Self::NullaryMethod => "NullaryMethodTarget",
            Self::UnaryMethod => "UnaryMethodTarget",
            Self::Setter => "SetterTarget",
            Self::PendingCallable => "PendingCallableTarget",
            Self::PendingGetter => "PendingGetterTarget",
            Self::Storage => "StorageTarget",
            Self::MutableProperty => "MutablePropertyTarget",
            Self::DataComponent => "DataComponentTarget",
            Self::Parameter => "ParameterTarget",
        }
    }

    /// Whether this view can witness provider preflight.
    pub const fn is_pending(self) -> bool {
        matches!(self, Self::PendingCallable | Self::PendingGetter)
    }

    /// Canonical target type declaration.
    pub fn declaration(self) -> DeclarationId {
        DeclarationId::new(crate::core_surface::universe_module(&["attribute"]), self.type_name().into())
    }

    /// Whether `self` is a strict compiler target-view refinement of `other`.
    /// Callable refinements preserve the callable schema. Property and
    /// component refinements preserve the logical storage type.
    pub const fn refines(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::Getter | Self::NullaryMethod | Self::UnaryMethod | Self::Setter, Self::Callable)
                | (Self::PendingCallable, Self::Callable)
                | (Self::PendingGetter, Self::PendingCallable | Self::Getter | Self::Callable)
                | (Self::MutableProperty | Self::DataComponent, Self::Storage)
        )
    }
}

/// One canonical target view of the attributed declaration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TargetView {
    /// Which view this is.
    pub kind: TargetViewKind,
    /// The applied target type, e.g. `GetterTarget<Counter, Int>`.
    pub ty: TypeId,
}

/// Declaration facts the view former needs, independent of syntax.
#[derive(Clone, Debug)]
pub enum TargetShape {
    /// A class (`is_data == false`) or data declaration.
    Nominal {
        /// Whether the declaration is a `data` product.
        is_data: bool,
    },
    /// A callable declaration with its checked contract.
    Callable {
        /// Selector kind of the declaration.
        kind: SelectorKind,
        /// Canonical caller-facing parameter contracts, in declaration order.
        parameters: Box<[crate::signature::CallableParameterSemantic]>,
        /// Canonical argument contract, computed from the declaration.
        argument_pack: Option<TypeId>,
        /// Declared result type.
        result: TypeId,
        /// Whether this bodyless declaration is eligible for provider preflight.
        provider_eligible: bool,
    },
    /// A stored property with its logical type.
    Storage {
        /// Declared logical type.
        logical: TypeId,
        /// More specific view of this storage when the site is a property or component.
        refinement: Option<TargetViewKind>,
    },
    /// A single fixed parameter of a callable declaration.
    Parameter {
        /// Declared logical parameter type.
        logical: TypeId,
    },
}

/// One privileged protocol selected for an application, with its target view
/// and the exact conformance evidence that authorizes it.
#[derive(Clone, Debug)]
pub struct ProtocolApplication {
    /// The privileged protocol.
    pub protocol: PrivilegedProtocol,
    /// The unique most-specific applicable target view.
    pub view: TargetView,
    /// Exact canonical conformance evidence for `protocol` at `view`.
    pub evidence: Arc<ConformanceEvidence>,
}

/// Published staging product of one privileged attribute application.
#[derive(Clone, Debug)]
pub struct PrivilegedAttributeApplication {
    /// Stable identity of the attribute construction site.
    pub id: AttributeArgumentId,
    /// Stable identity of the application and its resolved attribute declaration.
    pub application_id: crate::attribute_analysis::AttributeApplicationId,
    /// Source range of the application, the primary diagnostic span.
    pub range: SourceRange,
    /// The checked constructed attribute type.
    pub attribute_type: TypeId,
    /// Nominal host `R` of the attributed declaration.
    pub host: TypeId,
    /// Canonical logical storage, when the site denotes storage.
    pub storage: Option<crate::attribute_analysis::AttributeStorageId>,
    /// Every discovered protocol head, in canonical order.
    pub protocol_heads: Box<[PrivilegedProtocol]>,
    /// The applicable protocol phases, in canonical order. Empty when
    /// applicability failed (see `diagnostics`).
    pub protocols: Box<[ProtocolApplication]>,
    /// The reduced closed static configuration value; `None` iff the
    /// application is rejected.
    pub configuration: Option<crate::static_value::StaticValueRef>,
    /// Staging diagnostics for this application.
    pub diagnostics: Arc<[SemanticDiagnostic]>,
    /// Executed privileged hooks in canonical phase order. Empty when the
    /// application or a sibling application on the same declaration failed
    /// staging (ATTR-STATIC-BEFORE-HOOK). Execution of an application stops at
    /// its first non-completed hook.
    pub hooks: Box<[crate::attribute_context::StagedHook]>,
}

/// The nominal host declaration of one attribute application.
pub fn host_declaration(id: &AttributeArgumentId) -> Option<DeclarationId> {
    id.owner.declaration().cloned()
}

/// Freezes the receiver-relative publication closure after class-wide hooks
/// have issued effects and abstract member requirements have been resolved.
pub(crate) fn class_wide_attribute_targets(
    applications: &BTreeMap<AttributeArgumentId, Arc<PrivilegedAttributeApplication>>,
    dispatch: &crate::dispatch::SurfaceDispatchResolver,
    hierarchy: &dyn crate::types::relation::TypeHierarchy,
    signatures: &crate::signature::CallableSignatureTable,
    instantiation: &crate::class_instantiation::ClassInstantiationTable,
    constructors: &crate::signature::ConstructorInitializationTable,
) -> BTreeMap<DeclarationId, BTreeSet<CallableId>> {
    use crate::attribute_context::{HookOutcome, StagedHookEffect};

    let hosts = applications
        .values()
        .filter_map(|application| {
            let AttributeOwnerId::Declaration(host) = &application.id.owner else {
                return None;
            };
            application
                .hooks
                .iter()
                .any(|hook| {
                    matches!(&hook.outcome, HookOutcome::Completed(effects)
                    if effects.iter().any(|effect| matches!(effect, StagedHookEffect::Intercept { class_wide: true, .. })))
                })
                .then_some(host)
        })
        .collect::<BTreeSet<_>>();

    if hosts.is_empty() {
        return BTreeMap::new();
    }
    // Constructor factories and their paired initializers use the separate
    // construction protocol, outside ordinary intercepted sends.
    let constructor_callables = constructors
        .iter()
        .flat_map(|(factory, product)| [factory, &product.initializer])
        .collect::<BTreeSet<_>>();

    hosts
        .into_iter()
        .map(|host| {
            let class = instantiation.get(host);
            let mut targets = BTreeSet::new();
            for side in [DispatchSide::Instance, DispatchSide::Class] {
                targets.extend(dispatch.effective_direct_callables(hierarchy, host, side));
                for route in dispatch.effective_routes_for(host, side) {
                    targets.extend(route.arms.iter().map(|arm| arm.arm.source_callable.clone()));
                }
            }
            targets.retain(|target| {
                !constructor_callables.contains(target)
                    && signatures
                        .get(target)
                        .is_some_and(|signature| !signature.is_intrinsic && signature.implementation.is_telos())
                    && !class.is_some_and(|class| class.unresolved.iter().any(|requirement| &requirement.callable == target))
            });
            (host.clone(), targets)
        })
        .collect()
}

/// Diagnostic for a hook that rejected or could not execute.
pub fn hook_failure(
    id: &AttributeArgumentId,
    protocol: PrivilegedProtocol,
    outcome: &crate::attribute_context::HookOutcome,
    range: SourceRange,
) -> Option<SemanticDiagnostic> {
    use crate::attribute_context::HookOutcome;
    let (code, message) = match outcome {
        HookOutcome::Completed(_) => return None,
        HookOutcome::Rejected(message) => (
            DiagnosticCode::AttributeHookRejected,
            format!(
                "attribute `@{}` rejected this declaration in `{}`: {message}",
                id.attribute_name,
                protocol.trait_name()
            ),
        ),
        HookOutcome::Failed(cause) => (
            DiagnosticCode::AttributeHookNonStatic,
            format!(
                "attribute `@{}` hook of `{}` is not statically executable: {cause}",
                id.attribute_name,
                protocol.trait_name()
            ),
        ),
    };
    Some(SemanticDiagnostic::error_in(id.module().clone(), code, message, range))
}

impl PrivilegedAttributeApplication {
    /// Whether this application passed every staging check and may proceed
    /// to privileged hook execution.
    pub fn is_admitted(&self) -> bool {
        self.configuration.is_some() && self.diagnostics.iter().all(|d| d.severity != crate::diagnostic::DiagnosticSeverity::Error)
    }

    /// The selected application for one protocol phase, if any.
    pub fn protocol(&self, protocol: PrivilegedProtocol) -> Option<&ProtocolApplication> {
        self.protocols.iter().find(|application| application.protocol == protocol)
    }
}

/// Declaration-only callables whose body is deferred to admitted derivations,
/// with the exact directly attached applications that claimed provider eligibility.
pub type PendingAttributeProviders = std::collections::BTreeMap<crate::identity::CallableId, Vec<AttributeArgumentId>>;

/// Identifies declarations that may expose a pending view to preflight.
/// The provider frame publishes the nominal instance receiver, so class-side
/// callables require a separate receiver contract before they can be pending.
pub(crate) fn provider_eligible_callables(classes: &std::collections::BTreeMap<DeclarationId, &telos_ast::ast::ClassDef>) -> BTreeSet<CallableId> {
    use crate::checker::declaration_signature::callable_ids_for_members;
    use crate::class_instantiation::class_member_is_requirement;
    use telos_ast::ast::ClassMember;

    let mut eligible = BTreeSet::new();
    for (owner, class) in classes {
        if class.is_abstract || class.implementation != telos_ast::ast::ImplementationKind::Telos {
            continue;
        }
        let identities = callable_ids_for_members(owner, &class.members);
        for (member, id) in class.members.iter().zip(identities) {
            if matches!(member, ClassMember::Method(_) | ClassMember::Getter(_))
                && class_member_is_requirement(member)
                && let Some(id) = id
                && id.side == DispatchSide::Instance
            {
                eligible.insert(id);
            }
        }
    }
    eligible
}

pub(crate) fn provider_preflight(applications: &BTreeMap<AttributeArgumentId, Arc<PrivilegedAttributeApplication>>) -> PendingAttributeProviders {
    let mut pending = PendingAttributeProviders::new();
    for (id, application) in applications {
        let AttributeOwnerId::Callable(callable) = &id.owner else { continue };
        if application.is_admitted()
            && application
                .protocol(PrivilegedProtocol::Implementation)
                .is_some_and(|selected| selected.view.kind.is_pending())
        {
            pending.entry(callable.clone()).or_default().push(id.clone());
        }
    }
    pending
}

/// Discovers the privileged protocol heads an attribute type conforms to,
/// ordered by [`PrivilegedProtocol::PHASE_ORDER`].
///
/// Head discovery matches eligible source conformances by trait declaration
/// and nominal target origin only. Target arguments are decided later by
/// [`select_protocol_view`].
pub fn discover_protocol_heads(index: &ConformanceIndex, store: &TypeStore, attribute_type: TypeId) -> Box<[PrivilegedProtocol]> {
    let Some(origin) = store.nominal_origin_declaration(attribute_type) else {
        return Box::new([]);
    };
    let discovered: BTreeSet<PrivilegedProtocol> = index
        .iter()
        .filter(|(_, contribution)| contribution.is_lookup_eligible())
        .filter_map(|(_, contribution)| {
            let protocol = PrivilegedProtocol::from_declaration(&contribution.trait_ref.declaration)?;
            (store.nominal_origin_declaration(contribution.target_head) == Some(origin)).then_some(protocol)
        })
        .collect();
    PrivilegedProtocol::PHASE_ORDER
        .into_iter()
        .filter(|protocol| discovered.contains(protocol))
        .collect()
}

/// Applies one Universe target type constructor to its arguments.
fn apply_view(store: &mut TypeStore, declarations: &DeclarationTypeTable, kind: TargetViewKind, arguments: &[TypeId]) -> Option<TargetView> {
    let origin = declarations.form(&kind.declaration())?;
    let ty = store.apply_type_form(origin, arguments).ok()?;
    Some(TargetView { kind, ty })
}

/// Forms every canonical target view of one declaration, most specific first.
pub fn target_views(store: &mut TypeStore, declarations: &DeclarationTypeTable, host: TypeId, shape: &TargetShape) -> Vec<TargetView> {
    let mut views = Vec::new();
    match shape {
        TargetShape::Nominal { is_data } => {
            let kind = if *is_data { TargetViewKind::Data } else { TargetViewKind::Class };
            views.extend(apply_view(store, declarations, kind, &[host]));
        }
        TargetShape::Storage { logical, refinement } => {
            if let Some(kind) = refinement {
                views.extend(apply_view(store, declarations, *kind, &[host, *logical]));
            }
            views.extend(apply_view(store, declarations, TargetViewKind::Storage, &[host, *logical]));
        }
        TargetShape::Callable {
            kind,
            parameters,
            argument_pack,
            result,
            provider_eligible,
        } => {
            let specialized = match (kind, parameters.as_ref()) {
                (SelectorKind::Getter, []) => apply_view(store, declarations, TargetViewKind::Getter, &[host, *result]),
                (SelectorKind::Method, []) => apply_view(store, declarations, TargetViewKind::NullaryMethod, &[host, *result]),
                (kind @ (SelectorKind::Setter | SelectorKind::Method), [parameter])
                    if parameter.rest == telos_ast::ast::RestMode::None && parameter.external_label.is_none() =>
                {
                    let argument = known_declared_type(&parameter.declared_type);
                    match (kind, argument) {
                        (SelectorKind::Setter, Some(argument)) => apply_view(store, declarations, TargetViewKind::Setter, &[host, argument]),
                        (_, Some(argument)) => apply_view(store, declarations, TargetViewKind::UnaryMethod, &[host, argument, *result]),
                        (_, None) => None,
                    }
                }
                _ => None,
            };
            if *provider_eligible && *kind == SelectorKind::Getter && parameters.is_empty() {
                views.extend(apply_view(store, declarations, TargetViewKind::PendingGetter, &[host, *result]));
            }
            views.extend(specialized);
            if let Some(pack) = *argument_pack {
                if *provider_eligible {
                    views.extend(apply_view(store, declarations, TargetViewKind::PendingCallable, &[host, pack, *result]));
                }
                views.extend(apply_view(store, declarations, TargetViewKind::Callable, &[host, pack, *result]));
            }
        }
        TargetShape::Parameter { logical } => {
            views.extend(apply_view(store, declarations, TargetViewKind::Parameter, &[*logical]));
        }
    }
    views
}

/// Forms the proper Pack type accepted by the callable, including the fixed
/// prefix and declared rest contract of each lane.
pub(crate) fn declared_argument_pack(store: &mut TypeStore, parameters: &[crate::signature::CallableParameterSemantic]) -> Option<TypeId> {
    use crate::signature::{ParameterContract, RestValueContract};
    use crate::types::store::{AnonymousTupleRemainder, LabeledTypePackElement, PackTypeElement};
    use telos_ast::ast::RestMode;

    let mut positionals = Vec::new();
    let mut labeled = Vec::new();
    let mut positional_remainder = AnonymousTupleRemainder::None;
    let mut labeled_remainder = AnonymousTupleRemainder::None;
    let mut positional_lanes = Vec::new();
    let mut labeled_lanes = Vec::new();
    for parameter in parameters {
        match &parameter.contract {
            ParameterContract::Fixed(fact) => {
                let ty = known_declared_type(fact)?;
                match &parameter.external_label {
                    Some(label) => labeled.push(PackTypeElement::labeled(label.clone(), ty)),
                    None => positionals.push(PackTypeElement::unlabeled(ty)),
                }
            }
            ParameterContract::Rest { mode, contract } => {
                let has_positionals = matches!(mode, RestMode::Positional | RestMode::Complete);
                let has_labels = matches!(mode, RestMode::Labeled | RestMode::Complete);
                let remainder = match contract {
                    RestValueContract::Unconstrained => AnonymousTupleRemainder::Unconstrained,
                    RestValueContract::Element(fact) => AnonymousTupleRemainder::Typed(known_declared_type(fact)?),
                    RestValueContract::Lane(ty) => {
                        if store.is_abstract_whole_pack_operand(*ty) && parameters.len() == 1 && *mode == RestMode::Complete {
                            return Some(*ty);
                        }
                        if has_positionals {
                            positional_lanes.push(store.project_positionals(*ty).ok()?);
                        }
                        if has_labels {
                            labeled_lanes.push(store.project_labeled(*ty).ok()?);
                        }
                        continue;
                    }
                    RestValueContract::Invalid(_) => return None,
                };
                if has_positionals {
                    positional_remainder = remainder;
                }
                if has_labels {
                    labeled_remainder = remainder;
                }
            }
        }
    }
    if positional_lanes.is_empty() && labeled_lanes.is_empty() {
        positionals.extend(labeled);
        return store.open_pack(positionals.into_boxed_slice(), positional_remainder, labeled_remainder).ok();
    }

    // Symbolic pack lanes retain their identities via the same concatenation
    // used for ordinary Pack type formation. Open anonymous remainders have
    // no equivalent symbolic lane representation.
    if positional_remainder != AnonymousTupleRemainder::None || labeled_remainder != AnonymousTupleRemainder::None {
        return None;
    }
    let fixed_positionals = store.type_pack(positionals.into_iter().map(|element| element.ty).collect()).ok()?;
    let fixed_labeled = store
        .labeled_type_pack(
            labeled
                .into_iter()
                .map(|element| LabeledTypePackElement {
                    label: element.label.expect("labeled lane"),
                    element: element.ty,
                })
                .collect(),
        )
        .ok()?;
    positional_lanes.insert(0, fixed_positionals);
    labeled_lanes.insert(0, fixed_labeled);
    let positionals = store.type_pack_concat(&positional_lanes).ok()?;
    let labeled = store.labeled_type_pack_concat(&labeled_lanes).ok()?;
    store.pack_from_packs(positionals, labeled).ok()
}

/// Outcome of target-view applicability for one protocol phase.
#[derive(Clone, Debug)]
pub enum ViewSelection {
    /// The unique most-specific applicable view.
    Selected(TargetView, Arc<ConformanceEvidence>),
    /// No view of the declaration is applicable.
    Inapplicable,
    /// Several applicable views are pairwise incomparable.
    Ambiguous(Vec<TargetViewKind>),
}

/// Selects the unique most-specific applicable view for one protocol.
///
/// `prove` resolves exact canonical conformance evidence for the attribute
/// type at one trait reference; selection never inspects source order.
pub fn select_protocol_view(
    protocol: PrivilegedProtocol,
    host: TypeId,
    views: &[TargetView],
    prove: &mut dyn FnMut(&crate::traits::TraitRef) -> Option<Arc<ConformanceEvidence>>,
) -> ViewSelection {
    let mut applicable = Vec::new();
    for view in views {
        let Some(arguments) = protocol.trait_arguments(host, view) else { continue };
        let trait_ref = crate::traits::TraitRef::new(protocol.declaration(), arguments.into_vec());
        if let Some(evidence) = prove(&trait_ref) {
            applicable.push((*view, evidence));
        }
    }
    let maximal = applicable
        .iter()
        .filter(|(view, _)| !applicable.iter().any(|(other, _)| other.kind.refines(view.kind)))
        .cloned()
        .collect::<Vec<_>>();
    match maximal.as_slice() {
        [] => ViewSelection::Inapplicable,
        [(view, evidence)] => ViewSelection::Selected(*view, evidence.clone()),
        many => ViewSelection::Ambiguous(many.iter().map(|(view, _)| view.kind).collect()),
    }
}

/// The canonical type of a declared type fact, when it is known.
pub fn known_declared_type(fact: &crate::declaration_type::DeclaredTypeFact) -> Option<TypeId> {
    match &fact.state {
        crate::declaration_type::DeclaredTypeState::Known(crate::types::TypeTerm::Canonical(ty)) => Some(*ty),
        _ => None,
    }
}

/// Human description of an application owner for diagnostics.
pub fn owner_description(id: &AttributeArgumentId) -> String {
    match &id.owner {
        AttributeOwnerId::Module(module) => format!("module `{module}`"),
        AttributeOwnerId::Declaration(declaration) => format!("`{}`", declaration.name),
        AttributeOwnerId::Callable(callable) => format!("`{}`", callable.selector.encode()),
        AttributeOwnerId::Field(field) => format!("field `{}`", field.name),
        AttributeOwnerId::StoredProperty(getter) => format!("stored property `{}`", getter.selector.encode()),
        AttributeOwnerId::DataComponent(component) => format!("component {} of `{}`", component.index, component.owner.name),
        AttributeOwnerId::Parameter { callable, index } => format!("parameter {index} of `{}`", callable.selector.encode()),
    }
}

fn protocol_list(protocols: &[PrivilegedProtocol]) -> String {
    protocols
        .iter()
        .map(|protocol| format!("`{}`", protocol.trait_name()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// `attribute.illegal-target`: a discovered protocol has no applicable view.
pub fn illegal_target(id: &AttributeArgumentId, protocol: PrivilegedProtocol, views: &[TargetView], range: SourceRange) -> SemanticDiagnostic {
    let available = views.iter().map(|view| view.kind.type_name()).collect::<Vec<_>>().join(", ");
    SemanticDiagnostic::error_in(
        id.module().clone(),
        DiagnosticCode::AttributeIllegalTarget,
        format!(
            "attribute `@{}` implements `{}` but no target view of {} is applicable (available views: {})",
            id.attribute_name,
            protocol.trait_name(),
            owner_description(id),
            if available.is_empty() { "none" } else { &available },
        ),
        range,
    )
}

/// `attribute.target-ambiguous`: several incomparable views are applicable.
pub fn target_ambiguous(id: &AttributeArgumentId, protocol: PrivilegedProtocol, kinds: &[TargetViewKind], range: SourceRange) -> SemanticDiagnostic {
    let kinds = kinds.iter().map(|kind| format!("`{}`", kind.type_name())).collect::<Vec<_>>().join(", ");
    SemanticDiagnostic::error_in(
        id.module().clone(),
        DiagnosticCode::AttributeTargetAmbiguous,
        format!(
            "attribute `@{}` has incomparable applicable `{}` target views {kinds} on {}",
            id.attribute_name,
            protocol.trait_name(),
            owner_description(id),
        ),
        range,
    )
}

/// `attribute.non-static-configuration`, retaining the underlying cause.
pub fn non_static_configuration(id: &AttributeArgumentId, protocols: &[PrivilegedProtocol], cause: &str, range: SourceRange) -> SemanticDiagnostic {
    SemanticDiagnostic::error_in(
        id.module().clone(),
        DiagnosticCode::AttributeNonStaticConfiguration,
        format!(
            "privileged attribute `@{}` (required by {}) must reduce to a closed static value: {cause}",
            id.attribute_name,
            protocol_list(protocols),
        ),
        range,
    )
}

/// Renders a non-`Reduced` static outcome as a diagnostic cause.
pub fn outcome_cause(outcome: &crate::static_eval::StaticEvalOutcome) -> String {
    use crate::static_eval::StaticEvalOutcome as O;
    match outcome {
        O::Reduced(_) | O::ReducedKinded(_) => "reduced".into(),
        O::Symbolic(_) => "the value depends on unresolved symbolic input".into(),
        O::Invalid(error) => error.to_string(),
        O::Unknown(reason) => format!("the static operation is unresolved ({reason:?})"),
        O::Blocked(reason) => format!("static evaluation is blocked ({reason:?})"),
        O::Dynamic(_) => "the value crosses a dynamic runtime boundary".into(),
        O::Recursive(_) => "static evaluation is recursive".into(),
        O::BudgetExceeded(_) => "static evaluation exceeded its deterministic budget".into(),
        #[allow(unreachable_patterns)]
        other => format!("{other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_declarations_round_trip_and_are_universe_owned() {
        for protocol in PrivilegedProtocol::ALL {
            let declaration = protocol.declaration();
            assert_eq!(PrivilegedProtocol::from_declaration(&declaration), Some(protocol));
            assert_eq!(
                declaration,
                DeclarationId::new(crate::core_surface::universe_module(&["attribute"]), protocol.trait_name().into())
            );
        }
        let user = DeclarationId::new(crate::core_surface::universe_module(&["other"]), "LayoutDerive".into());
        assert_eq!(
            PrivilegedProtocol::from_declaration(&user),
            None,
            "same-named trait elsewhere is not privileged"
        );
    }

    #[test]
    fn provider_eligible_getter_uses_kinded_universe_target_and_context_forms() {
        let mut store = TypeStore::new();
        let declarations = crate::declarations::bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);
        let host = store.nominal_type(DeclarationId::new(crate::core_surface::universe_module(&["fixture"]), "Settings".into()));
        let result = store.unit();
        let pending = TargetShape::Callable {
            kind: SelectorKind::Getter,
            parameters: Box::new([]),
            argument_pack: declared_argument_pack(&mut store, &[]),
            result,
            provider_eligible: true,
        };

        let views = target_views(&mut store, &declarations, host, &pending);
        let getter = views.iter().find(|view| view.kind == TargetViewKind::PendingGetter).unwrap();
        let (declaration, arguments) = store.applied_nominal_parts(getter.ty).unwrap();
        assert_eq!(declaration, TargetViewKind::PendingGetter.declaration());
        assert_eq!(arguments, [host, result]);
        assert!(views.iter().any(|view| view.kind == TargetViewKind::PendingCallable));

        let context = crate::attribute_context::context_type(&mut store, &declarations, PrivilegedProtocol::Implementation, host, getter).unwrap();
        let (declaration, arguments) = store.applied_nominal_parts(context).unwrap();
        assert_eq!(declaration, crate::attribute_context::attribute_declaration("ImplementationContext"));
        assert_eq!(arguments, [host, getter.ty]);
    }

    #[test]
    fn callable_shape_and_pending_authority_refine_the_general_view() {
        use TargetViewKind::*;
        for specialized in [Getter, NullaryMethod, UnaryMethod, Setter] {
            assert!(specialized.refines(Callable));
            assert!(!Callable.refines(specialized));
        }
        for kind in [Class, Data, Callable, Storage, Getter] {
            assert!(!kind.refines(kind), "refinement is strict");
        }
        assert!(!Getter.refines(Setter));
        assert!(PendingGetter.refines(PendingCallable));
        assert!(PendingGetter.refines(Getter));
        assert!(PendingGetter.refines(Callable));
        assert!(PendingCallable.refines(Callable));
        assert!(!Callable.refines(PendingCallable));
    }

    #[test]
    fn canonical_phase_order_places_registration_before_dynamic() {
        assert_eq!(
            PrivilegedProtocol::PHASE_ORDER,
            [
                PrivilegedProtocol::Layout,
                PrivilegedProtocol::Implementation,
                PrivilegedProtocol::Registration,
                PrivilegedProtocol::Dynamic,
                PrivilegedProtocol::DynamicClass,
            ]
        );
        let mut sorted = vec![
            PrivilegedProtocol::DynamicClass,
            PrivilegedProtocol::Registration,
            PrivilegedProtocol::Dynamic,
            PrivilegedProtocol::Implementation,
            PrivilegedProtocol::Layout,
        ];
        sorted.sort();
        assert_eq!(sorted, PrivilegedProtocol::PHASE_ORDER);
    }
}
