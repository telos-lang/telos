//! Deterministic resource costs for the registered static native operations.
//!
//! Costs are derived from semantic operand shapes before native execution. They
//! are logical units, not measurements of Rust allocations or elapsed time.

use crate::const_native::ConstNativeOperation;
use crate::static_value::{StaticInt, StaticValueData, StaticValueRef, StaticValueStore};
use num_bigint::Sign;

/// Semantic fuel and memory charged for one const-native operation.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct ConstNativeCost {
    /// Logical work units consumed by the operation.
    pub(crate) fuel: u64,
    /// Shape-based semantic bytes produced by the operation.
    pub(crate) semantic_bytes: u64,
}

/// A shape could not be inspected, or its cost did not fit the meter's width.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ConstNativeCostError {
    /// The operands do not have a shape supported by the native operation.
    UnsupportedOperands,
    /// A cost calculation overflowed `u64`; callers must treat this as
    /// exhaustion rather than wrapping the cost to a smaller value.
    Overflow,
}

/// Returns the deterministic pre-execution cost for a registered native.
///
/// The function deliberately avoids converting or cloning arbitrary-precision
/// integers and never copies string contents. It inspects only integer
/// representation metadata and string lengths, except for small signed slice
/// indices, whose numeric representation is already immediate.
pub(crate) fn cost(
    operation: ConstNativeOperation,
    receiver: StaticValueRef,
    arguments: &[StaticValueRef],
    values: &StaticValueStore,
) -> Result<ConstNativeCost, ConstNativeCostError> {
    use ConstNativeOperation as Op;

    match operation {
        Op::NumberAdd | Op::NumberSubtract => {
            let (left, right) = int_pair(values, receiver, argument(arguments, 0)?)?;
            let work = add(add(left.limbs, right.limbs)?, left.limbs.max(right.limbs))?;
            let result_bits = add(left.bits.max(right.bits), 1)?;
            Ok(make_cost(add(1, work)?, int_bytes(result_bits)?))
        }
        Op::NumberMultiply => {
            let (left, right) = int_pair(values, receiver, argument(arguments, 0)?)?;
            let copy_work = add(left.limbs, right.limbs)?;
            let operation_work = multiply(left.limbs, right.limbs)?;
            let result_bits = add(left.bits, right.bits)?;
            Ok(make_cost(add(1, add(copy_work, operation_work)?)?, int_bytes(result_bits)?))
        }
        Op::NumberRemainder | Op::NumberFloorDivide => {
            let (left, right) = int_pair(values, receiver, argument(arguments, 0)?)?;
            let copy_work = add(left.limbs, right.limbs)?;
            let operation_work = multiply(left.limbs, right.limbs)?;
            // Floor remainder can approach the divisor's magnitude when the
            // operands have opposite signs, so bound it by both operands.
            let result_bits = if operation == Op::NumberRemainder {
                left.bits.max(right.bits)
            } else {
                left.bits
            };
            Ok(make_cost(add(1, add(copy_work, operation_work)?)?, int_bytes(result_bits)?))
        }
        Op::NumberLess | Op::NumberLessEqual | Op::NumberGreater | Op::NumberGreaterEqual | Op::NumberCompare => {
            let right = argument(arguments, 0)?;
            if operation == Op::NumberCompare
                && matches!(
                    (data(values, receiver)?, data(values, right)?),
                    (StaticValueData::Float(_), StaticValueData::Float(_))
                )
            {
                return Ok(make_cost(4, variant_bytes(0)?));
            }
            let (left, right) = int_pair(values, receiver, right)?;
            let comparison_work = left.limbs.max(right.limbs);
            let copy_work = add(left.limbs, right.limbs)?;
            let result_bytes = if operation == Op::NumberCompare { variant_bytes(0)? } else { NODE_BYTES };
            Ok(make_cost(add(1, add(copy_work, comparison_work)?)?, result_bytes))
        }
        Op::NumberNegate => {
            let value = int_shape(values, receiver)?;
            let work = multiply(value.limbs, 2)?;
            Ok(make_cost(add(1, work)?, int_bytes(value.bits)?))
        }
        Op::NumberToString => {
            let value = int_shape(values, receiver)?;
            let digits = decimal_digit_bound(value.bits, value.negative)?;
            // BigInt decimal formatting uses repeated multi-limb arithmetic;
            // a quadratic limb bound prevents a huge integer from hiding that
            // work behind one native dispatch.
            let conversion_work = multiply(value.limbs, value.limbs)?;
            let work = add(add(value.limbs, conversion_work)?, digits)?;
            Ok(make_cost(add(1, work)?, add(NODE_BYTES, digits)?))
        }
        Op::ObjectEqual | Op::ObjectNotEqual | Op::ObjectSame => {
            let right = argument(arguments, 0)?;
            let (fuel, semantic_bytes) = object_comparison_cost(operation, values, receiver, right)?;
            Ok(make_cost(fuel, semantic_bytes))
        }
        Op::StringConcat => {
            let left_len = string_len(values, receiver)?;
            let right_len = string_len(values, argument(arguments, 0)?)?;
            let result_len = add(left_len, right_len)?;
            // Both input contents are read and the result is written.
            let fuel = add(1, add(result_len, result_len)?)?;
            Ok(make_cost(fuel, add(NODE_BYTES, result_len)?))
        }
        Op::StringEqual => {
            let left_len = string_len(values, receiver)?;
            let right_len = string_len(values, argument(arguments, 0)?)?;
            // The comparison cost uses the complete operand sizes so early
            // mismatches cannot make equal-length inputs cheaper.
            Ok(make_cost(add(1, add(left_len, right_len)?)?, NODE_BYTES))
        }
        Op::StringByteCount => {
            let _ = string_len(values, receiver)?;
            Ok(make_cost(1, int_bytes(u64::from(usize::BITS))?))
        }
        Op::StringByteAt => {
            let _ = string_len(values, receiver)?;
            let index = int_shape(values, argument(arguments, 0)?)?;
            // The string lookup is constant-time; converting a large index is
            // bounded by its stored limb count. Charge the largest Option
            // shape (Some(byte)) regardless of the index value.
            // `int()` copies the BigInt before `usize::try_from` inspects it.
            let index_work = multiply(index.limbs, 2)?;
            // `Some(byte)` has two type references and one structural entry;
            // the small integer payload is also constructed by the native.
            let option_some_bytes = add(variant_bytes(1)?, NODE_BYTES)?;
            Ok(make_cost(add(1, index_work)?, option_some_bytes))
        }
        Op::StringByteSlice => {
            let text = string(values, receiver)?;
            let start_ref = argument(arguments, 0)?;
            let end_ref = argument(arguments, 1)?;
            let start = int_shape(values, start_ref)?;
            let end = int_shape(values, end_ref)?;
            let (span, output_bound) = slice_shape(text, values, start_ref, end_ref)?;
            // Each integer is copied into a BigInt and then inspected during
            // the checked conversion to `usize`.
            let index_work = multiply(add(start.limbs, end.limbs)?, 2)?;
            let fuel = add(1, add(index_work, span)?)?;
            let semantic_bytes = match output_bound {
                Some(output_bytes) => add(NODE_BYTES, output_bytes)?,
                None => 0,
            };
            Ok(make_cost(fuel, semantic_bytes))
        }
        Op::StringIdentity => {
            let result_bytes = add(NODE_BYTES, string_len(values, receiver)?)?;
            Ok(make_cost(1, result_bytes))
        }
        Op::TuplePositionals | Op::TupleLabeled => {
            if !arguments.is_empty() {
                return Err(ConstNativeCostError::UnsupportedOperands);
            }
            let tuple = match data(values, receiver)? {
                StaticValueData::Unit => return Ok(make_cost(1, NODE_BYTES)),
                StaticValueData::Tuple(id) => values.get_tuple_data(*id).map_err(|_| ConstNativeCostError::UnsupportedOperands)?,
                _ => return Err(ConstNativeCostError::UnsupportedOperands),
            };
            let selected = match operation {
                Op::TuplePositionals => tuple.positional_len,
                Op::TupleLabeled => tuple.labeled_len,
                _ => unreachable!(),
            };
            if selected == 0 || selected as usize == tuple.arity() {
                return Ok(make_cost(1, NODE_BYTES));
            }
            // A first view can initialize prefix hashes across the whole
            // backing. Charge a deterministic conservative bound regardless
            // of whether another view has warmed that cache.
            let backing = values.get_tuple_backing(tuple.backing).map_err(|_| ConstNativeCostError::UnsupportedOperands)?;
            let backing_arity = add(
                u64::try_from(backing.positionals.len()).map_err(|_| ConstNativeCostError::Overflow)?,
                u64::try_from(backing.labeled_values.len()).map_err(|_| ConstNativeCostError::Overflow)?,
            )?;
            let fuel = add(1, add(multiply(backing_arity, 3)?, u64::from(selected))?)?;
            let bytes = super::value_cost::tuple_shallow_bytes(selected as usize).map_err(|_| ConstNativeCostError::Overflow)?;
            Ok(make_cost(fuel, bytes))
        }
        Op::BoolNot => match data(values, receiver)? {
            StaticValueData::Bool(_) => Ok(make_cost(1, NODE_BYTES)),
            _ => Err(ConstNativeCostError::UnsupportedOperands),
        },
        Op::TypeUnion | Op::TypeIntersection | Op::TypeSubtype | Op::TypeEquivalent | Op::TypeFormEqual => {
            if arguments.len() != 1
                || !matches!(data(values, receiver)?, StaticValueData::Type(_) | StaticValueData::TestCarrier(_))
                || !matches!(data(values, arguments[0])?, StaticValueData::Type(_) | StaticValueData::TestCarrier(_))
            {
                return Err(ConstNativeCostError::UnsupportedOperands);
            }
            let result_bytes = if matches!(operation, Op::TypeUnion | Op::TypeIntersection) {
                add(NODE_BYTES, TYPE_REFERENCE_BYTES)?
            } else {
                NODE_BYTES
            };
            Ok(make_cost(1, result_bytes))
        }
        Op::TypeFormHash => {
            if !arguments.is_empty() || !matches!(data(values, receiver)?, StaticValueData::Type(_) | StaticValueData::TestCarrier(_)) {
                return Err(ConstNativeCostError::UnsupportedOperands);
            }
            // Runtime hash codes are masked to 53 bits so they stay exactly
            // representable by the numeric bridge. Traversal work is charged
            // separately by the type-form hash kernel.
            Ok(make_cost(1, int_bytes(53)?))
        }
        Op::SubtypeOfAsTest => {
            if !arguments.is_empty() || !matches!(data(values, receiver)?, StaticValueData::Type(_) | StaticValueData::TestCarrier(_)) {
                return Err(ConstNativeCostError::UnsupportedOperands);
            }
            Ok(make_cost(4, add(variant_bytes(1)?, add(NODE_BYTES, TYPE_REFERENCE_BYTES)?)?))
        }
        Op::TestOfAdmits => {
            let _ = argument(arguments, 0)?;
            if !matches!(data(values, receiver)?, StaticValueData::Type(_) | StaticValueData::TestCarrier(_)) {
                return Err(ConstNativeCostError::UnsupportedOperands);
            }
            Ok(make_cost(4, NODE_BYTES))
        }
        Op::TestOfNarrow => {
            let _ = argument(arguments, 0)?;
            if !matches!(data(values, receiver)?, StaticValueData::Type(_) | StaticValueData::TestCarrier(_)) {
                return Err(ConstNativeCostError::UnsupportedOperands);
            }
            Ok(make_cost(4, variant_bytes(1)?))
        }
    }
}

