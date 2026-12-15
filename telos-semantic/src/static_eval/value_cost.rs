//! Shallow, deterministic semantic-size accounting for static values.
//!
//! The size model uses fixed logical units rather than Rust layout or allocator
//! measurements. It inspects one value and its immediate shape only; child
//! values are never followed. Record keys and pack backing labels require a
//! direct-entry scan to account for their variable spelling/integer contents.
//! Callers must charge the relevant scan-fuel helper before requesting an
//! exact size, then pass a cancellation token to keep variable-key scans
//! cooperative.

use crate::db::CancellationToken;
use crate::field_key::FieldKey;
use crate::static_value::{StaticInt, StaticValueData, StaticValueRef, StaticValueStore, StaticValueStoreError};
use num_bigint::BigInt;

pub(crate) const NODE_BYTES: u64 = 1;
pub(crate) const REFERENCE_BYTES: u64 = 8;
pub(crate) const TYPE_REFERENCE_BYTES: u64 = 8;
pub(crate) const STRUCTURAL_ENTRY_BYTES: u64 = 16;
pub(crate) const PACK_VIEW_BYTES: u64 = 24;
pub(crate) const PACK_BACKING_BYTES: u64 = 1;
pub(crate) const INTEGER_LIMB_BITS: u64 = 64;
pub(crate) const INTEGER_LIMB_BYTES: u64 = 8;
pub(crate) const INTEGER_SIGN_BYTES: u64 = 1;
const SCAN_CANCELLATION_INTERVAL: usize = 128;

/// Returns shallow bytes for a type value (`StaticValueData::Type`).
pub(crate) fn type_shallow_bytes() -> Result<u64, StaticValueCostError> {
    add(NODE_BYTES, TYPE_REFERENCE_BYTES)
}

/// Returns shallow bytes for an immediate scalar (Unit, Bool, Char, Float).
pub(crate) fn scalar_shallow_bytes() -> Result<u64, StaticValueCostError> {
    Ok(NODE_BYTES)
}

/// Failure while measuring the shallow logical size of a stored static value.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub(crate) enum StaticValueCostError {
    #[error(transparent)]
    Store(#[from] StaticValueStoreError),
    #[error("static value size scan was cancelled")]
    Cancelled,
    #[error("static value semantic-size calculation overflowed u64")]
    Overflow,
}

/// Returns the fuel to charge before an exact shallow-size calculation.
///
/// This inspects only the root value tag and O(1) container lengths. The result
/// is the number of direct entries whose variable key/label payloads must be
/// visited: record fields and pack backing labels. Other value shapes require
/// no loop to measure their size.
pub(crate) fn semantic_shallow_scan_fuel(values: &StaticValueStore, value: StaticValueRef) -> Result<u64, StaticValueCostError> {
    match values.get(value)? {
        StaticValueData::Record(id) => record_shallow_scan_fuel(values.get_record(*id)?.len()),
        StaticValueData::Pack(id) => pack_shallow_scan_fuel(values.get_pack(*id)?.1.labels.len()),
        _ => Ok(0),
    }
}

/// Returns shallow bytes for a canonical `StaticRange` leaf.
pub(crate) fn range_shallow_bytes(range: &telos_type_meta::range_value::StaticRange) -> Result<u64, StaticValueCostError> {
    use telos_type_meta::range_value::StaticRangeBound;
    let mut bytes = add(NODE_BYTES, 3)?; // two presence tags + inclusion
    for bound in [range.lower(), range.upper()].into_iter().flatten() {
        let payload = match bound {
            StaticRangeBound::Int(integer) => add(8, integer_payload_bytes(integer)?)?,
            StaticRangeBound::FloatBits(_) => 8,
        };
        bytes = add(bytes, add(1, payload)?)?;
    }
    Ok(bytes)
}

