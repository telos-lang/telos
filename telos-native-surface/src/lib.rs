//! Canonical native member declarations shared by the runtime and tooling.
//!
//! This crate deliberately contains no VM, AST, or LSP dependency. The runtime
//! validates its primitive registration against this surface, while the LSP
//! uses it to expose native members without linking the runtime.

pub use telos_native_meta::*;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::OnceLock;

/// Native member category.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum NativeMemberKind {
    /// Ordinary method.
    Method,
    /// Bare-name getter.
    Getter,
    /// Setter member.
    Setter,
}

/// Rich native surface record preserving complete declarative metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeSurfaceRecord {
    pub surface: PrimitiveSurfaceSpec,
    pub kind: NativeMemberKind,
    pub abi: PrimitiveAbi,
    pub return_shape: NativeReturnShape,
}

/// Stable identity of a native surface row.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct NativeSurfaceId(pub PrimitiveKey);

impl NativeSurfaceRecord {
    pub const fn owner(&self) -> UniverseKey {
        self.surface.key.owner
    }

    pub const fn id(&self) -> NativeSurfaceId {
        NativeSurfaceId(self.surface.key)
    }

    pub const fn side(&self) -> NativeDispatch {
        self.surface.key.side
    }

    pub const fn selector(&self) -> &'static str {
        self.surface.key.selector
    }

    pub const fn visibility(&self) -> NativeVisibility {
        self.surface.visibility
    }

    pub const fn stability(&self) -> NativeStability {
        self.surface.stability
    }

    pub const fn anchor(&self) -> NativeAnchorPolicy {
        self.surface.anchor
    }

    pub const fn params(&self) -> &'static ParameterTupleSpec {
        self.surface.params
    }

    pub const fn returns(&self) -> &'static TypeExprSpec {
        self.surface.returns
    }

    pub const fn callable(&self) -> &'static CallableTypeSpec {
        self.surface.callable
    }

    pub const fn raises(&self) -> RaisesSpec {
        self.surface.raises
    }

    pub const fn effects(&self) -> EffectSpec {
        self.surface.effects
    }

    pub const fn flow(&self) -> ReturnFlowSpec {
        self.surface.flow
    }

    pub const fn intrinsic(&self) -> Option<NativeIntrinsicId> {
        self.surface.intrinsic
    }

    pub const fn runtime_intrinsic(&self) -> Option<RuntimeIntrinsicOperation> {
        self.surface.runtime_intrinsic
    }

    pub const fn trust(&self) -> NativeTrust {
        self.surface.trust
    }

    pub const fn docs(&self) -> Option<&'static str> {
        self.surface.docs
    }

    pub const fn conceptual(&self) -> Option<&'static str> {
        self.surface.conceptual
    }

    pub const fn lifecycle(&self) -> NativeLifecycleSpec {
        self.surface.lifecycle
    }
}

pub mod generated;
pub use generated::NATIVE_MODULE_FUNCTIONS;
pub use generated::NATIVE_SURFACES;

/// Trait defaults use detached witness dispatch and have no class key.
pub const ERROR_RAISE_DEFAULT: NativeTraitDefaultKey = NativeTraitDefaultKey {
    module_path: "diagnostic.protocol",
    trait_name: "Error",
    selector: "raise()",
};

pub const NATIVE_TRAIT_DEFAULTS: &[NativeTraitDefaultKey] = &[ERROR_RAISE_DEFAULT];

/// Finds a registered native function by its canonical Universe module path
/// and exact selector.
pub fn find_native_module_function(module_path: &str, selector: &str) -> Option<NativeModuleFunctionKey> {
    NATIVE_MODULE_FUNCTIONS
        .iter()
        .copied()
        .find(|key| key.module_path == module_path && key.selector == selector)
}

/// Stable 128-bit structural catalog fingerprint.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct NativeCatalogFingerprint(pub [u8; 16]);

/// Indexed VM-free native surface catalog.
pub struct NativeSurfaceCatalog {
    records: &'static [NativeSurfaceRecord],
    index: OnceLock<BTreeMap<PrimitiveKey, usize>>,
    selector_only_index: OnceLock<BTreeMap<String, usize>>,
}

impl NativeSurfaceCatalog {
    pub const fn new(records: &'static [NativeSurfaceRecord]) -> Self {
        Self {
            records,
            index: OnceLock::new(),
            selector_only_index: OnceLock::new(),
        }
    }

