//! Portable executable constant recipes. These rows describe immutable
//! construction inputs; they do not serialize VM objects or heap state.

use crate::module_world::{Decode, Wire, record, tagged};
use crate::{ArtifactError, BinaryWriter, ValidationLimits};
use telos_type_meta::identity::{StableCallableRef, StableDeclarationRef, StableDispatchSide, StableModuleRef, StableProjectRef};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeAnchorId(pub u32);
impl Wire for NativeAnchorId {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.0.write(out)
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        Ok(Self(u32::read(input)?))
    }
}

record!(StableClassRefV1 {
    declaration: StableDeclarationRef,
    side: StableDispatchSide,
});

tagged!(MethodSignatureKindV1 {
    0 => Method { slots: u8 },
    1 => Getter,
    2 => Setter,
    3 => SubscriptGet { slots: u8 },
    4 => SubscriptSet { slots: u8 },
});

tagged!(RestModeV1 {
    0 => Positional { param_index: u16 },
    1 => Labeled { param_index: u16 },
    2 => Split { positional_param_index: u16, labeled_param_index: u16 },
    3 => Complete { param_index: u16 },
});
record!(RestLayoutV1 {
    fixed_positionals: u8,
    fixed_labels: Vec<String>,
    mode: RestModeV1,
});
record!(MethodSignatureV1 {
    selector: String,
    kind: MethodSignatureKindV1,
    positional_arity: u8,
    rest: Option<RestLayoutV1>,
});

tagged!(VisibilityV1 {
    0 => Public,
    1 => Private,
    2 => Protected,
    3 => Module,
    4 => Package,
    5 => Internal,
});
record!(MethodOriginV1 {
    module: Option<StableModuleRef>,
    package: Option<StableModuleRef>,
    project: Option<StableProjectRef>,
});
record!(ContractRecipeV1 {
    predicate: String,
    value: super::prototype::ConstantId,
});
tagged!(InheritedAliasTargetV1 {
    0 => Direct,
    1 => RouteArm { parent_rank: u16 },
});
tagged!(MethodBodyV1 {
    0 => Closure { template: super::prototype::ConstantId },
    1 => Native { anchor: NativeAnchorId },
    2 => InheritedAlias { target: InheritedAliasTargetV1 },
    3 => AttributeProvided,
});
record!(MethodRecipeV1 {
    body: MethodBodyV1,
    signature: MethodSignatureV1,
    holder: Option<StableClassRefV1>,
    access_owner: Option<StableClassRefV1>,
    visibility: VisibilityV1,
    origin: MethodOriginV1,
    contracts: Option<Vec<ContractRecipeV1>>,
    attributes: Vec<super::prototype::ConstantId>,
    attributes_frozen: bool,
});

// Tag 2 is reserved forever for `PortableSurfaceRestDomainV1::Declared` (which peeks byte 2
// before delegating to `SelectorPatternV1::read`). `Any` MUST use tag 3.
tagged!(SelectorBaseV1 {
    0 => Named { name: String },
    1 => Subscript,
    3 => Any,
});
tagged!(SelectorKindV1 {
    0 => Getter,
    1 => Setter,
    2 => Method,
    3 => SubscriptGet,
    4 => SubscriptSet,
});
tagged!(SelectorSlotV1 {
    0 => Positional,
    1 => Label { label: String },
});
tagged!(SelectorKindPatternV1 {
    0 => AnyNamed,
    1 => NamedAccessors,
    2 => AnySubscript,
    3 => Exact { kind: SelectorKindV1 },
    4 => Any,
});
record!(SelectorPatternV1 {
    base: SelectorBaseV1,
    kind: SelectorKindPatternV1,
    prefix: Vec<SelectorSlotV1>,
    suffix: Vec<SelectorSlotV1>,
    has_gap: bool,
});

tagged!(
    /// Portable recipe for an executable constant.
    ///
    /// `DetachedMethodRef` records only the stable identity of a canonical method
    /// owned by an earlier dependency. It carries no implementation or ownership;
    /// validation and materialization require the matching dependency method to
    /// be installed. The recipe is part of executable schema 2; schema 1 remains
    /// readable with its original closed tag set.
    ConstantRecipeV1 {
    0 => None,
    1 => Unit,
    2 => EmptyRecord,
    3 => EmptyPack,
    4 => Boolean { value: bool },
    5 => Integer { bits: u64 },
    6 => Float { bits: u64 },
    7 => Character { scalar: u32 },
    8 => Symbol { text: String },
    9 => String { text: String },
    10 => BigInteger { negative: bool, magnitude: Vec<u8> },
    11 => Class { reference: StableClassRefV1 },
    12 => Module { module: StableModuleRef },
    13 => ClosureTemplate {
        prototype: super::prototype::PrototypeId,
        module: StableModuleRef,
        lexical_class: Option<StableClassRefV1>,
        super_anchor: Option<StableClassRefV1>
    },
    14 => Method { recipe: MethodRecipeV1 },
    15 => SelectorPattern { pattern: SelectorPatternV1 },
    16 => Vector { elements: Vec<super::prototype::ConstantId> },
    17 => FrozenArray { elements: Vec<super::prototype::ConstantId> },
    18 => Tuple {
        positionals: Vec<super::prototype::ConstantId>,
        labels: Vec<String>,
        labeled_values: Vec<super::prototype::ConstantId>
    },
    19 => Record { labels: Vec<String>, values: Vec<super::prototype::ConstantId> },
    20 => Pack {
        positionals: Vec<super::prototype::ConstantId>,
        labels: Vec<String>,
        labeled_values: Vec<super::prototype::ConstantId>
    },
    21 => Nil,
    // Resolves to the dependency's already-installed canonical method object.
    // This reference transfers no method implementation ownership.
    22 => DetachedMethodRef { callable: StableCallableRef },
    }
);