/// Returns the logical semantic bytes for one value construction.
///
/// This function does not walk child values or clone the stored graph. Tuple,
/// sequence, data, variant, and pack costs use immediate child/backing lengths.
/// Record field keys and pack backing labels are the only shapes requiring a
/// length scan; charge the amount returned by [`semantic_shallow_scan_fuel`]
/// before calling this function. Cancellation is checked before work and at
/// least once per 128 scanned entries.
pub(crate) fn semantic_shallow_bytes(values: &StaticValueStore, value: StaticValueRef, cancellation: &CancellationToken) -> Result<u64, StaticValueCostError> {
    check_cancelled(cancellation)?;
    let data = values.get(value)?;

    let bytes = match data {
        StaticValueData::Unit | StaticValueData::Bool(_) | StaticValueData::Char(_) | StaticValueData::Float(_) => Ok(NODE_BYTES),
        StaticValueData::Int(integer) => integer_shallow_bytes(integer),
        StaticValueData::Range(range) => range_shallow_bytes(range),
        StaticValueData::String(id) => {
            let text = values.get_string(*id).ok_or(StaticValueStoreError::UnknownValue(id.0))?;
            string_shallow_bytes(text.len())
        }
        StaticValueData::Symbol(id) => {
            let spelling = values.get_symbol(*id).ok_or(StaticValueStoreError::UnknownValue(id.0))?;
            symbol_shallow_bytes(spelling.len())
        }
        StaticValueData::SelectorPattern(pattern) => symbol_shallow_bytes(pattern.encode().len()),
        StaticValueData::Type(_) | StaticValueData::TestCarrier(_) => add(NODE_BYTES, TYPE_REFERENCE_BYTES),
        StaticValueData::Tuple(id) => {
            let tuple = values.get_tuple_data(*id)?;
            tuple_shallow_bytes(tuple.arity())
        }
        StaticValueData::Sequence(id) => {
            let sequence = values.get_sequence(*id)?;
            sequence_shallow_bytes(sequence.elements.len())
        }
        StaticValueData::Record(id) => {
            let fields = values.get_record(*id)?;
            record_shallow_bytes(fields.iter().map(|field| &field.key), cancellation)
        }
        StaticValueData::Data(id) => {
            let data = values.get_data(*id)?;
            data_shallow_bytes(data.components.len())
        }
        StaticValueData::Variant(id) => {
            let variant = values.get_variant(*id)?;
            variant_shallow_bytes(variant.fields.len())
        }
        StaticValueData::Pack(id) => {
            let (_view, backing) = values.get_pack(*id)?;
            if backing.labels.len() != backing.labeled_values.len() {
                return Err(StaticValueStoreError::InvalidPackSliceRange.into());
            }
            pack_shallow_bytes(
                backing.positionals.len(),
                backing
                    .labels
                    .iter()
                    .map(|label| values.get_symbol(*label).map(str::len).ok_or(StaticValueStoreError::UnknownValue(label.0))),
                cancellation,
            )
        }
        StaticValueData::BoundFamily(family) => tuple_shallow_bytes(family.members.len().saturating_add(1)),
        StaticValueData::LayoutSlot(id) => {
            let slot = values.get_layout_slot(*id)?;
            logical_count(slot.key.len())
        }
    }?;

    check_cancelled(cancellation)?;
    Ok(bytes)
}

fn field_key_payload_bytes(key: &FieldKey) -> Result<u64, StaticValueCostError> {
    match key {
        FieldKey::Symbol(spelling) | FieldKey::String(spelling) => logical_count(spelling.len()),
        FieldKey::Int(integer) => integer_payload_bytes(integer),
        FieldKey::Bool(_) => Ok(0),
    }
}

/// Returns shallow bytes for an integer value or a Record integer key.
pub(crate) fn integer_shallow_bytes(integer: &StaticInt) -> Result<u64, StaticValueCostError> {
    add(NODE_BYTES, integer_payload_bytes(integer)?)
}

/// Returns shallow bytes for an uninterned integer without cloning it.
///
/// The result follows `StaticInt::new`: values representable by `i64` are
/// immediate, while larger values include their sign and logical limbs.
pub(crate) fn bigint_shallow_bytes(integer: &BigInt) -> Result<u64, StaticValueCostError> {
    add(NODE_BYTES, bigint_payload_bytes(integer)?)
}

