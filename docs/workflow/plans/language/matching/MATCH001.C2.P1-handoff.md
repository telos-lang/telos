# MATCH001.C2.P1 Handoff

## Established Invariants

- All discrete literal patterns (`Bool`, `Char`, `Int`, `String`, `Symbol`) normalize into canonical `ResolvedLiteralPattern` values; integer literals normalize via `StaticInt::new` (`BigInt`).
- `Pattern::Or` checks **syntactic** binding-name parity across every alternative (including zero-binding and GADT-refuted arms) via `collect_syntactic_or_bindings`, then commits/joins bindings from reachable alternatives.
- Bare type `Name` after a `TypeTest` in `Pattern::Or` emits `pattern.type-union-parens` (R5) and suppresses cascading `pattern.or-binding-mismatch`.
- `pattern_common_proof` intersects proofs across reachable OR alternatives only.
- `static_eval/pattern.rs` evaluates `Bool`, `Char`, `Int`, `String`, `Symbol`, `Unit`, and discrete `Int`/`Char` ranges.

## Next

Proceed to `MATCH001.C2.P2` (completed alongside this pass) and `MATCH001.C3`.