    pub fn records(&self) -> &'static [NativeSurfaceRecord] {
        self.records
    }

    pub fn iter(&self) -> impl Iterator<Item = &'static NativeSurfaceRecord> {
        self.records.iter()
    }

    pub fn find(&self, key: PrimitiveKey) -> Option<&'static NativeSurfaceRecord> {
        let index = self
            .index
            .get_or_init(|| self.records.iter().enumerate().map(|(index, record)| (record.surface.key, index)).collect());
        index.get(&key).and_then(|index| self.records.get(*index))
    }

    /// Finds the sole native binding of an entry.
    ///
    /// An entry bound through exact typed arms has no single row and yields
    /// `None`; use [`Self::typed_arms`] for those.
    pub fn find_selector(&self, owner: UniverseKey, side: NativeDispatch, selector: &str) -> Option<&'static NativeSurfaceRecord> {
        self.records
            .iter()
            .find(|record| record.owner() == owner && record.side() == side && record.selector() == selector && !record.surface.key.is_typed_arm())
    }

    /// Every exact typed-arm binding of one entry, in catalog order.
    pub fn typed_arms(&self, owner: UniverseKey, side: NativeDispatch, selector: &str) -> impl Iterator<Item = &'static NativeSurfaceRecord> + '_ {
        let selector = selector.to_owned();
        self.records
            .iter()
            .filter(move |record| record.owner() == owner && record.side() == side && record.selector() == selector && record.surface.key.is_typed_arm())
    }

    /// Finds the first canonical row for a selector when owner information is
    /// unavailable, using stable key order to keep ambiguous legacy lookups
    /// deterministic.
    pub fn find_selector_any(&self, selector: &str) -> Option<&'static NativeSurfaceRecord> {
        let index = self.selector_only_index.get_or_init(|| {
            let mut ordered = self.records.iter().enumerate().collect::<Vec<_>>();
            ordered.sort_by_key(|(_, record)| record.surface.key.sort_key());
            ordered.into_iter().fold(BTreeMap::new(), |mut index, (position, record)| {
                index.entry(record.selector().to_owned()).or_insert(position);
                index
            })
        });
        index.get(selector).and_then(|index| self.records.get(*index))
    }

    pub fn fingerprint(&self) -> NativeCatalogFingerprint {
        catalog_fingerprint_for(self.records)
    }
}

pub static NATIVE_SURFACE_CATALOG: NativeSurfaceCatalog = NativeSurfaceCatalog::new(NATIVE_SURFACES);

/// Finds a canonical native surface record by owner, side, and selector.
pub fn find_native_surface(owner: UniverseKey, side: NativeDispatch, selector: &str) -> Option<&'static NativeSurfaceRecord> {
    NATIVE_SURFACE_CATALOG.find_selector(owner, side, selector)
}

pub fn find_native_surface_by_selector(selector: &str) -> Option<&'static NativeSurfaceRecord> {
    NATIVE_SURFACE_CATALOG.find_selector_any(selector)
}

/// Every exact typed-arm native binding of one entry.
pub fn native_typed_arms(owner: UniverseKey, side: NativeDispatch, selector: &str) -> impl Iterator<Item = &'static NativeSurfaceRecord> {
    NATIVE_SURFACE_CATALOG.typed_arms(owner, side, selector)
}

/// Returns an iterator over all canonical native surface records for a given owner.
pub fn native_surfaces_for_owner(owner: UniverseKey) -> impl Iterator<Item = &'static NativeSurfaceRecord> {
    NATIVE_SURFACE_CATALOG.iter().filter(move |s| s.owner() == owner)
}

/// Computes a deterministic structural fingerprint. Debug source locations
/// are not part of `PrimitiveSurfaceSpec` and therefore cannot affect this
/// value.
pub fn catalog_fingerprint() -> NativeCatalogFingerprint {
    static FINGERPRINT: OnceLock<NativeCatalogFingerprint> = OnceLock::new();
    *FINGERPRINT.get_or_init(|| NATIVE_SURFACE_CATALOG.fingerprint())
}

