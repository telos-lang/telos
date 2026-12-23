//! Argument fitting: `fits(a, T) iff a ∈ T` (Type-Level and Static Domains §9).
//!
//! A type-level argument fits a classifier when its kind equals the classifier's
//! kind (no subkinding), when it is a pack of the matching lane and element
//! classifier, or, for static value arguments, when the value's domain is a
//! subtype of the classifier.

#![deny(missing_docs)]

use super::id::{KindId, StaticDomainId, TypeId};
use super::kind::{KindApplicationError, KindData};
use super::outcome::{BudgetKind, BudgetReport, CancellationToken, QueryBudget, RelationOutcome};
use super::relation::TypeHierarchy;
use super::store::{StaticArgument, StaticDomainData, TypeStore};
use crate::identity::DeclarationId;
use crate::static_domain::StaticValueDomain;
use crate::static_value::{StaticValueData, StaticValueId};

/// A hierarchy with no class inheritance, for fits whose classifiers never involve classes.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoHierarchy;

impl TypeHierarchy for NoHierarchy {
    fn superclass(&self, _declaration: &DeclarationId) -> Option<&DeclarationId> {
        None
    }

    fn is_subclass(&self, sub: &DeclarationId, sup: &DeclarationId) -> bool {
        sub == sup
    }
}

/// Outcome of fitting an argument against a classifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fit {
    /// The argument is a member of the classifier.
    Yes,
    /// The argument is provably not a member of the classifier.
    No(FitFailure),
    /// Membership depends on a symbolic argument; the obligation stays residual.
    Unknown,
}

/// Why an argument does not fit its classifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FitFailure {
    /// The classifier is `TypeForm<expected>` but the argument has kind `actual` (T0065).
    KindMismatch {
        /// Kind demanded by the classifier.
        expected: KindId,
        /// Kind of the supplied argument.
        actual: KindId,
    },
    /// The classifier is a value type and the argument is not a member of it (T0064).
    NotInClassifier {
        /// Classifier the argument was checked against.
        expected: TypeId,
    },
}

impl FitFailure {
    /// Converts this failure into the application error reported at argument `index`.
    pub fn into_application_error(self, index: usize) -> KindApplicationError {
        match self {
            FitFailure::KindMismatch { expected, actual } => KindApplicationError::ArgumentKindMismatch { index, expected, actual },
            FitFailure::NotInClassifier { expected } => KindApplicationError::ValueNotInClassifier { index, expected },
        }
    }
}

/// Operational interruption of classifier evaluation, distinct from residual
/// membership and definitive incompatibility.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum FitStop {
    /// The owning query was cancelled.
    Cancelled,
    /// The caller's resource limit was exceeded.
    BudgetExceeded(BudgetReport),
    /// A nested relation failed internally.
    InternalFailure(String),
}

type FitResult = Result<Fit, FitStop>;

/// Shared resource authority for one classifier traversal. Depth denotes
/// entered classifier coordinates, not an expanded proof-tree height.
struct FitControl<'a> {
    budget: &'a mut QueryBudget,
    cancellation: &'a CancellationToken,
    peak: &'a mut u16,
    preserve_relation_pairs: bool,
}

impl FitControl<'_> {
    fn enter(&mut self, depth: u64) -> Result<(), FitStop> {
        if self.cancellation.is_cancelled() {
            return Err(FitStop::Cancelled);
        }
        if depth > u64::from(self.budget.max_type_depth) {
            return Err(FitStop::BudgetExceeded(BudgetReport::new(
                BudgetKind::TypeDepth,
                self.budget.max_type_depth.into(),
                depth,
            )));
        }
        *self.peak = (*self.peak).max(depth as u16);
        self.budget.charge_step().map_err(FitStop::BudgetExceeded)
    }
}

/// Decides whether `argument` is a member of `classifier`.
///
/// Compatibility entry for formation callers without explicit resource
/// authority. Operational interruption remains residual here; exact proof
/// consumers must use the controlled entry instead.
pub fn argument_fits(store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, argument: StaticArgument, classifier: TypeId) -> Fit {
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    argument_fits_controlled(
        store,
        hierarchy,
        argument,
        classifier,
        &mut FitControl {
            budget: &mut budget,
            cancellation: &cancellation,
            peak: &mut 0,
            preserve_relation_pairs: false,
        },
        0,
    )
    .unwrap_or(Fit::Unknown)
}

