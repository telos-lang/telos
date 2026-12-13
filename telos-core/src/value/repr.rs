//! 16-byte explicit tagged representation for [`Value`].
//!
//! Realizes the 16-byte Value representation specification.
//! Value is exactly two 64-bit words:
//! - payload: u64
//! - meta: u64 (bits 0..=7: tag, bits 8..=39: Some depth, bits 40..=63: reserved)

use crate::heap::ObjRef;
use crate::interner::Symbol;
use std::hash::{Hash, Hasher};

const TAG_MASK: u64 = 0xff;
const DEPTH_SHIFT: u32 = 8;
const DEPTH_MASK: u64 = 0xffff_ffffu64 << DEPTH_SHIFT;
const RAW_TAG_AND_DEPTH_MASK: u64 = TAG_MASK | DEPTH_MASK;
const INT_META: u64 = ValueTag::Int as u64;
const FLOAT_META: u64 = ValueTag::Float as u64;
const BOOL_META: u64 = ValueTag::Bool as u64;
const CHAR_META: u64 = ValueTag::Char as u64;
pub(crate) const SPEC_SHIFT: u32 = 40;
pub(crate) const SPEC_MASK: u64 = 0x00ff_ffffu64 << SPEC_SHIFT;
const RESERVED_MASK: u64 = !(TAG_MASK | DEPTH_MASK | SPEC_MASK);

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) enum ValueTag {
    Nil = 0,
    Unit = 1,
    Bool = 2,
    Int = 3,
    Float = 4,
    Symbol = 5,
    Obj = 6,
    None = 7,
    AdtSingleton = 8,
    DataSingleton = 9,
    EmptyRecord = 10,
    UninitializedBinding = 11,
    EmptyPack = 12,
    Char = 13,
    Existential = 14,
}

impl ValueTag {
    #[inline]
    const fn from_u8(tag: u8) -> Self {
        match tag {
            0 => Self::Nil,
            1 => Self::Unit,
            2 => Self::Bool,
            3 => Self::Int,
            4 => Self::Float,
            5 => Self::Symbol,
            6 => Self::Obj,
            7 => Self::None,
            8 => Self::AdtSingleton,
            9 => Self::DataSingleton,
            10 => Self::EmptyRecord,
            11 => Self::UninitializedBinding,
            12 => Self::EmptyPack,
            13 => Self::Char,
            14 => Self::Existential,
            _ => panic!("invalid ValueTag"),
        }
    }
}

/// A uniform 16-byte Telos value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    payload: u64,
    meta: u64,
}

impl Value {
    #[inline]
    pub const fn nil() -> Self {
        Self {
            payload: 0,
            meta: ValueTag::Nil as u64,
        }
    }

    #[inline]
    pub const fn unit() -> Self {
        Self {
            payload: 0,
            meta: ValueTag::Unit as u64,
        }
    }

    #[inline]
    pub const fn empty_record() -> Self {
        Self {
            payload: 0,
            meta: ValueTag::EmptyRecord as u64,
        }
    }

    #[inline]
    pub const fn empty_pack() -> Self {
        Self {
            payload: 0,
            meta: ValueTag::EmptyPack as u64,
        }
    }

    #[inline]
    pub const fn bool(value: bool) -> Self {
        Self {
            payload: if value { 1 } else { 0 },
            meta: ValueTag::Bool as u64,
        }
    }

    #[inline]
    pub const fn int(value: i64) -> Self {
        Self {
            payload: value as u64,
            meta: ValueTag::Int as u64,
        }
    }

    /// Creates an immediate Unicode scalar value.
    #[inline]
    pub const fn char(value: char) -> Self {
        Self {
            payload: value as u32 as u64,
            meta: ValueTag::Char as u64,
        }
    }

    #[inline]
    pub const fn float(value: f64) -> Self {
        Self {
            payload: value.to_bits(),
            meta: ValueTag::Float as u64,
        }
    }

    #[inline]
    pub const fn symbol(value: Symbol) -> Self {
        Self {
            payload: value.0 as u64,
            meta: ValueTag::Symbol as u64,
        }
    }

    #[inline]
    pub fn obj(value: ObjRef) -> Self {
        Self {
            payload: value.to_opaque_u64(),
            meta: ValueTag::Obj as u64,
        }
    }