pub fn catalog_fingerprint_for(records: &[NativeSurfaceRecord]) -> NativeCatalogFingerprint {
    let mut left = 0xcbf29ce484222325_u64;
    let mut right = 0x84222325cbf29ce4_u64;
    let mut previous_key = None;
    for _ in 0..records.len() {
        // Catalog keys are unique (validated by `validate_native_surface_catalog`).
        // Repeated selection preserves the historical sorted byte stream without
        // allocating a sorted index during source-free artifact loading.
        let Some(record) = records
            .iter()
            .filter(|record| previous_key.is_none_or(|key| record.surface.key.sort_key() > key))
            .min_by_key(|record| record.surface.key.sort_key())
        else {
            break;
        };
        let mut writer = FingerprintWriter {
            left: &mut left,
            right: &mut right,
        };
        std::write!(
            writer,
            "{:?}|{:?}|{}{}{}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}",
            record.surface.key.owner,
            record.surface.key.side,
            record.surface.key.selector,
            // The arm label extends the selector field only for typed-arm
            // rows, so the byte stream of sole bindings is unchanged.
            if record.surface.key.is_typed_arm() { "#" } else { "" },
            record.surface.key.arm,
            record.kind,
            record.surface.visibility,
            record.surface.stability,
            record.surface.callable,
            record.surface.params,
            record.surface.returns,
            record.surface.raises,
            record.surface.effects,
            record.surface.flow,
            record.surface.lifecycle,
            record.surface.signature_mode,
            record.surface.intrinsic,
            record.surface.runtime_intrinsic,
            record.surface.trust,
            record.surface.docs,
            record.surface.conceptual,
            record.abi,
            record.return_shape,
        )
        .expect("writing a fingerprint cannot fail");
        previous_key = Some(record.surface.key.sort_key());
    }
    for key in NATIVE_TRAIT_DEFAULTS {
        let mut writer = FingerprintWriter {
            left: &mut left,
            right: &mut right,
        };
        write!(
            writer,
            "trait-default-v1|{}|{}|{}|instance|value|final|Never",
            key.module_path, key.trait_name, key.selector
        )
        .expect("writing to a fingerprint cannot fail");
    }
    let mut bytes = [0_u8; 16];
    bytes[..8].copy_from_slice(&left.to_le_bytes());
    bytes[8..].copy_from_slice(&right.to_le_bytes());
    NativeCatalogFingerprint(bytes)
}

struct FingerprintWriter<'a> {
    left: &'a mut u64,
    right: &'a mut u64,
}

impl std::fmt::Write for FingerprintWriter<'_> {
    fn write_str(&mut self, value: &str) -> std::fmt::Result {
        for byte in value.as_bytes() {
            *self.left ^= u64::from(*byte);
            *self.left = self.left.wrapping_mul(0x100000001b3);
            *self.right ^= u64::from(*byte).rotate_left(1);
            *self.right = self.right.wrapping_mul(0x9e3779b185ebca87);
        }
        Ok(())
    }
}

/// Validates intrinsic declarations against their legal fallback selectors.
pub fn validate_intrinsic_expectations(records: &[NativeSurfaceRecord]) -> Result<(), Vec<String>> {
    let mut failures = Vec::new();
    let expected = [
        (NativeIntrinsicId::BoolAnd, UniverseKey::Bool, NativeDispatch::Instance, "and(_)", 1_usize),
        (NativeIntrinsicId::BoolOr, UniverseKey::Bool, NativeDispatch::Instance, "or(_)", 1_usize),
        (NativeIntrinsicId::BoolNot, UniverseKey::Bool, NativeDispatch::Instance, "not", 0_usize),
    ];
    for record in records {
        let Some(intrinsic) = record.intrinsic() else { continue };
        let Some(expectation) = expected.iter().find(|entry| entry.0 == intrinsic) else {
            failures.push(format!("unsupported intrinsic {intrinsic:?} on {}", record.selector()));
            continue;
        };
        let (_, owner, side, selector, arity) = *expectation;
        if record.owner() != owner || record.side() != side || record.selector() != selector {
            failures.push(format!("intrinsic {intrinsic:?} has illegal key {:?}", record.surface.key));
        }
        let actual_arity = record.params().positional.len() + record.params().labeled.len();
        if actual_arity != arity {
            failures.push(format!("intrinsic {intrinsic:?} has arity {actual_arity}, expected {arity}"));
        }
    }
    if failures.is_empty() { Ok(()) } else { Err(failures) }
}

