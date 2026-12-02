//! Classifier elaboration: source classifier expressions to classifier [`TypeId`]s (TDR-0101 §3).
//!
//! A classifier is a proper type. `Type -> Type` elaborates to `TypeForm<Arrow([Single Type], Type)>`,
//! `Int` to the nominal `Int` type, and an omitted classifier to [`TypeStore::type_classifier`].
//! Phase 1 elaborates the forms that need no static data values; `Kind`-valued expressions land
//! with phase 3.

#![deny(missing_docs)]

use super::annotation::{TypeFormationInvalid, TypeFormationOutcome, TypeFormationSite, TypeResolver};
use super::id::{KindId, TypeId, TypeParameterId};
use super::kind::{BinderMode, KindData, ParameterClassifier};
use super::store::{TypeData, TypeStore};
use crate::declarations::DeclarationTypeTable;
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::static_domain::{StaticValueDomain, resolve_static_form};
use crate::typing_builtins::{TypingBuiltin, TypingBuiltins};
use telos_ast::ast::{ClassifierSyntax, ExpansionMode};

/// Syntactic position a classifier expression occupies; it selects which checks apply.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClassifierPosition {
    /// After `:` on a generic binder.
    Binder,
    /// After `X:` in a `where` kind constraint.
    WhereConstraint,
    /// A `type` declaration's result annotation.
    TypeResult,
    /// A parameter of a classifier arrow.
    ArrowParameter,
    /// The result of a classifier arrow.
    ArrowResult,
}

/// An earlier binder of the telescope being elaborated.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TelescopeBinder {
    /// Source name of the binder.
    pub name: String,
    /// Classifier of the binder.
    pub classifier: TypeId,
    /// Parameter identity of the binder.
    pub parameter: TypeParameterId,
}

/// Everything classifier elaboration reads and writes.
pub struct ClassifierContext<'a> {
    /// Type store receiving interned kinds and classifiers.
    pub store: &'a mut TypeStore,
    /// Declaration table used to resolve classifier names.
    pub declarations: &'a DeclarationTypeTable,
    /// Name resolver for the formation site.
    pub resolver: &'a dyn TypeResolver,
    /// Canonical builtin classifier identities.
    pub builtins: &'a TypingBuiltins,
    /// Module and owner context of the classifier.
    pub site: &'a TypeFormationSite,
    /// Earlier binders of the telescope, by name.
    pub telescope: &'a [TelescopeBinder],
    /// Position of the expression being elaborated.
    pub position: ClassifierPosition,
    /// Sink for diagnostics.
    pub diagnostics: &'a mut Vec<SemanticDiagnostic>,
}

/// Re-types a non-`Ready` outcome; callers have already handled `Ready`.
fn not_ready<T, U>(outcome: TypeFormationOutcome<T>) -> TypeFormationOutcome<U> {
    outcome.map_ready(|_| unreachable!("ready outcomes are handled by the caller"))
}

fn binder_mode(mode: Option<ExpansionMode>) -> BinderMode {
    match mode {
        None => BinderMode::Single,
        Some(ExpansionMode::Positional) => BinderMode::Positional,
        Some(ExpansionMode::Labeled) => BinderMode::Labeled,
        Some(ExpansionMode::Complete) => BinderMode::Complete,
    }
}

/// Converts the legacy domain split into the classifier type it denotes.
pub fn classifier_of_domain(store: &mut TypeStore, domain: StaticValueDomain) -> TypeId {
    match domain {
        StaticValueDomain::Kind(kind) => store.classifier_of_kind(kind),
        StaticValueDomain::ValueType(ty) => ty,
    }
}

