//! Producer evidence for checked Tuple keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum KeyProducer {
    Literal,
    Signed(&'static str),
    Module(String),
    Parameter(u32),
}

impl KeyProducer {
    pub(crate) fn checked(store: &telos_semantic::types::store::TypeStore, row: &telos_semantic::core_surface::tuple_calls::TupleAtSourceObservation) -> Option<Self> {
        use telos_semantic::core_surface::tuple_calls::{TupleAtSourceKey, TupleAtKeyOrigin};
        if let TupleAtSourceKey::Dependent(term) = row.key() {
            let telos_semantic::types::store::TypeData::Parameter(id) = store.get(*term) else { return None; };
            return Some(Self::Parameter(store.try_type_parameter(*id)?.index));
        }
        let TupleAtSourceKey::Exact { origin, .. } = row.key() else { return None };
        match origin {
            TupleAtKeyOrigin::Literal => Some(Self::Literal),
            TupleAtKeyOrigin::SignedLiteral(op) => match op.selector.encode().as_str() {
                "+" => Some(Self::Signed("+")),
                "-" => Some(Self::Signed("-")),
                _ => None,
            },
            TupleAtKeyOrigin::ModuleConstant(id) => Some(Self::Module(id.name().to_string())),
            _ => None,
        }
    }

    pub(crate) fn parameter(owner: &telos_type_meta::identity::StableCallableRef, index: u32) -> telos_type_meta::StableTypeParameterRef {
        telos_type_meta::StableTypeParameterRef {
            owner: telos_type_meta::generic::StableTypeParameterOwnerRef::Callable(owner.clone()),
            index,
        }
    }

    pub(crate) fn magnitude(&self, value: Option<&num_bigint::BigInt>) -> Option<num_bigint::BigInt> {
        let value = value?;
        Some(if matches!(self, Self::Signed("-")) { -value } else { value.clone() })
    }
}
