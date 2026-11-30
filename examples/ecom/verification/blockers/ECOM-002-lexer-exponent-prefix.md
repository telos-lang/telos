# ECOM-002 — Exponent scanner consumes ordinary e/E suffix identifiers

- Priority: P0
- Status: Source-confirmed
- Owner area: Compiler / lexer
- Audit revision: `9c848a004` (plus local ecom changes)
- Evidence method: source inspection and explicitly identified historical observations; no new execution

## Evidence and impact

In scan_number_body both the leading-dot and normal decimal paths enter scan_exponent on an initial e/E without checking whether it is followed by a valid exponent. scan_exponent then demands digits. Thus 5eur and 10eurPerKg cannot reach NumericSuffix.
Evidence: `telos-ast/src/lexer.rs::scan_number_body` and `scan_exponent` (around lines 407, 482–488, 557); suffix binding rule in `docs/spec/next/attributes/construction-and-constants.md`, §3.
Affected: commercial_units and literal-currency-addition.telos. Independent of ECOM-001.

## Minimal probe or reproduction target

```text
const fn eur(_ magnitude: Int) -> Int = magnitude
const amount = 5eur
```

The probe is a proposed reproduction target, not a newly executed result. Imports/context may need to be supplied in an isolated package.

## Resolution / closure criteria

Define lookahead/disambiguation for valid exponent continuations and identifier suffixes while preserving malformed numeric diagnostics (e.g. incomplete signed exponent). Test 5eur, 10eurPerKg, 1.5e2approxKg, scientific notation without suffix, and the leading-dot case. Ordinary binding resolution must handle the suffix after lexing.
