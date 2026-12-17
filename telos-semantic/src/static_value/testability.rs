//! Shared admission proof for the total runtime-membership fragment.
//!
//! Static evaluation and artifact admission must agree on testability. The
//! artifact lane additionally requires authenticated nominal and case owners.

use super::{StaticValueContractLookup, StaticValueData, StaticValueRef, StaticValueStoreError};
use crate::declarations::DeclarationTypeTable;
use crate::enum_semantics::EnumSemanticTable;
use crate::identity::DeclarationId;
use crate::types::outcome::{BudgetReport, CancellationToken, QueryBudget};
use crate::types::relation::TypeHierarchy;
use crate::types::{TypeId, TypeStore};

/// Maximum expanded node visits for a single runtime-test target.
pub const RUNTIME_TEST_MAX_STEPS: usize = 65_536;
/// Maximum edge depth for a single runtime-test target.
pub const RUNTIME_TEST_MAX_DEPTH: usize = 64;

#[derive(Debug)]
pub(crate) enum TestabilityError {
    Cancelled,
    Budget(BudgetReport),
    Store(StaticValueStoreError),
    MissingType,
}

/// Crate-private witness proving that `StaticTestability` certified `ty` as a
/// member of the total runtime-membership fragment. Only `StaticTestability`
/// can construct this token, preventing external or uncertified `TestCarrier`
/// creation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct CertifiedTestCarrier {
    ty: TypeId,
}

impl CertifiedTestCarrier {
    pub(crate) fn ty(self) -> TypeId {
        self.ty
    }
}

/// Tests the exact admitted declaration authority, not its display name.
/// Generic declaration origins may be used for wildcard-only applications.
pub fn runtime_test_nominal_is_admitted(
    types: &TypeStore,
    hierarchy: &dyn TypeHierarchy,
    declarations: &DeclarationTypeTable,
    declaration: &DeclarationId,
) -> bool {
    declarations.get(declaration).is_some_and(|info| info.class_object_type.is_some())
        && crate::checker::type_test::is_runtime_class(hierarchy, declaration)
        && !static_declaration_is_type_only(types, declarations, declaration)
}

pub(crate) fn static_declaration_is_type_only(
    types: &crate::types::TypeStore,
    declarations: &crate::declarations::DeclarationTypeTable,
    declaration: &crate::identity::DeclarationId,
) -> bool {
    let Some(info) = declarations.get(declaration) else {
        return false;
    };
    let mut kind = info.kind;
    loop {
        match types.get_kind(kind) {
            crate::types::kind::KindData::StaticDomain(_) => return true,
            crate::types::kind::KindData::Arrow { result, .. } => match types.get(*result) {
                crate::types::store::TypeData::TypeForm(k) => kind = *k,
                _ => return false,
            },
            _ => return false,
        }
    }
}

/// Admission for the currently supported total runtime target fragment.
/// This is a capability check, not a second value-membership relation.
/// Exact type nodes refer to the type store's paired values, never to the
/// evaluator's independent value arena.
pub(crate) struct StaticTestability<'a> {
    types: &'a crate::types::TypeStore,
    hierarchy: &'a dyn TypeHierarchy,
    declarations: Option<&'a crate::declarations::DeclarationTypeTable>,
    enums: &'a crate::enum_semantics::EnumSemanticTable,
    budget: &'a mut QueryBudget,
    cancellation: &'a CancellationToken,
    // Charge the expanded graph, including repeated paths. Membership may
    // traverse those paths again for distinct subject values. This also keeps
    // import certification allocation-free and independent of DAG sharing.
    root_steps: usize,
    upstream: Option<&'a dyn StaticValueContractLookup>,
}

impl<'a> StaticTestability<'a> {
    pub(crate) fn new(
        types: &'a crate::types::TypeStore,
        hierarchy: &'a dyn TypeHierarchy,
        declarations: Option<&'a crate::declarations::DeclarationTypeTable>,
        enums: &'a crate::enum_semantics::EnumSemanticTable,
        budget: &'a mut QueryBudget,
        cancellation: &'a CancellationToken,
    ) -> Self {
        Self {
            types,
            hierarchy,
            declarations,
            enums,
            budget,
            cancellation,
            root_steps: 0,
            upstream: None,
        }
    }

