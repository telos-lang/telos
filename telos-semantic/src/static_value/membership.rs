//! Static membership of closed static values in types (P2 §5.1).
//!
//! `v ∈ T` for a closed static value follows the static-evaluation proof mapping
//! (static-evaluation.md §7): a proof is [`StaticMembership::Member`], a refutation is
//! [`StaticMembership::NotMember`], and a type that still mentions open structure is
//! [`StaticMembership::Unknown`]. This is the static half of the membership kernel;
//! P5 reuses it for static `is`.
#![deny(missing_docs)]

use super::store::{StaticValueData, StaticValueRef, StaticValueStore};
use crate::data_semantics::DataSemanticTable;
use crate::enum_semantics::EnumSemanticTable;
use crate::types::id::TypeId;
use crate::types::relation::{TypeHierarchy, is_subtype};
use crate::types::store::{StaticArgument, TypeData, TypeStore};

/// Result of a static membership query (static-evaluation.md §7 proof mapping).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StaticMembership {
    /// The value is proven to inhabit the type.
    Member,
    /// The value is proven not to inhabit the type.
    NotMember,
    /// The type mentions open structure (parameters, projections, families), so membership
    /// cannot be decided for a closed value yet.
    Unknown,
}

/// Semantic tables that give structural static values their canonical types.
#[derive(Clone, Copy)]
pub struct StaticMembershipTables<'a> {
    /// Declared data products, for `Data` values.
    pub data: &'a DataSemanticTable,
    /// Declared sums, for `Variant` values.
    pub enums: &'a EnumSemanticTable,
}

/// `v ∈ T` for a closed static value.
///
/// Rules (P2 §5.1): scalar, tuple, sequence, record, data, and variant values are members
/// exactly when their canonical type is a subtype of `ty` — so `Data`/`Variant` values are
/// decided by nominal declaration and recorded type arguments, unions and `Any`/`Never`
/// structurally, and class types refute every static value (TDR-0098 §3). A type value `t`
/// is a member of `TypeForm<k>` exactly when `kind_of(t) == k`.
pub fn static_value_in_type(
    values: &mut StaticValueStore,
    types: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    tables: StaticMembershipTables<'_>,
    value: StaticValueRef,
    ty: TypeId,
) -> StaticMembership {
    if mentions_open_structure(types, ty) {
        return StaticMembership::Unknown;
    }
    if let TypeData::Union(members) = types.get(ty).clone() {
        return union_membership(values, types, hierarchy, tables, value, &members);
    }
    if matches!(types.get(ty), TypeData::Exact(_)) {
        return match types.exact(values, value) {
            Ok(actual_exact) if actual_exact == ty => StaticMembership::Member,
            Ok(_) => StaticMembership::NotMember,
            Err(_) => StaticMembership::Unknown,
        };
    }
    let Ok(data) = values.get(value).cloned() else {
        return StaticMembership::Unknown;
    };
    if let StaticValueData::Type(value_type) = data {
        return type_value_in_type(types, value_type, ty);
    }
    let Ok(value_type) = values.static_value_type(value, types, tables.data, tables.enums) else {
        return StaticMembership::Unknown;
    };
    if is_subtype(types, hierarchy, value_type, ty) {
        StaticMembership::Member
    } else {
        StaticMembership::NotMember
    }
}

/// Membership in a union decides each alternative on its own, so an `exact(v)` alternative is
/// proved by canonical identity without the ordinary classifier of `v`. Any proven alternative
/// makes the value a member. Otherwise an alternative that could not be decided (for example
/// because a classifier is unavailable) keeps the result [`StaticMembership::Unknown`].
fn union_membership(
    values: &mut StaticValueStore,
    types: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    tables: StaticMembershipTables<'_>,
    value: StaticValueRef,
    members: &[TypeId],
) -> StaticMembership {
    let mut unknown = false;
    for &member in members {
        match static_value_in_type(values, types, hierarchy, tables, value, member) {
            StaticMembership::Member => return StaticMembership::Member,
            StaticMembership::Unknown => unknown = true,
            StaticMembership::NotMember => {}
        }
    }
    if unknown { StaticMembership::Unknown } else { StaticMembership::NotMember }
}

