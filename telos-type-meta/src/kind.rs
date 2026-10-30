//! Indexed kind graph.

use crate::fingerprint::Fingerprint128;
use crate::identity::StableDeclarationRef;
use crate::type_node::TypeNodeId;
use serde::{Deserialize, Serialize};

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct KindNodeId(pub u32);

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum StaticDomainRef {
    ConstInt,
    Nominal {
        declaration: StableDeclarationRef,
    },
    Associated {
        declaration: crate::identity::StableAssociatedStaticDomainDeclarationRef,
        owner_environment: Box<[crate::type_node::StaticArgumentRef]>,
    },
}

/// Mirror of `universe.typing.domain.BinderMode` for serialized type metadata.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum BinderModeRef {
    Single,
    Positional,
    Labeled,
    Complete,
    Fields,
}

/// Lane of an internal pack representation node for serialized type metadata.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum PackLaneRef {
    Positional,
    Labeled,
    Complete,
}

/// One arrow parameter for serialized kind metadata.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct ParameterNode {
    pub mode: BinderModeRef,
    pub element: TypeNodeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum KindNode {
    Type,
    Row { field: TypeNodeId },
    Arrow { parameters: Box<[ParameterNode]>, result: TypeNodeId },
    Bound { level: u32 },
    PackRepr { lane: PackLaneRef, element: TypeNodeId },
    StaticDomain(StaticDomainRef),
    // Historical variants for backwards compatibility with schema < 15:
    RecordRow,
    TypePack,
    LabeledTypePack,
    CompleteTypePack,
    LegacyArrow { parameters: Box<[KindNodeId]>, result: KindNodeId },
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct KindNodeEntry {
    pub node: KindNode,
    pub structural_fingerprint: Fingerprint128,
}