/// Returns the supported fast representation shapes and exact-callable domain
/// representation for a validated native runtime-intrinsic binding.
///
/// Keyed strictly by `(operation, owner, side, arm)` — never by selector
/// spelling.
pub const fn runtime_intrinsic_shape_spec(
    operation: RuntimeIntrinsicOperation,
    key: PrimitiveKey,
) -> Option<(&'static [RuntimeIntrinsicFastShape], RuntimeIntrinsicDomainRepresentation)> {
    use RuntimeIntrinsicDomainRepresentation as Dom;
    use RuntimeIntrinsicFastShape as Shape;
    use RuntimeIntrinsicOperation as Op;

    const INT_INT: &[Shape] = &[Shape::ImmediateIntImmediateInt];
    const FLOAT_FLOAT: &[Shape] = &[Shape::FloatFloat];
    const FLOAT: &[Shape] = &[Shape::Float];
    const BOOL: &[Shape] = &[Shape::Bool];
    const CHAR: &[Shape] = &[Shape::Char];
    const OPTIONCARRIER: &[Shape] = &[Shape::OptionCarrier];
    const STRINGOBJECT: &[Shape] = &[Shape::StringObject];
    const STRINGOBJECTIMMEDIATEINT: &[Shape] = &[Shape::StringObjectImmediateInt];
    const STRINGOBJECTSTRINGOBJECT: &[Shape] = &[Shape::StringObjectStringObject];
    const LISTOBJECT: &[Shape] = &[Shape::ListObject];
    const ARRAYOBJECT: &[Shape] = &[Shape::ArrayObject];
    const VECTOROBJECT: &[Shape] = &[Shape::VectorObject];
    const SLICEOBJECT: &[Shape] = &[Shape::SliceObject];
    const TUPLEVALUE: &[Shape] = &[Shape::TupleValue];
    const TUPLEVALUEIMMEDIATEINT: &[Shape] = &[Shape::TupleValueImmediateInt];
    const BYTESOBJECT: &[Shape] = &[Shape::BytesObject];
    const BYTESOBJECTIMMEDIATEINT: &[Shape] = &[Shape::BytesObjectImmediateInt];
    const LISTOBJECTIMMEDIATEINT: &[Shape] = &[Shape::ListObjectImmediateInt];
    const ARRAYOBJECTIMMEDIATEINT: &[Shape] = &[Shape::ArrayObjectImmediateInt];
    const VECTOROBJECTIMMEDIATEINT: &[Shape] = &[Shape::VectorObjectImmediateInt];
    const SLICEOBJECTIMMEDIATEINT: &[Shape] = &[Shape::SliceObjectImmediateInt];
    const NUMERIC_BOTH: &[Shape] = &[Shape::ImmediateIntImmediateInt, Shape::FloatFloat];

    match (operation, key.owner, key.side) {
        (Op::OptionIsSome | Op::OptionIsNone, UniverseKey::Option, NativeDispatch::Instance) if key.arm.is_empty() => Some((OPTIONCARRIER, Dom::Variable)),
        (Op::StringByteCount | Op::StringHash, UniverseKey::String, NativeDispatch::Instance) if key.arm.is_empty() => Some((STRINGOBJECT, Dom::Variable)),
        (Op::StringByteAt | Op::StringIsCharBoundary, UniverseKey::String, NativeDispatch::Instance) if key.arm.is_empty() => {
            Some((STRINGOBJECTIMMEDIATEINT, Dom::Variable))
        }
        (Op::StringRawEquals, UniverseKey::String, NativeDispatch::Instance) if key.arm.is_empty() => Some((STRINGOBJECTSTRINGOBJECT, Dom::Variable)),
        (Op::ListLength, UniverseKey::List, NativeDispatch::Instance) if key.arm.is_empty() => Some((LISTOBJECT, Dom::Variable)),
        (Op::ArrayLength, UniverseKey::Array, NativeDispatch::Instance) if key.arm.is_empty() => Some((ARRAYOBJECT, Dom::Variable)),
        (Op::VectorLength, UniverseKey::Vector, NativeDispatch::Instance) if key.arm.is_empty() => Some((VECTOROBJECT, Dom::Variable)),
        (Op::SliceLength, UniverseKey::Slice, NativeDispatch::Instance) if key.arm.is_empty() => Some((SLICEOBJECT, Dom::Variable)),
        (Op::TupleSize | Op::TuplePositionalSize | Op::TupleLabeledSize, UniverseKey::Tuple, NativeDispatch::Instance) if key.arm.is_empty() => {
            Some((TUPLEVALUE, Dom::Variable))
        }
        (Op::TupleLabelAt, UniverseKey::Tuple, NativeDispatch::Instance) if key.arm.is_empty() => Some((TUPLEVALUEIMMEDIATEINT, Dom::Variable)),
        (Op::TupleAt, UniverseKey::Tuple, NativeDispatch::Instance) if str_eq(key.selector, "[_]") && str_eq(key.arm, "Int") => {
            Some((TUPLEVALUEIMMEDIATEINT, Dom::Variable))
        }
        (Op::BytesSize, UniverseKey::Bytes, NativeDispatch::Instance) if key.arm.is_empty() => Some((BYTESOBJECT, Dom::Variable)),
        (Op::BytesRawAt, UniverseKey::Bytes, NativeDispatch::Instance) if key.arm.is_empty() => Some((BYTESOBJECTIMMEDIATEINT, Dom::Variable)),
        (Op::ListRawAt, UniverseKey::List, NativeDispatch::Instance) if key.arm.is_empty() => Some((LISTOBJECTIMMEDIATEINT, Dom::Variable)),
        (Op::ArrayRawAt, UniverseKey::Array, NativeDispatch::Instance) if key.arm.is_empty() => Some((ARRAYOBJECTIMMEDIATEINT, Dom::Variable)),
        (Op::VectorRawAt, UniverseKey::Vector, NativeDispatch::Instance) if key.arm.is_empty() => Some((VECTOROBJECTIMMEDIATEINT, Dom::Variable)),
        (Op::SliceRawAt, UniverseKey::Slice, NativeDispatch::Instance) if key.arm.is_empty() => Some((SLICEOBJECTIMMEDIATEINT, Dom::Variable)),
        (Op::NumberFloorDiv | Op::NumberMod, UniverseKey::Number, NativeDispatch::Instance) if str_eq(key.arm, "Int") => Some((INT_INT, Dom::Variable)),
        (Op::BoolNot, UniverseKey::Bool, NativeDispatch::Instance) if key.arm.is_empty() => Some((BOOL, Dom::Canonical(Shape::Bool))),
        (
            Op::CharCodePoint
            | Op::CharUtf8Length
            | Op::CharIsAscii
            | Op::CharIsAsciiDigit
            | Op::CharIsAsciiAlphabetic
            | Op::CharIsAsciiLowercase
            | Op::CharIsAsciiUppercase
            | Op::CharIsAsciiAlphanumeric
            | Op::CharIsAsciiHexDigit
            | Op::CharIsWhitespace
            | Op::CharIsControl
            | Op::CharHash,
            UniverseKey::Char,
            NativeDispatch::Instance,
        ) if key.arm.is_empty() => Some((CHAR, Dom::Canonical(Shape::Char))),
        (Op::FloatIsFinite | Op::FloatIsNaN | Op::FloatIsInfinite | Op::FloatAbs, UniverseKey::Float, NativeDispatch::Instance) if key.arm.is_empty() => {
            Some((FLOAT, Dom::Canonical(Shape::Float)))
        }
        (Op::NumberAdd | Op::NumberSub | Op::NumberMul, UniverseKey::Number, NativeDispatch::Instance) => {
            if str_eq(key.arm, "Int") {
                Some((INT_INT, Dom::Variable))
            } else if str_eq(key.arm, "Float") {
                // `Number` receiver domain still admits Int/LargeInt/Float;
                // parameter arm `"Float"` alone does not prove `Canonical(FloatFloat)`.
                Some((FLOAT_FLOAT, Dom::Variable))
            } else {
                None
            }
        }
        (
            Op::NumberLess | Op::NumberLessEqual | Op::NumberGreater | Op::NumberGreaterEqual | Op::NumberCompare,
            UniverseKey::Number,
            NativeDispatch::Instance,
        ) => {
            if key.arm.is_empty() {
                // Number-wide signatures may select either representation lane.
                Some((NUMERIC_BOTH, Dom::Variable))
            } else if str_eq(key.arm, "Int") {
                Some((INT_INT, Dom::Variable))
            } else if str_eq(key.arm, "Float") {
                Some((FLOAT_FLOAT, Dom::Variable))
            } else {
                None
            }
        }
        _ => None,
    }
}

