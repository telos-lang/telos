# MATCH001.C6.P1 Handoff

## Established Interfaces
- `checker::pattern::{resolve_match_test_pattern, pattern_contains_runtime_carrier, pattern_negative_refinement_type}`
- `checker::flow::refine_flow_for_condition` (publicly re-exported from `checker::flow`)
- `synthesize_match_test_expr` records `MatchTestResolution` on `CheckingContext::match_test_resolutions`.
- Negative refinement is strictly suppressed whenever `pattern_contains_runtime_carrier` returns `true` (`TestOf<B>`).