/// Directional discovery uses the same resource authority as the
/// surrounding proof, including its accumulated relation-pair allowance.
pub(crate) fn argument_fits_for_discovery(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    argument: StaticArgument,
    classifier: TypeId,
    discovery: &mut super::outcome::DiscoveryControl<'_>,
    depth: u64,
    peak: &mut u16,
) -> Result<Fit, super::outcome::DiscoveryStop> {
    use super::outcome::DiscoveryStop;
    discovery.poll()?;
    let Some((budget, cancellation)) = discovery.resources() else {
        // Preserve the preexisting compatibility policy, including residual
        // membership on operational failure, for non-proof matching.
        return Ok(argument_fits(store, hierarchy, argument, classifier));
    };
    argument_fits_controlled(
        store,
        hierarchy,
        argument,
        classifier,
        &mut FitControl {
            budget,
            cancellation,
            peak,
            preserve_relation_pairs: true,
        },
        depth,
    )
    .map_err(|stop| match stop {
        FitStop::Cancelled => DiscoveryStop::Cancelled,
        FitStop::BudgetExceeded(report) => DiscoveryStop::BudgetExceeded(report),
        FitStop::InternalFailure(message) => DiscoveryStop::InternalFailure(message),
    })
}

fn argument_fits_controlled(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    argument: StaticArgument,
    classifier: TypeId,
    control: &mut FitControl<'_>,
    depth: u64,
) -> FitResult {
    control.enter(depth)?;
    Ok(match argument {
        StaticArgument::DynamicType => match store.split_classifier(classifier) {
            StaticValueDomain::Kind(expected) if expected != KindId::TYPE => Fit::No(FitFailure::KindMismatch {
                expected,
                actual: KindId::TYPE,
            }),
            _ => Fit::Unknown,
        },
        StaticArgument::RecordRow(_) => match store.split_classifier(classifier) {
            StaticValueDomain::Kind(expected) if expected == KindId::RECORD_ROW => Fit::Yes,
            StaticValueDomain::Kind(expected) => Fit::No(FitFailure::KindMismatch {
                expected,
                actual: KindId::RECORD_ROW,
            }),
            StaticValueDomain::ValueType(expected) => Fit::No(FitFailure::NotInClassifier { expected }),
        },
        StaticArgument::Term(term) => term_fits(store, hierarchy, term, classifier, control, depth)?,
        StaticArgument::Value(value) => value_fits(store, hierarchy, value, classifier, control, depth)?,
    })
}

/// Checks classified value bindings against their specialized telescope using
/// the proof site's hierarchy. Identity formation and candidate matching may
/// retain residual obligations. This independent compatibility entry projects
/// operational failures to residual membership.
pub fn value_bindings_fit(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    parameters: &[super::id::TypeParameterId],
    substitution: &super::substitution::TypeSubstitution,
) -> Fit {
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    value_bindings_fit_with_control(store, hierarchy, parameters, substitution, &mut budget, &cancellation, 0, &mut 0, false).unwrap_or(Fit::Unknown)
}

/// Checks exact value binding obligations under the caller's resource
/// authority. A terminal interruption is never a residual fit or mismatch.
pub(crate) fn value_bindings_fit_with_control(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    parameters: &[super::id::TypeParameterId],
    substitution: &super::substitution::TypeSubstitution,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    depth: u64,
    peak: &mut u16,
    preserve_relation_pairs: bool,
) -> FitResult {
    let mut control = FitControl {
        budget,
        cancellation,
        peak,
        preserve_relation_pairs,
    };
    if cancellation.is_cancelled() {
        return Err(FitStop::Cancelled);
    }
    let mut residual = false;
    let mut preceding = super::substitution::TypeSubstitution::new();
    for &parameter in parameters {
        if control.cancellation.is_cancelled() {
            return Err(FitStop::Cancelled);
        }
        let classifier = store.type_parameter(parameter).value_classifier;
        let argument = if let Some(value) = substitution.get_value(parameter) {
            StaticArgument::Value(value)
        } else if let Some(term) = substitution.get(parameter) {
            StaticArgument::Term(term)
        } else {
            if classifier.is_some() {
                control.enter(depth)?;
                residual = true;
            }
            continue;
        };
        if let Some(classifier) = classifier {
            let classifier = match preceding.try_apply_controlled(
                store,
                classifier,
                &mut super::outcome::DiscoveryControl::new(control.budget, control.cancellation),
                depth,
                control.peak,
            ) {
                Ok(classifier) => classifier,
                Err(super::substitution::ControlledSubstitutionError::Formation(_)) => {
                    control.enter(depth)?;
                    return Ok(Fit::Unknown);
                }
                Err(super::substitution::ControlledSubstitutionError::Stopped(stop)) => {
                    return Err(match stop {
                        super::outcome::DiscoveryStop::Cancelled => FitStop::Cancelled,
                        super::outcome::DiscoveryStop::BudgetExceeded(report) => FitStop::BudgetExceeded(report),
                        super::outcome::DiscoveryStop::InternalFailure(message) => FitStop::InternalFailure(message),
                    });
                }
            };
            match argument_fits_controlled(store, hierarchy, argument, classifier, &mut control, depth)? {
                Fit::Yes => {}
                Fit::Unknown => residual = true,
                Fit::No(failure) => return Ok(Fit::No(failure)),
            }
        }
        match argument {
            StaticArgument::Value(value) => preceding.bind_value(parameter, value),
            StaticArgument::Term(term) => preceding.bind_classified_term(store, parameter, term),
            _ => unreachable!("type substitution has only term and value lanes"),
        }
    }
    Ok(if residual { Fit::Unknown } else { Fit::Yes })
}

