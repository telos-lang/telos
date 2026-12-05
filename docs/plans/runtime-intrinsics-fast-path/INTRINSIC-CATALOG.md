# Candidate runtime intrinsic catalog

This is a prioritized candidate catalog, not blanket authorization. RTO-001/RIF counters decide expansion.

## Tier 0 — implementation proof slice

Start with one RTO-001-selected Int arithmetic operator whose bilateral plan proves one exact canonical candidate.

Likely candidates: `+`, `*`, `~/`, `%`. Do not choose by intuition if counters are available.

## Tier 1 — numeric scalar kernels

### Number / Int / Float arithmetic

Candidate operand shapes:

```text
Int × Int
Int × Float
Float × Int
Float × Float
```

for applicable:

- add;
- subtract;
- multiply;
- divide;
- floor divide;
- remainder;
- comparison;
- unary negate.

Int/Int arithmetic must preserve exact BigInt promotion and resource limits.

Float/mixed arithmetic must preserve current IEEE-754, NaN, signed-zero, infinity and conversion semantics.

### Int bit kernels

High-value candidates:

- `&`, `|`, `^`, `~`;
- `<<`, `>>`;
- `bitAt`;
- `bitCount`;
- `bitLength`;
- `trailingZeros`.

### Float scalar kernels

High-value low-body-cost candidates:

- `abs`;
- `isNaN`;
- `isFinite`;
- `isInfinite`;
- `isNormal`;
- `isSubnormal`;
- `isPositiveZero`;
- `isNegativeZero`;
- `nextUp`;
- `nextDown`;
- `ulp`;
- `floor`, `ceil`, `truncated`, `rounded`;
- `totalCompare`;
- `fma`;
- `copySign`;
- `scalePow2`.

Transcendental module functions (`sqrt`, `sin`, `exp`, etc.) are exact-native-call candidates, but their kernel cost is larger, so dispatch removal may produce smaller relative gains.

## Tier 2 — immediate values

### Bool

`Bool.not` is a simple value intrinsic candidate. Lazy `and`/`or` and conditional selectors should generally remain compiler-owned control lowering rather than scalar intrinsic calls.

### Char

Excellent low-risk candidates:

- `codePoint`;
- `utf8Length`;
- ASCII classification;
- whitespace/control classification;
- simple case conversion;
- hash.

### Option

Immediate representation makes these attractive:

- `isSome`;
- `isNone`;
- `unwrapOr`;
- `flatten`.

Callback forms (`map`, `flatMap`, `filter`, `orElse`) are later control/protocol specialization.

## Tier 3 — structural standard-library operations

### String

First candidates:

- byte count / size;
- byte-at;
- equality;
- hash;
- byte slice;
- char boundary test.

Later:

- find/rfind;
- decode-char;
- case conversion.

### Collections

First candidates where canonical native storage helpers already exist:

- List length / rawAt;
- Array length / rawAt;
- Slice length / rawAt;
- Vector length / rawAt;
- Tuple size / rawAt;
- Bytes size / rawAt.

Mutation (`rawSet`, `rawPush`) comes later and must preserve barriers/accounting exactly.

## Tier 4 — validated source wrappers

Candidates:

```text
List.size   -> rawLength
Array.size  -> rawLength
Slice.size  -> rawLength
Vector.size -> rawLength
Tuple.size  -> rawSize
Bytes.size  -> rawSize
String.isEmpty -> rawByteCount == 0
Option.isSome / isNone -> tag test
```

These remove both method dispatch and trivial Telos source-frame execution.

## Tier 5 — protocol kernel specialization

High potential, higher complexity:

- exact standard iterator `next`;
- Range iterator stepping;
- String byte/char iterator stepping;
- Map/Set iterator stepping;
- exact Hash witness for Int/String/Symbol/Char/Bool;
- exact equality witness in Map/Set probes.

These require careful conformance/witness authority and should follow the scalar architecture rather than lead it.

## Explicit non-candidates for early phases

Do not initially intrinsic-lower:

- arbitrary user source methods;
- operations whose behavior is dominated by callback invocation;
- IO/scheduling/reflection;
- operations requiring unresolved interception;
- complex generic methods with invocation-dependent evidence;
- methods selected only by nominal type guess rather than exact callable identity.
