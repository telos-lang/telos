//! Canonical numeric Range payload and integral slice-coordinate kernel.
//!
//! A Range value is not a Tuple or a declared data product. Construction
//! retains numeric representation and omitted endpoints independently of
//! whether those numbers can later be used as slice coordinates.

use crate::budgeted::{BudgetDecode, DecodeError, Decoder};
use crate::scalar::StaticInt;
use num_bigint::{BigInt, Sign};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Exact representation of one supported numeric Range endpoint.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum StaticRangeBound {
    Int(StaticInt),
    FloatBits(u64),
}

impl StaticRangeBound {
    /// Converts a finite, integral numeric endpoint without host-width
    /// narrowing, decimal formatting or rounding. Nonintegral coordinates
    /// are rejected at slice use, not at Range construction.
    pub fn integral_coordinate(&self) -> Option<BigInt> {
        match self {
            Self::Int(value) => Some(value.to_bigint()),
            Self::FloatBits(bits) => integral_float_coordinate(*bits),
        }
    }

    /// Numeric equality, distinct from representation identity. A Float
    /// compares to an Int only through an exact integral conversion.
    pub fn numeric_eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Int(a), Self::Int(b)) => a == b,
            (Self::FloatBits(a), Self::FloatBits(b)) => f64::from_bits(*a) == f64::from_bits(*b),
            (Self::Int(int), Self::FloatBits(bits)) | (Self::FloatBits(bits), Self::Int(int)) => {
                integral_float_coordinate(*bits).is_some_and(|value| int.to_bigint() == value)
            }
        }
    }

    fn hash_numeric<H: std::hash::Hasher>(&self, state: &mut H) {
        use std::hash::Hash;
        if let Some(integer) = self.integral_coordinate() {
            0u8.hash(state);
            StaticInt::new(integer).hash(state);
        } else if let Self::FloatBits(bits) = self {
            1u8.hash(state);
            // NaN is unequal to every value; a single hash is sufficient.
            let bits = if f64::from_bits(*bits).is_nan() { f64::NAN.to_bits() } else { *bits };
            bits.hash(state);
        }
    }

    fn normalized(self) -> Self {
        match self {
            Self::Int(value) => Self::Int(value.normalized()),
            other => other,
        }
    }
}

/// Exact native Range payload, with its constructor invariant enforced.
/// Equality here is representation identity, not the language's Number
/// equality relation. Do not use it to implement Range's public `==`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticRange {
    lower: Option<StaticRangeBound>,
    upper: Option<StaticRangeBound>,
    upper_inclusive: bool,
}

#[derive(Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
struct StaticRangeWire {
    lower: Option<StaticRangeBound>,
    upper: Option<StaticRangeBound>,
    upper_inclusive: bool,
}

impl Serialize for StaticRange {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        StaticRangeWire {
            lower: self.lower.clone(),
            upper: self.upper.clone(),
            upper_inclusive: self.upper_inclusive,
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for StaticRange {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = StaticRangeWire::deserialize(deserializer)?;
        Self::try_new(wire.lower, wire.upper, wire.upper_inclusive).map_err(serde::de::Error::custom)
    }
}

impl BudgetDecode for StaticRange {
    fn decode(json: &mut Decoder<'_, '_>) -> Result<Self, DecodeError> {
        let wire = StaticRangeWire::decode(json)?;
        Self::try_new(wire.lower, wire.upper, wire.upper_inclusive).map_err(|_| DecodeError::Syntax("an inclusive Range requires an upper bound"))
    }
}

/// Distinguishes malformed construction from invalid slice coordinates.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum StaticRangeError {
    #[error("an inclusive Range requires an upper bound")]
    InclusiveWithoutUpper,
    #[error("Range lower bound must be an integer coordinate")]
    InvalidLowerCoordinate,
    #[error("Range upper bound must be an integer coordinate")]
    InvalidUpperCoordinate,
}

impl StaticRange {
    pub fn try_new(lower: Option<StaticRangeBound>, upper: Option<StaticRangeBound>, upper_inclusive: bool) -> Result<Self, StaticRangeError> {
        if upper_inclusive && upper.is_none() {
            return Err(StaticRangeError::InclusiveWithoutUpper);
        }
        Ok(Self {
            lower: lower.map(StaticRangeBound::normalized),
            upper: upper.map(StaticRangeBound::normalized),
            upper_inclusive,
        })
    }

    pub fn lower(&self) -> Option<&StaticRangeBound> {
        self.lower.as_ref()
    }

    pub fn upper(&self) -> Option<&StaticRangeBound> {
        self.upper.as_ref()
    }

    pub fn upper_inclusive(&self) -> bool {
        self.upper_inclusive
    }

