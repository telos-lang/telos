//! Registered static implementations of Universe `const native` callables.
//!
//! The registry is keyed by exact canonical [`CallableId`]. Operator syntax,
//! selector spelling, and receiver types never select a row: a static call
//! reaches a native implementation only when ordinary checking selected the
//! exact callable and the callable's declaration carries the `const native`
//! contract (§15.4, §16). Integer kernels are shared with the runtime
//! primitives through [`telos_type_meta::int_kernel`].

use crate::core_surface::{CoreDeclarationIds, universe_declaration};
use crate::identity::{CallableId, DispatchSide, VariantFieldId, VariantId};
use crate::static_value::{StaticValueData, StaticValueRef, StaticValueStore};
use crate::types::id::TypeId;
use num_bigint::BigInt;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use telos_common::selector::Selector;
use telos_native_meta::{NativeDispatch, UniverseKey};
use telos_type_meta::int_kernel::{self, DEFAULT_MAX_INTEGER_BITS, IntKernelError};

/// A static implementation registered for one exact `const native` callable.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ConstNativeOperation {
    /// `Number.+(_)`.
    NumberAdd,
    /// `Number.-(_)`.
    NumberSubtract,
    /// `Number.*(_)`.
    NumberMultiply,
    /// `Number.%(_)`, floor remainder.
    NumberRemainder,
    /// `Number.~/(_)`, floor quotient.
    NumberFloorDivide,
    /// `Number.<(_)`.
    NumberLess,
    /// `Number.<=(_)`.
    NumberLessEqual,
    /// `Number.>(_)`.
    NumberGreater,
    /// `Number.>=(_)`.
    NumberGreaterEqual,
    /// `Number.<=>(_)`, producing an `Ordering` variant.
    NumberCompare,
    /// Prefix `Number.-`.
    NumberNegate,
    /// `Number.toString`.
    NumberToString,
    /// `Object.==(_)` over value-identified operands.
    ObjectEqual,
    /// `Object.!=(_)` over value-identified operands.
    ObjectNotEqual,
    /// `Object.===(_)` over operands whose runtime identity is their value.
    ObjectSame,
    /// `String.+(_)`.
    StringConcat,
    /// `String.==(_)` against a `String` operand.
    StringEqual,
    /// `String.rawByteCount` and `String.size`: the UTF-8 byte length.
    StringByteCount,
    /// `String.rawByteAt(_)`: optional encoded UTF-8 byte.
    StringByteAt,
    /// `String.rawSlice(_,_)`: checked scalar-aligned byte slice.
    StringByteSlice,
    /// `String.toString`: the receiver itself.
    StringIdentity,
    /// `Bool.not`.
    BoolNot,
    /// Canonical projection of the visible positional lane of a Tuple.
    TuplePositionals,
    /// Canonical projection of the visible labeled lane of a Tuple.
    TupleLabeled,
    /// Canonical normalized union of proper type values.
    TypeUnion,
    /// Canonical normalized intersection of proper type values.
    TypeIntersection,
    /// Canonical bounded subtype judgment over proper type values.
    TypeSubtype,
    /// Semantic equivalence of proper type values (mutual subtyping).
    TypeEquivalent,
    /// Kind-aware semantic equality of first-class `TypeForm<K>` values.
    TypeFormEqual,
    /// Stable semantic hash of a first-class `TypeForm<K>` value.
    TypeFormHash,
    /// `SubtypeOf<B>.asTest -> Option<TestOf<B>>`.
    SubtypeOfAsTest,
    /// `TestOf<B>.admits(_ value: Any) -> Bool`.
    TestOfAdmits,
    /// `TestOf<B>.narrow(_ value: Any) -> Option<B>`.
    TestOfNarrow,
}

/// Fail-closed reasons a registered static implementation did not produce a value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConstNativeFailure {
    /// The runtime implementation raises for these operands.
    Raise(&'static str),
    /// The operands lie outside the domain this static implementation covers.
    /// The runtime result is not reproduced, so the call is not static.
    UnsupportedOperands,
}