    #[inline]
    pub const fn none() -> Self {
        Self {
            payload: 0,
            meta: ValueTag::None as u64,
        }
    }

    #[inline]
    pub const fn none_with_specialization(specialization: crate::adt::RuntimeSumSpecializationId) -> Self {
        Self {
            payload: (specialization.0 as u64) + 1,
            meta: ValueTag::None as u64,
        }
    }

    #[inline]
    pub fn none_specialization(self) -> Option<crate::adt::RuntimeSumSpecializationId> {
        if self.is_none() && self.payload != 0 {
            Some(crate::adt::RuntimeSumSpecializationId((self.payload - 1) as u32))
        } else {
            None
        }
    }

    #[inline]
    pub const fn uninitialized_binding() -> Self {
        Self {
            payload: 0,
            meta: ValueTag::UninitializedBinding as u64,
        }
    }

    #[inline]
    pub const fn adt_singleton(variant: crate::adt::RuntimeVariantId) -> Self {
        Self {
            payload: variant.0 as u64,
            meta: ValueTag::AdtSingleton as u64,
        }
    }

    #[inline]
    pub const fn adt_singleton_with_specialization(variant: crate::adt::RuntimeVariantId, specialization: crate::adt::RuntimeSumSpecializationId) -> Self {
        Self {
            payload: (variant.0 as u64) | (((specialization.0 as u64) + 1) << 32),
            meta: ValueTag::AdtSingleton as u64,
        }
    }

    #[inline]
    pub fn is_adt_singleton(self) -> bool {
        self.tag() == ValueTag::AdtSingleton && self.some_depth_raw() == 0
    }

    #[inline]
    pub fn as_adt_singleton(self) -> Option<crate::adt::RuntimeVariantId> {
        if self.is_adt_singleton() {
            Some(crate::adt::RuntimeVariantId(self.payload as u32))
        } else {
            None
        }
    }

    #[inline]
    pub fn adt_singleton_specialization(self) -> Option<crate::adt::RuntimeSumSpecializationId> {
        if self.is_adt_singleton() {
            let high = (self.payload >> 32) as u32;
            if high != 0 {
                Some(crate::adt::RuntimeSumSpecializationId(high - 1))
            } else {
                None
            }
        } else {
            None
        }
    }

    #[inline]
    pub const fn data_singleton(descriptor: crate::data::RuntimeDataDescriptorId) -> Self {
        Self {
            payload: descriptor.0 as u64,
            meta: ValueTag::DataSingleton as u64,
        }
    }

    #[inline]
    pub fn is_data_singleton(self) -> bool {
        self.tag() == ValueTag::DataSingleton && self.some_depth_raw() == 0
    }

    #[inline]
    pub fn as_data_singleton(self) -> Option<crate::data::RuntimeDataDescriptorId> {
        if self.is_data_singleton() {
            Some(crate::data::RuntimeDataDescriptorId(self.payload as u32))
        } else {
            None
        }
    }

    // `RESERVED_MASK` is currently zero: `SPEC_MASK` covers bits 40..=63, so the
    // reserved-bit assert is constant-true. It stays so it bites if the layout
    // ever leaves bits reserved.
    #[allow(clippy::bad_bit_mask)]
    #[inline]
    pub(crate) const fn from_raw_words(payload: u64, meta: u64) -> Self {
        debug_assert!(meta & RESERVED_MASK == 0, "from_raw_words: reserved bits must be zero");
        Self { payload, meta }
    }

    #[inline]
    pub(crate) const fn raw_words(self) -> (u64, u64) {
        (self.payload, self.meta)
    }

    #[inline]
    pub(crate) fn tag(self) -> ValueTag {
        ValueTag::from_u8((self.meta & TAG_MASK) as u8)
    }

    #[inline]
    pub(crate) fn some_depth_raw(self) -> u32 {
        ((self.meta & DEPTH_MASK) >> DEPTH_SHIFT) as u32
    }