    pub(crate) fn for_import(
        types: &'a TypeStore,
        hierarchy: &'a dyn TypeHierarchy,
        declarations: &'a DeclarationTypeTable,
        enums: &'a EnumSemanticTable,
        upstream: &'a dyn StaticValueContractLookup,
        budget: &'a mut QueryBudget,
        cancellation: &'a CancellationToken,
    ) -> Self {
        Self {
            types,
            hierarchy,
            declarations: Some(declarations),
            enums,
            budget,
            cancellation,
            root_steps: 0,
            upstream: Some(upstream),
        }
    }

    fn visit(&mut self, depth: usize) -> Result<(), TestabilityError> {
        use crate::types::outcome::{BudgetKind, BudgetReport};
        if self.cancellation.is_cancelled() {
            return Err(TestabilityError::Cancelled);
        }
        // The caller budget covers all roots, while the runtime ceiling
        // independently constrains each admitted target.
        if self.root_steps >= RUNTIME_TEST_MAX_STEPS {
            return Err(TestabilityError::Budget(BudgetReport::new(
                BudgetKind::Steps,
                RUNTIME_TEST_MAX_STEPS as u64,
                self.root_steps as u64 + 1,
            )));
        }
        self.budget.charge_step().map_err(TestabilityError::Budget)?;
        self.root_steps += 1;
        let limit = usize::from(self.budget.max_type_depth).min(RUNTIME_TEST_MAX_DEPTH);
        if depth > limit {
            return Err(TestabilityError::Budget(BudgetReport::new(BudgetKind::TypeDepth, limit as u64, depth as u64)));
        }
        Ok(())
    }

    fn nominal(&self, declaration: &DeclarationId) -> bool {
        if let Some(upstream) = self.upstream {
            let declarations = self.declarations.expect("import declaration authority");
            if declarations.contains(declaration) {
                return runtime_test_nominal_is_admitted(self.types, self.hierarchy, declarations, declaration);
            }
            return upstream.runtime_test_nominal(declaration);
        }
        crate::checker::type_test::is_runtime_class(self.hierarchy, declaration)
            && self.declarations.is_none_or(|d| !static_declaration_is_type_only(self.types, d, declaration))
    }

    fn check_value(&mut self, value: StaticValueRef, depth: usize) -> Result<bool, TestabilityError> {
        self.visit(depth)?;
        let values = self.types.values();
        let children_ok = |this: &mut Self, children: &mut dyn Iterator<Item = StaticValueRef>| -> Result<bool, TestabilityError> {
            for child in children {
                if !this.check_value(child, depth + 1)? {
                    return Ok(false);
                }
            }
            Ok(true)
        };
        match values.get(value).map_err(TestabilityError::Store)? {
            StaticValueData::Range(_) => Ok(false),
            StaticValueData::Unit
            | StaticValueData::Bool(_)
            | StaticValueData::Char(_)
            | StaticValueData::Int(_)
            | StaticValueData::Float(_)
            | StaticValueData::String(_)
            | StaticValueData::Symbol(_)
            | StaticValueData::SelectorPattern(_) => Ok(true),
            StaticValueData::Tuple(id) => children_ok(
                self,
                &mut values
                    .tuple_positionals(*id)
                    .map_err(TestabilityError::Store)?
                    .iter()
                    .copied()
                    .chain(values.tuple_labeled_values(*id).map_err(TestabilityError::Store)?.iter().copied()),
            ),
            StaticValueData::Sequence(id) => children_ok(self, &mut values.get_sequence(*id).map_err(TestabilityError::Store)?.elements().iter().copied()),
            StaticValueData::Record(id) => children_ok(
                self,
                &mut values.get_record(*id).map_err(TestabilityError::Store)?.iter().map(|field| field.value),
            ),
            StaticValueData::Pack(id) => {
                let (pack, backing) = values.get_pack(*id).map_err(TestabilityError::Store)?;
                let start = pack.labeled_start as usize;
                let end = start
                    .checked_add(pack.labeled_len as usize)
                    .ok_or(TestabilityError::Store(StaticValueStoreError::InvalidPackSliceRange))?;
                let labeled = backing
                    .labeled_values
                    .get(start..end)
                    .ok_or(TestabilityError::Store(StaticValueStoreError::InvalidPackSliceRange))?;
                Ok(
                    children_ok(self, &mut values.pack_positionals(*id).map_err(TestabilityError::Store)?.iter().copied())?
                        && children_ok(self, &mut labeled.iter().copied())?,
                )
            }
            StaticValueData::Data(id) => {
                let data = values.get_data(*id).map_err(TestabilityError::Store)?;
                Ok(self.nominal(&data.owner) && children_ok(self, &mut data.components.iter().map(|(_, value)| *value))?)
            }
            StaticValueData::Variant(id) => {
                let variant = values.get_variant(*id).map_err(TestabilityError::Store)?;
                let known = self.enums.variant_info(&variant.variant).is_some()
                    || self.upstream.is_some_and(|upstream| upstream.variant_info(&variant.variant).is_some());
                Ok(known && children_ok(self, &mut variant.fields.iter().map(|(_, value)| *value))?)
            }
            _ => Ok(false),
        }
    }