/// Returns shallow bytes for a string value or a string Record key.
pub(crate) fn string_shallow_bytes(byte_len: usize) -> Result<u64, StaticValueCostError> {
    add(NODE_BYTES, logical_count(byte_len)?)
}

/// Returns shallow bytes for a symbol value or a symbol Record key.
pub(crate) fn symbol_shallow_bytes(byte_len: usize) -> Result<u64, StaticValueCostError> {
    add(NODE_BYTES, logical_count(byte_len)?)
}

/// Returns shallow bytes for a tuple with `element_count` child references.
pub(crate) fn tuple_shallow_bytes(element_count: usize) -> Result<u64, StaticValueCostError> {
    add(NODE_BYTES, multiply(logical_count(element_count)?, REFERENCE_BYTES)?)
}

/// Returns shallow bytes for a sequence with `element_count` child references.
pub(crate) fn sequence_shallow_bytes(element_count: usize) -> Result<u64, StaticValueCostError> {
    add(
        add(NODE_BYTES, TYPE_REFERENCE_BYTES)?,
        multiply(logical_count(element_count)?, REFERENCE_BYTES)?,
    )
}

/// Returns shallow bytes for a data value with `component_count` structural entries.
pub(crate) fn data_shallow_bytes(component_count: usize) -> Result<u64, StaticValueCostError> {
    add(
        add(NODE_BYTES, 2 * TYPE_REFERENCE_BYTES)?,
        multiply(logical_count(component_count)?, STRUCTURAL_ENTRY_BYTES)?,
    )
}

/// Returns shallow bytes for a variant value with `field_count` structural entries.
pub(crate) fn variant_shallow_bytes(field_count: usize) -> Result<u64, StaticValueCostError> {
    add(
        add(NODE_BYTES, 2 * TYPE_REFERENCE_BYTES)?,
        multiply(logical_count(field_count)?, STRUCTURAL_ENTRY_BYTES)?,
    )
}

/// Returns the fuel required to scan the direct keys of a Record before sizing it.
pub(crate) fn record_shallow_scan_fuel(field_count: usize) -> Result<u64, StaticValueCostError> {
    logical_count(field_count)
}

/// Returns shallow bytes for Record fields without visiting their child values.
///
/// The iterator must have an exact length so the structural-entry charge can be
/// computed before scanning key payloads. This accepts borrowed iterators over
/// both construction fields and interned `StaticRecordField`s without allocating.
pub(crate) fn record_shallow_bytes<'a>(
    keys: impl ExactSizeIterator<Item = &'a FieldKey>,
    cancellation: &CancellationToken,
) -> Result<u64, StaticValueCostError> {
    let field_count = keys.len();
    let mut size = add(NODE_BYTES, multiply(logical_count(field_count)?, STRUCTURAL_ENTRY_BYTES)?)?;
    for (index, key) in keys.enumerate() {
        check_cancelled_at(cancellation, index)?;
        size = add(size, field_key_payload_bytes(key)?)?;
    }
    check_cancelled(cancellation)?;
    Ok(size)
}

/// Returns the fuel required to scan the labels in a Pack backing before sizing it.
pub(crate) fn pack_shallow_scan_fuel(label_count: usize) -> Result<u64, StaticValueCostError> {
    logical_count(label_count)
}

/// Returns shallow bytes for a Pack backing without visiting child values.
///
/// `label_spelling_bytes` is an exact-size borrowed iterator over label byte
/// lengths. Fallible items let stored labels report an invalid symbol ID while
/// construction callers can pass `Ok(label.len())` directly. Cancellation is
/// checked while scanning, and the item count supplies the structural charge.
pub(crate) fn pack_shallow_bytes(
    positional_count: usize,
    label_spelling_bytes: impl ExactSizeIterator<Item = Result<usize, StaticValueStoreError>>,
    cancellation: &CancellationToken,
) -> Result<u64, StaticValueCostError> {
    let label_count = label_spelling_bytes.len();
    let mut size = add(NODE_BYTES, add(PACK_VIEW_BYTES, PACK_BACKING_BYTES)?)?;
    size = add(size, multiply(logical_count(positional_count)?, REFERENCE_BYTES)?)?;
    size = add(size, multiply(logical_count(label_count)?, STRUCTURAL_ENTRY_BYTES)?)?;
    for (index, spelling_bytes) in label_spelling_bytes.enumerate() {
        check_cancelled_at(cancellation, index)?;
        size = add(size, logical_count(spelling_bytes?)?)?;
    }
    check_cancelled(cancellation)?;
    Ok(size)
}