    // See `from_raw_words`: the reserved-bit assert is constant-true while
    // `RESERVED_MASK` is zero.
    #[allow(clippy::bad_bit_mask)]
    #[inline]
    pub(crate) fn with_some_depth(self, depth: u32) -> Self {
        let meta = (self.meta & !DEPTH_MASK) | ((depth as u64) << DEPTH_SHIFT);
        debug_assert!(meta & RESERVED_MASK == 0, "with_some_depth: reserved bits must be zero after depth write");
        Self { payload: self.payload, meta }
    }

    #[inline]
    pub(crate) fn without_some_wrappers(self) -> Self {
        let meta = self.meta & !(DEPTH_MASK | SPEC_MASK);
        Self { payload: self.payload, meta }
    }

    #[inline]
    pub(crate) fn with_some_specialization(self, specialization: crate::adt::RuntimeSumSpecializationId) -> Self {
        let spec_bits = (((specialization.0 as u64) + 1) & 0x00ff_ffff) << SPEC_SHIFT;
        let meta = (self.meta & !SPEC_MASK) | spec_bits;
        Self { payload: self.payload, meta }
    }

    #[inline]
    pub(crate) fn some_specialization(self) -> Option<crate::adt::RuntimeSumSpecializationId> {
        if self.is_some() {
            let spec_bits = ((self.meta & SPEC_MASK) >> SPEC_SHIFT) as u32;
            if spec_bits != 0 {
                Some(crate::adt::RuntimeSumSpecializationId(spec_bits - 1))
            } else {
                None
            }
        } else {
            None
        }
    }

    #[inline]
    pub fn existential(carrier: ObjRef) -> Self {
        Self {
            payload: carrier.to_opaque_u64(),
            meta: ValueTag::Existential as u64,
        }
    }

    #[inline]
    pub fn is_existential(self) -> bool {
        self.tag() == ValueTag::Existential && self.some_depth_raw() == 0
    }

    #[inline]
    pub fn as_existential(self) -> Option<ObjRef> {
        if self.is_existential() {
            Some(ObjRef::from_opaque_u64(self.payload))
        } else {
            None
        }
    }

    #[inline]
    pub fn is_nil(self) -> bool {
        self.tag() == ValueTag::Nil && self.some_depth_raw() == 0
    }

    #[inline]
    pub fn is_unit(self) -> bool {
        self.tag() == ValueTag::Unit && self.some_depth_raw() == 0
    }

    #[inline]
    pub fn is_empty_record(self) -> bool {
        self.tag() == ValueTag::EmptyRecord && self.some_depth_raw() == 0
    }

    #[inline]
    pub fn is_empty_pack(self) -> bool {
        self.tag() == ValueTag::EmptyPack && self.some_depth_raw() == 0
    }

    #[inline]
    pub fn is_bool(self) -> bool {
        self.tag() == ValueTag::Bool && self.some_depth_raw() == 0
    }

    #[inline]
    pub fn is_int(self) -> bool {
        self.tag() == ValueTag::Int && self.some_depth_raw() == 0
    }

    /// Returns whether this value is an unwrapped immediate `Char`.
    #[inline]
    pub fn is_char(self) -> bool {
        self.tag() == ValueTag::Char && self.some_depth_raw() == 0
    }

    #[inline]
    pub fn is_float(self) -> bool {
        self.tag() == ValueTag::Float && self.some_depth_raw() == 0
    }

    #[inline]
    pub fn is_symbol(self) -> bool {
        self.tag() == ValueTag::Symbol && self.some_depth_raw() == 0
    }

    #[inline]
    pub fn is_obj(self) -> bool {
        self.tag() == ValueTag::Obj && self.some_depth_raw() == 0
    }

    #[inline]
    pub fn is_uninitialized_binding(self) -> bool {
        self.tag() == ValueTag::UninitializedBinding && self.some_depth_raw() == 0
    }

    #[inline]
    pub fn as_bool(self) -> Option<bool> {
        if self.is_bool() { Some(self.payload != 0) } else { None }
    }

    #[inline]
    pub fn as_int(self) -> Option<i64> {
        if self.is_int() { Some(self.payload as i64) } else { None }
    }

    /// Returns the Unicode scalar carried by this immediate `Char`.
    #[inline]
    pub fn as_char(self) -> Option<char> {
        if self.is_char() && self.payload <= u32::MAX as u64 {
            char::from_u32(self.payload as u32)
        } else {
            None
        }
    }