/// Elaborates a classifier expression to a classifier `TypeId`.
pub fn elaborate_classifier(cx: &mut ClassifierContext<'_>, syntax: &ClassifierSyntax) -> TypeFormationOutcome<TypeId> {
    let outcome = match syntax {
        ClassifierSyntax::Grouped { inner, .. } => elaborate_classifier(cx, inner),
        ClassifierSyntax::Invalid { range, .. } => {
            cx.diagnostics.push(SemanticDiagnostic::error_in(
                cx.site.module.clone(),
                DiagnosticCode::DomainInvalidClassifier,
                "invalid classifier expression",
                *range,
            ));
            TypeFormationOutcome::Invalid(TypeFormationInvalid::InvalidKindSyntax)
        }
        ClassifierSyntax::Arrow { parameters, result, .. } => elaborate_arrow(cx, parameters, result),
        ClassifierSyntax::Form(form) => {
            if let Some(binder_outcome) = elaborate_telescope_reference(cx, syntax) {
                return binder_outcome;
            }
            match resolve_static_form(cx.store, cx.declarations, cx.resolver, cx.site, form, cx.diagnostics) {
                TypeFormationOutcome::Ready(domain) => TypeFormationOutcome::Ready(classifier_of_domain(cx.store, domain)),
                TypeFormationOutcome::Unresolved(reason) => {
                    report_retired_spelling(cx, syntax);
                    TypeFormationOutcome::Unresolved(reason)
                }
                other => not_ready(other),
            }
        }
    };
    match outcome {
        TypeFormationOutcome::Ready(classifier) => check_classifier(cx, syntax, classifier),
        other => other,
    }
}

fn elaborate_arrow(
    cx: &mut ClassifierContext<'_>,
    parameters: &[telos_ast::ast::ClassifierParameterSyntax],
    result: &ClassifierSyntax,
) -> TypeFormationOutcome<TypeId> {
    let outer = cx.position;
    cx.position = ClassifierPosition::ArrowParameter;
    let mut elaborated = Vec::with_capacity(parameters.len());
    for parameter in parameters {
        match elaborate_classifier(cx, &parameter.classifier) {
            TypeFormationOutcome::Ready(element) => elaborated.push(ParameterClassifier {
                mode: binder_mode(parameter.mode),
                element,
            }),
            other => {
                cx.position = outer;
                return not_ready(other);
            }
        }
    }
    cx.position = ClassifierPosition::ArrowResult;
    let result = elaborate_classifier(cx, result);
    cx.position = outer;
    result.map_ready(|result| {
        let kind = cx.store.intern_kind(KindData::Arrow {
            parameters: elaborated.into_boxed_slice(),
            result,
        });
        cx.store.type_form(kind)
    })
}

/// A bare name that matches an earlier binder classified by `Kind` denotes that binder's kind.
fn elaborate_telescope_reference(cx: &mut ClassifierContext<'_>, syntax: &ClassifierSyntax) -> Option<TypeFormationOutcome<TypeId>> {
    let name = syntax.bare_name()?;
    let binder = cx.telescope.iter().rev().find(|binder| binder.name == name)?;
    let classified_by_kind = matches!(
        cx.store.get(binder.classifier),
        TypeData::Nominal { declaration } if cx.builtins.classify(declaration) == Some(TypingBuiltin::Kind)
    );
    if classified_by_kind {
        let kind = cx.store.intern_kind(KindData::Parameter(binder.parameter));
        return Some(TypeFormationOutcome::Ready(cx.store.type_form(kind)));
    }
    cx.diagnostics.push(SemanticDiagnostic::error_in(
        cx.site.module.clone(),
        DiagnosticCode::DomainNonFirstOrderClassifier,
        format!("classifier `{name}` names a binder that is not classified by `Kind`"),
        syntax.range(),
    ));
    Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::InvalidKindSyntax))
}

/// Adds the retired-spelling hint to an already failed lookup (not an identity rule).
fn report_retired_spelling(cx: &mut ClassifierContext<'_>, syntax: &ClassifierSyntax) {
    let Some(name) = syntax.bare_name() else { return };
    let code = match name {
        "TypePack" | "LabeledTypePack" | "CompleteTypePack" | "PositionalTypePack" => DiagnosticCode::DomainRetiredPackKind,
        "RecordFields" | "RecordRow" => DiagnosticCode::DomainRetiredRowKind,
        _ => return,
    };
    cx.diagnostics.push(
        SemanticDiagnostic::error_in(cx.site.module.clone(), code, format!("`{name}` is a retired kind spelling"), syntax.range())
            .with_help("use a pack or row classifier such as `PositionalPack<Type>` or `Row<Type>`"),
    );
}