/// Compiler-owned table of `const native` static implementations.
#[derive(Clone, Debug, Default)]
pub struct ConstNativeRegistry {
    operations: BTreeMap<CallableId, ConstNativeOperation>,
    /// Entries whose native binding is a set of exact typed arms.
    ///
    /// The operation covers the whole entry. Exact static dispatch reaches a
    /// non-native arm of such an entry only with operands outside every
    /// native arm's domain, and each static implementation fails closed on
    /// those operands, so the entry key cannot evaluate a callable the
    /// runtime would not have run natively.
    typed_entries: BTreeMap<crate::identity::DispatchEntryId, ConstNativeOperation>,
}

const ROWS: &[(UniverseKey, &str, ConstNativeOperation)] = &[
    (UniverseKey::Number, "+(_)", ConstNativeOperation::NumberAdd),
    (UniverseKey::Number, "-(_)", ConstNativeOperation::NumberSubtract),
    (UniverseKey::Number, "*(_)", ConstNativeOperation::NumberMultiply),
    (UniverseKey::Number, "%(_)", ConstNativeOperation::NumberRemainder),
    (UniverseKey::Number, "~/(_)", ConstNativeOperation::NumberFloorDivide),
    (UniverseKey::Number, "<(_)", ConstNativeOperation::NumberLess),
    (UniverseKey::Number, "<=(_)", ConstNativeOperation::NumberLessEqual),
    (UniverseKey::Number, ">(_)", ConstNativeOperation::NumberGreater),
    (UniverseKey::Number, ">=(_)", ConstNativeOperation::NumberGreaterEqual),
    (UniverseKey::Number, "<=>(_)", ConstNativeOperation::NumberCompare),
    (UniverseKey::Number, "-", ConstNativeOperation::NumberNegate),
    (UniverseKey::Number, "toString", ConstNativeOperation::NumberToString),
    (UniverseKey::Any, "==(_)", ConstNativeOperation::ObjectEqual),
    (UniverseKey::Any, "!=(_)", ConstNativeOperation::ObjectNotEqual),
    (UniverseKey::String, "+(_)", ConstNativeOperation::StringConcat),
    (UniverseKey::String, "==(_)", ConstNativeOperation::StringEqual),
    (UniverseKey::String, "rawByteCount", ConstNativeOperation::StringByteCount),
    (UniverseKey::String, "size", ConstNativeOperation::StringByteCount),
    (UniverseKey::String, "byteCount", ConstNativeOperation::StringByteCount),
    (UniverseKey::String, "rawByteAt(_)", ConstNativeOperation::StringByteAt),
    (UniverseKey::String, "byte(at)", ConstNativeOperation::StringByteAt),
    (UniverseKey::String, "rawSlice(_,_)", ConstNativeOperation::StringByteSlice),
    (UniverseKey::String, "byteSlice(_,_)", ConstNativeOperation::StringByteSlice),
    (UniverseKey::String, "toString", ConstNativeOperation::StringIdentity),
    (UniverseKey::Bool, "not", ConstNativeOperation::BoolNot),
    (UniverseKey::Tuple, "positionals", ConstNativeOperation::TuplePositionals),
    (UniverseKey::Tuple, "labeled", ConstNativeOperation::TupleLabeled),
];

