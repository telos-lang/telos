//! Deterministic `Int` kernels shared by the static evaluator and the runtime.
//!
//! Both the `const native` static implementations and the VM primitives call
//! these functions, so static and runtime results agree by construction
//! (`SE-CONST-AGREEMENT`). Only arbitrary-precision exact operations live
//! here; host-dependent behavior never does.

use num_bigint::BigInt;
use num_integer::Integer;
use std::cmp::Ordering;

/// Default maximum `Int` bit length admitted by the language numeric policy.
pub const DEFAULT_MAX_INTEGER_BITS: usize = 8_388_608;

/// A failure of an exact integer kernel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntKernelError {
    /// The divisor of a division or remainder was zero.
    DivideByZero,
    /// A result exceeded the configured integer bit limit.
    BitLimit,
}

/// Number of significant bits of `value`; zero has zero bits.
pub fn integer_bits(value: &BigInt) -> usize {
    if value.bits() == 0 { 0 } else { value.bits() as usize }
}

/// Rejects a result whose bit length exceeds `limit`.
pub fn check_bit_limit(value: &BigInt, limit: usize) -> Result<(), IntKernelError> {
    if integer_bits(value) > limit { Err(IntKernelError::BitLimit) } else { Ok(()) }
}

/// Exact sum within the bit limit.
pub fn add(left: &BigInt, right: &BigInt, limit: usize) -> Result<BigInt, IntKernelError> {
    let result = left + right;
    check_bit_limit(&result, limit)?;
    Ok(result)
}

/// Exact difference within the bit limit.
pub fn subtract(left: &BigInt, right: &BigInt, limit: usize) -> Result<BigInt, IntKernelError> {
    let result = left - right;
    check_bit_limit(&result, limit)?;
    Ok(result)
}

/// Exact product within the bit limit.
pub fn multiply(left: &BigInt, right: &BigInt, limit: usize) -> Result<BigInt, IntKernelError> {
    let result = left * right;
    check_bit_limit(&result, limit)?;
    Ok(result)
}

/// Exact negation within the bit limit.
pub fn negate(value: &BigInt, limit: usize) -> Result<BigInt, IntKernelError> {
    let result = -value;
    check_bit_limit(&result, limit)?;
    Ok(result)
}

/// Floor quotient and remainder (`~/` and `%`): the remainder takes the
/// divisor's sign, so `quotient * divisor + remainder == dividend`.
pub fn floor_divide_remainder(dividend: &BigInt, divisor: &BigInt, limit: usize) -> Result<(BigInt, BigInt), IntKernelError> {
    if divisor.bits() == 0 {
        return Err(IntKernelError::DivideByZero);
    }
    let (quotient, remainder) = dividend.div_mod_floor(divisor);
    check_bit_limit(&quotient, limit)?;
    check_bit_limit(&remainder, limit)?;
    Ok((quotient, remainder))
}

/// Total order of two exact integers.
pub fn compare(left: &BigInt, right: &BigInt) -> Ordering {
    left.cmp(right)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int(value: i64) -> BigInt {
        BigInt::from(value)
    }

    #[test]
    fn floor_division_follows_the_divisor_sign() {
        let limit = DEFAULT_MAX_INTEGER_BITS;
        assert_eq!(floor_divide_remainder(&int(-7), &int(2), limit), Ok((int(-4), int(1))));
        assert_eq!(floor_divide_remainder(&int(7), &int(-2), limit), Ok((int(-4), int(-1))));
        assert_eq!(floor_divide_remainder(&int(-7), &int(-2), limit), Ok((int(3), int(-1))));
        assert_eq!(floor_divide_remainder(&int(7), &int(0), limit), Err(IntKernelError::DivideByZero));
    }

    #[test]
    fn results_beyond_the_bit_limit_are_rejected() {
        assert_eq!(multiply(&int(1 << 20), &int(1 << 20), 40), Err(IntKernelError::BitLimit));
        assert_eq!(add(&int(3), &int(4), 3), Ok(int(7)));
    }
}
