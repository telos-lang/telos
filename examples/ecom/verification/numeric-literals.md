# Numeric literal and static algebra workload

The non-native numeric suffix syntax is ordinary binding-backed call sugar.
For example, 50kg means kg(50), not a compiler-recognized unit; 10usdPerKg
calls an exported ecom function. There is no global unit registry.

## Source-level workloads

| Expression | Expected static/runtime value |
| --- | --- |
| 20s + 2min | 140 seconds |
| 2kg + 500g | 5/2 kilograms |
| 180km / 90kmph | 2 hours |
| 50kg * 10usdPerKg | 50,000 USD minor units |
| 2h * 45usdPerHour | 9,000 USD minor units |
| 12cases * 24itemsPerCase | 288 items |
| 2bag25kg + 5kg | 55 kilograms |
| 40cm * 30cm * 20cm | 24 litres |
| 5kW * 2h | 36,000 kJ |
| 20degC - 50degF | 10 degrees Celsius difference |
| 2degC.advanced(by: 3deltaC) | 5 degrees Celsius |
| 1.5approxKg | Float-based approximate load (not implicit exact-unit conversion) |

The custom packaging kinds are real measure QuantityKind, ProductKind and
QuotientKind conformances, with independently declared case and item dimensions.
The 25 kg bag and dozen are scaled LinearUnit values. Commercial tariff
types compose exact Rational arithmetic with measure quantities and currency
value classifiers using direct/reflected multiplication. Exact fractional
minor units are aggregated before explicit settlement rounding. These types
are ecom-owned, not changes to the upstream measure package.

The production profile is a reusable const data value. Typed module constants
precompute item count, energy, cost, volume and dispatch duration. The
verifyStandardProfile const function checks these values against independent
integer expectations and throws on mismatch; initializing
standardProfileVerified demands compile-time execution. The manufacturing
module imports the precomputed quantity and applies it to the existing BOM
engine. Runtime tests recompute with both the reference and changed inputs.
Freight calculation retains its existing upward-rounded operational charge
and adds an exact currency-indexed tariff route with explicit settlement.

## Known compiler blockers from source inspection

At the time of writing, telos-ast/src/lexer.rs scan_number rejects all
multi-character suffixes starting with i, j or k (including kg, km, kmph,
items, itemsPerCase, kW and kJ). scan_number_body also interprets any initial
e/E following a decimal coefficient as the exponent start; suffixes such as
eur and eurPerKg therefore fail before ordinary identifier resolution.

The authoritative binding-backed rule reserves the exact i/j/k native forms,
not every identifier beginning with those letters. This conflict also
affects the existing invalid_imaginary_suffix_is_one_lexical_error test.
The intended spelling is deliberately retained in this example rather
than worked around by aliases or ordinary calls. Compiler ownership remains
outside ecom. Exponent disambiguation needs to retain valid scientific
notation and the existing malformed-number contract.

No compilation, runtime tests or diagnostic harness were executed. The
literal spellings, static generic operator evidence, const publication and
cross-package measure evaluation are deliberate conformance workloads, not
claims of working implementation.

Individual blocker records: [ECOM-001](blockers/ECOM-001-lexer-native-prefix.md), [ECOM-002](blockers/ECOM-002-lexer-exponent-prefix.md), [ECOM-011](blockers/ECOM-011-measure-const-contract.md), [ECOM-012](blockers/ECOM-012-static-bilateral-evidence.md), and [ECOM-013](blockers/ECOM-013-static-profile-publication.md).
