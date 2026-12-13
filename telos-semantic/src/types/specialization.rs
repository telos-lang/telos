//! Owner-relative specialization of nominal receiver types.
//!
//! This module owns the projection from an actual receiver through generic
//! superclass templates.  Dispatch and associated-member lookup consume the
//! same result so inherited generic members cannot acquire feature-specific
//! substitutions.

use super::environment::{TypeEnvironment, TypeView};
use super::id::TypeId;
use super::outcome::{BlockReason, BudgetReport};
use super::relation::TypeHierarchy;
use super::store::{StaticArgument, TypeData, TypeStore};
use crate::identity::DeclarationId;
use std::collections::HashSet;
use telos_native_meta::UniverseKey;

/// Control shared with the checker for bounded, cancellable specialization.
pub trait SpecializationControl {
    /// Charges one projection step.
    fn charge_step(&self) -> Result<(), BudgetReport>;

    /// Reports whether the enclosing query was cancelled.
    fn is_cancelled(&self) -> bool;
}

/// One owner reached while projecting a receiver through its inheritance path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReceiverSpecializationStep {
    pub owner: DeclarationId,
    pub specialized_form: TypeId,
}

/// Canonical owner-relative specialization view for one selected member.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReceiverSpecialization {
    pub receiver: TypeId,
    pub receiver_owner: DeclarationId,
    pub target_owner: DeclarationId,
    pub environment: TypeEnvironment,
    pub path: Box<[ReceiverSpecializationStep]>,
    pub receiver_parameters_unsaturated: bool,
}

/// Why receiver projection could not produce a canonical owner environment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReceiverSpecializationFailure {
    UnsupportedReceiver,
    TargetNotReachable,
    InvalidSupertypeTemplate,
    InheritanceCycle,
    Blocked(BlockReason),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(String),
}

fn structural_complete_pack_argument(store: &mut TypeStore, receiver: TypeId) -> Option<StaticArgument> {
    // Owner binding is a kinded lane capture, not a closed-lane projection.
    // Preserve both anonymous remainders without changing the contracts of
    // project_positionals/project_labeled for other callers.
    let (pos, lab) = match store.get(receiver).clone() {
        TypeData::Tuple(tuple) if !tuple.is_closed() => {
            let pos = store
                .open_type_pack(
                    tuple.elements.iter().filter(|el| el.label.is_none()).map(|el| el.ty).collect(),
                    tuple.positional_remainder,
                )
                .ok()?;
            let lab = store
                .open_labeled_type_pack(
                    tuple
                        .elements
                        .iter()
                        .filter_map(|el| {
                            Some(super::store::LabeledTypePackElement {
                                label: el.label.clone()?,
                                element: el.ty,
                            })
                        })
                        .collect(),
                    tuple.labeled_remainder,
                )
                .ok()?;
            (pos, lab)
        }
        _ => (store.project_positionals(receiver).ok()?, store.project_labeled(receiver).ok()?),
    };
    let pack = store.complete_type_pack(pos, lab).ok()?;
    Some(StaticArgument::Term(pack))
}

fn receiver_parts(store: &mut TypeStore, receiver: TypeId) -> Option<(DeclarationId, Vec<StaticArgument>)> {
    let data = store.get(receiver).clone();
    match data {
        // The universal root's nominal form is canonicalized to the top type.
        TypeData::Any => Some((crate::core_surface::universe_declaration(UniverseKey::Any), Vec::new())),
        TypeData::Nominal { declaration } | TypeData::ClassObject { declaration } => Some((declaration, Vec::new())),
        TypeData::Applied { .. } | TypeData::ExactCase { .. } => store.applied_nominal_static_parts(receiver),
        TypeData::Unit | TypeData::TupleFromPacks { .. } => Some((
            crate::core_surface::universe_declaration(UniverseKey::Tuple),
            vec![structural_complete_pack_argument(store, receiver)?],
        )),
        TypeData::Tuple(_) => Some((
            crate::core_surface::universe_declaration(UniverseKey::Tuple),
            vec![structural_complete_pack_argument(store, receiver)?],
        )),
        TypeData::PackFromPacks { .. } => Some((
            crate::core_surface::universe_declaration(UniverseKey::Pack),
            vec![structural_complete_pack_argument(store, receiver)?],
        )),
        TypeData::Pack(pack) if pack.is_closed() => Some((
            crate::core_surface::universe_declaration(UniverseKey::Pack),
            vec![structural_complete_pack_argument(store, receiver)?],
        )),
        TypeData::Record(row) => Some((
            crate::core_surface::universe_declaration(UniverseKey::Record),
            vec![StaticArgument::RecordRow(row)],
        )),
        _ => None,
    }
}

