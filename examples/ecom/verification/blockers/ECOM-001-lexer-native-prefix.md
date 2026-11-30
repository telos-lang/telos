# ECOM-001 — Numeric suffixes starting with i, j or k are rejected

- Priority: P0
- Status: Source-confirmed
- Owner area: Compiler / lexer
- Audit revision: `9c848a004` (plus local ecom changes)
- Evidence method: source inspection and explicitly identified historical observations; no new execution

## Evidence and impact

The lexer explicitly rejects every suffix longer than one byte starting with these letters. This happens before lexical binding or call checking. It is independent of the static evaluator.
Evidence: `telos-ast/src/lexer.rs::scan_number` (around lines 330–355); `telos-ast/tests/lexer.rs::invalid_imaginary_suffix_is_one_lexical_error` asserts rejection for 2iq, 3jvalue and 4k2. The binding-backed rule in `docs/spec/next/attributes/construction-and-constants.md`, §3, distinguishes the exact native i/j/k forms.
Affected: logistics_measure, commercial_units, packaging_units, literal_resolution, production_measure; several negative fixtures may be masked.

## Minimal probe or reproduction target

```text
from measure.standard.si.base import kg
const mass = 50kg
```

The probe is a proposed reproduction target, not a newly executed result. Imports/context may need to be supplied in an isolated package.

## Resolution / closure criteria

Permit ordinary suffix identifiers such as kg, km, items and kW to resolve as calls. Preserve native exact i/j/k semantics; reconcile the old lexer test with the binding-backed contract. Check lexer, parser, semantic and const/runtime paths, including unknown longer suffixes and their source spans. Do not solve this in ecom by replacing literals with calls.