/// Evaluate one static value at an already-admitted classifier coordinate.
/// Compound classifiers admit each visited member at the next coordinate.
fn value_fits(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    value: StaticValueId,
    classifier: TypeId,
    control: &mut FitControl<'_>,
    depth: u64,
) -> FitResult {
    if matches!(store.get(classifier), super::store::TypeData::Any) {
        return Ok(Fit::Yes);
    }
    if let super::store::TypeData::Exact(expected) = store.get(classifier) {
        return Ok(if *expected == value {
            Fit::Yes
        } else {
            Fit::No(FitFailure::NotInClassifier { expected: classifier })
        });
    }
    if let super::store::TypeData::Union(members) = store.get(classifier).clone() {
        let mut residual = false;
        for member in members.iter().copied() {
            control.enter(depth + 1)?;
            match value_fits(store, hierarchy, value, member, control, depth + 1)? {
                Fit::Yes => return Ok(Fit::Yes),
                Fit::Unknown => residual = true,
                Fit::No(_) => {}
            }
        }
        return Ok(if residual {
            Fit::Unknown
        } else {
            Fit::No(FitFailure::NotInClassifier { expected: classifier })
        });
    }
    if let super::store::TypeData::Intersection(members) = store.get(classifier).clone() {
        let mut residual = false;
        for member in members.iter().copied() {
            control.enter(depth + 1)?;
            match value_fits(store, hierarchy, value, member, control, depth + 1)? {
                Fit::Yes => {}
                Fit::Unknown => residual = true,
                Fit::No(_) => return Ok(Fit::No(FitFailure::NotInClassifier { expected: classifier })),
            }
        }
        return Ok(if residual { Fit::Unknown } else { Fit::Yes });
    }
    if let Some(StaticValueData::Type(term)) = store.value_data(value).cloned() {
        return term_fits(store, hierarchy, term, classifier, control, depth);
    }
    Ok(match store.split_classifier(classifier) {
        StaticValueDomain::Kind(_) => Fit::No(FitFailure::NotInClassifier { expected: classifier }),
        StaticValueDomain::ValueType(expected) => match store.value_classifier(value) {
            Some(actual) => value_domain_relation(store, hierarchy, actual, expected, control, depth + 1)?,
            None => Fit::Unknown,
        },
    })
}

fn value_domain_relation(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    actual: TypeId,
    expected: TypeId,
    control: &mut FitControl<'_>,
    depth: u64,
) -> FitResult {
    if control.cancellation.is_cancelled() {
        return Err(FitStop::Cancelled);
    }
    if depth > u64::from(control.budget.max_type_depth) {
        return Err(FitStop::BudgetExceeded(BudgetReport::new(
            BudgetKind::TypeDepth,
            control.budget.max_type_depth.into(),
            depth,
        )));
    }
    if !control.preserve_relation_pairs {
        control.budget.begin_relation_query();
    }
    Ok(
        match super::relation::check_subtype_nested(
            store,
            hierarchy,
            actual,
            expected,
            control.budget,
            control.cancellation,
            depth as u16,
            control.peak,
        ) {
            RelationOutcome::Proven { .. } => Fit::Yes,
            RelationOutcome::Refuted(failure) if super::relation::is_definitive_mismatch(&failure) => {
                use super::store::TypeData;
                if matches!(
                    store.get(actual),
                    TypeData::Parameter(_) | TypeData::AssociatedProjection(_) | TypeData::TypeMemberProjection(_)
                ) || matches!(
                    store.get(expected),
                    TypeData::Parameter(_) | TypeData::AssociatedProjection(_) | TypeData::TypeMemberProjection(_)
                ) {
                    Fit::Unknown
                } else {
                    Fit::No(FitFailure::NotInClassifier { expected })
                }
            }
            RelationOutcome::Cancelled => return Err(FitStop::Cancelled),
            RelationOutcome::BudgetExceeded(report) => return Err(FitStop::BudgetExceeded(report)),
            RelationOutcome::InternalFailure(message) => return Err(FitStop::InternalFailure(message)),
            RelationOutcome::Refuted(_) | RelationOutcome::Blocked(_) | RelationOutcome::DynamicBoundary(_) => Fit::Unknown,
        },
    )
}

