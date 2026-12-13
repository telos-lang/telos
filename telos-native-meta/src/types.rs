//! Static symbolic type and callable specification structures.

use crate::universe::UniverseKey;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum KindSpec {
    Type,
    StaticDomain {
        form: &'static TypeExprSpec,
    },
    Arrow {
        parameters: &'static [KindSpec],
        result: &'static KindSpec,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct TypeParameterDeclSpec {
    pub name: &'static str,
    pub kind: KindSpec,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct UniverseTypeFormSpec {
    pub owner: UniverseKey,
    pub parameters: &'static [TypeParameterDeclSpec],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum TypeExprSpec {
    Unknown,
    Never,
    SelfType,
    Universe(UniverseKey),
    Parameter(&'static str),
    Applied {
        origin: &'static TypeExprSpec,
        arguments: &'static [TypeExprSpec],
    },
    Member {
        subject: &'static TypeExprSpec,
        name: &'static str,
    },
    Union(&'static [TypeExprSpec]),
    Tuple(&'static ParameterTupleSpec),
    OpenCompletePack(&'static TypeExprSpec),
    OpenTuple {
        positional_rest: Option<&'static TypeExprSpec>,
        labeled_rest: Option<&'static TypeExprSpec>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct LabeledParameterSpec {
    pub label: &'static str,
    pub ty: &'static TypeExprSpec,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct RestParameterSpec {
    pub ty: Option<&'static TypeExprSpec>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct ParameterTupleSpec {
    pub positional: &'static [TypeExprSpec],
    pub labeled: &'static [LabeledParameterSpec],
    pub rest: Option<RestParameterSpec>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct TypeParameterSpec {
    pub name: &'static str,
    pub kind: KindSpec,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum GenericConstraintSpec {
    Subtype {
        lower: &'static TypeExprSpec,
        upper: &'static TypeExprSpec,
    },
    Equivalent {
        left: &'static TypeExprSpec,
        right: &'static TypeExprSpec,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct CallableTypeSpec {
    pub type_params: &'static [TypeParameterSpec],
    pub params: &'static ParameterTupleSpec,
    pub return_type: &'static TypeExprSpec,
    pub constraints: &'static [GenericConstraintSpec],
}
