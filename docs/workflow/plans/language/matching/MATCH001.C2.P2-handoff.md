# MATCH001.C2.P2 Handoff

## Established Invariants

- `CoveragePattern::Bool(true/false)` and `Bool::True`/`Bool::False` share one 2-value coverage domain (R15a).
- `Char` ranges use dense surrogate-free ordinals via `intervals::char_partition`; `'\u{0}'..='\u{D7FF}'` + `'\u{E000}'..='\u{10FFFF}'` proves exhaustive without a wildcard.
- `Int` ranges use arbitrary-precision `BigInt` partitions via `intervals::int_partition`; `..0` + `0` + `1..` proves exhaustive without a wildcard.
- `String`/`Symbol` detect exact duplicates after escape normalization (`"a"` vs `"\u{61}"`) while remaining open domains for exhaustiveness.
- `scalar_pattern_may_match` enforces strict nominal subtyping without cross-type numeric coercion.