/// A type-level entity `value_type` against a non-union, non-`exact(_)` `ty`: `TypeForm<k>`
/// admits exactly the entities of kind `k`; `Any` admits every proper value; every other
/// proper type refutes it.
fn type_value_in_type(types: &TypeStore, value_type: TypeId, ty: TypeId) -> StaticMembership {
    match types.get(ty) {
        TypeData::TypeForm(kind) => {
            if types.kind_of(value_type) == *kind {
                StaticMembership::Member
            } else {
                StaticMembership::NotMember
            }
        }
        TypeData::Any => StaticMembership::Member,
        _ => StaticMembership::NotMember,
    }
}

/// Whether `ty` still mentions structure a closed value cannot be decided against.
fn mentions_open_structure(types: &TypeStore, ty: TypeId) -> bool {
    let mut pending = vec![ty];
    while let Some(next) = pending.pop() {
        match types.get(next) {
            TypeData::Parameter(_)
            | TypeData::BoundType(_)
            | TypeData::SelfType(_)
            | TypeData::AssociatedProjection(_)
            | TypeData::TypeMemberProjection(_)
            | TypeData::Lambda(_)
            | TypeData::Family(_) => return true,
            TypeData::Applied { origin, arguments } => {
                pending.push(*origin);
                pending.extend(arguments.iter().filter_map(|argument| match argument {
                    StaticArgument::Term(term) => Some(*term),
                    StaticArgument::RecordRow(_) | StaticArgument::DynamicType | StaticArgument::Value(_) => None,
                }));
            }
            TypeData::Union(members) => pending.extend(members.iter().copied()),
            TypeData::Tuple(tuple) => pending.extend(tuple.elements.iter().map(|element| element.ty)),
            _ => {}
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{DataConstructorId, DeclarationId, ModuleId};
    use crate::types::relation::MapTypeHierarchy;
    use crate::types::{
        id::KindId,
        parameter::{TypeParameterData, TypeParameterOwner},
    };

    fn tables() -> (DataSemanticTable, EnumSemanticTable) {
        (DataSemanticTable::default(), EnumSemanticTable::default())
    }

    #[test]
    fn unit_value_is_member_of_unit_and_any_and_refutes_never() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let unit = values.intern_unit();
        let (unit_type, any, never) = (types.unit(), types.any(), types.never());
        assert_eq!(static_value_in_type(&mut values, &mut types, &hierarchy, tables, unit, unit_type), StaticMembership::Member);
        assert_eq!(static_value_in_type(&mut values, &mut types, &hierarchy, tables, unit, any), StaticMembership::Member);
        assert_eq!(static_value_in_type(&mut values, &mut types, &hierarchy, tables, unit, never), StaticMembership::NotMember);
    }

    #[test]
    fn type_value_is_member_of_type_form_of_its_kind_only() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let unit_type = types.unit();
        let value = values.intern_type(unit_type, &types).expect("Unit is a proper type");
        let type_classifier = types.type_classifier();
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, value, type_classifier),
            StaticMembership::Member
        );
        assert_eq!(static_value_in_type(&mut values, &mut types, &hierarchy, tables, value, unit_type), StaticMembership::NotMember);
    }

    #[test]
    fn scalar_exact_membership_uses_canonical_value_identity() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let seven = values.intern_int(7);
        let eight = values.intern_int(8);
        let exact_seven = types.exact(&values, seven).expect("same-lineage exact value");

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, seven, exact_seven),
            StaticMembership::Member
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, eight, exact_seven),
            StaticMembership::NotMember
        );

        let mut other_values = StaticValueStore::new();
        let unavailable_seven = other_values.intern_int(7);
        assert_eq!(
            static_value_in_type(
                &mut values,
                &mut types,
                &hierarchy,
                tables,
                unavailable_seven,
                exact_seven,
            ),
            StaticMembership::Unknown
        );
    }

    #[test]
    fn scalar_membership_respects_union_members_and_refutations() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let int_type = types.nominal_type(crate::core_surface::universe_declaration(
            telos_native_meta::UniverseKey::Int,
        ));
        let string_type = types.nominal_type(crate::core_surface::universe_declaration(
            telos_native_meta::UniverseKey::String,
        ));
        let bool_type = types.nominal_type(crate::core_surface::universe_declaration(
            telos_native_meta::UniverseKey::Bool,
        ));
        let int_or_string = types.union(&[int_type, string_type]);
        let bool_or_string = types.union(&[bool_type, string_type]);
        let value = values.intern_int(7);

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, value, int_or_string),
            StaticMembership::Member
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, value, bool_or_string),
            StaticMembership::NotMember
        );
    }

    #[test]
    fn type_value_exact_membership_uses_value_identity() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let unit_type = types.unit();
        let never_type = types.never();
        let unit_value = values.intern_type(unit_type, &types).expect("Unit is a proper type");
        let never_value = values.intern_type(never_type, &types).expect("Never is a proper type");
        let exact_unit = types.exact(&values, unit_value).expect("same-line exact value");

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, unit_value, exact_unit),
            StaticMembership::Member
        );
        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, never_value, exact_unit),
            StaticMembership::NotMember
        );
    }

    #[test]
    fn membership_in_open_target_is_unknown() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let owner = TypeParameterOwner::Declaration(DeclarationId::new(
            ModuleId::universe_root(),
            "Membership".into(),
        ));
        let parameter = types.intern_type_parameter(TypeParameterData::new(
            owner,
            0,
            "T",
            KindId::TYPE,
        ));
        let open_target = types.parameter_form(parameter);
        let value = values.intern_int(7);

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, value, open_target),
            StaticMembership::Unknown
        );
    }

    /// A reconstructed `Point` value whose declaration is absent from the (empty) data table,
    /// so its ordinary classifier is unavailable while its `exact(_)` identity is not.
    fn unclassifiable_point(values: &mut StaticValueStore, types: &mut TypeStore) -> StaticValueRef {
        let point = DeclarationId::new(ModuleId::universe_root(), "Point".into());
        let point_type = types.nominal_type(point.clone());
        values
            .intern_data_reconstructed(point.clone(), DataConstructorId::new(point), point_type, Vec::new())
            .expect("reconstructed data value")
    }

    #[test]
    fn union_exact_alternative_is_proved_without_ordinary_classifier() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let point_value = unclassifiable_point(&mut values, &mut types);
        assert!(values.static_value_type(point_value, &mut types, &data, &enums).is_err());
        let exact_point = types.exact(&values, point_value).expect("same-lineage exact value");
        let other = types.nominal_type(DeclarationId::new(ModuleId::universe_root(), "Other".into()));
        let other_or_exact_point = types.union(&[other, exact_point]);

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, point_value, other_or_exact_point),
            StaticMembership::Member
        );
    }

    #[test]
    fn union_unavailable_classifier_without_proof_is_unknown() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let point_value = unclassifiable_point(&mut values, &mut types);
        let eight = values.intern_int(8);
        let exact_eight = types.exact(&values, eight).expect("same-lineage exact value");
        let other = types.nominal_type(DeclarationId::new(ModuleId::universe_root(), "Other".into()));
        let other_or_exact_eight = types.union(&[other, exact_eight]);

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, point_value, other_or_exact_eight),
            StaticMembership::Unknown
        );
    }

    #[test]
    fn union_exact_mismatch_defers_to_matching_alternative() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let seven = values.intern_int(7);
        let eight = values.intern_int(8);
        let exact_eight = types.exact(&values, eight).expect("same-lineage exact value");
        let int_type = types.nominal_type(crate::core_surface::universe_declaration(
            telos_native_meta::UniverseKey::Int,
        ));
        let exact_eight_or_int = types.union(&[exact_eight, int_type]);

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, seven, exact_eight_or_int),
            StaticMembership::Member
        );
    }

    #[test]
    fn union_without_matching_alternative_refutes() {
        let (data, enums) = tables();
        let tables = StaticMembershipTables { data: &data, enums: &enums };
        let mut values = StaticValueStore::new();
        let mut types = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let seven = values.intern_int(7);
        let eight = values.intern_int(8);
        let exact_eight = types.exact(&values, eight).expect("same-lineage exact value");
        // Registers `Int` so the ordinary classifier of `7` is available to refute `String`.
        types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let string_type = types.nominal_type(crate::core_surface::universe_declaration(
            telos_native_meta::UniverseKey::String,
        ));
        let exact_eight_or_string = types.union(&[exact_eight, string_type]);

        assert_eq!(
            static_value_in_type(&mut values, &mut types, &hierarchy, tables, seven, exact_eight_or_string),
            StaticMembership::NotMember
        );
    }
}
