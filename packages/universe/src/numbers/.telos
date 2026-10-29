//! Explicit numeric values and closed arithmetic capabilities.
//!
//! Exposes algebraic number structures:
//! - Rational numbers ([`Rational`])
//! - Generic complex numbers ([`Complex`])
//! - Hamilton quaternions ([`Quaternion`])
//! - Arithmetic capability traits ([`Addable`], [`Subtractable`], [`Multipliable`], [`Negatable`], [`Zero`], [`One`])
//! - Basis algebra ([`Basis`], [`I`], [`J`], [`K`])

expose .capabilities
expose .algebra
expose .complex
expose .quaternion
expose .rational
expose .float_complex

from .capabilities import Addable, Subtractable, Multipliable, Negatable, IntegerPower, Zero, One
from .algebra import I, J, K, Basis, i, j, k, BasisRealizable, RealEmbeddable
from .complex import Complex, ComplexDivision
from .quaternion import Quaternion
from .rational import Rational

export Rational, Complex, ComplexDivision, Quaternion, I, J, K, Basis, i, j, k, Addable, Subtractable, Multipliable, Negatable, IntegerPower, Zero, One, BasisRealizable, RealEmbeddable