fn integer_payload_bytes(integer: &StaticInt) -> Result<u64, StaticValueCostError> {
    match integer {
        // Small integers are immediate and covered by the node/entry charge.
        // Large integers add a sign byte and fixed 64-bit logical limbs;
        // compatibility `Large` values that fit i64 normalize to immediate.
        StaticInt::Small(_) => Ok(0),
        StaticInt::Large(value) => bigint_payload_bytes(value),
    }
}

fn bigint_payload_bytes(integer: &BigInt) -> Result<u64, StaticValueCostError> {
    if i64::try_from(integer).is_ok() {
        return Ok(0);
    }
    integer
        .bits()
        .div_ceil(INTEGER_LIMB_BITS)
        .checked_mul(INTEGER_LIMB_BYTES)
        .and_then(|limb_bytes| INTEGER_SIGN_BYTES.checked_add(limb_bytes))
        .ok_or(StaticValueCostError::Overflow)
}

fn logical_count(count: usize) -> Result<u64, StaticValueCostError> {
    u64::try_from(count).map_err(|_| StaticValueCostError::Overflow)
}

fn add(left: u64, right: u64) -> Result<u64, StaticValueCostError> {
    left.checked_add(right).ok_or(StaticValueCostError::Overflow)
}

fn multiply(left: u64, right: u64) -> Result<u64, StaticValueCostError> {
    left.checked_mul(right).ok_or(StaticValueCostError::Overflow)
}

fn check_cancelled(cancellation: &CancellationToken) -> Result<(), StaticValueCostError> {
    if cancellation.is_cancelled() {
        Err(StaticValueCostError::Cancelled)
    } else {
        Ok(())
    }
}