impl ConstNativeRegistry {
    /// The canonical registry built from the trusted native surface.
    ///
    /// A row whose canonical native surface record is missing is omitted, so
    /// the corresponding callable is simply not static; no row is ever keyed
    /// by spelling alone.
    pub fn canonical() -> &'static Self {
        static REGISTRY: OnceLock<ConstNativeRegistry> = OnceLock::new();
        REGISTRY.get_or_init(|| {
            let mut operations = BTreeMap::new();
            let mut typed_entries = BTreeMap::new();
            for (owner, selector, operation) in ROWS {
                if telos_native_surface::native_typed_arms(*owner, NativeDispatch::Instance, selector)
                    .next()
                    .is_some()
                {
                    if let Ok(selector) = Selector::try_decode_exact(selector) {
                        typed_entries.insert(
                            crate::identity::DispatchEntryId::new(universe_declaration(*owner), selector, DispatchSide::Instance),
                            *operation,
                        );
                    }
                    continue;
                }
                let Some(row) = telos_native_surface::find_native_surface(*owner, NativeDispatch::Instance, selector) else {
                    continue;
                };
                let Ok(selector) = Selector::try_decode_exact(row.selector()) else {
                    continue;
                };
                operations.insert(CallableId::method(universe_declaration(*owner), selector, DispatchSide::Instance), *operation);
            }
            if let Some(builtins) = crate::typing_builtins::TypingBuiltins::shared() {
                for (owner, selector, operation) in [
                    (&builtins.type_form, "|(_)", ConstNativeOperation::TypeUnion),
                    (&builtins.type_form, "&(_)", ConstNativeOperation::TypeIntersection),
                    (&builtins.type_form, "isSubtype(of)", ConstNativeOperation::TypeSubtype),
                    (&builtins.type_form, "isEquivalent(to)", ConstNativeOperation::TypeEquivalent),
                    (&builtins.type_form, "==(_)", ConstNativeOperation::TypeFormEqual),
                    (&builtins.type_form, "hash", ConstNativeOperation::TypeFormHash),
                    (&builtins.subtype_of, "asTest", ConstNativeOperation::SubtypeOfAsTest),
                    (&builtins.test_of, "admits(_)", ConstNativeOperation::TestOfAdmits),
                    (&builtins.test_of, "narrow(_)", ConstNativeOperation::TestOfNarrow),
                ] {
                    if let Ok(selector) = Selector::try_decode_exact(selector) {
                        operations.insert(CallableId::method(owner.clone(), selector, DispatchSide::Instance), operation);
                    }
                }
            }
            Self { operations, typed_entries }
        })
    }

    /// The static implementation registered for this exact callable.
    pub fn operation(&self, callable: &CallableId) -> Option<ConstNativeOperation> {
        self.operations.get(callable).or_else(|| self.typed_entries.get(&callable.entry())).copied()
    }
}

fn int(values: &StaticValueStore, value: StaticValueRef) -> Option<BigInt> {
    match values.get(value).ok()? {
        StaticValueData::Int(value) => Some(value.to_bigint()),
        _ => None,
    }
}

fn string(values: &StaticValueStore, value: StaticValueRef) -> Option<&str> {
    match values.get(value).ok()? {
        StaticValueData::String(id) => values.get_string(*id),
        _ => None,
    }
}

fn kernel_failure(error: IntKernelError) -> ConstNativeFailure {
    match error {
        IntKernelError::DivideByZero => ConstNativeFailure::Raise("division by zero"),
        IntKernelError::BitLimit => ConstNativeFailure::Raise("integer bit length exceeds the configured limit"),
    }
}

/// Value equality restricted to operands whose runtime equality is decided by
/// their value alone. Other operands (data products, records, floats) may run
/// user equality or host-specific comparison at runtime and stay non-static.
fn value_identified_equal(values: &StaticValueStore, left: StaticValueRef, right: StaticValueRef) -> Option<bool> {
    let left_data = values.get(left).ok()?;
    let right_data = values.get(right).ok()?;
    let value_identified = |data: &StaticValueData| match data {
        StaticValueData::Unit
        | StaticValueData::Bool(_)
        | StaticValueData::Char(_)
        | StaticValueData::Int(_)
        | StaticValueData::String(_)
        | StaticValueData::Symbol(_)
        | StaticValueData::SelectorPattern(_) => true,
        StaticValueData::Variant(id) => values.get_variant(*id).is_ok_and(|variant| variant.fields.is_empty()),
        _ => false,
    };
    if !value_identified(left_data) || !value_identified(right_data) {
        return None;
    }
    Some(match (left_data, right_data) {
        (StaticValueData::String(_), StaticValueData::String(_)) => string(values, left)? == string(values, right)?,
        (StaticValueData::Int(left), StaticValueData::Int(right)) => left.to_bigint() == right.to_bigint(),
        (StaticValueData::Variant(left), StaticValueData::Variant(right)) => {
            values.get_variant(*left).ok()?.variant == values.get_variant(*right).ok()?.variant
        }
        _ => left_data == right_data,
    })
}