const fn str_eq(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0;
    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }
        index += 1;
    }
    true
}

/// Validates `runtime_intrinsic` declarations independently of
/// [`validate_intrinsic_expectations`].
pub fn validate_runtime_intrinsic_expectations(records: &[NativeSurfaceRecord]) -> Result<(), Vec<String>> {
    use RuntimeIntrinsicDomainRepresentation as Dom;
    use RuntimeIntrinsicOperation as Op;

    let mut failures = Vec::new();
    let mut seen_keys: BTreeMap<PrimitiveKey, RuntimeIntrinsicOperation> = BTreeMap::new();

    for record in records {
        let Some(operation) = record.runtime_intrinsic() else { continue };
        let key = record.surface.key;

        if let Some(previous) = seen_keys.insert(key, operation) {
            failures.push(format!(
                "duplicate runtime_intrinsic mapping on key {:?}: {:?} vs {:?}",
                key, previous, operation
            ));
            continue;
        }

        if operation.metadata_ident().is_none() {
            failures.push(format!("unsupported or transitional runtime_intrinsic {:?} on {:?}", operation, key));
            continue;
        }

        let descriptor = operation.descriptor();
        if record.kind != NativeMemberKind::Method && !(descriptor.operands == 1 && record.kind == NativeMemberKind::Getter) {
            failures.push(format!(
                "runtime_intrinsic {:?} on {:?} requires method or unary getter kind, found {:?}",
                operation, key, record.kind
            ));
        }

        if record.params().rest.is_some() {
            failures.push(format!("runtime_intrinsic {:?} on {:?} cannot accept rest parameters", operation, key));
        }

        let param_count = record.params().positional.len() + record.params().labeled.len();
        let total_operands = param_count + 1; // receiver + explicit parameters
        if total_operands != descriptor.operands as usize {
            failures.push(format!(
                "runtime_intrinsic {:?} on {:?} has {} total operands, expected {}",
                operation, key, total_operands, descriptor.operands
            ));
        }

        let Some((supported_shapes, domain_representation)) = runtime_intrinsic_shape_spec(operation, key) else {
            failures.push(format!("runtime_intrinsic {:?} has illegal owner/side/arm key {:?}", operation, key));
            continue;
        };

        if supported_shapes.is_empty() {
            failures.push(format!("runtime_intrinsic {:?} on {:?} has no supported fast shapes", operation, key));
        }

        if record.effects() != EffectSpec::Pure {
            failures.push(format!(
                "runtime_intrinsic {:?} on {:?} requires pure effect contract, found {:?}",
                operation,
                key,
                record.effects()
            ));
        }

        match operation {
            Op::OptionIsSome
            | Op::OptionIsNone
            | Op::StringIsCharBoundary
            | Op::StringRawEquals
            | Op::BoolNot
            | Op::CharIsAscii
            | Op::CharIsAsciiDigit
            | Op::CharIsAsciiAlphabetic
            | Op::CharIsAsciiLowercase
            | Op::CharIsAsciiUppercase
            | Op::CharIsAsciiAlphanumeric
            | Op::CharIsAsciiHexDigit
            | Op::CharIsWhitespace
            | Op::CharIsControl
            | Op::FloatIsFinite
            | Op::FloatIsNaN
            | Op::FloatIsInfinite
            | Op::NumberLess
            | Op::NumberLessEqual
            | Op::NumberGreater
            | Op::NumberGreaterEqual => {
                if !matches!(record.returns(), TypeExprSpec::Universe(UniverseKey::Bool)) {
                    failures.push(format!(
                        "runtime_intrinsic {:?} on {:?} requires Bool return type, found {:?}",
                        operation,
                        key,
                        record.returns()
                    ));
                }
            }
            Op::StringByteCount
            | Op::StringHash
            | Op::ListLength
            | Op::ArrayLength
            | Op::VectorLength
            | Op::SliceLength
            | Op::TupleSize
            | Op::TuplePositionalSize
            | Op::TupleLabeledSize
            | Op::BytesSize
            | Op::CharCodePoint
            | Op::CharUtf8Length
            | Op::CharHash => {
                if !matches!(record.returns(), TypeExprSpec::Universe(UniverseKey::Int)) {
                    failures.push(format!("runtime_intrinsic {:?} requires Int return type", operation));
                }
            }
            Op::StringByteAt => {
                // The rich callable contract is validated against Universe.
                if !matches!(record.returns(), TypeExprSpec::Applied { origin, arguments } if **origin == TypeExprSpec::Universe(UniverseKey::Option) && *arguments == [TypeExprSpec::Universe(UniverseKey::Int)])
                {
                    failures.push(format!("StringByteAt requires Option<Int> return type: {:?}", key));
                }
            }
            Op::FloatAbs => {
                if !matches!(record.returns(), TypeExprSpec::Universe(UniverseKey::Float)) {
                    failures.push(format!("FloatAbs requires Float return type, found {:?}", record.returns()));
                }
            }
            Op::NumberCompare => {
                if !matches!(record.returns(), TypeExprSpec::Universe(UniverseKey::Ordering)) {
                    failures.push(format!(
                        "runtime_intrinsic {:?} on {:?} requires Ordering return type, found {:?}",
                        operation,
                        key,
                        record.returns()
                    ));
                }
            }
            Op::NumberAdd | Op::NumberSub | Op::NumberMul | Op::NumberFloorDiv | Op::NumberMod => {
                if key.arm == "Int"
                    && !matches!(
                        record.returns(),
                        TypeExprSpec::SelfType | TypeExprSpec::Universe(UniverseKey::Int | UniverseKey::Number)
                    )
                {
                    failures.push(format!(
                        "runtime_intrinsic {:?} Int arm on {:?} has incompatible return type {:?}",
                        operation,
                        key,
                        record.returns()
                    ));
                }
                if key.arm == "Float" && !matches!(record.returns(), TypeExprSpec::Universe(UniverseKey::Float)) {
                    failures.push(format!(
                        "runtime_intrinsic {:?} Float arm on {:?} has incompatible return type {:?}",
                        operation,
                        key,
                        record.returns()
                    ));
                }
            }
            Op::BytesRawAt | Op::ListRawAt | Op::ArrayRawAt | Op::VectorRawAt | Op::SliceRawAt => {
                if !matches!(record.returns(), TypeExprSpec::Unknown | TypeExprSpec::Universe(UniverseKey::Int)) {
                    failures.push(format!("runtime_intrinsic {:?} has unexpected return type {:?}", operation, record.returns()));
                }
            }
            Op::TupleAt => {}
            Op::TupleLabelAt => {
                if !matches!(record.returns(), TypeExprSpec::Universe(UniverseKey::Symbol)) {
                    failures.push(format!("runtime_intrinsic {:?} requires Symbol return type", operation));
                }
            }
        }

        for &shape in supported_shapes {
            if shape.operand_count() != descriptor.operands {
                failures.push(format!(
                    "runtime_intrinsic {:?} on {:?} shape {:?} expects {} operands, descriptor expects {}",
                    operation,
                    key,
                    shape,
                    shape.operand_count(),
                    descriptor.operands
                ));
            }
            if operation.lane_contract(shape, RuntimeIntrinsicCoverage::FastShapeOnly).is_none() {
                failures.push(format!(
                    "runtime_intrinsic {:?} on {:?} shape {:?} has no trusted execution-lane contract",
                    operation, key, shape
                ));
            }
        }

        if let Dom::Canonical(shape) = domain_representation {
            if !supported_shapes.contains(&shape) || matches!(key.owner, UniverseKey::Number | UniverseKey::Int) {
                failures.push(format!(
                    "runtime_intrinsic {:?} on {:?} claims invalid Canonical({:?}) domain representation",
                    operation, key, shape
                ));
            }
        }
    }

    if failures.is_empty() { Ok(()) } else { Err(failures) }
}