    /// Range equality compares the optional numeric endpoints and inclusion.
    pub fn semantic_eq(&self, other: &Self) -> bool {
        fn eq(a: Option<&StaticRangeBound>, b: Option<&StaticRangeBound>) -> bool {
            match (a, b) {
                (None, None) => true,
                (Some(a), Some(b)) => a.numeric_eq(b),
                _ => false,
            }
        }
        self.upper_inclusive == other.upper_inclusive && eq(self.lower(), other.lower()) && eq(self.upper(), other.upper())
    }

    /// Hash coherent with semantic_eq, including mixed Int/Float coordinates.
    pub fn hash_semantic<H: std::hash::Hasher>(&self, state: &mut H) {
        use std::hash::Hash;
        self.upper_inclusive.hash(state);
        for bound in [self.lower(), self.upper()] {
            bound.is_some().hash(state);
            if let Some(bound) = bound {
                bound.hash_numeric(state);
            }
        }
    }

    /// Deterministic representation fingerprint with explicit option and
    /// numeric tags. Shared by semantic and portable identity producers.
    pub fn write_fingerprint(&self, fp: &mut crate::fingerprint::FingerprintBuilder) {
        fp.write_u8(u8::from(self.upper_inclusive));
        for bound in [self.lower(), self.upper()] {
            match bound {
                None => fp.write_u8(0),
                Some(StaticRangeBound::Int(value)) => {
                    fp.write_u8(1);
                    fp.write_bytes(&value.to_bigint().to_signed_bytes_le());
                }
                Some(StaticRangeBound::FloatBits(bits)) => {
                    fp.write_u8(2);
                    fp.write_u64(*bits);
                }
            }
        }
    }

    /// Validate both coordinates in source order, even for a zero-sized
    /// receiver or descending range. Return raw half-open bounds; callers
    /// handle descending-empty realization separately.
    pub fn raw_slice_bounds(&self, size: usize) -> Result<(usize, usize), StaticRangeError> {
        let start = match self.lower() {
            Some(bound) => normalize_integral_coordinate(&bound.integral_coordinate().ok_or(StaticRangeError::InvalidLowerCoordinate)?, size, false),
            None => 0,
        };
        let end = match self.upper() {
            Some(bound) => normalize_integral_coordinate(
                &bound.integral_coordinate().ok_or(StaticRangeError::InvalidUpperCoordinate)?,
                size,
                self.upper_inclusive,
            ),
            None => size,
        };
        Ok((start, end))
    }
}

/// Decode binary64 directly. The largest shift is bounded by the binary64
/// exponent width; a large but integral coordinate never narrows through i64.
pub fn integral_float_coordinate(bits: u64) -> Option<BigInt> {
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & ((1u64 << 52) - 1);
    if exponent == 0x7ff {
        return None;
    }
    if exponent == 0 {
        return (fraction == 0).then(|| BigInt::from(0));
    }
    let significand = fraction | (1u64 << 52);
    let shift = exponent - 1023 - 52;
    let magnitude = if shift >= 0 {
        BigInt::from(significand) << shift as usize
    } else {
        let right = (-shift) as u32;
        if right >= 64 || significand & ((1u64 << right) - 1) != 0 {
            return None;
        }
        BigInt::from(significand >> right)
    };
    Some(if bits >> 63 != 0 { -magnitude } else { magnitude })
}

/// Canonical integral Range.rawSliceBounds boundary law. The arbitrary-size
/// variant is also used by symbolic Tuple shape proofs. Size is nonnegative.
pub fn integral_boundary(coordinate: &BigInt, size: &BigInt, inclusive: bool) -> BigInt {
    debug_assert!(size.sign() != Sign::Minus);
    let extra = u8::from(inclusive);
    if coordinate.sign() == Sign::Minus {
        if coordinate < &(-size) {
            return BigInt::from(0);
        }
        size + coordinate + extra
    } else if coordinate >= size {
        size.clone()
    } else {
        (coordinate + extra).min(size.clone())
    }
}

/// Addressable boundary: convert only after clamping.
pub fn normalize_integral_coordinate(coordinate: &BigInt, size: usize, inclusive: bool) -> usize {
    usize::try_from(integral_boundary(coordinate, &BigInt::from(size), inclusive)).expect("clamped integral boundary is addressable")
}

