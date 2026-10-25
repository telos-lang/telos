//! Deterministic generators, typed distributions, and OS-backed secure random bytes.
//!
//! Provides the [`Generator`] trait, the reproducible [`Xoshiro256PlusPlus`] PRNG,
//! sampling distributions ([`Distribution`], [`UniformInt`], [`Bernoulli`]),
//! and operating system entropy via [`SecureRandom`].

from .generator import Generator
from .xoshiro256pp import Xoshiro256PlusPlus
from .distribution import Distribution
from .uniform_int import UniformInt
from .bernoulli import Bernoulli
from .secure import SecureRandom, EntropyError

export Generator, Xoshiro256PlusPlus, Distribution, UniformInt, Bernoulli, SecureRandom, EntropyError