    #[inline]
    pub fn as_float(self) -> Option<f64> {
        if self.is_float() { Some(f64::from_bits(self.payload)) } else { None }
    }

    #[inline]
    pub fn as_obj(&self) -> Option<ObjRef> {
        if self.is_obj() { Some(ObjRef::from_opaque_u64(self.payload)) } else { None }
    }

    #[inline]
    pub(crate) fn symbol_value(self) -> Option<Symbol> {
        if self.is_symbol() { Some(Symbol(self.payload as u32)) } else { None }
    }

    #[inline]
    pub fn as_symbol(&self) -> Result<Symbol, String> {
        self.symbol_value().ok_or_else(|| "Type Error: Expected a Symbol.".to_string())
    }

    #[inline]
    pub fn gc_obj_ref(&self) -> Option<ObjRef> {
        if self.tag() == ValueTag::Obj || self.tag() == ValueTag::Existential {
            Some(ObjRef::from_opaque_u64(self.payload))
        } else {
            None
        }
    }

    /// Compares both representation words exactly. Used by `===`, whose
    /// contract deliberately does not apply `==`'s numeric coercions or heap
    /// content equivalence.
    #[inline]
    pub(crate) fn same_bits(self, other: Self) -> bool {
        self.payload == other.payload && self.meta == other.meta
    }

    /// Combined raw representation guard for a pair of unwrapped immediate `Int`
    /// values (`opt.bytecode.bytecode-and-vm-execution`). Rejects `Some(Int)`, `LargeInt` (`Obj`), `Existential`,
    /// and every other tag with one combined metadata test and zero `Value::class()`
    /// calls.
    #[allow(dead_code)]
    #[inline]
    pub(crate) fn as_raw_int_pair(lhs: Value, rhs: Value) -> Option<(i64, i64)> {
        if (((lhs.meta ^ INT_META) | (rhs.meta ^ INT_META)) & RAW_TAG_AND_DEPTH_MASK) == 0 {
            Some((lhs.payload as i64, rhs.payload as i64))
        } else {
            None
        }
    }

    /// Combined raw representation guard for a pair of unwrapped immediate
    /// `Float` values (`opt.bytecode.bytecode-and-vm-execution`). Rejects `Some(Float)`, `Existential`, and all
    /// non-`Float` tags with one combined metadata test and zero `Value::class()`
    /// calls.
    #[allow(dead_code)]
    #[inline]
    pub(crate) fn as_raw_float_pair(lhs: Value, rhs: Value) -> Option<(f64, f64)> {
        if (((lhs.meta ^ FLOAT_META) | (rhs.meta ^ FLOAT_META)) & RAW_TAG_AND_DEPTH_MASK) == 0 {
            Some((f64::from_bits(lhs.payload), f64::from_bits(rhs.payload)))
        } else {
            None
        }
    }

    /// Raw representation guard for an unwrapped immediate `Float` (`depth == 0`)
    /// without consulting `Value::class()`.
    #[allow(dead_code)]
    #[inline]
    pub(crate) fn as_raw_float(self) -> Option<f64> {
        if (self.meta & RAW_TAG_AND_DEPTH_MASK) == FLOAT_META {
            Some(f64::from_bits(self.payload))
        } else {
            None
        }
    }

    /// Raw representation guard for an unwrapped immediate `Bool` (`depth == 0`)
    /// without consulting `Value::class()`.
    #[allow(dead_code)]
    #[inline]
    pub(crate) fn as_raw_bool(self) -> Option<bool> {
        if (self.meta & RAW_TAG_AND_DEPTH_MASK) == BOOL_META {
            Some(self.payload != 0)
        } else {
            None
        }
    }

    /// Raw representation guard for an unwrapped immediate `Char` (`depth == 0`)
    /// without consulting `Value::class()`.
    #[allow(dead_code)]
    #[inline]
    pub(crate) fn as_raw_char(self) -> Option<char> {
        if (self.meta & RAW_TAG_AND_DEPTH_MASK) == CHAR_META && self.payload <= u32::MAX as u64 {
            char::from_u32(self.payload as u32)
        } else {
            None
        }
    }