fn term_fits(store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, term: TypeId, classifier: TypeId, control: &mut FitControl<'_>, depth: u64) -> FitResult {
    if let super::store::TypeData::Parameter(param_id) = store.get(term)
        && let Some(actual_value_ty) = store.type_parameter(*param_id).value_classifier
    {
        return Ok(match store.split_classifier(classifier) {
            StaticValueDomain::Kind(_) => Fit::No(FitFailure::NotInClassifier { expected: classifier }),
            StaticValueDomain::ValueType(expected) => value_domain_relation(store, hierarchy, actual_value_ty, expected, control, depth + 1)?,
        });
    }
    let actual = store.kind_of(term);
    let actual_data = store.get_kind(actual).clone();
    if matches!(actual_data, KindData::Parameter(_) | KindData::Bound { .. }) {
        return Ok(Fit::Unknown);
    }
    Ok(match store.split_classifier(classifier) {
        StaticValueDomain::Kind(expected) => {
            if expected == actual {
                Fit::Yes
            } else {
                Fit::No(FitFailure::KindMismatch { expected, actual })
            }
        }
        StaticValueDomain::ValueType(expected) => match actual_data {
            KindData::PackRepr { .. } => {
                if store.classifier_of_kind(actual) == expected {
                    Fit::Yes
                } else {
                    Fit::No(FitFailure::NotInClassifier { expected })
                }
            }
            KindData::StaticDomain(domain) => match legacy_term_classifier(store, domain) {
                Some(domain_type) => value_domain_relation(store, hierarchy, domain_type, expected, control, depth + 1)?,
                None => Fit::Unknown,
            },
            _ => Fit::No(FitFailure::NotInClassifier { expected }),
        },
    })
}

/// Phase-1 bridge from a legacy static domain to the proper type classifying its terms.
///
/// Associated domains have no canonical classifier yet and report `None`. P2 phase 2b deletes this.
pub fn legacy_term_classifier(store: &mut TypeStore, domain: StaticDomainId) -> Option<TypeId> {
    match store.static_domain(domain)?.clone() {
        StaticDomainData::ConstInt => {
            let int = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int);
            Some(store.nominal(int))
        }
        StaticDomainData::Nominal { declaration } => Some(store.nominal(declaration)),
        StaticDomainData::Associated { .. } => None,
    }
}

/// What a (possibly partial) application of a classifier arrow denotes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ApplicationClassifier {
    /// The application is a type-level entity of this kind (or a residual arrow kind).
    Kind(KindId),
    /// The application denotes a static value of this classifier, e.g. `IsSubtype<A, B>` has `Bool`.
    Value(TypeId),
}