const NODE_BYTES: u64 = 1;
const TYPE_REFERENCE_BYTES: u64 = 8;
const STRUCTURAL_ENTRY_BYTES: u64 = 16;
const LIMB_BITS: u64 = u64::BITS as u64;
const LIMB_BYTES: u64 = (u64::BITS / 8) as u64;
const INTEGER_SIGN_BYTES: u64 = 1;

#[derive(Clone, Copy)]
struct IntShape {
    bits: u64,
    limbs: u64,
    negative: bool,
}

fn make_cost(fuel: u64, semantic_bytes: u64) -> ConstNativeCost {
    ConstNativeCost { fuel, semantic_bytes }
}

fn argument(arguments: &[StaticValueRef], index: usize) -> Result<StaticValueRef, ConstNativeCostError> {
    arguments.get(index).copied().ok_or(ConstNativeCostError::UnsupportedOperands)
}

fn data(values: &StaticValueStore, value: StaticValueRef) -> Result<&StaticValueData, ConstNativeCostError> {
    values.get(value).map_err(|_| ConstNativeCostError::UnsupportedOperands)
}

fn int_pair(values: &StaticValueStore, left: StaticValueRef, right: StaticValueRef) -> Result<(IntShape, IntShape), ConstNativeCostError> {
    Ok((int_shape(values, left)?, int_shape(values, right)?))
}

