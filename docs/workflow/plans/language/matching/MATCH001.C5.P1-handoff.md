# MATCH001.C5.P1 Handoff

## Established Interfaces
- `CoreDeclarationIds::selector` and `DispatchUniverseIds::invocation` provide canonical selector and `Invocation` declaration identities.
- `checker::coverage::selector_domain` owns the exact 5-way `SelectorKind` partition (`ALL_SELECTOR_KINDS`), `slice_selector_pattern_for_kind` (preserving exact `has_gap == false` selectors), `selector_pattern_subsumes`, `expand_selector_head`, and `useful_open_selector_domain`.
- `resolve_selector_pattern` in `checker/pattern.rs` disambiguates `#name` between `Symbol` and getter `Selector` (emitting `pattern.ambiguous-symbol-or-selector` when both overlap).
- `StaticValueStore::decode_selector_value` decodes static `Selector` values without exposing `StaticPackId`.
- `ExecutablePattern::SelectorPattern` lowers directly to existing `Bytecode::MatchSelectorPattern` (`tag 173`) with zero schema or opcode bumps.

## Next Action
Proceed to **`MATCH001.C6`** (Compiler-Owned `matches` / `not matches` Predicate & `if let`/`while let` Flow Closure).