/// Validates duplicate keys and metadata invariants for a catalog.
pub fn validate_native_surface_catalog(records: &[NativeSurfaceRecord]) -> Result<(), Vec<String>> {
    let mut failures = Vec::new();
    let mut keys = std::collections::BTreeSet::new();
    for record in records {
        if !keys.insert(record.surface.key) {
            failures.push(format!("duplicate native surface key {:?}", record.surface.key));
        }
        if record.surface.key.is_typed_arm() {
            let entry = |other: &NativeSurfaceRecord| other.owner() == record.owner() && other.side() == record.side() && other.selector() == record.selector();
            if record.surface.signature_mode != NativeSignatureMode::Exact {
                failures.push(format!("typed arm {:?} requires an exact native signature", record.surface.key));
            }
            if records.iter().any(|other| entry(other) && !other.surface.key.is_typed_arm()) {
                failures.push(format!("entry of typed arm {:?} also has a sole native binding", record.surface.key));
            }
            if records
                .iter()
                .any(|other| entry(other) && other.surface.key != record.surface.key && other.params() == record.params())
            {
                failures.push(format!("typed arm {:?} repeats another arm's parameter domain", record.surface.key));
            }
            if records
                .iter()
                .any(|other| entry(other) && (other.kind != record.kind || other.visibility() != record.visibility()))
            {
                failures.push(format!("typed arms of {:?} disagree on member kind or visibility", record.surface.key));
            }
        }
        if !record.lifecycle().is_consistent() {
            failures.push(format!("inconsistent lifecycle metadata for {:?}", record.surface.key));
        }
        if record.surface.signature_mode == NativeSignatureMode::AbiErased {
            let callable = record.callable();
            let object_type = |ty: &TypeExprSpec| matches!(ty, TypeExprSpec::Universe(UniverseKey::Object));
            let object_slots = callable.params.rest.is_none()
                && callable.params.positional.iter().all(object_type)
                && callable.params.labeled.iter().all(|parameter| object_type(parameter.ty));
            if record.abi != PrimitiveAbi::Shape
                || record.anchor() != NativeAnchorPolicy::Required
                || !callable.type_params.is_empty()
                || !callable.constraints.is_empty()
                || callable.params != record.params()
                || callable.return_type != record.returns()
                || !object_slots
                || !object_type(callable.return_type)
            {
                failures.push(format!(
                    "invalid ABI-erased native signature metadata for {:?}: requires a required Shape anchor with fixed Object slots/result and no native generics",
                    record.surface.key
                ));
            }
        }
    }
    if let Err(intrinsic_failures) = validate_intrinsic_expectations(records) {
        failures.extend(intrinsic_failures);
    }
    if let Err(runtime_intrinsic_failures) = validate_runtime_intrinsic_expectations(records) {
        failures.extend(runtime_intrinsic_failures);
    }
    if failures.is_empty() { Ok(()) } else { Err(failures) }
}