fn int_shape(values: &StaticValueStore, value: StaticValueRef) -> Result<IntShape, ConstNativeCostError> {
    let StaticValueData::Int(value) = data(values, value)? else {
        return Err(ConstNativeCostError::UnsupportedOperands);
    };
    Ok(match value {
        StaticInt::Small(value) => {
            let magnitude = value.unsigned_abs();
            let bits = u64::from(u64::BITS - magnitude.leading_zeros());
            IntShape {
                bits,
                limbs: limbs(bits)?,
                negative: *value < 0,
            }
        }
        StaticInt::Large(value) => {
            let bits = value.bits();
            IntShape {
                bits,
                limbs: limbs(bits)?,
                negative: value.sign() == Sign::Minus,
            }
        }
    })
}

fn int_bytes(bits: u64) -> Result<u64, ConstNativeCostError> {
    let limb_bytes = multiply(limbs(bits)?, LIMB_BYTES)?;
    add(NODE_BYTES, add(INTEGER_SIGN_BYTES, limb_bytes)?)
}

fn variant_bytes(fields: u64) -> Result<u64, ConstNativeCostError> {
    add(add(NODE_BYTES, multiply(2, TYPE_REFERENCE_BYTES)?)?, multiply(fields, STRUCTURAL_ENTRY_BYTES)?)
}

