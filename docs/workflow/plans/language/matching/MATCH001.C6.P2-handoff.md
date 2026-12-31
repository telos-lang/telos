# MATCH001.C6.P2 Handoff

## Established Interfaces
- `LoweringSiteKind::MatchTest` and `MatchTestLoweringSpec { negated, constant_result, pattern }`
- `CheckedStaticBody::match_test_resolutions` and `CheckedStaticExpression::match_test_resolutions` (included in `db/fingerprint.rs`)
- `Work::AfterMatchTest(ExpressionId)` in `static_eval/machine.rs`