/// Post-elaboration checks, in the order of the specification.
fn check_classifier(cx: &mut ClassifierContext<'_>, syntax: &ClassifierSyntax, classifier: TypeId) -> TypeFormationOutcome<TypeId> {
    if let Some((declaration, _)) = cx.store.applied_nominal_static_parts(classifier)
        && cx.declarations.algebraic_static_capability(&declaration) == Some(crate::algebraic_semantics::AlgebraicStaticCapability::RuntimeOnly)
    {
        cx.diagnostics.push(
            SemanticDiagnostic::error_in(
                cx.site.module.clone(),
                DiagnosticCode::DomainNoStaticInhabitants,
                format!("data declaration `{}` is runtime-only and cannot classify static values", declaration.name),
                syntax.range(),
            )
            .with_help("declare the type with `const data` when its values and component projections are valid at compile time"),
        );
        return TypeFormationOutcome::Invalid(TypeFormationInvalid::InvalidKindSyntax);
    }
    if cx.position == ClassifierPosition::Binder {
        if let Some(builtin) = refined_carrier(cx, classifier) {
            cx.diagnostics.push(
                SemanticDiagnostic::error_in(
                    cx.site.module.clone(),
                    DiagnosticCode::DomainRefinedCarrierBinder,
                    format!("`{builtin:?}` refines a carrier and cannot classify a binder"),
                    syntax.range(),
                )
                .with_help("declare the binder unclassified and move the bound to a `where` clause, e.g. `<T> where T <: B`"),
            );
            return TypeFormationOutcome::Invalid(TypeFormationInvalid::InvalidKindSyntax);
        }
        if is_provably_empty(cx.store, cx.builtins, cx.declarations, classifier) {
            cx.diagnostics.push(SemanticDiagnostic::error_in(
                cx.site.module.clone(),
                DiagnosticCode::DomainNoStaticInhabitants,
                "classifier has no static inhabitants",
                syntax.range(),
            ));
            return TypeFormationOutcome::Invalid(TypeFormationInvalid::InvalidKindSyntax);
        }
    }
    TypeFormationOutcome::Ready(classifier)
}

/// DOM-CANONICAL-BINDER: `SubtypeOf`, `TestOf`, `Meta` and `AnyForm` identify refined carriers.
fn refined_carrier(cx: &ClassifierContext<'_>, classifier: TypeId) -> Option<TypingBuiltin> {
    let origin = match cx.store.get(classifier) {
        TypeData::Applied { origin, .. } => *origin,
        _ => classifier,
    };
    let TypeData::Nominal { declaration } = cx.store.get(origin) else {
        return None;
    };
    cx.builtins.classify(declaration).filter(|builtin| {
        matches!(
            builtin,
            TypingBuiltin::SubtypeOf | TypingBuiltin::TestOf | TypingBuiltin::Meta | TypingBuiltin::AnyForm
        )
    })
}

/// Canonical reified-type carrier, independent of its runtime representation.
/// These are compiler-owned forms, never recognized by user spelling.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TypeValueCarrier {
    AnyForm,
    Form(KindId),
    SubtypeOf(TypeId),
    TestOf(TypeId),
    Meta(TypeId),
}

impl TypeValueCarrier {
    /// Upper bound available for a certified runtime membership operand.
    pub(crate) fn test_bound(self) -> Option<TypeId> {
        match self {
            Self::TestOf(bound) | Self::Meta(bound) => Some(bound),
            _ => None,
        }
    }

    /// Proper-type bound and strength of the carrier. Greater strength
    /// means a stricter representation/capability promise.
    pub(crate) fn proper_bound(self, any: TypeId) -> Option<(TypeId, u8)> {
        match self {
            Self::Form(KindId::TYPE) => Some((any, 0)),
            Self::SubtypeOf(bound) => Some((bound, 0)),
            Self::TestOf(bound) => Some((bound, 1)),
            Self::Meta(bound) => Some((bound, 2)),
            Self::AnyForm | Self::Form(_) => None,
        }
    }
}