fn limbs(bits: u64) -> Result<u64, ConstNativeCostError> {
    // `div_ceil` avoids the overflow-prone `(bits + LIMB_BITS - 1) / LIMB_BITS`.
    Ok(bits.div_ceil(LIMB_BITS))
}

fn decimal_digit_bound(bits: u64, negative: bool) -> Result<u64, ConstNativeCostError> {
    // 0.30103 is a conservative rational upper bound for log10(2).
    let scaled_bits = multiply(bits, 30_103)?;
    let digits = if bits == 0 { 1 } else { add(scaled_bits, 99_999)? / 100_000 };
    if negative { add(digits, 1) } else { Ok(digits) }
}

fn string(values: &StaticValueStore, value: StaticValueRef) -> Result<&str, ConstNativeCostError> {
    let StaticValueData::String(id) = data(values, value)? else {
        return Err(ConstNativeCostError::UnsupportedOperands);
    };
    values.get_string(*id).ok_or(ConstNativeCostError::UnsupportedOperands)
}

fn string_len(values: &StaticValueStore, value: StaticValueRef) -> Result<u64, ConstNativeCostError> {
    u64::try_from(string(values, value)?.len()).map_err(|_| ConstNativeCostError::Overflow)
}

fn object_comparison_cost(
    operation: ConstNativeOperation,
    values: &StaticValueStore,
    left: StaticValueRef,
    right: StaticValueRef,
) -> Result<(u64, u64), ConstNativeCostError> {
    let left_data = data(values, left)?;
    let right_data = data(values, right)?;
    let comparison_work = match (left_data, right_data) {
        (StaticValueData::String(_), StaticValueData::String(_)) if operation != ConstNativeOperation::ObjectSame => {
            add(string_len(values, left)?, string_len(values, right)?)?
        }
        (StaticValueData::Int(_), StaticValueData::Int(_)) => {
            let left = int_shape(values, left)?;
            let right = int_shape(values, right)?;
            let copy_work = add(left.limbs, right.limbs)?;
            add(copy_work, left.limbs.max(right.limbs))?
        }
        // Other admitted immediate values and payload-free variants compare
        // by compact canonical tags/ids. Unsupported heap values are still
        // rejected by apply; this cost function never traverses their payload.
        _ => 0,
    };
    if operation == ConstNativeOperation::ObjectSame && (matches!(left_data, StaticValueData::String(_)) || matches!(right_data, StaticValueData::String(_))) {
        return Err(ConstNativeCostError::UnsupportedOperands);
    }
    Ok((add(1, comparison_work)?, NODE_BYTES))
}

