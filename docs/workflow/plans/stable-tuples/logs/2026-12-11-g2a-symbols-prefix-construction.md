# G2a — Exact Symbols and prefix-safe construction (first slice)

Branch feat/const-data; HEAD c444b3e76. Continuing G1f. Existing dirty and
staged work preserved. Status: partial implementation / FOCUSED_TESTED
for the implemented slice, not the complete G2 gate.

## Implemented

- telos-ast selector::exact_symbol_spelling is the shared fallible adapter
  from exact SymbolLiteralKind to canonical spelling. Opaque names retain
  identity; selector method and subscript get/set preserve full ordered
  slot identities and canonical label escaping. Selector patterns are not
  exact labels. Selector capacity and slot ordering use the checked common
  selector constructors.
- Compiler ordinary exact Symbol constants and product labels, static
  evaluator exact symbols and exact-pattern conversion, semantic Tuple
  label analysis, and static product discovery use the shared adapter.
  Computed key/value subexpressions are traversed during Tuple product
  discovery even when the containing product is ineligible for a static
  product optimization. Record static label spelling also uses the adapter;
  heterogeneous Record key domains are unchanged.
- Computed Tuple label is analyzed against canonical Symbol before payload
  expectation. Distinguish exact literal label, admitted nonliteral Symbol
  and unavailable/invalid key. No failed label is converted to positional.
  Key operand participates in aggregate knowledge and dependencies.
- Replace flattened literal inference with separate positional and labeled
  accumulators. Preserve fixed ordered prefixes before unknown contributions,
  widen only the affected lane, join its payload bounds once on finish,
  preserve unconstrained remainders, skip literal Never tail contributions.
  Tuple/Unit and compatibility Pack expansions select only admitted lanes.
  Positional iterable expansion uses checked iteration item type when
  available. Required known labels are reserved in semantic duplicate
  detection even after prefix widening. Checked try_open_tuple prevents
  malformed source formation panics; check tail kinds before joining.
- Contextual expectations use lane-relative coordinates and matching exact
  labels, not a flattened-index fallback. Once a source lane is open,
  conservatively withhold a fixed contextual expectation.
- New diagnostics: type.tuple.invalid_label, type.tuple.duplicate_label,
  type.tuple.invalid_construction. Existing dynamic runtime builder's
  reservation-before-payload behavior is retained; no new ABI or instruction.

## Focused verification

| Suite | Result |
| --- | --- |
| cargo test -p telos-ast --lib stable_tuple_exact_symbol -j 2 | 1 passed |
| cargo test -p telos-semantic --test semantic foundations::expression_composition -j 2 | 30 passed |
| cargo test -p telos-core --test core stable_tuple_exact_symbol_and_computed_key_lowering_agree_at_runtime -j 2 | 1 passed |
| git diff --check | passed |

32 distinct passing tests in this slice. Final semantic suite includes
three new Stable Tuple regressions (exact method/subscript labels;
runtime Symbol and expansion prefix bounds; invalid/duplicate label
rejection) and 27 prior expression-composition tests. AST test includes
escaped selector labels, opaque names and malformed/oversized selectors.
Full source compiler/VM test compares literal and computed exact Symbol
labels and runtime-computed label order. No release performance claim.

## Blocker — nonliteral static key demand

An experimental probe with module const key: Symbol = #move(_,to) and a
callable constructing ([key]: 1,) attempted to consume the exact
StaticConstantProduct through its checked lexical ModuleValue origin.
This caused the entire semantic analysis to return
Blocked(SuppressedDependency). db/query.rs currently requires an already
ready StaticConstant product (or imported authoritative reduced leaf)
when servicing this ordinary body dependency. The session-owned
StaticConstantDemandDriver handles selected static-key demands in other
phases; direct checker table lookup is not a forcing protocol.

Removed the experimental eager lookup and its test from the active
passing suite. No change to the ratified exact-key expectation: add a
regression requiring fixed move(_,to) for the const, but an open labeled
bound for a shadowing Symbol parameter, once a checked demand product is
available. Current conservative nonliteral bound deliberately does not
depend on incidental constant table readiness. This is a partial G2a
implementation, not completion of static generic or imported/local const
key identity.

## Remaining work

- Session-owned exact static key demand/projection and persistent checked
  construction contribution plan (with expression IDs, dependency and
  admission evidence) consumed by static eval, lowering and artifacts.
- Distinguish symbolic static generic keys and proven literal/constant
  identities; exact static Tuple values with labeled entries/expansions
  remain unsupported by the existing positional-only Tuple static evaluator.
- Record/Map labeled expansion bounds and symbolic lane adapters, including
  unresolved/invalid contribution status and full contextual constraints.
  Existing parser Pack-label spelling and Record type-key adapters are
  separate paths still requiring reconciliation with exact encoder.
- Broader hostile/error/effect-order regression matrix, including
  selector-pattern labels and bottom operands, GC-rooted runtime failure,
  invalid dynamic key and duplicate reservation before payload.
- G2b inference term / kinded lane solver still needs open and symbolic
  shape preservation through conversion, unification, subtype, substitution
  and reification. Conservative literal accumulators are not that solver.
- G1 release qualification and source-denied top-level-function routing
  follow-up remain open.

No commits, pushes, staging, cleanup, full workspace or release test.