/// Identity sameness for immediates, payload-free variants, and static
/// capabilities with an explicit generative allocation identity.
pub(crate) fn value_identified_same(
    values: &StaticValueStore,
    types: Option<&crate::types::store::TypeStore>,
    left: StaticValueRef,
    right: StaticValueRef,
) -> Option<bool> {
    if let (StaticValueData::BoundFamily(left), StaticValueData::BoundFamily(right)) = (values.get(left).ok()?, values.get(right).ok()?) {
        return Some(left.allocation == right.allocation);
    }
    let immediate = |value: StaticValueRef| match values.get(value).ok() {
        Some(
            StaticValueData::Unit
            | StaticValueData::Bool(_)
            | StaticValueData::Char(_)
            | StaticValueData::Int(_)
            | StaticValueData::Symbol(_)
            | StaticValueData::SelectorPattern(_),
        ) => true,
        Some(StaticValueData::Variant(id)) => values.get_variant(*id).is_ok_and(|variant| variant.fields.is_empty()),
        _ => false,
    };
    if !immediate(left) || !immediate(right) {
        return None;
    }
    if let (StaticValueData::Variant(left), StaticValueData::Variant(right)) = (values.get(left).ok()?, values.get(right).ok()?) {
        let left = values.get_variant(*left).ok()?;
        let right = values.get_variant(*right).ok()?;
        let enum_type = |ty| match types.map(|store| store.get(ty)) {
            Some(crate::types::store::TypeData::ExactCase { enum_type, .. }) => *enum_type,
            _ => ty,
        };
        return Some(left.variant == right.variant && enum_type(left.result_type) == enum_type(right.result_type));
    }
    value_identified_equal(values, left, right)
}

fn ordering_variant(ordering: Option<std::cmp::Ordering>) -> VariantId {
    let name = match ordering {
        Some(std::cmp::Ordering::Less) => "Less",
        Some(std::cmp::Ordering::Equal) => "Equal",
        Some(std::cmp::Ordering::Greater) => "Greater",
        None => "Unordered",
    };
    VariantId::new(
        CoreDeclarationIds::default().ordering,
        Selector::getter(name).expect("valid Ordering variant selector"),
    )
}