    /// Unchecked raw `Int` extraction for formally admitted `Guaranteed`
    /// runtime-intrinsic sites (`opt.proof.guaranteed-representation-proofs`).
    #[allow(dead_code)]
    #[inline]
    pub(crate) fn as_raw_int_unchecked(self) -> i64 {
        debug_assert!(
            (self.meta & RAW_TAG_AND_DEPTH_MASK) == INT_META,
            "as_raw_int_unchecked requires raw unwrapped Int value"
        );
        self.payload as i64
    }

    /// Unchecked raw `Float` extraction for formally admitted `Guaranteed`
    /// runtime-intrinsic sites (`opt.proof.guaranteed-representation-proofs`).
    #[allow(dead_code)]
    #[inline]
    pub(crate) fn as_raw_float_unchecked(self) -> f64 {
        debug_assert!(
            (self.meta & RAW_TAG_AND_DEPTH_MASK) == FLOAT_META,
            "as_raw_float_unchecked requires raw unwrapped Float value"
        );
        f64::from_bits(self.payload)
    }

    /// Unchecked raw `Bool` extraction for formally admitted `Guaranteed`
    /// runtime-intrinsic sites (`opt.proof.guaranteed-representation-proofs`).
    #[allow(dead_code)]
    #[inline]
    pub(crate) fn as_raw_bool_unchecked(self) -> bool {
        debug_assert!(
            (self.meta & RAW_TAG_AND_DEPTH_MASK) == BOOL_META,
            "as_raw_bool_unchecked requires raw unwrapped Bool value"
        );
        self.payload != 0
    }

    /// Unchecked raw `Char` extraction for formally admitted `Guaranteed`
    /// runtime-intrinsic sites (`opt.proof.guaranteed-representation-proofs`).
    #[allow(dead_code)]
    #[inline]
    pub(crate) fn as_raw_char_unchecked(self) -> char {
        debug_assert!(
            (self.meta & RAW_TAG_AND_DEPTH_MASK) == CHAR_META && self.payload <= u32::MAX as u64 && char::from_u32(self.payload as u32).is_some(),
            "as_raw_char_unchecked requires raw unwrapped Char value"
        );
        char::from_u32(self.payload as u32).expect("guaranteed raw Char payload must be a valid Unicode scalar")
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        if self.tag() != other.tag() || self.some_depth_raw() != other.some_depth_raw() {
            return false;
        }

        match self.tag() {
            ValueTag::Nil | ValueTag::Unit | ValueTag::EmptyRecord | ValueTag::EmptyPack | ValueTag::None => true,
            ValueTag::Bool => (self.payload != 0) == (other.payload != 0),
            ValueTag::Int => (self.payload as i64) == (other.payload as i64),
            ValueTag::Char => (self.payload as u32) == (other.payload as u32),
            ValueTag::Float => {
                let f1 = f64::from_bits(self.payload);
                let f2 = f64::from_bits(other.payload);
                f1 == f2
            }
            ValueTag::Symbol => (self.payload as u32) == (other.payload as u32),
            ValueTag::Obj | ValueTag::Existential => self.payload == other.payload,
            ValueTag::AdtSingleton | ValueTag::DataSingleton => (self.payload as u32) == (other.payload as u32),
            ValueTag::UninitializedBinding => {
                debug_assert!(false, "uninitialized binding reached Value::eq");
                false
            }
        }
    }
}

impl Eq for Value {}

impl Hash for Value {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.tag().hash(state);
        self.some_depth_raw().hash(state);