/// Applies the arrow kind `callee` to `arguments`, fitting each argument against its parameter classifier.
///
/// Every parameter is treated as `Single` mode; pack-mode binders are fitted in phase 2a.
/// `Fit::Unknown` arguments stay residual and do not fail the application.
pub fn apply_to_arguments(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    callee: KindId,
    arguments: &[StaticArgument],
) -> Result<ApplicationClassifier, KindApplicationError> {
    if arguments.is_empty() {
        return Ok(ApplicationClassifier::Kind(callee));
    }
    let KindData::Arrow { parameters, result } = store.get_kind(callee).clone() else {
        return Err(KindApplicationError::NotApplicable { kind: callee });
    };
    if arguments.len() > parameters.len() {
        return Err(KindApplicationError::TooManyArguments {
            supplied: arguments.len(),
            accepted: parameters.len(),
        });
    }
    for (index, (argument, parameter)) in arguments.iter().zip(parameters.iter()).enumerate() {
        if let Fit::No(failure) = argument_fits(store, hierarchy, *argument, parameter.element) {
            return Err(failure.into_application_error(index));
        }
    }
    if arguments.len() < parameters.len() {
        let remaining = parameters[arguments.len()..].to_vec().into_boxed_slice();
        return Ok(ApplicationClassifier::Kind(store.arrow_kind(remaining, result)));
    }
    Ok(match store.split_classifier(result) {
        StaticValueDomain::Kind(kind) => ApplicationClassifier::Kind(kind),
        StaticValueDomain::ValueType(classifier) => ApplicationClassifier::Value(classifier),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::kind::ParameterClassifier;
    use crate::types::relation::MapTypeHierarchy;

    #[test]
    fn type_kind_term_fits_type_classifier_and_rejects_value_classifier() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let unit = store.unit();
        let type_classifier = store.type_classifier();
        assert_eq!(argument_fits(&mut store, &hierarchy, StaticArgument::Term(unit), type_classifier), Fit::Yes);

        let int = store.nominal(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        assert_eq!(
            argument_fits(&mut store, &hierarchy, StaticArgument::Term(unit), int),
            Fit::No(FitFailure::NotInClassifier { expected: int })
        );
    }

    #[test]
    fn const_int_fits_int_through_the_legacy_bridge() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let three = store.const_int(3);
        let int = store.nominal(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let type_classifier = store.type_classifier();
        assert_eq!(argument_fits(&mut store, &hierarchy, StaticArgument::Term(three), int), Fit::Yes);
        let Fit::No(FitFailure::KindMismatch { expected, .. }) = argument_fits(&mut store, &hierarchy, StaticArgument::Term(three), type_classifier) else {
            panic!("a static Int is not a type-level entity of kind Type");
        };
        assert_eq!(expected, KindId::TYPE);
    }

    #[test]
    fn static_value_fits_intersection_conjunctively() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let int = store.nominal(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let exact_three = store.exact_int(3);
        let classifier = store.intersection(&[exact_three, int]);
        let three = store.int_argument(3);
        let four = store.int_argument(4);

        assert_eq!(argument_fits(&mut store, &hierarchy, three, classifier), Fit::Yes);
        assert_eq!(
            argument_fits(&mut store, &hierarchy, four, classifier),
            Fit::No(FitFailure::NotInClassifier { expected: classifier })
        );
    }

    #[test]
    fn controlled_value_fit_preserves_nested_relation_budget_and_depth() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let argument = StaticArgument::Term(store.const_int(3));
        let int = store.nominal(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let cancel = CancellationToken::new();
        let mut budget = QueryBudget::new(1);
        let mut peak = 0;
        assert_eq!(
            argument_fits_controlled(
                &mut store,
                &hierarchy,
                argument,
                int,
                &mut FitControl {
                    budget: &mut budget,
                    cancellation: &cancel,
                    peak: &mut peak,
                    preserve_relation_pairs: true,
                },
                2
            ),
            Err(FitStop::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, 1, 2)))
        );
        assert_eq!(budget.steps_taken, 2);
        let mut budget = QueryBudget {
            max_type_depth: 2,
            ..QueryBudget::default()
        };
        assert_eq!(
            argument_fits_controlled(
                &mut store,
                &hierarchy,
                argument,
                int,
                &mut FitControl {
                    budget: &mut budget,
                    cancellation: &cancel,
                    peak: &mut peak,
                    preserve_relation_pairs: true,
                },
                2
            ),
            Err(FitStop::BudgetExceeded(BudgetReport::new(BudgetKind::TypeDepth, 2, 3)))
        );
        let mut budget = QueryBudget::default();
        assert_eq!(
            argument_fits_controlled(
                &mut store,
                &hierarchy,
                argument,
                int,
                &mut FitControl {
                    budget: &mut budget,
                    cancellation: &cancel,
                    peak: &mut peak,
                    preserve_relation_pairs: true,
                },
                2
            ),
            Ok(Fit::Yes)
        );
        assert_eq!(peak, 3);
        cancel.cancel();
        let mut budget = QueryBudget::default();
        assert_eq!(
            argument_fits_controlled(
                &mut store,
                &hierarchy,
                argument,
                int,
                &mut FitControl {
                    budget: &mut budget,
                    cancellation: &cancel,
                    peak: &mut peak,
                    preserve_relation_pairs: true,
                },
                2
            ),
            Err(FitStop::Cancelled)
        );
        assert_eq!(budget.steps_taken, 0);
    }

    #[test]
    fn controlled_classifier_compounds_do_not_mask_operational_failure() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let three = store.exact_int(3);
        let four = store.exact_int(4);
        let argument = store.int_argument(3);
        let union = store.union(&[three, four]);
        let int = store.nominal(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let intersection = store.intersection(&[three, int]);
        let cancellation = CancellationToken::new();
        for classifier in [union, intersection] {
            let mut budget = QueryBudget::new(1);
            let mut peak = 0;
            assert_eq!(
                argument_fits_controlled(
                    &mut store,
                    &hierarchy,
                    argument,
                    classifier,
                    &mut FitControl {
                        budget: &mut budget,
                        cancellation: &cancellation,
                        peak: &mut peak,
                        preserve_relation_pairs: false,
                    },
                    0
                ),
                Err(FitStop::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, 1, 2)))
            );
            assert_eq!(peak, 1);
            let mut budget = QueryBudget::default();
            assert_eq!(
                argument_fits_controlled(
                    &mut store,
                    &hierarchy,
                    argument,
                    classifier,
                    &mut FitControl {
                        budget: &mut budget,
                        cancellation: &cancellation,
                        peak: &mut peak,
                        preserve_relation_pairs: false,
                    },
                    0
                ),
                Ok(Fit::Yes)
            );
        }
    }

    #[test]
    fn controlled_telescope_retains_pair_allowance_and_cumulative_steps() {
        use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
        use crate::types::substitution::TypeSubstitution;
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let module = crate::identity::ModuleId::universe_root();
        let owner = TypeParameterOwner::Declaration(DeclarationId::new(module, "FitTelescope".into()));
        let int = store.nominal(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let a = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "A", KindId::TYPE).with_value_classifier(int));
        let b = store.intern_type_parameter(TypeParameterData::new(owner, 1, "B", KindId::TYPE).with_value_classifier(int));
        let StaticArgument::Value(value) = store.int_argument(3) else {
            panic!("expected static value");
        };
        let mut subst = TypeSubstitution::new();
        subst.bind_value(a, value);
        subst.bind_value(b, value);
        let cancellation = CancellationToken::new();
        let mut peak = 0;
        let mut budget = QueryBudget::default();
        assert_eq!(
            value_bindings_fit_with_control(&mut store, &hierarchy, &[a, b], &subst, &mut budget, &cancellation, 0, &mut peak, true),
            Ok(Fit::Yes)
        );
        let total = budget.steps_taken;
        assert!(total >= 4);
        for limit in 0..total {
            let mut budget = QueryBudget::new(limit);
            assert_eq!(
                value_bindings_fit_with_control(&mut store, &hierarchy, &[a, b], &subst, &mut budget, &cancellation, 0, &mut peak, true),
                Err(FitStop::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, limit, limit + 1)))
            );
        }
        let mut budget = QueryBudget {
            max_relation_pairs: 1,
            ..QueryBudget::default()
        };
        // The incoming pair has already been consumed by the surrounding relation.
        budget.charge_pair().unwrap();
        assert_eq!(
            value_bindings_fit_with_control(&mut store, &hierarchy, &[a, b], &subst, &mut budget, &cancellation, 0, &mut peak, true),
            Err(FitStop::BudgetExceeded(BudgetReport::new(BudgetKind::RelationPairs, 1, 2)))
        );
        assert_eq!(budget.pairs_checked, 2);
    }

    #[test]
    fn application_rejects_wrong_kind_and_wrong_value_and_types_the_result() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let type_classifier = store.type_classifier();
        let int = store.nominal(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        // Vector: (Type, Int) -> Type
        let vector = store.arrow_kind(
            Box::new([ParameterClassifier::single(type_classifier), ParameterClassifier::single(int)]),
            type_classifier,
        );
        let unit = store.unit();
        let three = store.const_int(3);

        let applied = apply_to_arguments(&mut store, &hierarchy, vector, &[StaticArgument::Term(unit), StaticArgument::Term(three)]);
        assert_eq!(applied, Ok(ApplicationClassifier::Kind(KindId::TYPE)));

        let wrong_value = apply_to_arguments(&mut store, &hierarchy, vector, &[StaticArgument::Term(unit), StaticArgument::Term(unit)]);
        assert_eq!(wrong_value, Err(KindApplicationError::ValueNotInClassifier { index: 1, expected: int }));

        let wrong_kind = apply_to_arguments(&mut store, &hierarchy, vector, &[StaticArgument::Term(three), StaticArgument::Term(three)]);
        assert!(matches!(wrong_kind, Err(KindApplicationError::ArgumentKindMismatch { index: 0, .. })));
    }
}
