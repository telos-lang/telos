# Numeric and mathematical implementation surface

Status: **source-reviewed API inventory**, 2026-11-30 at `9c848a004`.
This inventory describes existing source declarations and bodies, not
end-to-end package acceptance or a new numeric promotion contract.

## Foundational numeric and algebraic values

`packages/universe/src/numeric/.telos` exports Rational, Complex,
ComplexDivision, Quaternion, I/J/K, Basis, i/j/k, EmbedReal and RealizeBasis.
It re-exports Add, Sub, Mul, Neg, Pow, Zero and One from universe.operators.
The source declarations of EmbedReal and RealizeBasis have associated Scalar
types and explicit fromReal/along operations. No general conversion trait
or automatic promotion lattice is inferred from these declarations.

Rational's source constructor normalizes the sign and reduces by gcd,
canonicalizes zero to 0/1 and delegates zero denominator failure to integer
division. Explicit narrowing and Float approximation are implemented in
`numeric/rational.telos`. Complex and Quaternion have separate accepted
contracts in [Complex numbers](complex-numbers.md) and [Quaternions](quaternions.md).

## Mathematical package ownership

| Source facade | Existing exported implementation |
|---|---|
| `packages/universe/src/math/.telos` | Float elementary functions, constants, exact integer gcd/lcm/factorial/choose/fallingFactorial/risingFactorial/isqrt, stable sum/mean/meanOption/logAddExp/log1mexp/logSumExp |
| `packages/universe/src/random/.telos` | Generator, Distribution, Xoshiro256PlusPlus, UniformInt, Bernoulli, SecureRandom |
| `packages/numerics/src/special/.telos` | logFactorial, logChoose, erf/erfc/logErfc, Gamma/Beta/Normal/Combinatorics structured families |
| `packages/numerics/src/statistics/.telos` | sum/sumInts, mean/meanExact, extrema/span, population/sample variance and stddev, covariance/correlation, median/quantile/weightedMean, RunningMoments/RunningCovariance |
| `packages/numerics/src/probability/.telos` | Bernoulli, Binomial, Poisson, Categorical, Uniform, Normal, Exponential, Gamma, Beta; support values, independent evaluation traits, explicit sampling and log-likelihood helpers |
| `packages/numerics/src/probability/bayes/.telos` | BernoulliCounts, BinomialObservation, PoissonCounts, betaBernoulli, betaBinomial, bernoulliPredictive, logBernoulliSequenceEvidence, logBinomialEvidence, gammaPoisson, equalTailedInterval |
| `packages/numerics/src/probability/monte-carlo/.telos` | MonteCarloEstimate and fixed-count expectation |

The RNG protocol is explicit, with nextU64 as the primitive and deterministic
derived word consumption. The actual named PRNG is Xoshiro256PlusPlus, not
the older PCG32 proposal. Probability evaluation uses HasMass, HasDensity,
HasOrderedTails and HasQuantile with associated observation/cut/quantile types;
sampling remains on Universe Distribution and Generator.

The reductions and statistics implementation uses canonical Iterate associated
Item constraints. The Monte Carlo implementation requires count >= 2 and
finite callback values, accumulates RunningMoments, and returns mean, sample
variance and standard error. These are source-level facts, not certification
of numerical accuracy or compiler/runtime parity.

The unimplemented proposal expansions (including PCG32 as the standard RNG,
general Bayesian modeling, Dirichlet/multinomial extensions, adaptive
simulation and a classification framework) are not promoted. Their proposal
files were discarded; this inventory does not establish future obligations.

## Evidence boundary

Current regression sources: `packages/numerics/tests/{special,statistics,probability}.telos`.
Historical STDL001 C7/C8 are partial and C9 is implemented but unverified.
The [numeric implementation evidence receipt](../../../implementation/STDL001-numeric-library/math-proposal-retirement.md)
records the historical blockers and exact audit limitations.
