//! Producer evidence for checked Tuple keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RangeEndpointProducer {
    Literal(num_bigint::BigInt),
    Signed { sign: &'static str, magnitude: num_bigint::BigInt },
    Module { name: String, value: num_bigint::BigInt },
}

impl RangeEndpointProducer {
    fn from_endpoint(endpoint: &telos_semantic::core_surface::tuple_calls::TupleRangeEndpoint) -> Option<Self> {
        use telos_semantic::core_surface::tuple_calls::TupleAtKeyOrigin;
        let value = endpoint.value.to_bigint();
        match &endpoint.origin {
            TupleAtKeyOrigin::Literal => Some(Self::Literal(value)),
            TupleAtKeyOrigin::SignedLiteral(op) => match op.selector.encode().as_str() {
                "+" => Some(Self::Signed { sign: "+", magnitude: value }),
                "-" => Some(Self::Signed { sign: "-", magnitude: -value }),
                _ => None,
            },
            TupleAtKeyOrigin::ModuleConstant(id) => Some(Self::Module {
                name: id.name().to_string(),
                value,
            }),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum KeyProducer {
    Literal,
    Signed(&'static str),
    Module(String),
    Parameter(u32),
    SymbolLiteral(String),
    SymbolModule {
        name: String,
        value: String,
    },
    RangeModule {
        id: telos_semantic::static_constant::StaticConstantId,
    },
    Range {
        lower: Option<RangeEndpointProducer>,
        upper: Option<RangeEndpointProducer>,
        inclusive: bool,
    },
}

impl KeyProducer {
    pub(crate) fn checked(
        store: &telos_semantic::types::store::TypeStore,
        row: &telos_semantic::core_surface::tuple_calls::TupleAtSourceObservation,
    ) -> Option<Self> {
        use telos_semantic::core_surface::tuple_calls::{TupleAtKeyOrigin, TupleAtSourceKey};
        if let TupleAtSourceKey::Dependent(term) = row.key() {
            let telos_semantic::types::store::TypeData::Parameter(id) = store.get(*term) else {
                return None;
            };
            return Some(Self::Parameter(store.try_type_parameter(*id)?.index));
        }
        match row.key() {
            TupleAtSourceKey::Exact { origin, .. } => match origin {
                TupleAtKeyOrigin::Literal => Some(Self::Literal),
                TupleAtKeyOrigin::SignedLiteral(op) => match op.selector.encode().as_str() {
                    "+" => Some(Self::Signed("+")),
                    "-" => Some(Self::Signed("-")),
                    _ => None,
                },
                TupleAtKeyOrigin::ModuleConstant(id) => Some(Self::Module(id.name().to_string())),
                _ => None,
            },
            TupleAtSourceKey::ExactSymbol { value, origin } => match origin {
                TupleAtKeyOrigin::Literal => Some(Self::SymbolLiteral(value.to_string())),
                TupleAtKeyOrigin::ModuleConstant(id) => Some(Self::SymbolModule {
                    name: id.name().to_string(),
                    value: value.to_string(),
                }),
                _ => None,
            },
            TupleAtSourceKey::RangeConstant { id, .. } => Some(Self::RangeModule { id: id.clone() }),
            TupleAtSourceKey::ExactRange { lower, upper, inclusive } => {
                let lower = match lower {
                    Some(endpoint) => Some(RangeEndpointProducer::from_endpoint(endpoint)?),
                    None => None,
                };
                let upper = match upper {
                    Some(endpoint) => Some(RangeEndpointProducer::from_endpoint(endpoint)?),
                    None => None,
                };
                Some(Self::Range {
                    lower,
                    upper,
                    inclusive: *inclusive,
                })
            }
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