fn bind_owner_parameters(store: &TypeStore, owner: &DeclarationId, args: &[StaticArgument], environment: &mut TypeEnvironment) -> bool {
    for (index, arg) in args.iter().enumerate() {
        let Some(parameter) = store.find_type_parameter_id(&super::parameter::TypeParameterOwner::Declaration(owner.clone()), index as u32) else {
            return false;
        };
        match arg {
            StaticArgument::Term(ty) => environment.bind_param(parameter, *ty).expect("specialization environment is source mutable"),
            StaticArgument::RecordRow(row) => environment.bind_row(parameter, *row).expect("specialization environment is source mutable"),
            StaticArgument::DynamicType => environment.bind_dynamic(parameter).expect("specialization environment is source mutable"),
            StaticArgument::Value(value) => environment.bind_value(parameter, *value).expect("specialization environment is source mutable"),
        }
    }
    true
}

/// Bind an already-projected owner form without rewalking its ancestors.
/// The original receiver remains the Self binding. Unsaturated owners and
/// malformed projection coordinates are not usable as behavioral proofs.
pub fn projected_owner_environment(store: &mut TypeStore, projected: TypeId, owner: &DeclarationId, receiver: TypeId) -> Option<TypeEnvironment> {
    let (actual, arguments) = receiver_parts(store, projected)?;
    if &actual != owner
        || store
            .find_type_parameter_id(
                &super::parameter::TypeParameterOwner::Declaration(owner.clone()),
                u32::try_from(arguments.len()).ok()?,
            )
            .is_some()
    {
        return None;
    }
    let mut environment = TypeEnvironment::new();
    if !bind_owner_parameters(store, owner, &arguments, &mut environment) {
        return None;
    }
    environment.bind_self(receiver).ok()?;
    Some(environment)
}

/// Projects one proper nominal receiver to its immediately declared ancestor.
///
/// This is the shared generic-supertype-template materialization contract for
/// subtype relation checking and member specialization. `None` means the
/// receiver has no declared ancestor or its owner arguments cannot form a
/// valid template environment.
pub fn project_direct_supertype(store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, receiver: TypeId) -> Option<TypeId> {
    let (owner, arguments) = receiver_parts(store, receiver)?;
    if let Some(template) = hierarchy.supertype_template(&owner) {
        let mut environment = TypeEnvironment::new();
        if !bind_owner_parameters(store, &owner, &arguments, &mut environment) {
            return None;
        }
        Some(TypeView::new(template.supertype, environment).materialize(store))
    } else {
        hierarchy.superclass(&owner).cloned().map(|superclass| store.nominal_type(superclass))
    }
}