        match self.tag() {
            ValueTag::Nil | ValueTag::Unit | ValueTag::EmptyRecord | ValueTag::EmptyPack | ValueTag::None => {}
            ValueTag::Bool => (self.payload != 0).hash(state),
            ValueTag::Int => (self.payload as i64).hash(state),
            ValueTag::Char => (self.payload as u32).hash(state),
            ValueTag::Float => {
                let f = f64::from_bits(self.payload);
                if f == 0.0 {
                    0.0f64.to_bits().hash(state);
                } else if f.is_nan() {
                    f64::NAN.to_bits().hash(state);
                } else {
                    self.payload.hash(state);
                }
            }
            ValueTag::Symbol => (self.payload as u32).hash(state),
            ValueTag::Obj | ValueTag::Existential => self.payload.hash(state),
            ValueTag::AdtSingleton | ValueTag::DataSingleton => (self.payload as u32).hash(state),
            ValueTag::UninitializedBinding => {
                debug_assert!(false, "uninitialized binding reached Value::hash");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_type_meta::stable_hash::StableHasher;

    fn calculate_hash<T: Hash>(t: &T) -> u64 {
        let mut s = StableHasher::new();
        t.hash(&mut s);
        s.finish()
    }

    #[test]
    fn value_is_exactly_sixteen_bytes() {
        assert_eq!(std::mem::size_of::<Value>(), 16);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn value_has_eight_byte_alignment_on_64_bit_targets() {
        assert_eq!(std::mem::align_of::<Value>(), 8);
    }

    #[test]
    fn scalar_round_trips() {
        // i64
        for n in [i64::MIN, -1, 0, 1, i64::MAX] {
            let v = Value::int(n);
            assert!(v.is_int());
            assert_eq!(v.as_int(), Some(n));
        }

        // f64
        for f in [0.0, -0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, std::f64::consts::PI, -123.456] {
            let v = Value::float(f);
            assert!(v.is_float());
            let decoded = v.as_float().unwrap();
            assert_eq!(decoded.to_bits(), f.to_bits());
        }

        // bool
        let t = Value::bool(true);
        let f = Value::bool(false);
        assert_eq!(t.as_bool(), Some(true));
        assert_eq!(f.as_bool(), Some(false));

        // symbol
        let s1 = Value::symbol(Symbol(0));
        let s2 = Value::symbol(Symbol(1_000_000));
        assert_eq!(s1.symbol_value(), Some(Symbol(0)));
        assert_eq!(s2.symbol_value(), Some(Symbol(1_000_000)));

        // unit
        let u = Value::unit();
        assert!(u.is_unit());

        // none
        let none = Value::none();
        assert!(none.is_none());

        // nil
        let nil = Value::nil();
        assert!(nil.is_nil());
    }

    #[test]
    fn partial_eq_and_hash_consistency() {
        let p_zero = Value::float(0.0);
        let n_zero = Value::float(-0.0);
        assert_eq!(p_zero, n_zero);
        assert_eq!(calculate_hash(&p_zero), calculate_hash(&n_zero));

        let nan1 = Value::float(f64::NAN);
        let nan2 = Value::float(f64::NAN);
        assert_ne!(nan1, nan2);

        let i1 = Value::int(1);
        let f1 = Value::float(1.0);
        assert_ne!(i1, f1);
    }

    #[test]
    fn empty_record_immediate_identity_is_stable_and_distinct_from_unit() {
        let empty_record = Value::empty_record();
        let another_empty_record = Value::empty_record();
        let unit = Value::unit();

        assert!(empty_record.is_empty_record());
        assert!(!empty_record.is_unit());
        assert_eq!(empty_record, another_empty_record);
        assert_eq!(calculate_hash(&empty_record), calculate_hash(&another_empty_record));
        assert!(empty_record.same_bits(another_empty_record));

        assert_ne!(unit, empty_record);
        assert!(!unit.same_bits(empty_record));
        assert_eq!(empty_record.gc_obj_ref(), None);
    }

    #[test]
    fn arbitrary_nan_bit_patterns_round_trip() {
        // IEEE 754 allows many distinct NaN encodings; all must survive the
        // payload round-trip. Two distinct NaN payloads are unequal by
        // IEEE semantics and thus by Value::PartialEq.
        let nan_a = f64::from_bits(0x7ff8_0000_0000_0001u64); // quiet NaN, payload 1
        let nan_b = f64::from_bits(0x7ff4_0000_0000_0001u64); // signaling NaN-ish
        let va = Value::float(nan_a);
        let vb = Value::float(nan_b);
        assert!(va.is_float());
        assert!(vb.is_float());
        assert_eq!(va.as_float().unwrap().to_bits(), nan_a.to_bits());
        assert_eq!(vb.as_float().unwrap().to_bits(), nan_b.to_bits());
        // Two distinct NaN payloads are not PartialEq-equal
        assert_ne!(va, vb);
    }

    #[test]
    fn option_depth_boundary_255() {
        let base = Value::int(42);
        let wrapped = base.with_some_depth(255);
        assert_eq!(wrapped.some_depth_raw(), 255);
        assert!(wrapped.is_some());
        assert!(!wrapped.is_int());
    }

    #[test]
    fn option_depth_boundary_65535() {
        let base = Value::bool(true);
        let wrapped = base.with_some_depth(65_535);
        assert_eq!(wrapped.some_depth_raw(), 65_535);
        assert!(wrapped.is_some());
        assert!(!wrapped.is_bool());
    }

    #[test]
    fn option_depth_u32_max_saturates() {
        // with_some_depth at u32::MAX: only bits 8..=39 are stored (32 bits).
        // Verify that the stored value equals u32::MAX and no reserved bits leak.
        let base = Value::unit();
        let wrapped = base.with_some_depth(u32::MAX);
        assert_eq!(wrapped.some_depth_raw(), u32::MAX);
        assert_eq!(wrapped.meta & RESERVED_MASK, 0, "reserved bits must be zero");
    }

    #[test]
    fn option_equality_same_depth() {
        let a = Value::int(7).with_some_depth(3);
        let b = Value::int(7).with_some_depth(3);
        assert_eq!(a, b);
        assert_eq!(calculate_hash(&a), calculate_hash(&b));
    }

    #[test]
    fn option_equality_different_depth() {
        let a = Value::int(7).with_some_depth(2);
        let b = Value::int(7).with_some_depth(3);
        assert_ne!(a, b);
    }

    #[test]
    fn wrapped_scalar_rejects_plain_accessors() {
        let wrapped_int = Value::int(1).with_some_depth(1);
        assert!(!wrapped_int.is_int(), "Some(Int) must not report is_int()");
        assert!(wrapped_int.as_int().is_none(), "Some(Int) as_int must return None");
        assert!(wrapped_int.is_some());

        let wrapped_bool = Value::bool(true).with_some_depth(1);
        assert!(!wrapped_bool.is_bool());
        assert!(wrapped_bool.as_bool().is_none());
    }

    #[test]
    fn canonical_constructors_have_no_reserved_bits() {
        let values = [
            Value::nil(),
            Value::unit(),
            Value::bool(true),
            Value::bool(false),
            Value::int(0),
            Value::float(0.0),
            Value::none(),
            Value::symbol(Symbol(12345)),
        ];
        for v in &values {
            assert_eq!(v.meta & RESERVED_MASK, 0, "canonical constructor produced non-zero reserved bits: {v:?}");
        }
    }

    #[test]
    fn nil_unit_none_have_zero_payload() {
        assert_eq!(Value::nil().payload, 0);
        assert_eq!(Value::unit().payload, 0);
        assert_eq!(Value::none().payload, 0);
    }

    #[test]
    fn raw_int_pair_guard_hits_and_misses() {
        for &(a, b) in &[
            (0i64, 0i64),
            (6, 7),
            (-1, 1),
            (i64::MIN, i64::MAX),
            (i64::MAX, i64::MIN),
            (i64::MIN, i64::MIN),
            (i64::MAX, i64::MAX),
        ] {
            assert_eq!(Value::as_raw_int_pair(Value::int(a), Value::int(b)), Some((a, b)));
        }

        let raw_int = Value::int(42);
        let non_raw_ints = [
            Value::int(42).with_some_depth(1),
            Value::int(42).with_some_depth(u32::MAX),
            Value::int(42)
                .with_some_depth(1)
                .with_some_specialization(crate::adt::RuntimeSumSpecializationId(3)),
            Value::float(42.0),
            Value::obj(ObjRef::from_opaque_u64(1)),
            Value::existential(ObjRef::from_opaque_u64(2)),
            Value::none(),
            Value::bool(true),
            Value::bool(false),
            Value::char('a'),
            Value::nil(),
            Value::unit(),
            Value::symbol(Symbol(7)),
        ];

        for other in non_raw_ints {
            assert_eq!(Value::as_raw_int_pair(other, raw_int), None, "lhs {other:?} must miss raw int pair guard");
            assert_eq!(Value::as_raw_int_pair(raw_int, other), None, "rhs {other:?} must miss raw int pair guard");
            assert_eq!(
                Value::as_raw_int_pair(other, other),
                None,
                "pair ({other:?}, {other:?}) must miss raw int pair guard"
            );
        }
    }

    #[test]
    fn raw_float_pair_and_scalar_guard_hits_and_misses() {
        let nan = f64::from_bits(0x7ff8_0000_0000_0005u64);
        let floats = [
            0.0,
            -0.0,
            1.5,
            -123.456,
            f64::INFINITY,
            f64::NEG_INFINITY,
            nan,
            f64::MIN,
            f64::MAX,
            f64::MIN_POSITIVE,
            f64::from_bits(1), // smallest positive subnormal
        ];

        for &a in &floats {
            let va = Value::float(a);
            let single = va.as_raw_float().expect("raw Float must hit as_raw_float");
            assert_eq!(single.to_bits(), a.to_bits());
            for &b in &floats {
                let (la, lb) = Value::as_raw_float_pair(va, Value::float(b)).expect("raw Float pair must hit");
                assert_eq!(la.to_bits(), a.to_bits());
                assert_eq!(lb.to_bits(), b.to_bits());
            }
        }

        let raw_float = Value::float(3.5);
        let non_raw_floats = [
            Value::float(3.5).with_some_depth(1),
            Value::float(-0.0).with_some_depth(2),
            Value::int(3),
            Value::bool(true),
            Value::char('x'),
            Value::obj(ObjRef::from_opaque_u64(1)),
            Value::existential(ObjRef::from_opaque_u64(2)),
            Value::none(),
            Value::nil(),
            Value::unit(),
        ];

        for other in non_raw_floats {
            assert_eq!(other.as_raw_float(), None, "{other:?} must miss as_raw_float");
            assert_eq!(Value::as_raw_float_pair(other, raw_float), None, "lhs {other:?} must miss as_raw_float_pair");
            assert_eq!(Value::as_raw_float_pair(raw_float, other), None, "rhs {other:?} must miss as_raw_float_pair");
        }
    }

    #[test]
    fn raw_bool_and_char_guard_hits_and_misses() {
        assert_eq!(Value::bool(true).as_raw_bool(), Some(true));
        assert_eq!(Value::bool(false).as_raw_bool(), Some(false));

        for other in [
            Value::bool(true).with_some_depth(1),
            Value::bool(false).with_some_depth(2),
            Value::int(1),
            Value::float(1.0),
            Value::char('t'),
            Value::obj(ObjRef::from_opaque_u64(1)),
            Value::existential(ObjRef::from_opaque_u64(2)),
            Value::none(),
            Value::nil(),
            Value::unit(),
        ] {
            assert_eq!(other.as_raw_bool(), None, "{other:?} must miss as_raw_bool");
        }

        for ch in ['\0', 'a', 'Z', 'λ', '🦀', char::MAX] {
            assert_eq!(Value::char(ch).as_raw_char(), Some(ch));
        }

        for other in [
            Value::char('a').with_some_depth(1),
            Value::char('🦀').with_some_depth(3),
            Value::int(97),
            Value::float(97.0),
            Value::bool(true),
            Value::obj(ObjRef::from_opaque_u64(1)),
            Value::existential(ObjRef::from_opaque_u64(2)),
            Value::none(),
            Value::nil(),
            Value::from_raw_words(0xD800, CHAR_META),                  // UTF-16 surrogate
            Value::from_raw_words(u64::from(u32::MAX) + 1, CHAR_META), // exceeds u32
        ] {
            assert_eq!(other.as_raw_char(), None, "{other:?} must miss as_raw_char");
        }
    }

    #[test]
    fn raw_unchecked_extractors_round_trip_scalars() {
        for n in [i64::MIN, -1, 0, 1, i64::MAX] {
            assert_eq!(Value::int(n).as_raw_int_unchecked(), n);
        }
        for f in [0.0, -0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -42.25] {
            assert_eq!(Value::float(f).as_raw_float_unchecked().to_bits(), f.to_bits());
        }
        assert!(Value::bool(true).as_raw_bool_unchecked());
        assert!(!Value::bool(false).as_raw_bool_unchecked());
        for ch in ['\0', 'a', '🦀', char::MAX] {
            assert_eq!(Value::char(ch).as_raw_char_unchecked(), ch);
        }
    }
}
