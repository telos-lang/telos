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
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::identity::DeclarationId;
use crate::impls::{ConformanceEvidence, ConformanceIndex};
use crate::types::id::TypeId;
use crate::types::store::TypeStore;
use std::collections::BTreeSet;
use std::sync::Arc;
use telos_common::range::SourceRange;
use telos_common::selector::SelectorKind;

/// Compiler-recognized privileged declaration protocol heads declared in
/// `universe.attribute`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PrivilegedProtocol {
    /// `LayoutDerive<R, Target>`: hidden/physical representation only.
    Layout,
    /// `ImplementationDerive<R, Target>`: existing-body transform and pending-body provision.
    Implementation,
    /// `DynamicBehavior<R, Target>`: declaration runtime mediation.
    Dynamic,
    /// `DynamicClassBehavior<R>`: class-wide declaration runtime mediation.
    DynamicClass,
    /// `RegistrationDerive<Target>`: typed framework registration.
    Registration,
}

impl PrivilegedProtocol {
    /// Every privileged protocol in canonical phase order.
    pub const ALL: [Self; 5] = [Self::Layout, Self::Implementation, Self::Dynamic, Self::DynamicClass, Self::Registration];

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
    /// `StorageTarget<R, T>`: physical backing of one logical stored property.
    Storage,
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
            Self::Storage => "StorageTarget",
        }
    }

    /// Canonical target type declaration.
    pub fn declaration(self) -> DeclarationId {
        DeclarationId::new(crate::core_surface::universe_module(&["attribute"]), self.type_name().into())
    }

    /// Whether `self` is a strict compiler target-view refinement of `other`.
    /// Specialized callable shapes refine the general `CallableTarget` view;
    /// no other pair is comparable.
    pub const fn refines(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::Getter | Self::NullaryMethod | Self::UnaryMethod | Self::Setter, Self::Callable)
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
    /// An executable callable with its checked contract.
    Callable {
        /// Selector kind of the declaration.
        kind: SelectorKind,
        /// Declared parameter types with external labels, in order.
        parameters: Vec<(Option<Box<str>>, TypeId)>,
        /// Declared result type.
        result: TypeId,
    },
    /// A stored property with its logical type.
    Storage {
        /// Declared logical type.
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
    /// Source range of the application, the primary diagnostic span.
    pub range: SourceRange,
    /// The checked constructed attribute type.
    pub attribute_type: TypeId,
    /// Nominal host `R` of the attributed declaration.
    pub host: TypeId,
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
    match &id.owner {
        AttributeOwnerId::Declaration(declaration) => Some(declaration.clone()),
        AttributeOwnerId::Callable(callable) => callable.try_declaration_owner().cloned(),
        AttributeOwnerId::Field(field) => Some(field.owner.clone()),
        AttributeOwnerId::Module(_) => None,
    }
}