fn small_index(values: &StaticValueStore, value: StaticValueRef) -> Option<i64> {
    let StaticValueData::Int(StaticInt::Small(value)) = values.get(value).ok()? else {
        return None;
    };
    Some(*value)
}

/// Returns `(fuel_span, result_bytes_bound)` without converting large integers.
fn slice_shape(text: &str, values: &StaticValueStore, start: StaticValueRef, end: StaticValueRef) -> Result<(u64, Option<u64>), ConstNativeCostError> {
    let text_len = text.len();
    if let (Some(start), Some(end)) = (small_index(values, start), small_index(values, end)) {
        let converted = usize::try_from(start).ok().zip(usize::try_from(end).ok());
        let valid = converted.is_some_and(|(start, end)| start <= end && end <= text_len && text.is_char_boundary(start) && text.is_char_boundary(end));
        if valid {
            let (start, end) = converted.ok_or(ConstNativeCostError::Overflow)?;
            let span = end - start;
            let span = u64::try_from(span).map_err(|_| ConstNativeCostError::Overflow)?;
            return Ok((span, Some(span)));
        }
        return Ok((0, None));
    }

    // A non-immediate index may require inspecting every stored integer limb
    // and may name any byte span. The input length is a safe upper bound for
    // both the selected result and copied bytes without pre-meter conversion.
    let text_len = u64::try_from(text_len).map_err(|_| ConstNativeCostError::Overflow)?;
    Ok((text_len, Some(text_len)))
}

fn add(left: u64, right: u64) -> Result<u64, ConstNativeCostError> {
    left.checked_add(right).ok_or(ConstNativeCostError::Overflow)
}