/// Applies a registered static implementation to static operands.
///
/// `result_type` is the checked result type of the call site; it supplies the
/// nominal type for results such as `Ordering` variants. The caller admits
/// variant results using the checked enum and variant contracts.
pub(crate) fn apply_with_variant_admission(
    operation: ConstNativeOperation,
    receiver: StaticValueRef,
    arguments: &[StaticValueRef],
    result_type: Option<TypeId>,
    values: &mut StaticValueStore,
    admit_variant: impl FnOnce(&mut StaticValueStore, VariantId, TypeId, Vec<(VariantFieldId, StaticValueRef)>) -> Result<StaticValueRef, ConstNativeFailure>,
) -> Result<StaticValueRef, ConstNativeFailure> {
    use ConstNativeOperation as Op;
    let unsupported = || ConstNativeFailure::UnsupportedOperands;
    let argument = |index: usize| arguments.get(index).copied().ok_or(ConstNativeFailure::UnsupportedOperands);
    let limit = DEFAULT_MAX_INTEGER_BITS;
    match operation {
        Op::NumberAdd | Op::NumberSubtract | Op::NumberMultiply => {
            let right = argument(0)?;
            let (Some(left), Some(right)) = (int(values, receiver), int(values, right)) else {
                return Err(unsupported());
            };
            let result = match operation {
                Op::NumberAdd => int_kernel::add(&left, &right, limit),
                Op::NumberSubtract => int_kernel::subtract(&left, &right, limit),
                _ => int_kernel::multiply(&left, &right, limit),
            }
            .map_err(kernel_failure)?;
            Ok(values.intern_int(result))
        }
        Op::NumberRemainder | Op::NumberFloorDivide => {
            let right = argument(0)?;
            let (Some(left), Some(right)) = (int(values, receiver), int(values, right)) else {
                return Err(unsupported());
            };
            let (quotient, remainder) = int_kernel::floor_divide_remainder(&left, &right, limit).map_err(kernel_failure)?;
            Ok(values.intern_int(if operation == Op::NumberFloorDivide { quotient } else { remainder }))
        }
        Op::NumberCompare => {
            let right = argument(0)?;
            let ordering = match (values.get(receiver), values.get(right)) {
                (Ok(StaticValueData::Float(left)), Ok(StaticValueData::Float(right))) => left.to_f64().partial_cmp(&right.to_f64()),
                _ => {
                    let left = int(values, receiver).ok_or_else(unsupported)?;
                    let right = int(values, right).ok_or_else(unsupported)?;
                    Some(int_kernel::compare(&left, &right))
                }
            };
            admit_variant(values, ordering_variant(ordering), result_type.ok_or_else(unsupported)?, Vec::new())
        }
        Op::NumberLess | Op::NumberLessEqual | Op::NumberGreater | Op::NumberGreaterEqual => {
            let right = argument(0)?;
            let (Some(left), Some(right)) = (int(values, receiver), int(values, right)) else {
                return Err(unsupported());
            };
            let ordering = int_kernel::compare(&left, &right);
            match operation {
                Op::NumberLess => Ok(values.intern_bool(ordering.is_lt())),
                Op::NumberLessEqual => Ok(values.intern_bool(ordering.is_le())),
                Op::NumberGreater => Ok(values.intern_bool(ordering.is_gt())),
                Op::NumberGreaterEqual => Ok(values.intern_bool(ordering.is_ge())),
                _ => unreachable!("integer relation selected above"),
            }
        }
        Op::NumberNegate => {
            let value = int(values, receiver).ok_or_else(unsupported)?;
            Ok(values.intern_int(int_kernel::negate(&value, limit).map_err(kernel_failure)?))
        }
        Op::NumberToString => {
            let value = int(values, receiver).ok_or_else(unsupported)?;
            Ok(values.intern_string(value.to_string()))
        }
        Op::ObjectEqual | Op::ObjectNotEqual => {
            let equal = value_identified_equal(values, receiver, argument(0)?).ok_or_else(unsupported)?;
            Ok(values.intern_bool(if operation == Op::ObjectEqual { equal } else { !equal }))
        }
        Op::ObjectSame => {
            let same = value_identified_same(values, None, receiver, argument(0)?).ok_or_else(unsupported)?;
            Ok(values.intern_bool(same))
        }
        Op::StringConcat => {
            let (Some(left), Some(right)) = (string(values, receiver), string(values, argument(0)?)) else {
                return Err(unsupported());
            };
            let result = left.to_owned() + right;
            Ok(values.intern_string(result))
        }
        Op::StringEqual => {
            let (Some(left), Some(right)) = (string(values, receiver), string(values, argument(0)?)) else {
                return Err(unsupported());
            };
            Ok(values.intern_bool(left == right))
        }
        Op::StringByteCount => {
            let value = string(values, receiver).ok_or_else(unsupported)?;
            Ok(values.intern_int(BigInt::from(value.len())))
        }
        Op::StringByteAt => {
            let value = string(values, receiver).ok_or_else(unsupported)?;
            let index = int(values, argument(0)?).ok_or_else(unsupported)?;
            let byte = usize::try_from(&index).ok().and_then(|index| value.as_bytes().get(index)).copied();
            let selector = if byte.is_some() { "Some(_)" } else { "None" };
            let variant = VariantId::new(
                CoreDeclarationIds::default().option,
                Selector::try_decode_exact(selector).map_err(|_| unsupported())?,
            );
            let fields = match byte {
                Some(byte) => vec![(VariantFieldId::new(variant.clone(), 0), values.intern_int(BigInt::from(byte)))],
                None => Vec::new(),
            };
            admit_variant(values, variant, result_type.ok_or_else(unsupported)?, fields)
        }
        Op::StringByteSlice => {
            let value = string(values, receiver).ok_or_else(unsupported)?;
            let start = int(values, argument(0)?).ok_or_else(unsupported)?;
            let end = int(values, argument(1)?).ok_or_else(unsupported)?;
            let invalid_range = || ConstNativeFailure::Raise("expected valid slice range, found out of bounds");
            let (Ok(start), Ok(end)) = (usize::try_from(&start), usize::try_from(&end)) else {
                return Err(invalid_range());
            };
            if start > end || end > value.len() {
                return Err(invalid_range());
            }
            if !value.is_char_boundary(start) || !value.is_char_boundary(end) {
                return Err(ConstNativeFailure::Raise("expected char boundary, found mid-sequence offset"));
            }
            let result = value[start..end].to_owned();
            Ok(values.intern_string(result))
        }
        Op::StringIdentity => {
            string(values, receiver).ok_or_else(unsupported)?;
            Ok(receiver)
        }
        Op::TuplePositionals | Op::TupleLabeled => {
            if !arguments.is_empty() {
                return Err(unsupported());
            }
            let tuple = match *values.get(receiver).map_err(|_| unsupported())? {
                StaticValueData::Unit => return Ok(receiver),
                StaticValueData::Tuple(id) => values.get_tuple_data(id).map_err(|_| unsupported())?,
                _ => return Err(unsupported()),
            };
            // Slice the visible lanes. The store handles Unit, whole-view
            // identity, canonical interning, and composition onto the root.
            let (pos_len, lab_len) = match operation {
                Op::TuplePositionals => (tuple.positional_len, 0),
                Op::TupleLabeled => (0, tuple.labeled_len),
                _ => unreachable!(),
            };
            values.intern_tuple_slice(receiver, 0, pos_len, 0, lab_len).map_err(|_| unsupported())
        }
        Op::BoolNot => match values.get(receiver).map_err(|_| unsupported())? {
            StaticValueData::Bool(value) => {
                let value = !*value;
                Ok(values.intern_bool(value))
            }
            _ => Err(unsupported()),
        },
        Op::TypeUnion
        | Op::TypeIntersection
        | Op::TypeSubtype
        | Op::TypeEquivalent
        | Op::TypeFormEqual
        | Op::TypeFormHash
        | Op::SubtypeOfAsTest
        | Op::TestOfAdmits
        | Op::TestOfNarrow => Err(unsupported()),
    }
}