    pub(crate) fn certify_type(&mut self, target: TypeId, depth: usize) -> Result<Option<CertifiedTestCarrier>, TestabilityError> {
        if self.check_type(target, depth)? {
            Ok(Some(CertifiedTestCarrier { ty: target }))
        } else {
            Ok(None)
        }
    }

    pub(crate) fn check_type(&mut self, target: TypeId, depth: usize) -> Result<bool, TestabilityError> {
        self.root_steps = 0;
        self.check_type_node(target, depth)
    }

    fn check_type_node(&mut self, target: TypeId, depth: usize) -> Result<bool, TestabilityError> {
        use crate::types::row::{AnonymousRecordRemainder, RecordRowTail};
        use crate::types::store::{AnonymousTupleRemainder, StaticArgument, TypeData};
        self.visit(depth)?;
        let types = self.types;
        let form = types.try_get(target).ok_or(TestabilityError::MissingType)?;
        if !types.is_proper_type(target) {
            return Ok(false);
        }
        let children_ok = |this: &mut Self, children: &mut dyn Iterator<Item = TypeId>| -> Result<bool, TestabilityError> {
            for child in children {
                if !this.check_type_node(child, depth + 1)? {
                    return Ok(false);
                }
            }
            Ok(true)
        };
        let remainder_ok = |this: &mut Self, remainder: AnonymousTupleRemainder| -> Result<bool, TestabilityError> {
            match remainder {
                AnonymousTupleRemainder::None | AnonymousTupleRemainder::Unconstrained => Ok(true),
                AnonymousTupleRemainder::Typed(ty) => this.check_type_node(ty, depth + 1),
            }
        };
        let certified = match form {
            TypeData::Any | TypeData::Never | TypeData::Unit | TypeData::ConstInt(_) => true,
            TypeData::Nominal { declaration } => self.nominal(declaration),
            TypeData::Exact(value) => self.check_value(StaticValueRef::new(types.values().id(), *value), depth + 1)?,
            TypeData::Union(members) | TypeData::Intersection(members) => children_ok(self, &mut members.iter().copied())?,
            TypeData::Tuple(tuple) => {
                children_ok(self, &mut tuple.elements.iter().map(|elem| elem.ty))?
                    && remainder_ok(self, tuple.positional_remainder)?
                    && remainder_ok(self, tuple.labeled_remainder)?
            }
            TypeData::Pack(pack) => {
                children_ok(self, &mut pack.elements.iter().map(|elem| elem.ty))?
                    && remainder_ok(self, pack.positional_remainder)?
                    && remainder_ok(self, pack.labeled_remainder)?
            }
            TypeData::Record(row_id) => {
                let row = types.record_row(*row_id);
                if !children_ok(self, &mut row.fields.iter().map(|field| field.ty))? {
                    return Ok(false);
                }
                match row.tail {
                    RecordRowTail::Closed => true,
                    RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => self.check_type_node(key_type, depth + 1)?,
                    RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => {
                        self.check_type_node(key_type, depth + 1)? && self.check_type_node(value_type, depth + 1)?
                    }
                    RecordRowTail::Parameter(_) | RecordRowTail::Projection(_) => false,
                }
            }
            TypeData::Applied { origin, arguments } => {
                !arguments.is_empty()
                    && arguments.iter().all(|arg| matches!(arg, StaticArgument::DynamicType))
                    && matches!(types.get(*origin), TypeData::Nominal { declaration } if self.nominal(declaration))
            }
            _ => false,
        };
        Ok(certified)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::static_value::EmptyStaticValueContractLookup;
    use crate::types::outcome::BudgetKind;
    use crate::types::relation::MapTypeHierarchy;
    use crate::types::store::TupleTypeElement;

    #[test]
    fn expanded_certification_limits_are_per_root_and_shared_across_imports() {
        let mut types = TypeStore::new();
        // Sixteen unique nodes expand into 65,535 visits. A unary wrapper
        // reaches the limit exactly; the next wrapper exceeds it.
        let mut tree = types.unit();
        for _ in 0..15 {
            tree = types.tuple(Box::new([TupleTypeElement::unlabeled(tree), TupleTypeElement::unlabeled(tree)]));
        }
        let boundary = types.tuple(Box::new([TupleTypeElement::unlabeled(tree)]));
        let excessive = types.tuple(Box::new([TupleTypeElement::unlabeled(boundary)]));
        let hierarchy = MapTypeHierarchy::default();
        let declarations = DeclarationTypeTable::default();
        let enums = EnumSemanticTable::default();
        let cancellation = CancellationToken::new();
        let upstream = EmptyStaticValueContractLookup;
        for import in [false, true] {
            let mut budget = QueryBudget::new(3 * RUNTIME_TEST_MAX_STEPS as u64);
            let mut admission = if import {
                StaticTestability::for_import(&types, &hierarchy, &declarations, &enums, &upstream, &mut budget, &cancellation)
            } else {
                StaticTestability::new(&types, &hierarchy, None, &enums, &mut budget, &cancellation)
            };
            assert!(admission.certify_type(boundary, 0).unwrap().is_some());
            assert!(
                admission.certify_type(boundary, 0).unwrap().is_some(),
                "each root receives its own runtime ceiling"
            );
            assert!(matches!(
                admission.certify_type(excessive, 0),
                Err(TestabilityError::Budget(report))
                    if report.kind() == BudgetKind::Steps
                        && report.limit() == RUNTIME_TEST_MAX_STEPS as u64
                        && report.used() == RUNTIME_TEST_MAX_STEPS as u64 + 1
            ));
            assert_eq!(budget.steps_taken, 3 * RUNTIME_TEST_MAX_STEPS as u64);
        }
    }

    #[test]
    fn expanded_certification_rechecks_depth_at_every_path() {
        let mut types = TypeStore::new();
        let shared = types.tuple(Box::new([TupleTypeElement::unlabeled(types.unit())]));
        let mut deep = shared;
        for _ in 0..RUNTIME_TEST_MAX_DEPTH - 1 {
            deep = types.tuple(Box::new([TupleTypeElement::unlabeled(deep)]));
        }
        let target = types.tuple(Box::new([TupleTypeElement::unlabeled(shared), TupleTypeElement::unlabeled(deep)]));
        let hierarchy = MapTypeHierarchy::default();
        let enums = EnumSemanticTable::default();
        let cancellation = CancellationToken::new();
        let mut budget = QueryBudget::default();
        let mut admission = StaticTestability::new(&types, &hierarchy, None, &enums, &mut budget, &cancellation);
        assert!(admission.check_type(deep, 0).unwrap());
        assert!(matches!(
            admission.check_type(target, 0),
            Err(TestabilityError::Budget(report)) if report.kind() == BudgetKind::TypeDepth
        ));
    }
}