/// Allocation-free immediate coordinate path with the same boundary law.
#[inline]
pub fn normalize_immediate_coordinate(coordinate: i64, size: usize, inclusive: bool) -> usize {
    let size = size as i128;
    let coordinate = i128::from(coordinate);
    let extra = i128::from(inclusive);
    let adjusted = if coordinate < 0 {
        if coordinate < -size {
            return 0;
        }
        size + coordinate + extra
    } else {
        coordinate + extra
    };
    adjusted.clamp(0, size) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int(value: i64) -> StaticRangeBound {
        StaticRangeBound::Int(StaticInt::Small(value))
    }

    #[test]
    fn static_range_value_retains_shape_and_representation() {
        let range = StaticRange::try_new(None, Some(int(2)), true).unwrap();
        assert_eq!(range.lower(), None);
        assert_eq!(range.upper(), Some(&int(2)));
        assert!(range.upper_inclusive());
        assert_eq!(range.raw_slice_bounds(4), Ok((0, 3)));
        assert_eq!(StaticRange::try_new(None, None, true), Err(StaticRangeError::InclusiveWithoutUpper));
        let a = StaticRange::try_new(Some(StaticRangeBound::FloatBits(0.0f64.to_bits())), None, false).unwrap();
        let b = StaticRange::try_new(Some(StaticRangeBound::FloatBits((-0.0f64).to_bits())), None, false).unwrap();
        assert_ne!(a, b);
        assert_eq!(a.raw_slice_bounds(8), b.raw_slice_bounds(8));
        assert_eq!(StaticRange::try_new(Some(int(3)), Some(int(1)), false).unwrap().raw_slice_bounds(4), Ok((3, 1)));
        assert_eq!(StaticRange::try_new(None, None, false).unwrap().raw_slice_bounds(4), Ok((0, 4)));
    }

    #[test]
    fn static_range_value_validates_both_bounds_before_empty_realization() {
        let bad = StaticRangeBound::FloatBits(0.5f64.to_bits());
        for size in [0, 1, 4] {
            let lower = StaticRange::try_new(Some(bad.clone()), Some(int(-99)), false).unwrap();
            assert_eq!(lower.raw_slice_bounds(size), Err(StaticRangeError::InvalidLowerCoordinate));
            let upper = StaticRange::try_new(Some(int(99)), Some(bad.clone()), true).unwrap();
            assert_eq!(upper.raw_slice_bounds(size), Err(StaticRangeError::InvalidUpperCoordinate));
            let both = StaticRange::try_new(Some(bad.clone()), Some(bad.clone()), true).unwrap();
            assert_eq!(both.raw_slice_bounds(size), Err(StaticRangeError::InvalidLowerCoordinate));
        }
    }

    #[test]
    fn static_range_value_exact_float_conversion_and_extreme_boundaries() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::from_bits(1), 0.5, -1.5] {
            assert_eq!(integral_float_coordinate(value.to_bits()), None, "{value:?}");
        }
        for value in [0, 1, -1, 42, -42, 1i64 << 52, i64::MIN] {
            assert_eq!(integral_float_coordinate((value as f64).to_bits()), Some(BigInt::from(value)));
        }
        let positive = integral_float_coordinate((2.0f64.powi(63)).to_bits()).unwrap();
        assert_eq!(positive, BigInt::from(1u8) << 63usize);
        let enormous = BigInt::from(1u8) << 4096usize;
        assert_eq!(normalize_integral_coordinate(&enormous, 4, true), 4);
        assert_eq!(normalize_integral_coordinate(&(-enormous), 4, true), 0);
        assert_eq!(normalize_integral_coordinate(&BigInt::from(-5), 4, true), 0);
        assert_eq!(normalize_integral_coordinate(&BigInt::from(-4), 4, true), 1);
    }

    #[test]
    fn static_range_value_numeric_equality_and_hash_are_coherent() {
        use std::hash::Hasher;
        let make = |bound| StaticRange::try_new(Some(bound), None, false).unwrap();
        let int_zero = make(int(0));
        let positive_zero = make(StaticRangeBound::FloatBits(0.0f64.to_bits()));
        let negative_zero = make(StaticRangeBound::FloatBits((-0.0f64).to_bits()));
        let hash = |range: &StaticRange| {
            let mut h = crate::stable_hash::StableHasher::new();
            range.hash_semantic(&mut h);
            h.finish()
        };
        for range in [&positive_zero, &negative_zero] {
            assert_ne!(&int_zero, range);
            assert!(int_zero.semantic_eq(range));
            assert_eq!(hash(&int_zero), hash(range));
        }
        let rounded = make(StaticRangeBound::FloatBits((2.0f64.powi(53)).to_bits()));
        assert!(rounded.semantic_eq(&make(int(1i64 << 53))));
        assert!(!rounded.semantic_eq(&make(int((1i64 << 53) + 1))));
        let nan = make(StaticRangeBound::FloatBits(f64::NAN.to_bits()));
        assert!(!nan.semantic_eq(&nan));
    }

    #[test]
    fn static_range_value_immediate_and_bigint_coordinate_parity() {
        for size in [0, 1, 4, 32, usize::MAX] {
            for coordinate in [i64::MIN, i64::MIN + 1, -33, -32, -5, -4, -1, 0, 1, 4, 32, i64::MAX] {
                for inclusive in [false, true] {
                    assert_eq!(
                        normalize_immediate_coordinate(coordinate, size, inclusive),
                        normalize_integral_coordinate(&BigInt::from(coordinate), size, inclusive)
                    );
                }
            }
        }
    }
}