/// VM-free semantic return contract for a native member.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum NativeReturnShape {
    /// No stable source-level contract; semantic consumers remain conservative.
    Unknown,
    /// An instance of a canonical core class.
    Instance(&'static str),
    /// The receiver's runtime shape, preserving instance/class side.
    Receiver,
    /// A canonical core class object.
    ClassObject(&'static str),
    /// One argument, when a native primitive returns it unchanged.
    Argument(usize),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rich_catalog_is_unique_and_intrinsic_safe() {
        validate_native_surface_catalog(NATIVE_SURFACES).unwrap();
        assert_eq!(catalog_fingerprint_for(NATIVE_SURFACES), catalog_fingerprint());
        let mut reordered = NATIVE_SURFACES.to_vec();
        reordered.reverse();
        assert_eq!(catalog_fingerprint_for(&reordered), catalog_fingerprint());
    }

    #[test]
    fn generic_callable_contract_changes_catalog_fingerprint() {
        static LOWER: TypeExprSpec = TypeExprSpec::Parameter("T");
        static UPPER: TypeExprSpec = TypeExprSpec::Universe(UniverseKey::Object);
        static CONSTRAINTS: [GenericConstraintSpec; 1] = [GenericConstraintSpec::Subtype { lower: &LOWER, upper: &UPPER }];
        static BASE_PARAMS: ParameterTupleSpec = ParameterTupleSpec {
            positional: &[TypeExprSpec::Universe(UniverseKey::Object)],
            labeled: &[],
            rest: None,
        };
        static BASE_RETURN: TypeExprSpec = TypeExprSpec::Universe(UniverseKey::Bool);
        static CONSTRAINED_CALLABLE: CallableTypeSpec = CallableTypeSpec {
            type_params: &[],
            params: &BASE_PARAMS,
            return_type: &BASE_RETURN,
            constraints: &CONSTRAINTS,
        };

        let baseline = NATIVE_SURFACES[0];
        let mut changed_surface = baseline.surface;
        changed_surface.callable = &CONSTRAINED_CALLABLE;
        let changed = NativeSurfaceRecord {
            surface: changed_surface,
            ..baseline
        };

        assert_ne!(catalog_fingerprint_for(&[baseline]), catalog_fingerprint_for(&[changed]));
    }

    #[test]
    fn runtime_intrinsic_mapping_changes_catalog_fingerprint() {
        let baseline = NATIVE_SURFACES[0];
        let mut changed_surface = baseline.surface;
        changed_surface.runtime_intrinsic = Some(RuntimeIntrinsicOperation::NumberMul);
        let changed = NativeSurfaceRecord {
            surface: changed_surface,
            ..baseline
        };

        assert_ne!(
            catalog_fingerprint_for(&[baseline]),
            catalog_fingerprint_for(&[changed]),
            "changing PrimitiveSurfaceSpec.runtime_intrinsic must change catalog fingerprint"
        );
    }

    #[test]
    fn canonical_number_mul_typed_arms_publish_runtime_intrinsic_not_native_intrinsic() {
        let int_arm = NATIVE_SURFACE_CATALOG
            .find(PrimitiveKey {
                owner: UniverseKey::Number,
                side: NativeDispatch::Instance,
                selector: "*(_)",
                arm: "Int",
            })
            .expect("Number::*(_) Int arm must exist");
        assert_eq!(int_arm.runtime_intrinsic(), Some(RuntimeIntrinsicOperation::NumberMul));
        assert_eq!(int_arm.intrinsic(), None);

        let float_arm = NATIVE_SURFACE_CATALOG
            .find(PrimitiveKey {
                owner: UniverseKey::Number,
                side: NativeDispatch::Instance,
                selector: "*(_)",
                arm: "Float",
            })
            .expect("Number::*(_) Float arm must exist");
        assert_eq!(float_arm.runtime_intrinsic(), Some(RuntimeIntrinsicOperation::NumberMul));
        assert_eq!(float_arm.intrinsic(), None);
    }

    #[test]
    fn runtime_intrinsic_validation_rejects_duplicates_bad_arms_and_bad_sides() {
        let int_arm = *NATIVE_SURFACE_CATALOG
            .find(PrimitiveKey {
                owner: UniverseKey::Number,
                side: NativeDispatch::Instance,
                selector: "*(_)",
                arm: "Int",
            })
            .expect("Number::*(_) Int arm must exist");

        // Duplicate exact PrimitiveKey with conflicting runtime_intrinsic fails.
        let mut conflicting = int_arm;
        conflicting.surface.runtime_intrinsic = Some(RuntimeIntrinsicOperation::NumberAdd);
        let err = validate_runtime_intrinsic_expectations(&[int_arm, conflicting]).expect_err("duplicate key must fail");
        assert!(err.iter().any(|msg| msg.contains("duplicate runtime_intrinsic")));

        // Wrong arm label fails.
        let mut bad_arm = int_arm;
        bad_arm.surface.key.arm = "String";
        let err = validate_runtime_intrinsic_expectations(&[bad_arm]).expect_err("unknown arm must fail");
        assert!(err.iter().any(|msg| msg.contains("illegal owner/side/arm")));

        // Wrong dispatch side fails.
        let mut bad_side = int_arm;
        bad_side.surface.key.side = NativeDispatch::Class;
        let err = validate_runtime_intrinsic_expectations(&[bad_side]).expect_err("class side must fail");
        assert!(err.iter().any(|msg| msg.contains("illegal owner/side/arm")));

        // Existing NativeIntrinsicId validation remains unaffected.
        assert!(validate_intrinsic_expectations(&[int_arm]).is_ok());
    }
}