/// Projects `receiver` to `target_owner` and returns its declaration bindings.
///
/// Every generic superclass template is materialized only as an intermediate
/// canonical view.  The returned environment binds parameters belonging to
/// the selected owner and binds `Self` to the original receiver value.
pub fn specialize_receiver_to_owner<C: SpecializationControl>(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    receiver: TypeId,
    target_owner: &DeclarationId,
    control: &C,
) -> Result<ReceiverSpecialization, ReceiverSpecializationFailure> {
    let (receiver_owner, mut current_args) = receiver_parts(store, receiver).ok_or(ReceiverSpecializationFailure::UnsupportedReceiver)?;
    // A declaration form used as a class-side receiver is intentionally
    // unsaturated.  Keep that distinction at use sites, but give the
    // owner-relative projector symbolic parameter forms so template
    // signatures can still be specialized and later inference can saturate
    // them.  Ordinary applied receivers already arrive with concrete args.
    let mut receiver_parameters_unsaturated = false;
    if current_args.is_empty() && matches!(store.get(receiver), TypeData::Nominal { .. } | TypeData::ClassObject { .. }) {
        let mut index = 0;
        while let Some(parameter) = store.find_type_parameter_id(&super::parameter::TypeParameterOwner::Declaration(receiver_owner.clone()), index) {
            receiver_parameters_unsaturated = true;
            // Row-kinded parameters have no `TypeData::Parameter` form; their
            // symbolic stand-in is an otherwise-empty row with the parameter as tail.
            if store.type_parameter(parameter).kind == super::id::KindId::RECORD_ROW {
                let row = store
                    .record_row_checked(Vec::new(), super::row::RecordRowTail::Parameter(parameter))
                    .map_err(|_| ReceiverSpecializationFailure::InvalidSupertypeTemplate)?;
                current_args.push(StaticArgument::RecordRow(row));
            } else {
                current_args.push(StaticArgument::Term(store.parameter_form(parameter)));
            }
            index += 1;
        }
    }
    let mut current_owner = receiver_owner.clone();
    let mut current_form = receiver;
    let mut path = Vec::new();
    let mut visited = HashSet::new();

    loop {
        if control.is_cancelled() {
            return Err(ReceiverSpecializationFailure::Cancelled);
        }
        control.charge_step().map_err(ReceiverSpecializationFailure::BudgetExceeded)?;
        if !visited.insert(current_owner.clone()) {
            return Err(ReceiverSpecializationFailure::InheritanceCycle);
        }

        let mut owner_environment = TypeEnvironment::new();
        if !bind_owner_parameters(store, &current_owner, &current_args, &mut owner_environment) {
            return Err(ReceiverSpecializationFailure::InvalidSupertypeTemplate);
        }
        path.push(ReceiverSpecializationStep {
            owner: current_owner.clone(),
            specialized_form: current_form,
        });

        if &current_owner == target_owner {
            owner_environment
                .bind_self(receiver)
                .expect("receiver specialization environment is source mutable");
            return Ok(ReceiverSpecialization {
                receiver,
                receiver_owner,
                target_owner: target_owner.clone(),
                environment: owner_environment,
                path: path.into_boxed_slice(),
                receiver_parameters_unsaturated,
            });
        }

        let next_form = if let Some(supertype) = project_direct_supertype(store, hierarchy, current_form) {
            supertype
        } else if matches!(store.get(receiver), TypeData::ClassObject { .. }) && target_owner == &crate::core_surface::universe_declaration(UniverseKey::Class)
        {
            store.nominal_type(target_owner.clone())
        } else if target_owner == &crate::core_surface::universe_declaration(UniverseKey::Any)
            && hierarchy.supertype_template(&current_owner).is_none()
            && hierarchy.superclass(&current_owner).is_none()
        {
            // Any is the canonical top type, even in a semantic authority
            // whose nominal hierarchy omits implicit root edges. Do not
            // generalize this rule to arbitrary nominal owners or recover
            // from an invalid explicit generic superclass template.
            store.any()
        } else {
            return Err(ReceiverSpecializationFailure::TargetNotReachable);
        };

        let Some((next_owner, next_args)) = receiver_parts(store, next_form) else {
            return Err(ReceiverSpecializationFailure::InvalidSupertypeTemplate);
        };
        current_owner = next_owner;
        current_args = next_args;
        current_form = next_form;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Variance;
    use crate::types::id::KindId;
    use crate::types::parameter::{GenericParameterMode, TypeParameterData, TypeParameterOwner};
    use telos_modules::identity::ModuleId;

    struct TestControl;
    impl SpecializationControl for TestControl {
        fn charge_step(&self) -> Result<(), BudgetReport> {
            Ok(())
        }
        fn is_cancelled(&self) -> bool {
            false
        }
    }

    #[test]
    fn canonical_any_specialization_preserves_receiver_without_explicit_root_edge() {
        let mut store = TypeStore::new();
        let hierarchy = super::super::relation::MapTypeHierarchy::new();
        let owner = DeclarationId::new(ModuleId::universe_root(), "Receiver".into());
        let receiver = store.nominal_type(owner.clone());
        let any = crate::core_surface::universe_declaration(UniverseKey::Any);
        let result = specialize_receiver_to_owner(&mut store, &hierarchy, receiver, &any, &TestControl)
            .expect("canonical top owner is reachable even without an explicit root edge");
        assert_eq!(result.receiver, receiver);
        assert_eq!(result.receiver_owner, owner);
        assert_eq!(result.path.last().unwrap().specialized_form, store.any());
        let unrelated = DeclarationId::new(ModuleId::universe_root(), "Any".into());
        assert_eq!(
            specialize_receiver_to_owner(&mut store, &hierarchy, receiver, &unrelated, &TestControl),
            Err(ReceiverSpecializationFailure::TargetNotReachable),
            "an unrelated declaration with the same spelling is not the canonical top"
        );
    }

    #[test]
    fn owner_specialization_preserves_static_value_arguments() {
        let mut store = TypeStore::new();
        let owner = DeclarationId::new(ModuleId::universe_root(), "Sized".into());
        let parameter = store.intern_type_parameter(TypeParameterData {
            owner: TypeParameterOwner::Declaration(owner.clone()),
            index: 0,
            name: "N".into(),
            kind: KindId::TYPE,
            variance: Variance::Invariant,
            mode: GenericParameterMode::Single,
            source: None,
            value_classifier: None,
        });
        let argument = store.int_argument(3);
        let mut environment = TypeEnvironment::new();

        assert!(bind_owner_parameters(&store, &owner, &[argument], &mut environment));
        assert_eq!(environment.argument(parameter), Some(argument));
    }
}
