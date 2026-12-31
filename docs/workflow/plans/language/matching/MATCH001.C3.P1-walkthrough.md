# MATCH001.C3.P1 Walkthrough — Products, Tuples, Records, Sequences & Maps Semantics + Static Eval

## Changes Made
- `telos-semantic/src/surface.rs`: added `DeclarationSurface::get_callable_visibility`.
- `telos-semantic/src/checker/context.rs`: added `CheckingContext::data_component_is_visible` (checks `is_projectable()` and viewer accessibility of synthesized getter visibility on `owner`, Ruling R15c).
- `telos-semantic/src/checker/pattern.rs`:
  - Implemented `sequence_pattern_typing` (`List`/`Array`/`Vector<T, N - k>` owner-preserving `*rest` typing and unions, Ruling R6).
  - Upgraded `Pattern::Tuple` with nominal `DataShape::Tuple` `...` discard routing, `pattern.nominal-binding-rest` rejection on captures, duplicate label diagnostics (`pattern.duplicate-key`), open-lane remainder typing (`AnonymousTupleRemainder`), and populated `positional_rest`/`labeled_rest`/`complete_rest` via `store.open_tuple`.
  - Upgraded `Pattern::Record` and `resolve_record_pattern` with nominal `DataShape::Record` routing, `pattern.nominal-binding-rest` rejection, static key resolution (`resolve_record_key_syntax`), duplicate key errors (`pattern.duplicate-key`), `row.find_field_entry` optional/required handling across unions, and retained `RecordRestResolution::{Discard, Capture}` preserving optionality and row tail (`T0714`, fixing B1/B15).
  - Upgraded `resolve_explicit_product` and `resolve_contextual_product` to accept `...` discard (`has_rest = !complete`), enforce `data_component_is_visible`, and lift the `contains_any_type_parameter` restriction for generic functions (fixing B4).
  - Upgraded `resolve_map_pattern` to distinguish `ExactEmpty` (`Map {}`), `AnyMap` (`Map { ... }`), and `RequiredSubset`, parse BigInt keys via `parse_pattern_int`, and emit `pattern.duplicate-key`.
- `telos-semantic/src/static_eval/pattern.rs`:
  - Implemented two-lane `Tuple` (including `Unit`, ordered labels, and `*`/`**`/`***` remainder slicing via `intern_tuple_lanes`).
  - Implemented closed-by-default `Record` exact key-set matching, exact `FieldKey` binary search, and `**rest` capture via `intern_record`.
  - Applied `context.substitution` to `Product.ty` when `membership` context is available.
  - Enforced `SequenceOwnerMask` and implemented owner-preserving `Sequence` `*rest` (`Array<T>` and `Vector<T, N - k>`).

## Verification
- `cargo test -p telos-semantic --lib static_eval::pattern::tests` — **3 passed; 0 failed**.
- `cargo test -p telos-semantic --test semantic capabilities::patterns` — **7 passed; 0 failed** (after updating `list_pattern_over_each_sequence_family_preserves_owner_on_rest` to assert `MATCH-I11` owner preservation).
- `cargo test -p telos-semantic --test semantic adts::matching::patterns` — **41 passed; 1 failed** (only the pre-existing Class D `unconditional_exact_case_calls_do_not_request_detached_conditional_methods`).