fn multiply(left: u64, right: u64) -> Result<u64, ConstNativeCostError> {
    left.checked_mul(right).ok_or(ConstNativeCostError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_bigint::BigInt;

    fn native_cost(operation: ConstNativeOperation, receiver: StaticValueRef, arguments: &[StaticValueRef], values: &StaticValueStore) -> ConstNativeCost {
        cost(operation, receiver, arguments, values).expect("test operands have a supported shape")
    }

    fn shallow_bytes(values: &StaticValueStore, value: StaticValueRef) -> u64 {
        crate::static_eval::value_cost::semantic_shallow_bytes(values, value, &crate::db::CancellationToken::new())
            .expect("test result has a supported shallow size")
    }

    #[test]
    fn string_costs_scale_with_the_semantic_work_shape() {
        let mut values = StaticValueStore::new();
        let short_left = values.intern_string("ab");
        let short_right = values.intern_string("cd");
        let long_left = values.intern_string("a".repeat(32));
        let long_right = values.intern_string("z".repeat(32));

        let short_concat = native_cost(ConstNativeOperation::StringConcat, short_left, &[short_right], &values);
        let long_concat = native_cost(ConstNativeOperation::StringConcat, long_left, &[long_right], &values);
        assert!(long_concat.fuel > short_concat.fuel);
        assert_eq!(long_concat.semantic_bytes, 1 + 64);

        let short_equal = native_cost(ConstNativeOperation::StringEqual, short_left, &[short_right], &values);
        let long_equal = native_cost(ConstNativeOperation::StringEqual, long_left, &[long_right], &values);
        assert!(long_equal.fuel > short_equal.fuel);
        // Equal-length contents have the same cost, independent of where the
        // host string comparison would first find a mismatch.
        let same_size_other = values.intern_string("q".repeat(32));
        assert_eq!(
            long_equal,
            native_cost(ConstNativeOperation::StringEqual, long_left, &[same_size_other], &values)
        );
    }

    #[test]
    fn byte_count_and_byte_access_are_constant_in_string_size() {
        let mut values = StaticValueStore::new();
        let short = values.intern_string("x");
        let long = values.intern_string("x".repeat(4096));
        let index = values.intern_int(0);

        assert_eq!(
            native_cost(ConstNativeOperation::StringByteCount, short, &[], &values),
            native_cost(ConstNativeOperation::StringByteCount, long, &[], &values)
        );
        assert_eq!(
            native_cost(ConstNativeOperation::StringByteAt, short, &[index], &values),
            native_cost(ConstNativeOperation::StringByteAt, long, &[index], &values)
        );
    }

    #[test]
    fn slice_cost_uses_exact_small_span_and_safe_large_index_bound() {
        let mut values = StaticValueStore::new();
        let text = values.intern_string("a🙂bc");
        let start = values.intern_int(5);
        let end = values.intern_int(6);
        let sliced = native_cost(ConstNativeOperation::StringByteSlice, text, &[start, end], &values);
        assert_eq!(sliced.semantic_bytes, 2); // one node byte plus one selected byte
        assert_eq!(sliced.fuel, 6); // base, copy/conversion work for indices, and one copied byte

        let large_start = values.intern_int(BigInt::from(1_u8) << 80);
        let large_end = values.intern_int(BigInt::from(1_u8) << 81);
        let bounded = native_cost(ConstNativeOperation::StringByteSlice, text, &[large_start, large_end], &values);
        assert_eq!(bounded.semantic_bytes, 1 + "a🙂bc".len() as u64);
        assert!(bounded.fuel >= "a🙂bc".len() as u64);
    }

    #[test]
    fn bigint_cost_tracks_representation_shape_without_conversion() {
        let mut values = StaticValueStore::new();
        let one = values.intern_int(1);
        let large = values.intern_int(BigInt::from(1_u8) << 2048);
        let small_cost = native_cost(ConstNativeOperation::NumberMultiply, one, &[one], &values);
        let large_cost = native_cost(ConstNativeOperation::NumberMultiply, large, &[large], &values);
        assert!(large_cost.fuel > small_cost.fuel);
        assert!(large_cost.semantic_bytes > small_cost.semantic_bytes);

        let large_text = native_cost(ConstNativeOperation::NumberToString, large, &[], &values);
        let small_text = native_cost(ConstNativeOperation::NumberToString, one, &[], &values);
        assert!(large_text.fuel > small_text.fuel);
        assert!(large_text.semantic_bytes > small_text.semantic_bytes);
    }

    #[test]
    fn object_equality_charges_string_and_integer_operand_shapes() {
        let mut values = StaticValueStore::new();
        let short = values.intern_string("same");
        let long = values.intern_string("s".repeat(1024));
        let short_other = values.intern_string("else");
        let long_other = values.intern_string("e".repeat(1024));
        let short_cost = native_cost(ConstNativeOperation::ObjectEqual, short, &[short_other], &values);
        let long_cost = native_cost(ConstNativeOperation::ObjectEqual, long, &[long_other], &values);
        assert!(long_cost.fuel > short_cost.fuel);

        let small_int = values.intern_int(1);
        let large_int = values.intern_int(BigInt::from(1_u8) << 1024);
        let small_cost = native_cost(ConstNativeOperation::ObjectEqual, small_int, &[small_int], &values);
        let large_cost = native_cost(ConstNativeOperation::ObjectEqual, large_int, &[large_int], &values);
        assert!(large_cost.fuel > small_cost.fuel);
    }

    #[test]
    fn output_byte_bounds_cover_unified_variant_and_integer_shapes() {
        let mut values = StaticValueStore::new();
        let one = values.intern_int(1);
        let zero = values.intern_int(0);
        let large = values.intern_int(BigInt::from(1_u8) << 64);

        let compare_cost = native_cost(ConstNativeOperation::NumberCompare, one, &[one], &values);
        let compare = crate::const_native::apply(ConstNativeOperation::NumberCompare, one, &[one], Some(crate::types::id::TypeId(0)), &mut values)
            .expect("ordering comparison succeeds");
        assert_eq!(shallow_bytes(&values, compare), variant_bytes(0).unwrap());
        assert!(compare_cost.semantic_bytes >= shallow_bytes(&values, compare));

        let text = values.intern_string("x");
        let byte_at_cost = native_cost(ConstNativeOperation::StringByteAt, text, &[zero], &values);
        let byte_at = crate::const_native::apply(
            ConstNativeOperation::StringByteAt,
            text,
            &[zero],
            Some(crate::types::id::TypeId(0)),
            &mut values,
        )
        .expect("valid byte access succeeds");
        assert_eq!(shallow_bytes(&values, byte_at), variant_bytes(1).unwrap());
        assert!(byte_at_cost.semantic_bytes >= shallow_bytes(&values, byte_at));
        assert_eq!(byte_at_cost.semantic_bytes, variant_bytes(1).unwrap() + NODE_BYTES);

        let multiply_cost = native_cost(ConstNativeOperation::NumberMultiply, large, &[large], &values);
        let product =
            crate::const_native::apply(ConstNativeOperation::NumberMultiply, large, &[large], None, &mut values).expect("bounded multiplication succeeds");
        assert_eq!(shallow_bytes(&values, product), int_bytes(129).unwrap());
        assert!(multiply_cost.semantic_bytes >= shallow_bytes(&values, product));

        let string_cost = native_cost(ConstNativeOperation::NumberToString, large, &[], &values);
        let decimal = crate::const_native::apply(ConstNativeOperation::NumberToString, large, &[], None, &mut values).expect("decimal conversion succeeds");
        assert!(string_cost.semantic_bytes >= shallow_bytes(&values, decimal));

        let tiny = values.intern_int(1);
        let negative_large = values.intern_int(-(BigInt::from(1_u8) << 64_usize));
        let remainder_cost = native_cost(ConstNativeOperation::NumberRemainder, tiny, &[negative_large], &values);
        let remainder = crate::const_native::apply(ConstNativeOperation::NumberRemainder, tiny, &[negative_large], None, &mut values)
            .expect("bounded floor remainder succeeds");
        assert_eq!(shallow_bytes(&values, remainder), int_bytes(64).unwrap());
        assert_eq!(remainder_cost.semantic_bytes, int_bytes(65).unwrap());
        assert!(remainder_cost.semantic_bytes >= shallow_bytes(&values, remainder));
    }

    #[test]
    fn returned_string_and_integer_bounds_cover_shallow_sizes() {
        let mut values = StaticValueStore::new();
        let text = values.intern_string("hello");

        let identity_cost = native_cost(ConstNativeOperation::StringIdentity, text, &[], &values);
        let identity = crate::const_native::apply(ConstNativeOperation::StringIdentity, text, &[], None, &mut values).expect("string identity succeeds");
        assert_eq!(identity_cost.semantic_bytes, shallow_bytes(&values, identity));

        let count_cost = native_cost(ConstNativeOperation::StringByteCount, text, &[], &values);
        let count = crate::const_native::apply(ConstNativeOperation::StringByteCount, text, &[], None, &mut values).expect("byte count succeeds");
        assert!(count_cost.semantic_bytes >= shallow_bytes(&values, count));
        assert_eq!(variant_bytes(0), Ok(17));
        assert_eq!(variant_bytes(1), Ok(33));
        assert_eq!(int_bytes(65), Ok(18));
        assert_eq!(int_bytes(129), Ok(26));
    }

    #[test]
    fn arithmetic_cost_overflow_is_explicit() {
        assert_eq!(add(u64::MAX, 1), Err(ConstNativeCostError::Overflow));
        assert_eq!(multiply(u64::MAX, 2), Err(ConstNativeCostError::Overflow));
    }
}
