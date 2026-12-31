# MATCH001.C4.P1 Handoff

## Established Interfaces
- `checker::type_test::{PatternTypeTestOutcome, narrow_subject_intersection, classify_pattern_type_test, classify_pattern_type_test_for_type}` form the unified pattern membership kernel (`TT-ONE-MEMBERSHIP-KERNEL`).
- `PatternResolution::TypeTest` supports arbitrary recursive `inner` patterns, preserves `CheckedMembershipTarget::RuntimeBinding`, emits `Warning: pattern.type-test-always-true` on `ProvenTrue`, and exports through `CallablePatternV1::GeneralTypeTest` (`tag 21`, V79) when `inner` is not a direct `Binding` or `subject_type` is `None`.
- `CoveragePattern::TypePredicate { target, inner }` and `BoundedTypePredicate { bound, inner }` recursively narrow subjects and keep runtime carriers zero-space.
- `ExecutablePattern::TypeTest { target_binding, operation, inner }` lowers recursive type tests without extra opcodes or schema bumps.

## Deferred Scope
- Member-path runtime carriers (`P is obj.shapeTest`, `R13`) remain deferred: `CheckedMembershipTarget::RuntimeBinding` and V79 `CallableTypeTestClassificationV1::RuntimeCarrier` carry only a `BindingId`, so preserving the locked single V79 schema cut (`R16d`) leaves path carriers out of this slice.
- Positive/warning `language-corpus` execution for `patterns/type_tests/` and `patterns/warnings/type_test_always_true.telos` remains blocked solely by pre-existing dirty-tree Universe WIP (`[associated.generic.underconstrained]` / `[lint.deprecated]`).

## Next Action
Proceed to **`MATCH001.C5`** (Selector & Selector-Pattern Matching and Interception Routing: `#name` disambiguation, open 5-way `SelectorKind` coverage, `CallSite<S>`/`Intercept<S>` closed-surface exhaustiveness, `ROOT-PROXY-LOCAL`, and `S::Pick<P>`).