/// Diagnostic for a hook that rejected or could not execute.
pub fn hook_failure(id: &AttributeArgumentId, protocol: PrivilegedProtocol, outcome: &crate::attribute_context::HookOutcome, range: SourceRange) -> Option<SemanticDiagnostic> {
    use crate::attribute_context::HookOutcome;
    let (code, message) = match outcome {
        HookOutcome::Completed(_) => return None,
        HookOutcome::Rejected(message) => (
            DiagnosticCode::AttributeHookRejected,
            format!("attribute `@{}` rejected this declaration in `{}`: {message}", id.attribute_name, protocol.trait_name()),
        ),
        HookOutcome::Failed(cause) => (
            DiagnosticCode::AttributeHookNonStatic,
            format!("attribute `@{}` hook of `{}` is not statically executable: {cause}", id.attribute_name, protocol.trait_name()),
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

/// Discovers the privileged protocol heads an attribute type conforms to.
///
/// Head discovery matches eligible source conformances by trait declaration
/// and nominal target origin only. Target arguments are decided later by
/// [`select_protocol_views`].
pub fn discover_protocol_heads(index: &ConformanceIndex, store: &TypeStore, attribute_type: TypeId) -> BTreeSet<PrivilegedProtocol> {
    let Some(origin) = store.nominal_origin_declaration(attribute_type) else {
        return BTreeSet::new();
    };
    index
        .iter()
        .filter(|(_, contribution)| contribution.is_lookup_eligible())
        .filter_map(|(_, contribution)| {
            let protocol = PrivilegedProtocol::from_declaration(&contribution.trait_ref.declaration)?;
            (store.nominal_origin_declaration(contribution.target_head) == Some(origin)).then_some(protocol)
        })
        .collect()
}

/// Applies one Universe target type constructor to its arguments.
fn apply_view(store: &mut TypeStore, kind: TargetViewKind, arguments: &[TypeId]) -> Option<TargetView> {
    let origin = store.nominal_type(kind.declaration());
    let arguments = arguments.iter().map(|ty| crate::types::store::StaticArgument::Term(*ty)).collect::<Vec<_>>();
    let ty = store.apply_static_form(origin, &arguments).ok()?;
    Some(TargetView { kind, ty })
}

/// Forms every canonical target view of one declaration, most specific first.
pub fn target_views(store: &mut TypeStore, host: TypeId, shape: &TargetShape) -> Vec<TargetView> {
    let mut views = Vec::new();
    match shape {
        TargetShape::Nominal { is_data } => {
            let kind = if *is_data { TargetViewKind::Data } else { TargetViewKind::Class };
            views.extend(apply_view(store, kind, &[host]));
        }
        TargetShape::Storage { logical } => views.extend(apply_view(store, TargetViewKind::Storage, &[host, *logical])),
        TargetShape::Callable { kind, parameters, result } => {
            let specialized = match (kind, parameters.as_slice()) {
                (SelectorKind::Getter, []) => apply_view(store, TargetViewKind::Getter, &[host, *result]),
                (SelectorKind::Setter, [(_, value)]) => apply_view(store, TargetViewKind::Setter, &[host, *value]),
                (SelectorKind::Method, []) => apply_view(store, TargetViewKind::NullaryMethod, &[host, *result]),
                (SelectorKind::Method, [(None, argument)]) => apply_view(store, TargetViewKind::UnaryMethod, &[host, *argument, *result]),
                _ => None,
            };
            views.extend(specialized);
            let elements = parameters
                .iter()
                .map(|(label, ty)| crate::types::store::PackTypeElement {
                    label: label.clone().map(Into::into),
                    ty: *ty,
                })
                .collect::<Box<[_]>>();
            if let Ok(pack) = store.pack(elements) {
                views.extend(apply_view(store, TargetViewKind::Callable, &[host, pack, *result]));
            }
        }
    }
    views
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
    }
}

fn protocol_list(protocols: &[PrivilegedProtocol]) -> String {
    protocols.iter().map(|protocol| format!("`{}`", protocol.trait_name())).collect::<Vec<_>>().join(", ")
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
            assert_eq!(declaration, DeclarationId::new(crate::core_surface::universe_module(&["attribute"]), protocol.trait_name().into()));
        }
        let user = DeclarationId::new(crate::core_surface::universe_module(&["other"]), "LayoutDerive".into());
        assert_eq!(PrivilegedProtocol::from_declaration(&user), None, "same-named trait elsewhere is not privileged");
    }

    #[test]
    fn only_specialized_callable_views_refine_the_general_view() {
        use TargetViewKind::*;
        for specialized in [Getter, NullaryMethod, UnaryMethod, Setter] {
            assert!(specialized.refines(Callable));
            assert!(!Callable.refines(specialized));
        }
        for kind in [Class, Data, Callable, Storage, Getter] {
            assert!(!kind.refines(kind), "refinement is strict");
        }
        assert!(!Getter.refines(Setter));
    }
}