/// Inspect a proper type-value carrier by canonical declaration identity.
pub(crate) fn type_value_carrier(store: &TypeStore, ty: TypeId) -> Option<TypeValueCarrier> {
    use crate::types::store::StaticArgument;

    let data = store.try_get(ty)?;
    if !store.is_proper_type(ty) {
        return None;
    }
    if let TypeData::TypeForm(kind) = data {
        return Some(TypeValueCarrier::Form(*kind));
    }
    let (declaration, bound) = match data {
        TypeData::Nominal { declaration } => (declaration, None),
        TypeData::Applied { origin, arguments } => {
            let TypeData::Nominal { declaration } = store.try_get(*origin)? else {
                return None;
            };
            let [StaticArgument::Term(bound)] = arguments.as_ref() else {
                return None;
            };
            if store.try_get(*bound).is_none() || !store.is_proper_type(*bound) {
                return None;
            }
            (declaration, Some(*bound))
        }
        _ => return None,
    };
    // Cheap exclusion for the ordinary nominal/application hot path.
    // Positive recognition still requires exact canonical identity below.
    if !matches!(declaration.name.as_ref(), "AnyForm" | "SubtypeOf" | "TestOf" | "Meta") {
        return None;
    }
    let builtins = TypingBuiltins::shared()?;
    match (builtins.classify(declaration)?, bound) {
        (TypingBuiltin::AnyForm, None) => Some(TypeValueCarrier::AnyForm),
        (TypingBuiltin::SubtypeOf, Some(bound)) => Some(TypeValueCarrier::SubtypeOf(bound)),
        (TypingBuiltin::TestOf, Some(bound)) => Some(TypeValueCarrier::TestOf(bound)),
        (TypingBuiltin::Meta, Some(bound)) => Some(TypeValueCarrier::Meta(bound)),
        _ => None,
    }
}

/// Projects the exact canonical refined carrier declaration and its proper
/// bound for runtime relation adapters. Non-refined type forms return None.
pub fn refined_type_value_carrier_bound(store: &TypeStore, ty: TypeId) -> Option<(TypingBuiltin, TypeId)> {
    match type_value_carrier(store, ty)? {
        TypeValueCarrier::SubtypeOf(bound) => Some((TypingBuiltin::SubtypeOf, bound)),
        TypeValueCarrier::TestOf(bound) => Some((TypingBuiltin::TestOf, bound)),
        TypeValueCarrier::Meta(bound) => Some((TypingBuiltin::Meta, bound)),
        _ => None,
    }
}

/// Returns the proper bound of the exact canonical `TestOf<B>` classifier.
///
/// Runtime operation adapters use this same recognizer to validate an admitted
/// result recipe, rather than inferring intrinsic authority from its spelling.
pub fn exact_test_of_bound(store: &TypeStore, ty: TypeId) -> Option<TypeId> {
    match type_value_carrier(store, ty)? {
        TypeValueCarrier::TestOf(bound) => Some(bound),
        _ => None,
    }
}

/// Whether a classifier provably has no static inhabitants. A runtime-only
/// nominal contributes the empty static domain, including inside unions.
/// Unknown declaration authority and unresolved projections are not evidence
/// that a domain is empty.
fn is_provably_empty(store: &TypeStore, builtins: &TypingBuiltins, declarations: &DeclarationTypeTable, classifier: TypeId) -> bool {
    if let Some((declaration, _)) = store.applied_nominal_static_parts(classifier)
        && declarations.algebraic_static_capability(&declaration) == Some(crate::algebraic_semantics::AlgebraicStaticCapability::RuntimeOnly)
    {
        return true;
    }
    match store.get(classifier) {
        TypeData::Never | TypeData::Callable(_) => true,
        TypeData::Nominal { declaration } => builtins.classify(declaration) == Some(TypingBuiltin::Never),
        TypeData::Union(members) => !members.is_empty() && members.iter().all(|member| is_provably_empty(store, builtins, declarations, *member)),
        TypeData::Intersection(members) => !members.is_empty() && members.iter().any(|member| is_provably_empty(store, builtins, declarations, *member)),
        _ => false,
    }
}

/// Whether the bare spelling `Type` denotes the builtin classifier at `site`.
///
/// The name is resolved like any other: a declaration that resolves to something other than the
/// canonical `Type` shadows the builtin. An unresolvable `Type` keeps the builtin meaning so
/// resolvers without the prelude (bootstrap, universe sources) still elaborate.
pub(crate) fn type_spelling_is_builtin(resolver: &dyn TypeResolver, site: &TypeFormationSite) -> bool {
    match resolver.resolve_type_name(&site.module, "Type", &[]) {
        Some(declaration) => TypingBuiltins::shared().is_some_and(|builtins| builtins.classify(&declaration) == Some(TypingBuiltin::TypeAlias)),
        None => true,
    }
}

/// The classifier of an omitted binder or `type` result annotation (TLD §12).
pub fn default_classifier(store: &TypeStore) -> TypeId {
    store.type_classifier()
}

/// The kind a classifier denotes when it is `TypeForm<k>`.
pub fn classifier_kind(store: &TypeStore, classifier: TypeId) -> Option<KindId> {
    match store.get(classifier) {
        TypeData::TypeForm(kind) => Some(*kind),
        _ => None,
    }
}