fn check_cancelled_at(cancellation: &CancellationToken, index: usize) -> Result<(), StaticValueCostError> {
    if index % SCAN_CANCELLATION_INTERVAL == 0 {
        check_cancelled(cancellation)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_symbol_and_big_integer_sizes_follow_semantic_shape() {
        let mut values = StaticValueStore::new();
        let string = values.intern_string("a🙂");
        let symbol = values.intern_symbol("label");
        let small_integer = values.intern_int(7);
        let large_integer = values.intern_int(BigInt::from(1_u8) << 128);
        let cancellation = CancellationToken::new();

        assert_eq!(semantic_shallow_bytes(&values, string, &cancellation).unwrap(), NODE_BYTES + 5);
        assert_eq!(semantic_shallow_bytes(&values, symbol, &cancellation).unwrap(), NODE_BYTES + 5);
        assert_eq!(semantic_shallow_bytes(&values, small_integer, &cancellation).unwrap(), NODE_BYTES);
        assert_eq!(semantic_shallow_bytes(&values, large_integer, &cancellation).unwrap(), NODE_BYTES + 1 + 3 * 8);
        assert_eq!(
            string_shallow_bytes("a🙂".len()).unwrap(),
            semantic_shallow_bytes(&values, string, &cancellation).unwrap()
        );
        assert_eq!(
            symbol_shallow_bytes("label".len()).unwrap(),
            semantic_shallow_bytes(&values, symbol, &cancellation).unwrap()
        );
        assert_eq!(
            integer_shallow_bytes(&StaticInt::Small(7)).unwrap(),
            semantic_shallow_bytes(&values, small_integer, &cancellation).unwrap()
        );
        assert_eq!(
            bigint_shallow_bytes(&BigInt::from(7)).unwrap(),
            semantic_shallow_bytes(&values, small_integer, &cancellation).unwrap()
        );
        let StaticValueData::Int(large_integer_data) = values.get(large_integer).unwrap() else {
            unreachable!()
        };
        assert_eq!(
            integer_shallow_bytes(large_integer_data).unwrap(),
            semantic_shallow_bytes(&values, large_integer, &cancellation).unwrap()
        );
        let StaticInt::Large(large_integer_data) = large_integer_data else {
            unreachable!()
        };
        assert_eq!(
            bigint_shallow_bytes(large_integer_data).unwrap(),
            semantic_shallow_bytes(&values, large_integer, &cancellation).unwrap()
        );
    }

    #[test]
    fn tuple_counts_child_slots_without_following_child_values() {
        let mut values = StaticValueStore::new();
        let child = values.intern_string("x".repeat(4096));
        let tuple = values.intern_tuple(vec![child]).unwrap();

        assert_eq!(semantic_shallow_scan_fuel(&values, tuple).unwrap(), 0);
        assert_eq!(tuple_shallow_bytes(1).unwrap(), NODE_BYTES + REFERENCE_BYTES);
        assert_eq!(
            semantic_shallow_bytes(&values, tuple, &CancellationToken::new()).unwrap(),
            tuple_shallow_bytes(1).unwrap()
        );
    }

    #[test]
    fn sequence_data_and_variant_preconstruction_sizes_match_stored_shapes() {
        use crate::identity::{DataComponentId, DataConstructorId, DeclarationId, ModuleId, VariantFieldId, VariantId};
        use crate::static_value::StaticSequenceFamily;
        use crate::types::id::TypeId;
        use telos_common::selector::Selector;

        let mut values = StaticValueStore::new();
        let child = values.intern_unit();
        let sequence = values
            .intern_sequence_reconstructed(StaticSequenceFamily::Array, TypeId(0), vec![child, child])
            .unwrap();
        assert_eq!(
            sequence_shallow_bytes(2).unwrap(),
            semantic_shallow_bytes(&values, sequence, &CancellationToken::new()).unwrap()
        );

        let data_owner = DeclarationId::new(ModuleId::universe_root(), "CostData".into());
        let data = values
            .intern_data_reconstructed(
                data_owner.clone(),
                DataConstructorId::new(data_owner.clone()),
                TypeId(0),
                vec![(DataComponentId::new(data_owner, 0), child)],
            )
            .unwrap();
        assert_eq!(
            data_shallow_bytes(1).unwrap(),
            semantic_shallow_bytes(&values, data, &CancellationToken::new()).unwrap()
        );

        let variant_owner = DeclarationId::new(ModuleId::universe_root(), "CostVariant".into());
        let variant_id = VariantId::new(variant_owner, Selector::getter("Some").unwrap());
        let variant = values
            .intern_variant_reconstructed(variant_id.clone(), TypeId(0), vec![(VariantFieldId::new(variant_id, 0), child)])
            .unwrap();
        assert_eq!(
            variant_shallow_bytes(1).unwrap(),
            semantic_shallow_bytes(&values, variant, &CancellationToken::new()).unwrap()
        );
    }

    #[test]
    fn record_scans_direct_keys_and_includes_key_payloads() {
        let mut values = StaticValueStore::new();
        let value = values.intern_bool(true);
        let large_integer_key = StaticInt::new(BigInt::from(1_u8) << 64);
        let fields = vec![
            (FieldKey::string("key"), value),
            (FieldKey::symbol("label"), value),
            (FieldKey::int(large_integer_key), value),
            (FieldKey::bool(true), value),
        ];
        let predicted = record_shallow_bytes(fields.iter().map(|(key, _)| key), &CancellationToken::new()).unwrap();
        let record = values.intern_record(fields).unwrap();

        assert_eq!(semantic_shallow_scan_fuel(&values, record).unwrap(), 4);
        assert_eq!(record_shallow_scan_fuel(4).unwrap(), 4);
        let expected = NODE_BYTES + 4 * STRUCTURAL_ENTRY_BYTES + 3 + 5 + (1 + 2 * 8);
        assert_eq!(predicted, expected);
        assert_eq!(semantic_shallow_bytes(&values, record, &CancellationToken::new()).unwrap(), expected);
    }

    #[test]
    fn pack_size_accounts_for_full_backing_and_labels_even_for_a_slice() {
        let mut values = StaticValueStore::new();
        let a = values.intern_string("a");
        let b = values.intern_string("b".repeat(1024));
        let first_label = values.intern_symbol_id("tag");
        let second_label = values.intern_symbol_id("detail");
        let predicted = pack_shallow_bytes(
            2,
            ["tag", "detail"].into_iter().map(|label| Ok::<usize, StaticValueStoreError>(label.len())),
            &CancellationToken::new(),
        )
        .unwrap();
        let pack = values.intern_pack(vec![a, b], vec![(first_label, a), (second_label, b)]).unwrap();
        let sliced = values.intern_pack_slice(pack, 1, 1, 1, 1).unwrap();
        let cancellation = CancellationToken::new();
        let expected =
            NODE_BYTES + PACK_VIEW_BYTES + PACK_BACKING_BYTES + 2 * REFERENCE_BYTES + 2 * STRUCTURAL_ENTRY_BYTES + "tag".len() as u64 + "detail".len() as u64;

        assert_eq!(semantic_shallow_scan_fuel(&values, pack).unwrap(), 2);
        assert_eq!(pack_shallow_scan_fuel(2).unwrap(), 2);
        assert_eq!(predicted, expected);
        assert_eq!(semantic_shallow_bytes(&values, pack, &cancellation).unwrap(), expected);
        assert_eq!(semantic_shallow_scan_fuel(&values, sliced).unwrap(), 2);
        assert_eq!(semantic_shallow_bytes(&values, sliced, &cancellation).unwrap(), expected);
    }

    #[test]
    fn interned_reuse_does_not_change_the_logical_charge() {
        let mut values = StaticValueStore::new();
        let child = values.intern_string("same");
        let cold = values.intern_tuple(vec![child]).unwrap();
        let cold_size = semantic_shallow_bytes(&values, cold, &CancellationToken::new()).unwrap();
        let warm = values.intern_tuple(vec![child]).unwrap();

        assert_eq!(cold, warm);
        assert_eq!(semantic_shallow_bytes(&values, warm, &CancellationToken::new()).unwrap(), cold_size);
    }

    #[test]
    fn long_key_and_label_scans_observe_cancellation() {
        let mut values = StaticValueStore::new();
        let field_value = values.intern_unit();
        let fields = (0..512).map(|index| (FieldKey::string(format!("key-{index}")), field_value)).collect();
        let record = values.intern_record(fields).unwrap();
        assert_eq!(semantic_shallow_scan_fuel(&values, record).unwrap(), 512);

        let cancellation = CancellationToken::new();
        cancellation.cancel();
        assert_eq!(semantic_shallow_bytes(&values, record, &cancellation), Err(StaticValueCostError::Cancelled),);

        let keys = (0..512).map(|index| FieldKey::string(format!("key-{index}"))).collect::<Vec<_>>();
        assert_eq!(record_shallow_bytes(keys.iter(), &cancellation), Err(StaticValueCostError::Cancelled));
        assert_eq!(
            pack_shallow_bytes(0, (0..512).map(|_| Ok::<usize, StaticValueStoreError>(1)), &cancellation,),
            Err(StaticValueCostError::Cancelled)
        );
    }

    #[test]
    fn logical_size_arithmetic_reports_overflow_instead_of_saturating() {
        assert_eq!(add(u64::MAX, 1), Err(StaticValueCostError::Overflow));
        assert_eq!(multiply(u64::MAX, 2), Err(StaticValueCostError::Overflow));
        assert_eq!(logical_count(3), Ok(3));
        assert_eq!(tuple_shallow_bytes(usize::MAX), Err(StaticValueCostError::Overflow));
    }
}