/// Cost-model tests measure the value shape independently of semantic admission.
#[cfg(test)]
pub(crate) fn apply(
    operation: ConstNativeOperation,
    receiver: StaticValueRef,
    arguments: &[StaticValueRef],
    result_type: Option<TypeId>,
    values: &mut StaticValueStore,
) -> Result<StaticValueRef, ConstNativeFailure> {
    apply_with_variant_admission(operation, receiver, arguments, result_type, values, |values, variant, ty, fields| {
        values
            .intern_variant_reconstructed(variant, ty, fields)
            .map_err(|_| ConstNativeFailure::UnsupportedOperands)
    })
}

#[cfg(test)]
mod tuple_projection_tests {
    use super::*;

    #[test]
    fn tuple_const_native_projects_visible_lanes() {
        use ConstNativeOperation as Op;
        let mut values = StaticValueStore::new();
        let a = values.intern_int(1);
        let b = values.intern_int(2);
        let c = values.intern_bool(true);
        let d = values.intern_bool(false);
        let ready = values.intern_symbol_id("ready");
        let hidden = values.intern_symbol_id("hidden");
        let root = values.intern_tuple_lanes(vec![a, b], vec![(hidden, d), (ready, c)]).unwrap();
        let visible = values.intern_tuple_slice(root, 1, 1, 1, 1).unwrap();
        let pos = apply(Op::TuplePositionals, visible, &[], None, &mut values).unwrap();
        let lab = apply(Op::TupleLabeled, visible, &[], None, &mut values).unwrap();
        let pos_expected = values.intern_tuple(vec![b]).unwrap();
        let lab_expected = values.intern_tuple_lanes(vec![], vec![(ready, c)]).unwrap();
        assert_eq!(pos, pos_expected);
        assert_eq!(lab, lab_expected);
        assert_eq!(apply(Op::TuplePositionals, pos, &[], None, &mut values).unwrap(), pos);
        assert_eq!(apply(Op::TupleLabeled, lab, &[], None, &mut values).unwrap(), lab);
        let unit = values.intern_unit();
        assert_eq!(apply(Op::TupleLabeled, pos, &[], None, &mut values).unwrap(), unit);
        assert_eq!(apply(Op::TuplePositionals, unit, &[], None, &mut values).unwrap(), unit);
        assert!(apply(Op::TuplePositionals, a, &[], None, &mut values).is_err());
        assert!(apply(Op::TupleLabeled, root, &[a], None, &mut values).is_err());
        for (selector, operation) in [("positionals", Op::TuplePositionals), ("labeled", Op::TupleLabeled)] {
            let callable = CallableId::method(
                universe_declaration(UniverseKey::Tuple),
                Selector::getter(selector).unwrap(),
                DispatchSide::Instance,
            );
            assert_eq!(ConstNativeRegistry::canonical().operation(&callable), Some(operation));
        }
    }
}
