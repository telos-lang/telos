//! Argument fitting: `fits(a, T) iff a ∈ T` (Type-Level and Static Domains §9).
//!
//! A type-level argument fits a classifier when its kind equals the classifier's
//! kind (no subkinding), when it is a pack of the matching lane and element
//! classifier, or, for static value arguments, when the value's domain is a
//! subtype of the classifier.

#![deny(missing_docs)]

use super::id::{KindId, StaticDomainId, TypeId};
use super::kind::{KindApplicationError, KindData};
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

/// Decides whether `argument` is a member of `classifier`.
pub fn argument_fits(store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, argument: StaticArgument, classifier: TypeId) -> Fit {
    match argument {
        // A dynamic argument is a `Type`-kinded term: it fits `Type` as an open obligation and no other kind.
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
        StaticArgument::Term(term) => term_fits(store, hierarchy, term, classifier),
        StaticArgument::Value(value) => value_fits(store, hierarchy, value, classifier),
    }
}

/// Checks classified value bindings against their specialized telescope using
/// the proof site's hierarchy. Identity formation and candidate matching may
/// retain residual obligations, but exact evidence must discharge them.
pub fn value_bindings_fit(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    parameters: &[super::id::TypeParameterId],
    substitution: &super::substitution::TypeSubstitution,
) -> Fit {
    let mut residual = false;
    let mut preceding = super::substitution::TypeSubstitution::new();
    for &parameter in parameters {
        let classifier = store.type_parameter(parameter).value_classifier;
        let argument = if let Some(value) = substitution.get_value(parameter) {
            StaticArgument::Value(value)
        } else if let Some(term) = substitution.get(parameter) {
            StaticArgument::Term(term)
        } else {
            if classifier.is_some() {
                residual = true;
            }
            continue;
        };
        if let Some(classifier) = classifier {
            let Ok(classifier) = preceding.try_apply(store, classifier) else {
                return Fit::Unknown;
            };
            match argument_fits(store, hierarchy, argument, classifier) {
                Fit::Yes => {}
                Fit::Unknown => residual = true,
                Fit::No(failure) => return Fit::No(failure),
            }
        }
        match argument {
            StaticArgument::Value(value) => preceding.bind_value(parameter, value),
            StaticArgument::Term(term) => preceding.bind_classified_term(store, parameter, term),
            _ => unreachable!("type substitution has only term and value lanes"),
        }
    }
    if residual { Fit::Unknown } else { Fit::Yes }
}

/// A static value of the paired store against `classifier` (P2 §5.1): a type-level value fits
/// as its type-level entity; any other value fits a value classifier through its own type.
fn value_fits(store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, value: StaticValueId, classifier: TypeId) -> Fit {
    if matches!(store.get(classifier), super::store::TypeData::Any) {
        return Fit::Yes;
    }
    if let super::store::TypeData::Exact(expected) = store.get(classifier) {
        return if *expected == value {
            Fit::Yes
        } else {
            Fit::No(FitFailure::NotInClassifier { expected: classifier })
        };
    }
    if let super::store::TypeData::Union(members) = store.get(classifier).clone() {
        let mut residual = false;
        for member in members.iter().copied() {
            match value_fits(store, hierarchy, value, member) {
                Fit::Yes => return Fit::Yes,
                Fit::Unknown => residual = true,
                Fit::No(_) => {}
            }
        }
        return if residual {
            Fit::Unknown
        } else {
            Fit::No(FitFailure::NotInClassifier { expected: classifier })
        };
    }
    if let super::store::TypeData::Intersection(members) = store.get(classifier).clone() {
        let mut residual = false;
        for member in members.iter().copied() {
            match value_fits(store, hierarchy, value, member) {
                Fit::Yes => {}
                Fit::Unknown => residual = true,
                Fit::No(_) => return Fit::No(FitFailure::NotInClassifier { expected: classifier }),
            }
        }
        return if residual { Fit::Unknown } else { Fit::Yes };
    }
    if let Some(StaticValueData::Type(term)) = store.value_data(value).cloned() {
        return term_fits(store, hierarchy, term, classifier);
    }
    match store.split_classifier(classifier) {
        StaticValueDomain::Kind(_) => Fit::No(FitFailure::NotInClassifier { expected: classifier }),
        StaticValueDomain::ValueType(expected) => match store.value_classifier(value) {
            Some(actual) => value_domain_relation(store, hierarchy, actual, expected),
            None => Fit::Unknown,
        },
    }
}

fn value_domain_relation(store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, actual: TypeId, expected: TypeId) -> Fit {
    use super::outcome::{CancellationToken, QueryBudget, RelationOutcome};
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    match super::relation::check_subtype_bounded(store, hierarchy, actual, expected, &mut budget, &cancellation) {
        RelationOutcome::Proven { .. } => Fit::Yes,
        RelationOutcome::Refuted(_) => {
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
        _ => Fit::Unknown,
    }
}

fn term_fits(store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, term: TypeId, classifier: TypeId) -> Fit {
    if let super::store::TypeData::Parameter(param_id) = store.get(term)
        && let Some(actual_value_ty) = store.type_parameter(*param_id).value_classifier
    {
        return match store.split_classifier(classifier) {
            StaticValueDomain::Kind(_) => Fit::No(FitFailure::NotInClassifier { expected: classifier }),
            StaticValueDomain::ValueType(expected) => value_domain_relation(store, hierarchy, actual_value_ty, expected),
        };
    }
    let actual = store.kind_of(term);
    let actual_data = store.get_kind(actual).clone();
    if matches!(actual_data, KindData::Parameter(_) | KindData::Bound { .. }) {
        return Fit::Unknown;
    }
    match store.split_classifier(classifier) {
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
                Some(domain_type) => value_domain_relation(store, hierarchy, domain_type, expected),
                None => Fit::Unknown,
            },
            _ => Fit::No(FitFailure::NotInClassifier { expected }),
        },
    }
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