#[cfg(test)]
mod tests {
    use super::{ConstantRecipeV1, StableCallableRef};
    use crate::module_world::{Decode, Wire};
    use crate::{BinaryReader, BinaryWriter, CodecError, ValidationLimits};
    use telos_type_meta::allocation::AllocationBudget;
    use telos_type_meta::identity::{StableCallableOwnerRef, StableDeclarationRef, StableDispatchSide, StableModuleRef, StableProjectRef};

    fn callable() -> StableCallableRef {
        StableCallableRef {
            owner: StableCallableOwnerRef::Declaration(StableDeclarationRef {
                module: StableModuleRef {
                    project: StableProjectRef::Builtin {
                        namespace: "dependency".into(),
                        version: "1.0.0".into(),
                    },
                    path: Box::new(["lib".into()]),
                },
                path: Box::new(["Provider".into()]),
            }),
            side: StableDispatchSide::Instance,
            selector: "read".into(),
        }
    }

    fn decode(bytes: &[u8]) -> Result<ConstantRecipeV1, crate::ArtifactError> {
        let mut budget = AllocationBudget::new(4096);
        let mut input = Decode {
            reader: BinaryReader::new(bytes),
            limits: ValidationLimits::default(),
            allocations: &mut budget,
            items_left: 100,
            depth: 0,
            semantic_world_schema: None,
        };
        ConstantRecipeV1::read(&mut input)
    }

    #[test]
    fn detached_method_reference_has_a_distinct_portable_recipe_tag() {
        let expected = ConstantRecipeV1::DetachedMethodRef { callable: callable() };
        let mut writer = BinaryWriter::new();
        expected.write(&mut writer).expect("encode detached-method reference");
        let bytes = writer.into_vec();

        assert_eq!(bytes.first(), Some(&22));
        assert_eq!(decode(&bytes).expect("decode detached-method reference"), expected);
    }

    #[test]
    fn unknown_constant_recipe_tags_fail_deterministically() {
        let first = decode(&[23]).expect_err("unknown recipe tag must be rejected");
        let second = decode(&[23]).expect_err("unknown recipe tag must be rejected consistently");

        assert_eq!(first.to_string(), second.to_string());
        assert!(matches!(first, crate::ArtifactError::Codec(CodecError::CorruptedData(_))));
    }

    #[test]
    fn selector_base_any_uses_tag_3_and_rejects_reserved_tag_2() {
        use super::{SelectorBaseV1, SelectorKindPatternV1, SelectorPatternV1};

        let pattern = SelectorPatternV1 {
            base: SelectorBaseV1::Any,
            kind: SelectorKindPatternV1::Any,
            prefix: Vec::new(),
            suffix: Vec::new(),
            has_gap: true,
        };
        let mut writer = BinaryWriter::new();
        pattern.write(&mut writer).expect("encode wildcard selector pattern");
        let bytes = writer.into_vec();
        assert_eq!(bytes[0], 3, "SelectorBaseV1::Any must encode as tag 3");
        assert_eq!(bytes[1], 4, "SelectorKindPatternV1::Any must encode as tag 4");

        let mut budget = AllocationBudget::new(4096);
        let mut input = Decode {
            reader: BinaryReader::new(&bytes),
            limits: ValidationLimits::default(),
            allocations: &mut budget,
            items_left: 100,
            depth: 0,
            semantic_world_schema: None,
        };
        assert_eq!(SelectorPatternV1::read(&mut input).expect("decode wildcard selector pattern"), pattern);

        // Tag 2 is reserved forever for PortableSurfaceRestDomainV1::Declared and must be rejected.
        let mut budget2 = AllocationBudget::new(4096);
        let mut bad_input = Decode {
            reader: BinaryReader::new(&[2]),
            limits: ValidationLimits::default(),
            allocations: &mut budget2,
            items_left: 100,
            depth: 0,
            semantic_world_schema: None,
        };
        assert!(SelectorBaseV1::read(&mut bad_input).is_err(), "tag 2 must be rejected by SelectorBaseV1");
    }
}
